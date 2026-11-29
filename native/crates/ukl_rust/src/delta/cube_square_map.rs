//! `square_map` at 32 lanes (8 NEON registers), written by rerail-ukl-vec's Rust `rs.rs` from its vector tape: do
//! not edit; `UKL_RS_WRITE=1 cargo test -p rerail-delta-device the_cpu_programs_rust` writes it again.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// The group `l.group`'s threads, 32 at a time: `argv[j]` the address of argument `j`'s bytes (a buffer's address,
/// a value's bytes).
///
/// # Safety
///
/// `argv` holds the kernel's arguments, its buffers as large as it reads and writes; `l` is a 1-D group's launch.
pub unsafe fn square_map_w32(argv: *const *const u8, l: &Launch) {
	let n = l.block[0] * l.block[1] * l.block[2];
	assert!(n == 32 && l.block[0] == 32, "square_map: a 1-D group of one SIMD group (32 threads)");
	let arg0: *const u8 = (*argv.add(0) as *const *const u8).read_unaligned();
	let arg1: *const u8 = (*argv.add(1) as *const *const u8).read_unaligned();
	let arg2: *const u8 = (*argv.add(2) as *const *const u8).read_unaligned();
	let x3: *const u8 = *argv.add(3);
	let arg4: *const u8 = (*argv.add(4) as *const *const u8).read_unaligned();
	let arg5: *const u8 = (*argv.add(5) as *const *const u8).read_unaligned();
	let arg6: *const u8 = (*argv.add(6) as *const *const u8).read_unaligned();
	let x7: u32 = (*argv.add(7) as *const u32).read_unaligned();
	let mut t102: bool = !arg6.is_null();
	if t102 {
		let mut t103: bool = l.group[0] >= (arg6.wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		if !t103 {
			t103 = l.group[1] >= (arg6.wrapping_add((x7.wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		}
		let mut t104: bool = t103;
		if !t104 {
			t104 = l.group[2] >= (arg6.wrapping_add((x7.wrapping_add(2u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		}
		t102 = t104;
	}
	if t102 {
		return;
	}
	{
		let lid0 = 0u32;
		let mut live = splat(u32::MAX);
		let gid0 = l.group[0] * l.block[0];
		'chunk: {
			i102d958e3626b7a7(l, lid0, arg0, arg1, arg2, x3, arg4, arg5);
			i102d958e3626b7a7(l, lid0.wrapping_add(8u32), arg0, arg1, arg2, x3, arg4, arg5);
			i102d958e3626b7a7(l, lid0.wrapping_add(16u32), arg0, arg1, arg2, x3, arg4, arg5);
			i102d958e3626b7a7(l, lid0.wrapping_add(24u32), arg0, arg1, arg2, x3, arg4, arg5);
		}
	}
}
