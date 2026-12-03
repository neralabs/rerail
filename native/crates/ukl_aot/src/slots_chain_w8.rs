//! `slots_chain` at 8 lanes (2 NEON registers), written by rerail-ukl-vec's Rust `rs.rs` from its vector tape: do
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

/// `slots_chain_inner`.
#[inline(always)]
unsafe fn b0_r0r1g_p(l: &Launch, lid0: u32, k: R<2>, mem: *mut u32, args: &SlotsArgs) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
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
		x4 = 0u32;
		let t4 = b1_r0sss_p(l, lid0, live, mem, args.bits, 0u32, args.a);
		x5 = x4.wrapping_add(t4);
		let t5 = b1_r0sss_p(l, lid0, live, mem, args.bits, 1u32, args.b);
		x6 = x5.wrapping_add(t5);
		let t6: R<2> = R([vaddq_u32(vdupq_n_u32(x3), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(x3), vld1q_u32(LANE[1].as_ptr()))]);
		let t7 = R([vdupq_n_u32(x5); 2]);
		let t8: R<2> = R([vcltq_u32(t6[0], t7[0]), vcltq_u32(t6[1], t7[1])]);
		let t9: R<2> = R([vandq_u32(live[0], t8[0]), vandq_u32(live[1], t8[1])]);
		{
			let t10 = Z2;
			let t11 = mem.add(x3.wrapping_sub(x4).wrapping_add(((mem as *const u8).wrapping_add((args.a as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as usize);
			if all(&t9) {
				vst1q_u32(t11.add(0), t10[0]);
				vst1q_u32(t11.add(4), t10[1]);
			} else {
				let mut t12w = 0u32;
				let t12 = core::hint::black_box(&raw mut t12w);
				core::hint::select_unpredictable(vgetq_lane_u32::<0>(t9[0]) != 0, t11.add(0), t12).write(vgetq_lane_u32::<0>(t10[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<1>(t9[0]) != 0, t11.add(1), t12).write(vgetq_lane_u32::<1>(t10[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<2>(t9[0]) != 0, t11.add(2), t12).write(vgetq_lane_u32::<2>(t10[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<3>(t9[0]) != 0, t11.add(3), t12).write(vgetq_lane_u32::<3>(t10[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<0>(t9[1]) != 0, t11.add(4), t12).write(vgetq_lane_u32::<0>(t10[1]));
				core::hint::select_unpredictable(vgetq_lane_u32::<1>(t9[1]) != 0, t11.add(5), t12).write(vgetq_lane_u32::<1>(t10[1]));
				core::hint::select_unpredictable(vgetq_lane_u32::<2>(t9[1]) != 0, t11.add(6), t12).write(vgetq_lane_u32::<2>(t10[1]));
				core::hint::select_unpredictable(vgetq_lane_u32::<3>(t9[1]) != 0, t11.add(7), t12).write(vgetq_lane_u32::<3>(t10[1]));
			}
		}
		let t13: R<2> = R([vbicq_u32(live[0], t8[0]), vbicq_u32(live[1], t8[1])]);
		{
			let t14 = R([vdupq_n_u32(x6); 2]);
			let t15: R<2> = R([vcltq_u32(t6[0], t14[0]), vcltq_u32(t6[1], t14[1])]);
			let t16: R<2> = R([vandq_u32(t13[0], t15[0]), vandq_u32(t13[1], t15[1])]);
			{
				let t17 = Z2;
				let t18 = mem.add(x3.wrapping_sub(x5).wrapping_add(((mem as *const u8).wrapping_add((args.b as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as usize);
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
	}
}

/// `slots_chain_inner`.
#[inline(always)]
unsafe fn b0_r0r1g_f(l: &Launch, lid0: u32, mem: *mut u32, args: &SlotsArgs) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut live = R([vdupq_n_u32(u32::MAX); 2]);
	if ((gid0) as u64 + 7) < ((args.n) as u64) {
		x3 = gid0;
		x4 = 0u32;
		let t0 = b1_r0sss_f(l, lid0, mem, args.bits, 0u32, args.a);
		x5 = x4.wrapping_add(t0);
		let t1 = b1_r0sss_f(l, lid0, mem, args.bits, 1u32, args.b);
		x6 = x5.wrapping_add(t1);
		if (((x3) as u64 + 7) <= u32::MAX as u64 && ((x3) as u64) >= ((x5) as u64)) {
			let t2: R<2> = R([vaddq_u32(vdupq_n_u32(x3), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(x3), vld1q_u32(LANE[1].as_ptr()))]);
			let t3 = R([vdupq_n_u32(x6); 2]);
			let t4: R<2> = R([vcltq_u32(t2[0], t3[0]), vcltq_u32(t2[1], t3[1])]);
			{
				let t5 = Z2;
				let t6 = mem.add(x3.wrapping_sub(x5).wrapping_add(((mem as *const u8).wrapping_add((args.b as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as usize);
				if all(&t4) {
					vst1q_u32(t6.add(0), t5[0]);
					vst1q_u32(t6.add(4), t5[1]);
				} else {
					let mut t7w = 0u32;
					let t7 = core::hint::black_box(&raw mut t7w);
					core::hint::select_unpredictable(vgetq_lane_u32::<0>(t4[0]) != 0, t6.add(0), t7).write(vgetq_lane_u32::<0>(t5[0]));
					core::hint::select_unpredictable(vgetq_lane_u32::<1>(t4[0]) != 0, t6.add(1), t7).write(vgetq_lane_u32::<1>(t5[0]));
					core::hint::select_unpredictable(vgetq_lane_u32::<2>(t4[0]) != 0, t6.add(2), t7).write(vgetq_lane_u32::<2>(t5[0]));
					core::hint::select_unpredictable(vgetq_lane_u32::<3>(t4[0]) != 0, t6.add(3), t7).write(vgetq_lane_u32::<3>(t5[0]));
					core::hint::select_unpredictable(vgetq_lane_u32::<0>(t4[1]) != 0, t6.add(4), t7).write(vgetq_lane_u32::<0>(t5[1]));
					core::hint::select_unpredictable(vgetq_lane_u32::<1>(t4[1]) != 0, t6.add(5), t7).write(vgetq_lane_u32::<1>(t5[1]));
					core::hint::select_unpredictable(vgetq_lane_u32::<2>(t4[1]) != 0, t6.add(6), t7).write(vgetq_lane_u32::<2>(t5[1]));
					core::hint::select_unpredictable(vgetq_lane_u32::<3>(t4[1]) != 0, t6.add(7), t7).write(vgetq_lane_u32::<3>(t5[1]));
				}
			}
		} else if ((x3) as u64 + 7) < ((x5) as u64) {
			let t8 = Z2;
			let t9 = mem.add(x3.wrapping_sub(x4).wrapping_add(((mem as *const u8).wrapping_add((args.a as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as usize);
			vst1q_u32(t9.add(0), t8[0]);
			vst1q_u32(t9.add(4), t8[1]);
		} else {
			// Lanes part: the chunk's lanes on both sides of the bound.
			let t10: R<2> = R([vaddq_u32(vdupq_n_u32(x3), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(x3), vld1q_u32(LANE[1].as_ptr()))]);
			let t11 = R([vdupq_n_u32(x5); 2]);
			let t12: R<2> = R([vcltq_u32(t10[0], t11[0]), vcltq_u32(t10[1], t11[1])]);
			let t13: R<2> = R([vandq_u32(live[0], t12[0]), vandq_u32(live[1], t12[1])]);
			{
				let t14 = Z2;
				let t15 = mem.add(x3.wrapping_sub(x4).wrapping_add(((mem as *const u8).wrapping_add((args.a as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as usize);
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
			}
			let t17: R<2> = R([vbicq_u32(live[0], t12[0]), vbicq_u32(live[1], t12[1])]);
			{
				let t18 = R([vdupq_n_u32(x6); 2]);
				let t19: R<2> = R([vcltq_u32(t10[0], t18[0]), vcltq_u32(t10[1], t18[1])]);
				let t20: R<2> = R([vandq_u32(t17[0], t19[0]), vandq_u32(t17[1], t19[1])]);
				{
					let t21 = Z2;
					let t22 = mem.add(x3.wrapping_sub(x5).wrapping_add(((mem as *const u8).wrapping_add((args.b as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as usize);
					if all(&t20) {
						vst1q_u32(t22.add(0), t21[0]);
						vst1q_u32(t22.add(4), t21[1]);
					} else {
						let mut t23w = 0u32;
						let t23 = core::hint::black_box(&raw mut t23w);
						core::hint::select_unpredictable(vgetq_lane_u32::<0>(t20[0]) != 0, t22.add(0), t23).write(vgetq_lane_u32::<0>(t21[0]));
						core::hint::select_unpredictable(vgetq_lane_u32::<1>(t20[0]) != 0, t22.add(1), t23).write(vgetq_lane_u32::<1>(t21[0]));
						core::hint::select_unpredictable(vgetq_lane_u32::<2>(t20[0]) != 0, t22.add(2), t23).write(vgetq_lane_u32::<2>(t21[0]));
						core::hint::select_unpredictable(vgetq_lane_u32::<3>(t20[0]) != 0, t22.add(3), t23).write(vgetq_lane_u32::<3>(t21[0]));
						core::hint::select_unpredictable(vgetq_lane_u32::<0>(t20[1]) != 0, t22.add(4), t23).write(vgetq_lane_u32::<0>(t21[1]));
						core::hint::select_unpredictable(vgetq_lane_u32::<1>(t20[1]) != 0, t22.add(5), t23).write(vgetq_lane_u32::<1>(t21[1]));
						core::hint::select_unpredictable(vgetq_lane_u32::<2>(t20[1]) != 0, t22.add(6), t23).write(vgetq_lane_u32::<2>(t21[1]));
						core::hint::select_unpredictable(vgetq_lane_u32::<3>(t20[1]) != 0, t22.add(7), t23).write(vgetq_lane_u32::<3>(t21[1]));
					}
				}
			}
		}
	} else if (((gid0) as u64 + 7) <= u32::MAX as u64 && ((gid0) as u64) >= ((args.n) as u64)) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t24: R<2> = R([vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[1].as_ptr()))]);
		let t25 = R([vdupq_n_u32(args.n); 2]);
		let t26: R<2> = R([vcgeq_u32(t24[0], t25[0]), vcgeq_u32(t24[1], t25[1])]);
		let t27: R<2> = R([vandq_u32(live[0], t26[0]), vandq_u32(live[1], t26[1])]);
		{
			live = R([vbicq_u32(live[0], t27[0]), vbicq_u32(live[1], t27[1])]);
		}
		if any(&live) {
			x3 = gid0;
			x4 = 0u32;
			let t28 = b1_r0sss_p(l, lid0, live, mem, args.bits, 0u32, args.a);
			x5 = x4.wrapping_add(t28);
			let t29 = b1_r0sss_p(l, lid0, live, mem, args.bits, 1u32, args.b);
			x6 = x5.wrapping_add(t29);
			let t30: R<2> = R([vaddq_u32(vdupq_n_u32(x3), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(x3), vld1q_u32(LANE[1].as_ptr()))]);
			let t31 = R([vdupq_n_u32(x5); 2]);
			let t32: R<2> = R([vcltq_u32(t30[0], t31[0]), vcltq_u32(t30[1], t31[1])]);
			let t33: R<2> = R([vandq_u32(live[0], t32[0]), vandq_u32(live[1], t32[1])]);
			{
				let t34 = Z2;
				let t35 = mem.add(x3.wrapping_sub(x4).wrapping_add(((mem as *const u8).wrapping_add((args.a as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as usize);
				if all(&t33) {
					vst1q_u32(t35.add(0), t34[0]);
					vst1q_u32(t35.add(4), t34[1]);
				} else {
					let mut t36w = 0u32;
					let t36 = core::hint::black_box(&raw mut t36w);
					core::hint::select_unpredictable(vgetq_lane_u32::<0>(t33[0]) != 0, t35.add(0), t36).write(vgetq_lane_u32::<0>(t34[0]));
					core::hint::select_unpredictable(vgetq_lane_u32::<1>(t33[0]) != 0, t35.add(1), t36).write(vgetq_lane_u32::<1>(t34[0]));
					core::hint::select_unpredictable(vgetq_lane_u32::<2>(t33[0]) != 0, t35.add(2), t36).write(vgetq_lane_u32::<2>(t34[0]));
					core::hint::select_unpredictable(vgetq_lane_u32::<3>(t33[0]) != 0, t35.add(3), t36).write(vgetq_lane_u32::<3>(t34[0]));
					core::hint::select_unpredictable(vgetq_lane_u32::<0>(t33[1]) != 0, t35.add(4), t36).write(vgetq_lane_u32::<0>(t34[1]));
					core::hint::select_unpredictable(vgetq_lane_u32::<1>(t33[1]) != 0, t35.add(5), t36).write(vgetq_lane_u32::<1>(t34[1]));
					core::hint::select_unpredictable(vgetq_lane_u32::<2>(t33[1]) != 0, t35.add(6), t36).write(vgetq_lane_u32::<2>(t34[1]));
					core::hint::select_unpredictable(vgetq_lane_u32::<3>(t33[1]) != 0, t35.add(7), t36).write(vgetq_lane_u32::<3>(t34[1]));
				}
			}
			let t37: R<2> = R([vbicq_u32(live[0], t32[0]), vbicq_u32(live[1], t32[1])]);
			{
				let t38 = R([vdupq_n_u32(x6); 2]);
				let t39: R<2> = R([vcltq_u32(t30[0], t38[0]), vcltq_u32(t30[1], t38[1])]);
				let t40: R<2> = R([vandq_u32(t37[0], t39[0]), vandq_u32(t37[1], t39[1])]);
				{
					let t41 = Z2;
					let t42 = mem.add(x3.wrapping_sub(x5).wrapping_add(((mem as *const u8).wrapping_add((args.b as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as usize);
					if all(&t40) {
						vst1q_u32(t42.add(0), t41[0]);
						vst1q_u32(t42.add(4), t41[1]);
					} else {
						let mut t43w = 0u32;
						let t43 = core::hint::black_box(&raw mut t43w);
						core::hint::select_unpredictable(vgetq_lane_u32::<0>(t40[0]) != 0, t42.add(0), t43).write(vgetq_lane_u32::<0>(t41[0]));
						core::hint::select_unpredictable(vgetq_lane_u32::<1>(t40[0]) != 0, t42.add(1), t43).write(vgetq_lane_u32::<1>(t41[0]));
						core::hint::select_unpredictable(vgetq_lane_u32::<2>(t40[0]) != 0, t42.add(2), t43).write(vgetq_lane_u32::<2>(t41[0]));
						core::hint::select_unpredictable(vgetq_lane_u32::<3>(t40[0]) != 0, t42.add(3), t43).write(vgetq_lane_u32::<3>(t41[0]));
						core::hint::select_unpredictable(vgetq_lane_u32::<0>(t40[1]) != 0, t42.add(4), t43).write(vgetq_lane_u32::<0>(t41[1]));
						core::hint::select_unpredictable(vgetq_lane_u32::<1>(t40[1]) != 0, t42.add(5), t43).write(vgetq_lane_u32::<1>(t41[1]));
						core::hint::select_unpredictable(vgetq_lane_u32::<2>(t40[1]) != 0, t42.add(6), t43).write(vgetq_lane_u32::<2>(t41[1]));
						core::hint::select_unpredictable(vgetq_lane_u32::<3>(t40[1]) != 0, t42.add(7), t43).write(vgetq_lane_u32::<3>(t41[1]));
					}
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
pub unsafe fn slots_chain_w8(argv: *const *const u8, l: &Launch) {
	let n = l.block[0] * l.block[1] * l.block[2];
	let mem: *mut u32 = (*argv.add(0) as *const *mut u32).read_unaligned();
	let args: &SlotsArgs = &(*argv.add(1) as *const SlotsArgs).read_unaligned();
	let __ukl_groups: *const u32 = (*argv.add(2) as *const *const u32).read_unaligned();
	let __ukl_groups_at: u32 = (*argv.add(3) as *const u32).read_unaligned();
	let mut t67: bool = !__ukl_groups.is_null();
	if t67 {
		let mut t68: bool = l.group[0] >= ((__ukl_groups as *const u8).wrapping_add((__ukl_groups_at as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		if !t68 {
			t68 = l.group[1] >= ((__ukl_groups as *const u8).wrapping_add((__ukl_groups_at.wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		}
		let mut t69: bool = t68;
		if !t69 {
			t69 = l.group[2] >= ((__ukl_groups as *const u8).wrapping_add((__ukl_groups_at.wrapping_add(2u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		}
		t67 = t69;
	}
	if t67 {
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
		let t70: R<2> = R([vcltq_u32(vaddq_u32(vdupq_n_u32(lid0), vld1q_u32(LANE[0].as_ptr())), vdupq_n_u32(n)), vcltq_u32(vaddq_u32(vdupq_n_u32(lid0), vld1q_u32(LANE[1].as_ptr())), vdupq_n_u32(n))]);
		let mut live = t70;
		let gid0 = l.group[0] * l.block[0] + lid0;
		'chunk: {
			b0_r0r1g_p(l, lid0, live, mem, args);
		}
	}
}
