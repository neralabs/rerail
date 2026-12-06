//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wv_xwalk`.
pub(super) unsafe fn i2df6d4766e7e4575(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: bool, x3: R<4>, x4: R<2>) -> R<2> {
	let mut x14 = [[0u8; 200]; 8];
	let mut x28 = [[0u8; 200]; 8];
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
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 120);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 120);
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
		let t11 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t10, 120);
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
			let t23 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t22, 120);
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
			let t32 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t31, 120);
			let t33 = ix_on(t21, t0);
			let t34 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t33, 120);
			let t35 = ix_on(t21, t0);
			let t36 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t35, 120);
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
					let t54 = i93b0ad20c28ad0e4(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t49[j], t50[j], t51[j] as i32);
					t52[j] = t54;
				}
				t47 = regs2(t52);
			} else {
				t47 = i8f09894f348f5fe2(l, lid0, t21, x0b, x0i, x5, t24, t46);
			}
			x7 = t47;
			let t55 = ix_on(t21, t0);
			let t56 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t55, 120);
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
					let t63: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
					let t64 = i71722801c4105559(l, lid0, splat(u32::MAX), ((t59[8 + j] as u64) << 32 | t59[j] as u64) as usize as *const u8, t63, t60[j]);
					t61[j] = t64;
				}
				t57 = regs2(t61);
			} else {
				t57 = i24bb00784a5d78bb(l, lid0, t21, t56, x0b.wrapping_add(40u64 as usize), x0i, x5);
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
					let t71 = i96d512456c448626(l, lid0, t69, x0b, x0i, x1, x8, x2, x3, x4, t6);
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
				let t74 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t73, 120);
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
				let t84 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t83, 120);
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
						let t100 = ld_u64(x0b as *const u8, t99, 120);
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
					let t109 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t108, 120);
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
							let t116: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
							let t117 = i71722801c4105559(l, lid0, splat(u32::MAX), ((t112[8 + j] as u64) << 32 | t112[j] as u64) as usize as *const u8, t116, t113[j]);
							t114[j] = t117;
						}
						t110 = regs2(t114);
					} else {
						t110 = i24bb00784a5d78bb(l, lid0, t95, t109, x0b.wrapping_add(40u64 as usize), x0i, x5);
					}
					x12 = t110;
					let t118 = ix_on(t95, t0);
					let t119 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t118, 120);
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
						let t132 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t131, 120);
						let t133 = ix_on(t129, t0);
						let t134 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t133, 120);
						let t135 = ix_on(t129, t0);
						let t136 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t135, 120);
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
					let t149 = i70ea0d6a9380d018(l, lid0, t95, x0b, x0i, x1, x5, x7);
					let t150 = words2(t95);
					for j in 0..8 { if t150[j] != 0 { core::ptr::copy(((t149.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)), ((x14.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 200); } }
					let t151 = bits(&t95);
					if t151.count_ones() <= 2 {
						let t152 = words2(x5);
						let t153 = words2(x12);
						let mut t154 = t151;
						while t154 != 0 {
							let j = t154.trailing_zeros() as usize;
							t154 &= t154 - 1;
							let t155: *const u8 = ((x14.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200));
							i84f381ceb2b0b2a5(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t155, t152[j], t153[j]);
						}
					} else {
						ia092cc96c26146f0(l, lid0, t95, x0b, x0i, x14.as_mut_ptr() as *const u8, 0u32, x5, x12);
					}
					x15 = i5c84ccaafcb193ce(l, lid0, t95, x14.as_mut_ptr() as *const u8, 0u32);
					let mut t156 = t95;
					loop {
						let t157 = cne_r(x15, t7);
						t156 = t156 & t157;
						if !any(&t156) { break; }
						let mut t158 = Z2;
						let t159 = t156 & x9;
						let mut t160: R<2> = x9;
						if any(&t159) {
							let t161 = cge_r(x15, x11);
							let t162 = t159 & !t161;
							let mut t163: R<2> = t161;
							if any(&t162) {
								let t164 = ix_on(t162, t0);
								let t165 = ld_u64(x0b as *const u8, t164, 120);
								let t166 = ifb4fe82a4a368ba3(l, lid0, t162, t165, x10, x15);
								let t167 = !t166;
								t163 = bsl_r(t162, t167, t163);
							}
							t160 = bsl_r(t159, t163, t160);
						}
						let t168 = t156 & t160;
						if any(&t168) {
							t158 = t158 | t168;
						}
						let t169: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t156[r], live[r]), t158[r])));
						if any(&t169) {
							let t170 = ifb8d21aa1b1fb9e1(l, lid0, t169, x0b, x0i, x1, x5, x7, x15);
							let t171 = !t170;
							let t172 = t169 & t171;
							if any(&t172) {
								t158 = t158 | t172;
							}
							let t173: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t169[r], live[r]), t158[r])));
							if any(&t173) {
								let t174 = cne_r(x12, t7);
								let t175 = t173 & t174;
								let mut t176: R<2> = t174;
								if any(&t175) {
									let t177 = ix_on(t175, t0);
									let t178 = ld_u64(x0b as *const u8, t177, 120);
									let t179 = ix_on(t175, t0);
									let t180 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t179, 120);
									let t181 = i972f69c2c1a5b15d(l, lid0, t175, t178, t180, x0b.wrapping_add(40u64 as usize), x0i, x5, x12, x7, x15, x13);
									let t182 = !t181;
									t176 = bsl_r(t175, t182, t176);
								}
								let t183 = t173 & t176;
								if any(&t183) {
									t158 = t158 | t183;
								}
								let t184: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t173[r], live[r]), t158[r])));
								if any(&t184) {
									let t185: R<2>;
									let t186 = bits(&t184);
									if t186.count_ones() <= 2 {
										let t187 = words2(x1);
										let t188 = words2(x15);
										let t189 = words4(x3);
										let t190 = words2(x4);
										let t191 = words2(x6);
										let mut t192 = [0u32; 8];
										let mut t193 = t186;
										while t193 != 0 {
											let j = t193.trailing_zeros() as usize;
											t193 &= t193 - 1;
											let t194 = ibb76d9f04fa9ab38(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t187[j], t188[j], 1i32, ((t189[8 + j] as u64) << 32 | t189[j] as u64) as usize as *const u8, t190[j], t191[j]);
											t192[j] = t194;
										}
										t185 = regs2(t192);
									} else {
										let t195 = splat(1i32 as u32);
										t185 = iaca6dcb7086c6fe6(l, lid0, t184, x0b, x0i, x1, x15, t195, x3, x4, x6);
									}
									x6 = bsl_r(t184, t185, x6);
									if x2 {
										res = bsl_r(t184, x6, res);
										live = live & !t184;
									}
								}
							}
						}
						let t196 = t156 & live;
						let t197 = i5c84ccaafcb193ce(l, lid0, t196, x14.as_mut_ptr() as *const u8, 0u32);
						x15 = bsl_r(t196, t197, x15);
						t156 = t156 & live;
					}
					let t198 = t95 & live;
					if any(&t198) {
						let t199 = cne_r(x12, t7);
						let mut t200 = Z2;
						let t201 = t198 & t199;
						let t202 = t198 & !t199;
						if any(&t201) {
							let t203 = i96d512456c448626(l, lid0, t201, x0b, x0i, x1, x12, x2, x3, x4, x6);
							t200 = bsl_r(t201, t203, t200);
						}
						{
							t200 = bsl_r(t202, x6, t200);
						}
						res = bsl_r(t198, t200, res);
						live = live & !t198;
					}
				}
			}
		}
		if any(&live) {
			let t204 = ix_on(live, t0);
			let t205 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t204, 120);
			let t206: R<2>;
			let t207 = bits(&live);
			if t207.count_ones() <= 2 {
				let t208 = words4(t205);
				let t209 = words2(x5);
				let mut t210 = [0u32; 8];
				let mut t211 = t207;
				while t211 != 0 {
					let j = t211.trailing_zeros() as usize;
					t211 &= t211 - 1;
					let t212: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
					let t213 = i32782b651db07a7e(l, lid0, splat(u32::MAX), ((t208[8 + j] as u64) << 32 | t208[j] as u64) as usize as *const u8, t212, t209[j]);
					t210[j] = t213;
				}
				t206 = regs2(t210);
			} else {
				t206 = i9dc78484e9b0ed48(l, lid0, live, t205, x0b.wrapping_add(40u64 as usize), x0i, x5);
			}
			x16 = t206;
			let t214 = cne_r(x16, t7);
			let t215 = live & t214;
			if any(&t215) {
				let t216: R<2>;
				let t217 = bits(&t215);
				if t217.count_ones() <= 2 {
					let t218 = words2(x16);
					let mut t219 = [0u32; 8];
					let mut t220 = t217;
					while t220 != 0 {
						let j = t220.trailing_zeros() as usize;
						t220 &= t220 - 1;
						let t221: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
						let t222 = i96e579cacd6ed857(l, lid0, splat(u32::MAX), t221, t218[j]);
						t219[j] = t222;
					}
					t216 = regs2(t219);
				} else {
					t216 = ib02e2bdb232ec22f(l, lid0, t215, x0b.wrapping_add(40u64 as usize), x0i, x16);
				}
				x17 = t216;
				let t223: R<2>;
				let t224 = bits(&t215);
				if t224.count_ones() <= 2 {
					let t225 = words2(x16);
					let mut t226 = [0u32; 8];
					let mut t227 = t224;
					while t227 != 0 {
						let j = t227.trailing_zeros() as usize;
						t227 &= t227 - 1;
						let t228: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
						let t229 = i37f9ef6056d9171c(l, lid0, splat(u32::MAX), t228, t225[j]);
						t226[j] = t229;
					}
					t223 = regs2(t226);
				} else {
					t223 = i4a9041f1e6132c11(l, lid0, t215, x0b.wrapping_add(40u64 as usize), x0i, x16);
				}
				x18 = t223;
				let t230 = cge_r(x17, x18);
				let t231 = t215 & t230;
				{
					res = bsl_r(t231, t6, res);
					live = live & !t231;
				}
				let t232 = t215 & live;
				if any(&t232) {
					let t233 = ix_on(t232, t0);
					let t234 = ld_u64(x0b as *const u8, t233, 120);
					let t235: R<4>;
					let t236 = bits(&t232);
					if t236.count_ones() <= 2 {
						let t237 = words4(t234);
						let t238 = words2(x16);
						let mut t239 = [0u32; 16];
						let mut t240 = t236;
						while t240 != 0 {
							let j = t240.trailing_zeros() as usize;
							t240 &= t240 - 1;
							let t241: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
							let t242 = iec06a9e3618a3b3a(l, lid0, splat(u32::MAX), ((t237[8 + j] as u64) << 32 | t237[j] as u64) as usize as *const u8, t241, t238[j]);
							let t243: u64 = t242 as usize as u64;
							t239[j] = t243 as u32;
							t239[8 + j] = (t243 >> 32) as u32;
						}
						t235 = regs4(t239);
					} else {
						t235 = i267111b96051d50f(l, lid0, t232, t234, x0b.wrapping_add(40u64 as usize), x0i, x16);
					}
					x19 = t235;
					let t244 = addrs_w(x19, t232);
					x20 = x17;
					let mut t245 = t232;
					loop {
						let t246 = clt_r(x20, x18);
						t245 = t245 & t246;
						if !any(&t245) { break; }
						let mut t247 = Z2;
						let t248 = ix_on(t245, t0);
						let t249 = ld_u64(x0b as *const u8, t248, 120);
						let t250: R<4>;
						let t251 = bits(&t245);
						if t251.count_ones() <= 2 {
							let t252 = words4(t249);
							let mut t253 = [0u32; 16];
							let mut t254 = t251;
							while t254 != 0 {
								let j = t254.trailing_zeros() as usize;
								t254 &= t254 - 1;
								let t255 = id5db5c6602de181a(l, lid0, splat(u32::MAX), ((t252[8 + j] as u64) << 32 | t252[j] as u64) as usize as *const u8);
								let t256: u64 = t255 as usize as u64;
								t253[j] = t256 as u32;
								t253[8 + j] = (t256 >> 32) as u32;
							}
							t250 = regs4(t253);
						} else {
							t250 = i2f5f39f1efc582e8(l, lid0, t245, t249);
						}
						i9495b31cd8f4dbb3(l, lid0, t245, t250, 1u32);
						let t257 = id49c3237c1067500(l, lid0, t245, x0b, x0i, x1, x19, x20);
						let t258 = !t257;
						let t259 = t245 & t258;
						if any(&t259) {
							t247 = t247 | t259;
						}
						let t260: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t245[r], live[r]), t247[r])));
						if any(&t260) {
							let t261: R<2>;
							let t262 = bits(&t260);
							if t262.count_ones() <= 2 {
								let t263 = words4(x19);
								let t264 = words2(x20);
								let mut t265 = [0u32; 8];
								let mut t266 = t262;
								while t266 != 0 {
									let j = t266.trailing_zeros() as usize;
									t266 &= t266 - 1;
									let t267 = i529b6981f76f2f69(l, lid0, splat(u32::MAX), ((t263[8 + j] as u64) << 32 | t263[j] as u64) as usize as *const u8, t264[j]);
									t265[j] = t267 as u32;
								}
								t261 = regs2(t265);
							} else {
								t261 = i3a9a1e2bf6fa96be(l, lid0, t260, x19, x20);
							}
							let t268: R<2>;
							let t269 = bits(&t260);
							if t269.count_ones() <= 2 {
								let t270 = words2(x1);
								let t271 = words2(x20);
								let t272 = words2(t261);
								let t273 = words4(x3);
								let t274 = words2(x4);
								let t275 = words2(x6);
								let mut t276 = [0u32; 8];
								let mut t277 = t269;
								while t277 != 0 {
									let j = t277.trailing_zeros() as usize;
									t277 &= t277 - 1;
									let t278 = ibb76d9f04fa9ab38(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t270[j], t271[j], t272[j] as i32, ((t273[8 + j] as u64) << 32 | t273[j] as u64) as usize as *const u8, t274[j], t275[j]);
									t276[j] = t278;
								}
								t268 = regs2(t276);
							} else {
								t268 = iaca6dcb7086c6fe6(l, lid0, t260, x0b, x0i, x1, x20, t261, x3, x4, x6);
							}
							x6 = bsl_r(t260, t268, x6);
							if x2 {
								res = bsl_r(t260, x6, res);
								live = live & !t260;
							}
						}
						let t279 = t245 & live;
						let t280 = x20;
						x20 = x20 - t279;
						t245 = t245 & live;
					}
					let t281 = t232 & live;
					if any(&t281) {
						res = bsl_r(t281, x6, res);
						live = live & !t281;
					}
				}
			}
			if any(&live) {
				let t282: R<2>;
				let t283 = bits(&live);
				if t283.count_ones() <= 2 {
					let mut t284 = [0u32; 8];
					let mut t285 = t283;
					while t285 != 0 {
						let j = t285.trailing_zeros() as usize;
						t285 &= t285 - 1;
						let t286: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
						let t287 = ie1b68fc475318d13(l, lid0, splat(u32::MAX), t286);
						t284[j] = if t287 { u32::MAX } else { 0 };
					}
					t282 = regs2(t284);
				} else {
					t282 = id69bfeaa6e3fcff4(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i);
				}
				let t288 = !t282;
				let t289 = live & t288;
				{
					res = bsl_r(t289, t6, res);
					live = live & !t289;
				}
				if any(&live) {
					let t290 = ix_on(live, t0);
					let t291 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t290, 120);
					let t292: R<2>;
					let t293 = bits(&live);
					if t293.count_ones() <= 2 {
						let t294 = words4(t291);
						let t295 = words2(x5);
						let mut t296 = [0u32; 8];
						let mut t297 = t293;
						while t297 != 0 {
							let j = t297.trailing_zeros() as usize;
							t297 &= t297 - 1;
							let t298 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t294[8 + j] as u64) << 32 | t294[j] as u64) as usize as *const u8, t295[j], 2u32);
							t296[j] = t298;
						}
						t292 = regs2(t296);
					} else {
						t292 = iac98e9ce7091c25a(l, lid0, live, t291, x5, 2u32);
					}
					x21 = bsl_r(live, t292, x21);
					let t299 = ix_on(live, t0);
					let t300 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t299, 120);
					let t301: R<2>;
					let t302 = bits(&live);
					if t302.count_ones() <= 2 {
						let t303 = words4(t300);
						let t304 = words2(x5);
						let mut t305 = [0u32; 8];
						let mut t306 = t302;
						while t306 != 0 {
							let j = t306.trailing_zeros() as usize;
							t306 &= t306 - 1;
							let t307 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t303[8 + j] as u64) << 32 | t303[j] as u64) as usize as *const u8, t304[j], 3u32);
							t305[j] = t307;
						}
						t301 = regs2(t305);
					} else {
						t301 = iac98e9ce7091c25a(l, lid0, live, t300, x5, 3u32);
					}
					x22 = t301;
					let t308 = ix_on(live, t0);
					let t309 = ld_u64(x0b as *const u8, t308, 120);
					let t310: R<2>;
					let t311 = bits(&live);
					if t311.count_ones() <= 2 {
						let t312 = words4(t309);
						let t313 = words2(x21);
						let mut t314 = [0u32; 8];
						let mut t315 = t311;
						while t315 != 0 {
							let j = t315.trailing_zeros() as usize;
							t315 &= t315 - 1;
							let t316 = ifee354f3b36d2602(l, lid0, splat(u32::MAX), ((t312[8 + j] as u64) << 32 | t312[j] as u64) as usize as *const u8, t313[j]);
							t314[j] = vgetq_lane_u32::<0>(t316[0]);
						}
						t310 = regs2(t314);
					} else {
						t310 = icc4964c5f18c2c5d(l, lid0, live, t309, x21);
					}
					x23 = t310;
					let t317 = ix_on(live, t0);
					let t318 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t317, 120);
					let t319: R<2>;
					let t320 = bits(&live);
					if t320.count_ones() <= 2 {
						let t321 = words4(t318);
						let t322 = words2(x1);
						let mut t323 = [0u32; 8];
						let mut t324 = t320;
						while t324 != 0 {
							let j = t324.trailing_zeros() as usize;
							t324 &= t324 - 1;
							let t325 = ia5d73a627542e81d(l, lid0, splat(u32::MAX), ((t321[8 + j] as u64) << 32 | t321[j] as u64) as usize as *const u8, t322[j]);
							t323[j] = if t325 { u32::MAX } else { 0 };
						}
						t319 = regs2(t323);
					} else {
						t319 = i263e13c2604cb973(l, lid0, live, t318, x1);
					}
					let mut t326 = Z2;
					let t327 = live & t319;
					let t328 = live & !t319;
					{
						let t329 = splat((-1i32) as u32);
						t326 = bsl_r(t327, t329, t326);
					}
					{
						let t330 = splat(1i32 as u32);
						t326 = bsl_r(t328, t330, t326);
					}
					x24 = t326;
					let t331: R<2>;
					let t332 = bits(&live);
					if t332.count_ones() <= 2 {
						let mut t333 = [0u32; 8];
						let mut t334 = t332;
						while t334 != 0 {
							let j = t334.trailing_zeros() as usize;
							t334 &= t334 - 1;
							let t335 = i5c7729d45122d8d6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)));
							t333[j] = vgetq_lane_u32::<0>(t335[0]);
						}
						t331 = regs2(t333);
					} else {
						t331 = i399ebf90c7820c66(l, lid0, live, x0b, x0i);
					}
					x25 = bsl_r(live, t331, x25);
					let t336: R<2>;
					let t337 = bits(&live);
					if t337.count_ones() <= 2 {
						let t338 = words2(x24);
						let t339 = words2(x25);
						let mut t340 = [0u32; 8];
						let mut t341 = t337;
						while t341 != 0 {
							let j = t341.trailing_zeros() as usize;
							t341 &= t341 - 1;
							let t342: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
							let t343 = i37f8312f771a9f55(l, lid0, splat(u32::MAX), t342, t338[j] as i32, t339[j] != 0);
							t340[j] = if t343 { u32::MAX } else { 0 };
						}
						t336 = regs2(t340);
					} else {
						t336 = i5662ff3d3174ab39(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, x24, x25);
					}
					x26 = t336;
					let t344: R<2> = R(core::array::from_fn(|r| vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[r])))));
					let t345: R<2>;
					let t346 = bits(&live);
					if t346.count_ones() <= 2 {
						let t347 = words2(t344);
						let t348 = words2(x25);
						let mut t349 = [0u32; 8];
						let mut t350 = t346;
						while t350 != 0 {
							let j = t350.trailing_zeros() as usize;
							t350 &= t350 - 1;
							let t351: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
							let t352 = i37f8312f771a9f55(l, lid0, splat(u32::MAX), t351, t347[j] as i32, t348[j] != 0);
							t349[j] = if t352 { u32::MAX } else { 0 };
						}
						t345 = regs2(t349);
					} else {
						t345 = i5662ff3d3174ab39(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, t344, x25);
					}
					x27 = t345;
					let t353 = ceq_r(x22, t7);
					let t354 = live & t353;
					if any(&t354) {
						let t355 = ceq_r(x21, t7);
						let t356 = !x27;
						let t357 = t355 | t356;
						let t358 = t354 & t357;
						{
							res = bsl_r(t358, t6, res);
							live = live & !t358;
						}
						let t359 = t354 & live;
						if any(&t359) {
							let t360 = ix_on(t359, t0);
							let t361 = ld_u64(x0b as *const u8, t360, 120);
							let t362 = i861fa077bfc2d100(l, lid0, t359, t361, x21);
							let t363 = words2(t359);
							for j in 0..8 { if t363[j] != 0 { core::ptr::copy(((t362.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)), ((x28.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 200); } }
							x29 = i5c84ccaafcb193ce(l, lid0, t359, x28.as_mut_ptr() as *const u8, 0u32);
							let mut t364 = t359;
							loop {
								let t365 = cne_r(x29, t7);
								t364 = t364 & t365;
								if !any(&t364) { break; }
								let mut t366 = Z2;
								let t367 = ifb8d21aa1b1fb9e1(l, lid0, t364, x0b, x0i, x1, x5, x21, x29);
								let t368 = !t367;
								let t369 = t364 & !t368;
								let mut t370: R<2> = t368;
								if any(&t369) {
									let t371 = i20ea89d3a94d4381(l, lid0, t369, x0b, x0i, x1, x5, x29, -1i32);
									let t372 = !t371;
									t370 = bsl_r(t369, t372, t370);
								}
								let t373 = t364 & t370;
								if any(&t373) {
									t366 = t366 | t373;
								}
								let t374: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t364[r], live[r]), t366[r])));
								if any(&t374) {
									let t375: R<2> = R(core::array::from_fn(|r| vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[r])))));
									let t376: R<2>;
									let t377 = bits(&t374);
									if t377.count_ones() <= 2 {
										let t378 = words2(x1);
										let t379 = words2(x29);
										let t380 = words2(t375);
										let t381 = words4(x3);
										let t382 = words2(x4);
										let t383 = words2(x6);
										let mut t384 = [0u32; 8];
										let mut t385 = t377;
										while t385 != 0 {
											let j = t385.trailing_zeros() as usize;
											t385 &= t385 - 1;
											let t386 = ibb76d9f04fa9ab38(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t378[j], t379[j], t380[j] as i32, ((t381[8 + j] as u64) << 32 | t381[j] as u64) as usize as *const u8, t382[j], t383[j]);
											t384[j] = t386;
										}
										t376 = regs2(t384);
									} else {
										t376 = iaca6dcb7086c6fe6(l, lid0, t374, x0b, x0i, x1, x29, t375, x3, x4, x6);
									}
									x6 = bsl_r(t374, t376, x6);
									if x2 {
										res = bsl_r(t374, x6, res);
										live = live & !t374;
									}
								}
								let t387 = t364 & live;
								let t388 = i5c84ccaafcb193ce(l, lid0, t387, x28.as_mut_ptr() as *const u8, 0u32);
								x29 = bsl_r(t387, t388, x29);
								t364 = t364 & live;
							}
							let t389 = t359 & live;
							if any(&t389) {
								res = bsl_r(t389, x6, res);
								live = live & !t389;
							}
						}
					}
					if any(&live) {
						let t390 = ix_on(live, t0);
						let t391 = ld_u64(x0b as *const u8, t390, 120);
						let t392: R<4>;
						let t393 = bits(&live);
						if t393.count_ones() <= 2 {
							let t394 = words4(t391);
							let mut t395 = [0u32; 16];
							let mut t396 = t393;
							while t396 != 0 {
								let j = t396.trailing_zeros() as usize;
								t396 &= t396 - 1;
								let t397 = id5db5c6602de181a(l, lid0, splat(u32::MAX), ((t394[8 + j] as u64) << 32 | t394[j] as u64) as usize as *const u8);
								let t398: u64 = t397 as usize as u64;
								t395[j] = t398 as u32;
								t395[8 + j] = (t398 >> 32) as u32;
							}
							t392 = regs4(t395);
						} else {
							t392 = i2f5f39f1efc582e8(l, lid0, live, t391);
						}
						x30 = t392;
						let t399 = addrs_w(x30, live);
						x31 = bsl_r(live, x23, x31);
						let mut t400 = Z2;
						let t401 = live & x26;
						let t402 = live & !x26;
						if any(&t401) {
							let t403 = ix_on(t401, t0);
							let t404 = ld_u64(x0b as *const u8, t403, 120);
							let t405: R<2>;
							let t406 = bits(&t401);
							if t406.count_ones() <= 2 {
								let t407 = words4(t404);
								let t408 = words2(x22);
								let mut t409 = [0u32; 8];
								let mut t410 = t406;
								while t410 != 0 {
									let j = t410.trailing_zeros() as usize;
									t410 &= t410 - 1;
									let t411 = ifee354f3b36d2602(l, lid0, splat(u32::MAX), ((t407[8 + j] as u64) << 32 | t407[j] as u64) as usize as *const u8, t408[j]);
									t409[j] = vgetq_lane_u32::<0>(t411[0]);
								}
								t405 = regs2(t409);
							} else {
								t405 = icc4964c5f18c2c5d(l, lid0, t401, t404, x22);
							}
							t400 = bsl_r(t401, t405, t400);
						}
						{
							t400 = bsl_r(t402, x23, t400);
						}
						x32 = bsl_r(live, t400, x32);
						let mut t412 = live;
						loop {
							let t413 = clt_r(x31, x32);
							t412 = t412 & t413;
							if !any(&t412) { break; }
							let mut t414 = Z2;
							i9495b31cd8f4dbb3(l, lid0, t412, x30, 1u32);
							let t415 = ix_on(t412, t0);
							let t416 = ld_u64(x0b as *const u8, t415, 120);
							let t417 = ifb4fe82a4a368ba3(l, lid0, t412, t416, x22, x31);
							let t418 = !t417;
							let t419 = t412 & !t418;
							let mut t420: R<2> = t418;
							if any(&t419) {
								let t421 = ifb8d21aa1b1fb9e1(l, lid0, t419, x0b, x0i, x1, x5, x22, x31);
								let t422 = !t421;
								t420 = bsl_r(t419, t422, t420);
							}
							let t423 = t412 & !t420;
							let mut t424: R<2> = t420;
							if any(&t423) {
								let t425 = i20ea89d3a94d4381(l, lid0, t423, x0b, x0i, x1, x5, x31, 1i32);
								let t426 = !t425;
								t424 = bsl_r(t423, t426, t424);
							}
							let t427 = t412 & t424;
							if any(&t427) {
								t414 = t414 | t427;
							}
							let t428: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t412[r], live[r]), t414[r])));
							if any(&t428) {
								let t429: R<2>;
								let t430 = bits(&t428);
								if t430.count_ones() <= 2 {
									let t431 = words2(x1);
									let t432 = words2(x31);
									let t433 = words2(x24);
									let t434 = words4(x3);
									let t435 = words2(x4);
									let t436 = words2(x6);
									let mut t437 = [0u32; 8];
									let mut t438 = t430;
									while t438 != 0 {
										let j = t438.trailing_zeros() as usize;
										t438 &= t438 - 1;
										let t439 = ibb76d9f04fa9ab38(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t431[j], t432[j], t433[j] as i32, ((t434[8 + j] as u64) << 32 | t434[j] as u64) as usize as *const u8, t435[j], t436[j]);
										t437[j] = t439;
									}
									t429 = regs2(t437);
								} else {
									t429 = iaca6dcb7086c6fe6(l, lid0, t428, x0b, x0i, x1, x31, x24, x3, x4, x6);
								}
								x6 = bsl_r(t428, t429, x6);
								if x2 {
									res = bsl_r(t428, x6, res);
									live = live & !t428;
								}
							}
							let t440 = t412 & live;
							let t441 = x31;
							x31 = x31 - t440;
							t412 = t412 & live;
						}
						if any(&live) {
							let t442 = ceq_r(x21, t7);
							let t443 = !x27;
							let t444 = t442 | t443;
							let t445 = live & t444;
							{
								res = bsl_r(t445, x6, res);
								live = live & !t445;
							}
							if any(&live) {
								x33 = bsl_r(live, x22, x33);
								let mut t446 = live;
								loop {
									let t447 = cne_r(x33, t7);
									let t448 = cne_r(x33, x21);
									let t449 = t447 & t448;
									t446 = t446 & t449;
									if !any(&t446) { break; }
									let t450 = ix_on(t446, t0);
									let t451 = ld_u64(x0b as *const u8, t450, 120);
									let t452 = ief9a5e5d927dcf60(l, lid0, t446, t451, x33);
									let t453 = iota(0u32);
									let t454 = ix_on(t446, t453);
									let t455 = ld_u32((t452.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t454, 80);
									x33 = bsl_r(t446, t455, x33);
								}
								let t456 = ceq_r(x33, x21);
								let t457 = live & t456;
								if any(&t457) {
									x33 = x22;
									let mut t458 = t457;
									loop {
										let t459 = cne_r(x33, x21);
										t458 = t458 & t459;
										if !any(&t458) { break; }
										let mut t460 = Z2;
										let t461 = ix_on(t458, t0);
										let t462 = ld_u64(x0b as *const u8, t461, 120);
										let t463 = ief9a5e5d927dcf60(l, lid0, t458, t462, x33);
										x35 = 0u32;
										let t464: R<2>;
										let t465 = bits(&t458);
										if t465.count_ones() <= 2 {
											let mut t466 = [0u32; 8];
											let mut t467 = t465;
											while t467 != 0 {
												let j = t467.trailing_zeros() as usize;
												t467 &= t467 - 1;
												let t468: *const u8 = ((t463.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
												let t469 = i81b359a77dc94dac(l, lid0, splat(u32::MAX), t468);
												t466[j] = t469;
											}
											t464 = regs2(t466);
										} else {
											t464 = i3236d08c000a06c2(l, lid0, t458, t463.as_ptr() as *const u8, 0u32);
										}
										x36 = t464;
										let mut t470 = t458;
										loop {
											let t471 = splat(x35);
											let t472 = clt_r(t471, x36);
											t470 = t470 & t472;
											if !any(&t470) { break; }
											let mut t473 = Z2;
											i9495b31cd8f4dbb3(l, lid0, t470, x30, 1u32);
											let t474 = ix_on(t470, t0);
											let t475 = ld_u64(x0b as *const u8, t474, 120);
											let t476 = splat(x35);
											x37 = i077756104730d64f(l, lid0, t470, t475, t463.as_ptr() as *const u8, 0u32, t476);
											let t477 = ceq_r(x37, t7);
											let t478 = cge_r(x37, x23);
											let t479 = t477 | t478;
											let t480 = t470 & !t479;
											let mut t481: R<2> = t479;
											if any(&t480) {
												let t482 = ix_on(t480, t0);
												let t483 = ld_u64(x0b as *const u8, t482, 120);
												let t484 = iota(0u32);
												let t485 = ix_on(t480, t484);
												let t486 = ld_u32((t463.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t485, 80);
												let t487 = ifb4fe82a4a368ba3(l, lid0, t480, t483, t486, x37);
												let t488 = !t487;
												t481 = bsl_r(t480, t488, t481);
											}
											let t489 = t470 & !t481;
											let mut t490: R<2> = t481;
											if any(&t489) {
												let t491 = ifb8d21aa1b1fb9e1(l, lid0, t489, x0b, x0i, x1, x5, x21, x37);
												let t492 = !t491;
												t490 = bsl_r(t489, t492, t490);
											}
											let t493 = t470 & !t490;
											let mut t494: R<2> = t490;
											if any(&t493) {
												let t495 = i20ea89d3a94d4381(l, lid0, t493, x0b, x0i, x1, x5, x37, -1i32);
												let t496 = !t495;
												t494 = bsl_r(t493, t496, t494);
											}
											let t497 = t470 & t494;
											if any(&t497) {
												t473 = t473 | t497;
											}
											let t498: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t470[r], live[r]), t473[r])));
											if any(&t498) {
												let t499: R<2> = R(core::array::from_fn(|r| vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[r])))));
												let t500: R<2>;
												let t501 = bits(&t498);
												if t501.count_ones() <= 2 {
													let t502 = words2(x1);
													let t503 = words2(x37);
													let t504 = words2(t499);
													let t505 = words4(x3);
													let t506 = words2(x4);
													let t507 = words2(x6);
													let mut t508 = [0u32; 8];
													let mut t509 = t501;
													while t509 != 0 {
														let j = t509.trailing_zeros() as usize;
														t509 &= t509 - 1;
														let t510 = ibb76d9f04fa9ab38(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t502[j], t503[j], t504[j] as i32, ((t505[8 + j] as u64) << 32 | t505[j] as u64) as usize as *const u8, t506[j], t507[j]);
														t508[j] = t510;
													}
													t500 = regs2(t508);
												} else {
													t500 = iaca6dcb7086c6fe6(l, lid0, t498, x0b, x0i, x1, x37, t499, x3, x4, x6);
												}
												x6 = bsl_r(t498, t500, x6);
												if x2 {
													res = bsl_r(t498, x6, res);
													live = live & !t498;
												}
											}
											let t511 = t470 & live;
											let t512 = x35;
											x35 = x35.wrapping_add(1u32);
											t470 = t470 & live;
										}
										let t513: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t458[r], live[r]), t460[r])));
										if any(&t513) {
											let t514 = iota(0u32);
											let t515 = ix_on(t513, t514);
											let t516 = ld_u32((t463.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t515, 80);
											x33 = bsl_r(t513, t516, x33);
										}
										let t517 = t458 & live;
										t458 = t458 & live;
									}
									let t518 = t457 & live;
									if any(&t518) {
										res = bsl_r(t518, x6, res);
										live = live & !t518;
									}
								}
								if any(&live) {
									x38 = 0u32;
									let mut t519 = live;
									loop {
										let t520 = splat(x38);
										let t521 = clt_r(t520, x23);
										t519 = t519 & t521;
										if !any(&t519) { break; }
										let mut t522 = Z2;
										i9495b31cd8f4dbb3(l, lid0, t519, x30, 1u32);
										let t523 = ix_on(t519, t0);
										let t524 = ld_u64(x0b as *const u8, t523, 120);
										let t525 = splat(x38);
										let t526 = ifb4fe82a4a368ba3(l, lid0, t519, t524, x21, t525);
										let t527 = !t526;
										let t528 = t519 & !t527;
										let mut t529: R<2> = t527;
										if any(&t528) {
											let t530 = ix_on(t528, t0);
											let t531 = ld_u64(x0b as *const u8, t530, 120);
											let t532 = splat(x38);
											let t533 = ifb4fe82a4a368ba3(l, lid0, t528, t531, x22, t532);
											t529 = bsl_r(t528, t533, t529);
										}
										let t534 = t519 & !t529;
										let mut t535: R<2> = t529;
										if any(&t534) {
											let t536 = splat(x38);
											let t537 = ifb8d21aa1b1fb9e1(l, lid0, t534, x0b, x0i, x1, x5, x21, t536);
											let t538 = !t537;
											t535 = bsl_r(t534, t538, t535);
										}
										let t539 = t519 & !t535;
										let mut t540: R<2> = t535;
										if any(&t539) {
											let t541 = splat(x38);
											let t542 = i20ea89d3a94d4381(l, lid0, t539, x0b, x0i, x1, x5, t541, -1i32);
											let t543 = !t542;
											t540 = bsl_r(t539, t543, t540);
										}
										let t544 = t519 & t540;
										if any(&t544) {
											t522 = t522 | t544;
										}
										let t545: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t519[r], live[r]), t522[r])));
										if any(&t545) {
											let t546: R<2> = R(core::array::from_fn(|r| vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[r])))));
											let t547: R<2>;
											let t548 = bits(&t545);
											if t548.count_ones() <= 2 {
												let t549 = words2(x1);
												let t550 = words2(t546);
												let t551 = words4(x3);
												let t552 = words2(x4);
												let t553 = words2(x6);
												let mut t554 = [0u32; 8];
												let mut t555 = t548;
												while t555 != 0 {
													let j = t555.trailing_zeros() as usize;
													t555 &= t555 - 1;
													let t556 = ibb76d9f04fa9ab38(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t549[j], x38, t550[j] as i32, ((t551[8 + j] as u64) << 32 | t551[j] as u64) as usize as *const u8, t552[j], t553[j]);
													t554[j] = t556;
												}
												t547 = regs2(t554);
											} else {
												let t557 = splat(x38);
												t547 = iaca6dcb7086c6fe6(l, lid0, t545, x0b, x0i, x1, t557, t546, x3, x4, x6);
											}
											x6 = bsl_r(t545, t547, x6);
											if x2 {
												res = bsl_r(t545, x6, res);
												live = live & !t545;
											}
										}
										let t558 = t519 & live;
										let t559 = x38;
										x38 = x38.wrapping_add(1u32);
										t519 = t519 & live;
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

/// `same_key`.
pub(super) unsafe fn i2e072b96e0843f13(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2: R<2>, x3: R<2>, x4: R<2>) -> R<2> {
	let mut x5: u32 = 0;
	let mut x6 = Z2;
	let mut live = k;
	let mut res = Z2;
	x5 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x5);
		let t2 = clt_r(t1, x2);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = shr64(x1, (4u32.wrapping_mul(x5) as u64) as u32);
		let t4: R<2> = lo(t3);
		let t5 = splat(15u32);
		x6 = t4 & t5;
		let t6 = ie4a0f46a45b6f16d(l, lid0, t0, x0b, x0i, x3, x6);
		let t7 = ie4a0f46a45b6f16d(l, lid0, t0, x0b, x0i, x4, x6);
		let t8 = ne64(t6, t7);
		let t9 = t0 & t8;
		{
			let t10 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t9, t10, res);
			live = live & !t9;
		}
		let t11 = t0 & live;
		let t12 = x5;
		x5 = x5.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t13 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t13, res);
		live = live & !live;
	}
	res
}

/// `ukl_tg_min`.
pub(super) unsafe fn i2e0b654f51d69200(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: u32, x2: u32, arg8: *const u8) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x8 = Z2;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = x1 & 7u32;
	x5 = x1 >> 3;
	x6 = x2.checked_div(8u32).unwrap_or(0);
	if ((x6) <= (1u32)) {
		res = i4a382eaf33a9c0b3(l, lid0, live, x0);
		return res;
	}
	x7 = i4a382eaf33a9c0b3(l, lid0, live, x0);
	let t0 = iota(x4);
	let t1 = Z2;
	let t2 = ceq_r(t0, t1);
	let t3 = live & t2;
	{
		if any(&t3) { (arg8.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x7); }
	}
	i07563fa947a53de0(l, lid0, live);
	x8 = splat(4294967295u32);
	x9 = x4;
	let mut t4 = live;
	loop {
		let t5 = bits(&t4);
		if t5.count_ones() <= 2 {
			let mut t6 = t5;
			while t6 != 0 {
				let j = t6.trailing_zeros() as usize;
				t6 &= t6 - 1;
				let t7 = words2(x8);
				let mut x8_j: u32 = t7[j];
				let mut x9_j: u32 = x9.wrapping_add(j as u32);
				loop {
					if !(x9_j < x6) { break; }
					let t8: u32;
					if (((arg8.wrapping_add((((x9_j) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) < (x8_j)) {
						t8 = (arg8.wrapping_add((x9_j as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
					} else {
						t8 = x8_j;
					}
					x8_j = t8;
					x9_j = x9_j.wrapping_add(8u32);
				}
				let mut t9 = words2(x8);
				t9[j] = x8_j as u32;
				x8 = regs2(t9);
			}
			break;
		}
		let t10 = iota(x9);
		let t11 = splat(x6);
		let t12 = clt_r(t10, t11);
		t4 = t4 & t12;
		if !any(&t4) { break; }
		let mut t13: R<2>;
		if all(&t4) {
			let t14 = (arg8 as *const u32).add(x9 as usize);
			t13 = R([vld1q_u32(t14.add(0)), vld1q_u32(t14.add(4))]);
		} else {
			let t15 = ix_on(t4, t10);
			let t16 = arg8 as *const u32;
			let mut t17 = Z2;
			let t18 = words2(t15);
			t17 = ldj_u32(|j| t16.add(t18[j] as usize) as *const u8);
			t13 = t17;
		}
		let t19 = clt_r(t13, x8);
		let mut t20 = Z2;
		let t21 = t4 & t19;
		let t22 = t4 & !t19;
		if any(&t21) {
			let mut t23: R<2>;
			if all(&t21) {
				let t24 = (arg8 as *const u32).add(x9 as usize);
				t23 = R([vld1q_u32(t24.add(0)), vld1q_u32(t24.add(4))]);
			} else {
				let t25 = ix_on(t21, t10);
				let t26 = arg8 as *const u32;
				let mut t27 = Z2;
				let t28 = words2(t25);
				t27 = ldj_u32(|j| t26.add(t28[j] as usize) as *const u8);
				t23 = t27;
			}
			t20 = bsl_r(t21, t23, t20);
		}
		{
			t20 = bsl_r(t22, x8, t20);
		}
		x8 = bsl_r(t4, t20, x8);
		let t29 = t4 & live;
		x9 = x9.wrapping_add(8u32);
	}
	x10 = i4a382eaf33a9c0b3(l, lid0, live, x8);
	i07563fa947a53de0(l, lid0, live);
	res = x10;
	return res;
}

/// `rr_lang_name`.
pub(super) unsafe fn i2e3e7e94b9cf091a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> [[u8; 24]; 8] {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6_0: *const u8 = core::ptr::null();
	let mut x6_16: bool = false;
	let mut x6_17: u8 = 0;
	let mut x6_18: u16 = 0;
	let mut x6_20: u32 = 0;
	let [mut x6_8, mut x6_12] = [Z2; 2];
	let mut live = k;
	let mut res: [[u8; 24]; 8] = [[0u8; 24]; 8];
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add(328usize) as *const u32).read_unaligned();
	x3 = (x0.wrapping_add(332usize) as *const u32).read_unaligned();
	x4 = 336u32.wrapping_add(4u32.wrapping_mul(x2));
	x5 = x4.wrapping_add(4u32.wrapping_mul(x3));
	x6_0 = 0usize as *const u8;
	let t0 = Z2;
	x6_8 = t0;
	x6_12 = t0;
	x6_16 = false;
	x6_17 = 0u8;
	x6_18 = 0u16;
	x6_20 = 0u32;
	x6_0 = x0;
	let t1 = cgt_r(x1, t0);
	let mut t2 = Z2;
	let t3 = live & t1;
	let t4 = live & !t1;
	if any(&t3) {
		let t5 = splat(1u32);
		let t6 = x1 - t5;
		let t7 = splat(4u32);
		let t8 = t7 * t6;
		let t9 = splat(x4);
		let t10 = t9 + t8;
		let t11 = ix_on(t3, t10);
		let t12 = ld_u32(x0 as *const u8, t11, 1);
		t2 = bsl_r(t3, t12, t2);
	}
	{
		t2 = bsl_r(t4, t0, t2);
	}
	let t13 = splat(x5);
	x6_8 = t13 + t2;
	let t14 = splat(4u32);
	let t15 = t14 * x1;
	let t16 = splat(x4);
	let t17 = t16 + t15;
	let t18 = ix_on(live, t17);
	let t19 = ld_u32(x0 as *const u8, t18, 1);
	let t20 = splat(x5);
	x6_12 = t20 + t19;
	x6_16 = 0i32 != 0;
	let mut t21 = [[0u8; 24]; 8];
	let t22 = words2(x6_8);
	let t23 = words2(x6_12);
	for j in 0..8 { (t21[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x6_0); (t21[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t22[j]); (t21[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t23[j]); (t21[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x6_16); (t21[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x6_17); (t21[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x6_18); (t21[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x6_20); }
	for j in 0..8 { { res[j] = (((t21.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `rr_counted`.
pub(super) unsafe fn i2ec516cdbf5d05e8(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i44bcac3094328b84(l, lid0, live, x0, x1);
	let t1 = !t0;
	let t2 = live & t1;
	let mut t3: R<2> = t1;
	if any(&t2) {
		let t4: R<2>;
		let t5 = bits(&t2);
		if t5.count_ones() <= 2 {
			let t6 = words4(x0);
			let t7 = words2(x1);
			let mut t8 = [0u32; 8];
			let mut t9 = t5;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = ie30197174507ac87(l, lid0, splat(u32::MAX), ((t6[8 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8, t7[j]);
				t8[j] = vgetq_lane_u32::<0>(t10[0]);
			}
			t4 = regs2(t8);
		} else {
			t4 = icd83627117990083(l, lid0, t2, x0, x1);
		}
		let t11 = splat(51u32);
		let t12 = clt_r(t4, t11);
		t3 = bsl_r(t2, t12, t3);
	}
	res = t3;
	return res;
}

/// `rr_next`.
pub(super) unsafe fn i2ee9ccd76df894b7(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(8u64);
	let t1 = lda_u64(t0, live);
	let t2 = x0 + splat64(40u64);
	x3 = if01c0561c98fa0d0(l, lid0, live, t1, t2, x2);
	let t3 = x0 + splat64(8u64);
	let t4 = lda_u64(t3, live);
	let t5 = x0 + splat64(40u64);
	let t6 = if01c0561c98fa0d0(l, lid0, live, t4, t5, x1);
	let t7 = clt_r(x3, t6);
	let mut t8 = Z2;
	let t9 = live & t7;
	let t10 = live & !t7;
	{
		t8 = bsl_r(t9, x3, t8);
	}
	{
		let t11 = splat(4294967295u32);
		t8 = bsl_r(t10, t11, t8);
	}
	res = t8;
	return res;
}

/// `po_cols`.
pub(super) unsafe fn i2eee3238b314fffd(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<4>, x4: &mut R<2>) -> R<2> {
	let mut x9: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x11, mut x12] = [Z2; 6];
	let mut x10 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = Z2;
	x5 = t0;
	x6 = t0;
	x7 = t0;
	x8 = i5109f06bb624f2fe(l, lid0, live, x0, x1b, x1i, x2);
	let t1 = splat(1u32);
	(*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0] = bsl_r(live, t1, (*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0]);
	x9 = 0u32;
	let mut t2 = live;
	loop {
		let t3 = splat(x9);
		let t4 = clt_r(t3, x8);
		let t5 = splat(if x9 < 16u32 { u32::MAX } else { 0 });
		let t6 = t4 & t5;
		t2 = t2 & t6;
		if !any(&t2) { break; }
		x11 = ifbf87612b1dca214(l, lid0, t2, x0, x1b, x1i, x2, x9, &mut x10);
		let t7 = splat(4u32);
		let t8 = ceq_r(x11, t7);
		let t9 = splat(5u32);
		let t10 = ceq_r(x11, t9);
		let t11 = t8 | t10;
		let t12 = t2 & t11;
		{
			let t13 = splat(1u32.wrapping_shl(x9 as u32));
			let t14 = x5 | t13;
			x5 = bsl_r(t12, t14, x5);
		}
		let t15 = t2 & !t11;
		if any(&t15) {
			let t16 = ceq_r(x11, t1);
			let t17 = t15 & t16;
			let mut t18: R<2> = t16;
			if any(&t17) {
				let t19 = ic11506704823fc38(l, lid0, t17, x0, x1b, x1i, x10, x3);
				t18 = bsl_r(t17, t19, t18);
			}
			let t20 = t15 & t18;
			{
				let t21 = splat(1u32.wrapping_shl(x9 as u32));
				let t22 = x5 | t21;
				x5 = bsl_r(t20, t22, x5);
			}
			let t23 = t15 & !t18;
			{
				let t24 = ceq_r(x11, t1);
				let t25 = t23 & t24;
				{
					(*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0] = bsl_r(t25, t0, (*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0]);
				}
				let t26 = t23 & !t24;
				{
					let t27 = splat(6u32);
					let t28 = ceq_r(x11, t27);
					let t29 = t26 & t28;
					{
						let t30 = splat(1u32.wrapping_shl(x9 as u32));
						let t31 = x6 | t30;
						x6 = bsl_r(t29, t31, x6);
					}
					let t32 = t26 & !t28;
					{
						let t33 = ceq_r(x11, t0);
						let t34 = splat(x9.wrapping_add(1u32));
						let t35 = clt_r(t34, x8);
						let t36 = t33 & t35;
						let t37 = t32 & t36;
						{
							x7 = bsl_r(t37, t1, x7);
						}
					}
				}
			}
		}
		let t38 = t2 & live;
		let t39 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	let t40 = i62aaaba0c328132a(l, lid0, live, x0, x1b, x1i, x2);
	let t41 = iota(x1i);
	let t42 = ix_on(live, t41);
	let t43 = ld_u64(x1b as *const u8, t42, 64);
	let t44 = i655228825d41843c(l, lid0, live, t43, 27u32);
	let t45 = eq64(t40, t44);
	let t46 = live & t45;
	if any(&t46) {
		let t47 = ceq_r(x7, t0);
		let t48 = t46 & t47;
		let mut t49: R<2> = t47;
		if any(&t48) {
			let t50 = ix_on(t48, t41);
			let t51 = ld_u64(x1b as *const u8, t50, 64);
			let t52 = i384c813e73049926(l, lid0, t48, x0, x1b, x1i, x2);
			let t53 = i94c17951ab2563df(l, lid0, t48, t51, t52, x8, x5, x6, &mut x12);
			let t54 = splat(4294967295u32);
			let t55 = cne_r(t53, t54);
			t49 = bsl_r(t48, t55, t49);
		}
		let mut t56 = Z2;
		let t57 = t46 & t49;
		let t58 = t46 & !t49;
		{
			t56 = bsl_r(t57, t1, t56);
		}
		{
			t56 = bsl_r(t58, t0, t56);
		}
		(*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0] = bsl_r(t46, t56, (*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0]);
	}
	res = x5;
	return res;
}

/// `clif_f16_end_stated`.
#[inline]
pub(super) unsafe fn i2ef7c4dd2d25830d(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i8761ef5d4acfda15(l, lid0, live, x0, x1, x2);
	let t1 = i3450803694a4acbb(l, lid0, live, x0, x1, x2);
	res = t0 + t1;
	return res;
}

/// `delta_work`.
pub(super) unsafe fn i2f5f39f1efc582e8(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<4> {
	let [mut x1, mut x2] = [Z4; 2];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = addrs_w(x0, live);
	x1 = ldj_u64(|j| (t0[j] as *const u8) as *const u8);
	let t1 = x0 + splat64(8u64);
	let t2: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(8u64 as u64 as usize));
	let t3 = x1 - splat64(1u64);
	let t4 = t3 * splat64(32u64);
	x2 = t1 + t4;
	let t5 = addrs_w(x2, live);
	let t6 = ne64(x1, splat64(0u64));
	let t7 = ldj_u32(|j| (t5[j] as *const u8) as *const u8);
	let t8 = splat(4294967295u32);
	let t9 = ceq_r(t7, t8);
	let t10 = t6 & t9;
	let mut t11 = Z4;
	let t12 = live & t10;
	let t13 = live & !t10;
	{
		let t14 = x2 + splat64(16u64);
		let t15: [usize; 8] = core::array::from_fn(|j| t5[j].wrapping_add(16u64 as u64 as usize));
		let t16 = ldj_u64(|j| (t15[j] as *const u8) as *const u8);
		let t17 = t16 + splat64(320u64);
		t11 = bsl_w(t12, t17, t11);
	}
	{
		let t18 = splat64(0u64);
		t11 = bsl_w(t13, t18, t11);
	}
	res = t11;
	return res;
}

/// `wv_bound`.
pub(super) unsafe fn i2f88892273862a71(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: *const u8, x8: u32, x9: R<2>, x10: u32) -> R<2> {
    let a0: *const u8 = (x6.wrapping_add(24usize) as *const *const u8).read_unaligned();
	let mut x13: u32 = 0;
	let [mut x11, mut x12, mut x14, mut x15] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(x1 as usize as u64);
	x11 = i57573a10148c7564(l, lid0, live, t0, x9);
	let t1 = i9bf1d2051ef4eca5(l, lid0, live, x11);
	let t2 = live & t1;
	if any(&t2) {
		let t3 = splat64(0u64);
		let t4 = Z2;
		let t5 = iedd5d7f2cb5bebbe(l, lid0, t2, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x9, x10, t3, t4);
		res = bsl_r(t2, t5, res);
		live = live & !t2;
	}
	if any(&live) {
		let t6: R<2>;
		let t7 = bits(&live);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 8];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), 0u32);
				t8[j] = t10;
			}
			t6 = regs2(t8);
		} else {
			let t11 = splat64(x7 as usize as u64);
			let t12 = iota(x8);
			let t13 = Z2;
			t6 = i3440cf059c1b5924(l, lid0, live, t11, t12, t13);
		}
		let t14 = ix_on(live, t6);
		let t15 = ld_u32(x7 as *const u8, t14, 1);
		let t16: R<2>;
		let t17 = bits(&live);
		if t17.count_ones() <= 2 {
			let t18 = words2(t15);
			let mut t19 = [0u32; 8];
			let mut t20 = t17;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = ic9e63fa5ddec24e2(l, lid0, splat(u32::MAX), x1, t18[j]);
				t19[j] = t21;
			}
			t16 = regs2(t19);
		} else {
			t16 = i5ea6efd146c1e7fe(l, lid0, live, x1, t15);
		}
		let t22 = Z2;
		let t23 = ceq_r(t16, t22);
		let t24 = live & t23;
		if any(&t24) {
			let t25 = splat(3u32);
			let t26 = ceq_r(x11, t25);
			let t27 = splat(4u32);
			let t28 = ceq_r(x11, t27);
			let t29 = t26 | t28;
			let t30 = t24 & t29;
			{
				let t31 = splat(1u32);
				res = bsl_r(t30, t31, res);
				live = live & !t30;
			}
			let t32 = t24 & live;
			if any(&t32) {
				let t33 = splat(1u32);
				let t34 = cne_r(x11, t33);
				let t35 = splat(2u32);
				let t36 = cne_r(x11, t35);
				let t37 = t34 & t36;
				let t38 = t32 & t37;
				if any(&t38) {
					let t39 = splat64(0u64);
					let t40 = iedd5d7f2cb5bebbe(l, lid0, t38, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x9, x10, t39, t22);
					res = bsl_r(t38, t40, res);
					live = live & !t38;
				}
				let t41 = t32 & live;
				if any(&t41) {
					let t42: R<2>;
					let t43 = bits(&t41);
					if t43.count_ones() <= 2 {
						let mut t44 = [0u32; 8];
						let mut t45 = t43;
						while t45 != 0 {
							let j = t45.trailing_zeros() as usize;
							t45 &= t45 - 1;
							let t46 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), 1u32);
							t44[j] = t46;
						}
						t42 = regs2(t44);
					} else {
						let t47 = splat64(x7 as usize as u64);
						let t48 = iota(x8);
						t42 = i3440cf059c1b5924(l, lid0, t41, t47, t48, t33);
					}
					let t49 = ix_on(t41, t42);
					x12 = ld_u32(x7 as *const u8, t49, 1);
					let t50 = ia258e27c05138de0(l, lid0, t41, arg0, x2, x12, x3, a0);
					let t51: R<4>;
					let t52 = bits(&t41);
					if t52.count_ones() <= 2 {
						let t53 = words2(x12);
						let mut t54 = [0u32; 16];
						let mut t55 = t52;
						while t55 != 0 {
							let j = t55.trailing_zeros() as usize;
							t55 &= t55 - 1;
							let t56 = i3fb2d955a343f832(l, lid0, splat(u32::MAX), x2, t53[j]);
							let t57: u64 = t56 as u64;
							t54[j] = t57 as u32;
							t54[8 + j] = (t57 >> 32) as u32;
						}
						t51 = regs4(t54);
					} else {
						t51 = i0f38248479890c42(l, lid0, t41, x2, x12);
					}
					let t58: R<2>;
					let t59 = bits(&t41);
					if t59.count_ones() <= 2 {
						let t60 = words4(t51);
						let t61 = words2(x9);
						let mut t62 = [0u32; 8];
						let mut t63 = t59;
						while t63 != 0 {
							let j = t63.trailing_zeros() as usize;
							t63 &= t63 - 1;
							let t64: *const u8 = ((t50.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176));
							let t65 = i42649d862f188465(l, lid0, x1, t64, ((t60[8 + j] as u64) << 32 | t60[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t61[j]);
							t62[j] = vgetq_lane_u32::<0>(t65[0]);
						}
						t58 = regs2(t62);
					} else {
						let t66 = iota(0u32);
						let t67: R<2> = R(core::array::from_fn(|r| vmulq_u32(t66[r], vdupq_n_u32(176))));
						let t68: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t66[r], vdupq_n_u32(176))));
						let t69 = cat_w(lo(t67), lo(t68));
						let t70 = splat64((t50.as_ptr() as *const u8) as usize as u64) + t69;
						let t71 = cat_w(lo(t70), hi(t70));
						t58 = i6f855bb5bc765c3b(l, lid0, t41, x1, t71, t51, x7, x8, x9);
					}
					res = bsl_r(t41, t58, res);
					live = live & !t41;
				}
			}
		}
		if any(&live) {
			let t72 = splat(1u32);
			let t73 = ceq_r(x11, t72);
			let t74 = live & t73;
			if any(&t74) {
				let t75 = splat64(x4 as usize as u64);
				let t76 = iota(x8);
				let t77 = ic62722e6e7455203(l, lid0, t74, arg0, x1, t75, x7, t76, x6);
				let t78 = id7607e52564aacda(l, lid0, t74, t77.as_ptr() as *const u8, 0u32, x9);
				res = bsl_r(t74, t78, res);
				live = live & !t74;
			}
			if any(&live) {
				let t79 = splat(2u32);
				let t80 = ceq_r(x11, t79);
				let t81 = live & t80;
				if any(&t81) {
					x14 = t22;
					x15 = t22;
					let t82 = splat64(x4 as usize as u64);
					let t83 = iota(x8);
					let t84 = ic62722e6e7455203(l, lid0, t81, arg0, x1, t82, x7, t83, x6);
					let t85 = t84.as_ptr() as *const u8;
					let t86 = ibc96a53822f3a309(l, lid0, t81, t85, 0u32, x9, &mut x14, &mut x15);
					res = bsl_r(t81, x14, res);
					live = live & !t81;
				}
				if any(&live) {
					let t87 = splat(3u32);
					let t88 = ceq_r(x11, t87);
					let t89 = splat(4u32);
					let t90 = ceq_r(x11, t89);
					let t91 = t88 | t90;
					let t92 = live & t91;
					{
						res = bsl_r(t92, t72, res);
						live = live & !t92;
					}
					if any(&live) {
						let t93 = splat64(0u64);
						let t94 = iedd5d7f2cb5bebbe(l, lid0, live, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x9, x10, t93, t22);
						res = bsl_r(live, t94, res);
						live = live & !live;
					}
				}
			}
		}
	}
	res
}

/// `parts_len`.
#[inline]
pub(super) unsafe fn i2f8ba3661375c634(l: &Launch, lid0: u32, x0: *const u8) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	res = (x0.wrapping_add(328usize) as *const u64).read_unaligned() as u32;
	return res;
}

/// `wave_head_write_inner`.
pub(super) unsafe fn i2fbd2e76a77a70e5(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x39 = [[0u8; 128]; 8];
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: *const u8 = core::ptr::null();
	let mut x14: *const u8 = core::ptr::null();
	let mut x15: *const u8 = core::ptr::null();
	let mut x16: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x25: u32 = 0;
	let mut x31: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x43: u32 = 0;
	let [mut x17, mut x20, mut x21, mut x22, mut x23, mut x24, mut x26, mut x27, mut x32, mut x36, mut x37, mut x38, mut x41] = [Z2; 13];
	let [mut x28, mut x29, mut x30, mut x33, mut x40, mut x42] = [Z4; 6];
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
		x12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x14 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x15 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x16 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t11 = splat64(x15 as usize as u64);
		let t12 = splat(3u32);
		let t13 = i3440cf059c1b5924(l, lid0, live, t11, t0, t12);
		let t14 = ix_on(live, t13);
		x17 = ld_u32(x15 as *const u8, t14, 1);
		let t15: R<2> = R(core::array::from_fn(|r| vshlq_u32(x17[r], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))));
		let t16 = splat(6u32);
		let t17 = cne_r(t15, t16);
		let t18 = live & t17;
		{
			live = live & !t18;
		}
		if any(&live) {
			x18 = (arg2 as *const u32).read_unaligned();
			x19 = (arg2.wrapping_add(12usize) as *const u32).read_unaligned();
			x20 = i015342814b0e3cb0(l, lid0, live, x11, x14, x15, t0, x18);
			x21 = if13544873f84bf1e(l, lid0, live, x11, x14, x15, t0, x18, x19);
			let t19 = ieff45cb2eb5b3c2b(l, lid0, live, x21);
			let t20 = !t19;
			let t21 = live & t20;
			{
				live = live & !t21;
			}
			if any(&live) {
				let t22 = splat64(x15 as usize as u64);
				let t23 = Z2;
				let t24 = i3440cf059c1b5924(l, lid0, live, t22, t0, t23);
				let t25 = ix_on(live, t24);
				let t26 = ld_u32(x15 as *const u8, t25, 1);
				let t27 = splat64(x11 as usize as u64);
				let t28 = splat(x18);
				x22 = i72803df6c5acb82f(l, lid0, live, t27, t26, t28);
				let t29 = splat(268435455u32);
				x23 = x17 & t29;
				let t30 = splat64(x11 as usize as u64);
				x24 = icbe997ebadc373c4(l, lid0, live, t30, x22);
				let t31 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t32 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t33 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t34 = ibd9704073a446717(l, lid0, live, arg1, t31, t32, 5u32, x19, 2u32, t33);
				let t35 = splat(x19.wrapping_mul(8u32));
				let t36 = t35 + x21;
				let t37 = splat64(x14 as usize as u64);
				x26 = i8012ae76150c141c(l, lid0, live, t37, t36);
				let t38 = i37d536e85cd75f23(l, lid0, live, x11, x14, x15, t0, x18);
				let t39 = splat(4294967295u32);
				let t40 = cne_r(t38, t39);
				let t41 = live & t40;
				if any(&t41) {
					x27 = if0d0db27d6bc7832(l, lid0, t41, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, x16, x10, x18, x19);
					let t42 = ceq_r(x27, t39);
					let t43 = t41 & t42;
					{
						live = live & !t43;
					}
					let t44 = t41 & live;
					if any(&t44) {
						let t45 = splat(4u32);
						let t46 = t45 * x27;
						let t47 = splat(2u32);
						let t48 = t46 + t47;
						let t49 = t45 * t48;
						let t50 = splat(384u32);
						let t51 = t50 + t49;
						let t52 = ix_on(t44, t51);
						let t53 = ld_u32(x16 as *const u8, t52, 1);
						x28 = cat_w(lo(t53), Z2);
						let t54 = t45 * x27;
						let t55 = splat(1u32);
						let t56 = t54 + t55;
						let t57 = t45 * t56;
						let t58 = t50 + t57;
						let t59 = ix_on(t44, t58);
						let t60 = ld_u32(x16 as *const u8, t59, 1);
						let t61 = sx64(t60);
						x29 = x28 + t61;
						let t62 = cne_r(x23, t29);
						let t63 = splat(268435454u32);
						let t64 = cne_r(x23, t63);
						let t65 = t62 & t64;
						let t66 = t44 & t65;
						if any(&t66) {
							let t67 = splat(5u32);
							let t68 = t67 + x21;
							let t69 = ix_on(t66, t68);
							let t70 = arg1 as *const u32;
							let mut t71 = Z2;
							let t72 = words2(t69);
							t71 = ldj_u32(|j| t70.add(t72[j] as usize) as *const u8);
							let t73: R<4>;
							let t74 = bits(&t66);
							if t74.count_ones() <= 2 {
								let t75 = words2(t71);
								let mut t76 = [0u32; 16];
								let mut t77 = t74;
								while t77 != 0 {
									let j = t77.trailing_zeros() as usize;
									t77 &= t77 - 1;
									let t78 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, t75[j]);
									let t79: u64 = t78 as usize as u64;
									t76[j] = t79 as u32;
									t76[8 + j] = (t79 >> 32) as u32;
								}
								t73 = regs4(t76);
							} else {
								let t80 = splat64(arg0 as usize as u64);
								t73 = i09ae6b003498f218(l, lid0, t66, t80, t71);
							}
							x30 = t73;
							let t81 = addrs_w(x30, t66);
							x31 = 0u32;
							let mut t82 = t66;
							loop {
								let t83 = splat(x31);
								let t84 = clt_r(t83, x24);
								t82 = t82 & t84;
								if !any(&t82) { break; }
								let t85 = id917a4cb12f2b1c3(l, lid0, t82, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, t0, x22, x31);
								let t86 = bits(&t82);
								if t86.count_ones() <= 2 {
									let t87 = words4(x30);
									let t88 = words2(x23);
									let t89 = words4(t85);
									let mut t90 = t86;
									while t90 != 0 {
										let j = t90.trailing_zeros() as usize;
										t90 &= t90 - 1;
										ia8276a87e970ddf6(l, lid0, splat(u32::MAX), ((t87[8 + j] as u64) << 32 | t87[j] as u64) as usize as *const u8, t88[j], x31, ((t89[8 + j] as u64) << 32 | t89[j] as u64) as i64);
									}
								} else {
									let t91 = splat(x31);
									i7c9459bd73b0d288(l, lid0, t82, x30, x23, t91, t85);
								}
								let t92 = t82 & live;
								let t93 = x31;
								x31 = x31.wrapping_add(1u32);
							}
							let t94 = t66 & x26;
							if any(&t94) {
								let t95 = i540f17e7a88ad7a0(l, lid0, t94, arg0, x11, x14, t34.as_ptr(), x15, x10);
								let t96 = bits(&t94);
								if t96.count_ones() <= 2 {
									let t97 = words4(x30);
									let t98 = words2(x23);
									let t99 = words2(x24);
									let t100 = words4(t95);
									let mut t101 = t96;
									while t101 != 0 {
										let j = t101.trailing_zeros() as usize;
										t101 &= t101 - 1;
										ia8276a87e970ddf6(l, lid0, splat(u32::MAX), ((t97[8 + j] as u64) << 32 | t97[j] as u64) as usize as *const u8, t98[j], t99[j], ((t100[8 + j] as u64) << 32 | t100[j] as u64) as i64);
									}
								} else {
									i7c9459bd73b0d288(l, lid0, t94, x30, x23, x24, t95);
								}
							}
							let t102 = eq64(x28, splat64(0i64 as u64));
							let mut t103 = Z2;
							let t104 = t66 & t102;
							let t105 = t66 & !t102;
							{
								let t106 = splat(1i32 as u32);
								t103 = bsl_r(t104, t106, t103);
							}
							{
								let t107 = splat((-1i32) as u32);
								t103 = bsl_r(t105, t107, t103);
							}
							ibb48788fdacf9211(l, lid0, t66, x30, x23, t103);
						}
						let t108 = t45 * x27;
						let t109 = t108 + t12;
						let t110 = t45 * t109;
						let t111 = t50 + t110;
						let t112 = ix_on(t44, t111);
						x32 = ld_u32(x16 as *const u8, t112, 1);
						let t113 = eq64(x28, x29);
						let t114 = ceq_r(x32, t29);
						let t115 = t113 | t114;
						let t116 = t44 & t115;
						{
							live = live & !t116;
						}
						let t117 = t44 & live;
						if any(&t117) {
							let t118: R<2>;
							let t119 = bits(&t117);
							if t119.count_ones() <= 2 {
								let mut t120 = [0u32; 8];
								let mut t121 = t119;
								while t121 != 0 {
									let j = t121.trailing_zeros() as usize;
									t121 &= t121 - 1;
									let t122 = i32dd34eb1ed10d30(l, lid0, splat(u32::MAX), x11, x14, x15, x10.wrapping_add(j as u32), x18);
									t120[j] = vgetq_lane_u32::<0>(t122[0]);
								}
								t118 = regs2(t120);
							} else {
								t118 = i1a370c53a8c05385(l, lid0, t117, x11, x14, x15, x10, x18);
							}
							let t123 = splat(5u32);
							let t124 = t123 + t118;
							let t125 = ix_on(t117, t124);
							let t126 = arg1 as *const u32;
							let mut t127 = Z2;
							let t128 = words2(t125);
							t127 = ldj_u32(|j| t126.add(t128[j] as usize) as *const u8);
							let t129: R<4>;
							let t130 = bits(&t117);
							if t130.count_ones() <= 2 {
								let t131 = words2(t127);
								let mut t132 = [0u32; 16];
								let mut t133 = t130;
								while t133 != 0 {
									let j = t133.trailing_zeros() as usize;
									t133 &= t133 - 1;
									let t134 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, t131[j]);
									let t135: u64 = t134 as usize as u64;
									t132[j] = t135 as u32;
									t132[8 + j] = (t135 >> 32) as u32;
								}
								t129 = regs4(t132);
							} else {
								let t136 = splat64(arg0 as usize as u64);
								t129 = i09ae6b003498f218(l, lid0, t117, t136, t127);
							}
							x33 = t129;
							let t137 = addrs_w(x33, t117);
							let t138 = lt64s(splat64(0i64 as u64), x28);
							let t139 = t117 & t138;
							if any(&t139) {
								x34 = 0u32;
								let mut t140 = t139;
								loop {
									let t141 = splat(x34);
									let t142 = clt_r(t141, x24);
									t140 = t140 & t142;
									if !any(&t140) { break; }
									let t143 = id917a4cb12f2b1c3(l, lid0, t140, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, t0, x22, x34);
									let t144 = bits(&t140);
									if t144.count_ones() <= 2 {
										let t145 = words4(x33);
										let t146 = words2(x32);
										let t147 = words4(t143);
										let mut t148 = t144;
										while t148 != 0 {
											let j = t148.trailing_zeros() as usize;
											t148 &= t148 - 1;
											ia8276a87e970ddf6(l, lid0, splat(u32::MAX), ((t145[8 + j] as u64) << 32 | t145[j] as u64) as usize as *const u8, t146[j], x34, ((t147[8 + j] as u64) << 32 | t147[j] as u64) as i64);
										}
									} else {
										let t149 = splat(x34);
										i7c9459bd73b0d288(l, lid0, t140, x33, x32, t149, t143);
									}
									let t150 = t140 & live;
									let t151 = x34;
									x34 = x34.wrapping_add(1u32);
								}
								let t152 = bits(&t139);
								if t152.count_ones() <= 2 {
									let t153 = words4(x33);
									let t154 = words2(x32);
									let t155 = words2(x24);
									let t156 = words4(x28);
									let mut t157 = t152;
									while t157 != 0 {
										let j = t157.trailing_zeros() as usize;
										t157 &= t157 - 1;
										ia8276a87e970ddf6(l, lid0, splat(u32::MAX), ((t153[8 + j] as u64) << 32 | t153[j] as u64) as usize as *const u8, t154[j], t155[j], ((t156[8 + j] as u64) << 32 | t156[j] as u64) as i64);
									}
								} else {
									i7c9459bd73b0d288(l, lid0, t139, x33, x32, x24, x28);
								}
								let t158 = splat((-1i32) as u32);
								ibb48788fdacf9211(l, lid0, t139, x33, x32, t158);
								let t159 = x32;
								x32 = x32 - t139;
							}
							let t160 = lt64s(splat64(0i64 as u64), x29);
							let t161 = t117 & t160;
							if any(&t161) {
								x35 = 0u32;
								let mut t162 = t161;
								loop {
									let t163 = splat(x35);
									let t164 = clt_r(t163, x24);
									t162 = t162 & t164;
									if !any(&t162) { break; }
									let t165 = id917a4cb12f2b1c3(l, lid0, t162, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, t0, x22, x35);
									let t166 = bits(&t162);
									if t166.count_ones() <= 2 {
										let t167 = words4(x33);
										let t168 = words2(x32);
										let t169 = words4(t165);
										let mut t170 = t166;
										while t170 != 0 {
											let j = t170.trailing_zeros() as usize;
											t170 &= t170 - 1;
											ia8276a87e970ddf6(l, lid0, splat(u32::MAX), ((t167[8 + j] as u64) << 32 | t167[j] as u64) as usize as *const u8, t168[j], x35, ((t169[8 + j] as u64) << 32 | t169[j] as u64) as i64);
										}
									} else {
										let t171 = splat(x35);
										i7c9459bd73b0d288(l, lid0, t162, x33, x32, t171, t165);
									}
									let t172 = t162 & live;
									let t173 = x35;
									x35 = x35.wrapping_add(1u32);
								}
								let t174 = bits(&t161);
								if t174.count_ones() <= 2 {
									let t175 = words4(x33);
									let t176 = words2(x32);
									let t177 = words2(x24);
									let t178 = words4(x29);
									let mut t179 = t174;
									while t179 != 0 {
										let j = t179.trailing_zeros() as usize;
										t179 &= t179 - 1;
										ia8276a87e970ddf6(l, lid0, splat(u32::MAX), ((t175[8 + j] as u64) << 32 | t175[j] as u64) as usize as *const u8, t176[j], t177[j], ((t178[8 + j] as u64) << 32 | t178[j] as u64) as i64);
									}
								} else {
									i7c9459bd73b0d288(l, lid0, t161, x33, x32, x24, x29);
								}
								let t180 = splat(1i32 as u32);
								ibb48788fdacf9211(l, lid0, t161, x33, x32, t180);
							}
							live = live & !t117;
						}
					}
				}
				if any(&live) {
					let t181 = ceq_r(x23, t29);
					let t182 = live & t181;
					{
						live = live & !t182;
					}
					if any(&live) {
						let t183 = splat64(x15 as usize as u64);
						let t184 = splat(2u32);
						let t185 = i3440cf059c1b5924(l, lid0, live, t183, t0, t184);
						let t186 = ix_on(live, t185);
						x36 = ld_u32(x15 as *const u8, t186, 1);
						let t187 = i7c63572b443c778e(l, lid0, live, x11, x14, x15, t0, x18, x19);
						x37 = i3fc51686d22a7d5c(l, lid0, live, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, x16, t0, x22, t187, x18, x19);
						let t188 = splat(if (t34.as_ptr().wrapping_add(40usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
						x38 = x26 & t188;
						let t189 = live & x38;
						if any(&t189) {
							let t190 = i8e231724e1c3e68c(l, lid0, t189, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, t0, x22, x39.as_mut_ptr() as *const u8, 0u32);
						}
						let t191 = splat(0i32 as u32);
						let t192: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(x36[r]), vreinterpretq_s32_u32(t191[r]))));
						let t193 = live & t192;
						if any(&t193) {
							let t194: R<4>;
							let t195 = bits(&t193);
							if t195.count_ones() <= 2 {
								let mut t196 = [0u32; 16];
								let mut t197 = t195;
								while t197 != 0 {
									let j = t197.trailing_zeros() as usize;
									t197 &= t197 - 1;
									let t198 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
									let t199: u64 = t198 as usize as u64;
									t196[j] = t199 as u32;
									t196[8 + j] = (t199 >> 32) as u32;
								}
								t194 = regs4(t196);
							} else {
								let t200 = if760e5411abc21d8(l, lid0, t193, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
								t194 = splat64(t200 as usize as u64);
							}
							x40 = t194;
							let t201 = addrs_w(x40, t193);
							x41 = ia7a2a66345042592(l, lid0, t193, arg0, x14, x16, x37, x24, x20);
							let t202 = splat(8u32);
							let t203 = t202 * x23;
							let t204 = t203 + t23;
							let t205 = splat(4u32);
							let t206 = t205 * t204;
							let t207 = splat(480u32);
							let t208 = t207 + t206;
							let t209: R<2> = lo(t208);
							let t210 = x40 + cat_w(t209, Z2);
							sta_u32(t210, t193, x20);
							let t211 = t202 * x23;
							let t212 = splat(1u32);
							let t213 = t211 + t212;
							let t214 = t205 * t213;
							let t215 = t207 + t214;
							let t216: R<2> = lo(t215);
							let t217 = x40 + cat_w(t216, Z2);
							sta_u32(t217, t193, x41);
							let t218 = t202 * x23;
							let t219 = t218 + t184;
							let t220 = t205 * t219;
							let t221 = t207 + t220;
							let t222: R<2> = lo(t221);
							let t223 = x40 + cat_w(t222, Z2);
							sta_u32(t223, t193, t23);
							let t224 = t202 * x23;
							let t225 = t224 + t12;
							let t226 = t205 * t225;
							let t227 = t207 + t226;
							let t228: R<2> = lo(t227);
							let t229 = x40 + cat_w(t228, Z2);
							sta_u32(t229, t193, t29);
							let mut t230 = Z2;
							let t231 = t193 & x38;
							let t232 = t193 & !x38;
							if any(&t231) {
								let t233: R<2>;
								let t234 = bits(&t231);
								if t234.count_ones() <= 2 {
									let t235 = words2(x20);
									let mut t236 = [0u32; 8];
									let mut t237 = t234;
									while t237 != 0 {
										let j = t237.trailing_zeros() as usize;
										t237 &= t237 - 1;
										let t238 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x14, t235[j], 2u32);
										t236[j] = t238;
									}
									t233 = regs2(t236);
								} else {
									let t239 = splat64(x14 as usize as u64);
									t233 = iac98e9ce7091c25a(l, lid0, t231, t239, x20, 2u32);
								}
								let t240: R<2>;
								let t241 = bits(&t231);
								if t241.count_ones() <= 2 {
									let t242 = words2(x20);
									let mut t243 = [0u32; 8];
									let mut t244 = t241;
									while t244 != 0 {
										let j = t244.trailing_zeros() as usize;
										t244 &= t244 - 1;
										let t245 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x14, t242[j], 1u32);
										t243[j] = t245;
									}
									t240 = regs2(t243);
								} else {
									let t246 = splat64(x14 as usize as u64);
									t240 = iac98e9ce7091c25a(l, lid0, t231, t246, x20, 1u32);
								}
								let t247 = t240 - t212;
								let t248 = splat64(arg0 as usize as u64);
								let t249 = ia4c7ba2e38eb0621(l, lid0, t231, t248, t233, x41, t247);
								let t250: R<2> = lo(t249);
								t230 = bsl_r(t231, t250, t230);
							}
							{
								t230 = bsl_r(t232, t23, t230);
							}
							let t251 = t202 * x23;
							let t252 = t251 + t205;
							let t253 = t205 * t252;
							let t254 = t207 + t253;
							let t255: R<2> = lo(t254);
							let t256 = x40 + cat_w(t255, Z2);
							sta_u32(t256, t193, t230);
							let mut t257 = Z2;
							let t258 = t193 & x38;
							let t259 = t193 & !x38;
							{
								t257 = bsl_r(t258, t212, t257);
							}
							{
								t257 = bsl_r(t259, t23, t257);
							}
							let t260 = t202 * x23;
							let t261 = splat(5u32);
							let t262 = t260 + t261;
							let t263 = t205 * t262;
							let t264 = t207 + t263;
							let t265: R<2> = lo(t264);
							let t266 = x40 + cat_w(t265, Z2);
							sta_u32(t266, t193, t257);
							let t267 = t202 * x23;
							let t268 = t267 + t16;
							let t269 = t205 * t268;
							let t270 = t207 + t269;
							let t271: R<2> = lo(t270);
							let t272 = x40 + cat_w(t271, Z2);
							sta_u32(t272, t193, t23);
							let t273 = t202 * x23;
							let t274 = splat(7u32);
							let t275 = t273 + t274;
							let t276 = t205 * t275;
							let t277 = t207 + t276;
							let t278: R<2> = lo(t277);
							let t279 = x40 + cat_w(t278, Z2);
							sta_u32(t279, t193, t23);
							let t280 = t193 & x38;
							if any(&t280) {
								let t281: R<4>;
								let t282 = bits(&t280);
								if t282.count_ones() <= 2 {
									let mut t283 = [0u32; 16];
									let mut t284 = t282;
									while t284 != 0 {
										let j = t284.trailing_zeros() as usize;
										t284 &= t284 - 1;
										let t285 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
										let t286: u64 = t285 as usize as u64;
										t283[j] = t286 as u32;
										t283[8 + j] = (t286 >> 32) as u32;
									}
									t281 = regs4(t283);
								} else {
									let t287 = if760e5411abc21d8(l, lid0, t280, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
									t281 = splat64(t287 as usize as u64);
								}
								let t288: R<2> = R(core::array::from_fn(|r| vshlq_u32(x21[r], vdupq_n_s32((28u32 & 31) as i32))));
								let t289 = splat(2147483648u32);
								let t290 = t289 | t288;
								let t291 = x23 + t212;
								let t292 = t290 | t291;
								let t293 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								i48c5070529841805(l, lid0, t280, arg0, x14, t34.as_ptr(), t281, x21, x39.as_mut_ptr() as *const u8, 0u32, x24, t293, t292);
							}
							live = live & !t193;
						}
						if any(&live) {
							let t294 = splat(5u32);
							let t295 = t294 + x21;
							let t296 = ix_on(live, t295);
							let t297 = arg1 as *const u32;
							let mut t298 = Z2;
							let t299 = words2(t296);
							t298 = ldj_u32(|j| t297.add(t299[j] as usize) as *const u8);
							let t300 = splat64(arg0 as usize as u64);
							x42 = i09ae6b003498f218(l, lid0, live, t300, t298);
							let t301 = addrs_w(x42, live);
							x43 = 0u32;
							let mut t302 = live;
							loop {
								let t303 = splat(x43);
								let t304 = clt_r(t303, x24);
								t302 = t302 & t304;
								if !any(&t302) { break; }
								let t305 = id917a4cb12f2b1c3(l, lid0, t302, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, t0, x22, x43);
								let t306 = bits(&t302);
								if t306.count_ones() <= 2 {
									let t307 = words4(x42);
									let t308 = words2(x23);
									let t309 = words4(t305);
									let mut t310 = t306;
									while t310 != 0 {
										let j = t310.trailing_zeros() as usize;
										t310 &= t310 - 1;
										ia8276a87e970ddf6(l, lid0, splat(u32::MAX), ((t307[8 + j] as u64) << 32 | t307[j] as u64) as usize as *const u8, t308[j], x43, ((t309[8 + j] as u64) << 32 | t309[j] as u64) as i64);
									}
								} else {
									let t311 = splat(x43);
									i7c9459bd73b0d288(l, lid0, t302, x42, x23, t311, t305);
								}
								let t312 = t302 & live;
								let t313 = x43;
								x43 = x43.wrapping_add(1u32);
							}
							let t314 = live & x26;
							if any(&t314) {
								let t315 = splat(4u32);
								let t316 = t315 * x37;
								let t317 = t316 + t184;
								let t318 = t315 * t317;
								let t319 = splat(384u32);
								let t320 = t319 + t318;
								let t321 = ix_on(t314, t320);
								let t322 = ld_u32(x16 as *const u8, t321, 1);
								let t323 = t39 - t322;
								let t324 = bits(&t314);
								if t324.count_ones() <= 2 {
									let t325 = words4(x42);
									let t326 = words2(x23);
									let t327 = words2(x24);
									let t328 = words2(t323);
									let mut t329 = t324;
									while t329 != 0 {
										let j = t329.trailing_zeros() as usize;
										t329 &= t329 - 1;
										ia8276a87e970ddf6(l, lid0, splat(u32::MAX), ((t325[8 + j] as u64) << 32 | t325[j] as u64) as usize as *const u8, t326[j], t327[j], ((t328[j] as usize).wrapping_mul(1) as u64) as i64);
									}
								} else {
									let t330 = cat_w(lo(t323), Z2);
									i7c9459bd73b0d288(l, lid0, t314, x42, x23, x24, t330);
								}
							}
							ibb48788fdacf9211(l, lid0, live, x42, x23, x36);
							let t331 = live & x38;
							if any(&t331) {
								let t332: R<4>;
								let t333 = bits(&t331);
								if t333.count_ones() <= 2 {
									let mut t334 = [0u32; 16];
									let mut t335 = t333;
									while t335 != 0 {
										let j = t335.trailing_zeros() as usize;
										t335 &= t335 - 1;
										let t336 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
										let t337: u64 = t336 as usize as u64;
										t334[j] = t337 as u32;
										t334[8 + j] = (t337 >> 32) as u32;
									}
									t332 = regs4(t334);
								} else {
									let t338 = if760e5411abc21d8(l, lid0, t331, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
									t332 = splat64(t338 as usize as u64);
								}
								let t339 = ia7a2a66345042592(l, lid0, t331, arg0, x14, x16, x37, x24, x20);
								let t340 = cne_r(t339, t39);
								let t341: R<2> = R(core::array::from_fn(|r| vshlq_u32(x21[r], vdupq_n_s32((28u32 & 31) as i32))));
								let t342 = splat(1u32);
								let t343 = x23 + t342;
								let t344 = t341 | t343;
								i48c5070529841805(l, lid0, t331, arg0, x14, t34.as_ptr(), t332, x21, x39.as_mut_ptr() as *const u8, 0u32, x24, t340, t344);
							}
							let t345: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x36[r]), vreinterpretq_s32_u32(t191[r]))));
							let t346 = x38 & t345;
							let t347 = live & t346;
							{
								let t348: R<4>;
								let t349 = bits(&t347);
								if t349.count_ones() <= 2 {
									let mut t350 = [0u32; 16];
									let mut t351 = t349;
									while t351 != 0 {
										let j = t351.trailing_zeros() as usize;
										t351 &= t351 - 1;
										let t352 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
										let t353: u64 = t352 as usize as u64;
										t350[j] = t353 as u32;
										t350[8 + j] = (t353 >> 32) as u32;
									}
									t348 = regs4(t350);
								} else {
									let t354 = if760e5411abc21d8(l, lid0, t347, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
									t348 = splat64(t354 as usize as u64);
								}
								let t355: R<4>;
								let t356 = bits(&t347);
								if t356.count_ones() <= 2 {
									let mut t357 = [0u32; 16];
									let mut t358 = t356;
									while t358 != 0 {
										let j = t358.trailing_zeros() as usize;
										t358 &= t358 - 1;
										let t359 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
										let t360: u64 = t359 as usize as u64;
										t357[j] = t360 as u32;
										t357[8 + j] = (t360 >> 32) as u32;
									}
									t355 = regs4(t357);
								} else {
									let t361 = if760e5411abc21d8(l, lid0, t347, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
									t355 = splat64(t361 as usize as u64);
								}
								let t362 = t355 + splat64(360u64);
								let t363 = lda_u32(t362, t347);
								i2889758599c467db(l, lid0, t347, t348, t363, x21, x42, x23);
							}
						}
					}
				}
			}
		}
	}
}

/// `named_blocks_named_blocks_items_inner`.
pub(super) unsafe fn i2fdfcd1e381c5022(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					ie526d3dee86cc62b(l, lid0, arg0);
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
							let t24 = iea504be7be73463c(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = iea504be7be73463c(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `consolidate_encruns_items_n`.
pub(super) unsafe fn i2ffaef4e2a9a988d(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_80: u32 = 0;
	let mut x9_88: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = idd32b09375fe1f49(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
	let t5 = i7f6576c8cc8f6078(l, lid0, live, t3, t0.as_ptr(), t4);
	x9_80 = (t5.as_ptr().wrapping_add(80) as *const u32).read_unaligned();
	x9_88 = (t5.as_ptr().wrapping_add(88) as *const u32).read_unaligned();
	let t6 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t7: u32;
	if t6 {
		t7 = 0u32;
	} else {
		let t8: u32;
		if ((x9_88) > (1u32)) {
			t8 = x9_88;
		} else {
			t8 = 1u32;
		}
		t7 = x9_80.wrapping_mul(t8);
	}
	res = t7;
	return res;
}

/// `clif_f16_side`.
pub(super) unsafe fn i3027e8f38d470552(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 31], x2: u32, x3: R<2>) -> R<4> {
	let mut x16: u64 = 0;
	let [mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x18, mut x19, mut x23, mut x24, mut x25, mut x26] = [Z2; 18];
	let [mut x17, mut x20, mut x21, mut x22] = [Z4; 4];
	let mut live = k;
	let mut res = Z4;
	let t0 = 44u32.wrapping_add(4u32.wrapping_mul(x2));
	x4 = ib3dd82f6f068e20d(l, lid0, live, x0, &mut (*x1), t0);
	let t1 = 60u32.wrapping_add(4u32.wrapping_mul(x2));
	x5 = ib3dd82f6f068e20d(l, lid0, live, x0, &mut (*x1), t1);
	x6 = R(core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
	let t2 = splat(4u32);
	let t3 = x6 * t2;
	let t4 = i2ca07a5431f8c70b(l, lid0, live, x0, &mut (*x1), x5, t3, 4u32);
	x7 = lo(t4);
	let t5 = x6 * t2;
	let t6 = t5 + t2;
	let t7 = i2ca07a5431f8c70b(l, lid0, live, x0, &mut (*x1), x5, t6, 4u32);
	x8 = lo(t7);
	let t8 = ib3dd82f6f068e20d(l, lid0, live, x0, &mut (*x1), 4u32);
	let t9 = splat(255u32);
	let t10 = t8 + t9;
	x9 = R(core::array::from_fn(|r| vshlq_u32(t10[r], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))));
	let t11 = x6 * t2;
	let t12 = x9 - t11;
	x10 = if09668606600aa7b(l, lid0, live, t2, t12);
	let t13: R<2> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))));
	let t14 = splat(3u32);
	x11 = t13 & t14;
	let t15 = Z2;
	let t16 = ceq_r(x11, t15);
	let mut t17 = Z2;
	let t18 = live & t16;
	let t19 = live & !t16;
	{
		t17 = bsl_r(t18, t15, t17);
	}
	if any(&t19) {
		let t20 = splat(1u32);
		let t21 = x11 - t20;
		let t22 = splat(2u32);
		let t23 = t22 * t21;
		let t24 = x7 + t23;
		let t25: R<2>;
		let t26 = bits(&t19);
		if t26.count_ones() <= 2 {
			let t27 = words2(t24);
			let t28 = words2(x8);
			let mut t29 = [0u32; 8];
			let mut t30 = t26;
			while t30 != 0 {
				let j = t30.trailing_zeros() as usize;
				t30 &= t30 - 1;
				let t31 = i27dadecff22edf84(l, lid0, splat(u32::MAX), t27[j], t28[j]);
				t29[j] = t31;
			}
			t25 = regs2(t29);
		} else {
			t25 = if09668606600aa7b(l, lid0, t19, t24, x8);
		}
		let t32 = i2ca07a5431f8c70b(l, lid0, t19, x0, &mut (*x1), x4, t25, 2u32);
		let t33: R<2> = lo(t32);
		t17 = bsl_r(t19, t33, t17);
	}
	x12 = t17;
	let t34 = splat(2u32);
	let t35 = t34 * x11;
	let t36 = x7 + t35;
	let t37 = if09668606600aa7b(l, lid0, live, t36, x8);
	let t38 = i2ca07a5431f8c70b(l, lid0, live, x0, &mut (*x1), x4, t37, 2u32);
	x13 = lo(t38);
	let t39 = t34 * x10;
	x14 = x7 + t39;
	x15 = x3 & t9;
	x16 = 9259542123273814144u64;
	let t40: R<2> = lo(x15);
	x17 = cat_w(t40, Z2) * splat64(72340172838076673u64);
	x18 = x12;
	x19 = x12;
	let mut t41 = live;
	loop {
		let t42 = clt_r(x19, x13);
		t41 = t41 & t42;
		if !any(&t41) { break; }
		let t43 = x14 + x19;
		let t44: R<2>;
		let t45 = bits(&t41);
		if t45.count_ones() <= 2 {
			let t46 = words2(t43);
			let t47 = words2(x8);
			let mut t48 = [0u32; 8];
			let mut t49 = t45;
			while t49 != 0 {
				let j = t49.trailing_zeros() as usize;
				t49 &= t49 - 1;
				let t50 = i27dadecff22edf84(l, lid0, splat(u32::MAX), t46[j], t47[j]);
				t48[j] = t50;
			}
			t44 = regs2(t48);
		} else {
			t44 = if09668606600aa7b(l, lid0, t41, t43, x8);
		}
		x20 = i2ca07a5431f8c70b(l, lid0, t41, x0, &mut (*x1), x4, t44, 8u32);
		let t51 = x20 | splat64(x16);
		let t52 = x17 & splat64(!x16);
		x21 = t51 - t52;
		let t53: R<4> = R(core::array::from_fn(|r| vmvnq_u32(x20[r])));
		let t54 = t53 & x17;
		let t55 = x20 ^ x17;
		let t56 = !t55;
		let t57 = !x21;
		let t58 = t56 & t57;
		let t59 = t54 | t58;
		x22 = splat64(x16) & t59;
		x23 = x13 - x19;
		let t60 = splat(8u32);
		let t61 = cge_r(x23, t60);
		let mut t62 = Z4;
		let t63 = t41 & t61;
		let t64 = t41 & !t61;
		{
			t62 = bsl_w(t63, x22, t62);
		}
		{
			let t65 = t60 * x23;
			let t66: R<2> = lo(t65);
			let t67 = shlv64(splat64(1u64), t66);
			let t68 = t67 - splat64(1u64);
			let t69 = x22 & t68;
			t62 = bsl_w(t64, t69, t62);
		}
		let t70: R<2>;
		let t71 = bits(&t41);
		if t71.count_ones() <= 2 {
			let t72 = words4(t62);
			let mut t73 = [0u32; 8];
			let mut t74 = t71;
			while t74 != 0 {
				let j = t74.trailing_zeros() as usize;
				t74 &= t74 - 1;
				let t75 = i91cfb0dcbc0b2d23(l, lid0, splat(u32::MAX), (t72[8 + j] as u64) << 32 | t72[j] as u64);
				t73[j] = t75;
			}
			t70 = regs2(t73);
		} else {
			t70 = i4b09f1674e15d1ae(l, lid0, t41, t62);
		}
		let t76 = x18 + t70;
		x18 = bsl_r(t41, t76, x18);
		let t77 = t41 & live;
		x19 = x19 + t60;
	}
	x12 = x18;
	let t78 = ib3dd82f6f068e20d(l, lid0, live, x0, &mut (*x1), 16u32);
	let t79: R<2> = R(core::array::from_fn(|r| vshlq_u32(t78[r], vnegq_s32(vdupq_n_s32(((4u32.wrapping_mul(x2).wrapping_add(16u32) & 31u32) & 31) as i32)))));
	let t80 = splat(15u32);
	x24 = t79 & t80;
	let t81 = splat(1u32);
	let t82 = x10 - t81;
	let t83 = t34 * t82;
	let t84 = x7 + t83;
	let t85 = if09668606600aa7b(l, lid0, live, t84, x8);
	let t86 = i2ca07a5431f8c70b(l, lid0, live, x0, &mut (*x1), x4, t85, 2u32);
	x25 = lo(t86);
	let t87 = x14 + x25;
	let t88 = x12 * x24;
	let t89 = t87 + t88;
	x26 = if09668606600aa7b(l, lid0, live, t89, x8);
	let t90 = i2ca07a5431f8c70b(l, lid0, live, x0, &mut (*x1), x4, x26, 8u32);
	let t91 = icaf6156530ff21ea(l, lid0, live, x24);
	res = t90 & t91;
	return res;
}

/// `member_kills`.
pub(super) unsafe fn i306aa01d6508df8e(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<4>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(64u64 as usize) as *const u8, t1, 80);
	let t3 = tst_r(t2, t2);
	let mut t4 = Z2;
	let t5 = live & t3;
	let t6 = live & !t3;
	if any(&t5) {
		let t7 = i3146a318632fbd1d(l, lid0, t5, x0b, x0i, x1b, x1i, x3);
		let t8 = splat(0i32 as u32);
		let t9: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(t7[r]), vreinterpretq_s32_u32(t8[r]))));
		let t10: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t9[r])));
		t4 = bsl_r(t5, t10, t4);
	}
	if any(&t6) {
		let t11 = ia03d76c79544e6d7(l, lid0, t6, x0b, x0i, x2, x3);
		let t12: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t11[r])));
		t4 = bsl_r(t6, t12, t4);
	}
	res = tst_r(t4, t4);
	return res;
}

/// `ukl_atomic_min`.
#[inline]
pub(super) unsafe fn i30f3bc89144e4eaa(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = words4(x0);
	let t1 = words2(x1);
	let mut t2 = [0u32; 8];
	let t3 = words2(live);
	for j in 0..8 { if t3[j] != 0 { t2[j] = AtomicU32::from_ptr((((t0[8 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32).fetch_min(t1[j] as u32, Relaxed) as u32; } }
	return res;
}

/// `clif_rel_len`.
pub(super) unsafe fn i30fbe18febf78706(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x2 = 0u32;
	x2 = x1;
	x3 = x2.wrapping_add(40u32);
	x4 = i5cd2345e57cc6f38(l, lid0, live, x0, x3);
	res = x4;
	return res;
}

/// `enc_put`.
pub(super) unsafe fn i31152829ae00169e(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<2>, x3: *const u8, x4: R<2>, x5: u32, x6: R<2>, x7: u32, arg5: *const u8) -> R<2> {
    let a0: u32 = (x3 as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(4usize) as *const u32).read_unaligned();
    let a2: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a3: u32 = (x3.wrapping_add(8usize) as *const u32).read_unaligned();
    let a4: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a5: i64 = (x3.wrapping_add(24usize) as *const i64).read_unaligned();
    let a6: i64 = (x3.wrapping_add(32usize) as *const i64).read_unaligned();
    let a7: i64 = (x3.wrapping_add(40usize) as *const i64).read_unaligned();
    let a8: u64 = (x3.wrapping_add(48usize) as *const u64).read_unaligned();
    let a9: u64 = (x3.wrapping_add(56usize) as *const u64).read_unaligned();
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = Z2;
	let t1 = x2 + t0;
	let t2 = splat(a0);
	let t3 = words2(t1);
	stj_u32(live, t2, |j| (x0 as *mut u8).add(t3[j] as usize * 1));
	let t4 = splat(4u32);
	let t5 = x2 + t4;
	let t6 = splat(a1);
	let t7 = words2(t5);
	stj_u32(live, t6, |j| (x0 as *mut u8).add(t7[j] as usize * 1));
	let t8 = splat(8u32);
	let t9 = x2 + t8;
	let t10 = splat(a2);
	let t11 = words2(t9);
	stj_u32(live, t10, |j| (x0 as *mut u8).add(t11[j] as usize * 1));
	let t12 = splat(12u32);
	let t13 = x2 + t12;
	let t14 = splat(a3);
	let t15 = words2(t13);
	stj_u32(live, t14, |j| (x0 as *mut u8).add(t15[j] as usize * 1));
	let t16 = splat(16u32);
	let t17 = x2 + t16;
	let t18 = splat(a4);
	let t19 = words2(t17);
	stj_u32(live, t18, |j| (x0 as *mut u8).add(t19[j] as usize * 1));
	let t20 = x2 + t16;
	let t21 = t20 + t4;
	let t22 = words2(t21);
	stj_u32(live, t0, |j| (x0 as *mut u8).add(t22[j] as usize * 1));
	let t23 = splat(24u32);
	let t24 = x2 + t23;
	let t25 = splat64(a5 as u64);
	let t26 = words2(t24);
	stj_u64(live, t25, |j| (x0 as *mut u8).add(t26[j] as usize * 1));
	let t27 = splat(32u32);
	let t28 = x2 + t27;
	let t29 = splat64(a6 as u64);
	let t30 = words2(t28);
	stj_u64(live, t29, |j| (x0 as *mut u8).add(t30[j] as usize * 1));
	let t31 = splat(40u32);
	let t32 = x2 + t31;
	let t33 = splat64(a7 as u64);
	let t34 = words2(t32);
	stj_u64(live, t33, |j| (x0 as *mut u8).add(t34[j] as usize * 1));
	let t35 = splat(48u32);
	let t36 = x2 + t35;
	i56bee6919b727b41(l, lid0, live, x0, t36, t0, t0, 8u32);
	let t37 = splat(56u32);
	let t38 = x2 + t37;
	i56bee6919b727b41(l, lid0, live, x0, t38, t0, t0, 8u32);
	if ((a0) == (0u32)) {
		res = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	x9 = a8 as u32;
	x10 = a9 as u32;
	x11 = i8eac44cf4742a1ab(l, lid0, live, arg5, 1u32, 8u32.wrapping_mul(x9.wrapping_add(x10)), 8u32);
	let t39 = splat(4294967295u32);
	let t40 = ceq_r(x11, t39);
	let t41 = live & t40;
	{
		let t42 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t41, t42, res);
		live = live & !t41;
	}
	if any(&live) {
		let t43 = x2 + t35;
		let t44 = bits(&live);
		if t44.count_ones() <= 2 {
			let t45 = words2(t43);
			let t46 = words2(x11);
			let mut t47 = t44;
			while t47 != 0 {
				let j = t47.trailing_zeros() as usize;
				t47 &= t47 - 1;
				i44cba45c1a449cc7(l, lid0, splat(u32::MAX), x0, t45[j], t46[j], x9, 8u32);
			}
		} else {
			let t48 = splat(x9);
			i56bee6919b727b41(l, lid0, live, x0, t43, x11, t48, 8u32);
		}
		let t49 = bits(&live);
		if t49.count_ones() <= 2 {
			let t50 = words2(x2);
			let t51 = words2(x4);
			let t52 = words2(x6);
			let mut t53 = t49;
			while t53 != 0 {
				let j = t53.trailing_zeros() as usize;
				t53 &= t53 - 1;
				i4e0b5e16c8068612(l, lid0, splat(u32::MAX), x1, t50[j], x9, 0u32, t51[j], x5, t52[j], x7);
			}
		} else {
			let t54 = splat(x9);
			i68732970d93581a7(l, lid0, live, x1, x2, t54, 0u32, x4, x5, x6, x7);
		}
		if ((x10) == (0u32)) {
			let t55 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t55, res);
			live = live & !live;
		}
		if any(&live) {
			let t56 = x2 + t37;
			let t57 = splat(8u32.wrapping_mul(x9));
			let t58 = x11 + t57;
			let t59 = bits(&live);
			if t59.count_ones() <= 2 {
				let t60 = words2(t56);
				let t61 = words2(t58);
				let mut t62 = t59;
				while t62 != 0 {
					let j = t62.trailing_zeros() as usize;
					t62 &= t62 - 1;
					i44cba45c1a449cc7(l, lid0, splat(u32::MAX), x0, t60[j], t61[j], x10, 8u32);
				}
			} else {
				let t63 = splat(x10);
				i56bee6919b727b41(l, lid0, live, x0, t56, t58, t63, 8u32);
			}
			let t64 = bits(&live);
			if t64.count_ones() <= 2 {
				let t65 = words2(x2);
				let t66 = words2(x4);
				let t67 = words2(x6);
				let mut t68 = t64;
				while t68 != 0 {
					let j = t68.trailing_zeros() as usize;
					t68 &= t68 - 1;
					i4e0b5e16c8068612(l, lid0, splat(u32::MAX), x1, t65[j], x10, 1u32, t66[j], x5, t67[j], x7);
				}
			} else {
				let t69 = splat(x10);
				i68732970d93581a7(l, lid0, live, x1, x2, t69, 1u32, x4, x5, x6, x7);
			}
			let t70 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t70, res);
			live = live & !live;
		}
	}
	res
}

/// `wv_count_before`.
pub(super) unsafe fn i311c43aad6b399d8(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: R<2>, x4: R<2>, x5: R<2>) -> R<4> {
	let [mut x6, mut x7] = [Z2; 2];
	let mut live = k;
	let mut res = Z4;
	let t0 = splat64(x1 as usize as u64);
	x6 = iac98e9ce7091c25a(l, lid0, live, t0, x5, 2u32);
	x7 = i62bb82b6a87a3517(l, lid0, live, arg0, x2, x3, x4, x6);
	let t1 = splat(4294967295u32);
	let t2 = ceq_r(x7, t1);
	let mut t3 = Z4;
	let t4 = live & t2;
	let t5 = live & !t2;
	{
		let t6 = splat64(0i64 as u64);
		t3 = bsl_w(t4, t6, t3);
	}
	if any(&t5) {
		let t7 = splat64(arg0 as usize as u64);
		let t8 = ib22974c45b223b2c(l, lid0, t5, t7, x6, x7, x4);
		t3 = bsl_w(t5, t8, t3);
	}
	res = t3;
	return res;
}

/// `clif_f16_end`.
pub(super) unsafe fn i311ec5eee0046483(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = ia509dae4e5390207(l, lid0, live, x0, x1, x2);
	let t0 = i888d2cecb13af4b4(l, lid0, live, x0, x1, x2);
	let t1 = i5e81ecd502428075(l, lid0, live, t0, x3);
	let t2: u32 = (x1.wrapping_add((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	let t3 = splat(t2);
	res = if09668606600aa7b(l, lid0, live, t1, t3);
	return res;
}

/// `delta_net_of`.
pub(super) unsafe fn i3146a318632fbd1d(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x9] = [Z2; 4];
	let [mut x3, mut x5] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = splat64(2611923443488327891u64);
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = iota(x1i);
		let t2 = ix_on(t0, t1);
		let t3 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t2, 200);
		let t4 = splat(x4);
		let t5 = clt_r(t4, t3);
		t0 = t0 & t5;
		if !any(&t0) { break; }
		let t6 = splat(x4);
		let t7 = i12dd8b8c50acfd93(l, lid0, t0, x1b, x1i, x2, t6);
		let t8: R<4>;
		let t9 = bits(&t0);
		if t9.count_ones() <= 2 {
			let t10 = words4(x3);
			let t11 = words4(t7);
			let mut t12 = [0u32; 16];
			let mut t13 = t9;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i643aab572f1ef094(l, lid0, splat(u32::MAX), 0u64 as u64 as usize as *const u8, 0u32, (t10[8 + j] as u64) << 32 | t10[j] as u64, (t11[8 + j] as u64) << 32 | t11[j] as u64);
				let t15: u64 = t14;
				t12[j] = t15 as u32;
				t12[8 + j] = (t15 >> 32) as u32;
			}
			t8 = regs4(t12);
		} else {
			let t16 = splat64(0u64);
			t8 = icc0936314fd6ce59(l, lid0, t0, t16, 0u32, x3, t7);
		}
		x3 = bsl_w(t0, t8, x3);
		let t17 = t0 & live;
		let t18 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t19 = splat64(0u64);
	let t20 = splat64(24301u64);
	x3 = icc0936314fd6ce59(l, lid0, live, t19, 0u32, x3, t20);
	let t21 = iota(x0i);
	let t22 = ix_on(live, t21);
	let t23 = ld_u64(x0b as *const u8, t22, 80);
	x5 = i225409e879c226f2(l, lid0, live, t23);
	let t24 = addrs_w(x5, live);
	let t25 = ix_on(live, t21);
	let t26 = ld_u64(x0b as *const u8, t25, 80);
	let t27 = t26 + splat64(632u64);
	x6 = lda_u32(t27, live);
	let t28: R<2> = lo(x3);
	x7 = t28 & x6;
	let mut t29 = live;
	loop {
		let t30 = splat(if true { u32::MAX } else { 0 });
		t29 = t29 & t30;
		if !any(&t29) { break; }
		let t31: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x7[r])));
		let t32: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x7[r])));
		let t33 = cat_w(t31, t32);
		let t34 = x5 + t33;
		let t35: R<2>;
		let t36 = bits(&t29);
		if t36.count_ones() <= 2 {
			let t37 = words4(t34);
			let mut t38 = [0u32; 8];
			let mut t39 = t36;
			while t39 != 0 {
				let j = t39.trailing_zeros() as usize;
				t39 &= t39 - 1;
				let t40 = icb00ca30815f117c(l, lid0, splat(u32::MAX), ((t37[8 + j] as u64) << 32 | t37[j] as u64) as u64 as usize as *const u8);
				t38[j] = t40;
			}
			t35 = regs2(t38);
		} else {
			t35 = ib6e985dd9d3ad122(l, lid0, t29, t34);
		}
		x8 = t35;
		let t41 = Z2;
		let t42 = ceq_r(x8, t41);
		let t43 = t29 & t42;
		{
			let t44 = splat(0i32 as u32);
			res = bsl_r(t43, t44, res);
			live = live & !t43;
		}
		let t45 = t29 & live;
		if any(&t45) {
			x9 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			x10 = 0u32;
			let mut t46 = t45;
			loop {
				let t47 = iota(x1i);
				let t48 = ix_on(t46, t47);
				let t49 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t48, 200);
				let t50 = splat(x10);
				let t51 = clt_r(t50, t49);
				let t52 = t51 & x9;
				t46 = t46 & t52;
				if !any(&t46) { break; }
				let t53 = ix_on(t46, t21);
				let t54 = ld_u64(x0b as *const u8, t53, 80);
				let t55 = splat(1u32);
				let t56 = x8 - t55;
				let t57: R<4>;
				let t58 = bits(&t46);
				if t58.count_ones() <= 2 {
					let t59 = words4(t54);
					let t60 = words2(t56);
					let mut t61 = [0u32; 16];
					let mut t62 = t58;
					while t62 != 0 {
						let j = t62.trailing_zeros() as usize;
						t62 &= t62 - 1;
						let t63 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t59[8 + j] as u64) << 32 | t59[j] as u64) as usize as *const u8, t60[j], x10);
						let t64: u64 = t63 as u64;
						t61[j] = t64 as u32;
						t61[8 + j] = (t64 >> 32) as u32;
					}
					t57 = regs4(t61);
				} else {
					let t65 = splat(x10);
					t57 = i1c5ec8f209decd30(l, lid0, t46, t54, t56, t65);
				}
				let t66 = splat(x10);
				let t67 = i12dd8b8c50acfd93(l, lid0, t46, x1b, x1i, x2, t66);
				let t68 = eq64(t57, t67);
				x9 = bsl_r(t46, t68, x9);
				let t69 = t46 & live;
				let t70 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			let t71 = t45 & x9;
			if any(&t71) {
				let t72 = ix_on(t71, t21);
				let t73 = ld_u64(x0b as *const u8, t72, 80);
				let t74: R<2>;
				let t75 = bits(&t71);
				if t75.count_ones() <= 2 {
					let t76 = words4(t73);
					let t77 = words2(x7);
					let mut t78 = [0u32; 8];
					let mut t79 = t75;
					while t79 != 0 {
						let j = t79.trailing_zeros() as usize;
						t79 &= t79 - 1;
						let t80 = i324276ec227befc0(l, lid0, splat(u32::MAX), ((t76[8 + j] as u64) << 32 | t76[j] as u64) as usize as *const u8, t77[j]);
						t78[j] = t80 as u32;
					}
					t74 = regs2(t78);
				} else {
					t74 = i52b2d9e8950f5c65(l, lid0, t71, t73, x7);
				}
				res = bsl_r(t71, t74, res);
				live = live & !t71;
			}
		}
		let t81 = t29 & live;
		let t82 = splat(1u32);
		let t83 = x7 + t82;
		x7 = t83 & x6;
		t29 = t29 & live;
	}
	res
}

