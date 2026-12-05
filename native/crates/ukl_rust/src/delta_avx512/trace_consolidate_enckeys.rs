//! `consolidate_enckeys` at 16 lanes (1 registers), written by rerail-ukl-vec's Rust of its SSA (`rsa.rs`): do not edit;
//! `UKL_RS_WRITE=1 cargo test -p rerail-delta-device the_cpu_programs_rust` writes it again.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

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
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub unsafe fn consolidate_enckeys_w16(argv: *const *const u8, l: &Launch) {
	let n = l.block[0] * l.block[1] * l.block[2];
	assert!(l.block[1] == 1 && l.block[2] == 1, "a 1-D group");
	assert!(n == 16, "consolidate_enckeys: a group of one SIMD group (16 threads)");
	let mut tgm = core::mem::MaybeUninit::<[u64; 1]>::uninit();
	let tg = tgm.as_mut_ptr() as *mut u8;
	thread_local! {
		static SCRATCH: core::cell::RefCell<Vec<u8>> = const { core::cell::RefCell::new(Vec::new()) };
	}
	let need = n.div_ceil(16) as usize * 0 + 214528;
	let frames: *mut u8 = SCRATCH.with(|s| {
		let mut s = s.borrow_mut();
		s.reserve(need);
		s.as_mut_ptr()
	});
	for c in 0..n.div_ceil(16) as usize {
		let lid0 = (c * 16) as u32;
		let fp = frames;
		for lane in 0..16 { core::ptr::copy(argv.wrapping_add(2).read_unaligned(), fp.add(512 + lane * 8), 8); } for lane in 0..16 { core::ptr::copy(argv.wrapping_add(3).read_unaligned(), fp.add(768 + lane * 24), 24); } for lane in 0..16 { core::ptr::copy(argv.wrapping_add(4).read_unaligned(), fp.add(1536 + lane * 8), 8); } for lane in 0..16 { core::ptr::copy(argv.wrapping_add(5).read_unaligned(), fp.add(1792 + lane * 8), 8); } for lane in 0..16 { core::ptr::copy(argv.wrapping_add(6).read_unaligned(), fp.add(2048 + lane * 8), 8); } for lane in 0..16 { core::ptr::copy(argv.wrapping_add(7).read_unaligned(), fp.add(2304 + lane * 8), 8); } for lane in 0..16 { core::ptr::copy(argv.wrapping_add(8).read_unaligned(), fp.add(2560 + lane * 8), 8); } for lane in 0..16 { core::ptr::copy(argv.wrapping_add(10).read_unaligned(), fp.add(3072 + lane * 8), 8); } for lane in 0..16 { core::ptr::copy(argv.wrapping_add(11).read_unaligned(), fp.add(3328 + lane * 8), 8); } for lane in 0..16 { core::ptr::copy(argv.wrapping_add(12).read_unaligned(), fp.add(3584 + lane * 8), 8); } for lane in 0..16 { core::ptr::copy(argv.wrapping_add(13).read_unaligned(), fp.add(3840 + lane * 8), 8); } for lane in 0..16 { core::ptr::copy(argv.wrapping_add(14).read_unaligned(), fp.add(4096 + lane * 8), 8); } for lane in 0..16 { core::ptr::copy(argv.wrapping_add(16).read_unaligned(), fp.add(4608 + lane * 8), 8); } for lane in 0..16 { core::ptr::copy(argv.wrapping_add(18).read_unaligned(), fp.add(5120 + lane * 8), 8); } for lane in 0..16 { core::ptr::copy(argv.wrapping_add(19).read_unaligned(), fp.add(5376 + lane * 8), 8); } core::ptr::copy(argv.wrapping_add(20).read_unaligned(), fp.add(5632), 8); for lane in 0..16 { core::ptr::copy(argv.wrapping_add(22).read_unaligned(), fp.add(6144 + lane * 8), 8); } for lane in 0..16 { core::ptr::copy(argv.wrapping_add(23).read_unaligned(), fp.add(6400 + lane * 8), 8); } for lane in 0..16 { core::ptr::copy(argv.wrapping_add(24).read_unaligned(), fp.add(6656 + lane * 8), 8); } for lane in 0..16 { core::ptr::copy(argv.wrapping_add(25).read_unaligned(), fp.add(6912 + lane * 8), 8); } for lane in 0..16 { core::ptr::copy(argv.wrapping_add(26).read_unaligned(), fp.add(7168 + lane * 8), 8); } for lane in 0..16 { core::ptr::copy(argv.wrapping_add(27).read_unaligned(), fp.add(7424 + lane * 8), 8); } for lane in 0..16 { core::ptr::copy(argv.wrapping_add(28).read_unaligned(), fp.add(7680 + lane * 4), 4); } 
		let cx = Cx { l, lid0, fp: frames.wrapping_add(c * 0), tg, argv };
		i9d358771816fbed1(cx);
	}
}
