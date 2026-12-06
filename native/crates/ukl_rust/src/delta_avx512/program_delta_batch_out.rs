//! `delta_batch_out` at 16 lanes (1 AVX-512 register), written by rerail-ukl-vec's Rust `rs.rs` from its vector tape: do
//! not edit; `UKL_RS_WRITE=1 cargo test -p rerail-delta-device the_cpu_programs_rust` writes it again.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// The group `l.group`'s threads, 16 at a time: `argv[j]` the address of argument `j`'s bytes (a buffer's address,
/// a value's bytes).
///
/// # Safety
///
/// `argv` holds the kernel's arguments, its buffers as large as it reads and writes; `l` is a 1-D group's launch.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub unsafe fn delta_batch_out_w16(argv: *const *const u8, l: &Launch) {
	let n = l.block[0] * l.block[1] * l.block[2];
	assert!(n == 16 && l.block[0] == 16, "delta_batch_out: a 1-D group of one SIMD group (16 threads)");
	let x0: *const u8 = *argv.add(0);
	let arg1: *const u8 = (*argv.add(1) as *const *const u8).read_unaligned();
	let arg2: *const u8 = (*argv.add(2) as *const *const u8).read_unaligned();
	let arg3: *const u8 = (*argv.add(3) as *const *const u8).read_unaligned();
	let x4: u32 = (*argv.add(4) as *const u32).read_unaligned();
	let mut t19: bool = !arg3.is_null();
	if t19 {
		let mut t20: bool = l.group[0] >= (arg3.wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		if !t20 {
			t20 = l.group[1] >= (arg3.wrapping_add((x4.wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		}
		let mut t21: bool = t20;
		if !t21 {
			t21 = l.group[2] >= (arg3.wrapping_add((x4.wrapping_add(2u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		}
		t19 = t21;
	}
	if t19 {
		return;
	}
	{
		let lid0 = 0u32;
		let mut live = splat(u32::MAX);
		let gid0 = l.group[0] * l.block[0];
		'chunk: {
			i4a7d220c88d22226(l, lid0, x0, arg1, arg2);
		}
	}
}
