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
	let arg7: *const u8 = (*argv.add(7) as *const *const u8).read_unaligned();
	let arg8: *const u8 = (*argv.add(8) as *const *const u8).read_unaligned();
	let arg9: *const u8 = (*argv.add(9) as *const *const u8).read_unaligned();
	let arg10: *const u8 = (*argv.add(10) as *const *const u8).read_unaligned();
	let arg11: *const u8 = (*argv.add(11) as *const *const u8).read_unaligned();
	let arg12: *const u8 = (*argv.add(12) as *const *const u8).read_unaligned();
	let arg13: *const u8 = (*argv.add(13) as *const *const u8).read_unaligned();
	let arg14: *const u8 = (*argv.add(14) as *const *const u8).read_unaligned();
	let arg15: *const u8 = (*argv.add(15) as *const *const u8).read_unaligned();
	let arg16: *const u8 = (*argv.add(16) as *const *const u8).read_unaligned();
	let arg17: *const u8 = (*argv.add(17) as *const *const u8).read_unaligned();
	let arg18: *const u8 = (*argv.add(18) as *const *const u8).read_unaligned();
	let arg19: *const u8 = (*argv.add(19) as *const *const u8).read_unaligned();
	let arg20: *const u8 = (*argv.add(20) as *const *const u8).read_unaligned();
	let arg21: *const u8 = (*argv.add(21) as *const *const u8).read_unaligned();
	let arg22: *const u8 = (*argv.add(22) as *const *const u8).read_unaligned();
	let arg23: *const u8 = (*argv.add(23) as *const *const u8).read_unaligned();
	let arg24: *const u8 = (*argv.add(24) as *const *const u8).read_unaligned();
	let arg25: *const u8 = (*argv.add(25) as *const *const u8).read_unaligned();
	let arg26: *const u8 = (*argv.add(26) as *const *const u8).read_unaligned();
	let arg27: *const u8 = (*argv.add(27) as *const *const u8).read_unaligned();
	let x28: u32 = (*argv.add(28) as *const u32).read_unaligned();
	let mut tg = [0u64; 546];
	let arg29: *const u8 = tg.as_mut_ptr() as *const u8;
	let mut t3176: bool = !arg27.is_null();
	if t3176 {
		let mut t3177: bool = l.group[0] >= (arg27.wrapping_add((x28 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		if !t3177 {
			t3177 = l.group[1] >= (arg27.wrapping_add((x28.wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		}
		let mut t3178: bool = t3177;
		if !t3178 {
			t3178 = l.group[2] >= (arg27.wrapping_add((x28.wrapping_add(2u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		}
		t3176 = t3178;
	}
	if t3176 {
		return;
	}
	{
		let lid0 = 0u32;
		let mut live = splat(u32::MAX);
		let gid0 = l.group[0] * l.block[0];
		'chunk: {
			ifbbf65a1c48603ee(l, lid0, arg0, arg1, arg2, x3, arg4, arg5, arg6, arg7, arg8, arg9, arg10, arg11, arg12, arg13, arg14, arg15, arg16, arg17, arg18, arg19, arg20, arg21, arg22, arg23, arg24, arg25, arg26, arg29, arg29.wrapping_add(272), l.group[0], lid0, l.block[0]);
		}
	}
}
