//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `ix_place`.
#[inline(never)]
pub(super) unsafe fn i3ef353d3a5136028(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8], x4: [uint32x4_t; 8], x5: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15] = [[Z; 8]; 10];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat(16u32);
	x6 = mul_r(x4, t0);
	let mut t1x = [0u32; 32];
	let mut t1y = [0u32; 32];
	for r in 0..8 { vst1q_u32(t1x.as_mut_ptr().add(4 * r), x5[r]); vst1q_u32(t1y.as_mut_ptr().add(4 * r), x6[r]); }
	for j in 0..32 { t1x[j] = (t1x[j] as u32).checked_div(t1y[j] as u32).unwrap_or(0) as u32; }
	let t2: [uint32x4_t; 8] = [vld1q_u32(t1x.as_ptr().add(0)), vld1q_u32(t1x.as_ptr().add(4)), vld1q_u32(t1x.as_ptr().add(8)), vld1q_u32(t1x.as_ptr().add(12)), vld1q_u32(t1x.as_ptr().add(16)), vld1q_u32(t1x.as_ptr().add(20)), vld1q_u32(t1x.as_ptr().add(24)), vld1q_u32(t1x.as_ptr().add(28))];
	x7 = mul_r(t2, x6);
	let mut t3x = [0u32; 32];
	let mut t3y = [0u32; 32];
	for r in 0..8 { vst1q_u32(t3x.as_mut_ptr().add(4 * r), x5[r]); vst1q_u32(t3y.as_mut_ptr().add(4 * r), x4[r]); }
	for j in 0..32 { t3x[j] = (t3x[j] as u32).checked_div(t3y[j] as u32).unwrap_or(0) as u32; }
	let t4: [uint32x4_t; 8] = [vld1q_u32(t3x.as_ptr().add(0)), vld1q_u32(t3x.as_ptr().add(4)), vld1q_u32(t3x.as_ptr().add(8)), vld1q_u32(t3x.as_ptr().add(12)), vld1q_u32(t3x.as_ptr().add(16)), vld1q_u32(t3x.as_ptr().add(20)), vld1q_u32(t3x.as_ptr().add(24)), vld1q_u32(t3x.as_ptr().add(28))];
	x8 = mul_r(t4, x4);
	let t5 = splat(4u32);
	let t6 = mul_r(t5, x5);
	let t7 = add_r(x2, t6);
	let t8: [uint32x4_t; 8] = lo(t7);
	let t9 = add64(x1, cat_w(t8, [Z; 8]));
	x9 = lda_u32(t9, live);
	let t10 = sub_r(x5, x8);
	x10 = add_r(x7, t10);
	let t11 = sub_r(x3, x7);
	let t12 = clt_r(t11, x6);
	let mut t13 = [Z; 8];
	let t14 = and_r(live, t12);
	let t15 = bic_r(live, t12);
	{
		t13 = bsl_r(t14, x3, t13);
	}
	{
		let t16 = add_r(x7, x6);
		t13 = bsl_r(t15, t16, t13);
	}
	x11 = t13;
	x12 = x7;
	let mut t17 = live;
	loop {
		// Lanes part: each its own rounds.
		let t18 = clt_r(x12, x11);
		t17 = and_r(t17, t18);
		if !(any(&t17)) { break; }
		let mut t19 = [Z; 8];
		let t20 = ceq_r(x12, x8);
		let t21 = and_r(t17, t20);
		if any(&t21) {
			t19 = orr_r(t19, t21);
		}
		let t22: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t17[r], live[r]), t19[r]));
		if any(&t22) {
			x13 = x12;
			let t23 = sub_r(x11, x12);
			let t24 = clt_r(t23, x4);
			let mut t25 = [Z; 8];
			let t26 = and_r(t22, t24);
			let t27 = bic_r(t22, t24);
			{
				t25 = bsl_r(t26, x11, t25);
			}
			{
				let t28 = add_r(x12, x4);
				t25 = bsl_r(t27, t28, t25);
			}
			x14 = t25;
			let mut t29 = t22;
			loop {
				// Lanes part: each its own rounds.
				let t30 = clt_r(x13, x14);
				t29 = and_r(t29, t30);
				if !(any(&t29)) { break; }
				let t31 = add_r(x13, x14);
				x15 = core::array::from_fn(|r| vshlq_u32(t31[r], vdupq_n_s32(-1)));
				let t32 = mul_r(t5, x15);
				let t33 = add_r(x2, t32);
				let t34: [uint32x4_t; 8] = lo(t33);
				let t35 = add64(x1, cat_w(t34, [Z; 8]));
				let t36 = lda_u32(t35, t29);
				let t37 = i49e51b4e0e2fa993(l, lid0, t29, x0b, x0i, t36, x9);
				let t38 = and_r(t29, t37);
				{
					let t39 = splat(1u32);
					let t40 = add_r(x15, t39);
					x13 = bsl_r(t38, t40, x13);
				}
				let t41 = bic_r(t29, t37);
				{
					x14 = bsl_r(t41, x15, x14);
				}
			}
			let t42 = sub_r(x13, x12);
			let t43 = add_r(x10, t42);
			x10 = bsl_r(t22, t43, x10);
		}
		let t44 = and_r(t17, live);
		let t45 = add_r(x12, x4);
		x12 = bsl_r(t44, t45, x12);
	}
	res = x10;
	return res;
}

/// `sk_sign`.
#[inline(never)]
pub(super) unsafe fn i418b6eb0f5b75b66(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = splat(1u32);
	let t1 = and_r(lo(x0), t0);
	let t2 = eq64(cat_w(t1, [Z; 8]), splat64(0u64));
	let mut t3 = [Z; 8];
	let t4 = and_r(live, t2);
	let t5 = bic_r(live, t2);
	{
		let t6 = splat(((1i32) as u32));
		t3 = bsl_r(t4, t6, t3);
	}
	{
		let t7 = splat(((-1i32) as u32));
		t3 = bsl_r(t5, t7, t3);
	}
	res = t3;
	return res;
}

/// `text_ascii`.
#[inline(never)]
pub(super) unsafe fn i41956e23d237f1ef(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: u32) -> [uint32x4_t; 8] {
	let [mut x4, mut x5] = [[Z; 8]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat(x3);
	let t1 = add_r(x1, t0);
	x4 = ic66877c3eb8a5d9c(l, lid0, live, t1, x2);
	x5 = x1;
	let mut t2 = live;
	loop {
		// Lanes part: each its own rounds.
		let t3 = clt_r(x5, x4);
		t2 = and_r(t2, t3);
		if !(any(&t2)) { break; }
		let t4: [uint32x4_t; 8] = lo(x5);
		let t5 = add64(x0, cat_w(t4, [Z; 8]));
		let t6 = lda_u8(t5, t2);
		let t7 = splat(128u32);
		let t8 = cge_r(t6, t7);
		let t9 = and_r(t2, t8);
		{
			let t10 = splat(4294967295u32);
			res = bsl_r(t9, t10, res);
			live = bic_r(live, t9);
		}
		let t11 = and_r(t2, live);
		let t12 = splat(1u32);
		let t13 = add_r(x5, t12);
		let t14 = x5;
		x5 = t13;
		t2 = and_r(t2, live);
	}
	if any(&live) {
		res = bsl_r(live, x4, res);
		live = bic_r(live, live);
	}
	res
}

/// `text_next`.
#[inline(never)]
pub(super) unsafe fn i420e63f6aa4114ac(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [[Z; 8]; 4];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = addrs_w(x1, live);
	let t1 = ldj_u32(|j| (t0[j] as *const u8) as *const u8);
	let t2 = add64(x0, splat64(12u64));
	let t3 = lda_u32(t2, live);
	let t4 = cge_r(t1, t3);
	let t5 = and_r(live, t4);
	{
		let t6 = [Z; 8];
		res = bsl_r(t5, t6, res);
		live = bic_r(live, t5);
	}
	if any(&live) {
		let t7 = addrs_w(x0, live);
		let t8 = ldj_u64(|j| (t7[j] as *const u8) as *const u8);
		let t9 = ldj_u32(|j| (t0[j] as *const u8) as *const u8);
		let t10 = t9;
		let t11 = splat(1u32);
		let t12 = add_r(t9, t11);
		sta_u32(x1, live, t12);
		let t13: [uint32x4_t; 8] = lo(t10);
		let t14 = add64(t8, cat_w(t13, [Z; 8]));
		x3 = lda_u8(t14, live);
		let t15 = add64(x0, splat64(16u64));
		let t16: [usize; 32] = core::array::from_fn(|j| t7[j].wrapping_add((16u64) as u64 as usize));
		let t17 = ldj_u8(|j| (t16[j] as *const u8) as *const u8);
		let t18: [uint32x4_t; 8] = core::array::from_fn(|r| vceqzq_u32(t17[r]));
		let t19 = splat(92u32);
		let t20 = cne_r(x3, t19);
		let t21 = orr_r(t18, t20);
		let t22 = and_r(live, t21);
		if any(&t22) {
			let t23 = splat(128u32);
			let t24 = clt_r(x3, t23);
			let mut t25 = [Z; 8];
			let t26 = and_r(t22, t24);
			let t27 = bic_r(t22, t24);
			{
				t25 = bsl_r(t26, t11, t25);
			}
			{
				let t28 = splat(224u32);
				let t29 = clt_r(x3, t28);
				let mut t30 = [Z; 8];
				let t31 = and_r(t27, t29);
				let t32 = bic_r(t27, t29);
				{
					let t33 = splat(2u32);
					t30 = bsl_r(t31, t33, t30);
				}
				{
					let t34 = splat(240u32);
					let t35 = clt_r(x3, t34);
					let mut t36 = [Z; 8];
					let t37 = and_r(t32, t35);
					let t38 = bic_r(t32, t35);
					{
						let t39 = splat(3u32);
						t36 = bsl_r(t37, t39, t36);
					}
					{
						let t40 = splat(4u32);
						t36 = bsl_r(t38, t40, t36);
					}
					t30 = bsl_r(t32, t36, t30);
				}
				t25 = bsl_r(t27, t30, t25);
			}
			x4 = t25;
			sta_u32(x2, t22, x3);
			x5 = 1u32;
			let mut t41 = t22;
			loop {
				// Lanes part: each its own rounds.
				let t42 = splat(x5);
				let t43 = clt_r(t42, x4);
				let t44 = ldj_u32(|j| (t0[j] as *const u8) as *const u8);
				let t45 = add64(x0, splat64(12u64));
				let t46: [usize; 32] = core::array::from_fn(|j| t7[j].wrapping_add((12u64) as u64 as usize));
				let t47 = ldj_u32(|j| (t46[j] as *const u8) as *const u8);
				let t48 = clt_r(t44, t47);
				let t49 = and_r(t43, t48);
				t41 = and_r(t41, t49);
				if !(any(&t41)) { break; }
				let t50 = lda_u32(x2, t41);
				let t51 = ldj_u64(|j| (t7[j] as *const u8) as *const u8);
				let t52 = ldj_u32(|j| (t0[j] as *const u8) as *const u8);
				let t53 = t52;
				let t54 = add_r(t52, t11);
				sta_u32(x1, t41, t54);
				let t55: [uint32x4_t; 8] = lo(t53);
				let t56 = add64(t51, cat_w(t55, [Z; 8]));
				let t57 = lda_u8(t56, t41);
				let t58: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t57[r], vdupq_n_s32((((8u32).wrapping_mul(x5)) & 31) as i32)));
				let t59 = orr_r(t50, t58);
				sta_u32(x2, t41, t59);
				let t60 = and_r(t41, live);
				let t61 = x5;
				x5 = (x5).wrapping_add(1u32);
			}
			res = bsl_r(t22, x4, res);
			live = bic_r(live, t22);
		}
		if any(&live) {
			let t62 = ldj_u32(|j| (t0[j] as *const u8) as *const u8);
			let t63 = add64(x0, splat64(12u64));
			let t64: [usize; 32] = core::array::from_fn(|j| t7[j].wrapping_add((12u64) as u64 as usize));
			let t65 = ldj_u32(|j| (t64[j] as *const u8) as *const u8);
			let t66 = cge_r(t62, t65);
			let t67 = and_r(live, t66);
			if any(&t67) {
				let t68 = if6f4339d55d3330b(l, lid0, t67, t19, x2);
				res = bsl_r(t67, t68, res);
				live = bic_r(live, t67);
			}
			if any(&live) {
				let t69 = ldj_u64(|j| (t7[j] as *const u8) as *const u8);
				let t70 = ldj_u32(|j| (t0[j] as *const u8) as *const u8);
				let t71 = t70;
				let t72 = add_r(t70, t11);
				sta_u32(x1, live, t72);
				let t73: [uint32x4_t; 8] = lo(t71);
				let t74 = add64(t69, cat_w(t73, [Z; 8]));
				x6 = lda_u8(t74, live);
				let t75 = [vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6)];
				let t76: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(117u32)), vdupq_n_u32(5), t75[r]));
				let t77: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(114u32)), vdupq_n_u32(4), t76[r]));
				let t78: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(116u32)), vdupq_n_u32(3), t77[r]));
				let t79: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(110u32)), vdupq_n_u32(2), t78[r]));
				let t80: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(92u32)), vdupq_n_u32(1), t79[r]));
				let t81: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(34u32)), Z, t80[r]));
				let t82 = t81;
				't83: {
					let t84: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t82[r], Z)));
					if any(&t84) {
						let t85 = splat(34u32);
						let t86 = if6f4339d55d3330b(l, lid0, t84, t85, x2);
						res = bsl_r(t84, t86, res);
						live = bic_r(live, t84);
					}
					let t87: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t82[r], vdupq_n_u32(1))));
					if any(&t87) {
						let t88 = if6f4339d55d3330b(l, lid0, t87, t19, x2);
						res = bsl_r(t87, t88, res);
						live = bic_r(live, t87);
					}
					let t89: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t82[r], vdupq_n_u32(2))));
					if any(&t89) {
						let t90 = splat(10u32);
						let t91 = if6f4339d55d3330b(l, lid0, t89, t90, x2);
						res = bsl_r(t89, t91, res);
						live = bic_r(live, t89);
					}
					let t92: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t82[r], vdupq_n_u32(3))));
					if any(&t92) {
						let t93 = splat(9u32);
						let t94 = if6f4339d55d3330b(l, lid0, t92, t93, x2);
						res = bsl_r(t92, t94, res);
						live = bic_r(live, t92);
					}
					let t95: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t82[r], vdupq_n_u32(4))));
					if any(&t95) {
						let t96 = splat(13u32);
						let t97 = if6f4339d55d3330b(l, lid0, t95, t96, x2);
						res = bsl_r(t95, t97, res);
						live = bic_r(live, t95);
					}
					let t98: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t82[r], vdupq_n_u32(5))));
					if any(&t98) {
						let t99 = i930dc5d5fcad72db(l, lid0, t98, x0, x1);
						x7 = bsl_r(t98, t99, x7);
						let t100 = splat(4294967295u32);
						let t101 = ceq_r(x7, t100);
						let mut t102 = [Z; 8];
						let t103 = and_r(t98, t101);
						let t104 = bic_r(t98, t101);
						{
							t102 = bsl_r(t103, t100, t102);
						}
						if any(&t104) {
							let t105: [uint32x4_t; 8];
							let t106 = bits(&t104);
							if t106.count_ones() <= 2 {
								let t107 = words8(x7);
								let t108 = words16(x2);
								let mut t109 = [0u32; 32];
								let mut t110 = t106;
								while t110 != 0 {
									let j = t110.trailing_zeros() as usize;
									t110 &= t110 - 1;
									let t111 = splat(t107[j]);
									let t112 = ib8b3c6d213d2d5ab(l, lid0, splat(u32::MAX), t111, (((t108[32 + j] as u64) << 32 | t108[j] as u64) as usize as *const u8));
									t109[j] = vgetq_lane_u32::<0>(t112[0]);
								}
								t105 = regs8(t109);
							} else {
								t105 = if6f4339d55d3330b(l, lid0, t104, x7, x2);
							}
							t102 = bsl_r(t104, t105, t102);
						}
						res = bsl_r(t98, t102, res);
						live = bic_r(live, t98);
					}
					let t113: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t82[r], vdupq_n_u32(6))));
					if any(&t113) {
						let t114 = ldj_u32(|j| (t0[j] as *const u8) as *const u8);
						let t115 = t114;
						let t116 = sub_r(t114, t11);
						sta_u32(x1, t113, t116);
						let t117 = if6f4339d55d3330b(l, lid0, t113, t19, x2);
						res = bsl_r(t113, t117, res);
						live = bic_r(live, t113);
					}
				}
			}
		}
	}
	res
}

/// `sk_vput`.
#[inline(never)]
pub(super) unsafe fn i429dce74af194ebf(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], mut x1: [uint32x4_t; 8], mut x2: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	loop {
		// Rounds of one condition: every lane goes on.
		let t0 = ge64(x2, splat64(128u64));
		let t1 = and_r(t0, live);
		if !(any(&t1)) { break; }
		let t2 = orr_r(x2, splat64(128u64));
		let t3: [uint32x4_t; 8] = lo(t2);
		let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t3[r], vdupq_n_u32(255)));
		let t5 = splat(1u32);
		let t6 = add_r(x1, t5);
		let t7 = x1;
		x1 = t6;
		let t8: [uint32x4_t; 8] = lo(t7);
		let t9 = add64(x0, cat_w(t8, [Z; 8]));
		sta_u8(t9, live, t4);
		x2 = shr64(x2, ((7u64) as u32));
	}
	let t10: [uint32x4_t; 8] = lo(x2);
	let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t10[r], vdupq_n_u32(255)));
	let t12 = splat(1u32);
	let t13 = add_r(x1, t12);
	let t14 = x1;
	x1 = t13;
	let t15: [uint32x4_t; 8] = lo(t14);
	let t16 = add64(x0, cat_w(t15, [Z; 8]));
	sta_u8(t16, live, t11);
	res = x1;
	return res;
}

/// `rr_lang_name`.
#[inline(never)]
pub(super) unsafe fn i42c2ba695c96a8c0(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [[u8; 24]; 32] {
	let mut x6_16: bool = false;
	let mut x6_17: u8 = 0;
	let mut x6_18: u16 = 0;
	let mut x6_20: u32 = 0;
	let [mut x2, mut x3, mut x4, mut x5, mut x6_8, mut x6_12] = [[Z; 8]; 6];
	let mut x6_0 = [Z; 16];
	let mut live = k;
	let mut res: [[u8; 24]; 32] = [[0u8; 24]; 32];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(328u64));
	x2 = lda_u32(t0, live);
	let t1 = add64(x0, splat64(332u64));
	x3 = lda_u32(t1, live);
	let t2 = splat(4u32);
	let t3 = mul_r(t2, x2);
	let t4 = splat(336u32);
	x4 = add_r(t4, t3);
	let t5 = mul_r(t2, x3);
	x5 = add_r(x4, t5);
	x6_0 = splat64((((0usize as *const u8)) as usize as u64));
	let t6 = addrs_w(x6_0, live);
	let t7 = [Z; 8];
	x6_8 = t7;
	x6_12 = t7;
	x6_16 = false;
	x6_17 = 0u8;
	x6_18 = 0u16;
	x6_20 = 0u32;
	x6_0 = x0;
	let t8 = addrs_w(x6_0, live);
	let t9 = cgt_r(x1, t7);
	let mut t10 = [Z; 8];
	let t11 = and_r(live, t9);
	let t12 = bic_r(live, t9);
	{
		let t13 = splat(1u32);
		let t14 = sub_r(x1, t13);
		let t15 = mul_r(t2, t14);
		let t16 = add_r(x4, t15);
		let t17: [uint32x4_t; 8] = lo(t16);
		let t18 = add64(x0, cat_w(t17, [Z; 8]));
		let t19 = lda_u32(t18, t11);
		t10 = bsl_r(t11, t19, t10);
	}
	{
		t10 = bsl_r(t12, t7, t10);
	}
	x6_8 = add_r(x5, t10);
	let t20 = mul_r(t2, x1);
	let t21 = add_r(x4, t20);
	let t22: [uint32x4_t; 8] = lo(t21);
	let t23 = add64(x0, cat_w(t22, [Z; 8]));
	let t24 = lda_u32(t23, live);
	x6_12 = add_r(x5, t24);
	x6_16 = ((0i32) != 0);
	let mut t25 = [[0u8; 24]; 32];
	let t26 = words16(x6_0);
	let t27 = words8(x6_8);
	let t28 = words8(x6_12);
	for j in 0..32 { (t25[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned((((t26[32 + j] as u64) << 32 | t26[j] as u64) as usize as *const u8)); (t25[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t27[j]); (t25[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t28[j]); (t25[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x6_16); (t25[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x6_17); (t25[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x6_18); (t25[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x6_20); }
	for j in 0..32 { { res[j] = (((t25.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `ukl_tg_exclusive_sum`.
#[inline(never)]
pub(super) unsafe fn i43b6a1ad53b56a4d(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: u32, x2: u32, arg8: *const u8) -> [[u8; 8]; 32] {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let [mut x8, mut x9, mut x10, mut x11, mut x12, mut x7_0, mut x7_4] = [[Z; 8]; 7];
	let mut live = k;
	let mut res: [[u8; 8]; 32] = [[0u8; 8]; 32];
	if !any(&live) { return res; }
	x4 = (x1 & 31u32);
	x5 = (x1 >> 5);
	x6 = (x2).checked_div(32u32).unwrap_or(0);
	if ((x6) <= (1u32)) {
		x8 = [Z; 8];
		let t0 = iota(x4);
		x9 = i774826ea536c5459(l, lid0, live, x0, t0, &mut x8);
		x7_0 = sub_r(x9, x0);
		x7_4 = x8;
		let mut t1 = [[0u8; 8]; 32];
		let t2 = words8(x7_0);
		let t3 = words8(x7_4);
		for j in 0..32 { (t1[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t2[j]); (t1[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t3[j]); }
		for j in 0..32 { { res[j] = (((t1.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
		return res;
	}
	let t4 = iota(x4);
	x10 = i95a17e88e8279b5e(l, lid0, live, x0, t4);
	let t5 = splat(31u32);
	let t6 = ceq_r(t4, t5);
	let t7 = and_r(live, t6);
	{
		let t8 = bits(&t7);
		if t8 != 0 {
		    let j = 31 - t8.leading_zeros() as usize;
		    (arg8.wrapping_add((((x5) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(x10)[j]);
		}
	}
	i5fd0095a33e0e8fd(l, lid0, live);
	if ((x6) <= (32u32)) {
		let t9 = splat(x6);
		let t10 = clt_r(t4, t9);
		let mut t11 = [Z; 8];
		let t12 = and_r(live, t10);
		let t13 = bic_r(live, t10);
		if any(&t12) {
			let mut t14: [uint32x4_t; 8];
			if all(&t12) {
				let t15 = (arg8 as *const u32).add((x4) as usize);
				t14 = [vld1q_u32(t15.add(0)), vld1q_u32(t15.add(4)), vld1q_u32(t15.add(8)), vld1q_u32(t15.add(12)), vld1q_u32(t15.add(16)), vld1q_u32(t15.add(20)), vld1q_u32(t15.add(24)), vld1q_u32(t15.add(28))];
			} else {
				let t16 = ix_on(t12, t4);
				let t17 = arg8 as *const u32;
				let mut t18 = [Z; 8];
				let t19 = words8(t16);
				t18 = ldj_u32(|j| t17.add(t19[j] as usize) as *const u8);
				t14 = t18;
			}
			t11 = bsl_r(t12, t14, t11);
		}
		{
			let t20 = [Z; 8];
			t11 = bsl_r(t13, t20, t11);
		}
		x11 = t11;
		x12 = i95a17e88e8279b5e(l, lid0, live, x11, t4);
		let t21 = sub_r(x12, x11);
		let t22 = splat(x5);
		let t23 = i8f398e0b44c7a106(l, lid0, live, t21, t22);
		let t24 = add_r(t23, x10);
		x7_0 = sub_r(t24, x0);
		x7_4 = i8f398e0b44c7a106(l, lid0, live, x12, t5);
	} else {
		let t25 = iota(x1);
		let t26 = [Z; 8];
		let t27 = ceq_r(t25, t26);
		let t28 = and_r(live, t27);
		{
			x13 = 0u32;
			x14 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x14) < (x6))) { break; }
				x15 = (arg8.wrapping_add((((x14) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
				if any(&t28) { (arg8.wrapping_add((((x14) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x13); }
				x13 = (x13).wrapping_add(x15);
				let t29 = x14;
				x14 = (x14).wrapping_add(1u32);
			}
			if any(&t28) { (arg8.wrapping_add((((x6) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x13); }
		}
		i5fd0095a33e0e8fd(l, lid0, live);
		let t30 = splat((arg8.wrapping_add((((x5) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t31 = add_r(t30, x10);
		x7_0 = sub_r(t31, x0);
		x7_4 = splat((arg8.wrapping_add((((x6) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	}
	i5fd0095a33e0e8fd(l, lid0, live);
	let mut t32 = [[0u8; 8]; 32];
	let t33 = words8(x7_0);
	let t34 = words8(x7_4);
	for j in 0..32 { (t32[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t33[j]); (t32[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t34[j]); }
	for j in 0..32 { { res[j] = (((t32.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
	return res;
}

/// `semi_change_semi_inner`.
#[inline(never)]
pub(super) unsafe fn i44637b37cdfb9b9c(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let [mut x11, mut x13] = [[Z; 8]; 2];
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
	let t18 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t16, t17);
	let t19 = splat64(((arg0) as usize as u64));
	let t20 = splat((arg1.wrapping_add((3u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t21 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t19, t20);
	let t22 = splat64(((arg0) as usize as u64));
	let t23 = splat((arg1.wrapping_add((4u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t24 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t22, t23);
	iee485a6fd257a607(l, lid0, arg0, arg2, ((1i32) != 0), t18, t21, t24, x9, x10, arg8, arg8_x7);
}

/// `k0_term`.
#[inline(never)]
pub(super) unsafe fn i447ca9777f6865c8(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8], x3: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x6 = [[0u8; 24]; 32];
	let mut x7 = [[0u8; 24]; 32];
	let mut x8 = [[0u8; 24]; 32];
	let mut x9 = [[0u8; 16]; 32];
	let mut x4 = [Z; 8];
	let mut x5 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200)));
	let t2: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200)));
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = add64(splat64(((x0b) as usize as u64)), t3);
	let t5 = cat_w(lo(t4), hi(t4));
	x4 = i93348e91ec15e7a7(l, lid0, live, t5, x2);
	let t6 = splat(42u32);
	let t7 = ceq_r(x4, t6);
	let t8 = and_r(live, t7);
	if any(&t8) {
		loop {
			let t9 = words8(t8);
			for j in 0..32 { if t9[j] != 0 { core::ptr::write_bytes(((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
			let t10 = ix_on(t8, t0);
			let t11 = ld_u64((x0b).wrapping_add((168u64) as usize) as *const u8, t10, 200);
			let t12 = iota(0u32);
			let t13 = words8(t12);
			stj_u64(t8, t11, |j| ((x6.as_mut_ptr() as *const u8) as *mut u8).add(t13[j] as usize * 24));
			let t14 = cat_w(lo(x2), [Z; 8]);
			let t15 = words8(t12);
			stj_u64(t8, t14, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t15[j] as usize * 24));
			let t16 = i039c6aea1a4f3fb1(l, lid0, t8, x0b, x0i, x2);
			let t17 = words8(t12);
			stj_u64(t8, t16, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t17[j] as usize * 24));
			let t18: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t12[r], vdupq_n_u32(24)));
			let t19: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t12[r], vdupq_n_u32(24)));
			let t20 = cat_w(lo(t18), lo(t19));
			let t21 = add64(splat64((((x6.as_mut_ptr() as *const u8)) as usize as u64)), t20);
			let t22 = cat_w(lo(t21), hi(t21));
			ib4accc27c4548351(l, lid0, t8, x1b, x1i, 3u32, t22);
			if !(((0i32) != 0)) { break; }
		}
	}
	let t23 = bic_r(live, t7);
	if any(&t23) {
		let t24 = splat(46u32);
		let t25 = ceq_r(x4, t24);
		let t26 = and_r(t23, t25);
		if any(&t26) {
			let t27 = icf04bbb3d932b561(l, lid0, t26, x0b, x0i, x2);
			let t28 = [Z; 8];
			let t29 = ceq_r(t27, t28);
			let t30 = and_r(t26, t29);
			if any(&t30) {
				let mut t31 = t30;
				loop {
					(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t31, x2, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
					res = bsl_r(t31, t28, res);
					live = bic_r(live, t31);
					t31 = and_r(t31, live);
					if any(&t31) {
						let t32 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
						t31 = and_r(t31, t32);
					}
					if !(any(&t31)) { break; }
				}
			}
			let t33 = and_r(t26, live);
			if any(&t33) {
				loop {
					let t34 = words8(t33);
					for j in 0..32 { if t34[j] != 0 { core::ptr::write_bytes(((x7.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
					let t35 = ix_on(t33, t0);
					let t36 = ld_u64((x0b).wrapping_add((168u64) as usize) as *const u8, t35, 200);
					let t37 = iota(0u32);
					let t38 = words8(t37);
					stj_u64(t33, t36, |j| ((x7.as_mut_ptr() as *const u8) as *mut u8).add(t38[j] as usize * 24));
					let t39 = cat_w(lo(x2), [Z; 8]);
					let t40 = words8(t37);
					stj_u64(t33, t39, |j| ((x7.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t40[j] as usize * 24));
					let t41 = icf04bbb3d932b561(l, lid0, t33, x0b, x0i, x2);
					let t42 = cat_w(lo(t41), [Z; 8]);
					let t43 = words8(t37);
					stj_u64(t33, t42, |j| ((x7.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t43[j] as usize * 24));
					let t44: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t37[r], vdupq_n_u32(24)));
					let t45: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t37[r], vdupq_n_u32(24)));
					let t46 = cat_w(lo(t44), lo(t45));
					let t47 = add64(splat64((((x7.as_mut_ptr() as *const u8)) as usize as u64)), t46);
					let t48 = cat_w(lo(t47), hi(t47));
					ib4accc27c4548351(l, lid0, t33, x1b, x1i, 4u32, t48);
					if !(((0i32) != 0)) { break; }
				}
			}
		}
		let t49 = bic_r(t23, t25);
		if any(&t49) {
			let t50 = splat(44u32);
			let t51 = ceq_r(x4, t50);
			let t52 = and_r(t49, t51);
			if any(&t52) {
				let t53 = i15dd7f3f1bb8c2aa(l, lid0, t52, x0b, x0i, x2, &mut x5);
				let t54 = mvn_r(t53);
				let t55 = and_r(t52, t54);
				if any(&t55) {
					let mut t56 = t55;
					loop {
						(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t56, x2, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
						let t57 = splat(1u32);
						res = bsl_r(t56, t57, res);
						live = bic_r(live, t56);
						t56 = and_r(t56, live);
						if any(&t56) {
							let t58 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
							t56 = and_r(t56, t58);
						}
						if !(any(&t56)) { break; }
					}
				}
				let t59 = and_r(t52, live);
				if any(&t59) {
					loop {
						let t60 = words8(t59);
						for j in 0..32 { if t60[j] != 0 { core::ptr::write_bytes(((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
						let t61 = ix_on(t59, t0);
						let t62 = ld_u64((x0b).wrapping_add((168u64) as usize) as *const u8, t61, 200);
						let t63 = iota(0u32);
						let t64 = words8(t63);
						stj_u64(t59, t62, |j| ((x8.as_mut_ptr() as *const u8) as *mut u8).add(t64[j] as usize * 24));
						let t65 = cat_w(lo(x2), [Z; 8]);
						let t66 = words8(t63);
						stj_u64(t59, t65, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t66[j] as usize * 24));
						let t67 = words8(t63);
						stj_u64(t59, x5, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t67[j] as usize * 24));
						let t68: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t63[r], vdupq_n_u32(24)));
						let t69: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t63[r], vdupq_n_u32(24)));
						let t70 = cat_w(lo(t68), lo(t69));
						let t71 = add64(splat64((((x8.as_mut_ptr() as *const u8)) as usize as u64)), t70);
						let t72 = cat_w(lo(t71), hi(t71));
						ib4accc27c4548351(l, lid0, t59, x1b, x1i, 5u32, t72);
						if !(((0i32) != 0)) { break; }
					}
				}
			}
			let t73 = bic_r(t49, t51);
			if any(&t73) {
				let t74 = splat(43u32);
				let t75 = ceq_r(x4, t74);
				let t76 = and_r(t73, t75);
				if any(&t76) {
					loop {
						let t77 = words8(t76);
						for j in 0..32 { if t77[j] != 0 { core::ptr::write_bytes(((x9.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(16)) as *mut u8, 0, 16); } }
						let t78 = ix_on(t76, t0);
						let t79 = ld_u64((x0b).wrapping_add((168u64) as usize) as *const u8, t78, 200);
						let t80 = iota(0u32);
						let t81 = words8(t80);
						stj_u64(t76, t79, |j| ((x9.as_mut_ptr() as *const u8) as *mut u8).add(t81[j] as usize * 16));
						let t82 = cat_w(lo(x2), [Z; 8]);
						let t83 = words8(t80);
						stj_u64(t76, t82, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t83[j] as usize * 16));
						let t84: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(t80[r]));
						let t85: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(t80[r]));
						let t86 = cat_w(t84, t85);
						let t87 = add64(splat64((((x9.as_mut_ptr() as *const u8)) as usize as u64)), t86);
						let t88 = cat_w(lo(t87), hi(t87));
						ib4accc27c4548351(l, lid0, t76, x1b, x1i, 6u32, t88);
						if !(((0i32) != 0)) { break; }
					}
				}
				let t89 = bic_r(t73, t75);
				if any(&t89) {
					let mut t90 = t89;
					loop {
						(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t90, x2, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
						let t91 = splat(2u32);
						res = bsl_r(t90, t91, res);
						live = bic_r(live, t90);
						t90 = and_r(t90, live);
						if any(&t90) {
							let t92 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
							t90 = and_r(t90, t92);
						}
						if !(any(&t90)) { break; }
					}
				}
			}
		}
	}
	if any(&live) {
		let t93 = splat(4294967295u32);
		res = bsl_r(live, t93, res);
		live = bic_r(live, live);
	}
	res
}

/// `ukl_atomic_add`.
#[inline(always)]
pub(super) unsafe fn i4495698c5e742f9c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = words16(x0);
	let t1 = words8(x1);
	let mut t2 = [0u32; 32];
	let t3 = words8(live);
	for j in 0..32 { if t3[j] != 0 { t2[j] = AtomicU32::from_ptr(((((t0[32 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32)).fetch_add((t1[j] as u32), Relaxed) as u32; } }
	return res;
}

/// `runs_claim`.
#[inline(never)]
pub(super) unsafe fn i453bbed9668886f2(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x2, mut x3] = [[Z; 8]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(332u64));
	x2 = lda_u32(t0, live);
	let t1 = add64(x0, splat64(336u64));
	x3 = i80271ceade114d9a(l, lid0, live, t1, x1);
	let t2 = add_r(x3, x1);
	let t3 = cgt_r(t2, x2);
	let t4 = and_r(live, t3);
	if any(&t4) {
		let t5 = add64(x0, splat64(340u64));
		let t6 = add_r(x3, x1);
		let t7 = cgt_r(x3, x2);
		let mut t8 = [Z; 8];
		let t9 = and_r(t4, t7);
		let t10 = bic_r(t4, t7);
		{
			t8 = bsl_r(t9, x3, t8);
		}
		{
			t8 = bsl_r(t10, x2, t8);
		}
		let t11 = sub_r(t6, t8);
		let t12 = i4495698c5e742f9c(l, lid0, t4, t5, t11);
		let t13 = splat(4294967295u32);
		res = bsl_r(t4, t13, res);
		live = bic_r(live, t4);
	}
	if any(&live) {
		res = bsl_r(live, x3, res);
		live = bic_r(live, live);
	}
	res
}

/// `bi_kept`.
#[inline(never)]
pub(super) unsafe fn i45b9c01e7336b98c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
    let a0: u32 = (x1 as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(4u64 as usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat64(((arg0) as usize as u64));
	let t1 = splat(a0);
	let t2 = i22c230e4ab4b950c(l, lid0, live, t0, t1, x2);
	let t3 = and_r(live, t2);
	let mut t4: [uint32x4_t; 8] = t2;
	if any(&t3) {
		let t5 = splat64(((arg0) as usize as u64));
		let t6 = splat(a1);
		let t7 = i22c230e4ab4b950c(l, lid0, t3, t5, t6, x2);
		t4 = bsl_r(t3, t7, t4);
	}
	res = t4;
	return res;
}

/// `state_live`.
#[inline(never)]
pub(super) unsafe fn i462db0721699d22d(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x6: u32 = 0;
	let [mut x3, mut x5] = [[Z; 8]; 2];
	let mut x4 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = i5c6ebbf52ebf878a(l, lid0, live, x0, x1, x2);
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
		x4 = i752cf2ddc3613c06(l, lid0, live, (t4.as_ptr() as *const u8), 0u32, x2);
		x5 = x1;
		let mut t5 = live;
		loop {
			// Lanes part: each its own rounds.
			let t6 = cne_r(x5, x3);
			t5 = and_r(t5, t6);
			if !(any(&t5)) { break; }
			let t7 = i6521578ba54439a8(l, lid0, t5, x0, x5);
			let t8 = id672da3831c92995(l, lid0, t5, (t7.as_ptr() as *const u8), 0u32, x4, x2);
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

/// `clif_f16_checkpoint`.
#[inline(never)]
pub(super) unsafe fn i4631c6e7df163db5(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let [mut x3, mut x4] = [[Z; 8]; 2];
	let mut live = k;
	let mut res = [Z; 16];
	x3 = i17bbadc2c6bf636e(l, lid0, live, x0, x1, 3u32);
	let t0: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x2[r], vnegq_s32(vdupq_n_s32(((7u32) & 31) as i32))));
	x4 = ifcd263dbd07d4c81(l, lid0, live, x0, x1, 4u32, t0);
	let t1 = splat(((1024u32).checked_div(8u32).unwrap_or(0)).wrapping_sub(1u32));
	let t2 = and_r(x2, t1);
	let t3 = mul_r(t2, x3);
	let t4 = i885df60e8180445f(l, lid0, live, x0, x1, x4, t3, 8u32);
	let t5 = i782cd39214e5e9d5(l, lid0, live, x3);
	res = and_r(t4, t5);
	return res;
}

/// `rel_own`.
#[inline(always)]
pub(super) unsafe fn i46a8b681fd0a900f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = splat(40u32);
	let t1 = add_r(x1, t0);
	let t2 = cat_w(lo(t1), [Z; 8]);
	res = id3fea57fd1465787(l, lid0, live, x0, t2, x2, x3);
	return res;
}

/// `merge_place_items_inner`.
#[inline(never)]
pub(super) unsafe fn i4703beba12f95070(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = if18ab10bcd7c904f(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `clif_t_hop`.
#[inline(never)]
pub(super) unsafe fn i4739ec65ac1b3af8(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add_r(x2, x3);
	let t1 = splat(1u32);
	let t2 = add_r(x2, t1);
	let t3 = iea075fc73dd7856a(l, lid0, live, t0, t2);
	let t4 = add64(x1, splat64(((((4u32).checked_div(4u32).unwrap_or(0)) as u64)).wrapping_mul(4u64)));
	let t5 = lda_u32(t4, live);
	let t6 = ic66877c3eb8a5d9c(l, lid0, live, t3, t5);
	let t7 = add_r(x2, t1);
	res = iea075fc73dd7856a(l, lid0, live, t6, t7);
	return res;
}

/// `cache_is_key`.
#[inline(never)]
pub(super) unsafe fn i47985443d136476e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8], x4: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0: [uint32x4_t; 8] = lo(x1);
	let t1 = add64(x0, cat_w(t0, [Z; 8]));
	let t2 = lda_u32(t1, live);
	let t3 = cne_r(t2, x2);
	let t4 = splat(4u32);
	let t5 = add_r(x1, t4);
	let t6: [uint32x4_t; 8] = lo(t5);
	let t7 = add64(x0, cat_w(t6, [Z; 8]));
	let t8 = lda_u32(t7, live);
	let t9 = cne_r(t8, x3);
	let t10 = orr_r(t3, t9);
	let t11 = and_r(live, t10);
	{
		let t12 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(t11, t12, res);
		live = bic_r(live, t11);
	}
	if any(&live) {
		x5 = 0u32;
		let mut t13 = live;
		loop {
			// Lanes part: each its own rounds.
			let t14 = splat(x5);
			let t15 = clt_r(t14, x3);
			t13 = and_r(t13, t15);
			if !(any(&t13)) { break; }
			let t16 = i8150f7a37d234bd7(l, lid0, t13, x0, x1, x5);
			let t17 = add64(x4, splat64((((x5) as u64)).wrapping_mul(4u64)));
			let t18 = lda_u32(t17, t13);
			let t19 = cne_r(t16, t18);
			let t20 = and_r(t13, t19);
			{
				let t21 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
				res = bsl_r(t20, t21, res);
				live = bic_r(live, t20);
			}
			let t22 = and_r(t13, live);
			let t23 = x5;
			x5 = (x5).wrapping_add(1u32);
			t13 = and_r(t13, live);
		}
		if any(&live) {
			let t24 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
			res = bsl_r(live, t24, res);
			live = bic_r(live, live);
		}
	}
	res
}

/// `reach`.
#[inline(never)]
pub(super) unsafe fn i47f73af11e5c728b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg5: *const u8, x1: u32, x2: [uint32x4_t; 16]) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let t0 = ge64(splat64((((arg5.wrapping_add((((x1) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as u64)), x2);
	let t1 = and_r(t0, live);
	if any(&t1) {
		res = ((1i32) != 0);
		return res;
	}
	let t2 = lt64(splat64(4294967295u64), x2);
	let mut t3 = [Z; 8];
	let t4 = and_r(live, t2);
	let t5 = bic_r(live, t2);
	{
		let t6 = splat(4294967295u32);
		t3 = bsl_r(t4, t6, t3);
	}
	{
		let t7: [uint32x4_t; 8] = lo(x2);
		t3 = bsl_r(t5, t7, t3);
	}
	let t8 = i39c513c2370af15b(l, lid0, live, arg5.wrapping_add(((((30u32).wrapping_add(x1)) as u64)).wrapping_mul(4u64) as usize), t3);
	(arg5.wrapping_add((91u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
	res = ((0i32) != 0);
	return res;
}

/// `ix_rank`.
#[inline(never)]
pub(super) unsafe fn i47f96667c9a515f7(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x3, mut x4, mut x5, mut x6] = [[Z; 8]; 4];
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = splat(!(63u32));
	x3 = and_r(x2, t0);
	let t1 = splat(64u32);
	let t2 = add_r(x3, t1);
	let t3 = clt_r(t2, x1);
	let mut t4 = [Z; 8];
	let t5 = and_r(live, t3);
	let t6 = bic_r(live, t3);
	{
		let t7 = add_r(x3, t1);
		t4 = bsl_r(t5, t7, t4);
	}
	{
		t4 = bsl_r(t6, x1, t4);
	}
	x4 = t4;
	x5 = x3;
	x6 = x3;
	let mut t8 = live;
	loop {
		// Lanes part: each its own rounds.
		let t9 = clt_r(x6, x4);
		t8 = and_r(t8, t9);
		if !(any(&t8)) { break; }
		let t10 = cne_r(x6, x2);
		let t11 = and_r(t8, t10);
		let mut t12: [uint32x4_t; 8] = t10;
		if any(&t11) {
			let t13 = i49e51b4e0e2fa993(l, lid0, t11, x0b, x0i, x6, x2);
			t12 = bsl_r(t11, t13, t12);
		}
		let mut t14 = [Z; 8];
		let t15 = and_r(t8, t12);
		let t16 = bic_r(t8, t12);
		{
			let t17 = splat(1u32);
			t14 = bsl_r(t15, t17, t14);
		}
		{
			let t18 = [Z; 8];
			t14 = bsl_r(t16, t18, t14);
		}
		let t19 = add_r(x5, t14);
		x5 = bsl_r(t8, t19, x5);
		let t20 = and_r(t8, live);
		let t21 = splat(1u32);
		let t22 = add_r(x6, t21);
		let t23 = x6;
		x6 = t22;
	}
	res = x5;
	return res;
}

/// `kill_place`.
#[inline(never)]
pub(super) unsafe fn i489f17ca95a00782(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8], x4: [uint32x4_t; 8], x5: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15] = [[Z; 8]; 10];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat(16u32);
	x6 = mul_r(x4, t0);
	let mut t1x = [0u32; 32];
	let mut t1y = [0u32; 32];
	for r in 0..8 { vst1q_u32(t1x.as_mut_ptr().add(4 * r), x5[r]); vst1q_u32(t1y.as_mut_ptr().add(4 * r), x6[r]); }
	for j in 0..32 { t1x[j] = (t1x[j] as u32).checked_div(t1y[j] as u32).unwrap_or(0) as u32; }
	let t2: [uint32x4_t; 8] = [vld1q_u32(t1x.as_ptr().add(0)), vld1q_u32(t1x.as_ptr().add(4)), vld1q_u32(t1x.as_ptr().add(8)), vld1q_u32(t1x.as_ptr().add(12)), vld1q_u32(t1x.as_ptr().add(16)), vld1q_u32(t1x.as_ptr().add(20)), vld1q_u32(t1x.as_ptr().add(24)), vld1q_u32(t1x.as_ptr().add(28))];
	x7 = mul_r(t2, x6);
	let mut t3x = [0u32; 32];
	let mut t3y = [0u32; 32];
	for r in 0..8 { vst1q_u32(t3x.as_mut_ptr().add(4 * r), x5[r]); vst1q_u32(t3y.as_mut_ptr().add(4 * r), x4[r]); }
	for j in 0..32 { t3x[j] = (t3x[j] as u32).checked_div(t3y[j] as u32).unwrap_or(0) as u32; }
	let t4: [uint32x4_t; 8] = [vld1q_u32(t3x.as_ptr().add(0)), vld1q_u32(t3x.as_ptr().add(4)), vld1q_u32(t3x.as_ptr().add(8)), vld1q_u32(t3x.as_ptr().add(12)), vld1q_u32(t3x.as_ptr().add(16)), vld1q_u32(t3x.as_ptr().add(20)), vld1q_u32(t3x.as_ptr().add(24)), vld1q_u32(t3x.as_ptr().add(28))];
	x8 = mul_r(t4, x4);
	let t5 = splat(4u32);
	let t6 = mul_r(t5, x5);
	let t7 = add_r(x2, t6);
	let t8: [uint32x4_t; 8] = lo(t7);
	let t9 = add64(x1, cat_w(t8, [Z; 8]));
	x9 = lda_u32(t9, live);
	let t10 = sub_r(x5, x8);
	x10 = add_r(x7, t10);
	let t11 = sub_r(x3, x7);
	let t12 = clt_r(t11, x6);
	let mut t13 = [Z; 8];
	let t14 = and_r(live, t12);
	let t15 = bic_r(live, t12);
	{
		t13 = bsl_r(t14, x3, t13);
	}
	{
		let t16 = add_r(x7, x6);
		t13 = bsl_r(t15, t16, t13);
	}
	x11 = t13;
	x12 = x7;
	let mut t17 = live;
	loop {
		// Lanes part: each its own rounds.
		let t18 = clt_r(x12, x11);
		t17 = and_r(t17, t18);
		if !(any(&t17)) { break; }
		let mut t19 = [Z; 8];
		let t20 = ceq_r(x12, x8);
		let t21 = and_r(t17, t20);
		if any(&t21) {
			t19 = orr_r(t19, t21);
		}
		let t22: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t17[r], live[r]), t19[r]));
		if any(&t22) {
			x13 = x12;
			let t23 = sub_r(x11, x12);
			let t24 = clt_r(t23, x4);
			let mut t25 = [Z; 8];
			let t26 = and_r(t22, t24);
			let t27 = bic_r(t22, t24);
			{
				t25 = bsl_r(t26, x11, t25);
			}
			{
				let t28 = add_r(x12, x4);
				t25 = bsl_r(t27, t28, t25);
			}
			x14 = t25;
			let mut t29 = t22;
			loop {
				// Lanes part: each its own rounds.
				let t30 = clt_r(x13, x14);
				t29 = and_r(t29, t30);
				if !(any(&t29)) { break; }
				let t31 = add_r(x13, x14);
				x15 = core::array::from_fn(|r| vshlq_u32(t31[r], vdupq_n_s32(-1)));
				let t32 = mul_r(t5, x15);
				let t33 = add_r(x2, t32);
				let t34: [uint32x4_t; 8] = lo(t33);
				let t35 = add64(x1, cat_w(t34, [Z; 8]));
				let t36 = lda_u32(t35, t29);
				let t37 = i6ea70dedc8a0a76c(l, lid0, t29, x0b, x0i, t36, x9);
				let t38 = and_r(t29, t37);
				{
					let t39 = splat(1u32);
					let t40 = add_r(x15, t39);
					x13 = bsl_r(t38, t40, x13);
				}
				let t41 = bic_r(t29, t37);
				{
					x14 = bsl_r(t41, x15, x14);
				}
			}
			let t42 = sub_r(x13, x12);
			let t43 = add_r(x10, t42);
			x10 = bsl_r(t22, t43, x10);
		}
		let t44 = and_r(t17, live);
		let t45 = add_r(x12, x4);
		x12 = bsl_r(t44, t45, x12);
	}
	res = x10;
	return res;
}

/// `sk_count`.
#[inline(never)]
pub(super) unsafe fn i48fbc30fa6886ba1(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 16]) {
	let mut x3 = [Z; 8];
	let mut live = k;
	if !any(&live) { return; }
	x3 = i38d9e425a9a89bac(l, lid0, live, x1);
	let t0 = add64(x0, splat64(336u64));
	let t1: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x3[r]));
	let t2: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x3[r]));
	let t3 = cat_w(t1, t2);
	let t4 = add64(t0, t3);
	let t5 = lda_u32(t4, live);
	let t6 = i418b6eb0f5b75b66(l, lid0, live, x1);
	let t7: [uint32x4_t; 8] = lo(x2);
	let t8 = mul_r(t6, t7);
	let t9 = add_r(t5, t8);
	let t10 = add64(x0, splat64(336u64));
	let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x3[r]));
	let t12: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x3[r]));
	let t13 = cat_w(t11, t12);
	let t14 = add64(t10, t13);
	sta_u32(t14, live, t9);
}

/// `merge_segments_inner`.
#[inline(never)]
pub(super) unsafe fn i4938892cf0a50a3a(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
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
		ibb1177a3b3299f4a(l, lid0, live, (t10.as_ptr() as *const u8), 0u32, (t17.as_ptr() as *const u8), 0u32, x9);
	}
}

/// `clif_bloom_hash`.
#[inline(never)]
pub(super) unsafe fn i49512e7e16c42d4f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: u64, x2: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	let mut x3: u64 = 0;
	let [mut x5, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20] = [[Z; 8]; 15];
	let [mut x4, mut x6, mut x21, mut x22, mut x23, mut x24] = [[Z; 16]; 6];
	let mut live = k;
	let mut res = [Z; 16];
	x3 = 0u64;
	x4 = splat64(0u64);
	x3 = x1;
	x4 = x2;
	x5 = lo(x4);
	x6 = shr64(x4, ((32u64) as u32));
	x7 = lo(x6);
	let t0 = splat(((18446744072069020081u64) as u32));
	x8 = mul_r(x7, t0);
	x9 = eor_r(x5, x8);
	x10 = core::array::from_fn(|r| vshlq_u32(x9[r], vnegq_s32(vdupq_n_s32(((16u32) & 31) as i32))));
	x11 = eor_r(x9, x10);
	let t1 = splat(((18446744071661406827u64) as u32));
	x12 = mul_r(x11, t1);
	x13 = core::array::from_fn(|r| vshlq_u32(x12[r], vnegq_s32(vdupq_n_s32(((13u32) & 31) as i32))));
	x14 = eor_r(x12, x13);
	let t2 = splat(((18446744072681074229u64) as u32));
	x15 = mul_r(x14, t2);
	x16 = core::array::from_fn(|r| vshlq_u32(x15[r], vnegq_s32(vdupq_n_s32(((16u32) & 31) as i32))));
	x17 = eor_r(x15, x16);
	let t3 = splat(668265263u32);
	x18 = mul_r(x17, t3);
	x19 = core::array::from_fn(|r| vshlq_u32(x18[r], vnegq_s32(vdupq_n_s32(((15u32) & 31) as i32))));
	x20 = eor_r(x18, x19);
	x21 = cat_w(lo(x17), [Z; 8]);
	x22 = cat_w(lo(x20), [Z; 8]);
	x23 = shl64(x22, ((32u64) as u32));
	x24 = orr_r(x23, x21);
	res = x24;
	return res;
}

/// `rr_counted`.
#[inline(never)]
pub(super) unsafe fn i49649507f09e4211(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = i2fbcb23ccdec153b(l, lid0, live, x0, x1);
	let t1 = mvn_r(t0);
	let t2 = and_r(live, t1);
	let mut t3: [uint32x4_t; 8] = t1;
	if any(&t2) {
		let t4 = i93348e91ec15e7a7(l, lid0, t2, x0, x1);
		let t5 = splat(51u32);
		let t6 = clt_r(t4, t5);
		t3 = bsl_r(t2, t6, t3);
	}
	res = t3;
	return res;
}

/// `r64`.
#[inline(always)]
pub(super) unsafe fn i496d2f7bebc13b53(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = splat(63u32);
	let t1 = add_r(x0, t0);
	let t2 = splat(!(63u32));
	res = and_r(t1, t2);
	return res;
}

/// `square_map_items_n`.
#[inline(never)]
pub(super) unsafe fn i49cede52022dae08(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat64(((arg0) as usize as u64));
	let t1 = splat((x1.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i335cdf2d5e145d93(l, lid0, live, t0, t1);
	let t3 = add64(t2, splat64(328u64));
	let t4 = lda_u64(t3, live);
	res = lo(t4);
	return res;
}

/// `ix_less`.
#[inline(never)]
pub(super) unsafe fn i49e51b4e0e2fa993(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x3, mut x4, mut x5, mut x6] = [[Z; 8]; 4];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t1, 24);
	let mut t3x = [0u32; 32];
	let mut t3y = [0u32; 32];
	for r in 0..8 { vst1q_u32(t3x.as_mut_ptr().add(4 * r), x1[r]); vst1q_u32(t3y.as_mut_ptr().add(4 * r), t2[r]); }
	for j in 0..32 { t3x[j] = (t3x[j] as u32).checked_div(t3y[j] as u32).unwrap_or(0) as u32; }
	x3 = [vld1q_u32(t3x.as_ptr().add(0)), vld1q_u32(t3x.as_ptr().add(4)), vld1q_u32(t3x.as_ptr().add(8)), vld1q_u32(t3x.as_ptr().add(12)), vld1q_u32(t3x.as_ptr().add(16)), vld1q_u32(t3x.as_ptr().add(20)), vld1q_u32(t3x.as_ptr().add(24)), vld1q_u32(t3x.as_ptr().add(28))];
	let t4 = ix_on(live, t0);
	let t5 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t4, 24);
	let mut t6x = [0u32; 32];
	let mut t6y = [0u32; 32];
	for r in 0..8 { vst1q_u32(t6x.as_mut_ptr().add(4 * r), x2[r]); vst1q_u32(t6y.as_mut_ptr().add(4 * r), t5[r]); }
	for j in 0..32 { t6x[j] = (t6x[j] as u32).checked_div(t6y[j] as u32).unwrap_or(0) as u32; }
	x4 = [vld1q_u32(t6x.as_ptr().add(0)), vld1q_u32(t6x.as_ptr().add(4)), vld1q_u32(t6x.as_ptr().add(8)), vld1q_u32(t6x.as_ptr().add(12)), vld1q_u32(t6x.as_ptr().add(16)), vld1q_u32(t6x.as_ptr().add(20)), vld1q_u32(t6x.as_ptr().add(24)), vld1q_u32(t6x.as_ptr().add(28))];
	let t7 = cne_r(x3, x4);
	let t8 = and_r(live, t7);
	{
		let t9 = clt_r(x3, x4);
		res = bsl_r(t8, t9, res);
		live = bic_r(live, t8);
	}
	if any(&live) {
		let t10 = ix_on(live, t0);
		let t11 = ld_u64(x0b as *const u8, t10, 24);
		let t12 = ix_on(live, t0);
		let t13 = ld_u32((x0b).wrapping_add((8u64) as usize) as *const u8, t12, 24);
		let t14 = splat(8u32);
		let t15 = mul_r(t14, x1);
		let t16 = add_r(t13, t15);
		let t17: [uint32x4_t; 8] = lo(t16);
		let t18 = add64(t11, cat_w(t17, [Z; 8]));
		let t19 = lda_u64(t18, live);
		let t20: [uint32x4_t; 8] = lo(t19);
		let t21 = ix_on(live, t0);
		let t22 = ld_u32((x0b).wrapping_add((16u64) as usize) as *const u8, t21, 24);
		x5 = and_r(t20, t22);
		let t23 = ix_on(live, t0);
		let t24 = ld_u64(x0b as *const u8, t23, 24);
		let t25 = ix_on(live, t0);
		let t26 = ld_u32((x0b).wrapping_add((8u64) as usize) as *const u8, t25, 24);
		let t27 = mul_r(t14, x2);
		let t28 = add_r(t26, t27);
		let t29: [uint32x4_t; 8] = lo(t28);
		let t30 = add64(t24, cat_w(t29, [Z; 8]));
		let t31 = lda_u64(t30, live);
		let t32: [uint32x4_t; 8] = lo(t31);
		let t33 = ix_on(live, t0);
		let t34 = ld_u32((x0b).wrapping_add((16u64) as usize) as *const u8, t33, 24);
		x6 = and_r(t32, t34);
		let t35 = cne_r(x5, x6);
		let t36 = and_r(live, t35);
		{
			let t37 = clt_r(x5, x6);
			res = bsl_r(t36, t37, res);
			live = bic_r(live, t36);
		}
		if any(&live) {
			let t38 = clt_r(x1, x2);
			res = bsl_r(live, t38, res);
			live = bic_r(live, live);
		}
	}
	res
}

/// `rr_extra`.
#[inline(always)]
pub(super) unsafe fn i4a2477cdc88417b6(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = i6d7e42dec22524fa(l, lid0, live, &mut (*x0), x1);
	let t1 = splat(2147483648u32);
	let t2 = and_r(t0, t1);
	let t3 = [Z; 8];
	res = cne_r(t2, t3);
	return res;
}

/// `state_get`.
#[inline(always)]
pub(super) unsafe fn i4ac94ae4f513be3b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = i4f121740ae25353c(l, lid0, live, x0, x1, x2);
	let t1 = i6521578ba54439a8(l, lid0, live, x0, t0);
	res = i7ed4352c1c73a61b(l, lid0, live, (t1.as_ptr() as *const u8), 0u32, x2, x3);
	return res;
}

/// `phase_freeze`.
#[inline(never)]
pub(super) unsafe fn i4b28e1ec67e4c135(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16]) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = i21aa605487e56a14(l, lid0, live, x1);
	let t1 = iota(x0i);
	let t2 = ix_on(live, t1);
	let t3 = ld_u64((x0b).wrapping_add((16u64) as usize) as *const u8, t2, 40);
	let t4 = add64(t3, splat64(48u64));
	let t5 = lda_u8(t4, live);
	let t6 = i59cad0beffe4ce0c(l, lid0, live, x0b, x0i);
	let t7 = iota(0u32);
	let t8 = ix_on(live, t7);
	let t9 = ld_u32((t6.as_ptr() as *const u8) as *const u8, t8, 184);
	iaa658ab439775097(l, lid0, live, x1, t0, t5, t9);
	let t10 = i336ea059f4954a88(l, lid0, live, x1);
	let t11 = [Z; 8];
	iaa658ab439775097(l, lid0, live, x1, t10, t11, t11);
	let t12 = id9cd7abb8bfde04c(l, lid0, live, x1);
	iaa658ab439775097(l, lid0, live, x1, t12, t11, t11);
}

/// `rel_open`.
#[inline(never)]
pub(super) unsafe fn i4b44299efdebbdbf(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], arg5: *const u8, x2: u32, x3: [uint32x4_t; 8], x4: [uint32x4_t; 8], x5: bool) -> [uint32x4_t; 8] {
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x14: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x9, mut x10, mut x13] = [[Z; 8]; 6];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = [Z; 8];
	let t1 = add_r(x3, t0);
	let t2: [uint32x4_t; 8] = lo(t1);
	let t3 = add64(x0, cat_w(t2, [Z; 8]));
	x6 = lda_u32(t3, live);
	let t4 = splat(1u32);
	let t5 = cgt_r(x6, t4);
	let mut t6 = [Z; 8];
	let t7 = and_r(live, t5);
	let t8 = bic_r(live, t5);
	{
		t6 = bsl_r(t7, x6, t6);
	}
	{
		t6 = bsl_r(t8, t4, t6);
	}
	x7 = t6;
	let t9 = splat(16u32);
	let t10 = cgt_r(x4, t9);
	let mut t11 = [Z; 8];
	let t12 = and_r(live, t10);
	let t13 = bic_r(live, t10);
	{
		t11 = bsl_r(t12, x4, t11);
	}
	{
		t11 = bsl_r(t13, t9, t11);
	}
	x8 = t11;
	let t14 = mul_r(t9, x7);
	let t15 = splat(8u32);
	x9 = i97468fdabc6304b3(l, lid0, live, arg5, x2, t14, t15);
	let t16 = splat(120u32);
	let t17 = mul_r(t16, x8);
	x10 = i97468fdabc6304b3(l, lid0, live, arg5, x2, t17, t15);
	let t18 = splat(4294967295u32);
	let t19 = ceq_r(x9, t18);
	let t20 = ceq_r(x10, t18);
	let t21 = orr_r(t19, t20);
	let t22 = and_r(live, t21);
	{
		let t23 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(t22, t23, res);
		live = bic_r(live, t22);
	}
	if any(&live) {
		x11 = 0u32;
		let mut t24 = live;
		loop {
			// Lanes part: each its own rounds.
			let t25 = splat(x11);
			let t26 = clt_r(t25, x6);
			t24 = and_r(t24, t26);
			if !(any(&t24)) { break; }
			let t27 = splat((16u32).wrapping_mul(x11));
			let t28 = add_r(x9, t27);
			let t29: [uint32x4_t; 8] = lo(t28);
			let t30 = add64(x0, cat_w(t29, [Z; 8]));
			let t31 = splat64(((9223372036854775807i64) as u64));
			sta_u64(t30, t24, t31);
			let t32 = splat((16u32).wrapping_mul(x11));
			let t33 = add_r(x9, t32);
			let t34 = add_r(t33, t15);
			let t35: [uint32x4_t; 8] = lo(t34);
			let t36 = add64(x0, cat_w(t35, [Z; 8]));
			let t37 = splat64((((-9223372036854775807i64).wrapping_sub(1i64)) as u64));
			sta_u64(t36, t24, t37);
			let t38 = and_r(t24, live);
			let t39 = x11;
			x11 = (x11).wrapping_add(1u32);
		}
		x12 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			let t40 = mul_r(t16, x8);
			let t41 = splat(x12);
			let t42 = clt_r(t41, t40);
			let t43 = and_r(t42, live);
			if !(any(&t43)) { break; }
			let t44 = splat(x12);
			let t45 = add_r(x10, t44);
			let t46: [uint32x4_t; 8] = lo(t45);
			let t47 = add64(x0, cat_w(t46, [Z; 8]));
			let t48 = splat64(0u64);
			sta_u64(t47, live, t48);
			x12 = (x12).wrapping_add(8u32);
		}
		let t49 = add_r(x3, t16);
		i4dd4f7cf869276c5(l, lid0, live, x0, t49, x9, x6, 8u32);
		let t50 = splat(112u32);
		let t51 = add_r(x3, t50);
		i4dd4f7cf869276c5(l, lid0, live, x0, t51, x10, x8, 8u32);
		if x5 {
			let t52 = mul_r(t15, x7);
			x13 = i97468fdabc6304b3(l, lid0, live, arg5, x2, t52, t15);
			let t53 = ceq_r(x13, t18);
			let t54 = and_r(live, t53);
			{
				let t55 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
				res = bsl_r(t54, t55, res);
				live = bic_r(live, t54);
			}
			if any(&live) {
				x14 = 0u32;
				let mut t56 = live;
				loop {
					// Lanes part: each its own rounds.
					let t57 = splat(x14);
					let t58 = clt_r(t57, x7);
					t56 = and_r(t56, t58);
					if !(any(&t56)) { break; }
					let t59 = splat((8u32).wrapping_mul(x14));
					let t60 = add_r(x13, t59);
					let t61: [uint32x4_t; 8] = lo(t60);
					let t62 = add64(x0, cat_w(t61, [Z; 8]));
					let t63 = splat64(0u64);
					sta_u64(t62, t56, t63);
					let t64 = and_r(t56, live);
					let t65 = x14;
					x14 = (x14).wrapping_add(1u32);
				}
				let t66 = splat(216u32);
				let t67 = add_r(x3, t66);
				let t68 = mul_r(t15, x6);
				i4dd4f7cf869276c5(l, lid0, live, x0, t67, x13, t68, 1u32);
			}
		}
		if any(&live) {
			let t69 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
			res = bsl_r(live, t69, res);
			live = bic_r(live, live);
		}
	}
	res
}

/// `merge_digests_items_inner`.
#[inline(never)]
pub(super) unsafe fn i4bcbf711b30da3d2(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = i2b407cdf8b5c7248(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `part_of`.
#[inline(never)]
pub(super) unsafe fn i4c5f3b911d72ee6a(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x3 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64((x0b).wrapping_add((16u64) as usize) as *const u8, t1, 40);
	let t3 = add64(t2, splat64(4u64));
	x3 = lda_u32(t3, live);
	let t4 = splat(4294967295u32);
	let t5 = ceq_r(x3, t4);
	let mut t6 = [Z; 16];
	let t7 = and_r(live, t5);
	let t8 = bic_r(live, t5);
	{
		let t9 = splat64(((0i64) as u64));
		t6 = bsl_w(t7, t9, t6);
	}
	if any(&t8) {
		let t10 = iota(x1i);
		let t11 = ix_on(t8, t10);
		let t12 = ld_u64(x1b as *const u8, t11, 64);
		let t13 = ix_on(t8, t10);
		let t14 = ld_u32((x1b).wrapping_add((36u64) as usize) as *const u8, t13, 64);
		let t15 = splat(4u32);
		let t16 = mul_r(t15, x2);
		let t17 = add_r(t14, t16);
		let t18: [uint32x4_t; 8] = lo(t17);
		let t19 = add64(t12, cat_w(t18, [Z; 8]));
		let t20 = lda_u32(t19, t8);
		let t21 = i6c25c62a93909c87(l, lid0, t8, x0b, x0i, t20, x3);
		t6 = bsl_w(t8, t21, t6);
	}
	res = t6;
	return res;
}

/// `blob_find`.
#[inline(never)]
pub(super) unsafe fn i4cac470dbad11511(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: u32, x2: &mut [[uint32x4_t; 16]; 4], x3: &mut [[uint32x4_t; 8]; 6]) -> [uint32x4_t; 8] {
	let mut x4: u32 = 0;
	let mut x7: u32 = 0;
	let [mut x5, mut x6] = [[Z; 8]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = ((0u64).wrapping_mul(8u64)) as usize / 8;
	let t1 = i934bee8f0ae348a1(l, lid0, live, arg0, x1, 0u32, (*x2)[t0]);
	let t2 = iota(0u32);
	let t3: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t2[r], vdupq_n_u32(112)));
	let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t2[r], vdupq_n_u32(112)));
	let t5 = cat_w(lo(t3), lo(t4));
	let t6 = add64(splat64((((t1.as_ptr() as *const u8)) as usize as u64)), t5);
	let t7 = cat_w(lo(t6), hi(t6));
	x5 = ib358d8040809e9c7(l, lid0, live, t7);
	let mut t8 = live;
	loop {
		// Lanes part: each its own rounds.
		let t9 = splat(4294967295u32);
		let t10 = cne_r(x5, t9);
		t8 = and_r(t8, t10);
		if !(any(&t8)) { break; }
		let mut t11 = [Z; 8];
		x6 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
		x7 = 1u32;
		let mut t12 = t8;
		loop {
			// Lanes part: each its own rounds.
			let t13: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if ((x7) < (4u32)) { u32::MAX } else { 0 }), x6[r]));
			t12 = and_r(t12, t13);
			if !(any(&t12)) { break; }
			let t14 = splat64(((arg0) as usize as u64));
			let t15 = splat(x1);
			let t16 = splat(x7);
			let t17 = i9f2ffbe713b476ba(l, lid0, t12, t14, t15, x5, t16);
			let t18 = ((((x7) as u64)).wrapping_mul(8u64)) as usize / 8;
			let t19 = eq64(t17, (*x2)[t18]);
			x6 = bsl_r(t12, t19, x6);
			let t20 = and_r(t12, live);
			let t21 = x7;
			x7 = (x7).wrapping_add(1u32);
		}
		let t22 = mvn_r(x6);
		let t23 = and_r(t8, t22);
		if any(&t23) {
			t11 = orr_r(t11, t23);
		}
		let t24: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t8[r], live[r]), t11[r]));
		if any(&t24) {
			let t25 = splat64(((arg0) as usize as u64));
			let t26 = splat(x1);
			let t27 = splat(4u32);
			let t28 = i9f2ffbe713b476ba(l, lid0, t24, t25, t26, x5, t27);
			let t29: [uint32x4_t; 8] = lo(t28);
			(*x3)[0] = bsl_r(t24, t29, (*x3)[0]);
			let t30 = splat64(((arg0) as usize as u64));
			let t31 = splat(x1);
			let t32 = splat(5u32);
			let t33 = i9f2ffbe713b476ba(l, lid0, t24, t30, t31, x5, t32);
			(*((*x3).as_mut_ptr().add(2) as *mut [uint32x4_t; 16])) = bsl_w(t24, t33, (*((*x3).as_mut_ptr().add(2) as *mut [uint32x4_t; 16])));
			let t34 = splat64(((arg0) as usize as u64));
			let t35 = splat(x1);
			let t36 = splat(6u32);
			let t37 = i9f2ffbe713b476ba(l, lid0, t24, t34, t35, x5, t36);
			(*((*x3).as_mut_ptr().add(4) as *mut [uint32x4_t; 16])) = bsl_w(t24, t37, (*((*x3).as_mut_ptr().add(4) as *mut [uint32x4_t; 16])));
			let t38 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
			res = bsl_r(t24, t38, res);
			live = bic_r(live, t24);
		}
		let t39 = and_r(t8, live);
		let t40: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t2[r], vdupq_n_u32(112)));
		let t41: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t2[r], vdupq_n_u32(112)));
		let t42 = cat_w(lo(t40), lo(t41));
		let t43 = add64(splat64((((t1.as_ptr() as *const u8)) as usize as u64)), t42);
		let t44 = cat_w(lo(t43), hi(t43));
		let t45 = ib358d8040809e9c7(l, lid0, t39, t44);
		x5 = bsl_r(t39, t45, x5);
		t8 = and_r(t8, live);
	}
	if any(&live) {
		let t46 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(live, t46, res);
		live = bic_r(live, live);
	}
	res
}

/// `named_blocks_named_blocks_items_n`.
#[inline(always)]
pub(super) unsafe fn i4d0492439a21830b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `consolidate_sort_items_n`.
#[inline(never)]
pub(super) unsafe fn i4dc29a5f74f93367(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i6a028b45a56b99f1(l, lid0, live, arg0, x1, x2, ((1i32) != 0));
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

/// `span_set`.
#[inline(never)]
pub(super) unsafe fn i4dd4f7cf869276c5(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8], x4: u32) {
	let mut x5 = [Z; 16];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(!((x4).wrapping_sub(1u32)));
	let t1 = and_r(x1, t0);
	x5 = cat_w(lo(t1), [Z; 8]);
	let t2 = [Z; 8];
	let t3 = ceq_r(x3, t2);
	let mut t4 = [Z; 8];
	let t5 = and_r(live, t3);
	let t6 = bic_r(live, t3);
	{
		let t7 = splat(((0i32) as u32));
		t4 = bsl_r(t5, t7, t4);
	}
	{
		let t8: [uint32x4_t; 8] = lo(x2);
		let t9 = sub64(cat_w(t8, [Z; 8]), x5);
		let t10: u64 = ((((x4) as i64)) as u64);
		let t11 = splat((t10) as u32);
		let t12 = splat(((t10) >> 32) as u32);
		let (mut t13xl, mut t13xh, mut t13yl, mut t13yh) = ([0u32; 32], [0u32; 32], [0u32; 32], [0u32; 32]);
		vst1q_u32(t13xl.as_mut_ptr().add(0), t9[0]); vst1q_u32(t13xh.as_mut_ptr().add(0), t9[8]); vst1q_u32(t13yl.as_mut_ptr().add(0), t11[0]); vst1q_u32(t13yh.as_mut_ptr().add(0), t12[0]);
		vst1q_u32(t13xl.as_mut_ptr().add(4), t9[1]); vst1q_u32(t13xh.as_mut_ptr().add(4), t9[9]); vst1q_u32(t13yl.as_mut_ptr().add(4), t11[1]); vst1q_u32(t13yh.as_mut_ptr().add(4), t12[1]);
		vst1q_u32(t13xl.as_mut_ptr().add(8), t9[2]); vst1q_u32(t13xh.as_mut_ptr().add(8), t9[10]); vst1q_u32(t13yl.as_mut_ptr().add(8), t11[2]); vst1q_u32(t13yh.as_mut_ptr().add(8), t12[2]);
		vst1q_u32(t13xl.as_mut_ptr().add(12), t9[3]); vst1q_u32(t13xh.as_mut_ptr().add(12), t9[11]); vst1q_u32(t13yl.as_mut_ptr().add(12), t11[3]); vst1q_u32(t13yh.as_mut_ptr().add(12), t12[3]);
		vst1q_u32(t13xl.as_mut_ptr().add(16), t9[4]); vst1q_u32(t13xh.as_mut_ptr().add(16), t9[12]); vst1q_u32(t13yl.as_mut_ptr().add(16), t11[4]); vst1q_u32(t13yh.as_mut_ptr().add(16), t12[4]);
		vst1q_u32(t13xl.as_mut_ptr().add(20), t9[5]); vst1q_u32(t13xh.as_mut_ptr().add(20), t9[13]); vst1q_u32(t13yl.as_mut_ptr().add(20), t11[5]); vst1q_u32(t13yh.as_mut_ptr().add(20), t12[5]);
		vst1q_u32(t13xl.as_mut_ptr().add(24), t9[6]); vst1q_u32(t13xh.as_mut_ptr().add(24), t9[14]); vst1q_u32(t13yl.as_mut_ptr().add(24), t11[6]); vst1q_u32(t13yh.as_mut_ptr().add(24), t12[6]);
		vst1q_u32(t13xl.as_mut_ptr().add(28), t9[7]); vst1q_u32(t13xh.as_mut_ptr().add(28), t9[15]); vst1q_u32(t13yl.as_mut_ptr().add(28), t11[7]); vst1q_u32(t13yh.as_mut_ptr().add(28), t12[7]);
		for j in 0..32 { let q = (((t13xh[j] as u64) << 32 | t13xl[j] as u64) as i64).checked_div(((t13yh[j] as u64) << 32 | t13yl[j] as u64) as i64).unwrap_or(0) as u64; t13xl[j] = q as u32; t13xh[j] = (q >> 32) as u32; }
		let t14: [uint32x4_t; 8] = [vld1q_u32(t13xl.as_ptr().add(0)), vld1q_u32(t13xl.as_ptr().add(4)), vld1q_u32(t13xl.as_ptr().add(8)), vld1q_u32(t13xl.as_ptr().add(12)), vld1q_u32(t13xl.as_ptr().add(16)), vld1q_u32(t13xl.as_ptr().add(20)), vld1q_u32(t13xl.as_ptr().add(24)), vld1q_u32(t13xl.as_ptr().add(28))];
		let t15: [uint32x4_t; 8] = [vld1q_u32(t13xh.as_ptr().add(0)), vld1q_u32(t13xh.as_ptr().add(4)), vld1q_u32(t13xh.as_ptr().add(8)), vld1q_u32(t13xh.as_ptr().add(12)), vld1q_u32(t13xh.as_ptr().add(16)), vld1q_u32(t13xh.as_ptr().add(20)), vld1q_u32(t13xh.as_ptr().add(24)), vld1q_u32(t13xh.as_ptr().add(28))];
		let t16 = cat_w(t14, t15);
		let t17: [uint32x4_t; 8] = lo(t16);
		t4 = bsl_r(t6, t17, t4);
	}
	let t18: [uint32x4_t; 8] = lo(x1);
	let t19 = add64(x0, cat_w(t18, [Z; 8]));
	sta_u32(t19, live, t4);
	let t20 = splat(4u32);
	let t21 = add_r(x1, t20);
	let t22: [uint32x4_t; 8] = lo(t21);
	let t23 = add64(x0, cat_w(t22, [Z; 8]));
	sta_u32(t23, live, x3);
}

/// `room_of_room_of_items_n`.
#[inline(always)]
pub(super) unsafe fn i4e0560843ed06c21(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `clif_col_sealed`.
#[inline(never)]
pub(super) unsafe fn i4e2d8c971f96b2bd(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x28: u64 = 0;
	let mut x32: u64 = 0;
	let mut x64: u64 = 0;
	let mut x65: u64 = 0;
	let mut x85: u64 = 0;
	let mut x89: u64 = 0;
	let mut x97: u64 = 0;
	let mut x98: u64 = 0;
	let mut x140: u64 = 0;
	let mut x144: u64 = 0;
	let mut x182: u64 = 0;
	let mut x186: u64 = 0;
	let mut x234: u64 = 0;
	let mut x238: u64 = 0;
	let [mut x4, mut x6, mut x27, mut x31, mut x33, mut x35, mut x40, mut x56, mut x63, mut x83, mut x84, mut x88, mut x90, mut x92, mut x100, mut x116, mut x137, mut x138, mut x143, mut x159, mut x180, mut x185, mut x188, mut x190, mut x237] = [[Z; 8]; 25];
	let [mut x3, mut x5, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x25, mut x26, mut x29, mut x30, mut x34, mut x36, mut x37, mut x38, mut x39, mut x41, mut x42, mut x43, mut x44, mut x45, mut x46, mut x47, mut x48, mut x49, mut x50, mut x51, mut x52, mut x53, mut x54, mut x55, mut x57, mut x58, mut x59, mut x60, mut x61, mut x62, mut x66, mut x67, mut x68, mut x69, mut x70, mut x71, mut x72, mut x73, mut x74, mut x75, mut x76, mut x77, mut x78, mut x79, mut x80, mut x81, mut x82, mut x86, mut x87, mut x91, mut x93, mut x94, mut x95, mut x96, mut x99, mut x101, mut x102, mut x103, mut x104, mut x105, mut x106, mut x107, mut x108, mut x109, mut x110, mut x111, mut x112, mut x113, mut x114, mut x115, mut x117, mut x118, mut x119, mut x120, mut x121, mut x122, mut x123, mut x124, mut x125, mut x126, mut x127, mut x128, mut x129, mut x130, mut x131, mut x132, mut x133, mut x134, mut x135, mut x136, mut x139, mut x141, mut x142, mut x145, mut x146, mut x147, mut x148, mut x149, mut x150, mut x151, mut x152, mut x153, mut x154, mut x155, mut x156, mut x157, mut x158, mut x160, mut x161, mut x162, mut x163, mut x164, mut x165, mut x166, mut x167, mut x168, mut x169, mut x170, mut x171, mut x172, mut x173, mut x174, mut x175, mut x176, mut x177, mut x178, mut x179, mut x181, mut x183, mut x184, mut x187, mut x189, mut x191, mut x192, mut x193, mut x194, mut x195, mut x196, mut x197, mut x198, mut x199, mut x200, mut x201, mut x202, mut x203, mut x204, mut x205, mut x206, mut x207, mut x208, mut x209, mut x210, mut x211, mut x212, mut x213, mut x214, mut x215, mut x216, mut x217, mut x218, mut x219, mut x220, mut x221, mut x222, mut x223, mut x224, mut x225, mut x226, mut x227, mut x228, mut x229, mut x230, mut x231, mut x232, mut x233, mut x235, mut x236, mut x239, mut x240, mut x241, mut x242, mut x243, mut x244, mut x245, mut x246, mut x247, mut x248, mut x249, mut x250, mut x251, mut x252, mut x253, mut x254, mut x255, mut x256, mut x257, mut x258] = [[Z; 16]; 217];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = splat64(0u64);
	x3 = t0;
	let t1 = [Z; 8];
	x4 = t1;
	x5 = t0;
	x6 = t1;
	x7 = t0;
	x8 = t0;
	x9 = t0;
	x10 = t0;
	x11 = t0;
	x12 = t0;
	x13 = t0;
	x14 = t0;
	x15 = t0;
	x16 = t0;
	x17 = t0;
	x18 = t0;
	x19 = t0;
	x20 = t0;
	x21 = t0;
	x22 = t0;
	x23 = t0;
	x24 = t0;
	x25 = t0;
	x26 = t0;
	x3 = x1;
	x4 = x2;
	x5 = cat_w(lo(x4), [Z; 8]);
	let t2 = add64(x0, x3);
	x6 = lda_u32(t2, live);
	let t3 = add64(x3, splat64(4u64));
	let t4 = add64(x0, t3);
	x27 = lda_u32(t4, live);
	x7 = cat_w(lo(x27), [Z; 8]);
	let t5 = add64(x3, splat64(24u64));
	let t6 = add64(x0, t5);
	x8 = lda_u64(t6, live);
	x28 = 1u64;
	let t7: [uint32x4_t; 8] = lo(x7);
	let t8 = splat(63u32);
	let t9 = and_r(t7, t8);
	let t10: [uint32x4_t; 8] = lo(t9);
	x29 = shlv64(splat64(x28), t10);
	x30 = add64(x29, splat64(18446744073709551615u64));
	let t11 = ge64(x7, splat64(64u64));
	x31 = core::array::from_fn(|r| vshrq_n_u32::<31>(t11[r]));
	x32 = 18446744073709551615u64;
	let t12 = splat(((0i32) as u32));
	let t13 = cne_r(x31, t12);
	let mut t14 = [Z; 16];
	let t15 = and_r(live, t13);
	let t16 = bic_r(live, t13);
	{
		let t17 = splat64(x32);
		t14 = bsl_w(t15, t17, t14);
	}
	{
		t14 = bsl_w(t16, x30, t14);
	}
	x9 = t14;
	let t18 = ceq_r(x6, t1);
	x33 = core::array::from_fn(|r| vshrq_n_u32::<31>(t18[r]));
	let t19 = cne_r(x33, t12);
	let t20 = and_r(live, t19);
	if any(&t20) {
		x34 = x8;
		x10 = bsl_w(t20, x34, x10);
	}
	let t21 = bic_r(live, t19);
	if any(&t21) {
		let t22 = add64(x3, splat64(48u64));
		let t23 = add64(x0, t22);
		x35 = lda_u32(t23, t21);
		x36 = sx64(x35);
		x37 = add64(x3, splat64(48u64));
		x38 = and_r(x37, splat64(18446744073709551608u64));
		x39 = mul64(x36, splat64(8u64));
		x11 = add64(x38, x39);
		let t24 = splat(1u32);
		let t25 = ceq_r(x6, t24);
		x40 = core::array::from_fn(|r| vshrq_n_u32::<31>(t25[r]));
		let t26 = cne_r(x40, t12);
		let t27 = and_r(t21, t26);
		if any(&t27) {
			x41 = mul64(x5, x7);
			x42 = shr64(x41, ((6u64) as u32));
			let t28 = and_r(lo(x41), t8);
			x43 = cat_w(lo(t28), [Z; 8]);
			x44 = shl64(x42, ((3u64) as u32));
			x45 = add64(x11, x44);
			let t29 = add64(x0, x45);
			x46 = lda_u64(t29, t27);
			let t30 = add64(x45, splat64(8u64));
			let t31 = add64(x0, t30);
			x47 = lda_u64(t31, t27);
			let t32: [uint32x4_t; 8] = lo(x43);
			let t33 = and_r(t32, t8);
			let t34: [uint32x4_t; 8] = lo(t33);
			x48 = shrv64(x46, t34);
			x49 = shl64(x47, ((1u64) as u32));
			x50 = sub64(splat64(63u64), x43);
			let t35: [uint32x4_t; 8] = lo(x50);
			let t36 = and_r(t35, t8);
			let t37: [uint32x4_t; 8] = lo(t36);
			x51 = shlv64(x49, t37);
			x52 = orr_r(x48, x51);
			x53 = and_r(x52, x9);
			x54 = add64(x8, x53);
			x55 = x54;
			x12 = bsl_w(t27, x55, x12);
		}
		let t38 = bic_r(t21, t26);
		if any(&t38) {
			let t39 = splat(3u32);
			let t40 = ceq_r(x6, t39);
			x56 = core::array::from_fn(|r| vshrq_n_u32::<31>(t40[r]));
			let t41 = cne_r(x56, t12);
			let t42 = and_r(t38, t41);
			if any(&t42) {
				let t43 = add64(x3, splat64(32u64));
				let t44 = add64(x0, t43);
				x57 = lda_u64(t44, t42);
				let t45 = add64(x3, splat64(40u64));
				let t46 = add64(x0, t45);
				x14 = lda_u64(t46, t42);
				x58 = sar64(x57, ((16i64) as u32));
				let t47 = splat(65535u32);
				let t48 = and_r(lo(x57), t47);
				x59 = cat_w(lo(t48), [Z; 8]);
				x60 = mul64(x5, x58);
				x61 = mul64(x5, x59);
				x62 = shr64(x61, ((16u64) as u32));
				x15 = add64(x60, x62);
				let t49 = eq64(x7, splat64(0u64));
				x63 = core::array::from_fn(|r| vshrq_n_u32::<31>(t49[r]));
				x16 = mul64(x5, x7);
				let t50 = cne_r(x63, t12);
				let t51 = and_r(t42, t50);
				{
					x64 = 0u64;
					x65 = x64;
					let t52 = splat64(x65);
					x17 = bsl_w(t51, t52, x17);
				}
				let t53 = bic_r(t42, t50);
				{
					x66 = shr64(x16, ((6u64) as u32));
					let t54 = and_r(lo(x16), t8);
					x67 = cat_w(lo(t54), [Z; 8]);
					x68 = shl64(x66, ((3u64) as u32));
					x69 = add64(x11, x68);
					let t55 = add64(x0, x69);
					x70 = lda_u64(t55, t53);
					let t56 = add64(x69, splat64(8u64));
					let t57 = add64(x0, t56);
					x71 = lda_u64(t57, t53);
					let t58: [uint32x4_t; 8] = lo(x67);
					let t59 = and_r(t58, t8);
					let t60: [uint32x4_t; 8] = lo(t59);
					x72 = shrv64(x70, t60);
					x73 = shl64(x71, ((1u64) as u32));
					x74 = sub64(splat64(63u64), x67);
					let t61: [uint32x4_t; 8] = lo(x74);
					let t62 = and_r(t61, t8);
					let t63: [uint32x4_t; 8] = lo(t62);
					x75 = shlv64(x73, t63);
					x76 = orr_r(x72, x75);
					x77 = and_r(x76, x9);
					x78 = x77;
					x17 = bsl_w(t53, x78, x17);
				}
				x79 = add64(x8, x15);
				x80 = add64(x79, x14);
				x81 = add64(x80, x17);
				x82 = x81;
				x13 = bsl_w(t42, x82, x13);
			}
			let t64 = bic_r(t38, t41);
			if any(&t64) {
				let t65 = splat(2u32);
				let t66 = ceq_r(x6, t65);
				x83 = core::array::from_fn(|r| vshrq_n_u32::<31>(t66[r]));
				let t67 = cne_r(x83, t12);
				let t68 = and_r(t64, t67);
				if any(&t68) {
					let t69 = add64(x3, splat64(12u64));
					let t70 = add64(x0, t69);
					x84 = lda_u32(t70, t68);
					x19 = cat_w(lo(x84), [Z; 8]);
					x85 = 1u64;
					let t71: [uint32x4_t; 8] = lo(x19);
					let t72 = and_r(t71, t8);
					let t73: [uint32x4_t; 8] = lo(t72);
					x86 = shlv64(splat64(x85), t73);
					x87 = add64(x86, splat64(18446744073709551615u64));
					let t74 = ge64(x19, splat64(64u64));
					x88 = core::array::from_fn(|r| vshrq_n_u32::<31>(t74[r]));
					x89 = 18446744073709551615u64;
					let t75 = cne_r(x88, t12);
					let mut t76 = [Z; 16];
					let t77 = and_r(t68, t75);
					let t78 = bic_r(t68, t75);
					{
						let t79 = splat64(x89);
						t76 = bsl_w(t77, t79, t76);
					}
					{
						t76 = bsl_w(t78, x87, t76);
					}
					x20 = t76;
					let t80 = add64(x3, splat64(16u64));
					let t81 = add64(x0, t80);
					x90 = lda_u32(t81, t68);
					x91 = cat_w(lo(x90), [Z; 8]);
					let t82 = add64(x3, splat64(56u64));
					let t83 = add64(x0, t82);
					x92 = lda_u32(t83, t68);
					x93 = sx64(x92);
					x94 = add64(x3, splat64(56u64));
					x95 = and_r(x94, splat64(18446744073709551608u64));
					x96 = mul64(x93, splat64(8u64));
					x21 = add64(x95, x96);
					x97 = 0u64;
					x98 = x97;
					x99 = x91;
					x22 = splat64(x98);
					x23 = x99;
					let mut t84 = t68;
					let mut t85 = [Z; 8];
					loop {
						// Lanes part: each its own rounds.
						let t86 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
						t84 = core::array::from_fn(|r| vandq_u32(vbicq_u32(t84[r], t85[r]), t86[r]));
						if !(any(&t84)) { break; }
						let mut t87 = [Z; 8];
						x25 = sub64(x23, x22);
						let t88 = lt64(splat64(1u64), x25);
						x100 = core::array::from_fn(|r| vshrq_n_u32::<31>(t88[r]));
						let t89 = cne_r(x100, t12);
						let t90 = and_r(t84, t89);
						if any(&t90) {
							x101 = shr64(x25, ((1u64) as u32));
							x102 = add64(x22, x101);
							x103 = mul64(x102, x19);
							x104 = shr64(x103, ((6u64) as u32));
							let t91 = and_r(lo(x103), t8);
							x105 = cat_w(lo(t91), [Z; 8]);
							x106 = shl64(x104, ((3u64) as u32));
							x107 = add64(x21, x106);
							let t92 = add64(x0, x107);
							x108 = lda_u64(t92, t90);
							let t93 = add64(x107, splat64(8u64));
							let t94 = add64(x0, t93);
							x109 = lda_u64(t94, t90);
							let t95: [uint32x4_t; 8] = lo(x105);
							let t96 = and_r(t95, t8);
							let t97: [uint32x4_t; 8] = lo(t96);
							x110 = shrv64(x108, t97);
							x111 = shl64(x109, ((1u64) as u32));
							x112 = sub64(splat64(63u64), x105);
							let t98: [uint32x4_t; 8] = lo(x112);
							let t99 = and_r(t98, t8);
							let t100: [uint32x4_t; 8] = lo(t99);
							x113 = shlv64(x111, t100);
							x114 = orr_r(x110, x113);
							x115 = and_r(x114, x20);
							let t101 = ge64(x5, x115);
							x116 = core::array::from_fn(|r| vshrq_n_u32::<31>(t101[r]));
							let t102 = cne_r(x116, t12);
							let mut t103 = [Z; 16];
							let t104 = and_r(t90, t102);
							let t105 = bic_r(t90, t102);
							{
								t103 = bsl_w(t104, x102, t103);
							}
							{
								t103 = bsl_w(t105, x22, t103);
							}
							x117 = t103;
							let t106 = cne_r(x116, t12);
							let mut t107 = [Z; 16];
							let t108 = and_r(t90, t106);
							let t109 = bic_r(t90, t106);
							{
								t107 = bsl_w(t108, x23, t107);
							}
							{
								t107 = bsl_w(t109, x102, t107);
							}
							x118 = t107;
							x119 = x117;
							x120 = x118;
							x22 = bsl_w(t90, x119, x22);
							x23 = bsl_w(t90, x120, x23);
							t87 = orr_r(t87, t90);
						}
						let t110 = bic_r(t84, t89);
						if any(&t110) {
							x121 = x22;
							x24 = bsl_w(t110, x121, x24);
							t85 = orr_r(t85, t110);
						}
					}
					x122 = mul64(x24, x7);
					x123 = shr64(x122, ((6u64) as u32));
					let t111 = and_r(lo(x122), t8);
					x124 = cat_w(lo(t111), [Z; 8]);
					x125 = shl64(x123, ((3u64) as u32));
					x126 = add64(x11, x125);
					let t112 = add64(x0, x126);
					x127 = lda_u64(t112, t68);
					let t113 = add64(x126, splat64(8u64));
					let t114 = add64(x0, t113);
					x128 = lda_u64(t114, t68);
					let t115: [uint32x4_t; 8] = lo(x124);
					let t116 = and_r(t115, t8);
					let t117: [uint32x4_t; 8] = lo(t116);
					x129 = shrv64(x127, t117);
					x130 = shl64(x128, ((1u64) as u32));
					x131 = sub64(splat64(63u64), x124);
					let t118: [uint32x4_t; 8] = lo(x131);
					let t119 = and_r(t118, t8);
					let t120: [uint32x4_t; 8] = lo(t119);
					x132 = shlv64(x130, t120);
					x133 = orr_r(x129, x132);
					x134 = and_r(x133, x9);
					x135 = add64(x8, x134);
					x136 = x135;
					x18 = bsl_w(t68, x136, x18);
				}
				let t121 = bic_r(t64, t67);
				if any(&t121) {
					let t122 = splat(5u32);
					let t123 = ceq_r(x6, t122);
					x137 = core::array::from_fn(|r| vshrq_n_u32::<31>(t123[r]));
					let t124 = cne_r(x137, t12);
					let t125 = and_r(t121, t124);
					{
						let t126 = add64(x3, splat64(12u64));
						let t127 = add64(x0, t126);
						x138 = lda_u32(t127, t125);
						x139 = cat_w(lo(x138), [Z; 8]);
						x140 = 1u64;
						let t128: [uint32x4_t; 8] = lo(x139);
						let t129 = and_r(t128, t8);
						let t130: [uint32x4_t; 8] = lo(t129);
						x141 = shlv64(splat64(x140), t130);
						x142 = add64(x141, splat64(18446744073709551615u64));
						let t131 = ge64(x139, splat64(64u64));
						x143 = core::array::from_fn(|r| vshrq_n_u32::<31>(t131[r]));
						x144 = 18446744073709551615u64;
						let t132 = cne_r(x143, t12);
						let mut t133 = [Z; 16];
						let t134 = and_r(t125, t132);
						let t135 = bic_r(t125, t132);
						{
							let t136 = splat64(x144);
							t133 = bsl_w(t134, t136, t133);
						}
						{
							t133 = bsl_w(t135, x142, t133);
						}
						x145 = t133;
						x146 = mul64(x5, x139);
						x147 = shr64(x146, ((6u64) as u32));
						let t137 = and_r(lo(x146), t8);
						x148 = cat_w(lo(t137), [Z; 8]);
						x149 = shl64(x147, ((3u64) as u32));
						x150 = add64(x11, x149);
						let t138 = add64(x0, x150);
						x151 = lda_u64(t138, t125);
						let t139 = add64(x150, splat64(8u64));
						let t140 = add64(x0, t139);
						x152 = lda_u64(t140, t125);
						let t141: [uint32x4_t; 8] = lo(x148);
						let t142 = and_r(t141, t8);
						let t143: [uint32x4_t; 8] = lo(t142);
						x153 = shrv64(x151, t143);
						x154 = shl64(x152, ((1u64) as u32));
						x155 = sub64(splat64(63u64), x148);
						let t144: [uint32x4_t; 8] = lo(x155);
						let t145 = and_r(t144, t8);
						let t146: [uint32x4_t; 8] = lo(t145);
						x156 = shlv64(x154, t146);
						x157 = orr_r(x153, x156);
						x158 = and_r(x157, x145);
						let t147 = add64(x3, splat64(56u64));
						let t148 = add64(x0, t147);
						x159 = lda_u32(t148, t125);
						x160 = sx64(x159);
						x161 = add64(x3, splat64(56u64));
						x162 = and_r(x161, splat64(18446744073709551608u64));
						x163 = mul64(x160, splat64(8u64));
						x164 = add64(x162, x163);
						x165 = mul64(x158, x7);
						x166 = shr64(x165, ((6u64) as u32));
						let t149 = and_r(lo(x165), t8);
						x167 = cat_w(lo(t149), [Z; 8]);
						x168 = shl64(x166, ((3u64) as u32));
						x169 = add64(x164, x168);
						let t150 = add64(x0, x169);
						x170 = lda_u64(t150, t125);
						let t151 = add64(x169, splat64(8u64));
						let t152 = add64(x0, t151);
						x171 = lda_u64(t152, t125);
						let t153: [uint32x4_t; 8] = lo(x167);
						let t154 = and_r(t153, t8);
						let t155: [uint32x4_t; 8] = lo(t154);
						x172 = shrv64(x170, t155);
						x173 = shl64(x171, ((1u64) as u32));
						x174 = sub64(splat64(63u64), x167);
						let t156: [uint32x4_t; 8] = lo(x174);
						let t157 = and_r(t156, t8);
						let t158: [uint32x4_t; 8] = lo(t157);
						x175 = shlv64(x173, t158);
						x176 = orr_r(x172, x175);
						x177 = and_r(x176, x9);
						x178 = add64(x8, x177);
						x179 = x178;
						x26 = bsl_w(t125, x179, x26);
					}
					let t159 = bic_r(t121, t124);
					{
						let t160 = add64(x3, splat64(12u64));
						let t161 = add64(x0, t160);
						x180 = lda_u32(t161, t159);
						x181 = cat_w(lo(x180), [Z; 8]);
						x182 = 1u64;
						let t162: [uint32x4_t; 8] = lo(x181);
						let t163 = and_r(t162, t8);
						let t164: [uint32x4_t; 8] = lo(t163);
						x183 = shlv64(splat64(x182), t164);
						x184 = add64(x183, splat64(18446744073709551615u64));
						let t165 = ge64(x181, splat64(64u64));
						x185 = core::array::from_fn(|r| vshrq_n_u32::<31>(t165[r]));
						x186 = 18446744073709551615u64;
						let t166 = cne_r(x185, t12);
						let mut t167 = [Z; 16];
						let t168 = and_r(t159, t166);
						let t169 = bic_r(t159, t166);
						{
							let t170 = splat64(x186);
							t167 = bsl_w(t168, t170, t167);
						}
						{
							t167 = bsl_w(t169, x184, t167);
						}
						x187 = t167;
						let t171 = add64(x3, splat64(16u64));
						let t172 = add64(x0, t171);
						x188 = lda_u32(t172, t159);
						x189 = cat_w(lo(x188), [Z; 8]);
						let t173 = add64(x3, splat64(56u64));
						let t174 = add64(x0, t173);
						x190 = lda_u32(t174, t159);
						x191 = sx64(x190);
						x192 = add64(x3, splat64(56u64));
						x193 = and_r(x192, splat64(18446744073709551608u64));
						x194 = mul64(x191, splat64(8u64));
						x195 = add64(x193, x194);
						x196 = mul64(x189, x7);
						x197 = add64(x196, splat64(63u64));
						x198 = shr64(x197, ((6u64) as u32));
						x199 = add64(x198, splat64(1u64));
						x200 = shl64(x199, ((6u64) as u32));
						x201 = shr64(x5, ((7u64) as u32));
						x202 = mul64(x201, x7);
						x203 = shr64(x202, ((6u64) as u32));
						let t175 = and_r(lo(x202), t8);
						x204 = cat_w(lo(t175), [Z; 8]);
						x205 = shl64(x203, ((3u64) as u32));
						x206 = add64(x195, x205);
						let t176 = add64(x0, x206);
						x207 = lda_u64(t176, t159);
						let t177 = add64(x206, splat64(8u64));
						let t178 = add64(x0, t177);
						x208 = lda_u64(t178, t159);
						let t179: [uint32x4_t; 8] = lo(x204);
						let t180 = and_r(t179, t8);
						let t181: [uint32x4_t; 8] = lo(t180);
						x209 = shrv64(x207, t181);
						x210 = shl64(x208, ((1u64) as u32));
						x211 = sub64(splat64(63u64), x204);
						let t182: [uint32x4_t; 8] = lo(x211);
						let t183 = and_r(t182, t8);
						let t184: [uint32x4_t; 8] = lo(t183);
						x212 = shlv64(x210, t184);
						x213 = orr_r(x209, x212);
						x214 = and_r(x213, x9);
						x215 = mul64(x201, x181);
						x216 = add64(x200, x215);
						x217 = shr64(x216, ((6u64) as u32));
						let t185 = and_r(lo(x216), t8);
						x218 = cat_w(lo(t185), [Z; 8]);
						x219 = shl64(x217, ((3u64) as u32));
						x220 = add64(x195, x219);
						let t186 = add64(x0, x220);
						x221 = lda_u64(t186, t159);
						let t187 = add64(x220, splat64(8u64));
						let t188 = add64(x0, t187);
						x222 = lda_u64(t188, t159);
						let t189: [uint32x4_t; 8] = lo(x218);
						let t190 = and_r(t189, t8);
						let t191: [uint32x4_t; 8] = lo(t190);
						x223 = shrv64(x221, t191);
						x224 = shl64(x222, ((1u64) as u32));
						x225 = sub64(splat64(63u64), x218);
						let t192: [uint32x4_t; 8] = lo(x225);
						let t193 = and_r(t192, t8);
						let t194: [uint32x4_t; 8] = lo(t193);
						x226 = shlv64(x224, t194);
						x227 = orr_r(x223, x226);
						x228 = and_r(x227, x187);
						let t195 = splat(127u32);
						let t196 = and_r(lo(x228), t195);
						x229 = cat_w(lo(t196), [Z; 8]);
						x230 = shr64(x228, ((7u64) as u32));
						let t197 = and_r(lo(x5), t195);
						x231 = cat_w(lo(t197), [Z; 8]);
						x232 = mul64(x231, x229);
						x233 = add64(x230, x232);
						x234 = 1u64;
						let t198: [uint32x4_t; 8] = lo(x229);
						let t199 = and_r(t198, t8);
						let t200: [uint32x4_t; 8] = lo(t199);
						x235 = shlv64(splat64(x234), t200);
						x236 = add64(x235, splat64(18446744073709551615u64));
						let t201 = ge64(x229, splat64(64u64));
						x237 = core::array::from_fn(|r| vshrq_n_u32::<31>(t201[r]));
						x238 = 18446744073709551615u64;
						let t202 = cne_r(x237, t12);
						let mut t203 = [Z; 16];
						let t204 = and_r(t159, t202);
						let t205 = bic_r(t159, t202);
						{
							let t206 = splat64(x238);
							t203 = bsl_w(t204, t206, t203);
						}
						{
							t203 = bsl_w(t205, x236, t203);
						}
						x239 = t203;
						x240 = shr64(x233, ((6u64) as u32));
						let t207 = and_r(lo(x233), t8);
						x241 = cat_w(lo(t207), [Z; 8]);
						x242 = shl64(x240, ((3u64) as u32));
						x243 = add64(x11, x242);
						let t208 = add64(x0, x243);
						x244 = lda_u64(t208, t159);
						let t209 = add64(x243, splat64(8u64));
						let t210 = add64(x0, t209);
						x245 = lda_u64(t210, t159);
						let t211: [uint32x4_t; 8] = lo(x241);
						let t212 = and_r(t211, t8);
						let t213: [uint32x4_t; 8] = lo(t212);
						x246 = shrv64(x244, t213);
						x247 = shl64(x245, ((1u64) as u32));
						x248 = sub64(splat64(63u64), x241);
						let t214: [uint32x4_t; 8] = lo(x248);
						let t215 = and_r(t214, t8);
						let t216: [uint32x4_t; 8] = lo(t215);
						x249 = shlv64(x247, t216);
						x250 = orr_r(x246, x249);
						x251 = and_r(x250, x239);
						x252 = add64(x8, x214);
						x253 = add64(x252, x251);
						x254 = x253;
						x26 = bsl_w(t159, x254, x26);
					}
					x255 = x26;
					x18 = bsl_w(t121, x255, x18);
				}
				x256 = x18;
				x13 = bsl_w(t64, x256, x13);
			}
			x257 = x13;
			x12 = bsl_w(t38, x257, x12);
		}
		x258 = x12;
		x10 = bsl_w(t21, x258, x10);
	}
	res = x10;
	return res;
}

/// `own_live`.
#[inline(never)]
pub(super) unsafe fn i4e3e2142f867175f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 16], x4: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x7: u32 = 0;
	let mut x6 = [Z; 8];
	let mut x5 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x5 = ia818e7aa553bfa99(l, lid0, live, x3, x4);
	x6 = x1;
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = cne_r(x6, x2);
		t0 = and_r(t0, t1);
		if !(any(&t0)) { break; }
		let t2 = i6521578ba54439a8(l, lid0, t0, x0, x6);
		let t3 = i7c69af41fb5e0fff(l, lid0, t0, (t2.as_ptr() as *const u8), 0u32, x5, x4);
		let t4 = and_r(t0, t3);
		{
			let t5 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
			res = bsl_r(t4, t5, res);
			live = bic_r(live, t4);
		}
		let t6 = and_r(t0, live);
		if any(&t6) {
			let t7 = iota(0u32);
			let t8 = ix_on(t6, t7);
			x6 = ld_u32(((t2.as_ptr() as *const u8)).wrapping_add((40u64) as usize) as *const u8, t8, 64);
		}
		let t9 = and_r(t0, live);
		t0 = and_r(t0, live);
	}
	if any(&live) {
		let t10 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(live, t10, res);
		live = bic_r(live, live);
	}
	res
}

/// `by_pos`.
#[inline(never)]
pub(super) unsafe fn i4e8edf63d28423ad(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32((x0b).wrapping_add((32u64) as usize) as *const u8, t1, 128);
	let t3 = add_r(t2, x1);
	let t4 = ix_on(live, t0);
	let t5 = ld_u32((x0b).wrapping_add((32u64) as usize) as *const u8, t4, 128);
	let t6 = add_r(t5, x2);
	res = i08dae652d588835c(l, lid0, live, x0b, x0i, t3, t6);
	return res;
}

/// `rr_entry`.
#[inline(never)]
pub(super) unsafe fn i4e95620788e18839(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(24u64));
	let t1 = lda_u64(t0, live);
	let t2 = add64(x0, splat64(8u64));
	let t3 = lda_u64(t2, live);
	let t4 = add64(x0, splat64(32u64));
	let t5 = ie7d053419dd29c7e(l, lid0, live, t3, t4, x1);
	let t6 = splat(4u32);
	let t7 = mul_r(t6, t5);
	let t8 = splat(336u32);
	let t9 = add_r(t8, t7);
	let t10: [uint32x4_t; 8] = lo(t9);
	let t11 = add64(t1, cat_w(t10, [Z; 8]));
	res = lda_u32(t11, live);
	return res;
}

/// `rel_get`.
#[inline(always)]
pub(super) unsafe fn i4eb437be4f5090a7(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	res = if4c717473b7beec6(l, lid0, live, x0, 0u64, x1, x2, 0u64);
	return res;
}

/// `state_owner`.
#[inline(never)]
pub(super) unsafe fn i4f121740ae25353c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x3, mut x4_32, mut x4_36, mut x4_40] = [[Z; 8]; 4];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = x1;
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x3, t1);
		t0 = and_r(t0, t2);
		if !(any(&t0)) { break; }
		let t3 = if8422deec4cd9356(l, lid0, t0, x0, x3);
		let t4 = iota(0u32);
		let t5 = ix_on(t0, t4);
		x4_32 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(32) as *const u8, t5, 64);
		let t6 = ix_on(t0, t4);
		x4_36 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(36) as *const u8, t6, 64);
		let t7 = ix_on(t0, t4);
		x4_40 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(40) as *const u8, t7, 64);
		let t8 = cge_r(x2, x4_32);
		let t9 = and_r(t0, t8);
		{
			let t10 = clt_r(x2, x4_36);
			let mut t11 = [Z; 8];
			let t12 = and_r(t9, t10);
			let t13 = bic_r(t9, t10);
			{
				t11 = bsl_r(t12, x3, t11);
			}
			{
				t11 = bsl_r(t13, t1, t11);
			}
			res = bsl_r(t9, t11, res);
			live = bic_r(live, t9);
		}
		let t14 = and_r(t0, live);
		if any(&t14) {
			x3 = x4_40;
		}
		let t15 = and_r(t0, live);
		t0 = and_r(t0, live);
	}
	if any(&live) {
		let t16 = splat(4294967295u32);
		res = bsl_r(live, t16, res);
		live = bic_r(live, live);
	}
	res
}

/// `own_row`.
#[inline(never)]
pub(super) unsafe fn i4fa2be3badc2de4b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x12: u32 = 0;
	let mut x14: u32 = 0;
	let [mut x3, mut x5, mut x6, mut x8, mut x9, mut x10, mut x15] = [[Z; 8]; 7];
	let [mut x4, mut x7, mut x11, mut x13] = [[Z; 16]; 4];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32((x1b).wrapping_add((36u64) as usize) as *const u8, t1, 64);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32((x1b).wrapping_add((32u64) as usize) as *const u8, t3, 64);
	let t5 = ceq_r(t2, t4);
	let t6 = and_r(live, t5);
	{
		let t7 = splat(4294967295u32);
		res = bsl_r(t6, t7, res);
		live = bic_r(live, t6);
	}
	if any(&live) {
		let t8 = ix_on(live, t0);
		let t9 = ld_u64(x1b as *const u8, t8, 64);
		let t10 = add64(t9, splat64(36u64));
		let t11 = lda_u32(t10, live);
		let t12 = [Z; 8];
		let t13 = ceq_r(t11, t12);
		let t14 = and_r(live, t13);
		if any(&t14) {
			let t15 = ix_on(t14, t0);
			x3 = ld_u32((x1b).wrapping_add((32u64) as usize) as *const u8, t15, 64);
			let mut t16 = t14;
			loop {
				// Lanes part: each its own rounds.
				let t17 = ix_on(t16, t0);
				let t18 = ld_u32((x1b).wrapping_add((36u64) as usize) as *const u8, t17, 64);
				let t19 = clt_r(x3, t18);
				t16 = and_r(t16, t19);
				if !(any(&t16)) { break; }
				let t20 = i56ebe500d6802650(l, lid0, t16, x0b, x0i, x1b, x1i, x3, x2);
				let t21 = and_r(t16, t20);
				{
					res = bsl_r(t21, x3, res);
					live = bic_r(live, t21);
				}
				let t22 = and_r(t16, live);
				let t23 = splat(1u32);
				let t24 = add_r(x3, t23);
				let t25 = x3;
				x3 = t24;
				t16 = and_r(t16, live);
			}
			let t26 = and_r(t14, live);
			if any(&t26) {
				let t27 = splat(4294967295u32);
				res = bsl_r(t26, t27, res);
				live = bic_r(live, t26);
			}
		}
		if any(&live) {
			let t28 = ix_on(live, t0);
			let t29 = ld_u64(x1b as *const u8, t28, 64);
			let t30 = ix_on(live, t0);
			let t31 = ld_u64(x1b as *const u8, t30, 64);
			let t32 = splat(112u32);
			let t33 = i1983d2922802057f(l, lid0, live, t31, t32, 8u32);
			let t34: [uint32x4_t; 8] = lo(t33);
			x4 = add64(t29, cat_w(t34, [Z; 8]));
			let t35 = addrs_w(x4, live);
			let t36 = add64(x4, splat64(0u64));
			let t37: [usize; 32] = core::array::from_fn(|j| t35[j].wrapping_add((0u64) as u64 as usize));
			x5 = ldj_u32(|j| (t37[j] as *const u8) as *const u8);
			let t38 = add64(x4, splat64(4u64));
			let t39: [usize; 32] = core::array::from_fn(|j| t35[j].wrapping_add((4u64) as u64 as usize));
			let t40 = ldj_u32(|j| (t39[j] as *const u8) as *const u8);
			let t41 = cne_r(t40, t12);
			let t42 = and_r(live, t41);
			if any(&t42) {
				let t43 = add64(x4, splat64(8u64));
				let t44: [usize; 32] = core::array::from_fn(|j| t35[j].wrapping_add((8u64) as u64 as usize));
				x6 = ldj_u16(|j| (t44[j] as *const u8) as *const u8);
				x7 = ied49d28601f98cf4(l, lid0, t42, x0b, x0i, x2, x6);
				let t45 = ix_on(t42, t0);
				x8 = ld_u32((x1b).wrapping_add((32u64) as usize) as *const u8, t45, 64);
				let t46 = ix_on(t42, t0);
				x9 = ld_u32((x1b).wrapping_add((36u64) as usize) as *const u8, t46, 64);
				let mut t47 = t42;
				loop {
					// Lanes part: each its own rounds.
					let t48 = clt_r(x8, x9);
					t47 = and_r(t47, t48);
					if !(any(&t47)) { break; }
					let t49 = add_r(x8, x9);
					x10 = core::array::from_fn(|r| vshlq_u32(t49[r], vdupq_n_s32(-1)));
					let t50 = i54e62b1a024ac89f(l, lid0, t47, x1b, x1i, x10, x6);
					let t51 = lt64s(t50, x7);
					let t52 = and_r(t47, t51);
					{
						let t53 = splat(1u32);
						let t54 = add_r(x10, t53);
						x8 = bsl_r(t52, t54, x8);
					}
					let t55 = bic_r(t47, t51);
					{
						x9 = bsl_r(t55, x10, x9);
					}
				}
				let mut t56 = t42;
				loop {
					// Lanes part: each its own rounds.
					let t57 = ix_on(t56, t0);
					let t58 = ld_u32((x1b).wrapping_add((36u64) as usize) as *const u8, t57, 64);
					let t59 = clt_r(x8, t58);
					let t60 = and_r(t56, t59);
					let mut t61: [uint32x4_t; 8] = t59;
					if any(&t60) {
						let t62 = i54e62b1a024ac89f(l, lid0, t60, x1b, x1i, x8, x6);
						let t63 = eq64(t62, x7);
						t61 = bsl_r(t60, t63, t61);
					}
					t56 = and_r(t56, t61);
					if !(any(&t56)) { break; }
					let t64 = i56ebe500d6802650(l, lid0, t56, x0b, x0i, x1b, x1i, x8, x2);
					let t65 = and_r(t56, t64);
					{
						res = bsl_r(t65, x8, res);
						live = bic_r(live, t65);
					}
					let t66 = and_r(t56, live);
					let t67 = splat(1u32);
					let t68 = add_r(x8, t67);
					let t69 = x8;
					x8 = t68;
					t56 = and_r(t56, live);
				}
				let t70 = and_r(t42, live);
				if any(&t70) {
					let t71 = splat(4294967295u32);
					res = bsl_r(t70, t71, res);
					live = bic_r(live, t70);
				}
			}
			if any(&live) {
				x11 = splat64(2611923443488327891u64);
				x12 = 0u32;
				let mut t72 = live;
				loop {
					// Lanes part: each its own rounds.
					let t73 = splat(x12);
					let t74 = clt_r(t73, x5);
					t72 = and_r(t72, t74);
					if !(any(&t72)) { break; }
					let t75 = ix_on(t72, t0);
					let t76 = ld_u64(x1b as *const u8, t75, 64);
					let t77 = add64(x4, splat64(8u64));
					let t78: [usize; 32] = core::array::from_fn(|j| t35[j].wrapping_add((8u64) as u64 as usize));
					let t79 = add64(t77, splat64((((2u32).wrapping_mul(x12)) as u64)));
					let t80: [usize; 32] = core::array::from_fn(|j| t78[j].wrapping_add(((((2u32).wrapping_mul(x12)) as u64)) as u64 as usize));
					let t81 = ldj_u16(|j| (t80[j] as *const u8) as *const u8);
					let t82 = ied49d28601f98cf4(l, lid0, t72, x0b, x0i, x2, t81);
					let t83 = i3a185f5d84a3618b(l, lid0, t72, t76, 0u64, x11, t82);
					x11 = bsl_w(t72, t83, x11);
					let t84 = and_r(t72, live);
					let t85 = x12;
					x12 = (x12).wrapping_add(1u32);
				}
				let t86 = ix_on(live, t0);
				let t87 = ld_u64(x1b as *const u8, t86, 64);
				x13 = ic15f29c3462690ea(l, lid0, live, t87, 0u64, t12, x11);
				x14 = 0u32;
				let mut t88 = live;
				loop {
					// Lanes part: each its own rounds.
					let t89: [uint32x4_t; 8] = lo(x13);
					let t90 = splat(x14);
					let t91 = clt_r(t90, t89);
					t88 = and_r(t88, t91);
					if !(any(&t88)) { break; }
					let t92 = ix_on(t88, t0);
					let t93 = ld_u64(x1b as *const u8, t92, 64);
					let t94 = shr64(x13, ((32u64) as u32));
					let t95: [uint32x4_t; 8] = lo(t94);
					let t96 = splat(x14);
					let t97 = add_r(t95, t96);
					x15 = ide8276048e29f591(l, lid0, t88, t93, 0u64, t12, t97);
					let t98 = i56ebe500d6802650(l, lid0, t88, x0b, x0i, x1b, x1i, x15, x2);
					let t99 = and_r(t88, t98);
					{
						res = bsl_r(t99, x15, res);
						live = bic_r(live, t99);
					}
					let t100 = and_r(t88, live);
					let t101 = x14;
					x14 = (x14).wrapping_add(1u32);
					t88 = and_r(t88, live);
				}
				if any(&live) {
					let t102 = splat(4294967295u32);
					res = bsl_r(live, t102, res);
					live = bic_r(live, live);
				}
			}
		}
	}
	res
}

/// `sk_label_remove`.
#[inline(never)]
pub(super) unsafe fn i4fff1d71304dc704(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], mut x2: [uint32x4_t; 16]) {
	let mut x3 = [Z; 8];
	let mut x4 = [Z; 16];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = i7f54ce1435ba8d27(l, lid0, live, x1);
	let t1 = mvn_r(t0);
	let t2 = and_r(t1, live);
	if any(&t2) {
		return;
	}
	x3 = i968bbc1ecc30423a(l, lid0, live, x0, x1);
	let t3 = add64(x0, splat64(18768u64));
	let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r]));
	let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r]));
	let t6 = cat_w(t4, t5);
	let t7 = add64(t3, t6);
	let t8 = add64(t7, splat64((1u64).wrapping_mul(8u64)));
	x4 = lda_u64(t8, live);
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
	let t13 = add64(x0, splat64(18768u64));
	let t14: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r]));
	let t15: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r]));
	let t16 = cat_w(t14, t15);
	let t17 = add64(t13, t16);
	let t18 = add64(t17, splat64((0u64).wrapping_mul(8u64)));
	let t19 = lda_u64(t18, live);
	let t20 = ne64(t19, x1);
	let t21 = eq64(x2, splat64(0u64));
	let t22 = orr_r(t20, t21);
	let t23 = and_r(t22, live);
	if any(&t23) {
		return;
	}
	let t24 = add64(x0, splat64(64u64));
	let t25 = lda_u64(t24, live);
	let t26 = mul64(splat64(2u64), x4);
	let t27 = mul64(t26, x2);
	let t28 = mul64(x2, x2);
	let t29 = sub64(t27, t28);
	let t30 = sub64(t25, t29);
	sta_u64(t24, live, t30);
	let t31 = add64(x0, splat64(18768u64));
	let t32: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r]));
	let t33: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r]));
	let t34 = cat_w(t32, t33);
	let t35 = add64(t31, t34);
	let t36 = add64(t35, splat64((1u64).wrapping_mul(8u64)));
	let t37 = lda_u64(t36, live);
	let t38 = sub64(t37, x2);
	sta_u64(t36, live, t38);
	let t39 = eq64(x4, x2);
	let t40 = and_r(t39, live);
	if any(&t40) {
		let t41 = add64(x0, splat64(72u64));
		let t42 = lda_u64(t41, live);
		let t43 = t42;
		let t44 = add64(t42, splat64(1u64));
		sta_u64(t41, live, t44);
	}
}

/// `clif_f16_side`.
#[inline(never)]
pub(super) unsafe fn i513f896305560747(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: u32, x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x16: u64 = 0;
	let [mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x18, mut x19, mut x23, mut x24, mut x25, mut x26] = [[Z; 8]; 18];
	let [mut x17, mut x20, mut x21, mut x22] = [[Z; 16]; 4];
	let mut live = k;
	let mut res = [Z; 16];
	x4 = i93ea146c657b2597(l, lid0, live, x0, x1, (44u32).wrapping_add((4u32).wrapping_mul(x2)));
	x5 = i93ea146c657b2597(l, lid0, live, x0, x1, (60u32).wrapping_add((4u32).wrapping_mul(x2)));
	x6 = core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32(((10u32) & 31) as i32))));
	let t0 = splat(4u32);
	let t1 = mul_r(x6, t0);
	let t2 = i885df60e8180445f(l, lid0, live, x0, x1, x5, t1, 4u32);
	x7 = lo(t2);
	let t3 = mul_r(x6, t0);
	let t4 = add_r(t3, t0);
	let t5 = i885df60e8180445f(l, lid0, live, x0, x1, x5, t4, 4u32);
	x8 = lo(t5);
	let t6 = i93ea146c657b2597(l, lid0, live, x0, x1, 4u32);
	let t7 = splat(255u32);
	let t8 = add_r(t6, t7);
	x9 = core::array::from_fn(|r| vshlq_u32(t8[r], vnegq_s32(vdupq_n_s32(((8u32) & 31) as i32))));
	let t9 = mul_r(x6, t0);
	let t10 = sub_r(x9, t9);
	x10 = ic66877c3eb8a5d9c(l, lid0, live, t0, t10);
	let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32(((8u32) & 31) as i32))));
	let t12 = splat(3u32);
	x11 = and_r(t11, t12);
	let t13 = [Z; 8];
	let t14 = ceq_r(x11, t13);
	let mut t15 = [Z; 8];
	let t16 = and_r(live, t14);
	let t17 = bic_r(live, t14);
	{
		t15 = bsl_r(t16, t13, t15);
	}
	if any(&t17) {
		let t18 = splat(1u32);
		let t19 = sub_r(x11, t18);
		let t20 = splat(2u32);
		let t21 = mul_r(t20, t19);
		let t22 = add_r(x7, t21);
		let t23 = ic66877c3eb8a5d9c(l, lid0, t17, t22, x8);
		let t24 = i885df60e8180445f(l, lid0, t17, x0, x1, x4, t23, 2u32);
		let t25: [uint32x4_t; 8] = lo(t24);
		t15 = bsl_r(t17, t25, t15);
	}
	x12 = t15;
	let t26 = splat(2u32);
	let t27 = mul_r(t26, x11);
	let t28 = add_r(x7, t27);
	let t29 = ic66877c3eb8a5d9c(l, lid0, live, t28, x8);
	let t30 = i885df60e8180445f(l, lid0, live, x0, x1, x4, t29, 2u32);
	x13 = lo(t30);
	let t31 = mul_r(t26, x10);
	x14 = add_r(x7, t31);
	x15 = and_r(x3, t7);
	x16 = 9259542123273814144u64;
	let t32: [uint32x4_t; 8] = lo(x15);
	x17 = mul64(cat_w(t32, [Z; 8]), splat64(72340172838076673u64));
	x18 = x12;
	x19 = x12;
	let mut t33 = live;
	loop {
		// Lanes part: each its own rounds.
		let t34 = clt_r(x19, x13);
		t33 = and_r(t33, t34);
		if !(any(&t33)) { break; }
		let t35 = add_r(x14, x19);
		let t36 = ic66877c3eb8a5d9c(l, lid0, t33, t35, x8);
		x20 = i885df60e8180445f(l, lid0, t33, x0, x1, x4, t36, 8u32);
		let t37 = orr_r(x20, splat64(x16));
		let t38 = and_r(x17, splat64(!(x16)));
		x21 = sub64(t37, t38);
		let t39: [uint32x4_t; 16] = core::array::from_fn(|r| vmvnq_u32(x20[r]));
		let t40 = and_r(t39, x17);
		let t41 = eor_r(x20, x17);
		let t42 = mvn_r(t41);
		let t43 = mvn_r(x21);
		let t44 = and_r(t42, t43);
		let t45 = orr_r(t40, t44);
		x22 = and_r(splat64(x16), t45);
		x23 = sub_r(x13, x19);
		let t46 = splat(8u32);
		let t47 = cge_r(x23, t46);
		let mut t48 = [Z; 16];
		let t49 = and_r(t33, t47);
		let t50 = bic_r(t33, t47);
		{
			t48 = bsl_w(t49, x22, t48);
		}
		{
			let t51 = mul_r(t46, x23);
			let t52: [uint32x4_t; 8] = lo(t51);
			let t53 = shlv64(splat64(1u64), t52);
			let t54 = sub64(t53, splat64(1u64));
			let t55 = and_r(x22, t54);
			t48 = bsl_w(t50, t55, t48);
		}
		let t56 = i83e4c1146d101f9d(l, lid0, t33, t48);
		let t57 = add_r(x18, t56);
		x18 = bsl_r(t33, t57, x18);
		let t58 = and_r(t33, live);
		x19 = add_r(x19, t46);
	}
	x12 = x18;
	let t59 = i93ea146c657b2597(l, lid0, live, x0, x1, 16u32);
	let t60: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t59[r], vnegq_s32(vdupq_n_s32(((((((4u32).wrapping_mul(x2)).wrapping_add(16u32)) & (31u32))) & 31) as i32))));
	let t61 = splat(15u32);
	x24 = and_r(t60, t61);
	let t62 = splat(1u32);
	let t63 = sub_r(x10, t62);
	let t64 = mul_r(t26, t63);
	let t65 = add_r(x7, t64);
	let t66 = ic66877c3eb8a5d9c(l, lid0, live, t65, x8);
	let t67 = i885df60e8180445f(l, lid0, live, x0, x1, x4, t66, 2u32);
	x25 = lo(t67);
	let t68 = add_r(x14, x25);
	let t69 = mul_r(x12, x24);
	let t70 = add_r(t68, t69);
	x26 = ic66877c3eb8a5d9c(l, lid0, live, t70, x8);
	let t71 = i885df60e8180445f(l, lid0, live, x0, x1, x4, x26, 8u32);
	let t72 = i782cd39214e5e9d5(l, lid0, live, x24);
	res = and_r(t71, t72);
	return res;
}

/// `clif_f16_end_stated`.
#[inline(always)]
pub(super) unsafe fn i515454e9892ac8e5(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = ifa9be41c1587e377(l, lid0, live, x0, x1, x2);
	let t1 = i9f2e45cf719ae955(l, lid0, live, x0, x1, x2);
	res = add_r(t0, t1);
	return res;
}

