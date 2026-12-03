//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wv_xwalk`.
pub(super) unsafe fn i43d113e84ca8b845(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: bool, x3: R<4>, x4: R<2>) -> R<2> {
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
					let t71 = i908afc2408ec8d9e(l, lid0, t69, x0b, x0i, x1, x8, x2, x3, x4, t6);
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
					let t149 = i7ff8715ab9c20090(l, lid0, t95, x0b, x0i, x1, x5, x7);
					x15 = i00f7acb1d50f9f1b(l, lid0, t95, t149.as_ptr() as *const u8, 0u32);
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
								let t160 = ifb4fe82a4a368ba3(l, lid0, t156, t159, x10, x15);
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
							let t164 = ieeccf605cdd4f12b(l, lid0, t163, x0b, x0i, x1, x5, x7, x15);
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
									let t175 = i458db133558967a3(l, lid0, t169, t172, t174, x0b.wrapping_add(40u64 as usize), x0i, x5, x12, x7, x15, x13);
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
						let t191 = i00f7acb1d50f9f1b(l, lid0, t190, t149.as_ptr() as *const u8, 0u32);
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
							let t197 = i908afc2408ec8d9e(l, lid0, t195, x0b, x0i, x1, x12, x2, x3, x4, x6);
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
						i9495b31cd8f4dbb3(l, lid0, t239, t244, 1u32);
						let t251 = i828844b383d0d098(l, lid0, t239, x0b, x0i, x1, x19, x20);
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
							x29 = i00f7acb1d50f9f1b(l, lid0, t353, t356.as_ptr() as *const u8, 0u32);
							let mut t357 = t353;
							loop {
								let t358 = cne_r(x29, t7);
								t357 = t357 & t358;
								if !any(&t357) { break; }
								let mut t359 = Z2;
								let t360 = ieeccf605cdd4f12b(l, lid0, t357, x0b, x0i, x1, x5, x21, x29);
								let t361 = !t360;
								let t362 = t357 & !t361;
								let mut t363: R<2> = t361;
								if any(&t362) {
									let t364 = id8a7ed1275a97cba(l, lid0, t362, x0b, x0i, x1, x5, x29, -1i32);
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
								let t381 = i00f7acb1d50f9f1b(l, lid0, t380, t356.as_ptr() as *const u8, 0u32);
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
							i9495b31cd8f4dbb3(l, lid0, t405, x30, 1u32);
							let t408 = ix_on(t405, t0);
							let t409 = ld_u64(x0b as *const u8, t408, 88);
							let t410 = ifb4fe82a4a368ba3(l, lid0, t405, t409, x22, x31);
							let t411 = !t410;
							let t412 = t405 & !t411;
							let mut t413: R<2> = t411;
							if any(&t412) {
								let t414 = ieeccf605cdd4f12b(l, lid0, t412, x0b, x0i, x1, x5, x22, x31);
								let t415 = !t414;
								t413 = bsl_r(t412, t415, t413);
							}
							let t416 = t405 & !t413;
							let mut t417: R<2> = t413;
							if any(&t416) {
								let t418 = id8a7ed1275a97cba(l, lid0, t416, x0b, x0i, x1, x5, x31, 1i32);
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
											i9495b31cd8f4dbb3(l, lid0, t463, x30, 1u32);
											let t467 = ix_on(t463, t0);
											let t468 = ld_u64(x0b as *const u8, t467, 88);
											let t469 = splat(x35);
											x37 = ifefff1a50bc2e2f1(l, lid0, t463, t468, t456.as_ptr() as *const u8, 0u32, t469);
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
												let t480 = ifb4fe82a4a368ba3(l, lid0, t473, t476, t479, x37);
												let t481 = !t480;
												t474 = bsl_r(t473, t481, t474);
											}
											let t482 = t463 & !t474;
											let mut t483: R<2> = t474;
											if any(&t482) {
												let t484 = ieeccf605cdd4f12b(l, lid0, t482, x0b, x0i, x1, x5, x21, x37);
												let t485 = !t484;
												t483 = bsl_r(t482, t485, t483);
											}
											let t486 = t463 & !t483;
											let mut t487: R<2> = t483;
											if any(&t486) {
												let t488 = id8a7ed1275a97cba(l, lid0, t486, x0b, x0i, x1, x5, x37, -1i32);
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
										i9495b31cd8f4dbb3(l, lid0, t512, x30, 1u32);
										let t516 = ix_on(t512, t0);
										let t517 = ld_u64(x0b as *const u8, t516, 88);
										let t518 = splat(x38);
										let t519 = ifb4fe82a4a368ba3(l, lid0, t512, t517, x21, t518);
										let t520 = !t519;
										let t521 = t512 & !t520;
										let mut t522: R<2> = t520;
										if any(&t521) {
											let t523 = ix_on(t521, t0);
											let t524 = ld_u64(x0b as *const u8, t523, 88);
											let t525 = splat(x38);
											let t526 = ifb4fe82a4a368ba3(l, lid0, t521, t524, x22, t525);
											t522 = bsl_r(t521, t526, t522);
										}
										let t527 = t512 & !t522;
										let mut t528: R<2> = t522;
										if any(&t527) {
											let t529 = splat(x38);
											let t530 = ieeccf605cdd4f12b(l, lid0, t527, x0b, x0i, x1, x5, x21, t529);
											let t531 = !t530;
											t528 = bsl_r(t527, t531, t528);
										}
										let t532 = t512 & !t528;
										let mut t533: R<2> = t528;
										if any(&t532) {
											let t534 = splat(x38);
											let t535 = id8a7ed1275a97cba(l, lid0, t532, x0b, x0i, x1, x5, t534, -1i32);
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

/// `state_layers`.
pub(super) unsafe fn i442181224e1dc581(l: &Launch, lid0: u32, arg0: *const u8, x1: u32, x2: *const u8) -> u32 {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	x3 = 0u32;
	x4 = x1;
	loop {
		let mut t0: bool = x4 != 4294967295u32;
		if t0 {
			t0 = x3 < 65u32;
		}
		if !t0 { break; }
		let t1 = x3;
		x3 = x3.wrapping_add(1u32);
		let t2 = i73e42819266dde6d(l, lid0, splat(u32::MAX), arg0, x4);
		if true { core::ptr::copy(t2.as_ptr(), x2.wrapping_add((t1 as u64).wrapping_mul(80u64) as usize) as *mut u8, 80); }
		x4 = (x2.wrapping_add((x3.wrapping_sub(1u32) as u64).wrapping_mul(80u64) as usize).wrapping_add(52usize) as *const u32).read_unaligned();
	}
	res = x3;
	return res;
}

/// `enc_form`.
pub(super) unsafe fn i442736a7501b38d7(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<4>, x2: R<4>) -> R<4> {
	let mut x3: i64 = 0;
	let mut live = k;
	let mut res = Z4;
	x3 = 1i64.wrapping_shl(18i64 as u32).wrapping_sub(1i64);
	let t0 = Z2;
	let t1 = ceq_r(x0, t0);
	let t2 = t1 & live;
	if any(&t2) {
		res = x1;
		return res;
	}
	let t3 = splat(1u32);
	let t4 = ceq_r(x0, t3);
	let t5 = t4 & live;
	if any(&t5) {
		res = sar64(x1, 18i64 as u32);
		return res;
	}
	let t6 = splat(2u32);
	let t7 = ceq_r(x0, t6);
	let t8 = t7 & live;
	if any(&t8) {
		res = x1 & splat64(x3 as u64);
		return res;
	}
	let t9 = splat(3u32);
	let t10 = ceq_r(x0, t9);
	let t11 = t10 & live;
	if any(&t11) {
		res = x1 - x2;
		return res;
	}
	let t12 = splat(4u32);
	let t13 = ceq_r(x0, t12);
	let t14 = t13 & live;
	if any(&t14) {
		let t15 = sar64(x1, 18i64 as u32);
		let t16 = sar64(x2, 18i64 as u32);
		res = t15 - t16;
		return res;
	}
	let t17 = x1 & splat64(x3 as u64);
	let t18 = x2 & splat64(x3 as u64);
	res = t17 - t18;
	return res;
}

/// `src_arity`.
pub(super) unsafe fn i44320737b8ba6a8a(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 40);
	let t3 = t2 + splat64(0u64);
	res = lda_u32(t3, live);
	return res;
}

/// `merge_count_inner`.
pub(super) unsafe fn i44446b99551ca857(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let t15 = i967e50dd4d3dab34(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 0i32 != 0);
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

/// `own_get`.
pub(super) unsafe fn i447eb7a72be9b80f(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(24u64 as usize) as *const u8, t1, 112);
	let t3 = tst_r(t2, t2);
	let mut t4 = Z4;
	let t5 = live & t3;
	let t6 = live & !t3;
	if any(&t5) {
		let t7 = ix_on(t5, t0);
		let t8 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t7, 112);
		let t9 = ix_on(t5, t0);
		let t10 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t9, 112);
		let t11 = splat(4u32);
		let t12 = t11 * x1;
		let t13 = t10 + t12;
		let t14: R<2> = lo(t13);
		let t15 = t8 + cat_w(t14, Z2);
		let t16 = lda_u32(t15, t5);
		let t17 = i185feaf7a0bf6a73(l, lid0, t5, x0b.wrapping_add(32u64 as usize), x0i, t16, x2);
		t4 = bsl_w(t5, t17, t4);
	}
	if any(&t6) {
		let t18 = ix_on(t6, t0);
		let t19 = ld_u64(x0b as *const u8, t18, 112);
		let t20 = ix_on(t6, t0);
		let t21 = ld_u32(x0b.wrapping_add(16u64 as usize) as *const u8, t20, 112);
		let t22: R<4>;
		let t23 = bits(&t6);
		if t23.count_ones() <= 2 {
			let t24 = words4(t19);
			let t25 = words2(t21);
			let t26 = words2(x1);
			let t27 = words2(x2);
			let mut t28 = [0u32; 16];
			let mut t29 = t23;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = i2a7d88ba22bba310(l, lid0, splat(u32::MAX), ((t24[8 + j] as u64) << 32 | t24[j] as u64) as usize as *const u8, t25[j], t26[j], t27[j]);
				t28[j] = vgetq_lane_u32::<0>(t30[0]);
				t28[8 + j] = vgetq_lane_u32::<0>(t30[2]);
			}
			t22 = regs4(t28);
		} else {
			t22 = i947fcedc5fa78b41(l, lid0, t6, t19, t21, x1, x2);
		}
		t4 = bsl_w(t6, t22, t4);
	}
	res = t4;
	return res;
}

/// `k0_args`.
pub(super) unsafe fn i44a5b60c7a81188f(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<2>, x4: R<2>, x5: &mut R<2>) -> R<2> {
	let [mut x6, mut x7, mut x8] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x6 = splat(0i32 as u32);
	let t0 = iota(x0i);
	let t1: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
	let t2: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = splat64(x0b as usize as u64) + t3;
	let t5 = cat_w(lo(t4), hi(t4));
	x7 = i72547d548afc46df(l, lid0, live, t5, x4);
	let mut t6 = live;
	loop {
		let t7 = splat(4294967295u32);
		let t8 = cne_r(x7, t7);
		t6 = t6 & t8;
		if !any(&t6) { break; }
		let mut t9 = Z2;
		let t10: R<2>;
		let t11 = bits(&t6);
		if t11.count_ones() <= 2 {
			let t12 = words2(x7);
			let mut t13 = [0u32; 8];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i634a554b1170625f(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t12[j]);
				t13[j] = vgetq_lane_u32::<0>(t15[0]);
			}
			t10 = regs2(t13);
		} else {
			let t16: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
			let t17: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
			let t18 = cat_w(lo(t16), lo(t17));
			let t19 = splat64(x0b as usize as u64) + t18;
			let t20 = cat_w(lo(t19), hi(t19));
			t10 = i221d7c11e4a5eef4(l, lid0, t6, t20, x7);
		}
		let t21 = !t10;
		let t22 = t6 & t21;
		if any(&t22) {
			t9 = t9 | t22;
		}
		let t23: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t6[r], live[r]), t9[r])));
		if any(&t23) {
			let t24 = ix_on(t23, t0);
			let t25 = ld_u64(x0b.wrapping_add(168u64 as usize) as *const u8, t24, 200);
			let t26 = sx64(x3);
			let t27 = x6;
			x6 = x6 - t23;
			let t28 = sx64(t27);
			let t29 = cat_w(lo(x2), Z2);
			let t30 = cat_w(lo(x7), Z2);
			i571f21e067fb231a(l, lid0, t23, x1b, x1i, 2u32, t25, t29, t26, (-1i32) as i64, t28, t30);
			let mut t31 = t23;
			loop {
				x8 = iaa7e349438f01c96(l, lid0, t31, x0b, x0i, x1b, x1i, x7, &mut (*x5));
				let t32 = cne_r(x8, t7);
				let t33 = t31 & t32;
				{
					res = bsl_r(t33, x8, res);
					live = live & !t33;
				}
				t31 = t31 & live;
				if any(&t31) {
					let t34 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					t31 = t31 & t34;
				}
				if !any(&t31) { break; }
			}
		}
		let t35 = t6 & live;
		let t36: R<2>;
		let t37 = bits(&t35);
		if t37.count_ones() <= 2 {
			let t38 = words2(x4);
			let t39 = words2(x7);
			let mut t40 = [0u32; 8];
			let mut t41 = t37;
			while t41 != 0 {
				let j = t41.trailing_zeros() as usize;
				t41 &= t41 - 1;
				let t42 = i7bd3ed22fae52435(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t38[j], t39[j]);
				t40[j] = vgetq_lane_u32::<0>(t42[0]);
			}
			t36 = regs2(t40);
		} else {
			let t43: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
			let t44: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
			let t45 = cat_w(lo(t43), lo(t44));
			let t46 = splat64(x0b as usize as u64) + t45;
			let t47 = cat_w(lo(t46), hi(t46));
			t36 = ib76dbaa90689c1a3(l, lid0, t35, t47, x4, x7);
		}
		x7 = bsl_r(t35, t36, x7);
		t6 = t6 & live;
	}
	if any(&live) {
		let t48 = splat(4294967295u32);
		res = bsl_r(live, t48, res);
		live = live & !live;
	}
	res
}

/// `consolidate_enckeys_items_inner`.
pub(super) unsafe fn i44adf90416797d19(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i5d9fea6a4043207c(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i5d9fea6a4043207c(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `delta_touch`.
#[inline]
pub(super) unsafe fn i44c231b308580042(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32) {
	let mut live = k;
	let t0 = ne64(x0, splat64(0u64));
	let t1 = live & t0;
	{
		let t2 = splat(x1);
		let t3 = i53c6808f93654530(l, lid0, t1, x0, t2);
	}
}

/// `wv_list`.
pub(super) unsafe fn i44c9d32aa4862b75(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(4u32);
	let t1 = t0 * x2;
	let t2 = splat((x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned());
	let t3 = t2 + t1;
	let t4 = ix_on(live, t3);
	res = ld_u32(x0 as *const u8, t4, 1);
	return res;
}

/// `span_set`.
pub(super) unsafe fn i44cba45c1a449cc7(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: u32) {
	let mut x5: i64 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x5 = (x1 & (!x4.wrapping_sub(1u32))) as i64;
	let t0: i32;
	if ((x3) == (0u32)) {
		t0 = 0i32;
	} else {
		t0 = (x2 as i64).wrapping_sub(x5).checked_div(x4 as i64).unwrap_or(0) as i32;
	}
	(x0.wrapping_add((x1 as u64) as usize) as *mut i32).write_unaligned(t0);
	(x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(x3);
}

/// `order_open_items_inner`.
pub(super) unsafe fn i4507cc502b7496da(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i34a60ddd1d2ce5d7(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i34a60ddd1d2ce5d7(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `own_of`.
pub(super) unsafe fn i4530879dc9913d28(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: *const u8) -> [[u8; 72]; 8] {
	let mut x2 = [[0u8; 72]; 8];
	let mut live = k;
	let mut res: [[u8; 72]; 8] = [[0u8; 72]; 8];
	if !any(&live) { return res; }
	let t0 = splat64(x1 as usize as u64);
	let t1 = iota(0u32);
	let t2 = words2(t1);
	stj_u64(live, t0, |j| ((x2.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 72));
	let t3 = id485d043f084d5f2(l, lid0, live, 560u32);
	let t4 = splat64(x1.wrapping_add((t3 as u64) as usize) as usize as u64);
	let t5 = words2(t1);
	stj_u64(live, t4, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t5[j] as usize * 72));
	let t6 = splat((x1.wrapping_add(336usize) as *const u64).read_unaligned() as u32);
	let t7 = words2(t1);
	stj_u32(live, t6, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t7[j] as usize * 72));
	let t8 = iota(x0i);
	let t9 = ix_on(live, t8);
	let t10 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t9, 40);
	let t11 = ia57580007c500a69(l, lid0, live, x1, t10);
	let t12 = ix_on(live, t1);
	let t13 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(60u64 as usize) as *const u8, t12, 64);
	let t14 = words2(t1);
	stj_u32(live, t13, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(20u64 as usize) as *mut u8).add(t14[j] as usize * 72));
	let t15 = ix_on(live, t8);
	let t16 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t15, 40);
	let t17 = t16 + splat64(12u64);
	let t18 = lda_u32(t17, live);
	let t19 = Z2;
	let t20 = cne_r(t18, t19);
	let t21: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t20[r])));
	let t22 = words2(t1);
	stj_u8(live, t21, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t22[j] as usize * 72));
	let t23 = words2(live);
	for j in 0..8 { if t23[j] != 0 { core::ptr::copy((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(40)), ((x2.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(72)) as *mut u8, 40); } }
	for j in 0..8 { { res[j] = (((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(72)) as *const [u8; 72]).read_unaligned(); } }
	return res;
}

/// `clif_rel_group_row`.
pub(super) unsafe fn i45359ba2581b44fa(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32, x2: R<2>, x3: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x25] = [Z2; 19];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = 0u32;
	let t0 = Z2;
	x5 = t0;
	x6 = t0;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	let t1 = x0 + splat64(x4.wrapping_add(112u32) as u64);
	x7 = lda_u32(t1, live);
	x8 = x7;
	x9 = x4.wrapping_add(112u32);
	x10 = x9 & (18446744073709551608u64 as u32);
	let t2 = splat(8u32);
	x11 = x8 * t2;
	let t3 = splat(x10);
	x12 = t3 + x11;
	x13 = x5;
	let t4 = splat(120u32);
	x14 = x13 * t4;
	x15 = x12 + x14;
	let t5 = splat(40u32);
	let t6 = x15 + t5;
	let t7: R<2> = lo(t6);
	let t8 = x0 + cat_w(t7, Z2);
	x16 = lda_u32(t8, live);
	x17 = x16;
	x18 = x15 + t5;
	let t9 = splat(18446744073709551612u64 as u32);
	x19 = x18 & t9;
	let t10 = splat(4u32);
	x20 = x17 * t10;
	x21 = x19 + x20;
	x22 = x6;
	x23 = x22 * t10;
	x24 = x21 + x23;
	let t11: R<2> = lo(x24);
	let t12 = x0 + cat_w(t11, Z2);
	x25 = lda_u32(t12, live);
	res = x25;
	return res;
}

/// `layer_of`.
pub(super) unsafe fn i4560adcb0cc2c4fa(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> [[u8; 80]; 8] {
	let mut x3 = [[0u8; 80]; 8];
	let mut x2: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: [[u8; 80]; 8] = [[0u8; 80]; 8];
	if !any(&live) { return res; }
	x2 = if760e5411abc21d8(l, lid0, live, x0, x1);
	let t0 = id5db5c6602de181a(l, lid0, live, x0);
	let t1 = splat64(t0 as usize as u64);
	let t2 = iota(0u32);
	let t3 = words2(t2);
	stj_u64(live, t1, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize) as *mut u8).add(t3[j] as usize * 80));
	let t4 = idd17666eae9f8eed(l, lid0, live, x2);
	if t4 {
		let t5 = splat(if 1i32 != 0 { 1 } else { 0 });
		let t6 = words2(t2);
		stj_u8(live, t5, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(64u64 as usize) as *mut u8).add(t6[j] as usize * 80));
		let t7 = splat64(x2 as usize as u64);
		let t8 = words2(t2);
		stj_u64(live, t7, |j| ((x3.as_mut_ptr() as *const u8) as *mut u8).add(t8[j] as usize * 80));
		let t9 = splat64(x2 as usize as u64);
		let t10 = words2(t2);
		stj_u64(live, t9, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t10[j] as usize * 80));
		let t11 = splat64(x2 as usize as u64);
		let t12 = words2(t2);
		stj_u64(live, t11, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t12[j] as usize * 80));
		let t13 = ia1d39e564367d042(l, lid0, live, x2);
		let t14 = splat(t13);
		let t15 = words2(t2);
		stj_u32(live, t14, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *mut u8).add(t15[j] as usize * 80));
		let t16 = ix_on(live, t2);
		let t17 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t16, 80);
		let t18 = splat64(x0 as usize as u64);
		let t19 = ic22eaedf5ac4dfc6(l, lid0, live, t18, t17);
		let t20 = words2(t2);
		stj_u32(live, t19, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *mut u8).add(t20[j] as usize * 80));
		let t21 = ix_on(live, t2);
		let t22 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t21, 80);
		let t23 = ib982d6185cf64269(l, lid0, live, x2);
		let t24 = splat(t23);
		let t25 = t22 + t24;
		let t26 = words2(t2);
		stj_u32(live, t25, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *mut u8).add(t26[j] as usize * 80));
		let t27 = splat((x2.wrapping_add(344usize) as *const u32).read_unaligned());
		let t28 = words2(t2);
		stj_u32(live, t27, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as *mut u8).add(t28[j] as usize * 80));
		let t29 = splat((x2.wrapping_add(348usize) as *const u32).read_unaligned());
		let t30 = words2(t2);
		stj_u32(live, t29, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(60u64 as usize) as *mut u8).add(t30[j] as usize * 80));
		let t31 = splat64(x2.wrapping_add(344usize).wrapping_add(48usize) as usize as u64);
		let t32 = words2(t2);
		stj_u64(live, t31, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t32[j] as usize * 80));
		let t33 = splat64(0u64);
		let t34 = words2(t2);
		stj_u64(live, t33, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t34[j] as usize * 80));
		let t35 = Z2;
		let t36 = words2(t2);
		stj_u32(live, t35, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t36[j] as usize * 80));
		for j in 0..8 { { res[j] = (((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
		return res;
	}
	let t37 = splat(if 0i32 != 0 { 1 } else { 0 });
	let t38 = words2(t2);
	stj_u8(live, t37, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(64u64 as usize) as *mut u8).add(t38[j] as usize * 80));
	let t39 = splat64(x2.wrapping_add((x2.wrapping_add(336usize) as *const u64).read_unaligned() as usize) as usize as u64);
	let t40 = words2(t2);
	stj_u64(live, t39, |j| ((x3.as_mut_ptr() as *const u8) as *mut u8).add(t40[j] as usize * 80));
	let t41 = splat64(x2.wrapping_add((x2.wrapping_add(344usize) as *const u64).read_unaligned() as usize) as usize as u64);
	let t42 = words2(t2);
	stj_u64(live, t41, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t42[j] as usize * 80));
	let t43 = splat64(x2.wrapping_add((x2.wrapping_add(352usize) as *const u64).read_unaligned() as usize) as usize as u64);
	let t44 = words2(t2);
	stj_u64(live, t43, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t44[j] as usize * 80));
	let t45 = ix_on(live, t2);
	let t46 = ld_u64((x3.as_mut_ptr() as *const u8) as *const u8, t45, 80);
	let t47 = ied1a1717c6a5b3c8(l, lid0, live, t46);
	let t48 = words2(t2);
	stj_u32(live, t47, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *mut u8).add(t48[j] as usize * 80));
	let t49 = splat((x2.wrapping_add(444usize) as *const u32).read_unaligned());
	let t50 = words2(t2);
	stj_u32(live, t49, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t50[j] as usize * 80));
	let t51 = ix_on(live, t2);
	let t52 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t51, 80);
	let t53 = Z2;
	let t54 = cne_r(t52, t53);
	let t55 = splat(if (x2.wrapping_add(392usize) as *const u64).read_unaligned() != 0u64 { u32::MAX } else { 0 });
	let t56 = t54 & t55;
	let mut t57 = Z4;
	let t58 = live & t56;
	let t59 = live & !t56;
	{
		let t60 = splat64(x2.wrapping_add((x2.wrapping_add(392usize) as *const u64).read_unaligned() as usize) as usize as u64);
		t57 = bsl_w(t58, t60, t57);
	}
	{
		let t61 = splat64(0u64);
		t57 = bsl_w(t59, t61, t57);
	}
	let t62 = words2(t2);
	stj_u64(live, t57, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t62[j] as usize * 80));
	let t63 = i6660b36bab760404(l, lid0, live, x2);
	let t64 = splat(t63);
	let t65 = words2(t2);
	stj_u32(live, t64, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *mut u8).add(t65[j] as usize * 80));
	let t66 = ix_on(live, t2);
	let t67 = ld_u64((x3.as_mut_ptr() as *const u8) as *const u8, t66, 80);
	let t68 = t67 + splat64(4u64);
	let t69 = lda_u32(t68, live);
	let t70 = splat(64u32);
	let t71 = t69 & t70;
	let t72 = cne_r(t71, t53);
	let mut t73 = Z2;
	let t74 = live & t72;
	let t75 = live & !t72;
	if any(&t74) {
		let t76 = ix_on(t74, t2);
		let t77 = ld_u64((x3.as_mut_ptr() as *const u8) as *const u8, t76, 80);
		let t78 = t77 + splat64(208u64);
		let t79 = lda_u32(t78, t74);
		t73 = bsl_r(t74, t79, t73);
	}
	{
		let t80 = splat(4294967295u32);
		t73 = bsl_r(t75, t80, t73);
	}
	let t81 = words2(t2);
	stj_u32(live, t73, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *mut u8).add(t81[j] as usize * 80));
	let t82 = splat((x2.wrapping_add(432usize) as *const u32).read_unaligned());
	let t83 = words2(t2);
	stj_u32(live, t82, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as *mut u8).add(t83[j] as usize * 80));
	let t84 = splat((x2.wrapping_add(436usize) as *const u32).read_unaligned());
	let t85 = words2(t2);
	stj_u32(live, t84, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(60u64 as usize) as *mut u8).add(t85[j] as usize * 80));
	let t86 = splat64(x2.wrapping_add(432usize).wrapping_add(48usize) as usize as u64);
	let t87 = words2(t2);
	stj_u64(live, t86, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t87[j] as usize * 80));
	for j in 0..8 { { res[j] = (((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
	return res;
}

/// `consolidate_seal_items_n`.
#[inline]
pub(super) unsafe fn i45687c8a530cd5f2(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `wv_present`.
pub(super) unsafe fn i458db133558967a3(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2b: *const u8, x2i: u32, x3: R<2>, x4: R<2>, x5: R<2>, x6: R<2>, x7: R<2>) -> R<2> {
	let mut x9: [R<4>; 16] = [Z4; 16];
	let mut x10: u32 = 0;
	let [mut x8, mut x11, mut x12] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iac98e9ce7091c25a(l, lid0, live, x1, x3, 1u32);
	let t1 = splat(1u32);
	x8 = t0 - t1;
	let t2 = iffc1a83b28f522b4(l, lid0, live, x2b, x2i);
	let t3 = live & t2;
	let mut t4: R<2> = t2;
	if any(&t3) {
		let t5 = i5cd11f402423fe4f(l, lid0, t3, x0, x1, x3, x5, x6, x8);
		let t6 = iota(x2i);
		let t7 = ix_on(t3, t6);
		let t8 = ld_u32(x2b.wrapping_add(40u64 as usize) as *const u8, t7, 88);
		let t9: R<2> = lo(t8);
		let t10 = ge64s(t5, cat_w(t9, Z2));
		t4 = bsl_r(t3, t10, t4);
	}
	let t11 = live & t4;
	{
		let t12 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t11, t12, res);
		live = live & !t11;
	}
	if any(&live) {
		x10 = 0u32;
		let mut t13 = live;
		loop {
			let t14 = splat(x10);
			let t15 = clt_r(t14, x8);
			t13 = t13 & t15;
			if !any(&t13) { break; }
			let t16 = splat(x10);
			let t17 = i5cd11f402423fe4f(l, lid0, t13, x0, x1, x3, x5, x6, t16);
			let t18 = (x10 as u64).wrapping_mul(8u64) as usize / 8;
			x9[t18] = bsl_w(t13, t17, x9[t18]);
			let t19 = t13 & live;
			let t20 = x10;
			x10 = x10.wrapping_add(1u32);
		}
		x11 = idcbaadc8d0df0ee9(l, lid0, live, x0, x1, x2b, x2i, x4, &mut x9, x8);
		let t21 = Z2;
		let t22 = ceq_r(x11, t21);
		let t23 = splat(2147483648u32);
		let t24 = x11 & t23;
		let t25 = cne_r(t24, t21);
		let t26 = t22 | t25;
		let t27 = live & t26;
		{
			let t28 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t27, t28, res);
			live = live & !t27;
		}
		if any(&live) {
			let t29 = splat(268435455u32);
			let t30 = x11 & t29;
			x12 = t30 - t1;
			let t31 = live & x7;
			let mut t32: R<2> = x7;
			if any(&t31) {
				let t33: R<2>;
				let t34 = bits(&t31);
				if t34.count_ones() <= 2 {
					let t35 = words2(x4);
					let mut t36 = [0u32; 8];
					let mut t37 = t34;
					while t37 != 0 {
						let j = t37.trailing_zeros() as usize;
						t37 &= t37 - 1;
						let t38 = i96e579cacd6ed857(l, lid0, splat(u32::MAX), (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t35[j]);
						t36[j] = t38;
					}
					t33 = regs2(t36);
				} else {
					t33 = id2bda353cec2ecde(l, lid0, t31, x2b, x2i, x4);
				}
				let t39 = cge_r(x12, t33);
				t32 = bsl_r(t31, t39, t32);
			}
			let t40 = live & t32;
			let mut t41: R<2> = t32;
			if any(&t40) {
				let t42: R<2>;
				let t43 = bits(&t40);
				if t43.count_ones() <= 2 {
					let t44 = words2(x4);
					let mut t45 = [0u32; 8];
					let mut t46 = t43;
					while t46 != 0 {
						let j = t46.trailing_zeros() as usize;
						t46 &= t46 - 1;
						let t47 = i88757a78aa575d89(l, lid0, splat(u32::MAX), (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t44[j]);
						t45[j] = t47;
					}
					t42 = regs2(t45);
				} else {
					t42 = ie6a3b9b1f90e0f17(l, lid0, t40, x2b, x2i, x4);
				}
				let t48 = clt_r(x12, t42);
				t41 = bsl_r(t40, t48, t41);
			}
			let t49 = live & t41;
			let mut t50: R<2> = t41;
			if any(&t49) {
				let t51: R<4>;
				let t52 = bits(&t49);
				if t52.count_ones() <= 2 {
					let t53 = words4(x0);
					let t54 = words2(x4);
					let mut t55 = [0u32; 16];
					let mut t56 = t52;
					while t56 != 0 {
						let j = t56.trailing_zeros() as usize;
						t56 &= t56 - 1;
						let t57 = i1ad727a5708afe63(l, lid0, splat(u32::MAX), ((t53[8 + j] as u64) << 32 | t53[j] as u64) as usize as *const u8, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t54[j]);
						let t58: u64 = t57 as usize as u64;
						t55[j] = t58 as u32;
						t55[8 + j] = (t58 >> 32) as u32;
					}
					t51 = regs4(t55);
				} else {
					t51 = ie66122626463e28e(l, lid0, t49, x0, x2b, x2i, x4);
				}
				let t59: R<2>;
				let t60 = bits(&t49);
				if t60.count_ones() <= 2 {
					let t61 = words4(t51);
					let t62 = words2(x12);
					let mut t63 = [0u32; 8];
					let mut t64 = t60;
					while t64 != 0 {
						let j = t64.trailing_zeros() as usize;
						t64 &= t64 - 1;
						let t65 = i529b6981f76f2f69(l, lid0, splat(u32::MAX), ((t61[8 + j] as u64) << 32 | t61[j] as u64) as usize as *const u8, t62[j]);
						t63[j] = t65 as u32;
					}
					t59 = regs2(t63);
				} else {
					t59 = i3a9a1e2bf6fa96be(l, lid0, t49, t51, x12);
				}
				let t66 = splat(0i32 as u32);
				let t67: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(t59[r]), vreinterpretq_s32_u32(t66[r]))));
				t50 = bsl_r(t49, t67, t50);
			}
			res = bsl_r(live, t50, res);
			live = live & !live;
		}
	}
	res
}

/// `delta_runs_shape_like`.
pub(super) unsafe fn i45fa684c90fd0cc6(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8) {
	let mut x2: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x2 = 0u32;
	loop {
		if !(x2 < 128u32.checked_div(4u32).unwrap_or(0)) { break; }
		(x0.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x2)) as u64) as usize) as *mut u32).write_unaligned((x1.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x2)) as u64) as usize) as *const u32).read_unaligned());
		let t0 = x2;
		x2 = x2.wrapping_add(1u32);
	}
}

/// `own_live`.
pub(super) unsafe fn i46e8369a64d201c9(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3b: *const u8, x3i: u32, x4: R<2>) -> R<2> {
	let mut x7: u32 = 0;
	let mut x6 = Z2;
	let mut x5 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i97aba4e36655b56f(l, lid0, live, x3b, x3i, x4);
	let t1 = !t0;
	let t2 = live & t1;
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		x5 = i3ce62223eb65716c(l, lid0, live, x3b, x3i, x4);
		x6 = x1;
		let mut t4 = live;
		loop {
			let t5 = cne_r(x6, x2);
			t4 = t4 & t5;
			if !any(&t4) { break; }
			let t6 = ief9a5e5d927dcf60(l, lid0, t4, x0, x6);
			let t7 = i6462ef23ed64044e(l, lid0, t4, t6.as_ptr() as *const u8, 0u32, x3b, x3i, x5, x4);
			let t8 = t4 & t7;
			{
				let t9 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t8, t9, res);
				live = live & !t8;
			}
			let t10 = t4 & live;
			if any(&t10) {
				let t11 = iota(0u32);
				let t12 = ix_on(t10, t11);
				x6 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t12, 80);
			}
			let t13 = t4 & live;
			t4 = t4 & live;
		}
		if any(&live) {
			let t14 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t14, res);
			live = live & !live;
		}
	}
	res
}

/// `layer_end`.
pub(super) unsafe fn i46ef57e543a83427(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut x2 = Z2;
	let mut x1 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(336u64);
	let t1 = lda_u64(t0, live);
	x1 = x0 + t1;
	let t2 = addrs_w(x1, live);
	let t3 = x0 + splat64(444u64);
	x2 = lda_u32(t3, live);
	let t4 = Z2;
	let t5 = ceq_r(x2, t4);
	let t6 = x0 + splat64(392u64);
	let t7 = lda_u64(t6, live);
	let t8 = eq64(t7, splat64(0u64));
	let t9 = t5 | t8;
	let t10 = live & t9;
	if any(&t10) {
		let t11: R<2>;
		let t12 = bits(&t10);
		if t12.count_ones() <= 2 {
			let t13 = words4(x1);
			let mut t14 = [0u32; 8];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i75e0822080ef6781(l, lid0, splat(u32::MAX), ((t13[8 + j] as u64) << 32 | t13[j] as u64) as usize as *const u8);
				t14[j] = t16;
			}
			t11 = regs2(t14);
		} else {
			t11 = iab637e69ae2fad5d(l, lid0, t10, x1);
		}
		res = bsl_r(t10, t11, res);
		live = live & !t10;
	}
	if any(&live) {
		let t17: R<2>;
		let t18 = bits(&live);
		if t18.count_ones() <= 2 {
			let t19 = words4(x1);
			let mut t20 = [0u32; 8];
			let mut t21 = t18;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = i155e2e3d3c310fd2(l, lid0, splat(u32::MAX), ((t19[8 + j] as u64) << 32 | t19[j] as u64) as usize as *const u8);
				t20[j] = t22;
			}
			t17 = regs2(t20);
		} else {
			t17 = ied1a1717c6a5b3c8(l, lid0, live, x1);
		}
		let t23 = x0 + splat64(392u64);
		let t24 = lda_u64(t23, live);
		let t25 = x0 + t24;
		let t26 = splat(2u32);
		let t27 = ceq_r(x2, t26);
		let mut t28 = Z2;
		let t29 = live & t27;
		let t30 = live & !t27;
		{
			let t31 = splat(4u32);
			t28 = bsl_r(t29, t31, t28);
		}
		{
			let t32 = splat(4u32);
			t28 = bsl_r(t30, t32, t28);
		}
		let t33: R<2> = lo(t28);
		let t34 = t25 + cat_w(t33, Z2);
		let t35 = lda_u32(t34, live);
		let t36 = t17 + t35;
		res = bsl_r(live, t36, res);
		live = live & !live;
	}
	res
}

/// `wave_gate_pick_items_inner`.
pub(super) unsafe fn i4717e8ba498c49ca(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i8cc4a3385e38cb12(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i8cc4a3385e38cb12(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `order_passes_more`.
pub(super) unsafe fn i4756511ec015e010(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> bool {
	let mut x7: *const u8 = core::ptr::null();
	let mut x6_108: u32 = 0;
	let mut x6_128: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	let t0 = i8ad9f81663debd9f(l, lid0, splat(u32::MAX), arg0, x1, x2);
	x6_108 = (t0.as_ptr().wrapping_add(108) as *const u32).read_unaligned();
	x6_128 = (t0.as_ptr().wrapping_add(128) as *const u32).read_unaligned();
	x7 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i0ae9de9c8bf4cb17(l, lid0, x7, x6_128, x6_108);
	return res;
}

/// `ic_lower_bound`.
pub(super) unsafe fn i47ada9de22539ade(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>) -> R<2> {
	let [mut x2, mut x3, mut x4] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	x2 = Z2;
	x3 = ia91eaf7b013fae08(l, lid0, live, x0);
	let mut t0 = live;
	loop {
		let t1 = clt_r(x2, x3);
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let t2 = x2 + x3;
		x4 = R(core::array::from_fn(|r| vshlq_u32(t2[r], vdupq_n_s32(-1))));
		let t3: R<4>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let t5 = words4(x0);
			let t6 = words2(x4);
			let mut t7 = [0u32; 16];
			let mut t8 = t4;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i858d8ff0e83197a8(l, lid0, splat(u32::MAX), ((t5[8 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, t6[j]);
				let t10: u64 = t9 as u64;
				t7[j] = t10 as u32;
				t7[8 + j] = (t10 >> 32) as u32;
			}
			t3 = regs4(t7);
		} else {
			t3 = i9429ea1a8ac414d9(l, lid0, t0, x0, x4);
		}
		let t11 = lt64s(t3, x1);
		let t12 = t0 & t11;
		{
			let t13 = splat(1u32);
			let t14 = x4 + t13;
			x2 = bsl_r(t12, t14, x2);
		}
		let t15 = t0 & !t11;
		{
			x3 = bsl_r(t15, x4, x3);
		}
	}
	res = x2;
	return res;
}

/// `consolidate_sketch_items_inner`.
pub(super) unsafe fn i47da70309e804197(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ie5dd1d3cf259bf2d(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ie5dd1d3cf259bf2d(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `drop_parts_drop_items_n`.
#[inline]
pub(super) unsafe fn i47ee47e1a735a2b7(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `by_cols`.
pub(super) unsafe fn i4826cab66bce2f14(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>) -> R<2> {
    let a0: u32 = (x0.wrapping_add(96usize) as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let [mut x4, mut x5] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if x3 < a0 { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let t2: u32 = (x0.wrapping_add(80usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		let t3 = splat(t2);
		x4 = i594446d77c34e6b4(l, lid0, t0, x0, x1, t3);
		let t4: u32 = (x0.wrapping_add(80usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		let t5 = splat(t4);
		x5 = i594446d77c34e6b4(l, lid0, t0, x0, x2, t5);
		let t6 = ne64(x4, x5);
		let t7 = t0 & t6;
		{
			let t8 = lt64s(x4, x5);
			res = bsl_r(t7, t8, res);
			live = live & !t7;
		}
		let t9 = t0 & live;
		let t10 = x3;
		x3 = x3.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t11 = clt_r(x1, x2);
		res = bsl_r(live, t11, res);
		live = live & !live;
	}
	res
}

/// `chains_scan_items_n`.
#[inline]
pub(super) unsafe fn i4842ca45fcc05a3d(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `ix_ordered`.
#[inline]
pub(super) unsafe fn i484e05a42db164fa(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let t0 = i7742afe5b101574c(l, lid0, live, x0, x1, x2);
	res = (x0.wrapping_add((t0.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() != 0u32;
	return res;
}

/// `wv_row_hash`.
pub(super) unsafe fn i48605053ba384399(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: R<2>, x8: R<2>, x9: R<2>) -> R<2> {
	let mut x11: u32 = 0;
	let mut x10 = Z2;
	let mut x12 = Z4;
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(2654435769u32);
	x10 = t0 ^ x9;
	x11 = 0u32;
	let mut t1 = live;
	loop {
		let t2: R<2>;
		let t3 = bits(&t1);
		if t3.count_ones() <= 2 {
			let t4 = words2(x8);
			let mut t5 = [0u32; 8];
			let mut t6 = t3;
			while t6 != 0 {
				let j = t6.trailing_zeros() as usize;
				t6 &= t6 - 1;
				let t7 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), x1, t4[j]);
				t5[j] = t7;
			}
			t2 = regs2(t5);
		} else {
			let t8 = splat64(x1 as usize as u64);
			t2 = icbe997ebadc373c4(l, lid0, t1, t8, x8);
		}
		let t9 = splat(x11);
		let t10 = clt_r(t9, t2);
		t1 = t1 & t10;
		if !any(&t1) { break; }
		x12 = i0c503402f0b57250(l, lid0, t1, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x11);
		let t11: R<2> = lo(x12);
		let t12 = x10 ^ t11;
		let t13 = splat(2246822519u32);
		let t14 = t12 * t13;
		x10 = bsl_r(t1, t14, x10);
		let t15 = shr64(x12, 32u64 as u32);
		let t16: R<2> = lo(t15);
		let t17 = x10 ^ t16;
		let t18 = splat(3266489917u32);
		let t19 = t17 * t18;
		x10 = bsl_r(t1, t19, x10);
		let t20 = t1 & live;
		let t21 = x11;
		x11 = x11.wrapping_add(1u32);
	}
	let t22: R<2> = R(core::array::from_fn(|r| vshlq_u32(x10[r], vnegq_s32(vdupq_n_s32((15u32 & 31) as i32)))));
	res = x10 ^ t22;
	return res;
}

/// `ukl_stc_u64`.
pub(super) unsafe fn i488ccdf68f33ad5e(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: R<4>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat64(x0 as usize as u64) + x1;
	let t1 = splat(7u32);
	let t2 = lo(t0) & t1;
	let t3 = Z2;
	let t4 = ceq_r(t2, t3);
	let t5: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if 1i32 != 0 { u32::MAX } else { 0 }), t4[r])));
	let t6 = live & t5;
	{
		let t7 = cat_w(t6, t6);
		let t8 = x1 & t7;
		let t9 = splat64(x0 as usize as u64) + t8;
		sta_u64(t9, t6, x2);
	}
	let t10 = live & !t5;
	{
		let t11 = bits(&t10);
		if t11.count_ones() <= 2 {
			let t12 = words4(x1);
			let t13 = words4(x2);
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				i4eeba803173490f2(l, lid0, splat(u32::MAX), x0, (t12[8 + j] as u64) << 32 | t12[j] as u64, (t13[8 + j] as u64) << 32 | t13[j] as u64, 64u32);
			}
		} else {
			ia6dfdb76760e17b9(l, lid0, t10, x0, x1, x2, 64u32);
		}
	}
}

/// `wv_own_set_chain`.
pub(super) unsafe fn i48b4841372ac79e4(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let [mut x1, mut x2, mut x3, mut x4] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t1, 88);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t3, 88);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t5, 88);
	let t7 = Z2;
	let t8 = i3440cf059c1b5924(l, lid0, live, t4, t6, t7);
	let t9: R<2> = lo(t8);
	let t10 = t2 + cat_w(t9, Z2);
	x1 = lda_u32(t10, live);
	let t11 = ix_on(live, t0);
	let t12 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t11, 88);
	let t13 = ix_on(live, t0);
	let t14 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t13, 88);
	let t15 = ix_on(live, t0);
	let t16 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t15, 88);
	let t17 = i3235ebf0dfd9f4aa(l, lid0, live, t16, x1);
	let t18 = splat(24u32);
	let t19 = t17 + t18;
	let t20: R<2> = lo(t19);
	let t21 = t14 + cat_w(t20, Z2);
	let t22 = lda_u32(t21, live);
	x2 = i72803df6c5acb82f(l, lid0, live, t12, x1, t22);
	let t23 = ix_on(live, t0);
	let t24 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t23, 88);
	let t25 = i57573a10148c7564(l, lid0, live, t24, x2);
	let t26 = splat(6u32);
	let t27 = cne_r(t25, t26);
	let t28 = live & !t27;
	let mut t29: R<2> = t27;
	if any(&t28) {
		let t30 = ix_on(t28, t0);
		let t31 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t30, 88);
		let t32: R<2>;
		let t33 = bits(&t28);
		if t33.count_ones() <= 2 {
			let t34 = words4(t31);
			let t35 = words2(x2);
			let mut t36 = [0u32; 8];
			let mut t37 = t33;
			while t37 != 0 {
				let j = t37.trailing_zeros() as usize;
				t37 &= t37 - 1;
				let t38 = i6e4935fbf878fea9(l, lid0, splat(u32::MAX), ((t34[8 + j] as u64) << 32 | t34[j] as u64) as usize as *const u8, t35[j]);
				t36[j] = if t38 { u32::MAX } else { 0 };
			}
			t32 = regs2(t36);
		} else {
			t32 = ib20786128e90e4c4(l, lid0, t28, t31, x2);
		}
		t29 = bsl_r(t28, t32, t29);
	}
	let t39 = live & t29;
	{
		let t40 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t39, t40, res);
		live = live & !t39;
	}
	if any(&live) {
		let t41 = ix_on(live, t0);
		let t42 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t41, 88);
		let t43 = ix_on(live, t0);
		let t44 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t43, 88);
		let t45: R<2>;
		let t46 = bits(&live);
		if t46.count_ones() <= 2 {
			let t47 = words4(t44);
			let t48 = words2(x2);
			let mut t49 = [0u32; 8];
			let mut t50 = t46;
			while t50 != 0 {
				let j = t50.trailing_zeros() as usize;
				t50 &= t50 - 1;
				let t51 = i363b06b5ed58c25c(l, lid0, splat(u32::MAX), ((t47[8 + j] as u64) << 32 | t47[j] as u64) as usize as *const u8, t48[j]);
				t49[j] = t51;
			}
			t45 = regs2(t49);
		} else {
			t45 = id903ea0259d66032(l, lid0, live, t44, x2);
		}
		let t52: R<2>;
		let t53 = bits(&live);
		if t53.count_ones() <= 2 {
			let t54 = words4(t42);
			let t55 = words2(t45);
			let mut t56 = [0u32; 8];
			let mut t57 = t53;
			while t57 != 0 {
				let j = t57.trailing_zeros() as usize;
				t57 &= t57 - 1;
				let t58 = i2b9699e1792e407b(l, lid0, splat(u32::MAX), ((t54[8 + j] as u64) << 32 | t54[j] as u64) as usize as *const u8, t55[j]);
				t56[j] = vgetq_lane_u32::<0>(t58[0]);
			}
			t52 = regs2(t56);
		} else {
			t52 = i1a46d011370c78c3(l, lid0, live, t42, t45);
		}
		x3 = t52;
		let t59 = splat(4294967295u32);
		let t60 = ceq_r(x3, t59);
		let mut t61 = Z2;
		let t62 = live & t60;
		let t63 = live & !t60;
		{
			t61 = bsl_r(t62, t59, t61);
		}
		if any(&t63) {
			let t64 = ix_on(t63, t0);
			let t65 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t64, 88);
			let t66: R<2>;
			let t67 = bits(&t63);
			if t67.count_ones() <= 2 {
				let t68 = words4(t65);
				let t69 = words2(x3);
				let mut t70 = [0u32; 8];
				let mut t71 = t67;
				while t71 != 0 {
					let j = t71.trailing_zeros() as usize;
					t71 &= t71 - 1;
					let t72: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
					let t73 = i7c39b2c8a27be3d3(l, lid0, splat(u32::MAX), ((t68[8 + j] as u64) << 32 | t68[j] as u64) as usize as *const u8, t72, t69[j]);
					t70[j] = t73;
				}
				t66 = regs2(t70);
			} else {
				t66 = iefb6063232ccadc4(l, lid0, t63, t65, x0b.wrapping_add(40u64 as usize), x0i, x3);
			}
			t61 = bsl_r(t63, t66, t61);
		}
		x4 = t61;
		let t74 = cne_r(x4, t59);
		let t75 = live & t74;
		let mut t76: R<2> = t74;
		if any(&t75) {
			let t77 = ix_on(t75, t0);
			let t78 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t77, 88);
			let t79 = ix_on(t75, t0);
			let t80 = ld_u32(x0b.wrapping_add(40u64 as usize).wrapping_add(28u64 as usize) as *const u8, t79, 88);
			let t81 = splat(8u32);
			let t82 = t80 * t81;
			let t83 = t82 + x4;
			let t84: R<2>;
			let t85 = bits(&t75);
			if t85.count_ones() <= 2 {
				let t86 = words4(t78);
				let t87 = words2(t83);
				let mut t88 = [0u32; 8];
				let mut t89 = t85;
				while t89 != 0 {
					let j = t89.trailing_zeros() as usize;
					t89 &= t89 - 1;
					let t90 = icc4d9245d95b658a(l, lid0, splat(u32::MAX), ((t86[8 + j] as u64) << 32 | t86[j] as u64) as usize as *const u8, t87[j]);
					t88[j] = if t90 { u32::MAX } else { 0 };
				}
				t84 = regs2(t88);
			} else {
				t84 = i8012ae76150c141c(l, lid0, t75, t78, t83);
			}
			t76 = bsl_r(t75, t84, t76);
		}
		res = bsl_r(live, t76, res);
		live = live & !live;
	}
	res
}

/// `parts_put`.
#[inline]
pub(super) unsafe fn i48e67b186993ebd1(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: i64) {
	let mut live = k;
	if !any(&live) { return; }
	(x0.wrapping_add((336u32.wrapping_add(8u32.wrapping_mul(x1)) as u64) as usize) as *mut i64).write_unaligned(x2);
}

/// `layer_part`.
pub(super) unsafe fn i491086509b327e99(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>) -> R<2> {
	let [mut x2, mut x3, mut x4, mut x5] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 80);
	x2 = ied1a1717c6a5b3c8(l, lid0, live, t2);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 80);
	x3 = iab637e69ae2fad5d(l, lid0, live, t4);
	x4 = x3;
	let mut t5 = live;
	loop {
		let t6 = clt_r(x2, x3);
		t5 = t5 & t6;
		if !any(&t5) { break; }
		let t7 = x2 + x3;
		x5 = R(core::array::from_fn(|r| vshlq_u32(t7[r], vdupq_n_s32(-1))));
		let t8 = ix_on(t5, t0);
		let t9 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t8, 80);
		let t10: R<4>;
		let t11 = bits(&t5);
		if t11.count_ones() <= 2 {
			let t12 = words4(t9);
			let t13 = words2(x5);
			let mut t14 = [0u32; 16];
			let mut t15 = t11;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, t13[j], 0u32);
				t14[j] = vgetq_lane_u32::<0>(t16[0]);
				t14[8 + j] = vgetq_lane_u32::<0>(t16[2]);
			}
			t10 = regs4(t14);
		} else {
			let t17 = Z2;
			t10 = iafb2cfadabd7f763(l, lid0, t5, t9, x5, t17);
		}
		let t18 = lt64s(t10, x1);
		let t19 = t5 & t18;
		{
			let t20 = splat(1u32);
			let t21 = x5 + t20;
			x2 = bsl_r(t19, t21, x2);
		}
		let t22 = t5 & !t18;
		{
			x3 = bsl_r(t22, x5, x3);
		}
	}
	let t23 = clt_r(x2, x4);
	let t24 = live & t23;
	let mut t25: R<2> = t23;
	if any(&t24) {
		let t26 = ix_on(t24, t0);
		let t27 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t26, 80);
		let t28: R<4>;
		let t29 = bits(&t24);
		if t29.count_ones() <= 2 {
			let t30 = words4(t27);
			let t31 = words2(x2);
			let mut t32 = [0u32; 16];
			let mut t33 = t29;
			while t33 != 0 {
				let j = t33.trailing_zeros() as usize;
				t33 &= t33 - 1;
				let t34 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), ((t30[8 + j] as u64) << 32 | t30[j] as u64) as usize as *const u8, t31[j], 0u32);
				t32[j] = vgetq_lane_u32::<0>(t34[0]);
				t32[8 + j] = vgetq_lane_u32::<0>(t34[2]);
			}
			t28 = regs4(t32);
		} else {
			let t35 = Z2;
			t28 = iafb2cfadabd7f763(l, lid0, t24, t27, x2, t35);
		}
		let t36 = eq64(t28, x1);
		t25 = bsl_r(t24, t36, t25);
	}
	let mut t37 = Z2;
	let t38 = live & t25;
	let t39 = live & !t25;
	{
		t37 = bsl_r(t38, x2, t37);
	}
	{
		let t40 = splat(4294967295u32);
		t37 = bsl_r(t39, t40, t37);
	}
	res = t37;
	return res;
}

