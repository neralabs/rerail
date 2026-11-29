//! `label_leaves` at 32 lanes (8 NEON registers), written by rerail-ukl-vec's Rust `rs.rs` from its vector tape: do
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

/// `label_leaves_inner`.
#[inline(always)]
unsafe fn b0_r0r1r2sr4g_p(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x15: [R<8>; 8] = [Z8; 8];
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
	let [mut x6, mut x7, mut x8, mut x10, mut x11, mut x12, mut x13, mut x18, mut x25, mut x28, mut x29, mut x30, mut x31] = [Z8; 13];
	let mut x19 = Z16;
	let mut live = k;
	if !any(&live) { return; }
	if (((x3.wrapping_add(40usize) as *const u32).read_unaligned()) == (0u32)) {
		return;
	}
	let t0 = Z8;
	x6 = t0;
	x7 = splat((x3.wrapping_add(40usize) as *const u32).read_unaligned());
	let mut t1 = live;
	loop {
		let t2 = bits(&t1);
		if t2.count_ones() <= 2 {
			let mut t3 = t2;
			while t3 != 0 {
				let j = t3.trailing_zeros() as usize;
				t3 &= t3 - 1;
				let t4 = words8(x6);
				let mut x6_j: u32 = t4[j];
				let t5 = words8(x7);
				let mut x7_j: u32 = t5[j];
				let t6 = words8(x8);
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
				let mut t7 = words8(x6);
				t7[j] = x6_j as u32;
				x6 = regs8(t7);
				let mut t8 = words8(x7);
				t8[j] = x7_j as u32;
				x7 = regs8(t8);
				let mut t9 = words8(x8);
				t9[j] = x8_j as u32;
				x8 = regs8(t9);
			}
			break;
		}
		// Lanes part: each its own rounds.
		let t10 = x7 - x6;
		let t11 = splat(1u32);
		let t12 = cgt_r(t10, t11);
		t1 = t1 & t12;
		if !any(&t1) { break; }
		let t13 = x6 + x7;
		x8 = R(core::array::from_fn(|r| vshlq_u32(t13[r], vdupq_n_s32(-1))));
		let t14 = ix_on(t1, x8);
		let t15 = ld_u32(arg0.wrapping_add(8u64 as usize) as *const u8, t14, 136);
		let t16: R<8> = R(core::array::from_fn(|r| vshlq_u32(t15[r], vdupq_n_s32(-5))));
		let t17 = splat(2u32);
		let t18 = t17 * x8;
		let t19 = t16 + t18;
		let t20 = iota(gid0);
		let t21 = cle_r(t19, t20);
		let t22 = t1 & t21;
		{
			x6 = bsl_r(t22, x8, x6);
		}
		let t23 = t1 & !t21;
		{
			x7 = bsl_r(t23, x8, x7);
		}
	}
	let t24 = ix_on(live, x6);
	let t25 = ld_u32(arg0.wrapping_add(8u64 as usize) as *const u8, t24, 136);
	let t26: R<8> = R(core::array::from_fn(|r| vshlq_u32(t25[r], vdupq_n_s32(-5))));
	let t27 = splat(2u32);
	let t28 = t27 * x6;
	x10 = t26 + t28;
	let t29 = iota(gid0);
	let t30 = clt_r(t29, x10);
	let t31 = live & t30;
	{
		live = live & !t31;
	}
	if any(&live) {
		x11 = t29 - x10;
		let t32 = ix_on(live, x6);
		x12 = ld_u32(arg0.wrapping_add(4u64 as usize) as *const u8, t32, 136);
		let t33 = splat(32u32);
		let t34 = x11 * t33;
		let t35 = cge_r(t34, x12);
		let t36 = live & t35;
		{
			live = live & !t36;
		}
		if any(&live) {
			let t37 = x11 * t33;
			let t38 = x12 - t37;
			x13 = b1_sl_p(l, lid0, live, 32u32, t38);
			x14 = 0u32;
			't39: loop {
				if !(x14 < (x3.wrapping_add(20usize) as *const u32).read_unaligned()) { break; }
				x16 = 0u32;
				loop {
					// Rounds of one condition: every lane goes on.
					if !(x16 < 8u32) { break; }
					let t40 = (x16 as u64).wrapping_mul(4u64) as usize / 4;
					x15[t40] = bsl_r(live, t0, x15[t40]);
					let t41 = x16;
					x16 = x16.wrapping_add(1u32);
				}
				x17 = 0u32;
				let mut t42 = live;
				let mut t43 = Z8;
				loop {
					// Lanes part: each its own rounds.
					let t44 = splat(x17);
					let t45 = clt_r(t44, x13);
					t42 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t42[r], t43[r]), t45[r])));
					if !any(&t42) { break; }
					let t46 = x11 * t33;
					let t47 = splat(x17);
					x18 = t46 + t47;
					let t48: R<16>;
					let t49 = bits(&t42);
					if t49.count_ones() <= 2 {
						let t50 = words8(x6);
						let t51 = words8(x18);
						let mut t52 = [0u32; 64];
						let mut t53 = t49;
						while t53 != 0 {
							let j = t53.trailing_zeros() as usize;
							t53 &= t53 - 1;
							let t54 = splat(t51[j]);
							let t55 = b2_r4sl_p(l, lid0, splat(u32::MAX), arg4, (arg0 as *const u8).wrapping_add((t50[j] as usize).wrapping_mul(136)), t54);
							t52[j] = vgetq_lane_u32::<0>(t55[0]);
							t52[32 + j] = vgetq_lane_u32::<0>(t55[8]);
						}
						t48 = regs16(t52);
					} else {
						t48 = b2_r4al136r0l_p(l, lid0, t42, arg4, arg0, x6, x18);
					}
					x19 = t48;
					let t56 = addrs_w(x19, t42);
					x20 = 0u32;
					't57: loop {
						// Rounds of one condition: every lane goes on.
						if !(x20 < 8u32) { break; }
						x21 = x14.wrapping_add(x20);
						if ((x21) >= ((x3.wrapping_add(20usize) as *const u32).read_unaligned())) {
							break 't57;
						}
						x22 = (arg1.wrapping_add((x21 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
						x23 = x22 & 255u32;
						x24 = x22.wrapping_shr(8u32 as u32);
						if ((x23) == (1u32)) {
							let t58 = ldj_u16(|j| (t56[j] as *const u8) as *const u8);
							let t59 = splat(x24);
							let t60 = ceq_r(t58, t59);
							x25 = bsl_r(t42, t60, x25);
						} else {
							if ((x23) == (2u32)) {
								let t61 = x19 + splat64(2u64);
								let t62: [usize; 32] = core::array::from_fn(|j| t56[j].wrapping_add(2u64 as u64 as usize));
								let t63 = ldj_u16(|j| (t62[j] as *const u8) as *const u8);
								let t64 = splat(x24);
								let t65 = ceq_r(t63, t64);
								x25 = bsl_r(t42, t65, x25);
							} else {
								if ((x23) == (3u32)) {
									x26 = x24 & 255u32;
									x27 = x24.wrapping_shr(8u32 as u32);
									let t66 = x19 + splat64(4u64);
									let t67: [usize; 32] = core::array::from_fn(|j| t56[j].wrapping_add(4u64 as u64 as usize));
									let t68 = ldj_u8(|j| (t67[j] as *const u8) as *const u8);
									let t69 = splat(x26);
									let t70 = t68 & t69;
									let t71 = splat(x26);
									let t72 = ceq_r(t70, t71);
									let t73 = x19 + splat64(4u64);
									let t74: [usize; 32] = core::array::from_fn(|j| t56[j].wrapping_add(4u64 as u64 as usize));
									let t75 = ldj_u8(|j| (t74[j] as *const u8) as *const u8);
									let t76 = splat(x27);
									let t77 = t75 & t76;
									let t78 = ceq_r(t77, t0);
									let t79 = t72 & t78;
									x25 = bsl_r(t42, t79, x25);
								} else {
									if ((x23) == (18u32)) {
										let t80: R<8>;
										let t81 = bits(&t42);
										if t81.count_ones() <= 2 {
											let t82 = words8(x6);
											let t83 = words8(x18);
											let mut t84 = [0u32; 32];
											let mut t85 = t81;
											while t85 != 0 {
												let j = t85.trailing_zeros() as usize;
												t85 &= t85 - 1;
												let t86 = splat(t83[j]);
												let t87 = b3_r4sl_p(l, lid0, splat(u32::MAX), arg4, (arg0 as *const u8).wrapping_add((t82[j] as usize).wrapping_mul(136)), t86);
												t84[j] = vgetq_lane_u32::<0>(t87[0]);
											}
											t80 = regs8(t84);
										} else {
											t80 = b3_r4al136r0l_p(l, lid0, t42, arg4, arg0, x6, x18);
										}
										let t88 = splat(4294967295u32);
										let t89 = cne_r(t80, t88);
										x25 = bsl_r(t42, t89, x25);
									} else {
										if ((x23) == (22u32)) {
											let t90 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
											x25 = bsl_r(t42, t90, x25);
											let t91: R<8>;
											let t92 = bits(&t42);
											if t92.count_ones() <= 2 {
												let t93 = words8(x6);
												let t94 = words8(x18);
												let mut t95 = [0u32; 32];
												let mut t96 = t92;
												while t96 != 0 {
													let j = t96.trailing_zeros() as usize;
													t96 &= t96 - 1;
													let t97 = splat(t94[j]);
													let t98 = b4_r4sl_p(l, lid0, splat(u32::MAX), arg4, (arg0 as *const u8).wrapping_add((t93[j] as usize).wrapping_mul(136)), t97);
													t95[j] = vgetq_lane_u32::<0>(t98[0]);
												}
												t91 = regs8(t95);
											} else {
												t91 = b4_r4al136r0l_p(l, lid0, t42, arg4, arg0, x6, x18);
											}
											x28 = t91;
											let t99: R<8>;
											let t100 = bits(&t42);
											if t100.count_ones() <= 2 {
												let t101 = words8(x6);
												let t102 = words8(x18);
												let t103 = words8(x28);
												let mut t104 = [0u32; 32];
												let mut t105 = t100;
												while t105 != 0 {
													let j = t105.trailing_zeros() as usize;
													t105 &= t105 - 1;
													let t106 = splat(t102[j]);
													let t107 = splat(t103[j]);
													let t108 = b5_r4sll_p(l, lid0, splat(u32::MAX), arg4, (arg0 as *const u8).wrapping_add((t101[j] as usize).wrapping_mul(136)), t106, t107);
													t104[j] = vgetq_lane_u32::<0>(t108[0]);
												}
												t99 = regs8(t104);
											} else {
												t99 = b5_r4al136r0ll_p(l, lid0, t42, arg4, arg0, x6, x18, x28);
											}
											x29 = bsl_r(t42, t99, x29);
											let mut t109 = t42;
											let mut t110 = Z8;
											loop {
												// Lanes part: each its own rounds.
												let t111 = splat(4294967295u32);
												let t112 = cne_r(x29, t111);
												t109 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t109[r], t110[r]), t112[r])));
												if !any(&t109) { break; }
												let t113: R<8>;
												let t114 = bits(&t109);
												if t114.count_ones() <= 2 {
													let t115 = words8(x6);
													let t116 = words8(x29);
													let mut t117 = [0u32; 32];
													let mut t118 = t114;
													while t118 != 0 {
														let j = t118.trailing_zeros() as usize;
														t118 &= t118 - 1;
														let t119 = splat(t116[j]);
														let t120 = b6_r4sl_p(l, lid0, splat(u32::MAX), arg4, (arg0 as *const u8).wrapping_add((t115[j] as usize).wrapping_mul(136)), t119);
														t117[j] = vgetq_lane_u32::<0>(t120[0]);
													}
													t113 = regs8(t117);
												} else {
													t113 = b6_r4al136r0l_p(l, lid0, t109, arg4, arg0, x6, x29);
												}
												let t121 = splat(1u32);
												let t122 = t113 & t121;
												let t123 = cne_r(t122, t0);
												let t124 = t109 & t123;
												if any(&t124) {
													let t125 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
													x25 = bsl_r(t124, t125, x25);
													t110 = t110 | t124;
												}
												let t126: R<8> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t109[r], live[r]), t110[r])));
												let t127: R<8>;
												let t128 = bits(&t126);
												if t128.count_ones() <= 2 {
													let t129 = words8(x6);
													let t130 = words8(x29);
													let t131 = words8(x28);
													let mut t132 = [0u32; 32];
													let mut t133 = t128;
													while t133 != 0 {
														let j = t133.trailing_zeros() as usize;
														t133 &= t133 - 1;
														let t134 = splat(t130[j]);
														let t135 = splat(t131[j]);
														let t136 = b5_r4sll_p(l, lid0, splat(u32::MAX), arg4, (arg0 as *const u8).wrapping_add((t129[j] as usize).wrapping_mul(136)), t134, t135);
														t132[j] = vgetq_lane_u32::<0>(t136[0]);
													}
													t127 = regs8(t132);
												} else {
													t127 = b5_r4al136r0ll_p(l, lid0, t126, arg4, arg0, x6, x29, x28);
												}
												x29 = bsl_r(t126, t127, x29);
											}
										} else {
											if ((x23) == (21u32)) {
												let t137 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
												x25 = bsl_r(t42, t137, x25);
												let t138: R<8>;
												let t139 = bits(&t42);
												if t139.count_ones() <= 2 {
													let t140 = words8(x6);
													let t141 = words8(x18);
													let mut t142 = [0u32; 32];
													let mut t143 = t139;
													while t143 != 0 {
														let j = t143.trailing_zeros() as usize;
														t143 &= t143 - 1;
														let t144 = splat(t141[j]);
														let t145 = b7_r4sl_p(l, lid0, splat(u32::MAX), arg4, (arg0 as *const u8).wrapping_add((t140[j] as usize).wrapping_mul(136)), t144);
														t142[j] = vgetq_lane_u32::<0>(t145[0]);
													}
													t138 = regs8(t142);
												} else {
													t138 = b7_r4al136r0l_p(l, lid0, t42, arg4, arg0, x6, x18);
												}
												x30 = t138;
												let t146: R<8>;
												let t147 = bits(&t42);
												if t147.count_ones() <= 2 {
													let t148 = words8(x6);
													let t149 = words8(x18);
													let mut t150 = [0u32; 32];
													let mut t151 = t147;
													while t151 != 0 {
														let j = t151.trailing_zeros() as usize;
														t151 &= t151 - 1;
														let t152 = splat(t149[j]);
														let t153 = b8_r4sl_p(l, lid0, splat(u32::MAX), arg4, (arg0 as *const u8).wrapping_add((t148[j] as usize).wrapping_mul(136)), t152);
														t150[j] = vgetq_lane_u32::<0>(t153[0]);
													}
													t146 = regs8(t150);
												} else {
													t146 = b8_r4al136r0l_p(l, lid0, t42, arg4, arg0, x6, x18);
												}
												x31 = bsl_r(t42, t146, x31);
												let mut t154 = t42;
												let mut t155 = Z8;
												loop {
													// Lanes part: each its own rounds.
													let t156 = splat(4294967295u32);
													let t157 = cne_r(x31, t156);
													t154 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t154[r], t155[r]), t157[r])));
													if !any(&t154) { break; }
													let t158: R<8>;
													let t159 = bits(&t154);
													if t159.count_ones() <= 2 {
														let t160 = words8(x6);
														let t161 = words8(x31);
														let mut t162 = [0u32; 32];
														let mut t163 = t159;
														while t163 != 0 {
															let j = t163.trailing_zeros() as usize;
															t163 &= t163 - 1;
															let t164 = splat(t161[j]);
															let t165 = b6_r4sl_p(l, lid0, splat(u32::MAX), arg4, (arg0 as *const u8).wrapping_add((t160[j] as usize).wrapping_mul(136)), t164);
															t162[j] = vgetq_lane_u32::<0>(t165[0]);
														}
														t158 = regs8(t162);
													} else {
														t158 = b6_r4al136r0l_p(l, lid0, t154, arg4, arg0, x6, x31);
													}
													let t166 = splat(1u32);
													let t167 = t158 & t166;
													let t168 = cne_r(t167, t0);
													let t169 = t154 & t168;
													if any(&t169) {
														let t170 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
														x25 = bsl_r(t169, t170, x25);
														t155 = t155 | t169;
													}
													let t171: R<8> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t154[r], live[r]), t155[r])));
													let t172: R<8>;
													let t173 = bits(&t171);
													if t173.count_ones() <= 2 {
														let t174 = words8(x6);
														let t175 = words8(x31);
														let t176 = words8(x30);
														let mut t177 = [0u32; 32];
														let mut t178 = t173;
														while t178 != 0 {
															let j = t178.trailing_zeros() as usize;
															t178 &= t178 - 1;
															let t179 = splat(t175[j]);
															let t180 = splat(t176[j]);
															let t181 = b5_r4sll_p(l, lid0, splat(u32::MAX), arg4, (arg0 as *const u8).wrapping_add((t174[j] as usize).wrapping_mul(136)), t179, t180);
															t177[j] = vgetq_lane_u32::<0>(t181[0]);
														}
														t172 = regs8(t177);
													} else {
														t172 = b5_r4al136r0ll_p(l, lid0, t171, arg4, arg0, x6, x31, x30);
													}
													x31 = bsl_r(t171, t172, x31);
												}
											} else {
												if ((x23) == (19u32)) {
													let t182: R<8>;
													let t183 = bits(&t42);
													if t183.count_ones() <= 2 {
														let t184 = words8(x6);
														let t185 = words8(x18);
														let mut t186 = [0u32; 32];
														let mut t187 = t183;
														while t187 != 0 {
															let j = t187.trailing_zeros() as usize;
															t187 &= t187 - 1;
															let t188 = splat(t185[j]);
															let t189 = b9_r4sl_p(l, lid0, splat(u32::MAX), arg4, (arg0 as *const u8).wrapping_add((t184[j] as usize).wrapping_mul(136)), t188);
															t186[j] = vgetq_lane_u32::<0>(t189[0]);
														}
														t182 = regs8(t186);
													} else {
														t182 = b9_r4al136r0l_p(l, lid0, t42, arg4, arg0, x6, x18);
													}
													let t190 = splat(1u32);
													let t191 = cgt_r(t182, t190);
													x25 = bsl_r(t42, t191, x25);
												} else {
													let t192 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
													x25 = bsl_r(t42, t192, x25);
													x32 = 0u32;
													let mut t193 = t42;
													let mut t194 = Z8;
													loop {
														// Lanes part: each its own rounds.
														let t195 = x19 + splat64(5u64);
														let t196: [usize; 32] = core::array::from_fn(|j| t56[j].wrapping_add(5u64 as u64 as usize));
														let t197 = ldj_u8(|j| (t196[j] as *const u8) as *const u8);
														let t198 = splat(x32);
														let t199 = clt_r(t198, t197);
														t193 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t193[r], t194[r]), t199[r])));
														if !any(&t193) { break; }
														let t200 = x19 + splat64(8u64);
														let t201: [usize; 32] = core::array::from_fn(|j| t56[j].wrapping_add(8u64 as u64 as usize));
														let t202 = t200 + splat64((x32 as u64).wrapping_mul(2u64));
														let t203: [usize; 32] = core::array::from_fn(|j| t201[j].wrapping_add((x32 as u64).wrapping_mul(2u64) as u64 as usize));
														let t204 = ldj_u16(|j| (t203[j] as *const u8) as *const u8);
														let t205 = splat(x24);
														let t206 = ceq_r(t204, t205);
														let t207 = t193 & t206;
														if any(&t207) {
															let t208 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
															x25 = bsl_r(t207, t208, x25);
															t194 = t194 | t207;
														}
														let t209: R<8> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t193[r], live[r]), t194[r])));
														if any(&t209) {
															let t210 = x19 + splat64(8u64);
															let t211: [usize; 32] = core::array::from_fn(|j| t56[j].wrapping_add(8u64 as u64 as usize));
															let t212 = t210 + splat64((x32 as u64).wrapping_mul(2u64));
															let t213: [usize; 32] = core::array::from_fn(|j| t211[j].wrapping_add((x32 as u64).wrapping_mul(2u64) as u64 as usize));
															let t214 = ldj_u16(|j| (t213[j] as *const u8) as *const u8);
															let t215 = splat(x24);
															let t216 = cgt_r(t214, t215);
															let t217 = t209 & t216;
															if any(&t217) {
																t194 = t194 | t217;
															}
														}
														let t218: R<8> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t193[r], live[r]), t194[r])));
														let t219 = x32;
														x32 = x32.wrapping_add(1u32);
													}
												}
											}
										}
									}
								}
							}
						}
						let t220 = (x20 as u64).wrapping_mul(4u64) as usize / 4;
						let t221: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(x25[r])));
						let t222: R<8> = R(core::array::from_fn(|r| vshlq_u32(t221[r], vdupq_n_s32((x17 & 31) as i32))));
						let t223 = x15[t220] | t222;
						x15[t220] = bsl_r(t42, t223, x15[t220]);
						let t224 = x20;
						x20 = x20.wrapping_add(1u32);
					}
					let t225: R<8> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t42[r], live[r]), t43[r])));
					let t226 = x17;
					x17 = x17.wrapping_add(1u32);
				}
				x33 = 0u32;
				loop {
					// Rounds of one condition: every lane goes on.
					let mut t227: bool = x33 < 8u32;
					if t227 {
						t227 = x14.wrapping_add(x33) < (x3.wrapping_add(20usize) as *const u32).read_unaligned();
					}
					if !t227 { break; }
					let t228 = (x33 as u64).wrapping_mul(4u64) as usize / 4;
					let t229 = splat(x14.wrapping_add(x33).wrapping_mul((x3.wrapping_add(32usize) as *const u32).read_unaligned()));
					let t230 = t229 + x10;
					let t231 = t230 + x11;
					let t232 = words8(t231);
					stj_u32(live, x15[t228], |j| (arg2 as *mut u32).add(t232[j] as usize) as *mut u8);
					let t233 = x33;
					x33 = x33.wrapping_add(1u32);
				}
				x14 = x14.wrapping_add(8u32);
			}
		}
	}
}

/// `ukl_min`.
#[inline(always)]
unsafe fn b1_sl_p(l: &Launch, lid0: u32, k: R<8>, x0: u32, x1: R<8>) -> R<8> {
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

/// `tape_code`.
#[inline(always)]
unsafe fn b2_r4sl_p(l: &Launch, lid0: u32, k: R<8>, arg4: *const u8, x1: *const u8, x2: R<8>) -> R<16> {
    let a0: u32 = (x1.wrapping_add(84usize) as *const u32).read_unaligned();
	let mut x3: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res = Z16;
	if !any(&live) { return res; }
	x3 = b10_r4s_p(l, lid0, live, arg4, x1);
	let t0 = splat64(x3 as usize as u64);
	let t1 = b11_lsl_p(l, lid0, live, t0, x1, x2);
	let t2: R<8> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(24))));
	let t3: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(24))));
	let t4 = cat_w(lo(t2), lo(t3));
	let t5 = splat64(x3.wrapping_add(((a0 as i32) as u64) as usize) as usize as u64) + t4;
	res = cat_w(lo(t5), hi(t5));
	return res;
}

/// `tape_code`.
#[inline(always)]
unsafe fn b2_r4al136r0l_p(l: &Launch, lid0: u32, k: R<8>, arg4: *const u8, arg0: *const u8, x1i: R<8>, x2: R<8>) -> R<16> {
	let mut x3 = Z16;
	let mut live = k;
	let mut res = Z16;
	if !any(&live) { return res; }
	x3 = b10_r4al136r0_p(l, lid0, live, arg4, arg0, x1i);
	let t0 = addrs_w(x3, live);
	let t1 = ix_on(live, x1i);
	let t2 = ld_u32(arg0.wrapping_add(84u64 as usize) as *const u8, t1, 136);
	let t3 = sx64(t2);
	let t4 = x3 + t3;
	let t5 = b11_lal136r0l_p(l, lid0, live, x3, arg0, x1i, x2);
	let t6: R<8> = R(core::array::from_fn(|r| vmulq_u32(t5[r], vdupq_n_u32(24))));
	let t7: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t5[r], vdupq_n_u32(24))));
	let t8 = cat_w(lo(t6), lo(t7));
	res = t4 + t8;
	return res;
}

/// `tape_next`.
#[inline(always)]
unsafe fn b3_r4sl_p(l: &Launch, lid0: u32, k: R<8>, arg4: *const u8, x1: *const u8, x2: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0 = b10_r4s_p(l, lid0, live, arg4, x1);
	res = b12_ssl_p(l, lid0, live, t0, x1, x2);
	return res;
}

/// `tape_next`.
#[inline(always)]
unsafe fn b3_r4al136r0l_p(l: &Launch, lid0: u32, k: R<8>, arg4: *const u8, arg0: *const u8, x1i: R<8>, x2: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0 = b10_r4al136r0_p(l, lid0, live, arg4, arg0, x1i);
	res = b12_lal136r0l_p(l, lid0, live, t0, arg0, x1i, x2);
	return res;
}

/// `tape_siblings_end`.
#[inline(always)]
unsafe fn b4_r4sl_p(l: &Launch, lid0: u32, k: R<8>, arg4: *const u8, x1: *const u8, x2: R<8>) -> R<8> {
	let mut x3 = Z8;
	let mut live = k;
	let mut res = Z8;
	x3 = b13_r4sl_p(l, lid0, live, arg4, x1, x2);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x3, t0);
	let mut t2 = Z8;
	let t3 = live & t1;
	let t4 = live & !t1;
	{
		let t5 = Z8;
		t2 = bsl_r(t3, t5, t2);
	}
	if any(&t4) {
		let t6: R<8>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let t8 = words8(x3);
			let mut t9 = [0u32; 32];
			let mut t10 = t7;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = splat(t8[j]);
				let t12 = b7_r4sl_p(l, lid0, splat(u32::MAX), arg4, x1, t11);
				t9[j] = vgetq_lane_u32::<0>(t12[0]);
			}
			t6 = regs8(t9);
		} else {
			t6 = b7_r4sl_p(l, lid0, t4, arg4, x1, x3);
		}
		t2 = bsl_r(t4, t6, t2);
	}
	res = t2;
	return res;
}

/// `tape_siblings_end`.
#[inline(always)]
unsafe fn b4_r4al136r0l_p(l: &Launch, lid0: u32, k: R<8>, arg4: *const u8, arg0: *const u8, x1i: R<8>, x2: R<8>) -> R<8> {
	let mut x3 = Z8;
	let mut live = k;
	let mut res = Z8;
	x3 = b13_r4al136r0l_p(l, lid0, live, arg4, arg0, x1i, x2);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x3, t0);
	let mut t2 = Z8;
	let t3 = live & t1;
	let t4 = live & !t1;
	{
		let t5 = Z8;
		t2 = bsl_r(t3, t5, t2);
	}
	if any(&t4) {
		let t6: R<8>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let t8 = words8(x1i);
			let t9 = words8(x3);
			let mut t10 = [0u32; 32];
			let mut t11 = t7;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = splat(t9[j]);
				let t13 = b7_r4sl_p(l, lid0, splat(u32::MAX), arg4, (arg0 as *const u8).wrapping_add((t8[j] as usize).wrapping_mul(136)), t12);
				t10[j] = vgetq_lane_u32::<0>(t13[0]);
			}
			t6 = regs8(t10);
		} else {
			t6 = b7_r4al136r0l_p(l, lid0, t4, arg4, arg0, x1i, x3);
		}
		t2 = bsl_r(t4, t6, t2);
	}
	res = t2;
	return res;
}

/// `tape_next_in`.
#[inline(always)]
unsafe fn b5_r4sll_p(l: &Launch, lid0: u32, k: R<8>, arg4: *const u8, x1: *const u8, x2: R<8>, x3: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0 = b10_r4s_p(l, lid0, live, arg4, x1);
	res = b14_ssll_p(l, lid0, live, t0, x1, x2, x3);
	return res;
}

/// `tape_next_in`.
#[inline(always)]
unsafe fn b5_r4al136r0ll_p(l: &Launch, lid0: u32, k: R<8>, arg4: *const u8, arg0: *const u8, x1i: R<8>, x2: R<8>, x3: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0 = b10_r4al136r0_p(l, lid0, live, arg4, arg0, x1i);
	res = b14_lal136r0ll_p(l, lid0, live, t0, arg0, x1i, x2, x3);
	return res;
}

/// `tape_flags`.
#[inline(always)]
unsafe fn b6_r4sl_p(l: &Launch, lid0: u32, k: R<8>, arg4: *const u8, x1: *const u8, x2: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = b2_r4sl_p(l, lid0, live, arg4, x1, x2);
	let t1 = t0 + splat64(4u64);
	res = lda_u8(t1, live);
	return res;
}

/// `tape_flags`.
#[inline(always)]
unsafe fn b6_r4al136r0l_p(l: &Launch, lid0: u32, k: R<8>, arg4: *const u8, arg0: *const u8, x1i: R<8>, x2: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = b2_r4al136r0l_p(l, lid0, live, arg4, arg0, x1i, x2);
	let t1 = t0 + splat64(4u64);
	res = lda_u8(t1, live);
	return res;
}

/// `tape_end_of`.
#[inline(always)]
unsafe fn b7_r4sl_p(l: &Launch, lid0: u32, k: R<8>, arg4: *const u8, x1: *const u8, x2: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0 = b10_r4s_p(l, lid0, live, arg4, x1);
	res = b15_ssl_p(l, lid0, live, t0, x1, x2);
	return res;
}

/// `tape_end_of`.
#[inline(always)]
unsafe fn b7_r4al136r0l_p(l: &Launch, lid0: u32, k: R<8>, arg4: *const u8, arg0: *const u8, x1i: R<8>, x2: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0 = b10_r4al136r0_p(l, lid0, live, arg4, arg0, x1i);
	res = b15_lal136r0l_p(l, lid0, live, t0, arg0, x1i, x2);
	return res;
}

/// `tape_first_child`.
#[inline(always)]
unsafe fn b8_r4sl_p(l: &Launch, lid0: u32, k: R<8>, arg4: *const u8, x1: *const u8, x2: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0 = b10_r4s_p(l, lid0, live, arg4, x1);
	res = b16_ssl_p(l, lid0, live, t0, x1, x2);
	return res;
}

/// `tape_first_child`.
#[inline(always)]
unsafe fn b8_r4al136r0l_p(l: &Launch, lid0: u32, k: R<8>, arg4: *const u8, arg0: *const u8, x1i: R<8>, x2: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0 = b10_r4al136r0_p(l, lid0, live, arg4, arg0, x1i);
	res = b16_lal136r0l_p(l, lid0, live, t0, arg0, x1i, x2);
	return res;
}

/// `tape_size`.
#[inline(always)]
unsafe fn b9_r4sl_p(l: &Launch, lid0: u32, k: R<8>, arg4: *const u8, x1: *const u8, x2: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0 = b10_r4s_p(l, lid0, live, arg4, x1);
	let t1: R<8>;
	let t2 = bits(&live);
	let t3 = words8(x2);
	let mut t4 = [0u32; 32];
	let mut t5 = t2;
	while t5 != 0 {
		let j = t5.trailing_zeros() as usize;
		t5 &= t5 - 1;
		let t6 = b17_sss_f(l, lid0, t0, x1, t3[j]);
		t4[j] = vgetq_lane_u32::<0>(t6[0]);
	}
	t1 = regs8(t4);
	res = t1;
	return res;
}

/// `tape_size`.
#[inline(always)]
unsafe fn b9_r4al136r0l_p(l: &Launch, lid0: u32, k: R<8>, arg4: *const u8, arg0: *const u8, x1i: R<8>, x2: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0 = b10_r4al136r0_p(l, lid0, live, arg4, arg0, x1i);
	let t1: R<8>;
	let t2 = bits(&live);
	let t3 = words16(t0);
	let t4 = words8(x1i);
	let t5 = words8(x2);
	let mut t6 = [0u32; 32];
	let mut t7 = t2;
	while t7 != 0 {
		let j = t7.trailing_zeros() as usize;
		t7 &= t7 - 1;
		let t8 = b17_sss_f(l, lid0, ((t3[32 + j] as u64) << 32 | t3[j] as u64) as usize as *const u8, (arg0 as *const u8).wrapping_add((t4[j] as usize).wrapping_mul(136)), t5[j]);
		t6[j] = vgetq_lane_u32::<0>(t8[0]);
	}
	t1 = regs8(t6);
	res = t1;
	return res;
}

/// `tape_doc`.
#[inline(always)]
unsafe fn b10_r4s_p(l: &Launch, lid0: u32, k: R<8>, arg4: *const u8, x1: *const u8) -> *const u8 {
    let a0: u32 = (x1.wrapping_add(124usize) as *const u32).read_unaligned();
    let a1: u32 = (x1 as *const u32).read_unaligned();
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	res = arg4.wrapping_add(((((a0 as u64).wrapping_shl(32u64 as u32) | (a1 as u64)) as i64) as u64) as usize);
	return res;
}

/// `tape_doc`.
#[inline(always)]
unsafe fn b10_r4al136r0_p(l: &Launch, lid0: u32, k: R<8>, arg4: *const u8, arg0: *const u8, x1i: R<8>) -> R<16> {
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
	res = splat64(arg4 as usize as u64) + t9;
	return res;
}

/// `tape_number`.
#[inline(always)]
unsafe fn b11_lsl_p(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: *const u8, x2: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	res = b18_lsl_p(l, lid0, live, x0, x1, x2);
	return res;
}

/// `tape_number`.
#[inline(always)]
unsafe fn b11_lal136r0l_p(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, arg0: *const u8, x1i: R<8>, x2: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	res = b18_lal136r0l_p(l, lid0, live, x0, arg0, x1i, x2);
	return res;
}

/// `clif_tape_next`.
#[inline(always)]
unsafe fn b12_ssl_p(l: &Launch, lid0: u32, k: R<8>, x0: *const u8, x1: *const u8, x2: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	res = b19_ssl_p(l, lid0, live, x0, x1, x2);
	return res;
}

/// `clif_tape_next`.
#[inline(always)]
unsafe fn b12_lal136r0l_p(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, arg0: *const u8, x1i: R<8>, x2: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	res = b19_lal136r0l_p(l, lid0, live, x0, arg0, x1i, x2);
	return res;
}

/// `tape_parent`.
#[inline(always)]
unsafe fn b13_r4sl_p(l: &Launch, lid0: u32, k: R<8>, arg4: *const u8, x1: *const u8, x2: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0 = b10_r4s_p(l, lid0, live, arg4, x1);
	res = b20_ssl_p(l, lid0, live, t0, x1, x2);
	return res;
}

/// `tape_parent`.
#[inline(always)]
unsafe fn b13_r4al136r0l_p(l: &Launch, lid0: u32, k: R<8>, arg4: *const u8, arg0: *const u8, x1i: R<8>, x2: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0 = b10_r4al136r0_p(l, lid0, live, arg4, arg0, x1i);
	res = b20_lal136r0l_p(l, lid0, live, t0, arg0, x1i, x2);
	return res;
}

/// `clif_tape_next_in`.
#[inline(always)]
unsafe fn b14_ssll_p(l: &Launch, lid0: u32, k: R<8>, x0: *const u8, x1: *const u8, x2: R<8>, x3: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	res = b21_ssll_p(l, lid0, live, x0, x1, x2, x3);
	return res;
}

/// `clif_tape_next_in`.
#[inline(always)]
unsafe fn b14_lal136r0ll_p(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, arg0: *const u8, x1i: R<8>, x2: R<8>, x3: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	res = b21_lal136r0ll_p(l, lid0, live, x0, arg0, x1i, x2, x3);
	return res;
}

/// `clif_tape_end_of`.
#[inline(always)]
unsafe fn b15_ssl_p(l: &Launch, lid0: u32, k: R<8>, x0: *const u8, x1: *const u8, x2: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	res = b22_ssl_p(l, lid0, live, x0, x1, x2);
	return res;
}

/// `clif_tape_end_of`.
#[inline(always)]
unsafe fn b15_lal136r0l_p(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, arg0: *const u8, x1i: R<8>, x2: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	res = b22_lal136r0l_p(l, lid0, live, x0, arg0, x1i, x2);
	return res;
}

/// `clif_tape_first_child`.
#[inline(always)]
unsafe fn b16_ssl_p(l: &Launch, lid0: u32, k: R<8>, x0: *const u8, x1: *const u8, x2: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	res = b23_ssl_p(l, lid0, live, x0, x1, x2);
	return res;
}

/// `clif_tape_first_child`.
#[inline(always)]
unsafe fn b16_lal136r0l_p(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, arg0: *const u8, x1i: R<8>, x2: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	res = b23_lal136r0l_p(l, lid0, live, x0, arg0, x1i, x2);
	return res;
}

/// `clif_tape_size`.
#[inline(always)]
unsafe fn b17_sss_f(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32) -> R<8> {
	let mut live = splat(u32::MAX);
	let mut res = Z8;
	res = b24_sss_f(l, lid0, x0, x1, x2);
	return res;
}

/// `clif_tape_number`.
#[inline(always)]
unsafe fn b18_lsl_p(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: *const u8, x2: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	res = b25_lsl_p(l, lid0, live, x0, x1, x2);
	return res;
}

/// `clif_tape_number`.
#[inline(always)]
unsafe fn b18_lal136r0l_p(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, arg0: *const u8, x1i: R<8>, x2: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	res = b25_lal136r0l_p(l, lid0, live, x0, arg0, x1i, x2);
	return res;
}

/// `clif_f16_next`.
#[inline(always)]
unsafe fn b19_ssl_p(l: &Launch, lid0: u32, k: R<8>, x0: *const u8, x1: *const u8, x2: R<8>) -> R<8> {
	let mut x3 = Z8;
	let mut live = k;
	let mut res = Z8;
	x3 = b26_ssl_p(l, lid0, live, x0, x1, x2);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x3, t0);
	let mut t2 = Z8;
	let t3 = live & t1;
	let t4 = live & !t1;
	{
		t2 = bsl_r(t3, t0, t2);
	}
	if any(&t4) {
		let t5 = b22_ssl_p(l, lid0, t4, x0, x1, x3);
		let t6: R<8>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let t8 = words8(x2);
			let t9 = words8(t5);
			let mut t10 = [0u32; 32];
			let mut t11 = t7;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = b21_ssss_f(l, lid0, x0, x1, t8[j], t9[j]);
				t10[j] = vgetq_lane_u32::<0>(t12[0]);
			}
			t6 = regs8(t10);
		} else {
			t6 = b21_ssll_p(l, lid0, t4, x0, x1, x2, t5);
		}
		t2 = bsl_r(t4, t6, t2);
	}
	res = t2;
	return res;
}

/// `clif_f16_next`.
#[inline(always)]
unsafe fn b19_lal136r0l_p(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, arg0: *const u8, x1i: R<8>, x2: R<8>) -> R<8> {
	let mut x3 = Z8;
	let mut live = k;
	let mut res = Z8;
	x3 = b26_lal136r0l_p(l, lid0, live, x0, arg0, x1i, x2);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x3, t0);
	let mut t2 = Z8;
	let t3 = live & t1;
	let t4 = live & !t1;
	{
		t2 = bsl_r(t3, t0, t2);
	}
	if any(&t4) {
		let t5 = b22_lal136r0l_p(l, lid0, t4, x0, arg0, x1i, x3);
		let t6: R<8>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let t8 = words16(x0);
			let t9 = words8(x1i);
			let t10 = words8(x2);
			let t11 = words8(t5);
			let mut t12 = [0u32; 32];
			let mut t13 = t7;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = b21_ssss_f(l, lid0, ((t8[32 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, (arg0 as *const u8).wrapping_add((t9[j] as usize).wrapping_mul(136)), t10[j], t11[j]);
				t12[j] = vgetq_lane_u32::<0>(t14[0]);
			}
			t6 = regs8(t12);
		} else {
			t6 = b21_lal136r0ll_p(l, lid0, t4, x0, arg0, x1i, x2, t5);
		}
		t2 = bsl_r(t4, t6, t2);
	}
	res = t2;
	return res;
}

/// `clif_tape_parent`.
#[inline(always)]
unsafe fn b20_ssl_p(l: &Launch, lid0: u32, k: R<8>, x0: *const u8, x1: *const u8, x2: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	res = b26_ssl_p(l, lid0, live, x0, x1, x2);
	return res;
}

/// `clif_tape_parent`.
#[inline(always)]
unsafe fn b20_lal136r0l_p(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, arg0: *const u8, x1i: R<8>, x2: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	res = b26_lal136r0l_p(l, lid0, live, x0, arg0, x1i, x2);
	return res;
}

/// `clif_f16_next_in`.
#[inline(always)]
unsafe fn b21_ssss_f(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32) -> R<8> {
	let mut x4 = Z8;
	let mut live = splat(u32::MAX);
	let mut res = Z8;
	x4 = b22_sss_f(l, lid0, x0, x1, x2);
	let t0 = splat(x3);
	let t1 = clt_r(x4, t0);
	let mut t2 = Z8;
	let t3 = !t1;
	{
		t2 = bsl_r(t1, x4, t2);
	}
	{
		let t4 = splat(4294967295u32);
		t2 = bsl_r(t3, t4, t2);
	}
	res = t2;
	return res;
}

/// `clif_f16_next_in`.
#[inline(always)]
unsafe fn b21_ssll_p(l: &Launch, lid0: u32, k: R<8>, x0: *const u8, x1: *const u8, x2: R<8>, x3: R<8>) -> R<8> {
	let mut x4 = Z8;
	let mut live = k;
	let mut res = Z8;
	x4 = b22_ssl_p(l, lid0, live, x0, x1, x2);
	let t0 = clt_r(x4, x3);
	let mut t1 = Z8;
	let t2 = live & t0;
	let t3 = live & !t0;
	{
		t1 = bsl_r(t2, x4, t1);
	}
	{
		let t4 = splat(4294967295u32);
		t1 = bsl_r(t3, t4, t1);
	}
	res = t1;
	return res;
}

/// `clif_f16_next_in`.
#[inline(always)]
unsafe fn b21_lal136r0ll_p(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, arg0: *const u8, x1i: R<8>, x2: R<8>, x3: R<8>) -> R<8> {
	let mut x4 = Z8;
	let mut live = k;
	let mut res = Z8;
	x4 = b22_lal136r0l_p(l, lid0, live, x0, arg0, x1i, x2);
	let t0 = clt_r(x4, x3);
	let mut t1 = Z8;
	let t2 = live & t0;
	let t3 = live & !t0;
	{
		t1 = bsl_r(t2, x4, t1);
	}
	{
		let t4 = splat(4294967295u32);
		t1 = bsl_r(t3, t4, t1);
	}
	res = t1;
	return res;
}

/// `clif_f16_end_of`.
#[inline(always)]
unsafe fn b22_sss_f(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32) -> R<8> {
	let mut live = splat(u32::MAX);
	let mut res = Z8;
	let t0 = b24_sss_f(l, lid0, x0, x1, x2);
	res = b27_sssl_f(l, lid0, x0, x1, x2, t0);
	return res;
}

/// `clif_f16_end_of`.
#[inline(always)]
unsafe fn b22_ssl_p(l: &Launch, lid0: u32, k: R<8>, x0: *const u8, x1: *const u8, x2: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0 = b24_ssl_p(l, lid0, live, x0, x1, x2);
	res = b27_ssll_p(l, lid0, live, x0, x1, x2, t0);
	return res;
}

/// `clif_f16_end_of`.
#[inline(always)]
unsafe fn b22_lal136r0l_p(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, arg0: *const u8, x1i: R<8>, x2: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0 = b24_lal136r0l_p(l, lid0, live, x0, arg0, x1i, x2);
	res = b27_lal136r0ll_p(l, lid0, live, x0, arg0, x1i, x2, t0);
	return res;
}

/// `clif_f16_first_child`.
#[inline(always)]
unsafe fn b23_ssl_p(l: &Launch, lid0: u32, k: R<8>, x0: *const u8, x1: *const u8, x2: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0 = b24_ssl_p(l, lid0, live, x0, x1, x2);
	let t1 = splat(1u32);
	let t2 = cgt_r(t0, t1);
	let mut t3 = Z8;
	let t4 = live & t2;
	let t5 = live & !t2;
	{
		let t6 = x2 + t1;
		t3 = bsl_r(t4, t6, t3);
	}
	{
		let t7 = splat(4294967295u32);
		t3 = bsl_r(t5, t7, t3);
	}
	res = t3;
	return res;
}

/// `clif_f16_first_child`.
#[inline(always)]
unsafe fn b23_lal136r0l_p(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, arg0: *const u8, x1i: R<8>, x2: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0 = b24_lal136r0l_p(l, lid0, live, x0, arg0, x1i, x2);
	let t1 = splat(1u32);
	let t2 = cgt_r(t0, t1);
	let mut t3 = Z8;
	let t4 = live & t2;
	let t5 = live & !t2;
	{
		let t6 = x2 + t1;
		t3 = bsl_r(t4, t6, t3);
	}
	{
		let t7 = splat(4294967295u32);
		t3 = bsl_r(t5, t7, t3);
	}
	res = t3;
	return res;
}

/// `clif_f16_size`.
#[inline(always)]
unsafe fn b24_sss_f(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32) -> R<8> {
	let mut x3 = Z16;
	let mut live = splat(u32::MAX);
	let mut res = Z8;
	x3 = b28_sss_f(l, lid0, x0, x1, x2);
	let t0 = splat(1u32);
	let t1 = lo(x3) & t0;
	let t2 = ne64(cat_w(t1, Z8), splat64(0u64));
	let mut t3 = Z8;
	let t4 = !t2;
	{
		t3 = bsl_r(t2, t0, t3);
	}
	if any(&t4) {
		let t5 = shr64(x3, 1u64 as u32);
		let t6: R<8> = lo(t5);
		let t7: R<8>;
		let t8 = bits(&t4);
		if t8.count_ones() <= 2 {
			let t9 = words8(t6);
			let mut t10 = [0u32; 32];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = b29_ss_f(l, lid0, t9[j], 1u32);
				t10[j] = t12;
			}
			t7 = regs8(t10);
		} else {
			t7 = b29_ls_p(l, lid0, t4, t6, 1u32);
		}
		t3 = bsl_r(t4, t7, t3);
	}
	res = t3;
	return res;
}

/// `clif_f16_size`.
#[inline(always)]
unsafe fn b24_ssl_p(l: &Launch, lid0: u32, k: R<8>, x0: *const u8, x1: *const u8, x2: R<8>) -> R<8> {
	let mut x3 = Z16;
	let mut live = k;
	let mut res = Z8;
	x3 = b28_ssl_p(l, lid0, live, x0, x1, x2);
	let t0 = splat(1u32);
	let t1 = lo(x3) & t0;
	let t2 = ne64(cat_w(t1, Z8), splat64(0u64));
	let mut t3 = Z8;
	let t4 = live & t2;
	let t5 = live & !t2;
	{
		t3 = bsl_r(t4, t0, t3);
	}
	if any(&t5) {
		let t6 = shr64(x3, 1u64 as u32);
		let t7: R<8> = lo(t6);
		let t8: R<8>;
		let t9 = bits(&t5);
		if t9.count_ones() <= 2 {
			let t10 = words8(t7);
			let mut t11 = [0u32; 32];
			let mut t12 = t9;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = b29_ss_f(l, lid0, t10[j], 1u32);
				t11[j] = t13;
			}
			t8 = regs8(t11);
		} else {
			t8 = b29_ls_p(l, lid0, t5, t7, 1u32);
		}
		t3 = bsl_r(t5, t8, t3);
	}
	res = t3;
	return res;
}

/// `clif_f16_size`.
#[inline(always)]
unsafe fn b24_lal136r0l_p(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, arg0: *const u8, x1i: R<8>, x2: R<8>) -> R<8> {
	let mut x3 = Z16;
	let mut live = k;
	let mut res = Z8;
	x3 = b28_lal136r0l_p(l, lid0, live, x0, arg0, x1i, x2);
	let t0 = splat(1u32);
	let t1 = lo(x3) & t0;
	let t2 = ne64(cat_w(t1, Z8), splat64(0u64));
	let mut t3 = Z8;
	let t4 = live & t2;
	let t5 = live & !t2;
	{
		t3 = bsl_r(t4, t0, t3);
	}
	if any(&t5) {
		let t6 = shr64(x3, 1u64 as u32);
		let t7: R<8> = lo(t6);
		let t8: R<8>;
		let t9 = bits(&t5);
		if t9.count_ones() <= 2 {
			let t10 = words8(t7);
			let mut t11 = [0u32; 32];
			let mut t12 = t9;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = b29_ss_f(l, lid0, t10[j], 1u32);
				t11[j] = t13;
			}
			t8 = regs8(t11);
		} else {
			t8 = b29_ls_p(l, lid0, t5, t7, 1u32);
		}
		t3 = bsl_r(t5, t8, t3);
	}
	res = t3;
	return res;
}

/// `clif_f16_number`.
#[inline(always)]
unsafe fn b25_lsl_p(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: *const u8, x2: R<8>) -> R<8> {
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [Z8; 2];
	let mut live = k;
	let mut res = Z8;
	let t0: R<8> = R(core::array::from_fn(|r| vshlq_u32(x2[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
	let t1 = b31_lssl_p(l, lid0, live, x0, x1, 0u32, t0);
	let t2 = splat(1023u32);
	let t3 = x2 & t2;
	let t4 = b30_lslls_p(l, lid0, live, x0, x1, t1, t3, 1u32);
	x3 = lo(t4);
	x4 = b32_lss_p(l, lid0, live, x0, x1, 76u32);
	let t5 = splat(x4);
	let t6 = clt_r(x3, t5);
	let t7 = live & t6;
	{
		res = bsl_r(t7, x3, res);
		live = live & !t7;
	}
	if any(&live) {
		let t8: R<16>;
		let t9 = bits(&live);
		let t10 = words16(x0);
		let t11 = words8(x2);
		let mut t12 = [0u32; 64];
		let mut t13 = t9;
		while t13 != 0 {
			let j = t13.trailing_zeros() as usize;
			t13 &= t13 - 1;
			let t14 = splat64((((t10[32 + j] as u64) << 32 | t10[j] as u64) as usize as *const u8) as usize as u64);
			let t15 = splat(t11[j]);
			let t16 = b33_lssl_p(l, lid0, splat(u32::MAX), t14, x1, 0u32, t15);
			t12[j] = vgetq_lane_u32::<0>(t16[0]);
			t12[32 + j] = vgetq_lane_u32::<0>(t16[8]);
		}
		t8 = regs16(t12);
		x5 = lo(t8);
		let t17 = splat(x4);
		let t18 = x3 - t17;
		let t19 = b32_lss_p(l, lid0, live, x0, x1, 80u32);
		let t20 = splat(t19);
		let t21 = t18 * t20;
		let t22 = splat(x4);
		let t23 = t22 + t21;
		let t24 = t23 + x5;
		res = bsl_r(live, t24, res);
		live = live & !live;
	}
	res
}

/// `clif_f16_number`.
#[inline(always)]
unsafe fn b25_lal136r0l_p(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, arg0: *const u8, x1i: R<8>, x2: R<8>) -> R<8> {
	let [mut x3, mut x4, mut x5] = [Z8; 3];
	let mut live = k;
	let mut res = Z8;
	let t0: R<8> = R(core::array::from_fn(|r| vshlq_u32(x2[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
	let t1 = b31_lal136r0sl_p(l, lid0, live, x0, arg0, x1i, 0u32, t0);
	let t2 = splat(1023u32);
	let t3 = x2 & t2;
	let t4 = b30_lal136r0lls_p(l, lid0, live, x0, arg0, x1i, t1, t3, 1u32);
	x3 = lo(t4);
	x4 = b32_lal136r0s_p(l, lid0, live, x0, arg0, x1i, 76u32);
	let t5 = clt_r(x3, x4);
	let t6 = live & t5;
	{
		res = bsl_r(t6, x3, res);
		live = live & !t6;
	}
	if any(&live) {
		let t7: R<16>;
		let t8 = bits(&live);
		let t9 = words16(x0);
		let t10 = words8(x1i);
		let t11 = words8(x2);
		let mut t12 = [0u32; 64];
		let mut t13 = t8;
		while t13 != 0 {
			let j = t13.trailing_zeros() as usize;
			t13 &= t13 - 1;
			let t14 = splat64((((t9[32 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8) as usize as u64);
			let t15 = splat(t11[j]);
			let t16 = b33_lssl_p(l, lid0, splat(u32::MAX), t14, (arg0 as *const u8).wrapping_add((t10[j] as usize).wrapping_mul(136)), 0u32, t15);
			t12[j] = vgetq_lane_u32::<0>(t16[0]);
			t12[32 + j] = vgetq_lane_u32::<0>(t16[8]);
		}
		t7 = regs16(t12);
		x5 = lo(t7);
		let t17 = x3 - x4;
		let t18 = b32_lal136r0s_p(l, lid0, live, x0, arg0, x1i, 80u32);
		let t19 = t17 * t18;
		let t20 = x4 + t19;
		let t21 = t20 + x5;
		res = bsl_r(live, t21, res);
		live = live & !live;
	}
	res
}

/// `clif_f16_parent`.
#[inline(always)]
unsafe fn b26_ssl_p(l: &Launch, lid0: u32, k: R<8>, x0: *const u8, x1: *const u8, x2: R<8>) -> R<8> {
	let mut x3 = Z16;
	let mut live = k;
	let mut res = Z8;
	x3 = b34_ssl_p(l, lid0, live, x0, x1, x2);
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = x3 & splat64(1u64.wrapping_shl(32u64 as u32));
		let t2 = ne64(t1, splat64(0u64));
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3: R<8> = lo(x3);
		let t4 = b34_ssl_p(l, lid0, t0, x0, x1, t3);
		x3 = bsl_w(t0, t4, x3);
	}
	res = lo(x3);
	return res;
}

/// `clif_f16_parent`.
#[inline(always)]
unsafe fn b26_lal136r0l_p(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, arg0: *const u8, x1i: R<8>, x2: R<8>) -> R<8> {
	let mut x3 = Z16;
	let mut live = k;
	let mut res = Z8;
	x3 = b34_lal136r0l_p(l, lid0, live, x0, arg0, x1i, x2);
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = x3 & splat64(1u64.wrapping_shl(32u64 as u32));
		let t2 = ne64(t1, splat64(0u64));
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3: R<8> = lo(x3);
		let t4 = b34_lal136r0l_p(l, lid0, t0, x0, arg0, x1i, t3);
		x3 = bsl_w(t0, t4, x3);
	}
	res = lo(x3);
	return res;
}

/// `clif_t_hop`.
#[inline(always)]
unsafe fn b27_sssl_f(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: R<8>) -> R<8> {
	let mut live = splat(u32::MAX);
	let mut res = Z8;
	let t0 = splat(x2);
	let t1 = t0 + x3;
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
unsafe fn b27_ssll_p(l: &Launch, lid0: u32, k: R<8>, x0: *const u8, x1: *const u8, x2: R<8>, x3: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = x2 + x3;
	let t1 = splat(1u32);
	let t2 = x2 + t1;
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
	let t7 = x2 + t1;
	res = b35_ll_p(l, lid0, live, t6, t7);
	return res;
}

/// `clif_t_hop`.
#[inline(always)]
unsafe fn b27_lal136r0ll_p(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, arg0: *const u8, x1i: R<8>, x2: R<8>, x3: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = x2 + x3;
	let t1 = splat(1u32);
	let t2 = x2 + t1;
	let t3 = b35_ll_p(l, lid0, live, t0, t2);
	let mut t4: bool = 16u32 != 0u32;
	if t4 {
		t4 = 4u32 == 12u32;
	}
	let t5: R<8>;
	if t4 {
		t5 = splat(16u32);
	} else {
		let t6 = ix_on(live, x1i);
		t5 = ld_u32(arg0.wrapping_add((4u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize) as *const u8, t6, 136);
	}
	let t7 = b36_ll_p(l, lid0, live, t3, t5);
	let t8 = x2 + t1;
	res = b35_ll_p(l, lid0, live, t7, t8);
	return res;
}

/// `clif_f16_slot`.
#[inline(always)]
unsafe fn b28_sss_f(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32) -> R<16> {
	let mut live = splat(u32::MAX);
	let mut res = Z16;
	let t0 = splat64(x0 as usize as u64);
	let t1 = splat(x2);
	res = b37_lssl_p(l, lid0, splat(u32::MAX), t0, x1, 0u32, t1);
	return res;
}

/// `clif_f16_slot`.
#[inline(always)]
unsafe fn b28_ssl_p(l: &Launch, lid0: u32, k: R<8>, x0: *const u8, x1: *const u8, x2: R<8>) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	let t0 = splat64(x0 as usize as u64);
	res = b37_lssl_p(l, lid0, live, t0, x1, 0u32, x2);
	return res;
}

/// `clif_f16_slot`.
#[inline(always)]
unsafe fn b28_lal136r0l_p(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, arg0: *const u8, x1i: R<8>, x2: R<8>) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	res = b37_lal136r0sl_p(l, lid0, live, x0, arg0, x1i, 0u32, x2);
	return res;
}

/// `ukl_max`.
#[inline(always)]
unsafe fn b29_ss_f(l: &Launch, lid0: u32, x0: u32, x1: u32) -> u32 {
	let mut live = splat(u32::MAX);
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
unsafe fn b29_ls_p(l: &Launch, lid0: u32, k: R<8>, x0: R<8>, x1: u32) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0 = splat(x1);
	let t1 = clt_r(x0, t0);
	let mut t2 = Z8;
	let t3 = live & t1;
	let t4 = live & !t1;
	{
		let t5 = splat(x1);
		t2 = bsl_r(t3, t5, t2);
	}
	{
		t2 = bsl_r(t4, x0, t2);
	}
	res = t2;
	return res;
}

/// `clif_f16_ld`.
#[inline(always)]
unsafe fn b30_lssls_p(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: *const u8, x2: u32, x3: R<8>, x4: u32) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	res = b38_lsls_p(l, lid0, live, x0, x2, x3, x4);
	return res;
}

/// `clif_f16_ld`.
#[inline(always)]
unsafe fn b30_lslls_p(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: *const u8, x2: R<8>, x3: R<8>, x4: u32) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	res = b38_llls_p(l, lid0, live, x0, x2, x3, x4);
	return res;
}

/// `clif_f16_ld`.
#[inline(always)]
unsafe fn b30_lal136r0lls_p(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, arg0: *const u8, x1i: R<8>, x2: R<8>, x3: R<8>, x4: u32) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	res = b38_llls_p(l, lid0, live, x0, x2, x3, x4);
	return res;
}

/// `clif_f16_column`.
#[inline(always)]
unsafe fn b31_lssl_p(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: *const u8, x2: u32, x3: R<8>) -> R<8> {
	let [mut x4, mut x5] = [Z8; 2];
	let mut live = k;
	let mut res = Z8;
	let t0 = b32_lss_p(l, lid0, live, x0, x1, 40u32);
	let t1 = splat(t0);
	let t2 = x3 * t1;
	let t3 = b39_lss_p(l, lid0, live, x0, x1, 0u32);
	let t4 = splat(t3);
	x4 = t2 + t4;
	if ((x2) == (0u32)) {
		res = x4;
		return res;
	}
	let t5 = b32_lss_p(l, lid0, live, x0, x1, 4u32);
	let t6: R<8> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vdupq_n_s32((10u32 & 31) as i32))));
	let t7 = splat(t5);
	let t8 = t7 - t6;
	x5 = b36_ls_p(l, lid0, live, t8, 1024u32);
	let t9 = b39_lss_p(l, lid0, live, x0, x1, x2);
	let t10 = splat(t9);
	let t11 = x5 * t10;
	res = x4 + t11;
	return res;
}

/// `clif_f16_column`.
#[inline(always)]
unsafe fn b31_lal136r0sl_p(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, arg0: *const u8, x1i: R<8>, x2: u32, x3: R<8>) -> R<8> {
	let [mut x4, mut x5] = [Z8; 2];
	let mut live = k;
	let mut res = Z8;
	let t0 = b32_lal136r0s_p(l, lid0, live, x0, arg0, x1i, 40u32);
	let t1 = x3 * t0;
	let t2 = b39_lal136r0s_p(l, lid0, live, x0, arg0, x1i, 0u32);
	x4 = t1 + t2;
	if ((x2) == (0u32)) {
		res = x4;
		return res;
	}
	let t3 = b32_lal136r0s_p(l, lid0, live, x0, arg0, x1i, 4u32);
	let t4: R<8> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vdupq_n_s32((10u32 & 31) as i32))));
	let t5 = t3 - t4;
	x5 = b36_ls_p(l, lid0, live, t5, 1024u32);
	let t6 = b39_lal136r0s_p(l, lid0, live, x0, arg0, x1i, x2);
	let t7 = x5 * t6;
	res = x4 + t7;
	return res;
}

/// `clif_f16_view`.
#[inline(always)]
unsafe fn b32_lss_p(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: *const u8, x2: u32) -> u32 {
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
unsafe fn b32_lal136r0s_p(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, arg0: *const u8, x1i: R<8>, x2: u32) -> R<8> {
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

/// `clif_f16_side`.
#[inline(always)]
unsafe fn b33_lssl_p(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: *const u8, x2: u32, x3: R<8>) -> R<16> {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x9: u32 = 0;
	let mut x16: u64 = 0;
	let mut x24: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x18, mut x19, mut x23, mut x25, mut x26] = [Z8; 14];
	let [mut x17, mut x20, mut x21, mut x22] = [Z16; 4];
	let mut live = k;
	let mut res = Z16;
	x4 = b32_lss_p(l, lid0, live, x0, x1, 44u32.wrapping_add(4u32.wrapping_mul(x2)));
	x5 = b32_lss_p(l, lid0, live, x0, x1, 60u32.wrapping_add(4u32.wrapping_mul(x2)));
	x6 = R(core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
	let t0 = splat(4u32);
	let t1 = x6 * t0;
	let t2 = b30_lssls_p(l, lid0, live, x0, x1, x5, t1, 4u32);
	x7 = lo(t2);
	let t3 = x6 * t0;
	let t4 = t3 + t0;
	let t5 = b30_lssls_p(l, lid0, live, x0, x1, x5, t4, 4u32);
	x8 = lo(t5);
	let t6 = b32_lss_p(l, lid0, live, x0, x1, 4u32);
	x9 = t6.wrapping_add(255u32).wrapping_shr(8u32 as u32);
	let t7 = x6 * t0;
	let t8 = splat(x9);
	let t9 = t8 - t7;
	x10 = b1_sl_p(l, lid0, live, 4u32, t9);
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
		let t22 = b36_ll_p(l, lid0, t16, t21, x8);
		let t23 = b30_lssls_p(l, lid0, t16, x0, x1, x4, t22, 2u32);
		let t24: R<8> = lo(t23);
		t14 = bsl_r(t16, t24, t14);
	}
	x12 = t14;
	let t25 = splat(2u32);
	let t26 = t25 * x11;
	let t27 = x7 + t26;
	let t28 = b36_ll_p(l, lid0, live, t27, x8);
	let t29 = b30_lssls_p(l, lid0, live, x0, x1, x4, t28, 2u32);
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
		let t36 = b36_ll_p(l, lid0, t33, t35, x8);
		x20 = b30_lssls_p(l, lid0, t33, x0, x1, x4, t36, 8u32);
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
		let t56 = b41_l_p(l, lid0, t33, t48);
		let t57 = x18 + t56;
		x18 = bsl_r(t33, t57, x18);
		let t58 = t33 & live;
		x19 = x19 + t46;
	}
	x12 = x18;
	let t59 = b32_lss_p(l, lid0, live, x0, x1, 16u32);
	x24 = t59.wrapping_shr((4u32.wrapping_mul(x2).wrapping_add(16u32) & 31u32) as u32) & 15u32;
	let t60 = splat(1u32);
	let t61 = x10 - t60;
	let t62 = t25 * t61;
	let t63 = x7 + t62;
	let t64 = b36_ll_p(l, lid0, live, t63, x8);
	let t65 = b30_lssls_p(l, lid0, live, x0, x1, x4, t64, 2u32);
	x25 = lo(t65);
	let t66 = x14 + x25;
	let t67 = splat(x24);
	let t68 = x12 * t67;
	let t69 = t66 + t68;
	x26 = b36_ll_p(l, lid0, live, t69, x8);
	let t70 = b30_lssls_p(l, lid0, live, x0, x1, x4, x26, 8u32);
	let t71 = b42_s_p(l, lid0, live, x24);
	res = t70 & splat64(t71);
	return res;
}

/// `clif_f16_side`.
#[inline(always)]
unsafe fn b33_lal136r0sl_p(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, arg0: *const u8, x1i: R<8>, x2: u32, x3: R<8>) -> R<16> {
	let mut x16: u64 = 0;
	let [mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x18, mut x19, mut x23, mut x24, mut x25, mut x26] = [Z8; 18];
	let [mut x17, mut x20, mut x21, mut x22] = [Z16; 4];
	let mut live = k;
	let mut res = Z16;
	x4 = b32_lal136r0s_p(l, lid0, live, x0, arg0, x1i, 44u32.wrapping_add(4u32.wrapping_mul(x2)));
	x5 = b32_lal136r0s_p(l, lid0, live, x0, arg0, x1i, 60u32.wrapping_add(4u32.wrapping_mul(x2)));
	x6 = R(core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
	let t0 = splat(4u32);
	let t1 = x6 * t0;
	let t2 = b30_lal136r0lls_p(l, lid0, live, x0, arg0, x1i, x5, t1, 4u32);
	x7 = lo(t2);
	let t3 = x6 * t0;
	let t4 = t3 + t0;
	let t5 = b30_lal136r0lls_p(l, lid0, live, x0, arg0, x1i, x5, t4, 4u32);
	x8 = lo(t5);
	let t6 = b32_lal136r0s_p(l, lid0, live, x0, arg0, x1i, 4u32);
	let t7 = splat(255u32);
	let t8 = t6 + t7;
	x9 = R(core::array::from_fn(|r| vshlq_u32(t8[r], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))));
	let t9 = x6 * t0;
	let t10 = x9 - t9;
	x10 = b1_sl_p(l, lid0, live, 4u32, t10);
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
		let t23 = b36_ll_p(l, lid0, t17, t22, x8);
		let t24 = b30_lal136r0lls_p(l, lid0, t17, x0, arg0, x1i, x4, t23, 2u32);
		let t25: R<8> = lo(t24);
		t15 = bsl_r(t17, t25, t15);
	}
	x12 = t15;
	let t26 = splat(2u32);
	let t27 = t26 * x11;
	let t28 = x7 + t27;
	let t29 = b36_ll_p(l, lid0, live, t28, x8);
	let t30 = b30_lal136r0lls_p(l, lid0, live, x0, arg0, x1i, x4, t29, 2u32);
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
		let t36 = b36_ll_p(l, lid0, t33, t35, x8);
		x20 = b30_lal136r0lls_p(l, lid0, t33, x0, arg0, x1i, x4, t36, 8u32);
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
		let t56 = b41_l_p(l, lid0, t33, t48);
		let t57 = x18 + t56;
		x18 = bsl_r(t33, t57, x18);
		let t58 = t33 & live;
		x19 = x19 + t46;
	}
	x12 = x18;
	let t59 = b32_lal136r0s_p(l, lid0, live, x0, arg0, x1i, 16u32);
	let t60: R<8> = R(core::array::from_fn(|r| vshlq_u32(t59[r], vnegq_s32(vdupq_n_s32(((4u32.wrapping_mul(x2).wrapping_add(16u32) & 31u32) & 31) as i32)))));
	let t61 = splat(15u32);
	x24 = t60 & t61;
	let t62 = splat(1u32);
	let t63 = x10 - t62;
	let t64 = t26 * t63;
	let t65 = x7 + t64;
	let t66 = b36_ll_p(l, lid0, live, t65, x8);
	let t67 = b30_lal136r0lls_p(l, lid0, live, x0, arg0, x1i, x4, t66, 2u32);
	x25 = lo(t67);
	let t68 = x14 + x25;
	let t69 = x12 * x24;
	let t70 = t68 + t69;
	x26 = b36_ll_p(l, lid0, live, t70, x8);
	let t71 = b30_lal136r0lls_p(l, lid0, live, x0, arg0, x1i, x4, x26, 8u32);
	let t72 = b42_l_p(l, lid0, live, x24);
	res = t71 & t72;
	return res;
}

/// `clif_f16_parent_step`.
#[inline(always)]
unsafe fn b34_ssl_p(l: &Launch, lid0: u32, k: R<8>, x0: *const u8, x1: *const u8, x2: R<8>) -> R<16> {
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
		x4 = b28_ssl_p(l, lid0, live, x0, x1, x3);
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
unsafe fn b34_lal136r0l_p(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, arg0: *const u8, x1i: R<8>, x2: R<8>) -> R<16> {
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
		x4 = b28_lal136r0l_p(l, lid0, live, x0, arg0, x1i, x3);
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

/// `ukl_max`.
#[inline(always)]
unsafe fn b35_ls_f(l: &Launch, lid0: u32, x0: R<8>, x1: u32) -> R<8> {
	let mut live = splat(u32::MAX);
	let mut res = Z8;
	let t0 = splat(x1);
	let t1 = clt_r(x0, t0);
	let mut t2 = Z8;
	let t3 = !t1;
	{
		let t4 = splat(x1);
		t2 = bsl_r(t1, t4, t2);
	}
	{
		t2 = bsl_r(t3, x0, t2);
	}
	res = t2;
	return res;
}

/// `ukl_max`.
#[inline(always)]
unsafe fn b35_ll_p(l: &Launch, lid0: u32, k: R<8>, x0: R<8>, x1: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0 = clt_r(x0, x1);
	let mut t1 = Z8;
	let t2 = live & t0;
	let t3 = live & !t0;
	{
		t1 = bsl_r(t2, x1, t1);
	}
	{
		t1 = bsl_r(t3, x0, t1);
	}
	res = t1;
	return res;
}

/// `ukl_min`.
#[inline(always)]
unsafe fn b36_ls_p(l: &Launch, lid0: u32, k: R<8>, x0: R<8>, x1: u32) -> R<8> {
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

/// `ukl_min`.
#[inline(always)]
unsafe fn b36_ls_f(l: &Launch, lid0: u32, x0: R<8>, x1: u32) -> R<8> {
	let mut live = splat(u32::MAX);
	let mut res = Z8;
	let t0 = splat(x1);
	let t1 = clt_r(x0, t0);
	let mut t2 = Z8;
	let t3 = !t1;
	{
		t2 = bsl_r(t1, x0, t2);
	}
	{
		let t4 = splat(x1);
		t2 = bsl_r(t3, t4, t2);
	}
	res = t2;
	return res;
}

/// `ukl_min`.
#[inline(always)]
unsafe fn b36_ll_p(l: &Launch, lid0: u32, k: R<8>, x0: R<8>, x1: R<8>) -> R<8> {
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

/// `clif_f16_get`.
#[inline(always)]
unsafe fn b37_lssl_p(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: *const u8, x2: u32, x3: R<8>) -> R<16> {
	let mut x4: u32 = 0;
	let mut x6: u64 = 0;
	let mut x5 = Z8;
	let mut x7 = Z16;
	let mut live = k;
	let mut res = Z16;
	x4 = b43_lss_p(l, lid0, live, x0, x1, x2);
	let t0: R<8> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
	x5 = b31_lssl_p(l, lid0, live, x0, x1, 1u32.wrapping_add(x2), t0);
	x6 = b42_s_p(l, lid0, live, x4);
	let t1 = splat(1023u32);
	let t2 = x3 & t1;
	let t3 = splat(x4);
	let t4 = t2 * t3;
	let t5 = b30_lslls_p(l, lid0, live, x0, x1, x5, t4, 8u32);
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
				let t16 = splat64((((t12[32 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8) as usize as u64);
				let t17 = splat(t13[j]);
				let t18 = b33_lssl_p(l, lid0, splat(u32::MAX), t16, x1, x2.wrapping_add(1u32), t17);
				t14[j] = vgetq_lane_u32::<0>(t18[0]);
				t14[32 + j] = vgetq_lane_u32::<0>(t18[8]);
			}
			t10 = regs16(t14);
		} else {
			t10 = b33_lssl_p(l, lid0, t8, x0, x1, x2.wrapping_add(1u32), x3);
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
unsafe fn b37_lal136r0sl_p(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, arg0: *const u8, x1i: R<8>, x2: u32, x3: R<8>) -> R<16> {
	let [mut x4, mut x5] = [Z8; 2];
	let [mut x6, mut x7] = [Z16; 2];
	let mut live = k;
	let mut res = Z16;
	x4 = b43_lal136r0s_p(l, lid0, live, x0, arg0, x1i, x2);
	let t0: R<8> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
	x5 = b31_lal136r0sl_p(l, lid0, live, x0, arg0, x1i, 1u32.wrapping_add(x2), t0);
	x6 = b42_l_p(l, lid0, live, x4);
	let t1 = splat(1023u32);
	let t2 = x3 & t1;
	let t3 = t2 * x4;
	let t4 = b30_lal136r0lls_p(l, lid0, live, x0, arg0, x1i, x5, t3, 8u32);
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
				let t16 = splat64((((t11[32 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8) as usize as u64);
				let t17 = splat(t13[j]);
				let t18 = b33_lssl_p(l, lid0, splat(u32::MAX), t16, (arg0 as *const u8).wrapping_add((t12[j] as usize).wrapping_mul(136)), x2.wrapping_add(1u32), t17);
				t14[j] = vgetq_lane_u32::<0>(t18[0]);
				t14[32 + j] = vgetq_lane_u32::<0>(t18[8]);
			}
			t9 = regs16(t14);
		} else {
			t9 = b33_lal136r0sl_p(l, lid0, t7, x0, arg0, x1i, x2.wrapping_add(1u32), x3);
		}
		t6 = bsl_w(t7, t9, t6);
	}
	{
		t6 = bsl_w(t8, x7, t6);
	}
	res = t6;
	return res;
}

/// `clif_t_ld`.
#[inline(always)]
unsafe fn b38_lsls_p(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: u32, x2: R<8>, x3: u32) -> R<16> {
	let mut x4 = Z16;
	let mut live = k;
	let mut res = Z16;
	x4 = b44_lal1s_p(l, lid0, live, x0, (x1 as u64) as usize as *const u8, x2, x3);
	let t0: R<16>;
	if ((x3) >= (8u32)) {
		t0 = x4;
	} else {
		let t1 = b45_s_p(l, lid0, live, 8u32.wrapping_mul(x3));
		t0 = x4 & splat64(t1);
	}
	res = t0;
	return res;
}

/// `clif_t_ld`.
#[inline(always)]
unsafe fn b38_llls_p(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>, x2: R<8>, x3: u32) -> R<16> {
	let mut x4 = Z16;
	let mut live = k;
	let mut res = Z16;
	let t0: R<8> = lo(x1);
	let t1: R<8> = lo(x2);
	let t2 = cat_w(t0, Z8) + cat_w(t1, Z8);
	x4 = b44_lls_p(l, lid0, live, x0, t2, x3);
	let t3: R<16>;
	if ((x3) >= (8u32)) {
		t3 = x4;
	} else {
		let t4 = b45_s_p(l, lid0, live, 8u32.wrapping_mul(x3));
		t3 = x4 & splat64(t4);
	}
	res = t3;
	return res;
}

/// `clif_f16_columns`.
#[inline(always)]
unsafe fn b39_lss_p(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: *const u8, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = b32_lss_p(l, lid0, live, x0, x1, 20u32.wrapping_add(4u32.wrapping_mul(x2)));
	return res;
}

/// `clif_f16_columns`.
#[inline(always)]
unsafe fn b39_lal136r0s_p(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, arg0: *const u8, x1i: R<8>, x2: u32) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	res = b32_lal136r0s_p(l, lid0, live, x0, arg0, x1i, 20u32.wrapping_add(4u32.wrapping_mul(x2)));
	return res;
}


/// `ukl_popcount64`.
#[inline(always)]
unsafe fn b41_l_p(l: &Launch, lid0: u32, k: R<8>, x0: R<16>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	res = R(core::array::from_fn(|r| vaddq_u32(vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(x0[r])))), vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(x0[r + 8])))))));
	return res;
}

/// `clif_t_mask`.
#[inline(always)]
unsafe fn b42_s_p(l: &Launch, lid0: u32, k: R<8>, x0: u32) -> u64 {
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
unsafe fn b42_l_p(l: &Launch, lid0: u32, k: R<8>, x0: R<8>) -> R<16> {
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

/// `clif_f16_width`.
#[inline(always)]
unsafe fn b43_lss_p(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: *const u8, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = b32_lss_p(l, lid0, live, x0, x1, 16u32);
	res = t0.wrapping_shr(4u32.wrapping_mul(x2) as u32) & 15u32;
	return res;
}

/// `clif_f16_width`.
#[inline(always)]
unsafe fn b43_lal136r0s_p(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, arg0: *const u8, x1i: R<8>, x2: u32) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0 = b32_lal136r0s_p(l, lid0, live, x0, arg0, x1i, 16u32);
	let t1: R<8> = R(core::array::from_fn(|r| vshlq_u32(t0[r], vnegq_s32(vdupq_n_s32((4u32.wrapping_mul(x2) & 31) as i32)))));
	let t2 = splat(15u32);
	res = t1 & t2;
	return res;
}

/// `ukl_ld_window`.
#[inline(always)]
unsafe fn b44_lls_p(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>, x2: u32) -> R<16> {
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
unsafe fn b44_lal1s_p(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1b: *const u8, x1i: R<8>, x2: u32) -> R<16> {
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
unsafe fn b45_s_p(l: &Launch, lid0: u32, k: R<8>, x0: u32) -> u64 {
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

/// The group `l.group`'s threads, 32 at a time: `argv[j]` the address of argument `j`'s bytes (a buffer's address,
/// a value's bytes).
///
/// # Safety
///
/// `argv` holds the kernel's arguments, its buffers as large as it reads and writes; `l` is a 1-D group's launch.
pub unsafe fn label_leaves_w32(argv: *const *const u8, l: &Launch) {
	let n = l.block[0] * l.block[1] * l.block[2];
	let arg0: *const u8 = (*argv.add(0) as *const *const u8).read_unaligned();
	let arg1: *const u8 = (*argv.add(1) as *const *const u8).read_unaligned();
	let arg2: *const u8 = (*argv.add(2) as *const *const u8).read_unaligned();
	let x3: *const u8 = *argv.add(3);
	let arg4: *const u8 = (*argv.add(4) as *const *const u8).read_unaligned();
	let arg5: *const u8 = (*argv.add(5) as *const *const u8).read_unaligned();
	let x6: u32 = (*argv.add(6) as *const u32).read_unaligned();
	let mut t1149: bool = !arg5.is_null();
	if t1149 {
		let mut t1150: bool = l.group[0] >= (arg5.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		if !t1150 {
			t1150 = l.group[1] >= (arg5.wrapping_add((x6.wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		}
		let mut t1151: bool = t1150;
		if !t1151 {
			t1151 = l.group[2] >= (arg5.wrapping_add((x6.wrapping_add(2u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		}
		t1149 = t1151;
	}
	if t1149 {
		return;
	}
	let mut lid0 = 0u32;
	while lid0 + 32 <= n {
		let mut live = splat(u32::MAX);
		let gid0 = l.group[0] * l.block[0] + lid0;
		'chunk: {
			b0_r0r1r2sr4g_p(l, lid0, splat(u32::MAX), arg0, arg1, arg2, x3, arg4);
		}
		lid0 += 32;
	}
	if lid0 < n {
		// Lanes part: the group's last threads, those under `n`.
		let t1152: R<8> = R(core::array::from_fn(|r| vcltq_u32(vaddq_u32(vdupq_n_u32(lid0), vld1q_u32(LANE[r].as_ptr())), vdupq_n_u32(n))));
		let mut live = t1152;
		let gid0 = l.group[0] * l.block[0] + lid0;
		'chunk: {
			b0_r0r1r2sr4g_p(l, lid0, live, arg0, arg1, arg2, x3, arg4);
		}
	}
}
