//! `label_parents` at 32 lanes (8 NEON registers), written by rerail-ukl-vec's Rust (`rs.rs`) from its vector tape: do
//! not edit; `UKL_RS_WRITE=1 cargo test -p rerail-ukl-vec _kernels_rust_is` writes it again.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};

/// Lane `j`'s index in its register's `j`: `[0, 1, 2, 3]`, then `[4, 5, 6, 7]`, ...: a chunk's lanes.
const LANE: [[u32; 4]; 8] = [[0, 1, 2, 3], [4, 5, 6, 7], [8, 9, 10, 11], [12, 13, 14, 15], [16, 17, 18, 19], [20, 21, 22, 23], [24, 25, 26, 27], [28, 29, 30, 31]];

/// The program's constant memory, which its `__constant` variables are.
static DATA: [u8; 4133] = [16, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 110, 111, 100, 101, 67, 111, 117, 110, 116, 44, 119, 111, 114, 100, 115, 44, 114, 101, 115, 117, 108, 116, 65, 114, 101, 110, 97, 44, 116, 97, 115, 107, 67, 111, 117, 110, 116, 44, 105, 116, 101, 109, 67, 111, 117, 110, 116, 44, 116, 97, 114, 103, 101, 116, 67, 111, 117, 110, 116, 44, 114, 111, 117, 110, 100, 44, 102, 105, 110, 105, 115, 104, 44, 114, 101, 99, 117, 114, 115, 105, 118, 101, 44, 108, 97, 115, 116, 76, 101, 118, 101, 108, 44, 102, 105, 108, 101, 67, 111, 117, 110, 116, 44, 115, 116, 101, 112, 115, 44, 112, 114, 111, 102, 105, 108, 101, 44, 113, 117, 101, 117, 101, 44, 98, 117, 100, 103, 101, 116, 44, 108, 97, 110, 101, 115, 44, 102, 114, 97, 109, 101, 115, 0, 0, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 104, 101, 97, 100, 44, 32, 34, 91, 50, 32, 43, 32, 108, 97, 98, 101, 108, 115, 32, 42, 32, 115, 104, 97, 112, 101, 46, 119, 111, 114, 100, 115, 93, 34, 44, 32, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 115, 99, 114, 97, 116, 99, 104, 44, 32, 34, 91, 114, 111, 119, 115, 32, 42, 32, 115, 104, 97, 112, 101, 46, 119, 111, 114, 100, 115, 93, 34, 44, 32, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 102, 108, 97, 103, 115, 44, 32, 34, 91, 54, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 79, 112, 44, 32, 111, 112, 115, 44, 32, 34, 91, 115, 104, 97, 112, 101, 46, 116, 97, 114, 103, 101, 116, 67, 111, 117, 110, 116, 93, 34, 44, 32, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 99, 111, 117, 110, 116, 115, 44, 32, 34, 91, 115, 108, 111, 116, 115, 32, 42, 32, 115, 104, 97, 112, 101, 46, 110, 111, 100, 101, 67, 111, 117, 110, 116, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 83, 116, 97, 116, 117, 115, 44, 32, 115, 116, 97, 116, 117, 115, 101, 115, 44, 32, 34, 91, 115, 104, 97, 112, 101, 46, 116, 97, 115, 107, 67, 111, 117, 110, 116, 93, 34, 44, 32, 65, 82, 71, 83, 44, 32, 83, 104, 97, 112, 101, 44, 32, 115, 104, 97, 112, 101, 44, 32, 44, 32, 71, 73, 68, 48, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 116, 105, 100, 44, 0, 0, 0, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 102, 108, 97, 103, 115, 44, 32, 34, 91, 54, 93, 34, 44, 32, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 104, 101, 97, 100, 44, 32, 34, 91, 50, 93, 34, 44, 32, 65, 82, 71, 83, 44, 32, 83, 104, 97, 112, 101, 44, 32, 115, 104, 97, 112, 101, 44, 32, 44, 32, 71, 73, 68, 48, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 116, 105, 100, 44, 0, 0, 0, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 68, 111, 99, 86, 105, 101, 119, 44, 32, 100, 111, 99, 115, 44, 32, 34, 91, 115, 104, 97, 112, 101, 46, 102, 105, 108, 101, 67, 111, 117, 110, 116, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 104, 101, 97, 100, 44, 32, 34, 91, 50, 32, 43, 32, 108, 97, 98, 101, 108, 115, 32, 42, 32, 119, 111, 114, 100, 115, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 77, 105, 99, 114, 111, 80, 97, 115, 115, 44, 32, 112, 97, 115, 115, 101, 115, 44, 32, 34, 91, 115, 104, 97, 112, 101, 46, 116, 97, 114, 103, 101, 116, 67, 111, 117, 110, 116, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 119, 111, 114, 100, 115, 44, 32, 34, 91, 119, 111, 114, 100, 115, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 105, 116, 101, 109, 115, 44, 32, 34, 91, 114, 111, 111, 116, 115, 93, 34, 44, 32, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 115, 99, 114, 97, 116, 99, 104, 44, 32, 34, 91, 114, 111, 119, 115, 32, 42, 32, 115, 104, 97, 112, 101, 46, 119, 111, 114, 100, 115, 93, 34, 44, 32, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 102, 108, 97, 103, 115, 44, 32, 34, 91, 54, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 116, 101, 120, 116, 115, 44, 32, 34, 91, 116, 101, 120, 116, 115, 32, 42, 32, 115, 104, 97, 112, 101, 46, 119, 111, 114, 100, 115, 93, 34, 44, 32, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 99, 111, 117, 110, 116, 115, 44, 32, 34, 91, 115, 108, 111, 116, 115, 32, 42, 32, 115, 104, 97, 112, 101, 46, 110, 111, 100, 101, 67, 111, 117, 110, 116, 93, 34, 44, 32, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 77, 105, 99, 114, 111, 70, 114, 97, 109, 101, 44, 32, 115, 116, 97, 99, 107, 115, 44, 32, 34, 91, 116, 104, 114, 101, 97, 100, 115, 32, 42, 32, 115, 104, 97, 112, 101, 46, 102, 114, 97, 109, 101, 115, 93, 34, 44, 32, 65, 82, 71, 83, 44, 32, 83, 104, 97, 112, 101, 44, 32, 115, 104, 97, 112, 101, 44, 32, 44, 32, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 113, 115, 108, 111, 116, 115, 44, 32, 34, 91, 115, 104, 97, 112, 101, 46, 113, 117, 101, 117, 101, 93, 34, 44, 32, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 113, 99, 111, 110, 116, 114, 111, 108, 44, 32, 34, 91, 53, 93, 34, 44, 32, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 113, 105, 116, 101, 109, 115, 44, 32, 34, 91, 115, 104, 97, 112, 101, 46, 113, 117, 101, 117, 101, 32, 42, 32, 50, 48, 93, 34, 44, 32, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 119, 115, 116, 97, 116, 115, 44, 32, 34, 91, 51, 32, 42, 32, 112, 97, 115, 115, 101, 115, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 56, 95, 116, 44, 32, 99, 104, 117, 110, 107, 44, 32, 34, 91, 98, 108, 111, 99, 107, 93, 34, 44, 32, 71, 73, 68, 48, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 116, 105, 100, 44, 32, 44, 32, 71, 83, 90, 48, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 103, 114, 105, 100, 44, 32, 44, 32, 76, 65, 78, 69, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 108, 97, 110, 101, 44, 0, 0, 0, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 68, 111, 99, 86, 105, 101, 119, 44, 32, 100, 111, 99, 115, 44, 32, 34, 91, 115, 104, 97, 112, 101, 46, 102, 105, 108, 101, 67, 111, 117, 110, 116, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 104, 101, 97, 100, 44, 32, 34, 91, 50, 32, 43, 32, 108, 97, 98, 101, 108, 115, 32, 42, 32, 119, 111, 114, 100, 115, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 77, 105, 99, 114, 111, 80, 97, 115, 115, 44, 32, 112, 97, 115, 115, 101, 115, 44, 32, 34, 91, 112, 97, 115, 115, 101, 115, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 119, 111, 114, 100, 115, 44, 32, 34, 91, 119, 111, 114, 100, 115, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 105, 116, 101, 109, 115, 44, 32, 34, 91, 114, 111, 111, 116, 115, 93, 34, 44, 32, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 115, 99, 114, 97, 116, 99, 104, 44, 32, 34, 91, 114, 111, 119, 115, 32, 42, 32, 115, 104, 97, 112, 101, 46, 119, 111, 114, 100, 115, 93, 34, 44, 32, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 102, 108, 97, 103, 115, 44, 32, 34, 91, 54, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 116, 101, 120, 116, 115, 44, 32, 34, 91, 116, 101, 120, 116, 115, 32, 42, 32, 115, 104, 97, 112, 101, 46, 119, 111, 114, 100, 115, 93, 34, 44, 32, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 99, 111, 117, 110, 116, 115, 44, 32, 34, 91, 115, 108, 111, 116, 115, 32, 42, 32, 115, 104, 97, 112, 101, 46, 110, 111, 100, 101, 67, 111, 117, 110, 116, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 71, 114, 111, 117, 112, 76, 101, 118, 101, 108, 44, 32, 108, 101, 118, 101, 108, 115, 44, 32, 34, 91, 115, 104, 97, 112, 101, 46, 116, 97, 114, 103, 101, 116, 67, 111, 117, 110, 116, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 79, 112, 44, 32, 111, 112, 115, 44, 32, 34, 91, 111, 112, 115, 93, 34, 44, 32, 65, 82, 71, 83, 44, 32, 83, 104, 97, 112, 101, 44, 32, 115, 104, 97, 112, 101, 44, 32, 44, 32, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 77, 105, 99, 114, 111, 70, 114, 97, 109, 101, 44, 32, 115, 116, 97, 99, 107, 115, 44, 32, 34, 91, 116, 104, 114, 101, 97, 100, 115, 32, 42, 32, 115, 104, 97, 112, 101, 46, 102, 114, 97, 109, 101, 115, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 56, 95, 116, 44, 32, 99, 104, 117, 110, 107, 44, 32, 34, 91, 98, 108, 111, 99, 107, 93, 34, 44, 32, 83, 72, 65, 82, 69, 68, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 99, 104, 97, 110, 103, 101, 100, 44, 32, 49, 44, 32, 84, 71, 73, 68, 48, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 102, 105, 108, 101, 44, 32, 44, 32, 76, 73, 68, 48, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 108, 97, 110, 101, 44, 32, 44, 32, 76, 83, 90, 48, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 119, 105, 100, 116, 104, 44, 32, 44, 32, 76, 65, 78, 69, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 115, 105, 109, 100, 76, 97, 110, 101, 44, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 68, 111, 99, 86, 105, 101, 119, 44, 32, 100, 111, 99, 115, 44, 32, 34, 91, 115, 104, 97, 112, 101, 46, 102, 105, 108, 101, 67, 111, 117, 110, 116, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 104, 101, 97, 100, 44, 32, 34, 91, 50, 32, 43, 32, 108, 97, 98, 101, 108, 115, 32, 42, 32, 119, 111, 114, 100, 115, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 82, 111, 111, 116, 80, 97, 115, 115, 44, 32, 112, 97, 115, 115, 101, 115, 44, 32, 34, 91, 112, 97, 115, 115, 101, 115, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 119, 111, 114, 100, 115, 44, 32, 34, 91, 119, 111, 114, 100, 115, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 82, 111, 111, 116, 73, 116, 101, 109, 44, 32, 105, 116, 101, 109, 115, 44, 32, 34, 91, 115, 104, 97, 112, 101, 46, 105, 116, 101, 109, 67, 111, 117, 110, 116, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 116, 101, 120, 116, 115, 44, 32, 34, 91, 116, 101, 120, 116, 115, 32, 42, 32, 115, 104, 97, 112, 101, 46, 119, 111, 114, 100, 115, 93, 34, 44, 32, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 114, 101, 99, 111, 114, 100, 115, 44, 32, 34, 91, 115, 104, 97, 112, 101, 46, 116, 97, 114, 103, 101, 116, 67, 111, 117, 110, 116, 32, 42, 32, 50, 48, 93, 34, 44, 32, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 99, 117, 114, 115, 111, 114, 44, 32, 34, 91, 50, 93, 34, 44, 32, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 102, 97, 105, 108, 117, 114, 101, 115, 44, 32, 34, 91, 112, 97, 115, 115, 101, 115, 93, 34, 44, 32, 65, 82, 71, 83, 44, 32, 83, 104, 97, 112, 101, 44, 32, 115, 104, 97, 112, 101, 44, 32, 44, 32, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 82, 111, 111, 116, 70, 114, 97, 109, 101, 44, 32, 115, 116, 97, 99, 107, 115, 44, 32, 34, 91, 116, 104, 114, 101, 97, 100, 115, 32, 42, 32, 115, 104, 97, 112, 101, 46, 102, 114, 97, 109, 101, 115, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 56, 95, 116, 44, 32, 99, 104, 117, 110, 107, 44, 32, 34, 91, 98, 108, 111, 99, 107, 93, 34, 44, 32, 71, 73, 68, 48, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 116, 105, 100, 44, 32, 44, 32, 71, 83, 90, 48, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 103, 114, 105, 100, 44, 0, 0, 0, 0, 0, 0, 0, 0, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 68, 111, 99, 86, 105, 101, 119, 44, 32, 100, 111, 99, 115, 44, 32, 34, 91, 115, 104, 97, 112, 101, 46, 102, 105, 108, 101, 67, 111, 117, 110, 116, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 116, 101, 115, 116, 115, 44, 32, 34, 91, 115, 104, 97, 112, 101, 46, 116, 97, 114, 103, 101, 116, 67, 111, 117, 110, 116, 93, 34, 44, 32, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 108, 101, 97, 118, 101, 115, 44, 32, 34, 91, 115, 104, 97, 112, 101, 46, 116, 97, 114, 103, 101, 116, 67, 111, 117, 110, 116, 32, 42, 32, 115, 104, 97, 112, 101, 46, 114, 101, 99, 117, 114, 115, 105, 118, 101, 93, 34, 44, 32, 65, 82, 71, 83, 44, 32, 83, 104, 97, 112, 101, 44, 32, 115, 104, 97, 112, 101, 44, 32, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 56, 95, 116, 44, 32, 99, 104, 117, 110, 107, 44, 32, 34, 91, 98, 108, 111, 99, 107, 93, 34, 44, 32, 71, 73, 68, 48, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 116, 105, 100, 44, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 68, 111, 99, 86, 105, 101, 119, 44, 32, 100, 111, 99, 115, 44, 32, 34, 91, 115, 104, 97, 112, 101, 46, 102, 105, 108, 101, 67, 111, 117, 110, 116, 93, 34, 44, 32, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 112, 97, 114, 101, 110, 116, 115, 44, 32, 34, 91, 51, 50, 32, 42, 32, 115, 104, 97, 112, 101, 46, 114, 101, 99, 117, 114, 115, 105, 118, 101, 93, 34, 44, 32, 65, 82, 71, 83, 44, 32, 83, 104, 97, 112, 101, 44, 32, 115, 104, 97, 112, 101, 44, 32, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 56, 95, 116, 44, 32, 99, 104, 117, 110, 107, 44, 32, 34, 91, 98, 108, 111, 99, 107, 93, 34, 44, 32, 83, 72, 65, 82, 69, 68, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 117, 112, 44, 32, 50, 48, 52, 56, 44, 32, 83, 72, 65, 82, 69, 68, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 104, 101, 97, 100, 115, 44, 32, 50, 53, 55, 44, 32, 71, 73, 68, 48, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 103, 105, 100, 44, 32, 44, 32, 84, 71, 73, 68, 48, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 98, 108, 111, 99, 107, 44, 32, 44, 32, 76, 73, 68, 48, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 108, 97, 110, 101, 44, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 68, 111, 99, 86, 105, 101, 119, 44, 32, 100, 111, 99, 115, 44, 32, 34, 91, 115, 104, 97, 112, 101, 46, 102, 105, 108, 101, 67, 111, 117, 110, 116, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 104, 101, 97, 100, 44, 32, 34, 91, 50, 32, 43, 32, 108, 97, 98, 101, 108, 115, 32, 42, 32, 119, 111, 114, 100, 115, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 70, 111, 114, 109, 117, 108, 97, 44, 32, 102, 111, 114, 109, 117, 108, 97, 115, 44, 32, 34, 91, 102, 111, 114, 109, 117, 108, 97, 115, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 119, 111, 114, 100, 115, 44, 32, 34, 91, 119, 111, 114, 100, 115, 93, 34, 44, 32, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 114, 111, 111, 116, 115, 44, 32, 34, 91, 114, 117, 108, 101, 115, 32, 42, 32, 119, 111, 114, 100, 115, 93, 34, 44, 32, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 115, 99, 114, 97, 116, 99, 104, 44, 32, 34, 91, 102, 111, 114, 109, 117, 108, 97, 115, 32, 42, 32, 115, 104, 97, 112, 101, 46, 113, 117, 101, 117, 101, 93, 34, 44, 32, 65, 82, 71, 83, 44, 32, 83, 104, 97, 112, 101, 44, 32, 115, 104, 97, 112, 101, 44, 32, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 108, 101, 97, 118, 101, 115, 44, 32, 34, 91, 108, 101, 97, 118, 101, 115, 32, 42, 32, 115, 104, 97, 112, 101, 46, 114, 101, 99, 117, 114, 115, 105, 118, 101, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 112, 114, 111, 103, 114, 97, 109, 44, 32, 34, 91, 112, 114, 111, 103, 114, 97, 109, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 70, 111, 114, 109, 117, 108, 97, 84, 97, 114, 103, 101, 116, 44, 32, 116, 97, 114, 103, 101, 116, 115, 44, 32, 34, 91, 116, 97, 114, 103, 101, 116, 115, 93, 34, 44, 32, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 108, 97, 98, 101, 108, 83, 99, 114, 97, 116, 99, 104, 44, 32, 34, 91, 114, 111, 119, 115, 32, 42, 32, 119, 111, 114, 100, 115, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 114, 117, 108, 101, 115, 44, 32, 34, 91, 114, 117, 108, 101, 115, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 116, 101, 120, 116, 115, 44, 32, 34, 91, 116, 101, 120, 116, 115, 32, 42, 32, 119, 111, 114, 100, 115, 93, 34, 44, 32, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 102, 108, 97, 103, 115, 44, 32, 34, 91, 52, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 112, 97, 114, 101, 110, 116, 115, 44, 32, 34, 91, 51, 50, 32, 42, 32, 115, 104, 97, 112, 101, 46, 114, 101, 99, 117, 114, 115, 105, 118, 101, 93, 34, 44, 32, 82, 79, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 56, 95, 116, 44, 32, 99, 104, 117, 110, 107, 44, 32, 34, 91, 98, 108, 111, 99, 107, 93, 34, 44, 32, 82, 87, 66, 85, 70, 70, 69, 82, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 112, 104, 97, 115, 101, 113, 117, 101, 117, 101, 44, 32, 34, 91, 54, 32, 43, 32, 51, 32, 42, 32, 102, 111, 114, 109, 117, 108, 97, 115, 32, 43, 32, 99, 97, 112, 97, 99, 105, 116, 121, 93, 34, 44, 32, 83, 72, 65, 82, 69, 68, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 112, 97, 114, 116, 44, 32, 54, 52, 44, 32, 83, 72, 65, 82, 69, 68, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 116, 111, 111, 107, 44, 32, 50, 44, 32, 76, 73, 68, 48, 44, 32, 117, 105, 110, 116, 51, 50, 95, 116, 44, 32, 108, 97, 110, 101, 44, 0];

/// Whether a lane of mask `k` is on: a comparison of its bits, which the compiler folds where it knows `k`.
#[inline(always)]
unsafe fn any(k: &[uint32x4_t; 8]) -> bool {
    let mut x = k[0];
    for r in 1..8 {
        x = vorrq_u32(x, k[r]);
    }
    core::mem::transmute::<uint32x4_t, u128>(x) != 0
}

/// Whether every lane of mask `k` is on, the same way.
#[inline(always)]
unsafe fn all(k: &[uint32x4_t; 8]) -> bool {
    let mut x = k[0];
    for r in 1..8 {
        x = vandq_u32(x, k[r]);
    }
    core::mem::transmute::<uint32x4_t, u128>(x) == u128::MAX
}

/// Mask `k`'s lanes as bits, lane `j` bit `j`.
#[inline(always)]
unsafe fn bits(k: &[uint32x4_t; 8]) -> u32 {
    let w = vld1q_u32([1u32, 2, 4, 8].as_ptr());
    let mut b = 0u32;
    for r in 0..8 {
        b |= vaddvq_u32(vandq_u32(k[r], w)) << (4 * r);
    }
    b
}

/// The largest and the least of the lanes of `a`; the largest of those mask `k` has on (0 for one off).
#[inline(always)]
unsafe fn maxv(a: &[uint32x4_t; 8]) -> u32 {
    let mut m = a[0];
    for r in 1..8 {
        m = vmaxq_u32(m, a[r]);
    }
    vmaxvq_u32(m)
}
#[inline(always)]
unsafe fn minv(a: &[uint32x4_t; 8]) -> u32 {
    let mut m = a[0];
    for r in 1..8 {
        m = vminq_u32(m, a[r]);
    }
    vminvq_u32(m)
}
#[inline(always)]
unsafe fn maxv_on(k: &[uint32x4_t; 8], a: &[uint32x4_t; 8]) -> u32 {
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
/// The zero register, and a value in every lane.
const Z: uint32x4_t = unsafe { core::mem::transmute::<[u32; 4], uint32x4_t>([0; 4]) };
#[inline(always)]
unsafe fn splat(x: u32) -> [uint32x4_t; 8] {
	[vdupq_n_u32(x); 8]
}
/// A 64-bit value in every lane: its halves.
#[inline(always)]
unsafe fn splat64(v: u64) -> [uint32x4_t; 16] {
	core::array::from_fn(|r| vdupq_n_u32(if r < 8 { v as u32 } else { (v >> 32) as u32 }))
}
/// Lanes `f + j`.
#[inline(always)]
unsafe fn iota(f: u32) -> [uint32x4_t; 8] {
	core::array::from_fn(|r| vaddq_u32(vdupq_n_u32(f), vld1q_u32(LANE[r].as_ptr())))
}
/// An array's first registers, and those from its 8th (a 64-bit value's halves).
#[inline(always)]
unsafe fn lo<const N: usize, const M: usize>(a: [uint32x4_t; M]) -> [uint32x4_t; N] {
	core::array::from_fn(|r| a[r])
}
#[inline(always)]
unsafe fn hi<const N: usize, const M: usize>(a: [uint32x4_t; M]) -> [uint32x4_t; N] {
	core::array::from_fn(|r| a[r + 8])
}
/// Each register's operation, over the registers.
#[inline(always)]
unsafe fn cne_r<const N: usize>(a0: [uint32x4_t; N], a1: [uint32x4_t; N]) -> [uint32x4_t; N] {
	core::array::from_fn(|r| vcneq_u32(a0[r], a1[r]))
}
#[inline(always)]
unsafe fn mulhi_r<const N: usize>(a0: [uint32x4_t; N], a1: [uint32x4_t; N]) -> [uint32x4_t; N] {
	core::array::from_fn(|r| vmulhiq_u32(a0[r], a1[r]))
}
#[inline(always)]
unsafe fn adc_r<const N: usize>(a0: [uint32x4_t; N], a1: [uint32x4_t; N], a2: [uint32x4_t; N]) -> [uint32x4_t; N] {
	core::array::from_fn(|r| vadcq_u32(a0[r], a1[r], a2[r]))
}
#[inline(always)]
unsafe fn sbc_r<const N: usize>(a0: [uint32x4_t; N], a1: [uint32x4_t; N], a2: [uint32x4_t; N]) -> [uint32x4_t; N] {
	core::array::from_fn(|r| vsbcq_u32(a0[r], a1[r], a2[r]))
}
#[inline(always)]
unsafe fn lt64_r<const N: usize>(a0: [uint32x4_t; N], a1: [uint32x4_t; N], a2: [uint32x4_t; N], a3: [uint32x4_t; N]) -> [uint32x4_t; N] {
	core::array::from_fn(|r| vlt64q_u32(a0[r], a1[r], a2[r], a3[r]))
}
#[inline(always)]
unsafe fn lt64s_r<const N: usize>(a0: [uint32x4_t; N], a1: [uint32x4_t; N], a2: [uint32x4_t; N], a3: [uint32x4_t; N]) -> [uint32x4_t; N] {
	core::array::from_fn(|r| vlt64sq_u32(a0[r], a1[r], a2[r], a3[r]))
}
#[inline(always)]
unsafe fn eq64_r<const N: usize>(a0: [uint32x4_t; N], a1: [uint32x4_t; N], a2: [uint32x4_t; N], a3: [uint32x4_t; N]) -> [uint32x4_t; N] {
	core::array::from_fn(|r| veq64q_u32(a0[r], a1[r], a2[r], a3[r]))
}
#[inline(always)]
unsafe fn and_r<const N: usize>(a0: [uint32x4_t; N], a1: [uint32x4_t; N]) -> [uint32x4_t; N] {
	core::array::from_fn(|r| vandq_u32(a0[r], a1[r]))
}
#[inline(always)]
unsafe fn orr_r<const N: usize>(a0: [uint32x4_t; N], a1: [uint32x4_t; N]) -> [uint32x4_t; N] {
	core::array::from_fn(|r| vorrq_u32(a0[r], a1[r]))
}
#[inline(always)]
unsafe fn eor_r<const N: usize>(a0: [uint32x4_t; N], a1: [uint32x4_t; N]) -> [uint32x4_t; N] {
	core::array::from_fn(|r| veorq_u32(a0[r], a1[r]))
}
#[inline(always)]
unsafe fn bic_r<const N: usize>(a0: [uint32x4_t; N], a1: [uint32x4_t; N]) -> [uint32x4_t; N] {
	core::array::from_fn(|r| vbicq_u32(a0[r], a1[r]))
}
#[inline(always)]
unsafe fn mvn_r<const N: usize>(a0: [uint32x4_t; N]) -> [uint32x4_t; N] {
	core::array::from_fn(|r| vmvnq_u32(a0[r]))
}
#[inline(always)]
unsafe fn bsl_r<const N: usize>(a0: [uint32x4_t; N], a1: [uint32x4_t; N], a2: [uint32x4_t; N]) -> [uint32x4_t; N] {
	core::array::from_fn(|r| vbslq_u32(a0[r], a1[r], a2[r]))
}
#[inline(always)]
unsafe fn add_r<const N: usize>(a0: [uint32x4_t; N], a1: [uint32x4_t; N]) -> [uint32x4_t; N] {
	core::array::from_fn(|r| vaddq_u32(a0[r], a1[r]))
}
#[inline(always)]
unsafe fn sub_r<const N: usize>(a0: [uint32x4_t; N], a1: [uint32x4_t; N]) -> [uint32x4_t; N] {
	core::array::from_fn(|r| vsubq_u32(a0[r], a1[r]))
}
#[inline(always)]
unsafe fn mul_r<const N: usize>(a0: [uint32x4_t; N], a1: [uint32x4_t; N]) -> [uint32x4_t; N] {
	core::array::from_fn(|r| vmulq_u32(a0[r], a1[r]))
}
#[inline(always)]
unsafe fn mla_r<const N: usize>(a0: [uint32x4_t; N], a1: [uint32x4_t; N], a2: [uint32x4_t; N]) -> [uint32x4_t; N] {
	core::array::from_fn(|r| vmlaq_u32(a0[r], a1[r], a2[r]))
}
#[inline(always)]
unsafe fn max_r<const N: usize>(a0: [uint32x4_t; N], a1: [uint32x4_t; N]) -> [uint32x4_t; N] {
	core::array::from_fn(|r| vmaxq_u32(a0[r], a1[r]))
}
#[inline(always)]
unsafe fn min_r<const N: usize>(a0: [uint32x4_t; N], a1: [uint32x4_t; N]) -> [uint32x4_t; N] {
	core::array::from_fn(|r| vminq_u32(a0[r], a1[r]))
}
#[inline(always)]
unsafe fn ceq_r<const N: usize>(a0: [uint32x4_t; N], a1: [uint32x4_t; N]) -> [uint32x4_t; N] {
	core::array::from_fn(|r| vceqq_u32(a0[r], a1[r]))
}
#[inline(always)]
unsafe fn clt_r<const N: usize>(a0: [uint32x4_t; N], a1: [uint32x4_t; N]) -> [uint32x4_t; N] {
	core::array::from_fn(|r| vcltq_u32(a0[r], a1[r]))
}
#[inline(always)]
unsafe fn cle_r<const N: usize>(a0: [uint32x4_t; N], a1: [uint32x4_t; N]) -> [uint32x4_t; N] {
	core::array::from_fn(|r| vcleq_u32(a0[r], a1[r]))
}
#[inline(always)]
unsafe fn cgt_r<const N: usize>(a0: [uint32x4_t; N], a1: [uint32x4_t; N]) -> [uint32x4_t; N] {
	core::array::from_fn(|r| vcgtq_u32(a0[r], a1[r]))
}
#[inline(always)]
unsafe fn cge_r<const N: usize>(a0: [uint32x4_t; N], a1: [uint32x4_t; N]) -> [uint32x4_t; N] {
	core::array::from_fn(|r| vcgeq_u32(a0[r], a1[r]))
}
#[inline(always)]
unsafe fn tst_r<const N: usize>(a0: [uint32x4_t; N], a1: [uint32x4_t; N]) -> [uint32x4_t; N] {
	core::array::from_fn(|r| vtstq_u32(a0[r], a1[r]))
}
#[inline(always)]
unsafe fn uzp1_r<const N: usize>(a0: [uint32x4_t; N], a1: [uint32x4_t; N]) -> [uint32x4_t; N] {
	core::array::from_fn(|r| vuzp1q_u32(a0[r], a1[r]))
}
#[inline(always)]
unsafe fn uzp2_r<const N: usize>(a0: [uint32x4_t; N], a1: [uint32x4_t; N]) -> [uint32x4_t; N] {
	core::array::from_fn(|r| vuzp2q_u32(a0[r], a1[r]))
}
/// The lanes' indexes `a` where mask `k` is on, else the largest of those (a lane that does not run loads where one that does
/// does).
#[inline(always)]
unsafe fn ix_on(k: [uint32x4_t; 8], a: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let s = vdupq_n_u32(maxv_on(&k, &a));
	core::array::from_fn(|r| vbslq_u32(k[r], a[r], s))
}
#[inline]
unsafe fn ld_u8(b: *const u8, ix: [uint32x4_t; 8], s: usize) -> [uint32x4_t; 8] {
	let u = minv(&ix);
	if u == maxv(&ix) {
		return [vdupq_n_u32((b.add(u as usize * s) as *const u8).read_unaligned() as u32); 8];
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
unsafe fn ld_i8(b: *const u8, ix: [uint32x4_t; 8], s: usize) -> [uint32x4_t; 8] {
	let u = minv(&ix);
	if u == maxv(&ix) {
		return [vdupq_n_u32((b.add(u as usize * s) as *const i8).read_unaligned() as i32 as u32); 8];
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
unsafe fn ld_u16(b: *const u8, ix: [uint32x4_t; 8], s: usize) -> [uint32x4_t; 8] {
	let u = minv(&ix);
	if u == maxv(&ix) {
		return [vdupq_n_u32((b.add(u as usize * s) as *const u16).read_unaligned() as u32); 8];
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
unsafe fn ld_i16(b: *const u8, ix: [uint32x4_t; 8], s: usize) -> [uint32x4_t; 8] {
	let u = minv(&ix);
	if u == maxv(&ix) {
		return [vdupq_n_u32((b.add(u as usize * s) as *const i16).read_unaligned() as i32 as u32); 8];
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
unsafe fn ld_u32(b: *const u8, ix: [uint32x4_t; 8], s: usize) -> [uint32x4_t; 8] {
	let u = minv(&ix);
	if u == maxv(&ix) {
		return [vdupq_n_u32((b.add(u as usize * s) as *const u32).read_unaligned() as u32); 8];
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
unsafe fn ld_u64(b: *const u8, ix: [uint32x4_t; 8], s: usize) -> [uint32x4_t; 16] {
	let u = minv(&ix);
	if u == maxv(&ix) {
		let v = (b.add(u as usize * s) as *const u64).read_unaligned();
		return core::array::from_fn(|r| vdupq_n_u32(if r < 8 { v as u32 } else { (v >> 32) as u32 }));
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
unsafe fn ldj_u8(mut at: impl FnMut(usize) -> *const u8) -> [uint32x4_t; 8] {
	let mut g = [0u32; 32];
	for j in 0..32 {
		let v = (at(j) as *const u8).read_unaligned();
		g[j] = v as u32;
	}
	regs8(g)
}
#[inline(always)]
unsafe fn lda_u8(a: [uint32x4_t; 16], k: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let at = addrs_w(a, k);
	ldj_u8(|j| at[j] as *const u8)
}
#[inline]
unsafe fn stj_u8(k: [uint32x4_t; 8], v: [uint32x4_t; 8], mut at: impl FnMut(usize) -> *mut u8) {
	let (m, x) = (words8(k), words8(v));
	let mut z = 0u64;
	let sink = core::hint::black_box(&raw mut z) as *mut u8;
	for j in 0..32 {
		(core::hint::select_unpredictable(m[j] != 0, at(j), sink) as *mut u8).write_unaligned(x[j] as u8);
	}
}
/// Each lane's value stored at its 64-bit address `a`, in the lanes `k` has on (`stj_u8`), or in all.
#[inline(always)]
unsafe fn sta_u8(a: [uint32x4_t; 16], k: [uint32x4_t; 8], v: [uint32x4_t; 8]) {
	let at = addrs_w(a, k);
	stj_u8(k, v, |j| at[j] as *mut u8)
}
#[inline(always)]
unsafe fn staf_u8(a: [uint32x4_t; 16], v: [uint32x4_t; 8]) {
	let at = addrs_w(a, [vdupq_n_u32(u32::MAX); 8]);
	stjf_u8(v, |j| at[j] as *mut u8)
}
#[inline]
unsafe fn stjf_u8(v: [uint32x4_t; 8], mut at: impl FnMut(usize) -> *mut u8) {
	let x = words8(v);
	for j in 0..32 {
		(at(j) as *mut u8).write_unaligned(x[j] as u8);
	}
}
#[inline]
unsafe fn ldj_i8(mut at: impl FnMut(usize) -> *const u8) -> [uint32x4_t; 8] {
	let mut g = [0u32; 32];
	for j in 0..32 {
		let v = (at(j) as *const i8).read_unaligned();
		g[j] = v as i32 as u32;
	}
	regs8(g)
}
#[inline(always)]
unsafe fn lda_i8(a: [uint32x4_t; 16], k: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let at = addrs_w(a, k);
	ldj_i8(|j| at[j] as *const u8)
}
#[inline]
unsafe fn ldj_u16(mut at: impl FnMut(usize) -> *const u8) -> [uint32x4_t; 8] {
	let mut g = [0u32; 32];
	for j in 0..32 {
		let v = (at(j) as *const u16).read_unaligned();
		g[j] = v as u32;
	}
	regs8(g)
}
#[inline(always)]
unsafe fn lda_u16(a: [uint32x4_t; 16], k: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let at = addrs_w(a, k);
	ldj_u16(|j| at[j] as *const u8)
}
#[inline]
unsafe fn stj_u16(k: [uint32x4_t; 8], v: [uint32x4_t; 8], mut at: impl FnMut(usize) -> *mut u8) {
	let (m, x) = (words8(k), words8(v));
	let mut z = 0u64;
	let sink = core::hint::black_box(&raw mut z) as *mut u8;
	for j in 0..32 {
		(core::hint::select_unpredictable(m[j] != 0, at(j), sink) as *mut u16).write_unaligned(x[j] as u16);
	}
}
/// Each lane's value stored at its 64-bit address `a`, in the lanes `k` has on (`stj_u16`), or in all.
#[inline(always)]
unsafe fn sta_u16(a: [uint32x4_t; 16], k: [uint32x4_t; 8], v: [uint32x4_t; 8]) {
	let at = addrs_w(a, k);
	stj_u16(k, v, |j| at[j] as *mut u8)
}
#[inline(always)]
unsafe fn staf_u16(a: [uint32x4_t; 16], v: [uint32x4_t; 8]) {
	let at = addrs_w(a, [vdupq_n_u32(u32::MAX); 8]);
	stjf_u16(v, |j| at[j] as *mut u8)
}
#[inline]
unsafe fn stjf_u16(v: [uint32x4_t; 8], mut at: impl FnMut(usize) -> *mut u8) {
	let x = words8(v);
	for j in 0..32 {
		(at(j) as *mut u16).write_unaligned(x[j] as u16);
	}
}
#[inline]
unsafe fn ldj_i16(mut at: impl FnMut(usize) -> *const u8) -> [uint32x4_t; 8] {
	let mut g = [0u32; 32];
	for j in 0..32 {
		let v = (at(j) as *const i16).read_unaligned();
		g[j] = v as i32 as u32;
	}
	regs8(g)
}
#[inline(always)]
unsafe fn lda_i16(a: [uint32x4_t; 16], k: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let at = addrs_w(a, k);
	ldj_i16(|j| at[j] as *const u8)
}
#[inline]
unsafe fn ldj_u32(mut at: impl FnMut(usize) -> *const u8) -> [uint32x4_t; 8] {
	let mut g = [0u32; 32];
	for j in 0..32 {
		let v = (at(j) as *const u32).read_unaligned();
		g[j] = v as u32;
	}
	regs8(g)
}
#[inline(always)]
unsafe fn lda_u32(a: [uint32x4_t; 16], k: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let at = addrs_w(a, k);
	ldj_u32(|j| at[j] as *const u8)
}
#[inline]
unsafe fn stj_u32(k: [uint32x4_t; 8], v: [uint32x4_t; 8], mut at: impl FnMut(usize) -> *mut u8) {
	let (m, x) = (words8(k), words8(v));
	let mut z = 0u64;
	let sink = core::hint::black_box(&raw mut z) as *mut u8;
	for j in 0..32 {
		(core::hint::select_unpredictable(m[j] != 0, at(j), sink) as *mut u32).write_unaligned(x[j] as u32);
	}
}
/// Each lane's value stored at its 64-bit address `a`, in the lanes `k` has on (`stj_u32`), or in all.
#[inline(always)]
unsafe fn sta_u32(a: [uint32x4_t; 16], k: [uint32x4_t; 8], v: [uint32x4_t; 8]) {
	let at = addrs_w(a, k);
	stj_u32(k, v, |j| at[j] as *mut u8)
}
#[inline(always)]
unsafe fn staf_u32(a: [uint32x4_t; 16], v: [uint32x4_t; 8]) {
	let at = addrs_w(a, [vdupq_n_u32(u32::MAX); 8]);
	stjf_u32(v, |j| at[j] as *mut u8)
}
#[inline]
unsafe fn stjf_u32(v: [uint32x4_t; 8], mut at: impl FnMut(usize) -> *mut u8) {
	let x = words8(v);
	for j in 0..32 {
		(at(j) as *mut u32).write_unaligned(x[j] as u32);
	}
}
#[inline]
unsafe fn ldj_u64(mut at: impl FnMut(usize) -> *const u8) -> [uint32x4_t; 16] {
	let mut g = [0u32; 64];
	for j in 0..32 {
		let v = (at(j) as *const u64).read_unaligned();
		g[j] = v as u32;
		g[32 + j] = (v >> 32) as u32;
	}
	regs16(g)
}
#[inline(always)]
unsafe fn lda_u64(a: [uint32x4_t; 16], k: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let at = addrs_w(a, k);
	ldj_u64(|j| at[j] as *const u8)
}
#[inline]
unsafe fn stj_u64(k: [uint32x4_t; 8], v: [uint32x4_t; 16], mut at: impl FnMut(usize) -> *mut u8) {
	let (m, x) = (words8(k), words16(v));
	let mut z = 0u64;
	let sink = core::hint::black_box(&raw mut z) as *mut u8;
	for j in 0..32 {
		(core::hint::select_unpredictable(m[j] != 0, at(j), sink) as *mut u64).write_unaligned((x[32 + j] as u64) << 32 | x[j] as u64);
	}
}
/// Each lane's value stored at its 64-bit address `a`, in the lanes `k` has on (`stj_u64`), or in all.
#[inline(always)]
unsafe fn sta_u64(a: [uint32x4_t; 16], k: [uint32x4_t; 8], v: [uint32x4_t; 16]) {
	let at = addrs_w(a, k);
	stj_u64(k, v, |j| at[j] as *mut u8)
}
#[inline(always)]
unsafe fn staf_u64(a: [uint32x4_t; 16], v: [uint32x4_t; 16]) {
	let at = addrs_w(a, [vdupq_n_u32(u32::MAX); 8]);
	stjf_u64(v, |j| at[j] as *mut u8)
}
#[inline]
unsafe fn stjf_u64(v: [uint32x4_t; 16], mut at: impl FnMut(usize) -> *mut u8) {
	let x = words16(v);
	for j in 0..32 {
		(at(j) as *mut u64).write_unaligned((x[32 + j] as u64) << 32 | x[j] as u64);
	}
}
/// Each lane's address of its halves `lo` and `hi`; a lane mask `k` has off, the first on's.
#[inline(always)]
unsafe fn addrs(lo: [uint32x4_t; 8], hi: [uint32x4_t; 8], k: [uint32x4_t; 8]) -> [usize; 32] {
	let (l, h, b) = (words8(lo), words8(hi), bits(&k));
	let f = b.trailing_zeros() as usize % 32;
	core::array::from_fn(|j| {
		let j = if b >> j & 1 != 0 { j } else { f };
		((h[j] as u64) << 32 | l[j] as u64) as usize
	})
}
/// Each lane's address of its 64-bit value `a`'s halves (`addrs`).
#[inline(always)]
unsafe fn addrs_w(a: [uint32x4_t; 16], k: [uint32x4_t; 8]) -> [usize; 32] {
	addrs(lo(a), hi(a), k)
}
#[inline(always)]
unsafe fn bsl_w(k: [uint32x4_t; 8], a: [uint32x4_t; 16], b: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	core::array::from_fn(|r| vbslq_u32(k[r % 8], a[r], b[r]))
}
/// Each lane's 64-bit values' sum, difference, order and equality, of their halves.
#[inline(always)]
unsafe fn add64(a: [uint32x4_t; 16], b: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	core::array::from_fn(|r| if r < 8 { vaddq_u32(a[r], b[r]) } else { vadcq_u32(a[r], b[r], vcltq_u32(vaddq_u32(a[r - 8], b[r - 8]), a[r - 8])) })
}
#[inline(always)]
unsafe fn sub64(a: [uint32x4_t; 16], b: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	core::array::from_fn(|r| if r < 8 { vsubq_u32(a[r], b[r]) } else { vsbcq_u32(a[r], b[r], vcltq_u32(a[r - 8], b[r - 8])) })
}
#[inline(always)]
unsafe fn mul64(a: [uint32x4_t; 16], b: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	core::array::from_fn(|r| if r < 8 { vmulq_u32(a[r], b[r]) } else { vmlaq_u32(vmlaq_u32(vmulhiq_u32(a[r - 8], b[r - 8]), a[r - 8], b[r]), b[r - 8], a[r]) })
}
#[inline(always)]
unsafe fn shl64(a: [uint32x4_t; 16], c: u32) -> [uint32x4_t; 16] {
	let (c, d) = (vdupq_n_s32((c & 63) as i32), vdupq_n_s32((c & 63) as i32 - 32));
	core::array::from_fn(|r| if r < 8 { vshlq_u32(a[r], c) } else { vorrq_u32(vshlq_u32(a[r], c), vshlq_u32(a[r - 8], d)) })
}
#[inline(always)]
unsafe fn shr64(a: [uint32x4_t; 16], c: u32) -> [uint32x4_t; 16] {
	let (n, u) = (vdupq_n_s32(-((c & 63) as i32)), vdupq_n_s32(32 - (c & 63) as i32));
	core::array::from_fn(|r| if r < 8 { vorrq_u32(vshlq_u32(a[r], n), vshlq_u32(a[r + 8], u)) } else { vshlq_u32(a[r], n) })
}
#[inline(always)]
unsafe fn sar64(a: [uint32x4_t; 16], c: u32) -> [uint32x4_t; 16] {
	let c = c & 63;
	let sr = |x: uint32x4_t, k: i32| vreinterpretq_u32_s32(vshlq_s32(vreinterpretq_s32_u32(x), vdupq_n_s32(-k)));
	if c >= 32 {
		return core::array::from_fn(|r| if r < 8 { sr(a[r + 8], c as i32 - 32) } else { sr(a[r], 31) });
	}
	core::array::from_fn(|r| if r < 8 { vorrq_u32(vshlq_u32(a[r], vdupq_n_s32(-(c as i32))), vshlq_u32(a[r + 8], vdupq_n_s32(32 - c as i32))) } else { sr(a[r], c as i32) })
}
#[inline(always)]
unsafe fn shlv64(a: [uint32x4_t; 16], c: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	core::array::from_fn(|r| {
		let c = vreinterpretq_s32_u32(vandq_u32(c[r % 8], vdupq_n_u32(63)));
		if r < 8 { vshlq_u32(a[r], c) } else { vorrq_u32(vshlq_u32(a[r], c), vshlq_u32(a[r - 8], vsubq_s32(c, vdupq_n_s32(32)))) }
	})
}
#[inline(always)]
unsafe fn shrv64(a: [uint32x4_t; 16], c: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	core::array::from_fn(|r| {
		let c = vreinterpretq_s32_u32(vandq_u32(c[r % 8], vdupq_n_u32(63)));
		if r < 8 { vorrq_u32(vshlq_u32(a[r], vnegq_s32(c)), vshlq_u32(a[r + 8], vsubq_s32(vdupq_n_s32(32), c))) } else { vshlq_u32(a[r], vnegq_s32(c)) }
	})
}
#[inline(always)]
unsafe fn sarv64(a: [uint32x4_t; 16], c: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let sr = |x: uint32x4_t, k: int32x4_t| vreinterpretq_u32_s32(vshlq_s32(vreinterpretq_s32_u32(x), vnegq_s32(k)));
	core::array::from_fn(|r| {
		let c = vreinterpretq_s32_u32(vandq_u32(c[r % 8], vdupq_n_u32(63)));
		if r < 8 {
			let big = vcgeq_s32(c, vdupq_n_s32(32));
			vbslq_u32(big, sr(a[r + 8], vsubq_s32(c, vdupq_n_s32(32))), vorrq_u32(vshlq_u32(a[r], vnegq_s32(c)), vshlq_u32(a[r + 8], vsubq_s32(vdupq_n_s32(32), c))))
		} else {
			sr(a[r], c)
		}
	})
}
/// Each lane's signed 32-bit value as 64 bits.
#[inline(always)]
unsafe fn sx64(a: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	core::array::from_fn(|r| if r < 8 { a[r] } else { vreinterpretq_u32_s32(vshrq_n_s32::<31>(vreinterpretq_s32_u32(a[r - 8]))) })
}
#[inline(always)]
unsafe fn lt64(a: [uint32x4_t; 16], b: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	core::array::from_fn(|r| vlt64q_u32(a[r], a[r + 8], b[r], b[r + 8]))
}
#[inline(always)]
unsafe fn lt64s(a: [uint32x4_t; 16], b: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	core::array::from_fn(|r| vlt64sq_u32(a[r], a[r + 8], b[r], b[r + 8]))
}
#[inline(always)]
unsafe fn ge64(a: [uint32x4_t; 16], b: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	core::array::from_fn(|r| vmvnq_u32(vlt64q_u32(a[r], a[r + 8], b[r], b[r + 8])))
}
#[inline(always)]
unsafe fn ge64s(a: [uint32x4_t; 16], b: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	core::array::from_fn(|r| vmvnq_u32(vlt64sq_u32(a[r], a[r + 8], b[r], b[r + 8])))
}
#[inline(always)]
unsafe fn eq64(a: [uint32x4_t; 16], b: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	core::array::from_fn(|r| veq64q_u32(a[r], a[r + 8], b[r], b[r + 8]))
}
#[inline(always)]
unsafe fn ne64(a: [uint32x4_t; 16], b: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	core::array::from_fn(|r| vmvnq_u32(veq64q_u32(a[r], a[r + 8], b[r], b[r + 8])))
}
#[inline(always)]
unsafe fn cat_w(a: [uint32x4_t; 8], b: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	core::array::from_fn(|r| if r < 8 { a[r] } else { b[r - 8] })
}
/// Registers' lanes as words, and words as registers' lanes.
#[inline(always)]
unsafe fn words8(a: [uint32x4_t; 8]) -> [u32; 32] {
    core::mem::transmute::<[uint32x4_t; 8], [u32; 32]>(a)
}
#[inline(always)]
unsafe fn regs8(a: [u32; 32]) -> [uint32x4_t; 8] {
    core::mem::transmute::<[u32; 32], [uint32x4_t; 8]>(a)
}
#[inline(always)]
unsafe fn words16(a: [uint32x4_t; 16]) -> [u32; 64] {
    core::mem::transmute::<[uint32x4_t; 16], [u32; 64]>(a)
}
#[inline(always)]
unsafe fn regs16(a: [u32; 64]) -> [uint32x4_t; 16] {
    core::mem::transmute::<[u32; 64], [uint32x4_t; 16]>(a)
}

/// `label_parents_inner`.
#[inline(always)]
unsafe fn b0_r0r1sr3r6o6gsi_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, arg1: *const u8, x2: *const u8, arg3: *const u8, arg6: *const u8, arg6_x5: *const u8, x7: u32, x8: u32, phase: u32, st: *mut u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x2.wrapping_add(40u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x2.wrapping_add(32u64 as usize) as *const u32).read_unaligned();
	let mut x9: u32 = 0;
	let mut x13: u32 = 0;
	let mut x19: u32 = 0;
	let [mut x10, mut x11, mut x12, mut x14, mut x15, mut x16, mut x17, mut x18] = [[Z; 8]; 8];
	let mut live = k;
	if phase > 0 {
		live = (st as *const [uint32x4_t; 8]).read_unaligned();
		if !any(&live) { return; }
	}
	if phase == 0 {
		'phase: {
			if ((a0) == (0u32)) {
				live = [Z; 8];
				break 'phase;
			}
			x9 = gid0;
			let t0 = [Z; 8];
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
						let mut x9_j: u32 = (x9).wrapping_add(j as u32);
						let t4 = words8(x10);
						let mut x10_j: u32 = t4[j];
						let t5 = words8(x11);
						let mut x11_j: u32 = t5[j];
						let t6 = words8(x12);
						let mut x12_j: u32 = t6[j];
						loop {
							if !((((x11_j).wrapping_sub(x10_j)) > (1u32))) { break; }
							x12_j = ((x10_j).wrapping_add(x11_j)).checked_div(2u32).unwrap_or(0);
							if (((((arg0.wrapping_add((((x12_j) as u64)).wrapping_mul(136u64) as usize).wrapping_add(8u64 as usize) as *const u32).read_unaligned()).checked_div(32u32).unwrap_or(0)).wrapping_add((2u32).wrapping_mul(x12_j))) <= (x9_j)) {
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
				let t10 = sub_r(x11, x10);
				let t11 = splat(1u32);
				let t12 = cgt_r(t10, t11);
				t1 = and_r(t1, t12);
				if !(any(&t1)) { break; }
				let t13 = add_r(x10, x11);
				x12 = core::array::from_fn(|r| vshlq_u32(t13[r], vdupq_n_s32(-1)));
				let t14 = ix_on(t1, x12);
				let t15 = ld_u32((arg0).wrapping_add((8u64) as usize) as *const u8, t14, 136);
				let t16: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t15[r], vdupq_n_s32(-5)));
				let t17 = splat(2u32);
				let t18 = mul_r(t17, x12);
				let t19 = add_r(t16, t18);
				let t20 = iota(x9);
				let t21 = cle_r(t19, t20);
				let t22 = and_r(t1, t21);
				{
					x10 = bsl_r(t22, x12, x10);
				}
				let t23 = bic_r(t1, t21);
				{
					x11 = bsl_r(t23, x12, x11);
				}
			}
			let t24 = ix_on(live, x10);
			let t25 = ld_u32((arg0).wrapping_add((8u64) as usize) as *const u8, t24, 136);
			let t26: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t25[r], vdupq_n_s32(-5)));
			let t27 = splat(2u32);
			let t28 = mul_r(t27, x10);
			x14 = add_r(t26, t28);
			let t29 = ix_on(live, x10);
			x15 = ld_u32((arg0).wrapping_add((4u64) as usize) as *const u8, t29, 136);
			let t30 = iota(x9);
			x16 = sub_r(t30, x14);
			let t31 = cge_r(t30, x14);
			let t32 = splat(a1);
			let t33 = clt_r(t30, t32);
			let t34 = and_r(t31, t33);
			let t35 = splat(32u32);
			let t36 = mul_r(x16, t35);
			let t37 = clt_r(t36, x15);
			x17 = and_r(t34, t37);
			let t38 = mvn_r(x17);
			let mut t39 = [Z; 8];
			let t40 = and_r(live, t38);
			let t41 = bic_r(live, t38);
			{
				t39 = bsl_r(t40, t0, t39);
			}
			{
				let t42 = mul_r(x16, t35);
				let t43 = add_r(t42, t35);
				let t44 = cle_r(t43, x15);
				let mut t45 = [Z; 8];
				let t46 = and_r(t41, t44);
				let t47 = bic_r(t41, t44);
				{
					let t48 = splat(4294967295u32);
					t45 = bsl_r(t46, t48, t45);
				}
				{
					let t49 = mul_r(x16, t35);
					let t50 = sub_r(x15, t49);
					let t51 = splat(1u32);
					let t52: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t51[r], vreinterpretq_s32_u32(vandq_u32(t50[r], vdupq_n_u32(31)))));
					let t53 = sub_r(t52, t51);
					t45 = bsl_r(t47, t53, t45);
				}
				t39 = bsl_r(t41, t45, t39);
			}
			x18 = t39;
			b1_r0sr3al136lllisr6o6_p(l, lid0, live, arg0, a0, arg3, arg0, x10, x14, x16, x18, x8, (x7).wrapping_mul(64u32), arg6, arg6_x5, 0u32, st.add(3072));
		}
		(st as *mut [uint32x4_t; 8]).write_unaligned(live);
		(st.add(256) as *mut u32).write_unaligned(x9);
		(st.add(512) as *mut [uint32x4_t; 8]).write_unaligned(x10);
		(st.add(1536) as *mut [uint32x4_t; 8]).write_unaligned(x14);
		(st.add(2048) as *mut [uint32x4_t; 8]).write_unaligned(x16);
		(st.add(2560) as *mut [uint32x4_t; 8]).write_unaligned(x18);
		(st.add(2816) as *mut u32).write_unaligned(x19);
	}
	if phase == 1 {
		x10 = (st.add(512) as *const [uint32x4_t; 8]).read_unaligned();
		x14 = (st.add(1536) as *const [uint32x4_t; 8]).read_unaligned();
		x16 = (st.add(2048) as *const [uint32x4_t; 8]).read_unaligned();
		x18 = (st.add(2560) as *const [uint32x4_t; 8]).read_unaligned();
		'phase: {
			b1_r0sr3al136lllisr6o6_p(l, lid0, live, arg0, a0, arg3, arg0, x10, x14, x16, x18, x8, (x7).wrapping_mul(64u32), arg6, arg6_x5, 1u32, st.add(3072));
		}
		(st as *mut [uint32x4_t; 8]).write_unaligned(live);
	}
	if phase == 2 {
		x10 = (st.add(512) as *const [uint32x4_t; 8]).read_unaligned();
		x14 = (st.add(1536) as *const [uint32x4_t; 8]).read_unaligned();
		x16 = (st.add(2048) as *const [uint32x4_t; 8]).read_unaligned();
		x18 = (st.add(2560) as *const [uint32x4_t; 8]).read_unaligned();
		'phase: {
			b1_r0sr3al136lllisr6o6_p(l, lid0, live, arg0, a0, arg3, arg0, x10, x14, x16, x18, x8, (x7).wrapping_mul(64u32), arg6, arg6_x5, 2u32, st.add(3072));
		}
		(st as *mut [uint32x4_t; 8]).write_unaligned(live);
	}
	if phase == 3 {
		x10 = (st.add(512) as *const [uint32x4_t; 8]).read_unaligned();
		x14 = (st.add(1536) as *const [uint32x4_t; 8]).read_unaligned();
		x16 = (st.add(2048) as *const [uint32x4_t; 8]).read_unaligned();
		x18 = (st.add(2560) as *const [uint32x4_t; 8]).read_unaligned();
		'phase: {
			b1_r0sr3al136lllisr6o6_p(l, lid0, live, arg0, a0, arg3, arg0, x10, x14, x16, x18, x8, (x7).wrapping_mul(64u32), arg6, arg6_x5, 3u32, st.add(3072));
		}
		(st as *mut [uint32x4_t; 8]).write_unaligned(live);
	}
	if phase == 4 {
		x10 = (st.add(512) as *const [uint32x4_t; 8]).read_unaligned();
		x14 = (st.add(1536) as *const [uint32x4_t; 8]).read_unaligned();
		x16 = (st.add(2048) as *const [uint32x4_t; 8]).read_unaligned();
		x18 = (st.add(2560) as *const [uint32x4_t; 8]).read_unaligned();
		'phase: {
			b1_r0sr3al136lllisr6o6_p(l, lid0, live, arg0, a0, arg3, arg0, x10, x14, x16, x18, x8, (x7).wrapping_mul(64u32), arg6, arg6_x5, 4u32, st.add(3072));
		}
		(st as *mut [uint32x4_t; 8]).write_unaligned(live);
	}
	if phase == 5 {
		x10 = (st.add(512) as *const [uint32x4_t; 8]).read_unaligned();
		x14 = (st.add(1536) as *const [uint32x4_t; 8]).read_unaligned();
		x16 = (st.add(2048) as *const [uint32x4_t; 8]).read_unaligned();
		x18 = (st.add(2560) as *const [uint32x4_t; 8]).read_unaligned();
		'phase: {
			b1_r0sr3al136lllisr6o6_p(l, lid0, live, arg0, a0, arg3, arg0, x10, x14, x16, x18, x8, (x7).wrapping_mul(64u32), arg6, arg6_x5, 5u32, st.add(3072));
		}
		(st as *mut [uint32x4_t; 8]).write_unaligned(live);
	}
	if phase == 6 {
		x9 = (st.add(256) as *const u32).read_unaligned();
		x10 = (st.add(512) as *const [uint32x4_t; 8]).read_unaligned();
		x14 = (st.add(1536) as *const [uint32x4_t; 8]).read_unaligned();
		x16 = (st.add(2048) as *const [uint32x4_t; 8]).read_unaligned();
		x18 = (st.add(2560) as *const [uint32x4_t; 8]).read_unaligned();
		x19 = (st.add(2816) as *const u32).read_unaligned();
		'phase: {
			b1_r0sr3al136lllisr6o6_p(l, lid0, live, arg0, a0, arg3, arg0, x10, x14, x16, x18, x8, (x7).wrapping_mul(64u32), arg6, arg6_x5, 6u32, st.add(3072));
			let t54 = iota(x9);
			let t55 = splat(a1);
			let t56 = clt_r(t54, t55);
			let t57 = and_r(live, t56);
			if any(&t57) {
				x19 = 0u32;
				loop {
					// Rounds of one condition: every lane goes on.
					if !(((x19) < (32u32))) { break; }
					let mut t58: [uint32x4_t; 8];
					if all(&t57) {
						let t59 = (arg6 as *const u32).add((x8.wrapping_add((x19).wrapping_mul(64u32))) as usize);
						t58 = [vld1q_u32(t59.add(0)), vld1q_u32(t59.add(4)), vld1q_u32(t59.add(8)), vld1q_u32(t59.add(12)), vld1q_u32(t59.add(16)), vld1q_u32(t59.add(20)), vld1q_u32(t59.add(24)), vld1q_u32(t59.add(28))];
					} else {
						let t60 = iota(x8.wrapping_add((x19).wrapping_mul(64u32)));
						let t61 = ix_on(t57, t60);
						let t62 = arg6 as *const u32;
						let mut t63 = [Z; 8];
						let t64 = words8(t61);
						t63 = ldj_u32(|j| t62.add(t64[j] as usize) as *const u8);
						t58 = t63;
					}
					if ((x9.wrapping_mul(32u32).wrapping_add(x19)) as u64) + 31 * ((32u32) as u64) <= u32::MAX as u64 {
						let t65 = (arg1 as *mut u32).add((x9.wrapping_mul(32u32).wrapping_add(x19)) as usize);
						let t66 = (32u32) as usize;
						stj_u32(t57, t58, |j| t65.add(j * t66) as *mut u8);
					} else {
						let t67: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(32u32).wrapping_add(x19)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(32u32)));
						let t68 = words8(t67);
						stj_u32(t57, t58, |j| (arg1 as *mut u32).add(t68[j] as usize) as *mut u8);
					}
					let t69 = x19;
					x19 = (x19).wrapping_add(1u32);
				}
			}
		}
	}
}

/// `label_parents_inner`.
#[inline(always)]
unsafe fn b0_r0r1sr3r6o6gsi_f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, x2: *const u8, arg3: *const u8, arg6: *const u8, arg6_x5: *const u8, x7: u32, x8: u32, phase: u32, st: *mut u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x2.wrapping_add(40u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x2.wrapping_add(32u64 as usize) as *const u32).read_unaligned();
	let mut x9: u32 = 0;
	let mut x13: u32 = 0;
	let mut x19: u32 = 0;
	let [mut x10, mut x11, mut x12, mut x14, mut x15, mut x16, mut x17, mut x18] = [[Z; 8]; 8];
	let mut live = splat(u32::MAX);
	if phase > 0 {
		live = (st as *const [uint32x4_t; 8]).read_unaligned();
		if !any(&live) { return; }
	}
	if phase == 0 {
		'phase: {
			if ((a0) == (0u32)) {
				live = [Z; 8];
				break 'phase;
			}
			x9 = gid0;
			let t0 = [Z; 8];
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
						let mut x9_j: u32 = (x9).wrapping_add(j as u32);
						let t4 = words8(x10);
						let mut x10_j: u32 = t4[j];
						let t5 = words8(x11);
						let mut x11_j: u32 = t5[j];
						let t6 = words8(x12);
						let mut x12_j: u32 = t6[j];
						loop {
							if !((((x11_j).wrapping_sub(x10_j)) > (1u32))) { break; }
							x12_j = ((x10_j).wrapping_add(x11_j)).checked_div(2u32).unwrap_or(0);
							if (((((arg0.wrapping_add((((x12_j) as u64)).wrapping_mul(136u64) as usize).wrapping_add(8u64 as usize) as *const u32).read_unaligned()).checked_div(32u32).unwrap_or(0)).wrapping_add((2u32).wrapping_mul(x12_j))) <= (x9_j)) {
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
				let t10 = sub_r(x11, x10);
				let t11 = splat(1u32);
				let t12 = cgt_r(t10, t11);
				t1 = and_r(t1, t12);
				if !(any(&t1)) { break; }
				let t13 = add_r(x10, x11);
				x12 = core::array::from_fn(|r| vshlq_u32(t13[r], vdupq_n_s32(-1)));
				let t14 = ix_on(t1, x12);
				let t15 = ld_u32((arg0).wrapping_add((8u64) as usize) as *const u8, t14, 136);
				let t16: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t15[r], vdupq_n_s32(-5)));
				let t17 = splat(2u32);
				let t18 = mul_r(t17, x12);
				let t19 = add_r(t16, t18);
				let t20 = iota(x9);
				let t21 = cle_r(t19, t20);
				let t22 = and_r(t1, t21);
				{
					x10 = bsl_r(t22, x12, x10);
				}
				let t23 = bic_r(t1, t21);
				{
					x11 = bsl_r(t23, x12, x11);
				}
			}
			let t24 = ld_u32((arg0).wrapping_add((8u64) as usize) as *const u8, x10, 136);
			let t25: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t24[r], vdupq_n_s32(-5)));
			let t26 = splat(2u32);
			let t27 = mul_r(t26, x10);
			x14 = add_r(t25, t27);
			x15 = ld_u32((arg0).wrapping_add((4u64) as usize) as *const u8, x10, 136);
			let t28 = iota(x9);
			x16 = sub_r(t28, x14);
			let t29 = cge_r(t28, x14);
			let t30 = splat(a1);
			let t31 = clt_r(t28, t30);
			let t32 = and_r(t29, t31);
			let t33 = splat(32u32);
			let t34 = mul_r(x16, t33);
			let t35 = clt_r(t34, x15);
			x17 = and_r(t32, t35);
			let t36 = mvn_r(x17);
			let mut t37 = [Z; 8];
			let t38 = mvn_r(t36);
			{
				t37 = bsl_r(t36, t0, t37);
			}
			{
				let t39 = mul_r(x16, t33);
				let t40 = add_r(t39, t33);
				let t41 = cle_r(t40, x15);
				let mut t42 = [Z; 8];
				let t43 = and_r(t38, t41);
				let t44 = bic_r(t38, t41);
				{
					let t45 = splat(4294967295u32);
					t42 = bsl_r(t43, t45, t42);
				}
				{
					let t46 = mul_r(x16, t33);
					let t47 = sub_r(x15, t46);
					let t48 = splat(1u32);
					let t49: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t48[r], vreinterpretq_s32_u32(vandq_u32(t47[r], vdupq_n_u32(31)))));
					let t50 = sub_r(t49, t48);
					t42 = bsl_r(t44, t50, t42);
				}
				t37 = bsl_r(t38, t42, t37);
			}
			x18 = t37;
			b1_r0sr3al136lllisr6o6_p(l, lid0, splat(u32::MAX), arg0, a0, arg3, arg0, x10, x14, x16, x18, x8, (x7).wrapping_mul(64u32), arg6, arg6_x5, 0u32, st.add(3072));
		}
		(st as *mut [uint32x4_t; 8]).write_unaligned(live);
		(st.add(256) as *mut u32).write_unaligned(x9);
		(st.add(512) as *mut [uint32x4_t; 8]).write_unaligned(x10);
		(st.add(1536) as *mut [uint32x4_t; 8]).write_unaligned(x14);
		(st.add(2048) as *mut [uint32x4_t; 8]).write_unaligned(x16);
		(st.add(2560) as *mut [uint32x4_t; 8]).write_unaligned(x18);
		(st.add(2816) as *mut u32).write_unaligned(x19);
	}
	if phase == 1 {
		x10 = (st.add(512) as *const [uint32x4_t; 8]).read_unaligned();
		x14 = (st.add(1536) as *const [uint32x4_t; 8]).read_unaligned();
		x16 = (st.add(2048) as *const [uint32x4_t; 8]).read_unaligned();
		x18 = (st.add(2560) as *const [uint32x4_t; 8]).read_unaligned();
		'phase: {
			b1_r0sr3al136lllisr6o6_p(l, lid0, live, arg0, a0, arg3, arg0, x10, x14, x16, x18, x8, (x7).wrapping_mul(64u32), arg6, arg6_x5, 1u32, st.add(3072));
		}
		(st as *mut [uint32x4_t; 8]).write_unaligned(live);
	}
	if phase == 2 {
		x10 = (st.add(512) as *const [uint32x4_t; 8]).read_unaligned();
		x14 = (st.add(1536) as *const [uint32x4_t; 8]).read_unaligned();
		x16 = (st.add(2048) as *const [uint32x4_t; 8]).read_unaligned();
		x18 = (st.add(2560) as *const [uint32x4_t; 8]).read_unaligned();
		'phase: {
			b1_r0sr3al136lllisr6o6_p(l, lid0, live, arg0, a0, arg3, arg0, x10, x14, x16, x18, x8, (x7).wrapping_mul(64u32), arg6, arg6_x5, 2u32, st.add(3072));
		}
		(st as *mut [uint32x4_t; 8]).write_unaligned(live);
	}
	if phase == 3 {
		x10 = (st.add(512) as *const [uint32x4_t; 8]).read_unaligned();
		x14 = (st.add(1536) as *const [uint32x4_t; 8]).read_unaligned();
		x16 = (st.add(2048) as *const [uint32x4_t; 8]).read_unaligned();
		x18 = (st.add(2560) as *const [uint32x4_t; 8]).read_unaligned();
		'phase: {
			b1_r0sr3al136lllisr6o6_p(l, lid0, live, arg0, a0, arg3, arg0, x10, x14, x16, x18, x8, (x7).wrapping_mul(64u32), arg6, arg6_x5, 3u32, st.add(3072));
		}
		(st as *mut [uint32x4_t; 8]).write_unaligned(live);
	}
	if phase == 4 {
		x10 = (st.add(512) as *const [uint32x4_t; 8]).read_unaligned();
		x14 = (st.add(1536) as *const [uint32x4_t; 8]).read_unaligned();
		x16 = (st.add(2048) as *const [uint32x4_t; 8]).read_unaligned();
		x18 = (st.add(2560) as *const [uint32x4_t; 8]).read_unaligned();
		'phase: {
			b1_r0sr3al136lllisr6o6_p(l, lid0, live, arg0, a0, arg3, arg0, x10, x14, x16, x18, x8, (x7).wrapping_mul(64u32), arg6, arg6_x5, 4u32, st.add(3072));
		}
		(st as *mut [uint32x4_t; 8]).write_unaligned(live);
	}
	if phase == 5 {
		x10 = (st.add(512) as *const [uint32x4_t; 8]).read_unaligned();
		x14 = (st.add(1536) as *const [uint32x4_t; 8]).read_unaligned();
		x16 = (st.add(2048) as *const [uint32x4_t; 8]).read_unaligned();
		x18 = (st.add(2560) as *const [uint32x4_t; 8]).read_unaligned();
		'phase: {
			b1_r0sr3al136lllisr6o6_p(l, lid0, live, arg0, a0, arg3, arg0, x10, x14, x16, x18, x8, (x7).wrapping_mul(64u32), arg6, arg6_x5, 5u32, st.add(3072));
		}
		(st as *mut [uint32x4_t; 8]).write_unaligned(live);
	}
	if phase == 6 {
		x9 = (st.add(256) as *const u32).read_unaligned();
		x10 = (st.add(512) as *const [uint32x4_t; 8]).read_unaligned();
		x14 = (st.add(1536) as *const [uint32x4_t; 8]).read_unaligned();
		x16 = (st.add(2048) as *const [uint32x4_t; 8]).read_unaligned();
		x18 = (st.add(2560) as *const [uint32x4_t; 8]).read_unaligned();
		x19 = (st.add(2816) as *const u32).read_unaligned();
		'phase: {
			b1_r0sr3al136lllisr6o6_p(l, lid0, live, arg0, a0, arg3, arg0, x10, x14, x16, x18, x8, (x7).wrapping_mul(64u32), arg6, arg6_x5, 6u32, st.add(3072));
			let t51 = iota(x9);
			let t52 = splat(a1);
			let t53 = clt_r(t51, t52);
			let t54 = and_r(live, t53);
			if any(&t54) {
				x19 = 0u32;
				loop {
					// Rounds of one condition: every lane goes on.
					if !(((x19) < (32u32))) { break; }
					let mut t55: [uint32x4_t; 8];
					if all(&t54) {
						let t56 = (arg6 as *const u32).add((x8.wrapping_add((x19).wrapping_mul(64u32))) as usize);
						t55 = [vld1q_u32(t56.add(0)), vld1q_u32(t56.add(4)), vld1q_u32(t56.add(8)), vld1q_u32(t56.add(12)), vld1q_u32(t56.add(16)), vld1q_u32(t56.add(20)), vld1q_u32(t56.add(24)), vld1q_u32(t56.add(28))];
					} else {
						let t57 = iota(x8.wrapping_add((x19).wrapping_mul(64u32)));
						let t58 = ix_on(t54, t57);
						let t59 = arg6 as *const u32;
						let mut t60 = [Z; 8];
						let t61 = words8(t58);
						t60 = ldj_u32(|j| t59.add(t61[j] as usize) as *const u8);
						t55 = t60;
					}
					if ((x9.wrapping_mul(32u32).wrapping_add(x19)) as u64) + 31 * ((32u32) as u64) <= u32::MAX as u64 {
						let t62 = (arg1 as *mut u32).add((x9.wrapping_mul(32u32).wrapping_add(x19)) as usize);
						let t63 = (32u32) as usize;
						stj_u32(t54, t55, |j| t62.add(j * t63) as *mut u8);
					} else {
						let t64: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(32u32).wrapping_add(x19)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(32u32)));
						let t65 = words8(t64);
						stj_u32(t54, t55, |j| (arg1 as *mut u32).add(t65[j] as usize) as *mut u8);
					}
					let t66 = x19;
					x19 = (x19).wrapping_add(1u32);
				}
			}
		}
	}
}

/// `phase_parents`.
#[inline(always)]
unsafe fn b1_r0sr3al136lllisr6o6_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: u32, arg3: *const u8, x3b: *const u8, x3i: [uint32x4_t; 8], x4: [uint32x4_t; 8], x5: [uint32x4_t; 8], x6: [uint32x4_t; 8], x7: u32, x8: u32, arg6: *const u8, arg6_x10: *const u8, phase: u32, st: *mut u8) {
	let mut x11: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let [mut x12, mut x13, mut x14, mut x15, mut x18, mut x19, mut x20, mut x21, mut x22, mut x25, mut x26, mut x27] = [[Z; 8]; 12];
	let mut live = k;
	if phase > 0 {
		live = (st as *const [uint32x4_t; 8]).read_unaligned();
		if !any(&live) { return; }
	}
	if phase == 0 {
		'phase: {
			let t0 = iota(x7);
			let t1 = [Z; 8];
			let t2 = ceq_r(t0, t1);
			let t3 = and_r(live, t2);
			{
				b2_o6s_p(l, lid0, t3, arg6_x10.wrapping_add((256u64).wrapping_mul(4u64) as usize), 0u32);
			}
		}
		(st as *mut [uint32x4_t; 8]).write_unaligned(live);
		(st.add(256) as *mut u32).write_unaligned(x11);
		(st.add(512) as *mut [uint32x4_t; 8]).write_unaligned(x12);
		(st.add(768) as *mut [uint32x4_t; 8]).write_unaligned(x13);
		(st.add(1024) as *mut [uint32x4_t; 8]).write_unaligned(x14);
		(st.add(1280) as *mut [uint32x4_t; 8]).write_unaligned(x15);
		(st.add(1536) as *mut u32).write_unaligned(x16);
		(st.add(1792) as *mut u32).write_unaligned(x17);
		(st.add(2048) as *mut [uint32x4_t; 8]).write_unaligned(x18);
		(st.add(2304) as *mut [uint32x4_t; 8]).write_unaligned(x19);
		(st.add(2560) as *mut [uint32x4_t; 8]).write_unaligned(x20);
		(st.add(2816) as *mut [uint32x4_t; 8]).write_unaligned(x21);
		(st.add(3072) as *mut [uint32x4_t; 8]).write_unaligned(x22);
		(st.add(3328) as *mut u32).write_unaligned(x23);
		(st.add(3584) as *mut u32).write_unaligned(x24);
		(st.add(3840) as *mut [uint32x4_t; 8]).write_unaligned(x25);
		(st.add(4096) as *mut [uint32x4_t; 8]).write_unaligned(x26);
		(st.add(4352) as *mut [uint32x4_t; 8]).write_unaligned(x27);
	}
	if phase == 1 {
		x11 = (st.add(256) as *const u32).read_unaligned();
		x12 = (st.add(512) as *const [uint32x4_t; 8]).read_unaligned();
		x13 = (st.add(768) as *const [uint32x4_t; 8]).read_unaligned();
		x14 = (st.add(1024) as *const [uint32x4_t; 8]).read_unaligned();
		x15 = (st.add(1280) as *const [uint32x4_t; 8]).read_unaligned();
		'phase: {
			x11 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x11) < (32u32))) { break; }
				let t4 = splat(32u32);
				let t5 = mul_r(x5, t4);
				let t6 = splat(x11);
				x12 = add_r(t5, t6);
				x13 = splat(4294967295u32);
				let t7: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x6[r], vnegq_s32(vdupq_n_s32(((x11) & 31) as i32))));
				let t8 = splat(1u32);
				let t9 = and_r(t7, t8);
				let t10 = [Z; 8];
				let t11 = cne_r(t9, t10);
				let t12 = cgt_r(x12, t10);
				let t13 = and_r(t11, t12);
				let t14 = and_r(live, t13);
				if any(&t14) {
					let t15 = b5_r3al136_p(l, lid0, t14, arg3, x3b, x3i);
					let t16 = sub_r(x12, t8);
					let t17 = b4_lal136l_p(l, lid0, t14, t15, x3b, x3i, t16);
					x14 = lo(t17);
					let t18 = and_r(x14, t8);
					let t19 = ceq_r(t18, t10);
					let mut t20 = [Z; 8];
					let t21 = and_r(t14, t19);
					let t22 = bic_r(t14, t19);
					{
						let t23 = sub_r(x12, t8);
						t20 = bsl_r(t21, t23, t20);
					}
					{
						let t24 = splat(2u32);
						let t25 = and_r(x14, t24);
						let t26 = cne_r(t25, t10);
						let mut t27 = [Z; 8];
						let t28 = and_r(t22, t26);
						let t29 = bic_r(t22, t26);
						{
							let t30: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x14[r], vnegq_s32(vdupq_n_s32(((2u32) & 31) as i32))));
							let t31 = sub_r(x12, t30);
							t27 = bsl_r(t28, t31, t27);
						}
						{
							let t32: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x14[r], vnegq_s32(vdupq_n_s32(((2u32) & 31) as i32))));
							let t33 = sub_r(x12, t32);
							let t34 = splat(2147483648u32);
							let t35 = orr_r(t34, t33);
							t27 = bsl_r(t29, t35, t27);
						}
						t20 = bsl_r(t22, t27, t20);
					}
					x13 = bsl_r(t14, t20, x13);
					let t36 = splat(2147483648u32);
					let t37 = and_r(x13, t36);
					let t38 = cne_r(t37, t10);
					let t39 = splat(!(2147483648u32));
					let t40 = and_r(x13, t39);
					let t41: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t40[r], vdupq_n_s32(-5)));
					let t42 = add_r(x4, t41);
					let t43 = splat(x8);
					let t44 = clt_r(t42, t43);
					let t45 = and_r(t38, t44);
					let t46 = and_r(t14, t45);
					if any(&t46) {
						x15 = b6_o6s_p(l, lid0, t46, arg6_x10.wrapping_add((256u64).wrapping_mul(4u64) as usize), 1u32);
						let t47 = splat(256u32);
						let t48 = clt_r(x15, t47);
						let t49 = and_r(t46, t48);
						{
							let t50: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x7.wrapping_mul(32u32).wrapping_add(x11)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(32u32)));
							let t51 = words8(x15);
							stj_u32(t49, t50, |j| (arg6_x10 as *mut u32).add(t51[j] as usize) as *mut u8);
						}
						let t52 = bic_r(t46, t48);
						if any(&t52) {
							let t53 = splat(!(2147483648u32));
							let t54 = and_r(x13, t53);
							let t55 = b7_r3al136l_p(l, lid0, t52, arg3, x3b, x3i, t54);
							x13 = bsl_r(t52, t55, x13);
						}
					}
				}
				let t56 = (arg6 as *mut u32).add((x7.wrapping_add((x11).wrapping_mul(64u32))) as usize);
				if all(&live) {
					vst1q_u32(t56.add(0), x13[0]);
					vst1q_u32(t56.add(4), x13[1]);
					vst1q_u32(t56.add(8), x13[2]);
					vst1q_u32(t56.add(12), x13[3]);
					vst1q_u32(t56.add(16), x13[4]);
					vst1q_u32(t56.add(20), x13[5]);
					vst1q_u32(t56.add(24), x13[6]);
					vst1q_u32(t56.add(28), x13[7]);
				} else {
					stj_u32(live, x13, |j| t56.add(j) as *mut u8);
				}
				let t57 = x11;
				x11 = (x11).wrapping_add(1u32);
			}
		}
		(st as *mut [uint32x4_t; 8]).write_unaligned(live);
	}
	if phase == 2 {
		x16 = (st.add(1536) as *const u32).read_unaligned();
		x17 = (st.add(1792) as *const u32).read_unaligned();
		x18 = (st.add(2048) as *const [uint32x4_t; 8]).read_unaligned();
		x19 = (st.add(2304) as *const [uint32x4_t; 8]).read_unaligned();
		x20 = (st.add(2560) as *const [uint32x4_t; 8]).read_unaligned();
		x21 = (st.add(2816) as *const [uint32x4_t; 8]).read_unaligned();
		x22 = (st.add(3072) as *const [uint32x4_t; 8]).read_unaligned();
		'phase: {
			let t58 = b9_o6_p(l, lid0, live, arg6_x10.wrapping_add((256u64).wrapping_mul(4u64) as usize));
			x16 = b8_ss_p(l, lid0, live, t58, 256u32);
			x17 = x7;
			let mut t59 = live;
			loop {
				// Lanes part: each its own rounds.
				let t60 = iota(x17);
				let t61 = splat(x16);
				let t62 = clt_r(t60, t61);
				t59 = and_r(t59, t62);
				if !(any(&t59)) { break; }
				let mut t63: [uint32x4_t; 8];
				if all(&t59) {
					let t64 = (arg6_x10 as *const u32).add((x17) as usize);
					t63 = [vld1q_u32(t64.add(0)), vld1q_u32(t64.add(4)), vld1q_u32(t64.add(8)), vld1q_u32(t64.add(12)), vld1q_u32(t64.add(16)), vld1q_u32(t64.add(20)), vld1q_u32(t64.add(24)), vld1q_u32(t64.add(28))];
				} else {
					let t65 = ix_on(t59, t60);
					let t66 = arg6_x10 as *const u32;
					let mut t67 = [Z; 8];
					let t68 = words8(t65);
					t67 = ldj_u32(|j| t66.add(t68[j] as usize) as *const u8);
					t63 = t67;
				}
				x18 = t63;
				let t69: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x18[r], vdupq_n_s32(-5)));
				let t70 = splat(x8);
				x19 = add_r(t70, t69);
				x20 = [Z; 8];
				x21 = splat(x1);
				let mut t71 = t59;
				loop {
					let t72 = bits(&t71);
					if t72.count_ones() <= 2 {
						let mut t73 = t72;
						while t73 != 0 {
							let j = t73.trailing_zeros() as usize;
							t73 &= t73 - 1;
							let t74 = words8(x19);
							let mut x19_j: u32 = t74[j];
							let t75 = words8(x20);
							let mut x20_j: u32 = t75[j];
							let t76 = words8(x21);
							let mut x21_j: u32 = t76[j];
							let t77 = words8(x22);
							let mut x22_j: u32 = t77[j];
							loop {
								if !((((x21_j).wrapping_sub(x20_j)) > (1u32))) { break; }
								x22_j = ((x20_j).wrapping_add(x21_j)).checked_div(2u32).unwrap_or(0);
								if (((((arg0.wrapping_add((((x22_j) as u64)).wrapping_mul(136u64) as usize).wrapping_add(8u64 as usize) as *const u32).read_unaligned()).checked_div(32u32).unwrap_or(0)).wrapping_add((2u32).wrapping_mul(x22_j))) <= (x19_j)) {
									x20_j = x22_j;
								} else {
									x21_j = x22_j;
								}
							}
							let mut t78 = words8(x20);
							t78[j] = x20_j as u32;
							x20 = regs8(t78);
							let mut t79 = words8(x21);
							t79[j] = x21_j as u32;
							x21 = regs8(t79);
							let mut t80 = words8(x22);
							t80[j] = x22_j as u32;
							x22 = regs8(t80);
						}
						break;
					}
					// Lanes part: each its own rounds.
					let t81 = sub_r(x21, x20);
					let t82 = splat(1u32);
					let t83 = cgt_r(t81, t82);
					t71 = and_r(t71, t83);
					if !(any(&t71)) { break; }
					let t84 = add_r(x20, x21);
					x22 = core::array::from_fn(|r| vshlq_u32(t84[r], vdupq_n_s32(-1)));
					let t85 = ix_on(t71, x22);
					let t86 = ld_u32((arg0).wrapping_add((8u64) as usize) as *const u8, t85, 136);
					let t87: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t86[r], vdupq_n_s32(-5)));
					let t88 = splat(2u32);
					let t89 = mul_r(t88, x22);
					let t90 = add_r(t87, t89);
					let t91 = cle_r(t90, x19);
					let t92 = and_r(t71, t91);
					{
						x20 = bsl_r(t92, x22, x20);
					}
					let t93 = bic_r(t71, t91);
					{
						x21 = bsl_r(t93, x22, x21);
					}
				}
				let t94: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x18[r], vdupq_n_u32(31u32)));
				let t95 = splat(64u32);
				let t96 = mul_r(t94, t95);
				let t97: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x18[r], vdupq_n_s32(-5)));
				let t98 = add_r(t96, t97);
				let t99 = ix_on(t59, t98);
				let t100 = arg6 as *const u32;
				let mut t101 = [Z; 8];
				let t102 = words8(t99);
				t101 = ldj_u32(|j| t100.add(t102[j] as usize) as *const u8);
				let t103 = splat(!(2147483648u32));
				let t104 = and_r(t101, t103);
				let t105 = b7_r3al136r0l_p(l, lid0, t59, arg3, arg0, x20, t104);
				let t106: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x18[r], vdupq_n_u32(31u32)));
				let t107 = mul_r(t106, t95);
				let t108: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x18[r], vdupq_n_s32(-5)));
				let t109 = add_r(t107, t108);
				let t110 = words8(t109);
				stj_u32(t59, t105, |j| (arg6 as *mut u32).add(t110[j] as usize) as *mut u8);
				let t111 = and_r(t59, live);
				x17 = x17.wrapping_add(64u32);
			}
		}
		(st as *mut [uint32x4_t; 8]).write_unaligned(live);
	}
	if phase == 3 {
		x23 = (st.add(3328) as *const u32).read_unaligned();
		x24 = (st.add(3584) as *const u32).read_unaligned();
		x25 = (st.add(3840) as *const [uint32x4_t; 8]).read_unaligned();
		x26 = (st.add(4096) as *const [uint32x4_t; 8]).read_unaligned();
		x27 = (st.add(4352) as *const [uint32x4_t; 8]).read_unaligned();
		'phase: {
			x23 = 0u32;
			x24 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x24) < (32u32))) { break; }
				let mut t112 = [Z; 8];
				let mut t113: [uint32x4_t; 8];
				if all(&live) {
					let t114 = (arg6 as *const u32).add((x7.wrapping_add((x24).wrapping_mul(64u32))) as usize);
					t113 = [vld1q_u32(t114.add(0)), vld1q_u32(t114.add(4)), vld1q_u32(t114.add(8)), vld1q_u32(t114.add(12)), vld1q_u32(t114.add(16)), vld1q_u32(t114.add(20)), vld1q_u32(t114.add(24)), vld1q_u32(t114.add(28))];
				} else {
					let t115 = iota(x7.wrapping_add((x24).wrapping_mul(64u32)));
					let t116 = ix_on(live, t115);
					let t117 = arg6 as *const u32;
					let mut t118 = [Z; 8];
					let t119 = words8(t116);
					t118 = ldj_u32(|j| t117.add(t119[j] as usize) as *const u8);
					t113 = t118;
				}
				x25 = t113;
				let t120 = splat(4294967295u32);
				let t121 = ceq_r(x25, t120);
				let t122 = splat(2147483648u32);
				let t123 = and_r(x25, t122);
				let t124 = [Z; 8];
				let t125 = ceq_r(t123, t124);
				let t126 = orr_r(t121, t125);
				let t127 = and_r(live, t126);
				if any(&t127) {
					t112 = orr_r(t112, t127);
				}
				let t128: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(live[r], live[r]), t112[r]));
				if any(&t128) {
					let t129 = splat(!(2147483648u32));
					let t130 = and_r(x25, t129);
					x26 = bsl_r(t128, t130, x26);
					let t131: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x26[r], vdupq_n_s32(-5)));
					let t132 = add_r(x4, t131);
					x27 = bsl_r(t128, t132, x27);
					let t133 = splat(x8);
					let t134 = cge_r(x27, t133);
					let t135 = splat((x8).wrapping_add(64u32));
					let t136 = clt_r(x27, t135);
					let t137 = and_r(t134, t136);
					let t138 = and_r(t128, t137);
					if any(&t138) {
						let t139: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x26[r], vdupq_n_u32(31u32)));
						let t140 = splat(64u32);
						let t141 = mul_r(t139, t140);
						let t142 = splat(x8);
						let t143 = sub_r(x27, t142);
						let t144 = add_r(t141, t143);
						let t145 = ix_on(t138, t144);
						let t146 = arg6 as *const u32;
						let mut t147 = [Z; 8];
						let t148 = words8(t145);
						t147 = ldj_u32(|j| t146.add(t148[j] as usize) as *const u8);
						let t149 = (arg6 as *mut u32).add((x7.wrapping_add((x24).wrapping_mul(64u32))) as usize);
						if all(&t138) {
							vst1q_u32(t149.add(0), t147[0]);
							vst1q_u32(t149.add(4), t147[1]);
							vst1q_u32(t149.add(8), t147[2]);
							vst1q_u32(t149.add(12), t147[3]);
							vst1q_u32(t149.add(16), t147[4]);
							vst1q_u32(t149.add(20), t147[5]);
							vst1q_u32(t149.add(24), t147[6]);
							vst1q_u32(t149.add(28), t147[7]);
						} else {
							stj_u32(t138, t147, |j| t149.add(j) as *mut u8);
						}
					}
				}
				let t150 = x24;
				x24 = (x24).wrapping_add(1u32);
			}
		}
		(st as *mut [uint32x4_t; 8]).write_unaligned(live);
		(st.add(3328) as *mut u32).write_unaligned(x23);
		(st.add(3584) as *mut u32).write_unaligned(x24);
		(st.add(3840) as *mut [uint32x4_t; 8]).write_unaligned(x25);
		(st.add(4096) as *mut [uint32x4_t; 8]).write_unaligned(x26);
		(st.add(4352) as *mut [uint32x4_t; 8]).write_unaligned(x27);
	}
	if phase == 4 {
		x23 = (st.add(3328) as *const u32).read_unaligned();
		x24 = (st.add(3584) as *const u32).read_unaligned();
		x25 = (st.add(3840) as *const [uint32x4_t; 8]).read_unaligned();
		x26 = (st.add(4096) as *const [uint32x4_t; 8]).read_unaligned();
		x27 = (st.add(4352) as *const [uint32x4_t; 8]).read_unaligned();
		'phase: {
			x23 = 1u32;
			x24 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x24) < (32u32))) { break; }
				let mut t151 = [Z; 8];
				let mut t152: [uint32x4_t; 8];
				if all(&live) {
					let t153 = (arg6 as *const u32).add((x7.wrapping_add((x24).wrapping_mul(64u32))) as usize);
					t152 = [vld1q_u32(t153.add(0)), vld1q_u32(t153.add(4)), vld1q_u32(t153.add(8)), vld1q_u32(t153.add(12)), vld1q_u32(t153.add(16)), vld1q_u32(t153.add(20)), vld1q_u32(t153.add(24)), vld1q_u32(t153.add(28))];
				} else {
					let t154 = iota(x7.wrapping_add((x24).wrapping_mul(64u32)));
					let t155 = ix_on(live, t154);
					let t156 = arg6 as *const u32;
					let mut t157 = [Z; 8];
					let t158 = words8(t155);
					t157 = ldj_u32(|j| t156.add(t158[j] as usize) as *const u8);
					t152 = t157;
				}
				x25 = t152;
				let t159 = splat(4294967295u32);
				let t160 = ceq_r(x25, t159);
				let t161 = splat(2147483648u32);
				let t162 = and_r(x25, t161);
				let t163 = [Z; 8];
				let t164 = ceq_r(t162, t163);
				let t165 = orr_r(t160, t164);
				let t166 = and_r(live, t165);
				if any(&t166) {
					t151 = orr_r(t151, t166);
				}
				let t167: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(live[r], live[r]), t151[r]));
				if any(&t167) {
					let t168 = splat(!(2147483648u32));
					let t169 = and_r(x25, t168);
					x26 = bsl_r(t167, t169, x26);
					let t170: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x26[r], vdupq_n_s32(-5)));
					let t171 = add_r(x4, t170);
					x27 = bsl_r(t167, t171, x27);
					let t172 = splat(x8);
					let t173 = cge_r(x27, t172);
					let t174 = splat((x8).wrapping_add(64u32));
					let t175 = clt_r(x27, t174);
					let t176 = and_r(t173, t175);
					let t177 = and_r(t167, t176);
					if any(&t177) {
						let t178: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x26[r], vdupq_n_u32(31u32)));
						let t179 = splat(64u32);
						let t180 = mul_r(t178, t179);
						let t181 = splat(x8);
						let t182 = sub_r(x27, t181);
						let t183 = add_r(t180, t182);
						let t184 = ix_on(t177, t183);
						let t185 = arg6 as *const u32;
						let mut t186 = [Z; 8];
						let t187 = words8(t184);
						t186 = ldj_u32(|j| t185.add(t187[j] as usize) as *const u8);
						let t188 = (arg6 as *mut u32).add((x7.wrapping_add((x24).wrapping_mul(64u32))) as usize);
						if all(&t177) {
							vst1q_u32(t188.add(0), t186[0]);
							vst1q_u32(t188.add(4), t186[1]);
							vst1q_u32(t188.add(8), t186[2]);
							vst1q_u32(t188.add(12), t186[3]);
							vst1q_u32(t188.add(16), t186[4]);
							vst1q_u32(t188.add(20), t186[5]);
							vst1q_u32(t188.add(24), t186[6]);
							vst1q_u32(t188.add(28), t186[7]);
						} else {
							stj_u32(t177, t186, |j| t188.add(j) as *mut u8);
						}
					}
				}
				let t189 = x24;
				x24 = (x24).wrapping_add(1u32);
			}
		}
		(st as *mut [uint32x4_t; 8]).write_unaligned(live);
		(st.add(3328) as *mut u32).write_unaligned(x23);
		(st.add(3584) as *mut u32).write_unaligned(x24);
		(st.add(3840) as *mut [uint32x4_t; 8]).write_unaligned(x25);
		(st.add(4096) as *mut [uint32x4_t; 8]).write_unaligned(x26);
		(st.add(4352) as *mut [uint32x4_t; 8]).write_unaligned(x27);
	}
	if phase == 5 {
		x23 = (st.add(3328) as *const u32).read_unaligned();
		x24 = (st.add(3584) as *const u32).read_unaligned();
		x25 = (st.add(3840) as *const [uint32x4_t; 8]).read_unaligned();
		x26 = (st.add(4096) as *const [uint32x4_t; 8]).read_unaligned();
		x27 = (st.add(4352) as *const [uint32x4_t; 8]).read_unaligned();
		'phase: {
			x23 = 2u32;
			x24 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x24) < (32u32))) { break; }
				let mut t190 = [Z; 8];
				let mut t191: [uint32x4_t; 8];
				if all(&live) {
					let t192 = (arg6 as *const u32).add((x7.wrapping_add((x24).wrapping_mul(64u32))) as usize);
					t191 = [vld1q_u32(t192.add(0)), vld1q_u32(t192.add(4)), vld1q_u32(t192.add(8)), vld1q_u32(t192.add(12)), vld1q_u32(t192.add(16)), vld1q_u32(t192.add(20)), vld1q_u32(t192.add(24)), vld1q_u32(t192.add(28))];
				} else {
					let t193 = iota(x7.wrapping_add((x24).wrapping_mul(64u32)));
					let t194 = ix_on(live, t193);
					let t195 = arg6 as *const u32;
					let mut t196 = [Z; 8];
					let t197 = words8(t194);
					t196 = ldj_u32(|j| t195.add(t197[j] as usize) as *const u8);
					t191 = t196;
				}
				x25 = t191;
				let t198 = splat(4294967295u32);
				let t199 = ceq_r(x25, t198);
				let t200 = splat(2147483648u32);
				let t201 = and_r(x25, t200);
				let t202 = [Z; 8];
				let t203 = ceq_r(t201, t202);
				let t204 = orr_r(t199, t203);
				let t205 = and_r(live, t204);
				if any(&t205) {
					t190 = orr_r(t190, t205);
				}
				let t206: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(live[r], live[r]), t190[r]));
				if any(&t206) {
					let t207 = splat(!(2147483648u32));
					let t208 = and_r(x25, t207);
					x26 = bsl_r(t206, t208, x26);
					let t209: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x26[r], vdupq_n_s32(-5)));
					let t210 = add_r(x4, t209);
					x27 = bsl_r(t206, t210, x27);
					let t211 = splat(x8);
					let t212 = cge_r(x27, t211);
					let t213 = splat((x8).wrapping_add(64u32));
					let t214 = clt_r(x27, t213);
					let t215 = and_r(t212, t214);
					let t216 = and_r(t206, t215);
					if any(&t216) {
						let t217: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x26[r], vdupq_n_u32(31u32)));
						let t218 = splat(64u32);
						let t219 = mul_r(t217, t218);
						let t220 = splat(x8);
						let t221 = sub_r(x27, t220);
						let t222 = add_r(t219, t221);
						let t223 = ix_on(t216, t222);
						let t224 = arg6 as *const u32;
						let mut t225 = [Z; 8];
						let t226 = words8(t223);
						t225 = ldj_u32(|j| t224.add(t226[j] as usize) as *const u8);
						let t227 = (arg6 as *mut u32).add((x7.wrapping_add((x24).wrapping_mul(64u32))) as usize);
						if all(&t216) {
							vst1q_u32(t227.add(0), t225[0]);
							vst1q_u32(t227.add(4), t225[1]);
							vst1q_u32(t227.add(8), t225[2]);
							vst1q_u32(t227.add(12), t225[3]);
							vst1q_u32(t227.add(16), t225[4]);
							vst1q_u32(t227.add(20), t225[5]);
							vst1q_u32(t227.add(24), t225[6]);
							vst1q_u32(t227.add(28), t225[7]);
						} else {
							stj_u32(t216, t225, |j| t227.add(j) as *mut u8);
						}
					}
				}
				let t228 = x24;
				x24 = (x24).wrapping_add(1u32);
			}
		}
		(st as *mut [uint32x4_t; 8]).write_unaligned(live);
	}
	if phase == 6 {
		'phase: {
		}
	}
}

/// `ukl_atomic_store_local`.
#[inline(always)]
unsafe fn b2_o6s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg6_x0: *const u8, x1: u32) {
	let mut live = k;
	if !any(&live) { return; }
	(arg6_x0 as *mut u32).write_unaligned(x1);
}

/// `clif_tape_slot`.
#[inline(always)]
unsafe fn b4_lal136l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	res = b10_lal136l_p(l, lid0, live, x0, x1b, x1i, x2);
	return res;
}

/// `tape_doc`.
#[inline(always)]
unsafe fn b5_r3al136_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg3: *const u8, x1b: *const u8, x1i: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = ix_on(live, x1i);
	let t1 = ld_u32((x1b).wrapping_add((124u64) as usize) as *const u8, t0, 136);
	let t2: [uint32x4_t; 8] = lo(t1);
	let t3 = shl64(cat_w(t2, [Z; 8]), ((32u64) as u32));
	let t4 = ix_on(live, x1i);
	let t5 = ld_u32(x1b as *const u8, t4, 136);
	let t6: [uint32x4_t; 8] = lo(t5);
	let t7 = orr_r(t3, cat_w(t6, [Z; 8]));
	let t8 = cat_w(live, live);
	let t9 = and_r(t7, t8);
	res = add64(splat64(((arg3) as usize as u64)), t9);
	return res;
}

/// `tape_doc`.
#[inline(always)]
unsafe fn b5_r3al136r0_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg3: *const u8, arg0: *const u8, x1i: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = ix_on(live, x1i);
	let t1 = ld_u32((arg0).wrapping_add((124u64) as usize) as *const u8, t0, 136);
	let t2: [uint32x4_t; 8] = lo(t1);
	let t3 = shl64(cat_w(t2, [Z; 8]), ((32u64) as u32));
	let t4 = ix_on(live, x1i);
	let t5 = ld_u32(arg0 as *const u8, t4, 136);
	let t6: [uint32x4_t; 8] = lo(t5);
	let t7 = orr_r(t3, cat_w(t6, [Z; 8]));
	let t8 = cat_w(live, live);
	let t9 = and_r(t7, t8);
	res = add64(splat64(((arg3) as usize as u64)), t9);
	return res;
}

/// `ukl_atomic_add_local`.
#[inline(always)]
unsafe fn b6_o6s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg6_x0: *const u8, x1: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let mut t0 = [0u32; 32];
	for r in 0..8 { vst1q_u32(t0.as_mut_ptr().add(4 * r), live[r]); }
	let mut t1 = [0u32; 32];
	let mut t2 = 0u32;
	for j in 0..32 { t1[j] = t2; t2 += t0[j] & 1; }
	let t3: [uint32x4_t; 8] = [vld1q_u32(t1.as_ptr().add(0)), vld1q_u32(t1.as_ptr().add(4)), vld1q_u32(t1.as_ptr().add(8)), vld1q_u32(t1.as_ptr().add(12)), vld1q_u32(t1.as_ptr().add(16)), vld1q_u32(t1.as_ptr().add(20)), vld1q_u32(t1.as_ptr().add(24)), vld1q_u32(t1.as_ptr().add(28))];
	let t4 = AtomicU32::from_ptr(arg6_x0 as *mut u32).fetch_add((x1).wrapping_mul(t2), Relaxed);
	res = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(t4), t3[r], vdupq_n_u32(x1)));
	return res;
}

/// `tape_parent`.
#[inline(always)]
unsafe fn b7_r3al136l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg3: *const u8, x1b: *const u8, x1i: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = b5_r3al136_p(l, lid0, live, arg3, x1b, x1i);
	res = b11_lal136l_p(l, lid0, live, t0, x1b, x1i, x2);
	return res;
}

/// `tape_parent`.
#[inline(always)]
unsafe fn b7_r3al136r0l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg3: *const u8, arg0: *const u8, x1i: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = b5_r3al136r0_p(l, lid0, live, arg3, arg0, x1i);
	res = b11_lal136r0l_p(l, lid0, live, t0, arg0, x1i, x2);
	return res;
}

/// `ukl_min`.
#[inline(always)]
unsafe fn b8_ss_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: u32, x1: u32) -> u32 {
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
unsafe fn b9_o6_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg6_x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (arg6_x0 as *const u32).read_unaligned();
	return res;
}

/// `clif_f16_slot`.
#[inline(always)]
unsafe fn b10_lal136l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	res = b12_lal136sl_p(l, lid0, live, x0, x1b, x1i, 0u32, x2);
	return res;
}

/// `clif_f16_slot`.
#[inline(always)]
unsafe fn b10_lal136r0l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], arg0: *const u8, x1i: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	res = b12_lal136r0sl_p(l, lid0, live, x0, arg0, x1i, 0u32, x2);
	return res;
}

/// `clif_tape_parent`.
#[inline(always)]
unsafe fn b11_lal136l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	res = b13_lal136l_p(l, lid0, live, x0, x1b, x1i, x2);
	return res;
}

/// `clif_tape_parent`.
#[inline(always)]
unsafe fn b11_lal136r0l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], arg0: *const u8, x1i: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	res = b13_lal136r0l_p(l, lid0, live, x0, arg0, x1i, x2);
	return res;
}

/// `clif_f16_get`.
#[inline(always)]
unsafe fn b12_lal136sl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: [uint32x4_t; 8], x2: u32, x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let [mut x4, mut x5] = [[Z; 8]; 2];
	let [mut x6, mut x7] = [[Z; 16]; 2];
	let mut live = k;
	let mut res = [Z; 16];
	x4 = b14_lal136s_p(l, lid0, live, x0, x1b, x1i, x2);
	let t0: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32(((10u32) & 31) as i32))));
	x5 = b15_lal136sl_p(l, lid0, live, x0, x1b, x1i, (1u32).wrapping_add(x2), t0);
	x6 = b16_l_p(l, lid0, live, x4);
	let t1 = splat(1023u32);
	let t2 = and_r(x3, t1);
	let t3 = mul_r(t2, x4);
	let t4 = b17_lal136lls_p(l, lid0, live, x0, x1b, x1i, x5, t3, 8u32);
	x7 = and_r(t4, x6);
	let t5 = eq64(x7, x6);
	let mut t6 = [Z; 16];
	let t7 = and_r(live, t5);
	let t8 = bic_r(live, t5);
	if any(&t7) {
		let t9: [uint32x4_t; 16];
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
				let t16 = splat64((((((t11[32 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8)) as usize as u64));
				let t17 = splat(t13[j]);
				let t18 = b18_lssl_p(l, lid0, splat(u32::MAX), t16, (x1b as *const u8).wrapping_add(((t12[j]) as usize).wrapping_mul(136)), (x2).wrapping_add(1u32), t17);
				t14[j] = vgetq_lane_u32::<0>(t18[0]);
				t14[32 + j] = vgetq_lane_u32::<0>(t18[8]);
			}
			t9 = regs16(t14);
		} else {
			t9 = b18_lal136sl_p(l, lid0, t7, x0, x1b, x1i, (x2).wrapping_add(1u32), x3);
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
unsafe fn b12_lal136r0sl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], arg0: *const u8, x1i: [uint32x4_t; 8], x2: u32, x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let [mut x4, mut x5] = [[Z; 8]; 2];
	let [mut x6, mut x7] = [[Z; 16]; 2];
	let mut live = k;
	let mut res = [Z; 16];
	x4 = b14_lal136r0s_p(l, lid0, live, x0, arg0, x1i, x2);
	let t0: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32(((10u32) & 31) as i32))));
	x5 = b15_lal136r0sl_p(l, lid0, live, x0, arg0, x1i, (1u32).wrapping_add(x2), t0);
	x6 = b16_l_p(l, lid0, live, x4);
	let t1 = splat(1023u32);
	let t2 = and_r(x3, t1);
	let t3 = mul_r(t2, x4);
	let t4 = b17_lal136r0lls_p(l, lid0, live, x0, arg0, x1i, x5, t3, 8u32);
	x7 = and_r(t4, x6);
	let t5 = eq64(x7, x6);
	let mut t6 = [Z; 16];
	let t7 = and_r(live, t5);
	let t8 = bic_r(live, t5);
	if any(&t7) {
		let t9: [uint32x4_t; 16];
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
				let t16 = splat64((((((t11[32 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8)) as usize as u64));
				let t17 = splat(t13[j]);
				let t18 = b18_lssl_p(l, lid0, splat(u32::MAX), t16, (arg0 as *const u8).wrapping_add(((t12[j]) as usize).wrapping_mul(136)), (x2).wrapping_add(1u32), t17);
				t14[j] = vgetq_lane_u32::<0>(t18[0]);
				t14[32 + j] = vgetq_lane_u32::<0>(t18[8]);
			}
			t9 = regs16(t14);
		} else {
			t9 = b18_lal136r0sl_p(l, lid0, t7, x0, arg0, x1i, (x2).wrapping_add(1u32), x3);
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
unsafe fn b13_lal136l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	x3 = b19_lal136l_p(l, lid0, live, x0, x1b, x1i, x2);
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = and_r(x3, splat64((1u64).wrapping_shl((32u64) as u32)));
		let t2 = ne64(t1, splat64(0u64));
		t0 = and_r(t0, t2);
		if !(any(&t0)) { break; }
		let t3: [uint32x4_t; 8] = lo(x3);
		let t4 = b19_lal136l_p(l, lid0, t0, x0, x1b, x1i, t3);
		x3 = bsl_w(t0, t4, x3);
	}
	res = lo(x3);
	return res;
}

/// `clif_f16_parent`.
#[inline(always)]
unsafe fn b13_lal136r0l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], arg0: *const u8, x1i: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	x3 = b19_lal136r0l_p(l, lid0, live, x0, arg0, x1i, x2);
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = and_r(x3, splat64((1u64).wrapping_shl((32u64) as u32)));
		let t2 = ne64(t1, splat64(0u64));
		t0 = and_r(t0, t2);
		if !(any(&t0)) { break; }
		let t3: [uint32x4_t; 8] = lo(x3);
		let t4 = b19_lal136r0l_p(l, lid0, t0, x0, arg0, x1i, t3);
		x3 = bsl_w(t0, t4, x3);
	}
	res = lo(x3);
	return res;
}

/// `clif_f16_width`.
#[inline(always)]
unsafe fn b14_lal136s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: [uint32x4_t; 8], x2: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = b20_lal136s_p(l, lid0, live, x0, x1b, x1i, 16u32);
	let t1: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t0[r], vnegq_s32(vdupq_n_s32((((4u32).wrapping_mul(x2)) & 31) as i32))));
	let t2 = splat(15u32);
	res = and_r(t1, t2);
	return res;
}

/// `clif_f16_width`.
#[inline(always)]
unsafe fn b14_lal136r0s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], arg0: *const u8, x1i: [uint32x4_t; 8], x2: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = b20_lal136r0s_p(l, lid0, live, x0, arg0, x1i, 16u32);
	let t1: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t0[r], vnegq_s32(vdupq_n_s32((((4u32).wrapping_mul(x2)) & 31) as i32))));
	let t2 = splat(15u32);
	res = and_r(t1, t2);
	return res;
}

/// `clif_f16_column`.
#[inline(always)]
unsafe fn b15_lal136sl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: [uint32x4_t; 8], x2: u32, x3: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x4, mut x5] = [[Z; 8]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = b20_lal136s_p(l, lid0, live, x0, x1b, x1i, 40u32);
	let t1 = mul_r(x3, t0);
	let t2 = b21_lal136s_p(l, lid0, live, x0, x1b, x1i, 0u32);
	x4 = add_r(t1, t2);
	if ((x2) == (0u32)) {
		res = x4;
		return res;
	}
	let t3 = b20_lal136s_p(l, lid0, live, x0, x1b, x1i, 4u32);
	let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x3[r], vdupq_n_s32(((10u32) & 31) as i32)));
	let t5 = sub_r(t3, t4);
	x5 = b22_ls_p(l, lid0, live, t5, 1024u32);
	let t6 = b21_lal136s_p(l, lid0, live, x0, x1b, x1i, x2);
	let t7 = mul_r(x5, t6);
	res = add_r(x4, t7);
	return res;
}

/// `clif_f16_column`.
#[inline(always)]
unsafe fn b15_lal136r0sl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], arg0: *const u8, x1i: [uint32x4_t; 8], x2: u32, x3: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x4, mut x5] = [[Z; 8]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = b20_lal136r0s_p(l, lid0, live, x0, arg0, x1i, 40u32);
	let t1 = mul_r(x3, t0);
	let t2 = b21_lal136r0s_p(l, lid0, live, x0, arg0, x1i, 0u32);
	x4 = add_r(t1, t2);
	if ((x2) == (0u32)) {
		res = x4;
		return res;
	}
	let t3 = b20_lal136r0s_p(l, lid0, live, x0, arg0, x1i, 4u32);
	let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x3[r], vdupq_n_s32(((10u32) & 31) as i32)));
	let t5 = sub_r(t3, t4);
	x5 = b22_ls_p(l, lid0, live, t5, 1024u32);
	let t6 = b21_lal136r0s_p(l, lid0, live, x0, arg0, x1i, x2);
	let t7 = mul_r(x5, t6);
	res = add_r(x4, t7);
	return res;
}

/// `clif_t_mask`.
#[inline(always)]
unsafe fn b16_s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	let t0: u64;
	if ((x0) >= (8u32)) {
		t0 = !(0u64);
	} else {
		t0 = ((1u64).wrapping_shl(((((x0).wrapping_mul(8u32)) as u64)) as u32)).wrapping_sub(1u64);
	}
	res = t0;
	return res;
}

/// `clif_t_mask`.
#[inline(always)]
unsafe fn b16_l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = splat(8u32);
	let t1 = cge_r(x0, t0);
	let mut t2 = [Z; 16];
	let t3 = and_r(live, t1);
	let t4 = bic_r(live, t1);
	{
		let t5 = splat64(!(0u64));
		t2 = bsl_w(t3, t5, t2);
	}
	{
		let t6 = mul_r(x0, t0);
		let t7: [uint32x4_t; 8] = lo(t6);
		let t8 = shlv64(splat64(1u64), t7);
		let t9 = sub64(t8, splat64(1u64));
		t2 = bsl_w(t4, t9, t2);
	}
	res = t2;
	return res;
}

/// `clif_f16_ld`.
#[inline(always)]
unsafe fn b17_lssls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: *const u8, x2: u32, x3: [uint32x4_t; 8], x4: u32) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	res = b23_lsls_p(l, lid0, live, x0, x2, x3, x4);
	return res;
}

/// `clif_f16_ld`.
#[inline(always)]
unsafe fn b17_lal136lls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8], x4: u32) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	res = b23_llls_p(l, lid0, live, x0, x2, x3, x4);
	return res;
}

/// `clif_f16_ld`.
#[inline(always)]
unsafe fn b17_lal136r0lls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], arg0: *const u8, x1i: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8], x4: u32) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	res = b23_llls_p(l, lid0, live, x0, x2, x3, x4);
	return res;
}

/// `clif_f16_side`.
#[inline(always)]
unsafe fn b18_lssl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: *const u8, x2: u32, x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x9: u32 = 0;
	let mut x16: u64 = 0;
	let mut x24: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x18, mut x19, mut x23, mut x25, mut x26] = [[Z; 8]; 14];
	let [mut x17, mut x20, mut x21, mut x22] = [[Z; 16]; 4];
	let mut live = k;
	let mut res = [Z; 16];
	x4 = b20_lss_p(l, lid0, live, x0, x1, (44u32).wrapping_add((4u32).wrapping_mul(x2)));
	x5 = b20_lss_p(l, lid0, live, x0, x1, (60u32).wrapping_add((4u32).wrapping_mul(x2)));
	x6 = core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32(((10u32) & 31) as i32))));
	let t0 = splat(4u32);
	let t1 = mul_r(x6, t0);
	let t2 = b17_lssls_p(l, lid0, live, x0, x1, x5, t1, 4u32);
	x7 = lo(t2);
	let t3 = mul_r(x6, t0);
	let t4 = add_r(t3, t0);
	let t5 = b17_lssls_p(l, lid0, live, x0, x1, x5, t4, 4u32);
	x8 = lo(t5);
	let t6 = b20_lss_p(l, lid0, live, x0, x1, 4u32);
	x9 = ((t6).wrapping_add(255u32)).wrapping_shr((8u32) as u32);
	let t7 = mul_r(x6, t0);
	let t8 = splat(x9);
	let t9 = sub_r(t8, t7);
	x10 = b24_sl_p(l, lid0, live, 4u32, t9);
	let t10: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32(((8u32) & 31) as i32))));
	let t11 = splat(3u32);
	x11 = and_r(t10, t11);
	let t12 = [Z; 8];
	let t13 = ceq_r(x11, t12);
	let mut t14 = [Z; 8];
	let t15 = and_r(live, t13);
	let t16 = bic_r(live, t13);
	{
		t14 = bsl_r(t15, t12, t14);
	}
	if any(&t16) {
		let t17 = splat(1u32);
		let t18 = sub_r(x11, t17);
		let t19 = splat(2u32);
		let t20 = mul_r(t19, t18);
		let t21 = add_r(x7, t20);
		let t22 = b25_ll_p(l, lid0, t16, t21, x8);
		let t23 = b17_lssls_p(l, lid0, t16, x0, x1, x4, t22, 2u32);
		let t24: [uint32x4_t; 8] = lo(t23);
		t14 = bsl_r(t16, t24, t14);
	}
	x12 = t14;
	let t25 = splat(2u32);
	let t26 = mul_r(t25, x11);
	let t27 = add_r(x7, t26);
	let t28 = b25_ll_p(l, lid0, live, t27, x8);
	let t29 = b17_lssls_p(l, lid0, live, x0, x1, x4, t28, 2u32);
	x13 = lo(t29);
	let t30 = mul_r(t25, x10);
	x14 = add_r(x7, t30);
	let t31 = splat(255u32);
	x15 = and_r(x3, t31);
	x16 = 9259542123273814144u64;
	let t32: [uint32x4_t; 8] = lo(x15);
	x17 = mul64(cat_w(t32, [Z; 8]), splat64(72340172838076673u64));
	x18 = x12;
	x19 = x12;
	let mut t33 = live;
	loop {
		// Lanes part: each its own rounds.
		let t34 = clt_r(x19, x13);
		t33 = and_r(t33, t34);
		if !(any(&t33)) { break; }
		let t35 = add_r(x14, x19);
		let t36 = b25_ll_p(l, lid0, t33, t35, x8);
		x20 = b17_lssls_p(l, lid0, t33, x0, x1, x4, t36, 8u32);
		let t37 = orr_r(x20, splat64(x16));
		let t38 = and_r(x17, splat64(!(x16)));
		x21 = sub64(t37, t38);
		let t39: [uint32x4_t; 16] = core::array::from_fn(|r| vmvnq_u32(x20[r]));
		let t40 = and_r(t39, x17);
		let t41 = eor_r(x20, x17);
		let t42 = mvn_r(t41);
		let t43 = mvn_r(x21);
		let t44 = and_r(t42, t43);
		let t45 = orr_r(t40, t44);
		x22 = and_r(splat64(x16), t45);
		x23 = sub_r(x13, x19);
		let t46 = splat(8u32);
		let t47 = cge_r(x23, t46);
		let mut t48 = [Z; 16];
		let t49 = and_r(t33, t47);
		let t50 = bic_r(t33, t47);
		{
			t48 = bsl_w(t49, x22, t48);
		}
		{
			let t51 = mul_r(t46, x23);
			let t52: [uint32x4_t; 8] = lo(t51);
			let t53 = shlv64(splat64(1u64), t52);
			let t54 = sub64(t53, splat64(1u64));
			let t55 = and_r(x22, t54);
			t48 = bsl_w(t50, t55, t48);
		}
		let t56 = b26_l_p(l, lid0, t33, t48);
		let t57 = add_r(x18, t56);
		x18 = bsl_r(t33, t57, x18);
		let t58 = and_r(t33, live);
		x19 = add_r(x19, t46);
	}
	x12 = x18;
	let t59 = b20_lss_p(l, lid0, live, x0, x1, 16u32);
	x24 = (((t59).wrapping_shr((((((4u32).wrapping_mul(x2)).wrapping_add(16u32)) & (31u32))) as u32)) & (15u32));
	let t60 = splat(1u32);
	let t61 = sub_r(x10, t60);
	let t62 = mul_r(t25, t61);
	let t63 = add_r(x7, t62);
	let t64 = b25_ll_p(l, lid0, live, t63, x8);
	let t65 = b17_lssls_p(l, lid0, live, x0, x1, x4, t64, 2u32);
	x25 = lo(t65);
	let t66 = add_r(x14, x25);
	let t67 = splat(x24);
	let t68 = mul_r(x12, t67);
	let t69 = add_r(t66, t68);
	x26 = b25_ll_p(l, lid0, live, t69, x8);
	let t70 = b17_lssls_p(l, lid0, live, x0, x1, x4, x26, 8u32);
	let t71 = b16_s_p(l, lid0, live, x24);
	res = and_r(t70, splat64(t71));
	return res;
}

/// `clif_f16_side`.
#[inline(always)]
unsafe fn b18_lal136sl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: [uint32x4_t; 8], x2: u32, x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x16: u64 = 0;
	let [mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x18, mut x19, mut x23, mut x24, mut x25, mut x26] = [[Z; 8]; 18];
	let [mut x17, mut x20, mut x21, mut x22] = [[Z; 16]; 4];
	let mut live = k;
	let mut res = [Z; 16];
	x4 = b20_lal136s_p(l, lid0, live, x0, x1b, x1i, (44u32).wrapping_add((4u32).wrapping_mul(x2)));
	x5 = b20_lal136s_p(l, lid0, live, x0, x1b, x1i, (60u32).wrapping_add((4u32).wrapping_mul(x2)));
	x6 = core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32(((10u32) & 31) as i32))));
	let t0 = splat(4u32);
	let t1 = mul_r(x6, t0);
	let t2 = b17_lal136lls_p(l, lid0, live, x0, x1b, x1i, x5, t1, 4u32);
	x7 = lo(t2);
	let t3 = mul_r(x6, t0);
	let t4 = add_r(t3, t0);
	let t5 = b17_lal136lls_p(l, lid0, live, x0, x1b, x1i, x5, t4, 4u32);
	x8 = lo(t5);
	let t6 = b20_lal136s_p(l, lid0, live, x0, x1b, x1i, 4u32);
	let t7 = splat(255u32);
	let t8 = add_r(t6, t7);
	x9 = core::array::from_fn(|r| vshlq_u32(t8[r], vnegq_s32(vdupq_n_s32(((8u32) & 31) as i32))));
	let t9 = mul_r(x6, t0);
	let t10 = sub_r(x9, t9);
	x10 = b24_sl_p(l, lid0, live, 4u32, t10);
	let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32(((8u32) & 31) as i32))));
	let t12 = splat(3u32);
	x11 = and_r(t11, t12);
	let t13 = [Z; 8];
	let t14 = ceq_r(x11, t13);
	let mut t15 = [Z; 8];
	let t16 = and_r(live, t14);
	let t17 = bic_r(live, t14);
	{
		t15 = bsl_r(t16, t13, t15);
	}
	if any(&t17) {
		let t18 = splat(1u32);
		let t19 = sub_r(x11, t18);
		let t20 = splat(2u32);
		let t21 = mul_r(t20, t19);
		let t22 = add_r(x7, t21);
		let t23 = b25_ll_p(l, lid0, t17, t22, x8);
		let t24 = b17_lal136lls_p(l, lid0, t17, x0, x1b, x1i, x4, t23, 2u32);
		let t25: [uint32x4_t; 8] = lo(t24);
		t15 = bsl_r(t17, t25, t15);
	}
	x12 = t15;
	let t26 = splat(2u32);
	let t27 = mul_r(t26, x11);
	let t28 = add_r(x7, t27);
	let t29 = b25_ll_p(l, lid0, live, t28, x8);
	let t30 = b17_lal136lls_p(l, lid0, live, x0, x1b, x1i, x4, t29, 2u32);
	x13 = lo(t30);
	let t31 = mul_r(t26, x10);
	x14 = add_r(x7, t31);
	x15 = and_r(x3, t7);
	x16 = 9259542123273814144u64;
	let t32: [uint32x4_t; 8] = lo(x15);
	x17 = mul64(cat_w(t32, [Z; 8]), splat64(72340172838076673u64));
	x18 = x12;
	x19 = x12;
	let mut t33 = live;
	loop {
		// Lanes part: each its own rounds.
		let t34 = clt_r(x19, x13);
		t33 = and_r(t33, t34);
		if !(any(&t33)) { break; }
		let t35 = add_r(x14, x19);
		let t36 = b25_ll_p(l, lid0, t33, t35, x8);
		x20 = b17_lal136lls_p(l, lid0, t33, x0, x1b, x1i, x4, t36, 8u32);
		let t37 = orr_r(x20, splat64(x16));
		let t38 = and_r(x17, splat64(!(x16)));
		x21 = sub64(t37, t38);
		let t39: [uint32x4_t; 16] = core::array::from_fn(|r| vmvnq_u32(x20[r]));
		let t40 = and_r(t39, x17);
		let t41 = eor_r(x20, x17);
		let t42 = mvn_r(t41);
		let t43 = mvn_r(x21);
		let t44 = and_r(t42, t43);
		let t45 = orr_r(t40, t44);
		x22 = and_r(splat64(x16), t45);
		x23 = sub_r(x13, x19);
		let t46 = splat(8u32);
		let t47 = cge_r(x23, t46);
		let mut t48 = [Z; 16];
		let t49 = and_r(t33, t47);
		let t50 = bic_r(t33, t47);
		{
			t48 = bsl_w(t49, x22, t48);
		}
		{
			let t51 = mul_r(t46, x23);
			let t52: [uint32x4_t; 8] = lo(t51);
			let t53 = shlv64(splat64(1u64), t52);
			let t54 = sub64(t53, splat64(1u64));
			let t55 = and_r(x22, t54);
			t48 = bsl_w(t50, t55, t48);
		}
		let t56 = b26_l_p(l, lid0, t33, t48);
		let t57 = add_r(x18, t56);
		x18 = bsl_r(t33, t57, x18);
		let t58 = and_r(t33, live);
		x19 = add_r(x19, t46);
	}
	x12 = x18;
	let t59 = b20_lal136s_p(l, lid0, live, x0, x1b, x1i, 16u32);
	let t60: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t59[r], vnegq_s32(vdupq_n_s32(((((((4u32).wrapping_mul(x2)).wrapping_add(16u32)) & (31u32))) & 31) as i32))));
	let t61 = splat(15u32);
	x24 = and_r(t60, t61);
	let t62 = splat(1u32);
	let t63 = sub_r(x10, t62);
	let t64 = mul_r(t26, t63);
	let t65 = add_r(x7, t64);
	let t66 = b25_ll_p(l, lid0, live, t65, x8);
	let t67 = b17_lal136lls_p(l, lid0, live, x0, x1b, x1i, x4, t66, 2u32);
	x25 = lo(t67);
	let t68 = add_r(x14, x25);
	let t69 = mul_r(x12, x24);
	let t70 = add_r(t68, t69);
	x26 = b25_ll_p(l, lid0, live, t70, x8);
	let t71 = b17_lal136lls_p(l, lid0, live, x0, x1b, x1i, x4, x26, 8u32);
	let t72 = b16_l_p(l, lid0, live, x24);
	res = and_r(t71, t72);
	return res;
}

/// `clif_f16_side`.
#[inline(always)]
unsafe fn b18_lal136r0sl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], arg0: *const u8, x1i: [uint32x4_t; 8], x2: u32, x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x16: u64 = 0;
	let [mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x18, mut x19, mut x23, mut x24, mut x25, mut x26] = [[Z; 8]; 18];
	let [mut x17, mut x20, mut x21, mut x22] = [[Z; 16]; 4];
	let mut live = k;
	let mut res = [Z; 16];
	x4 = b20_lal136r0s_p(l, lid0, live, x0, arg0, x1i, (44u32).wrapping_add((4u32).wrapping_mul(x2)));
	x5 = b20_lal136r0s_p(l, lid0, live, x0, arg0, x1i, (60u32).wrapping_add((4u32).wrapping_mul(x2)));
	x6 = core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32(((10u32) & 31) as i32))));
	let t0 = splat(4u32);
	let t1 = mul_r(x6, t0);
	let t2 = b17_lal136r0lls_p(l, lid0, live, x0, arg0, x1i, x5, t1, 4u32);
	x7 = lo(t2);
	let t3 = mul_r(x6, t0);
	let t4 = add_r(t3, t0);
	let t5 = b17_lal136r0lls_p(l, lid0, live, x0, arg0, x1i, x5, t4, 4u32);
	x8 = lo(t5);
	let t6 = b20_lal136r0s_p(l, lid0, live, x0, arg0, x1i, 4u32);
	let t7 = splat(255u32);
	let t8 = add_r(t6, t7);
	x9 = core::array::from_fn(|r| vshlq_u32(t8[r], vnegq_s32(vdupq_n_s32(((8u32) & 31) as i32))));
	let t9 = mul_r(x6, t0);
	let t10 = sub_r(x9, t9);
	x10 = b24_sl_p(l, lid0, live, 4u32, t10);
	let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32(((8u32) & 31) as i32))));
	let t12 = splat(3u32);
	x11 = and_r(t11, t12);
	let t13 = [Z; 8];
	let t14 = ceq_r(x11, t13);
	let mut t15 = [Z; 8];
	let t16 = and_r(live, t14);
	let t17 = bic_r(live, t14);
	{
		t15 = bsl_r(t16, t13, t15);
	}
	if any(&t17) {
		let t18 = splat(1u32);
		let t19 = sub_r(x11, t18);
		let t20 = splat(2u32);
		let t21 = mul_r(t20, t19);
		let t22 = add_r(x7, t21);
		let t23 = b25_ll_p(l, lid0, t17, t22, x8);
		let t24 = b17_lal136r0lls_p(l, lid0, t17, x0, arg0, x1i, x4, t23, 2u32);
		let t25: [uint32x4_t; 8] = lo(t24);
		t15 = bsl_r(t17, t25, t15);
	}
	x12 = t15;
	let t26 = splat(2u32);
	let t27 = mul_r(t26, x11);
	let t28 = add_r(x7, t27);
	let t29 = b25_ll_p(l, lid0, live, t28, x8);
	let t30 = b17_lal136r0lls_p(l, lid0, live, x0, arg0, x1i, x4, t29, 2u32);
	x13 = lo(t30);
	let t31 = mul_r(t26, x10);
	x14 = add_r(x7, t31);
	x15 = and_r(x3, t7);
	x16 = 9259542123273814144u64;
	let t32: [uint32x4_t; 8] = lo(x15);
	x17 = mul64(cat_w(t32, [Z; 8]), splat64(72340172838076673u64));
	x18 = x12;
	x19 = x12;
	let mut t33 = live;
	loop {
		// Lanes part: each its own rounds.
		let t34 = clt_r(x19, x13);
		t33 = and_r(t33, t34);
		if !(any(&t33)) { break; }
		let t35 = add_r(x14, x19);
		let t36 = b25_ll_p(l, lid0, t33, t35, x8);
		x20 = b17_lal136r0lls_p(l, lid0, t33, x0, arg0, x1i, x4, t36, 8u32);
		let t37 = orr_r(x20, splat64(x16));
		let t38 = and_r(x17, splat64(!(x16)));
		x21 = sub64(t37, t38);
		let t39: [uint32x4_t; 16] = core::array::from_fn(|r| vmvnq_u32(x20[r]));
		let t40 = and_r(t39, x17);
		let t41 = eor_r(x20, x17);
		let t42 = mvn_r(t41);
		let t43 = mvn_r(x21);
		let t44 = and_r(t42, t43);
		let t45 = orr_r(t40, t44);
		x22 = and_r(splat64(x16), t45);
		x23 = sub_r(x13, x19);
		let t46 = splat(8u32);
		let t47 = cge_r(x23, t46);
		let mut t48 = [Z; 16];
		let t49 = and_r(t33, t47);
		let t50 = bic_r(t33, t47);
		{
			t48 = bsl_w(t49, x22, t48);
		}
		{
			let t51 = mul_r(t46, x23);
			let t52: [uint32x4_t; 8] = lo(t51);
			let t53 = shlv64(splat64(1u64), t52);
			let t54 = sub64(t53, splat64(1u64));
			let t55 = and_r(x22, t54);
			t48 = bsl_w(t50, t55, t48);
		}
		let t56 = b26_l_p(l, lid0, t33, t48);
		let t57 = add_r(x18, t56);
		x18 = bsl_r(t33, t57, x18);
		let t58 = and_r(t33, live);
		x19 = add_r(x19, t46);
	}
	x12 = x18;
	let t59 = b20_lal136r0s_p(l, lid0, live, x0, arg0, x1i, 16u32);
	let t60: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t59[r], vnegq_s32(vdupq_n_s32(((((((4u32).wrapping_mul(x2)).wrapping_add(16u32)) & (31u32))) & 31) as i32))));
	let t61 = splat(15u32);
	x24 = and_r(t60, t61);
	let t62 = splat(1u32);
	let t63 = sub_r(x10, t62);
	let t64 = mul_r(t26, t63);
	let t65 = add_r(x7, t64);
	let t66 = b25_ll_p(l, lid0, live, t65, x8);
	let t67 = b17_lal136r0lls_p(l, lid0, live, x0, arg0, x1i, x4, t66, 2u32);
	x25 = lo(t67);
	let t68 = add_r(x14, x25);
	let t69 = mul_r(x12, x24);
	let t70 = add_r(t68, t69);
	x26 = b25_ll_p(l, lid0, live, t70, x8);
	let t71 = b17_lal136r0lls_p(l, lid0, live, x0, arg0, x1i, x4, x26, 8u32);
	let t72 = b16_l_p(l, lid0, live, x24);
	res = and_r(t71, t72);
	return res;
}

/// `clif_f16_parent_step`.
#[inline(always)]
unsafe fn b19_lal136l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let [mut x3, mut x5, mut x6] = [[Z; 8]; 3];
	let mut x4 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = [Z; 8];
	let t1 = ceq_r(x2, t0);
	let t2 = and_r(live, t1);
	{
		let t3 = splat64(4294967295u64);
		res = bsl_w(t2, t3, res);
		live = bic_r(live, t2);
	}
	if any(&live) {
		let t4 = splat(1u32);
		x3 = sub_r(x2, t4);
		x4 = b10_lal136l_p(l, lid0, live, x0, x1b, x1i, x3);
		let t5 = and_r(lo(x4), t4);
		let t6 = eq64(cat_w(t5, [Z; 8]), splat64(0u64));
		let t7 = and_r(live, t6);
		{
			let t8 = cat_w(lo(x3), [Z; 8]);
			res = bsl_w(t7, t8, res);
			live = bic_r(live, t7);
		}
		if any(&live) {
			let t9 = shr64(x4, ((2u64) as u32));
			x5 = lo(t9);
			let t10 = sub_r(x5, t4);
			let t11 = cge_r(t10, x2);
			let t12 = and_r(live, t11);
			{
				let t13 = splat64(4294967295u64);
				res = bsl_w(t12, t13, res);
				live = bic_r(live, t12);
			}
			if any(&live) {
				x6 = sub_r(x2, x5);
				let t14 = splat(2u32);
				let t15 = and_r(lo(x4), t14);
				let t16 = ne64(cat_w(t15, [Z; 8]), splat64(0u64));
				let t17 = and_r(live, t16);
				{
					let t18 = cat_w(lo(x6), [Z; 8]);
					res = bsl_w(t17, t18, res);
					live = bic_r(live, t17);
				}
				if any(&live) {
					let t19 = ceq_r(x6, t0);
					let t20 = and_r(live, t19);
					{
						let t21 = splat64(4294967295u64);
						res = bsl_w(t20, t21, res);
						live = bic_r(live, t20);
					}
					if any(&live) {
						let t22: u64 = (1u64).wrapping_shl((32u64) as u32);
						let t23 = splat((t22) as u32);
						let t24 = splat(((t22) >> 32) as u32);
						let t25 = orr_r(t23, x6);
						let t26 = cat_w(t25, lo(t24));
						res = bsl_w(live, t26, res);
						live = bic_r(live, live);
					}
				}
			}
		}
	}
	res
}

/// `clif_f16_parent_step`.
#[inline(always)]
unsafe fn b19_lal136r0l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], arg0: *const u8, x1i: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let [mut x3, mut x5, mut x6] = [[Z; 8]; 3];
	let mut x4 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = [Z; 8];
	let t1 = ceq_r(x2, t0);
	let t2 = and_r(live, t1);
	{
		let t3 = splat64(4294967295u64);
		res = bsl_w(t2, t3, res);
		live = bic_r(live, t2);
	}
	if any(&live) {
		let t4 = splat(1u32);
		x3 = sub_r(x2, t4);
		x4 = b10_lal136r0l_p(l, lid0, live, x0, arg0, x1i, x3);
		let t5 = and_r(lo(x4), t4);
		let t6 = eq64(cat_w(t5, [Z; 8]), splat64(0u64));
		let t7 = and_r(live, t6);
		{
			let t8 = cat_w(lo(x3), [Z; 8]);
			res = bsl_w(t7, t8, res);
			live = bic_r(live, t7);
		}
		if any(&live) {
			let t9 = shr64(x4, ((2u64) as u32));
			x5 = lo(t9);
			let t10 = sub_r(x5, t4);
			let t11 = cge_r(t10, x2);
			let t12 = and_r(live, t11);
			{
				let t13 = splat64(4294967295u64);
				res = bsl_w(t12, t13, res);
				live = bic_r(live, t12);
			}
			if any(&live) {
				x6 = sub_r(x2, x5);
				let t14 = splat(2u32);
				let t15 = and_r(lo(x4), t14);
				let t16 = ne64(cat_w(t15, [Z; 8]), splat64(0u64));
				let t17 = and_r(live, t16);
				{
					let t18 = cat_w(lo(x6), [Z; 8]);
					res = bsl_w(t17, t18, res);
					live = bic_r(live, t17);
				}
				if any(&live) {
					let t19 = ceq_r(x6, t0);
					let t20 = and_r(live, t19);
					{
						let t21 = splat64(4294967295u64);
						res = bsl_w(t20, t21, res);
						live = bic_r(live, t20);
					}
					if any(&live) {
						let t22: u64 = (1u64).wrapping_shl((32u64) as u32);
						let t23 = splat((t22) as u32);
						let t24 = splat(((t22) >> 32) as u32);
						let t25 = orr_r(t23, x6);
						let t26 = cat_w(t25, lo(t24));
						res = bsl_w(live, t26, res);
						live = bic_r(live, live);
					}
				}
			}
		}
	}
	res
}

/// `clif_f16_view`.
#[inline(always)]
unsafe fn b20_lss_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: *const u8, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let mut t0: bool = ((16u32) != (0u32));
	if t0 {
		t0 = ((x2) == (12u32));
	}
	let t1: u32;
	if t0 {
		t1 = 16u32;
	} else {
		t1 = (x1.wrapping_add(((((x2).checked_div(4u32).unwrap_or(0)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	}
	res = t1;
	return res;
}

/// `clif_f16_view`.
#[inline(always)]
unsafe fn b20_lal136s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: [uint32x4_t; 8], x2: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let mut t0: bool = ((16u32) != (0u32));
	if t0 {
		t0 = ((x2) == (12u32));
	}
	let t1: [uint32x4_t; 8];
	if t0 {
		t1 = splat(16u32);
	} else {
		let t2 = ix_on(live, x1i);
		t1 = ld_u32((x1b).wrapping_add((((((x2).checked_div(4u32).unwrap_or(0)) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t2, 136);
	}
	res = t1;
	return res;
}

/// `clif_f16_view`.
#[inline(always)]
unsafe fn b20_lal136r0s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], arg0: *const u8, x1i: [uint32x4_t; 8], x2: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let mut t0: bool = ((16u32) != (0u32));
	if t0 {
		t0 = ((x2) == (12u32));
	}
	let t1: [uint32x4_t; 8];
	if t0 {
		t1 = splat(16u32);
	} else {
		let t2 = ix_on(live, x1i);
		t1 = ld_u32((arg0).wrapping_add((((((x2).checked_div(4u32).unwrap_or(0)) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t2, 136);
	}
	res = t1;
	return res;
}

/// `clif_f16_columns`.
#[inline(always)]
unsafe fn b21_lal136s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: [uint32x4_t; 8], x2: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	res = b20_lal136s_p(l, lid0, live, x0, x1b, x1i, (20u32).wrapping_add((4u32).wrapping_mul(x2)));
	return res;
}

/// `clif_f16_columns`.
#[inline(always)]
unsafe fn b21_lal136r0s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], arg0: *const u8, x1i: [uint32x4_t; 8], x2: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	res = b20_lal136r0s_p(l, lid0, live, x0, arg0, x1i, (20u32).wrapping_add((4u32).wrapping_mul(x2)));
	return res;
}

/// `ukl_min`.
#[inline(always)]
unsafe fn b22_ls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = splat(x1);
	let t1 = clt_r(x0, t0);
	let mut t2 = [Z; 8];
	let t3 = and_r(live, t1);
	let t4 = bic_r(live, t1);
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
unsafe fn b23_lsls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u32, x2: [uint32x4_t; 8], x3: u32) -> [uint32x4_t; 16] {
	let mut x4 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 16];
	x4 = b27_lal1s_p(l, lid0, live, x0, ((((x1) as u64)) as usize as *const u8), x2, x3);
	let t0: [uint32x4_t; 16];
	if ((x3) >= (8u32)) {
		t0 = x4;
	} else {
		let t1 = b28_s_p(l, lid0, live, (8u32).wrapping_mul(x3));
		t0 = and_r(x4, splat64(t1));
	}
	res = t0;
	return res;
}

/// `clif_t_ld`.
#[inline(always)]
unsafe fn b23_llls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: u32) -> [uint32x4_t; 16] {
	let mut x4 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 16];
	let t0: [uint32x4_t; 8] = lo(x1);
	let t1: [uint32x4_t; 8] = lo(x2);
	let t2 = add64(cat_w(t0, [Z; 8]), cat_w(t1, [Z; 8]));
	x4 = b27_lls_p(l, lid0, live, x0, t2, x3);
	let t3: [uint32x4_t; 16];
	if ((x3) >= (8u32)) {
		t3 = x4;
	} else {
		let t4 = b28_s_p(l, lid0, live, (8u32).wrapping_mul(x3));
		t3 = and_r(x4, splat64(t4));
	}
	res = t3;
	return res;
}

/// `ukl_min`.
#[inline(always)]
unsafe fn b24_sl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: u32, x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = splat(x0);
	let t1 = clt_r(t0, x1);
	let mut t2 = [Z; 8];
	let t3 = and_r(live, t1);
	let t4 = bic_r(live, t1);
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
unsafe fn b25_ll_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = clt_r(x0, x1);
	let mut t1 = [Z; 8];
	let t2 = and_r(live, t0);
	let t3 = bic_r(live, t0);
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
unsafe fn b26_l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	res = core::array::from_fn(|r| vaddq_u32(vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(x0[r])))), vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(x0[(r + 8)]))))));
	return res;
}

/// `ukl_ld_window`.
#[inline(always)]
unsafe fn b27_lls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: u32) -> [uint32x4_t; 16] {
	let mut x4 = [Z; 8];
	let [mut x3, mut x5] = [[Z; 16]; 2];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	if ((x2) == (8u32)) {
		let t0 = add64(x0, x1);
		res = lda_u64(t0, live);
		return res;
	}
	if ((x2) == (4u32)) {
		let t1 = add64(x0, x1);
		let t2 = lda_u32(t1, live);
		res = cat_w(lo(t2), [Z; 8]);
		return res;
	}
	if ((x2) == (2u32)) {
		let t3 = add64(x0, x1);
		let t4 = lda_u16(t3, live);
		res = cat_w(lo(t4), [Z; 8]);
		return res;
	}
	if ((x2) == (1u32)) {
		let t5 = add64(x0, x1);
		let t6 = lda_u8(t5, live);
		res = cat_w(lo(t6), [Z; 8]);
		return res;
	}
	let t7 = add64(x0, x1);
	let t8 = add64(x0, x1);
	let t9 = splat(7u32);
	let t10 = and_r(lo(t8), t9);
	let t11: [uint32x4_t; 8] = lo(t10);
	x3 = sub64(t7, cat_w(t11, [Z; 8]));
	let t12 = addrs_w(x3, live);
	let t13 = add64(x0, x1);
	let t14 = and_r(lo(t13), t9);
	let t15 = splat(8u32);
	x4 = mul_r(t14, t15);
	let t16 = ldj_u64(|j| (t12[j] as *const u8) as *const u8);
	let t17: [uint32x4_t; 8] = lo(x4);
	x5 = shrv64(t16, t17);
	let t18 = [Z; 8];
	let t19 = cne_r(x4, t18);
	let t20 = splat((x2).wrapping_mul(8u32));
	let t21 = add_r(x4, t20);
	let t22 = splat(64u32);
	let t23 = cgt_r(t21, t22);
	let t24 = and_r(t19, t23);
	let mut t25 = [Z; 16];
	let t26 = and_r(live, t24);
	let t27 = bic_r(live, t24);
	{
		let t28 = add64(x3, splat64((1u64).wrapping_mul(8u64)));
		let t29: [usize; 32] = core::array::from_fn(|j| t12[j].wrapping_add(((1u64).wrapping_mul(8u64)) as u64 as usize));
		let t30 = ldj_u64(|j| (t29[j] as *const u8) as *const u8);
		let t31 = sub_r(t22, x4);
		let t32: [uint32x4_t; 8] = lo(t31);
		let t33 = shlv64(t30, t32);
		let t34 = orr_r(x5, t33);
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
unsafe fn b27_lal1s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: [uint32x4_t; 8], x2: u32) -> [uint32x4_t; 16] {
	let mut x4 = [Z; 8];
	let [mut x3, mut x5] = [[Z; 16]; 2];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	if ((x2) == (8u32)) {
		let t0: [uint32x4_t; 8] = lo(x1i);
		let t1 = add64(splat64(((x1b) as usize as u64)), cat_w(t0, [Z; 8]));
		let t2 = cat_w(lo(t1), hi(t1));
		let t3 = add64(x0, t2);
		res = lda_u64(t3, live);
		return res;
	}
	if ((x2) == (4u32)) {
		let t4: [uint32x4_t; 8] = lo(x1i);
		let t5 = add64(splat64(((x1b) as usize as u64)), cat_w(t4, [Z; 8]));
		let t6 = cat_w(lo(t5), hi(t5));
		let t7 = add64(x0, t6);
		let t8 = lda_u32(t7, live);
		res = cat_w(lo(t8), [Z; 8]);
		return res;
	}
	if ((x2) == (2u32)) {
		let t9: [uint32x4_t; 8] = lo(x1i);
		let t10 = add64(splat64(((x1b) as usize as u64)), cat_w(t9, [Z; 8]));
		let t11 = cat_w(lo(t10), hi(t10));
		let t12 = add64(x0, t11);
		let t13 = lda_u16(t12, live);
		res = cat_w(lo(t13), [Z; 8]);
		return res;
	}
	if ((x2) == (1u32)) {
		let t14: [uint32x4_t; 8] = lo(x1i);
		let t15 = add64(splat64(((x1b) as usize as u64)), cat_w(t14, [Z; 8]));
		let t16 = cat_w(lo(t15), hi(t15));
		let t17 = add64(x0, t16);
		let t18 = lda_u8(t17, live);
		res = cat_w(lo(t18), [Z; 8]);
		return res;
	}
	let t19: [uint32x4_t; 8] = lo(x1i);
	let t20 = add64(splat64(((x1b) as usize as u64)), cat_w(t19, [Z; 8]));
	let t21 = cat_w(lo(t20), hi(t20));
	let t22 = add64(x0, t21);
	let t23: [uint32x4_t; 8] = lo(x1i);
	let t24 = add64(splat64(((x1b) as usize as u64)), cat_w(t23, [Z; 8]));
	let t25 = cat_w(lo(t24), hi(t24));
	let t26 = add64(x0, t25);
	let t27 = splat(7u32);
	let t28 = and_r(lo(t26), t27);
	let t29: [uint32x4_t; 8] = lo(t28);
	x3 = sub64(t22, cat_w(t29, [Z; 8]));
	let t30 = addrs_w(x3, live);
	let t31: [uint32x4_t; 8] = lo(x1i);
	let t32 = add64(splat64(((x1b) as usize as u64)), cat_w(t31, [Z; 8]));
	let t33 = cat_w(lo(t32), hi(t32));
	let t34 = add64(x0, t33);
	let t35 = and_r(lo(t34), t27);
	let t36 = splat(8u32);
	x4 = mul_r(t35, t36);
	let t37 = ldj_u64(|j| (t30[j] as *const u8) as *const u8);
	let t38: [uint32x4_t; 8] = lo(x4);
	x5 = shrv64(t37, t38);
	let t39 = [Z; 8];
	let t40 = cne_r(x4, t39);
	let t41 = splat((x2).wrapping_mul(8u32));
	let t42 = add_r(x4, t41);
	let t43 = splat(64u32);
	let t44 = cgt_r(t42, t43);
	let t45 = and_r(t40, t44);
	let mut t46 = [Z; 16];
	let t47 = and_r(live, t45);
	let t48 = bic_r(live, t45);
	{
		let t49 = add64(x3, splat64((1u64).wrapping_mul(8u64)));
		let t50: [usize; 32] = core::array::from_fn(|j| t30[j].wrapping_add(((1u64).wrapping_mul(8u64)) as u64 as usize));
		let t51 = ldj_u64(|j| (t50[j] as *const u8) as *const u8);
		let t52 = sub_r(t43, x4);
		let t53: [uint32x4_t; 8] = lo(t52);
		let t54 = shlv64(t51, t53);
		let t55 = orr_r(x5, t54);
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
unsafe fn b28_s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	let t0: u64;
	if ((x0) >= (64u32)) {
		t0 = !(0u64);
	} else {
		t0 = ((1u64).wrapping_shl((((x0) as u64)) as u32)).wrapping_sub(1u64);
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
	let mut t1068: bool = !(arg4).is_null();
	if t1068 {
		let mut t1069: bool = ((l.group[0]) >= ((arg4.wrapping_add((((x5) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		if !t1069 {
			t1069 = ((l.group[1]) >= ((arg4.wrapping_add(((((x5).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		}
		let mut t1070: bool = t1069;
		if !t1070 {
			t1070 = ((l.group[2]) >= ((arg4.wrapping_add(((((x5).wrapping_add(2u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		}
		t1068 = t1070;
	}
	if t1068 {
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
			let t1071: [uint32x4_t; 8] = core::array::from_fn(|r| vcltq_u32(vaddq_u32(vdupq_n_u32(lid0), vld1q_u32(LANE[r].as_ptr())), vdupq_n_u32(n)));
			let mut live = t1071;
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
			let t1072: [uint32x4_t; 8] = core::array::from_fn(|r| vcltq_u32(vaddq_u32(vdupq_n_u32(lid0), vld1q_u32(LANE[r].as_ptr())), vdupq_n_u32(n)));
			let mut live = t1072;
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
			let t1073: [uint32x4_t; 8] = core::array::from_fn(|r| vcltq_u32(vaddq_u32(vdupq_n_u32(lid0), vld1q_u32(LANE[r].as_ptr())), vdupq_n_u32(n)));
			let mut live = t1073;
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
			let t1074: [uint32x4_t; 8] = core::array::from_fn(|r| vcltq_u32(vaddq_u32(vdupq_n_u32(lid0), vld1q_u32(LANE[r].as_ptr())), vdupq_n_u32(n)));
			let mut live = t1074;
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
			let t1075: [uint32x4_t; 8] = core::array::from_fn(|r| vcltq_u32(vaddq_u32(vdupq_n_u32(lid0), vld1q_u32(LANE[r].as_ptr())), vdupq_n_u32(n)));
			let mut live = t1075;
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
			let t1076: [uint32x4_t; 8] = core::array::from_fn(|r| vcltq_u32(vaddq_u32(vdupq_n_u32(lid0), vld1q_u32(LANE[r].as_ptr())), vdupq_n_u32(n)));
			let mut live = t1076;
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
			let t1077: [uint32x4_t; 8] = core::array::from_fn(|r| vcltq_u32(vaddq_u32(vdupq_n_u32(lid0), vld1q_u32(LANE[r].as_ptr())), vdupq_n_u32(n)));
			let mut live = t1077;
			let gid0 = l.group[0] * l.block[0] + lid0;
			'chunk: {
				b0_r0r1sr3r6o6gsi_p(l, lid0, live, arg0, arg1, x2, arg3, arg6, arg6.wrapping_add(8192), l.group[0], lid0, phase, st.add((lid0 / 32) as usize * 7680));
			}
		}
	}
}
