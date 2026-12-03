//! `parent_link` at 8 lanes (2 NEON registers), written by rerail-ukl-vec's Rust `rs.rs` from its vector tape: do
//! not edit; `UKL_RS_WRITE=1 cargo test -p rerail-ukl-vec _kernels_rust_is` writes it again.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;

/// `ParentArgs`, as C lays it out.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParentArgs {
	pub nodes: u32,
	pub pad0: u32,
	pub pad1: u32,
	pub pad2: u32,
}
const _: () = assert!(size_of::<ParentArgs>() == 16 && core::mem::offset_of!(ParentArgs, nodes) == 0 && core::mem::offset_of!(ParentArgs, pad0) == 4 && core::mem::offset_of!(ParentArgs, pad1) == 8 && core::mem::offset_of!(ParentArgs, pad2) == 12);

/// `parent_link_inner`.
#[inline(always)]
unsafe fn b0_r0r1r2g_p(l: &Launch, lid0: u32, k: R<2>, steps: *const u32, out: *mut u32, args: &ParentArgs) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x5: u32 = 0;
	let [mut x4, mut x6] = [Z2; 2];
	let mut live = k;
	if !any(&live) { return; }
	let t0: R<2> = R([vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[1].as_ptr()))]);
	let t1 = R([vdupq_n_u32(args.nodes); 2]);
	let t2: R<2> = R([vcgeq_u32(t0[0], t1[0]), vcgeq_u32(t0[1], t1[1])]);
	let t3: R<2> = R([vandq_u32(live[0], t2[0]), vandq_u32(live[1], t2[1])]);
	{
		live = R([vbicq_u32(live[0], t3[0]), vbicq_u32(live[1], t3[1])]);
	}
	if any(&live) {
		let mut t4: R<2>;
		if all(&live) {
			let t5 = steps.add(gid0 as usize);
			t4 = R([vld1q_u32(t5.add(0)), vld1q_u32(t5.add(4))]);
		} else {
			let t6 = vdupq_n_u32(maxv_on(&live, &t0));
			let t7: R<2> = R([vbslq_u32(live[0], t0[0], t6), vbslq_u32(live[1], t0[1], t6)]);
			let t8 = steps as *const u32;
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
		x5 = 0u32;
		let mut t10 = live;
		loop {
			// Lanes part: each its own rounds.
			let t11 = R([vdupq_n_u32(4294967295u32); 2]);
			let t12: R<2> = R([vcneq_u32(x4[0], t11[0]), vcneq_u32(x4[1], t11[1])]);
			let t13: R<2> = R([vandq_u32(vdupq_n_u32(if x5 < 7u32 { u32::MAX } else { 0 }), t12[0]), vandq_u32(vdupq_n_u32(if x5 < 7u32 { u32::MAX } else { 0 }), t12[1])]);
			let t14 = R([vdupq_n_u32(2147483648u32); 2]);
			let t15: R<2> = R([vandq_u32(x4[0], t14[0]), vandq_u32(x4[1], t14[1])]);
			let t16 = Z2;
			let t17: R<2> = R([vcneq_u32(t15[0], t16[0]), vcneq_u32(t15[1], t16[1])]);
			let t18: R<2> = R([vandq_u32(t13[0], t17[0]), vandq_u32(t13[1], t17[1])]);
			t10 = R([vandq_u32(t10[0], t18[0]), vandq_u32(t10[1], t18[1])]);
			if !any(&t10) { break; }
			let t19 = bits(&t10);
			if t19.count_ones() <= 2 {
				let mut t20 = t19;
				while t20 != 0 {
					let j = t20.trailing_zeros() as usize;
					t20 &= t20 - 1;
					let t21 = words2(x4);
					let mut x4_j: u32 = t21[j];
					let mut x5_j: u32 = x5;
					loop {
						let mut t22: bool = x5_j < 7u32;
						if t22 {
							t22 = x4_j != 4294967295u32;
						}
						let mut t23: bool = t22;
						if t23 {
							t23 = (x4_j & 2147483648u32) != 0u32;
						}
						if !t23 { break; }
						x4_j = ((steps as *const u8).wrapping_add(((x4_j & 2147483647u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
						let t24 = x5_j;
						x5_j = x5_j.wrapping_add(1u32);
					}
					let mut t25 = words2(x4);
					t25[j] = x4_j as u32;
					x4 = regs2(t25);
				}
				break;
			}
			let t26 = R([vdupq_n_u32(2147483647u32); 2]);
			let t27: R<2> = R([vandq_u32(x4[0], t26[0]), vandq_u32(x4[1], t26[1])]);
			let t28 = vdupq_n_u32(maxv_on(&t10, &t27));
			let t29: R<2> = R([vbslq_u32(t10[0], t27[0], t28), vbslq_u32(t10[1], t27[1], t28)]);
			let t30 = steps as *const u32;
			let mut t31 = Z2;
			t31[0] = vld1q_lane_u32::<0>(t30.add(vgetq_lane_u32::<0>(t29[0]) as usize), t31[0]);
			t31[0] = vld1q_lane_u32::<1>(t30.add(vgetq_lane_u32::<1>(t29[0]) as usize), t31[0]);
			t31[0] = vld1q_lane_u32::<2>(t30.add(vgetq_lane_u32::<2>(t29[0]) as usize), t31[0]);
			t31[0] = vld1q_lane_u32::<3>(t30.add(vgetq_lane_u32::<3>(t29[0]) as usize), t31[0]);
			t31[1] = vld1q_lane_u32::<0>(t30.add(vgetq_lane_u32::<0>(t29[1]) as usize), t31[1]);
			t31[1] = vld1q_lane_u32::<1>(t30.add(vgetq_lane_u32::<1>(t29[1]) as usize), t31[1]);
			t31[1] = vld1q_lane_u32::<2>(t30.add(vgetq_lane_u32::<2>(t29[1]) as usize), t31[1]);
			t31[1] = vld1q_lane_u32::<3>(t30.add(vgetq_lane_u32::<3>(t29[1]) as usize), t31[1]);
			x4 = R([vbslq_u32(t10[0], t31[0], x4[0]), vbslq_u32(t10[1], t31[1], x4[1])]);
			let t32: R<2> = R([vandq_u32(t10[0], live[0]), vandq_u32(t10[1], live[1])]);
			let t33 = x5;
			x5 = x5.wrapping_add(1u32);
		}
		let t34 = R([vdupq_n_u32(4294967295u32); 2]);
		let t35: R<2> = R([vcneq_u32(x4[0], t34[0]), vcneq_u32(x4[1], t34[1])]);
		let t36 = R([vdupq_n_u32(2147483648u32); 2]);
		let t37: R<2> = R([vandq_u32(x4[0], t36[0]), vandq_u32(x4[1], t36[1])]);
		let t38 = Z2;
		let t39: R<2> = R([vcneq_u32(t37[0], t38[0]), vcneq_u32(t37[1], t38[1])]);
		x6 = R([vandq_u32(t35[0], t39[0]), vandq_u32(t35[1], t39[1])]);
		let mut t40 = Z2;
		let t41: R<2> = R([vandq_u32(live[0], x6[0]), vandq_u32(live[1], x6[1])]);
		let t42: R<2> = R([vbicq_u32(live[0], x6[0]), vbicq_u32(live[1], x6[1])]);
		{
			t40 = R([vbslq_u32(t41[0], t34[0], t40[0]), vbslq_u32(t41[1], t34[1], t40[1])]);
		}
		{
			t40 = R([vbslq_u32(t42[0], x4[0], t40[0]), vbslq_u32(t42[1], x4[1], t40[1])]);
		}
		let t43 = out.add(gid0 as usize);
		if all(&live) {
			vst1q_u32(t43.add(0), t40[0]);
			vst1q_u32(t43.add(4), t40[1]);
		} else {
			let mut t44w = 0u32;
			let t44 = core::hint::black_box(&raw mut t44w);
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[0]) != 0, t43.add(0), t44).write(vgetq_lane_u32::<0>(t40[0]));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[0]) != 0, t43.add(1), t44).write(vgetq_lane_u32::<1>(t40[0]));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[0]) != 0, t43.add(2), t44).write(vgetq_lane_u32::<2>(t40[0]));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[0]) != 0, t43.add(3), t44).write(vgetq_lane_u32::<3>(t40[0]));
			core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[1]) != 0, t43.add(4), t44).write(vgetq_lane_u32::<0>(t40[1]));
			core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[1]) != 0, t43.add(5), t44).write(vgetq_lane_u32::<1>(t40[1]));
			core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[1]) != 0, t43.add(6), t44).write(vgetq_lane_u32::<2>(t40[1]));
			core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[1]) != 0, t43.add(7), t44).write(vgetq_lane_u32::<3>(t40[1]));
		}
		let t45: R<2> = R([vandq_u32(live[0], x6[0]), vandq_u32(live[1], x6[1])]);
		{
			let t46: R<2> = R([vaddq_u32(vdupq_n_u32(gid0.wrapping_add(1u32)), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(gid0.wrapping_add(1u32)), vld1q_u32(LANE[1].as_ptr()))]);
			let t47 = bits(&t45);
			if t47 != 0 {
			    let j = 31 - t47.leading_zeros() as usize;
			    ((out as *const u8).wrapping_add((args.nodes as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t46)[j]);
			}
		}
	}
}

/// `parent_link_inner`.
#[inline(always)]
unsafe fn b0_r0r1r2g_f(l: &Launch, lid0: u32, steps: *const u32, out: *mut u32, args: &ParentArgs) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x5: u32 = 0;
	let [mut x4, mut x6] = [Z2; 2];
	let mut live = R([vdupq_n_u32(u32::MAX); 2]);
	if ((gid0) as u64 + 7) < ((args.nodes) as u64) {
		let t0 = steps.add(gid0 as usize);
		x4 = R([vld1q_u32(t0.add(0)), vld1q_u32(t0.add(4))]);
		x5 = 0u32;
		let mut t1 = live;
		loop {
			// Lanes part: each its own rounds.
			let t2 = R([vdupq_n_u32(4294967295u32); 2]);
			let t3: R<2> = R([vcneq_u32(x4[0], t2[0]), vcneq_u32(x4[1], t2[1])]);
			let t4: R<2> = R([vandq_u32(vdupq_n_u32(if x5 < 7u32 { u32::MAX } else { 0 }), t3[0]), vandq_u32(vdupq_n_u32(if x5 < 7u32 { u32::MAX } else { 0 }), t3[1])]);
			let t5 = R([vdupq_n_u32(2147483648u32); 2]);
			let t6: R<2> = R([vandq_u32(x4[0], t5[0]), vandq_u32(x4[1], t5[1])]);
			let t7 = Z2;
			let t8: R<2> = R([vcneq_u32(t6[0], t7[0]), vcneq_u32(t6[1], t7[1])]);
			let t9: R<2> = R([vandq_u32(t4[0], t8[0]), vandq_u32(t4[1], t8[1])]);
			t1 = R([vandq_u32(t1[0], t9[0]), vandq_u32(t1[1], t9[1])]);
			if !any(&t1) { break; }
			let t10 = bits(&t1);
			if t10.count_ones() <= 2 {
				let mut t11 = t10;
				while t11 != 0 {
					let j = t11.trailing_zeros() as usize;
					t11 &= t11 - 1;
					let t12 = words2(x4);
					let mut x4_j: u32 = t12[j];
					let mut x5_j: u32 = x5;
					loop {
						let mut t13: bool = x5_j < 7u32;
						if t13 {
							t13 = x4_j != 4294967295u32;
						}
						let mut t14: bool = t13;
						if t14 {
							t14 = (x4_j & 2147483648u32) != 0u32;
						}
						if !t14 { break; }
						x4_j = ((steps as *const u8).wrapping_add(((x4_j & 2147483647u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
						let t15 = x5_j;
						x5_j = x5_j.wrapping_add(1u32);
					}
					let mut t16 = words2(x4);
					t16[j] = x4_j as u32;
					x4 = regs2(t16);
				}
				break;
			}
			let t17 = R([vdupq_n_u32(2147483647u32); 2]);
			let t18: R<2> = R([vandq_u32(x4[0], t17[0]), vandq_u32(x4[1], t17[1])]);
			let t19: R<2> = R([vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[1].as_ptr()))]);
			let t20: R<2> = R([vbslq_u32(t1[0], t18[0], t19[0]), vbslq_u32(t1[1], t18[1], t19[1])]);
			let t21 = steps as *const u32;
			let mut t22 = Z2;
			t22[0] = vld1q_lane_u32::<0>(t21.add(vgetq_lane_u32::<0>(t20[0]) as usize), t22[0]);
			t22[0] = vld1q_lane_u32::<1>(t21.add(vgetq_lane_u32::<1>(t20[0]) as usize), t22[0]);
			t22[0] = vld1q_lane_u32::<2>(t21.add(vgetq_lane_u32::<2>(t20[0]) as usize), t22[0]);
			t22[0] = vld1q_lane_u32::<3>(t21.add(vgetq_lane_u32::<3>(t20[0]) as usize), t22[0]);
			t22[1] = vld1q_lane_u32::<0>(t21.add(vgetq_lane_u32::<0>(t20[1]) as usize), t22[1]);
			t22[1] = vld1q_lane_u32::<1>(t21.add(vgetq_lane_u32::<1>(t20[1]) as usize), t22[1]);
			t22[1] = vld1q_lane_u32::<2>(t21.add(vgetq_lane_u32::<2>(t20[1]) as usize), t22[1]);
			t22[1] = vld1q_lane_u32::<3>(t21.add(vgetq_lane_u32::<3>(t20[1]) as usize), t22[1]);
			x4 = R([vbslq_u32(t1[0], t22[0], x4[0]), vbslq_u32(t1[1], t22[1], x4[1])]);
			let t23: R<2> = R([vandq_u32(t1[0], live[0]), vandq_u32(t1[1], live[1])]);
			let t24 = x5;
			x5 = x5.wrapping_add(1u32);
		}
		let t25 = R([vdupq_n_u32(4294967295u32); 2]);
		let t26: R<2> = R([vcneq_u32(x4[0], t25[0]), vcneq_u32(x4[1], t25[1])]);
		let t27 = R([vdupq_n_u32(2147483648u32); 2]);
		let t28: R<2> = R([vandq_u32(x4[0], t27[0]), vandq_u32(x4[1], t27[1])]);
		let t29 = Z2;
		let t30: R<2> = R([vcneq_u32(t28[0], t29[0]), vcneq_u32(t28[1], t29[1])]);
		x6 = R([vandq_u32(t26[0], t30[0]), vandq_u32(t26[1], t30[1])]);
		let mut t31 = Z2;
		let t32: R<2> = R([vmvnq_u32(x6[0]), vmvnq_u32(x6[1])]);
		{
			t31 = R([vbslq_u32(x6[0], t25[0], t31[0]), vbslq_u32(x6[1], t25[1], t31[1])]);
		}
		{
			t31 = R([vbslq_u32(t32[0], x4[0], t31[0]), vbslq_u32(t32[1], x4[1], t31[1])]);
		}
		let t33 = out.add(gid0 as usize);
		vst1q_u32(t33.add(0), t31[0]);
		vst1q_u32(t33.add(4), t31[1]);
		{
			let t34: R<2> = R([vaddq_u32(vdupq_n_u32(gid0.wrapping_add(1u32)), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(gid0.wrapping_add(1u32)), vld1q_u32(LANE[1].as_ptr()))]);
			let t35 = bits(&x6);
			if t35 != 0 {
			    let j = 31 - t35.leading_zeros() as usize;
			    ((out as *const u8).wrapping_add((args.nodes as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t34)[j]);
			}
		}
	} else if (((gid0) as u64 + 7) <= u32::MAX as u64 && ((gid0) as u64) >= ((args.nodes) as u64)) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t36: R<2> = R([vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(gid0), vld1q_u32(LANE[1].as_ptr()))]);
		let t37 = R([vdupq_n_u32(args.nodes); 2]);
		let t38: R<2> = R([vcgeq_u32(t36[0], t37[0]), vcgeq_u32(t36[1], t37[1])]);
		let t39: R<2> = R([vandq_u32(live[0], t38[0]), vandq_u32(live[1], t38[1])]);
		{
			live = R([vbicq_u32(live[0], t39[0]), vbicq_u32(live[1], t39[1])]);
		}
		if any(&live) {
			let mut t40: R<2>;
			if all(&live) {
				let t41 = steps.add(gid0 as usize);
				t40 = R([vld1q_u32(t41.add(0)), vld1q_u32(t41.add(4))]);
			} else {
				let t42 = vdupq_n_u32(maxv_on(&live, &t36));
				let t43: R<2> = R([vbslq_u32(live[0], t36[0], t42), vbslq_u32(live[1], t36[1], t42)]);
				let t44 = steps as *const u32;
				let mut t45 = Z2;
				t45[0] = vld1q_lane_u32::<0>(t44.add(vgetq_lane_u32::<0>(t43[0]) as usize), t45[0]);
				t45[0] = vld1q_lane_u32::<1>(t44.add(vgetq_lane_u32::<1>(t43[0]) as usize), t45[0]);
				t45[0] = vld1q_lane_u32::<2>(t44.add(vgetq_lane_u32::<2>(t43[0]) as usize), t45[0]);
				t45[0] = vld1q_lane_u32::<3>(t44.add(vgetq_lane_u32::<3>(t43[0]) as usize), t45[0]);
				t45[1] = vld1q_lane_u32::<0>(t44.add(vgetq_lane_u32::<0>(t43[1]) as usize), t45[1]);
				t45[1] = vld1q_lane_u32::<1>(t44.add(vgetq_lane_u32::<1>(t43[1]) as usize), t45[1]);
				t45[1] = vld1q_lane_u32::<2>(t44.add(vgetq_lane_u32::<2>(t43[1]) as usize), t45[1]);
				t45[1] = vld1q_lane_u32::<3>(t44.add(vgetq_lane_u32::<3>(t43[1]) as usize), t45[1]);
				t40 = t45;
			}
			x4 = t40;
			x5 = 0u32;
			let mut t46 = live;
			loop {
				// Lanes part: each its own rounds.
				let t47 = R([vdupq_n_u32(4294967295u32); 2]);
				let t48: R<2> = R([vcneq_u32(x4[0], t47[0]), vcneq_u32(x4[1], t47[1])]);
				let t49: R<2> = R([vandq_u32(vdupq_n_u32(if x5 < 7u32 { u32::MAX } else { 0 }), t48[0]), vandq_u32(vdupq_n_u32(if x5 < 7u32 { u32::MAX } else { 0 }), t48[1])]);
				let t50 = R([vdupq_n_u32(2147483648u32); 2]);
				let t51: R<2> = R([vandq_u32(x4[0], t50[0]), vandq_u32(x4[1], t50[1])]);
				let t52 = Z2;
				let t53: R<2> = R([vcneq_u32(t51[0], t52[0]), vcneq_u32(t51[1], t52[1])]);
				let t54: R<2> = R([vandq_u32(t49[0], t53[0]), vandq_u32(t49[1], t53[1])]);
				t46 = R([vandq_u32(t46[0], t54[0]), vandq_u32(t46[1], t54[1])]);
				if !any(&t46) { break; }
				let t55 = bits(&t46);
				if t55.count_ones() <= 2 {
					let mut t56 = t55;
					while t56 != 0 {
						let j = t56.trailing_zeros() as usize;
						t56 &= t56 - 1;
						let t57 = words2(x4);
						let mut x4_j: u32 = t57[j];
						let mut x5_j: u32 = x5;
						loop {
							let mut t58: bool = x5_j < 7u32;
							if t58 {
								t58 = x4_j != 4294967295u32;
							}
							let mut t59: bool = t58;
							if t59 {
								t59 = (x4_j & 2147483648u32) != 0u32;
							}
							if !t59 { break; }
							x4_j = ((steps as *const u8).wrapping_add(((x4_j & 2147483647u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
							let t60 = x5_j;
							x5_j = x5_j.wrapping_add(1u32);
						}
						let mut t61 = words2(x4);
						t61[j] = x4_j as u32;
						x4 = regs2(t61);
					}
					break;
				}
				let t62 = R([vdupq_n_u32(2147483647u32); 2]);
				let t63: R<2> = R([vandq_u32(x4[0], t62[0]), vandq_u32(x4[1], t62[1])]);
				let t64 = vdupq_n_u32(maxv_on(&t46, &t63));
				let t65: R<2> = R([vbslq_u32(t46[0], t63[0], t64), vbslq_u32(t46[1], t63[1], t64)]);
				let t66 = steps as *const u32;
				let mut t67 = Z2;
				t67[0] = vld1q_lane_u32::<0>(t66.add(vgetq_lane_u32::<0>(t65[0]) as usize), t67[0]);
				t67[0] = vld1q_lane_u32::<1>(t66.add(vgetq_lane_u32::<1>(t65[0]) as usize), t67[0]);
				t67[0] = vld1q_lane_u32::<2>(t66.add(vgetq_lane_u32::<2>(t65[0]) as usize), t67[0]);
				t67[0] = vld1q_lane_u32::<3>(t66.add(vgetq_lane_u32::<3>(t65[0]) as usize), t67[0]);
				t67[1] = vld1q_lane_u32::<0>(t66.add(vgetq_lane_u32::<0>(t65[1]) as usize), t67[1]);
				t67[1] = vld1q_lane_u32::<1>(t66.add(vgetq_lane_u32::<1>(t65[1]) as usize), t67[1]);
				t67[1] = vld1q_lane_u32::<2>(t66.add(vgetq_lane_u32::<2>(t65[1]) as usize), t67[1]);
				t67[1] = vld1q_lane_u32::<3>(t66.add(vgetq_lane_u32::<3>(t65[1]) as usize), t67[1]);
				x4 = R([vbslq_u32(t46[0], t67[0], x4[0]), vbslq_u32(t46[1], t67[1], x4[1])]);
				let t68: R<2> = R([vandq_u32(t46[0], live[0]), vandq_u32(t46[1], live[1])]);
				let t69 = x5;
				x5 = x5.wrapping_add(1u32);
			}
			let t70 = R([vdupq_n_u32(4294967295u32); 2]);
			let t71: R<2> = R([vcneq_u32(x4[0], t70[0]), vcneq_u32(x4[1], t70[1])]);
			let t72 = R([vdupq_n_u32(2147483648u32); 2]);
			let t73: R<2> = R([vandq_u32(x4[0], t72[0]), vandq_u32(x4[1], t72[1])]);
			let t74 = Z2;
			let t75: R<2> = R([vcneq_u32(t73[0], t74[0]), vcneq_u32(t73[1], t74[1])]);
			x6 = R([vandq_u32(t71[0], t75[0]), vandq_u32(t71[1], t75[1])]);
			let mut t76 = Z2;
			let t77: R<2> = R([vandq_u32(live[0], x6[0]), vandq_u32(live[1], x6[1])]);
			let t78: R<2> = R([vbicq_u32(live[0], x6[0]), vbicq_u32(live[1], x6[1])]);
			{
				t76 = R([vbslq_u32(t77[0], t70[0], t76[0]), vbslq_u32(t77[1], t70[1], t76[1])]);
			}
			{
				t76 = R([vbslq_u32(t78[0], x4[0], t76[0]), vbslq_u32(t78[1], x4[1], t76[1])]);
			}
			let t79 = out.add(gid0 as usize);
			if all(&live) {
				vst1q_u32(t79.add(0), t76[0]);
				vst1q_u32(t79.add(4), t76[1]);
			} else {
				let mut t80w = 0u32;
				let t80 = core::hint::black_box(&raw mut t80w);
				core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[0]) != 0, t79.add(0), t80).write(vgetq_lane_u32::<0>(t76[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[0]) != 0, t79.add(1), t80).write(vgetq_lane_u32::<1>(t76[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[0]) != 0, t79.add(2), t80).write(vgetq_lane_u32::<2>(t76[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[0]) != 0, t79.add(3), t80).write(vgetq_lane_u32::<3>(t76[0]));
				core::hint::select_unpredictable(vgetq_lane_u32::<0>(live[1]) != 0, t79.add(4), t80).write(vgetq_lane_u32::<0>(t76[1]));
				core::hint::select_unpredictable(vgetq_lane_u32::<1>(live[1]) != 0, t79.add(5), t80).write(vgetq_lane_u32::<1>(t76[1]));
				core::hint::select_unpredictable(vgetq_lane_u32::<2>(live[1]) != 0, t79.add(6), t80).write(vgetq_lane_u32::<2>(t76[1]));
				core::hint::select_unpredictable(vgetq_lane_u32::<3>(live[1]) != 0, t79.add(7), t80).write(vgetq_lane_u32::<3>(t76[1]));
			}
			let t81: R<2> = R([vandq_u32(live[0], x6[0]), vandq_u32(live[1], x6[1])]);
			{
				let t82: R<2> = R([vaddq_u32(vdupq_n_u32(gid0.wrapping_add(1u32)), vld1q_u32(LANE[0].as_ptr())), vaddq_u32(vdupq_n_u32(gid0.wrapping_add(1u32)), vld1q_u32(LANE[1].as_ptr()))]);
				let t83 = bits(&t81);
				if t83 != 0 {
				    let j = 31 - t83.leading_zeros() as usize;
				    ((out as *const u8).wrapping_add((args.nodes as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t82)[j]);
				}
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
pub unsafe fn parent_link_w8(argv: *const *const u8, l: &Launch) {
	let n = l.block[0] * l.block[1] * l.block[2];
	let steps: *const u32 = (*argv.add(0) as *const *const u32).read_unaligned();
	let out: *mut u32 = (*argv.add(1) as *const *mut u32).read_unaligned();
	let args: &ParentArgs = &(*argv.add(2) as *const ParentArgs).read_unaligned();
	let __ukl_groups: *const u32 = (*argv.add(3) as *const *const u32).read_unaligned();
	let __ukl_groups_at: u32 = (*argv.add(4) as *const u32).read_unaligned();
	let mut t182: bool = !__ukl_groups.is_null();
	if t182 {
		let mut t183: bool = l.group[0] >= ((__ukl_groups as *const u8).wrapping_add((__ukl_groups_at as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		if !t183 {
			t183 = l.group[1] >= ((__ukl_groups as *const u8).wrapping_add((__ukl_groups_at.wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		}
		let mut t184: bool = t183;
		if !t184 {
			t184 = l.group[2] >= ((__ukl_groups as *const u8).wrapping_add((__ukl_groups_at.wrapping_add(2u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		}
		t182 = t184;
	}
	if t182 {
		return;
	}
	let mut lid0 = 0u32;
	while lid0 + 8 <= n {
		let mut live = R([vdupq_n_u32(u32::MAX); 2]);
		let gid0 = l.group[0] * l.block[0] + lid0;
		'chunk: {
			b0_r0r1r2g_f(l, lid0, steps, out, args);
		}
		lid0 += 8;
	}
	if lid0 < n {
		// Lanes part: the group's last threads, those under `n`.
		let t185: R<2> = R([vcltq_u32(vaddq_u32(vdupq_n_u32(lid0), vld1q_u32(LANE[0].as_ptr())), vdupq_n_u32(n)), vcltq_u32(vaddq_u32(vdupq_n_u32(lid0), vld1q_u32(LANE[1].as_ptr())), vdupq_n_u32(n))]);
		let mut live = t185;
		let gid0 = l.group[0] * l.block[0] + lid0;
		'chunk: {
			b0_r0r1r2g_p(l, lid0, live, steps, out, args);
		}
	}
}
