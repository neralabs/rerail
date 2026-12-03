//! `named_blocks_named_blocks` at 16 lanes (1 AVX-512 register), written by rerail-ukl-vec's Rust `rs.rs` from its vector tape: do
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
pub unsafe fn named_blocks_named_blocks_w16(argv: *const *const u8, l: &Launch) {
	let n = l.block[0] * l.block[1] * l.block[2];
	assert!(n == 16 && l.block[0] == 16, "named_blocks_named_blocks: a 1-D group of one SIMD group (16 threads)");
	let tab: *const u8 = (*argv.add(0) as *const *const u8).read_unaligned();
	let arg1: *const u8 = (*argv.add(1) as *const *const u8).read_unaligned();
	let arg2: *const u8 = (*argv.add(2) as *const *const u8).read_unaligned();
	let ph: &PhaseP = &(*argv.add(3) as *const PhaseP).read_unaligned();
	let arg4: *const u8 = (*argv.add(4) as *const *const u8).read_unaligned();
	let arg5: *const u8 = (*argv.add(5) as *const *const u8).read_unaligned();
	let blk0: *mut u8 = (*argv.add(6) as *const *mut u8).read_unaligned();
	let blk1: *mut u8 = (*argv.add(7) as *const *mut u8).read_unaligned();
	let blk2: *mut u8 = (*argv.add(8) as *const *mut u8).read_unaligned();
	let blk3: *mut u8 = (*argv.add(9) as *const *mut u8).read_unaligned();
	let blk4: *mut u8 = (*argv.add(10) as *const *mut u8).read_unaligned();
	let blk5: *mut u8 = (*argv.add(11) as *const *mut u8).read_unaligned();
	let blk6: *mut u8 = (*argv.add(12) as *const *mut u8).read_unaligned();
	let blk7: *mut u8 = (*argv.add(13) as *const *mut u8).read_unaligned();
	let blk8: *mut u8 = (*argv.add(14) as *const *mut u8).read_unaligned();
	let blk9: *mut u8 = (*argv.add(15) as *const *mut u8).read_unaligned();
	let blk10: *mut u8 = (*argv.add(16) as *const *mut u8).read_unaligned();
	let blk11: *mut u8 = (*argv.add(17) as *const *mut u8).read_unaligned();
	let blk12: *mut u8 = (*argv.add(18) as *const *mut u8).read_unaligned();
	let blk13: *mut u8 = (*argv.add(19) as *const *mut u8).read_unaligned();
	let blk14: *mut u8 = (*argv.add(20) as *const *mut u8).read_unaligned();
	let blk15: *mut u8 = (*argv.add(21) as *const *mut u8).read_unaligned();
	let blk16: *mut u8 = (*argv.add(22) as *const *mut u8).read_unaligned();
	let blk17: *mut u8 = (*argv.add(23) as *const *mut u8).read_unaligned();
	let blk18: *mut u8 = (*argv.add(24) as *const *mut u8).read_unaligned();
	let blk19: *mut u8 = (*argv.add(25) as *const *mut u8).read_unaligned();
	let blkd: *const u32 = (*argv.add(26) as *const *const u32).read_unaligned();
	let __ukl_groups: *const u32 = (*argv.add(27) as *const *const u32).read_unaligned();
	let __ukl_groups_at: u32 = (*argv.add(28) as *const u32).read_unaligned();
	let mut tg = [0u64; 546];
	let shared: *const u8 = tg.as_mut_ptr() as *const u8;
	let mut t5899: bool = !__ukl_groups.is_null();
	if t5899 {
		let mut t5900: bool = l.group[0] >= ((__ukl_groups as *const u8).wrapping_add((__ukl_groups_at as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		if !t5900 {
			t5900 = l.group[1] >= ((__ukl_groups as *const u8).wrapping_add((__ukl_groups_at.wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		}
		let mut t5901: bool = t5900;
		if !t5901 {
			t5901 = l.group[2] >= ((__ukl_groups as *const u8).wrapping_add((__ukl_groups_at.wrapping_add(2u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		}
		t5899 = t5901;
	}
	if t5899 {
		return;
	}
	{
		let lid0 = 0u32;
		let mut live = splat(u32::MAX);
		let gid0 = l.group[0] * l.block[0];
		'chunk: {
			i6acc56a4c72cdc34(l, lid0, tab, arg1, arg2, ph, arg4, arg5, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd, shared, shared.wrapping_add(272), l.group[0], lid0, l.block[0]);
		}
	}
}
