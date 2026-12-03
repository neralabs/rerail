//! `delta_batch_out` at 16 lanes (1 AVX-512 register), written by rerail-ukl-vec's Rust `rs.rs` from its vector tape: do
//! not edit; `UKL_RS_WRITE=1 cargo test -p rerail-delta-device the_cpu_programs_rust` writes it again.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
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
	let bp: &BatchP = &(*argv.add(0) as *const BatchP).read_unaligned();
	let meter: *mut u32 = (*argv.add(1) as *const *mut u32).read_unaligned();
	let batch: *mut u32 = (*argv.add(2) as *const *mut u32).read_unaligned();
	let __ukl_groups: *const u32 = (*argv.add(3) as *const *const u32).read_unaligned();
	let __ukl_groups_at: u32 = (*argv.add(4) as *const u32).read_unaligned();
	let mut t14: bool = !__ukl_groups.is_null();
	if t14 {
		let mut t15: bool = l.group[0] >= ((__ukl_groups as *const u8).wrapping_add((__ukl_groups_at as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		if !t15 {
			t15 = l.group[1] >= ((__ukl_groups as *const u8).wrapping_add((__ukl_groups_at.wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		}
		let mut t16: bool = t15;
		if !t16 {
			t16 = l.group[2] >= ((__ukl_groups as *const u8).wrapping_add((__ukl_groups_at.wrapping_add(2u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		}
		t14 = t16;
	}
	if t14 {
		return;
	}
	{
		let lid0 = 0u32;
		let mut live = splat(u32::MAX);
		let gid0 = l.group[0] * l.block[0];
		'chunk: {
			if6fbd5afa53adf13(l, lid0, bp, meter, batch);
		}
	}
}
