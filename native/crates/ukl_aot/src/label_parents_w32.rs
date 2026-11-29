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
#[inline]
unsafe fn stj_u8(k: [uint32x4_t; 8], v: [uint32x4_t; 8], mut at: impl FnMut(usize) -> *mut u8) {
	let (m, x) = (words8(k), words8(v));
	let mut z = 0u64;
	let sink = core::hint::black_box(&raw mut z) as *mut u8;
	for j in 0..32 {
		(core::hint::select_unpredictable(m[j] != 0, at(j), sink) as *mut u8).write_unaligned(x[j] as u8);
	}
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
#[inline]
unsafe fn ldj_u16(mut at: impl FnMut(usize) -> *const u8) -> [uint32x4_t; 8] {
	let mut g = [0u32; 32];
	for j in 0..32 {
		let v = (at(j) as *const u16).read_unaligned();
		g[j] = v as u32;
	}
	regs8(g)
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
#[inline]
unsafe fn ldj_u32(mut at: impl FnMut(usize) -> *const u8) -> [uint32x4_t; 8] {
	let mut g = [0u32; 32];
	for j in 0..32 {
		let v = (at(j) as *const u32).read_unaligned();
		g[j] = v as u32;
	}
	regs8(g)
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
#[inline]
unsafe fn stj_u64(k: [uint32x4_t; 8], v: [uint32x4_t; 16], mut at: impl FnMut(usize) -> *mut u8) {
	let (m, x) = (words8(k), words16(v));
	let mut z = 0u64;
	let sink = core::hint::black_box(&raw mut z) as *mut u8;
	for j in 0..32 {
		(core::hint::select_unpredictable(m[j] != 0, at(j), sink) as *mut u64).write_unaligned((x[32 + j] as u64) << 32 | x[j] as u64);
	}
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
#[inline(always)]
unsafe fn bsl_w(k: [uint32x4_t; 8], a: [uint32x4_t; 16], b: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	core::array::from_fn(|r| vbslq_u32(k[r % 8], a[r], b[r]))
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
	let mut x10 = [Z; 8];
	let mut x11 = [Z; 8];
	let mut x12 = [Z; 8];
	let mut x13: u32 = 0;
	let mut x14 = [Z; 8];
	let mut x15 = [Z; 8];
	let mut x16 = [Z; 8];
	let mut x17 = [Z; 8];
	let mut x18 = [Z; 8];
	let mut x19: u32 = 0;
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
			let t1 = splat(a0);
			x11 = t1;
			let mut t2 = live;
			loop {
				let t3 = bits(&t2);
				if t3.count_ones() <= 2 {
					let mut t4 = t3;
					while t4 != 0 {
						let j = t4.trailing_zeros() as usize;
						t4 &= t4 - 1;
						let mut x9_j: u32 = (x9).wrapping_add(j as u32);
						let t5 = words8(x10);
						let mut x10_j: u32 = t5[j];
						let t6 = words8(x11);
						let mut x11_j: u32 = t6[j];
						let t7 = words8(x12);
						let mut x12_j: u32 = t7[j];
						loop {
							if !((((x11_j).wrapping_sub(x10_j)) > (1u32))) { break; }
							x12_j = ((x10_j).wrapping_add(x11_j)).checked_div(2u32).unwrap_or(0);
							if (((((arg0.wrapping_add((((x12_j) as u64)).wrapping_mul(136u64) as usize).wrapping_add(8u64 as usize) as *const u32).read_unaligned()).checked_div(32u32).unwrap_or(0)).wrapping_add((2u32).wrapping_mul(x12_j))) <= (x9_j)) {
								x10_j = x12_j;
							} else {
								x11_j = x12_j;
							}
						}
						let mut t8 = words8(x10);
						t8[j] = x10_j as u32;
						x10 = regs8(t8);
						let mut t9 = words8(x11);
						t9[j] = x11_j as u32;
						x11 = regs8(t9);
						let mut t10 = words8(x12);
						t10[j] = x12_j as u32;
						x12 = regs8(t10);
					}
					break;
				}
				// Lanes part: each its own rounds.
				let t11 = sub_r(x11, x10);
				let t12 = splat(1u32);
				let t13 = cgt_r(t11, t12);
				t2 = and_r(t2, t13);
				if !(any(&t2)) { break; }
				let t14 = add_r(x10, x11);
				let t15: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t14[r], vdupq_n_s32(-1)));
				x12 = t15;
				let t16 = ix_on(t2, x12);
				let t17 = ld_u32((arg0).wrapping_add((8u64) as usize) as *const u8, t16, 136);
				let t18: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t17[r], vdupq_n_s32(-5)));
				let t19 = splat(2u32);
				let t20 = mul_r(t19, x12);
				let t21 = add_r(t18, t20);
				let t22 = iota(x9);
				let t23 = cle_r(t21, t22);
				let t24 = and_r(t2, t23);
				{
					x10 = bsl_r(t24, x12, x10);
				}
				let t25 = bic_r(t2, t23);
				{
					x11 = bsl_r(t25, x12, x11);
				}
			}
			let t26 = ix_on(live, x10);
			let t27 = ld_u32((arg0).wrapping_add((8u64) as usize) as *const u8, t26, 136);
			let t28: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t27[r], vdupq_n_s32(-5)));
			let t29 = splat(2u32);
			let t30 = mul_r(t29, x10);
			let t31 = add_r(t28, t30);
			x14 = t31;
			let t32 = ix_on(live, x10);
			let t33 = ld_u32((arg0).wrapping_add((4u64) as usize) as *const u8, t32, 136);
			x15 = t33;
			let t34 = iota(x9);
			let t35 = sub_r(t34, x14);
			x16 = t35;
			let t36 = cge_r(t34, x14);
			let t37 = splat(a1);
			let t38 = clt_r(t34, t37);
			let t39 = and_r(t36, t38);
			let t40 = splat(32u32);
			let t41 = mul_r(x16, t40);
			let t42 = clt_r(t41, x15);
			let t43 = and_r(t39, t42);
			x17 = t43;
			let t44 = mvn_r(x17);
			let mut t45 = [Z; 8];
			let t46 = and_r(live, t44);
			let t47 = bic_r(live, t44);
			{
				t45 = bsl_r(t46, t0, t45);
			}
			{
				let t48 = mul_r(x16, t40);
				let t49 = add_r(t48, t40);
				let t50 = cle_r(t49, x15);
				let mut t51 = [Z; 8];
				let t52 = and_r(t47, t50);
				let t53 = bic_r(t47, t50);
				{
					let t54 = splat(4294967295u32);
					t51 = bsl_r(t52, t54, t51);
				}
				{
					let t55 = mul_r(x16, t40);
					let t56 = sub_r(x15, t55);
					let t57 = splat(1u32);
					let t58: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t57[r], vreinterpretq_s32_u32(vandq_u32(t56[r], vdupq_n_u32(31)))));
					let t59 = sub_r(t58, t57);
					t51 = bsl_r(t53, t59, t51);
				}
				t45 = bsl_r(t47, t51, t45);
			}
			x18 = t45;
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
			let t60 = iota(x9);
			let t61 = splat(a1);
			let t62 = clt_r(t60, t61);
			let t63 = and_r(live, t62);
			if any(&t63) {
				x19 = 0u32;
				loop {
					// Rounds of one condition: every lane goes on.
					if !(((x19) < (32u32))) { break; }
					let mut t64: [uint32x4_t; 8];
					if all(&t63) {
						let t65 = (arg6 as *const u32).add((x8.wrapping_add((x19).wrapping_mul(64u32))) as usize);
						t64 = [vld1q_u32(t65.add(0)), vld1q_u32(t65.add(4)), vld1q_u32(t65.add(8)), vld1q_u32(t65.add(12)), vld1q_u32(t65.add(16)), vld1q_u32(t65.add(20)), vld1q_u32(t65.add(24)), vld1q_u32(t65.add(28))];
					} else {
						let t66 = iota(x8.wrapping_add((x19).wrapping_mul(64u32)));
						let t67 = ix_on(t63, t66);
						let t68 = arg6 as *const u32;
						let mut t69 = [Z; 8];
						let t70 = words8(t67);
						t69 = ldj_u32(|j| t68.add(t70[j] as usize) as *const u8);
						t64 = t69;
					}
					if ((x9.wrapping_mul(32u32).wrapping_add(x19)) as u64) + 31 * ((32u32) as u64) <= u32::MAX as u64 {
						let t71 = (arg1 as *mut u32).add((x9.wrapping_mul(32u32).wrapping_add(x19)) as usize);
						let t72 = (32u32) as usize;
						stj_u32(t63, t64, |j| t71.add(j * t72) as *mut u8);
					} else {
						let t73: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(32u32).wrapping_add(x19)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(32u32)));
						let t74 = words8(t73);
						stj_u32(t63, t64, |j| (arg1 as *mut u32).add(t74[j] as usize) as *mut u8);
					}
					let t75 = x19;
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
	let mut x10 = [Z; 8];
	let mut x11 = [Z; 8];
	let mut x12 = [Z; 8];
	let mut x13: u32 = 0;
	let mut x14 = [Z; 8];
	let mut x15 = [Z; 8];
	let mut x16 = [Z; 8];
	let mut x17 = [Z; 8];
	let mut x18 = [Z; 8];
	let mut x19: u32 = 0;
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
			let t1 = splat(a0);
			x11 = t1;
			let mut t2 = live;
			loop {
				let t3 = bits(&t2);
				if t3.count_ones() <= 2 {
					let mut t4 = t3;
					while t4 != 0 {
						let j = t4.trailing_zeros() as usize;
						t4 &= t4 - 1;
						let mut x9_j: u32 = (x9).wrapping_add(j as u32);
						let t5 = words8(x10);
						let mut x10_j: u32 = t5[j];
						let t6 = words8(x11);
						let mut x11_j: u32 = t6[j];
						let t7 = words8(x12);
						let mut x12_j: u32 = t7[j];
						loop {
							if !((((x11_j).wrapping_sub(x10_j)) > (1u32))) { break; }
							x12_j = ((x10_j).wrapping_add(x11_j)).checked_div(2u32).unwrap_or(0);
							if (((((arg0.wrapping_add((((x12_j) as u64)).wrapping_mul(136u64) as usize).wrapping_add(8u64 as usize) as *const u32).read_unaligned()).checked_div(32u32).unwrap_or(0)).wrapping_add((2u32).wrapping_mul(x12_j))) <= (x9_j)) {
								x10_j = x12_j;
							} else {
								x11_j = x12_j;
							}
						}
						let mut t8 = words8(x10);
						t8[j] = x10_j as u32;
						x10 = regs8(t8);
						let mut t9 = words8(x11);
						t9[j] = x11_j as u32;
						x11 = regs8(t9);
						let mut t10 = words8(x12);
						t10[j] = x12_j as u32;
						x12 = regs8(t10);
					}
					break;
				}
				// Lanes part: each its own rounds.
				let t11 = sub_r(x11, x10);
				let t12 = splat(1u32);
				let t13 = cgt_r(t11, t12);
				t2 = and_r(t2, t13);
				if !(any(&t2)) { break; }
				let t14 = add_r(x10, x11);
				let t15: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t14[r], vdupq_n_s32(-1)));
				x12 = t15;
				let t16 = ix_on(t2, x12);
				let t17 = ld_u32((arg0).wrapping_add((8u64) as usize) as *const u8, t16, 136);
				let t18: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t17[r], vdupq_n_s32(-5)));
				let t19 = splat(2u32);
				let t20 = mul_r(t19, x12);
				let t21 = add_r(t18, t20);
				let t22 = iota(x9);
				let t23 = cle_r(t21, t22);
				let t24 = and_r(t2, t23);
				{
					x10 = bsl_r(t24, x12, x10);
				}
				let t25 = bic_r(t2, t23);
				{
					x11 = bsl_r(t25, x12, x11);
				}
			}
			let t26 = ld_u32((arg0).wrapping_add((8u64) as usize) as *const u8, x10, 136);
			let t27: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t26[r], vdupq_n_s32(-5)));
			let t28 = splat(2u32);
			let t29 = mul_r(t28, x10);
			let t30 = add_r(t27, t29);
			x14 = t30;
			let t31 = ld_u32((arg0).wrapping_add((4u64) as usize) as *const u8, x10, 136);
			x15 = t31;
			let t32 = iota(x9);
			let t33 = sub_r(t32, x14);
			x16 = t33;
			let t34 = cge_r(t32, x14);
			let t35 = splat(a1);
			let t36 = clt_r(t32, t35);
			let t37 = and_r(t34, t36);
			let t38 = splat(32u32);
			let t39 = mul_r(x16, t38);
			let t40 = clt_r(t39, x15);
			let t41 = and_r(t37, t40);
			x17 = t41;
			let t42 = mvn_r(x17);
			let mut t43 = [Z; 8];
			let t44 = mvn_r(t42);
			{
				t43 = bsl_r(t42, t0, t43);
			}
			{
				let t45 = mul_r(x16, t38);
				let t46 = add_r(t45, t38);
				let t47 = cle_r(t46, x15);
				let mut t48 = [Z; 8];
				let t49 = and_r(t44, t47);
				let t50 = bic_r(t44, t47);
				{
					let t51 = splat(4294967295u32);
					t48 = bsl_r(t49, t51, t48);
				}
				{
					let t52 = mul_r(x16, t38);
					let t53 = sub_r(x15, t52);
					let t54 = splat(1u32);
					let t55: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t54[r], vreinterpretq_s32_u32(vandq_u32(t53[r], vdupq_n_u32(31)))));
					let t56 = sub_r(t55, t54);
					t48 = bsl_r(t50, t56, t48);
				}
				t43 = bsl_r(t44, t48, t43);
			}
			x18 = t43;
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
			let t57 = iota(x9);
			let t58 = splat(a1);
			let t59 = clt_r(t57, t58);
			let t60 = and_r(live, t59);
			if any(&t60) {
				x19 = 0u32;
				loop {
					// Rounds of one condition: every lane goes on.
					if !(((x19) < (32u32))) { break; }
					let mut t61: [uint32x4_t; 8];
					if all(&t60) {
						let t62 = (arg6 as *const u32).add((x8.wrapping_add((x19).wrapping_mul(64u32))) as usize);
						t61 = [vld1q_u32(t62.add(0)), vld1q_u32(t62.add(4)), vld1q_u32(t62.add(8)), vld1q_u32(t62.add(12)), vld1q_u32(t62.add(16)), vld1q_u32(t62.add(20)), vld1q_u32(t62.add(24)), vld1q_u32(t62.add(28))];
					} else {
						let t63 = iota(x8.wrapping_add((x19).wrapping_mul(64u32)));
						let t64 = ix_on(t60, t63);
						let t65 = arg6 as *const u32;
						let mut t66 = [Z; 8];
						let t67 = words8(t64);
						t66 = ldj_u32(|j| t65.add(t67[j] as usize) as *const u8);
						t61 = t66;
					}
					if ((x9.wrapping_mul(32u32).wrapping_add(x19)) as u64) + 31 * ((32u32) as u64) <= u32::MAX as u64 {
						let t68 = (arg1 as *mut u32).add((x9.wrapping_mul(32u32).wrapping_add(x19)) as usize);
						let t69 = (32u32) as usize;
						stj_u32(t60, t61, |j| t68.add(j * t69) as *mut u8);
					} else {
						let t70: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(32u32).wrapping_add(x19)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(32u32)));
						let t71 = words8(t70);
						stj_u32(t60, t61, |j| (arg1 as *mut u32).add(t71[j] as usize) as *mut u8);
					}
					let t72 = x19;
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
	let mut x12 = [Z; 8];
	let mut x13 = [Z; 8];
	let mut x14 = [Z; 8];
	let mut x15 = [Z; 8];
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18 = [Z; 8];
	let mut x19 = [Z; 8];
	let mut x20 = [Z; 8];
	let mut x21 = [Z; 8];
	let mut x22 = [Z; 8];
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25 = [Z; 8];
	let mut x26 = [Z; 8];
	let mut x27 = [Z; 8];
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
				let t7 = add_r(t5, t6);
				x12 = t7;
				let t8 = splat(4294967295u32);
				x13 = t8;
				let t9: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x6[r], vnegq_s32(vdupq_n_s32(((x11) & 31) as i32))));
				let t10 = splat(1u32);
				let t11 = and_r(t9, t10);
				let t12 = [Z; 8];
				let t13 = cne_r(t11, t12);
				let t14 = cgt_r(x12, t12);
				let t15 = and_r(t13, t14);
				let t16 = and_r(live, t15);
				if any(&t16) {
					let t17 = b5_r3al136_p(l, lid0, t16, arg3, x3b, x3i);
					let t18 = sub_r(x12, t10);
					let t19 = b4_lal136l_p(l, lid0, t16, t17, x3b, x3i, t18);
					let t20: [uint32x4_t; 8] = lo(t19);
					x14 = t20;
					let t21 = and_r(x14, t10);
					let t22 = ceq_r(t21, t12);
					let mut t23 = [Z; 8];
					let t24 = and_r(t16, t22);
					let t25 = bic_r(t16, t22);
					{
						let t26 = sub_r(x12, t10);
						t23 = bsl_r(t24, t26, t23);
					}
					{
						let t27 = splat(2u32);
						let t28 = and_r(x14, t27);
						let t29 = cne_r(t28, t12);
						let mut t30 = [Z; 8];
						let t31 = and_r(t25, t29);
						let t32 = bic_r(t25, t29);
						{
							let t33: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x14[r], vnegq_s32(vdupq_n_s32(((2u32) & 31) as i32))));
							let t34 = sub_r(x12, t33);
							t30 = bsl_r(t31, t34, t30);
						}
						{
							let t35: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x14[r], vnegq_s32(vdupq_n_s32(((2u32) & 31) as i32))));
							let t36 = sub_r(x12, t35);
							let t37 = splat(2147483648u32);
							let t38 = orr_r(t37, t36);
							t30 = bsl_r(t32, t38, t30);
						}
						t23 = bsl_r(t25, t30, t23);
					}
					x13 = bsl_r(t16, t23, x13);
					let t39 = splat(2147483648u32);
					let t40 = and_r(x13, t39);
					let t41 = cne_r(t40, t12);
					let t42 = splat(!(2147483648u32));
					let t43 = and_r(x13, t42);
					let t44: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t43[r], vdupq_n_s32(-5)));
					let t45 = add_r(x4, t44);
					let t46 = splat(x8);
					let t47 = clt_r(t45, t46);
					let t48 = and_r(t41, t47);
					let t49 = and_r(t16, t48);
					if any(&t49) {
						let t50 = b6_o6s_p(l, lid0, t49, arg6_x10.wrapping_add((256u64).wrapping_mul(4u64) as usize), 1u32);
						x15 = t50;
						let t51 = splat(256u32);
						let t52 = clt_r(x15, t51);
						let t53 = and_r(t49, t52);
						{
							let t54: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x7.wrapping_mul(32u32).wrapping_add(x11)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(32u32)));
							let t55 = words8(x15);
							stj_u32(t53, t54, |j| (arg6_x10 as *mut u32).add(t55[j] as usize) as *mut u8);
						}
						let t56 = bic_r(t49, t52);
						if any(&t56) {
							let t57 = splat(!(2147483648u32));
							let t58 = and_r(x13, t57);
							let t59 = b7_r3al136l_p(l, lid0, t56, arg3, x3b, x3i, t58);
							x13 = bsl_r(t56, t59, x13);
						}
					}
				}
				let t60 = (arg6 as *mut u32).add((x7.wrapping_add((x11).wrapping_mul(64u32))) as usize);
				if all(&live) {
					vst1q_u32(t60.add(0), x13[0]);
					vst1q_u32(t60.add(4), x13[1]);
					vst1q_u32(t60.add(8), x13[2]);
					vst1q_u32(t60.add(12), x13[3]);
					vst1q_u32(t60.add(16), x13[4]);
					vst1q_u32(t60.add(20), x13[5]);
					vst1q_u32(t60.add(24), x13[6]);
					vst1q_u32(t60.add(28), x13[7]);
				} else {
					stj_u32(live, x13, |j| t60.add(j) as *mut u8);
				}
				let t61 = x11;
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
			let t62 = b9_o6_p(l, lid0, live, arg6_x10.wrapping_add((256u64).wrapping_mul(4u64) as usize));
			let t63 = b8_ss_p(l, lid0, live, t62, 256u32);
			x16 = t63;
			x17 = x7;
			let mut t64 = live;
			loop {
				// Lanes part: each its own rounds.
				let t65 = iota(x17);
				let t66 = splat(x16);
				let t67 = clt_r(t65, t66);
				t64 = and_r(t64, t67);
				if !(any(&t64)) { break; }
				let mut t68: [uint32x4_t; 8];
				if all(&t64) {
					let t69 = (arg6_x10 as *const u32).add((x17) as usize);
					t68 = [vld1q_u32(t69.add(0)), vld1q_u32(t69.add(4)), vld1q_u32(t69.add(8)), vld1q_u32(t69.add(12)), vld1q_u32(t69.add(16)), vld1q_u32(t69.add(20)), vld1q_u32(t69.add(24)), vld1q_u32(t69.add(28))];
				} else {
					let t70 = ix_on(t64, t65);
					let t71 = arg6_x10 as *const u32;
					let mut t72 = [Z; 8];
					let t73 = words8(t70);
					t72 = ldj_u32(|j| t71.add(t73[j] as usize) as *const u8);
					t68 = t72;
				}
				x18 = t68;
				let t74: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x18[r], vdupq_n_s32(-5)));
				let t75 = splat(x8);
				let t76 = add_r(t75, t74);
				x19 = t76;
				let t77 = [Z; 8];
				x20 = t77;
				let t78 = splat(x1);
				x21 = t78;
				let mut t79 = t64;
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
								if !((((x21_j).wrapping_sub(x20_j)) > (1u32))) { break; }
								x22_j = ((x20_j).wrapping_add(x21_j)).checked_div(2u32).unwrap_or(0);
								if (((((arg0.wrapping_add((((x22_j) as u64)).wrapping_mul(136u64) as usize).wrapping_add(8u64 as usize) as *const u32).read_unaligned()).checked_div(32u32).unwrap_or(0)).wrapping_add((2u32).wrapping_mul(x22_j))) <= (x19_j)) {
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
					let t89 = sub_r(x21, x20);
					let t90 = splat(1u32);
					let t91 = cgt_r(t89, t90);
					t79 = and_r(t79, t91);
					if !(any(&t79)) { break; }
					let t92 = add_r(x20, x21);
					let t93: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t92[r], vdupq_n_s32(-1)));
					x22 = t93;
					let t94 = ix_on(t79, x22);
					let t95 = ld_u32((arg0).wrapping_add((8u64) as usize) as *const u8, t94, 136);
					let t96: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t95[r], vdupq_n_s32(-5)));
					let t97 = splat(2u32);
					let t98 = mul_r(t97, x22);
					let t99 = add_r(t96, t98);
					let t100 = cle_r(t99, x19);
					let t101 = and_r(t79, t100);
					{
						x20 = bsl_r(t101, x22, x20);
					}
					let t102 = bic_r(t79, t100);
					{
						x21 = bsl_r(t102, x22, x21);
					}
				}
				let t103: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x18[r], vdupq_n_u32(31u32)));
				let t104 = splat(64u32);
				let t105 = mul_r(t103, t104);
				let t106: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x18[r], vdupq_n_s32(-5)));
				let t107 = add_r(t105, t106);
				let t108 = ix_on(t64, t107);
				let t109 = arg6 as *const u32;
				let mut t110 = [Z; 8];
				let t111 = words8(t108);
				t110 = ldj_u32(|j| t109.add(t111[j] as usize) as *const u8);
				let t112 = splat(!(2147483648u32));
				let t113 = and_r(t110, t112);
				let t114 = b7_r3al136r0l_p(l, lid0, t64, arg3, arg0, x20, t113);
				let t115: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x18[r], vdupq_n_u32(31u32)));
				let t116 = mul_r(t115, t104);
				let t117: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x18[r], vdupq_n_s32(-5)));
				let t118 = add_r(t116, t117);
				let t119 = words8(t118);
				stj_u32(t64, t114, |j| (arg6 as *mut u32).add(t119[j] as usize) as *mut u8);
				let t120 = and_r(t64, live);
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
				let mut t121 = [Z; 8];
				let mut t122: [uint32x4_t; 8];
				if all(&live) {
					let t123 = (arg6 as *const u32).add((x7.wrapping_add((x24).wrapping_mul(64u32))) as usize);
					t122 = [vld1q_u32(t123.add(0)), vld1q_u32(t123.add(4)), vld1q_u32(t123.add(8)), vld1q_u32(t123.add(12)), vld1q_u32(t123.add(16)), vld1q_u32(t123.add(20)), vld1q_u32(t123.add(24)), vld1q_u32(t123.add(28))];
				} else {
					let t124 = iota(x7.wrapping_add((x24).wrapping_mul(64u32)));
					let t125 = ix_on(live, t124);
					let t126 = arg6 as *const u32;
					let mut t127 = [Z; 8];
					let t128 = words8(t125);
					t127 = ldj_u32(|j| t126.add(t128[j] as usize) as *const u8);
					t122 = t127;
				}
				x25 = t122;
				let t129 = splat(4294967295u32);
				let t130 = ceq_r(x25, t129);
				let t131 = splat(2147483648u32);
				let t132 = and_r(x25, t131);
				let t133 = [Z; 8];
				let t134 = ceq_r(t132, t133);
				let t135 = orr_r(t130, t134);
				let t136 = and_r(live, t135);
				if any(&t136) {
					t121 = orr_r(t121, t136);
				}
				let t137: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(live[r], live[r]), t121[r]));
				if any(&t137) {
					let t138 = splat(!(2147483648u32));
					let t139 = and_r(x25, t138);
					x26 = bsl_r(t137, t139, x26);
					let t140: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x26[r], vdupq_n_s32(-5)));
					let t141 = add_r(x4, t140);
					x27 = bsl_r(t137, t141, x27);
					let t142 = splat(x8);
					let t143 = cge_r(x27, t142);
					let t144 = splat((x8).wrapping_add(64u32));
					let t145 = clt_r(x27, t144);
					let t146 = and_r(t143, t145);
					let t147 = and_r(t137, t146);
					if any(&t147) {
						let t148: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x26[r], vdupq_n_u32(31u32)));
						let t149 = splat(64u32);
						let t150 = mul_r(t148, t149);
						let t151 = splat(x8);
						let t152 = sub_r(x27, t151);
						let t153 = add_r(t150, t152);
						let t154 = ix_on(t147, t153);
						let t155 = arg6 as *const u32;
						let mut t156 = [Z; 8];
						let t157 = words8(t154);
						t156 = ldj_u32(|j| t155.add(t157[j] as usize) as *const u8);
						let t158 = (arg6 as *mut u32).add((x7.wrapping_add((x24).wrapping_mul(64u32))) as usize);
						if all(&t147) {
							vst1q_u32(t158.add(0), t156[0]);
							vst1q_u32(t158.add(4), t156[1]);
							vst1q_u32(t158.add(8), t156[2]);
							vst1q_u32(t158.add(12), t156[3]);
							vst1q_u32(t158.add(16), t156[4]);
							vst1q_u32(t158.add(20), t156[5]);
							vst1q_u32(t158.add(24), t156[6]);
							vst1q_u32(t158.add(28), t156[7]);
						} else {
							stj_u32(t147, t156, |j| t158.add(j) as *mut u8);
						}
					}
				}
				let t159 = x24;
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
				let mut t160 = [Z; 8];
				let mut t161: [uint32x4_t; 8];
				if all(&live) {
					let t162 = (arg6 as *const u32).add((x7.wrapping_add((x24).wrapping_mul(64u32))) as usize);
					t161 = [vld1q_u32(t162.add(0)), vld1q_u32(t162.add(4)), vld1q_u32(t162.add(8)), vld1q_u32(t162.add(12)), vld1q_u32(t162.add(16)), vld1q_u32(t162.add(20)), vld1q_u32(t162.add(24)), vld1q_u32(t162.add(28))];
				} else {
					let t163 = iota(x7.wrapping_add((x24).wrapping_mul(64u32)));
					let t164 = ix_on(live, t163);
					let t165 = arg6 as *const u32;
					let mut t166 = [Z; 8];
					let t167 = words8(t164);
					t166 = ldj_u32(|j| t165.add(t167[j] as usize) as *const u8);
					t161 = t166;
				}
				x25 = t161;
				let t168 = splat(4294967295u32);
				let t169 = ceq_r(x25, t168);
				let t170 = splat(2147483648u32);
				let t171 = and_r(x25, t170);
				let t172 = [Z; 8];
				let t173 = ceq_r(t171, t172);
				let t174 = orr_r(t169, t173);
				let t175 = and_r(live, t174);
				if any(&t175) {
					t160 = orr_r(t160, t175);
				}
				let t176: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(live[r], live[r]), t160[r]));
				if any(&t176) {
					let t177 = splat(!(2147483648u32));
					let t178 = and_r(x25, t177);
					x26 = bsl_r(t176, t178, x26);
					let t179: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x26[r], vdupq_n_s32(-5)));
					let t180 = add_r(x4, t179);
					x27 = bsl_r(t176, t180, x27);
					let t181 = splat(x8);
					let t182 = cge_r(x27, t181);
					let t183 = splat((x8).wrapping_add(64u32));
					let t184 = clt_r(x27, t183);
					let t185 = and_r(t182, t184);
					let t186 = and_r(t176, t185);
					if any(&t186) {
						let t187: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x26[r], vdupq_n_u32(31u32)));
						let t188 = splat(64u32);
						let t189 = mul_r(t187, t188);
						let t190 = splat(x8);
						let t191 = sub_r(x27, t190);
						let t192 = add_r(t189, t191);
						let t193 = ix_on(t186, t192);
						let t194 = arg6 as *const u32;
						let mut t195 = [Z; 8];
						let t196 = words8(t193);
						t195 = ldj_u32(|j| t194.add(t196[j] as usize) as *const u8);
						let t197 = (arg6 as *mut u32).add((x7.wrapping_add((x24).wrapping_mul(64u32))) as usize);
						if all(&t186) {
							vst1q_u32(t197.add(0), t195[0]);
							vst1q_u32(t197.add(4), t195[1]);
							vst1q_u32(t197.add(8), t195[2]);
							vst1q_u32(t197.add(12), t195[3]);
							vst1q_u32(t197.add(16), t195[4]);
							vst1q_u32(t197.add(20), t195[5]);
							vst1q_u32(t197.add(24), t195[6]);
							vst1q_u32(t197.add(28), t195[7]);
						} else {
							stj_u32(t186, t195, |j| t197.add(j) as *mut u8);
						}
					}
				}
				let t198 = x24;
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
				let mut t199 = [Z; 8];
				let mut t200: [uint32x4_t; 8];
				if all(&live) {
					let t201 = (arg6 as *const u32).add((x7.wrapping_add((x24).wrapping_mul(64u32))) as usize);
					t200 = [vld1q_u32(t201.add(0)), vld1q_u32(t201.add(4)), vld1q_u32(t201.add(8)), vld1q_u32(t201.add(12)), vld1q_u32(t201.add(16)), vld1q_u32(t201.add(20)), vld1q_u32(t201.add(24)), vld1q_u32(t201.add(28))];
				} else {
					let t202 = iota(x7.wrapping_add((x24).wrapping_mul(64u32)));
					let t203 = ix_on(live, t202);
					let t204 = arg6 as *const u32;
					let mut t205 = [Z; 8];
					let t206 = words8(t203);
					t205 = ldj_u32(|j| t204.add(t206[j] as usize) as *const u8);
					t200 = t205;
				}
				x25 = t200;
				let t207 = splat(4294967295u32);
				let t208 = ceq_r(x25, t207);
				let t209 = splat(2147483648u32);
				let t210 = and_r(x25, t209);
				let t211 = [Z; 8];
				let t212 = ceq_r(t210, t211);
				let t213 = orr_r(t208, t212);
				let t214 = and_r(live, t213);
				if any(&t214) {
					t199 = orr_r(t199, t214);
				}
				let t215: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(live[r], live[r]), t199[r]));
				if any(&t215) {
					let t216 = splat(!(2147483648u32));
					let t217 = and_r(x25, t216);
					x26 = bsl_r(t215, t217, x26);
					let t218: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x26[r], vdupq_n_s32(-5)));
					let t219 = add_r(x4, t218);
					x27 = bsl_r(t215, t219, x27);
					let t220 = splat(x8);
					let t221 = cge_r(x27, t220);
					let t222 = splat((x8).wrapping_add(64u32));
					let t223 = clt_r(x27, t222);
					let t224 = and_r(t221, t223);
					let t225 = and_r(t215, t224);
					if any(&t225) {
						let t226: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x26[r], vdupq_n_u32(31u32)));
						let t227 = splat(64u32);
						let t228 = mul_r(t226, t227);
						let t229 = splat(x8);
						let t230 = sub_r(x27, t229);
						let t231 = add_r(t228, t230);
						let t232 = ix_on(t225, t231);
						let t233 = arg6 as *const u32;
						let mut t234 = [Z; 8];
						let t235 = words8(t232);
						t234 = ldj_u32(|j| t233.add(t235[j] as usize) as *const u8);
						let t236 = (arg6 as *mut u32).add((x7.wrapping_add((x24).wrapping_mul(64u32))) as usize);
						if all(&t225) {
							vst1q_u32(t236.add(0), t234[0]);
							vst1q_u32(t236.add(4), t234[1]);
							vst1q_u32(t236.add(8), t234[2]);
							vst1q_u32(t236.add(12), t234[3]);
							vst1q_u32(t236.add(16), t234[4]);
							vst1q_u32(t236.add(20), t234[5]);
							vst1q_u32(t236.add(24), t234[6]);
							vst1q_u32(t236.add(28), t234[7]);
						} else {
							stj_u32(t225, t234, |j| t236.add(j) as *mut u8);
						}
					}
				}
				let t237 = x24;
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
	let t0 = b10_lal136l_p(l, lid0, live, x0, x1b, x1i, x2);
	res = t0;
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
	let t2 = cat_w([Z; 8], lo(t1));
	let t3 = ix_on(live, x1i);
	let t4 = ld_u32(x1b as *const u8, t3, 136);
	let t5 = orr_r(lo(t2), t4);
	let t6 = cat_w(t5, hi(t2));
	let t7 = cat_w(live, live);
	let t8: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t6[r], t7[r]));
	let t9: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t6[(r + 8)], t7[(r + 8)]));
	let t10 = cat_w(t8, t9);
	let t11: u64 = ((arg3) as usize as u64);
	let t12 = splat((t11) as u32);
	let t13 = splat(((t11) >> 32) as u32);
	let t14 = add_r(t12, lo(t10));
	let t15 = clt_r(t14, t12);
	let t16 = adc_r(t13, hi(t10), t15);
	let t17 = cat_w(lo(t14), t16);
	res = t17;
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
	let t2 = cat_w([Z; 8], lo(t1));
	let t3 = ix_on(live, x1i);
	let t4 = ld_u32(arg0 as *const u8, t3, 136);
	let t5 = orr_r(lo(t2), t4);
	let t6 = cat_w(t5, hi(t2));
	let t7 = cat_w(live, live);
	let t8: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t6[r], t7[r]));
	let t9: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t6[(r + 8)], t7[(r + 8)]));
	let t10 = cat_w(t8, t9);
	let t11: u64 = ((arg3) as usize as u64);
	let t12 = splat((t11) as u32);
	let t13 = splat(((t11) >> 32) as u32);
	let t14 = add_r(t12, lo(t10));
	let t15 = clt_r(t14, t12);
	let t16 = adc_r(t13, hi(t10), t15);
	let t17 = cat_w(lo(t14), t16);
	res = t17;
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
	let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(t4), t3[r], vdupq_n_u32(x1)));
	res = t5;
	return res;
}

/// `tape_parent`.
#[inline(always)]
unsafe fn b7_r3al136l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg3: *const u8, x1b: *const u8, x1i: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = b5_r3al136_p(l, lid0, live, arg3, x1b, x1i);
	let t1 = b11_lal136l_p(l, lid0, live, t0, x1b, x1i, x2);
	res = t1;
	return res;
}

/// `tape_parent`.
#[inline(always)]
unsafe fn b7_r3al136r0l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg3: *const u8, arg0: *const u8, x1i: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = b5_r3al136r0_p(l, lid0, live, arg3, arg0, x1i);
	let t1 = b11_lal136r0l_p(l, lid0, live, t0, arg0, x1i, x2);
	res = t1;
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
	let t0 = b12_lal136sl_p(l, lid0, live, x0, x1b, x1i, 0u32, x2);
	res = t0;
	return res;
}

/// `clif_f16_slot`.
#[inline(always)]
unsafe fn b10_lal136r0l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], arg0: *const u8, x1i: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = b12_lal136r0sl_p(l, lid0, live, x0, arg0, x1i, 0u32, x2);
	res = t0;
	return res;
}

/// `clif_tape_parent`.
#[inline(always)]
unsafe fn b11_lal136l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = b13_lal136l_p(l, lid0, live, x0, x1b, x1i, x2);
	res = t0;
	return res;
}

/// `clif_tape_parent`.
#[inline(always)]
unsafe fn b11_lal136r0l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], arg0: *const u8, x1i: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = b13_lal136r0l_p(l, lid0, live, x0, arg0, x1i, x2);
	res = t0;
	return res;
}

/// `clif_f16_get`.
#[inline(always)]
unsafe fn b12_lal136sl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: [uint32x4_t; 8], x2: u32, x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x4 = [Z; 8];
	let mut x5 = [Z; 8];
	let mut x6 = [Z; 16];
	let mut x7 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = b14_lal136s_p(l, lid0, live, x0, x1b, x1i, x2);
	x4 = t0;
	let t1: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32(((10u32) & 31) as i32))));
	let t2 = b15_lal136sl_p(l, lid0, live, x0, x1b, x1i, (1u32).wrapping_add(x2), t1);
	x5 = t2;
	let t3 = b16_l_p(l, lid0, live, x4);
	x6 = t3;
	let t4 = splat(1023u32);
	let t5 = and_r(x3, t4);
	let t6 = mul_r(t5, x4);
	let t7 = b17_lal136lls_p(l, lid0, live, x0, x1b, x1i, x5, t6, 8u32);
	let t8: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t7[r], x6[r]));
	let t9: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t7[(r + 8)], x6[(r + 8)]));
	let t10 = cat_w(t8, t9);
	x7 = t10;
	let t11: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(x7[r], x7[(r + 8)], x6[r], x6[(r + 8)]));
	let mut t12 = [Z; 16];
	let t13 = and_r(live, t11);
	let t14 = bic_r(live, t11);
	if any(&t13) {
		let t15: [uint32x4_t; 16];
		let t16 = bits(&t13);
		if t16.count_ones() <= 2 {
			let t17 = words16(x0);
			let t18 = words8(x1i);
			let t19 = words8(x3);
			let mut t20 = [0u32; 64];
			let mut t21 = t16;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = splat64((((((t17[32 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8)) as usize as u64));
				let t23 = splat(t19[j]);
				let t24 = b18_lssl_p(l, lid0, splat(u32::MAX), t22, (x1b as *const u8).wrapping_add(((t18[j]) as usize).wrapping_mul(136)), (x2).wrapping_add(1u32), t23);
				t20[j] = vgetq_lane_u32::<0>(t24[0]);
				t20[32 + j] = vgetq_lane_u32::<0>(t24[8]);
			}
			t15 = regs16(t20);
		} else {
			let t25 = b18_lal136sl_p(l, lid0, t13, x0, x1b, x1i, (x2).wrapping_add(1u32), x3);
			t15 = t25;
		}
		t12 = bsl_w(t13, t15, t12);
	}
	{
		t12 = bsl_w(t14, x7, t12);
	}
	res = t12;
	return res;
}

/// `clif_f16_get`.
#[inline(always)]
unsafe fn b12_lal136r0sl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], arg0: *const u8, x1i: [uint32x4_t; 8], x2: u32, x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x4 = [Z; 8];
	let mut x5 = [Z; 8];
	let mut x6 = [Z; 16];
	let mut x7 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = b14_lal136r0s_p(l, lid0, live, x0, arg0, x1i, x2);
	x4 = t0;
	let t1: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32(((10u32) & 31) as i32))));
	let t2 = b15_lal136r0sl_p(l, lid0, live, x0, arg0, x1i, (1u32).wrapping_add(x2), t1);
	x5 = t2;
	let t3 = b16_l_p(l, lid0, live, x4);
	x6 = t3;
	let t4 = splat(1023u32);
	let t5 = and_r(x3, t4);
	let t6 = mul_r(t5, x4);
	let t7 = b17_lal136r0lls_p(l, lid0, live, x0, arg0, x1i, x5, t6, 8u32);
	let t8: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t7[r], x6[r]));
	let t9: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t7[(r + 8)], x6[(r + 8)]));
	let t10 = cat_w(t8, t9);
	x7 = t10;
	let t11: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(x7[r], x7[(r + 8)], x6[r], x6[(r + 8)]));
	let mut t12 = [Z; 16];
	let t13 = and_r(live, t11);
	let t14 = bic_r(live, t11);
	if any(&t13) {
		let t15: [uint32x4_t; 16];
		let t16 = bits(&t13);
		if t16.count_ones() <= 2 {
			let t17 = words16(x0);
			let t18 = words8(x1i);
			let t19 = words8(x3);
			let mut t20 = [0u32; 64];
			let mut t21 = t16;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = splat64((((((t17[32 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8)) as usize as u64));
				let t23 = splat(t19[j]);
				let t24 = b18_lssl_p(l, lid0, splat(u32::MAX), t22, (arg0 as *const u8).wrapping_add(((t18[j]) as usize).wrapping_mul(136)), (x2).wrapping_add(1u32), t23);
				t20[j] = vgetq_lane_u32::<0>(t24[0]);
				t20[32 + j] = vgetq_lane_u32::<0>(t24[8]);
			}
			t15 = regs16(t20);
		} else {
			let t25 = b18_lal136r0sl_p(l, lid0, t13, x0, arg0, x1i, (x2).wrapping_add(1u32), x3);
			t15 = t25;
		}
		t12 = bsl_w(t13, t15, t12);
	}
	{
		t12 = bsl_w(t14, x7, t12);
	}
	res = t12;
	return res;
}

/// `clif_f16_parent`.
#[inline(always)]
unsafe fn b13_lal136l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = b19_lal136l_p(l, lid0, live, x0, x1b, x1i, x2);
	x3 = t0;
	let mut t1 = live;
	loop {
		// Lanes part: each its own rounds.
		let t2: u64 = (1u64).wrapping_shl((32u64) as u32);
		let t3 = splat((t2) as u32);
		let t4 = splat(((t2) >> 32) as u32);
		let t5 = and_r(lo(x3), t3);
		let t6 = and_r(hi(x3), t4);
		let t7 = cat_w(t5, t6);
		let t8: u64 = 0u64;
		let t9 = splat((t8) as u32);
		let t10: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(t7[r], t7[(r + 8)], t9[r], Z));
		let t11 = mvn_r(t10);
		t1 = and_r(t1, t11);
		if !(any(&t1)) { break; }
		let t12: [uint32x4_t; 8] = lo(x3);
		let t13 = b19_lal136l_p(l, lid0, t1, x0, x1b, x1i, t12);
		x3 = bsl_w(t1, t13, x3);
	}
	let t14: [uint32x4_t; 8] = lo(x3);
	res = t14;
	return res;
}

/// `clif_f16_parent`.
#[inline(always)]
unsafe fn b13_lal136r0l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], arg0: *const u8, x1i: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = b19_lal136r0l_p(l, lid0, live, x0, arg0, x1i, x2);
	x3 = t0;
	let mut t1 = live;
	loop {
		// Lanes part: each its own rounds.
		let t2: u64 = (1u64).wrapping_shl((32u64) as u32);
		let t3 = splat((t2) as u32);
		let t4 = splat(((t2) >> 32) as u32);
		let t5 = and_r(lo(x3), t3);
		let t6 = and_r(hi(x3), t4);
		let t7 = cat_w(t5, t6);
		let t8: u64 = 0u64;
		let t9 = splat((t8) as u32);
		let t10: [uint32x4_t; 8] = core::array::from_fn(|r| veq64q_u32(t7[r], t7[(r + 8)], t9[r], Z));
		let t11 = mvn_r(t10);
		t1 = and_r(t1, t11);
		if !(any(&t1)) { break; }
		let t12: [uint32x4_t; 8] = lo(x3);
		let t13 = b19_lal136r0l_p(l, lid0, t1, x0, arg0, x1i, t12);
		x3 = bsl_w(t1, t13, x3);
	}
	let t14: [uint32x4_t; 8] = lo(x3);
	res = t14;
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
	let t3 = and_r(t1, t2);
	res = t3;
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
	let t3 = and_r(t1, t2);
	res = t3;
	return res;
}

/// `clif_f16_column`.
#[inline(always)]
unsafe fn b15_lal136sl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: [uint32x4_t; 8], x2: u32, x3: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x4 = [Z; 8];
	let mut x5 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = b20_lal136s_p(l, lid0, live, x0, x1b, x1i, 40u32);
	let t1 = mul_r(x3, t0);
	let t2 = b21_lal136s_p(l, lid0, live, x0, x1b, x1i, 0u32);
	let t3 = add_r(t1, t2);
	x4 = t3;
	if ((x2) == (0u32)) {
		res = x4;
		return res;
	}
	let t4 = b20_lal136s_p(l, lid0, live, x0, x1b, x1i, 4u32);
	let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x3[r], vdupq_n_s32(((10u32) & 31) as i32)));
	let t6 = sub_r(t4, t5);
	let t7 = b22_ls_p(l, lid0, live, t6, 1024u32);
	x5 = t7;
	let t8 = b21_lal136s_p(l, lid0, live, x0, x1b, x1i, x2);
	let t9 = mul_r(x5, t8);
	let t10 = add_r(x4, t9);
	res = t10;
	return res;
}

/// `clif_f16_column`.
#[inline(always)]
unsafe fn b15_lal136r0sl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], arg0: *const u8, x1i: [uint32x4_t; 8], x2: u32, x3: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x4 = [Z; 8];
	let mut x5 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = b20_lal136r0s_p(l, lid0, live, x0, arg0, x1i, 40u32);
	let t1 = mul_r(x3, t0);
	let t2 = b21_lal136r0s_p(l, lid0, live, x0, arg0, x1i, 0u32);
	let t3 = add_r(t1, t2);
	x4 = t3;
	if ((x2) == (0u32)) {
		res = x4;
		return res;
	}
	let t4 = b20_lal136r0s_p(l, lid0, live, x0, arg0, x1i, 4u32);
	let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x3[r], vdupq_n_s32(((10u32) & 31) as i32)));
	let t6 = sub_r(t4, t5);
	let t7 = b22_ls_p(l, lid0, live, t6, 1024u32);
	x5 = t7;
	let t8 = b21_lal136r0s_p(l, lid0, live, x0, arg0, x1i, x2);
	let t9 = mul_r(x5, t8);
	let t10 = add_r(x4, t9);
	res = t10;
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
		let t7: u64 = 1u64;
		let t8 = splat((t7) as u32);
		let t9: [uint32x4_t; 8] = lo(t6);
		let t10: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t9[r], vdupq_n_u32(63)));
		let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t8[r], vreinterpretq_s32_u32(t10[r])));
		let t12: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t8[r], vsubq_s32(vreinterpretq_s32_u32(t10[r]), vdupq_n_s32(32))));
		let t13 = cat_w(t11, t12);
		let t14: u64 = 1u64;
		let t15 = splat((t14) as u32);
		let t16 = clt_r(lo(t13), t15);
		let t17 = sub_r(lo(t13), t15);
		let t18: [uint32x4_t; 8] = core::array::from_fn(|r| vsbcq_u32(t13[(r + 8)], Z, t16[r]));
		let t19 = cat_w(t17, t18);
		t2 = bsl_w(t4, t19, t2);
	}
	res = t2;
	return res;
}

/// `clif_f16_ld`.
#[inline(always)]
unsafe fn b17_lssls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: *const u8, x2: u32, x3: [uint32x4_t; 8], x4: u32) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = b23_lsls_p(l, lid0, live, x0, x2, x3, x4);
	res = t0;
	return res;
}

/// `clif_f16_ld`.
#[inline(always)]
unsafe fn b17_lal136lls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8], x4: u32) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = b23_llls_p(l, lid0, live, x0, x2, x3, x4);
	res = t0;
	return res;
}

/// `clif_f16_ld`.
#[inline(always)]
unsafe fn b17_lal136r0lls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], arg0: *const u8, x1i: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8], x4: u32) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = b23_llls_p(l, lid0, live, x0, x2, x3, x4);
	res = t0;
	return res;
}

/// `clif_f16_side`.
#[inline(always)]
unsafe fn b18_lssl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: *const u8, x2: u32, x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6 = [Z; 8];
	let mut x7 = [Z; 8];
	let mut x8 = [Z; 8];
	let mut x9: u32 = 0;
	let mut x10 = [Z; 8];
	let mut x11 = [Z; 8];
	let mut x12 = [Z; 8];
	let mut x13 = [Z; 8];
	let mut x14 = [Z; 8];
	let mut x15 = [Z; 8];
	let mut x16: u64 = 0;
	let mut x17 = [Z; 16];
	let mut x18 = [Z; 8];
	let mut x19 = [Z; 8];
	let mut x20 = [Z; 16];
	let mut x21 = [Z; 16];
	let mut x22 = [Z; 16];
	let mut x23 = [Z; 8];
	let mut x24: u32 = 0;
	let mut x25 = [Z; 8];
	let mut x26 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = b20_lss_p(l, lid0, live, x0, x1, (44u32).wrapping_add((4u32).wrapping_mul(x2)));
	x4 = t0;
	let t1 = b20_lss_p(l, lid0, live, x0, x1, (60u32).wrapping_add((4u32).wrapping_mul(x2)));
	x5 = t1;
	let t2: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32(((10u32) & 31) as i32))));
	x6 = t2;
	let t3 = splat(4u32);
	let t4 = mul_r(x6, t3);
	let t5 = b17_lssls_p(l, lid0, live, x0, x1, x5, t4, 4u32);
	let t6: [uint32x4_t; 8] = lo(t5);
	x7 = t6;
	let t7 = mul_r(x6, t3);
	let t8 = add_r(t7, t3);
	let t9 = b17_lssls_p(l, lid0, live, x0, x1, x5, t8, 4u32);
	let t10: [uint32x4_t; 8] = lo(t9);
	x8 = t10;
	let t11 = b20_lss_p(l, lid0, live, x0, x1, 4u32);
	x9 = ((t11).wrapping_add(255u32)).wrapping_shr((8u32) as u32);
	let t12 = mul_r(x6, t3);
	let t13 = splat(x9);
	let t14 = sub_r(t13, t12);
	let t15 = b24_sl_p(l, lid0, live, 4u32, t14);
	x10 = t15;
	let t16: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32(((8u32) & 31) as i32))));
	let t17 = splat(3u32);
	let t18 = and_r(t16, t17);
	x11 = t18;
	let t19 = [Z; 8];
	let t20 = ceq_r(x11, t19);
	let mut t21 = [Z; 8];
	let t22 = and_r(live, t20);
	let t23 = bic_r(live, t20);
	{
		t21 = bsl_r(t22, t19, t21);
	}
	if any(&t23) {
		let t24 = splat(1u32);
		let t25 = sub_r(x11, t24);
		let t26 = splat(2u32);
		let t27 = mul_r(t26, t25);
		let t28 = add_r(x7, t27);
		let t29 = b25_ll_p(l, lid0, t23, t28, x8);
		let t30 = b17_lssls_p(l, lid0, t23, x0, x1, x4, t29, 2u32);
		let t31: [uint32x4_t; 8] = lo(t30);
		t21 = bsl_r(t23, t31, t21);
	}
	x12 = t21;
	let t32 = splat(2u32);
	let t33 = mul_r(t32, x11);
	let t34 = add_r(x7, t33);
	let t35 = b25_ll_p(l, lid0, live, t34, x8);
	let t36 = b17_lssls_p(l, lid0, live, x0, x1, x4, t35, 2u32);
	let t37: [uint32x4_t; 8] = lo(t36);
	x13 = t37;
	let t38 = mul_r(t32, x10);
	let t39 = add_r(x7, t38);
	x14 = t39;
	let t40 = splat(255u32);
	let t41 = and_r(x3, t40);
	x15 = t41;
	x16 = 9259542123273814144u64;
	let t42: u64 = 72340172838076673u64;
	let t43 = splat((t42) as u32);
	let t44 = splat(((t42) >> 32) as u32);
	let t45 = mulhi_r(x15, t43);
	let t46 = mul_r(x15, t43);
	let t47 = mla_r(t45, x15, t44);
	let t48 = cat_w(t46, t47);
	x17 = t48;
	x18 = x12;
	x19 = x12;
	let mut t49 = live;
	loop {
		// Lanes part: each its own rounds.
		let t50 = clt_r(x19, x13);
		t49 = and_r(t49, t50);
		if !(any(&t49)) { break; }
		let t51 = add_r(x14, x19);
		let t52 = b25_ll_p(l, lid0, t49, t51, x8);
		let t53 = b17_lssls_p(l, lid0, t49, x0, x1, x4, t52, 8u32);
		x20 = t53;
		let t54: u64 = x16;
		let t55 = splat((t54) as u32);
		let t56 = splat(((t54) >> 32) as u32);
		let t57 = orr_r(lo(x20), t55);
		let t58 = orr_r(hi(x20), t56);
		let t59 = cat_w(t57, t58);
		let t60: u64 = !(x16);
		let t61 = splat((t60) as u32);
		let t62 = splat(((t60) >> 32) as u32);
		let t63 = and_r(lo(x17), t61);
		let t64 = and_r(hi(x17), t62);
		let t65 = cat_w(t63, t64);
		let t66: [uint32x4_t; 8] = core::array::from_fn(|r| vcltq_u32(t59[r], t65[r]));
		let t67: [uint32x4_t; 8] = core::array::from_fn(|r| vsubq_u32(t59[r], t65[r]));
		let t68 = sbc_r(hi(t59), hi(t65), t66);
		let t69 = cat_w(t67, t68);
		x21 = t69;
		let t70: [uint32x4_t; 16] = core::array::from_fn(|r| vmvnq_u32(x20[r]));
		let t71: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t70[r], x17[r]));
		let t72: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t70[(r + 8)], x17[(r + 8)]));
		let t73 = cat_w(t71, t72);
		let t74: [uint32x4_t; 8] = core::array::from_fn(|r| veorq_u32(x20[r], x17[r]));
		let t75: [uint32x4_t; 8] = core::array::from_fn(|r| veorq_u32(x20[(r + 8)], x17[(r + 8)]));
		let t76 = cat_w(t74, t75);
		let t77 = mvn_r(t76);
		let t78 = mvn_r(x21);
		let t79: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t77[r], t78[r]));
		let t80: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t77[(r + 8)], t78[(r + 8)]));
		let t81 = cat_w(t79, t80);
		let t82: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(t73[r], t81[r]));
		let t83: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(t73[(r + 8)], t81[(r + 8)]));
		let t84 = cat_w(t82, t83);
		let t85: u64 = x16;
		let t86 = splat((t85) as u32);
		let t87 = splat(((t85) >> 32) as u32);
		let t88 = and_r(t86, lo(t84));
		let t89 = and_r(t87, hi(t84));
		let t90 = cat_w(t88, t89);
		x22 = t90;
		let t91 = sub_r(x13, x19);
		x23 = t91;
		let t92 = splat(8u32);
		let t93 = cge_r(x23, t92);
		let mut t94 = [Z; 16];
		let t95 = and_r(t49, t93);
		let t96 = bic_r(t49, t93);
		{
			t94 = bsl_w(t95, x22, t94);
		}
		{
			let t97 = mul_r(t92, x23);
			let t98: u64 = 1u64;
			let t99 = splat((t98) as u32);
			let t100: [uint32x4_t; 8] = lo(t97);
			let t101: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t100[r], vdupq_n_u32(63)));
			let t102: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t99[r], vreinterpretq_s32_u32(t101[r])));
			let t103: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t99[r], vsubq_s32(vreinterpretq_s32_u32(t101[r]), vdupq_n_s32(32))));
			let t104 = cat_w(t102, t103);
			let t105: u64 = 1u64;
			let t106 = splat((t105) as u32);
			let t107 = clt_r(lo(t104), t106);
			let t108 = sub_r(lo(t104), t106);
			let t109: [uint32x4_t; 8] = core::array::from_fn(|r| vsbcq_u32(t104[(r + 8)], Z, t107[r]));
			let t110 = cat_w(t108, t109);
			let t111: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x22[r], t110[r]));
			let t112: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x22[(r + 8)], t110[(r + 8)]));
			let t113 = cat_w(t111, t112);
			t94 = bsl_w(t96, t113, t94);
		}
		let t114 = b26_l_p(l, lid0, t49, t94);
		let t115 = add_r(x18, t114);
		x18 = bsl_r(t49, t115, x18);
		let t116 = and_r(t49, live);
		let t117 = add_r(x19, t92);
		x19 = t117;
	}
	x12 = x18;
	let t118 = b20_lss_p(l, lid0, live, x0, x1, 16u32);
	x24 = (((t118).wrapping_shr((((((4u32).wrapping_mul(x2)).wrapping_add(16u32)) & (31u32))) as u32)) & (15u32));
	let t119 = splat(1u32);
	let t120 = sub_r(x10, t119);
	let t121 = mul_r(t32, t120);
	let t122 = add_r(x7, t121);
	let t123 = b25_ll_p(l, lid0, live, t122, x8);
	let t124 = b17_lssls_p(l, lid0, live, x0, x1, x4, t123, 2u32);
	let t125: [uint32x4_t; 8] = lo(t124);
	x25 = t125;
	let t126 = add_r(x14, x25);
	let t127 = splat(x24);
	let t128 = mul_r(x12, t127);
	let t129 = add_r(t126, t128);
	let t130 = b25_ll_p(l, lid0, live, t129, x8);
	x26 = t130;
	let t131 = b17_lssls_p(l, lid0, live, x0, x1, x4, x26, 8u32);
	let t132 = b16_s_p(l, lid0, live, x24);
	let t133: u64 = t132;
	let t134 = splat((t133) as u32);
	let t135 = splat(((t133) >> 32) as u32);
	let t136 = and_r(lo(t131), t134);
	let t137 = and_r(hi(t131), t135);
	let t138 = cat_w(t136, t137);
	res = t138;
	return res;
}

/// `clif_f16_side`.
#[inline(always)]
unsafe fn b18_lal136sl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: [uint32x4_t; 8], x2: u32, x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x4 = [Z; 8];
	let mut x5 = [Z; 8];
	let mut x6 = [Z; 8];
	let mut x7 = [Z; 8];
	let mut x8 = [Z; 8];
	let mut x9 = [Z; 8];
	let mut x10 = [Z; 8];
	let mut x11 = [Z; 8];
	let mut x12 = [Z; 8];
	let mut x13 = [Z; 8];
	let mut x14 = [Z; 8];
	let mut x15 = [Z; 8];
	let mut x16: u64 = 0;
	let mut x17 = [Z; 16];
	let mut x18 = [Z; 8];
	let mut x19 = [Z; 8];
	let mut x20 = [Z; 16];
	let mut x21 = [Z; 16];
	let mut x22 = [Z; 16];
	let mut x23 = [Z; 8];
	let mut x24 = [Z; 8];
	let mut x25 = [Z; 8];
	let mut x26 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = b20_lal136s_p(l, lid0, live, x0, x1b, x1i, (44u32).wrapping_add((4u32).wrapping_mul(x2)));
	x4 = t0;
	let t1 = b20_lal136s_p(l, lid0, live, x0, x1b, x1i, (60u32).wrapping_add((4u32).wrapping_mul(x2)));
	x5 = t1;
	let t2: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32(((10u32) & 31) as i32))));
	x6 = t2;
	let t3 = splat(4u32);
	let t4 = mul_r(x6, t3);
	let t5 = b17_lal136lls_p(l, lid0, live, x0, x1b, x1i, x5, t4, 4u32);
	let t6: [uint32x4_t; 8] = lo(t5);
	x7 = t6;
	let t7 = mul_r(x6, t3);
	let t8 = add_r(t7, t3);
	let t9 = b17_lal136lls_p(l, lid0, live, x0, x1b, x1i, x5, t8, 4u32);
	let t10: [uint32x4_t; 8] = lo(t9);
	x8 = t10;
	let t11 = b20_lal136s_p(l, lid0, live, x0, x1b, x1i, 4u32);
	let t12 = splat(255u32);
	let t13 = add_r(t11, t12);
	let t14: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t13[r], vnegq_s32(vdupq_n_s32(((8u32) & 31) as i32))));
	x9 = t14;
	let t15 = mul_r(x6, t3);
	let t16 = sub_r(x9, t15);
	let t17 = b24_sl_p(l, lid0, live, 4u32, t16);
	x10 = t17;
	let t18: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32(((8u32) & 31) as i32))));
	let t19 = splat(3u32);
	let t20 = and_r(t18, t19);
	x11 = t20;
	let t21 = [Z; 8];
	let t22 = ceq_r(x11, t21);
	let mut t23 = [Z; 8];
	let t24 = and_r(live, t22);
	let t25 = bic_r(live, t22);
	{
		t23 = bsl_r(t24, t21, t23);
	}
	if any(&t25) {
		let t26 = splat(1u32);
		let t27 = sub_r(x11, t26);
		let t28 = splat(2u32);
		let t29 = mul_r(t28, t27);
		let t30 = add_r(x7, t29);
		let t31 = b25_ll_p(l, lid0, t25, t30, x8);
		let t32 = b17_lal136lls_p(l, lid0, t25, x0, x1b, x1i, x4, t31, 2u32);
		let t33: [uint32x4_t; 8] = lo(t32);
		t23 = bsl_r(t25, t33, t23);
	}
	x12 = t23;
	let t34 = splat(2u32);
	let t35 = mul_r(t34, x11);
	let t36 = add_r(x7, t35);
	let t37 = b25_ll_p(l, lid0, live, t36, x8);
	let t38 = b17_lal136lls_p(l, lid0, live, x0, x1b, x1i, x4, t37, 2u32);
	let t39: [uint32x4_t; 8] = lo(t38);
	x13 = t39;
	let t40 = mul_r(t34, x10);
	let t41 = add_r(x7, t40);
	x14 = t41;
	let t42 = and_r(x3, t12);
	x15 = t42;
	x16 = 9259542123273814144u64;
	let t43: u64 = 72340172838076673u64;
	let t44 = splat((t43) as u32);
	let t45 = splat(((t43) >> 32) as u32);
	let t46 = mulhi_r(x15, t44);
	let t47 = mul_r(x15, t44);
	let t48 = mla_r(t46, x15, t45);
	let t49 = cat_w(t47, t48);
	x17 = t49;
	x18 = x12;
	x19 = x12;
	let mut t50 = live;
	loop {
		// Lanes part: each its own rounds.
		let t51 = clt_r(x19, x13);
		t50 = and_r(t50, t51);
		if !(any(&t50)) { break; }
		let t52 = add_r(x14, x19);
		let t53 = b25_ll_p(l, lid0, t50, t52, x8);
		let t54 = b17_lal136lls_p(l, lid0, t50, x0, x1b, x1i, x4, t53, 8u32);
		x20 = t54;
		let t55: u64 = x16;
		let t56 = splat((t55) as u32);
		let t57 = splat(((t55) >> 32) as u32);
		let t58 = orr_r(lo(x20), t56);
		let t59 = orr_r(hi(x20), t57);
		let t60 = cat_w(t58, t59);
		let t61: u64 = !(x16);
		let t62 = splat((t61) as u32);
		let t63 = splat(((t61) >> 32) as u32);
		let t64 = and_r(lo(x17), t62);
		let t65 = and_r(hi(x17), t63);
		let t66 = cat_w(t64, t65);
		let t67: [uint32x4_t; 8] = core::array::from_fn(|r| vcltq_u32(t60[r], t66[r]));
		let t68: [uint32x4_t; 8] = core::array::from_fn(|r| vsubq_u32(t60[r], t66[r]));
		let t69 = sbc_r(hi(t60), hi(t66), t67);
		let t70 = cat_w(t68, t69);
		x21 = t70;
		let t71: [uint32x4_t; 16] = core::array::from_fn(|r| vmvnq_u32(x20[r]));
		let t72: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t71[r], x17[r]));
		let t73: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t71[(r + 8)], x17[(r + 8)]));
		let t74 = cat_w(t72, t73);
		let t75: [uint32x4_t; 8] = core::array::from_fn(|r| veorq_u32(x20[r], x17[r]));
		let t76: [uint32x4_t; 8] = core::array::from_fn(|r| veorq_u32(x20[(r + 8)], x17[(r + 8)]));
		let t77 = cat_w(t75, t76);
		let t78 = mvn_r(t77);
		let t79 = mvn_r(x21);
		let t80: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t78[r], t79[r]));
		let t81: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t78[(r + 8)], t79[(r + 8)]));
		let t82 = cat_w(t80, t81);
		let t83: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(t74[r], t82[r]));
		let t84: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(t74[(r + 8)], t82[(r + 8)]));
		let t85 = cat_w(t83, t84);
		let t86: u64 = x16;
		let t87 = splat((t86) as u32);
		let t88 = splat(((t86) >> 32) as u32);
		let t89 = and_r(t87, lo(t85));
		let t90 = and_r(t88, hi(t85));
		let t91 = cat_w(t89, t90);
		x22 = t91;
		let t92 = sub_r(x13, x19);
		x23 = t92;
		let t93 = splat(8u32);
		let t94 = cge_r(x23, t93);
		let mut t95 = [Z; 16];
		let t96 = and_r(t50, t94);
		let t97 = bic_r(t50, t94);
		{
			t95 = bsl_w(t96, x22, t95);
		}
		{
			let t98 = mul_r(t93, x23);
			let t99: u64 = 1u64;
			let t100 = splat((t99) as u32);
			let t101: [uint32x4_t; 8] = lo(t98);
			let t102: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t101[r], vdupq_n_u32(63)));
			let t103: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t100[r], vreinterpretq_s32_u32(t102[r])));
			let t104: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t100[r], vsubq_s32(vreinterpretq_s32_u32(t102[r]), vdupq_n_s32(32))));
			let t105 = cat_w(t103, t104);
			let t106: u64 = 1u64;
			let t107 = splat((t106) as u32);
			let t108 = clt_r(lo(t105), t107);
			let t109 = sub_r(lo(t105), t107);
			let t110: [uint32x4_t; 8] = core::array::from_fn(|r| vsbcq_u32(t105[(r + 8)], Z, t108[r]));
			let t111 = cat_w(t109, t110);
			let t112: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x22[r], t111[r]));
			let t113: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x22[(r + 8)], t111[(r + 8)]));
			let t114 = cat_w(t112, t113);
			t95 = bsl_w(t97, t114, t95);
		}
		let t115 = b26_l_p(l, lid0, t50, t95);
		let t116 = add_r(x18, t115);
		x18 = bsl_r(t50, t116, x18);
		let t117 = and_r(t50, live);
		let t118 = add_r(x19, t93);
		x19 = t118;
	}
	x12 = x18;
	let t119 = b20_lal136s_p(l, lid0, live, x0, x1b, x1i, 16u32);
	let t120: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t119[r], vnegq_s32(vdupq_n_s32(((((((4u32).wrapping_mul(x2)).wrapping_add(16u32)) & (31u32))) & 31) as i32))));
	let t121 = splat(15u32);
	let t122 = and_r(t120, t121);
	x24 = t122;
	let t123 = splat(1u32);
	let t124 = sub_r(x10, t123);
	let t125 = mul_r(t34, t124);
	let t126 = add_r(x7, t125);
	let t127 = b25_ll_p(l, lid0, live, t126, x8);
	let t128 = b17_lal136lls_p(l, lid0, live, x0, x1b, x1i, x4, t127, 2u32);
	let t129: [uint32x4_t; 8] = lo(t128);
	x25 = t129;
	let t130 = add_r(x14, x25);
	let t131 = mul_r(x12, x24);
	let t132 = add_r(t130, t131);
	let t133 = b25_ll_p(l, lid0, live, t132, x8);
	x26 = t133;
	let t134 = b17_lal136lls_p(l, lid0, live, x0, x1b, x1i, x4, x26, 8u32);
	let t135 = b16_l_p(l, lid0, live, x24);
	let t136: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t134[r], t135[r]));
	let t137: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t134[(r + 8)], t135[(r + 8)]));
	let t138 = cat_w(t136, t137);
	res = t138;
	return res;
}

/// `clif_f16_side`.
#[inline(always)]
unsafe fn b18_lal136r0sl_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], arg0: *const u8, x1i: [uint32x4_t; 8], x2: u32, x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x4 = [Z; 8];
	let mut x5 = [Z; 8];
	let mut x6 = [Z; 8];
	let mut x7 = [Z; 8];
	let mut x8 = [Z; 8];
	let mut x9 = [Z; 8];
	let mut x10 = [Z; 8];
	let mut x11 = [Z; 8];
	let mut x12 = [Z; 8];
	let mut x13 = [Z; 8];
	let mut x14 = [Z; 8];
	let mut x15 = [Z; 8];
	let mut x16: u64 = 0;
	let mut x17 = [Z; 16];
	let mut x18 = [Z; 8];
	let mut x19 = [Z; 8];
	let mut x20 = [Z; 16];
	let mut x21 = [Z; 16];
	let mut x22 = [Z; 16];
	let mut x23 = [Z; 8];
	let mut x24 = [Z; 8];
	let mut x25 = [Z; 8];
	let mut x26 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = b20_lal136r0s_p(l, lid0, live, x0, arg0, x1i, (44u32).wrapping_add((4u32).wrapping_mul(x2)));
	x4 = t0;
	let t1 = b20_lal136r0s_p(l, lid0, live, x0, arg0, x1i, (60u32).wrapping_add((4u32).wrapping_mul(x2)));
	x5 = t1;
	let t2: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32(((10u32) & 31) as i32))));
	x6 = t2;
	let t3 = splat(4u32);
	let t4 = mul_r(x6, t3);
	let t5 = b17_lal136r0lls_p(l, lid0, live, x0, arg0, x1i, x5, t4, 4u32);
	let t6: [uint32x4_t; 8] = lo(t5);
	x7 = t6;
	let t7 = mul_r(x6, t3);
	let t8 = add_r(t7, t3);
	let t9 = b17_lal136r0lls_p(l, lid0, live, x0, arg0, x1i, x5, t8, 4u32);
	let t10: [uint32x4_t; 8] = lo(t9);
	x8 = t10;
	let t11 = b20_lal136r0s_p(l, lid0, live, x0, arg0, x1i, 4u32);
	let t12 = splat(255u32);
	let t13 = add_r(t11, t12);
	let t14: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t13[r], vnegq_s32(vdupq_n_s32(((8u32) & 31) as i32))));
	x9 = t14;
	let t15 = mul_r(x6, t3);
	let t16 = sub_r(x9, t15);
	let t17 = b24_sl_p(l, lid0, live, 4u32, t16);
	x10 = t17;
	let t18: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32(((8u32) & 31) as i32))));
	let t19 = splat(3u32);
	let t20 = and_r(t18, t19);
	x11 = t20;
	let t21 = [Z; 8];
	let t22 = ceq_r(x11, t21);
	let mut t23 = [Z; 8];
	let t24 = and_r(live, t22);
	let t25 = bic_r(live, t22);
	{
		t23 = bsl_r(t24, t21, t23);
	}
	if any(&t25) {
		let t26 = splat(1u32);
		let t27 = sub_r(x11, t26);
		let t28 = splat(2u32);
		let t29 = mul_r(t28, t27);
		let t30 = add_r(x7, t29);
		let t31 = b25_ll_p(l, lid0, t25, t30, x8);
		let t32 = b17_lal136r0lls_p(l, lid0, t25, x0, arg0, x1i, x4, t31, 2u32);
		let t33: [uint32x4_t; 8] = lo(t32);
		t23 = bsl_r(t25, t33, t23);
	}
	x12 = t23;
	let t34 = splat(2u32);
	let t35 = mul_r(t34, x11);
	let t36 = add_r(x7, t35);
	let t37 = b25_ll_p(l, lid0, live, t36, x8);
	let t38 = b17_lal136r0lls_p(l, lid0, live, x0, arg0, x1i, x4, t37, 2u32);
	let t39: [uint32x4_t; 8] = lo(t38);
	x13 = t39;
	let t40 = mul_r(t34, x10);
	let t41 = add_r(x7, t40);
	x14 = t41;
	let t42 = and_r(x3, t12);
	x15 = t42;
	x16 = 9259542123273814144u64;
	let t43: u64 = 72340172838076673u64;
	let t44 = splat((t43) as u32);
	let t45 = splat(((t43) >> 32) as u32);
	let t46 = mulhi_r(x15, t44);
	let t47 = mul_r(x15, t44);
	let t48 = mla_r(t46, x15, t45);
	let t49 = cat_w(t47, t48);
	x17 = t49;
	x18 = x12;
	x19 = x12;
	let mut t50 = live;
	loop {
		// Lanes part: each its own rounds.
		let t51 = clt_r(x19, x13);
		t50 = and_r(t50, t51);
		if !(any(&t50)) { break; }
		let t52 = add_r(x14, x19);
		let t53 = b25_ll_p(l, lid0, t50, t52, x8);
		let t54 = b17_lal136r0lls_p(l, lid0, t50, x0, arg0, x1i, x4, t53, 8u32);
		x20 = t54;
		let t55: u64 = x16;
		let t56 = splat((t55) as u32);
		let t57 = splat(((t55) >> 32) as u32);
		let t58 = orr_r(lo(x20), t56);
		let t59 = orr_r(hi(x20), t57);
		let t60 = cat_w(t58, t59);
		let t61: u64 = !(x16);
		let t62 = splat((t61) as u32);
		let t63 = splat(((t61) >> 32) as u32);
		let t64 = and_r(lo(x17), t62);
		let t65 = and_r(hi(x17), t63);
		let t66 = cat_w(t64, t65);
		let t67: [uint32x4_t; 8] = core::array::from_fn(|r| vcltq_u32(t60[r], t66[r]));
		let t68: [uint32x4_t; 8] = core::array::from_fn(|r| vsubq_u32(t60[r], t66[r]));
		let t69 = sbc_r(hi(t60), hi(t66), t67);
		let t70 = cat_w(t68, t69);
		x21 = t70;
		let t71: [uint32x4_t; 16] = core::array::from_fn(|r| vmvnq_u32(x20[r]));
		let t72: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t71[r], x17[r]));
		let t73: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t71[(r + 8)], x17[(r + 8)]));
		let t74 = cat_w(t72, t73);
		let t75: [uint32x4_t; 8] = core::array::from_fn(|r| veorq_u32(x20[r], x17[r]));
		let t76: [uint32x4_t; 8] = core::array::from_fn(|r| veorq_u32(x20[(r + 8)], x17[(r + 8)]));
		let t77 = cat_w(t75, t76);
		let t78 = mvn_r(t77);
		let t79 = mvn_r(x21);
		let t80: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t78[r], t79[r]));
		let t81: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t78[(r + 8)], t79[(r + 8)]));
		let t82 = cat_w(t80, t81);
		let t83: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(t74[r], t82[r]));
		let t84: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(t74[(r + 8)], t82[(r + 8)]));
		let t85 = cat_w(t83, t84);
		let t86: u64 = x16;
		let t87 = splat((t86) as u32);
		let t88 = splat(((t86) >> 32) as u32);
		let t89 = and_r(t87, lo(t85));
		let t90 = and_r(t88, hi(t85));
		let t91 = cat_w(t89, t90);
		x22 = t91;
		let t92 = sub_r(x13, x19);
		x23 = t92;
		let t93 = splat(8u32);
		let t94 = cge_r(x23, t93);
		let mut t95 = [Z; 16];
		let t96 = and_r(t50, t94);
		let t97 = bic_r(t50, t94);
		{
			t95 = bsl_w(t96, x22, t95);
		}
		{
			let t98 = mul_r(t93, x23);
			let t99: u64 = 1u64;
			let t100 = splat((t99) as u32);
			let t101: [uint32x4_t; 8] = lo(t98);
			let t102: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t101[r], vdupq_n_u32(63)));
			let t103: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t100[r], vreinterpretq_s32_u32(t102[r])));
			let t104: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t100[r], vsubq_s32(vreinterpretq_s32_u32(t102[r]), vdupq_n_s32(32))));
			let t105 = cat_w(t103, t104);
			let t106: u64 = 1u64;
			let t107 = splat((t106) as u32);
			let t108 = clt_r(lo(t105), t107);
			let t109 = sub_r(lo(t105), t107);
			let t110: [uint32x4_t; 8] = core::array::from_fn(|r| vsbcq_u32(t105[(r + 8)], Z, t108[r]));
			let t111 = cat_w(t109, t110);
			let t112: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x22[r], t111[r]));
			let t113: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x22[(r + 8)], t111[(r + 8)]));
			let t114 = cat_w(t112, t113);
			t95 = bsl_w(t97, t114, t95);
		}
		let t115 = b26_l_p(l, lid0, t50, t95);
		let t116 = add_r(x18, t115);
		x18 = bsl_r(t50, t116, x18);
		let t117 = and_r(t50, live);
		let t118 = add_r(x19, t93);
		x19 = t118;
	}
	x12 = x18;
	let t119 = b20_lal136r0s_p(l, lid0, live, x0, arg0, x1i, 16u32);
	let t120: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t119[r], vnegq_s32(vdupq_n_s32(((((((4u32).wrapping_mul(x2)).wrapping_add(16u32)) & (31u32))) & 31) as i32))));
	let t121 = splat(15u32);
	let t122 = and_r(t120, t121);
	x24 = t122;
	let t123 = splat(1u32);
	let t124 = sub_r(x10, t123);
	let t125 = mul_r(t34, t124);
	let t126 = add_r(x7, t125);
	let t127 = b25_ll_p(l, lid0, live, t126, x8);
	let t128 = b17_lal136r0lls_p(l, lid0, live, x0, arg0, x1i, x4, t127, 2u32);
	let t129: [uint32x4_t; 8] = lo(t128);
	x25 = t129;
	let t130 = add_r(x14, x25);
	let t131 = mul_r(x12, x24);
	let t132 = add_r(t130, t131);
	let t133 = b25_ll_p(l, lid0, live, t132, x8);
	x26 = t133;
	let t134 = b17_lal136r0lls_p(l, lid0, live, x0, arg0, x1i, x4, x26, 8u32);
	let t135 = b16_l_p(l, lid0, live, x24);
	let t136: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t134[r], t135[r]));
	let t137: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t134[(r + 8)], t135[(r + 8)]));
	let t138 = cat_w(t136, t137);
	res = t138;
	return res;
}

/// `clif_f16_parent_step`.
#[inline(always)]
unsafe fn b19_lal136l_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x3 = [Z; 8];
	let mut x4 = [Z; 16];
	let mut x5 = [Z; 8];
	let mut x6 = [Z; 8];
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
		let t5 = sub_r(x2, t4);
		x3 = t5;
		let t6 = b10_lal136l_p(l, lid0, live, x0, x1b, x1i, x3);
		x4 = t6;
		let t7: u64 = 1u64;
		let t8 = splat((t7) as u32);
		let t9 = and_r(lo(x4), t8);
		let t10: u64 = 0u64;
		let t11 = splat((t10) as u32);
		let t12 = ceq_r(t9, t11);
		let t13 = and_r(live, t12);
		{
			let t14 = cat_w(lo(x3), [Z; 8]);
			res = bsl_w(t13, t14, res);
			live = bic_r(live, t13);
		}
		if any(&live) {
			let t15: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<2>(x4[r]), vshlq_n_u32::<30>(x4[(r + 8)])));
			let t16: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<2>(x4[(r + 8)]));
			let t17 = cat_w(t15, t16);
			let t18: [uint32x4_t; 8] = lo(t17);
			x5 = t18;
			let t19 = sub_r(x5, t4);
			let t20 = cge_r(t19, x2);
			let t21 = and_r(live, t20);
			{
				let t22 = splat64(4294967295u64);
				res = bsl_w(t21, t22, res);
				live = bic_r(live, t21);
			}
			if any(&live) {
				let t23 = sub_r(x2, x5);
				x6 = t23;
				let t24: u64 = 2u64;
				let t25 = splat((t24) as u32);
				let t26 = and_r(lo(x4), t25);
				let t27: u64 = 0u64;
				let t28 = splat((t27) as u32);
				let t29 = ceq_r(t26, t28);
				let t30 = mvn_r(t29);
				let t31 = and_r(live, t30);
				{
					let t32 = cat_w(lo(x6), [Z; 8]);
					res = bsl_w(t31, t32, res);
					live = bic_r(live, t31);
				}
				if any(&live) {
					let t33 = ceq_r(x6, t0);
					let t34 = and_r(live, t33);
					{
						let t35 = splat64(4294967295u64);
						res = bsl_w(t34, t35, res);
						live = bic_r(live, t34);
					}
					if any(&live) {
						let t36: u64 = (1u64).wrapping_shl((32u64) as u32);
						let t37 = splat((t36) as u32);
						let t38 = splat(((t36) >> 32) as u32);
						let t39 = orr_r(t37, x6);
						let t40 = cat_w(t39, lo(t38));
						res = bsl_w(live, t40, res);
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
	let mut x3 = [Z; 8];
	let mut x4 = [Z; 16];
	let mut x5 = [Z; 8];
	let mut x6 = [Z; 8];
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
		let t5 = sub_r(x2, t4);
		x3 = t5;
		let t6 = b10_lal136r0l_p(l, lid0, live, x0, arg0, x1i, x3);
		x4 = t6;
		let t7: u64 = 1u64;
		let t8 = splat((t7) as u32);
		let t9 = and_r(lo(x4), t8);
		let t10: u64 = 0u64;
		let t11 = splat((t10) as u32);
		let t12 = ceq_r(t9, t11);
		let t13 = and_r(live, t12);
		{
			let t14 = cat_w(lo(x3), [Z; 8]);
			res = bsl_w(t13, t14, res);
			live = bic_r(live, t13);
		}
		if any(&live) {
			let t15: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshrq_n_u32::<2>(x4[r]), vshlq_n_u32::<30>(x4[(r + 8)])));
			let t16: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<2>(x4[(r + 8)]));
			let t17 = cat_w(t15, t16);
			let t18: [uint32x4_t; 8] = lo(t17);
			x5 = t18;
			let t19 = sub_r(x5, t4);
			let t20 = cge_r(t19, x2);
			let t21 = and_r(live, t20);
			{
				let t22 = splat64(4294967295u64);
				res = bsl_w(t21, t22, res);
				live = bic_r(live, t21);
			}
			if any(&live) {
				let t23 = sub_r(x2, x5);
				x6 = t23;
				let t24: u64 = 2u64;
				let t25 = splat((t24) as u32);
				let t26 = and_r(lo(x4), t25);
				let t27: u64 = 0u64;
				let t28 = splat((t27) as u32);
				let t29 = ceq_r(t26, t28);
				let t30 = mvn_r(t29);
				let t31 = and_r(live, t30);
				{
					let t32 = cat_w(lo(x6), [Z; 8]);
					res = bsl_w(t31, t32, res);
					live = bic_r(live, t31);
				}
				if any(&live) {
					let t33 = ceq_r(x6, t0);
					let t34 = and_r(live, t33);
					{
						let t35 = splat64(4294967295u64);
						res = bsl_w(t34, t35, res);
						live = bic_r(live, t34);
					}
					if any(&live) {
						let t36: u64 = (1u64).wrapping_shl((32u64) as u32);
						let t37 = splat((t36) as u32);
						let t38 = splat(((t36) >> 32) as u32);
						let t39 = orr_r(t37, x6);
						let t40 = cat_w(t39, lo(t38));
						res = bsl_w(live, t40, res);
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
		let t2 = splat(16u32);
		t1 = t2;
	} else {
		let t3 = ix_on(live, x1i);
		let t4 = ld_u32((x1b).wrapping_add((((((x2).checked_div(4u32).unwrap_or(0)) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t3, 136);
		t1 = t4;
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
		let t2 = splat(16u32);
		t1 = t2;
	} else {
		let t3 = ix_on(live, x1i);
		let t4 = ld_u32((arg0).wrapping_add((((((x2).checked_div(4u32).unwrap_or(0)) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t3, 136);
		t1 = t4;
	}
	res = t1;
	return res;
}

/// `clif_f16_columns`.
#[inline(always)]
unsafe fn b21_lal136s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: [uint32x4_t; 8], x2: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = b20_lal136s_p(l, lid0, live, x0, x1b, x1i, (20u32).wrapping_add((4u32).wrapping_mul(x2)));
	res = t0;
	return res;
}

/// `clif_f16_columns`.
#[inline(always)]
unsafe fn b21_lal136r0s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], arg0: *const u8, x1i: [uint32x4_t; 8], x2: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = b20_lal136r0s_p(l, lid0, live, x0, arg0, x1i, (20u32).wrapping_add((4u32).wrapping_mul(x2)));
	res = t0;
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
	let t0 = b27_lal1s_p(l, lid0, live, x0, ((((x1) as u64)) as usize as *const u8), x2, x3);
	x4 = t0;
	let t1: [uint32x4_t; 16];
	if ((x3) >= (8u32)) {
		t1 = x4;
	} else {
		let t2 = b28_s_p(l, lid0, live, (8u32).wrapping_mul(x3));
		let t3: u64 = t2;
		let t4 = splat((t3) as u32);
		let t5 = splat(((t3) >> 32) as u32);
		let t6 = and_r(lo(x4), t4);
		let t7 = and_r(hi(x4), t5);
		let t8 = cat_w(t6, t7);
		t1 = t8;
	}
	res = t1;
	return res;
}

/// `clif_t_ld`.
#[inline(always)]
unsafe fn b23_llls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: u32) -> [uint32x4_t; 16] {
	let mut x4 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = add_r(x1, x2);
	let t1 = clt_r(t0, x1);
	let t2: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t1[r]));
	let t3 = cat_w(lo(t0), t2);
	let t4 = b27_lls_p(l, lid0, live, x0, t3, x3);
	x4 = t4;
	let t5: [uint32x4_t; 16];
	if ((x3) >= (8u32)) {
		t5 = x4;
	} else {
		let t6 = b28_s_p(l, lid0, live, (8u32).wrapping_mul(x3));
		let t7: u64 = t6;
		let t8 = splat((t7) as u32);
		let t9 = splat(((t7) >> 32) as u32);
		let t10 = and_r(lo(x4), t8);
		let t11 = and_r(hi(x4), t9);
		let t12 = cat_w(t10, t11);
		t5 = t12;
	}
	res = t5;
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
	let t0: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(x0[r])))), vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(x0[(r + 8)]))))));
	res = t0;
	return res;
}

/// `ukl_ld_window`.
#[inline(always)]
unsafe fn b27_lls_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: u32) -> [uint32x4_t; 16] {
	let mut x3 = [Z; 16];
	let mut x4 = [Z; 8];
	let mut x5 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	if ((x2) == (8u32)) {
		let t0: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], x1[r]));
		let t1 = clt_r(t0, lo(x0));
		let t2 = adc_r(hi(x0), hi(x1), t1);
		let t3 = cat_w(lo(t0), t2);
		let t4: [uint32x4_t; 8] = lo(t3);
		let t5: [uint32x4_t; 8] = hi(t3);
		let t6 = addrs(t4, t5, live);
		let mut t7 = [Z; 16];
		t7 = ldj_u64(|j| (t6[j] as *const u8) as *const u8);
		res = t7;
		return res;
	}
	if ((x2) == (4u32)) {
		let t8: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], x1[r]));
		let t9 = clt_r(t8, lo(x0));
		let t10 = adc_r(hi(x0), hi(x1), t9);
		let t11 = cat_w(lo(t8), t10);
		let t12: [uint32x4_t; 8] = lo(t11);
		let t13: [uint32x4_t; 8] = hi(t11);
		let t14 = addrs(t12, t13, live);
		let mut t15 = [Z; 8];
		t15 = ldj_u32(|j| (t14[j] as *const u8) as *const u8);
		let t16 = cat_w(lo(t15), [Z; 8]);
		res = t16;
		return res;
	}
	if ((x2) == (2u32)) {
		let t17: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], x1[r]));
		let t18 = clt_r(t17, lo(x0));
		let t19 = adc_r(hi(x0), hi(x1), t18);
		let t20 = cat_w(lo(t17), t19);
		let t21: [uint32x4_t; 8] = lo(t20);
		let t22: [uint32x4_t; 8] = hi(t20);
		let t23 = addrs(t21, t22, live);
		let mut t24 = [Z; 8];
		t24 = ldj_u16(|j| (t23[j] as *const u8) as *const u8);
		let t25 = cat_w(lo(t24), [Z; 8]);
		res = t25;
		return res;
	}
	if ((x2) == (1u32)) {
		let t26: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], x1[r]));
		let t27 = clt_r(t26, lo(x0));
		let t28 = adc_r(hi(x0), hi(x1), t27);
		let t29 = cat_w(lo(t26), t28);
		let t30: [uint32x4_t; 8] = lo(t29);
		let t31: [uint32x4_t; 8] = hi(t29);
		let t32 = addrs(t30, t31, live);
		let mut t33 = [Z; 8];
		t33 = ldj_u8(|j| (t32[j] as *const u8) as *const u8);
		let t34 = cat_w(lo(t33), [Z; 8]);
		res = t34;
		return res;
	}
	let t35: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], x1[r]));
	let t36 = clt_r(t35, lo(x0));
	let t37 = adc_r(hi(x0), hi(x1), t36);
	let t38 = cat_w(lo(t35), t37);
	let t39: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], x1[r]));
	let t40 = clt_r(t39, lo(x0));
	let t41 = adc_r(hi(x0), hi(x1), t40);
	let t42 = cat_w(lo(t39), t41);
	let t43: u64 = 7u64;
	let t44 = splat((t43) as u32);
	let t45 = and_r(lo(t42), t44);
	let t46 = clt_r(lo(t38), t45);
	let t47 = sub_r(lo(t38), t45);
	let t48: [uint32x4_t; 8] = core::array::from_fn(|r| vsbcq_u32(t38[(r + 8)], Z, t46[r]));
	let t49 = cat_w(t47, t48);
	x3 = t49;
	let t50: [uint32x4_t; 8] = lo(x3);
	let t51: [uint32x4_t; 8] = hi(x3);
	let t52 = addrs(t50, t51, live);
	let t53: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], x1[r]));
	let t54 = clt_r(t53, lo(x0));
	let t55 = adc_r(hi(x0), hi(x1), t54);
	let t56 = cat_w(lo(t53), t55);
	let t57: u64 = 7u64;
	let t58 = splat((t57) as u32);
	let t59 = and_r(lo(t56), t58);
	let t60 = splat(8u32);
	let t61 = mul_r(t59, t60);
	x4 = t61;
	let mut t62 = [Z; 16];
	t62 = ldj_u64(|j| (t52[j] as *const u8) as *const u8);
	let t63: [uint32x4_t; 8] = lo(x4);
	let t64: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t63[r], vdupq_n_u32(63)));
	let t65: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(t62[r], vnegq_s32(vreinterpretq_s32_u32(t64[r]))), vshlq_u32(t62[(r + 8)], vsubq_s32(vdupq_n_s32(32), vreinterpretq_s32_u32(t64[r])))));
	let t66: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t62[(r + 8)], vnegq_s32(vreinterpretq_s32_u32(t64[r]))));
	let t67 = cat_w(t65, t66);
	x5 = t67;
	let t68 = [Z; 8];
	let t69 = cne_r(x4, t68);
	let t70 = splat((x2).wrapping_mul(8u32));
	let t71 = add_r(x4, t70);
	let t72 = splat(64u32);
	let t73 = cgt_r(t71, t72);
	let t74 = and_r(t69, t73);
	let mut t75 = [Z; 16];
	let t76 = and_r(live, t74);
	let t77 = bic_r(live, t74);
	{
		let t78: u64 = (1u64).wrapping_mul(8u64);
		let t79 = splat((t78) as u32);
		let t80 = splat(((t78) >> 32) as u32);
		let t81 = add_r(lo(x3), t79);
		let t82 = clt_r(t81, lo(x3));
		let t83 = adc_r(hi(x3), t80, t82);
		let t84 = cat_w(lo(t81), t83);
		let t85: [usize; 32] = core::array::from_fn(|j| t52[j].wrapping_add(((1u64).wrapping_mul(8u64)) as u64 as usize));
		let mut t86 = [Z; 16];
		t86 = ldj_u64(|j| (t85[j] as *const u8) as *const u8);
		let t87 = sub_r(t72, x4);
		let t88: [uint32x4_t; 8] = lo(t87);
		let t89: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t88[r], vdupq_n_u32(63)));
		let t90: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t86[r], vreinterpretq_s32_u32(t89[r])));
		let t91: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(t86[(r + 8)], vreinterpretq_s32_u32(t89[r])), vshlq_u32(t86[r], vsubq_s32(vreinterpretq_s32_u32(t89[r]), vdupq_n_s32(32)))));
		let t92 = cat_w(t90, t91);
		let t93: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x5[r], t92[r]));
		let t94: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x5[(r + 8)], t92[(r + 8)]));
		let t95 = cat_w(t93, t94);
		t75 = bsl_w(t76, t95, t75);
	}
	{
		t75 = bsl_w(t77, x5, t75);
	}
	res = t75;
	return res;
}

/// `ukl_ld_window`.
#[inline(always)]
unsafe fn b27_lal1s_p(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: [uint32x4_t; 8], x2: u32) -> [uint32x4_t; 16] {
	let mut x3 = [Z; 16];
	let mut x4 = [Z; 8];
	let mut x5 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	if ((x2) == (8u32)) {
		let t0: [uint32x4_t; 8] = lo(x1i);
		let t1: u64 = ((x1b) as usize as u64);
		let t2 = splat((t1) as u32);
		let t3 = splat(((t1) >> 32) as u32);
		let t4 = add_r(t2, t0);
		let t5 = clt_r(t4, t2);
		let t6: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t3[r], Z, t5[r]));
		let t7 = cat_w(lo(t4), t6);
		let t8: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t7[r]));
		let t9 = clt_r(t8, lo(x0));
		let t10 = adc_r(hi(x0), hi(t7), t9);
		let t11 = cat_w(lo(t8), t10);
		let t12: [uint32x4_t; 8] = lo(t11);
		let t13: [uint32x4_t; 8] = hi(t11);
		let t14 = addrs(t12, t13, live);
		let mut t15 = [Z; 16];
		t15 = ldj_u64(|j| (t14[j] as *const u8) as *const u8);
		res = t15;
		return res;
	}
	if ((x2) == (4u32)) {
		let t16: [uint32x4_t; 8] = lo(x1i);
		let t17: u64 = ((x1b) as usize as u64);
		let t18 = splat((t17) as u32);
		let t19 = splat(((t17) >> 32) as u32);
		let t20 = add_r(t18, t16);
		let t21 = clt_r(t20, t18);
		let t22: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t19[r], Z, t21[r]));
		let t23 = cat_w(lo(t20), t22);
		let t24: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t23[r]));
		let t25 = clt_r(t24, lo(x0));
		let t26 = adc_r(hi(x0), hi(t23), t25);
		let t27 = cat_w(lo(t24), t26);
		let t28: [uint32x4_t; 8] = lo(t27);
		let t29: [uint32x4_t; 8] = hi(t27);
		let t30 = addrs(t28, t29, live);
		let mut t31 = [Z; 8];
		t31 = ldj_u32(|j| (t30[j] as *const u8) as *const u8);
		let t32 = cat_w(lo(t31), [Z; 8]);
		res = t32;
		return res;
	}
	if ((x2) == (2u32)) {
		let t33: [uint32x4_t; 8] = lo(x1i);
		let t34: u64 = ((x1b) as usize as u64);
		let t35 = splat((t34) as u32);
		let t36 = splat(((t34) >> 32) as u32);
		let t37 = add_r(t35, t33);
		let t38 = clt_r(t37, t35);
		let t39: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t36[r], Z, t38[r]));
		let t40 = cat_w(lo(t37), t39);
		let t41: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t40[r]));
		let t42 = clt_r(t41, lo(x0));
		let t43 = adc_r(hi(x0), hi(t40), t42);
		let t44 = cat_w(lo(t41), t43);
		let t45: [uint32x4_t; 8] = lo(t44);
		let t46: [uint32x4_t; 8] = hi(t44);
		let t47 = addrs(t45, t46, live);
		let mut t48 = [Z; 8];
		t48 = ldj_u16(|j| (t47[j] as *const u8) as *const u8);
		let t49 = cat_w(lo(t48), [Z; 8]);
		res = t49;
		return res;
	}
	if ((x2) == (1u32)) {
		let t50: [uint32x4_t; 8] = lo(x1i);
		let t51: u64 = ((x1b) as usize as u64);
		let t52 = splat((t51) as u32);
		let t53 = splat(((t51) >> 32) as u32);
		let t54 = add_r(t52, t50);
		let t55 = clt_r(t54, t52);
		let t56: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t53[r], Z, t55[r]));
		let t57 = cat_w(lo(t54), t56);
		let t58: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t57[r]));
		let t59 = clt_r(t58, lo(x0));
		let t60 = adc_r(hi(x0), hi(t57), t59);
		let t61 = cat_w(lo(t58), t60);
		let t62: [uint32x4_t; 8] = lo(t61);
		let t63: [uint32x4_t; 8] = hi(t61);
		let t64 = addrs(t62, t63, live);
		let mut t65 = [Z; 8];
		t65 = ldj_u8(|j| (t64[j] as *const u8) as *const u8);
		let t66 = cat_w(lo(t65), [Z; 8]);
		res = t66;
		return res;
	}
	let t67: [uint32x4_t; 8] = lo(x1i);
	let t68: u64 = ((x1b) as usize as u64);
	let t69 = splat((t68) as u32);
	let t70 = splat(((t68) >> 32) as u32);
	let t71 = add_r(t69, t67);
	let t72 = clt_r(t71, t69);
	let t73: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t70[r], Z, t72[r]));
	let t74 = cat_w(lo(t71), t73);
	let t75: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t74[r]));
	let t76 = clt_r(t75, lo(x0));
	let t77 = adc_r(hi(x0), hi(t74), t76);
	let t78 = cat_w(lo(t75), t77);
	let t79: [uint32x4_t; 8] = lo(x1i);
	let t80: u64 = ((x1b) as usize as u64);
	let t81 = splat((t80) as u32);
	let t82 = splat(((t80) >> 32) as u32);
	let t83 = add_r(t81, t79);
	let t84 = clt_r(t83, t81);
	let t85: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t82[r], Z, t84[r]));
	let t86 = cat_w(lo(t83), t85);
	let t87: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t86[r]));
	let t88 = clt_r(t87, lo(x0));
	let t89 = adc_r(hi(x0), hi(t86), t88);
	let t90 = cat_w(lo(t87), t89);
	let t91: u64 = 7u64;
	let t92 = splat((t91) as u32);
	let t93 = and_r(lo(t90), t92);
	let t94 = clt_r(lo(t78), t93);
	let t95 = sub_r(lo(t78), t93);
	let t96: [uint32x4_t; 8] = core::array::from_fn(|r| vsbcq_u32(t78[(r + 8)], Z, t94[r]));
	let t97 = cat_w(t95, t96);
	x3 = t97;
	let t98: [uint32x4_t; 8] = lo(x3);
	let t99: [uint32x4_t; 8] = hi(x3);
	let t100 = addrs(t98, t99, live);
	let t101: [uint32x4_t; 8] = lo(x1i);
	let t102: u64 = ((x1b) as usize as u64);
	let t103 = splat((t102) as u32);
	let t104 = splat(((t102) >> 32) as u32);
	let t105 = add_r(t103, t101);
	let t106 = clt_r(t105, t103);
	let t107: [uint32x4_t; 8] = core::array::from_fn(|r| vadcq_u32(t104[r], Z, t106[r]));
	let t108 = cat_w(lo(t105), t107);
	let t109: [uint32x4_t; 8] = core::array::from_fn(|r| vaddq_u32(x0[r], t108[r]));
	let t110 = clt_r(t109, lo(x0));
	let t111 = adc_r(hi(x0), hi(t108), t110);
	let t112 = cat_w(lo(t109), t111);
	let t113: u64 = 7u64;
	let t114 = splat((t113) as u32);
	let t115 = and_r(lo(t112), t114);
	let t116 = splat(8u32);
	let t117 = mul_r(t115, t116);
	x4 = t117;
	let mut t118 = [Z; 16];
	t118 = ldj_u64(|j| (t100[j] as *const u8) as *const u8);
	let t119: [uint32x4_t; 8] = lo(x4);
	let t120: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t119[r], vdupq_n_u32(63)));
	let t121: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(t118[r], vnegq_s32(vreinterpretq_s32_u32(t120[r]))), vshlq_u32(t118[(r + 8)], vsubq_s32(vdupq_n_s32(32), vreinterpretq_s32_u32(t120[r])))));
	let t122: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t118[(r + 8)], vnegq_s32(vreinterpretq_s32_u32(t120[r]))));
	let t123 = cat_w(t121, t122);
	x5 = t123;
	let t124 = [Z; 8];
	let t125 = cne_r(x4, t124);
	let t126 = splat((x2).wrapping_mul(8u32));
	let t127 = add_r(x4, t126);
	let t128 = splat(64u32);
	let t129 = cgt_r(t127, t128);
	let t130 = and_r(t125, t129);
	let mut t131 = [Z; 16];
	let t132 = and_r(live, t130);
	let t133 = bic_r(live, t130);
	{
		let t134: u64 = (1u64).wrapping_mul(8u64);
		let t135 = splat((t134) as u32);
		let t136 = splat(((t134) >> 32) as u32);
		let t137 = add_r(lo(x3), t135);
		let t138 = clt_r(t137, lo(x3));
		let t139 = adc_r(hi(x3), t136, t138);
		let t140 = cat_w(lo(t137), t139);
		let t141: [usize; 32] = core::array::from_fn(|j| t100[j].wrapping_add(((1u64).wrapping_mul(8u64)) as u64 as usize));
		let mut t142 = [Z; 16];
		t142 = ldj_u64(|j| (t141[j] as *const u8) as *const u8);
		let t143 = sub_r(t128, x4);
		let t144: [uint32x4_t; 8] = lo(t143);
		let t145: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t144[r], vdupq_n_u32(63)));
		let t146: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t142[r], vreinterpretq_s32_u32(t145[r])));
		let t147: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vshlq_u32(t142[(r + 8)], vreinterpretq_s32_u32(t145[r])), vshlq_u32(t142[r], vsubq_s32(vreinterpretq_s32_u32(t145[r]), vdupq_n_s32(32)))));
		let t148 = cat_w(t146, t147);
		let t149: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x5[r], t148[r]));
		let t150: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(x5[(r + 8)], t148[(r + 8)]));
		let t151 = cat_w(t149, t150);
		t131 = bsl_w(t132, t151, t131);
	}
	{
		t131 = bsl_w(t133, x5, t131);
	}
	res = t131;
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
	let mut t1432: bool = !(arg4).is_null();
	if t1432 {
		let mut t1433: bool = ((l.group[0]) >= ((arg4.wrapping_add((((x5) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		if !t1433 {
			t1433 = ((l.group[1]) >= ((arg4.wrapping_add(((((x5).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		}
		let mut t1434: bool = t1433;
		if !t1434 {
			t1434 = ((l.group[2]) >= ((arg4.wrapping_add(((((x5).wrapping_add(2u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		}
		t1432 = t1434;
	}
	if t1432 {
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
			let t1435: [uint32x4_t; 8] = core::array::from_fn(|r| vcltq_u32(vaddq_u32(vdupq_n_u32(lid0), vld1q_u32(LANE[r].as_ptr())), vdupq_n_u32(n)));
			let mut live = t1435;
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
			let t1436: [uint32x4_t; 8] = core::array::from_fn(|r| vcltq_u32(vaddq_u32(vdupq_n_u32(lid0), vld1q_u32(LANE[r].as_ptr())), vdupq_n_u32(n)));
			let mut live = t1436;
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
			let t1437: [uint32x4_t; 8] = core::array::from_fn(|r| vcltq_u32(vaddq_u32(vdupq_n_u32(lid0), vld1q_u32(LANE[r].as_ptr())), vdupq_n_u32(n)));
			let mut live = t1437;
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
			let t1438: [uint32x4_t; 8] = core::array::from_fn(|r| vcltq_u32(vaddq_u32(vdupq_n_u32(lid0), vld1q_u32(LANE[r].as_ptr())), vdupq_n_u32(n)));
			let mut live = t1438;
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
			let t1439: [uint32x4_t; 8] = core::array::from_fn(|r| vcltq_u32(vaddq_u32(vdupq_n_u32(lid0), vld1q_u32(LANE[r].as_ptr())), vdupq_n_u32(n)));
			let mut live = t1439;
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
			let t1440: [uint32x4_t; 8] = core::array::from_fn(|r| vcltq_u32(vaddq_u32(vdupq_n_u32(lid0), vld1q_u32(LANE[r].as_ptr())), vdupq_n_u32(n)));
			let mut live = t1440;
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
			let t1441: [uint32x4_t; 8] = core::array::from_fn(|r| vcltq_u32(vaddq_u32(vdupq_n_u32(lid0), vld1q_u32(LANE[r].as_ptr())), vdupq_n_u32(n)));
			let mut live = t1441;
			let gid0 = l.group[0] * l.block[0] + lid0;
			'chunk: {
				b0_r0r1sr3r6o6gsi_p(l, lid0, live, arg0, arg1, x2, arg3, arg6, arg6.wrapping_add(8192), l.group[0], lid0, phase, st.add((lid0 / 32) as usize * 7680));
			}
		}
	}
}
