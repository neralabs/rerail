//! `slots_ret` at 8 lanes (2 NEON registers), written by rerail-ukl-vec's Rust `rs.rs` from its vector tape: do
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

/// `slots_ret_inner`.
#[inline(always)]
unsafe fn b0_r0r1g_p(l: &Launch, lid0: u32, k: R<2>, mem: *mut u32, args: &SlotsArgs) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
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
		x4 = b1_r0sss_p(l, lid0, live, mem, args.bits, 0u32, args.a);
		let t4: R<2> = R([vaddq_u32(vdupq_n_u32(x3), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(x3), vld1q_u32(LANE[1].as_ptr()))]);
		let t5 = R([vdupq_n_u32(x4); 2]);
		let t6: R<2> = R([vcltq_u32(t4[0], t5[0]), vcltq_u32(t4[1], t5[1])]);
		let t7: R<2> = R([vandq_u32(live[0], t6[0]), vandq_u32(live[1], t6[1])]);
		if any(&t7) {
			let t8 = Z2;
			let t9 = mem.add(x3.wrapping_add(((mem as *const u8).wrapping_add((args.a as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as usize);
			if all(&t7) {
				vst1q_u32(t9.add(0), t8[0]);
				vst1q_u32(t9.add(4), t8[1]);
			} else {
				let mut t10w = 0u32;
				let t10 = core::hint::black_box(&raw mut t10w);
				core::hint::select_unpredictable(vgetq_lane_u32::<0>(t7[0]) != 0, t9.add(0), t10).write(vgetq_lane_u32::<0>(t8[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<1>(t7[0]) != 0, t9.add(1), t10).write(vgetq_lane_u32::<1>(t8[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<2>(t7[0]) != 0, t9.add(2), t10).write(vgetq_lane_u32::<2>(t8[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<3>(t7[0]) != 0, t9.add(3), t10).write(vgetq_lane_u32::<3>(t8[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<0>(t7[1]) != 0, t9.add(4), t10).write(vgetq_lane_u32::<0>(t8[1]));
				core::hint::select_unpredictable(vgetq_lane_u32::<1>(t7[1]) != 0, t9.add(5), t10).write(vgetq_lane_u32::<1>(t8[1]));
				core::hint::select_unpredictable(vgetq_lane_u32::<2>(t7[1]) != 0, t9.add(6), t10).write(vgetq_lane_u32::<2>(t8[1]));
				core::hint::select_unpredictable(vgetq_lane_u32::<3>(t7[1]) != 0, t9.add(7), t10).write(vgetq_lane_u32::<3>(t8[1]));
			}
			live = R([vbicq_u32(live[0], t7[0]), vbicq_u32(live[1], t7[1])]);
		}
		if any(&live) {
			x3 = x3.wrapping_sub(x4);
		}
		if any(&live) {
			x5 = b1_r0sss_p(l, lid0, live, mem, args.bits, 1u32, args.b);
			let t11 = R([vdupq_n_u32(x5); 2]);
			let t12: R<2> = R([vcltq_u32(t4[0], t11[0]), vcltq_u32(t4[1], t11[1])]);
			let t13: R<2> = R([vandq_u32(live[0], t12[0]), vandq_u32(live[1], t12[1])]);
			if any(&t13) {
				let t14 = Z2;
				let t15 = mem.add(x3.wrapping_add(((mem as *const u8).wrapping_add((args.b as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as usize);
				if all(&t13) {
					vst1q_u32(t15.add(0), t14[0]);
					vst1q_u32(t15.add(4), t14[1]);
				} else {
					let mut t16w = 0u32;
					let t16 = core::hint::black_box(&raw mut t16w);
					core::hint::select_unpredictable(vgetq_lane_u32::<0>(t13[0]) != 0, t15.add(0), t16).write(vgetq_lane_u32::<0>(t14[0]));
					core::hint::select_unpredictable(vgetq_lane_u32::<1>(t13[0]) != 0, t15.add(1), t16).write(vgetq_lane_u32::<1>(t14[0]));
					core::hint::select_unpredictable(vgetq_lane_u32::<2>(t13[0]) != 0, t15.add(2), t16).write(vgetq_lane_u32::<2>(t14[0]));
					core::hint::select_unpredictable(vgetq_lane_u32::<3>(t13[0]) != 0, t15.add(3), t16).write(vgetq_lane_u32::<3>(t14[0]));
					core::hint::select_unpredictable(vgetq_lane_u32::<0>(t13[1]) != 0, t15.add(4), t16).write(vgetq_lane_u32::<0>(t14[1]));
					core::hint::select_unpredictable(vgetq_lane_u32::<1>(t13[1]) != 0, t15.add(5), t16).write(vgetq_lane_u32::<1>(t14[1]));
					core::hint::select_unpredictable(vgetq_lane_u32::<2>(t13[1]) != 0, t15.add(6), t16).write(vgetq_lane_u32::<2>(t14[1]));
					core::hint::select_unpredictable(vgetq_lane_u32::<3>(t13[1]) != 0, t15.add(7), t16).write(vgetq_lane_u32::<3>(t14[1]));
				}
				live = R([vbicq_u32(live[0], t13[0]), vbicq_u32(live[1], t13[1])]);
			}
			if any(&live) {
				x3 = x3.wrapping_sub(x5);
			}
		}
	}
}

/// `slots_ret_inner`.
#[inline(always)]
unsafe fn b0_r0r1g_f(l: &Launch, lid0: u32, mem: *mut u32, args: &SlotsArgs) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = R([vdupq_n_u32(u32::MAX); 2]);
	if ((gid0) as u64 + 7) < ((args.n) as u64) {
		x3 = gid0;
		x4 = b1_r0sss_f(l, lid0, mem, args.bits, 0u32, args.a);
		if (((x3) as u64 + 7) <= u32::MAX as u64 && ((x3) as u64) >= ((x4) as u64)) {
			x3 = x3.wrapping_sub(x4);
		} else if ((x3) as u64 + 7) < ((x4) as u64) {
			let t0 = Z2;
			let t1 = mem.add(x3.wrapping_add(((mem as *const u8).wrapping_add((args.a as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as usize);
			vst1q_u32(t1.add(0), t0[0]);
			vst1q_u32(t1.add(4), t0[1]);
			return;
		} else {
			// Lanes part: the chunk's lanes on both sides of the bound.
			let t2: R<2> = R([vaddq_u32(vdupq_n_u32(x3), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(x3), vld1q_u32(LANE[1].as_ptr()))]);
			let t3 = R([vdupq_n_u32(x4); 2]);
			let t4: R<2> = R([vcltq_u32(t2[0], t3[0]), vcltq_u32(t2[1], t3[1])]);
			let t5: R<2> = R([vandq_u32(live[0], t4[0]), vandq_u32(live[1], t4[1])]);
			if any(&t5) {
				let t6 = Z2;
				let t7 = mem.add(x3.wrapping_add(((mem as *const u8).wrapping_add((args.a as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as usize);
				if all(&t5) {
					vst1q_u32(t7.add(0), t6[0]);
					vst1q_u32(t7.add(4), t6[1]);
				} else {
					let mut t8w = 0u32;
					let t8 = core::hint::black_box(&raw mut t8w);
					core::hint::select_unpredictable(vgetq_lane_u32::<0>(t5[0]) != 0, t7.add(0), t8).write(vgetq_lane_u32::<0>(t6[0]));
					core::hint::select_unpredictable(vgetq_lane_u32::<1>(t5[0]) != 0, t7.add(1), t8).write(vgetq_lane_u32::<1>(t6[0]));
					core::hint::select_unpredictable(vgetq_lane_u32::<2>(t5[0]) != 0, t7.add(2), t8).write(vgetq_lane_u32::<2>(t6[0]));
					core::hint::select_unpredictable(vgetq_lane_u32::<3>(t5[0]) != 0, t7.add(3), t8).write(vgetq_lane_u32::<3>(t6[0]));
					core::hint::select_unpredictable(vgetq_lane_u32::<0>(t5[1]) != 0, t7.add(4), t8).write(vgetq_lane_u32::<0>(t6[1]));
					core::hint::select_unpredictable(vgetq_lane_u32::<1>(t5[1]) != 0, t7.add(5), t8).write(vgetq_lane_u32::<1>(t6[1]));
					core::hint::select_unpredictable(vgetq_lane_u32::<2>(t5[1]) != 0, t7.add(6), t8).write(vgetq_lane_u32::<2>(t6[1]));
					core::hint::select_unpredictable(vgetq_lane_u32::<3>(t5[1]) != 0, t7.add(7), t8).write(vgetq_lane_u32::<3>(t6[1]));
				}
				live = R([vbicq_u32(live[0], t5[0]), vbicq_u32(live[1], t5[1])]);
			}
			if any(&live) {
				x3 = x3.wrapping_sub(x4);
			}
		}
		if any(&live) {
			x5 = b1_r0sss_p(l, lid0, live, mem, args.bits, 1u32, args.b);
			let t9: R<2> = R([vaddq_u32(vdupq_n_u32(x3), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(x3), vld1q_u32(LANE[1].as_ptr()))]);
			let t10 = R([vdupq_n_u32(x5); 2]);
			let t11: R<2> = R([vcltq_u32(t9[0], t10[0]), vcltq_u32(t9[1], t10[1])]);
			let t12: R<2> = R([vandq_u32(live[0], t11[0]), vandq_u32(live[1], t11[1])]);
			if any(&t12) {
				let t13 = Z2;
				let t14 = mem.add(x3.wrapping_add(((mem as *const u8).wrapping_add((args.b as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as usize);
				if all(&t12) {
					vst1q_u32(t14.add(0), t13[0]);
					vst1q_u32(t14.add(4), t13[1]);
				} else {
					let mut t15w = 0u32;
					let t15 = core::hint::black_box(&raw mut t15w);
					core::hint::select_unpredictable(vgetq_lane_u32::<0>(t12[0]) != 0, t14.add(0), t15).write(vgetq_lane_u32::<0>(t13[0]));
					core::hint::select_unpredictable(vgetq_lane_u32::<1>(t12[0]) != 0, t14.add(1), t15).write(vgetq_lane_u32::<1>(t13[0]));
					core::hint::select_unpredictable(vgetq_lane_u32::<2>(t12[0]) != 0, t14.add(2), t15).write(vgetq_lane_u32::<2>(t13[0]));
					core::hint::select_unpredictable(vgetq_lane_u32::<3>(t12[0]) != 0, t14.add(3), t15).write(vgetq_lane_u32::<3>(t13[0]));
					core::hint::select_unpredictable(vgetq_lane_u32::<0>(t12[1]) != 0, t14.add(4), t15).write(vgetq_lane_u32::<0>(t13[1]));
					core::hint::select_unpredictable(vgetq_lane_u32::<1>(t12[1]) != 0, t14.add(5), t15).write(vgetq_lane_u32::<1>(t13[1]));
					core::hint::select_unpredictable(vgetq_lane_u32::<2>(t12[1]) != 0, t14.add(6), t15).write(vgetq_lane_u32::<2>(t13[1]));
					core::hint::select_unpredictable(vgetq_lane_u32::<3>(t12[1]) != 0, t14.add(7), t15).write(vgetq_lane_u32::<3>(t13[1]));
				}
				live = R([vbicq_u32(live[0], t12[0]), vbicq_u32(live[1], t12[1])]);
			}
			if any(&live) {
				x3 = x3.wrapping_sub(x5);
			}
		}
	} else if (((gid0) as u64 + 7) <= u32::MAX as u64 && ((gid0) as u64) >= ((args.n) as u64)) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t16: R<2> = R([vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[1].as_ptr()))]);
		let t17 = R([vdupq_n_u32(args.n); 2]);
		let t18: R<2> = R([vcgeq_u32(t16[0], t17[0]), vcgeq_u32(t16[1], t17[1])]);
		let t19: R<2> = R([vandq_u32(live[0], t18[0]), vandq_u32(live[1], t18[1])]);
		{
			live = R([vbicq_u32(live[0], t19[0]), vbicq_u32(live[1], t19[1])]);
		}
		if any(&live) {
			x3 = gid0;
			x4 = b1_r0sss_p(l, lid0, live, mem, args.bits, 0u32, args.a);
			let t20: R<2> = R([vaddq_u32(vdupq_n_u32(x3), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(x3), vld1q_u32(LANE[1].as_ptr()))]);
			let t21 = R([vdupq_n_u32(x4); 2]);
			let t22: R<2> = R([vcltq_u32(t20[0], t21[0]), vcltq_u32(t20[1], t21[1])]);
			let t23: R<2> = R([vandq_u32(live[0], t22[0]), vandq_u32(live[1], t22[1])]);
			if any(&t23) {
				let t24 = Z2;
				let t25 = mem.add(x3.wrapping_add(((mem as *const u8).wrapping_add((args.a as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as usize);
				if all(&t23) {
					vst1q_u32(t25.add(0), t24[0]);
					vst1q_u32(t25.add(4), t24[1]);
				} else {
					let mut t26w = 0u32;
					let t26 = core::hint::black_box(&raw mut t26w);
					core::hint::select_unpredictable(vgetq_lane_u32::<0>(t23[0]) != 0, t25.add(0), t26).write(vgetq_lane_u32::<0>(t24[0]));
					core::hint::select_unpredictable(vgetq_lane_u32::<1>(t23[0]) != 0, t25.add(1), t26).write(vgetq_lane_u32::<1>(t24[0]));
					core::hint::select_unpredictable(vgetq_lane_u32::<2>(t23[0]) != 0, t25.add(2), t26).write(vgetq_lane_u32::<2>(t24[0]));
					core::hint::select_unpredictable(vgetq_lane_u32::<3>(t23[0]) != 0, t25.add(3), t26).write(vgetq_lane_u32::<3>(t24[0]));
					core::hint::select_unpredictable(vgetq_lane_u32::<0>(t23[1]) != 0, t25.add(4), t26).write(vgetq_lane_u32::<0>(t24[1]));
					core::hint::select_unpredictable(vgetq_lane_u32::<1>(t23[1]) != 0, t25.add(5), t26).write(vgetq_lane_u32::<1>(t24[1]));
					core::hint::select_unpredictable(vgetq_lane_u32::<2>(t23[1]) != 0, t25.add(6), t26).write(vgetq_lane_u32::<2>(t24[1]));
					core::hint::select_unpredictable(vgetq_lane_u32::<3>(t23[1]) != 0, t25.add(7), t26).write(vgetq_lane_u32::<3>(t24[1]));
				}
				live = R([vbicq_u32(live[0], t23[0]), vbicq_u32(live[1], t23[1])]);
			}
			if any(&live) {
				x3 = x3.wrapping_sub(x4);
			}
			if any(&live) {
				x5 = b1_r0sss_p(l, lid0, live, mem, args.bits, 1u32, args.b);
				let t27 = R([vdupq_n_u32(x5); 2]);
				let t28: R<2> = R([vcltq_u32(t20[0], t27[0]), vcltq_u32(t20[1], t27[1])]);
				let t29: R<2> = R([vandq_u32(live[0], t28[0]), vandq_u32(live[1], t28[1])]);
				if any(&t29) {
					let t30 = Z2;
					let t31 = mem.add(x3.wrapping_add(((mem as *const u8).wrapping_add((args.b as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as usize);
					if all(&t29) {
						vst1q_u32(t31.add(0), t30[0]);
						vst1q_u32(t31.add(4), t30[1]);
					} else {
						let mut t32w = 0u32;
						let t32 = core::hint::black_box(&raw mut t32w);
						core::hint::select_unpredictable(vgetq_lane_u32::<0>(t29[0]) != 0, t31.add(0), t32).write(vgetq_lane_u32::<0>(t30[0]));
						core::hint::select_unpredictable(vgetq_lane_u32::<1>(t29[0]) != 0, t31.add(1), t32).write(vgetq_lane_u32::<1>(t30[0]));
						core::hint::select_unpredictable(vgetq_lane_u32::<2>(t29[0]) != 0, t31.add(2), t32).write(vgetq_lane_u32::<2>(t30[0]));
						core::hint::select_unpredictable(vgetq_lane_u32::<3>(t29[0]) != 0, t31.add(3), t32).write(vgetq_lane_u32::<3>(t30[0]));
						core::hint::select_unpredictable(vgetq_lane_u32::<0>(t29[1]) != 0, t31.add(4), t32).write(vgetq_lane_u32::<0>(t30[1]));
						core::hint::select_unpredictable(vgetq_lane_u32::<1>(t29[1]) != 0, t31.add(5), t32).write(vgetq_lane_u32::<1>(t30[1]));
						core::hint::select_unpredictable(vgetq_lane_u32::<2>(t29[1]) != 0, t31.add(6), t32).write(vgetq_lane_u32::<2>(t30[1]));
						core::hint::select_unpredictable(vgetq_lane_u32::<3>(t29[1]) != 0, t31.add(7), t32).write(vgetq_lane_u32::<3>(t30[1]));
					}
					live = R([vbicq_u32(live[0], t29[0]), vbicq_u32(live[1], t29[1])]);
				}
				if any(&live) {
					x3 = x3.wrapping_sub(x5);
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
pub unsafe fn slots_ret_w8(argv: *const *const u8, l: &Launch) {
	let n = l.block[0] * l.block[1] * l.block[2];
	let mem: *mut u32 = (*argv.add(0) as *const *mut u32).read_unaligned();
	let args: &SlotsArgs = &(*argv.add(1) as *const SlotsArgs).read_unaligned();
	let __ukl_groups: *const u32 = (*argv.add(2) as *const *const u32).read_unaligned();
	let __ukl_groups_at: u32 = (*argv.add(3) as *const u32).read_unaligned();
	let mut t59: bool = !__ukl_groups.is_null();
	if t59 {
		let mut t60: bool = l.group[0] >= ((__ukl_groups as *const u8).wrapping_add((__ukl_groups_at as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		if !t60 {
			t60 = l.group[1] >= ((__ukl_groups as *const u8).wrapping_add((__ukl_groups_at.wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		}
		let mut t61: bool = t60;
		if !t61 {
			t61 = l.group[2] >= ((__ukl_groups as *const u8).wrapping_add((__ukl_groups_at.wrapping_add(2u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		}
		t59 = t61;
	}
	if t59 {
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
		let t62: R<2> = R([vcltq_u32(vaddq_u32(vdupq_n_u32(lid0), vld1q_u32(LANE[0].as_ptr())), vdupq_n_u32(n)), vcltq_u32(vaddq_u32(vdupq_n_u32(lid0), vld1q_u32(LANE[1].as_ptr())), vdupq_n_u32(n))]);
		let mut live = t62;
		let gid0 = l.group[0] * l.block[0] + lid0;
		'chunk: {
			b0_r0r1g_p(l, lid0, live, mem, args);
		}
	}
}
