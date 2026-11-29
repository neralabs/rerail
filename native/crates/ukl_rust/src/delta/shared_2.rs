//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `rel_claim_rows`.
#[inline(never)]
pub(super) unsafe fn i1534d545a4e03154(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], arg5: *const u8, x2: u32, x3: [uint32x4_t; 8], x4: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x11: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x12, mut x13, mut x14] = [[Z; 8]; 9];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat(40u32);
	x5 = add_r(x3, t0);
	let t1 = splat(8u32);
	let t2 = add_r(x5, t1);
	let t3: [uint32x4_t; 8] = lo(t2);
	let t4 = add64(x0, cat_w(t3, [Z; 8]));
	x6 = lda_u32(t4, live);
	let t5 = splat(20u32);
	let t6 = add_r(x5, t5);
	let t7: [uint32x4_t; 8] = lo(t6);
	let t8 = add64(x0, cat_w(t7, [Z; 8]));
	x7 = lda_u32(t8, live);
	let t9 = splat(24u32);
	let t10 = add_r(x5, t9);
	x8 = i1983d2922802057f(l, lid0, live, x0, t10, 8u32);
	let t11 = splat(12u32);
	let t12 = add_r(x5, t11);
	let t13: [uint32x4_t; 8] = lo(t12);
	let t14 = add64(x0, cat_w(t13, [Z; 8]));
	x9 = lda_u32(t14, live);
	let mut t15 = live;
	loop {
		// Lanes part: each its own rounds.
		let t16 = i530af99b2357cceb(l, lid0, t15, x9, x6);
		let t17: [uint32x4_t; 8] = lo(x4);
		let t18 = lt64(t16, cat_w(t17, [Z; 8]));
		t15 = and_r(t15, t18);
		if !(any(&t15)) { break; }
		let t19 = ie60d4b65558cb02c(l, lid0, t15, x9, x6);
		x10 = lo(t19);
		x11 = 0u32;
		let mut t20 = t15;
		loop {
			// Lanes part: each its own rounds.
			let t21 = splat(x11);
			let t22 = clt_r(t21, x7);
			t20 = and_r(t20, t22);
			if !(any(&t20)) { break; }
			let t23 = splat((x11).wrapping_mul(776u32));
			x12 = add_r(x8, t23);
			let t24 = [Z; 8];
			let t25 = add_r(x12, t24);
			let t26: [uint32x4_t; 8] = lo(t25);
			let t27 = add64(x0, cat_w(t26, [Z; 8]));
			let t28 = lda_u32(t27, t20);
			x13 = mul_r(x10, t28);
			let t29 = splat(16384u32);
			let t30 = cge_r(x13, t29);
			let mut t31 = [Z; 8];
			let t32 = and_r(t20, t30);
			let t33 = bic_r(t20, t30);
			{
				t31 = bsl_r(t32, t29, t31);
			}
			{
				let t34 = splat(64u32);
				t31 = bsl_r(t33, t34, t31);
			}
			x14 = i97468fdabc6304b3(l, lid0, t20, arg5, x2, x13, t31);
			let t35 = splat(4294967295u32);
			let t36 = ceq_r(x14, t35);
			let t37 = and_r(t20, t36);
			{
				let t38 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
				res = bsl_r(t37, t38, res);
				live = bic_r(live, t37);
			}
			let t39 = and_r(t20, live);
			if any(&t39) {
				let t40: [uint32x4_t; 8] = lo(x14);
				let t41: [uint32x4_t; 8] = lo(x12);
				let t42 = sub64(cat_w(t40, [Z; 8]), cat_w(t41, [Z; 8]));
				let t43 = add_r(x12, t1);
				let t44 = mul_r(t1, x9);
				let t45 = add_r(t43, t44);
				let t46: [uint32x4_t; 8] = lo(t45);
				let t47 = add64(x0, cat_w(t46, [Z; 8]));
				sta_u64(t47, t39, t42);
			}
			let t48 = and_r(t20, live);
			let t49 = x11;
			x11 = (x11).wrapping_add(1u32);
			t20 = and_r(t20, live);
		}
		let t50 = and_r(t15, live);
		if any(&t50) {
			let t51 = splat(1u32);
			let t52 = add_r(x9, t51);
			let t53 = add_r(x5, t11);
			let t54: [uint32x4_t; 8] = lo(t53);
			let t55 = add64(x0, cat_w(t54, [Z; 8]));
			sta_u32(t55, t50, t52);
			let t56 = add_r(x9, t51);
			let t57 = i530af99b2357cceb(l, lid0, t50, t56, x6);
			let t58: [uint32x4_t; 8] = lo(t57);
			let t59 = splat(4u32);
			let t60 = add_r(x5, t59);
			let t61: [uint32x4_t; 8] = lo(t60);
			let t62 = add64(x0, cat_w(t61, [Z; 8]));
			sta_u32(t62, t50, t58);
		}
		let t63 = and_r(t15, live);
		let t64 = splat(1u32);
		let t65 = add_r(x9, t64);
		let t66 = x9;
		x9 = t65;
		t15 = and_r(t15, live);
	}
	if any(&live) {
		let t67 = [Z; 8];
		let t68 = add_r(x5, t67);
		let t69: [uint32x4_t; 8] = lo(t68);
		let t70 = add64(x0, cat_w(t69, [Z; 8]));
		let t71 = lda_u32(t70, live);
		let t72 = add_r(t71, x4);
		sta_u32(t70, live, t72);
		let t73 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(live, t73, res);
		live = bic_r(live, live);
	}
	res
}

/// `text_in`.
#[inline(never)]
pub(super) unsafe fn i1556cbaea1f1b6d9(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [[u8; 24]; 32] {
	let mut x3_16: bool = false;
	let mut x3_17: u8 = 0;
	let mut x3_18: u16 = 0;
	let mut x3_20: u32 = 0;
	let [mut x3_8, mut x3_12] = [[Z; 8]; 2];
	let mut x3_0 = [Z; 16];
	let mut live = k;
	let mut res: [[u8; 24]; 32] = [[0u8; 24]; 32];
	x3_0 = splat64((((0usize as *const u8)) as usize as u64));
	let t0 = addrs_w(x3_0, live);
	let t1 = [Z; 8];
	x3_8 = t1;
	x3_12 = t1;
	x3_16 = false;
	x3_17 = 0u8;
	x3_18 = 0u16;
	x3_20 = 0u32;
	x3_0 = x0;
	let t2 = addrs_w(x3_0, live);
	x3_8 = x1;
	x3_12 = x2;
	x3_16 = ((0i32) != 0);
	let mut t3 = [[0u8; 24]; 32];
	let t4 = words16(x3_0);
	let t5 = words8(x3_8);
	let t6 = words8(x3_12);
	for j in 0..32 { (t3[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned((((t4[32 + j] as u64) << 32 | t4[j] as u64) as usize as *const u8)); (t3[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t5[j]); (t3[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t6[j]); (t3[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x3_16); (t3[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x3_17); (t3[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x3_18); (t3[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x3_20); }
	for j in 0..32 { { res[j] = (((t3.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `rr_number`.
#[inline(never)]
pub(super) unsafe fn i15dd7f3f1bb8c2aa(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: &mut [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let [mut x4, mut x5, mut x8, mut x3_8, mut x3_12] = [[Z; 8]; 5];
	let [mut x6, mut x7, mut x3_0] = [[Z; 16]; 3];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200)));
	let t2: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200)));
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = add64(splat64(((x0b) as usize as u64)), t3);
	let t5 = cat_w(lo(t4), hi(t4));
	let t6 = i93348e91ec15e7a7(l, lid0, live, t5, x1);
	let t7 = splat(44u32);
	let t8 = cne_r(t6, t7);
	let t9 = and_r(live, t8);
	{
		let t10 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(t9, t10, res);
		live = bic_r(live, t9);
	}
	if any(&live) {
		let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200)));
		let t12: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200)));
		let t13 = cat_w(lo(t11), lo(t12));
		let t14 = add64(splat64(((x0b) as usize as u64)), t13);
		let t15 = cat_w(lo(t14), hi(t14));
		let t16 = ibf2760d840ca6527(l, lid0, live, t15, x1);
		let t17 = iota(0u32);
		let t18 = ix_on(live, t17);
		x3_0 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t18, 24);
		let t19 = addrs_w(x3_0, live);
		let t20 = ix_on(live, t17);
		x3_8 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(8) as *const u8, t20, 24);
		let t21 = ix_on(live, t17);
		x3_12 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(12) as *const u8, t21, 24);
		x4 = x3_8;
		let t22 = clt_r(x4, x3_12);
		let t23: [uint32x4_t; 8] = lo(x4);
		let t24 = add64(x3_0, cat_w(t23, [Z; 8]));
		let t25 = lda_u8(t24, live);
		let t26 = splat(((45i32) as u32));
		let t27 = ceq_r(t25, t26);
		x5 = and_r(t22, t27);
		let t28 = clt_r(x4, x3_12);
		let t29: [uint32x4_t; 8] = lo(x4);
		let t30 = add64(x3_0, cat_w(t29, [Z; 8]));
		let t31 = lda_u8(t30, live);
		let t32 = ceq_r(t31, t26);
		let t33: [uint32x4_t; 8] = lo(x4);
		let t34 = add64(x3_0, cat_w(t33, [Z; 8]));
		let t35 = lda_u8(t34, live);
		let t36 = splat(((43i32) as u32));
		let t37 = ceq_r(t35, t36);
		let t38 = orr_r(t32, t37);
		let t39 = and_r(t28, t38);
		let t40 = and_r(live, t39);
		{
			let t41 = x4;
			x4 = sub_r(x4, t40);
		}
		let t42 = ceq_r(x4, x3_12);
		let t43 = and_r(live, t42);
		{
			let t44 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
			res = bsl_r(t43, t44, res);
			live = bic_r(live, t43);
		}
		if any(&live) {
			x6 = splat64(0u64);
			let mut t45 = [Z; 16];
			let t46 = and_r(live, x5);
			let t47 = bic_r(live, x5);
			{
				let t48 = splat64(9223372036854775808u64);
				t45 = bsl_w(t46, t48, t45);
			}
			{
				let t49 = splat64(9223372036854775807u64);
				t45 = bsl_w(t47, t49, t45);
			}
			x7 = t45;
			let mut t50 = live;
			loop {
				// Lanes part: each its own rounds.
				let t51 = clt_r(x4, x3_12);
				t50 = and_r(t50, t51);
				if !(any(&t50)) { break; }
				let t52: [uint32x4_t; 8] = lo(x4);
				let t53 = add64(x3_0, cat_w(t52, [Z; 8]));
				let t54 = lda_u8(t53, t50);
				let t55 = splat(48u32);
				x8 = sub_r(t54, t55);
				let t56 = splat(9u32);
				let t57 = cgt_r(x8, t56);
				let t58: [uint32x4_t; 8] = lo(x8);
				let t59 = sub64(x7, cat_w(t58, [Z; 8]));
				let t60 = splat(10u32);
				let (mut t61xl, mut t61xh, mut t61yl, mut t61yh) = ([0u32; 32], [0u32; 32], [0u32; 32], [0u32; 32]);
				vst1q_u32(t61xl.as_mut_ptr().add(0), t59[0]); vst1q_u32(t61xh.as_mut_ptr().add(0), t59[8]); vst1q_u32(t61yl.as_mut_ptr().add(0), t60[0]); vst1q_u32(t61yh.as_mut_ptr().add(0), Z);
				vst1q_u32(t61xl.as_mut_ptr().add(4), t59[1]); vst1q_u32(t61xh.as_mut_ptr().add(4), t59[9]); vst1q_u32(t61yl.as_mut_ptr().add(4), t60[1]); vst1q_u32(t61yh.as_mut_ptr().add(4), Z);
				vst1q_u32(t61xl.as_mut_ptr().add(8), t59[2]); vst1q_u32(t61xh.as_mut_ptr().add(8), t59[10]); vst1q_u32(t61yl.as_mut_ptr().add(8), t60[2]); vst1q_u32(t61yh.as_mut_ptr().add(8), Z);
				vst1q_u32(t61xl.as_mut_ptr().add(12), t59[3]); vst1q_u32(t61xh.as_mut_ptr().add(12), t59[11]); vst1q_u32(t61yl.as_mut_ptr().add(12), t60[3]); vst1q_u32(t61yh.as_mut_ptr().add(12), Z);
				vst1q_u32(t61xl.as_mut_ptr().add(16), t59[4]); vst1q_u32(t61xh.as_mut_ptr().add(16), t59[12]); vst1q_u32(t61yl.as_mut_ptr().add(16), t60[4]); vst1q_u32(t61yh.as_mut_ptr().add(16), Z);
				vst1q_u32(t61xl.as_mut_ptr().add(20), t59[5]); vst1q_u32(t61xh.as_mut_ptr().add(20), t59[13]); vst1q_u32(t61yl.as_mut_ptr().add(20), t60[5]); vst1q_u32(t61yh.as_mut_ptr().add(20), Z);
				vst1q_u32(t61xl.as_mut_ptr().add(24), t59[6]); vst1q_u32(t61xh.as_mut_ptr().add(24), t59[14]); vst1q_u32(t61yl.as_mut_ptr().add(24), t60[6]); vst1q_u32(t61yh.as_mut_ptr().add(24), Z);
				vst1q_u32(t61xl.as_mut_ptr().add(28), t59[7]); vst1q_u32(t61xh.as_mut_ptr().add(28), t59[15]); vst1q_u32(t61yl.as_mut_ptr().add(28), t60[7]); vst1q_u32(t61yh.as_mut_ptr().add(28), Z);
				for j in 0..32 { let q = (((t61xh[j] as u64) << 32 | t61xl[j] as u64) as u64).checked_div(((t61yh[j] as u64) << 32 | t61yl[j] as u64) as u64).unwrap_or(0) as u64; t61xl[j] = q as u32; t61xh[j] = (q >> 32) as u32; }
				let t62: [uint32x4_t; 8] = [vld1q_u32(t61xl.as_ptr().add(0)), vld1q_u32(t61xl.as_ptr().add(4)), vld1q_u32(t61xl.as_ptr().add(8)), vld1q_u32(t61xl.as_ptr().add(12)), vld1q_u32(t61xl.as_ptr().add(16)), vld1q_u32(t61xl.as_ptr().add(20)), vld1q_u32(t61xl.as_ptr().add(24)), vld1q_u32(t61xl.as_ptr().add(28))];
				let t63: [uint32x4_t; 8] = [vld1q_u32(t61xh.as_ptr().add(0)), vld1q_u32(t61xh.as_ptr().add(4)), vld1q_u32(t61xh.as_ptr().add(8)), vld1q_u32(t61xh.as_ptr().add(12)), vld1q_u32(t61xh.as_ptr().add(16)), vld1q_u32(t61xh.as_ptr().add(20)), vld1q_u32(t61xh.as_ptr().add(24)), vld1q_u32(t61xh.as_ptr().add(28))];
				let t64 = cat_w(t62, t63);
				let t65 = lt64(t64, x6);
				let t66 = orr_r(t57, t65);
				let t67 = and_r(t50, t66);
				{
					let t68 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
					res = bsl_r(t67, t68, res);
					live = bic_r(live, t67);
				}
				let t69 = and_r(t50, live);
				if any(&t69) {
					let t70 = mul64(x6, splat64(10u64));
					let t71: [uint32x4_t; 8] = lo(x8);
					let t72 = add64(t70, cat_w(t71, [Z; 8]));
					x6 = bsl_w(t69, t72, x6);
				}
				let t73 = and_r(t50, live);
				let t74 = splat(1u32);
				let t75 = add_r(x4, t74);
				let t76 = x4;
				x4 = t75;
				t50 = and_r(t50, live);
			}
			if any(&live) {
				let mut t77 = [Z; 16];
				let t78 = and_r(live, x5);
				let t79 = bic_r(live, x5);
				{
					let t80 = sub64(splat64(0u64), x6);
					t77 = bsl_w(t78, t80, t77);
				}
				{
					t77 = bsl_w(t79, x6, t77);
				}
				(*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 16]; 1]))[0] = bsl_w(live, t77, (*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 16]; 1]))[0]);
				let t81 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
				res = bsl_r(live, t81, res);
				live = bic_r(live, live);
			}
		}
	}
	res
}

/// `cache_index_room`.
#[inline(never)]
pub(super) unsafe fn i161a2983fb23b35a(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut x1 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = i957dd3e86c77cd55(l, lid0, live, x0);
	let t1 = splat(2u32);
	x1 = mul_r(t1, t0);
	let t2 = ic0f0cd35414bbaff(l, lid0, live, x0);
	let mut t3 = [Z; 8];
	let t4 = and_r(live, t2);
	let t5 = bic_r(live, t2);
	{
		let t6 = splat(16u32);
		let t7 = cgt_r(x1, t6);
		let mut t8 = [Z; 8];
		let t9 = and_r(t4, t7);
		let t10 = bic_r(t4, t7);
		{
			t8 = bsl_r(t9, x1, t8);
		}
		{
			t8 = bsl_r(t10, t6, t8);
		}
		let t11 = splat(4u32);
		let t12 = mul_r(t11, t8);
		let t13 = splat(32u32);
		let t14 = add_r(t13, t12);
		t3 = bsl_r(t4, t14, t3);
	}
	{
		let t15 = [Z; 8];
		t3 = bsl_r(t5, t15, t3);
	}
	res = t3;
	return res;
}

/// `clif_f16_columns`.
#[inline(always)]
pub(super) unsafe fn i1764ee3f651ceb98(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = (20u32).wrapping_add((4u32).wrapping_mul(x2));
	res = i6c6c446851864115(l, lid0, live, x0, &mut (*x1), t0);
	return res;
}

/// `drop_parts_drop_items_inner`.
#[inline(never)]
pub(super) unsafe fn i17ba0038f5a38762(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t0 = iota(gid0);
		let t1 = [Z; 8];
		let t2 = cne_r(t0, t1);
		let t3 = and_r(live, t2);
		{
			live = bic_r(live, t3);
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t4: bool = (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
				if t4 {
					let t5 = i1cf5822ae9a62d6d(l, lid0, live, x9);
					t4 = !(t5);
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					t6 = i83f6766475c279f2(l, lid0, live, arg0, t7, t8, x3, t9, t10);
				} else {
					t6 = 0u32;
				}
				let t11 = splat(t6);
				ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t11);
				let t12 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			ia8785de5dfb9ce94(l, lid0, live, arg5, x3);
		}
	}
}

/// `clif_f16_width`.
#[inline(always)]
pub(super) unsafe fn i17bbadc2c6bf636e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = i93ea146c657b2597(l, lid0, live, x0, x1, 16u32);
	let t1: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t0[r], vnegq_s32(vdupq_n_s32((((4u32).wrapping_mul(x2)) & 31) as i32))));
	let t2 = splat(15u32);
	res = and_r(t1, t2);
	return res;
}

/// `ord_of`.
#[inline(never)]
pub(super) unsafe fn i17c8142644adf382(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8) -> [[u8; 128]; 32] {
	let mut x5 = [[0u8; 128]; 32];
	let mut x6: u32 = 0;
	let mut x3_0: u64 = 0;
	let mut x3_8: u32 = 0;
	let mut x3_12: u32 = 0;
	let mut x4 = [Z; 16];
	let mut live = k;
	let mut res: [[u8; 128]; 32] = [[0u8; 128]; 32];
	if !any(&live) { return res; }
	x3_0 = (x2 as *const u64).read_unaligned();
	x3_8 = (x2.wrapping_add(8) as *const u32).read_unaligned();
	x3_12 = (x2.wrapping_add(12) as *const u32).read_unaligned();
	let t0 = splat64(((arg0) as usize as u64));
	let t1 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x4 = if7427150a26a82ee(l, lid0, live, t0, t1);
	let t2 = addrs_w(x4, live);
	let t3 = splat64(((arg0) as usize as u64));
	let t4 = splat((x1.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = i6521578ba54439a8(l, lid0, live, t3, t4);
	let t6 = words8(live);
	for j in 0..32 { if t6[j] != 0 { core::ptr::copy(((t5.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(64)), ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(128)) as *mut u8, 64); } }
	let t7 = splat(x3_8);
	let t8 = iota(0u32);
	let t9 = words8(t8);
	stj_u32(live, t7, |j| (((x5.as_mut_ptr() as *const u8)).wrapping_add((80u64) as usize) as *mut u8).add(t9[j] as usize * 128));
	x6 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x6) < (4u32))) { break; }
		let t10: u32;
		if ((x6) < (x3_8)) {
			t10 = (((((x3_0).wrapping_shr(((((16u32).wrapping_mul(x6)) as u64)) as u32)) as u32)) & (65535u32));
		} else {
			t10 = 0u32;
		}
		let t11 = splat(t10);
		let t12 = words8(t8);
		stj_u32(live, t11, |j| ((((x5.as_mut_ptr() as *const u8)).wrapping_add((64u64) as usize)).wrapping_add(((((x6) as u64)).wrapping_mul(4u64)) as usize) as *mut u8).add(t12[j] as usize * 128));
		let t13 = x6;
		x6 = (x6).wrapping_add(1u32);
	}
	let t14 = splat(x3_12);
	let t15 = words8(t8);
	stj_u32(live, t14, |j| (((x5.as_mut_ptr() as *const u8)).wrapping_add((88u64) as usize) as *mut u8).add(t15[j] as usize * 128));
	let t16 = i941f9256f4985a15(l, lid0, live, x4, x3_12, (x5.as_mut_ptr() as *const u8), 0u32);
	let t17 = splat(4294967295u32);
	let t18 = cne_r(t16, t17);
	let t19: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t18[r]));
	let t20 = words8(t8);
	stj_u8(live, t19, |j| (((x5.as_mut_ptr() as *const u8)).wrapping_add((120u64) as usize) as *mut u8).add(t20[j] as usize * 128));
	let t21 = ix_on(live, t8);
	let t22 = ld_u32(((x5.as_mut_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t21, 128);
	let t23 = ix_on(live, t8);
	let t24 = ld_u32(((x5.as_mut_ptr() as *const u8)).wrapping_add((32u64) as usize) as *const u8, t23, 128);
	let t25 = sub_r(t22, t24);
	let t26 = words8(t8);
	stj_u32(live, t25, |j| (((x5.as_mut_ptr() as *const u8)).wrapping_add((92u64) as usize) as *mut u8).add(t26[j] as usize * 128));
	let t27 = ix_on(live, t8);
	let t28 = ld_u32(((x5.as_mut_ptr() as *const u8)).wrapping_add((92u64) as usize) as *const u8, t27, 128);
	let t29 = splat(64u32);
	let t30 = add_r(t28, t29);
	let t31 = splat(1u32);
	let t32 = sub_r(t30, t31);
	let t33: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t32[r], vdupq_n_s32(-6)));
	let t34 = words8(t8);
	stj_u32(live, t33, |j| (((x5.as_mut_ptr() as *const u8)).wrapping_add((96u64) as usize) as *mut u8).add(t34[j] as usize * 128));
	let t35 = add64(x4, splat64(352u64));
	let t36: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((352u64) as u64 as usize));
	let t37 = ldj_u64(|j| (t36[j] as *const u8) as *const u8);
	let t38: [uint32x4_t; 8] = lo(t37);
	let t39 = splat(384u32);
	let t40 = add_r(t39, t38);
	let t41 = words8(t8);
	stj_u32(live, t40, |j| (((x5.as_mut_ptr() as *const u8)).wrapping_add((100u64) as usize) as *mut u8).add(t41[j] as usize * 128));
	let t42 = ix_on(live, t8);
	let t43 = ld_u32(((x5.as_mut_ptr() as *const u8)).wrapping_add((100u64) as usize) as *const u8, t42, 128);
	let t44 = splat(32u32);
	let t45 = add_r(t43, t44);
	let t46 = words8(t8);
	stj_u32(live, t45, |j| (((x5.as_mut_ptr() as *const u8)).wrapping_add((104u64) as usize) as *mut u8).add(t46[j] as usize * 128));
	let t47 = ix_on(live, t8);
	let t48 = ld_u32(((x5.as_mut_ptr() as *const u8)).wrapping_add((104u64) as usize) as *const u8, t47, 128);
	let t49 = ix_on(live, t8);
	let t50 = ld_u32(((x5.as_mut_ptr() as *const u8)).wrapping_add((92u64) as usize) as *const u8, t49, 128);
	let t51 = splat(4u32);
	let t52 = mul_r(t51, t50);
	let t53 = splat(7u32);
	let t54 = add_r(t52, t53);
	let t55 = splat(!(7u32));
	let t56 = and_r(t54, t55);
	let t57 = add_r(t48, t56);
	let t58 = words8(t8);
	stj_u32(live, t57, |j| (((x5.as_mut_ptr() as *const u8)).wrapping_add((108u64) as usize) as *mut u8).add(t58[j] as usize * 128));
	let t59 = ix_on(live, t8);
	let t60 = ld_u32(((x5.as_mut_ptr() as *const u8)).wrapping_add((108u64) as usize) as *const u8, t59, 128);
	let t61 = ix_on(live, t8);
	let t62 = ld_u32(((x5.as_mut_ptr() as *const u8)).wrapping_add((96u64) as usize) as *const u8, t61, 128);
	let t63 = splat(8u32);
	let t64 = mul_r(t63, t62);
	let t65 = add_r(t60, t64);
	let t66 = words8(t8);
	stj_u32(live, t65, |j| (((x5.as_mut_ptr() as *const u8)).wrapping_add((112u64) as usize) as *mut u8).add(t66[j] as usize * 128));
	let t67 = ix_on(live, t8);
	let t68 = ld_u32(((x5.as_mut_ptr() as *const u8)).wrapping_add((112u64) as usize) as *const u8, t67, 128);
	let t69 = splat(16u32);
	let t70 = add_r(t68, t69);
	let t71 = words8(t8);
	stj_u32(live, t70, |j| (((x5.as_mut_ptr() as *const u8)).wrapping_add((116u64) as usize) as *mut u8).add(t71[j] as usize * 128));
	for j in 0..32 { { res[j] = (((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(128)) as *const [u8; 128]).read_unaligned(); } }
	return res;
}

/// `delta_sort_again`.
#[inline(never)]
pub(super) unsafe fn i1841cd4003c69111(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0: [uint32x4_t; 8] = lo(x1);
	let t1 = add64(x0, cat_w(t0, [Z; 8]));
	x3 = lda_u32(t1, live);
	let t2 = cge_r(x3, x2);
	let t3 = and_r(t2, live);
	if any(&t3) {
		res = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		return res;
	}
	let t4 = splat(16u32);
	let t5 = mul_r(t4, x3);
	let t6: [uint32x4_t; 8] = lo(x1);
	let t7 = add64(x0, cat_w(t6, [Z; 8]));
	sta_u32(t7, live, t5);
	let t8 = splat(4u32);
	let t9 = add_r(x1, t8);
	let t10: [uint32x4_t; 8] = lo(t9);
	let t11 = add64(x0, cat_w(t10, [Z; 8]));
	let t12 = lda_u32(t11, live);
	let t13 = splat(1u32);
	let t14 = eor_r(t12, t13);
	sta_u32(t11, live, t14);
	let t15 = mul_r(t4, x3);
	res = clt_r(t15, x2);
	return res;
}

/// `atom_hash`.
#[inline(never)]
pub(super) unsafe fn i1981fef19e15b130(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [uint32x4_t; 16] {
	let mut x7: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6] = [[Z; 8]; 4];
	let [mut x1, mut x2] = [[Z; 16]; 2];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	x1 = splat64(2611923443488327891u64);
	let t0 = splat64(0u64);
	x2 = t0;
	let t1 = iota(x0i);
	let t2 = ix_on(live, t1);
	x3 = ld_u32((x0b).wrapping_add((8u64) as usize) as *const u8, t2, 24);
	let t3 = [Z; 8];
	x6 = t3;
	let mut t4 = live;
	loop {
		// Lanes part: each its own rounds.
		let t5 = idda34571213891e4(l, lid0, t4, x0b, x0i, &mut x3, &mut x4);
		x5 = t5;
		let t6 = cne_r(t5, t3);
		let t7 = splat(4294967295u32);
		let t8 = cne_r(x5, t7);
		let t9 = and_r(t6, t8);
		t4 = and_r(t4, t9);
		if !(any(&t4)) { break; }
		x7 = 0u32;
		let mut t10 = t4;
		loop {
			// Lanes part: each its own rounds.
			let t11 = splat(x7);
			let t12 = clt_r(t11, x5);
			t10 = and_r(t10, t12);
			if !(any(&t10)) { break; }
			let t13: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32((((8u32).wrapping_mul(x7)) & 31) as i32))));
			let t14 = splat(255u32);
			let t15 = and_r(t13, t14);
			let t16: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32)));
			let t17 = splat(8u32);
			let t18 = mul_r(t17, t16);
			let t19: [uint32x4_t; 8] = lo(t15);
			let t20: [uint32x4_t; 8] = lo(t18);
			let t21 = shlv64(cat_w(t19, [Z; 8]), t20);
			let t22 = orr_r(x2, t21);
			x2 = bsl_w(t10, t22, x2);
			let t23: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32)));
			let t24 = splat(7u32);
			let t25 = ceq_r(t23, t24);
			let t26 = and_r(t10, t25);
			{
				let t27 = ia858903c87028707(l, lid0, t26, x1, x2);
				x1 = bsl_w(t26, t27, x1);
				x2 = bsl_w(t26, t0, x2);
			}
			let t28 = and_r(t10, live);
			let t29 = x7;
			x7 = (x7).wrapping_add(1u32);
			let t30 = x6;
			x6 = sub_r(x6, t28);
		}
	}
	let t31: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32)));
	let t32 = cne_r(t31, t3);
	let t33 = and_r(live, t32);
	{
		let t34 = ia858903c87028707(l, lid0, t33, x1, x2);
		x1 = bsl_w(t33, t34, x1);
	}
	let t35 = cat_w(lo(x6), [Z; 8]);
	res = ia858903c87028707(l, lid0, live, x1, t35);
	return res;
}

/// `span_at`.
#[inline(never)]
pub(super) unsafe fn i1983d2922802057f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat(!((x2).wrapping_sub(1u32)));
	let t1 = and_r(x1, t0);
	let t2: [uint32x4_t; 8] = lo(x1);
	let t3 = add64(x0, cat_w(t2, [Z; 8]));
	let t4 = lda_u32(t3, live);
	let t5 = sx64(t4);
	let t6 = mul64(t5, splat64(((((x2) as i64)) as u64)));
	let t7: [uint32x4_t; 8] = lo(t1);
	let t8 = add64(cat_w(t7, [Z; 8]), t6);
	res = lo(t8);
	return res;
}

/// `consolidate_seal_items_inner`.
#[inline(never)]
pub(super) unsafe fn i1a192717181a11e4(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t0 = iota(gid0);
		let t1 = [Z; 8];
		let t2 = cne_r(t0, t1);
		let t3 = and_r(live, t2);
		{
			live = bic_r(live, t3);
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t4: bool = (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
				if t4 {
					let t5 = i1cf5822ae9a62d6d(l, lid0, live, x9);
					t4 = !(t5);
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					t6 = ib41bc70139ba6a39(l, lid0, live, arg0, t7, t8, x3, t9, t10);
				} else {
					t6 = 0u32;
				}
				let t11 = splat(t6);
				ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t11);
				let t12 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			ia8785de5dfb9ce94(l, lid0, live, arg5, x3);
		}
	}
}

/// `refused`.
#[inline(never)]
pub(super) unsafe fn i1a6450ccb336631b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 64);
	let t3 = add64(t2, splat64(8u64));
	let t4 = lda_u32(t3, live);
	let t5 = [Z; 8];
	res = cne_r(t4, t5);
	return res;
}

/// `merge_count_items_n`.
#[inline(never)]
pub(super) unsafe fn i1a8c1dec7d507172(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let [mut x7_12, mut x6_36] = [[Z; 8]; 2];
	let mut x8 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i6a028b45a56b99f1(l, lid0, live, arg0, x1, x2, ((0i32) != 0));
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x6_36 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36) as *const u8, t2, 40);
	let t3 = splat64(((arg0) as usize as u64));
	let t4 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = i335cdf2d5e145d93(l, lid0, live, t3, t4);
	let t6 = i07cae3d296f5f096(l, lid0, live, t5, x6_36);
	let t7 = ix_on(live, t1);
	x7_12 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(12) as *const u8, t7, 64);
	let t8 = splat64(((arg0) as usize as u64));
	let t9 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i335cdf2d5e145d93(l, lid0, live, t8, t9);
	let t10 = addrs_w(x8, live);
	res = x7_12;
	return res;
}

/// `src_arity`.
#[inline(always)]
pub(super) unsafe fn i1b542b302d69b857(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8) -> u32 {
    let a0: *const u8 = (x0.wrapping_add(16u64 as usize) as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (a0.wrapping_add(0u64 as usize) as *const u32).read_unaligned();
	return res;
}

/// `runs_sign`.
#[inline(never)]
pub(super) unsafe fn i1bcaf7f851e93a68(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(600u64));
	let t1 = lda_u64(t0, live);
	let t2 = splat(4u32);
	let t3 = mul_r(t2, x1);
	let t4: [uint32x4_t; 8] = lo(t3);
	let t5 = add64(t1, cat_w(t4, [Z; 8]));
	let t6 = add64(x0, t5);
	res = lda_u32(t6, live);
	return res;
}

/// `delta_stopped`.
#[inline(always)]
pub(super) unsafe fn i1cf5822ae9a62d6d(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let mut t0: bool = (((x0.wrapping_add((90u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
	if !t0 {
		t0 = (((x0.wrapping_add((91u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
	}
	res = t0;
	return res;
}

/// `merge_sort_items_n`.
#[inline(never)]
pub(super) unsafe fn i1d56286c7b7ddc97(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i6a028b45a56b99f1(l, lid0, live, arg0, x1, x2, ((0i32) != 0));
	let t1 = splat64(((arg0) as usize as u64));
	let t2 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i335cdf2d5e145d93(l, lid0, live, t1, t2);
	let t4 = iota(0u32);
	let t5 = ix_on(live, t4);
	let t6 = ld_u32(((t0.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t5, 40);
	let t7 = i07cae3d296f5f096(l, lid0, live, t3, t6);
	let t8 = splat64(((arg0) as usize as u64));
	let t9 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i335cdf2d5e145d93(l, lid0, live, t8, t9);
	let t10 = addrs_w(x8, live);
	res = ia36614d9a366b542(l, lid0, live, (t0.as_ptr() as *const u8), 0u32, (t7.as_ptr() as *const u8), 0u32, x5);
	return res;
}

/// `merge_places_inner`.
#[inline(never)]
pub(super) unsafe fn i1e0fcf9c8ae1f270(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x7, mut x9, mut x14] = [[Z; 8]; 3];
	let mut x12 = [Z; 16];
	let mut live = splat(u32::MAX);
	x7 = [Z; 8];
	let t0 = (gid0 >> 5);
	x8 = iee8b7f1c84c1c788(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = (arg1).wrapping_add((((((((x8).wrapping_mul(a0)) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg2 = (arg2).wrapping_add(((((((x8).wrapping_mul(a1)) as u64)) as u64 as usize as *const u8)) as usize);
	arg4 = (arg4).wrapping_add((((((((x8).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg5 = (arg5).wrapping_add((((((((x8).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	let t1 = splat(32u32);
	let t2 = mul_r(x7, t1);
	let t3 = iota(gid0);
	x9 = sub_r(t3, t2);
	let t4 = splat((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = mvn_r(t5);
	let mut t7: [uint32x4_t; 8] = t5;
	if any(&t6) {
		let t8 = i1cf5822ae9a62d6d(l, lid0, t6, arg5);
		let t9 = splat(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = bic_r(live, t7);
	}
	if any(&live) {
		let t10 = ia2aa659e5846d98b(l, lid0, live, arg0, arg1, arg2, ((0i32) != 0));
		let t11 = splat64(((arg0) as usize as u64));
		let t12 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = if7427150a26a82ee(l, lid0, live, t11, t12);
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32(((t10.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t15, 40);
		let t17 = i07cae3d296f5f096(l, lid0, live, t13, t16);
		let t18 = splat64(((arg0) as usize as u64));
		let t19 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = if7427150a26a82ee(l, lid0, live, t18, t19);
		let t20 = addrs_w(x12, live);
		let t21 = splat64(((arg0) as usize as u64));
		let t22 = splat((arg1.wrapping_add((2u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t23 = if7427150a26a82ee(l, lid0, live, t21, t22);
		let t24 = ix_on(live, t14);
		let t25 = ld_u32(((t10.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t24, 40);
		let t26 = i59cad0beffe4ce0c(l, lid0, live, (t10.as_ptr() as *const u8), 0u32);
		let t27 = ix_on(live, t14);
		let t28 = ld_u32((t26.as_ptr() as *const u8) as *const u8, t27, 184);
		let t29 = i700a268a2eaa4296(l, lid0, live, (t17.as_ptr() as *const u8), 0u32);
		let t30 = mul_r(t28, t29);
		let t31 = i543239df0bdaf391(l, lid0, live, t23, t25, t30);
		let t32 = ix_on(live, t14);
		let t33 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t32, 64);
		let t34 = ix_on(live, t14);
		let t35 = ld_u32(((t31.as_ptr() as *const u8)).wrapping_add((24u64) as usize) as *const u8, t34, 40);
		let t36 = ix_on(live, t14);
		let t37 = ld_u32(((t31.as_ptr() as *const u8)).wrapping_add((28u64) as usize) as *const u8, t36, 40);
		x14 = i2f55bcabb67d7702(l, lid0, live, t33, t1, t35, t37);
		let t38 = i8f5c2dc3a8947b95(l, lid0, live, (t17.as_ptr() as *const u8), 0u32);
		let t39 = clt_r(x9, t38);
		let t40 = and_r(live, t39);
		if any(&t40) {
			i8d3426f01fc18315(l, lid0, t40, (t10.as_ptr() as *const u8), 0u32, (t17.as_ptr() as *const u8), 0u32, x12, x9);
		}
		let t41 = i59cad0beffe4ce0c(l, lid0, live, (t10.as_ptr() as *const u8), 0u32);
		let t42 = ix_on(live, t14);
		let t43 = ld_u32((t41.as_ptr() as *const u8) as *const u8, t42, 184);
		let t44 = i700a268a2eaa4296(l, lid0, live, (t17.as_ptr() as *const u8), 0u32);
		let t45 = mul_r(t43, t44);
		let t46 = clt_r(x9, t45);
		let t47 = and_r(live, t46);
		if any(&t47) {
			let t48 = i1f937ad230ade49f(l, lid0, t47, (t10.as_ptr() as *const u8), 0u32, x12);
			ibb8569faf2525908(l, lid0, t47, x12, (t31.as_ptr() as *const u8), 0u32, (t48.as_ptr() as *const u8), 0u32, x14, x9);
		}
		let t49 = i59cad0beffe4ce0c(l, lid0, live, (t10.as_ptr() as *const u8), 0u32);
		let t50 = ix_on(live, t14);
		let t51 = ld_u32((t49.as_ptr() as *const u8) as *const u8, t50, 184);
		let t52 = i1f937ad230ade49f(l, lid0, live, (t10.as_ptr() as *const u8), 0u32, x12);
		let t53 = ix_on(live, t14);
		let t54 = ld_u32(((t52.as_ptr() as *const u8)).wrapping_add((196u64) as usize) as *const u8, t53, 200);
		let t55 = splat(1u32);
		let t56 = add_r(t54, t55);
		let t57 = mul_r(t51, t56);
		let t58 = clt_r(x9, t57);
		let t59 = and_r(live, t58);
		if any(&t59) {
			let t60 = i1f937ad230ade49f(l, lid0, t59, (t10.as_ptr() as *const u8), 0u32, x12);
			i66cdf4765abefeca(l, lid0, t59, x12, (t31.as_ptr() as *const u8), 0u32, (t60.as_ptr() as *const u8), 0u32, x14, x9);
		}
	}
}

/// `clif_f16_get`.
#[inline(never)]
pub(super) unsafe fn i1e66e9afe86b634c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: u32, x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let [mut x4, mut x5] = [[Z; 8]; 2];
	let [mut x6, mut x7] = [[Z; 16]; 2];
	let mut live = k;
	let mut res = [Z; 16];
	x4 = i17bbadc2c6bf636e(l, lid0, live, x0, x1, x2);
	let t0: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32(((10u32) & 31) as i32))));
	x5 = ifcd263dbd07d4c81(l, lid0, live, x0, x1, (1u32).wrapping_add(x2), t0);
	x6 = i782cd39214e5e9d5(l, lid0, live, x4);
	let t1 = splat(1023u32);
	let t2 = and_r(x3, t1);
	let t3 = mul_r(t2, x4);
	let t4 = i885df60e8180445f(l, lid0, live, x0, x1, x5, t3, 8u32);
	x7 = and_r(t4, x6);
	let t5 = eq64(x7, x6);
	let mut t6 = [Z; 16];
	let t7 = and_r(live, t5);
	let t8 = bic_r(live, t5);
	if any(&t7) {
		let t9: [uint32x4_t; 16];
		let t10 = bits(&t7);
		if t10.count_ones() <= 2 {
			let t11 = words16(x0);
			let t12 = words16(x1);
			let t13 = words8(x3);
			let mut t14 = [0u32; 64];
			let mut t15 = t10;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = splat64((((((t11[32 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8)) as usize as u64));
				let t17 = splat64((((((t12[32 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8)) as usize as u64));
				let t18 = splat(t13[j]);
				let t19 = i513f896305560747(l, lid0, splat(u32::MAX), t16, t17, (x2).wrapping_add(1u32), t18);
				t14[j] = vgetq_lane_u32::<0>(t19[0]);
				t14[32 + j] = vgetq_lane_u32::<0>(t19[8]);
			}
			t9 = regs16(t14);
		} else {
			t9 = i513f896305560747(l, lid0, t7, x0, x1, (x2).wrapping_add(1u32), x3);
		}
		t6 = bsl_w(t7, t9, t6);
	}
	{
		t6 = bsl_w(t8, x7, t6);
	}
	res = t6;
	return res;
}

/// `rr_child`.
#[inline(never)]
pub(super) unsafe fn i1e7126c0c8de1a5e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1: [uint32x4_t; 8], x2: u32) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	x3 = idf6e021c1225d93c(l, lid0, live, &mut (*x0), x1);
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x3, t1);
		t0 = and_r(t0, t2);
		if !(any(&t0)) { break; }
		let t3 = id9880f17ee619070(l, lid0, t0, &mut (*x0), x3);
		let t4 = splat(x2);
		let t5 = ceq_r(t3, t4);
		let t6 = and_r(t0, t5);
		{
			res = bsl_r(t6, x3, res);
			live = bic_r(live, t6);
		}
		let t7 = and_r(t0, live);
		x3 = i887486117567ae7f(l, lid0, t7, &mut (*x0), x1, x3);
		t0 = and_r(t0, live);
	}
	if any(&live) {
		let t8 = splat(4294967295u32);
		res = bsl_r(live, t8, res);
		live = bic_r(live, live);
	}
	res
}

/// `ord_a1`.
#[inline(never)]
pub(super) unsafe fn i1e8991396e1139c2(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32((x0b).wrapping_add((92u64) as usize) as *const u8, t1, 128);
	let t3 = i9955f07181bb42fb(l, lid0, live, t2);
	let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t3[r], vdupq_n_u32(1u32)));
	let t5 = [Z; 8];
	let t6 = ceq_r(t4, t5);
	let mut t7 = [Z; 8];
	let t8 = and_r(live, t6);
	let t9 = bic_r(live, t6);
	if any(&t8) {
		let t10 = ix_on(t8, t0);
		let t11 = ld_u32((x0b).wrapping_add((116u64) as usize) as *const u8, t10, 128);
		t7 = bsl_r(t8, t11, t7);
	}
	if any(&t9) {
		let t12 = ix_on(t9, t0);
		let t13 = ld_u32((x0b).wrapping_add((104u64) as usize) as *const u8, t12, 128);
		t7 = bsl_r(t9, t13, t7);
	}
	res = t7;
	return res;
}

/// `cache_find`.
#[inline(never)]
pub(super) unsafe fn i1efecec48e1ca961(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let [mut x4, mut x5, mut x6, mut x7] = [[Z; 8]; 4];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x4 = i957dd3e86c77cd55(l, lid0, live, x0);
	let t0 = [Z; 8];
	let t1 = ceq_r(x4, t0);
	let t2 = and_r(t1, live);
	if any(&t2) {
		res = splat(4294967295u32);
		return res;
	}
	x5 = i8d3a53570ff4dfc9(l, lid0, live, x0);
	let t3 = i35994010f9e71581(l, lid0, live, x1, x2, x3);
	let t4 = splat(1u32);
	let t5 = sub_r(x4, t4);
	x6 = and_r(t3, t5);
	't6: loop {
		if !(true) { break; }
		let t7 = splat(4u32);
		let t8 = mul_r(t7, x6);
		let t9 = add_r(x5, t8);
		let t10: [uint32x4_t; 8] = lo(t9);
		let t11 = add64(x0, cat_w(t10, [Z; 8]));
		x7 = lda_u32(t11, live);
		let t12 = ceq_r(x7, t0);
		let t13 = and_r(t12, live);
		if any(&t13) {
			res = splat(4294967295u32);
			return res;
		}
		let t14 = ibcffac509b54cdae(l, lid0, live, x0, x7, x1, x2, x3);
		let t15 = and_r(t14, live);
		if any(&t15) {
			res = x7;
			return res;
		}
		let t16 = add_r(x6, t4);
		let t17 = sub_r(x4, t4);
		x6 = and_r(t16, t17);
	}
	res
}

/// `consolidate_digests_items_inner`.
#[inline(never)]
pub(super) unsafe fn i1f229f74fc040d71(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t0 = iota(gid0);
		let t1 = [Z; 8];
		let t2 = cne_r(t0, t1);
		let t3 = and_r(live, t2);
		{
			live = bic_r(live, t3);
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t4: bool = (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
				if t4 {
					let t5 = i1cf5822ae9a62d6d(l, lid0, live, x9);
					t4 = !(t5);
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t11 = ibf56bb0be00d5918(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			ia8785de5dfb9ce94(l, lid0, live, arg5, x3);
		}
	}
}

/// `text_hex`.
#[inline(never)]
pub(super) unsafe fn i1f7d6104ba746771(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], mut x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x4, mut x5] = [[Z; 8]; 2];
	let mut x3 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = clt_r(x1, x2);
	let t1: [uint32x4_t; 8] = lo(x1);
	let t2 = add64(x0, cat_w(t1, [Z; 8]));
	let t3 = lda_u8(t2, live);
	let t4 = splat(((43i32) as u32));
	let t5 = ceq_r(t3, t4);
	let t6 = and_r(t0, t5);
	let t7 = and_r(live, t6);
	{
		let t8 = x1;
		x1 = sub_r(x1, t7);
	}
	let t9 = ceq_r(x1, x2);
	let t10 = and_r(live, t9);
	{
		let t11 = splat(4294967295u32);
		res = bsl_r(t10, t11, res);
		live = bic_r(live, t10);
	}
	if any(&live) {
		x3 = splat64(0u64);
		let mut t12 = live;
		loop {
			// Lanes part: each its own rounds.
			let t13 = clt_r(x1, x2);
			t12 = and_r(t12, t13);
			if !(any(&t12)) { break; }
			let t14: [uint32x4_t; 8] = lo(x1);
			let t15 = add64(x0, cat_w(t14, [Z; 8]));
			x4 = lda_u8(t15, t12);
			let t16 = splat(48u32);
			let t17 = sub_r(x4, t16);
			let t18 = splat(10u32);
			let t19 = clt_r(t17, t18);
			let mut t20 = [Z; 8];
			let t21 = and_r(t12, t19);
			let t22 = bic_r(t12, t19);
			{
				let t23 = sub_r(x4, t16);
				t20 = bsl_r(t21, t23, t20);
			}
			{
				let t24 = splat(32u32);
				let t25 = orr_r(x4, t24);
				let t26 = splat(97u32);
				let t27 = sub_r(t25, t26);
				let t28 = splat(6u32);
				let t29 = clt_r(t27, t28);
				let mut t30 = [Z; 8];
				let t31 = and_r(t22, t29);
				let t32 = bic_r(t22, t29);
				{
					let t33 = orr_r(x4, t24);
					let t34 = sub_r(t33, t26);
					let t35 = add_r(t34, t18);
					t30 = bsl_r(t31, t35, t30);
				}
				{
					let t36 = splat(16u32);
					t30 = bsl_r(t32, t36, t30);
				}
				t20 = bsl_r(t22, t30, t20);
			}
			x5 = t20;
			let t37 = splat(16u32);
			let t38 = ceq_r(x5, t37);
			let t39 = and_r(t12, t38);
			{
				let t40 = splat(4294967295u32);
				res = bsl_r(t39, t40, res);
				live = bic_r(live, t39);
			}
			let t41 = and_r(t12, live);
			if any(&t41) {
				let t42 = mul64(x3, splat64(16u64));
				let t43: [uint32x4_t; 8] = lo(x5);
				let t44 = add64(t42, cat_w(t43, [Z; 8]));
				x3 = bsl_w(t41, t44, x3);
				let t45 = lt64(splat64(4294967295u64), x3);
				let t46 = and_r(t41, t45);
				{
					let t47 = splat(4294967295u32);
					res = bsl_r(t46, t47, res);
					live = bic_r(live, t46);
				}
			}
			let t48 = and_r(t12, live);
			let t49 = splat(1u32);
			let t50 = add_r(x1, t49);
			let t51 = x1;
			x1 = t50;
			t12 = and_r(t12, live);
		}
		if any(&live) {
			let t52: [uint32x4_t; 8] = lo(x3);
			res = bsl_r(live, t52, res);
			live = bic_r(live, live);
		}
	}
	res
}

/// `ix_of`.
#[inline(never)]
pub(super) unsafe fn i1f937ad230ade49f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16]) -> [[u8; 200]; 32] {
	let [mut x2_0, mut x2_4, mut x2_8, mut x2_12, mut x2_16, mut x2_20, mut x2_24, mut x2_28, mut x2_32, mut x2_36, mut x2_40, mut x2_44, mut x2_48, mut x2_52, mut x2_56, mut x2_60, mut x2_64, mut x2_68, mut x2_72, mut x2_76, mut x2_80, mut x2_84, mut x2_88, mut x2_92, mut x2_96, mut x2_100, mut x2_104, mut x2_108, mut x2_112, mut x2_116, mut x2_120, mut x2_124, mut x2_128, mut x2_132, mut x2_136, mut x2_140, mut x2_144, mut x2_148, mut x2_152, mut x2_156, mut x2_160, mut x2_164, mut x2_168, mut x2_172, mut x2_176, mut x2_180, mut x2_184, mut x2_188, mut x2_192, mut x2_196] = [[Z; 8]; 50];
	let mut live = k;
	let mut res: [[u8; 200]; 32] = [[0u8; 200]; 32];
	if !any(&live) { return res; }
	let t0 = i59cad0beffe4ce0c(l, lid0, live, x0b, x0i);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x2_0 = ld_u32((t0.as_ptr() as *const u8) as *const u8, t2, 184);
	let t3 = ix_on(live, t1);
	x2_4 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(4) as *const u8, t3, 184);
	let t4 = ix_on(live, t1);
	x2_8 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(8) as *const u8, t4, 184);
	let t5 = ix_on(live, t1);
	x2_12 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(12) as *const u8, t5, 184);
	let t6 = ix_on(live, t1);
	x2_16 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(16) as *const u8, t6, 184);
	let t7 = ix_on(live, t1);
	x2_20 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(20) as *const u8, t7, 184);
	let t8 = ix_on(live, t1);
	x2_24 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(24) as *const u8, t8, 184);
	let t9 = ix_on(live, t1);
	x2_28 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(28) as *const u8, t9, 184);
	let t10 = ix_on(live, t1);
	x2_32 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(32) as *const u8, t10, 184);
	let t11 = ix_on(live, t1);
	x2_36 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36) as *const u8, t11, 184);
	let t12 = ix_on(live, t1);
	x2_40 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(40) as *const u8, t12, 184);
	let t13 = ix_on(live, t1);
	x2_44 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(44) as *const u8, t13, 184);
	let t14 = ix_on(live, t1);
	x2_48 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(48) as *const u8, t14, 184);
	let t15 = ix_on(live, t1);
	x2_52 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(52) as *const u8, t15, 184);
	let t16 = ix_on(live, t1);
	x2_56 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(56) as *const u8, t16, 184);
	let t17 = ix_on(live, t1);
	x2_60 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(60) as *const u8, t17, 184);
	let t18 = ix_on(live, t1);
	x2_64 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(64) as *const u8, t18, 184);
	let t19 = ix_on(live, t1);
	x2_68 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(68) as *const u8, t19, 184);
	let t20 = ix_on(live, t1);
	x2_72 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(72) as *const u8, t20, 184);
	let t21 = ix_on(live, t1);
	x2_76 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(76) as *const u8, t21, 184);
	let t22 = ix_on(live, t1);
	x2_80 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(80) as *const u8, t22, 184);
	let t23 = ix_on(live, t1);
	x2_84 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(84) as *const u8, t23, 184);
	let t24 = ix_on(live, t1);
	x2_88 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(88) as *const u8, t24, 184);
	let t25 = ix_on(live, t1);
	x2_92 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(92) as *const u8, t25, 184);
	let t26 = ix_on(live, t1);
	x2_96 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(96) as *const u8, t26, 184);
	let t27 = ix_on(live, t1);
	x2_100 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(100) as *const u8, t27, 184);
	let t28 = ix_on(live, t1);
	x2_104 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(104) as *const u8, t28, 184);
	let t29 = ix_on(live, t1);
	x2_108 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(108) as *const u8, t29, 184);
	let t30 = ix_on(live, t1);
	x2_112 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(112) as *const u8, t30, 184);
	let t31 = ix_on(live, t1);
	x2_116 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(116) as *const u8, t31, 184);
	let t32 = ix_on(live, t1);
	x2_120 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(120) as *const u8, t32, 184);
	let t33 = ix_on(live, t1);
	x2_124 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(124) as *const u8, t33, 184);
	let t34 = ix_on(live, t1);
	x2_128 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(128) as *const u8, t34, 184);
	let t35 = ix_on(live, t1);
	x2_132 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(132) as *const u8, t35, 184);
	let t36 = ix_on(live, t1);
	x2_136 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(136) as *const u8, t36, 184);
	let t37 = ix_on(live, t1);
	x2_140 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(140) as *const u8, t37, 184);
	let t38 = ix_on(live, t1);
	x2_144 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(144) as *const u8, t38, 184);
	let t39 = ix_on(live, t1);
	x2_148 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(148) as *const u8, t39, 184);
	let t40 = ix_on(live, t1);
	x2_152 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(152) as *const u8, t40, 184);
	let t41 = ix_on(live, t1);
	x2_156 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(156) as *const u8, t41, 184);
	let t42 = ix_on(live, t1);
	x2_160 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(160) as *const u8, t42, 184);
	let t43 = ix_on(live, t1);
	x2_164 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(164) as *const u8, t43, 184);
	let t44 = ix_on(live, t1);
	x2_168 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(168) as *const u8, t44, 184);
	let t45 = ix_on(live, t1);
	x2_172 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(172) as *const u8, t45, 184);
	let t46 = ix_on(live, t1);
	x2_176 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(176) as *const u8, t46, 184);
	let t47 = ix_on(live, t1);
	x2_180 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(180) as *const u8, t47, 184);
	x2_184 = i21aa605487e56a14(l, lid0, live, x1);
	x2_188 = iee18d63e4ba89977(l, lid0, live, x1, x2_184);
	let t48 = splat(8u32);
	let t49 = add_r(x2_184, t48);
	let t50: [uint32x4_t; 8] = lo(t49);
	let t51 = add64(x1, cat_w(t50, [Z; 8]));
	x2_192 = lda_u32(t51, live);
	x2_196 = splat(1u32);
	let mut t52 = live;
	loop {
		// Lanes part: each its own rounds.
		let t53 = clt_r(x2_196, x2_188);
		t52 = and_r(t52, t53);
		if !(any(&t52)) { break; }
		let t54 = splat(2u32);
		let t55 = mul_r(x2_196, t54);
		x2_196 = bsl_r(t52, t55, x2_196);
	}
	let mut t56 = [[0u8; 200]; 32];
	let t57 = words8(x2_0);
	let t58 = words8(x2_4);
	let t59 = words8(x2_8);
	let t60 = words8(x2_12);
	let t61 = words8(x2_16);
	let t62 = words8(x2_20);
	let t63 = words8(x2_24);
	let t64 = words8(x2_28);
	let t65 = words8(x2_32);
	let t66 = words8(x2_36);
	let t67 = words8(x2_40);
	let t68 = words8(x2_44);
	let t69 = words8(x2_48);
	let t70 = words8(x2_52);
	let t71 = words8(x2_56);
	let t72 = words8(x2_60);
	let t73 = words8(x2_64);
	let t74 = words8(x2_68);
	let t75 = words8(x2_72);
	let t76 = words8(x2_76);
	let t77 = words8(x2_80);
	let t78 = words8(x2_84);
	let t79 = words8(x2_88);
	let t80 = words8(x2_92);
	let t81 = words8(x2_96);
	let t82 = words8(x2_100);
	let t83 = words8(x2_104);
	let t84 = words8(x2_108);
	let t85 = words8(x2_112);
	let t86 = words8(x2_116);
	let t87 = words8(x2_120);
	let t88 = words8(x2_124);
	let t89 = words8(x2_128);
	let t90 = words8(x2_132);
	let t91 = words8(x2_136);
	let t92 = words8(x2_140);
	let t93 = words8(x2_144);
	let t94 = words8(x2_148);
	let t95 = words8(x2_152);
	let t96 = words8(x2_156);
	let t97 = words8(x2_160);
	let t98 = words8(x2_164);
	let t99 = words8(x2_168);
	let t100 = words8(x2_172);
	let t101 = words8(x2_176);
	let t102 = words8(x2_180);
	let t103 = words8(x2_184);
	let t104 = words8(x2_188);
	let t105 = words8(x2_192);
	let t106 = words8(x2_196);
	for j in 0..32 { (t56[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t57[j]); (t56[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t58[j]); (t56[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t59[j]); (t56[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t60[j]); (t56[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t61[j]); (t56[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t62[j]); (t56[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t63[j]); (t56[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t64[j]); (t56[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t65[j]); (t56[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t66[j]); (t56[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t67[j]); (t56[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t68[j]); (t56[j].as_mut_ptr().add(48) as *mut u32).write_unaligned(t69[j]); (t56[j].as_mut_ptr().add(52) as *mut u32).write_unaligned(t70[j]); (t56[j].as_mut_ptr().add(56) as *mut u32).write_unaligned(t71[j]); (t56[j].as_mut_ptr().add(60) as *mut u32).write_unaligned(t72[j]); (t56[j].as_mut_ptr().add(64) as *mut u32).write_unaligned(t73[j]); (t56[j].as_mut_ptr().add(68) as *mut u32).write_unaligned(t74[j]); (t56[j].as_mut_ptr().add(72) as *mut u32).write_unaligned(t75[j]); (t56[j].as_mut_ptr().add(76) as *mut u32).write_unaligned(t76[j]); (t56[j].as_mut_ptr().add(80) as *mut u32).write_unaligned(t77[j]); (t56[j].as_mut_ptr().add(84) as *mut u32).write_unaligned(t78[j]); (t56[j].as_mut_ptr().add(88) as *mut u32).write_unaligned(t79[j]); (t56[j].as_mut_ptr().add(92) as *mut u32).write_unaligned(t80[j]); (t56[j].as_mut_ptr().add(96) as *mut u32).write_unaligned(t81[j]); (t56[j].as_mut_ptr().add(100) as *mut u32).write_unaligned(t82[j]); (t56[j].as_mut_ptr().add(104) as *mut u32).write_unaligned(t83[j]); (t56[j].as_mut_ptr().add(108) as *mut u32).write_unaligned(t84[j]); (t56[j].as_mut_ptr().add(112) as *mut u32).write_unaligned(t85[j]); (t56[j].as_mut_ptr().add(116) as *mut u32).write_unaligned(t86[j]); (t56[j].as_mut_ptr().add(120) as *mut u32).write_unaligned(t87[j]); (t56[j].as_mut_ptr().add(124) as *mut u32).write_unaligned(t88[j]); (t56[j].as_mut_ptr().add(128) as *mut u32).write_unaligned(t89[j]); (t56[j].as_mut_ptr().add(132) as *mut u32).write_unaligned(t90[j]); (t56[j].as_mut_ptr().add(136) as *mut u32).write_unaligned(t91[j]); (t56[j].as_mut_ptr().add(140) as *mut u32).write_unaligned(t92[j]); (t56[j].as_mut_ptr().add(144) as *mut u32).write_unaligned(t93[j]); (t56[j].as_mut_ptr().add(148) as *mut u32).write_unaligned(t94[j]); (t56[j].as_mut_ptr().add(152) as *mut u32).write_unaligned(t95[j]); (t56[j].as_mut_ptr().add(156) as *mut u32).write_unaligned(t96[j]); (t56[j].as_mut_ptr().add(160) as *mut u32).write_unaligned(t97[j]); (t56[j].as_mut_ptr().add(164) as *mut u32).write_unaligned(t98[j]); (t56[j].as_mut_ptr().add(168) as *mut u32).write_unaligned(t99[j]); (t56[j].as_mut_ptr().add(172) as *mut u32).write_unaligned(t100[j]); (t56[j].as_mut_ptr().add(176) as *mut u32).write_unaligned(t101[j]); (t56[j].as_mut_ptr().add(180) as *mut u32).write_unaligned(t102[j]); (t56[j].as_mut_ptr().add(184) as *mut u32).write_unaligned(t103[j]); (t56[j].as_mut_ptr().add(188) as *mut u32).write_unaligned(t104[j]); (t56[j].as_mut_ptr().add(192) as *mut u32).write_unaligned(t105[j]); (t56[j].as_mut_ptr().add(196) as *mut u32).write_unaligned(t106[j]); }
	for j in 0..32 { { res[j] = (((t56.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(200)) as *const [u8; 200]).read_unaligned(); } }
	return res;
}

/// `sk_page_remove`.
#[inline(never)]
pub(super) unsafe fn i1f9d178f2a174124(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], mut x2: [uint32x4_t; 16]) {
	let mut x3 = [Z; 8];
	let mut x4 = [Z; 16];
	let mut live = k;
	if !any(&live) { return; }
	x3 = iaaaebcf6db95ecd5(l, lid0, live, x0, x1);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x3, t0);
	let t2 = and_r(t1, live);
	if any(&t2) {
		return;
	}
	let t3 = add64(x0, splat64(2384u64));
	let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x3[r]));
	let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x3[r]));
	let t6 = cat_w(t4, t5);
	let t7 = add64(t3, t6);
	let t8 = lda_u32(t7, live);
	x4 = cat_w(lo(t8), [Z; 8]);
	let t9 = lt64(x2, x4);
	let mut t10 = [Z; 16];
	let t11 = and_r(live, t9);
	let t12 = bic_r(live, t9);
	{
		t10 = bsl_w(t11, x2, t10);
	}
	{
		t10 = bsl_w(t12, x4, t10);
	}
	x2 = t10;
	let t13 = eq64(x2, splat64(0u64));
	let t14 = and_r(t13, live);
	if any(&t14) {
		return;
	}
	let t15 = add64(x0, splat64(40u64));
	let t16 = lda_u64(t15, live);
	let t17 = mul64(splat64(2u64), x4);
	let t18 = mul64(t17, x2);
	let t19 = mul64(x2, x2);
	let t20 = sub64(t18, t19);
	let t21 = sub64(t16, t20);
	sta_u64(t15, live, t21);
	let t22 = add64(x0, splat64(2384u64));
	let t23: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x3[r]));
	let t24: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x3[r]));
	let t25 = cat_w(t23, t24);
	let t26 = add64(t22, t25);
	let t27 = lda_u32(t26, live);
	let t28: [uint32x4_t; 8] = lo(x2);
	let t29 = sub_r(t27, t28);
	sta_u32(t26, live, t29);
	let t30 = add64(x0, splat64(2384u64));
	let t31: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x3[r]));
	let t32: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x3[r]));
	let t33 = cat_w(t31, t32);
	let t34 = add64(t30, t33);
	let t35 = lda_u32(t34, live);
	let t36 = [Z; 8];
	let t37 = ceq_r(t35, t36);
	let t38 = and_r(t37, live);
	if any(&t38) {
		let t39 = add64(x0, splat64(32u64));
		let t40 = lda_u64(t39, live);
		let t41 = t40;
		let t42 = sub64(t40, splat64(1u64));
		sta_u64(t39, live, t42);
	}
}

/// `clif_rows_len`.
#[inline(never)]
pub(super) unsafe fn i1fcb4fc3c4652dbc(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u64) -> [uint32x4_t; 8] {
	let mut x2: u64 = 0;
	let mut x3 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x2 = 0u64;
	x2 = x1;
	let t0 = add64(x0, splat64(x2));
	x3 = lda_u32(t0, live);
	res = x3;
	return res;
}

/// `kept_of`.
#[inline(never)]
pub(super) unsafe fn i20005f66b7a06cd1(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: [uint32x4_t; 16], x5: [uint32x4_t; 8], x6: *const u8, x7: [uint32x4_t; 8], x8: [uint32x4_t; 16], x9: [uint32x4_t; 8], x10: u32) -> [uint32x4_t; 8] {
    let a0: u32 = (x1.wrapping_add(4u64 as usize) as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x14: u32 = 0;
	let [mut x12, mut x13] = [[Z; 8]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i934bee8f0ae348a1(l, lid0, live, arg0, a0, x2, x4);
	x12 = [Z; 8];
	let t1 = iota(0u32);
	let t2: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(112)));
	let t3: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(112)));
	let t4 = cat_w(lo(t2), lo(t3));
	let t5 = add64(splat64((((t0.as_ptr() as *const u8)) as usize as u64)), t4);
	let t6 = cat_w(lo(t5), hi(t5));
	x13 = ib358d8040809e9c7(l, lid0, live, t6);
	let mut t7 = live;
	loop {
		// Lanes part: each its own rounds.
		let t8 = splat(4294967295u32);
		let t9 = cne_r(x13, t8);
		t7 = and_r(t7, t9);
		if !(any(&t7)) { break; }
		let mut t10 = [Z; 8];
		let t11 = i45b9c01e7336b98c(l, lid0, t7, arg0, x1, x13);
		let t12 = mvn_r(t11);
		let t13 = and_r(t7, t12);
		if any(&t13) {
			t10 = orr_r(t10, t13);
		}
		let t14: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t7[r], live[r]), t10[r]));
		if any(&t14) {
			if ((x6) != (((0u64) as u64 as usize as *const u8))) {
				x14 = 0u32;
				loop {
					// Rounds of one condition: every lane goes on.
					if !(((x14) < (x3))) { break; }
					let t15 = add_r(x7, x12);
					let t16 = splat64(((arg0) as usize as u64));
					let t17 = splat(a0);
					let t18 = splat(x14);
					let t19 = i4ac94ae4f513be3b(l, lid0, t14, t16, t17, x13, t18);
					let t20 = splat64(((x6) as usize as u64));
					i7849c5cca2f2af3c(l, lid0, t14, t20, t15, x14, t19);
					let t21 = x14;
					x14 = (x14).wrapping_add(1u32);
				}
				let t22 = add_r(x7, x12);
				let t23 = splat64(((x6) as usize as u64));
				i8354c0011105e940(l, lid0, t14, t23, t22, x5);
			}
			let t24 = ne64(x8, splat64(0u64));
			let t25 = splat(x10);
			let t26 = ceq_r(x5, t25);
			let t27 = and_r(t24, t26);
			let t28 = and_r(t14, t27);
			{
				let t29 = add_r(x9, x12);
				i570362f56da570fd(l, lid0, t28, x8, t29, x4);
			}
			let t30 = x12;
			x12 = sub_r(x12, t14);
		}
		let t31 = and_r(t7, live);
		let t32: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(112)));
		let t33: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(112)));
		let t34 = cat_w(lo(t32), lo(t33));
		let t35 = add64(splat64((((t0.as_ptr() as *const u8)) as usize as u64)), t34);
		let t36 = cat_w(lo(t35), hi(t35));
		let t37 = ib358d8040809e9c7(l, lid0, t31, t36);
		x13 = bsl_r(t31, t37, x13);
	}
	res = x12;
	return res;
}

/// `semi_change_semi_items_n`.
#[inline(always)]
pub(super) unsafe fn i208a905d179fe71c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `consolidate_pscan_items_inner`.
#[inline(never)]
pub(super) unsafe fn i208c29d923d9bf76(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t0 = iota(gid0);
		let t1 = [Z; 8];
		let t2 = cne_r(t0, t1);
		let t3 = and_r(live, t2);
		{
			live = bic_r(live, t3);
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t4: bool = (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
				if t4 {
					let t5 = i1cf5822ae9a62d6d(l, lid0, live, x9);
					t4 = !(t5);
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t11 = i7050a0de9ce7f28b(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			ia8785de5dfb9ce94(l, lid0, live, arg5, x3);
		}
	}
}

/// `atoms_end`.
#[inline(never)]
pub(super) unsafe fn i20bffeb4f84fc5fd(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = i0f08257cb9130a5f(l, lid0, live, x0, 64u32, 8u32);
	let t1 = mul64(splat64(8u64), x1);
	let t2 = add64(splat64(t0), t1);
	let t3 = cat_w(live, live);
	let t4 = and_r(t2, t3);
	let t5 = add64(splat64(((a0) as usize as u64)), t4);
	res = lda_u64(t5, live);
	return res;
}

/// `rows_rel`.
#[inline(always)]
pub(super) unsafe fn i21aa605487e56a14(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(336u64));
	let t1 = lda_u64(t0, live);
	res = lo(t1);
	return res;
}

/// `square_map_items_inner`.
#[inline(never)]
pub(super) unsafe fn i21b2cbee3336cc70(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t0 = iota(gid0);
		let t1 = [Z; 8];
		let t2 = cne_r(t0, t1);
		let t3 = and_r(live, t2);
		{
			live = bic_r(live, t3);
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t4: bool = (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
				if t4 {
					let t5 = i1cf5822ae9a62d6d(l, lid0, live, x9);
					t4 = !(t5);
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t11 = i49cede52022dae08(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			ia8785de5dfb9ce94(l, lid0, live, arg5, x3);
		}
	}
}

/// `state_live`.
#[inline(never)]
pub(super) unsafe fn i22c230e4ab4b950c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x6: u32 = 0;
	let [mut x3, mut x5] = [[Z; 8]; 2];
	let mut x4 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = i4f121740ae25353c(l, lid0, live, x0, x1, x2);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x3, t0);
	let t2 = and_r(live, t1);
	{
		let t3 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = bic_r(live, t2);
	}
	if any(&live) {
		let t4 = i6521578ba54439a8(l, lid0, live, x0, x3);
		x4 = ieec962272e514981(l, lid0, live, (t4.as_ptr() as *const u8), 0u32, x2);
		x5 = x1;
		let mut t5 = live;
		loop {
			// Lanes part: each its own rounds.
			let t6 = cne_r(x5, x3);
			t5 = and_r(t5, t6);
			if !(any(&t5)) { break; }
			let t7 = if8422deec4cd9356(l, lid0, t5, x0, x5);
			let t8 = ie2df75d2de31826b(l, lid0, t5, (t7.as_ptr() as *const u8), 0u32, x4, x2);
			let t9 = and_r(t5, t8);
			{
				let t10 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
				res = bsl_r(t9, t10, res);
				live = bic_r(live, t9);
			}
			let t11 = and_r(t5, live);
			if any(&t11) {
				let t12 = iota(0u32);
				let t13 = ix_on(t11, t12);
				x5 = ld_u32(((t7.as_ptr() as *const u8)).wrapping_add((40u64) as usize) as *const u8, t13, 64);
			}
			let t14 = and_r(t5, live);
			t5 = and_r(t5, live);
		}
		if any(&live) {
			let t15 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
			res = bsl_r(live, t15, res);
			live = bic_r(live, live);
		}
	}
	res
}

/// `parts_seal`.
#[inline(never)]
pub(super) unsafe fn i23aa696f2bdfa23e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x2: u32 = 0;
	let mut x6: u32 = 0;
	let [mut x4, mut x5] = [[Z; 8]; 2];
	let mut x3 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x2 = 1u32;
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = splat(x2);
		let t2 = clt_r(t1, x1);
		t0 = and_r(t0, t2);
		if !(any(&t0)) { break; }
		let t3 = add64(x0, splat64((((336u32).wrapping_add((8u32).wrapping_mul(x2))) as u64)));
		x3 = lda_u64(t3, t0);
		x4 = splat(x2);
		let mut t4 = t0;
		loop {
			// Lanes part: each its own rounds.
			let t5 = [Z; 8];
			let t6 = cgt_r(x4, t5);
			let t7 = splat(1u32);
			let t8 = sub_r(x4, t7);
			let t9 = splat(8u32);
			let t10 = mul_r(t9, t8);
			let t11 = splat(336u32);
			let t12 = add_r(t11, t10);
			let t13: [uint32x4_t; 8] = lo(t12);
			let t14 = add64(x0, cat_w(t13, [Z; 8]));
			let t15 = lda_u64(t14, t4);
			let t16 = lt64s(x3, t15);
			let t17 = and_r(t6, t16);
			t4 = and_r(t4, t17);
			if !(any(&t4)) { break; }
			let t18 = sub_r(x4, t7);
			let t19 = mul_r(t9, t18);
			let t20 = add_r(t11, t19);
			let t21: [uint32x4_t; 8] = lo(t20);
			let t22 = add64(x0, cat_w(t21, [Z; 8]));
			let t23 = lda_u64(t22, t4);
			let t24 = mul_r(t9, x4);
			let t25 = add_r(t11, t24);
			let t26: [uint32x4_t; 8] = lo(t25);
			let t27 = add64(x0, cat_w(t26, [Z; 8]));
			sta_u64(t27, t4, t23);
			let t28 = and_r(t4, live);
			let t29 = x4;
			x4 = add_r(x4, t28);
		}
		let t30 = splat(8u32);
		let t31 = mul_r(t30, x4);
		let t32 = splat(336u32);
		let t33 = add_r(t32, t31);
		let t34: [uint32x4_t; 8] = lo(t33);
		let t35 = add64(x0, cat_w(t34, [Z; 8]));
		sta_u64(t35, t0, x3);
		let t36 = and_r(t0, live);
		let t37 = x2;
		x2 = (x2).wrapping_add(1u32);
	}
	let t38 = [Z; 8];
	x5 = t38;
	x6 = 0u32;
	let mut t39 = live;
	loop {
		// Lanes part: each its own rounds.
		let t40 = splat(x6);
		let t41 = clt_r(t40, x1);
		t39 = and_r(t39, t41);
		if !(any(&t39)) { break; }
		let t42 = ceq_r(x5, t38);
		let t43 = add64(x0, splat64((((336u32).wrapping_add((8u32).wrapping_mul(x6))) as u64)));
		let t44 = lda_u64(t43, t39);
		let t45 = splat(1u32);
		let t46 = sub_r(x5, t45);
		let t47 = splat(8u32);
		let t48 = mul_r(t47, t46);
		let t49 = splat(336u32);
		let t50 = add_r(t49, t48);
		let t51: [uint32x4_t; 8] = lo(t50);
		let t52 = add64(x0, cat_w(t51, [Z; 8]));
		let t53 = lda_u64(t52, t39);
		let t54 = ne64(t44, t53);
		let t55 = orr_r(t42, t54);
		let t56 = and_r(t39, t55);
		{
			let t57 = add64(x0, splat64((((336u32).wrapping_add((8u32).wrapping_mul(x6))) as u64)));
			let t58 = lda_u64(t57, t56);
			let t59 = x5;
			x5 = sub_r(x5, t56);
			let t60 = mul_r(t47, t59);
			let t61 = add_r(t49, t60);
			let t62: [uint32x4_t; 8] = lo(t61);
			let t63 = add64(x0, cat_w(t62, [Z; 8]));
			sta_u64(t63, t56, t58);
		}
		let t64 = and_r(t39, live);
		let t65 = x6;
		x6 = (x6).wrapping_add(1u32);
	}
	let t66 = splat(8u32);
	let t67 = mul_r(t66, x5);
	let t68 = splat(16u32);
	let t69 = add_r(t68, t67);
	let t70 = add64(x0, splat64(320u64));
	let t71 = cat_w(lo(t69), [Z; 8]);
	sta_u64(t70, live, t71);
	let t72 = add64(x0, splat64(328u64));
	let t73 = cat_w(lo(x5), [Z; 8]);
	sta_u64(t72, live, t73);
	res = x5;
	return res;
}

/// `merge_ranges_inner`.
#[inline(never)]
pub(super) unsafe fn i23d394d47360d6f2(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x7, mut x9] = [[Z; 8]; 2];
	let mut x12 = [Z; 16];
	let mut live = splat(u32::MAX);
	x7 = [Z; 8];
	let t0 = (gid0 >> 5);
	x8 = iee8b7f1c84c1c788(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = (arg1).wrapping_add((((((((x8).wrapping_mul(a0)) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg2 = (arg2).wrapping_add(((((((x8).wrapping_mul(a1)) as u64)) as u64 as usize as *const u8)) as usize);
	arg4 = (arg4).wrapping_add((((((((x8).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg5 = (arg5).wrapping_add((((((((x8).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	let t1 = splat(32u32);
	let t2 = mul_r(x7, t1);
	let t3 = iota(gid0);
	x9 = sub_r(t3, t2);
	let t4 = splat((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = mvn_r(t5);
	let mut t7: [uint32x4_t; 8] = t5;
	if any(&t6) {
		let t8 = i1cf5822ae9a62d6d(l, lid0, t6, arg5);
		let t9 = splat(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = bic_r(live, t7);
	}
	if any(&live) {
		let t10 = ia2aa659e5846d98b(l, lid0, live, arg0, arg1, arg2, ((0i32) != 0));
		let t11 = splat64(((arg0) as usize as u64));
		let t12 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = if7427150a26a82ee(l, lid0, live, t11, t12);
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32(((t10.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t15, 40);
		let t17 = i07cae3d296f5f096(l, lid0, live, t13, t16);
		let t18 = splat64(((arg0) as usize as u64));
		let t19 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = if7427150a26a82ee(l, lid0, live, t18, t19);
		let t20 = addrs_w(x12, live);
		let t21 = splat64(((arg0) as usize as u64));
		let t22 = splat((arg1.wrapping_add((2u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t23 = if7427150a26a82ee(l, lid0, live, t21, t22);
		let t24 = ix_on(live, t14);
		let t25 = ld_u32(((t10.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t24, 40);
		let t26 = i59cad0beffe4ce0c(l, lid0, live, (t10.as_ptr() as *const u8), 0u32);
		let t27 = ix_on(live, t14);
		let t28 = ld_u32((t26.as_ptr() as *const u8) as *const u8, t27, 184);
		let t29 = i700a268a2eaa4296(l, lid0, live, (t17.as_ptr() as *const u8), 0u32);
		let t30 = mul_r(t28, t29);
		let t31 = i543239df0bdaf391(l, lid0, live, t23, t25, t30);
		let t32 = i9225d9aea2f3d601(l, lid0, live, (t10.as_ptr() as *const u8), 0u32);
		let t33 = splat(8u32);
		let t34 = add_r(t32, t33);
		let t35 = clt_r(x9, t34);
		let t36 = and_r(live, t35);
		if any(&t36) {
			let t37 = i9225d9aea2f3d601(l, lid0, t36, (t10.as_ptr() as *const u8), 0u32);
			let t38 = i5b6da504ba9f24fe(l, lid0, t36, x12, t37);
			i64e426ca231596f2(l, lid0, t36, x12, (t31.as_ptr() as *const u8), 0u32, (t38.as_ptr() as *const u8), 0u32, x9);
		}
		let t39 = i59cad0beffe4ce0c(l, lid0, live, (t10.as_ptr() as *const u8), 0u32);
		let t40 = ix_on(live, t14);
		let t41 = ld_u32((t39.as_ptr() as *const u8) as *const u8, t40, 184);
		let t42 = i700a268a2eaa4296(l, lid0, live, (t17.as_ptr() as *const u8), 0u32);
		let t43 = mul_r(t41, t42);
		let t44 = clt_r(x9, t43);
		let t45 = and_r(live, t44);
		if any(&t45) {
			let t46 = i1f937ad230ade49f(l, lid0, t45, (t10.as_ptr() as *const u8), 0u32, x12);
			let t47 = ix_on(t45, t14);
			let t48 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t47, 64);
			let t49 = ix_on(t45, t14);
			let t50 = ld_u32(((t31.as_ptr() as *const u8)).wrapping_add((24u64) as usize) as *const u8, t49, 40);
			let t51 = ix_on(t45, t14);
			let t52 = ld_u32(((t31.as_ptr() as *const u8)).wrapping_add((28u64) as usize) as *const u8, t51, 40);
			let t53 = i2f55bcabb67d7702(l, lid0, t45, t48, t1, t50, t52);
			i2f7c799406637bc1(l, lid0, t45, x12, (t31.as_ptr() as *const u8), 0u32, (t46.as_ptr() as *const u8), 0u32, t53, x9);
		}
	}
}

/// `atom_is`.
#[inline(never)]
pub(super) unsafe fn i24022a8e87342935(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: [uint32x4_t; 16], x2: *const u8) -> [uint32x4_t; 8] {
    let a0: u32 = (x2.wrapping_add(8u64 as usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u64 = 0;
	let mut x9: u32 = 0;
	let [mut x6, mut x7, mut x8] = [[Z; 8]; 3];
	let [mut x4, mut x5] = [[Z; 16]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = i0f08257cb9130a5f(l, lid0, live, x0, 88u32, 1u32);
	let t0 = eq64(x1, splat64(0u64));
	let mut t1 = [Z; 16];
	let t2 = and_r(live, t0);
	let t3 = bic_r(live, t0);
	{
		let t4 = splat64(0u64);
		t1 = bsl_w(t2, t4, t1);
	}
	if any(&t3) {
		let t5 = sub64(x1, splat64(1u64));
		let t6: [uint32x4_t; 16];
		let t7 = bits(&t3);
		if t7.count_ones() <= 2 {
			let t8 = words16(t5);
			let mut t9 = [0u32; 64];
			let mut t10 = t7;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = splat64(((t8[32 + j] as u64) << 32 | t8[j] as u64));
				let t12 = i20bffeb4f84fc5fd(l, lid0, splat(u32::MAX), x0, t11);
				t9[j] = vgetq_lane_u32::<0>(t12[0]);
				t9[32 + j] = vgetq_lane_u32::<0>(t12[8]);
			}
			t6 = regs16(t9);
		} else {
			t6 = i20bffeb4f84fc5fd(l, lid0, t3, x0, t5);
		}
		t1 = bsl_w(t3, t6, t1);
	}
	x4 = t1;
	x5 = i20bffeb4f84fc5fd(l, lid0, live, x0, x1);
	x6 = splat(a0);
	let mut t13 = live;
	loop {
		// Lanes part: each its own rounds.
		let t14 = icf1f1509d6a8377f(l, lid0, t13, x2, &mut x6, &mut x7);
		x8 = bsl_r(t13, t14, x8);
		let t15 = [Z; 8];
		let t16 = cne_r(t14, t15);
		let t17 = splat(4294967295u32);
		let t18 = cne_r(x8, t17);
		let t19 = and_r(t16, t18);
		t13 = and_r(t13, t19);
		if !(any(&t13)) { break; }
		x9 = 0u32;
		let mut t20 = t13;
		loop {
			// Lanes part: each its own rounds.
			let t21 = splat(x9);
			let t22 = clt_r(t21, x8);
			t20 = and_r(t20, t22);
			if !(any(&t20)) { break; }
			let t23 = ge64(x4, x5);
			let t24 = add64(splat64(x3), x4);
			let t25 = cat_w(t20, t20);
			let t26 = and_r(t24, t25);
			let t27 = add64(splat64(((a1) as usize as u64)), t26);
			let t28 = lda_u8(t27, t20);
			let t29: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x7[r], vnegq_s32(vdupq_n_s32((((8u32).wrapping_mul(x9)) & 31) as i32))));
			let t30 = splat(255u32);
			let t31 = and_r(t29, t30);
			let t32 = cne_r(t28, t31);
			let t33 = orr_r(t23, t32);
			let t34 = and_r(t20, t33);
			{
				let t35 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
				res = bsl_r(t34, t35, res);
				live = bic_r(live, t34);
			}
			let t36 = and_r(t20, live);
			let t37 = x9;
			x9 = (x9).wrapping_add(1u32);
			let t38 = add64(x4, splat64(1u64));
			let t39 = x4;
			x4 = bsl_w(t36, t38, x4);
			t20 = and_r(t20, live);
		}
		t13 = and_r(t13, live);
	}
	if any(&live) {
		let t40 = [Z; 8];
		let t41 = ceq_r(x8, t40);
		let t42 = eq64(x4, x5);
		let t43 = and_r(t41, t42);
		res = bsl_r(live, t43, res);
		live = bic_r(live, live);
	}
	res
}

/// `phase_dscan`.
#[inline(never)]
pub(super) unsafe fn i24d8d2a330e005be(l: &Launch, lid0: u32, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: u32, x3: u32, arg8_x4: *const u8) {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x5 = [Z; 8];
	let [mut x6, mut x9, mut x10_0, mut x10_8] = [[Z; 16]; 4];
	let mut live = splat(u32::MAX);
	let t0 = i8f5c2dc3a8947b95(l, lid0, splat(u32::MAX), x0b, x0i);
	let t1 = splat(64u32);
	let t2 = add_r(t0, t1);
	let t3 = splat(1u32);
	let t4 = sub_r(t2, t3);
	x5 = core::array::from_fn(|r| vshlq_u32(t4[r], vdupq_n_s32(-6)));
	let t5 = splat64(0u64);
	x6 = t5;
	x7 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		let t6 = splat(x7);
		let t7 = clt_r(t6, x5);
		if !(any(&t7)) { break; }
		x8 = x2.wrapping_add(x7);
		let t8 = iota(x8);
		let t9 = clt_r(t8, x5);
		let mut t10 = [Z; 16];
		let t11 = mvn_r(t9);
		if any(&t9) {
			let t12 = iota(x1i);
			let t13 = ix_on(t9, t12);
			let t14 = ld_u64(x1b as *const u8, t13, 40);
			let t15 = ix_on(t9, t12);
			let t16 = ld_u32((x1b).wrapping_add((12u64) as usize) as *const u8, t15, 40);
			let t17: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x8.wrapping_mul(8u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32)));
			let t18 = add_r(t16, t17);
			let t19: [uint32x4_t; 8] = lo(t18);
			let t20 = add64(t14, cat_w(t19, [Z; 8]));
			let t21 = lda_u64(t20, t9);
			t10 = bsl_w(t9, t21, t10);
		}
		{
			t10 = bsl_w(t11, t5, t10);
		}
		x9 = t10;
		let t22 = ic2068e7040612fbd(l, lid0, x9, x2, x3, arg8_x4);
		let t23 = iota(0u32);
		x10_0 = ld_u64((t22.as_ptr() as *const u8) as *const u8, t23, 16);
		x10_8 = ld_u64((t22.as_ptr() as *const u8).wrapping_add(8) as *const u8, t23, 16);
		let t24 = clt_r(t8, x5);
		if any(&t24) {
			let t25 = add64(x6, x10_0);
			let t26 = iota(x1i);
			let t27 = ix_on(t24, t26);
			let t28 = ld_u64(x1b as *const u8, t27, 40);
			let t29 = ix_on(t24, t26);
			let t30 = ld_u32((x1b).wrapping_add((12u64) as usize) as *const u8, t29, 40);
			let t31: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x8.wrapping_mul(8u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32)));
			let t32 = add_r(t30, t31);
			let t33: [uint32x4_t; 8] = lo(t32);
			let t34 = add64(t28, cat_w(t33, [Z; 8]));
			sta_u64(t34, t24, t25);
		}
		x6 = add64(x6, x10_8);
		x7 = (x7).wrapping_add(x3);
	}
	if (((x2) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x2) as u64) || ((0u32) as u64) > ((x2) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t35 = iota(x2);
		let t36 = [Z; 8];
		let t37 = cne_r(t35, t36);
		let t38 = and_r(live, t37);
		{
			live = bic_r(live, t38);
		}
		if any(&live) {
			let t39 = iota(x1i);
			let t40 = ix_on(live, t39);
			let t41 = ld_u64(x1b as *const u8, t40, 40);
			let t42 = ix_on(live, t39);
			let t43 = ld_u32((x1b).wrapping_add((12u64) as usize) as *const u8, t42, 40);
			let t44 = splat(8u32);
			let t45 = mul_r(t44, x5);
			let t46 = add_r(t43, t45);
			let t47: [uint32x4_t; 8] = lo(t46);
			let t48 = add64(t41, cat_w(t47, [Z; 8]));
			sta_u64(t48, live, x6);
			let t49 = iota(x0i);
			let t50 = ix_on(live, t49);
			let t51 = ld_u64(x0b as *const u8, t50, 64);
			let t52 = add64(t51, splat64(40u64));
			sta_u64(t52, live, x6);
		}
	}
}

/// `atoms_span`.
#[inline(never)]
pub(super) unsafe fn i259c5b2d5cdd4e9a(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: u32, x2: u32) -> [uint32x4_t; 16] {
	let mut x3 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64((x0b).wrapping_add((8u64) as usize) as *const u8, t1, 16);
	x3 = add64(t2, splat64(((x1) as u64)));
	let t3 = and_r(x3, splat64(!((((x2).wrapping_sub(1u32)) as u64))));
	let t4 = ix_on(live, t0);
	let t5 = ld_u64(x0b as *const u8, t4, 16);
	let t6 = add64(t5, x3);
	let t7 = lda_u32(t6, live);
	let t8 = sx64(t7);
	let t9 = mul64(t8, splat64(((((x2) as i64)) as u64)));
	res = add64(t3, t9);
	return res;
}

/// `k0_docs`.
#[inline(always)]
pub(super) unsafe fn i260a9cb7e7e91b08(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = splat64(((arg0) as usize as u64));
	let t1 = splat((((x1 as *const u64).read_unaligned()) as u32));
	res = i335cdf2d5e145d93(l, lid0, live, t0, t1);
	return res;
}

/// `k0_pass_docs_inner`.
#[inline(never)]
pub(super) unsafe fn i26e94f6fea1e5956(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x23: u32 = 0;
	let mut x26: u32 = 0;
	let [mut x11, mut x13, mut x18, mut x22, mut x24, mut x25] = [[Z; 8]; 6];
	let [mut x15, mut x16, mut x17] = [[Z; 16]; 3];
	let mut live = splat(u32::MAX);
	let t0 = [Z; 8];
	x11 = t0;
	x12 = iee8b7f1c84c1c788(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = (arg1).wrapping_add((((((((x12).wrapping_mul(a0)) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg2 = (arg2).wrapping_add(((((((x12).wrapping_mul(a1)) as u64)) as u64 as usize as *const u8)) as usize);
	arg4 = (arg4).wrapping_add((((((((x12).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg5 = (arg5).wrapping_add((((((((x12).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	let t1 = splat(x8);
	x13 = sub_r(t1, x11);
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = and_r(live, t3);
		{
			let t5 = splat((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = bic_r(t4, t6);
			let mut t8: [uint32x4_t; 8] = t6;
			if any(&t7) {
				let t9 = i1cf5822ae9a62d6d(l, lid0, t7, arg5);
				let t10 = splat(if t9 { u32::MAX } else { 0 });
				t8 = bsl_r(t7, t10, t8);
			}
			let mut t11 = [Z; 8];
			let t12 = and_r(t4, t8);
			let t13 = bic_r(t4, t8);
			{
				let t14 = splat(1u32);
				t11 = bsl_r(t12, t14, t11);
			}
			{
				t11 = bsl_r(t13, t0, t11);
			}
			let t15 = bits(&t4);
			if t15 != 0 {
			    let j = 31 - t15.leading_zeros() as usize;
			    (arg8.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t11)[j]);
			}
		}
	}
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	x14 = (((arg8.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t16 = splat64(((arg0) as usize as u64));
	let t17 = splat((arg1.wrapping_add((2u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x15 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t16, t17);
	let t18 = addrs_w(x15, splat(u32::MAX));
	x16 = i260a9cb7e7e91b08(l, lid0, splat(u32::MAX), arg0, arg2);
	let t19 = addrs_w(x16, splat(u32::MAX));
	let t20 = splat64(((arg0) as usize as u64));
	let t21 = splat((arg1.wrapping_add((13u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t20, t21);
	let t22 = addrs_w(x17, splat(u32::MAX));
	x18 = ifa3c062e7d5a68c9(l, lid0, splat(u32::MAX), x16);
	let t23 = i3ca098e3b64bf091(l, lid0, splat(u32::MAX), x18);
	let t24 = cat_w(lo(t23), [Z; 8]);
	let t25 = i47f73af11e5c728b(l, lid0, splat(u32::MAX), arg5, 2u32, t24);
	if !(t25) {
		return;
	}
	let t26 = ceq_r(x13, t0);
	let t27 = iota(x9);
	let t28 = ceq_r(t27, t0);
	let t29 = and_r(t26, t28);
	if any(&t29) {
		let t30 = splat64(((arg0) as usize as u64));
		let t31 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t32 = i335cdf2d5e145d93(l, lid0, t29, t30, t31);
		let t33 = ia2e021fc18694ff3(l, lid0, t29, t32);
		x20 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			if !(((x20) < (3u32))) { break; }
			let t34 = i5c34085571e1f6ec(l, lid0, t29, x17);
			let t35 = splat(3u32);
			let t36 = sub_r(t34, t35);
			let t37 = splat(x20);
			let t38 = add_r(t36, t37);
			let t39 = i42c2ba695c96a8c0(l, lid0, t29, x17, t38);
			let t40 = i1981fef19e15b130(l, lid0, t29, (t39.as_ptr() as *const u8), 0u32);
			let t41 = iee55da66956f179f(l, lid0, t29, (t33.as_ptr() as *const u8), 0u32, (t39.as_ptr() as *const u8), 0u32, t40);
			x22 = bsl_r(t29, t41, x22);
			let t42 = splat(4294967295u32);
			let t43 = ceq_r(x22, t42);
			let mut t44 = [Z; 8];
			let t45 = and_r(t29, t43);
			let t46 = bic_r(t29, t43);
			{
				t44 = bsl_r(t45, t0, t44);
			}
			{
				t44 = bsl_r(t46, x22, t44);
			}
			let t47 = add64(x15, splat64((((384u32).wrapping_add((4u32).wrapping_mul(x20))) as u64)));
			let t48: [usize; 32] = core::array::from_fn(|j| t18[j].wrapping_add(((((384u32).wrapping_add((4u32).wrapping_mul(x20))) as u64)) as u64 as usize));
			sta_u32(t47, t29, t44);
			let t49 = x20;
			x20 = (x20).wrapping_add(1u32);
		}
	}
	let t50 = icdd31180e52d8fa3(l, lid0, splat(u32::MAX), arg0, x16, x17, x13);
	x24 = t0;
	x25 = i98000ec6418ffc60(l, lid0, splat(u32::MAX), arg0, x16, x13);
	x26 = x9;
	let mut t51 = live;
	loop {
		// Lanes part: each its own rounds.
		let t52 = iota(x26);
		let t53 = clt_r(t52, x25);
		t51 = and_r(t51, t53);
		if !(any(&t51)) { break; }
		let t54 = iota(0u32);
		let t55: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t54[r], vdupq_n_u32(168)));
		let t56: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t54[r], vdupq_n_u32(168)));
		let t57 = cat_w(lo(t55), lo(t56));
		let t58 = add64(splat64((((t50.as_ptr() as *const u8)) as usize as u64)), t57);
		let t59 = cat_w(lo(t58), hi(t58));
		let t60 = ifdf6f5c18983262b(l, lid0, t51, t59, t52);
		let mut t61 = [Z; 8];
		let t62 = and_r(t51, t60);
		let t63 = bic_r(t51, t60);
		{
			let t64 = splat(1u32);
			t61 = bsl_r(t62, t64, t61);
		}
		{
			t61 = bsl_r(t63, t0, t61);
		}
		let t65 = add_r(x24, t61);
		x24 = bsl_r(t51, t65, x24);
		let t66 = and_r(t51, live);
		x26 = x26.wrapping_add(x10);
	}
	let t67 = i7f7a5196cb109211(l, lid0, splat(u32::MAX), x24, x9, x10, arg8);
	x24 = splat(t67);
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t68 = ceq_r(t27, t0);
		let t69 = and_r(live, t68);
		{
			let t70 = splat(4u32);
			let t71 = mul_r(t70, x13);
			let t72 = splat(400u32);
			let t73 = add_r(t72, t71);
			let t74: [uint32x4_t; 8] = lo(t73);
			let t75 = add64(x15, cat_w(t74, [Z; 8]));
			sta_u32(t75, t69, x24);
		}
	}
}

/// `refuse`.
#[inline(always)]
pub(super) unsafe fn i271033618fbe2cdf(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: u32) {
	let mut live = k;
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 64);
	let t3 = add64(t2, splat64(8u64));
	let t4 = [Z; 8];
	let t5 = splat(x1);
	let t6 = ie0d74a39cec436d4(l, lid0, live, t3, t4, t5);
}

/// `consolidate_xpasses_again_inner`.
#[inline(never)]
pub(super) unsafe fn i28636ad67bc7249e(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = [Z; 8];
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t0 = iota(gid0);
		let t1 = [Z; 8];
		let t2 = cne_r(t0, t1);
		let t3 = and_r(live, t2);
		{
			live = bic_r(live, t3);
		}
		if any(&live) {
			x7 = 0u32;
			't4: loop {
				if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
				't5: {
					x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let mut t6: bool = (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32));
					if !t6 {
						t6 = i1cf5822ae9a62d6d(l, lid0, live, x9);
					}
					if t6 {
						ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t1);
						break 't5;
					}
					let t7: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					x10 = ib135dc1c6a9887dd(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let mut t11 = [Z; 8];
					let t12 = and_r(live, x10);
					let t13 = bic_r(live, x10);
					{
						let t14 = splat(1u32);
						t11 = bsl_r(t12, t14, t11);
					}
					{
						t11 = bsl_r(t13, t1, t11);
					}
					let t15 = bits(&live);
					if t15 != 0 {
					    let j = 31 - t15.leading_zeros() as usize;
					    (x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t11)[j]);
					}
					let t16 = and_r(x10, live);
					if any(&t16) {
						(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
					}
					let mut t17 = [Z; 8];
					let t18 = and_r(live, x10);
					let t19 = bic_r(live, x10);
					if any(&t18) {
						let t20: [uint32x4_t; 8];
						let t21 = bits(&t18);
						if t21.count_ones() <= 2 {
							let mut t22 = [0u32; 32];
							let mut t23 = t21;
							while t23 != 0 {
								let j = t23.trailing_zeros() as usize;
								t23 &= t23 - 1;
								let t24: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
								let t25: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
								let t26: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
								let t27: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
								let t28 = ie8e2209fe7d4f21e(l, lid0, splat(u32::MAX), arg0, t24, t25, x3, t26, t27);
								t22[j] = vgetq_lane_u32::<0>(t28[0]);
							}
							t20 = regs8(t22);
						} else {
							let t29: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
							let t30: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
							let t31: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t32: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							t20 = ie8e2209fe7d4f21e(l, lid0, t18, arg0, t29, t30, x3, t31, t32);
						}
						t17 = bsl_r(t18, t20, t17);
					}
					{
						t17 = bsl_r(t19, t1, t17);
					}
					ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t17);
				}
				let t33 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			ia8785de5dfb9ce94(l, lid0, live, arg5, x3);
		}
	}
}

/// `runs_len`.
#[inline(never)]
pub(super) unsafe fn i2a3b7ca4d8c93477(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let [mut x1, mut x2] = [[Z; 8]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(336u64));
	x1 = lda_u32(t0, live);
	let t1 = add64(x0, splat64(332u64));
	x2 = lda_u32(t1, live);
	let t2 = clt_r(x1, x2);
	let mut t3 = [Z; 8];
	let t4 = and_r(live, t2);
	let t5 = bic_r(live, t2);
	{
		t3 = bsl_r(t4, x1, t3);
	}
	{
		t3 = bsl_r(t5, x2, t3);
	}
	res = t3;
	return res;
}

/// `named_blocks_named_blocks_inner`.
#[inline(never)]
pub(super) unsafe fn i2a53e95c3d1ace3d(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x24 = [[0u8; 12]; 32];
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x18: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x31: u32 = 0;
	let mut x15_0: u64 = 0;
	let mut x15_8: u32 = 0;
	let mut x15_12: u32 = 0;
	let mut x15_16: u32 = 0;
	let mut x15_20: u32 = 0;
	let mut x15_24: u32 = 0;
	let mut x15_28: u32 = 0;
	let mut x15_32: u32 = 0;
	let mut x15_36: u32 = 0;
	let [mut x11, mut x13, mut x19, mut x20, mut x25, mut x26, mut x27, mut x28, mut x32, mut x29_0, mut x30_0, mut x29_4, mut x30_4] = [[Z; 8]; 13];
	let [mut x16, mut x17] = [[Z; 16]; 2];
	let mut live = splat(u32::MAX);
	let t0 = [Z; 8];
	x11 = t0;
	x12 = iee8b7f1c84c1c788(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = (arg1).wrapping_add((((((((x12).wrapping_mul(a0)) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg2 = (arg2).wrapping_add(((((((x12).wrapping_mul(a1)) as u64)) as u64 as usize as *const u8)) as usize);
	arg4 = (arg4).wrapping_add((((((((x12).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg5 = (arg5).wrapping_add((((((((x12).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	let t1 = splat(x8);
	x13 = sub_r(t1, x11);
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = and_r(live, t3);
		{
			let t5 = splat((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = bic_r(t4, t6);
			let mut t8: [uint32x4_t; 8] = t6;
			if any(&t7) {
				let t9 = i1cf5822ae9a62d6d(l, lid0, t7, arg5);
				let t10 = splat(if t9 { u32::MAX } else { 0 });
				t8 = bsl_r(t7, t10, t8);
			}
			let mut t11 = [Z; 8];
			let t12 = and_r(t4, t8);
			let t13 = bic_r(t4, t8);
			{
				let t14 = splat(1u32);
				t11 = bsl_r(t12, t14, t11);
			}
			{
				t11 = bsl_r(t13, t0, t11);
			}
			let t15 = bits(&t4);
			if t15 != 0 {
			    let j = 31 - t15.leading_zeros() as usize;
			    (arg8.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t11)[j]);
			}
		}
	}
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	x14 = (((arg8.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	x15_0 = (arg2 as *const u64).read_unaligned();
	x15_8 = (arg2.wrapping_add(8) as *const u32).read_unaligned();
	x15_12 = (arg2.wrapping_add(12) as *const u32).read_unaligned();
	x15_16 = (arg2.wrapping_add(16) as *const u32).read_unaligned();
	x15_20 = (arg2.wrapping_add(20) as *const u32).read_unaligned();
	x15_24 = (arg2.wrapping_add(24) as *const u32).read_unaligned();
	x15_28 = (arg2.wrapping_add(28) as *const u32).read_unaligned();
	x15_32 = (arg2.wrapping_add(32) as *const u32).read_unaligned();
	x15_36 = (arg2.wrapping_add(36) as *const u32).read_unaligned();
	let t16 = splat64(((arg0) as usize as u64));
	let t17 = splat((arg1.wrapping_add((2u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x16 = if7427150a26a82ee(l, lid0, splat(u32::MAX), t16, t17);
	let t18 = addrs_w(x16, splat(u32::MAX));
	let t19 = splat64(((arg0) as usize as u64));
	let t20 = splat((arg1.wrapping_add((3u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = if7427150a26a82ee(l, lid0, splat(u32::MAX), t19, t20);
	let t21 = addrs_w(x17, splat(u32::MAX));
	x18 = ((x15_0) as u32);
	x19 = t0;
	x20 = t0;
	x21 = 0u32;
	x22 = if4695f1dfdeae7e0(l, lid0, splat(u32::MAX), arg0, x18);
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x21) < (x22))) { break; }
		x23 = x9.wrapping_add(x21);
		for j in 0..32 { { core::ptr::write_bytes(((x24.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(12)) as *mut u8, 0, 12); } }
		let t22 = iota(0u32);
		let t23 = words8(t22);
		stjf_u32(t0, |j| ((x24.as_mut_ptr() as *const u8) as *mut u8).add(t23[j] as usize * 12));
		let t24 = words8(t22);
		stjf_u32(t0, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u8).add(t24[j] as usize * 12));
		let t25 = words8(t22);
		stjf_u32(t0, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t25[j] as usize * 12));
		x25 = t0;
		let t26 = iota(x23);
		let t27 = splat(x22);
		let t28 = clt_r(t26, t27);
		let mut t29: [uint32x4_t; 8] = t28;
		if any(&t28) {
			let t30 = splat64(((arg0) as usize as u64));
			let t31 = splat(x18);
			let t32 = id6691f50f3c4da7c(l, lid0, t28, t30, t31, t26);
			t29 = bsl_r(t28, t32, t29);
		}
		x26 = t29;
		if any(&x26) {
			let mut t33 = [0u8; 40];
			(t33.as_mut_ptr().add(0) as *mut u64).write_unaligned(x15_0);
			(t33.as_mut_ptr().add(8) as *mut u32).write_unaligned(x15_8);
			(t33.as_mut_ptr().add(12) as *mut u32).write_unaligned(x15_12);
			(t33.as_mut_ptr().add(16) as *mut u32).write_unaligned(x15_16);
			(t33.as_mut_ptr().add(20) as *mut u32).write_unaligned(x15_20);
			(t33.as_mut_ptr().add(24) as *mut u32).write_unaligned(x15_24);
			(t33.as_mut_ptr().add(28) as *mut u32).write_unaligned(x15_28);
			(t33.as_mut_ptr().add(32) as *mut u32).write_unaligned(x15_32);
			(t33.as_mut_ptr().add(36) as *mut u32).write_unaligned(x15_36);
			let t34 = i942de7d407ce3016(l, lid0, x26, arg0, t33.as_ptr(), t26, (x24.as_mut_ptr() as *const u8), 0u32);
			x25 = bsl_r(x26, t34, x25);
		}
		let t35 = splat(1u32);
		let t36 = and_r(x25, t35);
		let t37: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x25[r], vnegq_s32(vdupq_n_s32(((1u32) & 31) as i32))));
		let t38 = and_r(t37, t35);
		let t39 = add_r(t36, t38);
		let t40: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x25[r], vnegq_s32(vdupq_n_s32(((2u32) & 31) as i32))));
		let t41 = and_r(t40, t35);
		x27 = add_r(t39, t41);
		let t42 = splat(3u32);
		let t43 = and_r(x25, t42);
		let t44 = cne_r(t43, t42);
		x28 = and_r(x26, t44);
		let t45 = i43b6a1ad53b56a4d(l, lid0, splat(u32::MAX), x27, x9, x10, arg8);
		x29_0 = ld_u32((t45.as_ptr() as *const u8) as *const u8, t22, 8);
		x29_4 = ld_u32((t45.as_ptr() as *const u8).wrapping_add(4) as *const u8, t22, 8);
		let mut t46 = [Z; 8];
		let t47 = mvn_r(x28);
		{
			t46 = bsl_r(x28, t35, t46);
		}
		{
			t46 = bsl_r(t47, t0, t46);
		}
		let t48 = i43b6a1ad53b56a4d(l, lid0, splat(u32::MAX), t46, x9, x10, arg8);
		x30_0 = ld_u32((t48.as_ptr() as *const u8) as *const u8, t22, 8);
		x30_4 = ld_u32((t48.as_ptr() as *const u8).wrapping_add(4) as *const u8, t22, 8);
		x31 = 0u32;
		x32 = t0;
		loop {
			// Rounds of one condition: every lane goes on.
			if !(((x31) < (3u32))) { break; }
			let t49: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x25[r], vnegq_s32(vdupq_n_s32(((x31) & 31) as i32))));
			let t50 = and_r(t49, t35);
			let t51 = cne_r(t50, t0);
			if any(&t51) {
				let t52 = add_r(x19, x29_0);
				let t53 = x32;
				x32 = sub_r(x32, t51);
				let t54 = add_r(t52, t53);
				let t55 = ix_on(t51, t22);
				let t56 = ld_u32(((x24.as_mut_ptr() as *const u8)).wrapping_add(((((x31) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t55, 12);
				let t57 = cat_w(lo(t56), [Z; 8]);
				i570362f56da570fd(l, lid0, t51, x16, t54, t57);
			}
			let t58 = x31;
			x31 = (x31).wrapping_add(1u32);
		}
		if any(&x28) {
			let t59 = add_r(x20, x30_0);
			let t60 = splat64(((arg0) as usize as u64));
			let t61 = splat(x18);
			let t62 = splat(x15_20);
			let t63 = i9f2ffbe713b476ba(l, lid0, x28, t60, t61, t26, t62);
			i570362f56da570fd(l, lid0, x28, x17, t59, t63);
		}
		x19 = add_r(x19, x29_4);
		x20 = add_r(x20, x30_4);
		x21 = (x21).wrapping_add(x10);
	}
	ib94e29d335e87dd6(l, lid0, splat(u32::MAX));
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t64 = iota(x9);
		let t65 = cne_r(t64, t0);
		let t66 = and_r(live, t65);
		{
			live = bic_r(live, t66);
		}
		if any(&live) {
			let t67 = i23aa696f2bdfa23e(l, lid0, live, x16, x19);
			let t68 = i23aa696f2bdfa23e(l, lid0, live, x17, x20);
		}
	}
}

/// `merge_digests_items_n`.
#[inline(never)]
pub(super) unsafe fn i2b407cdf8b5c7248(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x7: u32 = 0;
	let mut x6_36 = [Z; 8];
	let mut x8 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i6a028b45a56b99f1(l, lid0, live, arg0, x1, x2, ((0i32) != 0));
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x6_36 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36) as *const u8, t2, 40);
	let t3 = splat64(((arg0) as usize as u64));
	let t4 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = i335cdf2d5e145d93(l, lid0, live, t3, t4);
	let t6 = i07cae3d296f5f096(l, lid0, live, t5, x6_36);
	let t7 = splat64(((arg0) as usize as u64));
	let t8 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i335cdf2d5e145d93(l, lid0, live, t7, t8);
	let t9 = addrs_w(x8, live);
	let t10 = i1a6450ccb336631b(l, lid0, live, (t6.as_ptr() as *const u8), 0u32);
	let mut t11 = [Z; 8];
	let t12 = and_r(live, t10);
	let t13 = bic_r(live, t10);
	{
		let t14 = [Z; 8];
		t11 = bsl_r(t12, t14, t11);
	}
	if any(&t13) {
		let t15 = i8f5c2dc3a8947b95(l, lid0, t13, (t6.as_ptr() as *const u8), 0u32);
		let t16 = splat(64u32);
		let t17 = add_r(t15, t16);
		let t18 = splat(1u32);
		let t19 = sub_r(t17, t18);
		let t20: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t19[r], vdupq_n_s32(-6)));
		t11 = bsl_r(t13, t20, t11);
	}
	res = t11;
	return res;
}

/// `docs_of_docs_of_items_n`.
#[inline(always)]
pub(super) unsafe fn i2b9d5f1deefa73b9(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `state_get`.
#[inline(always)]
pub(super) unsafe fn i2baecd35aab42d39(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = i5c6ebbf52ebf878a(l, lid0, live, x0, x1, x2);
	let t1 = i6521578ba54439a8(l, lid0, live, x0, t0);
	res = i686f236bf213656d(l, lid0, live, (t1.as_ptr() as *const u8), 0u32, x2, x3);
	return res;
}

/// `clif_f16_slot`.
#[inline(always)]
pub(super) unsafe fn i2bdece6ee0a799c1(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	res = i1e66e9afe86b634c(l, lid0, live, x0, x1, 0u32, x2);
	return res;
}

/// `clif_rel_len`.
#[inline(never)]
pub(super) unsafe fn i2bfe064b467540b6(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u64) -> [uint32x4_t; 8] {
	let mut x2: u64 = 0;
	let mut x3: u64 = 0;
	let mut x4 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	x2 = 0u64;
	x2 = x1;
	x3 = (x2).wrapping_add(40u64);
	x4 = i1fcb4fc3c4652dbc(l, lid0, live, x0, x3);
	res = x4;
	return res;
}

