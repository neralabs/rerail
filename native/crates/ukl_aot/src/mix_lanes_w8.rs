//! `mix_lanes` at 8 lanes (2 NEON registers), written by rerail-ukl-vec's Rust `rs.rs` from its vector tape: do
//! not edit; `UKL_RS_WRITE=1 cargo test -p rerail-ukl-vec _kernels_rust_is` writes it again.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;

/// `MixArgs`, as C lays it out.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MixArgs {
	pub n: u32,
	pub rounds: u32,
	pub pad1: u32,
	pub pad2: u32,
}
const _: () = assert!(size_of::<MixArgs>() == 16 && core::mem::offset_of!(MixArgs, n) == 0 && core::mem::offset_of!(MixArgs, rounds) == 4 && core::mem::offset_of!(MixArgs, pad1) == 8 && core::mem::offset_of!(MixArgs, pad2) == 12);

/// `mix_lanes_inner`.
#[inline(always)]
unsafe fn b0_r0r1r2g_p(l: &Launch, lid0: u32, k: R<2>, in_: *mut u32, out: *mut u32, args: &MixArgs) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = args.n;
    let a1: u32 = args.rounds;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let [mut x4, mut x5, mut x6] = [Z2; 3];
	let mut live = k;
	if !any(&live) { return; }
	let t0: R<2> = R([vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[1].as_ptr()))]);
	let t1 = R([vdupq_n_u32(a0); 2]);
	let t2: R<2> = R([vcgeq_u32(t0[0], t1[0]), vcgeq_u32(t0[1], t1[1])]);
	let t3: R<2> = R([vandq_u32(live[0], t2[0]), vandq_u32(live[1], t2[1])]);
	{
		live = R([vbicq_u32(live[0], t3[0]), vbicq_u32(live[1], t3[1])]);
	}
	if any(&live) {
		let mut t4: R<2>;
		if all(&live) {
			let t5 = in_.add(gid0 as usize);
			t4 = R([vld1q_u32(t5.add(0)), vld1q_u32(t5.add(4))]);
		} else {
			let t6 = vdupq_n_u32(maxv_on(&live, &t0));
			let t7: R<2> = R([vbslq_u32(live[0], t0[0], t6), vbslq_u32(live[1], t0[1], t6)]);
			let t8 = in_ as *const u32;
			let mut t9 = Z2;
			t9[0] = vld1q_lane_u32::<0>(t8.add(vgetq_lane_u32::<0>(t7[0]) as usize), t9[0]);
			t9[0] = vld1q_lane_u32::<1>(t8.add(vgetq_lane_u32::<1>(t7[0]) as usize), t9[0]);
			t9[0] = vld1q_lane_u32::<2>(t8.add(vgetq_lane_u32::<2>(t7[0]) as usize), t9[0]);
			t9[0] = vld1q_lane_u32::<3>(t8.add(vgetq_lane_u32::<3>(t7[0]) as usize), t9[0]);
			t9[1] = vld1q_lane_u32::<0>(t8.add(vgetq_lane_u32::<0>(t7[1]) as usize), t9[1]);
			t9[1] = vld1q_lane_u32::<1>(t8.add(vgetq_lane_u32::<1>(t7[1]) as usize), t9[1]);
			t9[1] = vld1q_lane_u32::<2>(t8.add(vgetq_lane_u32::<2>(t7[1]) as usize), t9[1]);
			t9[1] = vld1q_lane_u32::<3>(t8.add(vgetq_lane_u32::<3>(t7[1]) as usize), t9[1]);
			t4 = t9;
		}
		x4 = t4;
		let t10 = R([vdupq_n_u32(1u32); 2]);
		let t11: R<2> = R([vandq_u32(x4[0], t10[0]), vandq_u32(x4[1], t10[1])]);
		let t12: R<2> = R([vtstq_u32(t11[0], t11[0]), vtstq_u32(t11[1], t11[1])]);
		let t13: R<2> = R([vandq_u32(live[0], t12[0]), vandq_u32(live[1], t12[1])]);
		{
			let t14 = R([vdupq_n_u32(3u32); 2]);
			let t15: R<2> = R([vmulq_u32(x4[0], t14[0]), vmulq_u32(x4[1], t14[1])]);
			let t16: R<2> = R([vaddq_u32(t15[0], t10[0]), vaddq_u32(t15[1], t10[1])]);
			x5 = R([vbslq_u32(t13[0], t16[0], x5[0]), vbslq_u32(t13[1], t16[1], x5[1])]);
		}
		let t17: R<2> = R([vbicq_u32(live[0], t12[0]), vbicq_u32(live[1], t12[1])]);
		{
			let t18: R<2> = R([vshlq_u32(x4[0], vnegq_s32(vdupq_n_s32((1u32 & 31) as i32))), vshlq_u32(x4[1], vnegq_s32(vdupq_n_s32((1u32 & 31) as i32)))]);
			x5 = R([vbslq_u32(t17[0], t18[0], x5[0]), vbslq_u32(t17[1], t18[1], x5[1])]);
		}
		let t19 = R([vdupq_n_u32(4026531840u32); 2]);
		let t20: R<2> = R([vcltq_u32(x4[0], t19[0]), vcltq_u32(x4[1], t19[1])]);
		let t21: R<2> = R([vandq_u32(live[0], t20[0]), vandq_u32(live[1], t20[1])]);
		{
			let t22: R<2> = R([vaddq_u32(x5[0], x4[0]), vaddq_u32(x5[1], x4[1])]);
			x5 = R([vbslq_u32(t21[0], t22[0], x5[0]), vbslq_u32(t21[1], t22[1], x5[1])]);
		}
		let t23 = Z2;
		let t24: R<2> = R([vceqq_u32(x4[0], t23[0]), vceqq_u32(x4[1], t23[1])]);
		let t25: R<2> = R([vandq_u32(live[0], t24[0]), vandq_u32(live[1], t24[1])]);
		{
			let t26 = R([vdupq_n_u32(57005u32); 2]);
			x5 = R([vbslq_u32(t25[0], t26[0], x5[0]), vbslq_u32(t25[1], t26[1], x5[1])]);
		}
		let t27: R<2> = R([vbicq_u32(live[0], t24[0]), vbicq_u32(live[1], t24[1])]);
		{
			let t28 = R([vdupq_n_u32(7u32); 2]);
			let t29: R<2> = R([veorq_u32(x5[0], t28[0]), veorq_u32(x5[1], t28[1])]);
			x5 = R([vbslq_u32(t27[0], t29[0], x5[0]), vbslq_u32(t27[1], t29[1], x5[1])]);
		}
		x6 = t23;
		x7 = 0u32;
		x8 = 0u32;
		let mut t30 = live;
		loop {
			// Lanes part: each its own rounds.
			let t31 = R([vdupq_n_u32(15u32); 2]);
			let t32: R<2> = R([vandq_u32(x4[0], t31[0]), vandq_u32(x4[1], t31[1])]);
			let t33 = R([vdupq_n_u32(x8); 2]);
			let t34: R<2> = R([vcltq_u32(t33[0], t32[0]), vcltq_u32(t33[1], t32[1])]);
			t30 = R([vandq_u32(t30[0], t34[0]), vandq_u32(t30[1], t34[1])]);
			if !any(&t30) { break; }
			let t35 = bits(&t30);
			if t35.count_ones() <= 2 {
				let mut t36 = t35;
				while t36 != 0 {
					let j = t36.trailing_zeros() as usize;
					t36 &= t36 - 1;
					let t37 = words2(x4);
					let mut x4_j: u32 = t37[j];
					let t38 = words2(x5);
					let mut x5_j: u32 = t38[j];
					let t39 = words2(x6);
					let mut x6_j: u32 = t39[j];
					let mut x8_j: u32 = x8;
					loop {
						if !(x8_j < (x4_j & 15u32)) { break; }
						x6_j = x6_j.wrapping_add(x8_j.wrapping_mul(x5_j));
						let t40 = x8_j;
						x8_j = x8_j.wrapping_add(1u32);
					}
					let mut t41 = words2(x6);
					t41[j] = x6_j as u32;
					x6 = regs2(t41);
				}
				break;
			}
			let t42 = R([vdupq_n_u32(x8); 2]);
			let t43: R<2> = R([vmulq_u32(t42[0], x5[0]), vmulq_u32(t42[1], x5[1])]);
			let t44: R<2> = R([vaddq_u32(x6[0], t43[0]), vaddq_u32(x6[1], t43[1])]);
			x6 = R([vbslq_u32(t30[0], t44[0], x6[0]), vbslq_u32(t30[1], t44[1], x6[1])]);
			let t45: R<2> = R([vandq_u32(t30[0], live[0]), vandq_u32(t30[1], live[1])]);
			let t46 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		loop {
			// Rounds of one condition: every lane goes on.
			if !(x7 < a1) { break; }
			let t47 = R([vdupq_n_u32(31u32); 2]);
			let t48: R<2> = R([vmulq_u32(x6[0], t47[0]), vmulq_u32(x6[1], t47[1])]);
			let t49 = R([vdupq_n_u32(x7); 2]);
			x6 = R([vaddq_u32(t48[0], t49[0]), vaddq_u32(t48[1], t49[1])]);
			let t50 = x7;
			x7 = x7.wrapping_add(1u32);
		}
		let t51: R<2> = R([vaddq_u32(x5[0], x6[0]), vaddq_u32(x5[1], x6[1])]);
		let t52 = out.add(gid0 as usize);
		if all(&live) {
			vst1q_u32(t52.add(0), t51[0]);
			vst1q_u32(t52.add(4), t51[1]);
		} else {
			let mut t53w = 0u32;
			let t53 = core::hint::black_box(&raw mut t53w);
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[0]) != 0, t52.add(0), t53).write(vgetq_lane_u32::<0>(t51[0]));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[0]) != 0, t52.add(1), t53).write(vgetq_lane_u32::<1>(t51[0]));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[0]) != 0, t52.add(2), t53).write(vgetq_lane_u32::<2>(t51[0]));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[0]) != 0, t52.add(3), t53).write(vgetq_lane_u32::<3>(t51[0]));
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[1]) != 0, t52.add(4), t53).write(vgetq_lane_u32::<0>(t51[1]));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[1]) != 0, t52.add(5), t53).write(vgetq_lane_u32::<1>(t51[1]));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[1]) != 0, t52.add(6), t53).write(vgetq_lane_u32::<2>(t51[1]));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[1]) != 0, t52.add(7), t53).write(vgetq_lane_u32::<3>(t51[1]));
		}
	}
}

/// `mix_lanes_inner`.
#[inline(always)]
unsafe fn b0_r0r1r2g_f(l: &Launch, lid0: u32, in_: *mut u32, out: *mut u32, args: &MixArgs) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = args.n;
    let a1: u32 = args.rounds;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let [mut x4, mut x5, mut x6] = [Z2; 3];
	let mut live = R([vdupq_n_u32(u32::MAX); 2]);
	if ((gid0) as u64 + 7) < ((a0) as u64) {
		let t0 = in_.add(gid0 as usize);
		x4 = R([vld1q_u32(t0.add(0)), vld1q_u32(t0.add(4))]);
		let t1 = R([vdupq_n_u32(1u32); 2]);
		let t2: R<2> = R([vandq_u32(x4[0], t1[0]), vandq_u32(x4[1], t1[1])]);
		let t3: R<2> = R([vtstq_u32(t2[0], t2[0]), vtstq_u32(t2[1], t2[1])]);
		{
			let t4 = R([vdupq_n_u32(3u32); 2]);
			let t5: R<2> = R([vmulq_u32(x4[0], t4[0]), vmulq_u32(x4[1], t4[1])]);
			let t6: R<2> = R([vaddq_u32(t5[0], t1[0]), vaddq_u32(t5[1], t1[1])]);
			x5 = R([vbslq_u32(t3[0], t6[0], x5[0]), vbslq_u32(t3[1], t6[1], x5[1])]);
		}
		let t7: R<2> = R([vmvnq_u32(t3[0]), vmvnq_u32(t3[1])]);
		{
			let t8: R<2> = R([vshlq_u32(x4[0], vnegq_s32(vdupq_n_s32((1u32 & 31) as i32))), vshlq_u32(x4[1], vnegq_s32(vdupq_n_s32((1u32 & 31) as i32)))]);
			x5 = R([vbslq_u32(t7[0], t8[0], x5[0]), vbslq_u32(t7[1], t8[1], x5[1])]);
		}
		let t9 = R([vdupq_n_u32(4026531840u32); 2]);
		let t10: R<2> = R([vcltq_u32(x4[0], t9[0]), vcltq_u32(x4[1], t9[1])]);
		if all(&t10) {
			x5 = R([vaddq_u32(x5[0], x4[0]), vaddq_u32(x5[1], x4[1])]);
		} else {
			// Lanes part: the chunk's lanes go both ways.
			let t11: R<2> = R([vandq_u32(live[0], t10[0]), vandq_u32(live[1], t10[1])]);
			{
				let t12: R<2> = R([vaddq_u32(x5[0], x4[0]), vaddq_u32(x5[1], x4[1])]);
				x5 = R([vbslq_u32(t11[0], t12[0], x5[0]), vbslq_u32(t11[1], t12[1], x5[1])]);
			}
		}
		let t13 = Z2;
		let t14: R<2> = R([vceqq_u32(x4[0], t13[0]), vceqq_u32(x4[1], t13[1])]);
		if !any(&t14) {
			let t15 = R([vdupq_n_u32(7u32); 2]);
			x5 = R([veorq_u32(x5[0], t15[0]), veorq_u32(x5[1], t15[1])]);
		} else {
			// Lanes part: the chunk's lanes go both ways.
			let t16: R<2> = R([vandq_u32(live[0], t14[0]), vandq_u32(live[1], t14[1])]);
			{
				let t17 = R([vdupq_n_u32(57005u32); 2]);
				x5 = R([vbslq_u32(t16[0], t17[0], x5[0]), vbslq_u32(t16[1], t17[1], x5[1])]);
			}
			let t18: R<2> = R([vbicq_u32(live[0], t14[0]), vbicq_u32(live[1], t14[1])]);
			{
				let t19 = R([vdupq_n_u32(7u32); 2]);
				let t20: R<2> = R([veorq_u32(x5[0], t19[0]), veorq_u32(x5[1], t19[1])]);
				x5 = R([vbslq_u32(t18[0], t20[0], x5[0]), vbslq_u32(t18[1], t20[1], x5[1])]);
			}
		}
		x6 = t13;
		x7 = 0u32;
		x8 = 0u32;
		loop {
			// Full rounds: every lane goes on.
			let t21 = R([vdupq_n_u32(15u32); 2]);
			let t22: R<2> = R([vandq_u32(x4[0], t21[0]), vandq_u32(x4[1], t21[1])]);
			let t23 = R([vdupq_n_u32(x8); 2]);
			let t24: R<2> = R([vcltq_u32(t23[0], t22[0]), vcltq_u32(t23[1], t22[1])]);
			if !all(&t24) { break; }
			let t25 = R([vdupq_n_u32(x8); 2]);
			let t26: R<2> = R([vmulq_u32(t25[0], x5[0]), vmulq_u32(t25[1], x5[1])]);
			x6 = R([vaddq_u32(x6[0], t26[0]), vaddq_u32(x6[1], t26[1])]);
			let t27 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let mut t28 = live;
		loop {
			// Lanes part: each its own rounds.
			let t29 = R([vdupq_n_u32(15u32); 2]);
			let t30: R<2> = R([vandq_u32(x4[0], t29[0]), vandq_u32(x4[1], t29[1])]);
			let t31 = R([vdupq_n_u32(x8); 2]);
			let t32: R<2> = R([vcltq_u32(t31[0], t30[0]), vcltq_u32(t31[1], t30[1])]);
			t28 = R([vandq_u32(t28[0], t32[0]), vandq_u32(t28[1], t32[1])]);
			if !any(&t28) { break; }
			let t33 = bits(&t28);
			if t33.count_ones() <= 2 {
				let mut t34 = t33;
				while t34 != 0 {
					let j = t34.trailing_zeros() as usize;
					t34 &= t34 - 1;
					let t35 = words2(x4);
					let mut x4_j: u32 = t35[j];
					let t36 = words2(x5);
					let mut x5_j: u32 = t36[j];
					let t37 = words2(x6);
					let mut x6_j: u32 = t37[j];
					let mut x8_j: u32 = x8;
					loop {
						if !(x8_j < (x4_j & 15u32)) { break; }
						x6_j = x6_j.wrapping_add(x8_j.wrapping_mul(x5_j));
						let t38 = x8_j;
						x8_j = x8_j.wrapping_add(1u32);
					}
					let mut t39 = words2(x6);
					t39[j] = x6_j as u32;
					x6 = regs2(t39);
				}
				break;
			}
			let t40 = R([vdupq_n_u32(x8); 2]);
			let t41: R<2> = R([vmulq_u32(t40[0], x5[0]), vmulq_u32(t40[1], x5[1])]);
			let t42: R<2> = R([vaddq_u32(x6[0], t41[0]), vaddq_u32(x6[1], t41[1])]);
			x6 = R([vbslq_u32(t28[0], t42[0], x6[0]), vbslq_u32(t28[1], t42[1], x6[1])]);
			let t43: R<2> = R([vandq_u32(t28[0], live[0]), vandq_u32(t28[1], live[1])]);
			let t44 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		loop {
			// Rounds of one condition: every lane goes on.
			if !(x7 < a1) { break; }
			let t45 = R([vdupq_n_u32(31u32); 2]);
			let t46: R<2> = R([vmulq_u32(x6[0], t45[0]), vmulq_u32(x6[1], t45[1])]);
			let t47 = R([vdupq_n_u32(x7); 2]);
			x6 = R([vaddq_u32(t46[0], t47[0]), vaddq_u32(t46[1], t47[1])]);
			let t48 = x7;
			x7 = x7.wrapping_add(1u32);
		}
		let t49: R<2> = R([vaddq_u32(x5[0], x6[0]), vaddq_u32(x5[1], x6[1])]);
		let t50 = out.add(gid0 as usize);
		vst1q_u32(t50.add(0), t49[0]);
		vst1q_u32(t50.add(4), t49[1]);
	} else if (((gid0) as u64 + 7) <= u32::MAX as u64 && ((gid0) as u64) >= ((a0) as u64)) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t51: R<2> = R([vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[1].as_ptr()))]);
		let t52 = R([vdupq_n_u32(a0); 2]);
		let t53: R<2> = R([vcgeq_u32(t51[0], t52[0]), vcgeq_u32(t51[1], t52[1])]);
		let t54: R<2> = R([vandq_u32(live[0], t53[0]), vandq_u32(live[1], t53[1])]);
		{
			live = R([vbicq_u32(live[0], t54[0]), vbicq_u32(live[1], t54[1])]);
		}
		if any(&live) {
			let mut t55: R<2>;
			if all(&live) {
				let t56 = in_.add(gid0 as usize);
				t55 = R([vld1q_u32(t56.add(0)), vld1q_u32(t56.add(4))]);
			} else {
				let t57 = vdupq_n_u32(maxv_on(&live, &t51));
				let t58: R<2> = R([vbslq_u32(live[0], t51[0], t57), vbslq_u32(live[1], t51[1], t57)]);
				let t59 = in_ as *const u32;
				let mut t60 = Z2;
				t60[0] = vld1q_lane_u32::<0>(t59.add(vgetq_lane_u32::<0>(t58[0]) as usize), t60[0]);
				t60[0] = vld1q_lane_u32::<1>(t59.add(vgetq_lane_u32::<1>(t58[0]) as usize), t60[0]);
				t60[0] = vld1q_lane_u32::<2>(t59.add(vgetq_lane_u32::<2>(t58[0]) as usize), t60[0]);
				t60[0] = vld1q_lane_u32::<3>(t59.add(vgetq_lane_u32::<3>(t58[0]) as usize), t60[0]);
				t60[1] = vld1q_lane_u32::<0>(t59.add(vgetq_lane_u32::<0>(t58[1]) as usize), t60[1]);
				t60[1] = vld1q_lane_u32::<1>(t59.add(vgetq_lane_u32::<1>(t58[1]) as usize), t60[1]);
				t60[1] = vld1q_lane_u32::<2>(t59.add(vgetq_lane_u32::<2>(t58[1]) as usize), t60[1]);
				t60[1] = vld1q_lane_u32::<3>(t59.add(vgetq_lane_u32::<3>(t58[1]) as usize), t60[1]);
				t55 = t60;
			}
			x4 = t55;
			let t61 = R([vdupq_n_u32(1u32); 2]);
			let t62: R<2> = R([vandq_u32(x4[0], t61[0]), vandq_u32(x4[1], t61[1])]);
			let t63: R<2> = R([vtstq_u32(t62[0], t62[0]), vtstq_u32(t62[1], t62[1])]);
			let t64: R<2> = R([vandq_u32(live[0], t63[0]), vandq_u32(live[1], t63[1])]);
			{
				let t65 = R([vdupq_n_u32(3u32); 2]);
				let t66: R<2> = R([vmulq_u32(x4[0], t65[0]), vmulq_u32(x4[1], t65[1])]);
				let t67: R<2> = R([vaddq_u32(t66[0], t61[0]), vaddq_u32(t66[1], t61[1])]);
				x5 = R([vbslq_u32(t64[0], t67[0], x5[0]), vbslq_u32(t64[1], t67[1], x5[1])]);
			}
			let t68: R<2> = R([vbicq_u32(live[0], t63[0]), vbicq_u32(live[1], t63[1])]);
			{
				let t69: R<2> = R([vshlq_u32(x4[0], vnegq_s32(vdupq_n_s32((1u32 & 31) as i32))), vshlq_u32(x4[1], vnegq_s32(vdupq_n_s32((1u32 & 31) as i32)))]);
				x5 = R([vbslq_u32(t68[0], t69[0], x5[0]), vbslq_u32(t68[1], t69[1], x5[1])]);
			}
			let t70 = R([vdupq_n_u32(4026531840u32); 2]);
			let t71: R<2> = R([vcltq_u32(x4[0], t70[0]), vcltq_u32(x4[1], t70[1])]);
			let t72: R<2> = R([vandq_u32(live[0], t71[0]), vandq_u32(live[1], t71[1])]);
			{
				let t73: R<2> = R([vaddq_u32(x5[0], x4[0]), vaddq_u32(x5[1], x4[1])]);
				x5 = R([vbslq_u32(t72[0], t73[0], x5[0]), vbslq_u32(t72[1], t73[1], x5[1])]);
			}
			let t74 = Z2;
			let t75: R<2> = R([vceqq_u32(x4[0], t74[0]), vceqq_u32(x4[1], t74[1])]);
			let t76: R<2> = R([vandq_u32(live[0], t75[0]), vandq_u32(live[1], t75[1])]);
			{
				let t77 = R([vdupq_n_u32(57005u32); 2]);
				x5 = R([vbslq_u32(t76[0], t77[0], x5[0]), vbslq_u32(t76[1], t77[1], x5[1])]);
			}
			let t78: R<2> = R([vbicq_u32(live[0], t75[0]), vbicq_u32(live[1], t75[1])]);
			{
				let t79 = R([vdupq_n_u32(7u32); 2]);
				let t80: R<2> = R([veorq_u32(x5[0], t79[0]), veorq_u32(x5[1], t79[1])]);
				x5 = R([vbslq_u32(t78[0], t80[0], x5[0]), vbslq_u32(t78[1], t80[1], x5[1])]);
			}
			x6 = t74;
			x7 = 0u32;
			x8 = 0u32;
			let mut t81 = live;
			loop {
				// Lanes part: each its own rounds.
				let t82 = R([vdupq_n_u32(15u32); 2]);
				let t83: R<2> = R([vandq_u32(x4[0], t82[0]), vandq_u32(x4[1], t82[1])]);
				let t84 = R([vdupq_n_u32(x8); 2]);
				let t85: R<2> = R([vcltq_u32(t84[0], t83[0]), vcltq_u32(t84[1], t83[1])]);
				t81 = R([vandq_u32(t81[0], t85[0]), vandq_u32(t81[1], t85[1])]);
				if !any(&t81) { break; }
				let t86 = bits(&t81);
				if t86.count_ones() <= 2 {
					let mut t87 = t86;
					while t87 != 0 {
						let j = t87.trailing_zeros() as usize;
						t87 &= t87 - 1;
						let t88 = words2(x4);
						let mut x4_j: u32 = t88[j];
						let t89 = words2(x5);
						let mut x5_j: u32 = t89[j];
						let t90 = words2(x6);
						let mut x6_j: u32 = t90[j];
						let mut x8_j: u32 = x8;
						loop {
							if !(x8_j < (x4_j & 15u32)) { break; }
							x6_j = x6_j.wrapping_add(x8_j.wrapping_mul(x5_j));
							let t91 = x8_j;
							x8_j = x8_j.wrapping_add(1u32);
						}
						let mut t92 = words2(x6);
						t92[j] = x6_j as u32;
						x6 = regs2(t92);
					}
					break;
				}
				let t93 = R([vdupq_n_u32(x8); 2]);
				let t94: R<2> = R([vmulq_u32(t93[0], x5[0]), vmulq_u32(t93[1], x5[1])]);
				let t95: R<2> = R([vaddq_u32(x6[0], t94[0]), vaddq_u32(x6[1], t94[1])]);
				x6 = R([vbslq_u32(t81[0], t95[0], x6[0]), vbslq_u32(t81[1], t95[1], x6[1])]);
				let t96: R<2> = R([vandq_u32(t81[0], live[0]), vandq_u32(t81[1], live[1])]);
				let t97 = x8;
				x8 = x8.wrapping_add(1u32);
			}
			loop {
				// Rounds of one condition: every lane goes on.
				if !(x7 < a1) { break; }
				let t98 = R([vdupq_n_u32(31u32); 2]);
				let t99: R<2> = R([vmulq_u32(x6[0], t98[0]), vmulq_u32(x6[1], t98[1])]);
				let t100 = R([vdupq_n_u32(x7); 2]);
				x6 = R([vaddq_u32(t99[0], t100[0]), vaddq_u32(t99[1], t100[1])]);
				let t101 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			let t102: R<2> = R([vaddq_u32(x5[0], x6[0]), vaddq_u32(x5[1], x6[1])]);
			let t103 = out.add(gid0 as usize);
			if all(&live) {
				vst1q_u32(t103.add(0), t102[0]);
				vst1q_u32(t103.add(4), t102[1]);
			} else {
				let mut t104w = 0u32;
				let t104 = core::hint::black_box(&raw mut t104w);
				core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[0]) != 0, t103.add(0), t104).write(vgetq_lane_u32::<0>(t102[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[0]) != 0, t103.add(1), t104).write(vgetq_lane_u32::<1>(t102[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[0]) != 0, t103.add(2), t104).write(vgetq_lane_u32::<2>(t102[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[0]) != 0, t103.add(3), t104).write(vgetq_lane_u32::<3>(t102[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[1]) != 0, t103.add(4), t104).write(vgetq_lane_u32::<0>(t102[1]));
				core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[1]) != 0, t103.add(5), t104).write(vgetq_lane_u32::<1>(t102[1]));
				core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[1]) != 0, t103.add(6), t104).write(vgetq_lane_u32::<2>(t102[1]));
				core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[1]) != 0, t103.add(7), t104).write(vgetq_lane_u32::<3>(t102[1]));
			}
		}
	}
}

/// The group `l.group`'s threads, 8 at a time: `argv[j]` the address of argument `j`'s bytes (a buffer's address,
/// a value's bytes).
///
/// # Safety
///
/// `argv` holds the kernel's arguments, its buffers as large as it reads and writes; `l` is a 1-D group's launch.
pub unsafe fn mix_lanes_w8(argv: *const *const u8, l: &Launch) {
	let n = l.block[0] * l.block[1] * l.block[2];
	let in_: *mut u32 = (*argv.add(0) as *const *mut u32).read_unaligned();
	let out: *mut u32 = (*argv.add(1) as *const *mut u32).read_unaligned();
	let args: &MixArgs = &(*argv.add(2) as *const MixArgs).read_unaligned();
	let __ukl_groups: *const u32 = (*argv.add(3) as *const *const u32).read_unaligned();
	let __ukl_groups_at: u32 = (*argv.add(4) as *const u32).read_unaligned();
	let mut t185: bool = !__ukl_groups.is_null();
	if t185 {
		let mut t186: bool = l.group[0] >= ((__ukl_groups as *const u8).wrapping_add((__ukl_groups_at as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		if !t186 {
			t186 = l.group[1] >= ((__ukl_groups as *const u8).wrapping_add((__ukl_groups_at.wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		}
		let mut t187: bool = t186;
		if !t187 {
			t187 = l.group[2] >= ((__ukl_groups as *const u8).wrapping_add((__ukl_groups_at.wrapping_add(2u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		}
		t185 = t187;
	}
	if t185 {
		return;
	}
	let mut lid0 = 0u32;
	while lid0 + 8 <= n {
		let mut live = R([vdupq_n_u32(u32::MAX); 2]);
		let gid0 = l.group[0] * l.block[0] + lid0;
		'chunk: {
			b0_r0r1r2g_f(l, lid0, in_, out, args);
		}
		lid0 += 8;
	}
	if lid0 < n {
		// Lanes part: the group's last threads, those under `n`.
		let t188: R<2> = R([vcltq_u32(vaddq_u32(vdupq_n_u32(lid0), vld1q_u32(LANE[0].as_ptr())), vdupq_n_u32(n)), vcltq_u32(vaddq_u32(vdupq_n_u32(lid0), vld1q_u32(LANE[1].as_ptr())), vdupq_n_u32(n))]);
		let mut live = t188;
		let gid0 = l.group[0] * l.block[0] + lid0;
		'chunk: {
			b0_r0r1r2g_p(l, lid0, live, in_, out, args);
		}
	}
}
