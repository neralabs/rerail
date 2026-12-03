//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wv_xwalk`.
pub(super) unsafe fn i5517c2de4c68aa6b(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: bool, x3: R<4>, x4: R<2>) -> R<2> {
	let mut x14: u32 = 0;
	let mut x28: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x38: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x15, mut x16, mut x17, mut x18, mut x20, mut x21, mut x22, mut x23, mut x24, mut x25, mut x26, mut x27, mut x29, mut x31, mut x32, mut x33, mut x36, mut x37] = [Z2; 27];
	let [mut x19, mut x30] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 88);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 88);
	let t5 = id903ea0259d66032(l, lid0, live, t4, x1);
	x5 = i1a46d011370c78c3(l, lid0, live, t2, t5);
	let t6 = Z2;
	x6 = t6;
	let t7 = splat(4294967295u32);
	let t8 = ceq_r(x5, t7);
	let t9 = live & t8;
	{
		res = bsl_r(t9, t6, res);
		live = live & !t9;
	}
	if any(&live) {
		let t10 = ix_on(live, t0);
		let t11 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t10, 88);
		let t12: R<2>;
		let t13 = bits(&live);
		if t13.count_ones() <= 2 {
			let t14 = words4(t11);
			let t15 = words2(x1);
			let mut t16 = [0u32; 8];
			let mut t17 = t13;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), ((t14[8 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j]);
				t16[j] = t18;
			}
			t12 = regs2(t16);
		} else {
			t12 = i781c451ddbdf025e(l, lid0, live, t11, x1);
		}
		let t19 = splat(2u32);
		let t20 = cne_r(t12, t19);
		let t21 = live & t20;
		if any(&t21) {
			let t22 = ix_on(t21, t0);
			let t23 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t22, 88);
			let t24: R<2>;
			let t25 = bits(&t21);
			if t25.count_ones() <= 2 {
				let t26 = words4(t23);
				let t27 = words2(x1);
				let mut t28 = [0u32; 8];
				let mut t29 = t25;
				while t29 != 0 {
					let j = t29.trailing_zeros() as usize;
					t29 &= t29 - 1;
					let t30 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), ((t26[8 + j] as u64) << 32 | t26[j] as u64) as usize as *const u8, t27[j]);
					t28[j] = t30;
				}
				t24 = regs2(t28);
			} else {
				t24 = i781c451ddbdf025e(l, lid0, t21, t23, x1);
			}
			let t31 = ix_on(t21, t0);
			let t32 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t31, 88);
			let t33 = ix_on(t21, t0);
			let t34 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t33, 88);
			let t35 = ix_on(t21, t0);
			let t36 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t35, 88);
			let t37: R<2>;
			let t38 = bits(&t21);
			if t38.count_ones() <= 2 {
				let t39 = words4(t34);
				let t40 = words2(t36);
				let mut t41 = [0u32; 8];
				let mut t42 = t38;
				while t42 != 0 {
					let j = t42.trailing_zeros() as usize;
					t42 &= t42 - 1;
					let t43 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), ((t39[8 + j] as u64) << 32 | t39[j] as u64) as usize as *const u8, t40[j], 2u32);
					t41[j] = t43;
				}
				t37 = regs2(t41);
			} else {
				t37 = i3440cf059c1b5924(l, lid0, t21, t34, t36, t19);
			}
			let t44: R<2> = lo(t37);
			let t45 = t32 + cat_w(t44, Z2);
			let t46 = lda_u32(t45, t21);
			let t47: R<2>;
			let t48 = bits(&t21);
			if t48.count_ones() <= 2 {
				let t49 = words2(x5);
				let t50 = words2(t24);
				let t51 = words2(t46);
				let mut t52 = [0u32; 8];
				let mut t53 = t48;
				while t53 != 0 {
					let j = t53.trailing_zeros() as usize;
					t53 &= t53 - 1;
					let t54 = i3603d14c3a3e6d86(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t49[j], t50[j], t51[j] as i32);
					t52[j] = t54;
				}
				t47 = regs2(t52);
			} else {
				t47 = i8e04424586032415(l, lid0, t21, x0b, x0i, x5, t24, t46);
			}
			x7 = t47;
			let t55 = ix_on(t21, t0);
			let t56 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t55, 88);
			let t57: R<2>;
			let t58 = bits(&t21);
			if t58.count_ones() <= 2 {
				let t59 = words4(t56);
				let t60 = words2(x5);
				let mut t61 = [0u32; 8];
				let mut t62 = t58;
				while t62 != 0 {
					let j = t62.trailing_zeros() as usize;
					t62 &= t62 - 1;
					let t63: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
					let t64 = i2a5caffcd67de917(l, lid0, splat(u32::MAX), ((t59[8 + j] as u64) << 32 | t59[j] as u64) as usize as *const u8, t63, t60[j]);
					t61[j] = t64;
				}
				t57 = regs2(t61);
			} else {
				t57 = ie2683c70c839e9cc(l, lid0, t21, t56, x0b.wrapping_add(40u64 as usize), x0i, x5);
			}
			x8 = t57;
			let t65 = ceq_r(x7, t7);
			let t66 = t21 & t65;
			if any(&t66) {
				let t67 = cne_r(x8, t7);
				let mut t68 = Z2;
				let t69 = t66 & t67;
				let t70 = t66 & !t67;
				if any(&t69) {
					let t71 = i2fbfd5fa2447973f(l, lid0, t69, x0b, x0i, x1, x8, x2, x3, x4, t6);
					t68 = bsl_r(t69, t71, t68);
				}
				{
					t68 = bsl_r(t70, t6, t68);
				}
				res = bsl_r(t66, t68, res);
				live = live & !t66;
			}
			let t72 = t21 & live;
			if any(&t72) {
				let t73 = ix_on(t72, t0);
				let t74 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t73, 88);
				let t75: R<2>;
				let t76 = bits(&t72);
				if t76.count_ones() <= 2 {
					let t77 = words4(t74);
					let t78 = words2(x1);
					let mut t79 = [0u32; 8];
					let mut t80 = t76;
					while t80 != 0 {
						let j = t80.trailing_zeros() as usize;
						t80 &= t80 - 1;
						let t81 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), ((t77[8 + j] as u64) << 32 | t77[j] as u64) as usize as *const u8, t78[j]);
						t79[j] = t81;
					}
					t75 = regs2(t79);
				} else {
					t75 = i781c451ddbdf025e(l, lid0, t72, t74, x1);
				}
				let t82 = splat(4u32);
				x9 = ceq_r(t75, t82);
				let t83 = ix_on(t72, t0);
				let t84 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t83, 88);
				let t85: R<2>;
				let t86 = bits(&t72);
				if t86.count_ones() <= 2 {
					let t87 = words4(t84);
					let t88 = words2(x5);
					let mut t89 = [0u32; 8];
					let mut t90 = t86;
					while t90 != 0 {
						let j = t90.trailing_zeros() as usize;
						t90 &= t90 - 1;
						let t91 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t87[8 + j] as u64) << 32 | t87[j] as u64) as usize as *const u8, t88[j], 2u32);
						t89[j] = t91;
					}
					t85 = regs2(t89);
				} else {
					t85 = iac98e9ce7091c25a(l, lid0, t72, t84, x5, 2u32);
				}
				x10 = t85;
				let t92 = ceq_r(x10, t7);
				let t93 = x9 & t92;
				let t94 = t72 & t93;
				{
					res = bsl_r(t94, t6, res);
					live = live & !t94;
				}
				let t95 = t72 & live;
				if any(&t95) {
					let mut t96 = Z2;
					let t97 = t95 & x9;
					let t98 = t95 & !x9;
					if any(&t97) {
						let t99 = ix_on(t97, t0);
						let t100 = ld_u64(x0b as *const u8, t99, 88);
						let t101: R<2>;
						let t102 = bits(&t97);
						if t102.count_ones() <= 2 {
							let t103 = words4(t100);
							let t104 = words2(x10);
							let mut t105 = [0u32; 8];
							let mut t106 = t102;
							while t106 != 0 {
								let j = t106.trailing_zeros() as usize;
								t106 &= t106 - 1;
								let t107 = ifee354f3b36d2602(l, lid0, splat(u32::MAX), ((t103[8 + j] as u64) << 32 | t103[j] as u64) as usize as *const u8, t104[j]);
								t105[j] = vgetq_lane_u32::<0>(t107[0]);
							}
							t101 = regs2(t105);
						} else {
							t101 = icc4964c5f18c2c5d(l, lid0, t97, t100, x10);
						}
						t96 = bsl_r(t97, t101, t96);
					}
					{
						t96 = bsl_r(t98, t6, t96);
					}
					x11 = t96;
					let t108 = ix_on(t95, t0);
					let t109 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t108, 88);
					let t110: R<2>;
					let t111 = bits(&t95);
					if t111.count_ones() <= 2 {
						let t112 = words4(t109);
						let t113 = words2(x5);
						let mut t114 = [0u32; 8];
						let mut t115 = t111;
						while t115 != 0 {
							let j = t115.trailing_zeros() as usize;
							t115 &= t115 - 1;
							let t116: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
							let t117 = i2a5caffcd67de917(l, lid0, splat(u32::MAX), ((t112[8 + j] as u64) << 32 | t112[j] as u64) as usize as *const u8, t116, t113[j]);
							t114[j] = t117;
						}
						t110 = regs2(t114);
					} else {
						t110 = ie2683c70c839e9cc(l, lid0, t95, t109, x0b.wrapping_add(40u64 as usize), x0i, x5);
					}
					x12 = t110;
					let t118 = ix_on(t95, t0);
					let t119 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t118, 88);
					let t120: R<2>;
					let t121 = bits(&t95);
					if t121.count_ones() <= 2 {
						let t122 = words4(t119);
						let t123 = words2(x1);
						let mut t124 = [0u32; 8];
						let mut t125 = t121;
						while t125 != 0 {
							let j = t125.trailing_zeros() as usize;
							t125 &= t125 - 1;
							let t126 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), ((t122[8 + j] as u64) << 32 | t122[j] as u64) as usize as *const u8, t123[j]);
							t124[j] = t126;
						}
						t120 = regs2(t124);
					} else {
						t120 = i781c451ddbdf025e(l, lid0, t95, t119, x1);
					}
					let t127 = splat(3u32);
					let t128 = ceq_r(t120, t127);
					let t129 = t95 & t128;
					let mut t130: R<2> = t128;
					if any(&t129) {
						let t131 = ix_on(t129, t0);
						let t132 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t131, 88);
						let t133 = ix_on(t129, t0);
						let t134 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t133, 88);
						let t135 = ix_on(t129, t0);
						let t136 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t135, 88);
						let t137: R<2>;
						let t138 = bits(&t129);
						if t138.count_ones() <= 2 {
							let t139 = words4(t134);
							let t140 = words2(t136);
							let mut t141 = [0u32; 8];
							let mut t142 = t138;
							while t142 != 0 {
								let j = t142.trailing_zeros() as usize;
								t142 &= t142 - 1;
								let t143 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), ((t139[8 + j] as u64) << 32 | t139[j] as u64) as usize as *const u8, t140[j], 2u32);
								t141[j] = t143;
							}
							t137 = regs2(t141);
						} else {
							t137 = i3440cf059c1b5924(l, lid0, t129, t134, t136, t19);
						}
						let t144: R<2> = lo(t137);
						let t145 = t132 + cat_w(t144, Z2);
						let t146 = lda_u32(t145, t129);
						let t147 = splat(0i32 as u32);
						let t148: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(t146[r]), vreinterpretq_s32_u32(t147[r]))));
						t130 = bsl_r(t129, t148, t130);
					}
					x13 = t130;
					let t149 = i447987eb13481ec4(l, lid0, t95, x0b, x0i, x1, x5, x7);
					x15 = i56a6a7bd24557f6d(l, lid0, t95, t149.as_ptr() as *const u8, 0u32);
					let mut t150 = t95;
					loop {
						let t151 = cne_r(x15, t7);
						t150 = t150 & t151;
						if !any(&t150) { break; }
						let mut t152 = Z2;
						let t153 = t150 & x9;
						let mut t154: R<2> = x9;
						if any(&t153) {
							let t155 = cge_r(x15, x11);
							let t156 = t153 & !t155;
							let mut t157: R<2> = t155;
							if any(&t156) {
								let t158 = ix_on(t156, t0);
								let t159 = ld_u64(x0b as *const u8, t158, 88);
								let t160 = ifd16ebe0544f57d1(l, lid0, t156, t159, x10, x15);
								let t161 = !t160;
								t157 = bsl_r(t156, t161, t157);
							}
							t154 = bsl_r(t153, t157, t154);
						}
						let t162 = t150 & t154;
						if any(&t162) {
							t152 = t152 | t162;
						}
						let t163: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t150[r], live[r]), t152[r])));
						if any(&t163) {
							let t164 = i1fd3d70bbf0303a8(l, lid0, t163, x0b, x0i, x1, x5, x7, x15);
							let t165 = !t164;
							let t166 = t163 & t165;
							if any(&t166) {
								t152 = t152 | t166;
							}
							let t167: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t163[r], live[r]), t152[r])));
							if any(&t167) {
								let t168 = cne_r(x12, t7);
								let t169 = t167 & t168;
								let mut t170: R<2> = t168;
								if any(&t169) {
									let t171 = ix_on(t169, t0);
									let t172 = ld_u64(x0b as *const u8, t171, 88);
									let t173 = ix_on(t169, t0);
									let t174 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t173, 88);
									let t175 = i147756d3b1f918a6(l, lid0, t169, t172, t174, x0b.wrapping_add(40u64 as usize), x0i, x5, x12, x7, x15, x13);
									let t176 = !t175;
									t170 = bsl_r(t169, t176, t170);
								}
								let t177 = t167 & t170;
								if any(&t177) {
									t152 = t152 | t177;
								}
								let t178: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t167[r], live[r]), t152[r])));
								if any(&t178) {
									let t179: R<2>;
									let t180 = bits(&t178);
									if t180.count_ones() <= 2 {
										let t181 = words2(x1);
										let t182 = words2(x15);
										let t183 = words4(x3);
										let t184 = words2(x4);
										let t185 = words2(x6);
										let mut t186 = [0u32; 8];
										let mut t187 = t180;
										while t187 != 0 {
											let j = t187.trailing_zeros() as usize;
											t187 &= t187 - 1;
											let t188 = ibb76d9f04fa9ab38(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t181[j], t182[j], 1i32, ((t183[8 + j] as u64) << 32 | t183[j] as u64) as usize as *const u8, t184[j], t185[j]);
											t186[j] = t188;
										}
										t179 = regs2(t186);
									} else {
										let t189 = splat(1i32 as u32);
										t179 = i4bf9c5552f1e3c80(l, lid0, t178, x0b, x0i, x1, x15, t189, x3, x4, x6);
									}
									x6 = bsl_r(t178, t179, x6);
									if x2 {
										res = bsl_r(t178, x6, res);
										live = live & !t178;
									}
								}
							}
						}
						let t190 = t150 & live;
						let t191 = i56a6a7bd24557f6d(l, lid0, t190, t149.as_ptr() as *const u8, 0u32);
						x15 = bsl_r(t190, t191, x15);
						t150 = t150 & live;
					}
					let t192 = t95 & live;
					if any(&t192) {
						let t193 = cne_r(x12, t7);
						let mut t194 = Z2;
						let t195 = t192 & t193;
						let t196 = t192 & !t193;
						if any(&t195) {
							let t197 = i2fbfd5fa2447973f(l, lid0, t195, x0b, x0i, x1, x12, x2, x3, x4, x6);
							t194 = bsl_r(t195, t197, t194);
						}
						{
							t194 = bsl_r(t196, x6, t194);
						}
						res = bsl_r(t192, t194, res);
						live = live & !t192;
					}
				}
			}
		}
		if any(&live) {
			let t198 = ix_on(live, t0);
			let t199 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t198, 88);
			let t200: R<2>;
			let t201 = bits(&live);
			if t201.count_ones() <= 2 {
				let t202 = words4(t199);
				let t203 = words2(x5);
				let mut t204 = [0u32; 8];
				let mut t205 = t201;
				while t205 != 0 {
					let j = t205.trailing_zeros() as usize;
					t205 &= t205 - 1;
					let t206: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
					let t207 = i7c39b2c8a27be3d3(l, lid0, splat(u32::MAX), ((t202[8 + j] as u64) << 32 | t202[j] as u64) as usize as *const u8, t206, t203[j]);
					t204[j] = t207;
				}
				t200 = regs2(t204);
			} else {
				t200 = iefb6063232ccadc4(l, lid0, live, t199, x0b.wrapping_add(40u64 as usize), x0i, x5);
			}
			x16 = t200;
			let t208 = cne_r(x16, t7);
			let t209 = live & t208;
			if any(&t209) {
				let t210: R<2>;
				let t211 = bits(&t209);
				if t211.count_ones() <= 2 {
					let t212 = words2(x16);
					let mut t213 = [0u32; 8];
					let mut t214 = t211;
					while t214 != 0 {
						let j = t214.trailing_zeros() as usize;
						t214 &= t214 - 1;
						let t215: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
						let t216 = i96e579cacd6ed857(l, lid0, splat(u32::MAX), t215, t212[j]);
						t213[j] = t216;
					}
					t210 = regs2(t213);
				} else {
					t210 = id2bda353cec2ecde(l, lid0, t209, x0b.wrapping_add(40u64 as usize), x0i, x16);
				}
				x17 = t210;
				let t217: R<2>;
				let t218 = bits(&t209);
				if t218.count_ones() <= 2 {
					let t219 = words2(x16);
					let mut t220 = [0u32; 8];
					let mut t221 = t218;
					while t221 != 0 {
						let j = t221.trailing_zeros() as usize;
						t221 &= t221 - 1;
						let t222: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
						let t223 = i88757a78aa575d89(l, lid0, splat(u32::MAX), t222, t219[j]);
						t220[j] = t223;
					}
					t217 = regs2(t220);
				} else {
					t217 = ie6a3b9b1f90e0f17(l, lid0, t209, x0b.wrapping_add(40u64 as usize), x0i, x16);
				}
				x18 = t217;
				let t224 = cge_r(x17, x18);
				let t225 = t209 & t224;
				{
					res = bsl_r(t225, t6, res);
					live = live & !t225;
				}
				let t226 = t209 & live;
				if any(&t226) {
					let t227 = ix_on(t226, t0);
					let t228 = ld_u64(x0b as *const u8, t227, 88);
					let t229: R<4>;
					let t230 = bits(&t226);
					if t230.count_ones() <= 2 {
						let t231 = words4(t228);
						let t232 = words2(x16);
						let mut t233 = [0u32; 16];
						let mut t234 = t230;
						while t234 != 0 {
							let j = t234.trailing_zeros() as usize;
							t234 &= t234 - 1;
							let t235: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
							let t236 = i1ad727a5708afe63(l, lid0, splat(u32::MAX), ((t231[8 + j] as u64) << 32 | t231[j] as u64) as usize as *const u8, t235, t232[j]);
							let t237: u64 = t236 as usize as u64;
							t233[j] = t237 as u32;
							t233[8 + j] = (t237 >> 32) as u32;
						}
						t229 = regs4(t233);
					} else {
						t229 = ie66122626463e28e(l, lid0, t226, t228, x0b.wrapping_add(40u64 as usize), x0i, x16);
					}
					x19 = t229;
					let t238 = addrs_w(x19, t226);
					x20 = x17;
					let mut t239 = t226;
					loop {
						let t240 = clt_r(x20, x18);
						t239 = t239 & t240;
						if !any(&t239) { break; }
						let mut t241 = Z2;
						let t242 = ix_on(t239, t0);
						let t243 = ld_u64(x0b as *const u8, t242, 88);
						let t244: R<4>;
						let t245 = bits(&t239);
						if t245.count_ones() <= 2 {
							let t246 = words4(t243);
							let mut t247 = [0u32; 16];
							let mut t248 = t245;
							while t248 != 0 {
								let j = t248.trailing_zeros() as usize;
								t248 &= t248 - 1;
								let t249 = id5db5c6602de181a(l, lid0, splat(u32::MAX), ((t246[8 + j] as u64) << 32 | t246[j] as u64) as usize as *const u8);
								let t250: u64 = t249 as usize as u64;
								t247[j] = t250 as u32;
								t247[8 + j] = (t250 >> 32) as u32;
							}
							t244 = regs4(t247);
						} else {
							t244 = i2f5f39f1efc582e8(l, lid0, t239, t243);
						}
						i2d4adda9c378ce6a(l, lid0, t239, t244, 1u32);
						let t251 = i9bb4786d1374a36a(l, lid0, t239, x0b, x0i, x1, x19, x20);
						let t252 = !t251;
						let t253 = t239 & t252;
						if any(&t253) {
							t241 = t241 | t253;
						}
						let t254: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t239[r], live[r]), t241[r])));
						if any(&t254) {
							let t255: R<2>;
							let t256 = bits(&t254);
							if t256.count_ones() <= 2 {
								let t257 = words4(x19);
								let t258 = words2(x20);
								let mut t259 = [0u32; 8];
								let mut t260 = t256;
								while t260 != 0 {
									let j = t260.trailing_zeros() as usize;
									t260 &= t260 - 1;
									let t261 = i529b6981f76f2f69(l, lid0, splat(u32::MAX), ((t257[8 + j] as u64) << 32 | t257[j] as u64) as usize as *const u8, t258[j]);
									t259[j] = t261 as u32;
								}
								t255 = regs2(t259);
							} else {
								t255 = i3a9a1e2bf6fa96be(l, lid0, t254, x19, x20);
							}
							let t262: R<2>;
							let t263 = bits(&t254);
							if t263.count_ones() <= 2 {
								let t264 = words2(x1);
								let t265 = words2(x20);
								let t266 = words2(t255);
								let t267 = words4(x3);
								let t268 = words2(x4);
								let t269 = words2(x6);
								let mut t270 = [0u32; 8];
								let mut t271 = t263;
								while t271 != 0 {
									let j = t271.trailing_zeros() as usize;
									t271 &= t271 - 1;
									let t272 = ibb76d9f04fa9ab38(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t264[j], t265[j], t266[j] as i32, ((t267[8 + j] as u64) << 32 | t267[j] as u64) as usize as *const u8, t268[j], t269[j]);
									t270[j] = t272;
								}
								t262 = regs2(t270);
							} else {
								t262 = i4bf9c5552f1e3c80(l, lid0, t254, x0b, x0i, x1, x20, t255, x3, x4, x6);
							}
							x6 = bsl_r(t254, t262, x6);
							if x2 {
								res = bsl_r(t254, x6, res);
								live = live & !t254;
							}
						}
						let t273 = t239 & live;
						let t274 = x20;
						x20 = x20 - t273;
						t239 = t239 & live;
					}
					let t275 = t226 & live;
					if any(&t275) {
						res = bsl_r(t275, x6, res);
						live = live & !t275;
					}
				}
			}
			if any(&live) {
				let t276: R<2>;
				let t277 = bits(&live);
				if t277.count_ones() <= 2 {
					let mut t278 = [0u32; 8];
					let mut t279 = t277;
					while t279 != 0 {
						let j = t279.trailing_zeros() as usize;
						t279 &= t279 - 1;
						let t280: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
						let t281 = i42e73497ad22bcfd(l, lid0, splat(u32::MAX), t280);
						t278[j] = if t281 { u32::MAX } else { 0 };
					}
					t276 = regs2(t278);
				} else {
					t276 = i794d36bde36f8a6e(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i);
				}
				let t282 = !t276;
				let t283 = live & t282;
				{
					res = bsl_r(t283, t6, res);
					live = live & !t283;
				}
				if any(&live) {
					let t284 = ix_on(live, t0);
					let t285 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t284, 88);
					let t286: R<2>;
					let t287 = bits(&live);
					if t287.count_ones() <= 2 {
						let t288 = words4(t285);
						let t289 = words2(x5);
						let mut t290 = [0u32; 8];
						let mut t291 = t287;
						while t291 != 0 {
							let j = t291.trailing_zeros() as usize;
							t291 &= t291 - 1;
							let t292 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t288[8 + j] as u64) << 32 | t288[j] as u64) as usize as *const u8, t289[j], 2u32);
							t290[j] = t292;
						}
						t286 = regs2(t290);
					} else {
						t286 = iac98e9ce7091c25a(l, lid0, live, t285, x5, 2u32);
					}
					x21 = bsl_r(live, t286, x21);
					let t293 = ix_on(live, t0);
					let t294 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t293, 88);
					let t295: R<2>;
					let t296 = bits(&live);
					if t296.count_ones() <= 2 {
						let t297 = words4(t294);
						let t298 = words2(x5);
						let mut t299 = [0u32; 8];
						let mut t300 = t296;
						while t300 != 0 {
							let j = t300.trailing_zeros() as usize;
							t300 &= t300 - 1;
							let t301 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t297[8 + j] as u64) << 32 | t297[j] as u64) as usize as *const u8, t298[j], 3u32);
							t299[j] = t301;
						}
						t295 = regs2(t299);
					} else {
						t295 = iac98e9ce7091c25a(l, lid0, live, t294, x5, 3u32);
					}
					x22 = t295;
					let t302 = ix_on(live, t0);
					let t303 = ld_u64(x0b as *const u8, t302, 88);
					let t304: R<2>;
					let t305 = bits(&live);
					if t305.count_ones() <= 2 {
						let t306 = words4(t303);
						let t307 = words2(x21);
						let mut t308 = [0u32; 8];
						let mut t309 = t305;
						while t309 != 0 {
							let j = t309.trailing_zeros() as usize;
							t309 &= t309 - 1;
							let t310 = ifee354f3b36d2602(l, lid0, splat(u32::MAX), ((t306[8 + j] as u64) << 32 | t306[j] as u64) as usize as *const u8, t307[j]);
							t308[j] = vgetq_lane_u32::<0>(t310[0]);
						}
						t304 = regs2(t308);
					} else {
						t304 = icc4964c5f18c2c5d(l, lid0, live, t303, x21);
					}
					x23 = t304;
					let t311 = ix_on(live, t0);
					let t312 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t311, 88);
					let t313: R<2>;
					let t314 = bits(&live);
					if t314.count_ones() <= 2 {
						let t315 = words4(t312);
						let t316 = words2(x1);
						let mut t317 = [0u32; 8];
						let mut t318 = t314;
						while t318 != 0 {
							let j = t318.trailing_zeros() as usize;
							t318 &= t318 - 1;
							let t319 = ia5d73a627542e81d(l, lid0, splat(u32::MAX), ((t315[8 + j] as u64) << 32 | t315[j] as u64) as usize as *const u8, t316[j]);
							t317[j] = if t319 { u32::MAX } else { 0 };
						}
						t313 = regs2(t317);
					} else {
						t313 = i263e13c2604cb973(l, lid0, live, t312, x1);
					}
					let mut t320 = Z2;
					let t321 = live & t313;
					let t322 = live & !t313;
					{
						let t323 = splat((-1i32) as u32);
						t320 = bsl_r(t321, t323, t320);
					}
					{
						let t324 = splat(1i32 as u32);
						t320 = bsl_r(t322, t324, t320);
					}
					x24 = t320;
					let t325: R<2>;
					let t326 = bits(&live);
					if t326.count_ones() <= 2 {
						let mut t327 = [0u32; 8];
						let mut t328 = t326;
						while t328 != 0 {
							let j = t328.trailing_zeros() as usize;
							t328 &= t328 - 1;
							let t329 = ife18e799b38e75b0(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)));
							t327[j] = vgetq_lane_u32::<0>(t329[0]);
						}
						t325 = regs2(t327);
					} else {
						t325 = i48b4841372ac79e4(l, lid0, live, x0b, x0i);
					}
					x25 = bsl_r(live, t325, x25);
					let t330: R<2>;
					let t331 = bits(&live);
					if t331.count_ones() <= 2 {
						let t332 = words2(x24);
						let t333 = words2(x25);
						let mut t334 = [0u32; 8];
						let mut t335 = t331;
						while t335 != 0 {
							let j = t335.trailing_zeros() as usize;
							t335 &= t335 - 1;
							let t336: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
							let t337 = i3bf1a4d00f9b7fff(l, lid0, splat(u32::MAX), t336, t332[j] as i32, t333[j] != 0);
							t334[j] = if t337 { u32::MAX } else { 0 };
						}
						t330 = regs2(t334);
					} else {
						t330 = icf08129370bd50b9(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, x24, x25);
					}
					x26 = t330;
					let t338: R<2> = R(core::array::from_fn(|r| vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[r])))));
					let t339: R<2>;
					let t340 = bits(&live);
					if t340.count_ones() <= 2 {
						let t341 = words2(t338);
						let t342 = words2(x25);
						let mut t343 = [0u32; 8];
						let mut t344 = t340;
						while t344 != 0 {
							let j = t344.trailing_zeros() as usize;
							t344 &= t344 - 1;
							let t345: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
							let t346 = i3bf1a4d00f9b7fff(l, lid0, splat(u32::MAX), t345, t341[j] as i32, t342[j] != 0);
							t343[j] = if t346 { u32::MAX } else { 0 };
						}
						t339 = regs2(t343);
					} else {
						t339 = icf08129370bd50b9(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, t338, x25);
					}
					x27 = t339;
					let t347 = ceq_r(x22, t7);
					let t348 = live & t347;
					if any(&t348) {
						let t349 = ceq_r(x21, t7);
						let t350 = !x27;
						let t351 = t349 | t350;
						let t352 = t348 & t351;
						{
							res = bsl_r(t352, t6, res);
							live = live & !t352;
						}
						let t353 = t348 & live;
						if any(&t353) {
							let t354 = ix_on(t353, t0);
							let t355 = ld_u64(x0b as *const u8, t354, 88);
							let t356 = id8454b1d175a0c9b(l, lid0, t353, t355, x21);
							x29 = i56a6a7bd24557f6d(l, lid0, t353, t356.as_ptr() as *const u8, 0u32);
							let mut t357 = t353;
							loop {
								let t358 = cne_r(x29, t7);
								t357 = t357 & t358;
								if !any(&t357) { break; }
								let mut t359 = Z2;
								let t360 = i1fd3d70bbf0303a8(l, lid0, t357, x0b, x0i, x1, x5, x21, x29);
								let t361 = !t360;
								let t362 = t357 & !t361;
								let mut t363: R<2> = t361;
								if any(&t362) {
									let t364 = ia2f219ba184a1f72(l, lid0, t362, x0b, x0i, x1, x5, x29, -1i32);
									let t365 = !t364;
									t363 = bsl_r(t362, t365, t363);
								}
								let t366 = t357 & t363;
								if any(&t366) {
									t359 = t359 | t366;
								}
								let t367: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t357[r], live[r]), t359[r])));
								if any(&t367) {
									let t368: R<2> = R(core::array::from_fn(|r| vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[r])))));
									let t369: R<2>;
									let t370 = bits(&t367);
									if t370.count_ones() <= 2 {
										let t371 = words2(x1);
										let t372 = words2(x29);
										let t373 = words2(t368);
										let t374 = words4(x3);
										let t375 = words2(x4);
										let t376 = words2(x6);
										let mut t377 = [0u32; 8];
										let mut t378 = t370;
										while t378 != 0 {
											let j = t378.trailing_zeros() as usize;
											t378 &= t378 - 1;
											let t379 = ibb76d9f04fa9ab38(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t371[j], t372[j], t373[j] as i32, ((t374[8 + j] as u64) << 32 | t374[j] as u64) as usize as *const u8, t375[j], t376[j]);
											t377[j] = t379;
										}
										t369 = regs2(t377);
									} else {
										t369 = i4bf9c5552f1e3c80(l, lid0, t367, x0b, x0i, x1, x29, t368, x3, x4, x6);
									}
									x6 = bsl_r(t367, t369, x6);
									if x2 {
										res = bsl_r(t367, x6, res);
										live = live & !t367;
									}
								}
								let t380 = t357 & live;
								let t381 = i56a6a7bd24557f6d(l, lid0, t380, t356.as_ptr() as *const u8, 0u32);
								x29 = bsl_r(t380, t381, x29);
								t357 = t357 & live;
							}
							let t382 = t353 & live;
							if any(&t382) {
								res = bsl_r(t382, x6, res);
								live = live & !t382;
							}
						}
					}
					if any(&live) {
						let t383 = ix_on(live, t0);
						let t384 = ld_u64(x0b as *const u8, t383, 88);
						let t385: R<4>;
						let t386 = bits(&live);
						if t386.count_ones() <= 2 {
							let t387 = words4(t384);
							let mut t388 = [0u32; 16];
							let mut t389 = t386;
							while t389 != 0 {
								let j = t389.trailing_zeros() as usize;
								t389 &= t389 - 1;
								let t390 = id5db5c6602de181a(l, lid0, splat(u32::MAX), ((t387[8 + j] as u64) << 32 | t387[j] as u64) as usize as *const u8);
								let t391: u64 = t390 as usize as u64;
								t388[j] = t391 as u32;
								t388[8 + j] = (t391 >> 32) as u32;
							}
							t385 = regs4(t388);
						} else {
							t385 = i2f5f39f1efc582e8(l, lid0, live, t384);
						}
						x30 = t385;
						let t392 = addrs_w(x30, live);
						x31 = bsl_r(live, x23, x31);
						let mut t393 = Z2;
						let t394 = live & x26;
						let t395 = live & !x26;
						if any(&t394) {
							let t396 = ix_on(t394, t0);
							let t397 = ld_u64(x0b as *const u8, t396, 88);
							let t398: R<2>;
							let t399 = bits(&t394);
							if t399.count_ones() <= 2 {
								let t400 = words4(t397);
								let t401 = words2(x22);
								let mut t402 = [0u32; 8];
								let mut t403 = t399;
								while t403 != 0 {
									let j = t403.trailing_zeros() as usize;
									t403 &= t403 - 1;
									let t404 = ifee354f3b36d2602(l, lid0, splat(u32::MAX), ((t400[8 + j] as u64) << 32 | t400[j] as u64) as usize as *const u8, t401[j]);
									t402[j] = vgetq_lane_u32::<0>(t404[0]);
								}
								t398 = regs2(t402);
							} else {
								t398 = icc4964c5f18c2c5d(l, lid0, t394, t397, x22);
							}
							t393 = bsl_r(t394, t398, t393);
						}
						{
							t393 = bsl_r(t395, x23, t393);
						}
						x32 = bsl_r(live, t393, x32);
						let mut t405 = live;
						loop {
							let t406 = clt_r(x31, x32);
							t405 = t405 & t406;
							if !any(&t405) { break; }
							let mut t407 = Z2;
							i2d4adda9c378ce6a(l, lid0, t405, x30, 1u32);
							let t408 = ix_on(t405, t0);
							let t409 = ld_u64(x0b as *const u8, t408, 88);
							let t410 = ifd16ebe0544f57d1(l, lid0, t405, t409, x22, x31);
							let t411 = !t410;
							let t412 = t405 & !t411;
							let mut t413: R<2> = t411;
							if any(&t412) {
								let t414 = i1fd3d70bbf0303a8(l, lid0, t412, x0b, x0i, x1, x5, x22, x31);
								let t415 = !t414;
								t413 = bsl_r(t412, t415, t413);
							}
							let t416 = t405 & !t413;
							let mut t417: R<2> = t413;
							if any(&t416) {
								let t418 = ia2f219ba184a1f72(l, lid0, t416, x0b, x0i, x1, x5, x31, 1i32);
								let t419 = !t418;
								t417 = bsl_r(t416, t419, t417);
							}
							let t420 = t405 & t417;
							if any(&t420) {
								t407 = t407 | t420;
							}
							let t421: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t405[r], live[r]), t407[r])));
							if any(&t421) {
								let t422: R<2>;
								let t423 = bits(&t421);
								if t423.count_ones() <= 2 {
									let t424 = words2(x1);
									let t425 = words2(x31);
									let t426 = words2(x24);
									let t427 = words4(x3);
									let t428 = words2(x4);
									let t429 = words2(x6);
									let mut t430 = [0u32; 8];
									let mut t431 = t423;
									while t431 != 0 {
										let j = t431.trailing_zeros() as usize;
										t431 &= t431 - 1;
										let t432 = ibb76d9f04fa9ab38(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t424[j], t425[j], t426[j] as i32, ((t427[8 + j] as u64) << 32 | t427[j] as u64) as usize as *const u8, t428[j], t429[j]);
										t430[j] = t432;
									}
									t422 = regs2(t430);
								} else {
									t422 = i4bf9c5552f1e3c80(l, lid0, t421, x0b, x0i, x1, x31, x24, x3, x4, x6);
								}
								x6 = bsl_r(t421, t422, x6);
								if x2 {
									res = bsl_r(t421, x6, res);
									live = live & !t421;
								}
							}
							let t433 = t405 & live;
							let t434 = x31;
							x31 = x31 - t433;
							t405 = t405 & live;
						}
						if any(&live) {
							let t435 = ceq_r(x21, t7);
							let t436 = !x27;
							let t437 = t435 | t436;
							let t438 = live & t437;
							{
								res = bsl_r(t438, x6, res);
								live = live & !t438;
							}
							if any(&live) {
								x33 = bsl_r(live, x22, x33);
								let mut t439 = live;
								loop {
									let t440 = cne_r(x33, t7);
									let t441 = cne_r(x33, x21);
									let t442 = t440 & t441;
									t439 = t439 & t442;
									if !any(&t439) { break; }
									let t443 = ix_on(t439, t0);
									let t444 = ld_u64(x0b as *const u8, t443, 88);
									let t445 = ief9a5e5d927dcf60(l, lid0, t439, t444, x33);
									let t446 = iota(0u32);
									let t447 = ix_on(t439, t446);
									let t448 = ld_u32((t445.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t447, 80);
									x33 = bsl_r(t439, t448, x33);
								}
								let t449 = ceq_r(x33, x21);
								let t450 = live & t449;
								if any(&t450) {
									x33 = x22;
									let mut t451 = t450;
									loop {
										let t452 = cne_r(x33, x21);
										t451 = t451 & t452;
										if !any(&t451) { break; }
										let mut t453 = Z2;
										let t454 = ix_on(t451, t0);
										let t455 = ld_u64(x0b as *const u8, t454, 88);
										let t456 = ief9a5e5d927dcf60(l, lid0, t451, t455, x33);
										x35 = 0u32;
										let t457: R<2>;
										let t458 = bits(&t451);
										if t458.count_ones() <= 2 {
											let mut t459 = [0u32; 8];
											let mut t460 = t458;
											while t460 != 0 {
												let j = t460.trailing_zeros() as usize;
												t460 &= t460 - 1;
												let t461: *const u8 = ((t456.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
												let t462 = i81b359a77dc94dac(l, lid0, splat(u32::MAX), t461);
												t459[j] = t462;
											}
											t457 = regs2(t459);
										} else {
											t457 = i3236d08c000a06c2(l, lid0, t451, t456.as_ptr() as *const u8, 0u32);
										}
										x36 = t457;
										let mut t463 = t451;
										loop {
											let t464 = splat(x35);
											let t465 = clt_r(t464, x36);
											t463 = t463 & t465;
											if !any(&t463) { break; }
											let mut t466 = Z2;
											i2d4adda9c378ce6a(l, lid0, t463, x30, 1u32);
											let t467 = ix_on(t463, t0);
											let t468 = ld_u64(x0b as *const u8, t467, 88);
											let t469 = splat(x35);
											x37 = i14c9de3846752a5a(l, lid0, t463, t468, t456.as_ptr() as *const u8, 0u32, t469);
											let t470 = ceq_r(x37, t7);
											let t471 = cge_r(x37, x23);
											let t472 = t470 | t471;
											let t473 = t463 & !t472;
											let mut t474: R<2> = t472;
											if any(&t473) {
												let t475 = ix_on(t473, t0);
												let t476 = ld_u64(x0b as *const u8, t475, 88);
												let t477 = iota(0u32);
												let t478 = ix_on(t473, t477);
												let t479 = ld_u32((t456.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t478, 80);
												let t480 = ifd16ebe0544f57d1(l, lid0, t473, t476, t479, x37);
												let t481 = !t480;
												t474 = bsl_r(t473, t481, t474);
											}
											let t482 = t463 & !t474;
											let mut t483: R<2> = t474;
											if any(&t482) {
												let t484 = i1fd3d70bbf0303a8(l, lid0, t482, x0b, x0i, x1, x5, x21, x37);
												let t485 = !t484;
												t483 = bsl_r(t482, t485, t483);
											}
											let t486 = t463 & !t483;
											let mut t487: R<2> = t483;
											if any(&t486) {
												let t488 = ia2f219ba184a1f72(l, lid0, t486, x0b, x0i, x1, x5, x37, -1i32);
												let t489 = !t488;
												t487 = bsl_r(t486, t489, t487);
											}
											let t490 = t463 & t487;
											if any(&t490) {
												t466 = t466 | t490;
											}
											let t491: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t463[r], live[r]), t466[r])));
											if any(&t491) {
												let t492: R<2> = R(core::array::from_fn(|r| vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[r])))));
												let t493: R<2>;
												let t494 = bits(&t491);
												if t494.count_ones() <= 2 {
													let t495 = words2(x1);
													let t496 = words2(x37);
													let t497 = words2(t492);
													let t498 = words4(x3);
													let t499 = words2(x4);
													let t500 = words2(x6);
													let mut t501 = [0u32; 8];
													let mut t502 = t494;
													while t502 != 0 {
														let j = t502.trailing_zeros() as usize;
														t502 &= t502 - 1;
														let t503 = ibb76d9f04fa9ab38(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t495[j], t496[j], t497[j] as i32, ((t498[8 + j] as u64) << 32 | t498[j] as u64) as usize as *const u8, t499[j], t500[j]);
														t501[j] = t503;
													}
													t493 = regs2(t501);
												} else {
													t493 = i4bf9c5552f1e3c80(l, lid0, t491, x0b, x0i, x1, x37, t492, x3, x4, x6);
												}
												x6 = bsl_r(t491, t493, x6);
												if x2 {
													res = bsl_r(t491, x6, res);
													live = live & !t491;
												}
											}
											let t504 = t463 & live;
											let t505 = x35;
											x35 = x35.wrapping_add(1u32);
											t463 = t463 & live;
										}
										let t506: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t451[r], live[r]), t453[r])));
										if any(&t506) {
											let t507 = iota(0u32);
											let t508 = ix_on(t506, t507);
											let t509 = ld_u32((t456.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t508, 80);
											x33 = bsl_r(t506, t509, x33);
										}
										let t510 = t451 & live;
										t451 = t451 & live;
									}
									let t511 = t450 & live;
									if any(&t511) {
										res = bsl_r(t511, x6, res);
										live = live & !t511;
									}
								}
								if any(&live) {
									x38 = 0u32;
									let mut t512 = live;
									loop {
										let t513 = splat(x38);
										let t514 = clt_r(t513, x23);
										t512 = t512 & t514;
										if !any(&t512) { break; }
										let mut t515 = Z2;
										i2d4adda9c378ce6a(l, lid0, t512, x30, 1u32);
										let t516 = ix_on(t512, t0);
										let t517 = ld_u64(x0b as *const u8, t516, 88);
										let t518 = splat(x38);
										let t519 = ifd16ebe0544f57d1(l, lid0, t512, t517, x21, t518);
										let t520 = !t519;
										let t521 = t512 & !t520;
										let mut t522: R<2> = t520;
										if any(&t521) {
											let t523 = ix_on(t521, t0);
											let t524 = ld_u64(x0b as *const u8, t523, 88);
											let t525 = splat(x38);
											let t526 = ifd16ebe0544f57d1(l, lid0, t521, t524, x22, t525);
											t522 = bsl_r(t521, t526, t522);
										}
										let t527 = t512 & !t522;
										let mut t528: R<2> = t522;
										if any(&t527) {
											let t529 = splat(x38);
											let t530 = i1fd3d70bbf0303a8(l, lid0, t527, x0b, x0i, x1, x5, x21, t529);
											let t531 = !t530;
											t528 = bsl_r(t527, t531, t528);
										}
										let t532 = t512 & !t528;
										let mut t533: R<2> = t528;
										if any(&t532) {
											let t534 = splat(x38);
											let t535 = ia2f219ba184a1f72(l, lid0, t532, x0b, x0i, x1, x5, t534, -1i32);
											let t536 = !t535;
											t533 = bsl_r(t532, t536, t533);
										}
										let t537 = t512 & t533;
										if any(&t537) {
											t515 = t515 | t537;
										}
										let t538: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t512[r], live[r]), t515[r])));
										if any(&t538) {
											let t539: R<2> = R(core::array::from_fn(|r| vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[r])))));
											let t540: R<2>;
											let t541 = bits(&t538);
											if t541.count_ones() <= 2 {
												let t542 = words2(x1);
												let t543 = words2(t539);
												let t544 = words4(x3);
												let t545 = words2(x4);
												let t546 = words2(x6);
												let mut t547 = [0u32; 8];
												let mut t548 = t541;
												while t548 != 0 {
													let j = t548.trailing_zeros() as usize;
													t548 &= t548 - 1;
													let t549 = ibb76d9f04fa9ab38(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t542[j], x38, t543[j] as i32, ((t544[8 + j] as u64) << 32 | t544[j] as u64) as usize as *const u8, t545[j], t546[j]);
													t547[j] = t549;
												}
												t540 = regs2(t547);
											} else {
												let t550 = splat(x38);
												t540 = i4bf9c5552f1e3c80(l, lid0, t538, x0b, x0i, x1, t550, t539, x3, x4, x6);
											}
											x6 = bsl_r(t538, t540, x6);
											if x2 {
												res = bsl_r(t538, x6, res);
												live = live & !t538;
											}
										}
										let t551 = t512 & live;
										let t552 = x38;
										x38 = x38.wrapping_add(1u32);
										t512 = t512 & live;
									}
									if any(&live) {
										res = bsl_r(live, x6, res);
										live = live & !live;
									}
								}
							}
						}
					}
				}
			}
		}
	}
	res
}

/// `fx_runs`.
pub(super) unsafe fn i5529e19255337dce(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: *const u8, x2: R<2>) -> R<4> {
    let a0: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a1: u32 = (x1.wrapping_add(24usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat(a1);
	let t1 = t0 + x2;
	let t2 = ix_on(live, t1);
	let t3 = a0 as *const u32;
	let mut t4 = Z2;
	let t5 = words2(t2);
	t4 = ldj_u32(|j| t3.add(t5[j] as usize) as *const u8);
	res = i09ae6b003498f218(l, lid0, live, x0, t4);
	return res;
}

/// `phase_place`.
pub(super) unsafe fn i552b0d9febbf6820(l: &Launch, lid0: u32, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: *const u8, x3: u32, x4: u32, x5: u32, arg8: *const u8) {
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
		let t14 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t13, 40);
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
		let t39 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), t35, x4, x5, arg8);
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
		let t46 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), t42, x4, x5, arg8);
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
			let t100 = ix_on(t47, t13);
			let t101 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t100, 40);
			let t102 = t101 + splat64(12u64);
			let t103 = lda_u32(t102, t47);
			let t104 = Z2;
			let t105 = cne_r(t103, t104);
			let t106 = t99 & t105;
			let t107 = t47 & t106;
			if any(&t107) {
				let t108 = ix_on(t107, t0);
				let t109 = ld_u64(x1b as *const u8, t108, 64);
				let t110 = ix_on(t107, t0);
				let t111 = ld_u32(x1b.wrapping_add(60u64 as usize) as *const u8, t110, 64);
				let t112 = t72 * x15;
				let t113 = t111 + t112;
				let t114: R<2> = lo(t113);
				let t115 = t109 + cat_w(t114, Z2);
				sta_u32(t115, t107, x16);
			}
			let t116 = t47 & !t106;
			if any(&t116) {
				let t117: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x11[r]), vreinterpretq_s32_u32(t33[r]))));
				let t118 = t116 & t117;
				if any(&t118) {
					x17 = 0u32;
					let t119: R<2>;
					let t120 = bits(&t118);
					if t120.count_ones() <= 2 {
						let mut t121 = [0u32; 8];
						let mut t122 = t120;
						while t122 != 0 {
							let j = t122.trailing_zeros() as usize;
							t122 &= t122 - 1;
							let t123 = i20fd5c7dce12d036(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(40)));
							t121[j] = t123;
						}
						t119 = regs2(t121);
					} else {
						t119 = i44320737b8ba6a8a(l, lid0, t118, x0b, x0i);
					}
					x18 = t119;
					let mut t124 = t118;
					loop {
						let t125 = splat(x17);
						let t126 = clt_r(t125, x18);
						t124 = t124 & t126;
						if !any(&t124) { break; }
						let t127: R<2>;
						let t128 = bits(&t124);
						if t128.count_ones() <= 2 {
							let mut t129 = [0u32; 8];
							let mut t130 = t128;
							while t130 != 0 {
								let j = t130.trailing_zeros() as usize;
								t130 &= t130 - 1;
								let t131 = ib9507f17ac7b4be4(l, lid0, splat(u32::MAX), x2);
								t129[j] = t131;
							}
							t127 = regs2(t129);
						} else {
							let t132 = ib9507f17ac7b4be4(l, lid0, t124, x2);
							t127 = splat(t132);
						}
						let t133 = splat(x17);
						let t134 = i29f65ca31f6a7bd9(l, lid0, t124, x0b, x0i, x16, t133);
						icebc6bd4484b74ed(l, lid0, t124, x2, t127, x15, x17, t134);
						let t135 = t124 & live;
						let t136 = x17;
						x17 = x17.wrapping_add(1u32);
					}
				}
			}
		}
		x7 = x7 + x12_4;
		x8 = x8 + x13_4;
		x9 = x9.wrapping_add(x5);
	}
}

/// `ix_less`.
pub(super) unsafe fn i552f5e98072c429a(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<2> {
	let mut x10: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x8, mut x9, mut x11, mut x14, mut x15] = [Z2; 8];
	let [mut x6, mut x7, mut x12, mut x13] = [Z4; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t1, 112);
	let mut t3x = [0u32; 8];
	let mut t3y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t3x.as_mut_ptr().add(4 * r), x1[r]); vst1q_u32(t3y.as_mut_ptr().add(4 * r), t2[r]); }
	for j in 0..8 { t3x[j] = (t3x[j] as u32).checked_div(t3y[j] as u32).unwrap_or(0) as u32; }
	x3 = R([vld1q_u32(t3x.as_ptr().add(0)), vld1q_u32(t3x.as_ptr().add(4))]);
	let t4 = ix_on(live, t0);
	let t5 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t4, 112);
	let mut t6x = [0u32; 8];
	let mut t6y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t6x.as_mut_ptr().add(4 * r), x2[r]); vst1q_u32(t6y.as_mut_ptr().add(4 * r), t5[r]); }
	for j in 0..8 { t6x[j] = (t6x[j] as u32).checked_div(t6y[j] as u32).unwrap_or(0) as u32; }
	x4 = R([vld1q_u32(t6x.as_ptr().add(0)), vld1q_u32(t6x.as_ptr().add(4))]);
	let t7 = cne_r(x3, x4);
	let t8 = live & t7;
	{
		let t9 = clt_r(x3, x4);
		res = bsl_r(t8, t9, res);
		live = live & !t8;
	}
	if any(&live) {
		let t10 = ix_on(live, t0);
		let t11 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t10, 112);
		let t12 = cge_r(x3, t11);
		let t13 = live & t12;
		if any(&t13) {
			let t14 = ix_on(t13, t0);
			let t15 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(32u64 as usize).wrapping_add(16u64 as usize) as *const u8, t14, 112);
			let t16 = ix_on(t13, t0);
			let t17 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t16, 112);
			let t18 = x3 - t17;
			let t19: R<2>;
			let t20 = bits(&t13);
			if t20.count_ones() <= 2 {
				let t21 = words4(t15);
				let t22 = words2(t18);
				let mut t23 = [0u32; 8];
				let mut t24 = t20;
				while t24 != 0 {
					let j = t24.trailing_zeros() as usize;
					t24 &= t24 - 1;
					let t25 = ife423366230c8253(l, lid0, splat(u32::MAX), ((t21[8 + j] as u64) << 32 | t21[j] as u64) as usize as *const u8, t22[j]);
					t23[j] = t25;
				}
				t19 = regs2(t23);
			} else {
				t19 = i01c3737e505defc3(l, lid0, t13, t15, t18);
			}
			x5 = t19;
			let t26 = ix_on(t13, t0);
			let t27 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t26, 112);
			let mut t28x = [0u32; 8];
			let mut t28y = [0u32; 8];
			for r in 0..2 { vst1q_u32(t28x.as_mut_ptr().add(4 * r), x1[r]); vst1q_u32(t28y.as_mut_ptr().add(4 * r), t27[r]); }
			for j in 0..8 { t28x[j] = (t28x[j] as u32).checked_rem(t28y[j] as u32).unwrap_or(0) as u32; }
			let t29: R<2> = R([vld1q_u32(t28x.as_ptr().add(0)), vld1q_u32(t28x.as_ptr().add(4))]);
			x6 = i86475c2069432f04(l, lid0, t13, x0b.wrapping_add(40u64 as usize), x0i, t29, x5);
			let t30 = ix_on(t13, t0);
			let t31 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t30, 112);
			let mut t32x = [0u32; 8];
			let mut t32y = [0u32; 8];
			for r in 0..2 { vst1q_u32(t32x.as_mut_ptr().add(4 * r), x2[r]); vst1q_u32(t32y.as_mut_ptr().add(4 * r), t31[r]); }
			for j in 0..8 { t32x[j] = (t32x[j] as u32).checked_rem(t32y[j] as u32).unwrap_or(0) as u32; }
			let t33: R<2> = R([vld1q_u32(t32x.as_ptr().add(0)), vld1q_u32(t32x.as_ptr().add(4))]);
			x7 = i86475c2069432f04(l, lid0, t13, x0b.wrapping_add(40u64 as usize), x0i, t33, x5);
			let t34 = ne64(x6, x7);
			let mut t35 = Z2;
			let t36 = t13 & t34;
			let t37 = t13 & !t34;
			{
				let t38 = lt64s(x6, x7);
				let t39: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t38[r])));
				t35 = bsl_r(t36, t39, t35);
			}
			{
				let t40 = clt_r(x1, x2);
				let t41: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t40[r])));
				t35 = bsl_r(t37, t41, t35);
			}
			let t42 = tst_r(t35, t35);
			res = bsl_r(t13, t42, res);
			live = live & !t13;
		}
		if any(&live) {
			let t43 = ix_on(live, t0);
			let t44 = ld_u32(x0b.wrapping_add(28u64 as usize) as *const u8, t43, 112);
			let t45 = cge_r(x3, t44);
			let t46 = live & t45;
			if any(&t46) {
				let t47 = ix_on(t46, t0);
				let t48 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t47, 112);
				let t49 = splat(120u32);
				let t50 = x3 * t49;
				x8 = t48 + t50;
				let t51 = ix_on(t46, t0);
				let t52 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t51, 112);
				let t53 = Z2;
				let t54 = x8 + t53;
				let t55: R<2> = lo(t54);
				let t56 = t52 + cat_w(t55, Z2);
				x9 = lda_u32(t56, t46);
				x10 = 0u32;
				let mut t57 = t46;
				loop {
					let t58 = splat(x10);
					let t59 = clt_r(t58, x9);
					t57 = t57 & t59;
					if !any(&t57) { break; }
					let t60 = ix_on(t57, t0);
					let t61 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t60, 112);
					let t62: R<2> = lo(x8);
					let t63 = t61 + cat_w(t62, Z2);
					let t64 = t63 + splat64(8u64);
					let t65 = t64 + splat64(2u32.wrapping_mul(x10) as u64);
					x11 = lda_u16(t65, t57);
					let t66 = ix_on(t57, t0);
					let t67 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t66, 112);
					let mut t68x = [0u32; 8];
					let mut t68y = [0u32; 8];
					for r in 0..2 { vst1q_u32(t68x.as_mut_ptr().add(4 * r), x1[r]); vst1q_u32(t68y.as_mut_ptr().add(4 * r), t67[r]); }
					for j in 0..8 { t68x[j] = (t68x[j] as u32).checked_rem(t68y[j] as u32).unwrap_or(0) as u32; }
					let t69: R<2> = R([vld1q_u32(t68x.as_ptr().add(0)), vld1q_u32(t68x.as_ptr().add(4))]);
					x12 = i86475c2069432f04(l, lid0, t57, x0b.wrapping_add(40u64 as usize), x0i, t69, x11);
					let t70 = ix_on(t57, t0);
					let t71 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t70, 112);
					let mut t72x = [0u32; 8];
					let mut t72y = [0u32; 8];
					for r in 0..2 { vst1q_u32(t72x.as_mut_ptr().add(4 * r), x2[r]); vst1q_u32(t72y.as_mut_ptr().add(4 * r), t71[r]); }
					for j in 0..8 { t72x[j] = (t72x[j] as u32).checked_rem(t72y[j] as u32).unwrap_or(0) as u32; }
					let t73: R<2> = R([vld1q_u32(t72x.as_ptr().add(0)), vld1q_u32(t72x.as_ptr().add(4))]);
					x13 = i86475c2069432f04(l, lid0, t57, x0b.wrapping_add(40u64 as usize), x0i, t73, x11);
					let t74 = ne64(x12, x13);
					let t75 = t57 & t74;
					{
						let t76 = lt64s(x12, x13);
						res = bsl_r(t75, t76, res);
						live = live & !t75;
					}
					let t77 = t57 & live;
					let t78 = x10;
					x10 = x10.wrapping_add(1u32);
					t57 = t57 & live;
				}
				let t79 = t46 & live;
				if any(&t79) {
					let t80 = clt_r(x1, x2);
					res = bsl_r(t79, t80, res);
					live = live & !t79;
				}
			}
			if any(&live) {
				let t81 = ix_on(live, t0);
				let t82 = ld_u64(x0b as *const u8, t81, 112);
				let t83 = ix_on(live, t0);
				let t84 = ld_u32(x0b.wrapping_add(16u64 as usize) as *const u8, t83, 112);
				let t85 = splat(8u32);
				let t86 = t85 * x1;
				let t87 = t84 + t86;
				let t88: R<2> = lo(t87);
				let t89 = t82 + cat_w(t88, Z2);
				let t90 = lda_u64(t89, live);
				let t91: R<2> = lo(t90);
				let t92 = ix_on(live, t0);
				let t93 = ld_u32(x0b.wrapping_add(24u64 as usize) as *const u8, t92, 112);
				x14 = t91 & t93;
				let t94 = ix_on(live, t0);
				let t95 = ld_u64(x0b as *const u8, t94, 112);
				let t96 = ix_on(live, t0);
				let t97 = ld_u32(x0b.wrapping_add(16u64 as usize) as *const u8, t96, 112);
				let t98 = t85 * x2;
				let t99 = t97 + t98;
				let t100: R<2> = lo(t99);
				let t101 = t95 + cat_w(t100, Z2);
				let t102 = lda_u64(t101, live);
				let t103: R<2> = lo(t102);
				let t104 = ix_on(live, t0);
				let t105 = ld_u32(x0b.wrapping_add(24u64 as usize) as *const u8, t104, 112);
				x15 = t103 & t105;
				let t106 = cne_r(x14, x15);
				let t107 = live & t106;
				{
					let t108 = clt_r(x14, x15);
					res = bsl_r(t107, t108, res);
					live = live & !t107;
				}
				if any(&live) {
					let t109 = clt_r(x1, x2);
					res = bsl_r(live, t109, res);
					live = live & !live;
				}
			}
		}
	}
	res
}

/// `n_add`.
#[inline]
pub(super) unsafe fn i5530df9743aa1ba0(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (a0.wrapping_add(4usize) as *const u32).read_unaligned();
	return res;
}

/// `wv_lost`.
pub(super) unsafe fn i55481fb557eee282(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i42df9b8a8d868343(l, lid0, live, x2, x3, 2u32);
	let mut t1 = splat(if ((x2.wrapping_add((t0 as u64) as usize) as *const u32).read_unaligned() as i32) < 0i32 { u32::MAX } else { 0 });
	if ((((((x2.wrapping_add(((t0) as u64) as usize) as *const u32).read_unaligned()) as i32)) < (0i32))) {
		let t2 = i4f49256f8d20c8e1(l, lid0, live, x0, x1, x2, x3, x4);
		let t3 = splat(4294967295u32);
		t1 = ceq_r(t2, t3);
	}
	res = t1;
	return res;
}

/// `rel_seal`.
pub(super) unsafe fn i5593c94f1575f9de(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) {
	let mut live = k;
	if !any(&live) { return; }
	let t0: u32;
	if ((x2) == (4294967295u32)) {
		t0 = 0u32;
	} else {
		t0 = x2;
	}
	(x0.wrapping_add((x1 as u64) as usize).wrapping_add(16usize) as *mut u16).write_unaligned(t0 as u16);
	let t1: u32;
	if ((x2) == (4294967295u32)) {
		t1 = 0u32;
	} else {
		t1 = 1u32;
	}
	(x0.wrapping_add((x1.wrapping_add(32u32) as u64) as usize) as *mut u32).write_unaligned(t1);
	(x0.wrapping_add((x1.wrapping_add(36u32) as u64) as usize) as *mut u32).write_unaligned(x3);
	let t2 = iab27b13fd62717fc(l, lid0, live, x0, x1);
	(x0.wrapping_add((x1.wrapping_add(12u32) as u64) as usize) as *mut u32).write_unaligned(t2);
	(x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned((x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() | 1u32);
}

/// `k0_pass_count_items_inner`.
pub(super) unsafe fn i559423fc76783a16(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z2;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z2;
		let t2 = cne_r(t0, t1);
		let t3 = live & t2;
		{
			live = live & !t3;
		}
		if any(&live) {
			if (((x3 as *const u32).read_unaligned()) == (0u32)) {
				let t4 = bits(&live);
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					id0cf9d0055c9bfeb(l, lid0, arg0);
				}
			}
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t7: R<2>;
					let t8 = bits(&live);
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = regs2(t9);
					t6 = !t7;
				}
				x10 = t6;
				let t12 = x10 & live;
				if any(&t12) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t13 = Z2;
				let t14 = live & x10;
				let t15 = live & !x10;
				if any(&t14) {
					let t16: R<2>;
					let t17 = bits(&t14);
					if t17.count_ones() <= 2 {
						let mut t18 = [0u32; 8];
						let mut t19 = t17;
						while t19 != 0 {
							let j = t19.trailing_zeros() as usize;
							t19 &= t19 - 1;
							let t20: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t22: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24 = i302237a936e4d3b5(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i302237a936e4d3b5(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = bsl_r(t14, t16, t13);
				}
				{
					t13 = bsl_r(t15, t1, t13);
				}
				let t30 = bits(&live);
				let t31 = words2(t13);
				let mut t32 = t30;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					if86a1b14a932516f(l, lid0, x8, x3, t31[j]);
				}
				let t33 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			let t34 = bits(&live);
			let mut t35 = t34;
			while t35 != 0 {
				let j = t35.trailing_zeros() as usize;
				t35 &= t35 - 1;
				i8a5db54fa690bdfb(l, lid0, arg5, x3);
			}
		}
	}
}

/// `wave_source_write_inner`.
pub(super) unsafe fn i559a3ba6dda22f5d(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x14: u32 = 0;
	let mut x16: u32 = 0;
	let [mut x13, mut x15, mut x17, mut x19, mut x20, mut x21, mut x22] = [Z2; 7];
	let mut x18 = Z4;
	let mut live = splat(u32::MAX);
	x8 = ib87c6892dfcb26ac(l, lid0, arg5, x3, x6);
	if ((x8) == (4294967295u32)) {
		return;
	}
	x9 = i3582eea3a10c77e6(l, lid0, arg5, x3, x8);
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x10 = x7.wrapping_add(x6.wrapping_sub(x9).wrapping_mul(8u32));
	let t0 = iota(x10);
	let t1 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = cge_r(t0, t1);
	let t3 = !t2;
	let mut t4: R<2> = t2;
	if any(&t3) {
		let t5: R<2>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 8];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = regs2(t7);
		} else {
			let t10 = ia64281cdbdba3f28(l, lid0, t3, arg5);
			t5 = splat(if t10 { u32::MAX } else { 0 });
		}
		t4 = bsl_r(t3, t5, t4);
	}
	{
		live = live & !t4;
	}
	if any(&live) {
		x11 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t11 = splat64(x12 as usize as u64);
		let t12 = splat(3u32);
		let t13 = i3440cf059c1b5924(l, lid0, live, t11, t0, t12);
		let t14 = ix_on(live, t13);
		x13 = ld_u32(x12 as *const u8, t14, 1);
		x14 = (arg2 as *const u32).read_unaligned();
		let t15: R<2> = R(core::array::from_fn(|r| vshlq_u32(x13[r], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))));
		let t16 = splat(1u32);
		let t17 = cne_r(t15, t16);
		let t18 = live & t17;
		{
			live = live & !t18;
		}
		if any(&live) {
			let t19 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x15 = ib23290c7d4749a89(l, lid0, live, x11, t19, x12, x10, x14, 1u32);
			let t20 = splat(4294967295u32);
			let t21 = ceq_r(x15, t20);
			let t22 = live & t21;
			{
				live = live & !t22;
			}
			if any(&live) {
				let t23 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t24 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t25 = i3155d5f1660c1e67(l, lid0, live, arg1, t23, t24, 8u32, (arg2.wrapping_add(12usize) as *const u32).read_unaligned(), (arg2.wrapping_add(8usize) as *const u32).read_unaligned());
				x17 = i2a08ea803d496044(l, lid0, live, x11, x12, x10, x14);
				let mut t26 = Z4;
				let t27 = live & x17;
				let t28 = live & !x17;
				if any(&t27) {
					let t29: R<4>;
					let t30 = bits(&t27);
					if t30.count_ones() <= 2 {
						let mut t31 = [0u32; 16];
						let mut t32 = t30;
						while t32 != 0 {
							let j = t32.trailing_zeros() as usize;
							t32 &= t32 - 1;
							let t33 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t34: u64 = t33 as usize as u64;
							t31[j] = t34 as u32;
							t31[8 + j] = (t34 >> 32) as u32;
						}
						t29 = regs4(t31);
					} else {
						let t35 = if760e5411abc21d8(l, lid0, t27, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t29 = splat64(t35 as usize as u64);
					}
					t26 = bsl_w(t27, t29, t26);
				}
				if any(&t28) {
					let t36: R<4>;
					let t37 = bits(&t28);
					if t37.count_ones() <= 2 {
						let mut t38 = [0u32; 16];
						let mut t39 = t37;
						while t39 != 0 {
							let j = t39.trailing_zeros() as usize;
							t39 &= t39 - 1;
							let t40 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t41: u64 = t40 as usize as u64;
							t38[j] = t41 as u32;
							t38[8 + j] = (t41 >> 32) as u32;
						}
						t36 = regs4(t38);
					} else {
						let t42 = if760e5411abc21d8(l, lid0, t28, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t36 = splat64(t42 as usize as u64);
					}
					t26 = bsl_w(t28, t36, t26);
				}
				x18 = t26;
				let t43 = addrs_w(x18, live);
				let t44 = splat(268435455u32);
				x19 = x13 & t44;
				let t45 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t46 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t47 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t48 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				x20 = i01ec7ef84b076f3d(l, lid0, live, arg0, x11, t45, t46, t47, t48, t25.as_ptr(), x12, x10, x15, 1u32);
				let t49 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t50 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t51 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t52 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				x21 = i96637add0677a6e9(l, lid0, live, arg0, x11, t49, t50, t51, t52, t25.as_ptr(), x12, x10, x15, 1u32, x18, x19);
				x22 = x19 + x21;
				let mut t53 = live;
				loop {
					let t54 = x19 + x20;
					let t55 = clt_r(x22, t54);
					t53 = t53 & t55;
					if !any(&t53) { break; }
					let t56 = bits(&t53);
					if t56.count_ones() <= 2 {
						let t57 = words4(x18);
						let t58 = words2(x22);
						let mut t59 = t56;
						while t59 != 0 {
							let j = t59.trailing_zeros() as usize;
							t59 &= t59 - 1;
							if95e4e6dd2e959f3(l, lid0, splat(u32::MAX), ((t57[8 + j] as u64) << 32 | t57[j] as u64) as usize as *const u8, t58[j]);
						}
					} else {
						i086009866102a0b9(l, lid0, t53, x18, x22);
					}
					let t60 = t53 & live;
					let t61 = x22 + t16;
					let t62 = x22;
					x22 = t61;
				}
				let mut t63: bool = 1u32 == 1u32;
				if !t63 {
					t63 = 1u32 == 2u32;
				}
				let t64 = !x17;
				let t65: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if t63 { u32::MAX } else { 0 }), t64[r])));
				let t66 = Z2;
				let t67 = cne_r(x21, t66);
				let t68 = t65 & t67;
				let t69 = live & t68;
				{
					let t70: R<4>;
					let t71 = bits(&t69);
					if t71.count_ones() <= 2 {
						let mut t72 = [0u32; 16];
						let mut t73 = t71;
						while t73 != 0 {
							let j = t73.trailing_zeros() as usize;
							t73 &= t73 - 1;
							let t74 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t75: u64 = t74 as usize as u64;
							t72[j] = t75 as u32;
							t72[8 + j] = (t75 >> 32) as u32;
						}
						t70 = regs4(t72);
					} else {
						let t76 = if760e5411abc21d8(l, lid0, t69, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t70 = splat64(t76 as usize as u64);
					}
					i7d58d311ce219c5e(l, lid0, t69, t70, 328u32, x21);
				}
			}
		}
	}
}

/// `consolidate_xpasses_items_inner`.
pub(super) unsafe fn i55a69e89189c4532(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z2;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z2;
		let t2 = cne_r(t0, t1);
		let t3 = live & t2;
		{
			live = live & !t3;
		}
		if any(&live) {
			if (((x3 as *const u32).read_unaligned()) == (0u32)) {
				let t4 = bits(&live);
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					id0cf9d0055c9bfeb(l, lid0, arg0);
				}
			}
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t7: R<2>;
					let t8 = bits(&live);
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = regs2(t9);
					t6 = !t7;
				}
				x10 = t6;
				let t12 = x10 & live;
				if any(&t12) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t13 = Z2;
				let t14 = live & x10;
				let t15 = live & !x10;
				if any(&t14) {
					let t16: R<2>;
					let t17 = bits(&t14);
					if t17.count_ones() <= 2 {
						let mut t18 = [0u32; 8];
						let mut t19 = t17;
						while t19 != 0 {
							let j = t19.trailing_zeros() as usize;
							t19 &= t19 - 1;
							let t20: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t22: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24 = i292f2867ba5a8d32(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i292f2867ba5a8d32(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = bsl_r(t14, t16, t13);
				}
				{
					t13 = bsl_r(t15, t1, t13);
				}
				let t30 = bits(&live);
				let t31 = words2(t13);
				let mut t32 = t30;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					if86a1b14a932516f(l, lid0, x8, x3, t31[j]);
				}
				let t33 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			let t34 = bits(&live);
			let mut t35 = t34;
			while t35 != 0 {
				let j = t35.trailing_zeros() as usize;
				t35 &= t35 - 1;
				i8a5db54fa690bdfb(l, lid0, arg5, x3);
			}
		}
	}
}

/// `ukl_sg_inclusive_sum_ref`.
pub(super) unsafe fn i55f9ebaafbad9858(l: &Launch, lid0: u32, k: R<2>, mut x0: R<2>, x1: R<2>) -> R<2> {
	let mut x2: u32 = 0;
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	x2 = 1u32;
	loop {
		if !(x2 < 8u32) { break; }
		x3 = if6a0d53e184e9146(l, lid0, live, x0, x2);
		let t0 = splat(x2);
		let t1 = cge_r(x1, t0);
		let t2 = live & t1;
		{
			let t3 = x0 + x3;
			x0 = bsl_r(t2, t3, x0);
		}
		x2 = x2.wrapping_shl(1u32 as u32);
	}
	res = x0;
	return res;
}

/// `fx_checked_here`.
pub(super) unsafe fn i5652e55e6369bad7(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(36usize) as *const u32).read_unaligned();
    let a3: u32 = (x0.wrapping_add(40usize) as *const u32).read_unaligned();
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = t0 * x1;
	let t2 = splat(5u32);
	let t3 = t1 + t2;
	let t4 = splat(4u32);
	let t5 = t4 * t3;
	let t6 = splat(448u32);
	let t7 = t6 + t5;
	let t8 = ix_on(live, t7);
	x2 = ld_u32(a0 as *const u8, t8, 1);
	let mut t9: bool = a1 == 4u32;
	if t9 {
		t9 = a2 == 1u32;
	}
	if t9 {
		let t10 = splat(1u32);
		let t11 = ceq_r(x2, t10);
		let t12 = t0 * x1;
		let t13 = t12 + t4;
		let t14 = t4 * t13;
		let t15 = t6 + t14;
		let t16 = ix_on(live, t15);
		let t17 = ld_u32(a0 as *const u8, t16, 1);
		let t18 = splat(a3);
		let t19 = ceq_r(t17, t18);
		res = t11 & t19;
		return res;
	}
	if ((a1) == (4u32)) {
		let t20 = splat(3u32);
		res = ceq_r(x2, t20);
		return res;
	}
	let t21 = Z2;
	res = ceq_r(x2, t21);
	return res;
}

/// `probe_next`.
pub(super) unsafe fn i565ed32d5e2cd1d2(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let [mut x1, mut x2, mut x3] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		let t1 = splat(if true { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let mut t2 = Z2;
		let mut t3 = t0;
		loop {
			let t4 = iota(x0i);
			let t5 = ix_on(t3, t4);
			let t6 = ld_u32(x0b.wrapping_add(148u64 as usize) as *const u8, t5, 184);
			let t7 = splat(3u32);
			let t8 = ceq_r(t6, t7);
			let t9 = ix_on(t3, t4);
			let t10 = ld_u32(x0b.wrapping_add(156u64 as usize) as *const u8, t9, 184);
			let t11 = Z2;
			let t12 = cne_r(t10, t11);
			let t13 = t8 & t12;
			t3 = t3 & t13;
			if !any(&t3) { break; }
			let mut t14 = Z2;
			let t15 = ix_on(t3, t4);
			let t16 = ld_u32(x0b.wrapping_add(156u64 as usize) as *const u8, t15, 184);
			let t17 = splat(1u32);
			x1 = t16 - t17;
			let t18 = ix_on(t3, t4);
			let t19 = ld_u32(x0b.wrapping_add(16u64 as usize).wrapping_add(44u64 as usize) as *const u8, t18, 184);
			x2 = t19 + x1;
			let t20 = ix_on(t3, t4);
			let t21 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t20, 184);
			let t22 = ix_on(t3, t4);
			let t23 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t22, 184);
			let t24 = splat(4u32);
			let t25 = t24 * x1;
			let t26: R<2> = lo(t25);
			let t27 = t23 + cat_w(t26, Z2);
			let t28 = t21 + t27;
			let t29 = lda_u32(t28, t3);
			let t30 = words2(t4);
			stj_u32(t3, t29, |j| (x0b.wrapping_add(156u64 as usize) as *mut u8).add(t30[j] as usize * 184));
			let t31 = ix_on(t3, t4);
			let t32 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t31, 184);
			let t33: R<2> = R(core::array::from_fn(|r| vmulq_u32(t4[r], vdupq_n_u32(184))));
			let t34: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t4[r], vdupq_n_u32(184))));
			let t35 = cat_w(lo(t33), lo(t34));
			let t36 = splat64(x0b as usize as u64) + t35;
			let t37 = cat_w(lo(t36), hi(t36));
			let t38 = ia6772a5b8340fdd2(l, lid0, t3, t37, x0b.wrapping_add(16u64 as usize), x0i, x2, t32);
			let t39 = splat(0i32 as u32);
			let t40 = cne_r(t38, t39);
			let t41 = t3 & t40;
			if any(&t41) {
				t14 = t14 | t41;
			}
			let t42: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t3[r], live[r]), t14[r])));
			if any(&t42) {
				let t43 = ix_on(t42, t4);
				let t44 = ld_u64(x0b as *const u8, t43, 184);
				let t45 = ix_on(t42, t4);
				let t46 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t45, 184);
				let t47 = ix_on(t42, t4);
				let t48 = ld_u32(x0b.wrapping_add(140u64 as usize) as *const u8, t47, 184);
				let t49 = i1b286aa3d6087ca1(l, lid0, t42, t44, t46, t48, x0b.wrapping_add(16u64 as usize), x0i, x2);
				let t50 = t42 & t49;
				if any(&t50) {
					let t51 = ix_on(t50, t4);
					let t52 = ld_u64(x0b.wrapping_add(16u64 as usize).wrapping_add(72u64 as usize) as *const u8, t51, 184);
					i9495b31cd8f4dbb3(l, lid0, t50, t52, 1u32);
					res = bsl_r(t50, x2, res);
					live = live & !t50;
				}
			}
			t3 = t3 & live;
		}
		let t53: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t2[r])));
		if any(&t53) {
			let mut t54 = t53;
			loop {
				let t55 = iota(x0i);
				let t56 = ix_on(t54, t55);
				let t57 = ld_u32(x0b.wrapping_add(156u64 as usize) as *const u8, t56, 184);
				let t58 = ix_on(t54, t55);
				let t59 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t58, 184);
				let t60 = clt_r(t57, t59);
				t54 = t54 & t60;
				if !any(&t54) { break; }
				let mut t61 = Z2;
				let t62 = ix_on(t54, t55);
				let t63 = ld_u32(x0b.wrapping_add(148u64 as usize) as *const u8, t62, 184);
				let t64 = splat(1u32);
				let t65 = ceq_r(t63, t64);
				let mut t66 = Z2;
				let t67 = t54 & t65;
				let t68 = t54 & !t65;
				if any(&t67) {
					let t69 = ix_on(t67, t55);
					let t70 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t69, 184);
					let t71 = ix_on(t67, t55);
					let t72 = ld_u32(x0b.wrapping_add(152u64 as usize) as *const u8, t71, 184);
					let t73 = ix_on(t67, t55);
					let t74 = ld_u32(x0b.wrapping_add(156u64 as usize) as *const u8, t73, 184);
					let t75: R<2>;
					let t76 = bits(&t67);
					if t76.count_ones() <= 2 {
						let t77 = words4(t70);
						let t78 = words2(t72);
						let t79 = words2(t74);
						let mut t80 = [0u32; 8];
						let mut t81 = t76;
						while t81 != 0 {
							let j = t81.trailing_zeros() as usize;
							t81 &= t81 - 1;
							let t82 = i78caf5aac05a73b4(l, lid0, splat(u32::MAX), ((t77[8 + j] as u64) << 32 | t77[j] as u64) as usize as *const u8, 0u32, t78[j], t79[j]);
							t80[j] = t82;
						}
						t75 = regs2(t80);
					} else {
						t75 = i45359ba2581b44fa(l, lid0, t67, t70, 0u32, t72, t74);
					}
					t66 = bsl_r(t67, t75, t66);
				}
				if any(&t68) {
					let t83 = ix_on(t68, t55);
					let t84 = ld_u32(x0b.wrapping_add(148u64 as usize) as *const u8, t83, 184);
					let t85 = splat(4u32);
					let t86 = ceq_r(t84, t85);
					let mut t87 = Z2;
					let t88 = t68 & t86;
					let t89 = t68 & !t86;
					if any(&t88) {
						let t90 = ix_on(t88, t55);
						let t91 = ld_u32(x0b.wrapping_add(156u64 as usize) as *const u8, t90, 184);
						let t92: R<2>;
						let t93 = bits(&t88);
						if t93.count_ones() <= 2 {
							let t94 = words2(t91);
							let mut t95 = [0u32; 8];
							let mut t96 = t93;
							while t96 != 0 {
								let j = t96.trailing_zeros() as usize;
								t96 &= t96 - 1;
								let t97 = i9d92004fb9cc832b(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(184)), t94[j]);
								t95[j] = t97;
							}
							t92 = regs2(t95);
						} else {
							let t98: R<2> = R(core::array::from_fn(|r| vmulq_u32(t55[r], vdupq_n_u32(184))));
							let t99: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t55[r], vdupq_n_u32(184))));
							let t100 = cat_w(lo(t98), lo(t99));
							let t101 = splat64(x0b as usize as u64) + t100;
							let t102 = cat_w(lo(t101), hi(t101));
							t92 = iddad7c691db1281e(l, lid0, t88, t102, t91);
						}
						t87 = bsl_r(t88, t92, t87);
					}
					if any(&t89) {
						let t103 = ix_on(t89, t55);
						let t104 = ld_u32(x0b.wrapping_add(148u64 as usize) as *const u8, t103, 184);
						let t105 = splat(5u32);
						let t106 = ceq_r(t104, t105);
						let mut t107 = Z2;
						let t108 = t89 & t106;
						let t109 = t89 & !t106;
						if any(&t108) {
							let t110 = ix_on(t108, t55);
							let t111 = ld_u32(x0b.wrapping_add(16u64 as usize).wrapping_add(44u64 as usize) as *const u8, t110, 184);
							let t112 = ix_on(t108, t55);
							let t113 = ld_u64(x0b.wrapping_add(16u64 as usize).wrapping_add(32u64 as usize) as *const u8, t112, 184);
							let t114 = ix_on(t108, t55);
							let t115 = ld_u32(x0b.wrapping_add(168u64 as usize) as *const u8, t114, 184);
							let t116: R<2> = lo(t115);
							let t117 = t113 + cat_w(t116, Z2);
							let t118 = ix_on(t108, t55);
							let t119 = ld_u32(x0b.wrapping_add(156u64 as usize) as *const u8, t118, 184);
							let t120: R<4>;
							let t121 = bits(&t108);
							if t121.count_ones() <= 2 {
								let t122 = words4(t117);
								let t123 = words2(t119);
								let mut t124 = [0u32; 16];
								let mut t125 = t121;
								while t125 != 0 {
									let j = t125.trailing_zeros() as usize;
									t125 &= t125 - 1;
									let t126 = i858d8ff0e83197a8(l, lid0, splat(u32::MAX), ((t122[8 + j] as u64) << 32 | t122[j] as u64) as u64 as usize as *const u8, t123[j]);
									let t127: u64 = t126 as u64;
									t124[j] = t127 as u32;
									t124[8 + j] = (t127 >> 32) as u32;
								}
								t120 = regs4(t124);
							} else {
								t120 = i9429ea1a8ac414d9(l, lid0, t108, t117, t119);
							}
							let t128: R<2> = lo(t120);
							let t129 = t111 + t128;
							t107 = bsl_r(t108, t129, t107);
						}
						if any(&t109) {
							let t130 = ix_on(t109, t55);
							let t131 = ld_u32(x0b.wrapping_add(156u64 as usize) as *const u8, t130, 184);
							t107 = bsl_r(t109, t131, t107);
						}
						t87 = bsl_r(t89, t107, t87);
					}
					t66 = bsl_r(t68, t87, t66);
				}
				x3 = t66;
				let t132 = ix_on(t54, t55);
				let t133 = ld_u32(x0b.wrapping_add(156u64 as usize) as *const u8, t132, 184);
				let t134 = t133;
				let t135 = t133 + t64;
				let t136 = words2(t55);
				stj_u32(t54, t135, |j| (x0b.wrapping_add(156u64 as usize) as *mut u8).add(t136[j] as usize * 184));
				let t137 = ix_on(t54, t55);
				let t138 = ld_u32(x0b.wrapping_add(16u64 as usize).wrapping_add(44u64 as usize) as *const u8, t137, 184);
				let t139 = clt_r(x3, t138);
				let t140 = ix_on(t54, t55);
				let t141 = ld_u32(x0b.wrapping_add(16u64 as usize).wrapping_add(48u64 as usize) as *const u8, t140, 184);
				let t142 = cge_r(x3, t141);
				let t143 = t139 | t142;
				let t144 = t54 & t143;
				if any(&t144) {
					t61 = t61 | t144;
				}
				let t145: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t54[r], live[r]), t61[r])));
				if any(&t145) {
					let t146 = ix_on(t145, t55);
					let t147 = ld_u32(x0b.wrapping_add(148u64 as usize) as *const u8, t146, 184);
					let t148 = Z2;
					let t149 = ceq_r(t147, t148);
					let t150 = t145 & t149;
					let mut t151: R<2> = t149;
					if any(&t150) {
						let t152 = ix_on(t150, t55);
						let t153 = ld_u32(x0b.wrapping_add(164u64 as usize) as *const u8, t152, 184);
						let t154: R<2> = R(core::array::from_fn(|r| vmulq_u32(t55[r], vdupq_n_u32(184))));
						let t155: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t55[r], vdupq_n_u32(184))));
						let t156 = cat_w(lo(t154), lo(t155));
						let t157 = splat64(x0b as usize as u64) + t156;
						let t158 = cat_w(lo(t157), hi(t157));
						let t159 = ia6772a5b8340fdd2(l, lid0, t150, t158, x0b.wrapping_add(16u64 as usize), x0i, x3, t153);
						let t160 = splat(0i32 as u32);
						let t161 = cne_r(t159, t160);
						t151 = bsl_r(t150, t161, t151);
					}
					let t162 = t145 & t151;
					if any(&t162) {
						let t163 = ix_on(t162, t55);
						let t164 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t163, 184);
						let t165 = words2(t55);
						stj_u32(t162, t164, |j| (x0b.wrapping_add(156u64 as usize) as *mut u8).add(t165[j] as usize * 184));
						t61 = t61 | t162;
					}
					let t166: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t145[r], live[r]), t61[r])));
					if any(&t166) {
						let t167 = ix_on(t166, t55);
						let t168 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t167, 184);
						let t169: R<2> = R(core::array::from_fn(|r| vmulq_u32(t55[r], vdupq_n_u32(184))));
						let t170: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t55[r], vdupq_n_u32(184))));
						let t171 = cat_w(lo(t169), lo(t170));
						let t172 = splat64(x0b as usize as u64) + t171;
						let t173 = cat_w(lo(t172), hi(t172));
						let t174 = ia6772a5b8340fdd2(l, lid0, t166, t173, x0b.wrapping_add(16u64 as usize), x0i, x3, t168);
						let t175 = splat(0i32 as u32);
						let t176 = cne_r(t174, t175);
						let t177 = t166 & t176;
						if any(&t177) {
							let t178 = ix_on(t177, t55);
							let t179 = ld_u64(x0b.wrapping_add(16u64 as usize).wrapping_add(72u64 as usize) as *const u8, t178, 184);
							i9495b31cd8f4dbb3(l, lid0, t177, t179, 1u32);
							t61 = t61 | t177;
						}
						let t180: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t166[r], live[r]), t61[r])));
						if any(&t180) {
							let t181 = ix_on(t180, t55);
							let t182 = ld_u64(x0b as *const u8, t181, 184);
							let t183 = ix_on(t180, t55);
							let t184 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t183, 184);
							let t185 = ix_on(t180, t55);
							let t186 = ld_u32(x0b.wrapping_add(140u64 as usize) as *const u8, t185, 184);
							let t187 = i1b286aa3d6087ca1(l, lid0, t180, t182, t184, t186, x0b.wrapping_add(16u64 as usize), x0i, x3);
							let t188 = t180 & t187;
							if any(&t188) {
								let t189 = ix_on(t188, t55);
								let t190 = ld_u64(x0b.wrapping_add(16u64 as usize).wrapping_add(72u64 as usize) as *const u8, t189, 184);
								i9495b31cd8f4dbb3(l, lid0, t188, t190, 1u32);
								res = bsl_r(t188, x3, res);
								live = live & !t188;
							}
						}
					}
				}
				t54 = t54 & live;
			}
			let t191: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t53[r], live[r]), t2[r])));
			if any(&t191) {
				let t192 = iota(x0i);
				let t193 = ix_on(t191, t192);
				let t194 = ld_u32(x0b.wrapping_add(144u64 as usize) as *const u8, t193, 184);
				let t195 = splat(4294967295u32);
				let t196 = ceq_r(t194, t195);
				let t197 = t191 & t196;
				{
					res = bsl_r(t197, t195, res);
					live = live & !t197;
				}
				let t198: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t191[r], live[r]), t2[r])));
				if any(&t198) {
					let t199 = ix_on(t198, t192);
					let t200 = ld_u32(x0b.wrapping_add(144u64 as usize) as *const u8, t199, 184);
					i1462f90e97460ae9(l, lid0, t198, x0b, x0i, t200);
				}
			}
		}
		let t201 = t0 & live;
		t0 = t0 & live;
	}
	res
}

/// `probe_next`.
pub(super) unsafe fn i56a6a7bd24557f6d(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let [mut x1, mut x2, mut x3] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		let t1 = splat(if true { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let mut t2 = Z2;
		let mut t3 = t0;
		loop {
			let t4 = iota(x0i);
			let t5 = ix_on(t3, t4);
			let t6 = ld_u32(x0b.wrapping_add(148u64 as usize) as *const u8, t5, 184);
			let t7 = splat(3u32);
			let t8 = ceq_r(t6, t7);
			let t9 = ix_on(t3, t4);
			let t10 = ld_u32(x0b.wrapping_add(156u64 as usize) as *const u8, t9, 184);
			let t11 = Z2;
			let t12 = cne_r(t10, t11);
			let t13 = t8 & t12;
			t3 = t3 & t13;
			if !any(&t3) { break; }
			let mut t14 = Z2;
			let t15 = ix_on(t3, t4);
			let t16 = ld_u32(x0b.wrapping_add(156u64 as usize) as *const u8, t15, 184);
			let t17 = splat(1u32);
			x1 = t16 - t17;
			let t18 = ix_on(t3, t4);
			let t19 = ld_u32(x0b.wrapping_add(16u64 as usize).wrapping_add(44u64 as usize) as *const u8, t18, 184);
			x2 = t19 + x1;
			let t20 = ix_on(t3, t4);
			let t21 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t20, 184);
			let t22 = ix_on(t3, t4);
			let t23 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t22, 184);
			let t24 = splat(4u32);
			let t25 = t24 * x1;
			let t26: R<2> = lo(t25);
			let t27 = t23 + cat_w(t26, Z2);
			let t28 = t21 + t27;
			let t29 = lda_u32(t28, t3);
			let t30 = words2(t4);
			stj_u32(t3, t29, |j| (x0b.wrapping_add(156u64 as usize) as *mut u8).add(t30[j] as usize * 184));
			let t31 = ix_on(t3, t4);
			let t32 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t31, 184);
			let t33: R<2> = R(core::array::from_fn(|r| vmulq_u32(t4[r], vdupq_n_u32(184))));
			let t34: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t4[r], vdupq_n_u32(184))));
			let t35 = cat_w(lo(t33), lo(t34));
			let t36 = splat64(x0b as usize as u64) + t35;
			let t37 = cat_w(lo(t36), hi(t36));
			let t38 = id297b8632873c4f7(l, lid0, t3, t37, x0b.wrapping_add(16u64 as usize), x0i, x2, t32);
			let t39 = splat(0i32 as u32);
			let t40 = cne_r(t38, t39);
			let t41 = t3 & t40;
			if any(&t41) {
				t14 = t14 | t41;
			}
			let t42: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t3[r], live[r]), t14[r])));
			if any(&t42) {
				let t43 = ix_on(t42, t4);
				let t44 = ld_u64(x0b as *const u8, t43, 184);
				let t45 = ix_on(t42, t4);
				let t46 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t45, 184);
				let t47 = ix_on(t42, t4);
				let t48 = ld_u32(x0b.wrapping_add(140u64 as usize) as *const u8, t47, 184);
				let t49 = ibd68caeebbf35278(l, lid0, t42, t44, t46, t48, x0b.wrapping_add(16u64 as usize), x0i, x2);
				let t50 = t42 & t49;
				if any(&t50) {
					let t51 = ix_on(t50, t4);
					let t52 = ld_u64(x0b.wrapping_add(16u64 as usize).wrapping_add(72u64 as usize) as *const u8, t51, 184);
					i2d4adda9c378ce6a(l, lid0, t50, t52, 1u32);
					res = bsl_r(t50, x2, res);
					live = live & !t50;
				}
			}
			t3 = t3 & live;
		}
		let t53: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t2[r])));
		if any(&t53) {
			let mut t54 = t53;
			loop {
				let t55 = iota(x0i);
				let t56 = ix_on(t54, t55);
				let t57 = ld_u32(x0b.wrapping_add(156u64 as usize) as *const u8, t56, 184);
				let t58 = ix_on(t54, t55);
				let t59 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t58, 184);
				let t60 = clt_r(t57, t59);
				t54 = t54 & t60;
				if !any(&t54) { break; }
				let mut t61 = Z2;
				let t62 = ix_on(t54, t55);
				let t63 = ld_u32(x0b.wrapping_add(148u64 as usize) as *const u8, t62, 184);
				let t64 = splat(1u32);
				let t65 = ceq_r(t63, t64);
				let mut t66 = Z2;
				let t67 = t54 & t65;
				let t68 = t54 & !t65;
				if any(&t67) {
					let t69 = ix_on(t67, t55);
					let t70 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t69, 184);
					let t71 = ix_on(t67, t55);
					let t72 = ld_u32(x0b.wrapping_add(152u64 as usize) as *const u8, t71, 184);
					let t73 = ix_on(t67, t55);
					let t74 = ld_u32(x0b.wrapping_add(156u64 as usize) as *const u8, t73, 184);
					let t75: R<2>;
					let t76 = bits(&t67);
					if t76.count_ones() <= 2 {
						let t77 = words4(t70);
						let t78 = words2(t72);
						let t79 = words2(t74);
						let mut t80 = [0u32; 8];
						let mut t81 = t76;
						while t81 != 0 {
							let j = t81.trailing_zeros() as usize;
							t81 &= t81 - 1;
							let t82 = i78caf5aac05a73b4(l, lid0, splat(u32::MAX), ((t77[8 + j] as u64) << 32 | t77[j] as u64) as usize as *const u8, 0u32, t78[j], t79[j]);
							t80[j] = t82;
						}
						t75 = regs2(t80);
					} else {
						t75 = i45359ba2581b44fa(l, lid0, t67, t70, 0u32, t72, t74);
					}
					t66 = bsl_r(t67, t75, t66);
				}
				if any(&t68) {
					let t83 = ix_on(t68, t55);
					let t84 = ld_u32(x0b.wrapping_add(148u64 as usize) as *const u8, t83, 184);
					let t85 = splat(4u32);
					let t86 = ceq_r(t84, t85);
					let mut t87 = Z2;
					let t88 = t68 & t86;
					let t89 = t68 & !t86;
					if any(&t88) {
						let t90 = ix_on(t88, t55);
						let t91 = ld_u32(x0b.wrapping_add(156u64 as usize) as *const u8, t90, 184);
						let t92: R<2>;
						let t93 = bits(&t88);
						if t93.count_ones() <= 2 {
							let t94 = words2(t91);
							let mut t95 = [0u32; 8];
							let mut t96 = t93;
							while t96 != 0 {
								let j = t96.trailing_zeros() as usize;
								t96 &= t96 - 1;
								let t97 = i9d92004fb9cc832b(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(184)), t94[j]);
								t95[j] = t97;
							}
							t92 = regs2(t95);
						} else {
							let t98: R<2> = R(core::array::from_fn(|r| vmulq_u32(t55[r], vdupq_n_u32(184))));
							let t99: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t55[r], vdupq_n_u32(184))));
							let t100 = cat_w(lo(t98), lo(t99));
							let t101 = splat64(x0b as usize as u64) + t100;
							let t102 = cat_w(lo(t101), hi(t101));
							t92 = iddad7c691db1281e(l, lid0, t88, t102, t91);
						}
						t87 = bsl_r(t88, t92, t87);
					}
					if any(&t89) {
						let t103 = ix_on(t89, t55);
						let t104 = ld_u32(x0b.wrapping_add(148u64 as usize) as *const u8, t103, 184);
						let t105 = splat(5u32);
						let t106 = ceq_r(t104, t105);
						let mut t107 = Z2;
						let t108 = t89 & t106;
						let t109 = t89 & !t106;
						if any(&t108) {
							let t110 = ix_on(t108, t55);
							let t111 = ld_u32(x0b.wrapping_add(16u64 as usize).wrapping_add(44u64 as usize) as *const u8, t110, 184);
							let t112 = ix_on(t108, t55);
							let t113 = ld_u64(x0b.wrapping_add(16u64 as usize).wrapping_add(32u64 as usize) as *const u8, t112, 184);
							let t114 = ix_on(t108, t55);
							let t115 = ld_u32(x0b.wrapping_add(168u64 as usize) as *const u8, t114, 184);
							let t116: R<2> = lo(t115);
							let t117 = t113 + cat_w(t116, Z2);
							let t118 = ix_on(t108, t55);
							let t119 = ld_u32(x0b.wrapping_add(156u64 as usize) as *const u8, t118, 184);
							let t120: R<4>;
							let t121 = bits(&t108);
							if t121.count_ones() <= 2 {
								let t122 = words4(t117);
								let t123 = words2(t119);
								let mut t124 = [0u32; 16];
								let mut t125 = t121;
								while t125 != 0 {
									let j = t125.trailing_zeros() as usize;
									t125 &= t125 - 1;
									let t126 = i858d8ff0e83197a8(l, lid0, splat(u32::MAX), ((t122[8 + j] as u64) << 32 | t122[j] as u64) as u64 as usize as *const u8, t123[j]);
									let t127: u64 = t126 as u64;
									t124[j] = t127 as u32;
									t124[8 + j] = (t127 >> 32) as u32;
								}
								t120 = regs4(t124);
							} else {
								t120 = i9429ea1a8ac414d9(l, lid0, t108, t117, t119);
							}
							let t128: R<2> = lo(t120);
							let t129 = t111 + t128;
							t107 = bsl_r(t108, t129, t107);
						}
						if any(&t109) {
							let t130 = ix_on(t109, t55);
							let t131 = ld_u32(x0b.wrapping_add(156u64 as usize) as *const u8, t130, 184);
							t107 = bsl_r(t109, t131, t107);
						}
						t87 = bsl_r(t89, t107, t87);
					}
					t66 = bsl_r(t68, t87, t66);
				}
				x3 = t66;
				let t132 = ix_on(t54, t55);
				let t133 = ld_u32(x0b.wrapping_add(156u64 as usize) as *const u8, t132, 184);
				let t134 = t133;
				let t135 = t133 + t64;
				let t136 = words2(t55);
				stj_u32(t54, t135, |j| (x0b.wrapping_add(156u64 as usize) as *mut u8).add(t136[j] as usize * 184));
				let t137 = ix_on(t54, t55);
				let t138 = ld_u32(x0b.wrapping_add(16u64 as usize).wrapping_add(44u64 as usize) as *const u8, t137, 184);
				let t139 = clt_r(x3, t138);
				let t140 = ix_on(t54, t55);
				let t141 = ld_u32(x0b.wrapping_add(16u64 as usize).wrapping_add(48u64 as usize) as *const u8, t140, 184);
				let t142 = cge_r(x3, t141);
				let t143 = t139 | t142;
				let t144 = t54 & t143;
				if any(&t144) {
					t61 = t61 | t144;
				}
				let t145: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t54[r], live[r]), t61[r])));
				if any(&t145) {
					let t146 = ix_on(t145, t55);
					let t147 = ld_u32(x0b.wrapping_add(148u64 as usize) as *const u8, t146, 184);
					let t148 = Z2;
					let t149 = ceq_r(t147, t148);
					let t150 = t145 & t149;
					let mut t151: R<2> = t149;
					if any(&t150) {
						let t152 = ix_on(t150, t55);
						let t153 = ld_u32(x0b.wrapping_add(164u64 as usize) as *const u8, t152, 184);
						let t154: R<2> = R(core::array::from_fn(|r| vmulq_u32(t55[r], vdupq_n_u32(184))));
						let t155: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t55[r], vdupq_n_u32(184))));
						let t156 = cat_w(lo(t154), lo(t155));
						let t157 = splat64(x0b as usize as u64) + t156;
						let t158 = cat_w(lo(t157), hi(t157));
						let t159 = id297b8632873c4f7(l, lid0, t150, t158, x0b.wrapping_add(16u64 as usize), x0i, x3, t153);
						let t160 = splat(0i32 as u32);
						let t161 = cne_r(t159, t160);
						t151 = bsl_r(t150, t161, t151);
					}
					let t162 = t145 & t151;
					if any(&t162) {
						let t163 = ix_on(t162, t55);
						let t164 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t163, 184);
						let t165 = words2(t55);
						stj_u32(t162, t164, |j| (x0b.wrapping_add(156u64 as usize) as *mut u8).add(t165[j] as usize * 184));
						t61 = t61 | t162;
					}
					let t166: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t145[r], live[r]), t61[r])));
					if any(&t166) {
						let t167 = ix_on(t166, t55);
						let t168 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t167, 184);
						let t169: R<2> = R(core::array::from_fn(|r| vmulq_u32(t55[r], vdupq_n_u32(184))));
						let t170: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t55[r], vdupq_n_u32(184))));
						let t171 = cat_w(lo(t169), lo(t170));
						let t172 = splat64(x0b as usize as u64) + t171;
						let t173 = cat_w(lo(t172), hi(t172));
						let t174 = id297b8632873c4f7(l, lid0, t166, t173, x0b.wrapping_add(16u64 as usize), x0i, x3, t168);
						let t175 = splat(0i32 as u32);
						let t176 = cne_r(t174, t175);
						let t177 = t166 & t176;
						if any(&t177) {
							let t178 = ix_on(t177, t55);
							let t179 = ld_u64(x0b.wrapping_add(16u64 as usize).wrapping_add(72u64 as usize) as *const u8, t178, 184);
							i2d4adda9c378ce6a(l, lid0, t177, t179, 1u32);
							t61 = t61 | t177;
						}
						let t180: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t166[r], live[r]), t61[r])));
						if any(&t180) {
							let t181 = ix_on(t180, t55);
							let t182 = ld_u64(x0b as *const u8, t181, 184);
							let t183 = ix_on(t180, t55);
							let t184 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t183, 184);
							let t185 = ix_on(t180, t55);
							let t186 = ld_u32(x0b.wrapping_add(140u64 as usize) as *const u8, t185, 184);
							let t187 = ibd68caeebbf35278(l, lid0, t180, t182, t184, t186, x0b.wrapping_add(16u64 as usize), x0i, x3);
							let t188 = t180 & t187;
							if any(&t188) {
								let t189 = ix_on(t188, t55);
								let t190 = ld_u64(x0b.wrapping_add(16u64 as usize).wrapping_add(72u64 as usize) as *const u8, t189, 184);
								i2d4adda9c378ce6a(l, lid0, t188, t190, 1u32);
								res = bsl_r(t188, x3, res);
								live = live & !t188;
							}
						}
					}
				}
				t54 = t54 & live;
			}
			let t191: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t53[r], live[r]), t2[r])));
			if any(&t191) {
				let t192 = iota(x0i);
				let t193 = ix_on(t191, t192);
				let t194 = ld_u32(x0b.wrapping_add(144u64 as usize) as *const u8, t193, 184);
				let t195 = splat(4294967295u32);
				let t196 = ceq_r(t194, t195);
				let t197 = t191 & t196;
				{
					res = bsl_r(t197, t195, res);
					live = live & !t197;
				}
				let t198: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t191[r], live[r]), t2[r])));
				if any(&t198) {
					let t199 = ix_on(t198, t192);
					let t200 = ld_u32(x0b.wrapping_add(144u64 as usize) as *const u8, t199, 184);
					ia5bf9d4e05f5e4d1(l, lid0, t198, x0b, x0i, t200);
				}
			}
		}
		let t201 = t0 & live;
		t0 = t0 & live;
	}
	res
}

/// `span_set`.
pub(super) unsafe fn i56bee6919b727b41(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>, x3: R<2>, x4: u32) {
	let mut x5 = Z4;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(!x4.wrapping_sub(1u32));
	let t1 = x1 & t0;
	x5 = cat_w(lo(t1), Z2);
	let t2 = Z2;
	let t3 = ceq_r(x3, t2);
	let mut t4 = Z2;
	let t5 = live & t3;
	let t6 = live & !t3;
	{
		let t7 = splat(0i32 as u32);
		t4 = bsl_r(t5, t7, t4);
	}
	{
		let t8: R<2> = lo(x2);
		let t9 = cat_w(t8, Z2) - x5;
		let t10: u64 = (x4 as i64) as u64;
		let t11 = splat(t10 as u32);
		let t12 = splat((t10 >> 32) as u32);
		let (mut t13xl, mut t13xh, mut t13yl, mut t13yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
		vst1q_u32(t13xl.as_mut_ptr().add(0), t9[0]); vst1q_u32(t13xh.as_mut_ptr().add(0), t9[2]); vst1q_u32(t13yl.as_mut_ptr().add(0), t11[0]); vst1q_u32(t13yh.as_mut_ptr().add(0), t12[0]);
		vst1q_u32(t13xl.as_mut_ptr().add(4), t9[1]); vst1q_u32(t13xh.as_mut_ptr().add(4), t9[3]); vst1q_u32(t13yl.as_mut_ptr().add(4), t11[1]); vst1q_u32(t13yh.as_mut_ptr().add(4), t12[1]);
		for j in 0..8 { let q = (((t13xh[j] as u64) << 32 | t13xl[j] as u64) as i64).checked_div(((t13yh[j] as u64) << 32 | t13yl[j] as u64) as i64).unwrap_or(0) as u64; t13xl[j] = q as u32; t13xh[j] = (q >> 32) as u32; }
		let t14: R<2> = R([vld1q_u32(t13xl.as_ptr().add(0)), vld1q_u32(t13xl.as_ptr().add(4))]);
		let t15: R<2> = R([vld1q_u32(t13xh.as_ptr().add(0)), vld1q_u32(t13xh.as_ptr().add(4))]);
		let t16 = cat_w(t14, t15);
		let t17: R<2> = lo(t16);
		t4 = bsl_r(t6, t17, t4);
	}
	let t18 = words2(x1);
	stj_u32(live, t4, |j| (x0 as *mut u8).add(t18[j] as usize * 1));
	let t19 = splat(4u32);
	let t20 = x1 + t19;
	let t21 = words2(t20);
	stj_u32(live, x3, |j| (x0 as *mut u8).add(t21[j] as usize * 1));
}

/// `consolidate_count_inner`.
pub(super) unsafe fn i56db23e554638af7(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x16_0: *const u8 = core::ptr::null();
	let mut x16_24: u32 = 0;
	let mut x16_28: u32 = 0;
	let mut x16_32: u32 = 0;
	let mut x15_36: u32 = 0;
	let mut x22 = Z2;
	let mut live = splat(u32::MAX);
	x11 = ib87c6892dfcb26ac(l, lid0, arg5, x3, x8);
	if ((x11) == (4294967295u32)) {
		return;
	}
	x12 = i3582eea3a10c77e6(l, lid0, arg5, x3, x11);
	arg1 = arg1.wrapping_add(((x11.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x11.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x11.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x11.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x13 = x8.wrapping_sub(x12);
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t0 = iota(x9);
		let t1 = Z2;
		let t2 = ceq_r(t0, t1);
		let t3 = live & t2;
		{
			let mut t4 = splat(if x13 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x13) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t5: R<2>;
				let t6 = bits(&t3);
				let mut t7 = [0u32; 8];
				let mut t8 = t6;
				while t8 != 0 {
					let j = t8.trailing_zeros() as usize;
					t8 &= t8 - 1;
					let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
					t7[j] = if t9 { u32::MAX } else { 0 };
				}
				t5 = regs2(t7);
				t4 = t5;
			}
			let mut t10 = Z2;
			let t11 = t3 & t4;
			let t12 = t3 & !t4;
			{
				let t13 = splat(1u32);
				t10 = bsl_r(t11, t13, t10);
			}
			{
				t10 = bsl_r(t12, t1, t10);
			}
			let t14 = bits(&t3);
			if t14 != 0 {
			    let j = 31 - t14.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t10)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t15 = i967e50dd4d3dab34(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 1i32 != 0);
	x15_36 = (t15.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
	let t16 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = i8011cc25480912c7(l, lid0, splat(u32::MAX), t16, x15_36);
	x16_0 = (t17.as_ptr() as *const *const u8).read_unaligned();
	x16_24 = (t17.as_ptr().wrapping_add(24) as *const u32).read_unaligned();
	x16_28 = (t17.as_ptr().wrapping_add(28) as *const u32).read_unaligned();
	x16_32 = (t17.as_ptr().wrapping_add(32) as *const u32).read_unaligned();
	x17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = 0u32;
	x19 = 0u32;
	x20 = 0u32;
	loop {
		if !(x20 < 64u32) { break; }
		x21 = x9.wrapping_add(x13.wrapping_mul(64u32).wrapping_add(x20));
		let t18 = iota(x9.wrapping_add(x20));
		let t19 = splat(64u32);
		let t20 = clt_r(t18, t19);
		let t21 = iota(x21);
		let t22 = splat(x15_36);
		let t23 = clt_r(t21, t22);
		let t24 = t20 & t23;
		let mut t25 = Z2;
		let t26 = !t24;
		if any(&t24) {
			let t27: R<2>;
			if (4u32) == 4u32 && ((x21.wrapping_mul(4u32).wrapping_add(x16_24)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t24) {
				let t28 = (x16_0 as *const u8).add((x21.wrapping_mul(4u32).wrapping_add(x16_24) as usize) * 1);
				t27 = R(core::array::from_fn(|r| vld1q_u32((t28 as *const u32).add(4 * r))));
			} else {
				let mut t29 = Z2;
				if ((x21.wrapping_mul(4u32).wrapping_add(x16_24)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t24) {
					let t30 = (x16_0 as *const u8).add((x21.wrapping_mul(4u32).wrapping_add(x16_24) as usize) * 1);
					let t31 = (4u32 as usize) * 1;
					t29 = ldj_u32(|j| t30.add(j * t31) as *const u8);
				} else {
					let t32: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x21.wrapping_mul(4u32).wrapping_add(x16_24)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
					let t33 = ix_on(t24, t32);
					t29 = ld_u32(x16_0 as *const u8, t33, 1);
				}
				t27 = t29;
			}
			t25 = bsl_r(t24, t27, t25);
		}
		{
			let t34 = splat(0i32 as u32);
			t25 = bsl_r(t26, t34, t25);
		}
		x22 = t25;
		let t35 = splat(0i32 as u32);
		let t36 = cne_r(x22, t35);
		let mut t37 = Z2;
		let t38 = !t36;
		{
			let t39 = splat(1u32);
			t37 = bsl_r(t36, t39, t37);
		}
		{
			let t40 = Z2;
			t37 = bsl_r(t38, t40, t37);
		}
		let t41 = i095ce40603a4dd25(l, lid0, splat(u32::MAX), t37, x9, x10, arg8);
		x18 = x18.wrapping_add(t41);
		let t42: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x22[r]), vreinterpretq_s32_u32(t35[r]))));
		let mut t43 = Z2;
		let t44 = !t42;
		{
			let t45 = splat(1u32);
			t43 = bsl_r(t42, t45, t43);
		}
		{
			let t46 = Z2;
			t43 = bsl_r(t44, t46, t43);
		}
		let t47 = i095ce40603a4dd25(l, lid0, splat(u32::MAX), t43, x9, x10, arg8);
		x19 = x19.wrapping_add(t47);
		x20 = x20.wrapping_add(x10);
	}
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t48 = iota(x9);
		let t49 = Z2;
		let t50 = ceq_r(t48, t49);
		let t51 = live & t50;
		{
			if any(&t51) { (x16_0.wrapping_add((x16_28.wrapping_add(4u32.wrapping_mul(x13)) as u64) as usize) as *mut u32).write_unaligned(x18); }
			if any(&t51) { (x16_0.wrapping_add((x16_32.wrapping_add(4u32.wrapping_mul(x13)) as u64) as usize) as *mut u32).write_unaligned(x19); }
		}
	}
}

