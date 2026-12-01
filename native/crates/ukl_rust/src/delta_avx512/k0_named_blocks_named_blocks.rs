//! `named_blocks_named_blocks` at 16 lanes (1 AVX-512 register), written by rerail-ukl-vec's Rust `rs.rs` from its vector tape: do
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
pub unsafe fn named_blocks_named_blocks_w16(argv: *const *const u8, l: &Launch) {
	let n = l.block[0] * l.block[1] * l.block[2];
	assert!(n == 16 && l.block[0] == 16, "named_blocks_named_blocks: a 1-D group of one SIMD group (16 threads)");
	let arg0: *const u8 = (*argv.add(0) as *const *const u8).read_unaligned();
	let arg1: *const u8 = (*argv.add(1) as *const *const u8).read_unaligned();
	let arg2: *const u8 = (*argv.add(2) as *const *const u8).read_unaligned();
	let x3: *const u8 = *argv.add(3);
	let arg4: *const u8 = (*argv.add(4) as *const *const u8).read_unaligned();
	let arg5: *const u8 = (*argv.add(5) as *const *const u8).read_unaligned();
	let arg6: *const u8 = (*argv.add(6) as *const *const u8).read_unaligned();
	let x7: u32 = (*argv.add(7) as *const u32).read_unaligned();
	let mut tg = [0u64; 546];
	let arg8: *const u8 = tg.as_mut_ptr() as *const u8;
	let mut t2430: bool = !arg6.is_null();
	if t2430 {
		let mut t2431: bool = l.group[0] >= (arg6.wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		if !t2431 {
			t2431 = l.group[1] >= (arg6.wrapping_add((x7.wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		}
		let mut t2432: bool = t2431;
		if !t2432 {
			t2432 = l.group[2] >= (arg6.wrapping_add((x7.wrapping_add(2u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		}
		t2430 = t2432;
	}
	if t2430 {
		return;
	}
	{
		let lid0 = 0u32;
		let mut live = splat(u32::MAX);
		let gid0 = l.group[0] * l.block[0];
		'chunk: {
			if6d7aa242d7628d4(l, lid0, arg0, arg1, arg2, x3, arg4, arg5, arg8, arg8.wrapping_add(272), l.group[0], lid0, l.block[0]);
		}
	}
}
