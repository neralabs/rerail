//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wv_head_col`.
pub(super) unsafe fn i0961616a02e150d0(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: R<2>, x8: R<2>, x9: u32) -> R<4> {
	let mut x11: u32 = 0;
	let mut x10 = Z2;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat64(x6 as usize as u64);
	let t1 = Z2;
	let t2 = i3440cf059c1b5924(l, lid0, live, t0, x7, t1);
	let t3 = ix_on(live, t2);
	let t4 = ld_u32(x6 as *const u8, t3, 1);
	let t5 = i5ea6efd146c1e7fe(l, lid0, live, x1, t4);
	let t6 = cne_r(t5, t1);
	let t7 = live & t6;
	if any(&t7) {
		let t8 = ib7be403ab6eb630b(l, lid0, t7, x0, x1, x4, x6, x7, x5);
		let t9: R<2>;
		let t10 = bits(&t7);
		if t10.count_ones() <= 2 {
			let t11 = words2(x8);
			let mut t12 = [0u32; 8];
			let mut t13 = t10;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i810d499c41928af9(l, lid0, splat(u32::MAX), t11[j], x9);
				t12[j] = t14;
			}
			t9 = regs2(t12);
		} else {
			let t15 = splat(x9);
			t9 = ia1359a0fdae0f49b(l, lid0, t7, x8, t15);
		}
		let t16 = ie52f37ce569ac964(l, lid0, t7, t8.as_ptr() as *const u8, 0u32, t9);
		res = bsl_w(t7, t16, res);
		live = live & !t7;
	}
	if any(&live) {
		let t17: R<2>;
		let t18 = bits(&live);
		if t18.count_ones() <= 2 {
			let t19 = words2(x7);
			let mut t20 = [0u32; 8];
			let mut t21 = t18;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x6, t19[j], 1u32);
				t20[j] = t22;
			}
			t17 = regs2(t20);
		} else {
			let t23 = splat64(x6 as usize as u64);
			let t24 = splat(1u32);
			t17 = i3440cf059c1b5924(l, lid0, live, t23, x7, t24);
		}
		let t25 = ix_on(live, t17);
		x10 = ld_u32(x6 as *const u8, t25, 1);
		let t26 = i5e0a5a1f3d1f11db(l, lid0, live, x0, x2, x10, x3);
		let t27: R<4>;
		let t28 = bits(&live);
		if t28.count_ones() <= 2 {
			let t29 = words2(x10);
			let mut t30 = [0u32; 16];
			let mut t31 = t28;
			while t31 != 0 {
				let j = t31.trailing_zeros() as usize;
				t31 &= t31 - 1;
				let t32 = i3fb2d955a343f832(l, lid0, splat(u32::MAX), x2, t29[j]);
				let t33: u64 = t32 as u64;
				t30[j] = t33 as u32;
				t30[8 + j] = (t33 >> 32) as u32;
			}
			t27 = regs4(t30);
		} else {
			t27 = i0f38248479890c42(l, lid0, live, x2, x10);
		}
		let t34: R<2>;
		let t35 = bits(&live);
		if t35.count_ones() <= 2 {
			let t36 = words2(x8);
			let mut t37 = [0u32; 8];
			let mut t38 = t35;
			while t38 != 0 {
				let j = t38.trailing_zeros() as usize;
				t38 &= t38 - 1;
				let t39 = i810d499c41928af9(l, lid0, splat(u32::MAX), t36[j], x9);
				t37[j] = t39;
			}
			t34 = regs2(t37);
		} else {
			let t40 = splat(x9);
			t34 = ia1359a0fdae0f49b(l, lid0, live, x8, t40);
		}
		let t41: R<4>;
		let t42 = bits(&live);
		if t42.count_ones() <= 2 {
			let t43 = words4(t27);
			let t44 = words2(x7);
			let t45 = words2(t34);
			let mut t46 = [0u32; 16];
			let mut t47 = t42;
			while t47 != 0 {
				let j = t47.trailing_zeros() as usize;
				t47 &= t47 - 1;
				let t48: *const u8 = ((t26.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
				let t49 = i623b6264893cfa30(l, lid0, splat(u32::MAX), x1, t48, ((t43[8 + j] as u64) << 32 | t43[j] as u64) as i64, x6, t44[j], t45[j]);
				t46[j] = vgetq_lane_u32::<0>(t49[0]);
				t46[8 + j] = vgetq_lane_u32::<0>(t49[2]);
			}
			t41 = regs4(t46);
		} else {
			let t50 = iota(0u32);
			let t51: R<2> = R(core::array::from_fn(|r| vmulq_u32(t50[r], vdupq_n_u32(168))));
			let t52: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t50[r], vdupq_n_u32(168))));
			let t53 = cat_w(lo(t51), lo(t52));
			let t54 = splat64((t26.as_ptr() as *const u8) as usize as u64) + t53;
			let t55 = cat_w(lo(t54), hi(t54));
			t41 = i0c496610dc9415f0(l, lid0, live, x1, t55, t27, x6, x7, t34);
		}
		res = bsl_w(live, t41, res);
		live = live & !live;
	}
	res
}

/// `phase_ranges`.
pub(super) unsafe fn i0965a93fbbdb48d6(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: u32) {
	let mut x9: u32 = 0;
	let [mut x4, mut x5, mut x6, mut x12] = [Z2; 4];
	let [mut x7, mut x8, mut x10, mut x11] = [Z4; 4];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = Z2;
	x4 = t0;
	x5 = iota(x3);
	x6 = t0;
	let mut t1 = live;
	loop {
		let t2 = iota(x2i);
		let t3: R<2> = R(core::array::from_fn(|r| vmulq_u32(t2[r], vdupq_n_u32(280))));
		let t4: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t2[r], vdupq_n_u32(280))));
		let t5 = cat_w(lo(t3), lo(t4));
		let t6 = splat64(x2b.wrapping_add(12u64 as usize) as usize as u64) + t5;
		let t7 = cat_w(lo(t6), hi(t6));
		let t8: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x4[r])));
		let t9: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x4[r])));
		let t10 = cat_w(t8, t9);
		let t11 = t7 + t10;
		let t12 = lda_u32(t11, t1);
		let t13 = cge_r(x5, t12);
		t1 = t1 & t13;
		if !any(&t1) { break; }
		let t14 = bits(&t1);
		if t14.count_ones() <= 2 {
			let mut t15 = t14;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = words2(x4);
				let mut x4_j: u32 = t16[j];
				let t17 = words2(x5);
				let mut x5_j: u32 = t17[j];
				let t18 = words2(x6);
				let mut x6_j: u32 = t18[j];
				loop {
					if !(x5_j >= ((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(280)) as usize as u64) as u64).wrapping_add(12u64).wrapping_add((x4_j as u64).wrapping_mul(4u64)) as *const u32).read_unaligned()) { break; }
					x6_j = x6_j.wrapping_add(((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(280)) as usize as u64) as u64).wrapping_add(12u64).wrapping_add((x4_j as u64).wrapping_mul(4u64)) as *const u32).read_unaligned().wrapping_mul(((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(280)) as usize as u64) as u64).wrapping_add(24u64).wrapping_add((x4_j as u64).wrapping_mul(4u64)) as *const u32).read_unaligned()));
					x5_j = x5_j.wrapping_sub(((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(280)) as usize as u64) as u64).wrapping_add(12u64).wrapping_add((x4_j as u64).wrapping_mul(4u64)) as *const u32).read_unaligned());
					let t19 = x4_j;
					x4_j = x4_j.wrapping_add(1u32);
				}
				let mut t20 = words2(x4);
				t20[j] = x4_j as u32;
				x4 = regs2(t20);
				let mut t21 = words2(x5);
				t21[j] = x5_j as u32;
				x5 = regs2(t21);
				let mut t22 = words2(x6);
				t22[j] = x6_j as u32;
				x6 = regs2(t22);
			}
			break;
		}
		let t23: R<2> = R(core::array::from_fn(|r| vmulq_u32(t2[r], vdupq_n_u32(280))));
		let t24: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t2[r], vdupq_n_u32(280))));
		let t25 = cat_w(lo(t23), lo(t24));
		let t26 = splat64(x2b.wrapping_add(12u64 as usize) as usize as u64) + t25;
		let t27 = cat_w(lo(t26), hi(t26));
		let t28: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x4[r])));
		let t29: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x4[r])));
		let t30 = cat_w(t28, t29);
		let t31 = t27 + t30;
		let t32 = lda_u32(t31, t1);
		let t33: R<2> = R(core::array::from_fn(|r| vmulq_u32(t2[r], vdupq_n_u32(280))));
		let t34: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t2[r], vdupq_n_u32(280))));
		let t35 = cat_w(lo(t33), lo(t34));
		let t36 = splat64(x2b.wrapping_add(24u64 as usize) as usize as u64) + t35;
		let t37 = cat_w(lo(t36), hi(t36));
		let t38: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x4[r])));
		let t39: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x4[r])));
		let t40 = cat_w(t38, t39);
		let t41 = t37 + t40;
		let t42 = lda_u32(t41, t1);
		let t43 = t32 * t42;
		let t44 = x6 + t43;
		x6 = bsl_r(t1, t44, x6);
		let t45: R<2> = R(core::array::from_fn(|r| vmulq_u32(t2[r], vdupq_n_u32(280))));
		let t46: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t2[r], vdupq_n_u32(280))));
		let t47 = cat_w(lo(t45), lo(t46));
		let t48 = splat64(x2b.wrapping_add(12u64 as usize) as usize as u64) + t47;
		let t49 = cat_w(lo(t48), hi(t48));
		let t50: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x4[r])));
		let t51: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x4[r])));
		let t52 = cat_w(t50, t51);
		let t53 = t49 + t52;
		let t54 = lda_u32(t53, t1);
		let t55 = x5 - t54;
		x5 = bsl_r(t1, t55, x5);
		let t56 = x4;
		x4 = x4 - t1;
	}
	let t57 = iota(x2i);
	let t58: R<2> = R(core::array::from_fn(|r| vmulq_u32(t57[r], vdupq_n_u32(280))));
	let t59: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t57[r], vdupq_n_u32(280))));
	let t60 = cat_w(lo(t58), lo(t59));
	let t61 = splat64(x2b.wrapping_add(24u64 as usize) as usize as u64) + t60;
	let t62 = cat_w(lo(t61), hi(t61));
	let t63: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x4[r])));
	let t64: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x4[r])));
	let t65 = cat_w(t63, t64);
	let t66 = t62 + t65;
	let t67 = lda_u32(t66, live);
	let t68 = x5 * t67;
	x6 = x6 + t68;
	x7 = splat64(9223372036854775807i64 as u64);
	x8 = splat64((-9223372036854775807i64).wrapping_sub(1i64) as u64);
	x9 = 0u32;
	let mut t69 = live;
	loop {
		let t70: R<2> = R(core::array::from_fn(|r| vmulq_u32(t57[r], vdupq_n_u32(280))));
		let t71: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t57[r], vdupq_n_u32(280))));
		let t72 = cat_w(lo(t70), lo(t71));
		let t73 = splat64(x2b.wrapping_add(24u64 as usize) as usize as u64) + t72;
		let t74 = cat_w(lo(t73), hi(t73));
		let t75: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x4[r])));
		let t76: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x4[r])));
		let t77 = cat_w(t75, t76);
		let t78 = t74 + t77;
		let t79 = lda_u32(t78, t69);
		let t80 = splat(x9);
		let t81 = clt_r(t80, t79);
		t69 = t69 & t81;
		if !any(&t69) { break; }
		let t82 = bits(&t69);
		if t82.count_ones() <= 2 {
			let mut t83 = t82;
			while t83 != 0 {
				let j = t83.trailing_zeros() as usize;
				t83 &= t83 - 1;
				let t84 = words2(x4);
				let mut x4_j: u32 = t84[j];
				let t85 = words2(x6);
				let mut x6_j: u32 = t85[j];
				let t86 = words4(x7);
				let mut x7_j: i64 = ((t86[8 + j] as u64) << 32 | t86[j] as u64) as i64;
				let t87 = words4(x8);
				let mut x8_j: i64 = ((t87[8 + j] as u64) << 32 | t87[j] as u64) as i64;
				let mut x9_j: u32 = x9;
				let t88 = words4(x10);
				let mut x10_j: i64 = ((t88[8 + j] as u64) << 32 | t88[j] as u64) as i64;
				let t89 = words4(x11);
				let mut x11_j: i64 = ((t89[8 + j] as u64) << 32 | t89[j] as u64) as i64;
				loop {
					if !(x9_j < ((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(280)) as usize as u64) as u64).wrapping_add(24u64).wrapping_add((x4_j as u64).wrapping_mul(4u64)) as *const u32).read_unaligned()) { break; }
					x10_j = ((((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(104)) as usize as u64) as *const *const u8).read_unaligned().wrapping_add((((((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(104)) as usize as u64) as u64).wrapping_add(16u64) as *const u32).read_unaligned().wrapping_add(16u32.wrapping_mul(x6_j.wrapping_add(x9_j))) as u64) as usize) as *const i64).read_unaligned();
					x11_j = ((((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(104)) as usize as u64) as *const *const u8).read_unaligned().wrapping_add((((((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(104)) as usize as u64) as u64).wrapping_add(16u64) as *const u32).read_unaligned().wrapping_add(16u32.wrapping_mul(x6_j.wrapping_add(x9_j))).wrapping_add(8u32) as u64) as usize) as *const i64).read_unaligned();
					let t90: i64;
					if ((x10_j) < (x7_j)) {
						t90 = x10_j;
					} else {
						t90 = x7_j;
					}
					x7_j = t90;
					let t91: i64;
					if ((x11_j) > (x8_j)) {
						t91 = x11_j;
					} else {
						t91 = x8_j;
					}
					x8_j = t91;
					let t92 = x9_j;
					x9_j = x9_j.wrapping_add(1u32);
				}
				let mut t93 = words4(x7);
				t93[j] = x7_j as u32;
				t93[8 + j] = (x7_j as u64 >> 32) as u32;
				x7 = regs4(t93);
				let mut t94 = words4(x8);
				t94[j] = x8_j as u32;
				t94[8 + j] = (x8_j as u64 >> 32) as u32;
				x8 = regs4(t94);
				let mut t95 = words4(x10);
				t95[j] = x10_j as u32;
				t95[8 + j] = (x10_j as u64 >> 32) as u32;
				x10 = regs4(t95);
				let mut t96 = words4(x11);
				t96[j] = x11_j as u32;
				t96[8 + j] = (x11_j as u64 >> 32) as u32;
				x11 = regs4(t96);
			}
			break;
		}
		let t97 = iota(x1i);
		let t98 = ix_on(t69, t97);
		let t99 = ld_u64(x1b as *const u8, t98, 104);
		let t100 = ix_on(t69, t97);
		let t101 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t100, 104);
		let t102 = splat(x9);
		let t103 = x6 + t102;
		let t104 = splat(16u32);
		let t105 = t104 * t103;
		let t106 = t101 + t105;
		let t107: R<2> = lo(t106);
		let t108 = t99 + cat_w(t107, Z2);
		x10 = lda_u64(t108, t69);
		let t109 = ix_on(t69, t97);
		let t110 = ld_u64(x1b as *const u8, t109, 104);
		let t111 = ix_on(t69, t97);
		let t112 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t111, 104);
		let t113 = splat(x9);
		let t114 = x6 + t113;
		let t115 = t104 * t114;
		let t116 = t112 + t115;
		let t117 = splat(8u32);
		let t118 = t116 + t117;
		let t119: R<2> = lo(t118);
		let t120 = t110 + cat_w(t119, Z2);
		x11 = lda_u64(t120, t69);
		let t121 = lt64s(x10, x7);
		let mut t122 = Z4;
		let t123 = t69 & t121;
		let t124 = t69 & !t121;
		{
			t122 = bsl_w(t123, x10, t122);
		}
		{
			t122 = bsl_w(t124, x7, t122);
		}
		x7 = bsl_w(t69, t122, x7);
		let t125 = lt64s(x8, x11);
		let mut t126 = Z4;
		let t127 = t69 & t125;
		let t128 = t69 & !t125;
		{
			t126 = bsl_w(t127, x11, t126);
		}
		{
			t126 = bsl_w(t128, x8, t126);
		}
		x8 = bsl_w(t69, t126, x8);
		let t129 = t69 & live;
		let t130 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	let t131: R<2> = R(core::array::from_fn(|r| vmulq_u32(t57[r], vdupq_n_u32(280))));
	let t132: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t57[r], vdupq_n_u32(280))));
	let t133 = cat_w(lo(t131), lo(t132));
	let t134 = splat64(x2b as usize as u64) + t133;
	let t135 = cat_w(lo(t134), hi(t134));
	let t136: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x4[r])));
	let t137: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x4[r])));
	let t138 = cat_w(t136, t137);
	let t139 = t135 + t138;
	let t140 = lda_u32(t139, live);
	let t141 = splat(120u32);
	let t142 = t140 + t141;
	let t143 = splat64(x0 as usize as u64);
	x12 = i1c43e472eaa43ec5(l, lid0, live, t143, t142, 8u32);
	let t144 = splat(16u32);
	let t145 = t144 * x5;
	let t146 = x12 + t145;
	let t147 = words2(t146);
	stj_u64(live, x7, |j| (x0 as *mut u8).add(t147[j] as usize * 1));
	let t148 = t144 * x5;
	let t149 = x12 + t148;
	let t150 = splat(8u32);
	let t151 = t149 + t150;
	let t152 = words2(t151);
	stj_u64(live, x8, |j| (x0 as *mut u8).add(t152[j] as usize * 1));
}

/// `rr_leaf`.
pub(super) unsafe fn i097935bc927b0af7(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(x0 as usize as u64);
	let t1 = ia6ab91aa32e2771b(l, lid0, live, t0, x1);
	let t2 = !t1;
	let t3 = live & t2;
	let mut t4: R<2> = t2;
	if any(&t3) {
		let t5: R<2>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let t7 = words2(x1);
			let mut t8 = [0u32; 8];
			let mut t9 = t6;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i58cad439ad859802(l, lid0, splat(u32::MAX), (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(32usize), (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), t7[j]);
				t8[j] = vgetq_lane_u32::<0>(t10[0]);
			}
			t5 = regs2(t8);
		} else {
			let t11 = splat64((x0.wrapping_add(8usize) as *const *const u8).read_unaligned() as usize as u64);
			let t12 = splat64(x0.wrapping_add(32usize) as usize as u64);
			let t13 = splat64((x0.wrapping_add(8usize) as *const *const u8).read_unaligned() as usize as u64);
			t5 = i416a3879ccb58aa6(l, lid0, t3, t11, t12, t13, x1);
		}
		let t14 = splat(4294967295u32);
		let t15 = ceq_r(t5, t14);
		t4 = bsl_r(t3, t15, t4);
	}
	res = t4;
	return res;
}

/// `i128_lt`.
pub(super) unsafe fn i0992d01d30a7ee9e(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 88);
	let t3 = iota(x1i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u64(x1b.wrapping_add(8u64 as usize) as *const u8, t4, 16);
	let t6 = lt64s(t2, t5);
	let t7 = ix_on(live, t0);
	let t8 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t7, 88);
	let t9 = ix_on(live, t3);
	let t10 = ld_u64(x1b.wrapping_add(8u64 as usize) as *const u8, t9, 16);
	let t11 = eq64(t8, t10);
	let t12 = ix_on(live, t0);
	let t13 = ld_u64(x0b as *const u8, t12, 88);
	let t14 = ix_on(live, t3);
	let t15 = ld_u64(x1b as *const u8, t14, 16);
	let t16 = lt64(t13, t15);
	let t17 = t11 & t16;
	res = t6 | t17;
	return res;
}

/// `rr_kind`.
#[inline]
pub(super) unsafe fn i09defec436cd3d48(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i16ad45431343ae58(l, lid0, live, x0, x1);
	let t1 = splat(65535u32);
	res = t0 & t1;
	return res;
}

/// `phase_bloom_open`.
pub(super) unsafe fn i09ec851510c4be90(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, arg5: *const u8) {
    let a0: u32 = (x2.wrapping_add(220usize) as *const u32).read_unaligned();
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let [mut x6, mut x7, mut x8] = [Z2; 3];
	let mut live = k;
	if !any(&live) { return; }
	x4 = 0u32;
	x5 = ie887d30dd9d84611(l, lid0, live, (x0.wrapping_add(184usize) as *const *const u8).read_unaligned());
	let mut t0 = live;
	loop {
		let t1 = splat(if x4 < x5 { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let t2: R<2>;
		let t3 = bits(&t0);
		if t3.count_ones() <= 2 {
			let mut t4 = [0u32; 8];
			let mut t5 = t3;
			while t5 != 0 {
				let j = t5.trailing_zeros() as usize;
				t5 &= t5 - 1;
				let t6 = i86be5c68b4e5ff9a(l, lid0, splat(u32::MAX), a0);
				t4[j] = t6;
			}
			t2 = regs2(t4);
		} else {
			let t7 = i86be5c68b4e5ff9a(l, lid0, t0, a0);
			t2 = splat(t7);
		}
		x6 = t2;
		x7 = i000ecac8fc8f5f39(l, lid0, t0, arg5, 1u32, 64u32, 64u32);
		let t8 = splat(8u32);
		let t9 = t8 * x6;
		let t10 = splat(64u32);
		x8 = i112efd64e3ee41a7(l, lid0, t0, arg5, 1u32, t9, t10);
		let t11 = splat(4294967295u32);
		let t12 = ceq_r(x7, t11);
		let t13 = ceq_r(x8, t11);
		let t14 = t12 | t13;
		let t15 = t0 & t14;
		{
			live = live & !t15;
		}
		let t16 = t0 & live;
		if any(&t16) {
			let t17 = bits(&t16);
			if t17.count_ones() <= 2 {
				let t18 = words2(x7);
				let t19 = words2(x8);
				let t20 = words2(x6);
				let mut t21 = t17;
				while t21 != 0 {
					let j = t21.trailing_zeros() as usize;
					t21 &= t21 - 1;
					i44cba45c1a449cc7(l, lid0, splat(u32::MAX), x1, t18[j], t19[j], t20[j], 8u32);
				}
			} else {
				i56bee6919b727b41(l, lid0, t16, x1, x7, x8, x6, 8u32);
			}
			let t22: R<2>;
			let t23 = bits(&t16);
			if t23.count_ones() <= 2 {
				let mut t24 = [0u32; 8];
				let mut t25 = t23;
				while t25 != 0 {
					let j = t25.trailing_zeros() as usize;
					t25 &= t25 - 1;
					let t26 = i189b1b28db1003b4(l, lid0, splat(u32::MAX), (x0.wrapping_add(184usize) as *const *const u8).read_unaligned(), x4);
					t24[j] = t26;
				}
				t22 = regs2(t24);
			} else {
				let t27 = i189b1b28db1003b4(l, lid0, t16, (x0.wrapping_add(184usize) as *const *const u8).read_unaligned(), x4);
				t22 = splat(t27);
			}
			let t28 = t8 * t22;
			let t29 = splat(400u32);
			let t30 = t29 + t28;
			let t31 = cat_w(lo(x7), Z2);
			let t32 = words2(t30);
			stj_u64(t16, t31, |j| (x1 as *mut u8).add(t32[j] as usize * 1));
		}
		let t33 = t0 & live;
		let t34 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = t0 & live;
	}
}

/// `delta_work`.
pub(super) unsafe fn i09ef6971ca9ea52a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> *const u8 {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(8usize).wrapping_add(160usize) as *const *const u8).read_unaligned();
    let a2: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a3: *const u8 = (x0.wrapping_add(8usize).wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a4: *const u8 = (x0.wrapping_add(8usize).wrapping_add(16usize) as *const *const u8).read_unaligned();
    let a5: *const u8 = (x0.wrapping_add(8usize).wrapping_add(24usize) as *const *const u8).read_unaligned();
    let a6: *const u8 = (x0.wrapping_add(8usize).wrapping_add(32usize) as *const *const u8).read_unaligned();
    let a7: *const u8 = (x0.wrapping_add(8usize).wrapping_add(40usize) as *const *const u8).read_unaligned();
    let a8: *const u8 = (x0.wrapping_add(8usize).wrapping_add(48usize) as *const *const u8).read_unaligned();
    let a9: *const u8 = (x0.wrapping_add(8usize).wrapping_add(56usize) as *const *const u8).read_unaligned();
    let a10: *const u8 = (x0.wrapping_add(8usize).wrapping_add(64usize) as *const *const u8).read_unaligned();
    let a11: *const u8 = (x0.wrapping_add(8usize).wrapping_add(72usize) as *const *const u8).read_unaligned();
    let a12: *const u8 = (x0.wrapping_add(8usize).wrapping_add(80usize) as *const *const u8).read_unaligned();
    let a13: *const u8 = (x0.wrapping_add(8usize).wrapping_add(88usize) as *const *const u8).read_unaligned();
    let a14: *const u8 = (x0.wrapping_add(8usize).wrapping_add(96usize) as *const *const u8).read_unaligned();
    let a15: *const u8 = (x0.wrapping_add(8usize).wrapping_add(104usize) as *const *const u8).read_unaligned();
    let a16: *const u8 = (x0.wrapping_add(8usize).wrapping_add(112usize) as *const *const u8).read_unaligned();
    let a17: *const u8 = (x0.wrapping_add(8usize).wrapping_add(120usize) as *const *const u8).read_unaligned();
    let a18: *const u8 = (x0.wrapping_add(8usize).wrapping_add(128usize) as *const *const u8).read_unaligned();
    let a19: *const u8 = (x0.wrapping_add(8usize).wrapping_add(136usize) as *const *const u8).read_unaligned();
    let a20: *const u8 = (x0.wrapping_add(8usize).wrapping_add(144usize) as *const *const u8).read_unaligned();
    let a21: *const u8 = (x0.wrapping_add(8usize).wrapping_add(152usize) as *const *const u8).read_unaligned();
	let mut x1: u64 = 0;
	let mut x2: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	x1 = (a0 as *const u64).read_unaligned();
	x2 = a0.wrapping_add(8usize).wrapping_add(x1.wrapping_sub(1u64).wrapping_mul(32u64) as usize);
	let mut t0: bool = x1 == 0u64;
	if !t0 {
		t0 = (x2 as *const u32).read_unaligned() != 4294967295u32;
	}
	if t0 {
		res = 0u64 as u64 as usize as *const u8;
		return res;
	}
	let t1: *const u8;
	if (((a1.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (((((x2.wrapping_add(16usize) as *const u64).read_unaligned()).wrapping_shr((32u64) as u32)) as u32))) {
		t1 = (a2 as usize).wrapping_sub((((a1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8;
	} else {
		let t2: *const u8;
		if (((a1.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
			t2 = 0u64 as u64 as usize as *const u8;
		} else {
			let t3: *const u8;
			if (((a1.wrapping_add((2u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (((((x2.wrapping_add(16usize) as *const u64).read_unaligned()).wrapping_shr((32u64) as u32)) as u32))) {
				t3 = (a3 as usize).wrapping_sub((((a1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8;
			} else {
				let t4: *const u8;
				if (((a1.wrapping_add((2u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
					t4 = 0u64 as u64 as usize as *const u8;
				} else {
					let t5: *const u8;
					if (((a1.wrapping_add((4u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (((((x2.wrapping_add(16usize) as *const u64).read_unaligned()).wrapping_shr((32u64) as u32)) as u32))) {
						t5 = (a4 as usize).wrapping_sub((((a1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8;
					} else {
						let t6: *const u8;
						if (((a1.wrapping_add((4u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
							t6 = 0u64 as u64 as usize as *const u8;
						} else {
							let t7: *const u8;
							if (((a1.wrapping_add((6u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (((((x2.wrapping_add(16usize) as *const u64).read_unaligned()).wrapping_shr((32u64) as u32)) as u32))) {
								t7 = (a5 as usize).wrapping_sub((((a1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8;
							} else {
								let t8: *const u8;
								if (((a1.wrapping_add((6u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
									t8 = 0u64 as u64 as usize as *const u8;
								} else {
									let t9: *const u8;
									if (((a1.wrapping_add((8u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (((((x2.wrapping_add(16usize) as *const u64).read_unaligned()).wrapping_shr((32u64) as u32)) as u32))) {
										t9 = (a6 as usize).wrapping_sub((((a1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8;
									} else {
										let t10: *const u8;
										if (((a1.wrapping_add((8u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
											t10 = 0u64 as u64 as usize as *const u8;
										} else {
											let t11: *const u8;
											if (((a1.wrapping_add((10u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (((((x2.wrapping_add(16usize) as *const u64).read_unaligned()).wrapping_shr((32u64) as u32)) as u32))) {
												t11 = (a7 as usize).wrapping_sub((((a1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8;
											} else {
												let t12: *const u8;
												if (((a1.wrapping_add((10u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
													t12 = 0u64 as u64 as usize as *const u8;
												} else {
													let t13: *const u8;
													if (((a1.wrapping_add((12u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (((((x2.wrapping_add(16usize) as *const u64).read_unaligned()).wrapping_shr((32u64) as u32)) as u32))) {
														t13 = (a8 as usize).wrapping_sub((((a1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8;
													} else {
														let t14: *const u8;
														if (((a1.wrapping_add((12u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
															t14 = 0u64 as u64 as usize as *const u8;
														} else {
															let t15: *const u8;
															if (((a1.wrapping_add((14u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (((((x2.wrapping_add(16usize) as *const u64).read_unaligned()).wrapping_shr((32u64) as u32)) as u32))) {
																t15 = (a9 as usize).wrapping_sub((((a1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8;
															} else {
																let t16: *const u8;
																if (((a1.wrapping_add((14u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																	t16 = 0u64 as u64 as usize as *const u8;
																} else {
																	let t17: *const u8;
																	if (((a1.wrapping_add((16u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (((((x2.wrapping_add(16usize) as *const u64).read_unaligned()).wrapping_shr((32u64) as u32)) as u32))) {
																		t17 = (a10 as usize).wrapping_sub((((a1.wrapping_add(17u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8;
																	} else {
																		let t18: *const u8;
																		if (((a1.wrapping_add((16u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																			t18 = 0u64 as u64 as usize as *const u8;
																		} else {
																			let t19: *const u8;
																			if (((a1.wrapping_add((18u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (((((x2.wrapping_add(16usize) as *const u64).read_unaligned()).wrapping_shr((32u64) as u32)) as u32))) {
																				t19 = (a11 as usize).wrapping_sub((((a1.wrapping_add(19u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8;
																			} else {
																				let t20: *const u8;
																				if (((a1.wrapping_add((18u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																					t20 = 0u64 as u64 as usize as *const u8;
																				} else {
																					let t21: *const u8;
																					if (((a1.wrapping_add((20u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (((((x2.wrapping_add(16usize) as *const u64).read_unaligned()).wrapping_shr((32u64) as u32)) as u32))) {
																						t21 = (a12 as usize).wrapping_sub((((a1.wrapping_add(21u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8;
																					} else {
																						let t22: *const u8;
																						if (((a1.wrapping_add((20u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																							t22 = 0u64 as u64 as usize as *const u8;
																						} else {
																							let t23: *const u8;
																							if (((a1.wrapping_add((22u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (((((x2.wrapping_add(16usize) as *const u64).read_unaligned()).wrapping_shr((32u64) as u32)) as u32))) {
																								t23 = (a13 as usize).wrapping_sub((((a1.wrapping_add(23u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8;
																							} else {
																								let t24: *const u8;
																								if (((a1.wrapping_add((22u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																									t24 = 0u64 as u64 as usize as *const u8;
																								} else {
																									let t25: *const u8;
																									if (((a1.wrapping_add((24u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (((((x2.wrapping_add(16usize) as *const u64).read_unaligned()).wrapping_shr((32u64) as u32)) as u32))) {
																										t25 = (a14 as usize).wrapping_sub((((a1.wrapping_add(25u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8;
																									} else {
																										let t26: *const u8;
																										if (((a1.wrapping_add((24u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																											t26 = 0u64 as u64 as usize as *const u8;
																										} else {
																											let t27: *const u8;
																											if (((a1.wrapping_add((26u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (((((x2.wrapping_add(16usize) as *const u64).read_unaligned()).wrapping_shr((32u64) as u32)) as u32))) {
																												t27 = (a15 as usize).wrapping_sub((((a1.wrapping_add(27u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8;
																											} else {
																												let t28: *const u8;
																												if (((a1.wrapping_add((26u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																													t28 = 0u64 as u64 as usize as *const u8;
																												} else {
																													let t29: *const u8;
																													if (((a1.wrapping_add((28u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (((((x2.wrapping_add(16usize) as *const u64).read_unaligned()).wrapping_shr((32u64) as u32)) as u32))) {
																														t29 = (a16 as usize).wrapping_sub((((a1.wrapping_add(29u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8;
																													} else {
																														let t30: *const u8;
																														if (((a1.wrapping_add((28u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																															t30 = 0u64 as u64 as usize as *const u8;
																														} else {
																															let t31: *const u8;
																															if (((a1.wrapping_add((30u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (((((x2.wrapping_add(16usize) as *const u64).read_unaligned()).wrapping_shr((32u64) as u32)) as u32))) {
																																t31 = (a17 as usize).wrapping_sub((((a1.wrapping_add(31u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8;
																															} else {
																																let t32: *const u8;
																																if (((a1.wrapping_add((30u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																																	t32 = 0u64 as u64 as usize as *const u8;
																																} else {
																																	let t33: *const u8;
																																	if (((a1.wrapping_add((32u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (((((x2.wrapping_add(16usize) as *const u64).read_unaligned()).wrapping_shr((32u64) as u32)) as u32))) {
																																		t33 = (a18 as usize).wrapping_sub((((a1.wrapping_add(33u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8;
																																	} else {
																																		let t34: *const u8;
																																		if (((a1.wrapping_add((32u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																																			t34 = 0u64 as u64 as usize as *const u8;
																																		} else {
																																			let t35: *const u8;
																																			if (((a1.wrapping_add((34u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (((((x2.wrapping_add(16usize) as *const u64).read_unaligned()).wrapping_shr((32u64) as u32)) as u32))) {
																																				t35 = (a19 as usize).wrapping_sub((((a1.wrapping_add(35u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8;
																																			} else {
																																				let t36: *const u8;
																																				if (((a1.wrapping_add((34u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																																					t36 = 0u64 as u64 as usize as *const u8;
																																				} else {
																																					let t37: *const u8;
																																					if (((a1.wrapping_add((36u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (((((x2.wrapping_add(16usize) as *const u64).read_unaligned()).wrapping_shr((32u64) as u32)) as u32))) {
																																						t37 = (a20 as usize).wrapping_sub((((a1.wrapping_add(37u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8;
																																					} else {
																																						let t38: *const u8;
																																						if (((a1.wrapping_add((36u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																																							t38 = 0u64 as u64 as usize as *const u8;
																																						} else {
																																							let t39: *const u8;
																																							if (((a1.wrapping_add((38u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (((((x2.wrapping_add(16usize) as *const u64).read_unaligned()).wrapping_shr((32u64) as u32)) as u32))) {
																																								t39 = (a21 as usize).wrapping_sub((((a1.wrapping_add(39u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8;
																																							} else {
																																								let t40: *const u8;
																																								if (((a1.wrapping_add((38u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																																									t40 = 0u64 as u64 as usize as *const u8;
																																								} else {
																																									t40 = 0u64 as u64 as usize as *const u8;
																																								}
																																								t39 = t40;
																																							}
																																							t38 = t39;
																																						}
																																						t37 = t38;
																																					}
																																					t36 = t37;
																																				}
																																				t35 = t36;
																																			}
																																			t34 = t35;
																																		}
																																		t33 = t34;
																																	}
																																	t32 = t33;
																																}
																																t31 = t32;
																															}
																															t30 = t31;
																														}
																														t29 = t30;
																													}
																													t28 = t29;
																												}
																												t27 = t28;
																											}
																											t26 = t27;
																										}
																										t25 = t26;
																									}
																									t24 = t25;
																								}
																								t23 = t24;
																							}
																							t22 = t23;
																						}
																						t21 = t22;
																					}
																					t20 = t21;
																				}
																				t19 = t20;
																			}
																			t18 = t19;
																		}
																		t17 = t18;
																	}
																	t16 = t17;
																}
																t15 = t16;
															}
															t14 = t15;
														}
														t13 = t14;
													}
													t12 = t13;
												}
												t11 = t12;
											}
											t10 = t11;
										}
										t9 = t10;
									}
									t8 = t9;
								}
								t7 = t8;
							}
							t6 = t7;
						}
						t5 = t6;
					}
					t4 = t5;
				}
				t3 = t4;
			}
			t2 = t3;
		}
		t1 = t2;
	}
	res = t1.wrapping_add((((x2.wrapping_add(16usize) as *const u64).read_unaligned() as u32) as u64) as usize).wrapping_add(320usize);
	return res;
}

/// `wave_gate_gate_items_inner`.
pub(super) unsafe fn i0a1e89ad5babdebc(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z2;
	let mut live = splat(u32::MAX);
	let t0 = i65583c3ee345b74b(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t1 = iota(gid0);
		let t2 = Z2;
		let t3 = cne_r(t1, t2);
		let t4 = live & t3;
		{
			live = live & !t4;
		}
		if any(&live) {
			if ((ph.k) == (0u32)) {
				let t5 = bits(&live);
				let mut t6 = t5;
				while t6 != 0 {
					let j = t6.trailing_zeros() as usize;
					t6 &= t6 - 1;
					i7d8a7bb2f68accfe(l, lid0, t0.as_ptr());
				}
			}
			x29 = 0u32;
			loop {
				if !(x29 < ph.w) { break; }
				x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t8: R<2>;
					let t9 = bits(&live);
					let mut t10 = [0u32; 8];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x31);
						t10[j] = if t12 { u32::MAX } else { 0 };
					}
					t8 = regs2(t10);
					t7 = !t8;
				}
				x32 = t7;
				let t13 = x32 & live;
				if any(&t13) {
					(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t14 = Z2;
				let t15 = live & x32;
				let t16 = live & !x32;
				if any(&t15) {
					let t17: R<2>;
					let t18 = bits(&t15);
					if t18.count_ones() <= 2 {
						let mut t19 = [0u32; 8];
						let mut t20 = t18;
						while t20 != 0 {
							let j = t20.trailing_zeros() as usize;
							t20 &= t20 - 1;
							let t21: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t23: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t25 = i1e301b3ee3bab1da(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = regs2(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = i1e301b3ee3bab1da(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
						t17 = splat(t30);
					}
					t14 = bsl_r(t15, t17, t14);
				}
				{
					t14 = bsl_r(t16, t2, t14);
				}
				let t31 = bits(&live);
				let t32 = words2(t14);
				let mut t33 = t31;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					i1f8468974e8540cf(l, lid0, x30, ph, t32[j]);
				}
				let t34 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t35 = bits(&live);
			let mut t36 = t35;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				ifa39a623ee81741a(l, lid0, meter, ph);
			}
		}
	}
}

/// `clif_tape_start`.
pub(super) unsafe fn i0a5f5166ff5b1d42(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: R<4>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = (12u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize;
	let t1 = splat(17u32);
	let t2 = ceq_r(*((*x1)[t0 / 8].as_mut_ptr().add((t0 % 8 / 4) * 2) as *mut R<2>), t1);
	let t3 = live & t2;
	if any(&t3) {
		let t4 = i1a0d0984e6c2c5b1(l, lid0, t3, x0, &mut (*x1), x2, x3);
		res = bsl_r(t3, t4, res);
		live = live & !t3;
	}
	if any(&live) {
		let t5 = if3cea62ea9c9ca0d(l, lid0, live, x0, &mut (*x1), x2, x3);
		res = bsl_r(live, t5, res);
		live = live & !live;
	}
	res
}

/// `ch_head`.
#[inline]
pub(super) unsafe fn i0ae0b7a31a7cd734(l: &Launch, lid0: u32, k: R<2>, x0: u64) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0: u32;
	if ((x0) == (18446744073709551615u64)) {
		t0 = 4294967295u32;
	} else {
		t0 = x0 as u32;
	}
	res = t0;
	return res;
}

/// `delta_sort_again`.
pub(super) unsafe fn i0ae9de9c8bf4cb17(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32) -> bool {
	let mut x3: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	x3 = (x0.wrapping_add((x1 as u64) as usize) as *const u32).read_unaligned();
	if ((x3) >= (x2)) {
		res = 0i32 != 0;
		return res;
	}
	(x0.wrapping_add((x1 as u64) as usize) as *mut u32).write_unaligned(16u32.wrapping_mul(x3));
	(x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned((x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() ^ 1u32);
	res = 16u32.wrapping_mul(x3) < x2;
	return res;
}

/// `consolidate_encwords_items_n`.
pub(super) unsafe fn i0b0447469752ef1f(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_0: *const u8 = core::ptr::null();
	let mut x9_60: u32 = 0;
	let mut x9_100: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = ie27c81ffc5e4013b(l, lid0, live, x0, x1, x2, 1i32 != 0);
	let t1 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, (t0.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned());
	x8 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
	let t5 = ic5c5ee0475732fa7(l, lid0, live, t3, t0.as_ptr(), t4);
	x9_0 = (t5.as_ptr() as *const *const u8).read_unaligned();
	x9_60 = (t5.as_ptr().wrapping_add(60) as *const u32).read_unaligned();
	x9_100 = (t5.as_ptr().wrapping_add(100) as *const u32).read_unaligned();
	let t6 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t7: u32;
	if t6 {
		t7 = 0u32;
	} else {
		let t8: u32;
		if ((x9_100) != (0u32)) {
			t8 = (x9_0.wrapping_add((x9_60.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
		} else {
			t8 = 0u32;
		}
		t7 = t8;
	}
	res = t7;
	return res;
}

/// `wave_source_count_inner`.
pub(super) unsafe fn i0b1e368c2efcb6c3(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: *const u8 = core::ptr::null();
	let mut x34: *const u8 = core::ptr::null();
	let mut x36: u32 = 0;
	let [mut x35, mut x37] = [Z2; 2];
	let mut live = splat(u32::MAX);
	let t0 = i65583c3ee345b74b(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	x30 = i1cd563c92c82b2cd(l, lid0, arg5, ph, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i4c2ae06c35142095(l, lid0, arg5, ph, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x32 = x28.wrapping_add(x27.wrapping_sub(x31).wrapping_mul(8u32));
	let t1 = iota(x32);
	let t2 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = cge_r(t1, t2);
	let t4 = !t3;
	let mut t5: R<2> = t3;
	if any(&t4) {
		let t6: R<2>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 8];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t8[j] = if t10 { u32::MAX } else { 0 };
			}
			t6 = regs2(t8);
		} else {
			let t11 = ia64281cdbdba3f28(l, lid0, t4, arg5);
			t6 = splat(if t11 { u32::MAX } else { 0 });
		}
		t5 = bsl_r(t4, t6, t5);
	}
	{
		live = live & !t5;
	}
	if any(&live) {
		x33 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x34 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t12 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x35 = i6e2333e4d98b90e2(l, lid0, live, x33, t12, x34, x32, (arg2 as *const u32).read_unaligned(), 1u32);
		let t13 = splat(4294967295u32);
		let t14 = ceq_r(x35, t13);
		let t15 = live & t14;
		{
			live = live & !t15;
		}
		if any(&live) {
			let t16 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t17 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t18 = i3155d5f1660c1e67(l, lid0, live, arg1, t16, t17, 8u32, (arg2.wrapping_add(12usize) as *const u32).read_unaligned(), (arg2.wrapping_add(8usize) as *const u32).read_unaligned());
			let t19 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t20 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t21 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t22 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t23 = splat64(0u64);
			let t24 = Z2;
			x37 = i640b85936849fe70(l, lid0, live, t0.as_ptr(), x33, t19, t20, t21, t22, t18.as_ptr(), x34, x32, x35, 1u32, t23, t24);
			let t25 = splat(268435456u32);
			let t26 = t25 | x37;
			let t27 = splat64(x34 as usize as u64);
			let t28 = splat(3u32);
			let t29 = i3440cf059c1b5924(l, lid0, live, t27, t1, t28);
			let t30 = words2(t29);
			stj_u32(live, t26, |j| (x34 as *mut u8).add(t30[j] as usize * 1));
		}
	}
}

/// `shape_ix_key`.
pub(super) unsafe fn i0b6ba7e4077188ea(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: *const u8) -> u32 {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = 64u32.wrapping_add(x1.wrapping_mul(16u32));
	x4 = (x0.wrapping_add((x3.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
	x5 = 0u32;
	loop {
		if !(x5 < x4) { break; }
		(x2.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x0.wrapping_add((x3.wrapping_add(8u32).wrapping_add(x5) as u64) as usize) as *const u8).read_unaligned() as u32);
		let t0 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res = x4;
	return res;
}

/// `merge_encplan_inner`.
pub(super) unsafe fn i0b7b58ae542ccac3(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: *const u8 = core::ptr::null();
	let mut x36: u32 = 0;
	let mut live = splat(u32::MAX);
	let t0 = i65583c3ee345b74b(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	x30 = i1cd563c92c82b2cd(l, lid0, arg5, ph, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i4c2ae06c35142095(l, lid0, arg5, ph, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x32 = x28.wrapping_add(x27.wrapping_sub(x31).wrapping_mul(8u32));
	let t1 = iota(x32);
	let t2 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = cge_r(t1, t2);
	let t4 = !t3;
	let mut t5: R<2> = t3;
	if any(&t4) {
		let t6: R<2>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 8];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t8[j] = if t10 { u32::MAX } else { 0 };
			}
			t6 = regs2(t8);
		} else {
			let t11 = ia64281cdbdba3f28(l, lid0, t4, arg5);
			t6 = splat(if t11 { u32::MAX } else { 0 });
		}
		t5 = bsl_r(t4, t6, t5);
	}
	{
		live = live & !t5;
	}
	if any(&live) {
		let t12 = ie27c81ffc5e4013b(l, lid0, live, t0.as_ptr(), arg1, arg2, 0i32 != 0);
		let t13 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = i8011cc25480912c7(l, lid0, live, t13, (t12.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned());
		x35 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t15 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t16 = i5530df9743aa1ba0(l, lid0, live, t14.as_ptr());
		let t17 = ic5c5ee0475732fa7(l, lid0, live, t15, t12.as_ptr(), t16);
		let t18 = i2b0cf20116878691(l, lid0, live, t12.as_ptr(), t14.as_ptr(), x35, t17.as_ptr());
		i68a602e33f77a052(l, lid0, live, t18.as_ptr(), x35, arg5);
	}
}

/// `wv_val`.
pub(super) unsafe fn i0c496610dc9415f0(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: R<4>, x3: *const u8, x4: R<2>, x5: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = ix_on(live, x5);
	let t1 = ld_u32(x0 as *const u8, t0, 1);
	let t2 = splat(2u32);
	let t3 = ceq_r(t1, t2);
	let mut t4 = Z4;
	let t5 = live & t3;
	let t6 = live & !t3;
	if any(&t5) {
		let t7 = splat(4u32);
		let t8 = x5 + t7;
		let t9 = ix_on(t5, t8);
		let t10 = ld_u32(x0 as *const u8, t9, 1);
		let t11: R<4>;
		let t12 = bits(&t5);
		if t12.count_ones() <= 2 {
			let t13 = words4(x1);
			let t14 = words4(x2);
			let t15 = words2(x4);
			let t16 = words2(t10);
			let mut t17 = [0u32; 16];
			let mut t18 = t12;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = ia17c0d81f33d4a7d(l, lid0, splat(u32::MAX), x0, ((t13[8 + j] as u64) << 32 | t13[j] as u64) as usize as *const u8, ((t14[8 + j] as u64) << 32 | t14[j] as u64) as i64, x3, t15[j], t16[j]);
				t17[j] = vgetq_lane_u32::<0>(t19[0]);
				t17[8 + j] = vgetq_lane_u32::<0>(t19[2]);
			}
			t11 = regs4(t17);
		} else {
			t11 = i4090234625576254(l, lid0, t5, x0, x1, x2, x3, x4, t10);
		}
		t4 = bsl_w(t5, t11, t4);
	}
	if any(&t6) {
		let t20: R<4>;
		let t21 = bits(&t6);
		if t21.count_ones() <= 2 {
			let t22 = words2(x5);
			let mut t23 = [0u32; 16];
			let mut t24 = t21;
			while t24 != 0 {
				let j = t24.trailing_zeros() as usize;
				t24 &= t24 - 1;
				let t25 = i9c44fd97a340ad79(l, lid0, splat(u32::MAX), x0, t22[j]);
				let t26: u64 = t25 as u64;
				t23[j] = t26 as u32;
				t23[8 + j] = (t26 >> 32) as u32;
			}
			t20 = regs4(t23);
		} else {
			let t27 = splat64(x0 as usize as u64);
			t20 = i4cd05dd80ba711de(l, lid0, t6, t27, x5);
		}
		t4 = bsl_w(t6, t20, t4);
	}
	res = t4;
	return res;
}

/// `merge_places_inner`.
pub(super) unsafe fn i0c63254e3ad99ab3(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: *const u8 = core::ptr::null();
	let mut x36: u32 = 0;
	let mut x37 = Z2;
	let mut live = splat(u32::MAX);
	let t0 = i65583c3ee345b74b(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	x30 = i1cd563c92c82b2cd(l, lid0, arg5, ph, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i4c2ae06c35142095(l, lid0, arg5, ph, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x32 = x28.wrapping_add(x27.wrapping_sub(x31).wrapping_mul(8u32));
	let t1 = iota(x32);
	let t2 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = cge_r(t1, t2);
	let t4 = !t3;
	let mut t5: R<2> = t3;
	if any(&t4) {
		let t6: R<2>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 8];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t8[j] = if t10 { u32::MAX } else { 0 };
			}
			t6 = regs2(t8);
		} else {
			let t11 = ia64281cdbdba3f28(l, lid0, t4, arg5);
			t6 = splat(if t11 { u32::MAX } else { 0 });
		}
		t5 = bsl_r(t4, t6, t5);
	}
	{
		live = live & !t5;
	}
	if any(&live) {
		let t12 = i8b7ca0d1cd88d51d(l, lid0, live, t0.as_ptr(), arg1, arg2, 0i32 != 0);
		let t13 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t12.as_ptr() as *const u8).wrapping_add(204u64 as usize) as *const u8, t15, 208);
		let t17 = ia57580007c500a69(l, lid0, live, t13, t16);
		x35 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t19 = i85c279888c4e1613(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t20 = i5935b28153691759(l, lid0, live, t18, t12.as_ptr() as *const u8, 0u32, t19);
		let t21 = ix_on(live, t14);
		let t22 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t21, 64);
		let t23 = ix_on(live, t14);
		let t24 = ld_u32((t20.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t23, 104);
		let t25 = ix_on(live, t14);
		let t26 = ld_u32((t20.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t25, 104);
		x37 = ic7aab19cdb1ec431(l, lid0, live, t22, 32u32, t24, t26);
		let t27 = ix_on(live, t14);
		let t28 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(184u64 as usize) as *const u8, t27, 208);
		let t29 = ie97465fd132fcc5e(l, lid0, live, t28);
		let t30 = i85c279888c4e1613(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t31 = t29 * t30;
		let t32 = clt_r(t1, t31);
		let t33 = live & t32;
		if any(&t33) {
			let t34 = i3bbe83a530e7703e(l, lid0, t33, t12.as_ptr() as *const u8, 0u32, x35);
			i4385bfe9dd6262c0(l, lid0, t33, t12.as_ptr() as *const u8, 0u32, x35, t34.as_ptr() as *const u8, 0u32, x32);
		}
		let t35 = i64061235876550ca(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t36 = clt_r(t1, t35);
		let t37 = live & t36;
		if any(&t37) {
			ie4861834d1dbd1a5(l, lid0, t37, t12.as_ptr() as *const u8, 0u32, t17.as_ptr() as *const u8, 0u32, x35, x32);
		}
		let t38 = if85a690812588ab6(l, lid0, live, t12.as_ptr() as *const u8, 0u32);
		let t39 = ix_on(live, t14);
		let t40 = ld_u32((t38.as_ptr() as *const u8) as *const u8, t39, 216);
		let t41 = if85a690812588ab6(l, lid0, live, t12.as_ptr() as *const u8, 0u32);
		let t42 = ix_on(live, t14);
		let t43 = ld_u32((t41.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t42, 216);
		let t44 = t40 + t43;
		let t45 = i85c279888c4e1613(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t46 = t44 * t45;
		let t47 = clt_r(t1, t46);
		let t48 = live & t47;
		if any(&t48) {
			let t49 = i3bbe83a530e7703e(l, lid0, t48, t12.as_ptr() as *const u8, 0u32, x35);
			ic3b3a7ec556d5d2f(l, lid0, t48, x35, t20.as_ptr() as *const u8, 0u32, t49.as_ptr() as *const u8, 0u32, x37, x32);
		}
		let t50 = if85a690812588ab6(l, lid0, live, t12.as_ptr() as *const u8, 0u32);
		let t51 = ix_on(live, t14);
		let t52 = ld_u32((t50.as_ptr() as *const u8) as *const u8, t51, 216);
		let t53 = i3bbe83a530e7703e(l, lid0, live, t12.as_ptr() as *const u8, 0u32, x35);
		let t54 = ix_on(live, t14);
		let t55 = ld_u32((t53.as_ptr() as *const u8).wrapping_add(228u64 as usize) as *const u8, t54, 472);
		let t56 = splat(1u32);
		let t57 = t55 + t56;
		let t58 = t52 * t57;
		let t59 = clt_r(t1, t58);
		let t60 = live & t59;
		if any(&t60) {
			let t61 = i3bbe83a530e7703e(l, lid0, t60, t12.as_ptr() as *const u8, 0u32, x35);
			let t62 = bits(&t60);
			if t62.count_ones() <= 2 {
				let t63 = words2(x37);
				let mut t64 = t62;
				while t64 != 0 {
					let j = t64.trailing_zeros() as usize;
					t64 &= t64 - 1;
					let t65: *const u8 = ((t20.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(104));
					let t66: *const u8 = ((t61.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(472));
					i8ed4fdab4c5b9d61(l, lid0, x35, t65, t66, t63[j], x32.wrapping_add(j as u32));
				}
			} else {
				i5fc9f0a9f4cf4879(l, lid0, t60, x35, t20.as_ptr() as *const u8, 0u32, t61.as_ptr() as *const u8, 0u32, x37, x32);
			}
		}
	}
}

/// `state_get`.
#[inline]
pub(super) unsafe fn i0c6e1894267199c5(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>, x3: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = ie583199a6936b8de(l, lid0, live, x0, x1, x2);
	let t1 = ie71f38bf8aa650ac(l, lid0, live, x0, t0);
	res = ib124984319f09d93(l, lid0, live, t1.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
}

/// `house_word`.
#[inline]
pub(super) unsafe fn i0c88de8a5efaa496(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> i64 {
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((320u32.wrapping_add(40u32.wrapping_mul(x1)).wrapping_add(8u32.wrapping_mul(x2)) as u64) as usize) as *const u64).read_unaligned() as i64;
	return res;
}

/// `merge_sketch_inner`.
pub(super) unsafe fn i0c98bcb13c45188b(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, shared: *const u8, shared_x28: *const u8, x29: u32, x30: u32, x31: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: bool = false;
	let mut x37: u32 = 0;
	let mut x38: u32 = 0;
	let mut x39: *const u8 = core::ptr::null();
	let mut live = splat(u32::MAX);
	let t0 = i65583c3ee345b74b(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	x33 = i1cd563c92c82b2cd(l, lid0, arg5, ph, x29);
	if ((x33) == (4294967295u32)) {
		return;
	}
	x34 = i4c2ae06c35142095(l, lid0, arg5, ph, x33);
	arg1 = arg1.wrapping_add(((x33.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x33.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x33.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x33.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x35 = x29.wrapping_sub(x34);
	if (((x30) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x30) as u64) || ((0u32) as u64) > ((x30) as u64 + 7))) {
	} else {
		let t1 = iota(x30);
		let t2 = Z2;
		let t3 = ceq_r(t1, t2);
		let t4 = live & t3;
		{
			let mut t5 = splat(if x35 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x35) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t6: R<2>;
				let t7 = bits(&t4);
				let mut t8 = [0u32; 8];
				let mut t9 = t7;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
					t8[j] = if t10 { u32::MAX } else { 0 };
				}
				t6 = regs2(t8);
				t5 = t6;
			}
			let mut t11 = Z2;
			let t12 = t4 & t5;
			let t13 = t4 & !t5;
			{
				let t14 = splat(1u32);
				t11 = bsl_r(t12, t14, t11);
			}
			{
				t11 = bsl_r(t13, t2, t11);
			}
			let t15 = bits(&t4);
			if t15 != 0 {
			    let j = 31 - t15.leading_zeros() as usize;
			    (shared.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t11)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x36 = (shared.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	if x36 {
		return;
	}
	let t16 = ie27c81ffc5e4013b(l, lid0, splat(u32::MAX), t0.as_ptr(), arg1, arg2, 0i32 != 0);
	let t17 = if229e26828adcf7e(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t18 = i8011cc25480912c7(l, lid0, splat(u32::MAX), t17, (t16.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned());
	x39 = if229e26828adcf7e(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t19 = if229e26828adcf7e(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	i6d1c72e83d40b0c2(l, lid0, t16.as_ptr(), x39, t19, x35, x30, x31, shared, shared_x28, arg5);
}

/// `i128_of`.
pub(super) unsafe fn i0caa3a6fe68377b0(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> [[u8; 16]; 8] {
	let [mut x1_0, mut x1_8] = [Z4; 2];
	let mut live = k;
	let mut res: [[u8; 16]; 8] = [[0u8; 16]; 8];
	if !any(&live) { return res; }
	x1_0 = x0;
	x1_8 = sar64(x0, 63i64 as u32);
	let mut t0 = [[0u8; 16]; 8];
	let t1 = words4(x1_0);
	let t2 = words4(x1_8);
	for j in 0..8 { (t0[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t1[8 + j] as u64) << 32 | t1[j] as u64); (t0[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t2[8 + j] as u64) << 32 | t2[j] as u64) as i64); }
	for j in 0..8 { { res[j] = (((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `wv_compare`.
pub(super) unsafe fn i0cb4574049686a9f(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: i64, x2: i64) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if ((x0) == (0u32)) {
		res = x1 == x2;
		return res;
	}
	if ((x0) == (1u32)) {
		res = x1 != x2;
		return res;
	}
	if ((x0) == (2u32)) {
		res = x1 < x2;
		return res;
	}
	if ((x0) == (3u32)) {
		res = x1 <= x2;
		return res;
	}
	if ((x0) == (4u32)) {
		res = x1 > x2;
		return res;
	}
	res = x1 >= x2;
	return res;
}

/// `consolidate_stats_items_n`.
pub(super) unsafe fn i0cdc84dbbd6b87f8(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = ie27c81ffc5e4013b(l, lid0, live, x0, x1, x2, 1i32 != 0);
	let t1 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, (t0.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned());
	x8 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i1284ed023317f823(l, lid0, live, t0.as_ptr(), x8);
		t4 = i3985493897ff55d0(l, lid0, live, t5.as_ptr());
	}
	res = t4;
	return res;
}

/// `merge_rowsout_inner`.
pub(super) unsafe fn i0cef7f894f884beb(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: *const u8 = core::ptr::null();
	let mut x36: u32 = 0;
	let mut live = splat(u32::MAX);
	let t0 = i65583c3ee345b74b(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	x30 = i1cd563c92c82b2cd(l, lid0, arg5, ph, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i4c2ae06c35142095(l, lid0, arg5, ph, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x32 = x28.wrapping_add(x27.wrapping_sub(x31).wrapping_mul(8u32));
	let t1 = iota(x32);
	let t2 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = cge_r(t1, t2);
	let t4 = !t3;
	let mut t5: R<2> = t3;
	if any(&t4) {
		let t6: R<2>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 8];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t8[j] = if t10 { u32::MAX } else { 0 };
			}
			t6 = regs2(t8);
		} else {
			let t11 = ia64281cdbdba3f28(l, lid0, t4, arg5);
			t6 = splat(if t11 { u32::MAX } else { 0 });
		}
		t5 = bsl_r(t4, t6, t5);
	}
	{
		live = live & !t5;
	}
	if any(&live) {
		let t12 = i8b7ca0d1cd88d51d(l, lid0, live, t0.as_ptr(), arg1, arg2, 0i32 != 0);
		let t13 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t12.as_ptr() as *const u8).wrapping_add(204u64 as usize) as *const u8, t15, 208);
		let t17 = ia57580007c500a69(l, lid0, live, t13, t16);
		x35 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t19 = i85c279888c4e1613(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t20 = i5935b28153691759(l, lid0, live, t18, t12.as_ptr() as *const u8, 0u32, t19);
		let t21 = i64061235876550ca(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t22 = clt_r(t1, t21);
		let t23 = live & t22;
		if any(&t23) {
			i89840fdd17db4c9b(l, lid0, t23, t12.as_ptr() as *const u8, 0u32, t17.as_ptr() as *const u8, 0u32, x32);
			i6a60246e55c6eeca(l, lid0, t23, t12.as_ptr() as *const u8, 0u32, t17.as_ptr() as *const u8, 0u32, x32);
		}
		let t24 = if85a690812588ab6(l, lid0, live, t12.as_ptr() as *const u8, 0u32);
		let t25 = ix_on(live, t14);
		let t26 = ld_u32((t24.as_ptr() as *const u8) as *const u8, t25, 216);
		let t27 = if85a690812588ab6(l, lid0, live, t12.as_ptr() as *const u8, 0u32);
		let t28 = ix_on(live, t14);
		let t29 = ld_u32((t27.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t28, 216);
		let t30 = t26 + t29;
		let t31 = i85c279888c4e1613(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t32 = t30 * t31;
		let t33 = clt_r(t1, t32);
		let t34 = live & t33;
		if any(&t34) {
			let t35 = i3bbe83a530e7703e(l, lid0, t34, t12.as_ptr() as *const u8, 0u32, x35);
			i22fa190bc174f6f8(l, lid0, t34, x35, t20.as_ptr() as *const u8, 0u32, t35.as_ptr() as *const u8, 0u32, x32);
		}
		let t36 = ix_on(live, t14);
		let t37 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(184u64 as usize) as *const u8, t36, 208);
		let t38 = ie97465fd132fcc5e(l, lid0, live, t37);
		let t39 = i85c279888c4e1613(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t40 = i33aa8659a4d99d71(l, lid0, live, t39);
		let t41 = t38 * t40;
		let t42 = clt_r(t1, t41);
		let t43 = live & t42;
		if any(&t43) {
			let t44 = i3bbe83a530e7703e(l, lid0, t43, t12.as_ptr() as *const u8, 0u32, x35);
			let t45 = bits(&t43);
			if t45.count_ones() <= 2 {
				let mut t46 = t45;
				while t46 != 0 {
					let j = t46.trailing_zeros() as usize;
					t46 &= t46 - 1;
					let t47: *const u8 = ((t12.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208));
					let t48: *const u8 = ((t44.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(472));
					ib56377f40ef8da28(l, lid0, t47, x35, t48, x32.wrapping_add(j as u32));
				}
			} else {
				i9eb4a1a37772c738(l, lid0, t43, t12.as_ptr() as *const u8, 0u32, x35, t44.as_ptr() as *const u8, 0u32, x32);
			}
		}
	}
}

/// `wave_gate_lowest_inner`.
pub(super) unsafe fn i0d0ab1ba5cd32d24(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: *const u8 = core::ptr::null();
	let mut live = splat(u32::MAX);
	let t0 = i65583c3ee345b74b(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	x30 = i1cd563c92c82b2cd(l, lid0, arg5, ph, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i4c2ae06c35142095(l, lid0, arg5, ph, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x32 = x28.wrapping_add(x27.wrapping_sub(x31).wrapping_mul(8u32));
	let t1 = iota(x32);
	let t2 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = cge_r(t1, t2);
	let t4 = !t3;
	let mut t5: R<2> = t3;
	if any(&t4) {
		let t6: R<2>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 8];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t8[j] = if t10 { u32::MAX } else { 0 };
			}
			t6 = regs2(t8);
		} else {
			let t11 = ia64281cdbdba3f28(l, lid0, t4, arg5);
			t6 = splat(if t11 { u32::MAX } else { 0 });
		}
		t5 = bsl_r(t4, t6, t5);
	}
	{
		live = live & !t5;
	}
	if any(&live) {
		x33 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t12: R<2>;
		if (8u32.wrapping_mul(4u32)) == 4u32 && ((x32.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(448u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
			let t13 = (x33 as *const u8).add((x32.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(448u32) as usize) * 1);
			t12 = R(core::array::from_fn(|r| vld1q_u32((t13 as *const u32).add(4 * r))));
		} else {
			let mut t14 = Z2;
			if ((x32.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(448u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
				let t15 = (x33 as *const u8).add((x32.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(448u32) as usize) * 1);
				let t16 = (8u32.wrapping_mul(4u32) as usize) * 1;
				t14 = ldj_u32(|j| t15.add(j * t16) as *const u8);
			} else {
				let t17: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(448u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))));
				let t18 = ix_on(live, t17);
				t14 = ld_u32(x33 as *const u8, t18, 1);
			}
			t12 = t14;
		}
		let t19 = splat(1u32);
		let t20 = ceq_r(t12, t19);
		let t21 = live & t20;
		if any(&t21) {
			let t22: R<2>;
			if (8u32.wrapping_mul(4u32)) == 4u32 && ((x32.wrapping_mul(8u32).wrapping_add(4u32).wrapping_mul(4u32).wrapping_add(448u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&t21) {
				let t23 = (x33 as *const u8).add((x32.wrapping_mul(8u32).wrapping_add(4u32).wrapping_mul(4u32).wrapping_add(448u32) as usize) * 1);
				t22 = R(core::array::from_fn(|r| vld1q_u32((t23 as *const u32).add(4 * r))));
			} else {
				let mut t24 = Z2;
				if ((x32.wrapping_mul(8u32).wrapping_add(4u32).wrapping_mul(4u32).wrapping_add(448u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&t21) {
					let t25 = (x33 as *const u8).add((x32.wrapping_mul(8u32).wrapping_add(4u32).wrapping_mul(4u32).wrapping_add(448u32) as usize) * 1);
					let t26 = (8u32.wrapping_mul(4u32) as usize) * 1;
					t24 = ldj_u32(|j| t25.add(j * t26) as *const u8);
				} else {
					let t27: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(8u32).wrapping_add(4u32).wrapping_mul(4u32).wrapping_add(448u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))));
					let t28 = ix_on(t21, t27);
					t24 = ld_u32(x33 as *const u8, t28, 1);
				}
				t22 = t24;
			}
			let t29 = splat(4294967295u32);
			let t30 = t29 - t22;
			let t31 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_max(::rerail_ukl_lanes::of_mask::<8>(words2(t21)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(x33.wrapping_add(372usize) as usize), ::rerail_ukl_lanes::of32::<u32, 8>(words2(t30)))));
		}
	}
}

/// `clif_f17_side`.
#[inline(never)]
pub(super) unsafe fn i0d67d11bdd74819b(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<4>, x3: u32, x4: R<2>) -> R<2> {
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12] = [Z2; 8];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x1 + splat64((24u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t1 = lda_u32(t0, live);
	let t2 = splat(8u32.wrapping_mul(x3));
	x5 = t1 + t2;
	let t3 = core::mem::transmute::<[[u32; 8]; 2], R<4>>(::rerail_ukl_lanes::words64(::rerail_ukl_lanes::lib_ukl::clif_t_ld(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(x0)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(x5)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(0u32), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(4u32))));
	x6 = lo(t3);
	let t4 = core::mem::transmute::<[[u32; 8]; 2], R<4>>(::rerail_ukl_lanes::words64(::rerail_ukl_lanes::lib_ukl::clif_t_ld(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(x0)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(x5)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(4u32), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(4u32))));
	x7 = lo(t4);
	x8 = R(core::array::from_fn(|r| vshlq_u32(x4[r], vdupq_n_s32(-10))));
	let t5 = splat(4u32);
	let t6 = t5 * x8;
	let t7 = core::mem::transmute::<[[u32; 8]; 2], R<4>>(::rerail_ukl_lanes::words64(::rerail_ukl_lanes::lib_ukl::clif_t_ld(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(x0)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(x6)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(t6)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(4u32))));
	x9 = lo(t7);
	let t8 = t5 * x8;
	let t9 = t8 + t5;
	let t10 = core::mem::transmute::<[[u32; 8]; 2], R<4>>(::rerail_ukl_lanes::words64(::rerail_ukl_lanes::lib_ukl::clif_t_ld(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(x0)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(x6)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(t9)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(4u32))));
	x10 = lo(t10);
	x11 = x10;
	let mut t11 = live;
	loop {
		let t12 = clt_r(x9, x10);
		t11 = t11 & t12;
		if !any(&t11) { break; }
		let t13 = x9 + x10;
		x12 = R(core::array::from_fn(|r| vshlq_u32(t13[r], vnegq_s32(vdupq_n_s32((1u32 & 31) as i32)))));
		let t14 = splat(8u32);
		let t15 = t14 * x12;
		let t16 = core::mem::transmute::<[[u32; 8]; 2], R<4>>(::rerail_ukl_lanes::words64(::rerail_ukl_lanes::lib_ukl::clif_t_ld(::rerail_ukl_lanes::of_mask::<8>(words2(t11)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(x0)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(x7)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(t15)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(4u32))));
		let t17: R<2> = lo(t16);
		let t18 = clt_r(t17, x4);
		let t19 = t11 & t18;
		{
			let t20 = splat(1u32);
			let t21 = x12 + t20;
			x9 = bsl_r(t19, t21, x9);
		}
		let t22 = t11 & !t18;
		{
			x10 = bsl_r(t22, x12, x10);
		}
	}
	let t23 = clt_r(x9, x11);
	let t24 = live & t23;
	let mut t25: R<2> = t23;
	if any(&t24) {
		let t26 = splat(8u32);
		let t27 = t26 * x9;
		let t28 = core::mem::transmute::<[[u32; 8]; 2], R<4>>(::rerail_ukl_lanes::words64(::rerail_ukl_lanes::lib_ukl::clif_t_ld(::rerail_ukl_lanes::of_mask::<8>(words2(t24)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(x0)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(x7)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(t27)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(4u32))));
		let t29: R<2> = lo(t28);
		let t30 = ceq_r(t29, x4);
		t25 = bsl_r(t24, t30, t25);
	}
	let t31 = live & t25;
	if any(&t31) {
		let t32 = splat(8u32);
		let t33 = t32 * x9;
		let t34 = t33 + t5;
		let t35 = core::mem::transmute::<[[u32; 8]; 2], R<4>>(::rerail_ukl_lanes::words64(::rerail_ukl_lanes::lib_ukl::clif_t_ld(::rerail_ukl_lanes::of_mask::<8>(words2(t31)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(x0)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(x7)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(t34)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(4u32))));
		let t36: R<2> = lo(t35);
		res = bsl_r(t31, t36, res);
		live = live & !t31;
	}
	if any(&live) {
		let t37 = Z2;
		res = bsl_r(live, t37, res);
		live = live & !live;
	}
	res
}

/// `wv_px_first`.
pub(super) unsafe fn i0d6a1372de3724cd(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32, x5: R<2>) -> R<2> {
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x7 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x6 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if x6 <= x3 { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let t2: R<2>;
		let t3 = bits(&t0);
		if t3.count_ones() <= 2 {
			let mut t4 = [0u32; 8];
			let mut t5 = t3;
			while t5 != 0 {
				let j = t5.trailing_zeros() as usize;
				t5 &= t5 - 1;
				let t6 = id0261111f972eda2(l, lid0, splat(u32::MAX), x0, 520u32, x6);
				t4[j] = t6;
			}
			t2 = regs2(t4);
		} else {
			let t7 = id0261111f972eda2(l, lid0, t0, x0, 520u32, x6);
			t2 = splat(t7);
		}
		let t8: R<2>;
		let t9 = bits(&t0);
		if t9.count_ones() <= 2 {
			let t10 = words2(t2);
			let mut t11 = [0u32; 8];
			let mut t12 = t9;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = i62155d9512bf46fa(l, lid0, splat(u32::MAX), x0, t10[j]);
				t11[j] = t13;
			}
			t8 = regs2(t11);
		} else {
			let t14 = splat64(x0 as usize as u64);
			t8 = i3235ebf0dfd9f4aa(l, lid0, t0, t14, t2);
		}
		let t15 = splat(24u32);
		let t16 = t8 + t15;
		let t17 = ix_on(t0, t16);
		x7 = ld_u32(x0 as *const u8, t17, 1);
		x8 = 1u32;
		let mut t18 = t0;
		loop {
			let t19 = splat(x8);
			let t20 = clt_r(t19, x7);
			let mut t21: bool = x6 < x3;
			if !t21 {
				t21 = x8 < x4;
			}
			let t22 = splat(if t21 { u32::MAX } else { 0 });
			let t23 = t20 & t22;
			t18 = t18 & t23;
			if !any(&t18) { break; }
			let t24: R<2>;
			let t25 = bits(&t18);
			if t25.count_ones() <= 2 {
				let mut t26 = [0u32; 8];
				let mut t27 = t25;
				while t27 != 0 {
					let j = t27.trailing_zeros() as usize;
					t27 &= t27 - 1;
					let t28 = ic2b53ac4928f2e10(l, lid0, splat(u32::MAX), x0, x1, x2, x6, x8);
					t26[j] = vgetq_lane_u32::<0>(t28[0]);
				}
				t24 = regs2(t26);
			} else {
				t24 = ic2b53ac4928f2e10(l, lid0, t18, x0, x1, x2, x6, x8);
			}
			let t29 = ceq_r(t24, x5);
			let t30 = t18 & t29;
			{
				let t31 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t30, t31, res);
				live = live & !t30;
			}
			let t32 = t18 & live;
			let t33 = x8;
			x8 = x8.wrapping_add(1u32);
			t18 = t18 & live;
		}
		let t34 = t0 & live;
		let t35 = x6;
		x6 = x6.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t36 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t36, res);
		live = live & !live;
	}
	res
}

/// `ch_loc_col`.
#[inline]
pub(super) unsafe fn i0e1cf35503f2806a(l: &Launch, lid0: u32, k: R<2>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = x0.wrapping_shr(16u32 as u32) & 255u32;
	return res;
}

/// `wv_settled`.
pub(super) unsafe fn i0e289582c36cbcee(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32) -> R<2> {
	let [mut x5, mut x6, mut x7] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0: R<2>;
	if (8u32.wrapping_mul(4u32)) == 4u32 && ((x2.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32).wrapping_add(448u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
		let t1 = (x1 as *const u8).add((x2.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32).wrapping_add(448u32) as usize) * 1);
		t0 = R(core::array::from_fn(|r| vld1q_u32((t1 as *const u32).add(4 * r))));
	} else {
		let mut t2 = Z2;
		if ((x2.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32).wrapping_add(448u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
			let t3 = (x1 as *const u8).add((x2.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32).wrapping_add(448u32) as usize) * 1);
			let t4 = (8u32.wrapping_mul(4u32) as usize) * 1;
			t2 = ldj_u32(|j| t3.add(j * t4) as *const u8);
		} else {
			let t5: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32).wrapping_add(448u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))));
			let t6 = ix_on(live, t5);
			t2 = ld_u32(x1 as *const u8, t6, 1);
		}
		t0 = t2;
	}
	let t7 = splat64(x0 as usize as u64);
	x5 = iac98e9ce7091c25a(l, lid0, live, t7, t0, 4u32);
	let t8: R<2>;
	if (8u32.wrapping_mul(4u32)) == 4u32 && ((x2.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(448u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
		let t9 = (x1 as *const u8).add((x2.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(448u32) as usize) * 1);
		t8 = R(core::array::from_fn(|r| vld1q_u32((t9 as *const u32).add(4 * r))));
	} else {
		let mut t10 = Z2;
		if ((x2.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(448u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
			let t11 = (x1 as *const u8).add((x2.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(448u32) as usize) * 1);
			let t12 = (8u32.wrapping_mul(4u32) as usize) * 1;
			t10 = ldj_u32(|j| t11.add(j * t12) as *const u8);
		} else {
			let t13: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(448u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))));
			let t14 = ix_on(live, t13);
			t10 = ld_u32(x1 as *const u8, t14, 1);
		}
		t8 = t10;
	}
	x6 = t8;
	let t15 = splat(4294967295u32);
	let t16 = ceq_r(x5, t15);
	let t17: R<2> = R(core::array::from_fn(|r| vshlq_u32(x5[r], vdupq_n_s32(-3))));
	let t18 = splat(x3);
	let t19 = cne_r(t17, t18);
	let t20 = t16 | t19;
	let t21 = live & t20;
	{
		res = bsl_r(t21, t15, res);
		live = live & !t21;
	}
	if any(&live) {
		let t22: R<2>;
		if ((x4) == (4u32)) {
			let t23 = splat(5u32);
			let t24 = ceq_r(x6, t23);
			let t25 = splat(6u32);
			let t26 = ceq_r(x6, t25);
			let t27 = t24 | t26;
			t22 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t27[r])));
		} else {
			let t28 = Z2;
			let t29 = ceq_r(x6, t28);
			let t30: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x4 == 3u32 { u32::MAX } else { 0 }), t29[r])));
			let t31: R<2>;
			if (8u32.wrapping_mul(4u32)) == 4u32 && ((x2.wrapping_mul(8u32).wrapping_add(2u32).wrapping_mul(4u32).wrapping_add(448u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
				let t32 = (x1 as *const u8).add((x2.wrapping_mul(8u32).wrapping_add(2u32).wrapping_mul(4u32).wrapping_add(448u32) as usize) * 1);
				t31 = R(core::array::from_fn(|r| vld1q_u32((t32 as *const u32).add(4 * r))));
			} else {
				let mut t33 = Z2;
				if ((x2.wrapping_mul(8u32).wrapping_add(2u32).wrapping_mul(4u32).wrapping_add(448u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
					let t34 = (x1 as *const u8).add((x2.wrapping_mul(8u32).wrapping_add(2u32).wrapping_mul(4u32).wrapping_add(448u32) as usize) * 1);
					let t35 = (8u32.wrapping_mul(4u32) as usize) * 1;
					t33 = ldj_u32(|j| t34.add(j * t35) as *const u8);
				} else {
					let t36: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(8u32).wrapping_add(2u32).wrapping_mul(4u32).wrapping_add(448u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))));
					let t37 = ix_on(live, t36);
					t33 = ld_u32(x1 as *const u8, t37, 1);
				}
				t31 = t33;
			}
			let t38 = ceq_r(t31, t28);
			let t39 = t30 & t38;
			t22 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t39[r])));
		}
		x7 = tst_r(t22, t22);
		let mut t40 = Z2;
		let t41 = live & x7;
		let t42 = live & !x7;
		{
			let t43: R<2> = R(core::array::from_fn(|r| vandq_u32(x5[r], vdupq_n_u32(7u32))));
			t40 = bsl_r(t41, t43, t40);
		}
		{
			t40 = bsl_r(t42, t15, t40);
		}
		res = bsl_r(live, t40, res);
		live = live & !live;
	}
	res
}

/// `k0_nodes`.
#[inline]
pub(super) unsafe fn i0e2a4e2fc3b6ec5a(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	let t0: u32 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x2).wrapping_add(2u32))) as u64) as usize) as *const u64).read_unaligned() as u32;
	let t1 = if229e26828adcf7e(l, lid0, splat(u32::MAX), x0, t0);
	let t2: *const u8 = t1.wrapping_add((x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x2).wrapping_add(6u32))) as u64) as usize) as *const u64).read_unaligned() as usize);
	res = i020a41f1fc91f3cf(l, lid0, splat(u32::MAX), t2, 24u64);
	return res;
}

/// `merge_place_items_inner`.
pub(super) unsafe fn i0e3835476300cc71(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z2;
	let mut live = splat(u32::MAX);
	let t0 = i65583c3ee345b74b(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t1 = iota(gid0);
		let t2 = Z2;
		let t3 = cne_r(t1, t2);
		let t4 = live & t3;
		{
			live = live & !t4;
		}
		if any(&live) {
			if ((ph.k) == (0u32)) {
				let t5 = bits(&live);
				let mut t6 = t5;
				while t6 != 0 {
					let j = t6.trailing_zeros() as usize;
					t6 &= t6 - 1;
					i7d8a7bb2f68accfe(l, lid0, t0.as_ptr());
				}
			}
			x29 = 0u32;
			loop {
				if !(x29 < ph.w) { break; }
				x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t8: R<2>;
					let t9 = bits(&live);
					let mut t10 = [0u32; 8];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x31);
						t10[j] = if t12 { u32::MAX } else { 0 };
					}
					t8 = regs2(t10);
					t7 = !t8;
				}
				x32 = t7;
				let t13 = x32 & live;
				if any(&t13) {
					(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t14 = Z2;
				let t15 = live & x32;
				let t16 = live & !x32;
				if any(&t15) {
					let t17: R<2>;
					let t18 = bits(&t15);
					if t18.count_ones() <= 2 {
						let mut t19 = [0u32; 8];
						let mut t20 = t18;
						while t20 != 0 {
							let j = t20.trailing_zeros() as usize;
							t20 &= t20 - 1;
							let t21: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t23: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t25 = i9d2aabe21dcfac72(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = regs2(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = i9d2aabe21dcfac72(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
						t17 = splat(t30);
					}
					t14 = bsl_r(t15, t17, t14);
				}
				{
					t14 = bsl_r(t16, t2, t14);
				}
				let t31 = bits(&live);
				let t32 = words2(t14);
				let mut t33 = t31;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					i1f8468974e8540cf(l, lid0, x30, ph, t32[j]);
				}
				let t34 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t35 = bits(&live);
			let mut t36 = t35;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				ifa39a623ee81741a(l, lid0, meter, ph);
			}
		}
	}
}

/// `src_rank`.
pub(super) unsafe fn i0e803e4e02e5bcfa(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: u32) -> R<2> {
	let [mut x3, mut x4, mut x5, mut x6] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	let t0 = iota(x2);
	let t1 = splat(!63u32);
	x3 = t0 & t1;
	let t2 = splat(64u32);
	let t3 = x3 + t2;
	let t4 = clt_r(t3, x1);
	let mut t5 = Z2;
	let t6 = live & t4;
	let t7 = live & !t4;
	{
		let t8 = x3 + t2;
		t5 = bsl_r(t6, t8, t5);
	}
	{
		t5 = bsl_r(t7, x1, t5);
	}
	x4 = t5;
	x5 = x3;
	x6 = x3;
	let mut t9 = live;
	loop {
		let t10 = clt_r(x6, x4);
		t9 = t9 & t10;
		if !any(&t9) { break; }
		let t11 = cne_r(x6, t0);
		let t12 = t9 & t11;
		let mut t13: R<2> = t11;
		if any(&t12) {
			let t14 = i55781b8175661c74(l, lid0, t12, x0b, x0i, x6, t0);
			t13 = bsl_r(t12, t14, t13);
		}
		let mut t15 = Z2;
		let t16 = t9 & t13;
		let t17 = t9 & !t13;
		{
			let t18 = splat(1u32);
			t15 = bsl_r(t16, t18, t15);
		}
		{
			let t19 = Z2;
			t15 = bsl_r(t17, t19, t15);
		}
		let t20 = x5 + t15;
		x5 = bsl_r(t9, t20, x5);
		let t21 = t9 & live;
		let t22 = splat(1u32);
		let t23 = x6 + t22;
		let t24 = x6;
		x6 = t23;
	}
	res = x5;
	return res;
}

/// `ch_view_of`.
pub(super) unsafe fn i0eb8d705886288cd(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: i64, x2: u32) -> u32 {
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x3 = 0u32;
	't0: loop {
		if !(x3 < 7u32) { break; }
		let t1 = i2d811dd0d40d6ed8(l, lid0, live, x0, x3);
		let mut t2: bool = t1 != 0i64;
		if t2 {
			let t3 = i2d811dd0d40d6ed8(l, lid0, live, x0, x3);
			t2 = t3 == x1;
		}
		let mut t4: bool = t2;
		if t4 {
			let t5 = i513bcf6c9d7ca284(l, lid0, live, x3);
			t4 = t5 == x2;
		}
		if t4 {
			res = x3;
			return res;
		}
		let t6 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	res = 4294967295u32;
	return res;
}

