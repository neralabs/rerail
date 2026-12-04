//! `nearest_jump` at 32 lanes (8 NEON registers), written by rerail-ukl-vec's Rust `rs.rs` from its vector tape: do
//! not edit; `UKL_RS_WRITE=1 cargo test -p rerail-ukl-vec _kernels_rust_is` writes it again.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w32::*;

/// `NearestArgs`, as C lays it out.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NearestArgs {
	pub nodes: u32,
	pub cells: u32,
	pub pad0: u32,
	pub pad1: u32,
}
const _: () = assert!(size_of::<NearestArgs>() == 16 && core::mem::offset_of!(NearestArgs, nodes) == 0 && core::mem::offset_of!(NearestArgs, cells) == 4 && core::mem::offset_of!(NearestArgs, pad0) == 8 && core::mem::offset_of!(NearestArgs, pad1) == 12);

/// `nearest_jump_inner`.
#[inline(always)]
unsafe fn b0_r0r1r2g_p(l: &Launch, lid0: u32, k: R<8>, state: *mut u32, stats: *mut u32, args: &NearestArgs) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = args.cells;
    let a1: u32 = args.nodes;
	let [mut x4, mut x5, mut x6, mut x7] = [Z8; 4];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(gid0);
	let t1 = splat(a0);
	let t2 = cge_r(t0, t1);
	let t3 = live & t2;
	{
		live = live & !t3;
	}
	if any(&live) {
		x4 = regs8(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_load(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::addr::<::rerail_ukl_lanes::Seq, 4, false, 32>(state as usize, ::rerail_ukl_lanes::seq::<u32, 32>(gid0 as u32)))));
		let t4 = splat(a1);
		let mut t5x = [0u32; 32];
		let mut t5y = [0u32; 32];
		for r in 0..8 { vst1q_u32(t5x.as_mut_ptr().add(4 * r), t0[r]); vst1q_u32(t5y.as_mut_ptr().add(4 * r), t4[r]); }
		for j in 0..32 { t5x[j] = (t5x[j] as u32).checked_div(t5y[j] as u32).unwrap_or(0) as u32; }
		let t6: R<8> = R([vld1q_u32(t5x.as_ptr().add(0)), vld1q_u32(t5x.as_ptr().add(4)), vld1q_u32(t5x.as_ptr().add(8)), vld1q_u32(t5x.as_ptr().add(12)), vld1q_u32(t5x.as_ptr().add(16)), vld1q_u32(t5x.as_ptr().add(20)), vld1q_u32(t5x.as_ptr().add(24)), vld1q_u32(t5x.as_ptr().add(28))]);
		x5 = t6 * t4;
		let t7 = Z8;
		x6 = t7;
		let mut t8 = live;
		loop {
			// Lanes part: each its own rounds.
			let t9 = splat(2147483648u32);
			let t10 = x4 & t9;
			let t11 = ceq_r(t10, t7);
			let t12 = clt_r(x6, t4);
			let t13 = t11 & t12;
			t8 = t8 & t13;
			if !any(&t8) { break; }
			let t14 = x5 + x4;
			x7 = regs8(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_load(::rerail_ukl_lanes::of_mask::<32>(words8(t8)), ::rerail_ukl_lanes::addr::<::rerail_ukl_lanes::L, 4, false, 32>(state as usize, ::rerail_ukl_lanes::of32::<u32, 32>(words8(t14))))));
			x4 = x7;
			let t15 = x6;
			x6 = x6 - t8;
			::rerail_ukl_lanes::lib_ukl::ukl_atomic_store(::rerail_ukl_lanes::of_mask::<32>(words8(t8)), ::rerail_ukl_lanes::addr::<::rerail_ukl_lanes::Seq, 4, false, 32>(state as usize, ::rerail_ukl_lanes::seq::<u32, 32>(gid0 as u32)), ::rerail_ukl_lanes::of32::<u32, 32>(words8(x4)));
		}
		let t16 = regs8(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_max(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>((stats as *const u8).wrapping_add(0u64.wrapping_mul(4u64) as usize) as usize), ::rerail_ukl_lanes::of32::<u32, 32>(words8(x6)))));
	}
}

/// `nearest_jump_inner`.
#[inline(always)]
unsafe fn b0_r0r1r2g_f(l: &Launch, lid0: u32, state: *mut u32, stats: *mut u32, args: &NearestArgs) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = args.cells;
    let a1: u32 = args.nodes;
	let [mut x4, mut x5, mut x6, mut x7] = [Z8; 4];
	let mut live = splat(u32::MAX);
	if ((gid0) as u64 + 31) < ((a0) as u64) {
		x4 = regs8(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_load(::rerail_ukl_lanes::every::<32>(), ::rerail_ukl_lanes::addr::<::rerail_ukl_lanes::Seq, 4, false, 32>(state as usize, ::rerail_ukl_lanes::seq::<u32, 32>(gid0 as u32)))));
		let t0 = iota(gid0);
		let t1 = splat(a1);
		let mut t2x = [0u32; 32];
		let mut t2y = [0u32; 32];
		for r in 0..8 { vst1q_u32(t2x.as_mut_ptr().add(4 * r), t0[r]); vst1q_u32(t2y.as_mut_ptr().add(4 * r), t1[r]); }
		for j in 0..32 { t2x[j] = (t2x[j] as u32).checked_div(t2y[j] as u32).unwrap_or(0) as u32; }
		let t3: R<8> = R([vld1q_u32(t2x.as_ptr().add(0)), vld1q_u32(t2x.as_ptr().add(4)), vld1q_u32(t2x.as_ptr().add(8)), vld1q_u32(t2x.as_ptr().add(12)), vld1q_u32(t2x.as_ptr().add(16)), vld1q_u32(t2x.as_ptr().add(20)), vld1q_u32(t2x.as_ptr().add(24)), vld1q_u32(t2x.as_ptr().add(28))]);
		x5 = t3 * t1;
		let t4 = Z8;
		x6 = t4;
		let mut t5 = live;
		loop {
			// Lanes part: each its own rounds.
			let t6 = splat(2147483648u32);
			let t7 = x4 & t6;
			let t8 = ceq_r(t7, t4);
			let t9 = clt_r(x6, t1);
			let t10 = t8 & t9;
			t5 = t5 & t10;
			if !any(&t5) { break; }
			let t11 = x5 + x4;
			x7 = regs8(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_load(::rerail_ukl_lanes::of_mask::<32>(words8(t5)), ::rerail_ukl_lanes::addr::<::rerail_ukl_lanes::L, 4, false, 32>(state as usize, ::rerail_ukl_lanes::of32::<u32, 32>(words8(t11))))));
			x4 = x7;
			let t12 = x6;
			x6 = x6 - t5;
			::rerail_ukl_lanes::lib_ukl::ukl_atomic_store(::rerail_ukl_lanes::of_mask::<32>(words8(t5)), ::rerail_ukl_lanes::addr::<::rerail_ukl_lanes::Seq, 4, true, 32>(state as usize, ::rerail_ukl_lanes::seq::<u32, 32>(gid0 as u32)), ::rerail_ukl_lanes::of32::<u32, 32>(words8(x4)));
		}
		let t13 = regs8(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_max(::rerail_ukl_lanes::every::<32>(), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>((stats as *const u8).wrapping_add(0u64.wrapping_mul(4u64) as usize) as usize), ::rerail_ukl_lanes::of32::<u32, 32>(words8(x6)))));
	} else if (((gid0) as u64 + 31) <= u32::MAX as u64 && ((gid0) as u64) >= ((a0) as u64)) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t14 = iota(gid0);
		let t15 = splat(a0);
		let t16 = cge_r(t14, t15);
		let t17 = live & t16;
		{
			live = live & !t17;
		}
		if any(&live) {
			x4 = regs8(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_load(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::addr::<::rerail_ukl_lanes::Seq, 4, false, 32>(state as usize, ::rerail_ukl_lanes::seq::<u32, 32>(gid0 as u32)))));
			let t18 = splat(a1);
			let mut t19x = [0u32; 32];
			let mut t19y = [0u32; 32];
			for r in 0..8 { vst1q_u32(t19x.as_mut_ptr().add(4 * r), t14[r]); vst1q_u32(t19y.as_mut_ptr().add(4 * r), t18[r]); }
			for j in 0..32 { t19x[j] = (t19x[j] as u32).checked_div(t19y[j] as u32).unwrap_or(0) as u32; }
			let t20: R<8> = R([vld1q_u32(t19x.as_ptr().add(0)), vld1q_u32(t19x.as_ptr().add(4)), vld1q_u32(t19x.as_ptr().add(8)), vld1q_u32(t19x.as_ptr().add(12)), vld1q_u32(t19x.as_ptr().add(16)), vld1q_u32(t19x.as_ptr().add(20)), vld1q_u32(t19x.as_ptr().add(24)), vld1q_u32(t19x.as_ptr().add(28))]);
			x5 = t20 * t18;
			let t21 = Z8;
			x6 = t21;
			let mut t22 = live;
			loop {
				// Lanes part: each its own rounds.
				let t23 = splat(2147483648u32);
				let t24 = x4 & t23;
				let t25 = ceq_r(t24, t21);
				let t26 = clt_r(x6, t18);
				let t27 = t25 & t26;
				t22 = t22 & t27;
				if !any(&t22) { break; }
				let t28 = x5 + x4;
				x7 = regs8(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_load(::rerail_ukl_lanes::of_mask::<32>(words8(t22)), ::rerail_ukl_lanes::addr::<::rerail_ukl_lanes::L, 4, false, 32>(state as usize, ::rerail_ukl_lanes::of32::<u32, 32>(words8(t28))))));
				x4 = x7;
				let t29 = x6;
				x6 = x6 - t22;
				::rerail_ukl_lanes::lib_ukl::ukl_atomic_store(::rerail_ukl_lanes::of_mask::<32>(words8(t22)), ::rerail_ukl_lanes::addr::<::rerail_ukl_lanes::Seq, 4, false, 32>(state as usize, ::rerail_ukl_lanes::seq::<u32, 32>(gid0 as u32)), ::rerail_ukl_lanes::of32::<u32, 32>(words8(x4)));
			}
			let t30 = regs8(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_max(::rerail_ukl_lanes::of_mask::<32>(words8(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 32>((stats as *const u8).wrapping_add(0u64.wrapping_mul(4u64) as usize) as usize), ::rerail_ukl_lanes::of32::<u32, 32>(words8(x6)))));
		}
	}
}

/// The group `l.group`'s threads, 32 at a time: `argv[j]` the address of argument `j`'s bytes (a buffer's address,
/// a value's bytes).
///
/// # Safety
///
/// `argv` holds the kernel's arguments, its buffers as large as it reads and writes; `l` is a 1-D group's launch.
pub unsafe fn nearest_jump_w32(argv: *const *const u8, l: &Launch) {
	let n = l.block[0] * l.block[1] * l.block[2];
	let state: *mut u32 = (*argv.add(0) as *const *mut u32).read_unaligned();
	let stats: *mut u32 = (*argv.add(1) as *const *mut u32).read_unaligned();
	let args: &NearestArgs = &(*argv.add(2) as *const NearestArgs).read_unaligned();
	let __ukl_groups: *const u32 = (*argv.add(3) as *const *const u32).read_unaligned();
	let __ukl_groups_at: u32 = (*argv.add(4) as *const u32).read_unaligned();
	let mut t87: bool = !__ukl_groups.is_null();
	if t87 {
		let mut t88: bool = l.group[0] >= ((__ukl_groups as *const u8).wrapping_add((__ukl_groups_at as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		if !t88 {
			t88 = l.group[1] >= ((__ukl_groups as *const u8).wrapping_add((__ukl_groups_at.wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		}
		let mut t89: bool = t88;
		if !t89 {
			t89 = l.group[2] >= ((__ukl_groups as *const u8).wrapping_add((__ukl_groups_at.wrapping_add(2u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		}
		t87 = t89;
	}
	if t87 {
		return;
	}
	let mut lid0 = 0u32;
	while lid0 + 32 <= n {
		let mut live = splat(u32::MAX);
		let gid0 = l.group[0] * l.block[0] + lid0;
		'chunk: {
			b0_r0r1r2g_f(l, lid0, state, stats, args);
		}
		lid0 += 32;
	}
	if lid0 < n {
		// Lanes part: the group's last threads, those under `n`.
		let t90: R<8> = R(core::array::from_fn(|r| vcltq_u32(vaddq_u32(vdupq_n_u32(lid0), vld1q_u32(LANE[r].as_ptr())), vdupq_n_u32(n))));
		let mut live = t90;
		let gid0 = l.group[0] * l.block[0] + lid0;
		'chunk: {
			b0_r0r1r2g_p(l, lid0, live, state, stats, args);
		}
	}
}
