//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wv_xwalk`.
pub(super) unsafe fn ib3e024630b99b339(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: bool, x3: R<4>, x4: R<2>) -> R<2> {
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
				t47 = i48d43dbb69230dc9(l, lid0, t21, x0b, x0i, x5, t24, t46);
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
				t57 = ie9baf31e616dde32(l, lid0, t21, t56, x0b.wrapping_add(40u64 as usize), x0i, x5);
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
					let t71 = i1bd663e7a504ec17(l, lid0, t69, x0b, x0i, x1, x8, x2, x3, x4, t6);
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
								let t107 = ie0e8bdcf9f4bc5c1(l, lid0, splat(u32::MAX), ((t103[8 + j] as u64) << 32 | t103[j] as u64) as usize as *const u8, t104[j]);
								t105[j] = vgetq_lane_u32::<0>(t107[0]);
							}
							t101 = regs2(t105);
						} else {
							t101 = iea812f8f4555f470(l, lid0, t97, t100, x10);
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
						t110 = ie9baf31e616dde32(l, lid0, t95, t109, x0b.wrapping_add(40u64 as usize), x0i, x5);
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
					let t149 = ibde199aecf36e599(l, lid0, t95, x0b, x0i, x1, x5, x7);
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
						i948860d3b4f4ce9e(l, lid0, t95, x0b, x0i, x14.as_mut_ptr() as *const u8, 0u32, x5, x12);
					}
					x15 = i2a4fc91557d96312(l, lid0, t95, x14.as_mut_ptr() as *const u8, 0u32);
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
								let t166 = i0f379aecdfbc43ea(l, lid0, t162, t165, x10, x15);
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
							let t170 = ida2c27df70f45313(l, lid0, t169, x0b, x0i, x1, x5, x7, x15);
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
									let t181 = i3c322a506700d53f(l, lid0, t175, t178, t180, x0b.wrapping_add(40u64 as usize), x0i, x5, x12, x7, x15, x13);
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
										t185 = i855e1c2692ab0c5d(l, lid0, t184, x0b, x0i, x1, x15, t195, x3, x4, x6);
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
						let t197 = i2a4fc91557d96312(l, lid0, t196, x14.as_mut_ptr() as *const u8, 0u32);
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
							let t203 = i1bd663e7a504ec17(l, lid0, t201, x0b, x0i, x1, x12, x2, x3, x4, x6);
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
				t206 = i130e910f3455505f(l, lid0, live, t205, x0b.wrapping_add(40u64 as usize), x0i, x5);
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
					t223 = i2991c2a56ebf0ad7(l, lid0, t215, x0b.wrapping_add(40u64 as usize), x0i, x16);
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
						t235 = ifdd55757cc152651(l, lid0, t232, t234, x0b.wrapping_add(40u64 as usize), x0i, x16);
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
							t250 = ifbde9d973cc876c7(l, lid0, t245, t249);
						}
						i2d4adda9c378ce6a(l, lid0, t245, t250, 1u32);
						let t257 = ie57757e0a277fc8a(l, lid0, t245, x0b, x0i, x1, x19, x20);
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
								t268 = i855e1c2692ab0c5d(l, lid0, t260, x0b, x0i, x1, x20, t261, x3, x4, x6);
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
					t282 = i90d87ce1e8e7be76(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i);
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
							let t316 = ie0e8bdcf9f4bc5c1(l, lid0, splat(u32::MAX), ((t312[8 + j] as u64) << 32 | t312[j] as u64) as usize as *const u8, t313[j]);
							t314[j] = vgetq_lane_u32::<0>(t316[0]);
						}
						t310 = regs2(t314);
					} else {
						t310 = iea812f8f4555f470(l, lid0, live, t309, x21);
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
							let t335 = id2a254000957c756(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)));
							t333[j] = vgetq_lane_u32::<0>(t335[0]);
						}
						t331 = regs2(t333);
					} else {
						t331 = if526cf4d52412cb4(l, lid0, live, x0b, x0i);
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
						t336 = ia6da3352f0397de0(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, x24, x25);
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
						t345 = ia6da3352f0397de0(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, t344, x25);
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
							x29 = i2a4fc91557d96312(l, lid0, t359, x28.as_mut_ptr() as *const u8, 0u32);
							let mut t364 = t359;
							loop {
								let t365 = cne_r(x29, t7);
								t364 = t364 & t365;
								if !any(&t364) { break; }
								let mut t366 = Z2;
								let t367 = ida2c27df70f45313(l, lid0, t364, x0b, x0i, x1, x5, x21, x29);
								let t368 = !t367;
								let t369 = t364 & !t368;
								let mut t370: R<2> = t368;
								if any(&t369) {
									let t371 = ied04f71f6f6b3f29(l, lid0, t369, x0b, x0i, x1, x5, x29, -1i32);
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
										t376 = i855e1c2692ab0c5d(l, lid0, t374, x0b, x0i, x1, x29, t375, x3, x4, x6);
									}
									x6 = bsl_r(t374, t376, x6);
									if x2 {
										res = bsl_r(t374, x6, res);
										live = live & !t374;
									}
								}
								let t387 = t364 & live;
								let t388 = i2a4fc91557d96312(l, lid0, t387, x28.as_mut_ptr() as *const u8, 0u32);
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
							t392 = ifbde9d973cc876c7(l, lid0, live, t391);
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
									let t411 = ie0e8bdcf9f4bc5c1(l, lid0, splat(u32::MAX), ((t407[8 + j] as u64) << 32 | t407[j] as u64) as usize as *const u8, t408[j]);
									t409[j] = vgetq_lane_u32::<0>(t411[0]);
								}
								t405 = regs2(t409);
							} else {
								t405 = iea812f8f4555f470(l, lid0, t401, t404, x22);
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
							i2d4adda9c378ce6a(l, lid0, t412, x30, 1u32);
							let t415 = ix_on(t412, t0);
							let t416 = ld_u64(x0b as *const u8, t415, 120);
							let t417 = i0f379aecdfbc43ea(l, lid0, t412, t416, x22, x31);
							let t418 = !t417;
							let t419 = t412 & !t418;
							let mut t420: R<2> = t418;
							if any(&t419) {
								let t421 = ida2c27df70f45313(l, lid0, t419, x0b, x0i, x1, x5, x22, x31);
								let t422 = !t421;
								t420 = bsl_r(t419, t422, t420);
							}
							let t423 = t412 & !t420;
							let mut t424: R<2> = t420;
							if any(&t423) {
								let t425 = ied04f71f6f6b3f29(l, lid0, t423, x0b, x0i, x1, x5, x31, 1i32);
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
									t429 = i855e1c2692ab0c5d(l, lid0, t428, x0b, x0i, x1, x31, x24, x3, x4, x6);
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
									let t452 = ic82fd22c545d7b01(l, lid0, t446, t451, x33);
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
										let t463 = ic82fd22c545d7b01(l, lid0, t458, t462, x33);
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
											i2d4adda9c378ce6a(l, lid0, t470, x30, 1u32);
											let t474 = ix_on(t470, t0);
											let t475 = ld_u64(x0b as *const u8, t474, 120);
											let t476 = splat(x35);
											x37 = i0b241a2aa2e75059(l, lid0, t470, t475, t463.as_ptr() as *const u8, 0u32, t476);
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
												let t487 = i0f379aecdfbc43ea(l, lid0, t480, t483, t486, x37);
												let t488 = !t487;
												t481 = bsl_r(t480, t488, t481);
											}
											let t489 = t470 & !t481;
											let mut t490: R<2> = t481;
											if any(&t489) {
												let t491 = ida2c27df70f45313(l, lid0, t489, x0b, x0i, x1, x5, x21, x37);
												let t492 = !t491;
												t490 = bsl_r(t489, t492, t490);
											}
											let t493 = t470 & !t490;
											let mut t494: R<2> = t490;
											if any(&t493) {
												let t495 = ied04f71f6f6b3f29(l, lid0, t493, x0b, x0i, x1, x5, x37, -1i32);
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
													t500 = i855e1c2692ab0c5d(l, lid0, t498, x0b, x0i, x1, x37, t499, x3, x4, x6);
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
										i2d4adda9c378ce6a(l, lid0, t519, x30, 1u32);
										let t523 = ix_on(t519, t0);
										let t524 = ld_u64(x0b as *const u8, t523, 120);
										let t525 = splat(x38);
										let t526 = i0f379aecdfbc43ea(l, lid0, t519, t524, x21, t525);
										let t527 = !t526;
										let t528 = t519 & !t527;
										let mut t529: R<2> = t527;
										if any(&t528) {
											let t530 = ix_on(t528, t0);
											let t531 = ld_u64(x0b as *const u8, t530, 120);
											let t532 = splat(x38);
											let t533 = i0f379aecdfbc43ea(l, lid0, t528, t531, x22, t532);
											t529 = bsl_r(t528, t533, t529);
										}
										let t534 = t519 & !t529;
										let mut t535: R<2> = t529;
										if any(&t534) {
											let t536 = splat(x38);
											let t537 = ida2c27df70f45313(l, lid0, t534, x0b, x0i, x1, x5, x21, t536);
											let t538 = !t537;
											t535 = bsl_r(t534, t538, t535);
										}
										let t539 = t519 & !t535;
										let mut t540: R<2> = t535;
										if any(&t539) {
											let t541 = splat(x38);
											let t542 = ied04f71f6f6b3f29(l, lid0, t539, x0b, x0i, x1, x5, t541, -1i32);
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
												t547 = i855e1c2692ab0c5d(l, lid0, t545, x0b, x0i, x1, t557, t546, x3, x4, x6);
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

/// `wv_group_work`.
pub(super) unsafe fn ib3e35010ced9fbd7(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: R<4>, x3: *const u8, x4: *const u8, x5: u32, x6: R<2>) -> R<2> {
	let [mut x7, mut x8, mut x9] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(x1 as usize as u64);
	let t1 = i57573a10148c7564(l, lid0, live, t0, x6);
	let t2 = splat(2u32);
	let t3 = cne_r(t1, t2);
	let t4 = live & !t3;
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
				let t10 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x4, x5.wrapping_add(j as u32), 0u32);
				t8[j] = t10;
			}
			t6 = regs2(t8);
		} else {
			let t11 = splat64(x4 as usize as u64);
			let t12 = iota(x5);
			let t13 = Z2;
			t6 = i3440cf059c1b5924(l, lid0, t4, t11, t12, t13);
		}
		let t14 = ix_on(t4, t6);
		let t15 = ld_u32(x4 as *const u8, t14, 1);
		let t16: R<2>;
		let t17 = bits(&t4);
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
			t16 = i5ea6efd146c1e7fe(l, lid0, t4, x1, t15);
		}
		let t22 = Z2;
		let t23 = ceq_r(t16, t22);
		t5 = bsl_r(t4, t23, t5);
	}
	let t24 = live & t5;
	{
		let t25 = Z2;
		res = bsl_r(t24, t25, res);
		live = live & !t24;
	}
	if any(&live) {
		let t26 = Z2;
		x7 = t26;
		x8 = t26;
		let t27 = iota(x5);
		let t28 = ic62722e6e7455203(l, lid0, live, arg0, x1, x2, x4, t27, x3);
		let t29 = t28.as_ptr() as *const u8;
		x9 = i1f1296b0564f0641(l, lid0, live, t29, 0u32, x6, &mut x7, &mut x8);
		let t30 = splat(4294967295u32);
		let t31 = cne_r(x9, t30);
		let mut t32 = Z2;
		let t33 = live & t31;
		let t34 = live & !t31;
		{
			t32 = bsl_r(t33, x7, t32);
		}
		{
			t32 = bsl_r(t34, t26, t32);
		}
		let t35 = x8 + t32;
		res = bsl_r(live, t35, res);
		live = live & !live;
	}
	res
}

/// `delta_sort_items`.
pub(super) unsafe fn ib3fd310d2b406559(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(x1 as u64);
	let t1 = lda_u32(t0, live);
	let t2 = clt_r(t1, x2);
	let mut t3 = Z2;
	let t4 = live & t2;
	let t5 = live & !t2;
	{
		t3 = bsl_r(t4, x2, t3);
	}
	{
		let t6 = Z2;
		t3 = bsl_r(t5, t6, t3);
	}
	res = t3;
	return res;
}

/// `sha_rotr`.
#[inline]
pub(super) unsafe fn ib41799186c05285a(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((x1 & 31) as i32)))));
	let t1: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vdupq_n_s32((32u32.wrapping_sub(x1) & 31) as i32))));
	res = t0 | t1;
	return res;
}

/// `wv_known`.
pub(super) unsafe fn ib45829c242896b34(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> bool {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add((x1 as u64) as usize) as *const u32).read_unaligned();
	let mut t0: bool = x2 == 2u32;
	if !t0 {
		t0 = x2 == 4u32;
	}
	let mut t1: bool = t0;
	if !t1 {
		t1 = x2 == 5u32;
	}
	res = t1;
	return res;
}

/// `enc_sizes`.
pub(super) unsafe fn ib4940f469f105292(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> [u8; 248] {
    let a0: u32 = (x0.wrapping_add(84usize) as *const u32).read_unaligned();
    let a1: i64 = (x0 as *const i64).read_unaligned();
    let a2: i64 = (x0.wrapping_add(8usize) as *const i64).read_unaligned();
    let a3: u64 = (x0.wrapping_add(40usize) as *const u64).read_unaligned();
    let a4: i64 = (x0.wrapping_add(40usize).wrapping_add(8usize) as *const i64).read_unaligned();
    let a5: u32 = (x0.wrapping_add(80usize) as *const u32).read_unaligned();
    let a6: i64 = (x0.wrapping_add(16usize) as *const i64).read_unaligned();
    let a7: u64 = (x0.wrapping_add(72usize) as *const u64).read_unaligned();
	let mut x2 = [0u8; 248];
	let mut x3: u32 = 0;
	let mut x5: bool = false;
	let mut x6: u32 = 0;
	let mut x7: u64 = 0;
	let mut x4_0: u64 = 0;
	let mut x4_8: i64 = 0;
	let mut live = k;
	let mut res: [u8; 248] = [0u8; 248];
	if !any(&live) { return res; }
	if any(&live) { core::ptr::copy(x0, (x2.as_mut_ptr() as *const u8) as *mut u8, 88); }
	let mut t0: bool = a0 == 0u32;
	if !t0 {
		t0 = a1 == a2;
	}
	((x2.as_mut_ptr() as *const u8).wrapping_add(88usize) as *mut bool).write_unaligned(t0);
	let t1: i64;
	if ((a0) == (0u32)) {
		t1 = 0i64;
	} else {
		t1 = a1;
	}
	let t2 = i1c37e5db077bc1a4(l, lid0, live, a0, t1);
	if any(&live) { core::ptr::copy(t2.as_ptr(), (x2.as_mut_ptr() as *const u8).wrapping_add(96usize) as *mut u8, 64); }
	if ((x2.as_mut_ptr() as *const u8).wrapping_add(88usize) as *const bool).read_unaligned() {
		res = ((x2.as_mut_ptr() as *const u8) as *const [u8; 248]).read_unaligned();
		return res;
	}
	x3 = a0;
	let t3 = i15aca34bda10e412(l, lid0, live, x0.wrapping_add(56usize), x0.wrapping_add(40usize));
	x4_0 = (t3.as_ptr() as *const u64).read_unaligned();
	x4_8 = (t3.as_ptr().wrapping_add(8) as *const i64).read_unaligned();
	x5 = (a3 as i64).wrapping_shr(63i64 as u32) == a4;
	((x2.as_mut_ptr() as *const u8).wrapping_add(232usize) as *mut u64).write_unaligned(!0u64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(176usize) as *mut u32).write_unaligned(64u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(184usize) as *mut i64).write_unaligned(0i64);
	let mut t4: bool = x4_8 == 0i64;
	if t4 {
		t4 = x5;
	}
	if t4 {
		let t5 = i5dff316fc1db7073(l, lid0, live, x4_0);
		((x2.as_mut_ptr() as *const u8).wrapping_add(176usize) as *mut u32).write_unaligned(t5);
		let t6 = ic5274842bcb4f6c2(l, lid0, live, x3 as u64, ((x2.as_mut_ptr() as *const u8).wrapping_add(176usize) as *const u32).read_unaligned());
		((x2.as_mut_ptr() as *const u8).wrapping_add(232usize) as *mut u64).write_unaligned(t6);
		((x2.as_mut_ptr() as *const u8).wrapping_add(184usize) as *mut i64).write_unaligned(a3 as i64);
	}
	let t7 = i5dff316fc1db7073(l, lid0, live, (a2 as u64).wrapping_sub(a1 as u64));
	((x2.as_mut_ptr() as *const u8).wrapping_add(160usize) as *mut u32).write_unaligned(t7);
	let t8 = ic5274842bcb4f6c2(l, lid0, live, x3 as u64, ((x2.as_mut_ptr() as *const u8).wrapping_add(160usize) as *const u32).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(192usize) as *mut u64).write_unaligned(t8);
	let t9 = i5dff316fc1db7073(l, lid0, live, x3 as u64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(164usize) as *mut u32).write_unaligned(t9);
	let t10: u64;
	if ((a5) > (x1)) {
		t10 = (!0u64).checked_div(4u64).unwrap_or(0);
	} else {
		t10 = ic5274842bcb4f6c2(l, lid0, live, a5 as u64, ((x2.as_mut_ptr() as *const u8).wrapping_add(160usize) as *const u32).read_unaligned());
	}
	((x2.as_mut_ptr() as *const u8).wrapping_add(200usize) as *mut u64).write_unaligned(t10);
	let t11: u64;
	if ((a5) > (x1)) {
		t11 = (!0u64).checked_div(4u64).unwrap_or(0);
	} else {
		t11 = ic5274842bcb4f6c2(l, lid0, live, a5 as u64, ((x2.as_mut_ptr() as *const u8).wrapping_add(164usize) as *const u32).read_unaligned());
	}
	((x2.as_mut_ptr() as *const u8).wrapping_add(208usize) as *mut u64).write_unaligned(t11);
	x6 = x3.wrapping_add(128u32).wrapping_sub(1u32).wrapping_shr(7u32 as u32);
	let t12 = i5dff316fc1db7073(l, lid0, live, (a6 as u64).wrapping_sub(a1 as u64));
	((x2.as_mut_ptr() as *const u8).wrapping_add(168usize) as *mut u32).write_unaligned(t12);
	let t13 = i5dff316fc1db7073(l, lid0, live, a7);
	((x2.as_mut_ptr() as *const u8).wrapping_add(172usize) as *mut u32).write_unaligned(7u32.wrapping_add(t13));
	((x2.as_mut_ptr() as *const u8).wrapping_add(216usize) as *mut u64).write_unaligned(a7.checked_div(64u64).unwrap_or(0).wrapping_add(2u64));
	let t14 = ic5274842bcb4f6c2(l, lid0, live, x6 as u64, ((x2.as_mut_ptr() as *const u8).wrapping_add(168usize) as *const u32).read_unaligned());
	let t15 = ic5274842bcb4f6c2(l, lid0, live, x6 as u64, ((x2.as_mut_ptr() as *const u8).wrapping_add(172usize) as *const u32).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(224usize) as *mut u64).write_unaligned(t14.wrapping_add(t15));
	x7 = ((x2.as_mut_ptr() as *const u8).wrapping_add(192usize) as *const u64).read_unaligned();
	let t16: u64;
	if (((((x2.as_mut_ptr() as *const u8).wrapping_add(200usize) as *const u64).read_unaligned()).wrapping_add(((x2.as_mut_ptr() as *const u8).wrapping_add(208usize) as *const u64).read_unaligned())) < (x7)) {
		t16 = ((x2.as_mut_ptr() as *const u8).wrapping_add(200usize) as *const u64).read_unaligned().wrapping_add(((x2.as_mut_ptr() as *const u8).wrapping_add(208usize) as *const u64).read_unaligned());
	} else {
		t16 = x7;
	}
	x7 = t16;
	let t17: u64;
	if ((((x2.as_mut_ptr() as *const u8).wrapping_add(232usize) as *const u64).read_unaligned()) < (x7)) {
		t17 = ((x2.as_mut_ptr() as *const u8).wrapping_add(232usize) as *const u64).read_unaligned();
	} else {
		t17 = x7;
	}
	x7 = t17;
	let t18: u64;
	if (((((x2.as_mut_ptr() as *const u8).wrapping_add(216usize) as *const u64).read_unaligned()).wrapping_add(((x2.as_mut_ptr() as *const u8).wrapping_add(224usize) as *const u64).read_unaligned())) < (x7)) {
		t18 = ((x2.as_mut_ptr() as *const u8).wrapping_add(216usize) as *const u64).read_unaligned().wrapping_add(((x2.as_mut_ptr() as *const u8).wrapping_add(224usize) as *const u64).read_unaligned());
	} else {
		t18 = x7;
	}
	x7 = t18;
	((x2.as_mut_ptr() as *const u8).wrapping_add(240usize) as *mut u64).write_unaligned(x7);
	res = ((x2.as_mut_ptr() as *const u8) as *const [u8; 248]).read_unaligned();
	return res;
}

/// `sk_label_slot`.
pub(super) unsafe fn ib503665eccab7b14(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>) -> R<2> {
	let mut x2: u32 = 0;
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x2 = ((x0.wrapping_add(48usize) as *const u64).read_unaligned() as u32).wrapping_sub(1u32);
	let t0 = ia759442367c80db3(l, lid0, live, x1);
	let t1: R<2> = lo(t0);
	let t2 = splat(x2);
	x3 = t1 & t2;
	let mut t3 = live;
	loop {
		let t4 = bits(&t3);
		if t4.count_ones() <= 2 {
			let mut t5 = t4;
			while t5 != 0 {
				let j = t5.trailing_zeros() as usize;
				t5 &= t5 - 1;
				let t6 = words4(x1);
				let mut x1_j: i64 = ((t6[8 + j] as u64) << 32 | t6[j] as u64) as i64;
				let t7 = words2(x3);
				let mut x3_j: u32 = t7[j];
				loop {
					let mut t8: bool = (x0.wrapping_add(18768usize).wrapping_add((x3_j as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() != (-1i64);
					if t8 {
						t8 = (x0.wrapping_add(18768usize).wrapping_add((x3_j as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() != x1_j;
					}
					if !t8 { break; }
					x3_j = x3_j.wrapping_add(1u32) & x2;
				}
				let mut t9 = words2(x3);
				t9[j] = x3_j as u32;
				x3 = regs2(t9);
			}
			break;
		}
		let t10 = ix_on(t3, x3);
		let t11 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t10, 16);
		let t12 = ne64(t11, splat64((-1i64) as u64));
		let t13 = t3 & t12;
		let mut t14: R<2> = t12;
		if any(&t13) {
			let t15 = ix_on(t13, x3);
			let t16 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t15, 16);
			let t17 = ne64(t16, x1);
			t14 = bsl_r(t13, t17, t14);
		}
		t3 = t3 & t14;
		if !any(&t3) { break; }
		let t18 = splat(1u32);
		let t19 = x3 + t18;
		let t20 = splat(x2);
		let t21 = t19 & t20;
		x3 = bsl_r(t3, t21, x3);
	}
	res = x3;
	return res;
}

/// `enc_field_bits`.
pub(super) unsafe fn ib55ed740cc84e7d3(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<4>, x3: R<2>) -> R<4> {
	let mut x4 = Z4;
	let mut live = k;
	let mut res = Z4;
	let t0: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<6>(x3[r])));
	let t1: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<26>(x3[r])));
	x4 = cat_w(t0, t1);
	let t2 = x4 + splat64(64u64);
	let t3 = ge64(x0, t2);
	let t4: R<2> = lo(x1);
	let t5 = x0 + cat_w(t4, Z2);
	let t6 = ge64(x4, t5);
	let t7 = t3 | t6;
	let t8 = live & t7;
	{
		let t9 = splat64(0u64);
		res = bsl_w(t8, t9, res);
		live = live & !t8;
	}
	if any(&live) {
		let t10 = ge64(x0, x4);
		let mut t11 = Z4;
		let t12 = live & t10;
		let t13 = live & !t10;
		{
			let t14 = x0 - x4;
			let t15: R<2> = lo(t14);
			let t16: R<2> = lo(t15);
			let t17 = shlv64(x2, t16);
			t11 = bsl_w(t12, t17, t11);
		}
		{
			let t18 = x4 - x0;
			let t19: R<2> = lo(t18);
			let t20: R<2> = lo(t19);
			let t21 = shrv64(x2, t20);
			t11 = bsl_w(t13, t21, t11);
		}
		res = bsl_w(live, t11, res);
		live = live & !live;
	}
	res
}

/// `clif_f16_columns`.
#[inline]
pub(super) unsafe fn ib57f0828891081c7(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = ie952ef4b7529861b(l, lid0, live, x0, x1, 20u32.wrapping_add(4u32.wrapping_mul(x2)));
	return res;
}

/// `order_passes_inner`.
pub(super) unsafe fn ib5fcba6deeec45a2(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: *const u8 = core::ptr::null();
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
		let t11 = i8ad9f81663debd9f(l, lid0, live, arg0, arg1, arg2);
		x12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t12 = i8bdebdaeceff3e6f(l, lid0, live, t11.as_ptr());
		let t13 = ic4e8741f44147df2(l, lid0, live, t11.as_ptr());
		icfd54ded0cd01f50(l, lid0, live, t11.as_ptr(), x12, (t11.as_ptr().wrapping_add(128usize) as *const u32).read_unaligned(), x12, t12, t13, (t11.as_ptr().wrapping_add(108usize) as *const u32).read_unaligned(), x10);
	}
}

/// `fx_capped`.
pub(super) unsafe fn ib6294ed1fdc3a1aa(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> bool {
    let a0: u32 = (x0.wrapping_add(52usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let mut t0: bool = a0 == 4u32;
	if t0 {
		t0 = a1 == 1u32;
	}
	res = t0;
	return res;
}

/// `merge_pscan_items_n`.
pub(super) unsafe fn ib63be0e191b3096d(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x6_44: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = idd32b09375fe1f49(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	x6_44 = (t0.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, x6_44);
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		t4 = 1u32;
	}
	res = t4;
	return res;
}

/// `seq_b`.
pub(super) unsafe fn ib6441c6d05f1949b(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> [u8; 32] {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(68usize) as *const u32).read_unaligned();
	let mut x3_0: u32 = 0;
	let mut x3_4: u32 = 0;
	let mut x3_8: u32 = 0;
	let mut x3_12: u32 = 0;
	let mut x3_16: u32 = 0;
	let mut x3_20: u32 = 0;
	let mut x3_24: u32 = 0;
	let mut x3_28: u32 = 0;
	let mut live = k;
	let mut res: [u8; 32] = [0u8; 32];
	if !any(&live) { return res; }
	let t0: u32;
	if ((x2) == (0u32)) {
		t0 = 3u32;
	} else {
		t0 = 4u32;
	}
	x3_0 = t0;
	x3_4 = x1;
	x3_8 = x2;
	x3_12 = x1;
	x3_16 = 0u32;
	let t1 = ic93a6a85e86a1c42(l, lid0, live, x0, a1.wrapping_add(x1), 0u32, 0u32);
	x3_20 = (a0.wrapping_add((t1.wrapping_add(56u32) as u64) as usize) as *const u32).read_unaligned().wrapping_add(x2);
	x3_24 = ifd164391b4825da7(l, lid0, live, x0, x1, x2, 0u32);
	x3_28 = 64u32;
	let mut t2 = [0u8; 32];
	(t2.as_mut_ptr().add(0) as *mut u32).write_unaligned(x3_0);
	(t2.as_mut_ptr().add(4) as *mut u32).write_unaligned(x3_4);
	(t2.as_mut_ptr().add(8) as *mut u32).write_unaligned(x3_8);
	(t2.as_mut_ptr().add(12) as *mut u32).write_unaligned(x3_12);
	(t2.as_mut_ptr().add(16) as *mut u32).write_unaligned(x3_16);
	(t2.as_mut_ptr().add(20) as *mut u32).write_unaligned(x3_20);
	(t2.as_mut_ptr().add(24) as *mut u32).write_unaligned(x3_24);
	(t2.as_mut_ptr().add(28) as *mut u32).write_unaligned(x3_28);
	res = (t2.as_ptr() as *const [u8; 32]).read_unaligned();
	return res;
}

/// `src_item`.
pub(super) unsafe fn ib67278992e9e542b(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, mut x1: R<2>, x2: &mut R<2>, x3: &mut R<2>) -> [[u8; 80]; 8] {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(32usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(36usize) as *const u32).read_unaligned();
	let mut x4 = [[0u8; 80]; 8];
	let mut x5: u32 = 0;
	let [mut x6, mut x7] = [Z2; 2];
	let mut live = k;
	let mut res: [[u8; 80]; 8] = [[0u8; 80]; 8];
	if !any(&live) { return res; }
	let t0 = i0c25d7190dd22c24(l, lid0, live, a0, a1);
	let t1 = words2(live);
	for j in 0..8 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 80); } }
	x5 = 0u32;
	let mut t2 = live;
	loop {
		let t3 = splat(if true { u32::MAX } else { 0 });
		t2 = t2 & t3;
		if !any(&t2) { break; }
		let t4 = iota(0u32);
		let t5 = ix_on(t2, t4);
		let t6 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t5, 80);
		let t7 = ix_on(t2, t4);
		let t8 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t7, 80);
		x6 = t6 - t8;
		let t9: R<2>;
		let t10 = bits(&t2);
		if t10.count_ones() <= 2 {
			let mut t11 = [0u32; 8];
			let mut t12 = t10;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
				let t14 = i90ec3571dd8c45c9(l, lid0, splat(u32::MAX), t13);
				t11[j] = t14;
			}
			t9 = regs2(t11);
		} else {
			t9 = i20da1b892bfed53a(l, lid0, t2, x4.as_mut_ptr() as *const u8, 0u32);
		}
		x7 = t9;
		let t15 = x6 + x7;
		let t16 = clt_r(x1, t15);
		let t17 = t2 & !t16;
		let mut t18: R<2> = t16;
		if any(&t17) {
			let t19 = splat(if x5.wrapping_add(1u32) == a2 { u32::MAX } else { 0 });
			t18 = bsl_r(t17, t19, t18);
		}
		let t20 = t2 & t18;
		if any(&t20) {
			let t21 = cge_r(x1, x6);
			(*x3) = bsl_r(t20, t21, *x3);
			let mut t22 = Z2;
			let t23 = t20 & (*x3);
			let t24 = t20 & !(*x3);
			if any(&t23) {
				let t25 = ix_on(t23, t4);
				let t26 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t25, 80);
				let t27 = ix_on(t23, t4);
				let t28 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t27, 80);
				let t29: R<2>;
				let t30 = bits(&t23);
				if t30.count_ones() <= 2 {
					let t31 = words4(t28);
					let mut t32 = [0u32; 8];
					let mut t33 = t30;
					while t33 != 0 {
						let j = t33.trailing_zeros() as usize;
						t33 &= t33 - 1;
						let t34 = i155e2e3d3c310fd2(l, lid0, splat(u32::MAX), ((t31[8 + j] as u64) << 32 | t31[j] as u64) as usize as *const u8);
						t32[j] = t34;
					}
					t29 = regs2(t32);
				} else {
					t29 = ied1a1717c6a5b3c8(l, lid0, t23, t28);
				}
				let t35 = t29 + x1;
				let t36 = t35 - x6;
				let t37: R<4>;
				let t38 = bits(&t23);
				if t38.count_ones() <= 2 {
					let t39 = words4(t26);
					let t40 = words2(t36);
					let mut t41 = [0u32; 16];
					let mut t42 = t38;
					while t42 != 0 {
						let j = t42.trailing_zeros() as usize;
						t42 &= t42 - 1;
						let t43 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), ((t39[8 + j] as u64) << 32 | t39[j] as u64) as usize as *const u8, t40[j], 1u32);
						t41[j] = vgetq_lane_u32::<0>(t43[0]);
						t41[8 + j] = vgetq_lane_u32::<0>(t43[2]);
					}
					t37 = regs4(t41);
				} else {
					let t44 = splat(1u32);
					t37 = iafb2cfadabd7f763(l, lid0, t23, t26, t36, t44);
				}
				let t45: R<2> = lo(t37);
				t22 = bsl_r(t23, t45, t22);
			}
			if any(&t24) {
				let t46 = ix_on(t24, t4);
				let t47 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t46, 80);
				let t48 = t47 + x1;
				t22 = bsl_r(t24, t48, t22);
			}
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(t20, t22, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
			let t49 = words2(t20);
			for j in 0..8 { if t49[j] != 0 { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
			live = live & !t20;
		}
		let t50 = t2 & live;
		if any(&t50) {
			let t51 = x6 + x7;
			x1 = x1 - t51;
			let t52 = ix_on(t50, t4);
			let t53 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t52, 80);
			let t54 = splat64(a0 as usize as u64);
			let t55 = ic82fd22c545d7b01(l, lid0, t50, t54, t53);
			let t56 = words2(t50);
			for j in 0..8 { if t56[j] != 0 { core::ptr::copy(((t55.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 80); } }
		}
		let t57 = t2 & live;
		let t58 = x5;
		x5 = x5.wrapping_add(1u32);
		t2 = t2 & live;
	}
	res
}

/// `src_get`.
pub(super) unsafe fn ib6b49e75726bf684(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<4> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z2; 2];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 192);
	let t3 = ne64(t2, splat64(0u64));
	let t4 = live & t3;
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t5, 192);
		let t7: R<4>;
		let t8 = bits(&t4);
		if t8.count_ones() <= 2 {
			let t9 = words4(t6);
			let t10 = words2(x1);
			let t11 = words2(x2);
			let mut t12 = [0u32; 16];
			let mut t13 = t8;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j], t11[j]);
				let t15: u64 = t14 as u64;
				t12[j] = t15 as u32;
				t12[8 + j] = (t15 >> 32) as u32;
			}
			t7 = regs4(t12);
		} else {
			t7 = i1c5ec8f209decd30(l, lid0, t4, t6, x1, x2);
		}
		res = bsl_w(t4, t7, res);
		live = live & !t4;
	}
	if any(&live) {
		let t16 = ifaa5b667fd283aa0(l, lid0, live, x0b, x0i, x1, &mut x3, &mut x4);
		let mut t17 = Z4;
		let t18 = live & x4;
		let t19 = live & !x4;
		if any(&t18) {
			let t20 = ix_on(t18, t0);
			let t21 = ld_u64(x0b as *const u8, t20, 192);
			let t22 = ix_on(t18, t0);
			let t23 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t22, 192);
			let t24 = i6fd4fd02b9903dc0(l, lid0, t18, t21, t23, x3, x2);
			t17 = bsl_w(t18, t24, t17);
		}
		if any(&t19) {
			let t25 = id32b86ce211559fa(l, lid0, t19, t16.as_ptr() as *const u8, 0u32, x3, x2);
			t17 = bsl_w(t19, t25, t17);
		}
		res = bsl_w(live, t17, res);
		live = live & !live;
	}
	res
}

/// `sk_page_add`.
pub(super) unsafe fn ib6c1b771b1ad202b(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: i64, x2: u64) -> bool {
	let mut x3: u32 = 0;
	let mut x4: u64 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x3 = i5bb967b4933df6de(l, lid0, live, x0, x1);
	if ((x3) == (4294967295u32)) {
		res = 0i32 != 0;
		return res;
	}
	x4 = (x0.wrapping_add(2384usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64;
	if ((x4) == (0u64)) {
		let t0 = (x0.wrapping_add(32usize) as *const u64).read_unaligned();
		(x0.wrapping_add(32usize) as *mut u64).write_unaligned((x0.wrapping_add(32usize) as *const u64).read_unaligned().wrapping_add(1u64));
	}
	(x0.wrapping_add(40usize) as *mut u64).write_unaligned((x0.wrapping_add(40usize) as *const u64).read_unaligned().wrapping_add(2u64.wrapping_mul(x4).wrapping_mul(x2).wrapping_add(x2.wrapping_mul(x2))));
	(x0.wrapping_add(2384usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x0.wrapping_add(2384usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(x2 as u32));
	res = 1i32 != 0;
	return res;
}

/// `ukl_atomic_load`.
#[inline]
pub(super) unsafe fn ib6e985dd9d3ad122(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	res = lda_u32(x0, live);
	return res;
}

/// `delta_key_col`.
pub(super) unsafe fn ib70510015526e4e2(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> bool {
	let mut x2: *const u8 = core::ptr::null();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x2 = x0.wrapping_add(344usize);
	if ((x1) >= ((x2.wrapping_add(0usize) as *const u32).read_unaligned())) {
		res = 0i32 != 0;
		return res;
	}
	if (((((x2.wrapping_add(48usize) as *const u8).read_unaligned()) as u32)) == (x1)) {
		res = 1i32 != 0;
		return res;
	}
	x3 = (x2.wrapping_add(24usize) as *const u32).read_unaligned();
	x4 = 0u32;
	't0: loop {
		let mut t1: bool = x4 < x3;
		if t1 {
			t1 = x4 < 4u32;
		}
		if !t1 { break; }
		x5 = x2.wrapping_add(64usize).wrapping_add((x4.wrapping_mul(16u32) as u64) as usize);
		let mut t2: bool = (x5.wrapping_add(4usize) as *const u32).read_unaligned() > 0u32;
		if t2 {
			t2 = ((x5.wrapping_add(8usize) as *const u8).read_unaligned() as u32) == x1;
		}
		if t2 {
			res = 1i32 != 0;
			return res;
		}
		let t3 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	res = 0i32 != 0;
	return res;
}

/// `cache_is_key`.
pub(super) unsafe fn ib7152969f18dc84c(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: *const u8) -> bool {
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let mut t0: bool = (x0.wrapping_add((x1 as u64) as usize) as *const u32).read_unaligned() != x2;
	if !t0 {
		t0 = (x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() != x3;
	}
	if t0 {
		res = 0i32 != 0;
		return res;
	}
	x5 = 0u32;
	't1: loop {
		if !(x5 < x3) { break; }
		let t2 = i94d9672ba2518313(l, lid0, live, x0, x1, x5);
		if ((t2) != ((x4.wrapping_add((((x5) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned())) {
			res = 0i32 != 0;
			return res;
		}
		let t3 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res = 1i32 != 0;
	return res;
}

/// `member_kills`.
pub(super) unsafe fn ib725cf0252bc0c4d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<4>, x3: R<2>) -> R<2> {
    let a0: bool = (x0.wrapping_add(64usize) as *const bool).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0: R<2>;
	if a0 {
		let t1 = i28fec99b5698d5c6(l, lid0, live, x0, x1b, x1i, x3);
		let t2 = splat(0i32 as u32);
		let t3: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(t1[r]), vreinterpretq_s32_u32(t2[r]))));
		t0 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t3[r])));
	} else {
		let t4 = i1a23bb16be0aab74(l, lid0, live, x0, x2, x3);
		t0 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t4[r])));
	}
	res = tst_r(t0, t0);
	return res;
}

/// `layer_part_of`.
pub(super) unsafe fn ib7298bf03358176c(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> R<4> {
    let a0: u32 = (x0.wrapping_add(60usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0: R<4>;
	if ((a0) == (4294967295u32)) {
		t0 = splat64(0i64 as u64);
	} else {
		let t1 = splat(a0);
		t0 = iafd14c18336caf38(l, lid0, live, x0, x1, t1);
	}
	res = t0;
	return res;
}

/// `layer_part_of`.
pub(super) unsafe fn ib73db6aaa2da783c(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(60u64 as usize) as *const u8, t1, 200);
	let t3 = splat(4294967295u32);
	let t4 = ceq_r(t2, t3);
	let mut t5 = Z4;
	let t6 = live & t4;
	let t7 = live & !t4;
	{
		let t8 = splat64(0i64 as u64);
		t5 = bsl_w(t6, t8, t5);
	}
	if any(&t7) {
		let t9 = ix_on(t7, t0);
		let t10 = ld_u32(x0b.wrapping_add(60u64 as usize) as *const u8, t9, 200);
		let t11 = id82f446fd66e91d4(l, lid0, t7, x0b, x0i, x1, t10);
		t5 = bsl_w(t7, t11, t5);
	}
	res = t5;
	return res;
}

/// `pl_kf`.
pub(super) unsafe fn ib749dab2528b49a1(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8) -> [u8; 48] {
    let a0: u64 = (x1 as *const u64).read_unaligned();
    let a1: u64 = (x1.wrapping_add(8usize) as *const u64).read_unaligned();
    let a2: u64 = (x1.wrapping_add(16usize) as *const u64).read_unaligned();
    let a3: u64 = (x1.wrapping_add(24usize) as *const u64).read_unaligned();
    let a4: u64 = (x1.wrapping_add(32usize) as *const u64).read_unaligned();
    let a5: u64 = (x1.wrapping_add(40usize) as *const u64).read_unaligned();
    let a6: u64 = (x1.wrapping_add(48usize) as *const u64).read_unaligned();
    let a7: u64 = (x1.wrapping_add(56usize) as *const u64).read_unaligned();
    let a8: u64 = (x1.wrapping_add(64usize) as *const u64).read_unaligned();
	let mut x2_0: *const u8 = core::ptr::null();
	let mut x2_8: u32 = 0;
	let mut x2_12: u32 = 0;
	let mut x2_16: u32 = 0;
	let mut x2_20: u32 = 0;
	let mut x2_24: u32 = 0;
	let mut x2_28: u32 = 0;
	let mut x2_32: u32 = 0;
	let mut x2_36: u32 = 0;
	let mut x2_40: u32 = 0;
	let mut x2_44: u32 = 0;
	let mut live = k;
	let mut res: [u8; 48] = [0u8; 48];
	if !any(&live) { return res; }
	x2_0 = arg0;
	x2_8 = i0ae0b7a31a7cd734(l, lid0, live, a0);
	x2_12 = i0ae0b7a31a7cd734(l, lid0, live, a1);
	x2_16 = i0ae0b7a31a7cd734(l, lid0, live, a2);
	x2_20 = i0ae0b7a31a7cd734(l, lid0, live, a3);
	x2_24 = i0ae0b7a31a7cd734(l, lid0, live, a4);
	x2_28 = i0ae0b7a31a7cd734(l, lid0, live, a5);
	x2_32 = i0ae0b7a31a7cd734(l, lid0, live, a6);
	x2_36 = i0ae0b7a31a7cd734(l, lid0, live, a7);
	x2_40 = i0ae0b7a31a7cd734(l, lid0, live, a8);
	let mut t0 = [0u8; 48];
	(t0.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x2_0);
	(t0.as_mut_ptr().add(8) as *mut u32).write_unaligned(x2_8);
	(t0.as_mut_ptr().add(12) as *mut u32).write_unaligned(x2_12);
	(t0.as_mut_ptr().add(16) as *mut u32).write_unaligned(x2_16);
	(t0.as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20);
	(t0.as_mut_ptr().add(24) as *mut u32).write_unaligned(x2_24);
	(t0.as_mut_ptr().add(28) as *mut u32).write_unaligned(x2_28);
	(t0.as_mut_ptr().add(32) as *mut u32).write_unaligned(x2_32);
	(t0.as_mut_ptr().add(36) as *mut u32).write_unaligned(x2_36);
	(t0.as_mut_ptr().add(40) as *mut u32).write_unaligned(x2_40);
	(t0.as_mut_ptr().add(44) as *mut u32).write_unaligned(x2_44);
	res = (t0.as_ptr() as *const [u8; 48]).read_unaligned();
	return res;
}

/// `live_row`.
pub(super) unsafe fn ib77d80e9dcf26d34(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = x1;
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x3, t1);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = iota(x0i);
		let t4 = ix_on(t0, t3);
		let t5 = ld_u64(x0b as *const u8, t4, 48);
		let t6 = ic82fd22c545d7b01(l, lid0, t0, t5, x3);
		x5 = i7a8f54b87033498e(l, lid0, t0, x0b, x0i, t6.as_ptr() as *const u8, 0u32, x2);
		let t7 = cne_r(x5, t1);
		let t8 = t0 & t7;
		let mut t9: R<2> = t7;
		if any(&t8) {
			let t10 = ix_on(t8, t3);
			let t11 = ld_u64(x0b as *const u8, t10, 48);
			let t12 = idccc724c4e36fe89(l, lid0, t8, t11, x1, x5);
			t9 = bsl_r(t8, t12, t9);
		}
		let t13 = t0 & t9;
		{
			res = bsl_r(t13, x5, res);
			live = live & !t13;
		}
		let t14 = t0 & live;
		if any(&t14) {
			let t15 = iota(0u32);
			let t16 = ix_on(t14, t15);
			x3 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t16, 80);
		}
		let t17 = t0 & live;
		t0 = t0 & live;
	}
	if any(&live) {
		let t18 = splat(4294967295u32);
		res = bsl_r(live, t18, res);
		live = live & !live;
	}
	res
}

/// `merge_encplan_items_inner`.
pub(super) unsafe fn ib7c968bd5a72b3af(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i06b16ff2d7decda8(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i06b16ff2d7decda8(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `merge_ranges_items_n`.
pub(super) unsafe fn ib7ec651c79f235e7(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = idd32b09375fe1f49(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i20fd5c7dce12d036(l, lid0, live, t0.as_ptr());
		let t6 = i506ec0c0a150216d(l, lid0, live, t0.as_ptr());
		let t7 = i506ec0c0a150216d(l, lid0, live, t0.as_ptr());
		let t8 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
		let t9: u32 = (t6.as_ptr() as *const u32).read_unaligned().wrapping_add((t7.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned()).wrapping_mul(t8);
		t4 = i77d0fa05e70b412e(l, lid0, live, t5.wrapping_add(8u32), t9);
	}
	res = t4;
	return res;
}

/// `wave_join_count_items_inner`.
pub(super) unsafe fn ib80abbcf6e4aab79(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = iae8215d675dc0086(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = iae8215d675dc0086(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `probe_cmp_at`.
#[inline]
pub(super) unsafe fn ib8193e403f19066f(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = x0 + splat64(16u64);
	let t1 = if3e458982472362b(l, lid0, live, x0, x1);
	res = idebf8c16cad4443a(l, lid0, live, x0, t0, t1, x2);
	return res;
}

/// `uglycl_op`.
pub(super) unsafe fn ib822cb8e5903bb85(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: R<2>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0: u32 = match x0 { 4u32 => 0u32, 5u32 => 1u32, 6u32 => 2u32, 7u32 => 3u32, 8u32 => 4u32, 9u32 => 5u32, 10u32 => 6u32, 11u32 => 7u32, 12u32 => 8u32, 13u32 => 9u32, 14u32 => 10u32, 15u32 => 11u32, 16u32 => 12u32, 17u32 => 13u32, 18u32 => 14u32, _ => 15u32 };
	't1: {
		if t0 <= 0u32 {
			res = x1 + x2;
			return res;
		}
		if t0 <= 1u32 {
			res = x1 - x2;
			return res;
		}
		if t0 <= 2u32 {
			res = x1 * x2;
			return res;
		}
		if t0 <= 3u32 {
			let t2 = Z2;
			let t3 = ceq_r(x2, t2);
			let mut t4 = Z2;
			let t5 = live & t3;
			let t6 = live & !t3;
			{
				t4 = bsl_r(t5, t2, t4);
			}
			{
				let mut t7x = [0u32; 8];
				let mut t7y = [0u32; 8];
				for r in 0..2 { vst1q_u32(t7x.as_mut_ptr().add(4 * r), x1[r]); vst1q_u32(t7y.as_mut_ptr().add(4 * r), x2[r]); }
				for j in 0..8 { t7x[j] = (t7x[j] as u32).checked_div(t7y[j] as u32).unwrap_or(0) as u32; }
				let t8: R<2> = R([vld1q_u32(t7x.as_ptr().add(0)), vld1q_u32(t7x.as_ptr().add(4))]);
				t4 = bsl_r(t6, t8, t4);
			}
			res = t4;
			return res;
		}
		if t0 <= 4u32 {
			let t9 = Z2;
			let t10 = ceq_r(x2, t9);
			let mut t11 = Z2;
			let t12 = live & t10;
			let t13 = live & !t10;
			{
				t11 = bsl_r(t12, t9, t11);
			}
			{
				let mut t14x = [0u32; 8];
				let mut t14y = [0u32; 8];
				for r in 0..2 { vst1q_u32(t14x.as_mut_ptr().add(4 * r), x1[r]); vst1q_u32(t14y.as_mut_ptr().add(4 * r), x2[r]); }
				for j in 0..8 { t14x[j] = (t14x[j] as u32).checked_div(t14y[j] as u32).unwrap_or(0) as u32; }
				let t15: R<2> = R([vld1q_u32(t14x.as_ptr().add(0)), vld1q_u32(t14x.as_ptr().add(4))]);
				let mut t16x = [0u32; 8];
				let mut t16y = [0u32; 8];
				for r in 0..2 { vst1q_u32(t16x.as_mut_ptr().add(4 * r), x1[r]); vst1q_u32(t16y.as_mut_ptr().add(4 * r), x2[r]); }
				for j in 0..8 { t16x[j] = (t16x[j] as u32).checked_rem(t16y[j] as u32).unwrap_or(0) as u32; }
				let t17: R<2> = R([vld1q_u32(t16x.as_ptr().add(0)), vld1q_u32(t16x.as_ptr().add(4))]);
				let t18 = cne_r(t17, t9);
				let mut t19 = Z2;
				let t20 = t13 & t18;
				let t21 = t13 & !t18;
				{
					let t22 = splat(1u32);
					t19 = bsl_r(t20, t22, t19);
				}
				{
					t19 = bsl_r(t21, t9, t19);
				}
				let t23 = t15 + t19;
				t11 = bsl_r(t13, t23, t11);
			}
			res = t11;
			return res;
		}
		if t0 <= 5u32 {
			let t24 = clt_r(x1, x2);
			let mut t25 = Z2;
			let t26 = live & t24;
			let t27 = live & !t24;
			{
				t25 = bsl_r(t26, x1, t25);
			}
			{
				t25 = bsl_r(t27, x2, t25);
			}
			res = t25;
			return res;
		}
		if t0 <= 6u32 {
			let t28 = cgt_r(x1, x2);
			let mut t29 = Z2;
			let t30 = live & t28;
			let t31 = live & !t28;
			{
				t29 = bsl_r(t30, x1, t29);
			}
			{
				t29 = bsl_r(t31, x2, t29);
			}
			res = t29;
			return res;
		}
		if t0 <= 7u32 {
			let t32 = clt_r(x1, x2);
			let mut t33 = Z2;
			let t34 = live & t32;
			let t35 = live & !t32;
			{
				let t36 = splat(1u32);
				t33 = bsl_r(t34, t36, t33);
			}
			{
				let t37 = Z2;
				t33 = bsl_r(t35, t37, t33);
			}
			res = t33;
			return res;
		}
		if t0 <= 8u32 {
			let t38 = cle_r(x1, x2);
			let mut t39 = Z2;
			let t40 = live & t38;
			let t41 = live & !t38;
			{
				let t42 = splat(1u32);
				t39 = bsl_r(t40, t42, t39);
			}
			{
				let t43 = Z2;
				t39 = bsl_r(t41, t43, t39);
			}
			res = t39;
			return res;
		}
		if t0 <= 9u32 {
			let t44 = ceq_r(x1, x2);
			let mut t45 = Z2;
			let t46 = live & t44;
			let t47 = live & !t44;
			{
				let t48 = splat(1u32);
				t45 = bsl_r(t46, t48, t45);
			}
			{
				let t49 = Z2;
				t45 = bsl_r(t47, t49, t45);
			}
			res = t45;
			return res;
		}
		if t0 <= 10u32 {
			let t50 = cne_r(x1, x2);
			let mut t51 = Z2;
			let t52 = live & t50;
			let t53 = live & !t50;
			{
				let t54 = splat(1u32);
				t51 = bsl_r(t52, t54, t51);
			}
			{
				let t55 = Z2;
				t51 = bsl_r(t53, t55, t51);
			}
			res = t51;
			return res;
		}
		if t0 <= 11u32 {
			let t56 = cgt_r(x1, x2);
			let mut t57 = Z2;
			let t58 = live & t56;
			let t59 = live & !t56;
			{
				let t60 = splat(1u32);
				t57 = bsl_r(t58, t60, t57);
			}
			{
				let t61 = Z2;
				t57 = bsl_r(t59, t61, t57);
			}
			res = t57;
			return res;
		}
		if t0 <= 12u32 {
			let t62 = cge_r(x1, x2);
			let mut t63 = Z2;
			let t64 = live & t62;
			let t65 = live & !t62;
			{
				let t66 = splat(1u32);
				t63 = bsl_r(t64, t66, t63);
			}
			{
				let t67 = Z2;
				t63 = bsl_r(t65, t67, t63);
			}
			res = t63;
			return res;
		}
		if t0 <= 13u32 {
			let t68 = Z2;
			let t69 = cne_r(x1, t68);
			let t70 = cne_r(x2, t68);
			let t71 = t69 & t70;
			let mut t72 = Z2;
			let t73 = live & t71;
			let t74 = live & !t71;
			{
				let t75 = splat(1u32);
				t72 = bsl_r(t73, t75, t72);
			}
			{
				t72 = bsl_r(t74, t68, t72);
			}
			res = t72;
			return res;
		}
		if t0 <= 14u32 {
			let t76 = Z2;
			let t77 = cne_r(x1, t76);
			let t78 = cne_r(x2, t76);
			let t79 = t77 | t78;
			let mut t80 = Z2;
			let t81 = live & t79;
			let t82 = live & !t79;
			{
				let t83 = splat(1u32);
				t80 = bsl_r(t81, t83, t80);
			}
			{
				t80 = bsl_r(t82, t76, t80);
			}
			res = t80;
			return res;
		}
		if t0 <= 15u32 {
			res = Z2;
			return res;
		}
	}
	res
}

/// `cache_index_one`.
pub(super) unsafe fn ib82c6cb66658fbd0(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) {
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
		let t1 = x6 as usize;
		let t2 = splat(t0);
		x5[t1] = bsl_r(live, t2, x5[t1]);
		let t3 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t4 = splat((x0.wrapping_add((x1 as u64) as usize) as *const u32).read_unaligned());
	let t5 = ib8a0e02b40a2ff50(l, lid0, live, t4, x4, &mut x5);
	let t6 = splat(x2.wrapping_sub(1u32));
	x7 = t5 & t6;
	let mut t7 = live;
	loop {
		let t8 = bits(&t7);
		if t8.count_ones() <= 2 {
			let mut t9 = t8;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = words2(x7);
				let mut x7_j: u32 = t10[j];
				loop {
					if !((x0.wrapping_add((x3.wrapping_add(4u32.wrapping_mul(x7_j)) as u64) as usize) as *const u32).read_unaligned() != 0u32) { break; }
					x7_j = x7_j.wrapping_add(1u32) & x2.wrapping_sub(1u32);
				}
				let mut t11 = words2(x7);
				t11[j] = x7_j as u32;
				x7 = regs2(t11);
			}
			break;
		}
		let t12 = splat(4u32);
		let t13 = t12 * x7;
		let t14 = splat(x3);
		let t15 = t14 + t13;
		let t16 = ix_on(t7, t15);
		let t17 = ld_u32(x0 as *const u8, t16, 1);
		let t18 = Z2;
		let t19 = cne_r(t17, t18);
		t7 = t7 & t19;
		if !any(&t7) { break; }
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

/// `rr_of`.
pub(super) unsafe fn ib8323bac440d3d1f(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<4>, x3: R<4>, x4: R<4>, x5: R<4>, x6: R<4>) -> [u8; 176] {
	let mut x7 = [0u8; 176];
	let mut live = k;
	let mut res: [u8; 176] = [0u8; 176];
	if !any(&live) { return res; }
	let t0 = x0 + x1;
	let t1 = words4(t0);
	let t2 = bits(&live);
	if t2 != 0 { let j = 31 - t2.leading_zeros() as usize; ((x7.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(((t1[8 + j] as u64) << 32 | t1[j] as u64) as u64 as usize as *const u8); }
	let t3 = x2 + x3;
	let t4 = words4(t3);
	let t5 = bits(&live);
	if t5 != 0 { let j = 31 - t5.leading_zeros() as usize; ((x7.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(((t4[8 + j] as u64) << 32 | t4[j] as u64) as u64 as usize as *const u8); }
	let t6 = words4(x5);
	let t7 = bits(&live);
	if t7 != 0 { let j = 31 - t7.leading_zeros() as usize; ((x7.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut *const u8).write_unaligned(((t6[8 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8); }
	let t8 = words4(x6);
	let t9 = bits(&live);
	if t9 != 0 { let j = 31 - t9.leading_zeros() as usize; ((x7.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut *const u8).write_unaligned(((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8); }
	((x7.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut *const u8).write_unaligned(0u64 as u64 as usize as *const u8);
	let t10: *const u8 = ((x7.as_mut_ptr() as *const u8).wrapping_add(8usize) as *const *const u8).read_unaligned();
	let t11 = splat64(t10 as usize as u64);
	let t12 = splat64((x7.as_mut_ptr() as *const u8).wrapping_add(40usize) as usize as u64);
	i9b2a1f29c1efe9b5(l, lid0, live, t11, x4, t12);
	res = ((x7.as_mut_ptr() as *const u8) as *const [u8; 176]).read_unaligned();
	return res;
}

/// `wv_down`.
#[inline]
pub(super) unsafe fn ib83cb564d102eddc(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(6u32);
	res = cne_r(x0, t0);
	return res;
}

/// `wave_filter_count_inner`.
pub(super) unsafe fn ib84acae8cb2adeba(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x14: u32 = 0;
	let [mut x13, mut x15] = [Z2; 2];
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
		let t11 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t12 = splat64(t11 as usize as u64);
		x13 = i151db7dcab8071b9(l, lid0, live, x11, t12, x12, t0, (arg2 as *const u32).read_unaligned(), 5u32);
		let t13 = splat(4294967295u32);
		let t14 = ceq_r(x13, t13);
		let t15 = live & t14;
		{
			live = live & !t15;
		}
		if any(&live) {
			let t16 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t17 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t18 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(18u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t19 = ibd9704073a446717(l, lid0, live, arg1, t16, t17, 8u32, (arg2.wrapping_add(12usize) as *const u32).read_unaligned(), (arg2.wrapping_add(8usize) as *const u32).read_unaligned(), t18);
			let t20 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t21 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t22 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t23 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x15 = i8700c9ebcfdf0220(l, lid0, live, arg0, x11, t20, t21, t22, t23, t19.as_ptr(), x12, x10, x13, 5u32);
			let t24 = splat(1342177280u32);
			let t25 = t24 | x15;
			let t26 = splat64(x12 as usize as u64);
			let t27 = splat(3u32);
			let t28 = i3440cf059c1b5924(l, lid0, live, t26, t0, t27);
			let t29 = words2(t28);
			stj_u32(live, t25, |j| (x12 as *mut u8).add(t29[j] as usize * 1));
		}
	}
}

/// `wv_run_bound`.
pub(super) unsafe fn ib84d9267605f990f(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<2> {
	let [mut x3, mut x4, mut x5, mut x7] = [Z2; 4];
	let mut x6 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = if16236dec3605959(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i);
	let t1 = live & t0;
	{
		let t2 = Z2;
		res = bsl_r(t1, t2, res);
		live = live & !t1;
	}
	if any(&live) {
		let t3 = Z2;
		x3 = t3;
		x4 = iafd62f4de67dd8ed(l, lid0, live, x0b, x0i, x1, x2, &mut x3);
		x5 = t3;
		let t4 = splat(4294967295u32);
		let t5 = ceq_r(x4, t4);
		let t6 = live & t5;
		{
			res = bsl_r(t6, t3, res);
			live = live & !t6;
		}
		if any(&live) {
			let t7 = iota(x0i);
			let t8 = ix_on(live, t7);
			let t9 = ld_u64(x0b as *const u8, t8, 120);
			let t10: R<4>;
			let t11 = bits(&live);
			if t11.count_ones() <= 2 {
				let t12 = words4(t9);
				let t13 = words2(x2);
				let mut t14 = [0u32; 16];
				let mut t15 = t11;
				while t15 != 0 {
					let j = t15.trailing_zeros() as usize;
					t15 &= t15 - 1;
					let t16: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
					let t17 = iec06a9e3618a3b3a(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, t16, t13[j]);
					let t18: u64 = t17 as usize as u64;
					t14[j] = t18 as u32;
					t14[8 + j] = (t18 >> 32) as u32;
				}
				t10 = regs4(t14);
			} else {
				t10 = ifdd55757cc152651(l, lid0, live, t9, x0b.wrapping_add(40u64 as usize), x0i, x2);
			}
			x6 = t10;
			let t19 = addrs_w(x6, live);
			let t20 = ix_on(live, t7);
			let t21 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(16u64 as usize) as *const u8, t20, 120);
			let t22: R<2> = lo(x4);
			let t23 = t21 + cat_w(t22, Z2);
			x7 = lda_u32(t23, live);
			let mut t24 = live;
			loop {
				let t25 = cne_r(x7, t3);
				t24 = t24 & t25;
				if !any(&t24) { break; }
				let t26 = splat(1u32);
				let t27 = x7 - t26;
				let t28 = i403bc546764e5856(l, lid0, t24, x0b, x0i, x1, x6, t27);
				let t29 = t24 & t28;
				{
					let t30 = x5;
					x5 = x5 - t29;
				}
				let t31 = t24 & live;
				if any(&t31) {
					let t32 = ix_on(t31, t7);
					let t33 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(16u64 as usize) as *const u8, t32, 120);
					let t34 = x7 - t26;
					let t35 = splat(4u32);
					let t36 = t35 * t34;
					let t37 = x3 + t36;
					let t38: R<2> = lo(t37);
					let t39 = t33 + cat_w(t38, Z2);
					x7 = lda_u32(t39, t31);
				}
			}
			res = bsl_r(live, x5, res);
			live = live & !live;
		}
	}
	res
}

/// `delta_instance`.
pub(super) unsafe fn ib87c6892dfcb26ac(l: &Launch, lid0: u32, arg5: *const u8, x1: *const u8, x2: u32) -> u32 {
    let a0: u32 = (x1.wrapping_add(8usize) as *const u32).read_unaligned();
	let mut x3: *const u8 = core::ptr::null();
	let mut x4: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	let t0 = i17446045e25d06db(l, lid0, arg5, x1);
	x3 = t0.wrapping_add(3u64.wrapping_mul(4u64) as usize);
	if ((x2) >= ((x3.wrapping_add((((a0) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned())) {
		res = 4294967295u32;
		return res;
	}
	x4 = 0u32;
	loop {
		if !((x3.wrapping_add((x4.wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() <= x2) { break; }
		let t1 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	res = x4;
	return res;
}

/// `probe_past`.
pub(super) unsafe fn ib8865a29cc6e953e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1b: *const u8, x1i: u32, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(184u64);
	let t1 = lda_u32(t0, live);
	let t2 = splat(4294967295u32);
	let t3 = cne_r(t1, t2);
	let t4 = live & t3;
	let mut t5: R<2> = t3;
	if any(&t4) {
		let t6 = x0 + splat64(184u64);
		let t7 = lda_u32(t6, t4);
		let t8 = id32b86ce211559fa(l, lid0, t4, x1b, x1i, x2, t7);
		let t9 = x0 + splat64(192u64);
		let t10 = lda_u64(t9, t4);
		let t11 = ge64s(t8, t10);
		t5 = bsl_r(t4, t11, t5);
	}
	res = t5;
	return res;
}

/// `intern_hash_items_n`.
#[inline]
pub(super) unsafe fn ib89fb683a8e2a432(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6_16: u64 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x6_16 = (x2.wrapping_add(16) as *const u64).read_unaligned();
	let t0 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i020a41f1fc91f3cf(l, lid0, live, t0.wrapping_add(x6_16 as usize), 24u64);
	return res;
}

/// `cache_hash`.
pub(super) unsafe fn ib8a0e02b40a2ff50(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: u32, x2: &mut [R<2>; 4]) -> R<2> {
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = splat64(0u64);
	x4 = 0u32;
	loop {
		if !(x4 < x1) { break; }
		let t0 = x4 as usize;
		let t1: R<2> = lo((*x2)[t0]);
		let t2 = shl64(cat_w(t1, Z2), (16u32.wrapping_mul(x4) as u64) as u32);
		x3 = x3 | t2;
		let t3 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t4: u64 = (x1 as u64).wrapping_shl(40u64 as u32);
	let t5 = splat(t4 as u32);
	let t6 = splat((t4 >> 32) as u32);
	let t7 = x0 ^ t5;
	let t8 = cat_w(t7, lo(t6));
	x5 = t8 * splat64(11400714819323198485u64);
	let t9 = x3 * splat64(14029467366897019727u64);
	x5 = x5 ^ t9;
	let t10 = shr64(x5, 29u64 as u32);
	x5 = x5 ^ t10;
	let t11 = shr64(x5, 32u64 as u32);
	res = lo(t11);
	return res;
}

/// `atoms_find`.
pub(super) unsafe fn ib8a82b4c0c141550(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<4>) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let [mut x7, mut x8, mut x9, mut x10] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i0770a6795668aa05(l, lid0, live, x0, 0u32);
	let t0 = i0770a6795668aa05(l, lid0, live, x0, 32u32);
	x4 = x3.wrapping_add(t0);
	x5 = i0770a6795668aa05(l, lid0, live, x0, 48u32);
	x6 = ib161abb0e61ee47a(l, lid0, live, x0, 80u32, 8u32);
	let t1 = shr64(x2, 32u64 as u32);
	x7 = lo(t1);
	let t2: R<2> = lo(x2);
	let t3 = splat(x5);
	x8 = t2 & t3;
	let mut t4 = live;
	loop {
		let t5 = splat(if true { u32::MAX } else { 0 });
		t4 = t4 & t5;
		if !any(&t4) { break; }
		let t6 = splat(8u32);
		let t7 = t6 * x8;
		let t8 = splat(x6);
		let t9 = t8 + t7;
		let t10 = ix_on(t4, t9);
		x9 = ld_u32(a0 as *const u8, t10, 1);
		let t11 = Z2;
		let t12 = ceq_r(x9, t11);
		let t13 = t4 & t12;
		{
			let t14 = splat(4294967295u32);
			res = bsl_r(t13, t14, res);
			live = live & !t13;
		}
		let t15 = t4 & live;
		if any(&t15) {
			let t16 = splat(1u32);
			x10 = x9 - t16;
			let t17 = t6 * x8;
			let t18 = splat(x6);
			let t19 = t18 + t17;
			let t20 = splat(4u32);
			let t21 = t19 + t20;
			let t22 = ix_on(t15, t21);
			let t23 = ld_u32(a0 as *const u8, t22, 1);
			let t24 = ceq_r(t23, x7);
			let t25 = splat(x3);
			let t26 = cge_r(x10, t25);
			let t27 = t24 & t26;
			let t28 = splat(x4);
			let t29 = clt_r(x10, t28);
			let t30 = t27 & t29;
			let t31 = t15 & t30;
			let mut t32: R<2> = t30;
			if any(&t31) {
				let t33 = splat(x3);
				let t34 = x10 - t33;
				let t35: R<2>;
				let t36 = bits(&t31);
				if t36.count_ones() <= 2 {
					let t37 = words2(t34);
					let mut t38 = [0u32; 8];
					let mut t39 = t36;
					while t39 != 0 {
						let j = t39.trailing_zeros() as usize;
						t39 &= t39 - 1;
						let t40 = i7bca001e97112e3f(l, lid0, splat(u32::MAX), x0, t37[j], x1);
						t38[j] = vgetq_lane_u32::<0>(t40[0]);
					}
					t35 = regs2(t38);
				} else {
					t35 = i5994053939486e99(l, lid0, t31, x0, t34, x1);
				}
				t32 = bsl_r(t31, t35, t32);
			}
			let t41 = t15 & t32;
			{
				res = bsl_r(t41, x10, res);
				live = live & !t41;
			}
		}
		let t42 = t4 & live;
		let t43 = splat(1u32);
		let t44 = x8 + t43;
		let t45 = splat(x5);
		x8 = t44 & t45;
		t4 = t4 & live;
	}
	res
}

