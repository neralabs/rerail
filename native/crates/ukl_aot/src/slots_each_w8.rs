//! `slots_each` at 8 lanes (2 NEON registers), written by rerail-ukl-vec's Rust `rs.rs` from its vector tape: do
//! not edit; `UKL_RS_WRITE=1 cargo test -p rerail-ukl-vec _kernels_rust_is` writes it again.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;

/// `SlotsArgs`, as C lays it out.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlotsArgs {
	pub n: u32,
	pub bits: u32,
	pub a: u32,
	pub b: u32,
}
const _: () = assert!(size_of::<SlotsArgs>() == 16 && core::mem::offset_of!(SlotsArgs, n) == 0 && core::mem::offset_of!(SlotsArgs, bits) == 4 && core::mem::offset_of!(SlotsArgs, a) == 8 && core::mem::offset_of!(SlotsArgs, b) == 12);

/// `slots_each_inner`.
#[inline(always)]
unsafe fn b0_r0r1g_p(l: &Launch, lid0: u32, k: R<2>, mem: *mut u32, args: &SlotsArgs) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x3: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	let t0: R<2> = R([vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[1].as_ptr()))]);
	let t1 = R([vdupq_n_u32(args.n); 2]);
	let t2: R<2> = R([vcgeq_u32(t0[0], t1[0]), vcgeq_u32(t0[1], t1[1])]);
	let t3: R<2> = R([vandq_u32(live[0], t2[0]), vandq_u32(live[1], t2[1])]);
	{
		live = R([vbicq_u32(live[0], t3[0]), vbicq_u32(live[1], t3[1])]);
	}
	if any(&live) {
		x3 = gid0;
		let t4 = b1_r0sss_p(l, lid0, live, mem, args.bits, 0u32, args.a);
		let t5: R<2> = R([vaddq_u32(vdupq_n_u32(x3), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(x3), vld1q_u32(LANE[1].as_ptr()))]);
		let t6 = R([vdupq_n_u32(t4); 2]);
		let t7: R<2> = R([vcltq_u32(t5[0], t6[0]), vcltq_u32(t5[1], t6[1])]);
		let t8: R<2> = R([vandq_u32(live[0], t7[0]), vandq_u32(live[1], t7[1])]);
		{
			let t9 = Z2;
			let t10 = mem.add(x3.wrapping_add(((mem as *const u8).wrapping_add((args.a as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as usize);
			if all(&t8) {
				vst1q_u32(t10.add(0), t9[0]);
				vst1q_u32(t10.add(4), t9[1]);
			} else {
				let mut t11w = 0u32;
				let t11 = core::hint::black_box(&raw mut t11w);
				core::hint::select_unpredictable(vgetq_lane_u32::<0>(t8[0]) != 0, t10.add(0), t11).write(vgetq_lane_u32::<0>(t9[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<1>(t8[0]) != 0, t10.add(1), t11).write(vgetq_lane_u32::<1>(t9[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<2>(t8[0]) != 0, t10.add(2), t11).write(vgetq_lane_u32::<2>(t9[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<3>(t8[0]) != 0, t10.add(3), t11).write(vgetq_lane_u32::<3>(t9[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<0>(t8[1]) != 0, t10.add(4), t11).write(vgetq_lane_u32::<0>(t9[1]));
				core::hint::select_unpredictable(vgetq_lane_u32::<1>(t8[1]) != 0, t10.add(5), t11).write(vgetq_lane_u32::<1>(t9[1]));
				core::hint::select_unpredictable(vgetq_lane_u32::<2>(t8[1]) != 0, t10.add(6), t11).write(vgetq_lane_u32::<2>(t9[1]));
				core::hint::select_unpredictable(vgetq_lane_u32::<3>(t8[1]) != 0, t10.add(7), t11).write(vgetq_lane_u32::<3>(t9[1]));
			}
		}
		let t12 = b1_r0sss_p(l, lid0, live, mem, args.bits, 1u32, args.b);
		let t13 = R([vdupq_n_u32(t12); 2]);
		let t14: R<2> = R([vcltq_u32(t5[0], t13[0]), vcltq_u32(t5[1], t13[1])]);
		let t15: R<2> = R([vandq_u32(live[0], t14[0]), vandq_u32(live[1], t14[1])]);
		{
			let t16 = Z2;
			let t17 = mem.add(x3.wrapping_add(((mem as *const u8).wrapping_add((args.b as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as usize);
			if all(&t15) {
				vst1q_u32(t17.add(0), t16[0]);
				vst1q_u32(t17.add(4), t16[1]);
			} else {
				let mut t18w = 0u32;
				let t18 = core::hint::black_box(&raw mut t18w);
				core::hint::select_unpredictable(vgetq_lane_u32::<0>(t15[0]) != 0, t17.add(0), t18).write(vgetq_lane_u32::<0>(t16[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<1>(t15[0]) != 0, t17.add(1), t18).write(vgetq_lane_u32::<1>(t16[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<2>(t15[0]) != 0, t17.add(2), t18).write(vgetq_lane_u32::<2>(t16[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<3>(t15[0]) != 0, t17.add(3), t18).write(vgetq_lane_u32::<3>(t16[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<0>(t15[1]) != 0, t17.add(4), t18).write(vgetq_lane_u32::<0>(t16[1]));
				core::hint::select_unpredictable(vgetq_lane_u32::<1>(t15[1]) != 0, t17.add(5), t18).write(vgetq_lane_u32::<1>(t16[1]));
				core::hint::select_unpredictable(vgetq_lane_u32::<2>(t15[1]) != 0, t17.add(6), t18).write(vgetq_lane_u32::<2>(t16[1]));
				core::hint::select_unpredictable(vgetq_lane_u32::<3>(t15[1]) != 0, t17.add(7), t18).write(vgetq_lane_u32::<3>(t16[1]));
			}
		}
	}
}

/// `slots_each_inner`.
#[inline(always)]
unsafe fn b0_r0r1g_f(l: &Launch, lid0: u32, mem: *mut u32, args: &SlotsArgs) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x3: u32 = 0;
	let mut live = R([vdupq_n_u32(u32::MAX); 2]);
	if ((gid0) as u64 + 7) < ((args.n) as u64) {
		x3 = gid0;
		let t0 = b1_r0sss_f(l, lid0, mem, args.bits, 0u32, args.a);
		if (((x3) as u64 + 7) <= u32::MAX as u64 && ((x3) as u64) >= ((t0) as u64)) {
		} else if ((x3) as u64 + 7) < ((t0) as u64) {
			let t1 = Z2;
			let t2 = mem.add(x3.wrapping_add(((mem as *const u8).wrapping_add((args.a as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as usize);
			vst1q_u32(t2.add(0), t1[0]);
			vst1q_u32(t2.add(4), t1[1]);
		} else {
			// Lanes part: the chunk's lanes on both sides of the bound.
			let t3: R<2> = R([vaddq_u32(vdupq_n_u32(x3), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(x3), vld1q_u32(LANE[1].as_ptr()))]);
			let t4 = R([vdupq_n_u32(t0); 2]);
			let t5: R<2> = R([vcltq_u32(t3[0], t4[0]), vcltq_u32(t3[1], t4[1])]);
			let t6: R<2> = R([vandq_u32(live[0], t5[0]), vandq_u32(live[1], t5[1])]);
			{
				let t7 = Z2;
				let t8 = mem.add(x3.wrapping_add(((mem as *const u8).wrapping_add((args.a as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as usize);
				if all(&t6) {
					vst1q_u32(t8.add(0), t7[0]);
					vst1q_u32(t8.add(4), t7[1]);
				} else {
					let mut t9w = 0u32;
					let t9 = core::hint::black_box(&raw mut t9w);
					core::hint::select_unpredictable(vgetq_lane_u32::<0>(t6[0]) != 0, t8.add(0), t9).write(vgetq_lane_u32::<0>(t7[0]));
					core::hint::select_unpredictable(vgetq_lane_u32::<1>(t6[0]) != 0, t8.add(1), t9).write(vgetq_lane_u32::<1>(t7[0]));
					core::hint::select_unpredictable(vgetq_lane_u32::<2>(t6[0]) != 0, t8.add(2), t9).write(vgetq_lane_u32::<2>(t7[0]));
					core::hint::select_unpredictable(vgetq_lane_u32::<3>(t6[0]) != 0, t8.add(3), t9).write(vgetq_lane_u32::<3>(t7[0]));
					core::hint::select_unpredictable(vgetq_lane_u32::<0>(t6[1]) != 0, t8.add(4), t9).write(vgetq_lane_u32::<0>(t7[1]));
					core::hint::select_unpredictable(vgetq_lane_u32::<1>(t6[1]) != 0, t8.add(5), t9).write(vgetq_lane_u32::<1>(t7[1]));
					core::hint::select_unpredictable(vgetq_lane_u32::<2>(t6[1]) != 0, t8.add(6), t9).write(vgetq_lane_u32::<2>(t7[1]));
					core::hint::select_unpredictable(vgetq_lane_u32::<3>(t6[1]) != 0, t8.add(7), t9).write(vgetq_lane_u32::<3>(t7[1]));
				}
			}
		}
		let t10 = b1_r0sss_f(l, lid0, mem, args.bits, 1u32, args.b);
		if (((x3) as u64 + 7) <= u32::MAX as u64 && ((x3) as u64) >= ((t10) as u64)) {
		} else if ((x3) as u64 + 7) < ((t10) as u64) {
			let t11 = Z2;
			let t12 = mem.add(x3.wrapping_add(((mem as *const u8).wrapping_add((args.b as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as usize);
			vst1q_u32(t12.add(0), t11[0]);
			vst1q_u32(t12.add(4), t11[1]);
		} else {
			// Lanes part: the chunk's lanes on both sides of the bound.
			let t13: R<2> = R([vaddq_u32(vdupq_n_u32(x3), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(x3), vld1q_u32(LANE[1].as_ptr()))]);
			let t14 = R([vdupq_n_u32(t10); 2]);
			let t15: R<2> = R([vcltq_u32(t13[0], t14[0]), vcltq_u32(t13[1], t14[1])]);
			let t16: R<2> = R([vandq_u32(live[0], t15[0]), vandq_u32(live[1], t15[1])]);
			{
				let t17 = Z2;
				let t18 = mem.add(x3.wrapping_add(((mem as *const u8).wrapping_add((args.b as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as usize);
				if all(&t16) {
					vst1q_u32(t18.add(0), t17[0]);
					vst1q_u32(t18.add(4), t17[1]);
				} else {
					let mut t19w = 0u32;
					let t19 = core::hint::black_box(&raw mut t19w);
					core::hint::select_unpredictable(vgetq_lane_u32::<0>(t16[0]) != 0, t18.add(0), t19).write(vgetq_lane_u32::<0>(t17[0]));
					core::hint::select_unpredictable(vgetq_lane_u32::<1>(t16[0]) != 0, t18.add(1), t19).write(vgetq_lane_u32::<1>(t17[0]));
					core::hint::select_unpredictable(vgetq_lane_u32::<2>(t16[0]) != 0, t18.add(2), t19).write(vgetq_lane_u32::<2>(t17[0]));
					core::hint::select_unpredictable(vgetq_lane_u32::<3>(t16[0]) != 0, t18.add(3), t19).write(vgetq_lane_u32::<3>(t17[0]));
					core::hint::select_unpredictable(vgetq_lane_u32::<0>(t16[1]) != 0, t18.add(4), t19).write(vgetq_lane_u32::<0>(t17[1]));
					core::hint::select_unpredictable(vgetq_lane_u32::<1>(t16[1]) != 0, t18.add(5), t19).write(vgetq_lane_u32::<1>(t17[1]));
					core::hint::select_unpredictable(vgetq_lane_u32::<2>(t16[1]) != 0, t18.add(6), t19).write(vgetq_lane_u32::<2>(t17[1]));
					core::hint::select_unpredictable(vgetq_lane_u32::<3>(t16[1]) != 0, t18.add(7), t19).write(vgetq_lane_u32::<3>(t17[1]));
				}
			}
		}
	} else if (((gid0) as u64 + 7) <= u32::MAX as u64 && ((gid0) as u64) >= ((args.n) as u64)) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t20: R<2> = R([vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[1].as_ptr()))]);
		let t21 = R([vdupq_n_u32(args.n); 2]);
		let t22: R<2> = R([vcgeq_u32(t20[0], t21[0]), vcgeq_u32(t20[1], t21[1])]);
		let t23: R<2> = R([vandq_u32(live[0], t22[0]), vandq_u32(live[1], t22[1])]);
		{
			live = R([vbicq_u32(live[0], t23[0]), vbicq_u32(live[1], t23[1])]);
		}
		if any(&live) {
			x3 = gid0;
			let t24 = b1_r0sss_p(l, lid0, live, mem, args.bits, 0u32, args.a);
			let t25: R<2> = R([vaddq_u32(vdupq_n_u32(x3), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(x3), vld1q_u32(LANE[1].as_ptr()))]);
			let t26 = R([vdupq_n_u32(t24); 2]);
			let t27: R<2> = R([vcltq_u32(t25[0], t26[0]), vcltq_u32(t25[1], t26[1])]);
			let t28: R<2> = R([vandq_u32(live[0], t27[0]), vandq_u32(live[1], t27[1])]);
			{
				let t29 = Z2;
				let t30 = mem.add(x3.wrapping_add(((mem as *const u8).wrapping_add((args.a as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as usize);
				if all(&t28) {
					vst1q_u32(t30.add(0), t29[0]);
					vst1q_u32(t30.add(4), t29[1]);
				} else {
					let mut t31w = 0u32;
					let t31 = core::hint::black_box(&raw mut t31w);
					core::hint::select_unpredictable(vgetq_lane_u32::<0>(t28[0]) != 0, t30.add(0), t31).write(vgetq_lane_u32::<0>(t29[0]));
					core::hint::select_unpredictable(vgetq_lane_u32::<1>(t28[0]) != 0, t30.add(1), t31).write(vgetq_lane_u32::<1>(t29[0]));
					core::hint::select_unpredictable(vgetq_lane_u32::<2>(t28[0]) != 0, t30.add(2), t31).write(vgetq_lane_u32::<2>(t29[0]));
					core::hint::select_unpredictable(vgetq_lane_u32::<3>(t28[0]) != 0, t30.add(3), t31).write(vgetq_lane_u32::<3>(t29[0]));
					core::hint::select_unpredictable(vgetq_lane_u32::<0>(t28[1]) != 0, t30.add(4), t31).write(vgetq_lane_u32::<0>(t29[1]));
					core::hint::select_unpredictable(vgetq_lane_u32::<1>(t28[1]) != 0, t30.add(5), t31).write(vgetq_lane_u32::<1>(t29[1]));
					core::hint::select_unpredictable(vgetq_lane_u32::<2>(t28[1]) != 0, t30.add(6), t31).write(vgetq_lane_u32::<2>(t29[1]));
					core::hint::select_unpredictable(vgetq_lane_u32::<3>(t28[1]) != 0, t30.add(7), t31).write(vgetq_lane_u32::<3>(t29[1]));
				}
			}
			let t32 = b1_r0sss_p(l, lid0, live, mem, args.bits, 1u32, args.b);
			let t33 = R([vdupq_n_u32(t32); 2]);
			let t34: R<2> = R([vcltq_u32(t25[0], t33[0]), vcltq_u32(t25[1], t33[1])]);
			let t35: R<2> = R([vandq_u32(live[0], t34[0]), vandq_u32(live[1], t34[1])]);
			{
				let t36 = Z2;
				let t37 = mem.add(x3.wrapping_add(((mem as *const u8).wrapping_add((args.b as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as usize);
				if all(&t35) {
					vst1q_u32(t37.add(0), t36[0]);
					vst1q_u32(t37.add(4), t36[1]);
				} else {
					let mut t38w = 0u32;
					let t38 = core::hint::black_box(&raw mut t38w);
					core::hint::select_unpredictable(vgetq_lane_u32::<0>(t35[0]) != 0, t37.add(0), t38).write(vgetq_lane_u32::<0>(t36[0]));
					core::hint::select_unpredictable(vgetq_lane_u32::<1>(t35[0]) != 0, t37.add(1), t38).write(vgetq_lane_u32::<1>(t36[0]));
					core::hint::select_unpredictable(vgetq_lane_u32::<2>(t35[0]) != 0, t37.add(2), t38).write(vgetq_lane_u32::<2>(t36[0]));
					core::hint::select_unpredictable(vgetq_lane_u32::<3>(t35[0]) != 0, t37.add(3), t38).write(vgetq_lane_u32::<3>(t36[0]));
					core::hint::select_unpredictable(vgetq_lane_u32::<0>(t35[1]) != 0, t37.add(4), t38).write(vgetq_lane_u32::<0>(t36[1]));
					core::hint::select_unpredictable(vgetq_lane_u32::<1>(t35[1]) != 0, t37.add(5), t38).write(vgetq_lane_u32::<1>(t36[1]));
					core::hint::select_unpredictable(vgetq_lane_u32::<2>(t35[1]) != 0, t37.add(6), t38).write(vgetq_lane_u32::<2>(t36[1]));
					core::hint::select_unpredictable(vgetq_lane_u32::<3>(t35[1]) != 0, t37.add(7), t38).write(vgetq_lane_u32::<3>(t36[1]));
				}
			}
		}
	}
}

/// `slot_words`.
#[inline(always)]
unsafe fn b1_r0sss_p(l: &Launch, lid0: u32, k: R<2>, mem: *mut u32, x1: u32, x2: u32, x3: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if (((((x1).wrapping_shr((x2) as u32)) & (1u32))) != (0u32)) {
		t0 = ((mem as *const u8).wrapping_add((x3.wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	} else {
		t0 = 0u32;
	}
	res = t0;
	return res;
}

/// `slot_words`.
#[inline(always)]
unsafe fn b1_r0sss_f(l: &Launch, lid0: u32, mem: *mut u32, x1: u32, x2: u32, x3: u32) -> u32 {
	let mut live = R([vdupq_n_u32(u32::MAX); 2]);
	let mut res: u32 = 0;
	let t0: u32;
	if (((((x1).wrapping_shr((x2) as u32)) & (1u32))) != (0u32)) {
		t0 = ((mem as *const u8).wrapping_add((x3.wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	} else {
		t0 = 0u32;
	}
	res = t0;
	return res;
}

/// The group `l.group`'s threads, 8 at a time: `argv[j]` the address of argument `j`'s bytes (a buffer's address,
/// a value's bytes).
///
/// # Safety
///
/// `argv` holds the kernel's arguments, its buffers as large as it reads and writes; `l` is a 1-D group's launch.
pub unsafe fn slots_each_w8(argv: *const *const u8, l: &Launch) {
	let n = l.block[0] * l.block[1] * l.block[2];
	let mem: *mut u32 = (*argv.add(0) as *const *mut u32).read_unaligned();
	let args: &SlotsArgs = &(*argv.add(1) as *const SlotsArgs).read_unaligned();
	let __ukl_groups: *const u32 = (*argv.add(2) as *const *const u32).read_unaligned();
	let __ukl_groups_at: u32 = (*argv.add(3) as *const u32).read_unaligned();
	let mut t61: bool = !__ukl_groups.is_null();
	if t61 {
		let mut t62: bool = l.group[0] >= ((__ukl_groups as *const u8).wrapping_add((__ukl_groups_at as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		if !t62 {
			t62 = l.group[1] >= ((__ukl_groups as *const u8).wrapping_add((__ukl_groups_at.wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		}
		let mut t63: bool = t62;
		if !t63 {
			t63 = l.group[2] >= ((__ukl_groups as *const u8).wrapping_add((__ukl_groups_at.wrapping_add(2u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		}
		t61 = t63;
	}
	if t61 {
		return;
	}
	let mut lid0 = 0u32;
	while lid0 + 8 <= n {
		let mut live = R([vdupq_n_u32(u32::MAX); 2]);
		let gid0 = l.group[0] * l.block[0] + lid0;
		'chunk: {
			b0_r0r1g_f(l, lid0, mem, args);
		}
		lid0 += 8;
	}
	if lid0 < n {
		// Lanes part: the group's last threads, those under `n`.
		let t64: R<2> = R([vcltq_u32(vaddq_u32(vdupq_n_u32(lid0), vld1q_u32(LANE[0].as_ptr())), vdupq_n_u32(n)), vcltq_u32(vaddq_u32(vdupq_n_u32(lid0), vld1q_u32(LANE[1].as_ptr())), vdupq_n_u32(n))]);
		let mut live = t64;
		let gid0 = l.group[0] * l.block[0] + lid0;
		'chunk: {
			b0_r0r1g_p(l, lid0, live, mem, args);
		}
	}
}
