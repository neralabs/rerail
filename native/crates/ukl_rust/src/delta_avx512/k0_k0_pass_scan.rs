//! `k0_pass_scan` at 16 lanes (1 registers), written by rerail-ukl-vec's Rust of its SSA (`rsa.rs`): do not edit;
//! `UKL_RS_WRITE=1 cargo test -p rerail-delta-device the_cpu_programs_rust` writes it again.

//!
//! Groups of one chunk: Reduce in `ukl_tg_min`.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// The group `l.group`'s threads, 16 at a time: `argv[j]` the address of argument `j`'s bytes (a buffer's address,
/// a value's bytes).
///
/// # Safety
///
/// `argv` holds the kernel's arguments, its buffers as large as it reads and writes; `l` is a 1-D group's launch.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub unsafe fn k0_pass_scan_w16(argv: *const *const u8, l: &Launch) {
	let n = l.block[0] * l.block[1] * l.block[2];
	assert!(l.block[1] == 1 && l.block[2] == 1, "a 1-D group");
	assert!(n == 16, "k0_pass_scan: a group of one SIMD group (16 threads)");
	let mut tgm = core::mem::MaybeUninit::<[u64; 546]>::uninit();
	let tg = tgm.as_mut_ptr() as *mut u8;
	let frames: *mut u8 = scratch(n.div_ceil(16) as usize * 0 + 96256);
	for c in 0..n.div_ceil(16) as usize {
		let lid0 = (c * 16) as u32;
		let fp = frames;
		fill(fp, argv, &[(0, 0, 8, true, true), (2, 512, 8, true, true), (3, 768, 24, true, false), (4, 1536, 8, true, true), (5, 1792, 8, true, true), (6, 2048, 8, true, true), (7, 2304, 8, true, true), (9, 2816, 8, true, true), (10, 3072, 8, true, true), (11, 3328, 8, true, true), (12, 3584, 8, true, true), (13, 3840, 8, true, true), (14, 4096, 8, true, true), (15, 4352, 8, true, true), (16, 4608, 8, true, true), (17, 4864, 8, true, true), (18, 5120, 8, false, true), (19, 5376, 8, true, true), (20, 5632, 8, true, true), (22, 6144, 8, true, true), (23, 6400, 8, false, true), (28, 7680, 4, false, false)]);
		let cx = Cx { l, lid0, fp: frames.wrapping_add(c * 0), tg, argv };
		i9b484c7688adedca(cx);
	}
}
