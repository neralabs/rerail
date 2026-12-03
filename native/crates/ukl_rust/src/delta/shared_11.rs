//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `text_next`.
pub(super) unsafe fn i8a8aea47fe3e60f1(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32) -> R<2> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x1b as *const u8, t1, 40);
	let t3 = iota(x0i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t4, 40);
	let t6 = cge_r(t2, t5);
	let t7 = live & t6;
	{
		let t8 = Z2;
		res = bsl_r(t7, t8, res);
		live = live & !t7;
	}
	if any(&live) {
		let t9 = ix_on(live, t3);
		let t10 = ld_u64(x0b as *const u8, t9, 40);
		let t11 = ix_on(live, t0);
		let t12 = ld_u32(x1b as *const u8, t11, 40);
		let t13 = t12;
		let t14 = splat(1u32);
		let t15 = t12 + t14;
		let t16 = words2(t0);
		stj_u32(live, t15, |j| (x1b as *mut u8).add(t16[j] as usize * 40));
		let t17: R<2> = lo(t13);
		let t18 = t10 + cat_w(t17, Z2);
		x3 = lda_u8(t18, live);
		let t19 = ix_on(live, t3);
		let t20 = ld_u8(x0b.wrapping_add(16u64 as usize) as *const u8, t19, 40);
		let t21: R<2> = R(core::array::from_fn(|r| vceqzq_u32(t20[r])));
		let t22 = splat(92u32);
		let t23 = cne_r(x3, t22);
		let t24 = t21 | t23;
		let t25 = live & t24;
		if any(&t25) {
			let t26 = splat(128u32);
			let t27 = clt_r(x3, t26);
			let mut t28 = Z2;
			let t29 = t25 & t27;
			let t30 = t25 & !t27;
			{
				t28 = bsl_r(t29, t14, t28);
			}
			{
				let t31 = splat(224u32);
				let t32 = clt_r(x3, t31);
				let mut t33 = Z2;
				let t34 = t30 & t32;
				let t35 = t30 & !t32;
				{
					let t36 = splat(2u32);
					t33 = bsl_r(t34, t36, t33);
				}
				{
					let t37 = splat(240u32);
					let t38 = clt_r(x3, t37);
					let mut t39 = Z2;
					let t40 = t35 & t38;
					let t41 = t35 & !t38;
					{
						let t42 = splat(3u32);
						t39 = bsl_r(t40, t42, t39);
					}
					{
						let t43 = splat(4u32);
						t39 = bsl_r(t41, t43, t39);
					}
					t33 = bsl_r(t35, t39, t33);
				}
				t28 = bsl_r(t30, t33, t28);
			}
			x4 = t28;
			let t44 = iota(x2i);
			let t45 = words2(t44);
			stj_u32(t25, x3, |j| (x2b as *mut u8).add(t45[j] as usize * 40));
			x5 = 1u32;
			let mut t46 = t25;
			loop {
				let t47 = splat(x5);
				let t48 = clt_r(t47, x4);
				let t49 = ix_on(t46, t0);
				let t50 = ld_u32(x1b as *const u8, t49, 40);
				let t51 = ix_on(t46, t3);
				let t52 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t51, 40);
				let t53 = clt_r(t50, t52);
				let t54 = t48 & t53;
				t46 = t46 & t54;
				if !any(&t46) { break; }
				let t55 = ix_on(t46, t44);
				let t56 = ld_u32(x2b as *const u8, t55, 40);
				let t57 = ix_on(t46, t3);
				let t58 = ld_u64(x0b as *const u8, t57, 40);
				let t59 = ix_on(t46, t0);
				let t60 = ld_u32(x1b as *const u8, t59, 40);
				let t61 = t60;
				let t62 = t60 + t14;
				let t63 = words2(t0);
				stj_u32(t46, t62, |j| (x1b as *mut u8).add(t63[j] as usize * 40));
				let t64: R<2> = lo(t61);
				let t65 = t58 + cat_w(t64, Z2);
				let t66 = lda_u8(t65, t46);
				let t67: R<2> = R(core::array::from_fn(|r| vshlq_u32(t66[r], vdupq_n_s32((8u32.wrapping_mul(x5) & 31) as i32))));
				let t68 = t56 | t67;
				let t69 = words2(t44);
				stj_u32(t46, t68, |j| (x2b as *mut u8).add(t69[j] as usize * 40));
				let t70 = t46 & live;
				let t71 = x5;
				x5 = x5.wrapping_add(1u32);
			}
			res = bsl_r(t25, x4, res);
			live = live & !t25;
		}
		if any(&live) {
			let t72 = ix_on(live, t0);
			let t73 = ld_u32(x1b as *const u8, t72, 40);
			let t74 = ix_on(live, t3);
			let t75 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t74, 40);
			let t76 = cge_r(t73, t75);
			let t77 = live & t76;
			if any(&t77) {
				let t78: R<2>;
				let t79 = bits(&t77);
				if t79.count_ones() <= 2 {
					let mut t80 = [0u32; 8];
					let mut t81 = t79;
					while t81 != 0 {
						let j = t81.trailing_zeros() as usize;
						t81 &= t81 - 1;
						let t82 = iea4ea46c36fcc1b9(l, lid0, splat(u32::MAX), 92u32, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(40)));
						t80[j] = t82;
					}
					t78 = regs2(t80);
				} else {
					t78 = idba3517b20a6818b(l, lid0, t77, t22, x2b, x2i);
				}
				res = bsl_r(t77, t78, res);
				live = live & !t77;
			}
			if any(&live) {
				let t83 = ix_on(live, t3);
				let t84 = ld_u64(x0b as *const u8, t83, 40);
				let t85 = ix_on(live, t0);
				let t86 = ld_u32(x1b as *const u8, t85, 40);
				let t87 = t86;
				let t88 = t86 + t14;
				let t89 = words2(t0);
				stj_u32(live, t88, |j| (x1b as *mut u8).add(t89[j] as usize * 40));
				let t90: R<2> = lo(t87);
				let t91 = t84 + cat_w(t90, Z2);
				x6 = lda_u8(t91, live);
				let t92 = R([vdupq_n_u32(6), vdupq_n_u32(6)]);
				let t93: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(117u32)), vdupq_n_u32(5), t92[r])));
				let t94: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(114u32)), vdupq_n_u32(4), t93[r])));
				let t95: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(116u32)), vdupq_n_u32(3), t94[r])));
				let t96: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(110u32)), vdupq_n_u32(2), t95[r])));
				let t97: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(92u32)), vdupq_n_u32(1), t96[r])));
				let t98: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(34u32)), Z, t97[r])));
				let t99 = t98;
				't100: {
					let t101: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t99[r], Z))));
					if any(&t101) {
						let t102: R<2>;
						let t103 = bits(&t101);
						if t103.count_ones() <= 2 {
							let mut t104 = [0u32; 8];
							let mut t105 = t103;
							while t105 != 0 {
								let j = t105.trailing_zeros() as usize;
								t105 &= t105 - 1;
								let t106 = iea4ea46c36fcc1b9(l, lid0, splat(u32::MAX), 34u32, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(40)));
								t104[j] = t106;
							}
							t102 = regs2(t104);
						} else {
							let t107 = splat(34u32);
							t102 = idba3517b20a6818b(l, lid0, t101, t107, x2b, x2i);
						}
						res = bsl_r(t101, t102, res);
						live = live & !t101;
					}
					let t108: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t99[r], vdupq_n_u32(1)))));
					if any(&t108) {
						let t109: R<2>;
						let t110 = bits(&t108);
						if t110.count_ones() <= 2 {
							let mut t111 = [0u32; 8];
							let mut t112 = t110;
							while t112 != 0 {
								let j = t112.trailing_zeros() as usize;
								t112 &= t112 - 1;
								let t113 = iea4ea46c36fcc1b9(l, lid0, splat(u32::MAX), 92u32, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(40)));
								t111[j] = t113;
							}
							t109 = regs2(t111);
						} else {
							t109 = idba3517b20a6818b(l, lid0, t108, t22, x2b, x2i);
						}
						res = bsl_r(t108, t109, res);
						live = live & !t108;
					}
					let t114: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t99[r], vdupq_n_u32(2)))));
					if any(&t114) {
						let t115: R<2>;
						let t116 = bits(&t114);
						if t116.count_ones() <= 2 {
							let mut t117 = [0u32; 8];
							let mut t118 = t116;
							while t118 != 0 {
								let j = t118.trailing_zeros() as usize;
								t118 &= t118 - 1;
								let t119 = iea4ea46c36fcc1b9(l, lid0, splat(u32::MAX), 10u32, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(40)));
								t117[j] = t119;
							}
							t115 = regs2(t117);
						} else {
							let t120 = splat(10u32);
							t115 = idba3517b20a6818b(l, lid0, t114, t120, x2b, x2i);
						}
						res = bsl_r(t114, t115, res);
						live = live & !t114;
					}
					let t121: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t99[r], vdupq_n_u32(3)))));
					if any(&t121) {
						let t122: R<2>;
						let t123 = bits(&t121);
						if t123.count_ones() <= 2 {
							let mut t124 = [0u32; 8];
							let mut t125 = t123;
							while t125 != 0 {
								let j = t125.trailing_zeros() as usize;
								t125 &= t125 - 1;
								let t126 = iea4ea46c36fcc1b9(l, lid0, splat(u32::MAX), 9u32, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(40)));
								t124[j] = t126;
							}
							t122 = regs2(t124);
						} else {
							let t127 = splat(9u32);
							t122 = idba3517b20a6818b(l, lid0, t121, t127, x2b, x2i);
						}
						res = bsl_r(t121, t122, res);
						live = live & !t121;
					}
					let t128: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t99[r], vdupq_n_u32(4)))));
					if any(&t128) {
						let t129: R<2>;
						let t130 = bits(&t128);
						if t130.count_ones() <= 2 {
							let mut t131 = [0u32; 8];
							let mut t132 = t130;
							while t132 != 0 {
								let j = t132.trailing_zeros() as usize;
								t132 &= t132 - 1;
								let t133 = iea4ea46c36fcc1b9(l, lid0, splat(u32::MAX), 13u32, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(40)));
								t131[j] = t133;
							}
							t129 = regs2(t131);
						} else {
							let t134 = splat(13u32);
							t129 = idba3517b20a6818b(l, lid0, t128, t134, x2b, x2i);
						}
						res = bsl_r(t128, t129, res);
						live = live & !t128;
					}
					let t135: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t99[r], vdupq_n_u32(5)))));
					if any(&t135) {
						let t136: R<2>;
						let t137 = bits(&t135);
						if t137.count_ones() <= 2 {
							let mut t138 = [0u32; 8];
							let mut t139 = t137;
							while t139 != 0 {
								let j = t139.trailing_zeros() as usize;
								t139 &= t139 - 1;
								let t140 = iae8ca85df2089e96(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(40)), (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(40)));
								t138[j] = t140;
							}
							t136 = regs2(t138);
						} else {
							t136 = i2e43a9dac12849f1(l, lid0, t135, x0b, x0i, x1b, x1i);
						}
						x7 = bsl_r(t135, t136, x7);
						let t141 = splat(4294967295u32);
						let t142 = ceq_r(x7, t141);
						let mut t143 = Z2;
						let t144 = t135 & t142;
						let t145 = t135 & !t142;
						{
							t143 = bsl_r(t144, t141, t143);
						}
						if any(&t145) {
							let t146: R<2>;
							let t147 = bits(&t145);
							if t147.count_ones() <= 2 {
								let t148 = words2(x7);
								let mut t149 = [0u32; 8];
								let mut t150 = t147;
								while t150 != 0 {
									let j = t150.trailing_zeros() as usize;
									t150 &= t150 - 1;
									let t151 = iea4ea46c36fcc1b9(l, lid0, splat(u32::MAX), t148[j], (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(40)));
									t149[j] = t151;
								}
								t146 = regs2(t149);
							} else {
								t146 = idba3517b20a6818b(l, lid0, t145, x7, x2b, x2i);
							}
							t143 = bsl_r(t145, t146, t143);
						}
						res = bsl_r(t135, t143, res);
						live = live & !t135;
					}
					let t152: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t99[r], vdupq_n_u32(6)))));
					if any(&t152) {
						let t153 = ix_on(t152, t0);
						let t154 = ld_u32(x1b as *const u8, t153, 40);
						let t155 = t154;
						let t156 = t154 - t14;
						let t157 = words2(t0);
						stj_u32(t152, t156, |j| (x1b as *mut u8).add(t157[j] as usize * 40));
						let t158: R<2>;
						let t159 = bits(&t152);
						if t159.count_ones() <= 2 {
							let mut t160 = [0u32; 8];
							let mut t161 = t159;
							while t161 != 0 {
								let j = t161.trailing_zeros() as usize;
								t161 &= t161 - 1;
								let t162 = iea4ea46c36fcc1b9(l, lid0, splat(u32::MAX), 92u32, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(40)));
								t160[j] = t162;
							}
							t158 = regs2(t160);
						} else {
							t158 = idba3517b20a6818b(l, lid0, t152, t22, x2b, x2i);
						}
						res = bsl_r(t152, t158, res);
						live = live & !t152;
					}
				}
			}
		}
	}
	res
}

/// `layer_kills`.
pub(super) unsafe fn i8ad45c9d5be79686(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2: R<2>) -> R<2> {
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z2; 6];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i403ce67485b071ad(l, lid0, live, x0b, x0i, x1);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x3, t0);
	let t2 = live & t1;
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4 = iota(x0i);
		let t5 = ix_on(live, t4);
		let t6 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t5, 64);
		let t7: R<2>;
		let t8 = bits(&live);
		if t8.count_ones() <= 2 {
			let t9 = words4(t6);
			let mut t10 = [0u32; 8];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i155e2e3d3c310fd2(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8);
				t10[j] = t12;
			}
			t7 = regs2(t10);
		} else {
			t7 = ied1a1717c6a5b3c8(l, lid0, live, t6);
		}
		let t13 = ix_on(live, t4);
		let t14 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t13, 64);
		let t15: R<4>;
		let t16 = bits(&live);
		if t16.count_ones() <= 2 {
			let t17 = words4(t14);
			let t18 = words2(x3);
			let mut t19 = [0u32; 16];
			let mut t20 = t16;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = i437f47d9818a894f(l, lid0, splat(u32::MAX), ((t17[8 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8, t18[j], 5u32);
				let t22: u64 = t21 as u64;
				t19[j] = t22 as u32;
				t19[8 + j] = (t22 >> 32) as u32;
			}
			t15 = regs4(t19);
		} else {
			let t23 = splat(5u32);
			t15 = i70f3ea17705bc53e(l, lid0, live, t14, x3, t23);
		}
		let t24: R<2> = lo(t15);
		x4 = t7 + t24;
		let t25 = ix_on(live, t4);
		let t26 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t25, 64);
		let t27: R<4>;
		let t28 = bits(&live);
		if t28.count_ones() <= 2 {
			let t29 = words4(t26);
			let t30 = words2(x3);
			let mut t31 = [0u32; 16];
			let mut t32 = t28;
			while t32 != 0 {
				let j = t32.trailing_zeros() as usize;
				t32 &= t32 - 1;
				let t33 = i437f47d9818a894f(l, lid0, splat(u32::MAX), ((t29[8 + j] as u64) << 32 | t29[j] as u64) as usize as *const u8, t30[j], 3u32);
				let t34: u64 = t33 as u64;
				t31[j] = t34 as u32;
				t31[8 + j] = (t34 >> 32) as u32;
			}
			t27 = regs4(t31);
		} else {
			let t35 = splat(3u32);
			t27 = i70f3ea17705bc53e(l, lid0, live, t26, x3, t35);
		}
		x5 = lo(t27);
		x6 = x4;
		x7 = x4 + x5;
		let mut t36 = live;
		loop {
			let t37 = clt_r(x6, x7);
			t36 = t36 & t37;
			if !any(&t36) { break; }
			let t38 = x6 + x7;
			x8 = R(core::array::from_fn(|r| vshlq_u32(t38[r], vdupq_n_s32(-1))));
			let t39 = ix_on(t36, t4);
			let t40 = ld_u64(x0b.wrapping_add(56u64 as usize) as *const u8, t39, 64);
			i1138100ff4ca0f4d(l, lid0, t36, t40, 1u32);
			let t41 = ix_on(t36, t4);
			let t42 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t41, 64);
			let t43: R<4>;
			let t44 = bits(&t36);
			if t44.count_ones() <= 2 {
				let t45 = words4(t42);
				let t46 = words2(x8);
				let mut t47 = [0u32; 16];
				let mut t48 = t44;
				while t48 != 0 {
					let j = t48.trailing_zeros() as usize;
					t48 &= t48 - 1;
					let t49 = i437f47d9818a894f(l, lid0, splat(u32::MAX), ((t45[8 + j] as u64) << 32 | t45[j] as u64) as usize as *const u8, t46[j], 1u32);
					let t50: u64 = t49 as u64;
					t47[j] = t50 as u32;
					t47[8 + j] = (t50 >> 32) as u32;
				}
				t43 = regs4(t47);
			} else {
				let t51 = splat(1u32);
				t43 = i70f3ea17705bc53e(l, lid0, t36, t42, x8, t51);
			}
			let t52: R<2> = lo(t43);
			let t53 = clt_r(t52, x2);
			let t54 = t36 & t53;
			{
				let t55 = splat(1u32);
				let t56 = x8 + t55;
				x6 = bsl_r(t54, t56, x6);
			}
			let t57 = t36 & !t53;
			{
				x7 = bsl_r(t57, x8, x7);
			}
		}
		let t58 = x4 + x5;
		let t59 = clt_r(x6, t58);
		let t60 = live & t59;
		let mut t61: R<2> = t59;
		if any(&t60) {
			let t62 = ix_on(t60, t4);
			let t63 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t62, 64);
			let t64: R<4>;
			let t65 = bits(&t60);
			if t65.count_ones() <= 2 {
				let t66 = words4(t63);
				let t67 = words2(x6);
				let mut t68 = [0u32; 16];
				let mut t69 = t65;
				while t69 != 0 {
					let j = t69.trailing_zeros() as usize;
					t69 &= t69 - 1;
					let t70 = i437f47d9818a894f(l, lid0, splat(u32::MAX), ((t66[8 + j] as u64) << 32 | t66[j] as u64) as usize as *const u8, t67[j], 1u32);
					let t71: u64 = t70 as u64;
					t68[j] = t71 as u32;
					t68[8 + j] = (t71 >> 32) as u32;
				}
				t64 = regs4(t68);
			} else {
				let t72 = splat(1u32);
				t64 = i70f3ea17705bc53e(l, lid0, t60, t63, x6, t72);
			}
			let t73: R<2> = lo(t64);
			let t74 = ceq_r(t73, x2);
			t61 = bsl_r(t60, t74, t61);
		}
		res = bsl_r(live, t61, res);
		live = live & !live;
	}
	res
}

/// `sk_unzigzag`.
#[inline]
pub(super) unsafe fn i8b094cc3a77ea835(l: &Launch, lid0: u32, x0: u64) -> i64 {
	let mut live = splat(u32::MAX);
	let mut res: i64 = 0;
	res = (x0.wrapping_shr(1u64 as u32) as i64) ^ ((x0 & 1u64) as i64).wrapping_neg();
	return res;
}

/// `cache_hash`.
pub(super) unsafe fn i8b0e142c3b13ecea(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: u32, x2: *const u8) -> u32 {
	let mut x3: u64 = 0;
	let mut x4: u32 = 0;
	let mut x5: u64 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = 0u64;
	x4 = 0u32;
	loop {
		if !(x4 < x1) { break; }
		x3 = x3 | ((x2.wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl((16u32.wrapping_mul(x4) as u64) as u32);
		let t0 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	x5 = ((x0 as u64) ^ (x1 as u64).wrapping_shl(40u64 as u32)).wrapping_mul(11400714819323198485u64);
	x5 = x5 ^ x3.wrapping_mul(14029467366897019727u64);
	x5 = x5 ^ x5.wrapping_shr(29u64 as u32);
	res = x5.wrapping_shr(32u64 as u32) as u32;
	return res;
}

/// `sk_rho`.
pub(super) unsafe fn i8b3aaeb0fcce181b(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut x2 = Z2;
	let mut x1 = Z4;
	let mut live = k;
	let mut res = Z2;
	let t0 = shl64(x0, 8u64 as u32);
	x1 = t0 | splat64(128u64);
	x2 = Z2;
	let mut t1 = live;
	loop {
		let t2 = x1 & splat64(9223372036854775808u64);
		let t3 = eq64(t2, splat64(0u64));
		t1 = t1 & t3;
		if !any(&t1) { break; }
		let t4 = bits(&t1);
		if t4.count_ones() <= 2 {
			let mut t5 = t4;
			while t5 != 0 {
				let j = t5.trailing_zeros() as usize;
				t5 &= t5 - 1;
				let t6 = words4(x1);
				let mut x1_j: u64 = (t6[8 + j] as u64) << 32 | t6[j] as u64;
				let t7 = words2(x2);
				let mut x2_j: u32 = t7[j];
				loop {
					if !((x1_j & 9223372036854775808u64) == 0u64) { break; }
					x1_j = x1_j.wrapping_shl(1u64 as u32);
					let t8 = x2_j;
					x2_j = x2_j.wrapping_add(1u32);
				}
				let mut t9 = words4(x1);
				t9[j] = x1_j as u32;
				t9[8 + j] = (x1_j as u64 >> 32) as u32;
				x1 = regs4(t9);
				let mut t10 = words2(x2);
				t10[j] = x2_j as u32;
				x2 = regs2(t10);
			}
			break;
		}
		x1 = shl64(x1, 1u64 as u32);
		let t11 = x2;
		x2 = x2 - t1;
	}
	let t12 = splat(1u32);
	res = x2 + t12;
	return res;
}

/// `clif_f16_end_of`.
#[inline]
pub(super) unsafe fn i8b47cf644475fbb4(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<4>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i7bb3c8e2cad34dbd(l, lid0, live, x0, x1, x2, x3);
	res = idb5daa518df514c4(l, lid0, live, x0, x1, x2, x3, t0);
	return res;
}

/// `k_arity`.
pub(super) unsafe fn i8b682643190d5eea(l: &Launch, lid0: u32, k: R<2>, x0: u32) -> u32 {
	let mut x1 = [0u8; 32];
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	if any(&live) { core::ptr::write_bytes((x1.as_mut_ptr() as *const u8) as *mut u8, 0, 32); }
	((x1.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(3u32);
	((x1.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u32).write_unaligned(6u32);
	((x1.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u32).write_unaligned(6u32);
	((x1.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u32).write_unaligned(3u32);
	((x1.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u32).write_unaligned(3u32);
	((x1.as_mut_ptr() as *const u8).wrapping_add(20) as *mut u32).write_unaligned(3u32);
	((x1.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u32).write_unaligned(2u32);
	((x1.as_mut_ptr() as *const u8).wrapping_add(28) as *mut u32).write_unaligned(2u32);
	res = ((x1.as_mut_ptr() as *const u8).wrapping_add((x0 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `k0_pass_docs_items_n`.
#[inline]
pub(super) unsafe fn i8b94fa1278116824(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = i37de4d65f9a48ba9(l, lid0, live, x0, x2);
	res = i6416d751ff0676a5(l, lid0, live, t0);
	return res;
}

/// `clif_f16_size`.
pub(super) unsafe fn i8b9fbeadca8e991c(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> u32 {
	let mut x4: u64 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x4 = iafa1a62fb97fe48c(l, lid0, live, x0, x1, x2, x3);
	let t0: u32;
	if ((((x4) & (1u64))) != (0u64)) {
		t0 = 1u32;
	} else {
		t0 = ::rerail_ukl_lanes::lib_ukl::ukl_max::<u32, _, _, _, 8>(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(x4.wrapping_shr(1u64 as u32) as u32), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(1u32)).0;
	}
	res = t0;
	return res;
}

/// `merge_segments_items_inner`.
pub(super) unsafe fn i8ba0fa78d5c6914d(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z2;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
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
			x29 = 0u32;
			loop {
				if !(x29 < ph.w) { break; }
				x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t5 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t6: R<2>;
					let t7 = bits(&live);
					let mut t8 = [0u32; 8];
					let mut t9 = t7;
					while t9 != 0 {
						let j = t9.trailing_zeros() as usize;
						t9 &= t9 - 1;
						let t10 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x31);
						t8[j] = if t10 { u32::MAX } else { 0 };
					}
					t6 = regs2(t8);
					t5 = !t6;
				}
				x32 = t5;
				let t11 = x32 & live;
				if any(&t11) {
					(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t12 = Z2;
				let t13 = live & x32;
				let t14 = live & !x32;
				if any(&t13) {
					let t15: R<2>;
					let t16 = bits(&t13);
					if t16.count_ones() <= 2 {
						let mut t17 = [0u32; 8];
						let mut t18 = t16;
						while t18 != 0 {
							let j = t18.trailing_zeros() as usize;
							t18 &= t18 - 1;
							let t19: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t20: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t21: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23 = id33b96453fd301f3(l, lid0, splat(u32::MAX), t0.as_ptr(), t19, t20, ph, t21, t22);
							t17[j] = t23;
						}
						t15 = regs2(t17);
					} else {
						let t24: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t25: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t26: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28 = id33b96453fd301f3(l, lid0, t13, t0.as_ptr(), t24, t25, ph, t26, t27);
						t15 = splat(t28);
					}
					t12 = bsl_r(t13, t15, t12);
				}
				{
					t12 = bsl_r(t14, t2, t12);
				}
				let t29 = bits(&live);
				let t30 = words2(t12);
				let mut t31 = t29;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					i1f8468974e8540cf(l, lid0, x30, ph, t30[j]);
				}
				let t32 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t33 = bits(&live);
			let mut t34 = t33;
			while t34 != 0 {
				let j = t34.trailing_zeros() as usize;
				t34 &= t34 - 1;
				i490d8598aff55b18(l, lid0, meter, ph);
			}
		}
	}
}

/// `consolidate_xpasses_more`.
pub(super) unsafe fn i8bb16be4a956909e(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> bool {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: bool = false;
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	let t0 = i4f1a74bb36d43f37(l, lid0, splat(u32::MAX), x0, x1, x2, 1i32 != 0);
	let t1 = if229e26828adcf7e(l, lid0, splat(u32::MAX), x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = ia6023b791ea6df9c(l, lid0, splat(u32::MAX), t1, (t0.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned());
	x8 = if229e26828adcf7e(l, lid0, splat(u32::MAX), x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i736016fbe3cc6873(l, lid0, splat(u32::MAX), t2.as_ptr());
	if t3 {
		res = 0i32 != 0;
		return res;
	}
	let t4 = i09079509f58307b1(l, lid0, splat(u32::MAX), t2.as_ptr());
	x9 = i0ae9de9c8bf4cb17(l, lid0, (t2.as_ptr() as *const *const u8).read_unaligned(), 24u32, t4);
	let t5 = i2c6ada84f6583d69(l, lid0, splat(u32::MAX), t0.as_ptr());
	let t6 = i5530df9743aa1ba0(l, lid0, splat(u32::MAX), t2.as_ptr());
	x10 = i0ae9de9c8bf4cb17(l, lid0, (t2.as_ptr() as *const *const u8).read_unaligned(), 32u32, (t5.as_ptr() as *const u32).read_unaligned().wrapping_mul(t6));
	let mut t7: bool = x9;
	if !t7 {
		t7 = x10;
	}
	res = t7;
	return res;
}

/// `state_get`.
#[inline]
pub(super) unsafe fn i8be3a7023a4d6f21(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> i64 {
	let mut live = k;
	let mut res: i64 = 0;
	let t0 = i1799a312fd8e98c3(l, lid0, live, x0, x1, x2);
	let t1 = ib615182005249911(l, lid0, live, x0, t0);
	res = i5f3c0b8649265074(l, lid0, live, t1.as_ptr(), x2, x3);
	return res;
}

/// `clif_f16_number`.
pub(super) unsafe fn i8d7d4e3c6545f774(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = i604081d78ad3b734(l, lid0, live, x0, x1, x2, 0u32, x3.wrapping_shr(10u32 as u32));
	let t1 = ::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(x0 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(x1 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(x2 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(t0), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(x3 & 1023u32), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(1u32)).0;
	x4 = t1 as u32;
	x5 = i58194cdf5b930c13(l, lid0, live, x0, x1, x2, 76u32);
	if ((x4) < (x5)) {
		res = x4;
		return res;
	}
	let t2 = i9d4a76cac23f8002(l, lid0, live, x0, x1, x2, 0u32, x3);
	x6 = t2 as u32;
	let t3 = i58194cdf5b930c13(l, lid0, live, x0, x1, x2, 80u32);
	res = x5.wrapping_add(x4.wrapping_sub(x5).wrapping_mul(t3)).wrapping_add(x6);
	return res;
}

/// `kill_rank`.
pub(super) unsafe fn i8e4fe1c72b7f27c6(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: u32) -> R<2> {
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
			let t14: R<2>;
			let t15 = bits(&t12);
			if t15.count_ones() <= 2 {
				let t16 = words2(x6);
				let mut t17 = [0u32; 8];
				let mut t18 = t15;
				while t18 != 0 {
					let j = t18.trailing_zeros() as usize;
					t18 &= t18 - 1;
					let t19 = i7abf894af2b501d6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(16)), t16[j], x2.wrapping_add(j as u32));
					t17[j] = if t19 { u32::MAX } else { 0 };
				}
				t14 = regs2(t17);
			} else {
				t14 = i242d02716d9b09dc(l, lid0, t12, x0b, x0i, x6, t0);
			}
			t13 = bsl_r(t12, t14, t13);
		}
		let mut t20 = Z2;
		let t21 = t9 & t13;
		let t22 = t9 & !t13;
		{
			let t23 = splat(1u32);
			t20 = bsl_r(t21, t23, t20);
		}
		{
			let t24 = Z2;
			t20 = bsl_r(t22, t24, t20);
		}
		let t25 = x5 + t20;
		x5 = bsl_r(t9, t25, x5);
		let t26 = t9 & live;
		let t27 = splat(1u32);
		let t28 = x6 + t27;
		let t29 = x6;
		x6 = t28;
	}
	res = x5;
	return res;
}

/// `span_len`.
#[inline]
pub(super) unsafe fn i8e57f017c4174f5f(l: &Launch, lid0: u32, x0: *const u8, x1: u32) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	res = (x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `clif_f16_end`.
pub(super) unsafe fn i8e5d643f06f87996(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> u32 {
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = i094b80098ecd5406(l, lid0, live, x0, x1, x2, x3);
	let t0 = iab567949d7cf633f(l, lid0, live, x0, x1, x2, x3);
	let t1 = ::rerail_ukl_lanes::lib_ukl::ukl_max::<u32, _, _, _, 8>(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(t0), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(x4)).0;
	res = ::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 8>(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(t1), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>((x1.wrapping_add((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned())).0;
	return res;
}

/// `row_blob`.
pub(super) unsafe fn i8efa7aafd540f25f(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: *const u8, x3: R<2>, x4: u32, x5: &mut [R<2>; 3]) -> R<2> {
	let mut x6: [R<4>; 4] = [Z4; 4];
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x7 = 0u32;
	loop {
		if !(x7 < 4u32) { break; }
		let t0 = splat64(x2 as usize as u64);
		let t1 = splat(x4.wrapping_add(x7));
		let t2 = i1c5ec8f209decd30(l, lid0, live, t0, x3, t1);
		let t3 = (x7 as u64).wrapping_mul(8u64) as usize / 8;
		x6[t3] = bsl_w(live, t2, x6[t3]);
		let t4 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	res = i9d5a24d07bccea1d(l, lid0, live, x0, x1, &mut x6, &mut (*x5));
	return res;
}

/// `clif_tape_start`.
pub(super) unsafe fn i8f89adfcd6355525(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<4>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x1 + splat64((12u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t1 = lda_u32(t0, live);
	let t2 = splat(17u32);
	let t3 = ceq_r(t1, t2);
	let t4 = t3 & live;
	if any(&t4) {
		res = if00c666353ccaec5(l, lid0, live, x0, x1, x2, x3);
		return res;
	}
	res = i6b6cfd36ef32df75(l, lid0, live, x0, x1, x2, x3);
	return res;
}

/// `phase_place`.
pub(super) unsafe fn i8fe7e394ce28faf1(l: &Launch, lid0: u32, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: *const u8, x3: u32, x4: u32, x5: u32, shared: *const u8) {
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x17: u32 = 0;
	let [mut x7, mut x8, mut x11, mut x14, mut x15, mut x16, mut x18, mut x12_0, mut x13_0, mut x12_4, mut x13_4] = [Z2; 11];
	let mut live = splat(u32::MAX);
	let t0 = iota(x1i);
	let t1 = ld_u64(x1b as *const u8, t0, 64);
	let t2 = ld_u32(x1b.wrapping_add(28u64 as usize) as *const u8, t0, 64);
	let t3 = splat(4u32.wrapping_mul(x3));
	let t4 = t2 + t3;
	let t5: R<2> = lo(t4);
	let t6 = t1 + cat_w(t5, Z2);
	x7 = lda_u32(t6, splat(u32::MAX));
	let t7 = ld_u64(x1b as *const u8, t0, 64);
	let t8 = ld_u32(x1b.wrapping_add(32u64 as usize) as *const u8, t0, 64);
	let t9 = splat(4u32.wrapping_mul(x3));
	let t10 = t8 + t9;
	let t11: R<2> = lo(t10);
	let t12 = t7 + cat_w(t11, Z2);
	x8 = lda_u32(t12, splat(u32::MAX));
	x9 = 0u32;
	loop {
		if !(x9 < 64u32) { break; }
		x10 = x4.wrapping_add(x3.wrapping_mul(64u32).wrapping_add(x9));
		let t13 = iota(x0i);
		let t14 = ld_u32(x0b.wrapping_add(204u64 as usize) as *const u8, t13, 208);
		let t15 = iota(x10);
		let t16 = clt_r(t15, t14);
		let t17 = iota(x4.wrapping_add(x9));
		let t18 = splat(64u32);
		let t19 = clt_r(t17, t18);
		let t20 = t19 & t16;
		let mut t21 = Z2;
		let t22 = !t20;
		if any(&t20) {
			let t23 = ix_on(t20, t0);
			let t24 = ld_u64(x1b as *const u8, t23, 64);
			let t25 = ix_on(t20, t0);
			let t26 = ld_u32(x1b.wrapping_add(24u64 as usize) as *const u8, t25, 64);
			let t27: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
			let t28 = t26 + t27;
			let t29: R<2> = lo(t28);
			let t30 = t24 + cat_w(t29, Z2);
			let t31 = lda_u32(t30, t20);
			t21 = bsl_r(t20, t31, t21);
		}
		{
			let t32 = splat(0i32 as u32);
			t21 = bsl_r(t22, t32, t21);
		}
		x11 = t21;
		let t33 = splat(0i32 as u32);
		let t34 = cne_r(x11, t33);
		let mut t35 = Z2;
		let t36 = !t34;
		{
			let t37 = splat(1u32);
			t35 = bsl_r(t34, t37, t35);
		}
		{
			let t38 = Z2;
			t35 = bsl_r(t36, t38, t35);
		}
		let t39 = idb5e05d71bba5f16(l, lid0, splat(u32::MAX), t35, x4, x5, shared);
		let t40 = iota(0u32);
		x12_0 = ld_u32((t39.as_ptr() as *const u8) as *const u8, t40, 8);
		x12_4 = ld_u32((t39.as_ptr() as *const u8).wrapping_add(4) as *const u8, t40, 8);
		let t41: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x11[r]), vreinterpretq_s32_u32(t33[r]))));
		let mut t42 = Z2;
		let t43 = !t41;
		{
			let t44 = splat(1u32);
			t42 = bsl_r(t41, t44, t42);
		}
		{
			let t45 = Z2;
			t42 = bsl_r(t43, t45, t42);
		}
		let t46 = idb5e05d71bba5f16(l, lid0, splat(u32::MAX), t42, x4, x5, shared);
		x13_0 = ld_u32((t46.as_ptr() as *const u8) as *const u8, t40, 8);
		x13_4 = ld_u32((t46.as_ptr() as *const u8).wrapping_add(4) as *const u8, t40, 8);
		let t47 = cne_r(x11, t33);
		if any(&t47) {
			x14 = x7 + x12_0;
			x15 = x8 + x13_0;
			let t48 = ix_on(t47, t0);
			let t49 = ld_u64(x1b as *const u8, t48, 64);
			let t50 = ix_on(t47, t0);
			let t51 = ld_u64(x1b as *const u8, t50, 64);
			let t52 = ix_on(t47, t0);
			let t53 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t52, 64);
			let t54 = ix_on(t47, t0);
			let t55 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t54, 64);
			let t56: R<2>;
			let t57 = bits(&t47);
			if t57.count_ones() <= 2 {
				let t58 = words4(t51);
				let t59 = words2(t53);
				let t60 = words2(t55);
				let mut t61 = [0u32; 8];
				let mut t62 = t57;
				while t62 != 0 {
					let j = t62.trailing_zeros() as usize;
					t62 &= t62 - 1;
					let t63 = ice860f928a9372d0(l, lid0, splat(u32::MAX), ((t58[8 + j] as u64) << 32 | t58[j] as u64) as usize as *const u8, 12u32, t59[j], t60[j]);
					t61[j] = t63;
				}
				t56 = regs2(t61);
			} else {
				t56 = ic7aab19cdb1ec431(l, lid0, t47, t51, 12u32, t53, t55);
			}
			let t64: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
			let t65 = t56 + t64;
			let t66: R<2> = lo(t65);
			let t67 = t49 + cat_w(t66, Z2);
			x16 = lda_u32(t67, t47);
			let t68 = ix_on(t47, t0);
			let t69 = ld_u64(x1b as *const u8, t68, 64);
			let t70 = ix_on(t47, t0);
			let t71 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t70, 64);
			let t72 = splat(4u32);
			let t73 = t72 * x14;
			let t74 = t71 + t73;
			let t75: R<2> = lo(t74);
			let t76 = t69 + cat_w(t75, Z2);
			sta_u32(t76, t47, x16);
			let t77: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x11[r]), vreinterpretq_s32_u32(t33[r]))));
			let mut t78 = Z2;
			let t79 = t47 & t77;
			let t80 = t47 & !t77;
			{
				let t81 = splat(1u32);
				t78 = bsl_r(t79, t81, t78);
			}
			{
				let t82 = splat(4294967295u32);
				t78 = bsl_r(t80, t82, t78);
			}
			let t83 = ix_on(t47, t0);
			let t84 = ld_u64(x1b as *const u8, t83, 64);
			let t85 = ix_on(t47, t0);
			let t86 = ld_u32(x1b.wrapping_add(40u64 as usize) as *const u8, t85, 64);
			let t87 = t72 * x14;
			let t88 = t86 + t87;
			let t89: R<2> = lo(t88);
			let t90 = t84 + cat_w(t89, Z2);
			sta_u32(t90, t47, t78);
			let t91 = ix_on(t47, t0);
			let t92 = ld_u64(x1b as *const u8, t91, 64);
			let t93 = ix_on(t47, t0);
			let t94 = ld_u32(x1b.wrapping_add(48u64 as usize) as *const u8, t93, 64);
			let t95 = t72 * x14;
			let t96 = t94 + t95;
			let t97: R<2> = lo(t96);
			let t98 = t92 + cat_w(t97, Z2);
			sta_u32(t98, t47, x15);
			let t99: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x11[r]), vreinterpretq_s32_u32(t33[r]))));
			let t100 = t47 & t99;
			if any(&t100) {
				x17 = 0u32;
				let t101: R<2>;
				let t102 = bits(&t100);
				if t102.count_ones() <= 2 {
					let mut t103 = [0u32; 8];
					let mut t104 = t102;
					while t104 != 0 {
						let j = t104.trailing_zeros() as usize;
						t104 &= t104 - 1;
						let t105 = ib8d61d524b324278(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)));
						t103[j] = t105;
					}
					t101 = regs2(t103);
				} else {
					t101 = ia3b1b984ff61bdd8(l, lid0, t100, x0b, x0i);
				}
				x18 = t101;
				let mut t106 = t100;
				loop {
					let t107 = splat(x17);
					let t108 = clt_r(t107, x18);
					t106 = t106 & t108;
					if !any(&t106) { break; }
					let t109: R<2>;
					let t110 = bits(&t106);
					if t110.count_ones() <= 2 {
						let mut t111 = [0u32; 8];
						let mut t112 = t110;
						while t112 != 0 {
							let j = t112.trailing_zeros() as usize;
							t112 &= t112 - 1;
							let t113 = ib9507f17ac7b4be4(l, lid0, splat(u32::MAX), x2);
							t111[j] = t113;
						}
						t109 = regs2(t111);
					} else {
						let t114 = ib9507f17ac7b4be4(l, lid0, t106, x2);
						t109 = splat(t114);
					}
					let t115 = splat(x17);
					let t116 = i65e925e202d07878(l, lid0, t106, x0b, x0i, x16, t115);
					i26ff3103de62f3f4(l, lid0, t106, x2, t109, x15, x17, t116);
					let t117 = t106 & live;
					let t118 = x17;
					x17 = x17.wrapping_add(1u32);
				}
			}
		}
		x7 = x7 + x12_4;
		x8 = x8 + x13_4;
		x9 = x9.wrapping_add(x5);
	}
}

/// `cache_index_one`.
pub(super) unsafe fn i906f63a611486244(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) {
	let mut x5: [R<2>; 4] = [Z2; 4];
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	x2 = if6cfa2182ee8fe25(l, lid0, live, x0);
	x3 = ia472937c579aa773(l, lid0, live, x0);
	x4 = (x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
	x6 = 0u32;
	loop {
		if !(x6 < 4u32) { break; }
		let t0 = i94d9672ba2518313(l, lid0, live, x0, x1, x6);
		let t1 = (x6 as u64).wrapping_mul(4u64) as usize / 4;
		let t2 = splat(t0);
		x5[t1] = bsl_r(live, t2, x5[t1]);
		let t3 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t4 = splat((x0.wrapping_add((x1 as u64) as usize) as *const u32).read_unaligned());
	let t5 = i7c18cd262a36a9ac(l, lid0, live, t4, x4, &mut x5);
	let t6 = splat(x2.wrapping_sub(1u32));
	x7 = t5 & t6;
	let mut t7 = live;
	loop {
		let t8 = splat(4u32);
		let t9 = t8 * x7;
		let t10 = splat(x3);
		let t11 = t10 + t9;
		let t12 = ix_on(t7, t11);
		let t13 = ld_u32(x0 as *const u8, t12, 1);
		let t14 = Z2;
		let t15 = cne_r(t13, t14);
		t7 = t7 & t15;
		if !any(&t7) { break; }
		let t16 = bits(&t7);
		if t16.count_ones() <= 2 {
			let mut t17 = t16;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = words2(x7);
				let mut x7_j: u32 = t18[j];
				loop {
					if !((x0.wrapping_add((x3.wrapping_add(4u32.wrapping_mul(x7_j)) as u64) as usize) as *const u32).read_unaligned() != 0u32) { break; }
					x7_j = x7_j.wrapping_add(1u32) & x2.wrapping_sub(1u32);
				}
				let mut t19 = words2(x7);
				t19[j] = x7_j as u32;
				x7 = regs2(t19);
			}
			break;
		}
		let t20 = splat(1u32);
		let t21 = x7 + t20;
		let t22 = splat(x2.wrapping_sub(1u32));
		let t23 = t21 & t22;
		x7 = bsl_r(t7, t23, x7);
	}
	let t24 = splat(4u32);
	let t25 = t24 * x7;
	let t26 = splat(x3);
	let t27 = t26 + t25;
	let t28 = splat(x1);
	let t29 = words2(t27);
	stj_u32(live, t28, |j| (x0 as *mut u8).add(t29[j] as usize * 1));
	(x0.wrapping_add(368usize) as *mut u64).write_unaligned((x0.wrapping_add(368usize) as *const u64).read_unaligned().wrapping_add(1u64));
}

/// `cache_commit_commit_inner`.
pub(super) unsafe fn i909c74af4998478b(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: *const u8 = core::ptr::null();
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
	x30 = ica1e3f42a1079222(l, lid0, arg5, ph, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i7784ea28afd5fd48(l, lid0, arg5, ph, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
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
		(x33.wrapping_add(328usize) as *mut u64).write_unaligned((arg2 as *const u64).read_unaligned());
		(x33.wrapping_add(336usize) as *mut u64).write_unaligned(0u64);
	}
}

/// `clif_tape_start`.
pub(super) unsafe fn i90f42f751b201633(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<4>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x1 + splat64((12u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t1 = lda_u32(t0, live);
	let t2 = splat(17u32);
	let t3 = ceq_r(t1, t2);
	let t4 = live & t3;
	if any(&t4) {
		let t5: R<2>;
		let t6 = bits(&t4);
		if t6.count_ones() <= 2 {
			let t7 = words4(x0);
			let t8 = words4(x1);
			let t9 = words4(x2);
			let t10 = words2(x3);
			let mut t11 = [0u32; 8];
			let mut t12 = t6;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = i7b62ae3aba1f4cfa(l, lid0, splat(u32::MAX), ((t7[8 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, ((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j]);
				t11[j] = vgetq_lane_u32::<0>(t13[0]);
			}
			t5 = regs2(t11);
		} else {
			t5 = if00c666353ccaec5(l, lid0, t4, x0, x1, x2, x3);
		}
		res = bsl_r(t4, t5, res);
		live = live & !t4;
	}
	if any(&live) {
		let t14: R<2>;
		let t15 = bits(&live);
		if t15.count_ones() <= 2 {
			let t16 = words4(x0);
			let t17 = words4(x1);
			let t18 = words4(x2);
			let t19 = words2(x3);
			let mut t20 = [0u32; 8];
			let mut t21 = t15;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = i094b80098ecd5406(l, lid0, splat(u32::MAX), ((t16[8 + j] as u64) << 32 | t16[j] as u64) as usize as *const u8, ((t17[8 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8, ((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j]);
				t20[j] = t22;
			}
			t14 = regs2(t20);
		} else {
			t14 = id8765f321e076ab2(l, lid0, live, x0, x1, x2, x3);
		}
		res = bsl_r(live, t14, res);
		live = live & !live;
	}
	res
}

/// `rr_first`.
pub(super) unsafe fn i9142ab85f1120b5d(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(8u64);
	let t1 = lda_u64(t0, live);
	let t2 = x0 + splat64(32u64);
	let t3 = x0 + splat64(8u64);
	let t4 = lda_u64(t3, live);
	res = ia528856104830f64(l, lid0, live, t1, t2, t4, x1);
	return res;
}

/// `merge_open_items_n`.
#[inline]
pub(super) unsafe fn i91d196c42930b51e(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `rel_open`.
pub(super) unsafe fn i9244aa983a6ad4a8(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, arg5: *const u8, x2: u32, x3: R<2>, x4: u32, x5: bool) -> R<2> {
	let mut x8: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x14: u32 = 0;
	let [mut x6, mut x7, mut x9, mut x10, mut x13] = [Z2; 5];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = Z2;
	let t1 = x3 + t0;
	let t2 = ix_on(live, t1);
	x6 = ld_u32(x0 as *const u8, t2, 1);
	let t3 = splat(1u32);
	let t4 = cgt_r(x6, t3);
	let mut t5 = Z2;
	let t6 = live & t4;
	let t7 = live & !t4;
	{
		t5 = bsl_r(t6, x6, t5);
	}
	{
		t5 = bsl_r(t7, t3, t5);
	}
	x7 = t5;
	let t8: u32;
	if ((x4) > (16u32)) {
		t8 = x4;
	} else {
		t8 = 16u32;
	}
	x8 = t8;
	let t9 = splat(16u32);
	let t10 = t9 * x7;
	let t11 = splat(8u32);
	x9 = i112efd64e3ee41a7(l, lid0, live, arg5, x2, t10, t11);
	x10 = i000ecac8fc8f5f39(l, lid0, live, arg5, x2, 120u32.wrapping_mul(x8), 8u32);
	let t12 = splat(4294967295u32);
	let t13 = ceq_r(x9, t12);
	let t14 = ceq_r(x10, t12);
	let t15 = t13 | t14;
	let t16 = live & t15;
	{
		let t17 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t16, t17, res);
		live = live & !t16;
	}
	if any(&live) {
		x11 = 0u32;
		let mut t18 = live;
		loop {
			let t19 = splat(x11);
			let t20 = clt_r(t19, x6);
			t18 = t18 & t20;
			if !any(&t18) { break; }
			let t21 = splat(16u32.wrapping_mul(x11));
			let t22 = x9 + t21;
			let t23 = splat64(9223372036854775807i64 as u64);
			let t24 = words2(t22);
			stj_u64(t18, t23, |j| (x0 as *mut u8).add(t24[j] as usize * 1));
			let t25 = splat(16u32.wrapping_mul(x11));
			let t26 = x9 + t25;
			let t27 = t26 + t11;
			let t28 = splat64((-9223372036854775807i64).wrapping_sub(1i64) as u64);
			let t29 = words2(t27);
			stj_u64(t18, t28, |j| (x0 as *mut u8).add(t29[j] as usize * 1));
			let t30 = t18 & live;
			let t31 = x11;
			x11 = x11.wrapping_add(1u32);
		}
		x12 = 0u32;
		loop {
			if !(x12 < 120u32.wrapping_mul(x8)) { break; }
			let t32 = splat(x12);
			let t33 = x10 + t32;
			let t34 = splat64(0u64);
			let t35 = words2(t33);
			stj_u64(live, t34, |j| (x0 as *mut u8).add(t35[j] as usize * 1));
			x12 = x12.wrapping_add(8u32);
		}
		let t36 = splat(120u32);
		let t37 = x3 + t36;
		let t38 = bits(&live);
		if t38.count_ones() <= 2 {
			let t39 = words2(t37);
			let t40 = words2(x9);
			let t41 = words2(x6);
			let mut t42 = t38;
			while t42 != 0 {
				let j = t42.trailing_zeros() as usize;
				t42 &= t42 - 1;
				i44cba45c1a449cc7(l, lid0, splat(u32::MAX), x0, t39[j], t40[j], t41[j], 8u32);
			}
		} else {
			i56bee6919b727b41(l, lid0, live, x0, t37, x9, x6, 8u32);
		}
		let t43 = splat(112u32);
		let t44 = x3 + t43;
		let t45 = bits(&live);
		if t45.count_ones() <= 2 {
			let t46 = words2(t44);
			let t47 = words2(x10);
			let mut t48 = t45;
			while t48 != 0 {
				let j = t48.trailing_zeros() as usize;
				t48 &= t48 - 1;
				i44cba45c1a449cc7(l, lid0, splat(u32::MAX), x0, t46[j], t47[j], x8, 8u32);
			}
		} else {
			let t49 = splat(x8);
			i56bee6919b727b41(l, lid0, live, x0, t44, x10, t49, 8u32);
		}
		if x5 {
			let t50 = t11 * x7;
			x13 = i112efd64e3ee41a7(l, lid0, live, arg5, x2, t50, t11);
			let t51 = ceq_r(x13, t12);
			let t52 = live & t51;
			{
				let t53 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t52, t53, res);
				live = live & !t52;
			}
			if any(&live) {
				x14 = 0u32;
				let mut t54 = live;
				loop {
					let t55 = splat(x14);
					let t56 = clt_r(t55, x7);
					t54 = t54 & t56;
					if !any(&t54) { break; }
					let t57 = splat(8u32.wrapping_mul(x14));
					let t58 = x13 + t57;
					let t59 = splat64(0u64);
					let t60 = words2(t58);
					stj_u64(t54, t59, |j| (x0 as *mut u8).add(t60[j] as usize * 1));
					let t61 = t54 & live;
					let t62 = x14;
					x14 = x14.wrapping_add(1u32);
				}
				let t63 = splat(216u32);
				let t64 = x3 + t63;
				let t65 = t11 * x6;
				let t66 = bits(&live);
				if t66.count_ones() <= 2 {
					let t67 = words2(t64);
					let t68 = words2(x13);
					let t69 = words2(t65);
					let mut t70 = t66;
					while t70 != 0 {
						let j = t70.trailing_zeros() as usize;
						t70 &= t70 - 1;
						i44cba45c1a449cc7(l, lid0, splat(u32::MAX), x0, t67[j], t68[j], t69[j], 1u32);
					}
				} else {
					i56bee6919b727b41(l, lid0, live, x0, t64, x13, t65, 1u32);
				}
			}
		}
		if any(&live) {
			let t71 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t71, res);
			live = live & !live;
		}
	}
	res
}

/// `merge_places_inner`.
pub(super) unsafe fn i92694f93d0d537ee(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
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
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
	x30 = ica1e3f42a1079222(l, lid0, arg5, ph, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i7784ea28afd5fd48(l, lid0, arg5, ph, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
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
		let t12 = i658f586833300721(l, lid0, live, t0.as_ptr(), arg1, arg2, 0i32 != 0);
		let t13 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t12.as_ptr() as *const u8).wrapping_add(204u64 as usize) as *const u8, t15, 208);
		let t17 = ic74384126a25a14c(l, lid0, live, t13, t16);
		x35 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t19 = ix_on(live, t14);
		let t20 = ld_u32((t12.as_ptr() as *const u8).wrapping_add(204u64 as usize) as *const u8, t19, 208);
		let t21 = ie8426ebca63ee7a6(l, lid0, live, t12.as_ptr() as *const u8, 0u32);
		let t22 = ix_on(live, t14);
		let t23 = ld_u32((t21.as_ptr() as *const u8) as *const u8, t22, 184);
		let t24 = i85c279888c4e1613(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t25 = t23 * t24;
		let t26 = i2e024f5d6ef61a6d(l, lid0, live, t18, t20, t25);
		let t27 = ix_on(live, t14);
		let t28 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t27, 64);
		let t29 = ix_on(live, t14);
		let t30 = ld_u32((t26.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t29, 40);
		let t31 = ix_on(live, t14);
		let t32 = ld_u32((t26.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t31, 40);
		x37 = ic7aab19cdb1ec431(l, lid0, live, t28, 32u32, t30, t32);
		let t33 = i64061235876550ca(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t34 = clt_r(t1, t33);
		let t35 = live & t34;
		if any(&t35) {
			i11ab9469ca5fc489(l, lid0, t35, t12.as_ptr() as *const u8, 0u32, t17.as_ptr() as *const u8, 0u32, x35, x32);
		}
		let t36 = ie8426ebca63ee7a6(l, lid0, live, t12.as_ptr() as *const u8, 0u32);
		let t37 = ix_on(live, t14);
		let t38 = ld_u32((t36.as_ptr() as *const u8) as *const u8, t37, 184);
		let t39 = i85c279888c4e1613(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t40 = t38 * t39;
		let t41 = clt_r(t1, t40);
		let t42 = live & t41;
		if any(&t42) {
			let t43 = i1d19c806b6b70aca(l, lid0, t42, t12.as_ptr() as *const u8, 0u32, x35);
			let t44 = bits(&t42);
			if t44.count_ones() <= 2 {
				let t45 = words2(x37);
				let mut t46 = t44;
				while t46 != 0 {
					let j = t46.trailing_zeros() as usize;
					t46 &= t46 - 1;
					let t47: *const u8 = ((t26.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40));
					let t48: *const u8 = ((t43.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200));
					i2fcd9919ed4da459(l, lid0, x35, t47, t48, t45[j], x32.wrapping_add(j as u32));
				}
			} else {
				i199130b914f0a036(l, lid0, t42, x35, t26.as_ptr() as *const u8, 0u32, t43.as_ptr() as *const u8, 0u32, x37, x32);
			}
		}
		let t49 = ie8426ebca63ee7a6(l, lid0, live, t12.as_ptr() as *const u8, 0u32);
		let t50 = ix_on(live, t14);
		let t51 = ld_u32((t49.as_ptr() as *const u8) as *const u8, t50, 184);
		let t52 = i1d19c806b6b70aca(l, lid0, live, t12.as_ptr() as *const u8, 0u32, x35);
		let t53 = ix_on(live, t14);
		let t54 = ld_u32((t52.as_ptr() as *const u8).wrapping_add(196u64 as usize) as *const u8, t53, 200);
		let t55 = splat(1u32);
		let t56 = t54 + t55;
		let t57 = t51 * t56;
		let t58 = clt_r(t1, t57);
		let t59 = live & t58;
		if any(&t59) {
			let t60 = i1d19c806b6b70aca(l, lid0, t59, t12.as_ptr() as *const u8, 0u32, x35);
			let t61 = bits(&t59);
			if t61.count_ones() <= 2 {
				let t62 = words2(x37);
				let mut t63 = t61;
				while t63 != 0 {
					let j = t63.trailing_zeros() as usize;
					t63 &= t63 - 1;
					let t64: *const u8 = ((t26.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40));
					let t65: *const u8 = ((t60.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200));
					ic9103ccbb99aed28(l, lid0, x35, t64, t65, t62[j], x32.wrapping_add(j as u32));
				}
			} else {
				i64fef01b84358260(l, lid0, t59, x35, t26.as_ptr() as *const u8, 0u32, t60.as_ptr() as *const u8, 0u32, x37, x32);
			}
		}
	}
}

/// `merge_open_inner`.
pub(super) unsafe fn i92a0e32822a39d58(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, shared: *const u8, shared_x28: *const u8, x29: u32, x30: u32, x31: u32) {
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
	let mut x40: u32 = 0;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
	x33 = ica1e3f42a1079222(l, lid0, arg5, ph, x29);
	if ((x33) == (4294967295u32)) {
		return;
	}
	x34 = i7784ea28afd5fd48(l, lid0, arg5, ph, x33);
	arg1 = arg1.wrapping_add(((x33.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x33.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x33.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x33.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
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
	let t16 = i4f1a74bb36d43f37(l, lid0, splat(u32::MAX), t0.as_ptr(), arg1, arg2, 0i32 != 0);
	let t17 = if229e26828adcf7e(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t18 = ia6023b791ea6df9c(l, lid0, splat(u32::MAX), t17, (t16.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned());
	x39 = if229e26828adcf7e(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	i9fb8712d3bb07394(l, lid0, t18.as_ptr(), x30, x31, shared);
	let t19 = iota(x30);
	let t20 = Z2;
	let t21 = cne_r(t19, t20);
	let t22 = !t21;
	let mut t23: R<2> = t21;
	if any(&t22) {
		let t24: R<2>;
		let t25 = bits(&t22);
		if t25.count_ones() <= 2 {
			let mut t26 = [0u32; 8];
			let mut t27 = t25;
			while t27 != 0 {
				let j = t27.trailing_zeros() as usize;
				t27 &= t27 - 1;
				let t28 = i736016fbe3cc6873(l, lid0, splat(u32::MAX), t18.as_ptr());
				t26[j] = if t28 { u32::MAX } else { 0 };
			}
			t24 = regs2(t26);
		} else {
			let t29 = i736016fbe3cc6873(l, lid0, t22, t18.as_ptr());
			t24 = splat(if t29 { u32::MAX } else { 0 });
		}
		t23 = bsl_r(t22, t24, t23);
	}
	{
		live = live & !t23;
	}
	if any(&live) {
		let t30 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t31 = i2c6ada84f6583d69(l, lid0, live, t16.as_ptr());
		let t32 = i5530df9743aa1ba0(l, lid0, live, t18.as_ptr());
		let t33 = i53667d1c4fe1f209(l, lid0, live, t30, (t16.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned(), (t31.as_ptr() as *const u32).read_unaligned().wrapping_mul(t32));
		i1894e626799ea9e7(l, lid0, live, t16.as_ptr(), t18.as_ptr(), x39, t33.as_ptr(), 2u32, arg5);
		let t34 = ia64281cdbdba3f28(l, lid0, live, arg5);
		if !(t34) {
			let t35 = i3b6687d600daf5aa(l, lid0, live, t16.as_ptr(), x39);
			iec53c4dec9a7fc89(l, lid0, live, x39, t35.as_ptr(), arg5);
		}
	}
}

/// `delta_work`.
pub(super) unsafe fn i92c07ec605e27bd4(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<4> {
	let [mut x1, mut x2] = [Z4; 2];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 280);
	x1 = lda_u64(t2, live);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b as *const u8, t3, 280);
	let t5 = t4 + splat64(8u64);
	let t6 = x1 - splat64(1u64);
	let t7 = t6 * splat64(32u64);
	x2 = t5 + t7;
	let t8 = addrs_w(x2, live);
	let t9 = eq64(x1, splat64(0u64));
	let t10 = ldj_u32(|j| (t8[j] as *const u8) as *const u8);
	let t11 = splat(4294967295u32);
	let t12 = cne_r(t10, t11);
	let t13 = t9 | t12;
	let t14 = live & t13;
	{
		let t15 = splat64(0u64);
		res = bsl_w(t14, t15, res);
		live = live & !t14;
	}
	if any(&live) {
		let t16 = ix_on(live, t0);
		let t17 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t16, 280);
		let t18 = t17 + splat64(0u64.wrapping_mul(4u64));
		let t19 = lda_u32(t18, live);
		let t20 = x2 + splat64(16u64);
		let t21: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
		let t22 = ldj_u64(|j| (t21[j] as *const u8) as *const u8);
		let t23 = shr64(t22, 32u64 as u32);
		let t24: R<2> = lo(t23);
		let t25 = ceq_r(t19, t24);
		let mut t26 = Z4;
		let t27 = live & t25;
		let t28 = live & !t25;
		if any(&t27) {
			let t29 = ix_on(t27, t0);
			let t30 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t29, 280);
			let t31 = ix_on(t27, t0);
			let t32 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t31, 280);
			let t33 = t32 + splat64(1u64.wrapping_mul(4u64));
			let t34 = lda_u32(t33, t27);
			let t35: R<2> = lo(t34);
			let t36 = t30 - cat_w(t35, Z2);
			t26 = bsl_w(t27, t36, t26);
		}
		if any(&t28) {
			let t37 = ix_on(t28, t0);
			let t38 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t37, 280);
			let t39 = t38 + splat64(0u64.wrapping_mul(4u64));
			let t40 = lda_u32(t39, t28);
			let t41 = Z2;
			let t42 = ceq_r(t40, t41);
			let mut t43 = Z4;
			let t44 = t28 & t42;
			let t45 = t28 & !t42;
			{
				let t46 = splat64(0u64);
				t43 = bsl_w(t44, t46, t43);
			}
			if any(&t45) {
				let t47 = ix_on(t45, t0);
				let t48 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t47, 280);
				let t49 = t48 + splat64(2u64.wrapping_mul(4u64));
				let t50 = lda_u32(t49, t45);
				let t51 = x2 + splat64(16u64);
				let t52: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
				let t53 = ldj_u64(|j| (t52[j] as *const u8) as *const u8);
				let t54 = shr64(t53, 32u64 as u32);
				let t55: R<2> = lo(t54);
				let t56 = ceq_r(t50, t55);
				let mut t57 = Z4;
				let t58 = t45 & t56;
				let t59 = t45 & !t56;
				if any(&t58) {
					let t60 = ix_on(t58, t0);
					let t61 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(8u64 as usize) as *const u8, t60, 280);
					let t62 = ix_on(t58, t0);
					let t63 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t62, 280);
					let t64 = t63 + splat64(3u64.wrapping_mul(4u64));
					let t65 = lda_u32(t64, t58);
					let t66: R<2> = lo(t65);
					let t67 = t61 - cat_w(t66, Z2);
					t57 = bsl_w(t58, t67, t57);
				}
				if any(&t59) {
					let t68 = ix_on(t59, t0);
					let t69 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t68, 280);
					let t70 = t69 + splat64(2u64.wrapping_mul(4u64));
					let t71 = lda_u32(t70, t59);
					let t72 = ceq_r(t71, t41);
					let mut t73 = Z4;
					let t74 = t59 & t72;
					let t75 = t59 & !t72;
					{
						let t76 = splat64(0u64);
						t73 = bsl_w(t74, t76, t73);
					}
					if any(&t75) {
						let t77 = ix_on(t75, t0);
						let t78 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t77, 280);
						let t79 = t78 + splat64(4u64.wrapping_mul(4u64));
						let t80 = lda_u32(t79, t75);
						let t81 = x2 + splat64(16u64);
						let t82: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
						let t83 = ldj_u64(|j| (t82[j] as *const u8) as *const u8);
						let t84 = shr64(t83, 32u64 as u32);
						let t85: R<2> = lo(t84);
						let t86 = ceq_r(t80, t85);
						let mut t87 = Z4;
						let t88 = t75 & t86;
						let t89 = t75 & !t86;
						if any(&t88) {
							let t90 = ix_on(t88, t0);
							let t91 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(16u64 as usize) as *const u8, t90, 280);
							let t92 = ix_on(t88, t0);
							let t93 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t92, 280);
							let t94 = t93 + splat64(5u64.wrapping_mul(4u64));
							let t95 = lda_u32(t94, t88);
							let t96: R<2> = lo(t95);
							let t97 = t91 - cat_w(t96, Z2);
							t87 = bsl_w(t88, t97, t87);
						}
						if any(&t89) {
							let t98 = ix_on(t89, t0);
							let t99 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t98, 280);
							let t100 = t99 + splat64(4u64.wrapping_mul(4u64));
							let t101 = lda_u32(t100, t89);
							let t102 = ceq_r(t101, t41);
							let mut t103 = Z4;
							let t104 = t89 & t102;
							let t105 = t89 & !t102;
							{
								let t106 = splat64(0u64);
								t103 = bsl_w(t104, t106, t103);
							}
							if any(&t105) {
								let t107 = ix_on(t105, t0);
								let t108 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t107, 280);
								let t109 = t108 + splat64(6u64.wrapping_mul(4u64));
								let t110 = lda_u32(t109, t105);
								let t111 = x2 + splat64(16u64);
								let t112: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
								let t113 = ldj_u64(|j| (t112[j] as *const u8) as *const u8);
								let t114 = shr64(t113, 32u64 as u32);
								let t115: R<2> = lo(t114);
								let t116 = ceq_r(t110, t115);
								let mut t117 = Z4;
								let t118 = t105 & t116;
								let t119 = t105 & !t116;
								if any(&t118) {
									let t120 = ix_on(t118, t0);
									let t121 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(24u64 as usize) as *const u8, t120, 280);
									let t122 = ix_on(t118, t0);
									let t123 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t122, 280);
									let t124 = t123 + splat64(7u64.wrapping_mul(4u64));
									let t125 = lda_u32(t124, t118);
									let t126: R<2> = lo(t125);
									let t127 = t121 - cat_w(t126, Z2);
									t117 = bsl_w(t118, t127, t117);
								}
								if any(&t119) {
									let t128 = ix_on(t119, t0);
									let t129 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t128, 280);
									let t130 = t129 + splat64(6u64.wrapping_mul(4u64));
									let t131 = lda_u32(t130, t119);
									let t132 = ceq_r(t131, t41);
									let mut t133 = Z4;
									let t134 = t119 & t132;
									let t135 = t119 & !t132;
									{
										let t136 = splat64(0u64);
										t133 = bsl_w(t134, t136, t133);
									}
									if any(&t135) {
										let t137 = ix_on(t135, t0);
										let t138 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t137, 280);
										let t139 = t138 + splat64(8u64.wrapping_mul(4u64));
										let t140 = lda_u32(t139, t135);
										let t141 = x2 + splat64(16u64);
										let t142: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
										let t143 = ldj_u64(|j| (t142[j] as *const u8) as *const u8);
										let t144 = shr64(t143, 32u64 as u32);
										let t145: R<2> = lo(t144);
										let t146 = ceq_r(t140, t145);
										let mut t147 = Z4;
										let t148 = t135 & t146;
										let t149 = t135 & !t146;
										if any(&t148) {
											let t150 = ix_on(t148, t0);
											let t151 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(32u64 as usize) as *const u8, t150, 280);
											let t152 = ix_on(t148, t0);
											let t153 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t152, 280);
											let t154 = t153 + splat64(9u64.wrapping_mul(4u64));
											let t155 = lda_u32(t154, t148);
											let t156: R<2> = lo(t155);
											let t157 = t151 - cat_w(t156, Z2);
											t147 = bsl_w(t148, t157, t147);
										}
										if any(&t149) {
											let t158 = ix_on(t149, t0);
											let t159 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t158, 280);
											let t160 = t159 + splat64(8u64.wrapping_mul(4u64));
											let t161 = lda_u32(t160, t149);
											let t162 = ceq_r(t161, t41);
											let mut t163 = Z4;
											let t164 = t149 & t162;
											let t165 = t149 & !t162;
											{
												let t166 = splat64(0u64);
												t163 = bsl_w(t164, t166, t163);
											}
											if any(&t165) {
												let t167 = ix_on(t165, t0);
												let t168 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t167, 280);
												let t169 = t168 + splat64(10u64.wrapping_mul(4u64));
												let t170 = lda_u32(t169, t165);
												let t171 = x2 + splat64(16u64);
												let t172: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
												let t173 = ldj_u64(|j| (t172[j] as *const u8) as *const u8);
												let t174 = shr64(t173, 32u64 as u32);
												let t175: R<2> = lo(t174);
												let t176 = ceq_r(t170, t175);
												let mut t177 = Z4;
												let t178 = t165 & t176;
												let t179 = t165 & !t176;
												if any(&t178) {
													let t180 = ix_on(t178, t0);
													let t181 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(40u64 as usize) as *const u8, t180, 280);
													let t182 = ix_on(t178, t0);
													let t183 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t182, 280);
													let t184 = t183 + splat64(11u64.wrapping_mul(4u64));
													let t185 = lda_u32(t184, t178);
													let t186: R<2> = lo(t185);
													let t187 = t181 - cat_w(t186, Z2);
													t177 = bsl_w(t178, t187, t177);
												}
												if any(&t179) {
													let t188 = ix_on(t179, t0);
													let t189 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t188, 280);
													let t190 = t189 + splat64(10u64.wrapping_mul(4u64));
													let t191 = lda_u32(t190, t179);
													let t192 = ceq_r(t191, t41);
													let mut t193 = Z4;
													let t194 = t179 & t192;
													let t195 = t179 & !t192;
													{
														let t196 = splat64(0u64);
														t193 = bsl_w(t194, t196, t193);
													}
													if any(&t195) {
														let t197 = ix_on(t195, t0);
														let t198 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t197, 280);
														let t199 = t198 + splat64(12u64.wrapping_mul(4u64));
														let t200 = lda_u32(t199, t195);
														let t201 = x2 + splat64(16u64);
														let t202: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
														let t203 = ldj_u64(|j| (t202[j] as *const u8) as *const u8);
														let t204 = shr64(t203, 32u64 as u32);
														let t205: R<2> = lo(t204);
														let t206 = ceq_r(t200, t205);
														let mut t207 = Z4;
														let t208 = t195 & t206;
														let t209 = t195 & !t206;
														if any(&t208) {
															let t210 = ix_on(t208, t0);
															let t211 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(48u64 as usize) as *const u8, t210, 280);
															let t212 = ix_on(t208, t0);
															let t213 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t212, 280);
															let t214 = t213 + splat64(13u64.wrapping_mul(4u64));
															let t215 = lda_u32(t214, t208);
															let t216: R<2> = lo(t215);
															let t217 = t211 - cat_w(t216, Z2);
															t207 = bsl_w(t208, t217, t207);
														}
														if any(&t209) {
															let t218 = ix_on(t209, t0);
															let t219 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t218, 280);
															let t220 = t219 + splat64(12u64.wrapping_mul(4u64));
															let t221 = lda_u32(t220, t209);
															let t222 = ceq_r(t221, t41);
															let mut t223 = Z4;
															let t224 = t209 & t222;
															let t225 = t209 & !t222;
															{
																let t226 = splat64(0u64);
																t223 = bsl_w(t224, t226, t223);
															}
															if any(&t225) {
																let t227 = ix_on(t225, t0);
																let t228 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t227, 280);
																let t229 = t228 + splat64(14u64.wrapping_mul(4u64));
																let t230 = lda_u32(t229, t225);
																let t231 = x2 + splat64(16u64);
																let t232: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																let t233 = ldj_u64(|j| (t232[j] as *const u8) as *const u8);
																let t234 = shr64(t233, 32u64 as u32);
																let t235: R<2> = lo(t234);
																let t236 = ceq_r(t230, t235);
																let mut t237 = Z4;
																let t238 = t225 & t236;
																let t239 = t225 & !t236;
																if any(&t238) {
																	let t240 = ix_on(t238, t0);
																	let t241 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(56u64 as usize) as *const u8, t240, 280);
																	let t242 = ix_on(t238, t0);
																	let t243 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t242, 280);
																	let t244 = t243 + splat64(15u64.wrapping_mul(4u64));
																	let t245 = lda_u32(t244, t238);
																	let t246: R<2> = lo(t245);
																	let t247 = t241 - cat_w(t246, Z2);
																	t237 = bsl_w(t238, t247, t237);
																}
																if any(&t239) {
																	let t248 = ix_on(t239, t0);
																	let t249 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t248, 280);
																	let t250 = t249 + splat64(14u64.wrapping_mul(4u64));
																	let t251 = lda_u32(t250, t239);
																	let t252 = ceq_r(t251, t41);
																	let mut t253 = Z4;
																	let t254 = t239 & t252;
																	let t255 = t239 & !t252;
																	{
																		let t256 = splat64(0u64);
																		t253 = bsl_w(t254, t256, t253);
																	}
																	if any(&t255) {
																		let t257 = ix_on(t255, t0);
																		let t258 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t257, 280);
																		let t259 = t258 + splat64(16u64.wrapping_mul(4u64));
																		let t260 = lda_u32(t259, t255);
																		let t261 = x2 + splat64(16u64);
																		let t262: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																		let t263 = ldj_u64(|j| (t262[j] as *const u8) as *const u8);
																		let t264 = shr64(t263, 32u64 as u32);
																		let t265: R<2> = lo(t264);
																		let t266 = ceq_r(t260, t265);
																		let mut t267 = Z4;
																		let t268 = t255 & t266;
																		let t269 = t255 & !t266;
																		if any(&t268) {
																			let t270 = ix_on(t268, t0);
																			let t271 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(64u64 as usize) as *const u8, t270, 280);
																			let t272 = ix_on(t268, t0);
																			let t273 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t272, 280);
																			let t274 = t273 + splat64(17u64.wrapping_mul(4u64));
																			let t275 = lda_u32(t274, t268);
																			let t276: R<2> = lo(t275);
																			let t277 = t271 - cat_w(t276, Z2);
																			t267 = bsl_w(t268, t277, t267);
																		}
																		if any(&t269) {
																			let t278 = ix_on(t269, t0);
																			let t279 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t278, 280);
																			let t280 = t279 + splat64(16u64.wrapping_mul(4u64));
																			let t281 = lda_u32(t280, t269);
																			let t282 = ceq_r(t281, t41);
																			let mut t283 = Z4;
																			let t284 = t269 & t282;
																			let t285 = t269 & !t282;
																			{
																				let t286 = splat64(0u64);
																				t283 = bsl_w(t284, t286, t283);
																			}
																			if any(&t285) {
																				let t287 = ix_on(t285, t0);
																				let t288 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t287, 280);
																				let t289 = t288 + splat64(18u64.wrapping_mul(4u64));
																				let t290 = lda_u32(t289, t285);
																				let t291 = x2 + splat64(16u64);
																				let t292: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																				let t293 = ldj_u64(|j| (t292[j] as *const u8) as *const u8);
																				let t294 = shr64(t293, 32u64 as u32);
																				let t295: R<2> = lo(t294);
																				let t296 = ceq_r(t290, t295);
																				let mut t297 = Z4;
																				let t298 = t285 & t296;
																				let t299 = t285 & !t296;
																				if any(&t298) {
																					let t300 = ix_on(t298, t0);
																					let t301 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(72u64 as usize) as *const u8, t300, 280);
																					let t302 = ix_on(t298, t0);
																					let t303 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t302, 280);
																					let t304 = t303 + splat64(19u64.wrapping_mul(4u64));
																					let t305 = lda_u32(t304, t298);
																					let t306: R<2> = lo(t305);
																					let t307 = t301 - cat_w(t306, Z2);
																					t297 = bsl_w(t298, t307, t297);
																				}
																				if any(&t299) {
																					let t308 = ix_on(t299, t0);
																					let t309 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t308, 280);
																					let t310 = t309 + splat64(18u64.wrapping_mul(4u64));
																					let t311 = lda_u32(t310, t299);
																					let t312 = ceq_r(t311, t41);
																					let mut t313 = Z4;
																					let t314 = t299 & t312;
																					let t315 = t299 & !t312;
																					{
																						let t316 = splat64(0u64);
																						t313 = bsl_w(t314, t316, t313);
																					}
																					if any(&t315) {
																						let t317 = ix_on(t315, t0);
																						let t318 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t317, 280);
																						let t319 = t318 + splat64(20u64.wrapping_mul(4u64));
																						let t320 = lda_u32(t319, t315);
																						let t321 = x2 + splat64(16u64);
																						let t322: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																						let t323 = ldj_u64(|j| (t322[j] as *const u8) as *const u8);
																						let t324 = shr64(t323, 32u64 as u32);
																						let t325: R<2> = lo(t324);
																						let t326 = ceq_r(t320, t325);
																						let mut t327 = Z4;
																						let t328 = t315 & t326;
																						let t329 = t315 & !t326;
																						if any(&t328) {
																							let t330 = ix_on(t328, t0);
																							let t331 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(80u64 as usize) as *const u8, t330, 280);
																							let t332 = ix_on(t328, t0);
																							let t333 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t332, 280);
																							let t334 = t333 + splat64(21u64.wrapping_mul(4u64));
																							let t335 = lda_u32(t334, t328);
																							let t336: R<2> = lo(t335);
																							let t337 = t331 - cat_w(t336, Z2);
																							t327 = bsl_w(t328, t337, t327);
																						}
																						if any(&t329) {
																							let t338 = ix_on(t329, t0);
																							let t339 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t338, 280);
																							let t340 = t339 + splat64(20u64.wrapping_mul(4u64));
																							let t341 = lda_u32(t340, t329);
																							let t342 = ceq_r(t341, t41);
																							let mut t343 = Z4;
																							let t344 = t329 & t342;
																							let t345 = t329 & !t342;
																							{
																								let t346 = splat64(0u64);
																								t343 = bsl_w(t344, t346, t343);
																							}
																							if any(&t345) {
																								let t347 = ix_on(t345, t0);
																								let t348 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t347, 280);
																								let t349 = t348 + splat64(22u64.wrapping_mul(4u64));
																								let t350 = lda_u32(t349, t345);
																								let t351 = x2 + splat64(16u64);
																								let t352: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																								let t353 = ldj_u64(|j| (t352[j] as *const u8) as *const u8);
																								let t354 = shr64(t353, 32u64 as u32);
																								let t355: R<2> = lo(t354);
																								let t356 = ceq_r(t350, t355);
																								let mut t357 = Z4;
																								let t358 = t345 & t356;
																								let t359 = t345 & !t356;
																								if any(&t358) {
																									let t360 = ix_on(t358, t0);
																									let t361 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(88u64 as usize) as *const u8, t360, 280);
																									let t362 = ix_on(t358, t0);
																									let t363 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t362, 280);
																									let t364 = t363 + splat64(23u64.wrapping_mul(4u64));
																									let t365 = lda_u32(t364, t358);
																									let t366: R<2> = lo(t365);
																									let t367 = t361 - cat_w(t366, Z2);
																									t357 = bsl_w(t358, t367, t357);
																								}
																								if any(&t359) {
																									let t368 = ix_on(t359, t0);
																									let t369 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t368, 280);
																									let t370 = t369 + splat64(22u64.wrapping_mul(4u64));
																									let t371 = lda_u32(t370, t359);
																									let t372 = ceq_r(t371, t41);
																									let mut t373 = Z4;
																									let t374 = t359 & t372;
																									let t375 = t359 & !t372;
																									{
																										let t376 = splat64(0u64);
																										t373 = bsl_w(t374, t376, t373);
																									}
																									if any(&t375) {
																										let t377 = ix_on(t375, t0);
																										let t378 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t377, 280);
																										let t379 = t378 + splat64(24u64.wrapping_mul(4u64));
																										let t380 = lda_u32(t379, t375);
																										let t381 = x2 + splat64(16u64);
																										let t382: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																										let t383 = ldj_u64(|j| (t382[j] as *const u8) as *const u8);
																										let t384 = shr64(t383, 32u64 as u32);
																										let t385: R<2> = lo(t384);
																										let t386 = ceq_r(t380, t385);
																										let mut t387 = Z4;
																										let t388 = t375 & t386;
																										let t389 = t375 & !t386;
																										if any(&t388) {
																											let t390 = ix_on(t388, t0);
																											let t391 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(96u64 as usize) as *const u8, t390, 280);
																											let t392 = ix_on(t388, t0);
																											let t393 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t392, 280);
																											let t394 = t393 + splat64(25u64.wrapping_mul(4u64));
																											let t395 = lda_u32(t394, t388);
																											let t396: R<2> = lo(t395);
																											let t397 = t391 - cat_w(t396, Z2);
																											t387 = bsl_w(t388, t397, t387);
																										}
																										if any(&t389) {
																											let t398 = ix_on(t389, t0);
																											let t399 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t398, 280);
																											let t400 = t399 + splat64(24u64.wrapping_mul(4u64));
																											let t401 = lda_u32(t400, t389);
																											let t402 = ceq_r(t401, t41);
																											let mut t403 = Z4;
																											let t404 = t389 & t402;
																											let t405 = t389 & !t402;
																											{
																												let t406 = splat64(0u64);
																												t403 = bsl_w(t404, t406, t403);
																											}
																											if any(&t405) {
																												let t407 = ix_on(t405, t0);
																												let t408 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t407, 280);
																												let t409 = t408 + splat64(26u64.wrapping_mul(4u64));
																												let t410 = lda_u32(t409, t405);
																												let t411 = x2 + splat64(16u64);
																												let t412: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																												let t413 = ldj_u64(|j| (t412[j] as *const u8) as *const u8);
																												let t414 = shr64(t413, 32u64 as u32);
																												let t415: R<2> = lo(t414);
																												let t416 = ceq_r(t410, t415);
																												let mut t417 = Z4;
																												let t418 = t405 & t416;
																												let t419 = t405 & !t416;
																												if any(&t418) {
																													let t420 = ix_on(t418, t0);
																													let t421 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(104u64 as usize) as *const u8, t420, 280);
																													let t422 = ix_on(t418, t0);
																													let t423 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t422, 280);
																													let t424 = t423 + splat64(27u64.wrapping_mul(4u64));
																													let t425 = lda_u32(t424, t418);
																													let t426: R<2> = lo(t425);
																													let t427 = t421 - cat_w(t426, Z2);
																													t417 = bsl_w(t418, t427, t417);
																												}
																												if any(&t419) {
																													let t428 = ix_on(t419, t0);
																													let t429 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t428, 280);
																													let t430 = t429 + splat64(26u64.wrapping_mul(4u64));
																													let t431 = lda_u32(t430, t419);
																													let t432 = ceq_r(t431, t41);
																													let mut t433 = Z4;
																													let t434 = t419 & t432;
																													let t435 = t419 & !t432;
																													{
																														let t436 = splat64(0u64);
																														t433 = bsl_w(t434, t436, t433);
																													}
																													if any(&t435) {
																														let t437 = ix_on(t435, t0);
																														let t438 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t437, 280);
																														let t439 = t438 + splat64(28u64.wrapping_mul(4u64));
																														let t440 = lda_u32(t439, t435);
																														let t441 = x2 + splat64(16u64);
																														let t442: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																														let t443 = ldj_u64(|j| (t442[j] as *const u8) as *const u8);
																														let t444 = shr64(t443, 32u64 as u32);
																														let t445: R<2> = lo(t444);
																														let t446 = ceq_r(t440, t445);
																														let mut t447 = Z4;
																														let t448 = t435 & t446;
																														let t449 = t435 & !t446;
																														if any(&t448) {
																															let t450 = ix_on(t448, t0);
																															let t451 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(112u64 as usize) as *const u8, t450, 280);
																															let t452 = ix_on(t448, t0);
																															let t453 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t452, 280);
																															let t454 = t453 + splat64(29u64.wrapping_mul(4u64));
																															let t455 = lda_u32(t454, t448);
																															let t456: R<2> = lo(t455);
																															let t457 = t451 - cat_w(t456, Z2);
																															t447 = bsl_w(t448, t457, t447);
																														}
																														if any(&t449) {
																															let t458 = ix_on(t449, t0);
																															let t459 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t458, 280);
																															let t460 = t459 + splat64(28u64.wrapping_mul(4u64));
																															let t461 = lda_u32(t460, t449);
																															let t462 = ceq_r(t461, t41);
																															let mut t463 = Z4;
																															let t464 = t449 & t462;
																															let t465 = t449 & !t462;
																															{
																																let t466 = splat64(0u64);
																																t463 = bsl_w(t464, t466, t463);
																															}
																															if any(&t465) {
																																let t467 = ix_on(t465, t0);
																																let t468 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t467, 280);
																																let t469 = t468 + splat64(30u64.wrapping_mul(4u64));
																																let t470 = lda_u32(t469, t465);
																																let t471 = x2 + splat64(16u64);
																																let t472: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																																let t473 = ldj_u64(|j| (t472[j] as *const u8) as *const u8);
																																let t474 = shr64(t473, 32u64 as u32);
																																let t475: R<2> = lo(t474);
																																let t476 = ceq_r(t470, t475);
																																let mut t477 = Z4;
																																let t478 = t465 & t476;
																																let t479 = t465 & !t476;
																																if any(&t478) {
																																	let t480 = ix_on(t478, t0);
																																	let t481 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(120u64 as usize) as *const u8, t480, 280);
																																	let t482 = ix_on(t478, t0);
																																	let t483 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t482, 280);
																																	let t484 = t483 + splat64(31u64.wrapping_mul(4u64));
																																	let t485 = lda_u32(t484, t478);
																																	let t486: R<2> = lo(t485);
																																	let t487 = t481 - cat_w(t486, Z2);
																																	t477 = bsl_w(t478, t487, t477);
																																}
																																if any(&t479) {
																																	let t488 = ix_on(t479, t0);
																																	let t489 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t488, 280);
																																	let t490 = t489 + splat64(30u64.wrapping_mul(4u64));
																																	let t491 = lda_u32(t490, t479);
																																	let t492 = ceq_r(t491, t41);
																																	let mut t493 = Z4;
																																	let t494 = t479 & t492;
																																	let t495 = t479 & !t492;
																																	{
																																		let t496 = splat64(0u64);
																																		t493 = bsl_w(t494, t496, t493);
																																	}
																																	if any(&t495) {
																																		let t497 = ix_on(t495, t0);
																																		let t498 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t497, 280);
																																		let t499 = t498 + splat64(32u64.wrapping_mul(4u64));
																																		let t500 = lda_u32(t499, t495);
																																		let t501 = x2 + splat64(16u64);
																																		let t502: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																																		let t503 = ldj_u64(|j| (t502[j] as *const u8) as *const u8);
																																		let t504 = shr64(t503, 32u64 as u32);
																																		let t505: R<2> = lo(t504);
																																		let t506 = ceq_r(t500, t505);
																																		let mut t507 = Z4;
																																		let t508 = t495 & t506;
																																		let t509 = t495 & !t506;
																																		if any(&t508) {
																																			let t510 = ix_on(t508, t0);
																																			let t511 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(128u64 as usize) as *const u8, t510, 280);
																																			let t512 = ix_on(t508, t0);
																																			let t513 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t512, 280);
																																			let t514 = t513 + splat64(33u64.wrapping_mul(4u64));
																																			let t515 = lda_u32(t514, t508);
																																			let t516: R<2> = lo(t515);
																																			let t517 = t511 - cat_w(t516, Z2);
																																			t507 = bsl_w(t508, t517, t507);
																																		}
																																		if any(&t509) {
																																			let t518 = ix_on(t509, t0);
																																			let t519 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t518, 280);
																																			let t520 = t519 + splat64(32u64.wrapping_mul(4u64));
																																			let t521 = lda_u32(t520, t509);
																																			let t522 = ceq_r(t521, t41);
																																			let mut t523 = Z4;
																																			let t524 = t509 & t522;
																																			let t525 = t509 & !t522;
																																			{
																																				let t526 = splat64(0u64);
																																				t523 = bsl_w(t524, t526, t523);
																																			}
																																			if any(&t525) {
																																				let t527 = ix_on(t525, t0);
																																				let t528 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t527, 280);
																																				let t529 = t528 + splat64(34u64.wrapping_mul(4u64));
																																				let t530 = lda_u32(t529, t525);
																																				let t531 = x2 + splat64(16u64);
																																				let t532: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																																				let t533 = ldj_u64(|j| (t532[j] as *const u8) as *const u8);
																																				let t534 = shr64(t533, 32u64 as u32);
																																				let t535: R<2> = lo(t534);
																																				let t536 = ceq_r(t530, t535);
																																				let mut t537 = Z4;
																																				let t538 = t525 & t536;
																																				let t539 = t525 & !t536;
																																				if any(&t538) {
																																					let t540 = ix_on(t538, t0);
																																					let t541 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(136u64 as usize) as *const u8, t540, 280);
																																					let t542 = ix_on(t538, t0);
																																					let t543 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t542, 280);
																																					let t544 = t543 + splat64(35u64.wrapping_mul(4u64));
																																					let t545 = lda_u32(t544, t538);
																																					let t546: R<2> = lo(t545);
																																					let t547 = t541 - cat_w(t546, Z2);
																																					t537 = bsl_w(t538, t547, t537);
																																				}
																																				if any(&t539) {
																																					let t548 = ix_on(t539, t0);
																																					let t549 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t548, 280);
																																					let t550 = t549 + splat64(34u64.wrapping_mul(4u64));
																																					let t551 = lda_u32(t550, t539);
																																					let t552 = ceq_r(t551, t41);
																																					let mut t553 = Z4;
																																					let t554 = t539 & t552;
																																					let t555 = t539 & !t552;
																																					{
																																						let t556 = splat64(0u64);
																																						t553 = bsl_w(t554, t556, t553);
																																					}
																																					if any(&t555) {
																																						let t557 = ix_on(t555, t0);
																																						let t558 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t557, 280);
																																						let t559 = t558 + splat64(36u64.wrapping_mul(4u64));
																																						let t560 = lda_u32(t559, t555);
																																						let t561 = x2 + splat64(16u64);
																																						let t562: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																																						let t563 = ldj_u64(|j| (t562[j] as *const u8) as *const u8);
																																						let t564 = shr64(t563, 32u64 as u32);
																																						let t565: R<2> = lo(t564);
																																						let t566 = ceq_r(t560, t565);
																																						let mut t567 = Z4;
																																						let t568 = t555 & t566;
																																						let t569 = t555 & !t566;
																																						if any(&t568) {
																																							let t570 = ix_on(t568, t0);
																																							let t571 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(144u64 as usize) as *const u8, t570, 280);
																																							let t572 = ix_on(t568, t0);
																																							let t573 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t572, 280);
																																							let t574 = t573 + splat64(37u64.wrapping_mul(4u64));
																																							let t575 = lda_u32(t574, t568);
																																							let t576: R<2> = lo(t575);
																																							let t577 = t571 - cat_w(t576, Z2);
																																							t567 = bsl_w(t568, t577, t567);
																																						}
																																						if any(&t569) {
																																							let t578 = ix_on(t569, t0);
																																							let t579 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t578, 280);
																																							let t580 = t579 + splat64(36u64.wrapping_mul(4u64));
																																							let t581 = lda_u32(t580, t569);
																																							let t582 = ceq_r(t581, t41);
																																							let mut t583 = Z4;
																																							let t584 = t569 & t582;
																																							let t585 = t569 & !t582;
																																							{
																																								let t586 = splat64(0u64);
																																								t583 = bsl_w(t584, t586, t583);
																																							}
																																							if any(&t585) {
																																								let t587 = ix_on(t585, t0);
																																								let t588 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t587, 280);
																																								let t589 = t588 + splat64(38u64.wrapping_mul(4u64));
																																								let t590 = lda_u32(t589, t585);
																																								let t591 = x2 + splat64(16u64);
																																								let t592: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
																																								let t593 = ldj_u64(|j| (t592[j] as *const u8) as *const u8);
																																								let t594 = shr64(t593, 32u64 as u32);
																																								let t595: R<2> = lo(t594);
																																								let t596 = ceq_r(t590, t595);
																																								let mut t597 = Z4;
																																								let t598 = t585 & t596;
																																								let t599 = t585 & !t596;
																																								if any(&t598) {
																																									let t600 = ix_on(t598, t0);
																																									let t601 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(152u64 as usize) as *const u8, t600, 280);
																																									let t602 = ix_on(t598, t0);
																																									let t603 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t602, 280);
																																									let t604 = t603 + splat64(39u64.wrapping_mul(4u64));
																																									let t605 = lda_u32(t604, t598);
																																									let t606: R<2> = lo(t605);
																																									let t607 = t601 - cat_w(t606, Z2);
																																									t597 = bsl_w(t598, t607, t597);
																																								}
																																								if any(&t599) {
																																									let t608 = ix_on(t599, t0);
																																									let t609 = ld_u64(x0b.wrapping_add(8u64 as usize).wrapping_add(160u64 as usize) as *const u8, t608, 280);
																																									let t610 = t609 + splat64(38u64.wrapping_mul(4u64));
																																									let t611 = lda_u32(t610, t599);
																																									let t612 = ceq_r(t611, t41);
																																									let mut t613 = Z4;
																																									let t614 = t599 & t612;
																																									let t615 = t599 & !t612;
																																									{
																																										let t616 = splat64(0u64);
																																										t613 = bsl_w(t614, t616, t613);
																																									}
																																									{
																																										let t617 = splat64(0u64);
																																										t613 = bsl_w(t615, t617, t613);
																																									}
																																									t597 = bsl_w(t599, t613, t597);
																																								}
																																								t583 = bsl_w(t585, t597, t583);
																																							}
																																							t567 = bsl_w(t569, t583, t567);
																																						}
																																						t553 = bsl_w(t555, t567, t553);
																																					}
																																					t537 = bsl_w(t539, t553, t537);
																																				}
																																				t523 = bsl_w(t525, t537, t523);
																																			}
																																			t507 = bsl_w(t509, t523, t507);
																																		}
																																		t493 = bsl_w(t495, t507, t493);
																																	}
																																	t477 = bsl_w(t479, t493, t477);
																																}
																																t463 = bsl_w(t465, t477, t463);
																															}
																															t447 = bsl_w(t449, t463, t447);
																														}
																														t433 = bsl_w(t435, t447, t433);
																													}
																													t417 = bsl_w(t419, t433, t417);
																												}
																												t403 = bsl_w(t405, t417, t403);
																											}
																											t387 = bsl_w(t389, t403, t387);
																										}
																										t373 = bsl_w(t375, t387, t373);
																									}
																									t357 = bsl_w(t359, t373, t357);
																								}
																								t343 = bsl_w(t345, t357, t343);
																							}
																							t327 = bsl_w(t329, t343, t327);
																						}
																						t313 = bsl_w(t315, t327, t313);
																					}
																					t297 = bsl_w(t299, t313, t297);
																				}
																				t283 = bsl_w(t285, t297, t283);
																			}
																			t267 = bsl_w(t269, t283, t267);
																		}
																		t253 = bsl_w(t255, t267, t253);
																	}
																	t237 = bsl_w(t239, t253, t237);
																}
																t223 = bsl_w(t225, t237, t223);
															}
															t207 = bsl_w(t209, t223, t207);
														}
														t193 = bsl_w(t195, t207, t193);
													}
													t177 = bsl_w(t179, t193, t177);
												}
												t163 = bsl_w(t165, t177, t163);
											}
											t147 = bsl_w(t149, t163, t147);
										}
										t133 = bsl_w(t135, t147, t133);
									}
									t117 = bsl_w(t119, t133, t117);
								}
								t103 = bsl_w(t105, t117, t103);
							}
							t87 = bsl_w(t89, t103, t87);
						}
						t73 = bsl_w(t75, t87, t73);
					}
					t57 = bsl_w(t59, t73, t57);
				}
				t43 = bsl_w(t45, t57, t43);
			}
			t26 = bsl_w(t28, t43, t26);
		}
		let t618 = x2 + splat64(16u64);
		let t619: [usize; 8] = core::array::from_fn(|j| t8[j].wrapping_add(16u64 as u64 as usize));
		let t620 = ldj_u64(|j| (t619[j] as *const u8) as *const u8);
		let t621: R<2> = lo(t620);
		let t622: R<2> = lo(t621);
		let t623 = t26 + cat_w(t622, Z2);
		let t624 = t623 + splat64(320u64);
		res = bsl_w(live, t624, res);
		live = live & !live;
	}
	res
}

