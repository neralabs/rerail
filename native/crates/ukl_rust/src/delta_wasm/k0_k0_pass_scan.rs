//! `k0_pass_scan` at 8 lanes (2 registers), written by rerail-ukl-vec's Rust of its SSA (`rsa.rs`): do not edit;
//! `UKL_RS_WRITE=1 cargo test -p rerail-delta-device the_cpu_programs_rust` writes it again.

//!
//! Groups of one chunk: Reduce in `ukl_tg_min`.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// The group `l.group`'s threads, 8 at a time: `argv[j]` the address of argument `j`'s bytes (a buffer's address,
/// a value's bytes).
///
/// # Safety
///
/// `argv` holds the kernel's arguments, its buffers as large as it reads and writes; `l` is a 1-D group's launch.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub unsafe fn k0_pass_scan_w8(argv: *const *const u8, l: &Launch) {
	let n = l.block[0] * l.block[1] * l.block[2];
	assert!(l.block[1] == 1 && l.block[2] == 1, "a 1-D group");
	assert!(n == 8, "k0_pass_scan: a group of one SIMD group (8 threads)");
	let mut tgm = core::mem::MaybeUninit::<[u64; 578]>::uninit();
	let tg = tgm.as_mut_ptr() as *mut u8;
	let frames: *mut u8 = scratch(n.div_ceil(8) as usize * 0 + 96256);
	for c in 0..n.div_ceil(8) as usize {
		let lid0 = (c * 8) as u32;
		let fp = frames;
		{ let p = (argv.wrapping_add(0).read_unaligned() as *const usize).read_unaligned() as u64; for lane in 0..8 { (fp.add(0 + lane * 8) as *mut u64).write_unaligned(p); } } { let p = (argv.wrapping_add(2).read_unaligned() as *const usize).read_unaligned() as u64; for lane in 0..8 { (fp.add(512 + lane * 8) as *mut u64).write_unaligned(p); } } { let p = (argv.wrapping_add(4).read_unaligned() as *const usize).read_unaligned() as u64; for lane in 0..8 { (fp.add(1536 + lane * 8) as *mut u64).write_unaligned(p); } } { let p = (argv.wrapping_add(5).read_unaligned() as *const usize).read_unaligned() as u64; for lane in 0..8 { (fp.add(1792 + lane * 8) as *mut u64).write_unaligned(p); } } { let p = (argv.wrapping_add(6).read_unaligned() as *const usize).read_unaligned() as u64; for lane in 0..8 { (fp.add(2048 + lane * 8) as *mut u64).write_unaligned(p); } } { let p = (argv.wrapping_add(7).read_unaligned() as *const usize).read_unaligned() as u64; for lane in 0..8 { (fp.add(2304 + lane * 8) as *mut u64).write_unaligned(p); } } { let p = (argv.wrapping_add(9).read_unaligned() as *const usize).read_unaligned() as u64; for lane in 0..8 { (fp.add(2816 + lane * 8) as *mut u64).write_unaligned(p); } } { let p = (argv.wrapping_add(10).read_unaligned() as *const usize).read_unaligned() as u64; for lane in 0..8 { (fp.add(3072 + lane * 8) as *mut u64).write_unaligned(p); } } { let p = (argv.wrapping_add(11).read_unaligned() as *const usize).read_unaligned() as u64; for lane in 0..8 { (fp.add(3328 + lane * 8) as *mut u64).write_unaligned(p); } } { let p = (argv.wrapping_add(12).read_unaligned() as *const usize).read_unaligned() as u64; for lane in 0..8 { (fp.add(3584 + lane * 8) as *mut u64).write_unaligned(p); } } { let p = (argv.wrapping_add(13).read_unaligned() as *const usize).read_unaligned() as u64; for lane in 0..8 { (fp.add(3840 + lane * 8) as *mut u64).write_unaligned(p); } } { let p = (argv.wrapping_add(14).read_unaligned() as *const usize).read_unaligned() as u64; for lane in 0..8 { (fp.add(4096 + lane * 8) as *mut u64).write_unaligned(p); } } { let p = (argv.wrapping_add(15).read_unaligned() as *const usize).read_unaligned() as u64; for lane in 0..8 { (fp.add(4352 + lane * 8) as *mut u64).write_unaligned(p); } } { let p = (argv.wrapping_add(16).read_unaligned() as *const usize).read_unaligned() as u64; for lane in 0..8 { (fp.add(4608 + lane * 8) as *mut u64).write_unaligned(p); } } { let p = (argv.wrapping_add(17).read_unaligned() as *const usize).read_unaligned() as u64; for lane in 0..8 { (fp.add(4864 + lane * 8) as *mut u64).write_unaligned(p); } } { let p = (argv.wrapping_add(18).read_unaligned() as *const usize).read_unaligned() as u64; for lane in 0..8 { (fp.add(5120 + lane * 8) as *mut u64).write_unaligned(p); } } { let p = (argv.wrapping_add(19).read_unaligned() as *const usize).read_unaligned() as u64; for lane in 0..8 { (fp.add(5376 + lane * 8) as *mut u64).write_unaligned(p); } } { let p = (argv.wrapping_add(20).read_unaligned() as *const usize).read_unaligned() as u64; for lane in 0..8 { (fp.add(5632 + lane * 8) as *mut u64).write_unaligned(p); } } { let p = (argv.wrapping_add(22).read_unaligned() as *const usize).read_unaligned() as u64; for lane in 0..8 { (fp.add(6144 + lane * 8) as *mut u64).write_unaligned(p); } } (fp.add(6400) as *mut u64).write_unaligned((argv.wrapping_add(23).read_unaligned() as *const usize).read_unaligned() as u64); fill(fp, argv, &[(3, 768, 24, true)]);
		let cx = Cx { l, lid0, fp: frames.wrapping_add(c * 0), tg, argv };
		if7bce35ae9e28d33(cx);
	}
}
