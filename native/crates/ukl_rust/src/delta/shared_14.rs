//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wv_xwalk`.
pub(super) unsafe fn i4a2f137ce944ef74(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: bool, x3: R<4>, x4: R<2>) -> R<2> {
	let mut x14: u32 = 0;
	let mut x28: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x37: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x15, mut x16, mut x17, mut x18, mut x20, mut x21, mut x22, mut x23, mut x24, mut x25, mut x26, mut x27, mut x29, mut x30, mut x31, mut x32, mut x35, mut x36] = [Z2; 27];
	let mut x19 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t1, 256);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t3, 256);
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
		let t11 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t10, 256);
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
			let t23 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t22, 256);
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
			let t32 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t31, 256);
			let t33 = ix_on(t21, t0);
			let t34 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t33, 256);
			let t35 = ix_on(t21, t0);
			let t36 = ld_u32(x0b.wrapping_add(200u64 as usize) as *const u8, t35, 256);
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
					let t54 = i683b2cbf1e3ae082(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t49[j], t50[j], t51[j] as i32);
					t52[j] = t54;
				}
				t47 = regs2(t52);
			} else {
				t47 = i60fd7db60c238969(l, lid0, t21, x0b, x0i, x5, t24, t46);
			}
			x7 = t47;
			let t55 = ix_on(t21, t0);
			let t56 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t55, 256);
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
					let t63: *const u8 = (x0b.wrapping_add(208u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256));
					let t64 = i2a5caffcd67de917(l, lid0, splat(u32::MAX), ((t59[8 + j] as u64) << 32 | t59[j] as u64) as usize as *const u8, t63, t60[j]);
					t61[j] = t64;
				}
				t57 = regs2(t61);
			} else {
				t57 = ic60f8ba94bde5405(l, lid0, t21, t56, x0b.wrapping_add(208u64 as usize), x0i, x5);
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
					let t71 = i051ac368436600e5(l, lid0, t69, x0b, x0i, x1, x8, x2, x3, x4, t6);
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
				let t74 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t73, 256);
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
				let t84 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t83, 256);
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
						let t99: R<2>;
						let t100 = bits(&t97);
						if t100.count_ones() <= 2 {
							let t101 = words2(x10);
							let mut t102 = [0u32; 8];
							let mut t103 = t100;
							while t103 != 0 {
								let j = t103.trailing_zeros() as usize;
								t103 &= t103 - 1;
								let t104 = if02330611c498a8d(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t101[j]);
								t102[j] = vgetq_lane_u32::<0>(t104[0]);
							}
							t99 = regs2(t102);
						} else {
							t99 = i2c8c435b98d56294(l, lid0, t97, x0b, x0i, x10);
						}
						t96 = bsl_r(t97, t99, t96);
					}
					{
						t96 = bsl_r(t98, t6, t96);
					}
					x11 = t96;
					let t105 = ix_on(t95, t0);
					let t106 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t105, 256);
					let t107: R<2>;
					let t108 = bits(&t95);
					if t108.count_ones() <= 2 {
						let t109 = words4(t106);
						let t110 = words2(x5);
						let mut t111 = [0u32; 8];
						let mut t112 = t108;
						while t112 != 0 {
							let j = t112.trailing_zeros() as usize;
							t112 &= t112 - 1;
							let t113: *const u8 = (x0b.wrapping_add(208u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256));
							let t114 = i2a5caffcd67de917(l, lid0, splat(u32::MAX), ((t109[8 + j] as u64) << 32 | t109[j] as u64) as usize as *const u8, t113, t110[j]);
							t111[j] = t114;
						}
						t107 = regs2(t111);
					} else {
						t107 = ic60f8ba94bde5405(l, lid0, t95, t106, x0b.wrapping_add(208u64 as usize), x0i, x5);
					}
					x12 = t107;
					let t115 = ix_on(t95, t0);
					let t116 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t115, 256);
					let t117: R<2>;
					let t118 = bits(&t95);
					if t118.count_ones() <= 2 {
						let t119 = words4(t116);
						let t120 = words2(x1);
						let mut t121 = [0u32; 8];
						let mut t122 = t118;
						while t122 != 0 {
							let j = t122.trailing_zeros() as usize;
							t122 &= t122 - 1;
							let t123 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), ((t119[8 + j] as u64) << 32 | t119[j] as u64) as usize as *const u8, t120[j]);
							t121[j] = t123;
						}
						t117 = regs2(t121);
					} else {
						t117 = i781c451ddbdf025e(l, lid0, t95, t116, x1);
					}
					let t124 = splat(3u32);
					let t125 = ceq_r(t117, t124);
					let t126 = t95 & t125;
					let mut t127: R<2> = t125;
					if any(&t126) {
						let t128 = ix_on(t126, t0);
						let t129 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t128, 256);
						let t130 = ix_on(t126, t0);
						let t131 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t130, 256);
						let t132 = ix_on(t126, t0);
						let t133 = ld_u32(x0b.wrapping_add(200u64 as usize) as *const u8, t132, 256);
						let t134: R<2>;
						let t135 = bits(&t126);
						if t135.count_ones() <= 2 {
							let t136 = words4(t131);
							let t137 = words2(t133);
							let mut t138 = [0u32; 8];
							let mut t139 = t135;
							while t139 != 0 {
								let j = t139.trailing_zeros() as usize;
								t139 &= t139 - 1;
								let t140 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), ((t136[8 + j] as u64) << 32 | t136[j] as u64) as usize as *const u8, t137[j], 2u32);
								t138[j] = t140;
							}
							t134 = regs2(t138);
						} else {
							t134 = i3440cf059c1b5924(l, lid0, t126, t131, t133, t19);
						}
						let t141: R<2> = lo(t134);
						let t142 = t129 + cat_w(t141, Z2);
						let t143 = lda_u32(t142, t126);
						let t144 = splat(0i32 as u32);
						let t145: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(t143[r]), vreinterpretq_s32_u32(t144[r]))));
						t127 = bsl_r(t126, t145, t127);
					}
					x13 = t127;
					let t146 = icc47befa2b9f8aaf(l, lid0, t95, x0b, x0i, x1, x5, x7);
					x15 = i19f7e5894b078bf6(l, lid0, t95, t146.as_ptr() as *const u8, 0u32);
					let mut t147 = t95;
					loop {
						let t148 = cne_r(x15, t7);
						t147 = t147 & t148;
						if !any(&t147) { break; }
						let mut t149 = Z2;
						let t150 = t147 & x9;
						let mut t151: R<2> = x9;
						if any(&t150) {
							let t152 = cge_r(x15, x11);
							let t153 = t150 & !t152;
							let mut t154: R<2> = t152;
							if any(&t153) {
								let t155 = ie1225b3ff7435cca(l, lid0, t153, x0b, x0i, x10, x15);
								let t156 = !t155;
								t154 = bsl_r(t153, t156, t154);
							}
							t151 = bsl_r(t150, t154, t151);
						}
						let t157 = t147 & t151;
						if any(&t157) {
							t149 = t149 | t157;
						}
						let t158: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t147[r], live[r]), t149[r])));
						if any(&t158) {
							let t159 = id33e022a001d7be1(l, lid0, t158, x0b, x0i, x1, x5, x7, x15);
							let t160 = !t159;
							let t161 = t158 & t160;
							if any(&t161) {
								t149 = t149 | t161;
							}
							let t162: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t158[r], live[r]), t149[r])));
							if any(&t162) {
								let t163 = cne_r(x12, t7);
								let t164 = t162 & t163;
								let mut t165: R<2> = t163;
								if any(&t164) {
									let t166 = ix_on(t164, t0);
									let t167 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t166, 256);
									let t168 = i8b988316f66b19f6(l, lid0, t164, x0b, x0i, t167, x0b.wrapping_add(208u64 as usize), x0i, x5, x12, x7, x15, x13);
									let t169 = !t168;
									t165 = bsl_r(t164, t169, t165);
								}
								let t170 = t162 & t165;
								if any(&t170) {
									t149 = t149 | t170;
								}
								let t171: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t162[r], live[r]), t149[r])));
								if any(&t171) {
									let t172: R<2>;
									let t173 = bits(&t171);
									if t173.count_ones() <= 2 {
										let t174 = words2(x1);
										let t175 = words2(x15);
										let t176 = words4(x3);
										let t177 = words2(x4);
										let t178 = words2(x6);
										let mut t179 = [0u32; 8];
										let mut t180 = t173;
										while t180 != 0 {
											let j = t180.trailing_zeros() as usize;
											t180 &= t180 - 1;
											let t181 = i38699e63da90d485(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t174[j], t175[j], 1i32, ((t176[8 + j] as u64) << 32 | t176[j] as u64) as usize as *const u8, t177[j], t178[j]);
											t179[j] = t181;
										}
										t172 = regs2(t179);
									} else {
										let t182 = splat(1i32 as u32);
										t172 = ifcb6576a7d492083(l, lid0, t171, x0b, x0i, x1, x15, t182, x3, x4, x6);
									}
									x6 = bsl_r(t171, t172, x6);
									if x2 {
										res = bsl_r(t171, x6, res);
										live = live & !t171;
									}
								}
							}
						}
						let t183 = t147 & live;
						let t184 = i19f7e5894b078bf6(l, lid0, t183, t146.as_ptr() as *const u8, 0u32);
						x15 = bsl_r(t183, t184, x15);
						t147 = t147 & live;
					}
					let t185 = t95 & live;
					if any(&t185) {
						let t186 = cne_r(x12, t7);
						let mut t187 = Z2;
						let t188 = t185 & t186;
						let t189 = t185 & !t186;
						if any(&t188) {
							let t190 = i051ac368436600e5(l, lid0, t188, x0b, x0i, x1, x12, x2, x3, x4, x6);
							t187 = bsl_r(t188, t190, t187);
						}
						{
							t187 = bsl_r(t189, x6, t187);
						}
						res = bsl_r(t185, t187, res);
						live = live & !t185;
					}
				}
			}
		}
		if any(&live) {
			let t191 = ix_on(live, t0);
			let t192 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t191, 256);
			let t193: R<2>;
			let t194 = bits(&live);
			if t194.count_ones() <= 2 {
				let t195 = words4(t192);
				let t196 = words2(x5);
				let mut t197 = [0u32; 8];
				let mut t198 = t194;
				while t198 != 0 {
					let j = t198.trailing_zeros() as usize;
					t198 &= t198 - 1;
					let t199: *const u8 = (x0b.wrapping_add(208u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256));
					let t200 = i7c39b2c8a27be3d3(l, lid0, splat(u32::MAX), ((t195[8 + j] as u64) << 32 | t195[j] as u64) as usize as *const u8, t199, t196[j]);
					t197[j] = t200;
				}
				t193 = regs2(t197);
			} else {
				t193 = i2b2ca66abf4c9f9f(l, lid0, live, t192, x0b.wrapping_add(208u64 as usize), x0i, x5);
			}
			x16 = t193;
			let t201 = cne_r(x16, t7);
			let t202 = live & t201;
			if any(&t202) {
				let t203: R<2>;
				let t204 = bits(&t202);
				if t204.count_ones() <= 2 {
					let t205 = words2(x16);
					let mut t206 = [0u32; 8];
					let mut t207 = t204;
					while t207 != 0 {
						let j = t207.trailing_zeros() as usize;
						t207 &= t207 - 1;
						let t208: *const u8 = (x0b.wrapping_add(208u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256));
						let t209 = i96e579cacd6ed857(l, lid0, splat(u32::MAX), t208, t205[j]);
						t206[j] = t209;
					}
					t203 = regs2(t206);
				} else {
					t203 = ia6eb24c959ec6fb3(l, lid0, t202, x0b.wrapping_add(208u64 as usize), x0i, x16);
				}
				x17 = t203;
				let t210: R<2>;
				let t211 = bits(&t202);
				if t211.count_ones() <= 2 {
					let t212 = words2(x16);
					let mut t213 = [0u32; 8];
					let mut t214 = t211;
					while t214 != 0 {
						let j = t214.trailing_zeros() as usize;
						t214 &= t214 - 1;
						let t215: *const u8 = (x0b.wrapping_add(208u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256));
						let t216 = i88757a78aa575d89(l, lid0, splat(u32::MAX), t215, t212[j]);
						t213[j] = t216;
					}
					t210 = regs2(t213);
				} else {
					t210 = iff6431d6b59bd218(l, lid0, t202, x0b.wrapping_add(208u64 as usize), x0i, x16);
				}
				x18 = t210;
				let t217 = cge_r(x17, x18);
				let t218 = t202 & t217;
				{
					res = bsl_r(t218, t6, res);
					live = live & !t218;
				}
				let t219 = t202 & live;
				if any(&t219) {
					let t220: R<4>;
					let t221 = bits(&t219);
					if t221.count_ones() <= 2 {
						let t222 = words2(x16);
						let mut t223 = [0u32; 16];
						let mut t224 = t221;
						while t224 != 0 {
							let j = t224.trailing_zeros() as usize;
							t224 &= t224 - 1;
							let t225: *const u8 = (x0b.wrapping_add(208u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256));
							let t226 = ice4b29b35e9a9851(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t225, t222[j]);
							let t227: u64 = t226 as usize as u64;
							t223[j] = t227 as u32;
							t223[8 + j] = (t227 >> 32) as u32;
						}
						t220 = regs4(t223);
					} else {
						t220 = i81cebc37b9e827ea(l, lid0, t219, x0b, x0i, x0b.wrapping_add(208u64 as usize), x0i, x16);
					}
					x19 = t220;
					let t228 = addrs_w(x19, t219);
					x20 = x17;
					let mut t229 = t219;
					loop {
						let t230 = clt_r(x20, x18);
						t229 = t229 & t230;
						if !any(&t229) { break; }
						let mut t231 = Z2;
						let t232 = id4d5c15fffc92359(l, lid0, t229, x0b, x0i, x1, x19, x20);
						let t233 = !t232;
						let t234 = t229 & t233;
						if any(&t234) {
							t231 = t231 | t234;
						}
						let t235: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t229[r], live[r]), t231[r])));
						if any(&t235) {
							let t236: R<2>;
							let t237 = bits(&t235);
							if t237.count_ones() <= 2 {
								let t238 = words4(x19);
								let t239 = words2(x20);
								let mut t240 = [0u32; 8];
								let mut t241 = t237;
								while t241 != 0 {
									let j = t241.trailing_zeros() as usize;
									t241 &= t241 - 1;
									let t242 = i529b6981f76f2f69(l, lid0, splat(u32::MAX), ((t238[8 + j] as u64) << 32 | t238[j] as u64) as usize as *const u8, t239[j]);
									t240[j] = t242 as u32;
								}
								t236 = regs2(t240);
							} else {
								t236 = i3a9a1e2bf6fa96be(l, lid0, t235, x19, x20);
							}
							let t243: R<2>;
							let t244 = bits(&t235);
							if t244.count_ones() <= 2 {
								let t245 = words2(x1);
								let t246 = words2(x20);
								let t247 = words2(t236);
								let t248 = words4(x3);
								let t249 = words2(x4);
								let t250 = words2(x6);
								let mut t251 = [0u32; 8];
								let mut t252 = t244;
								while t252 != 0 {
									let j = t252.trailing_zeros() as usize;
									t252 &= t252 - 1;
									let t253 = i38699e63da90d485(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t245[j], t246[j], t247[j] as i32, ((t248[8 + j] as u64) << 32 | t248[j] as u64) as usize as *const u8, t249[j], t250[j]);
									t251[j] = t253;
								}
								t243 = regs2(t251);
							} else {
								t243 = ifcb6576a7d492083(l, lid0, t235, x0b, x0i, x1, x20, t236, x3, x4, x6);
							}
							x6 = bsl_r(t235, t243, x6);
							if x2 {
								res = bsl_r(t235, x6, res);
								live = live & !t235;
							}
						}
						let t254 = t229 & live;
						let t255 = x20;
						x20 = x20 - t254;
						t229 = t229 & live;
					}
					let t256 = t219 & live;
					if any(&t256) {
						res = bsl_r(t256, x6, res);
						live = live & !t256;
					}
				}
			}
			if any(&live) {
				let t257: R<2>;
				let t258 = bits(&live);
				if t258.count_ones() <= 2 {
					let mut t259 = [0u32; 8];
					let mut t260 = t258;
					while t260 != 0 {
						let j = t260.trailing_zeros() as usize;
						t260 &= t260 - 1;
						let t261: *const u8 = (x0b.wrapping_add(208u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256));
						let t262 = i42e73497ad22bcfd(l, lid0, splat(u32::MAX), t261);
						t259[j] = if t262 { u32::MAX } else { 0 };
					}
					t257 = regs2(t259);
				} else {
					t257 = i5c0ae0ceb5735082(l, lid0, live, x0b.wrapping_add(208u64 as usize), x0i);
				}
				let t263 = !t257;
				let t264 = live & t263;
				{
					res = bsl_r(t264, t6, res);
					live = live & !t264;
				}
				if any(&live) {
					let t265 = ix_on(live, t0);
					let t266 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t265, 256);
					let t267: R<2>;
					let t268 = bits(&live);
					if t268.count_ones() <= 2 {
						let t269 = words4(t266);
						let t270 = words2(x5);
						let mut t271 = [0u32; 8];
						let mut t272 = t268;
						while t272 != 0 {
							let j = t272.trailing_zeros() as usize;
							t272 &= t272 - 1;
							let t273 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t269[8 + j] as u64) << 32 | t269[j] as u64) as usize as *const u8, t270[j], 2u32);
							t271[j] = t273;
						}
						t267 = regs2(t271);
					} else {
						t267 = iac98e9ce7091c25a(l, lid0, live, t266, x5, 2u32);
					}
					x21 = bsl_r(live, t267, x21);
					let t274 = ix_on(live, t0);
					let t275 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t274, 256);
					let t276: R<2>;
					let t277 = bits(&live);
					if t277.count_ones() <= 2 {
						let t278 = words4(t275);
						let t279 = words2(x5);
						let mut t280 = [0u32; 8];
						let mut t281 = t277;
						while t281 != 0 {
							let j = t281.trailing_zeros() as usize;
							t281 &= t281 - 1;
							let t282 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t278[8 + j] as u64) << 32 | t278[j] as u64) as usize as *const u8, t279[j], 3u32);
							t280[j] = t282;
						}
						t276 = regs2(t280);
					} else {
						t276 = iac98e9ce7091c25a(l, lid0, live, t275, x5, 3u32);
					}
					x22 = t276;
					let t283: R<2>;
					let t284 = bits(&live);
					if t284.count_ones() <= 2 {
						let t285 = words2(x21);
						let mut t286 = [0u32; 8];
						let mut t287 = t284;
						while t287 != 0 {
							let j = t287.trailing_zeros() as usize;
							t287 &= t287 - 1;
							let t288 = if02330611c498a8d(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t285[j]);
							t286[j] = vgetq_lane_u32::<0>(t288[0]);
						}
						t283 = regs2(t286);
					} else {
						t283 = i2c8c435b98d56294(l, lid0, live, x0b, x0i, x21);
					}
					x23 = t283;
					let t289 = ix_on(live, t0);
					let t290 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t289, 256);
					let t291: R<2>;
					let t292 = bits(&live);
					if t292.count_ones() <= 2 {
						let t293 = words4(t290);
						let t294 = words2(x1);
						let mut t295 = [0u32; 8];
						let mut t296 = t292;
						while t296 != 0 {
							let j = t296.trailing_zeros() as usize;
							t296 &= t296 - 1;
							let t297 = ia5d73a627542e81d(l, lid0, splat(u32::MAX), ((t293[8 + j] as u64) << 32 | t293[j] as u64) as usize as *const u8, t294[j]);
							t295[j] = if t297 { u32::MAX } else { 0 };
						}
						t291 = regs2(t295);
					} else {
						t291 = i263e13c2604cb973(l, lid0, live, t290, x1);
					}
					let mut t298 = Z2;
					let t299 = live & t291;
					let t300 = live & !t291;
					{
						let t301 = splat((-1i32) as u32);
						t298 = bsl_r(t299, t301, t298);
					}
					{
						let t302 = splat(1i32 as u32);
						t298 = bsl_r(t300, t302, t298);
					}
					x24 = t298;
					let t303: R<2>;
					let t304 = bits(&live);
					if t304.count_ones() <= 2 {
						let mut t305 = [0u32; 8];
						let mut t306 = t304;
						while t306 != 0 {
							let j = t306.trailing_zeros() as usize;
							t306 &= t306 - 1;
							let t307 = idbde7206d442c25b(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)));
							t305[j] = vgetq_lane_u32::<0>(t307[0]);
						}
						t303 = regs2(t305);
					} else {
						t303 = idda97b4c84ffd154(l, lid0, live, x0b, x0i);
					}
					x25 = bsl_r(live, t303, x25);
					let t308: R<2>;
					let t309 = bits(&live);
					if t309.count_ones() <= 2 {
						let t310 = words2(x24);
						let t311 = words2(x25);
						let mut t312 = [0u32; 8];
						let mut t313 = t309;
						while t313 != 0 {
							let j = t313.trailing_zeros() as usize;
							t313 &= t313 - 1;
							let t314: *const u8 = (x0b.wrapping_add(208u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256));
							let t315 = i3bf1a4d00f9b7fff(l, lid0, splat(u32::MAX), t314, t310[j] as i32, t311[j] != 0);
							t312[j] = if t315 { u32::MAX } else { 0 };
						}
						t308 = regs2(t312);
					} else {
						t308 = i77bf2ce460d4341b(l, lid0, live, x0b.wrapping_add(208u64 as usize), x0i, x24, x25);
					}
					x26 = t308;
					let t316: R<2> = R(core::array::from_fn(|r| vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[r])))));
					let t317: R<2>;
					let t318 = bits(&live);
					if t318.count_ones() <= 2 {
						let t319 = words2(t316);
						let t320 = words2(x25);
						let mut t321 = [0u32; 8];
						let mut t322 = t318;
						while t322 != 0 {
							let j = t322.trailing_zeros() as usize;
							t322 &= t322 - 1;
							let t323: *const u8 = (x0b.wrapping_add(208u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256));
							let t324 = i3bf1a4d00f9b7fff(l, lid0, splat(u32::MAX), t323, t319[j] as i32, t320[j] != 0);
							t321[j] = if t324 { u32::MAX } else { 0 };
						}
						t317 = regs2(t321);
					} else {
						t317 = i77bf2ce460d4341b(l, lid0, live, x0b.wrapping_add(208u64 as usize), x0i, t316, x25);
					}
					x27 = t317;
					let t325 = ceq_r(x22, t7);
					let t326 = live & t325;
					if any(&t326) {
						let t327 = ceq_r(x21, t7);
						let t328 = !x27;
						let t329 = t327 | t328;
						let t330 = t326 & t329;
						{
							res = bsl_r(t330, t6, res);
							live = live & !t330;
						}
						let t331 = t326 & live;
						if any(&t331) {
							let t332 = ie75c1d7bbd14542e(l, lid0, t331, x0b, x0i, x21);
							x29 = i19f7e5894b078bf6(l, lid0, t331, t332.as_ptr() as *const u8, 0u32);
							let mut t333 = t331;
							loop {
								let t334 = cne_r(x29, t7);
								t333 = t333 & t334;
								if !any(&t333) { break; }
								let mut t335 = Z2;
								let t336 = id33e022a001d7be1(l, lid0, t333, x0b, x0i, x1, x5, x21, x29);
								let t337 = !t336;
								let t338 = t333 & !t337;
								let mut t339: R<2> = t337;
								if any(&t338) {
									let t340 = i53fcc476828fdf65(l, lid0, t338, x0b, x0i, x1, x5, x29, -1i32);
									let t341 = !t340;
									t339 = bsl_r(t338, t341, t339);
								}
								let t342 = t333 & t339;
								if any(&t342) {
									t335 = t335 | t342;
								}
								let t343: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t333[r], live[r]), t335[r])));
								if any(&t343) {
									let t344: R<2> = R(core::array::from_fn(|r| vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[r])))));
									let t345: R<2>;
									let t346 = bits(&t343);
									if t346.count_ones() <= 2 {
										let t347 = words2(x1);
										let t348 = words2(x29);
										let t349 = words2(t344);
										let t350 = words4(x3);
										let t351 = words2(x4);
										let t352 = words2(x6);
										let mut t353 = [0u32; 8];
										let mut t354 = t346;
										while t354 != 0 {
											let j = t354.trailing_zeros() as usize;
											t354 &= t354 - 1;
											let t355 = i38699e63da90d485(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t347[j], t348[j], t349[j] as i32, ((t350[8 + j] as u64) << 32 | t350[j] as u64) as usize as *const u8, t351[j], t352[j]);
											t353[j] = t355;
										}
										t345 = regs2(t353);
									} else {
										t345 = ifcb6576a7d492083(l, lid0, t343, x0b, x0i, x1, x29, t344, x3, x4, x6);
									}
									x6 = bsl_r(t343, t345, x6);
									if x2 {
										res = bsl_r(t343, x6, res);
										live = live & !t343;
									}
								}
								let t356 = t333 & live;
								let t357 = i19f7e5894b078bf6(l, lid0, t356, t332.as_ptr() as *const u8, 0u32);
								x29 = bsl_r(t356, t357, x29);
								t333 = t333 & live;
							}
							let t358 = t331 & live;
							if any(&t358) {
								res = bsl_r(t358, x6, res);
								live = live & !t358;
							}
						}
					}
					if any(&live) {
						x30 = bsl_r(live, x23, x30);
						let mut t359 = Z2;
						let t360 = live & x26;
						let t361 = live & !x26;
						if any(&t360) {
							let t362: R<2>;
							let t363 = bits(&t360);
							if t363.count_ones() <= 2 {
								let t364 = words2(x22);
								let mut t365 = [0u32; 8];
								let mut t366 = t363;
								while t366 != 0 {
									let j = t366.trailing_zeros() as usize;
									t366 &= t366 - 1;
									let t367 = if02330611c498a8d(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t364[j]);
									t365[j] = vgetq_lane_u32::<0>(t367[0]);
								}
								t362 = regs2(t365);
							} else {
								t362 = i2c8c435b98d56294(l, lid0, t360, x0b, x0i, x22);
							}
							t359 = bsl_r(t360, t362, t359);
						}
						{
							t359 = bsl_r(t361, x23, t359);
						}
						x31 = bsl_r(live, t359, x31);
						let mut t368 = live;
						loop {
							let t369 = clt_r(x30, x31);
							t368 = t368 & t369;
							if !any(&t368) { break; }
							let mut t370 = Z2;
							let t371 = ie1225b3ff7435cca(l, lid0, t368, x0b, x0i, x22, x30);
							let t372 = !t371;
							let t373 = t368 & !t372;
							let mut t374: R<2> = t372;
							if any(&t373) {
								let t375 = id33e022a001d7be1(l, lid0, t373, x0b, x0i, x1, x5, x22, x30);
								let t376 = !t375;
								t374 = bsl_r(t373, t376, t374);
							}
							let t377 = t368 & !t374;
							let mut t378: R<2> = t374;
							if any(&t377) {
								let t379 = i53fcc476828fdf65(l, lid0, t377, x0b, x0i, x1, x5, x30, 1i32);
								let t380 = !t379;
								t378 = bsl_r(t377, t380, t378);
							}
							let t381 = t368 & t378;
							if any(&t381) {
								t370 = t370 | t381;
							}
							let t382: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t368[r], live[r]), t370[r])));
							if any(&t382) {
								let t383: R<2>;
								let t384 = bits(&t382);
								if t384.count_ones() <= 2 {
									let t385 = words2(x1);
									let t386 = words2(x30);
									let t387 = words2(x24);
									let t388 = words4(x3);
									let t389 = words2(x4);
									let t390 = words2(x6);
									let mut t391 = [0u32; 8];
									let mut t392 = t384;
									while t392 != 0 {
										let j = t392.trailing_zeros() as usize;
										t392 &= t392 - 1;
										let t393 = i38699e63da90d485(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t385[j], t386[j], t387[j] as i32, ((t388[8 + j] as u64) << 32 | t388[j] as u64) as usize as *const u8, t389[j], t390[j]);
										t391[j] = t393;
									}
									t383 = regs2(t391);
								} else {
									t383 = ifcb6576a7d492083(l, lid0, t382, x0b, x0i, x1, x30, x24, x3, x4, x6);
								}
								x6 = bsl_r(t382, t383, x6);
								if x2 {
									res = bsl_r(t382, x6, res);
									live = live & !t382;
								}
							}
							let t394 = t368 & live;
							let t395 = x30;
							x30 = x30 - t394;
							t368 = t368 & live;
						}
						if any(&live) {
							let t396 = ceq_r(x21, t7);
							let t397 = !x27;
							let t398 = t396 | t397;
							let t399 = live & t398;
							{
								res = bsl_r(t399, x6, res);
								live = live & !t399;
							}
							if any(&live) {
								x32 = bsl_r(live, x22, x32);
								let mut t400 = live;
								loop {
									let t401 = cne_r(x32, t7);
									let t402 = cne_r(x32, x21);
									let t403 = t401 & t402;
									t400 = t400 & t403;
									if !any(&t400) { break; }
									let t404 = i31f277cb8ee6b3ec(l, lid0, t400, x0b, x0i, x32);
									let t405 = iota(0u32);
									let t406 = ix_on(t400, t405);
									let t407 = ld_u32((t404.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t406, 80);
									x32 = bsl_r(t400, t407, x32);
								}
								let t408 = ceq_r(x32, x21);
								let t409 = live & t408;
								if any(&t409) {
									x32 = x22;
									let mut t410 = t409;
									loop {
										let t411 = cne_r(x32, x21);
										t410 = t410 & t411;
										if !any(&t410) { break; }
										let mut t412 = Z2;
										let t413 = i31f277cb8ee6b3ec(l, lid0, t410, x0b, x0i, x32);
										x34 = 0u32;
										let t414: R<2>;
										let t415 = bits(&t410);
										if t415.count_ones() <= 2 {
											let mut t416 = [0u32; 8];
											let mut t417 = t415;
											while t417 != 0 {
												let j = t417.trailing_zeros() as usize;
												t417 &= t417 - 1;
												let t418: *const u8 = ((t413.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
												let t419 = i65a23afd6e0d9404(l, lid0, splat(u32::MAX), t418);
												t416[j] = t419;
											}
											t414 = regs2(t416);
										} else {
											t414 = id46eb43c2b8c2f19(l, lid0, t410, t413.as_ptr() as *const u8, 0u32);
										}
										x35 = t414;
										let mut t420 = t410;
										loop {
											let t421 = splat(x34);
											let t422 = clt_r(t421, x35);
											t420 = t420 & t422;
											if !any(&t420) { break; }
											let mut t423 = Z2;
											let t424 = splat(x34);
											x36 = ib49e9ef1403aabd7(l, lid0, t420, x0b, x0i, t413.as_ptr() as *const u8, 0u32, t424);
											let t425 = ceq_r(x36, t7);
											let t426 = cge_r(x36, x23);
											let t427 = t425 | t426;
											let t428 = t420 & !t427;
											let mut t429: R<2> = t427;
											if any(&t428) {
												let t430 = iota(0u32);
												let t431 = ix_on(t428, t430);
												let t432 = ld_u32((t413.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t431, 80);
												let t433 = ie1225b3ff7435cca(l, lid0, t428, x0b, x0i, t432, x36);
												let t434 = !t433;
												t429 = bsl_r(t428, t434, t429);
											}
											let t435 = t420 & !t429;
											let mut t436: R<2> = t429;
											if any(&t435) {
												let t437 = id33e022a001d7be1(l, lid0, t435, x0b, x0i, x1, x5, x21, x36);
												let t438 = !t437;
												t436 = bsl_r(t435, t438, t436);
											}
											let t439 = t420 & !t436;
											let mut t440: R<2> = t436;
											if any(&t439) {
												let t441 = i53fcc476828fdf65(l, lid0, t439, x0b, x0i, x1, x5, x36, -1i32);
												let t442 = !t441;
												t440 = bsl_r(t439, t442, t440);
											}
											let t443 = t420 & t440;
											if any(&t443) {
												t423 = t423 | t443;
											}
											let t444: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t420[r], live[r]), t423[r])));
											if any(&t444) {
												let t445: R<2> = R(core::array::from_fn(|r| vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[r])))));
												let t446: R<2>;
												let t447 = bits(&t444);
												if t447.count_ones() <= 2 {
													let t448 = words2(x1);
													let t449 = words2(x36);
													let t450 = words2(t445);
													let t451 = words4(x3);
													let t452 = words2(x4);
													let t453 = words2(x6);
													let mut t454 = [0u32; 8];
													let mut t455 = t447;
													while t455 != 0 {
														let j = t455.trailing_zeros() as usize;
														t455 &= t455 - 1;
														let t456 = i38699e63da90d485(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t448[j], t449[j], t450[j] as i32, ((t451[8 + j] as u64) << 32 | t451[j] as u64) as usize as *const u8, t452[j], t453[j]);
														t454[j] = t456;
													}
													t446 = regs2(t454);
												} else {
													t446 = ifcb6576a7d492083(l, lid0, t444, x0b, x0i, x1, x36, t445, x3, x4, x6);
												}
												x6 = bsl_r(t444, t446, x6);
												if x2 {
													res = bsl_r(t444, x6, res);
													live = live & !t444;
												}
											}
											let t457 = t420 & live;
											let t458 = x34;
											x34 = x34.wrapping_add(1u32);
											t420 = t420 & live;
										}
										let t459: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t410[r], live[r]), t412[r])));
										if any(&t459) {
											let t460 = iota(0u32);
											let t461 = ix_on(t459, t460);
											let t462 = ld_u32((t413.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t461, 80);
											x32 = bsl_r(t459, t462, x32);
										}
										let t463 = t410 & live;
										t410 = t410 & live;
									}
									let t464 = t409 & live;
									if any(&t464) {
										res = bsl_r(t464, x6, res);
										live = live & !t464;
									}
								}
								if any(&live) {
									x37 = 0u32;
									let mut t465 = live;
									loop {
										let t466 = splat(x37);
										let t467 = clt_r(t466, x23);
										t465 = t465 & t467;
										if !any(&t465) { break; }
										let mut t468 = Z2;
										let t469 = splat(x37);
										let t470 = ie1225b3ff7435cca(l, lid0, t465, x0b, x0i, x21, t469);
										let t471 = !t470;
										let t472 = t465 & !t471;
										let mut t473: R<2> = t471;
										if any(&t472) {
											let t474 = splat(x37);
											let t475 = ie1225b3ff7435cca(l, lid0, t472, x0b, x0i, x22, t474);
											t473 = bsl_r(t472, t475, t473);
										}
										let t476 = t465 & !t473;
										let mut t477: R<2> = t473;
										if any(&t476) {
											let t478 = splat(x37);
											let t479 = id33e022a001d7be1(l, lid0, t476, x0b, x0i, x1, x5, x21, t478);
											let t480 = !t479;
											t477 = bsl_r(t476, t480, t477);
										}
										let t481 = t465 & !t477;
										let mut t482: R<2> = t477;
										if any(&t481) {
											let t483 = splat(x37);
											let t484 = i53fcc476828fdf65(l, lid0, t481, x0b, x0i, x1, x5, t483, -1i32);
											let t485 = !t484;
											t482 = bsl_r(t481, t485, t482);
										}
										let t486 = t465 & t482;
										if any(&t486) {
											t468 = t468 | t486;
										}
										let t487: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t465[r], live[r]), t468[r])));
										if any(&t487) {
											let t488: R<2> = R(core::array::from_fn(|r| vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[r])))));
											let t489: R<2>;
											let t490 = bits(&t487);
											if t490.count_ones() <= 2 {
												let t491 = words2(x1);
												let t492 = words2(t488);
												let t493 = words4(x3);
												let t494 = words2(x4);
												let t495 = words2(x6);
												let mut t496 = [0u32; 8];
												let mut t497 = t490;
												while t497 != 0 {
													let j = t497.trailing_zeros() as usize;
													t497 &= t497 - 1;
													let t498 = i38699e63da90d485(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t491[j], x37, t492[j] as i32, ((t493[8 + j] as u64) << 32 | t493[j] as u64) as usize as *const u8, t494[j], t495[j]);
													t496[j] = t498;
												}
												t489 = regs2(t496);
											} else {
												let t499 = splat(x37);
												t489 = ifcb6576a7d492083(l, lid0, t487, x0b, x0i, x1, t499, t488, x3, x4, x6);
											}
											x6 = bsl_r(t487, t489, x6);
											if x2 {
												res = bsl_r(t487, x6, res);
												live = live & !t487;
											}
										}
										let t500 = t465 & live;
										let t501 = x37;
										x37 = x37.wrapping_add(1u32);
										t465 = t465 & live;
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

/// `i128_lt`.
pub(super) unsafe fn i4a8d0c90f1d71eb9(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 16);
	let t3 = iota(x1i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u64(x1b.wrapping_add(8u64 as usize) as *const u8, t4, 16);
	let t6 = lt64s(t2, t5);
	let t7 = ix_on(live, t0);
	let t8 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t7, 16);
	let t9 = ix_on(live, t3);
	let t10 = ld_u64(x1b.wrapping_add(8u64 as usize) as *const u8, t9, 16);
	let t11 = eq64(t8, t10);
	let t12 = ix_on(live, t0);
	let t13 = ld_u64(x0b as *const u8, t12, 16);
	let t14 = ix_on(live, t3);
	let t15 = ld_u64(x1b as *const u8, t14, 16);
	let t16 = lt64(t13, t15);
	let t17 = t11 & t16;
	res = t6 | t17;
	return res;
}

/// `wv_xoutputs`.
pub(super) unsafe fn i4a957ee9568b5990(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: *const u8, x2: R<2>, x3: R<4>, x4: R<2>) -> R<2> {
	let [mut x5, mut x6] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t1, 256);
	x5 = i57573a10148c7564(l, lid0, live, t2, x2);
	let t3 = splat(1u32);
	let t4 = ceq_r(x5, t3);
	let t5 = splat(2u32);
	let t6 = ceq_r(x5, t5);
	let t7 = t4 | t6;
	let t8 = live & t7;
	if any(&t8) {
		let t9 = i4a2f137ce944ef74(l, lid0, t8, x0b, x0i, x2, 0i32 != 0, x3, x4);
		res = bsl_r(t8, t9, res);
		live = live & !t8;
	}
	if any(&live) {
		let t10 = splat(7u32);
		let t11 = ceq_r(x5, t10);
		let t12 = live & t11;
		if any(&t12) {
			let t13 = i4325e1e25eb75546(l, lid0, t12, x0b, x0i, x1, x2);
			let mut t14 = Z2;
			let t15 = t12 & t13;
			let t16 = t12 & !t13;
			{
				t14 = bsl_r(t15, t3, t14);
			}
			{
				let t17 = Z2;
				t14 = bsl_r(t16, t17, t14);
			}
			x6 = bsl_r(t12, t14, x6);
		}
		let t18 = live & !t11;
		if any(&t18) {
			let t19 = splat(4u32);
			let t20 = ceq_r(x5, t19);
			let t21 = t18 & t20;
			let mut t22: R<2> = t20;
			if any(&t21) {
				let t23 = ix_on(t21, t0);
				let t24 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t23, 256);
				let t25: R<2>;
				let t26 = bits(&t21);
				if t26.count_ones() <= 2 {
					let t27 = words4(t24);
					let t28 = words2(x2);
					let mut t29 = [0u32; 8];
					let mut t30 = t26;
					while t30 != 0 {
						let j = t30.trailing_zeros() as usize;
						t30 &= t30 - 1;
						let t31 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), ((t27[8 + j] as u64) << 32 | t27[j] as u64) as usize as *const u8, t28[j]);
						t29[j] = t31;
					}
					t25 = regs2(t29);
				} else {
					t25 = i781c451ddbdf025e(l, lid0, t21, t24, x2);
				}
				let t32 = ceq_r(t25, t19);
				t22 = bsl_r(t21, t32, t22);
			}
			let t33 = t18 & t22;
			if any(&t33) {
				let t34 = i2d8aa74777ea45ad(l, lid0, t33, x0b, x0i, x2, 0u32);
				let t35 = !t34;
				let t36 = t33 & t35;
				let mut t37: R<2> = t35;
				if any(&t36) {
					let t38 = i2d8aa74777ea45ad(l, lid0, t36, x0b, x0i, x2, 1u32);
					let t39 = !t38;
					t37 = bsl_r(t36, t39, t37);
				}
				let mut t40 = Z2;
				let t41 = t33 & t37;
				let t42 = t33 & !t37;
				{
					t40 = bsl_r(t41, t3, t40);
				}
				{
					let t43 = Z2;
					t40 = bsl_r(t42, t43, t40);
				}
				x6 = bsl_r(t33, t40, x6);
			}
			let t44 = t18 & !t22;
			if any(&t44) {
				let t45 = splat(3u32);
				let t46 = ceq_r(x5, t45);
				let t47 = ceq_r(x5, t19);
				let t48 = t46 | t47;
				let t49 = t44 & t48;
				if any(&t49) {
					let t50 = splat64(0u64);
					let t51 = Z2;
					let t52 = i4a2f137ce944ef74(l, lid0, t49, x0b, x0i, x2, 1i32 != 0, t50, t51);
					let t53 = cgt_r(t52, t51);
					let t54 = ix_on(t49, t0);
					let t55 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t54, 256);
					let t56: R<2>;
					let t57 = bits(&t49);
					if t57.count_ones() <= 2 {
						let t58 = words4(t55);
						let t59 = words2(x2);
						let mut t60 = [0u32; 8];
						let mut t61 = t57;
						while t61 != 0 {
							let j = t61.trailing_zeros() as usize;
							t61 &= t61 - 1;
							let t62 = ia5d73a627542e81d(l, lid0, splat(u32::MAX), ((t58[8 + j] as u64) << 32 | t58[j] as u64) as usize as *const u8, t59[j]);
							t60[j] = if t62 { u32::MAX } else { 0 };
						}
						t56 = regs2(t60);
					} else {
						t56 = i263e13c2604cb973(l, lid0, t49, t55, x2);
					}
					let t63: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t53[r])));
					let t64: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t56[r])));
					let t65 = cne_r(t63, t64);
					let mut t66 = Z2;
					let t67 = t49 & t65;
					let t68 = t49 & !t65;
					{
						t66 = bsl_r(t67, t3, t66);
					}
					{
						t66 = bsl_r(t68, t51, t66);
					}
					x6 = bsl_r(t49, t66, x6);
				}
				let t69 = t44 & !t48;
				if any(&t69) {
					let t70 = ix_on(t69, t0);
					let t71 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t70, 256);
					let t72: R<2>;
					let t73 = bits(&t69);
					if t73.count_ones() <= 2 {
						let t74 = words4(t71);
						let t75 = words2(x2);
						let mut t76 = [0u32; 8];
						let mut t77 = t73;
						while t77 != 0 {
							let j = t77.trailing_zeros() as usize;
							t77 &= t77 - 1;
							let t78 = ifb066e14d7cc12e7(l, lid0, splat(u32::MAX), ((t74[8 + j] as u64) << 32 | t74[j] as u64) as usize as *const u8, t75[j]);
							t76[j] = t78;
						}
						t72 = regs2(t76);
					} else {
						t72 = i64766a7a4af7cd88(l, lid0, t69, t71, x2);
					}
					let t79: R<2>;
					let t80 = bits(&t69);
					if t80.count_ones() <= 2 {
						let t81 = words2(x2);
						let mut t82 = [0u32; 8];
						let mut t83 = t80;
						while t83 != 0 {
							let j = t83.trailing_zeros() as usize;
							t83 &= t83 - 1;
							let t84 = i810d499c41928af9(l, lid0, splat(u32::MAX), t81[j], 0u32);
							t82[j] = t84;
						}
						t79 = regs2(t82);
					} else {
						let t85 = Z2;
						t79 = ia1359a0fdae0f49b(l, lid0, t69, x2, t85);
					}
					let t86 = ie52f37ce569ac964(l, lid0, t69, x0b, x0i, t79);
					let t87: R<2>;
					let t88 = bits(&t69);
					if t88.count_ones() <= 2 {
						let t89 = words2(x2);
						let mut t90 = [0u32; 8];
						let mut t91 = t88;
						while t91 != 0 {
							let j = t91.trailing_zeros() as usize;
							t91 &= t91 - 1;
							let t92 = i810d499c41928af9(l, lid0, splat(u32::MAX), t89[j], 1u32);
							t90[j] = t92;
						}
						t87 = regs2(t90);
					} else {
						t87 = ia1359a0fdae0f49b(l, lid0, t69, x2, t3);
					}
					let t93 = ie52f37ce569ac964(l, lid0, t69, x0b, x0i, t87);
					let t94: R<2>;
					let t95 = bits(&t69);
					if t95.count_ones() <= 2 {
						let t96 = words2(t72);
						let t97 = words4(t86);
						let t98 = words4(t93);
						let mut t99 = [0u32; 8];
						let mut t100 = t95;
						while t100 != 0 {
							let j = t100.trailing_zeros() as usize;
							t100 &= t100 - 1;
							let t101 = i0cb4574049686a9f(l, lid0, splat(u32::MAX), t96[j], ((t97[8 + j] as u64) << 32 | t97[j] as u64) as i64, ((t98[8 + j] as u64) << 32 | t98[j] as u64) as i64);
							t99[j] = if t101 { u32::MAX } else { 0 };
						}
						t94 = regs2(t99);
					} else {
						t94 = i3c463b17d7d43b4e(l, lid0, t69, t72, t86, t93);
					}
					let mut t102 = Z2;
					let t103 = t69 & t94;
					let t104 = t69 & !t94;
					{
						t102 = bsl_r(t103, t3, t102);
					}
					{
						let t105 = Z2;
						t102 = bsl_r(t104, t105, t102);
					}
					x6 = bsl_r(t69, t102, x6);
				}
			}
		}
		let t106 = ceq_r(x6, t3);
		let t107 = ne64(x3, splat64(0u64));
		let t108 = t106 & t107;
		let t109 = live & t108;
		if any(&t109) {
			let t110 = ix_on(t109, t0);
			let t111 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t110, 256);
			let t112 = ix_on(t109, t0);
			let t113 = ld_u32(x0b.wrapping_add(200u64 as usize) as *const u8, t112, 256);
			let t114 = bits(&t109);
			if t114.count_ones() <= 2 {
				let t115 = words4(t111);
				let t116 = words2(t113);
				let t117 = words4(x3);
				let t118 = words2(x4);
				let mut t119 = t114;
				while t119 != 0 {
					let j = t119.trailing_zeros() as usize;
					t119 &= t119 - 1;
					i801f0b8e448c8dac(l, lid0, splat(u32::MAX), ((t115[8 + j] as u64) << 32 | t115[j] as u64) as usize as *const u8, t116[j], ((t117[8 + j] as u64) << 32 | t117[j] as u64) as usize as *const u8, t118[j], 1i32, 4294967295u32, 0u32);
				}
			} else {
				let t120 = splat(1i32 as u32);
				let t121 = splat(4294967295u32);
				let t122 = Z2;
				i3256699002eb6545(l, lid0, t109, t111, t113, x3, x4, t120, t121, t122);
			}
		}
		res = bsl_r(live, x6, res);
		live = live & !live;
	}
	res
}

/// `change_rows_header_items_inner`.
pub(super) unsafe fn i4aa4bf9e9ba0cab0(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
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
							let t25 = id4a166413f2b2565(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = regs2(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = id4a166413f2b2565(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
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

/// `cache_find`.
pub(super) unsafe fn i4aeee474343c4bce(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: u32, x3: *const u8) -> R<2> {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let [mut x6, mut x7] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = if6cfa2182ee8fe25(l, lid0, live, x0);
	if ((x4) == (0u32)) {
		res = splat(4294967295u32);
		return res;
	}
	x5 = ia472937c579aa773(l, lid0, live, x0);
	let t0 = id5f3bfe3600ac355(l, lid0, live, x1, x2, x3);
	let t1 = splat(x4.wrapping_sub(1u32));
	x6 = t0 & t1;
	let mut t2 = live;
	loop {
		let t3 = splat(if true { u32::MAX } else { 0 });
		t2 = t2 & t3;
		if !any(&t2) { break; }
		let t4 = splat(4u32);
		let t5 = t4 * x6;
		let t6 = splat(x5);
		let t7 = t6 + t5;
		let t8 = ix_on(t2, t7);
		x7 = ld_u32(x0 as *const u8, t8, 1);
		let t9 = Z2;
		let t10 = ceq_r(x7, t9);
		let t11 = t2 & t10;
		{
			let t12 = splat(4294967295u32);
			res = bsl_r(t11, t12, res);
			live = live & !t11;
		}
		let t13 = t2 & live;
		if any(&t13) {
			let t14: R<2>;
			let t15 = bits(&t13);
			if t15.count_ones() <= 2 {
				let t16 = words2(x7);
				let t17 = words2(x1);
				let mut t18 = [0u32; 8];
				let mut t19 = t15;
				while t19 != 0 {
					let j = t19.trailing_zeros() as usize;
					t19 &= t19 - 1;
					let t20 = ib7152969f18dc84c(l, lid0, splat(u32::MAX), x0, t16[j], t17[j], x2, x3);
					t18[j] = if t20 { u32::MAX } else { 0 };
				}
				t14 = regs2(t18);
			} else {
				t14 = i3a66735e65fecdee(l, lid0, t13, x0, x7, x1, x2, x3);
			}
			let t21 = t13 & t14;
			{
				res = bsl_r(t21, x7, res);
				live = live & !t21;
			}
		}
		let t22 = t2 & live;
		let t23 = splat(1u32);
		let t24 = x6 + t23;
		let t25 = splat(x4.wrapping_sub(1u32));
		x6 = t24 & t25;
		t2 = t2 & live;
	}
	res
}

/// `kctx`.
pub(super) unsafe fn i4b04de308366e025(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> [[u8; 16]; 8] {
	let [mut x1_8, mut x1_12] = [Z2; 2];
	let mut x1_0 = Z4;
	let mut live = k;
	let mut res: [[u8; 16]; 8] = [[0u8; 16]; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x1_0 = ld_u64(x0b as *const u8, t1, 64);
	let t2 = addrs_w(x1_0, live);
	let t3 = ix_on(live, t0);
	x1_8 = ld_u32(x0b.wrapping_add(24u64 as usize) as *const u8, t3, 64);
	let t4 = ix_on(live, t0);
	x1_12 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t4, 64);
	let mut t5 = [[0u8; 16]; 8];
	let t6 = words4(x1_0);
	let t7 = words2(x1_8);
	let t8 = words2(x1_12);
	for j in 0..8 { (t5[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t6[8 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8); (t5[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t7[j]); (t5[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t8[j]); }
	for j in 0..8 { { res[j] = (((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `parts_seal`.
pub(super) unsafe fn i4b53f68289ef5c42(l: &Launch, lid0: u32, x0: *const u8, mut x1: R<2>, x2: u32, x3: u32, shared: *const u8) -> R<2> {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let [mut x5, mut x8, mut x9, mut x10, mut x11, mut x12, mut x15, mut x19, mut x20_0, mut x20_4] = [Z2; 10];
	let [mut x13, mut x14, mut x18] = [Z4; 3];
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	let t0 = iec1da483fafafada(l, lid0, splat(u32::MAX), x1, x2, shared);
	x1 = splat(t0);
	let t1 = splat(1u32);
	x5 = t1;
	let mut t2 = live;
	loop {
		let t3 = clt_r(x5, x1);
		t2 = t2 & t3;
		if !any(&t2) { break; }
		let t4 = bits(&t2);
		if t4.count_ones() <= 2 {
			let mut t5 = t4;
			while t5 != 0 {
				let j = t5.trailing_zeros() as usize;
				t5 &= t5 - 1;
				let t6 = words2(x1);
				let mut x1_j: u32 = t6[j];
				let t7 = words2(x5);
				let mut x5_j: u32 = t7[j];
				loop {
					if !(x5_j < x1_j) { break; }
					x5_j = x5_j.wrapping_shl(1u32 as u32);
				}
				let mut t8 = words2(x5);
				t8[j] = x5_j as u32;
				x5 = regs2(t8);
			}
			break;
		}
		let t9: R<2> = R(core::array::from_fn(|r| vshlq_u32(x5[r], vdupq_n_s32((1u32 & 31) as i32))));
		x5 = bsl_r(t2, t9, x5);
	}
	x6 = 2u32;
	let mut t10 = live;
	loop {
		let t11 = splat(x6);
		let t12 = cle_r(t11, x5);
		t10 = t10 & t12;
		if !any(&t10) { break; }
		let mut t13 = Z2;
		x7 = x6.wrapping_shr(1u32 as u32);
		't14: loop {
			if !(x7 > 0u32) { break; }
			let t15 = iota(x2);
			x8 = bsl_r(t10, t15, x8);
			let mut t16 = t10;
			loop {
				let t17: R<2> = R(core::array::from_fn(|r| vshlq_u32(x5[r], vdupq_n_s32(-1))));
				let t18 = clt_r(x8, t17);
				t16 = t16 & t18;
				if !any(&t16) { break; }
				let mut t19 = Z2;
				let t20 = splat(x7);
				let mut t21x = [0u32; 8];
				let mut t21y = [0u32; 8];
				for r in 0..2 { vst1q_u32(t21x.as_mut_ptr().add(4 * r), x8[r]); vst1q_u32(t21y.as_mut_ptr().add(4 * r), t20[r]); }
				for j in 0..8 { t21x[j] = (t21x[j] as u32).checked_div(t21y[j] as u32).unwrap_or(0) as u32; }
				x9 = R([vld1q_u32(t21x.as_ptr().add(0)), vld1q_u32(t21x.as_ptr().add(4))]);
				let t22 = splat(x7);
				let mut t23x = [0u32; 8];
				let mut t23y = [0u32; 8];
				for r in 0..2 { vst1q_u32(t23x.as_mut_ptr().add(4 * r), x8[r]); vst1q_u32(t23y.as_mut_ptr().add(4 * r), t22[r]); }
				for j in 0..8 { t23x[j] = (t23x[j] as u32).checked_rem(t23y[j] as u32).unwrap_or(0) as u32; }
				x10 = R([vld1q_u32(t23x.as_ptr().add(0)), vld1q_u32(t23x.as_ptr().add(4))]);
				let t24: R<2>;
				if ((x7) == ((x6).wrapping_shr((1u32) as u32))) {
					let t25 = splat(x6);
					let t26 = x9 * t25;
					t24 = t26 + x10;
				} else {
					let t27 = splat(2u32);
					let t28 = x9 * t27;
					let t29 = splat(x7);
					let t30 = t28 * t29;
					t24 = t30 + x10;
				}
				x11 = t24;
				let t31: R<2>;
				if ((x7) == ((x6).wrapping_shr((1u32) as u32))) {
					let t32 = splat(x6);
					let t33 = x9 * t32;
					let t34 = splat(x6);
					let t35 = t33 + t34;
					let t36 = t35 - t1;
					t31 = t36 - x10;
				} else {
					let t37 = splat(x7);
					t31 = x11 + t37;
				}
				x12 = t31;
				let t38 = cge_r(x12, x1);
				let t39 = t16 & t38;
				if any(&t39) {
					t19 = t19 | t39;
				}
				let t40: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t16[r], live[r]), t19[r])));
				if any(&t40) {
					let t41 = splat(8u32);
					let t42 = t41 * x11;
					let t43 = splat(336u32);
					let t44 = t43 + t42;
					let t45 = ix_on(t40, t44);
					x13 = ld_u64(x0 as *const u8, t45, 1);
					let t46 = t41 * x12;
					let t47 = t43 + t46;
					let t48 = ix_on(t40, t47);
					x14 = ld_u64(x0 as *const u8, t48, 1);
					let t49 = lt64s(x14, x13);
					let t50 = t40 & t49;
					{
						let t51 = t41 * x11;
						let t52 = t43 + t51;
						let t53 = words2(t52);
						stj_u64(t50, x14, |j| (x0 as *mut u8).add(t53[j] as usize * 1));
						let t54 = t41 * x12;
						let t55 = t43 + t54;
						let t56 = words2(t55);
						stj_u64(t50, x13, |j| (x0 as *mut u8).add(t56[j] as usize * 1));
					}
				}
				let t57 = t16 & live;
				let t58 = splat(x3);
				let t59 = x8 + t58;
				x8 = bsl_r(t57, t59, x8);
			}
			i33c4e8cd5e2c45f5(l, lid0, t10);
			x7 = x7.wrapping_shr(1u32 as u32);
		}
		let t60 = t10 & live;
		x6 = x6.wrapping_shl(1u32 as u32);
	}
	let t61 = Z2;
	x15 = t61;
	x16 = 0u32;
	let mut t62 = live;
	loop {
		let t63 = splat(x16);
		let t64 = clt_r(t63, x1);
		t62 = t62 & t64;
		if !any(&t62) { break; }
		x17 = x2.wrapping_add(x16);
		let t65 = iota(x17);
		let t66 = clt_r(t65, x1);
		let mut t67 = Z4;
		let t68 = t62 & t66;
		let t69 = t62 & !t66;
		if any(&t68) {
			let t70: R<4>;
			if (8u32) == 8u32 && ((x17.wrapping_mul(8u32).wrapping_add(336u32)) as u64) + 7 * ((8u32) as u64) <= u32::MAX as u64 && all(&t68) {
				let t71 = (x0 as *const u8).add((x17.wrapping_mul(8u32).wrapping_add(336u32) as usize) * 1);
				let t72 = vld2q_u32((t71 as *const u32).add(0));
				let t73 = vld2q_u32((t71 as *const u32).add(8));
				t70 = R([t72.0, t73.0, t72.1, t73.1]);
			} else {
				let mut t74 = Z4;
				if ((x17.wrapping_mul(8u32).wrapping_add(336u32)) as u64) + 7 * ((8u32) as u64) <= u32::MAX as u64 && all(&t68) {
					let t75 = (x0 as *const u8).add((x17.wrapping_mul(8u32).wrapping_add(336u32) as usize) * 1);
					let t76 = (8u32 as usize) * 1;
					t74 = ldj_u64(|j| t75.add(j * t76) as *const u8);
				} else {
					let t77: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x17.wrapping_mul(8u32).wrapping_add(336u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32))));
					let t78 = ix_on(t68, t77);
					t74 = ld_u64(x0 as *const u8, t78, 1);
				}
				t70 = t74;
			}
			t67 = bsl_w(t68, t70, t67);
		}
		{
			let t79 = splat64(0i64 as u64);
			t67 = bsl_w(t69, t79, t67);
		}
		x18 = t67;
		let t80 = clt_r(t65, x1);
		let t81: R<4>;
		if (8u32) == 8u32 && ((x17.wrapping_sub(1u32).wrapping_mul(8u32).wrapping_add(336u32)) as u64) + 7 * ((8u32) as u64) <= u32::MAX as u64 && all(&t62) {
			let t82 = (x0 as *const u8).add((x17.wrapping_sub(1u32).wrapping_mul(8u32).wrapping_add(336u32) as usize) * 1);
			let t83 = vld2q_u32((t82 as *const u32).add(0));
			let t84 = vld2q_u32((t82 as *const u32).add(8));
			t81 = R([t83.0, t84.0, t83.1, t84.1]);
		} else {
			let mut t85 = Z4;
			if ((x17.wrapping_sub(1u32).wrapping_mul(8u32).wrapping_add(336u32)) as u64) + 7 * ((8u32) as u64) <= u32::MAX as u64 && all(&t62) {
				let t86 = (x0 as *const u8).add((x17.wrapping_sub(1u32).wrapping_mul(8u32).wrapping_add(336u32) as usize) * 1);
				let t87 = (8u32 as usize) * 1;
				t85 = ldj_u64(|j| t86.add(j * t87) as *const u8);
			} else {
				let t88: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x17.wrapping_sub(1u32).wrapping_mul(8u32).wrapping_add(336u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32))));
				let t89 = ix_on(t62, t88);
				t85 = ld_u64(x0 as *const u8, t89, 1);
			}
			t81 = t85;
		}
		let t90 = ne64(t81, x18);
		let t91 = ceq_r(t65, t61);
		let t92 = t91 | t90;
		x19 = t80 & t92;
		let mut t93 = Z2;
		let t94 = t62 & x19;
		let t95 = t62 & !x19;
		{
			t93 = bsl_r(t94, t1, t93);
		}
		{
			t93 = bsl_r(t95, t61, t93);
		}
		let t96 = idb5e05d71bba5f16(l, lid0, t62, t93, x2, x3, shared);
		let t97 = iota(0u32);
		let t98 = ix_on(t62, t97);
		x20_0 = ld_u32((t96.as_ptr() as *const u8) as *const u8, t98, 8);
		let t99 = ix_on(t62, t97);
		x20_4 = ld_u32((t96.as_ptr() as *const u8).wrapping_add(4) as *const u8, t99, 8);
		i33c4e8cd5e2c45f5(l, lid0, t62);
		let t100 = t62 & x19;
		{
			let t101 = x15 + x20_0;
			let t102 = splat(8u32);
			let t103 = t102 * t101;
			let t104 = splat(336u32);
			let t105 = t104 + t103;
			let t106 = words2(t105);
			stj_u64(t100, x18, |j| (x0 as *mut u8).add(t106[j] as usize * 1));
		}
		let t107 = x15 + x20_4;
		x15 = bsl_r(t62, t107, x15);
		i33c4e8cd5e2c45f5(l, lid0, t62);
		let t108 = t62 & live;
		x16 = x16.wrapping_add(x3);
	}
	if (((x2) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x2) as u64) || ((0u32) as u64) > ((x2) as u64 + 7))) {
	} else {
		let t109 = iota(x2);
		let t110 = ceq_r(t109, t61);
		let t111 = live & t110;
		{
			let t112 = splat(8u32);
			let t113 = t112 * x15;
			let t114 = splat(16u32);
			let t115 = t114 + t113;
			let t116 = words2(t115);
			let t117 = bits(&t111);
			if t117 != 0 { let j = 31 - t117.leading_zeros() as usize; (x0.wrapping_add(320usize) as *mut u64).write_unaligned((t116[j] as usize).wrapping_mul(1) as u64); }
			let t118 = words2(x15);
			let t119 = bits(&t111);
			if t119 != 0 { let j = 31 - t119.leading_zeros() as usize; (x0.wrapping_add(328usize) as *mut u64).write_unaligned((t118[j] as usize).wrapping_mul(1) as u64); }
		}
	}
	res = x15;
	return res;
}

/// `clif_f16_number`.
pub(super) unsafe fn i4b7522251c5bba93(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: R<4>, x3: R<2>) -> R<2> {
	let [mut x4, mut x5, mut x6] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	let t0: R<2> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
	let t1 = ia3ea3b873bcc775e(l, lid0, live, x0, &mut (*x1), x2, 0u32, t0);
	let t2 = splat(1023u32);
	let t3 = x3 & t2;
	let t4 = ie14263f264ff1a77(l, lid0, live, x0, &mut (*x1), x2, t1, t3, 1u32);
	x4 = lo(t4);
	x5 = iba3b7b59e036cf74(l, lid0, live, x0, &mut (*x1), x2, 76u32);
	let t5 = clt_r(x4, x5);
	let t6 = live & t5;
	{
		res = bsl_r(t6, x4, res);
		live = live & !t6;
	}
	if any(&live) {
		let t7 = ia2dbc661e811cffd(l, lid0, live, x0, &mut (*x1), x2, 0u32, x3);
		x6 = lo(t7);
		let t8 = x4 - x5;
		let t9 = iba3b7b59e036cf74(l, lid0, live, x0, &mut (*x1), x2, 80u32);
		let t10 = t8 * t9;
		let t11 = x5 + t10;
		let t12 = t11 + x6;
		res = bsl_r(live, t12, res);
		live = live & !live;
	}
	res
}

/// `enc_end_field`.
pub(super) unsafe fn i4bc1bbeb77100948(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<2>, x2: R<2>) -> R<2> {
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z2;
	let t0: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<6>(x0[r])));
	let t1: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<26>(x0[r])));
	let t2 = cat_w(t0, t1);
	let t3 = splat64((63u64 as usize as *const u8) as usize as u64) + t2;
	let (mut t4xl, mut t4xh, mut t4yl, mut t4yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
	vst1q_u32(t4xl.as_mut_ptr().add(0), t3[0]); vst1q_u32(t4xh.as_mut_ptr().add(0), t3[2]); vst1q_u32(t4yl.as_mut_ptr().add(0), x1[0]); vst1q_u32(t4yh.as_mut_ptr().add(0), Z);
	vst1q_u32(t4xl.as_mut_ptr().add(4), t3[1]); vst1q_u32(t4xh.as_mut_ptr().add(4), t3[3]); vst1q_u32(t4yl.as_mut_ptr().add(4), x1[1]); vst1q_u32(t4yh.as_mut_ptr().add(4), Z);
	for j in 0..8 { let q = (((t4xh[j] as u64) << 32 | t4xl[j] as u64) as u64).checked_div(((t4yh[j] as u64) << 32 | t4yl[j] as u64) as u64).unwrap_or(0) as u64; t4xl[j] = q as u32; t4xh[j] = (q >> 32) as u32; }
	let t5: R<2> = R([vld1q_u32(t4xl.as_ptr().add(0)), vld1q_u32(t4xl.as_ptr().add(4))]);
	let t6: R<2> = R([vld1q_u32(t4xh.as_ptr().add(0)), vld1q_u32(t4xh.as_ptr().add(4))]);
	let t7 = cat_w(t5, t6);
	x3 = t7 + splat64(1u64);
	let t8: R<2> = lo(x2);
	let t9 = lt64(x3, cat_w(t8, Z2));
	let mut t10 = Z2;
	let t11 = live & t9;
	let t12 = live & !t9;
	{
		let t13: R<2> = lo(x3);
		t10 = bsl_r(t11, t13, t10);
	}
	{
		t10 = bsl_r(t12, x2, t10);
	}
	res = t10;
	return res;
}

/// `text_len`.
pub(super) unsafe fn i4bd26c19830075e7(l: &Launch, lid0: u32, x0: *const u8) -> R<2> {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	let [mut x1, mut x2, mut x3, mut x4] = [Z2; 4];
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	x1 = splat(a0);
	let t0 = Z2;
	x4 = t0;
	let mut t1 = live;
	loop {
		let t2 = ia0861403ac409a4e(l, lid0, t1, x0, &mut x1, &mut x2);
		x3 = t2;
		let t3 = cne_r(t2, t0);
		let t4 = splat(4294967295u32);
		let t5 = cne_r(x3, t4);
		let t6 = t3 & t5;
		t1 = t1 & t6;
		if !any(&t1) { break; }
		let t7 = x4 + x3;
		x4 = bsl_r(t1, t7, x4);
	}
	res = x4;
	return res;
}

/// `chains_place_inner`.
pub(super) unsafe fn i4be6424d5b3f593d(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: *const u8 = core::ptr::null();
	let mut x38: u32 = 0;
	let mut x39: u32 = 0;
	let [mut x35, mut x36, mut x37, mut x40] = [Z2; 4];
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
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
		let t12 = iecf3502ba2976e2f(l, lid0, live, t0.as_ptr(), arg2);
		x34 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x35 = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(16u32).wrapping_add(1200u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(16u32))));
		let t13 = ix_on(live, x35);
		x36 = ld_u32(x34 as *const u8, t13, 1);
		let t14 = splat(4u32);
		let t15 = x35 + t14;
		let t16 = ix_on(live, t15);
		x37 = ld_u32(x34 as *const u8, t16, 1);
		x38 = (x34.wrapping_add(488usize) as *const u32).read_unaligned();
		x39 = 0u32;
		let mut t17 = live;
		loop {
			let t18 = splat(x39);
			let t19 = clt_r(t18, x37);
			t17 = t17 & t19;
			if !any(&t17) { break; }
			let t20 = splat(x39);
			let t21 = x36 + t20;
			let t22 = t14 * t21;
			let t23 = splat(x38);
			let t24 = t23 + t22;
			let t25 = ix_on(t17, t24);
			let t26 = ld_u32(x34 as *const u8, t25, 1);
			x40 = ic93258ad73578a0a(l, lid0, t17, t12.as_ptr(), x34, x32, x39, t26);
			let t27 = Z2;
			let t28 = cne_r(x40, t27);
			let t29 = t17 & t28;
			if any(&t29) {
				let t30 = splat(12u32);
				let t31 = x35 + t30;
				let t32 = words2(t31);
				stj_u32(t29, x40, |j| (x34 as *mut u8).add(t32[j] as usize * 1));
				live = live & !t29;
			}
			let t33 = t17 & live;
			let t34 = x39;
			x39 = x39.wrapping_add(1u32);
			t17 = t17 & live;
		}
	}
}

/// `delta_start`.
pub(super) unsafe fn i4bf1106908bfb73b(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<2> {
	let [mut x2, mut x3] = [Z2; 2];
	let mut x4 = Z4;
	let mut live = k;
	let mut res = Z2;
	x2 = Z2;
	x3 = x1;
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x3, t1);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3: R<4>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let t5 = words2(x3);
			let mut t6 = [0u32; 16];
			let mut t7 = t4;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = if229e26828adcf7e(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), t5[j]);
				let t9: u64 = t8 as usize as u64;
				t6[j] = t9 as u32;
				t6[8 + j] = (t9 >> 32) as u32;
			}
			t3 = regs4(t6);
		} else {
			t3 = i57367a3951b6f8ca(l, lid0, t0, x0b, x0i, x3);
		}
		x4 = t3;
		let t10 = addrs_w(x4, t0);
		let t11: R<2>;
		let t12 = bits(&t0);
		if t12.count_ones() <= 2 {
			let t13 = words4(x4);
			let mut t14 = [0u32; 8];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = idd17666eae9f8eed(l, lid0, splat(u32::MAX), ((t13[8 + j] as u64) << 32 | t13[j] as u64) as usize as *const u8);
				t14[j] = if t16 { u32::MAX } else { 0 };
			}
			t11 = regs2(t14);
		} else {
			t11 = idf1bf0d3e4699a50(l, lid0, t0, x4);
		}
		let t17 = !t11;
		let t18 = t0 & t17;
		if any(&t18) {
			let t19: R<2>;
			let t20 = bits(&t18);
			if t20.count_ones() <= 2 {
				let t21 = words4(x4);
				let mut t22 = [0u32; 8];
				let mut t23 = t20;
				while t23 != 0 {
					let j = t23.trailing_zeros() as usize;
					t23 &= t23 - 1;
					let t24 = ie4a30fa8b9bff03c(l, lid0, splat(u32::MAX), ((t21[8 + j] as u64) << 32 | t21[j] as u64) as usize as *const u8);
					t22[j] = t24;
				}
				t19 = regs2(t22);
			} else {
				t19 = i80d312a2d43f62e0(l, lid0, t18, x4);
			}
			let t25 = x2 + t19;
			res = bsl_r(t18, t25, res);
			live = live & !t18;
		}
		let t26 = t0 & live;
		if any(&t26) {
			let t27: R<2>;
			let t28 = bits(&t26);
			if t28.count_ones() <= 2 {
				let t29 = words4(x4);
				let mut t30 = [0u32; 8];
				let mut t31 = t28;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					let t32 = ib982d6185cf64269(l, lid0, splat(u32::MAX), ((t29[8 + j] as u64) << 32 | t29[j] as u64) as usize as *const u8);
					t30[j] = t32;
				}
				t27 = regs2(t30);
			} else {
				t27 = ibac6f3f262721009(l, lid0, t26, x4);
			}
			let t33 = x2 + t27;
			x2 = bsl_r(t26, t33, x2);
			let t34: R<2>;
			let t35 = bits(&t26);
			if t35.count_ones() <= 2 {
				let t36 = words4(x4);
				let mut t37 = [0u32; 8];
				let mut t38 = t35;
				while t38 != 0 {
					let j = t38.trailing_zeros() as usize;
					t38 &= t38 - 1;
					let t39 = ia1d39e564367d042(l, lid0, splat(u32::MAX), ((t36[8 + j] as u64) << 32 | t36[j] as u64) as usize as *const u8);
					t37[j] = t39;
				}
				t34 = regs2(t37);
			} else {
				t34 = i6f108149736d4ed5(l, lid0, t26, x4);
			}
			x3 = t34;
		}
		t0 = t0 & live;
	}
	if any(&live) {
		res = bsl_r(live, x2, res);
		live = live & !live;
	}
	res
}

/// `house_places`.
#[inline]
pub(super) unsafe fn i4c14ba4ee2514740(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8) -> *const u8 {
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	let t0 = if229e26828adcf7e(l, lid0, live, x1, (x0.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = t0.wrapping_add((x2 as *const u64).read_unaligned() as usize);
	return res;
}

/// `delta_first`.
#[inline]
pub(super) unsafe fn i4c2ae06c35142095(l: &Launch, lid0: u32, arg5: *const u8, ph: &PhaseP, x2: u32) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	let t0 = ie2465308462b2f60(l, lid0, arg5, ph);
	res = (t0.wrapping_add(3u64.wrapping_mul(4u64) as usize).wrapping_add((x2 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `k0_pass_stmts_inner`.
pub(super) unsafe fn i4c54700e1b3fbe58(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, shared: *const u8, shared_x28: *const u8, x29: u32, x30: u32, x31: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: bool = false;
	let mut x37: *const u8 = core::ptr::null();
	let mut x38: *const u8 = core::ptr::null();
	let mut x39: *const u8 = core::ptr::null();
	let mut x40: u32 = 0;
	let mut x41: u32 = 0;
	let mut x43: u32 = 0;
	let mut x44: u32 = 0;
	let mut x45: u32 = 0;
	let mut x46: u32 = 0;
	let mut x47: u32 = 0;
	let [mut x42, mut x48, mut x49_0, mut x49_4] = [Z2; 4];
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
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
	x37 = if229e26828adcf7e(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x38 = i37de4d65f9a48ba9(l, lid0, splat(u32::MAX), t0.as_ptr(), arg2);
	x39 = if229e26828adcf7e(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x40 = i6416d751ff0676a5(l, lid0, splat(u32::MAX), x38);
	x41 = i1bb0b02f9dad0f9f(l, lid0, splat(u32::MAX), x37, x40);
	let t16 = ia4ac07dfdbc72a06(l, lid0, splat(u32::MAX), x40);
	let t17: u32;
	if ((x41) > (0u32)) {
		t17 = x41;
	} else {
		t17 = 1u32;
	}
	let t18 = i6da19d5d55f35905(l, lid0, splat(u32::MAX), arg5, 2u32, t16.wrapping_add(40u32.wrapping_mul(t17)) as u64);
	if !(t18) {
		return;
	}
	let t19 = Z2;
	x42 = t19;
	x43 = 0u32;
	loop {
		if !(x43 < x35) { break; }
		let t20 = splat((x37.wrapping_add((400u32.wrapping_add(4u32.wrapping_mul(x43)) as u64) as usize) as *const u32).read_unaligned());
		x42 = x42 + t20;
		let t21 = x43;
		x43 = x43.wrapping_add(1u32);
	}
	let t22 = i63b5243508056553(l, lid0, t0.as_ptr(), x38, x39, x35);
	x45 = i0e2a4e2fc3b6ec5a(l, lid0, t0.as_ptr(), x38, x35);
	x46 = 0u32;
	loop {
		if !(x46 < x45) { break; }
		x47 = x30.wrapping_add(x46);
		let t23 = iota(x47);
		let t24 = splat(x45);
		let t25 = clt_r(t23, t24);
		let mut t26: R<2> = t25;
		if any(&t25) {
			let t27: R<2>;
			let t28 = bits(&t25);
			if t28.count_ones() <= 2 {
				let mut t29 = [0u32; 8];
				let mut t30 = t28;
				while t30 != 0 {
					let j = t30.trailing_zeros() as usize;
					t30 &= t30 - 1;
					let t31 = i8e4fff2aa7dd5d06(l, lid0, t22.as_ptr(), x47.wrapping_add(j as u32));
					t29[j] = vgetq_lane_u32::<0>(t31[0]);
				}
				t27 = regs2(t29);
			} else {
				t27 = ia01b8ebdf5a48850(l, lid0, t25, t22.as_ptr(), x47);
			}
			t26 = bsl_r(t25, t27, t26);
		}
		x48 = t26;
		let mut t32 = Z2;
		let t33 = !x48;
		{
			let t34 = splat(1u32);
			t32 = bsl_r(x48, t34, t32);
		}
		{
			t32 = bsl_r(t33, t19, t32);
		}
		let t35 = idb5e05d71bba5f16(l, lid0, splat(u32::MAX), t32, x30, x31, shared);
		let t36 = iota(0u32);
		x49_0 = ld_u32((t35.as_ptr() as *const u8) as *const u8, t36, 8);
		x49_4 = ld_u32((t35.as_ptr() as *const u8).wrapping_add(4) as *const u8, t36, 8);
		{
			let t37: R<2>;
			let t38 = bits(&x48);
			if t38.count_ones() <= 2 {
				let mut t39 = [0u32; 8];
				let mut t40 = t38;
				while t40 != 0 {
					let j = t40.trailing_zeros() as usize;
					t40 &= t40 - 1;
					let t41 = ia4ac07dfdbc72a06(l, lid0, splat(u32::MAX), x40);
					t39[j] = t41;
				}
				t37 = regs2(t39);
			} else {
				let t42 = ia4ac07dfdbc72a06(l, lid0, x48, x40);
				t37 = splat(t42);
			}
			let t43: R<2>;
			let t44 = bits(&x48);
			if t44.count_ones() <= 2 {
				let mut t45 = [0u32; 8];
				let mut t46 = t44;
				while t46 != 0 {
					let j = t46.trailing_zeros() as usize;
					t46 &= t46 - 1;
					let t47 = i1bb0b02f9dad0f9f(l, lid0, splat(u32::MAX), x37, x40);
					t45[j] = t47;
				}
				t43 = regs2(t45);
			} else {
				let t48 = i1bb0b02f9dad0f9f(l, lid0, x48, x37, x40);
				t43 = splat(t48);
			}
			let t49 = splat(32u32);
			let t50 = t49 * t43;
			let t51 = t37 + t50;
			let t52 = x42 + x49_0;
			let t53 = splat(2u32);
			let t54 = t53 * t52;
			let t55 = t54 + t19;
			let t56 = splat(4u32);
			let t57 = t56 * t55;
			let t58 = t51 + t57;
			let t59 = splat(x35);
			let t60 = words2(t58);
			stj_u32(x48, t59, |j| (x37 as *mut u8).add(t60[j] as usize * 1));
			let t61: R<2>;
			let t62 = bits(&x48);
			if t62.count_ones() <= 2 {
				let mut t63 = [0u32; 8];
				let mut t64 = t62;
				while t64 != 0 {
					let j = t64.trailing_zeros() as usize;
					t64 &= t64 - 1;
					let t65 = ia4ac07dfdbc72a06(l, lid0, splat(u32::MAX), x40);
					t63[j] = t65;
				}
				t61 = regs2(t63);
			} else {
				let t66 = ia4ac07dfdbc72a06(l, lid0, x48, x40);
				t61 = splat(t66);
			}
			let t67: R<2>;
			let t68 = bits(&x48);
			if t68.count_ones() <= 2 {
				let mut t69 = [0u32; 8];
				let mut t70 = t68;
				while t70 != 0 {
					let j = t70.trailing_zeros() as usize;
					t70 &= t70 - 1;
					let t71 = i1bb0b02f9dad0f9f(l, lid0, splat(u32::MAX), x37, x40);
					t69[j] = t71;
				}
				t67 = regs2(t69);
			} else {
				let t72 = i1bb0b02f9dad0f9f(l, lid0, x48, x37, x40);
				t67 = splat(t72);
			}
			let t73 = t49 * t67;
			let t74 = t61 + t73;
			let t75 = x42 + x49_0;
			let t76 = t53 * t75;
			let t77 = splat(1u32);
			let t78 = t76 + t77;
			let t79 = t56 * t78;
			let t80 = t74 + t79;
			let t81 = words2(t80);
			stj_u32(x48, t23, |j| (x37 as *mut u8).add(t81[j] as usize * 1));
		}
		x42 = x42 + x49_4;
		x46 = x46.wrapping_add(x31);
	}
}

/// `merge_sketch_items_n`.
pub(super) unsafe fn i4c56abd763adab97(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = ie27c81ffc5e4013b(l, lid0, live, x0, x1, x2, 0i32 != 0);
	let t1 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, (t0.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned());
	x8 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		t4 = ib8d61d524b324278(l, lid0, live, t0.as_ptr());
	}
	res = t4;
	return res;
}

/// `rr_sym_value`.
#[inline]
pub(super) unsafe fn i4cc6d9b977b01ede(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i615bbdcd81715c06(l, lid0, live, x0, x1);
	res = ((x0.wrapping_add(16usize) as *const *const u8).read_unaligned().wrapping_add(t0.wrapping_add(4u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `col_val`.
pub(super) unsafe fn i4cd05dd80ba711de(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = x1 + t0;
	let t2: R<2> = lo(t1);
	let t3 = x0 + cat_w(t2, Z2);
	let t4 = lda_u32(t3, live);
	let t5 = splat(12u32);
	let t6 = x1 + t5;
	let t7: R<2> = lo(t6);
	let t8 = x0 + cat_w(t7, Z2);
	let t9 = lda_u32(t8, live);
	let t10: R<2> = lo(t9);
	let t11 = shl64(cat_w(t10, Z2), 32u64 as u32);
	let t12: R<2> = lo(t4);
	res = cat_w(t12, Z2) | t11;
	return res;
}

/// `cache_find`.
pub(super) unsafe fn i4cdfbbebd37ec974(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: *const u8) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = if6cfa2182ee8fe25(l, lid0, live, x0);
	if ((x4) == (0u32)) {
		res = 4294967295u32;
		return res;
	}
	x5 = ia472937c579aa773(l, lid0, live, x0);
	let t0 = i8b0e142c3b13ecea(l, lid0, live, x1, x2, x3);
	x6 = t0 & x4.wrapping_sub(1u32);
	't1: loop {
		if !true { break; }
		x7 = (x0.wrapping_add((x5.wrapping_add(4u32.wrapping_mul(x6)) as u64) as usize) as *const u32).read_unaligned();
		if ((x7) == (0u32)) {
			res = 4294967295u32;
			return res;
		}
		let t2 = ib7152969f18dc84c(l, lid0, live, x0, x7, x1, x2, x3);
		if t2 {
			res = x7;
			return res;
		}
		x6 = x6.wrapping_add(1u32) & x4.wrapping_sub(1u32);
	}
	res
}

/// `wv_holds`.
pub(super) unsafe fn i4cf7f1e0a4f9a322(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: i64, x3: *const u8, x4: u32, x5: u32) -> R<2> {
	let mut x8: u32 = 0;
	let [mut x6, mut x7] = [Z4; 2];
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	let t0 = i810d499c41928af9(l, lid0, splat(u32::MAX), x5, 0u32);
	x6 = i623b6264893cfa30(l, lid0, splat(u32::MAX), x0, x1, x2, x3, x4, t0);
	let t1 = i810d499c41928af9(l, lid0, splat(u32::MAX), x5, 1u32);
	x7 = i623b6264893cfa30(l, lid0, splat(u32::MAX), x0, x1, x2, x3, x4, t1);
	x8 = ifb066e14d7cc12e7(l, lid0, splat(u32::MAX), x0, x5);
	if ((x8) == (0u32)) {
		res = eq64(x6, x7);
		return res;
	}
	if ((x8) == (1u32)) {
		res = ne64(x6, x7);
		return res;
	}
	if ((x8) == (2u32)) {
		res = lt64s(x6, x7);
		return res;
	}
	if ((x8) == (3u32)) {
		res = ge64s(x7, x6);
		return res;
	}
	if ((x8) == (4u32)) {
		res = lt64s(x7, x6);
		return res;
	}
	res = ge64s(x6, x7);
	return res;
}

/// `fx_capped`.
pub(super) unsafe fn i4cfbcaa922c48da8(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t1, 256);
	let t3 = splat(4u32);
	let t4 = ceq_r(t2, t3);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t5, 256);
	let t7 = splat(1u32);
	let t8 = ceq_r(t6, t7);
	res = t4 & t8;
	return res;
}

/// `consolidate_places_items_n`.
pub(super) unsafe fn i4d541f47ff14d1d1(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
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
		let t5 = i09079509f58307b1(l, lid0, live, t2.as_ptr());
		let t6 = if17a590662572542(l, lid0, live, t0.as_ptr());
		let t7 = if17a590662572542(l, lid0, live, t0.as_ptr());
		let t8 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
		let t9: u32 = (t6.as_ptr() as *const u32).read_unaligned().wrapping_add((t7.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned()).wrapping_mul(t8);
		let t10 = i77d0fa05e70b412e(l, lid0, live, t5, t9);
		let t11 = if17a590662572542(l, lid0, live, t0.as_ptr());
		let t12 = i7fbb56baed770f6c(l, lid0, live, t0.as_ptr(), x8);
		let t13: u32 = (t11.as_ptr() as *const u32).read_unaligned().wrapping_mul((t12.as_ptr().wrapping_add(228usize) as *const u32).read_unaligned().wrapping_add(1u32));
		let t14 = i77d0fa05e70b412e(l, lid0, live, t10, t13);
		let t15 = ie887d30dd9d84611(l, lid0, live, (t0.as_ptr().wrapping_add(184usize) as *const *const u8).read_unaligned());
		let t16 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
		t4 = i77d0fa05e70b412e(l, lid0, live, t14, t15.wrapping_mul(t16));
	}
	res = t4;
	return res;
}

/// `ic_data`.
#[inline]
pub(super) unsafe fn i4d701c88fb99c125(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> *const u8 {
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	let t0 = ie0ed307f4b175115(l, lid0, live, x0, 48u32, 8u32);
	res = x0.wrapping_add((t0 as u64) as usize);
	return res;
}

/// `phase_parts`.
pub(super) unsafe fn i4d9b3b230e00d933(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: *const u8, x4: u32) {
	let mut x6 = [[0u8; 48]; 8];
	let mut x7: u32 = 0;
	let [mut x5_0, mut x5_4, mut x5_8, mut x5_12, mut x5_16, mut x5_20] = [Z2; 6];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x4);
	let t1 = i4e95350f6e635b18(l, lid0, live, x1b, x1i, t0);
	let t2 = iota(0u32);
	let t3 = ix_on(live, t2);
	x5_0 = ld_u32((t1.as_ptr() as *const u8) as *const u8, t3, 24);
	let t4 = ix_on(live, t2);
	x5_4 = ld_u32((t1.as_ptr() as *const u8).wrapping_add(4) as *const u8, t4, 24);
	let t5 = ix_on(live, t2);
	x5_8 = ld_u32((t1.as_ptr() as *const u8).wrapping_add(8) as *const u8, t5, 24);
	let t6 = ix_on(live, t2);
	x5_12 = ld_u32((t1.as_ptr() as *const u8).wrapping_add(12) as *const u8, t6, 24);
	let t7 = ix_on(live, t2);
	x5_16 = ld_u32((t1.as_ptr() as *const u8).wrapping_add(16) as *const u8, t7, 24);
	let t8 = ix_on(live, t2);
	x5_20 = ld_u32((t1.as_ptr() as *const u8).wrapping_add(20) as *const u8, t8, 24);
	let t9 = words2(live);
	for j in 0..8 { if t9[j] != 0 { core::ptr::write_bytes(((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *mut u8, 0, 48); } }
	let t10 = iab223fa3e2dc7c8e(l, lid0, live, x0b, x0i, x1b, x1i, x5_0);
	let t11 = words2(t2);
	stj_u64(live, t10, |j| ((x6.as_mut_ptr() as *const u8) as *mut u8).add(t11[j] as usize * 48));
	let t12 = i87bec004ce9d64c0(l, lid0, live, x1b, x1i, x2b, x2i, x5_4);
	let t13 = i87bec004ce9d64c0(l, lid0, live, x1b, x1i, x2b, x2i, x5_0);
	let t14 = t12 - t13;
	let t15 = words2(t2);
	stj_u64(live, t14, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t15[j] as usize * 48));
	let t16 = cat_w(lo(x5_12), Z2);
	let t17 = words2(t2);
	stj_u64(live, t16, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t17[j] as usize * 48));
	let t18 = cat_w(lo(x5_16), Z2);
	let t19 = words2(t2);
	stj_u64(live, t18, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t19[j] as usize * 48));
	let t20 = cat_w(lo(x5_8), Z2);
	let t21 = words2(t2);
	stj_u64(live, t20, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t21[j] as usize * 48));
	let t22 = cat_w(lo(x5_20), Z2);
	let t23 = words2(t2);
	stj_u64(live, t22, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t23[j] as usize * 48));
	x7 = 0u32;
	loop {
		if !(x7 < 6u32) { break; }
		let t24 = i9d514009506246fc(l, lid0, live, x3);
		let t25 = ix_on(live, t2);
		let t26 = ld_u64((x6.as_mut_ptr() as *const u8).wrapping_add((x7 as u64).wrapping_mul(8u64) as usize) as *const u8, t25, 48);
		let t27 = splat(t24);
		i26ff3103de62f3f4(l, lid0, live, x3, t27, t0, x7, t26);
		let t28 = x7;
		x7 = x7.wrapping_add(1u32);
	}
}

/// `sk_group_add_own_rows`.
pub(super) unsafe fn i4d9c24beaa1a58bd(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32) {
	let mut x5: u32 = 0;
	let mut live = k;
	x5 = x3;
	loop {
		if !(x5 < x4) { break; }
		let t0 = i4e07375246de34d0(l, lid0, live, x1, x5, x2);
		i3d01dec3df98c673(l, lid0, live, x0, t0, 1u64);
		let t1 = x5;
		x5 = x5.wrapping_add(1u32);
	}
}

/// `drop_parts_header_inner`.
pub(super) unsafe fn i4de8e839bc1b8b99(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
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
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((0u32) as u32)) & (1u32))) != 0) {
			let t12 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t13 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg2.wrapping_add(0usize) as *const u64).read_unaligned() as u32);
			i73421e08a0bddd8a(l, lid0, live, t12, t13);
			let t14 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t15 = idfa1a83c27d7ed48(l, lid0, live, (t0.as_ptr() as *const *const u8).read_unaligned(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i5c7cd7c2f9ad3af6(l, lid0, live, t14, (t15.wrapping_add(24usize) as *const u64).read_unaligned());
		}
	}
}

/// `own_get`.
pub(super) unsafe fn i4e07375246de34d0(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> R<4> {
    let a0: bool = (x0.wrapping_add(24usize) as *const bool).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a2: u32 = (x0.wrapping_add(20usize) as *const u32).read_unaligned();
    let a3: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a4: u32 = (x0.wrapping_add(16usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0: R<4>;
	if a0 {
		let t1: u32 = (a1.wrapping_add((a2.wrapping_add(4u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned();
		t0 = ie8aa92b2d5053cf7(l, lid0, live, x0.wrapping_add(32usize), t1, x2);
	} else {
		let t2 = i5fe2aa3bcc5367a4(l, lid0, live, a3, a4, x1, x2);
		t0 = splat64(t2 as u64);
	}
	res = t0;
	return res;
}

/// `enc_region`.
pub(super) unsafe fn i4e0b5e16c8068612(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: u32, x5: u32, x6: u32, x7: u32) {
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x8 = ((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(60usize) as *const u32).read_unaligned() as u64) as usize) as *const u32).read_unaligned();
	x9 = (x0.wrapping_add(60usize) as *const u32).read_unaligned().wrapping_add(64u32).wrapping_add(x8.wrapping_mul(32u32));
	((x0 as *const *const u8).read_unaligned().wrapping_add((x9 as u64) as usize) as *mut u32).write_unaligned(x1);
	((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(x2);
	((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(60usize) as *const u32).read_unaligned().wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned());
	((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(12u32) as u64) as usize) as *mut u32).write_unaligned(x3);
	((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(16u32) as u64) as usize) as *mut u32).write_unaligned(x4);
	((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(20u32) as u64) as usize) as *mut u32).write_unaligned(x5);
	((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(24u32) as u64) as usize) as *mut u32).write_unaligned(x6);
	((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(28u32) as u64) as usize) as *mut u32).write_unaligned(x7);
	((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(60usize) as *const u32).read_unaligned() as u64) as usize) as *mut u32).write_unaligned(x8.wrapping_add(1u32));
	((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(60usize) as *const u32).read_unaligned().wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(60usize) as *const u32).read_unaligned().wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned().wrapping_add(x2));
}

/// `house_probe_items_n`.
#[inline]
pub(super) unsafe fn i4e1a4c0349208bd6(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `k0_put`.
pub(super) unsafe fn i4e4124b10841d564(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: u32, x2: R<4>, x3: R<4>, x4: R<4>, x5: i64, x6: R<4>, x7: R<4>) {
	let mut x8 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(128u64 as usize) as *const u8, t1, 136);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t3, 136);
	let t5 = splat(4294967295u32);
	let t6 = cne_r(t4, t5);
	let t7 = tst_r(t2, t2);
	let t8 = t7 & t6;
	let t9 = live & t8;
	if any(&t9) {
		let t10: R<2>;
		let t11 = bits(&t9);
		if t11.count_ones() <= 2 {
			let mut t12 = [0u32; 8];
			let mut t13 = t11;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i8b682643190d5eea(l, lid0, splat(u32::MAX), x1);
				t12[j] = t14;
			}
			t10 = regs2(t12);
		} else {
			let t15 = i8b682643190d5eea(l, lid0, t9, x1);
			t10 = splat(t15);
		}
		x8 = t10;
		let t16 = ix_on(t9, t0);
		let t17 = ld_u64(x0b.wrapping_add(64u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t16, 136);
		let t18 = ix_on(t9, t0);
		let t19 = ld_u32(x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t18, 136);
		let t20 = bits(&t9);
		if t20.count_ones() <= 2 {
			let t21 = words4(t17);
			let t22 = words2(t19);
			let t23 = words4(x2);
			let mut t24 = t20;
			while t24 != 0 {
				let j = t24.trailing_zeros() as usize;
				t24 &= t24 - 1;
				ia8276a87e970ddf6(l, lid0, splat(u32::MAX), ((t21[8 + j] as u64) << 32 | t21[j] as u64) as usize as *const u8, t22[j], 0u32, ((t23[8 + j] as u64) << 32 | t23[j] as u64) as i64);
			}
		} else {
			let t25 = Z2;
			i7c9459bd73b0d288(l, lid0, t9, t17, t19, t25, x2);
		}
		let t26 = ix_on(t9, t0);
		let t27 = ld_u64(x0b.wrapping_add(64u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t26, 136);
		let t28 = ix_on(t9, t0);
		let t29 = ld_u32(x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t28, 136);
		let t30 = bits(&t9);
		if t30.count_ones() <= 2 {
			let t31 = words4(t27);
			let t32 = words2(t29);
			let t33 = words4(x3);
			let mut t34 = t30;
			while t34 != 0 {
				let j = t34.trailing_zeros() as usize;
				t34 &= t34 - 1;
				ia8276a87e970ddf6(l, lid0, splat(u32::MAX), ((t31[8 + j] as u64) << 32 | t31[j] as u64) as usize as *const u8, t32[j], 1u32, ((t33[8 + j] as u64) << 32 | t33[j] as u64) as i64);
			}
		} else {
			let t35 = splat(1u32);
			i7c9459bd73b0d288(l, lid0, t9, t27, t29, t35, x3);
		}
		let t36 = splat(2u32);
		let t37 = cgt_r(x8, t36);
		let t38 = t37 & t9;
		if any(&t38) {
			let t39 = ix_on(t9, t0);
			let t40 = ld_u64(x0b.wrapping_add(64u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t39, 136);
			let t41 = ix_on(t9, t0);
			let t42 = ld_u32(x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t41, 136);
			let t43 = bits(&t9);
			if t43.count_ones() <= 2 {
				let t44 = words4(t40);
				let t45 = words2(t42);
				let t46 = words4(x4);
				let mut t47 = t43;
				while t47 != 0 {
					let j = t47.trailing_zeros() as usize;
					t47 &= t47 - 1;
					ia8276a87e970ddf6(l, lid0, splat(u32::MAX), ((t44[8 + j] as u64) << 32 | t44[j] as u64) as usize as *const u8, t45[j], 2u32, ((t46[8 + j] as u64) << 32 | t46[j] as u64) as i64);
				}
			} else {
				i7c9459bd73b0d288(l, lid0, t9, t40, t42, t36, x4);
			}
		}
		let t48 = splat(3u32);
		let t49 = cgt_r(x8, t48);
		let t50 = t49 & t9;
		if any(&t50) {
			let t51 = ix_on(t9, t0);
			let t52 = ld_u64(x0b.wrapping_add(64u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t51, 136);
			let t53 = ix_on(t9, t0);
			let t54 = ld_u32(x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t53, 136);
			let t55 = bits(&t9);
			if t55.count_ones() <= 2 {
				let t56 = words4(t52);
				let t57 = words2(t54);
				let mut t58 = t55;
				while t58 != 0 {
					let j = t58.trailing_zeros() as usize;
					t58 &= t58 - 1;
					ia8276a87e970ddf6(l, lid0, splat(u32::MAX), ((t56[8 + j] as u64) << 32 | t56[j] as u64) as usize as *const u8, t57[j], 3u32, x5);
				}
			} else {
				let t59 = splat64(x5 as u64);
				i7c9459bd73b0d288(l, lid0, t9, t52, t54, t48, t59);
			}
			let t60 = ix_on(t9, t0);
			let t61 = ld_u64(x0b.wrapping_add(64u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t60, 136);
			let t62 = ix_on(t9, t0);
			let t63 = ld_u32(x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t62, 136);
			let t64 = bits(&t9);
			if t64.count_ones() <= 2 {
				let t65 = words4(t61);
				let t66 = words2(t63);
				let t67 = words4(x6);
				let mut t68 = t64;
				while t68 != 0 {
					let j = t68.trailing_zeros() as usize;
					t68 &= t68 - 1;
					ia8276a87e970ddf6(l, lid0, splat(u32::MAX), ((t65[8 + j] as u64) << 32 | t65[j] as u64) as usize as *const u8, t66[j], 4u32, ((t67[8 + j] as u64) << 32 | t67[j] as u64) as i64);
				}
			} else {
				let t69 = splat(4u32);
				i7c9459bd73b0d288(l, lid0, t9, t61, t63, t69, x6);
			}
			let t70 = ix_on(t9, t0);
			let t71 = ld_u64(x0b.wrapping_add(64u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t70, 136);
			let t72 = ix_on(t9, t0);
			let t73 = ld_u32(x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t72, 136);
			let t74 = bits(&t9);
			if t74.count_ones() <= 2 {
				let t75 = words4(t71);
				let t76 = words2(t73);
				let t77 = words4(x7);
				let mut t78 = t74;
				while t78 != 0 {
					let j = t78.trailing_zeros() as usize;
					t78 &= t78 - 1;
					ia8276a87e970ddf6(l, lid0, splat(u32::MAX), ((t75[8 + j] as u64) << 32 | t75[j] as u64) as usize as *const u8, t76[j], 5u32, ((t77[8 + j] as u64) << 32 | t77[j] as u64) as i64);
				}
			} else {
				let t79 = splat(5u32);
				i7c9459bd73b0d288(l, lid0, t9, t71, t73, t79, x7);
			}
		}
		let t80 = ix_on(t9, t0);
		let t81 = ld_u64(x0b.wrapping_add(64u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t80, 136);
		let t82 = ix_on(t9, t0);
		let t83 = ld_u32(x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t82, 136);
		let t84 = ix_on(t9, t0);
		let t85 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t84, 136);
		ifdeb45ecfaea103e(l, lid0, t9, t81, t83, t85);
		let t86 = ix_on(t9, t0);
		let t87 = ld_u32(x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t86, 136);
		let t88 = t87;
		let t89 = splat(1u32);
		let t90 = t87 + t89;
		let t91 = words2(t0);
		stj_u32(t9, t90, |j| (x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t91[j] as usize * 136));
	}
	let t92 = ix_on(live, t0);
	let t93 = ld_u32(x0b.wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t92, 136);
	let t94 = t93;
	let t95 = splat(1u32);
	let t96 = t93 + t95;
	let t97 = words2(t0);
	stj_u32(live, t96, |j| (x0b.wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t97[j] as usize * 136));
}

/// `rl`.
#[inline]
pub(super) unsafe fn i4e5e03d51a50f3d7(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x1).wrapping_add(x2))) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `blob_find`.
pub(super) unsafe fn i4e7441d16c203285(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: &mut [R<4>; 4], x3: &mut [R<2>; 3]) -> R<2> {
	let mut x4: u32 = 0;
	let mut x7: u32 = 0;
	let [mut x5, mut x6] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = 0u64.wrapping_mul(8u64) as usize / 8;
	let t1 = i122a0df87fb6863f(l, lid0, live, x0b, x0i, x1, 0u32, (*x2)[t0]);
	x5 = i19f7e5894b078bf6(l, lid0, live, t1.as_ptr() as *const u8, 0u32);
	let mut t2 = live;
	loop {
		let t3 = splat(4294967295u32);
		let t4 = cne_r(x5, t3);
		t2 = t2 & t4;
		if !any(&t2) { break; }
		let mut t5 = Z2;
		x6 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x7 = 1u32;
		let mut t6 = t2;
		loop {
			let t7: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x7 < 4u32 { u32::MAX } else { 0 }), x6[r])));
			t6 = t6 & t7;
			if !any(&t6) { break; }
			let t8 = splat(x7);
			let t9 = i441a5cb01cb9efbd(l, lid0, t6, x0b, x0i, x1, x5, t8);
			let t10 = (x7 as u64).wrapping_mul(8u64) as usize / 8;
			let t11 = eq64(t9, (*x2)[t10]);
			x6 = bsl_r(t6, t11, x6);
			let t12 = t6 & live;
			let t13 = x7;
			x7 = x7.wrapping_add(1u32);
		}
		let t14 = !x6;
		let t15 = t2 & t14;
		if any(&t15) {
			t5 = t5 | t15;
		}
		let t16: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t2[r], live[r]), t5[r])));
		if any(&t16) {
			let t17 = splat(4u32);
			let t18 = i441a5cb01cb9efbd(l, lid0, t16, x0b, x0i, x1, x5, t17);
			let t19: R<2> = lo(t18);
			(*x3)[0] = bsl_r(t16, t19, (*x3)[0]);
			let t20 = splat(5u32);
			let t21 = i441a5cb01cb9efbd(l, lid0, t16, x0b, x0i, x1, x5, t20);
			let t22: R<2> = lo(t21);
			(*x3)[1] = bsl_r(t16, t22, (*x3)[1]);
			let t23 = splat(6u32);
			let t24 = i441a5cb01cb9efbd(l, lid0, t16, x0b, x0i, x1, x5, t23);
			let t25: R<2> = lo(t24);
			(*x3)[2] = bsl_r(t16, t25, (*x3)[2]);
			let t26 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t16, t26, res);
			live = live & !t16;
		}
		let t27 = t2 & live;
		let t28 = i19f7e5894b078bf6(l, lid0, t27, t1.as_ptr() as *const u8, 0u32);
		x5 = bsl_r(t27, t28, x5);
		t2 = t2 & live;
	}
	if any(&live) {
		let t29 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t29, res);
		live = live & !live;
	}
	res
}

/// `part_at`.
pub(super) unsafe fn i4e95350f6e635b18(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> [[u8; 24]; 8] {
	let [mut x2_0, mut x2_4, mut x2_8, mut x2_12, mut x2_16, mut x2_20] = [Z2; 6];
	let mut live = k;
	let mut res: [[u8; 24]; 8] = [[0u8; 24]; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 64);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(56u64 as usize) as *const u8, t3, 64);
	let t5 = splat(4u32);
	let t6 = t5 * x1;
	let t7 = t4 + t6;
	let t8: R<2> = lo(t7);
	let t9 = t2 + cat_w(t8, Z2);
	x2_0 = lda_u32(t9, live);
	let t10 = ix_on(live, t0);
	let t11 = ld_u64(x0b as *const u8, t10, 64);
	let t12 = ix_on(live, t0);
	let t13 = ld_u32(x0b.wrapping_add(56u64 as usize) as *const u8, t12, 64);
	let t14 = splat(1u32);
	let t15 = x1 + t14;
	let t16 = t5 * t15;
	let t17 = t13 + t16;
	let t18: R<2> = lo(t17);
	let t19 = t11 + cat_w(t18, Z2);
	x2_4 = lda_u32(t19, live);
	let t20 = ix_on(live, t0);
	let t21 = ld_u64(x0b as *const u8, t20, 64);
	let t22 = ix_on(live, t0);
	let t23 = ld_u32(x0b.wrapping_add(48u64 as usize) as *const u8, t22, 64);
	let t24 = t5 * x2_0;
	let t25 = t23 + t24;
	let t26: R<2> = lo(t25);
	let t27 = t21 + cat_w(t26, Z2);
	x2_8 = lda_u32(t27, live);
	let t28 = ix_on(live, t0);
	let t29 = ld_u64(x0b as *const u8, t28, 64);
	let t30 = ix_on(live, t0);
	let t31 = ld_u32(x0b.wrapping_add(48u64 as usize) as *const u8, t30, 64);
	let t32 = t5 * x2_4;
	let t33 = t31 + t32;
	let t34: R<2> = lo(t33);
	let t35 = t29 + cat_w(t34, Z2);
	let t36 = lda_u32(t35, live);
	x2_12 = t36 - x2_8;
	let t37 = x2_4 - x2_0;
	x2_16 = t37 - x2_12;
	x2_20 = x2_0 - x2_8;
	let mut t38 = [[0u8; 24]; 8];
	let t39 = words2(x2_0);
	let t40 = words2(x2_4);
	let t41 = words2(x2_8);
	let t42 = words2(x2_12);
	let t43 = words2(x2_16);
	let t44 = words2(x2_20);
	for j in 0..8 { (t38[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t39[j]); (t38[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t40[j]); (t38[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t41[j]); (t38[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t42[j]); (t38[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t43[j]); (t38[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t44[j]); }
	for j in 0..8 { { res[j] = (((t38.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `own_get`.
pub(super) unsafe fn i4eb9b2c4ac39d294(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> i64 {
    let a0: bool = (x0.wrapping_add(24usize) as *const bool).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a2: u32 = (x0.wrapping_add(20usize) as *const u32).read_unaligned();
    let a3: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a4: u32 = (x0.wrapping_add(16usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	let t0: i64;
	if a0 {
		let t1: u32 = (a1.wrapping_add((a2.wrapping_add(4u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned();
		let t2 = i9c12d8b04b03e243(l, lid0, live, x0.wrapping_add(32usize), t1, x2);
		let t3 = (bits(&live).trailing_zeros() as usize).min(7);
		let t4 = words4(t2);
		t0 = { let j = t3; (((t4[8 + j] as u64) << 32 | t4[j] as u64) as i64) };
	} else {
		t0 = i5fe2aa3bcc5367a4(l, lid0, live, a3, a4, x1, x2);
	}
	res = t0;
	return res;
}

/// `clif_f16_parent`.
pub(super) unsafe fn i4eee9db9f350b7c0(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<4>, x3: R<2>) -> R<2> {
	let mut x4 = Z4;
	let mut live = k;
	let mut res = Z2;
	x4 = i2c314ad1a1cef79a(l, lid0, live, x0, x1, x2, x3);
	let mut t0 = live;
	loop {
		let t1 = x4 & splat64(1u64.wrapping_shl(32u64 as u32));
		let t2 = ne64(t1, splat64(0u64));
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3: R<2> = lo(x4);
		let t4: R<4>;
		let t5 = bits(&t0);
		if t5.count_ones() <= 2 {
			let t6 = words4(x0);
			let t7 = words4(x1);
			let t8 = words4(x2);
			let t9 = words2(t3);
			let mut t10 = [0u32; 16];
			let mut t11 = t5;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = ie5a090b3fb4309f7(l, lid0, splat(u32::MAX), ((t6[8 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8, ((t7[8 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, ((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, t9[j]);
				let t13: u64 = t12;
				t10[j] = t13 as u32;
				t10[8 + j] = (t13 >> 32) as u32;
			}
			t4 = regs4(t10);
		} else {
			t4 = i2c314ad1a1cef79a(l, lid0, t0, x0, x1, x2, t3);
		}
		x4 = bsl_w(t0, t4, x4);
	}
	res = lo(x4);
	return res;
}

/// `wv_cout`.
#[inline]
pub(super) unsafe fn i4f1824996f726e50(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i9a17bea5323e9943(l, lid0, live, x0, x1, x2, x3, x4);
	let t1 = splat64(x1 as usize as u64);
	let t2 = iac98e9ce7091c25a(l, lid0, live, t1, t0, 4u32);
	res = R(core::array::from_fn(|r| vandq_u32(t2[r], vdupq_n_u32(7u32))));
	return res;
}

/// `state_get`.
#[inline]
pub(super) unsafe fn i4f1f32eb6df9aaee(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = i728f51335d5df68f(l, lid0, live, x0b, x0i, x1, x2);
	let t1 = i8483f4b2d2507d56(l, lid0, live, x0b, x0i, t0);
	res = ib124984319f09d93(l, lid0, live, t1.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
}

