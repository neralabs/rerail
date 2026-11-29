//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `phase_ixmarks`.
#[inline(never)]
pub(super) unsafe fn i3aaea964bd572705(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: [uint32x4_t; 8], x4: [uint32x4_t; 8]) {
	let [mut x5, mut x6, mut x7, mut x8, mut x10, mut x11, mut x12, mut x13] = [[Z; 8]; 8];
	let mut x9 = [Z; 16];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x2b.wrapping_add(188u64 as usize) as *const u8, t1, 200);
	let mut t3x = [0u32; 32];
	let mut t3y = [0u32; 32];
	for r in 0..8 { vst1q_u32(t3x.as_mut_ptr().add(4 * r), x4[r]); vst1q_u32(t3y.as_mut_ptr().add(4 * r), t2[r]); }
	for j in 0..32 { t3x[j] = (t3x[j] as u32).checked_div(t3y[j] as u32).unwrap_or(0) as u32; }
	x5 = [vld1q_u32(t3x.as_ptr().add(0)), vld1q_u32(t3x.as_ptr().add(4)), vld1q_u32(t3x.as_ptr().add(8)), vld1q_u32(t3x.as_ptr().add(12)), vld1q_u32(t3x.as_ptr().add(16)), vld1q_u32(t3x.as_ptr().add(20)), vld1q_u32(t3x.as_ptr().add(24)), vld1q_u32(t3x.as_ptr().add(28))];
	let t4 = ix_on(live, t0);
	let t5 = ld_u32(x2b.wrapping_add(188u64 as usize) as *const u8, t4, 200);
	let mut t6x = [0u32; 32];
	let mut t6y = [0u32; 32];
	for r in 0..8 { vst1q_u32(t6x.as_mut_ptr().add(4 * r), x4[r]); vst1q_u32(t6y.as_mut_ptr().add(4 * r), t5[r]); }
	for j in 0..32 { t6x[j] = (t6x[j] as u32).checked_rem(t6y[j] as u32).unwrap_or(0) as u32; }
	x6 = [vld1q_u32(t6x.as_ptr().add(0)), vld1q_u32(t6x.as_ptr().add(4)), vld1q_u32(t6x.as_ptr().add(8)), vld1q_u32(t6x.as_ptr().add(12)), vld1q_u32(t6x.as_ptr().add(16)), vld1q_u32(t6x.as_ptr().add(20)), vld1q_u32(t6x.as_ptr().add(24)), vld1q_u32(t6x.as_ptr().add(28))];
	x7 = if3d2942da3dcd8b5(l, lid0, live, x0, x2b, x2i, x5);
	let t7 = i9da03b702350a9f6(l, lid0, live, x0, x2b, x2i, x5);
	let t8 = and_r(live, t7);
	{
		live = bic_r(live, t8);
	}
	if any(&live) {
		let t9 = iota(x1i);
		let t10 = ix_on(live, t9);
		let t11 = ld_u64(x1b as *const u8, t10, 40);
		let t12 = splat(4u32);
		let t13 = mul_r(t12, x4);
		let t14 = add_r(x3, t13);
		let t15: [uint32x4_t; 8] = lo(t14);
		let t16 = add64(t11, cat_w(t15, [Z; 8]));
		x8 = lda_u32(t16, live);
		let t17 = ix_on(live, t9);
		let t18 = ld_u64(x1b as *const u8, t17, 40);
		let t19 = ix_on(live, t9);
		let t20 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t19, 40);
		let t21 = splat(8u32);
		let t22 = mul_r(t21, x8);
		let t23 = add_r(t20, t22);
		let t24: [uint32x4_t; 8] = lo(t23);
		let t25 = add64(t18, cat_w(t24, [Z; 8]));
		x9 = lda_u64(t25, live);
		let t26 = splat(32u32);
		let t27 = add_r(x7, t26);
		let t28 = ie820b1b77c50be08(l, lid0, live, x0, t27, 4u32);
		let t29: [uint32x4_t; 8] = lo(x9);
		let t30 = ix_on(live, t0);
		let t31 = ld_u32(x2b.wrapping_add(196u64 as usize) as *const u8, t30, 200);
		let t32 = splat(1u32);
		let t33 = sub_r(t31, t32);
		let t34 = and_r(t29, t33);
		let t35 = mul_r(t12, t34);
		let t36 = add_r(t28, t35);
		let t37: [uint32x4_t; 8] = lo(t36);
		let t38 = add64(x0, cat_w(t37, [Z; 8]));
		x10 = lda_u32(t38, live);
		let t39 = shr64(x9, 32u64 as u32);
		let t40: [uint32x4_t; 8] = lo(t39);
		let t41 = splat(!1u32);
		x11 = and_r(t40, t41);
		x12 = x6;
		let mut t42 = live;
		let mut t43 = [Z; 8];
		loop {
			let t44 = cgt_r(x12, x10);
			let t45 = add_r(x12, t21);
			let t46 = cgt_r(t45, x6);
			let t47 = and_r(t44, t46);
			t42 = core::array::from_fn(|r| vandq_u32(vbicq_u32(t42[r], t43[r]), t47[r]));
			if !any(&t42) { break; }
			let mut t48 = [Z; 8];
			let t49 = ix_on(t42, t9);
			let t50 = ld_u64(x1b as *const u8, t49, 40);
			let t51 = ix_on(t42, t0);
			let t52 = ld_u32(x2b.wrapping_add(188u64 as usize) as *const u8, t51, 200);
			let t53 = mul_r(x5, t52);
			let t54 = add_r(t53, x12);
			let t55 = sub_r(t54, t32);
			let t56 = mul_r(t12, t55);
			let t57 = add_r(x3, t56);
			let t58: [uint32x4_t; 8] = lo(t57);
			let t59 = add64(t50, cat_w(t58, [Z; 8]));
			x13 = lda_u32(t59, t42);
			let t60 = ix_on(t42, t9);
			let t61 = ld_u64(x1b as *const u8, t60, 40);
			let t62 = ix_on(t42, t9);
			let t63 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t62, 40);
			let t64 = mul_r(t21, x13);
			let t65 = add_r(t63, t64);
			let t66: [uint32x4_t; 8] = lo(t65);
			let t67 = add64(t61, cat_w(t66, [Z; 8]));
			let t68 = lda_u64(t67, t42);
			let t69 = shr64(t68, 32u64 as u32);
			let t70: [uint32x4_t; 8] = lo(t69);
			let t71 = splat(!1u32);
			let t72 = and_r(t70, t71);
			let t73 = cne_r(t72, x11);
			let t74 = and_r(t42, t73);
			if any(&t74) {
				t48 = orr_r(t48, t74);
			}
			let t75: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t42[r], live[r]), t43[r]), t48[r]));
			if any(&t75) {
				let t76 = ix_on(t75, t0);
				let t77 = ld_u32(x2b.wrapping_add(184u64 as usize) as *const u8, t76, 200);
				let t78 = ix_on(t75, t0);
				let t79 = ld_u32(x2b.wrapping_add(188u64 as usize) as *const u8, t78, 200);
				let mut t80x = [0u32; 32];
				let mut t80y = [0u32; 32];
				for r in 0..8 { vst1q_u32(t80x.as_mut_ptr().add(4 * r), x13[r]); vst1q_u32(t80y.as_mut_ptr().add(4 * r), t79[r]); }
				for j in 0..32 { t80x[j] = (t80x[j] as u32).checked_rem(t80y[j] as u32).unwrap_or(0) as u32; }
				let t81: [uint32x4_t; 8] = [vld1q_u32(t80x.as_ptr().add(0)), vld1q_u32(t80x.as_ptr().add(4)), vld1q_u32(t80x.as_ptr().add(8)), vld1q_u32(t80x.as_ptr().add(12)), vld1q_u32(t80x.as_ptr().add(16)), vld1q_u32(t80x.as_ptr().add(20)), vld1q_u32(t80x.as_ptr().add(24)), vld1q_u32(t80x.as_ptr().add(28))];
				let t82 = ix_on(t75, t0);
				let t83 = ld_u32(x2b.wrapping_add(188u64 as usize) as *const u8, t82, 200);
				let mut t84x = [0u32; 32];
				let mut t84y = [0u32; 32];
				for r in 0..8 { vst1q_u32(t84x.as_mut_ptr().add(4 * r), x8[r]); vst1q_u32(t84y.as_mut_ptr().add(4 * r), t83[r]); }
				for j in 0..32 { t84x[j] = (t84x[j] as u32).checked_rem(t84y[j] as u32).unwrap_or(0) as u32; }
				let t85: [uint32x4_t; 8] = [vld1q_u32(t84x.as_ptr().add(0)), vld1q_u32(t84x.as_ptr().add(4)), vld1q_u32(t84x.as_ptr().add(8)), vld1q_u32(t84x.as_ptr().add(12)), vld1q_u32(t84x.as_ptr().add(16)), vld1q_u32(t84x.as_ptr().add(20)), vld1q_u32(t84x.as_ptr().add(24)), vld1q_u32(t84x.as_ptr().add(28))];
				let t86: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200)));
				let t87: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200)));
				let t88 = cat_w(lo(t86), lo(t87));
				let t89 = add64(splat64(x2b.wrapping_add(24u64 as usize) as usize as u64), t88);
				let t90 = cat_w(lo(t89), hi(t89));
				let t91: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<5>(x5[r]));
				let t92: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<27>(x5[r]));
				let t93 = cat_w(t91, t92);
				let t94 = add64(t90, t93);
				let t95: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200)));
				let t96: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200)));
				let t97 = cat_w(lo(t95), lo(t96));
				let t98 = add64(splat64(x2b.wrapping_add(4u64 as usize) as usize as u64), t97);
				let t99 = cat_w(lo(t98), hi(t98));
				let t100: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x5[r]));
				let t101: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x5[r]));
				let t102 = cat_w(t100, t101);
				let t103 = add64(t99, t102);
				let t104 = lda_u32(t103, t75);
				let t105 = ib057afa6a1bf10cc(l, lid0, t75, x0, t77, t81, t85, t94, t104);
				let t106 = and_r(t75, t105);
				{
					let t107 = splat(48u32);
					let t108 = add_r(x7, t107);
					let t109 = ie820b1b77c50be08(l, lid0, t106, x0, t108, 4u32);
					let t110 = mul_r(t12, x6);
					let t111 = add_r(t109, t110);
					let t112: [uint32x4_t; 8] = lo(t111);
					let t113 = add64(x0, cat_w(t112, [Z; 8]));
					let t114 = lda_u32(t113, t106);
					let t115 = orr_r(t114, t32);
					sta_u32(t113, t106, t115);
				}
				t43 = orr_r(t43, t75);
			}
			let t116: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t42[r], live[r]), t43[r]));
			let t117 = x12;
			x12 = add_r(x12, t116);
		}
	}
}

/// `clif_rel_len`.
#[inline(never)]
pub(super) unsafe fn i3b47668a112dab9d(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u64) -> [uint32x4_t; 8] {
	let mut x2: u64 = 0;
	let mut x3: u64 = 0;
	let mut x4 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	x2 = 0u64;
	x2 = x1;
	x3 = x2.wrapping_add(40u64);
	x4 = i1fcb4fc3c4652dbc(l, lid0, live, x0, x3);
	res = x4;
	return res;
}

/// `rel_create`.
#[inline(never)]
pub(super) unsafe fn i3b9ea482a65c06a6(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], arg5: *const u8, x2: u32, x3b: *const u8, x3i: u32, x4: [uint32x4_t; 8], x5: [uint32x4_t; 8], x6: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x9: u32 = 0;
	let [mut x7, mut x8, mut x10] = [[Z; 8]; 3];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat(1u32);
	let t1 = add_r(x4, t0);
	let t2 = splat(776u32);
	let t3 = mul_r(t1, t2);
	let t4 = splat(256u32);
	x7 = add_r(t4, t3);
	let t5 = splat(64u32);
	x8 = i5d08ca41c921edbb(l, lid0, live, arg5, x2, x7, t5);
	let t6 = splat(4294967295u32);
	let t7 = ceq_r(x8, t6);
	let t8 = and_r(live, t7);
	{
		res = bsl_r(t8, t6, res);
		live = bic_r(live, t8);
	}
	if any(&live) {
		x9 = 0u32;
		loop {
			let t9 = splat(x9);
			let t10 = clt_r(t9, x7);
			let t11 = and_r(t10, live);
			if !any(&t11) { break; }
			let t12 = splat(x9);
			let t13 = add_r(x8, t12);
			let t14: [uint32x4_t; 8] = lo(t13);
			let t15 = add64(x0, cat_w(t14, [Z; 8]));
			let t16 = splat64(0u64);
			sta_u64(t15, live, t16);
			x9 = x9.wrapping_add(8u32);
		}
		let t17 = [Z; 8];
		let t18 = add_r(x8, t17);
		let t19: [uint32x4_t; 8] = lo(t18);
		let t20 = add64(x0, cat_w(t19, [Z; 8]));
		sta_u32(t20, live, x4);
		let t21 = splat(208u32);
		let t22 = add_r(x8, t21);
		let t23: [uint32x4_t; 8] = lo(t22);
		let t24 = add64(x0, cat_w(t23, [Z; 8]));
		sta_u32(t24, live, t6);
		let t25 = ceq_r(x5, t6);
		let mut t26 = [Z; 8];
		let t27 = and_r(live, t25);
		let t28 = bic_r(live, t25);
		{
			t26 = bsl_r(t27, t17, t26);
		}
		{
			t26 = bsl_r(t28, x5, t26);
		}
		let t29: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t26[r], vdupq_n_u32(65535)));
		let t30: [uint32x4_t; 8] = lo(x8);
		let t31 = add64(x0, cat_w(t30, [Z; 8]));
		let t32 = add64(t31, splat64(16u64));
		sta_u16(t32, live, t29);
		let t33 = ceq_r(x5, t6);
		let mut t34 = [Z; 8];
		let t35 = and_r(live, t33);
		let t36 = bic_r(live, t33);
		{
			t34 = bsl_r(t35, t17, t34);
		}
		{
			t34 = bsl_r(t36, t0, t34);
		}
		let t37 = splat(32u32);
		let t38 = add_r(x8, t37);
		let t39: [uint32x4_t; 8] = lo(t38);
		let t40 = add64(x0, cat_w(t39, [Z; 8]));
		sta_u32(t40, live, t34);
		let t41 = splat(40u32);
		let t42 = add_r(x8, t41);
		let t43 = add_r(x8, t4);
		let t44 = i896e9f0a5f99fba1(l, lid0, live, x6);
		let t45 = iota(x3i);
		let t46: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t45[r], vdupq_n_u32(24)));
		let t47: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t45[r], vdupq_n_u32(24)));
		let t48 = cat_w(lo(t46), lo(t47));
		let t49 = add64(splat64(x3b as usize as u64), t48);
		let t50 = cat_w(lo(t49), hi(t49));
		ie3030d7edea4f94c(l, lid0, live, x0, t42, t43, t50, x4, t44);
		x10 = t17;
		x10 = splat(4u32);
		let t51 = splat(72u32);
		let t52 = add_r(x8, t51);
		let t53 = add_r(x8, t4);
		let t54 = mul_r(x4, t2);
		let t55 = add_r(t53, t54);
		icaaff665bc9ed00d(l, lid0, live, x0, t52, t55, &mut x10, t0, 6u32);
		res = bsl_r(live, x8, res);
		live = bic_r(live, live);
	}
	res
}

/// `sort_items`.
#[inline(never)]
pub(super) unsafe fn i3bbee7cf94eadfa5(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: *const u8) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i91ee839526a86b98(l, lid0, live, x0b, x0i);
	let t1 = mvn_r(t0);
	let t2 = and_r(t1, live);
	if any(&t2) {
		(x2.wrapping_add(90u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
		res = [Z; 8];
		return res;
	}
	let t3 = iota(x1i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u64(x1b as *const u8, t4, 64);
	let t6 = add64(t5, splat64(8u64));
	let t7 = [Z; 8];
	sta_u32(t6, live, t7);
	let t8 = ix_on(live, t3);
	let t9 = ld_u64(x1b as *const u8, t8, 64);
	let t10 = splat(12u32);
	ifb4a740fdafe1cce(l, lid0, live, t9, t10);
	let t11 = ix_on(live, t3);
	let t12 = ld_u64(x1b as *const u8, t11, 64);
	let t13 = splat(24u32);
	ifb4a740fdafe1cce(l, lid0, live, t12, t13);
	let t14 = ix_on(live, t3);
	let t15 = ld_u64(x1b as *const u8, t14, 64);
	let t16 = splat(32u32);
	ifb4a740fdafe1cce(l, lid0, live, t15, t16);
	let t17 = iota(x0i);
	let t18 = ix_on(live, t17);
	res = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t18, 40);
	return res;
}

/// `by_cols`.
#[inline(never)]
pub(super) unsafe fn i3c0296afced8f124(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3: u32 = 0;
	let [mut x4, mut x5] = [[Z; 16]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = iota(x0i);
		let t2 = ix_on(t0, t1);
		let t3 = ld_u32(x0b.wrapping_add(80u64 as usize) as *const u8, t2, 128);
		let t4 = splat(x3);
		let t5 = clt_r(t4, t3);
		t0 = and_r(t0, t5);
		if !any(&t0) { break; }
		let t6 = ix_on(t0, t1);
		let t7 = ld_u32(x0b.wrapping_add(64u64 as usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u8, t6, 128);
		x4 = ieaaf5b06b0f88926(l, lid0, t0, x0b, x0i, x1, t7);
		let t8 = ix_on(t0, t1);
		let t9 = ld_u32(x0b.wrapping_add(64u64 as usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u8, t8, 128);
		x5 = ieaaf5b06b0f88926(l, lid0, t0, x0b, x0i, x2, t9);
		let t10 = ne64(x4, x5);
		let t11 = and_r(t0, t10);
		{
			let t12 = lt64s(x4, x5);
			res = bsl_r(t11, t12, res);
			live = bic_r(live, t11);
		}
		let t13 = and_r(t0, live);
		let t14 = x3;
		x3 = x3.wrapping_add(1u32);
		t0 = and_r(t0, live);
	}
	if any(&live) {
		let t15 = clt_r(x1, x2);
		res = bsl_r(live, t15, res);
		live = bic_r(live, live);
	}
	res
}

/// `ix_of`.
#[inline(never)]
pub(super) unsafe fn i3c228683969ddddb(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16]) -> [[u8; 200]; 32] {
	let mut x2 = [[0u8; 200]; 32];
	let mut live = k;
	let mut res: [[u8; 200]; 32] = [[0u8; 200]; 32];
	if !any(&live) { return res; }
	let t0 = i7dceeecfd324d02c(l, lid0, live, x0b, x0i);
	let t1 = words8(live);
	for j in 0..32 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(184)), ((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 184); } }
	let t2 = i21aa605487e56a14(l, lid0, live, x1);
	let t3 = iota(0u32);
	let t4 = words8(t3);
	stj_u32(live, t2, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(184u64 as usize) as *mut u8).add(t4[j] as usize * 200));
	let t5 = ix_on(live, t3);
	let t6 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add(184u64 as usize) as *const u8, t5, 200);
	let t7 = iee18d63e4ba89977(l, lid0, live, x1, t6);
	let t8 = words8(t3);
	stj_u32(live, t7, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(188u64 as usize) as *mut u8).add(t8[j] as usize * 200));
	let t9 = ix_on(live, t3);
	let t10 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add(184u64 as usize) as *const u8, t9, 200);
	let t11 = splat(8u32);
	let t12 = add_r(t10, t11);
	let t13: [uint32x4_t; 8] = lo(t12);
	let t14 = add64(x1, cat_w(t13, [Z; 8]));
	let t15 = lda_u32(t14, live);
	let t16 = words8(t3);
	stj_u32(live, t15, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(192u64 as usize) as *mut u8).add(t16[j] as usize * 200));
	let t17 = splat(1u32);
	let t18 = words8(t3);
	stj_u32(live, t17, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(196u64 as usize) as *mut u8).add(t18[j] as usize * 200));
	loop {
		let t19 = ix_on(live, t3);
		let t20 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add(196u64 as usize) as *const u8, t19, 200);
		let t21 = ix_on(live, t3);
		let t22 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add(188u64 as usize) as *const u8, t21, 200);
		let t23 = clt_r(t20, t22);
		let t24 = and_r(t23, live);
		if !any(&t24) { break; }
		let t25 = ix_on(live, t3);
		let t26 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add(196u64 as usize) as *const u8, t25, 200);
		let t27 = splat(2u32);
		let t28 = mul_r(t26, t27);
		let t29 = words8(t3);
		stj_u32(live, t28, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(196u64 as usize) as *mut u8).add(t29[j] as usize * 200));
	}
	for j in 0..32 { { res[j] = (((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *const [u8; 200]).read_unaligned(); } }
	return res;
}

/// `parts_len`.
#[inline(always)]
pub(super) unsafe fn i3c6dc8bcdedbe1e6(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(328u64));
	let t1 = lda_u64(t0, live);
	res = lo(t1);
	return res;
}

/// `k0_places`.
#[inline(always)]
pub(super) unsafe fn i3ca098e3b64bf091(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = splat(1u32);
	let t1 = add_r(x0, t0);
	let t2 = splat(4u32);
	let t3 = mul_r(t2, t1);
	let t4 = splat(400u32);
	res = add_r(t4, t3);
	return res;
}

/// `clif_f16_start`.
#[inline(never)]
pub(super) unsafe fn i3cadeb3d07e16505(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i4ad2cbc19b1eadf6(l, lid0, live, x0, x1, x2);
	let t1 = add64(x1, splat64((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64)));
	let t2 = lda_u32(t1, live);
	res = ic66877c3eb8a5d9c(l, lid0, live, t0, t2);
	return res;
}

/// `ukl_sg_sum`.
#[inline(always)]
pub(super) unsafe fn i3d3438d06e30b9e2(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8]) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = ie7442337e4762b4d(l, lid0, live, x0);
	return res;
}

/// `rr_extra`.
#[inline(always)]
pub(super) unsafe fn i3dcd0291c597b7f1(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = i09c8767c53936eb8(l, lid0, live, x0, x1);
	let t1 = splat(2147483648u32);
	let t2 = and_r(t0, t1);
	let t3 = [Z; 8];
	res = cne_r(t2, t3);
	return res;
}

/// `ukl_sg_shuffle_xor`.
#[inline(always)]
pub(super) unsafe fn i3e23bf9611865431(l: &Launch, lid0: u32, x0: [uint32x4_t; 8], x1: u32) -> [uint32x4_t; 8] {
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
	let t0 = words8(x0);
	let t1 = splat(x1 & 31u32);
	let t2 = words8(t1);
	let mut t3 = [0u32; 32];
	for j in 0..32 { let v: u32 = match Some((j ^ t2[j] as usize) & 31) { Some(s) if (4294967295u32 >> s) & 1 != 0 => t0[s], Some(_) if !false => 0, _ => 0 }; t3[j] = v; }
	res = regs8(t3);
	return res;
}

/// `docs_of_docs_of_inner`.
#[inline(never)]
pub(super) unsafe fn i3e9b637ae5f61d0d(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x26 = [[0u8; 24]; 32];
	let mut x27 = [[0u8; 24]; 32];
	let mut x28 = [[0u8; 24]; 32];
	let mut x34 = [[0u8; 64]; 32];
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x19: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x35: u32 = 0;
	let mut x15_0: u64 = 0;
	let mut x15_8: u32 = 0;
	let mut x15_12: u32 = 0;
	let mut x15_16: u32 = 0;
	let mut x15_20: u32 = 0;
	let [mut x11, mut x13, mut x20, mut x21, mut x29, mut x30, mut x33, mut x31_0, mut x31_4] = [[Z; 8]; 9];
	let [mut x16, mut x17, mut x18, mut x22, mut x23, mut x32] = [[Z; 16]; 6];
	let mut live = splat(u32::MAX);
	let t0 = [Z; 8];
	x11 = t0;
	x12 = ia254258f365826cd(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x12.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x12.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(x8);
	x13 = sub_r(t1, x11);
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = and_r(live, t3);
		{
			let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = bic_r(t4, t6);
			let mut t8: [uint32x4_t; 8] = t6;
			if any(&t7) {
				let t9 = i162ef67b957a5c7f(l, lid0, t7, arg5);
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
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t11)[j]);
			}
		}
	}
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	x15_0 = (arg2 as *const u64).read_unaligned();
	x15_8 = (arg2.wrapping_add(8) as *const u32).read_unaligned();
	x15_12 = (arg2.wrapping_add(12) as *const u32).read_unaligned();
	x15_16 = (arg2.wrapping_add(16) as *const u32).read_unaligned();
	x15_20 = (arg2.wrapping_add(20) as *const u32).read_unaligned();
	let t16 = splat64(arg0 as usize as u64);
	let t17 = splat((arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x16 = ia80f21088587b443(l, lid0, splat(u32::MAX), t16, t17);
	let t18 = addrs_w(x16, splat(u32::MAX));
	let t19 = splat64(arg0 as usize as u64);
	let t20 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = ia80f21088587b443(l, lid0, splat(u32::MAX), t19, t20);
	let t21 = addrs_w(x17, splat(u32::MAX));
	let t22 = splat64(arg0 as usize as u64);
	let t23 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = ia80f21088587b443(l, lid0, splat(u32::MAX), t22, t23);
	let t24 = addrs_w(x18, splat(u32::MAX));
	x19 = x15_0 as u32;
	x20 = t0;
	x21 = i2a3b7ca4d8c93477(l, lid0, splat(u32::MAX), x16);
	x22 = splat64(9223372036854775807u64);
	let t25 = splat64(0u64);
	x23 = t25;
	x24 = 0u32;
	loop {
		let t26 = splat(x24);
		let t27 = clt_r(t26, x21);
		if !any(&t27) { break; }
		x25 = x9.wrapping_add(x24);
		let t28 = iota(x25);
		let t29 = clt_r(t28, x21);
		let mut t30: [uint32x4_t; 8] = t29;
		if any(&t29) {
			let t31 = i1bcaf7f851e93a68(l, lid0, t29, x16, t28);
			let t32 = splat(0i32 as u32);
			let t33: [uint32x4_t; 8] = core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(t31[r]), vreinterpretq_s32_u32(t32[r])));
			t30 = bsl_r(t29, t33, t30);
		}
		x29 = t30;
		x30 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		if any(&x29) {
			let t34 = i2909b1c55be2e3bc(l, lid0, x29, arg0, x19, x16, t28, x15_12, x26.as_mut_ptr() as *const u8, 0u32);
			x30 = bsl_r(x29, t34, x30);
			let t35 = i2909b1c55be2e3bc(l, lid0, x29, arg0, x19, x16, t28, x15_16, x27.as_mut_ptr() as *const u8, 0u32);
			let t36 = and_r(t35, x30);
			x30 = bsl_r(x29, t36, x30);
			let t37 = i2909b1c55be2e3bc(l, lid0, x29, arg0, x19, x16, t28, x15_20, x28.as_mut_ptr() as *const u8, 0u32);
			let t38 = and_r(t37, x30);
			x30 = bsl_r(x29, t38, x30);
		}
		let mut t39 = [Z; 8];
		let t40 = mvn_r(x30);
		{
			let t41 = splat(1u32);
			t39 = bsl_r(x30, t41, t39);
		}
		{
			t39 = bsl_r(t40, t0, t39);
		}
		let t42 = i43d03b3b49b87f0f(l, lid0, splat(u32::MAX), t39, x9, x10, arg8);
		let t43 = iota(0u32);
		x31_0 = ld_u32((t42.as_ptr() as *const u8) as *const u8, t43, 8);
		x31_4 = ld_u32((t42.as_ptr() as *const u8).wrapping_add(4) as *const u8, t43, 8);
		let t44 = mvn_r(x30);
		let t45 = and_r(x29, t44);
		let mut t46 = [Z; 16];
		let t47 = mvn_r(t45);
		{
			let t48 = cat_w(lo(t28), [Z; 8]);
			t46 = bsl_w(t45, t48, t46);
		}
		{
			let t49 = splat64(9223372036854775807u64);
			t46 = bsl_w(t47, t49, t46);
		}
		x32 = i6862ea4977790119(l, lid0, 1u32, t46, x9, x10, arg8);
		let t50 = lt64(x32, x22);
		let mut t51 = [Z; 16];
		let t52 = mvn_r(t50);
		{
			t51 = bsl_w(t50, x32, t51);
		}
		{
			t51 = bsl_w(t52, x22, t51);
		}
		x22 = t51;
		let mut t53 = [Z; 16];
		let t54 = mvn_r(x30);
		if any(&x30) {
			let t55 = ix_on(x30, t43);
			let t56 = ld_u64((x28.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t55, 24);
			let t57 = splat(8u32);
			let (mut t58xl, mut t58xh, mut t58yl, mut t58yh) = ([0u32; 32], [0u32; 32], [0u32; 32], [0u32; 32]);
			vst1q_u32(t58xl.as_mut_ptr().add(0), t56[0]); vst1q_u32(t58xh.as_mut_ptr().add(0), t56[8]); vst1q_u32(t58yl.as_mut_ptr().add(0), t57[0]); vst1q_u32(t58yh.as_mut_ptr().add(0), Z);
			vst1q_u32(t58xl.as_mut_ptr().add(4), t56[1]); vst1q_u32(t58xh.as_mut_ptr().add(4), t56[9]); vst1q_u32(t58yl.as_mut_ptr().add(4), t57[1]); vst1q_u32(t58yh.as_mut_ptr().add(4), Z);
			vst1q_u32(t58xl.as_mut_ptr().add(8), t56[2]); vst1q_u32(t58xh.as_mut_ptr().add(8), t56[10]); vst1q_u32(t58yl.as_mut_ptr().add(8), t57[2]); vst1q_u32(t58yh.as_mut_ptr().add(8), Z);
			vst1q_u32(t58xl.as_mut_ptr().add(12), t56[3]); vst1q_u32(t58xh.as_mut_ptr().add(12), t56[11]); vst1q_u32(t58yl.as_mut_ptr().add(12), t57[3]); vst1q_u32(t58yh.as_mut_ptr().add(12), Z);
			vst1q_u32(t58xl.as_mut_ptr().add(16), t56[4]); vst1q_u32(t58xh.as_mut_ptr().add(16), t56[12]); vst1q_u32(t58yl.as_mut_ptr().add(16), t57[4]); vst1q_u32(t58yh.as_mut_ptr().add(16), Z);
			vst1q_u32(t58xl.as_mut_ptr().add(20), t56[5]); vst1q_u32(t58xh.as_mut_ptr().add(20), t56[13]); vst1q_u32(t58yl.as_mut_ptr().add(20), t57[5]); vst1q_u32(t58yh.as_mut_ptr().add(20), Z);
			vst1q_u32(t58xl.as_mut_ptr().add(24), t56[6]); vst1q_u32(t58xh.as_mut_ptr().add(24), t56[14]); vst1q_u32(t58yl.as_mut_ptr().add(24), t57[6]); vst1q_u32(t58yh.as_mut_ptr().add(24), Z);
			vst1q_u32(t58xl.as_mut_ptr().add(28), t56[7]); vst1q_u32(t58xh.as_mut_ptr().add(28), t56[15]); vst1q_u32(t58yl.as_mut_ptr().add(28), t57[7]); vst1q_u32(t58yh.as_mut_ptr().add(28), Z);
			for j in 0..32 { let q = (((t58xh[j] as u64) << 32 | t58xl[j] as u64) as u64).checked_div(((t58yh[j] as u64) << 32 | t58yl[j] as u64) as u64).unwrap_or(0) as u64; t58xl[j] = q as u32; t58xh[j] = (q >> 32) as u32; }
			let t59: [uint32x4_t; 8] = [vld1q_u32(t58xl.as_ptr().add(0)), vld1q_u32(t58xl.as_ptr().add(4)), vld1q_u32(t58xl.as_ptr().add(8)), vld1q_u32(t58xl.as_ptr().add(12)), vld1q_u32(t58xl.as_ptr().add(16)), vld1q_u32(t58xl.as_ptr().add(20)), vld1q_u32(t58xl.as_ptr().add(24)), vld1q_u32(t58xl.as_ptr().add(28))];
			let t60: [uint32x4_t; 8] = [vld1q_u32(t58xh.as_ptr().add(0)), vld1q_u32(t58xh.as_ptr().add(4)), vld1q_u32(t58xh.as_ptr().add(8)), vld1q_u32(t58xh.as_ptr().add(12)), vld1q_u32(t58xh.as_ptr().add(16)), vld1q_u32(t58xh.as_ptr().add(20)), vld1q_u32(t58xh.as_ptr().add(24)), vld1q_u32(t58xh.as_ptr().add(28))];
			let t61 = cat_w(t59, t60);
			t53 = bsl_w(x30, t61, t53);
		}
		{
			t53 = bsl_w(t54, t25, t53);
		}
		let t62 = i6862ea4977790119(l, lid0, 0u32, t53, x9, x10, arg8);
		x23 = add64(x23, t62);
		if any(&x30) {
			x33 = add_r(x20, x31_0);
			let t63 = words8(x30);
			for j in 0..32 { if t63[j] != 0 { core::ptr::write_bytes(((x34.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)) as *mut u8, 0, 64); } }
			let t64 = splat(x15_8);
			let t65 = i660936b70cfa89db(l, lid0, x30, x16, t28, t64);
			let t66 = words8(t43);
			stj_u64(x30, t65, |j| ((x34.as_mut_ptr() as *const u8) as *mut u8).add(t66[j] as usize * 64));
			let t67 = ix_on(x30, t43);
			let t68 = ld_u32((x26.as_mut_ptr() as *const u8) as *const u8, t67, 24);
			let t69 = cat_w(lo(t68), [Z; 8]);
			let t70 = words8(t43);
			stj_u64(x30, t69, |j| ((x34.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t70[j] as usize * 64));
			let t71 = ix_on(x30, t43);
			let t72 = ld_u32((x27.as_mut_ptr() as *const u8) as *const u8, t71, 24);
			let t73 = cat_w(lo(t72), [Z; 8]);
			let t74 = words8(t43);
			stj_u64(x30, t73, |j| ((x34.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t74[j] as usize * 64));
			let t75 = ix_on(x30, t43);
			let t76 = ld_u32((x28.as_mut_ptr() as *const u8) as *const u8, t75, 24);
			let t77 = cat_w(lo(t76), [Z; 8]);
			let t78 = words8(t43);
			stj_u64(x30, t77, |j| ((x34.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t78[j] as usize * 64));
			let t79 = ix_on(x30, t43);
			let t80 = ld_u64((x26.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t79, 24);
			let t81 = words8(t43);
			stj_u64(x30, t80, |j| ((x34.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t81[j] as usize * 64));
			let t82 = ix_on(x30, t43);
			let t83 = ld_u64((x26.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t82, 24);
			let t84 = words8(t43);
			stj_u64(x30, t83, |j| ((x34.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t84[j] as usize * 64));
			let t85 = ix_on(x30, t43);
			let t86 = ld_u64((x27.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t85, 24);
			let t87 = words8(t43);
			stj_u64(x30, t86, |j| ((x34.as_mut_ptr() as *const u8).wrapping_add(48) as *mut u8).add(t87[j] as usize * 64));
			let t88 = ix_on(x30, t43);
			let t89 = ld_u64((x27.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t88, 24);
			let t90 = words8(t43);
			stj_u64(x30, t89, |j| ((x34.as_mut_ptr() as *const u8).wrapping_add(56) as *mut u8).add(t90[j] as usize * 64));
			x35 = 0u32;
			loop {
				if !(x35 < 8u32) { break; }
				let t91 = ix_on(x30, t43);
				let t92 = ld_u64((x34.as_mut_ptr() as *const u8).wrapping_add((x35 as u64).wrapping_mul(8u64) as usize) as *const u8, t91, 64);
				let t93 = splat(8u32);
				let t94 = mul_r(t93, x33);
				let t95 = splat(x35);
				let t96 = add_r(t94, t95);
				let t97 = mul_r(t93, t96);
				let t98 = splat(352u32);
				let t99 = add_r(t98, t97);
				let t100: [uint32x4_t; 8] = lo(t99);
				let t101 = add64(x17, cat_w(t100, [Z; 8]));
				sta_u64(t101, x30, t92);
				let t102 = x35;
				x35 = x35.wrapping_add(1u32);
			}
			let t103 = splat(3u32);
			let t104 = mul_r(t103, x33);
			let t105 = ix_on(x30, t43);
			let t106 = ld_u32((x26.as_mut_ptr() as *const u8) as *const u8, t105, 24);
			let t107: [uint32x4_t; 8] = lo(t106);
			let t108 = shl64(cat_w(t107, [Z; 8]), 32u64 as u32);
			let t109 = ix_on(x30, t43);
			let t110 = ld_u64((x26.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t109, 24);
			let t111 = orr_r(t108, t110);
			i570362f56da570fd(l, lid0, x30, x18, t104, t111);
			let t112 = mul_r(t103, x33);
			let t113 = splat(1u32);
			let t114 = add_r(t112, t113);
			let t115 = ix_on(x30, t43);
			let t116 = ld_u32((x27.as_mut_ptr() as *const u8) as *const u8, t115, 24);
			let t117: [uint32x4_t; 8] = lo(t116);
			let t118 = shl64(cat_w(t117, [Z; 8]), 32u64 as u32);
			let t119 = ix_on(x30, t43);
			let t120 = ld_u64((x27.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t119, 24);
			let t121 = orr_r(t118, t120);
			i570362f56da570fd(l, lid0, x30, x18, t114, t121);
			let t122 = mul_r(t103, x33);
			let t123 = splat(2u32);
			let t124 = add_r(t122, t123);
			let t125 = ix_on(x30, t43);
			let t126 = ld_u32((x28.as_mut_ptr() as *const u8) as *const u8, t125, 24);
			let t127: [uint32x4_t; 8] = lo(t126);
			let t128 = shl64(cat_w(t127, [Z; 8]), 32u64 as u32);
			let t129 = orr_r(t128, splat64(320u64));
			i570362f56da570fd(l, lid0, x30, x18, t124, t129);
		}
		x20 = add_r(x20, x31_4);
		x24 = x24.wrapping_add(x10);
	}
	ib94e29d335e87dd6(l, lid0, splat(u32::MAX));
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
		return;
	} else {
		let t130 = iota(x9);
		let t131 = cne_r(t130, t0);
		let t132 = and_r(live, t131);
		{
			live = bic_r(live, t132);
		}
		if any(&live) {
			let t133 = ne64(x22, splat64(9223372036854775807u64));
			let t134 = add64(x17, splat64(336u64));
			let t135: [usize; 32] = core::array::from_fn(|j| t21[j].wrapping_add(336u64 as u64 as usize));
			let t136 = ldj_u64(|j| (t135[j] as *const u8) as *const u8);
			let t137 = eq64(t136, splat64((9223372036854775808u64 as i64) as u64));
			let t138 = and_r(t133, t137);
			let t139 = and_r(live, t138);
			{
				let t140: [uint32x4_t; 8] = lo(x22);
				let t141 = splat(x15_8);
				let t142 = i660936b70cfa89db(l, lid0, t139, x16, t140, t141);
				let t143 = add64(x17, splat64(336u64));
				let t144: [usize; 32] = core::array::from_fn(|j| t21[j].wrapping_add(336u64 as u64 as usize));
				sta_u64(t143, t139, t142);
			}
			ic1b8cb801d310eeb(l, lid0, live, x17, x20);
			let t145 = add64(x17, splat64(344u64));
			let t146: [usize; 32] = core::array::from_fn(|j| t21[j].wrapping_add(344u64 as u64 as usize));
			sta_u64(t145, live, x23);
			let t147 = splat(3u32);
			let t148 = mul_r(t147, x20);
			let t149 = ic29912d03bba47ec(l, lid0, live, x18, t148);
		}
	}
}

/// `layer_get`.
#[inline(never)]
pub(super) unsafe fn i3f4d245b0d082492(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(56u64 as usize) as *const u8, t1, 64);
	if632f7a3d9b781d3(l, lid0, live, t2, 1u32);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b as *const u8, t3, 64);
	res = i1aae886c4512f3bb(l, lid0, live, t4, x1, x2);
	return res;
}

/// `ord_rank`.
#[inline(never)]
pub(super) unsafe fn i3fc381b694a3bd6a(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x3, mut x4, mut x5, mut x6] = [[Z; 8]; 4];
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = splat(!63u32);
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
		let t9 = clt_r(x6, x4);
		t8 = and_r(t8, t9);
		if !any(&t8) { break; }
		let t10 = cne_r(x6, x2);
		let t11 = and_r(t8, t10);
		let mut t12: [uint32x4_t; 8] = t10;
		if any(&t11) {
			let t13 = i301564d7d6e547db(l, lid0, t11, x0b, x0i, x6, x2);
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

/// `merge_sketch_inner`.
#[inline(never)]
pub(super) unsafe fn i4066b9c9db5395d3(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let [mut x11, mut x13] = [[Z; 8]; 2];
	let mut x17 = [Z; 16];
	let mut live = splat(u32::MAX);
	let t0 = [Z; 8];
	x11 = t0;
	x12 = ia254258f365826cd(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x12.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x12.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(x8);
	x13 = sub_r(t1, x11);
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = and_r(live, t3);
		{
			let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = bic_r(t4, t6);
			let mut t8: [uint32x4_t; 8] = t6;
			if any(&t7) {
				let t9 = i162ef67b957a5c7f(l, lid0, t7, arg5);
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
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t11)[j]);
			}
		}
	}
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t16 = idf3d83862567450d(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 0i32 != 0);
	let t17 = splat64(arg0 as usize as u64);
	let t18 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t19 = ia80f21088587b443(l, lid0, splat(u32::MAX), t17, t18);
	let t20 = iota(0u32);
	let t21 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t20, 40);
	let t22 = i98ee053a308c1eb4(l, lid0, splat(u32::MAX), t19, t21);
	let t23 = splat64(arg0 as usize as u64);
	let t24 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = ia80f21088587b443(l, lid0, splat(u32::MAX), t23, t24);
	let t25 = addrs_w(x17, splat(u32::MAX));
	let t26 = splat64(arg0 as usize as u64);
	let t27 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t28 = ia80f21088587b443(l, lid0, splat(u32::MAX), t26, t27);
	i1ee3d1860dca5ab8(l, lid0, t16.as_ptr() as *const u8, 0u32, x17, t28, x13, x9, x10, arg8, arg8_x7, arg5);
}

/// `side_a`.
#[inline(never)]
pub(super) unsafe fn i40e011f09a02e2f5(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg2: *const u8) -> [u8; 8] {
	let mut x1_0: u32 = 0;
	let mut x1_4: u32 = 0;
	let mut live = k;
	let mut res: [u8; 8] = [0u8; 8];
	if !any(&live) { return res; }
	x1_0 = 0u32;
	x1_4 = 0u32;
	x1_0 = (arg2 as *const u64).read_unaligned() as u32;
	x1_4 = (arg2.wrapping_add(8usize) as *const u64).read_unaligned() as u32;
	let mut t0 = [0u8; 8];
	(t0.as_mut_ptr().add(0) as *mut u32).write_unaligned(x1_0);
	(t0.as_mut_ptr().add(4) as *mut u32).write_unaligned(x1_4);
	res = (t0.as_ptr() as *const [u8; 8]).read_unaligned();
	return res;
}

/// `phase_pscan`.
#[inline(never)]
pub(super) unsafe fn i411857ae59b4ec10(l: &Launch, lid0: u32, x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16], x2: u32, x3: u32, arg8: *const u8, arg5: *const u8) {
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x6, mut x7, mut x10, mut x11_0, mut x11_4] = [[Z; 8]; 5];
	let mut live = splat(u32::MAX);
	x6 = i8f5c2dc3a8947b95(l, lid0, splat(u32::MAX), x0b, x0i);
	let t0 = [Z; 8];
	x7 = t0;
	x8 = 0u32;
	loop {
		let t1 = splat(x8);
		let t2 = clt_r(t1, x6);
		if !any(&t2) { break; }
		x9 = x2.wrapping_add(x8);
		let t3 = iota(x9);
		let t4 = clt_r(t3, x6);
		let mut t5 = [Z; 8];
		let t6 = mvn_r(t4);
		if any(&t4) {
			let t7 = iota(x0i);
			let t8 = ix_on(t4, t7);
			let t9 = ld_u64(x0b as *const u8, t8, 64);
			let t10 = ix_on(t4, t7);
			let t11 = ld_u32(x0b.wrapping_add(52u64 as usize) as *const u8, t10, 64);
			let t12: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32)));
			let t13 = add_r(t11, t12);
			let t14: [uint32x4_t; 8] = lo(t13);
			let t15 = add64(t9, cat_w(t14, [Z; 8]));
			let t16 = lda_u32(t15, t4);
			t5 = bsl_r(t4, t16, t5);
		}
		{
			t5 = bsl_r(t6, t0, t5);
		}
		x10 = t5;
		let t17 = i43d03b3b49b87f0f(l, lid0, splat(u32::MAX), x10, x2, x3, arg8);
		let t18 = iota(0u32);
		x11_0 = ld_u32((t17.as_ptr() as *const u8) as *const u8, t18, 8);
		x11_4 = ld_u32((t17.as_ptr() as *const u8).wrapping_add(4) as *const u8, t18, 8);
		let t19 = clt_r(t3, x6);
		if any(&t19) {
			let t20 = cne_r(x10, t0);
			let t21 = and_r(t19, t20);
			if any(&t21) {
				let t22 = iota(x0i);
				let t23 = ix_on(t21, t22);
				let t24 = ld_u64(x0b as *const u8, t23, 64);
				let t25 = ix_on(t21, t22);
				let t26 = ld_u32(x0b.wrapping_add(56u64 as usize) as *const u8, t25, 64);
				let t27 = add_r(x7, x11_0);
				let t28 = splat(4u32);
				let t29 = mul_r(t28, t27);
				let t30 = add_r(t26, t29);
				let t31: [uint32x4_t; 8] = lo(t30);
				let t32 = add64(t24, cat_w(t31, [Z; 8]));
				sta_u32(t32, t21, t3);
			}
			let t33 = add_r(x7, x11_0);
			let t34 = add_r(t33, x10);
			let t35 = splat(1u32);
			let t36 = sub_r(t34, t35);
			let t37 = iota(x0i);
			let t38 = ix_on(t19, t37);
			let t39 = ld_u64(x0b as *const u8, t38, 64);
			let t40 = ix_on(t19, t37);
			let t41 = ld_u32(x0b.wrapping_add(24u64 as usize) as *const u8, t40, 64);
			let t42: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32)));
			let t43 = add_r(t41, t42);
			let t44: [uint32x4_t; 8] = lo(t43);
			let t45 = add64(t39, cat_w(t44, [Z; 8]));
			sta_u32(t45, t19, t36);
		}
		x7 = add_r(x7, x11_4);
		x8 = x8.wrapping_add(x3);
	}
	if (((x2) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x2) as u64) || ((0u32) as u64) > ((x2) as u64 + 31))) {
		return;
	} else {
		let t46 = iota(x2);
		let t47 = cne_r(t46, t0);
		let t48 = and_r(live, t47);
		{
			live = bic_r(live, t48);
		}
		if any(&live) {
			let t49 = iota(x0i);
			let t50 = ix_on(live, t49);
			let t51 = ld_u64(x0b as *const u8, t50, 64);
			let t52 = ix_on(live, t49);
			let t53 = ld_u32(x0b.wrapping_add(56u64 as usize) as *const u8, t52, 64);
			let t54 = splat(4u32);
			let t55 = mul_r(t54, x7);
			let t56 = add_r(t53, t55);
			let t57: [uint32x4_t; 8] = lo(t56);
			let t58 = add64(t51, cat_w(t57, [Z; 8]));
			sta_u32(t58, live, x6);
			let t59 = ix_on(live, t49);
			let t60 = ld_u64(x0b as *const u8, t59, 64);
			let t61 = add64(t60, splat64(20u64));
			sta_u32(t61, live, x7);
			let t62 = i336ea059f4954a88(l, lid0, live, x1);
			let t63 = iee351d72c0be3306(l, lid0, live, x1, arg5, 1u32, t62, x7);
		}
	}
}

/// `rr_entry`.
#[inline(never)]
pub(super) unsafe fn i4241e26883c84136(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = (*x0)[1];
	let t1 = if1d8415b62f8deff(l, lid0, live, t0, &mut (*((*x0)[4..].as_mut_ptr() as *mut [[uint32x4_t; 16]; 21])), x1);
	let t2 = splat(4u32);
	let t3 = mul_r(t2, t1);
	let t4 = splat(336u32);
	let t5 = add_r(t4, t3);
	let t6: [uint32x4_t; 8] = lo(t5);
	let t7 = add64((*x0)[3], cat_w(t6, [Z; 8]));
	res = lda_u32(t7, live);
	return res;
}

/// `ukl_sg_shuffle_up_u64`.
#[inline(never)]
pub(super) unsafe fn i425091208f432911(l: &Launch, lid0: u32, x0: [uint32x4_t; 16], x1: u32) -> [uint32x4_t; 16] {
	let [mut x2, mut x3] = [[Z; 8]; 2];
	let mut live = splat(u32::MAX);
	let mut res = [Z; 16];
	let t0: [uint32x4_t; 8] = lo(x0);
	x2 = ie1c7fb03cd3b9ffd(l, lid0, splat(u32::MAX), t0, x1);
	let t1 = shr64(x0, 32u64 as u32);
	let t2: [uint32x4_t; 8] = lo(t1);
	x3 = ie1c7fb03cd3b9ffd(l, lid0, splat(u32::MAX), t2, x1);
	let t3: [uint32x4_t; 8] = lo(x3);
	let t4 = shl64(cat_w(t3, [Z; 8]), 32u64 as u32);
	let t5: [uint32x4_t; 8] = lo(x2);
	res = orr_r(t4, cat_w(t5, [Z; 8]));
	return res;
}

/// `atom_hash`.
#[inline(never)]
pub(super) unsafe fn i431d8c9b44e87199(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [uint32x4_t; 16] {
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
	x3 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t2, 24);
	let t3 = [Z; 8];
	x6 = t3;
	let mut t4 = live;
	loop {
		let t5 = ied4bd14356d91481(l, lid0, t4, x0b, x0i, &mut x3, &mut x4);
		x5 = t5;
		let t6 = cne_r(t5, t3);
		let t7 = splat(4294967295u32);
		let t8 = cne_r(x5, t7);
		let t9 = and_r(t6, t8);
		t4 = and_r(t4, t9);
		if !any(&t4) { break; }
		x7 = 0u32;
		let mut t10 = t4;
		loop {
			let t11 = splat(x7);
			let t12 = clt_r(t11, x5);
			t10 = and_r(t10, t12);
			if !any(&t10) { break; }
			let t13: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x7) & 31) as i32))));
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
				let t27 = i4e3f06b1e8c7ace3(l, lid0, t26, x1, x2);
				x1 = bsl_w(t26, t27, x1);
				x2 = bsl_w(t26, t0, x2);
			}
			let t28 = and_r(t10, live);
			let t29 = x7;
			x7 = x7.wrapping_add(1u32);
			let t30 = x6;
			x6 = sub_r(x6, t28);
		}
	}
	let t31: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32)));
	let t32 = cne_r(t31, t3);
	let t33 = and_r(live, t32);
	{
		let t34 = i4e3f06b1e8c7ace3(l, lid0, t33, x1, x2);
		x1 = bsl_w(t33, t34, x1);
	}
	let t35 = cat_w(lo(x6), [Z; 8]);
	res = i4e3f06b1e8c7ace3(l, lid0, live, x1, t35);
	return res;
}

/// `k0_pass_scan_items_inner`.
#[inline(never)]
pub(super) unsafe fn i4328257c45655535(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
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
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = i162ef67b957a5c7f(l, lid0, live, x9);
					t4 = !t5;
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					t6 = iabf8a19d797feadd(l, lid0, live, arg0, t7, t8, x3, t9, t10);
				} else {
					t6 = 0u32;
				}
				let t11 = splat(t6);
				i946c266680bdb192(l, lid0, live, x8, x3, t11);
				let t12 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			id432304a8c750096(l, lid0, live, arg5, x3);
		}
	}
}

/// `order_rank_items_inner`.
#[inline(never)]
pub(super) unsafe fn i43b968f852c3e8d0(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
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
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = i162ef67b957a5c7f(l, lid0, live, x9);
					t4 = !t5;
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t11 = i8ed6c052ec0380a3(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i946c266680bdb192(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			id432304a8c750096(l, lid0, live, arg5, x3);
		}
	}
}

/// `ukl_tg_exclusive_sum`.
#[inline(never)]
pub(super) unsafe fn i43d03b3b49b87f0f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: u32, x2: u32, arg8: *const u8) -> [[u8; 8]; 32] {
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
	x4 = x1 & 31u32;
	x5 = x1 >> 5;
	x6 = x2.checked_div(32u32).unwrap_or(0);
	if ((x6) <= (1u32)) {
		x8 = [Z; 8];
		let t0 = iota(x4);
		x9 = id5a035ee0a3acd55(l, lid0, live, x0, t0, &mut x8);
		x7_0 = sub_r(x9, x0);
		x7_4 = x8;
		let mut t1 = [[0u8; 8]; 32];
		let t2 = words8(x7_0);
		let t3 = words8(x7_4);
		for j in 0..32 { (t1[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t2[j]); (t1[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t3[j]); }
		for j in 0..32 { { res[j] = (((t1.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
		return res;
	}
	let t4 = iota(x4);
	x10 = icc95ee37f68ab550(l, lid0, live, x0, t4);
	let t5 = splat(31u32);
	let t6 = ceq_r(t4, t5);
	let t7 = and_r(live, t6);
	{
		let t8 = bits(&t7);
		if t8 != 0 {
		    let j = 31 - t8.leading_zeros() as usize;
		    (arg8.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(x10)[j]);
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
				let t15 = (arg8 as *const u32).add(x4 as usize);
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
		x12 = icc95ee37f68ab550(l, lid0, live, x11, t4);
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
				if !(x14 < x6) { break; }
				x15 = (arg8.wrapping_add((x14 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
				if any(&t28) { (arg8.wrapping_add((x14 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x13); }
				x13 = x13.wrapping_add(x15);
				let t29 = x14;
				x14 = x14.wrapping_add(1u32);
			}
			if any(&t28) { (arg8.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x13); }
		}
		i5fd0095a33e0e8fd(l, lid0, live);
		let t30 = splat((arg8.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t31 = add_r(t30, x10);
		x7_0 = sub_r(t31, x0);
		x7_4 = splat((arg8.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	}
	i5fd0095a33e0e8fd(l, lid0, live);
	let mut t32 = [[0u8; 8]; 32];
	let t33 = words8(x7_0);
	let t34 = words8(x7_4);
	for j in 0..32 { (t32[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t33[j]); (t32[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t34[j]); }
	for j in 0..32 { { res[j] = (((t32.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
	return res;
}

/// `clif_f16_slot`.
#[inline(always)]
pub(super) unsafe fn i444cc91c20f6174f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	res = i7ab2e84701c11358(l, lid0, live, x0, x1, 0u32, x2);
	return res;
}

/// `merge_passes_items_inner`.
#[inline(never)]
pub(super) unsafe fn i44870a200ce3b797(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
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
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = i162ef67b957a5c7f(l, lid0, live, x9);
					t4 = !t5;
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t11 = i6289314176ea8c48(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i946c266680bdb192(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			id432304a8c750096(l, lid0, live, arg5, x3);
		}
	}
}

/// `rr_field`.
#[inline(always)]
pub(super) unsafe fn i44b5feef9c27bd7b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = i09c8767c53936eb8(l, lid0, live, x0, x1);
	let t1 = splat(!2147483648u32);
	let t2 = and_r(t0, t1);
	res = core::array::from_fn(|r| vshlq_u32(t2[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32))));
	return res;
}

/// `cache_reindex`.
#[inline(never)]
pub(super) unsafe fn i4595f955e583f12d(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let [mut x1, mut x2, mut x5] = [[Z; 8]; 3];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = ic0f0cd35414bbaff(l, lid0, live, x0);
	let t1 = mvn_r(t0);
	let t2 = and_r(live, t1);
	{
		live = bic_r(live, t2);
	}
	if any(&live) {
		let t3 = i957dd3e86c77cd55(l, lid0, live, x0);
		let t4 = splat(2u32);
		x1 = mul_r(t4, t3);
		let t5 = add64(x0, splat64(352u64));
		let t6 = lda_u64(t5, live);
		let t7: [uint32x4_t; 8] = lo(t6);
		let t8 = splat(384u32);
		x2 = add_r(t8, t7);
		let t9 = splat(16u32);
		let t10 = cgt_r(x1, t9);
		let mut t11 = [Z; 8];
		let t12 = and_r(live, t10);
		let t13 = bic_r(live, t10);
		{
			t11 = bsl_r(t12, x1, t11);
		}
		{
			t11 = bsl_r(t13, t9, t11);
		}
		x1 = t11;
		let t14: [uint32x4_t; 8] = lo(x2);
		let t15 = add64(x0, cat_w(t14, [Z; 8]));
		let t16 = [Z; 8];
		sta_u32(t15, live, t16);
		let t17 = splat(4u32);
		let t18 = add_r(x2, t17);
		let t19: [uint32x4_t; 8] = lo(t18);
		let t20 = add64(x0, cat_w(t19, [Z; 8]));
		let t21 = splat(5u32);
		sta_u32(t20, live, t21);
		x3 = 0u32;
		loop {
			if !(x3 < 4u32) { break; }
			let t22: [uint32x4_t; 8] = lo(x2);
			let t23 = add64(x0, cat_w(t22, [Z; 8]));
			let t24 = add64(t23, splat64(8u64));
			let t25 = add64(t24, splat64(2u32.wrapping_mul(x3) as u64));
			let t26 = splat(0u16 as u32);
			sta_u16(t25, live, t26);
			let t27 = x3;
			x3 = x3.wrapping_add(1u32);
		}
		let t28 = splat(24u32);
		let t29 = add_r(x2, t28);
		let t30: [uint32x4_t; 8] = lo(t29);
		let t31 = add64(x0, cat_w(t30, [Z; 8]));
		sta_u32(t31, live, x1);
		let t32 = splat(28u32);
		let t33 = add_r(x2, t32);
		let t34: [uint32x4_t; 8] = lo(t33);
		let t35 = add64(x0, cat_w(t34, [Z; 8]));
		sta_u32(t35, live, t16);
		x4 = 0u32;
		let mut t36 = live;
		loop {
			let t37 = splat(x4);
			let t38 = clt_r(t37, x1);
			t36 = and_r(t36, t38);
			if !any(&t36) { break; }
			let t39 = splat(32u32);
			let t40 = add_r(x2, t39);
			let t41 = splat(4u32.wrapping_mul(x4));
			let t42 = add_r(t40, t41);
			let t43: [uint32x4_t; 8] = lo(t42);
			let t44 = add64(x0, cat_w(t43, [Z; 8]));
			sta_u32(t44, t36, t16);
			let t45 = and_r(t36, live);
			let t46 = x4;
			x4 = x4.wrapping_add(1u32);
		}
		let t47 = splat(32u32);
		let t48 = add_r(x2, t47);
		let t49 = mul_r(t17, x1);
		let t50 = add_r(t48, t49);
		let t51 = sub_r(t50, t8);
		let t52 = add64(x0, splat64(352u64));
		let t53 = cat_w(lo(t51), [Z; 8]);
		sta_u64(t52, live, t53);
		let t54 = add64(x0, splat64(360u64));
		let t55 = cat_w(lo(x2), [Z; 8]);
		sta_u64(t54, live, t55);
		let t56 = add64(x0, splat64(368u64));
		let t57 = splat64(0u64);
		sta_u64(t56, live, t57);
		x5 = t8;
		let mut t58 = live;
		loop {
			let t59 = clt_r(x5, x2);
			t58 = and_r(t58, t59);
			if !any(&t58) { break; }
			let t60 = add_r(x5, t17);
			let t61: [uint32x4_t; 8] = lo(t60);
			let t62 = add64(x0, cat_w(t61, [Z; 8]));
			let t63 = lda_u32(t62, t58);
			let t64 = cle_r(t63, t17);
			let t65: [uint32x4_t; 8] = lo(x5);
			let t66 = add64(x0, cat_w(t65, [Z; 8]));
			let t67 = lda_u32(t66, t58);
			let t68 = splat(4294967295u32);
			let t69 = cne_r(t67, t68);
			let t70 = and_r(t64, t69);
			let t71 = and_r(t58, t70);
			{
				i684c01982c996425(l, lid0, t71, x0, x5);
			}
			let t72 = and_r(t58, live);
			x5 = i900dc574153da812(l, lid0, t72, x0, x5);
		}
	}
}

/// `consolidate_places_items_n`.
#[inline(never)]
pub(super) unsafe fn i4614d15d01d41389(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = idf3d83862567450d(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = splat64(arg0 as usize as u64);
	let t2 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = ia80f21088587b443(l, lid0, live, t1, t2);
	let t4 = iota(0u32);
	let t5 = ix_on(live, t4);
	let t6 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t5, 40);
	let t7 = i98ee053a308c1eb4(l, lid0, live, t3, t6);
	let t8 = splat64(arg0 as usize as u64);
	let t9 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = ia80f21088587b443(l, lid0, live, t8, t9);
	let t10 = addrs_w(x8, live);
	let t11 = i1a6450ccb336631b(l, lid0, live, t7.as_ptr() as *const u8, 0u32);
	let mut t12 = [Z; 8];
	let t13 = and_r(live, t11);
	let t14 = bic_r(live, t11);
	{
		let t15 = [Z; 8];
		t12 = bsl_r(t13, t15, t12);
	}
	if any(&t14) {
		let t16 = i8f5c2dc3a8947b95(l, lid0, t14, t7.as_ptr() as *const u8, 0u32);
		let t17 = i7dceeecfd324d02c(l, lid0, t14, t0.as_ptr() as *const u8, 0u32);
		let t18 = ix_on(t14, t4);
		let t19 = ld_u32((t17.as_ptr() as *const u8) as *const u8, t18, 184);
		let t20 = i700a268a2eaa4296(l, lid0, t14, t7.as_ptr() as *const u8, 0u32);
		let t21 = mul_r(t19, t20);
		let t22 = i2c2ad28c3ac66fa3(l, lid0, t14, t16, t21);
		let t23 = i7dceeecfd324d02c(l, lid0, t14, t0.as_ptr() as *const u8, 0u32);
		let t24 = ix_on(t14, t4);
		let t25 = ld_u32((t23.as_ptr() as *const u8) as *const u8, t24, 184);
		let t26 = i3c228683969ddddb(l, lid0, t14, t0.as_ptr() as *const u8, 0u32, x8);
		let t27 = ix_on(t14, t4);
		let t28 = ld_u32((t26.as_ptr() as *const u8).wrapping_add(196u64 as usize) as *const u8, t27, 200);
		let t29 = splat(1u32);
		let t30 = add_r(t28, t29);
		let t31 = mul_r(t25, t30);
		let t32: [uint32x4_t; 8];
		let t33 = bits(&t14);
		if t33.count_ones() <= 2 {
			let t34 = words8(t22);
			let t35 = words8(t31);
			let mut t36 = [0u32; 32];
			let mut t37 = t33;
			while t37 != 0 {
				let j = t37.trailing_zeros() as usize;
				t37 &= t37 - 1;
				let t38 = splat(t34[j]);
				let t39 = splat(t35[j]);
				let t40 = i2c2ad28c3ac66fa3(l, lid0, splat(u32::MAX), t38, t39);
				t36[j] = vgetq_lane_u32::<0>(t40[0]);
			}
			t32 = regs8(t36);
		} else {
			t32 = i2c2ad28c3ac66fa3(l, lid0, t14, t22, t31);
		}
		t12 = bsl_r(t14, t32, t12);
	}
	res = t12;
	return res;
}

/// `src_less`.
#[inline(never)]
pub(super) unsafe fn i464a66eaec18ea24(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	x3 = i1504a5cad5e3d134(l, lid0, live, x0b, x0i, x1, x2);
	let t0 = splat(0i32 as u32);
	let t1: [uint32x4_t; 8] = core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(x3[r]), vreinterpretq_s32_u32(t0[r])));
	let t2 = ceq_r(x3, t0);
	let t3 = clt_r(x1, x2);
	let t4 = and_r(t2, t3);
	res = orr_r(t1, t4);
	return res;
}

/// `text_utf8`.
#[inline(never)]
pub(super) unsafe fn i4741ef940fca6ace(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat(128u32);
	let t1 = clt_r(x0, t0);
	let t2 = and_r(live, t1);
	if any(&t2) {
		(*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t2, x0, (*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0]);
		let t3 = splat(1u32);
		res = bsl_r(t2, t3, res);
		live = bic_r(live, t2);
	}
	if any(&live) {
		let t4 = splat(2048u32);
		let t5 = clt_r(x0, t4);
		let t6 = and_r(live, t5);
		if any(&t6) {
			let t7: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32))));
			let t8 = splat(192u32);
			let t9 = orr_r(t8, t7);
			let t10 = splat(63u32);
			let t11 = and_r(x0, t10);
			let t12 = orr_r(t0, t11);
			let t13: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t12[r], vdupq_n_s32((8u32 & 31) as i32)));
			let t14 = orr_r(t9, t13);
			(*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t6, t14, (*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0]);
			let t15 = splat(2u32);
			res = bsl_r(t6, t15, res);
			live = bic_r(live, t6);
		}
		if any(&live) {
			let t16 = splat(65536u32);
			let t17 = clt_r(x0, t16);
			let t18 = and_r(live, t17);
			if any(&t18) {
				let t19: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32))));
				let t20 = splat(224u32);
				let t21 = orr_r(t20, t19);
				let t22: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32))));
				let t23 = splat(63u32);
				let t24 = and_r(t22, t23);
				let t25 = orr_r(t0, t24);
				let t26: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t25[r], vdupq_n_s32((8u32 & 31) as i32)));
				let t27 = orr_r(t21, t26);
				let t28 = and_r(x0, t23);
				let t29 = orr_r(t0, t28);
				let t30: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t29[r], vdupq_n_s32((16u32 & 31) as i32)));
				let t31 = orr_r(t27, t30);
				(*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t18, t31, (*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0]);
				let t32 = splat(3u32);
				res = bsl_r(t18, t32, res);
				live = bic_r(live, t18);
			}
			if any(&live) {
				let t33: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((18u32 & 31) as i32))));
				let t34 = splat(240u32);
				let t35 = orr_r(t34, t33);
				let t36: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32))));
				let t37 = splat(63u32);
				let t38 = and_r(t36, t37);
				let t39 = orr_r(t0, t38);
				let t40: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t39[r], vdupq_n_s32((8u32 & 31) as i32)));
				let t41 = orr_r(t35, t40);
				let t42: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32))));
				let t43 = and_r(t42, t37);
				let t44 = orr_r(t0, t43);
				let t45: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t44[r], vdupq_n_s32((16u32 & 31) as i32)));
				let t46 = orr_r(t41, t45);
				let t47 = and_r(x0, t37);
				let t48 = orr_r(t0, t47);
				let t49: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t48[r], vdupq_n_s32((24u32 & 31) as i32)));
				let t50 = orr_r(t46, t49);
				(*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, t50, (*(core::ptr::addr_of_mut!(*x1) as *mut [[uint32x4_t; 8]; 1]))[0]);
				let t51 = splat(4u32);
				res = bsl_r(live, t51, res);
				live = bic_r(live, live);
			}
		}
	}
	res
}

/// `consolidate_ranges_items_inner`.
#[inline(never)]
pub(super) unsafe fn i47e59ceafd5ffbf4(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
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
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = i162ef67b957a5c7f(l, lid0, live, x9);
					t4 = !t5;
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t11 = ifdb3450ceec251c6(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i946c266680bdb192(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			id432304a8c750096(l, lid0, live, arg5, x3);
		}
	}
}

/// `cache_hash`.
#[inline(never)]
pub(super) unsafe fn i47ea58158247a0ba(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: [uint32x4_t; 8], x2: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [[Z; 16]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = splat64(0u64);
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = bits(&t0);
		if t1.count_ones() <= 2 {
			let mut t2 = t1;
			while t2 != 0 {
				let j = t2.trailing_zeros() as usize;
				t2 &= t2 - 1;
				let t3 = words8(x1);
				let mut x1_j: u32 = t3[j];
				let t4 = words16(x2);
				let mut x2_j: *const u8 = ((t4[32 + j] as u64) << 32 | t4[j] as u64) as usize as *const u8;
				let t5 = words16(x3);
				let mut x3_j: u64 = (t5[32 + j] as u64) << 32 | t5[j] as u64;
				let mut x4_j: u32 = x4;
				loop {
					if !(x4_j < x1_j) { break; }
					x3_j = x3_j | ((x2_j.wrapping_add((x4_j as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl((16u32.wrapping_mul(x4_j) as u64) as u32);
					let t6 = x4_j;
					x4_j = x4_j.wrapping_add(1u32);
				}
				let mut t7 = words16(x3);
				t7[j] = x3_j as u32;
				t7[32 + j] = (x3_j as u64 >> 32) as u32;
				x3 = regs16(t7);
			}
			break;
		}
		let t8 = splat(x4);
		let t9 = clt_r(t8, x1);
		t0 = and_r(t0, t9);
		if !any(&t0) { break; }
		let t10 = add64(x2, splat64((x4 as u64).wrapping_mul(4u64)));
		let t11 = lda_u32(t10, t0);
		let t12: [uint32x4_t; 8] = lo(t11);
		let t13 = shl64(cat_w(t12, [Z; 8]), (16u32.wrapping_mul(x4) as u64) as u32);
		let t14 = orr_r(x3, t13);
		x3 = bsl_w(t0, t14, x3);
		let t15 = and_r(t0, live);
		let t16 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t17: [uint32x4_t; 8] = lo(x1);
	let t18 = shl64(cat_w(t17, [Z; 8]), 40u64 as u32);
	let t19: [uint32x4_t; 8] = lo(x0);
	let t20 = eor_r(cat_w(t19, [Z; 8]), t18);
	x5 = mul64(t20, splat64(11400714819323198485u64));
	let t21 = mul64(x3, splat64(14029467366897019727u64));
	x5 = eor_r(x5, t21);
	let t22 = shr64(x5, 29u64 as u32);
	x5 = eor_r(x5, t22);
	let t23 = shr64(x5, 32u64 as u32);
	res = lo(t23);
	return res;
}

/// `rel_create`.
#[inline(never)]
pub(super) unsafe fn i48a4a5a69390d718(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], arg5: *const u8, x2: u32, x3: &mut [[uint32x4_t; 8]; 16], x4: [uint32x4_t; 8], x5: [uint32x4_t; 8], x6: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x9: u32 = 0;
	let [mut x7, mut x8, mut x10] = [[Z; 8]; 3];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat(1u32);
	let t1 = add_r(x4, t0);
	let t2 = splat(776u32);
	let t3 = mul_r(t1, t2);
	let t4 = splat(256u32);
	x7 = add_r(t4, t3);
	let t5 = splat(64u32);
	x8 = i5d08ca41c921edbb(l, lid0, live, arg5, x2, x7, t5);
	let t6 = splat(4294967295u32);
	let t7 = ceq_r(x8, t6);
	let t8 = and_r(live, t7);
	{
		res = bsl_r(t8, t6, res);
		live = bic_r(live, t8);
	}
	if any(&live) {
		x9 = 0u32;
		loop {
			let t9 = splat(x9);
			let t10 = clt_r(t9, x7);
			let t11 = and_r(t10, live);
			if !any(&t11) { break; }
			let t12 = splat(x9);
			let t13 = add_r(x8, t12);
			let t14: [uint32x4_t; 8] = lo(t13);
			let t15 = add64(x0, cat_w(t14, [Z; 8]));
			let t16 = splat64(0u64);
			sta_u64(t15, live, t16);
			x9 = x9.wrapping_add(8u32);
		}
		let t17 = [Z; 8];
		let t18 = add_r(x8, t17);
		let t19: [uint32x4_t; 8] = lo(t18);
		let t20 = add64(x0, cat_w(t19, [Z; 8]));
		sta_u32(t20, live, x4);
		let t21 = splat(208u32);
		let t22 = add_r(x8, t21);
		let t23: [uint32x4_t; 8] = lo(t22);
		let t24 = add64(x0, cat_w(t23, [Z; 8]));
		sta_u32(t24, live, t6);
		let t25 = ceq_r(x5, t6);
		let mut t26 = [Z; 8];
		let t27 = and_r(live, t25);
		let t28 = bic_r(live, t25);
		{
			t26 = bsl_r(t27, t17, t26);
		}
		{
			t26 = bsl_r(t28, x5, t26);
		}
		let t29: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t26[r], vdupq_n_u32(65535)));
		let t30: [uint32x4_t; 8] = lo(x8);
		let t31 = add64(x0, cat_w(t30, [Z; 8]));
		let t32 = add64(t31, splat64(16u64));
		sta_u16(t32, live, t29);
		let t33 = ceq_r(x5, t6);
		let mut t34 = [Z; 8];
		let t35 = and_r(live, t33);
		let t36 = bic_r(live, t33);
		{
			t34 = bsl_r(t35, t17, t34);
		}
		{
			t34 = bsl_r(t36, t0, t34);
		}
		let t37 = splat(32u32);
		let t38 = add_r(x8, t37);
		let t39: [uint32x4_t; 8] = lo(t38);
		let t40 = add64(x0, cat_w(t39, [Z; 8]));
		sta_u32(t40, live, t34);
		let t41 = splat(40u32);
		let t42 = add_r(x8, t41);
		let t43 = add_r(x8, t4);
		let t44 = i896e9f0a5f99fba1(l, lid0, live, x6);
		ife43070758dc2a3d(l, lid0, live, x0, t42, t43, &mut (*x3), x4, t44);
		x10 = t17;
		x10 = splat(4u32);
		let t45 = splat(72u32);
		let t46 = add_r(x8, t45);
		let t47 = add_r(x8, t4);
		let t48 = mul_r(x4, t2);
		let t49 = add_r(t47, t48);
		icaaff665bc9ed00d(l, lid0, live, x0, t46, t49, &mut x10, t0, 6u32);
		res = bsl_r(live, x8, res);
		live = bic_r(live, live);
	}
	res
}

/// `merge_stats_inner`.
#[inline(never)]
pub(super) unsafe fn i490a3d925a9abf9c(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x18: u32 = 0;
	let [mut x11, mut x13] = [[Z; 8]; 2];
	let mut x17 = [Z; 16];
	let mut live = splat(u32::MAX);
	let t0 = [Z; 8];
	x11 = t0;
	x12 = ia254258f365826cd(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x12.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x12.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(x8);
	x13 = sub_r(t1, x11);
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = and_r(live, t3);
		{
			let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = bic_r(t4, t6);
			let mut t8: [uint32x4_t; 8] = t6;
			if any(&t7) {
				let t9 = i162ef67b957a5c7f(l, lid0, t7, arg5);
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
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t11)[j]);
			}
		}
	}
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t16 = idf3d83862567450d(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 0i32 != 0);
	let t17 = splat64(arg0 as usize as u64);
	let t18 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t19 = ia80f21088587b443(l, lid0, splat(u32::MAX), t17, t18);
	let t20 = iota(0u32);
	let t21 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t20, 40);
	let t22 = i98ee053a308c1eb4(l, lid0, splat(u32::MAX), t19, t21);
	let t23 = splat64(arg0 as usize as u64);
	let t24 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = ia80f21088587b443(l, lid0, splat(u32::MAX), t23, t24);
	let t25 = addrs_w(x17, splat(u32::MAX));
	let t26 = splat64(arg0 as usize as u64);
	let t27 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t28 = ia80f21088587b443(l, lid0, splat(u32::MAX), t26, t27);
	let t29 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t20, 40);
	let t30 = i7dceeecfd324d02c(l, lid0, splat(u32::MAX), t16.as_ptr() as *const u8, 0u32);
	let t31 = ld_u32((t30.as_ptr() as *const u8) as *const u8, t20, 184);
	let t32 = i700a268a2eaa4296(l, lid0, splat(u32::MAX), t22.as_ptr() as *const u8, 0u32);
	let t33 = mul_r(t31, t32);
	let t34 = i78ad720d6cd5c0eb(l, lid0, splat(u32::MAX), t28, t29, t33);
	let t35 = if10ad79210918743(l, lid0, splat(u32::MAX), t16.as_ptr() as *const u8, 0u32);
	let t36 = i1247c69c0756d331(l, lid0, splat(u32::MAX), x17, t35);
	ie6c75640d3f0c7b3(l, lid0, x17, t34.as_ptr() as *const u8, 0u32, t36.as_ptr() as *const u8, 0u32, x13, x9, x10, arg8_x7);
}

/// `sk_few_add`.
#[inline(never)]
pub(super) unsafe fn i49511caec6b500b5(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: i64) -> [uint32x4_t; 8] {
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = add64(x0, splat64(16u64));
		let t2 = lda_u64(t1, t0);
		let t3 = lt64(splat64(x3 as u64), t2);
		t0 = and_r(t0, t3);
		if !any(&t0) { break; }
		let t4 = add64(x0, splat64(1360u64));
		let t5 = add64(t4, splat64((x3 as u64).wrapping_mul(16u64)));
		let t6 = add64(t5, splat64(0u64.wrapping_mul(8u64)));
		let t7 = lda_u64(t6, t0);
		let t8 = eq64(t7, x1);
		let t9 = and_r(t8, t0);
		if any(&t9) {
			let t10 = add64(x0, splat64(1360u64));
			let t11 = add64(t10, splat64((x3 as u64).wrapping_mul(16u64)));
			let t12 = add64(t11, splat64(1u64.wrapping_mul(8u64)));
			let t13 = lda_u64(t12, t0);
			let t14 = add64(t13, splat64(x2 as u64));
			sta_u64(t12, t0, t14);
			let t15 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t0, t15, res);
			live = bic_r(live, t0);
		}
		let t16 = and_r(t0, live);
		let t17 = x3;
		x3 = x3.wrapping_add(1u32);
		t0 = and_r(t0, live);
	}
	if any(&live) {
		let t18 = add64(x0, splat64(16u64));
		let t19 = lda_u64(t18, live);
		let t20 = eq64(t19, splat64(64u64));
		let t21 = and_r(t20, live);
		if any(&t21) {
			let t22 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t22, res);
			return res;
		}
		let t23 = add64(x0, splat64(1360u64));
		let t24 = add64(x0, splat64(16u64));
		let t25 = lda_u64(t24, live);
		let t26 = mul64(t25, splat64(16u64));
		let t27 = add64(t23, t26);
		let t28 = add64(t27, splat64(0u64.wrapping_mul(8u64)));
		sta_u64(t28, live, x1);
		let t29 = add64(x0, splat64(1360u64));
		let t30 = add64(x0, splat64(16u64));
		let t31 = lda_u64(t30, live);
		let t32 = mul64(t31, splat64(16u64));
		let t33 = add64(t29, t32);
		let t34 = add64(t33, splat64(1u64.wrapping_mul(8u64)));
		let t35 = splat64(x2 as u64);
		sta_u64(t34, live, t35);
		let t36 = add64(x0, splat64(16u64));
		let t37 = lda_u64(t36, live);
		let t38 = t37;
		let t39 = add64(t37, splat64(1u64));
		sta_u64(t36, live, t39);
		let t40 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t40, res);
		return res;
	}
	res
}

/// `clif_f16_side`.
#[inline(never)]
pub(super) unsafe fn i498a9977565b0dbe(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: u32, x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x16: u64 = 0;
	let [mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x18, mut x19, mut x23, mut x24, mut x25, mut x26] = [[Z; 8]; 18];
	let [mut x17, mut x20, mut x21, mut x22] = [[Z; 16]; 4];
	let mut live = k;
	let mut res = [Z; 16];
	x4 = i180dcd96710880d0(l, lid0, live, x0, x1, 44u32.wrapping_add(4u32.wrapping_mul(x2)));
	x5 = i180dcd96710880d0(l, lid0, live, x0, x1, 60u32.wrapping_add(4u32.wrapping_mul(x2)));
	x6 = core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32))));
	let t0 = splat(4u32);
	let t1 = mul_r(x6, t0);
	let t2 = i9c65404face42682(l, lid0, live, x0, x1, x5, t1, 4u32);
	x7 = lo(t2);
	let t3 = mul_r(x6, t0);
	let t4 = add_r(t3, t0);
	let t5 = i9c65404face42682(l, lid0, live, x0, x1, x5, t4, 4u32);
	x8 = lo(t5);
	let t6 = i180dcd96710880d0(l, lid0, live, x0, x1, 4u32);
	let t7 = splat(255u32);
	let t8 = add_r(t6, t7);
	x9 = core::array::from_fn(|r| vshlq_u32(t8[r], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32))));
	let t9 = mul_r(x6, t0);
	let t10 = sub_r(x9, t9);
	x10 = ic66877c3eb8a5d9c(l, lid0, live, t0, t10);
	let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32))));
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
		let t24 = i9c65404face42682(l, lid0, t17, x0, x1, x4, t23, 2u32);
		let t25: [uint32x4_t; 8] = lo(t24);
		t15 = bsl_r(t17, t25, t15);
	}
	x12 = t15;
	let t26 = splat(2u32);
	let t27 = mul_r(t26, x11);
	let t28 = add_r(x7, t27);
	let t29 = ic66877c3eb8a5d9c(l, lid0, live, t28, x8);
	let t30 = i9c65404face42682(l, lid0, live, x0, x1, x4, t29, 2u32);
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
		let t34 = clt_r(x19, x13);
		t33 = and_r(t33, t34);
		if !any(&t33) { break; }
		let t35 = add_r(x14, x19);
		let t36 = ic66877c3eb8a5d9c(l, lid0, t33, t35, x8);
		x20 = i9c65404face42682(l, lid0, t33, x0, x1, x4, t36, 8u32);
		let t37 = orr_r(x20, splat64(x16));
		let t38 = and_r(x17, splat64(!x16));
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
		let t56 = ia1bd8feb13b3d0d8(l, lid0, t33, t48);
		let t57 = add_r(x18, t56);
		x18 = bsl_r(t33, t57, x18);
		let t58 = and_r(t33, live);
		x19 = add_r(x19, t46);
	}
	x12 = x18;
	let t59 = i180dcd96710880d0(l, lid0, live, x0, x1, 16u32);
	let t60: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t59[r], vnegq_s32(vdupq_n_s32(((4u32.wrapping_mul(x2).wrapping_add(16u32) & 31u32) & 31) as i32))));
	let t61 = splat(15u32);
	x24 = and_r(t60, t61);
	let t62 = splat(1u32);
	let t63 = sub_r(x10, t62);
	let t64 = mul_r(t26, t63);
	let t65 = add_r(x7, t64);
	let t66 = ic66877c3eb8a5d9c(l, lid0, live, t65, x8);
	let t67 = i9c65404face42682(l, lid0, live, x0, x1, x4, t66, 2u32);
	x25 = lo(t67);
	let t68 = add_r(x14, x25);
	let t69 = mul_r(x12, x24);
	let t70 = add_r(t68, t69);
	x26 = ic66877c3eb8a5d9c(l, lid0, live, t70, x8);
	let t71 = i9c65404face42682(l, lid0, live, x0, x1, x4, x26, 8u32);
	let t72 = ifa34b49ebd70137e(l, lid0, live, x24);
	res = and_r(t71, t72);
	return res;
}

/// `consolidate_places_inner`.
#[inline(never)]
pub(super) unsafe fn i4a96e1c3399cdb92(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x7, mut x9, mut x14] = [[Z; 8]; 3];
	let mut x12 = [Z; 16];
	let mut live = splat(u32::MAX);
	x7 = [Z; 8];
	let t0 = gid0 >> 5;
	x8 = ia254258f365826cd(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(32u32);
	let t2 = mul_r(x7, t1);
	let t3 = iota(gid0);
	x9 = sub_r(t3, t2);
	let t4 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = mvn_r(t5);
	let mut t7: [uint32x4_t; 8] = t5;
	if any(&t6) {
		let t8 = i162ef67b957a5c7f(l, lid0, t6, arg5);
		let t9 = splat(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = bic_r(live, t7);
	}
	if any(&live) {
		let t10 = ic1a159f529d64ab2(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t11 = splat64(arg0 as usize as u64);
		let t12 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = ifc3b415854bb4f11(l, lid0, live, t11, t12);
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t15, 40);
		let t17 = i98ee053a308c1eb4(l, lid0, live, t13, t16);
		let t18 = splat64(arg0 as usize as u64);
		let t19 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = ifc3b415854bb4f11(l, lid0, live, t18, t19);
		let t20 = addrs_w(x12, live);
		let t21 = splat64(arg0 as usize as u64);
		let t22 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t23 = ifc3b415854bb4f11(l, lid0, live, t21, t22);
		let t24 = ix_on(live, t14);
		let t25 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t24, 40);
		let t26 = i7607da738565e078(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t27 = ix_on(live, t14);
		let t28 = ld_u32((t26.as_ptr() as *const u8) as *const u8, t27, 184);
		let t29 = i700a268a2eaa4296(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t30 = mul_r(t28, t29);
		let t31 = i78ad720d6cd5c0eb(l, lid0, live, t23, t25, t30);
		let t32 = ix_on(live, t14);
		let t33 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t32, 64);
		let t34 = ix_on(live, t14);
		let t35 = ld_u32((t31.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t34, 40);
		let t36 = ix_on(live, t14);
		let t37 = ld_u32((t31.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t36, 40);
		x14 = i2f55bcabb67d7702(l, lid0, live, t33, t1, t35, t37);
		let t38 = i8f5c2dc3a8947b95(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t39 = clt_r(x9, t38);
		let t40 = and_r(live, t39);
		if any(&t40) {
			iae63bf34628b3abc(l, lid0, t40, t10.as_ptr() as *const u8, 0u32, t17.as_ptr() as *const u8, 0u32, x12, x9);
		}
		let t41 = i7607da738565e078(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t42 = ix_on(live, t14);
		let t43 = ld_u32((t41.as_ptr() as *const u8) as *const u8, t42, 184);
		let t44 = i700a268a2eaa4296(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t45 = mul_r(t43, t44);
		let t46 = clt_r(x9, t45);
		let t47 = and_r(live, t46);
		if any(&t47) {
			let t48 = i32c6edf0058cd6df(l, lid0, t47, t10.as_ptr() as *const u8, 0u32, x12);
			i963476708b4732e0(l, lid0, t47, x12, t31.as_ptr() as *const u8, 0u32, t48.as_ptr() as *const u8, 0u32, x14, x9);
		}
		let t49 = i7607da738565e078(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t50 = ix_on(live, t14);
		let t51 = ld_u32((t49.as_ptr() as *const u8) as *const u8, t50, 184);
		let t52 = i32c6edf0058cd6df(l, lid0, live, t10.as_ptr() as *const u8, 0u32, x12);
		let t53 = ix_on(live, t14);
		let t54 = ld_u32((t52.as_ptr() as *const u8).wrapping_add(196u64 as usize) as *const u8, t53, 200);
		let t55 = splat(1u32);
		let t56 = add_r(t54, t55);
		let t57 = mul_r(t51, t56);
		let t58 = clt_r(x9, t57);
		let t59 = and_r(live, t58);
		if any(&t59) {
			let t60 = i32c6edf0058cd6df(l, lid0, t59, t10.as_ptr() as *const u8, 0u32, x12);
			i93b4a04e8e57a6a3(l, lid0, t59, x12, t31.as_ptr() as *const u8, 0u32, t60.as_ptr() as *const u8, 0u32, x14, x9);
		}
	}
}

/// `clif_f16_start_stated`.
#[inline(never)]
pub(super) unsafe fn i4ad2cbc19b1eadf6(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x3, mut x5, mut x6, mut x12] = [[Z; 8]; 4];
	let [mut x4, mut x7, mut x8, mut x9, mut x10, mut x11] = [[Z; 16]; 6];
	let mut live = k;
	let mut res = [Z; 8];
	x3 = core::array::from_fn(|r| vshlq_u32(x2[r], vnegq_s32(vdupq_n_s32((3u32 & 31) as i32))));
	x4 = ibf06ffe1f3c4006a(l, lid0, live, x0, x1, x3);
	let t0 = splat(8u32);
	x5 = mul_r(x3, t0);
	x6 = sub_r(x2, x5);
	let t1 = [Z; 8];
	let t2 = ceq_r(x6, t1);
	let t3 = and_r(live, t2);
	{
		let t4: [uint32x4_t; 8] = lo(x4);
		res = bsl_r(t3, t4, res);
		live = bic_r(live, t3);
	}
	if any(&live) {
		let t5 = i17dbef0e0d90a33e(l, lid0, live, x0, x1, 1u32);
		let t6 = splat(1u32);
		let t7 = ceq_r(t5, t6);
		let t8 = and_r(t7, live);
		if any(&t8) {
			let t9: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x5[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32))));
			let t10 = ib25ca9fbf11f2ca0(l, lid0, live, x0, x1, 2u32, t9);
			let t11 = splat(1023u32);
			let t12 = and_r(x5, t11);
			x7 = i9c65404face42682(l, lid0, live, x0, x1, t10, t12, 8u32);
			let t13 = splat(7u32);
			let t14 = sub_r(t13, x6);
			let t15 = mul_r(t14, t0);
			let t16: [uint32x4_t; 8] = lo(t15);
			let t17 = shrv64(splat64(!0u64), t16);
			x8 = and_r(t17, splat64(!255u64));
			x7 = and_r(x7, x8);
			x9 = core::array::from_fn(|r| vmvnq_u32(x7[r]));
			let t18 = and_r(x9, splat64(9187201950435737471u64));
			let t19 = add64(t18, splat64(9187201950435737471u64));
			let t20 = orr_r(t19, x9);
			let t21 = mvn_r(t20);
			x10 = and_r(t21, splat64(9259542123273814144u64));
			let t22 = and_r(x10, x8);
			let t23 = eq64(t22, splat64(0u64));
			let t24 = and_r(live, t23);
			if any(&t24) {
				let t25 = and_r(x7, splat64(71777214294589695u64));
				let t26 = shr64(x7, 8u64 as u32);
				let t27 = and_r(t26, splat64(71777214294589695u64));
				let t28 = add64(t25, t27);
				x7 = bsl_w(t24, t28, x7);
				let t29 = and_r(x7, splat64(281470681808895u64));
				let t30 = shr64(x7, 16u64 as u32);
				let t31 = and_r(t30, splat64(281470681808895u64));
				let t32 = add64(t29, t31);
				x7 = bsl_w(t24, t32, x7);
				let t33 = splat(4294967295u32);
				let t34 = and_r(lo(x7), t33);
				let t35 = shr64(x7, 32u64 as u32);
				let t36 = add64(cat_w(t34, [Z; 8]), t35);
				x7 = bsl_w(t24, t36, x7);
				let t37 = add64(x4, x7);
				let t38: [uint32x4_t; 8] = lo(t37);
				res = bsl_r(t24, t38, res);
				live = bic_r(live, t24);
			}
		}
		if any(&live) {
			x11 = x4;
			x12 = add_r(x5, t6);
			let mut t39 = live;
			loop {
				let t40 = cle_r(x12, x2);
				t39 = and_r(t39, t40);
				if !any(&t39) { break; }
				let t41 = i7ab2e84701c11358(l, lid0, t39, x0, x1, 1u32, x12);
				let t42 = add64(x11, t41);
				x11 = bsl_w(t39, t42, x11);
				let t43 = and_r(t39, live);
				let t44 = add_r(x12, t6);
				let t45 = x12;
				x12 = t44;
			}
			let t46: [uint32x4_t; 8] = lo(x11);
			res = bsl_r(live, t46, res);
			live = bic_r(live, live);
		}
	}
	res
}

/// `consolidate_ranks_items_inner`.
#[inline(never)]
pub(super) unsafe fn i4c26c0279d30ffb2(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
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
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = i162ef67b957a5c7f(l, lid0, live, x9);
					t4 = !t5;
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t11 = i9cdd6c58a506f563(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i946c266680bdb192(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			id432304a8c750096(l, lid0, live, arg5, x3);
		}
	}
}

/// `probe_next`.
#[inline(never)]
pub(super) unsafe fn i4c3a52aa51d21763(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut x1 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		let t1 = splat(if true { u32::MAX } else { 0 });
		t0 = and_r(t0, t1);
		if !any(&t0) { break; }
		let mut t2 = [Z; 8];
		let mut t3 = t0;
		loop {
			let t4 = add64(x0, splat64(104u64));
			let t5 = lda_u32(t4, t3);
			let t6 = add64(x0, splat64(108u64));
			let t7 = lda_u32(t6, t3);
			let t8 = clt_r(t5, t7);
			t3 = and_r(t3, t8);
			if !any(&t3) { break; }
			let mut t9 = [Z; 8];
			let t10 = add64(x0, splat64(96u64));
			let t11 = lda_u32(t10, t3);
			let t12 = splat(1u32);
			let t13 = ceq_r(t11, t12);
			let mut t14 = [Z; 8];
			let t15 = and_r(t3, t13);
			let t16 = bic_r(t3, t13);
			if any(&t15) {
				let t17 = add64(x0, splat64(8u64));
				let t18 = lda_u64(t17, t15);
				let t19 = add64(x0, splat64(100u64));
				let t20 = lda_u32(t19, t15);
				let t21 = add64(x0, splat64(104u64));
				let t22 = lda_u32(t21, t15);
				let t23: [uint32x4_t; 8];
				let t24 = bits(&t15);
				if t24.count_ones() <= 2 {
					let t25 = words16(t18);
					let t26 = words8(t20);
					let t27 = words8(t22);
					let mut t28 = [0u32; 32];
					let mut t29 = t24;
					while t29 != 0 {
						let j = t29.trailing_zeros() as usize;
						t29 &= t29 - 1;
						let t30 = splat64((((t25[32 + j] as u64) << 32 | t25[j] as u64) as usize as *const u8) as usize as u64);
						let t31 = splat(t26[j]);
						let t32 = splat(t27[j]);
						let t33 = i6a1f9715f4790f56(l, lid0, splat(u32::MAX), t30, 0u64, t31, t32);
						t28[j] = vgetq_lane_u32::<0>(t33[0]);
					}
					t23 = regs8(t28);
				} else {
					t23 = i6a1f9715f4790f56(l, lid0, t15, t18, 0u64, t20, t22);
				}
				t14 = bsl_r(t15, t23, t14);
			}
			{
				let t34 = add64(x0, splat64(104u64));
				let t35 = lda_u32(t34, t16);
				t14 = bsl_r(t16, t35, t14);
			}
			x1 = t14;
			let t36 = add64(x0, splat64(104u64));
			let t37 = lda_u32(t36, t3);
			let t38 = t37;
			let t39 = add_r(t37, t12);
			sta_u32(t36, t3, t39);
			let t40 = add64(x0, splat64(8u64));
			let t41 = add64(t40, splat64(32u64));
			let t42 = lda_u32(t41, t3);
			let t43 = clt_r(x1, t42);
			let t44 = add64(x0, splat64(8u64));
			let t45 = add64(t44, splat64(36u64));
			let t46 = lda_u32(t45, t3);
			let t47 = cge_r(x1, t46);
			let t48 = orr_r(t43, t47);
			let t49 = and_r(t3, t48);
			if any(&t49) {
				t9 = orr_r(t9, t49);
			}
			let t50: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t3[r], live[r]), t9[r]));
			if any(&t50) {
				let t51 = add64(x0, splat64(8u64));
				let t52 = add64(x0, splat64(92u64));
				let t53 = lda_u32(t52, t50);
				let t54 = id1e83762397676af(l, lid0, t50, t51, x1, t53);
				let t55 = add64(x0, splat64(72u64));
				let t56 = lda_u64(t55, t50);
				let t57 = ne64(t54, t56);
				let t58 = and_r(t50, t57);
				if any(&t58) {
					let t59 = add64(x0, splat64(96u64));
					let t60 = lda_u32(t59, t58);
					let t61 = [Z; 8];
					let t62 = ceq_r(t60, t61);
					let t63 = and_r(t58, t62);
					{
						let t64 = add64(x0, splat64(108u64));
						let t65 = lda_u32(t64, t63);
						let t66 = add64(x0, splat64(104u64));
						sta_u32(t66, t63, t65);
					}
					t9 = orr_r(t9, t58);
				}
				let t67: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t50[r], live[r]), t9[r]));
				if any(&t67) {
					let t68 = addrs_w(x0, t67);
					let t69 = ldj_u64(|j| (t68[j] as *const u8) as *const u8);
					let t70 = add64(x0, splat64(80u64));
					let t71: [usize; 32] = core::array::from_fn(|j| t68[j].wrapping_add(80u64 as u64 as usize));
					let t72 = ldj_u32(|j| (t71[j] as *const u8) as *const u8);
					let t73 = add64(x0, splat64(84u64));
					let t74: [usize; 32] = core::array::from_fn(|j| t68[j].wrapping_add(84u64 as u64 as usize));
					let t75 = ldj_u32(|j| (t74[j] as *const u8) as *const u8);
					let t76 = add64(x0, splat64(8u64));
					let t77: [usize; 32] = core::array::from_fn(|j| t68[j].wrapping_add(8u64 as u64 as usize));
					let t78 = i9b3869e010a8eeb7(l, lid0, t67, t69, t72, t75, t76, x1);
					let t79 = and_r(t67, t78);
					{
						res = bsl_r(t79, x1, res);
						live = bic_r(live, t79);
					}
				}
			}
			t3 = and_r(t3, live);
		}
		let t80: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t2[r]));
		if any(&t80) {
			let t81 = add64(x0, splat64(88u64));
			let t82 = lda_u32(t81, t80);
			let t83 = splat(4294967295u32);
			let t84 = ceq_r(t82, t83);
			let t85 = and_r(t80, t84);
			{
				res = bsl_r(t85, t83, res);
				live = bic_r(live, t85);
			}
			let t86: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t80[r], live[r]), t2[r]));
			if any(&t86) {
				let t87 = add64(x0, splat64(88u64));
				let t88 = lda_u32(t87, t86);
				id9edb650ba70574d(l, lid0, t86, x0, t88);
			}
		}
		let t89 = and_r(t0, live);
		t0 = and_r(t0, live);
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

/// `cache_find`.
#[inline(never)]
pub(super) unsafe fn i4d462fd20ec2dedc(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let [mut x4, mut x5, mut x6, mut x7] = [[Z; 8]; 4];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x4 = i957dd3e86c77cd55(l, lid0, live, x0);
	let t0 = [Z; 8];
	let t1 = ceq_r(x4, t0);
	let t2 = and_r(live, t1);
	{
		let t3 = splat(4294967295u32);
		res = bsl_r(t2, t3, res);
		live = bic_r(live, t2);
	}
	if any(&live) {
		x5 = i8d3a53570ff4dfc9(l, lid0, live, x0);
		let t4 = i47ea58158247a0ba(l, lid0, live, x1, x2, x3);
		let t5 = splat(1u32);
		let t6 = sub_r(x4, t5);
		x6 = and_r(t4, t6);
		let mut t7 = live;
		loop {
			let t8 = splat(if true { u32::MAX } else { 0 });
			t7 = and_r(t7, t8);
			if !any(&t7) { break; }
			let t9 = splat(4u32);
			let t10 = mul_r(t9, x6);
			let t11 = add_r(x5, t10);
			let t12: [uint32x4_t; 8] = lo(t11);
			let t13 = add64(x0, cat_w(t12, [Z; 8]));
			x7 = lda_u32(t13, t7);
			let t14 = ceq_r(x7, t0);
			let t15 = and_r(t7, t14);
			{
				let t16 = splat(4294967295u32);
				res = bsl_r(t15, t16, res);
				live = bic_r(live, t15);
			}
			let t17 = and_r(t7, live);
			if any(&t17) {
				let t18 = ifb392d0245d8aad9(l, lid0, t17, x0, x7, x1, x2, x3);
				let t19 = and_r(t17, t18);
				{
					res = bsl_r(t19, x7, res);
					live = bic_r(live, t19);
				}
			}
			let t20 = and_r(t7, live);
			let t21 = add_r(x6, t5);
			let t22 = sub_r(x4, t5);
			x6 = and_r(t21, t22);
			t7 = and_r(t7, live);
		}
	}
	res
}

/// `merge_rowsout_items_n`.
#[inline(never)]
pub(super) unsafe fn i4d5ca257792c5500(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = idf3d83862567450d(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = splat64(arg0 as usize as u64);
	let t2 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = ia80f21088587b443(l, lid0, live, t1, t2);
	let t4 = iota(0u32);
	let t5 = ix_on(live, t4);
	let t6 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t5, 40);
	let t7 = i98ee053a308c1eb4(l, lid0, live, t3, t6);
	let t8 = splat64(arg0 as usize as u64);
	let t9 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = ia80f21088587b443(l, lid0, live, t8, t9);
	let t10 = addrs_w(x8, live);
	let t11 = i1a6450ccb336631b(l, lid0, live, t7.as_ptr() as *const u8, 0u32);
	let mut t12 = [Z; 8];
	let t13 = and_r(live, t11);
	let t14 = bic_r(live, t11);
	{
		let t15 = [Z; 8];
		t12 = bsl_r(t13, t15, t12);
	}
	if any(&t14) {
		let t16 = i8f5c2dc3a8947b95(l, lid0, t14, t7.as_ptr() as *const u8, 0u32);
		let t17 = i7dceeecfd324d02c(l, lid0, t14, t0.as_ptr() as *const u8, 0u32);
		let t18 = ix_on(t14, t4);
		let t19 = ld_u32((t17.as_ptr() as *const u8) as *const u8, t18, 184);
		let t20 = i700a268a2eaa4296(l, lid0, t14, t7.as_ptr() as *const u8, 0u32);
		let t21 = mul_r(t19, t20);
		let t22: [uint32x4_t; 8];
		let t23 = bits(&t14);
		if t23.count_ones() <= 2 {
			let t24 = words8(t16);
			let t25 = words8(t21);
			let mut t26 = [0u32; 32];
			let mut t27 = t23;
			while t27 != 0 {
				let j = t27.trailing_zeros() as usize;
				t27 &= t27 - 1;
				let t28 = splat(t24[j]);
				let t29 = splat(t25[j]);
				let t30 = i2c2ad28c3ac66fa3(l, lid0, splat(u32::MAX), t28, t29);
				t26[j] = vgetq_lane_u32::<0>(t30[0]);
			}
			t22 = regs8(t26);
		} else {
			t22 = i2c2ad28c3ac66fa3(l, lid0, t14, t16, t21);
		}
		t12 = bsl_r(t14, t22, t12);
	}
	res = t12;
	return res;
}

/// `digest_before`.
#[inline(never)]
pub(super) unsafe fn i4d8345ed1d9c35fb(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x3 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	x3 = i8f5c2dc3a8947b95(l, lid0, live, x0b, x0i);
	let t0 = ceq_r(x2, x3);
	let t1 = and_r(live, t0);
	if any(&t1) {
		let t2 = iota(x1i);
		let t3 = ix_on(t1, t2);
		let t4 = ld_u64(x1b as *const u8, t3, 40);
		let t5 = ix_on(t1, t2);
		let t6 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t5, 40);
		let t7 = splat(64u32);
		let t8 = add_r(x3, t7);
		let t9 = splat(1u32);
		let t10 = sub_r(t8, t9);
		let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t10[r], vdupq_n_s32(-6)));
		let t12 = splat(8u32);
		let t13 = mul_r(t12, t11);
		let t14 = add_r(t6, t13);
		let t15: [uint32x4_t; 8] = lo(t14);
		let t16 = add64(t4, cat_w(t15, [Z; 8]));
		let t17 = lda_u64(t16, t1);
		res = bsl_w(t1, t17, res);
		live = bic_r(live, t1);
	}
	if any(&live) {
		let t18 = iota(x1i);
		let t19 = ix_on(live, t18);
		let t20 = ld_u64(x1b as *const u8, t19, 40);
		let t21 = ix_on(live, t18);
		let t22 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t21, 40);
		let t23: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x2[r], vdupq_n_s32(-6)));
		let t24 = splat(8u32);
		let t25 = mul_r(t24, t23);
		let t26 = add_r(t22, t25);
		let t27: [uint32x4_t; 8] = lo(t26);
		let t28 = add64(t20, cat_w(t27, [Z; 8]));
		let t29 = lda_u64(t28, live);
		let t30 = ix_on(live, t18);
		let t31 = ld_u64(x1b as *const u8, t30, 40);
		let t32 = ix_on(live, t18);
		let t33 = ld_u32(x1b.wrapping_add(8u64 as usize) as *const u8, t32, 40);
		let t34 = mul_r(t24, x2);
		let t35 = add_r(t33, t34);
		let t36: [uint32x4_t; 8] = lo(t35);
		let t37 = add64(t31, cat_w(t36, [Z; 8]));
		let t38 = lda_u64(t37, live);
		let t39 = add64(t29, t38);
		res = bsl_w(live, t39, res);
		live = bic_r(live, live);
	}
	res
}

/// `order_passes_items_inner`.
#[inline(never)]
pub(super) unsafe fn i4d95e2dec89bbcc0(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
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
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = i162ef67b957a5c7f(l, lid0, live, x9);
					t4 = !t5;
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t11 = iaf9fd41f2b6bc337(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i946c266680bdb192(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			id432304a8c750096(l, lid0, live, arg5, x3);
		}
	}
}

/// `room_of_room_of_items_n`.
#[inline(always)]
pub(super) unsafe fn i4e0560843ed06c21(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `atom_mix`.
#[inline(always)]
pub(super) unsafe fn i4e3f06b1e8c7ace3(l: &Launch, lid0: u32, k: [uint32x4_t; 8], mut x0: [uint32x4_t; 16], x1: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = eor_r(x0, x1);
	x0 = mul64(t0, splat64(11400714819323198485u64));
	let t1 = shr64(x0, 29u64 as u32);
	res = eor_r(x0, t1);
	return res;
}

/// `bi_kept`.
#[inline(never)]
pub(super) unsafe fn i4f656e8abc1f489b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
    let a0: u32 = (x1 as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat(a0);
	let t2 = i967c0f9fb4c69b5d(l, lid0, live, t0, t1, x2);
	let t3 = and_r(live, t2);
	let mut t4: [uint32x4_t; 8] = t2;
	if any(&t3) {
		let t5 = splat64(arg0 as usize as u64);
		let t6 = splat(a1);
		let t7 = i967c0f9fb4c69b5d(l, lid0, t3, t5, t6, x2);
		t4 = bsl_r(t3, t7, t4);
	}
	res = t4;
	return res;
}

