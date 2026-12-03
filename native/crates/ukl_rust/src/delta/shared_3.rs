//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wv_xwalk`.
pub(super) unsafe fn i0c251c1cd50cb040(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: bool, x3: R<4>, x4: R<2>) -> R<2> {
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
					let t71 = i69f34b69342b8df9(l, lid0, t69, x0b, x0i, x1, x8, x2, x3, x4, t6);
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
					let t149 = i55753acde2b9461e(l, lid0, t95, x0b, x0i, x1, x5, x7);
					let t150 = bits(&t95);
					if t150.count_ones() <= 2 {
						let t151 = words2(x5);
						let t152 = words2(x12);
						let mut t153 = t150;
						while t153 != 0 {
							let j = t153.trailing_zeros() as usize;
							t153 &= t153 - 1;
							let t154: *const u8 = ((t149.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200));
							i7bd63c3f12c00107(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t154, t151[j], t152[j]);
						}
					} else {
						let t155 = iota(0u32);
						let t156: R<2> = R(core::array::from_fn(|r| vmulq_u32(t155[r], vdupq_n_u32(200))));
						let t157: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t155[r], vdupq_n_u32(200))));
						let t158 = cat_w(lo(t156), lo(t157));
						let t159 = splat64((t149.as_ptr() as *const u8) as usize as u64) + t158;
						let t160 = cat_w(lo(t159), hi(t159));
						i6b5c6028d9e8cefb(l, lid0, t95, x0b, x0i, t160, x5, x12);
					}
					x15 = i9a60df6b8741e415(l, lid0, t95, t149.as_ptr() as *const u8, 0u32);
					let mut t161 = t95;
					loop {
						let t162 = cne_r(x15, t7);
						t161 = t161 & t162;
						if !any(&t161) { break; }
						let mut t163 = Z2;
						let t164 = t161 & x9;
						let mut t165: R<2> = x9;
						if any(&t164) {
							let t166 = cge_r(x15, x11);
							let t167 = t164 & !t166;
							let mut t168: R<2> = t166;
							if any(&t167) {
								let t169 = ix_on(t167, t0);
								let t170 = ld_u64(x0b as *const u8, t169, 88);
								let t171 = ifd16ebe0544f57d1(l, lid0, t167, t170, x10, x15);
								let t172 = !t171;
								t168 = bsl_r(t167, t172, t168);
							}
							t165 = bsl_r(t164, t168, t165);
						}
						let t173 = t161 & t165;
						if any(&t173) {
							t163 = t163 | t173;
						}
						let t174: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t161[r], live[r]), t163[r])));
						if any(&t174) {
							let t175 = ifc2b43ec5d4d5bd0(l, lid0, t174, x0b, x0i, x1, x5, x7, x15);
							let t176 = !t175;
							let t177 = t174 & t176;
							if any(&t177) {
								t163 = t163 | t177;
							}
							let t178: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t174[r], live[r]), t163[r])));
							if any(&t178) {
								let t179 = cne_r(x12, t7);
								let t180 = t178 & t179;
								let mut t181: R<2> = t179;
								if any(&t180) {
									let t182 = ix_on(t180, t0);
									let t183 = ld_u64(x0b as *const u8, t182, 88);
									let t184 = ix_on(t180, t0);
									let t185 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t184, 88);
									let t186 = i5ad532ecfaf756f4(l, lid0, t180, t183, t185, x0b.wrapping_add(40u64 as usize), x0i, x5, x12, x7, x15, x13);
									let t187 = !t186;
									t181 = bsl_r(t180, t187, t181);
								}
								let t188 = t178 & t181;
								if any(&t188) {
									t163 = t163 | t188;
								}
								let t189: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t178[r], live[r]), t163[r])));
								if any(&t189) {
									let t190: R<2>;
									let t191 = bits(&t189);
									if t191.count_ones() <= 2 {
										let t192 = words2(x1);
										let t193 = words2(x15);
										let t194 = words4(x3);
										let t195 = words2(x4);
										let t196 = words2(x6);
										let mut t197 = [0u32; 8];
										let mut t198 = t191;
										while t198 != 0 {
											let j = t198.trailing_zeros() as usize;
											t198 &= t198 - 1;
											let t199 = ibb76d9f04fa9ab38(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t192[j], t193[j], 1i32, ((t194[8 + j] as u64) << 32 | t194[j] as u64) as usize as *const u8, t195[j], t196[j]);
											t197[j] = t199;
										}
										t190 = regs2(t197);
									} else {
										let t200 = splat(1i32 as u32);
										t190 = i4bf9c5552f1e3c80(l, lid0, t189, x0b, x0i, x1, x15, t200, x3, x4, x6);
									}
									x6 = bsl_r(t189, t190, x6);
									if x2 {
										res = bsl_r(t189, x6, res);
										live = live & !t189;
									}
								}
							}
						}
						let t201 = t161 & live;
						let t202 = i9a60df6b8741e415(l, lid0, t201, t149.as_ptr() as *const u8, 0u32);
						x15 = bsl_r(t201, t202, x15);
						t161 = t161 & live;
					}
					let t203 = t95 & live;
					if any(&t203) {
						let t204 = cne_r(x12, t7);
						let mut t205 = Z2;
						let t206 = t203 & t204;
						let t207 = t203 & !t204;
						if any(&t206) {
							let t208 = i69f34b69342b8df9(l, lid0, t206, x0b, x0i, x1, x12, x2, x3, x4, x6);
							t205 = bsl_r(t206, t208, t205);
						}
						{
							t205 = bsl_r(t207, x6, t205);
						}
						res = bsl_r(t203, t205, res);
						live = live & !t203;
					}
				}
			}
		}
		if any(&live) {
			let t209 = ix_on(live, t0);
			let t210 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t209, 88);
			let t211: R<2>;
			let t212 = bits(&live);
			if t212.count_ones() <= 2 {
				let t213 = words4(t210);
				let t214 = words2(x5);
				let mut t215 = [0u32; 8];
				let mut t216 = t212;
				while t216 != 0 {
					let j = t216.trailing_zeros() as usize;
					t216 &= t216 - 1;
					let t217: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
					let t218 = i7c39b2c8a27be3d3(l, lid0, splat(u32::MAX), ((t213[8 + j] as u64) << 32 | t213[j] as u64) as usize as *const u8, t217, t214[j]);
					t215[j] = t218;
				}
				t211 = regs2(t215);
			} else {
				t211 = iefb6063232ccadc4(l, lid0, live, t210, x0b.wrapping_add(40u64 as usize), x0i, x5);
			}
			x16 = t211;
			let t219 = cne_r(x16, t7);
			let t220 = live & t219;
			if any(&t220) {
				let t221: R<2>;
				let t222 = bits(&t220);
				if t222.count_ones() <= 2 {
					let t223 = words2(x16);
					let mut t224 = [0u32; 8];
					let mut t225 = t222;
					while t225 != 0 {
						let j = t225.trailing_zeros() as usize;
						t225 &= t225 - 1;
						let t226: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
						let t227 = i96e579cacd6ed857(l, lid0, splat(u32::MAX), t226, t223[j]);
						t224[j] = t227;
					}
					t221 = regs2(t224);
				} else {
					t221 = id2bda353cec2ecde(l, lid0, t220, x0b.wrapping_add(40u64 as usize), x0i, x16);
				}
				x17 = t221;
				let t228: R<2>;
				let t229 = bits(&t220);
				if t229.count_ones() <= 2 {
					let t230 = words2(x16);
					let mut t231 = [0u32; 8];
					let mut t232 = t229;
					while t232 != 0 {
						let j = t232.trailing_zeros() as usize;
						t232 &= t232 - 1;
						let t233: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
						let t234 = i630fa43a8988e92a(l, lid0, splat(u32::MAX), t233, t230[j]);
						t231[j] = t234;
					}
					t228 = regs2(t231);
				} else {
					t228 = id2acff592ca82b37(l, lid0, t220, x0b.wrapping_add(40u64 as usize), x0i, x16);
				}
				x18 = t228;
				let t235 = cge_r(x17, x18);
				let t236 = t220 & t235;
				{
					res = bsl_r(t236, t6, res);
					live = live & !t236;
				}
				let t237 = t220 & live;
				if any(&t237) {
					let t238 = ix_on(t237, t0);
					let t239 = ld_u64(x0b as *const u8, t238, 88);
					let t240: R<4>;
					let t241 = bits(&t237);
					if t241.count_ones() <= 2 {
						let t242 = words4(t239);
						let t243 = words2(x16);
						let mut t244 = [0u32; 16];
						let mut t245 = t241;
						while t245 != 0 {
							let j = t245.trailing_zeros() as usize;
							t245 &= t245 - 1;
							let t246: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
							let t247 = i1ad727a5708afe63(l, lid0, splat(u32::MAX), ((t242[8 + j] as u64) << 32 | t242[j] as u64) as usize as *const u8, t246, t243[j]);
							let t248: u64 = t247 as usize as u64;
							t244[j] = t248 as u32;
							t244[8 + j] = (t248 >> 32) as u32;
						}
						t240 = regs4(t244);
					} else {
						t240 = ie66122626463e28e(l, lid0, t237, t239, x0b.wrapping_add(40u64 as usize), x0i, x16);
					}
					x19 = t240;
					let t249 = addrs_w(x19, t237);
					x20 = x17;
					let mut t250 = t237;
					loop {
						let t251 = clt_r(x20, x18);
						t250 = t250 & t251;
						if !any(&t250) { break; }
						let mut t252 = Z2;
						let t253 = ix_on(t250, t0);
						let t254 = ld_u64(x0b as *const u8, t253, 88);
						let t255: R<4>;
						let t256 = bits(&t250);
						if t256.count_ones() <= 2 {
							let t257 = words4(t254);
							let mut t258 = [0u32; 16];
							let mut t259 = t256;
							while t259 != 0 {
								let j = t259.trailing_zeros() as usize;
								t259 &= t259 - 1;
								let t260 = id5db5c6602de181a(l, lid0, splat(u32::MAX), ((t257[8 + j] as u64) << 32 | t257[j] as u64) as usize as *const u8);
								let t261: u64 = t260 as usize as u64;
								t258[j] = t261 as u32;
								t258[8 + j] = (t261 >> 32) as u32;
							}
							t255 = regs4(t258);
						} else {
							t255 = i2f5f39f1efc582e8(l, lid0, t250, t254);
						}
						i2d4adda9c378ce6a(l, lid0, t250, t255, 1u32);
						let t262 = i8a3aed2f88c88826(l, lid0, t250, x0b, x0i, x1, x19, x20);
						let t263 = !t262;
						let t264 = t250 & t263;
						if any(&t264) {
							t252 = t252 | t264;
						}
						let t265: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t250[r], live[r]), t252[r])));
						if any(&t265) {
							let t266: R<2>;
							let t267 = bits(&t265);
							if t267.count_ones() <= 2 {
								let t268 = words4(x19);
								let t269 = words2(x20);
								let mut t270 = [0u32; 8];
								let mut t271 = t267;
								while t271 != 0 {
									let j = t271.trailing_zeros() as usize;
									t271 &= t271 - 1;
									let t272 = i529b6981f76f2f69(l, lid0, splat(u32::MAX), ((t268[8 + j] as u64) << 32 | t268[j] as u64) as usize as *const u8, t269[j]);
									t270[j] = t272 as u32;
								}
								t266 = regs2(t270);
							} else {
								t266 = i3a9a1e2bf6fa96be(l, lid0, t265, x19, x20);
							}
							let t273: R<2>;
							let t274 = bits(&t265);
							if t274.count_ones() <= 2 {
								let t275 = words2(x1);
								let t276 = words2(x20);
								let t277 = words2(t266);
								let t278 = words4(x3);
								let t279 = words2(x4);
								let t280 = words2(x6);
								let mut t281 = [0u32; 8];
								let mut t282 = t274;
								while t282 != 0 {
									let j = t282.trailing_zeros() as usize;
									t282 &= t282 - 1;
									let t283 = ibb76d9f04fa9ab38(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t275[j], t276[j], t277[j] as i32, ((t278[8 + j] as u64) << 32 | t278[j] as u64) as usize as *const u8, t279[j], t280[j]);
									t281[j] = t283;
								}
								t273 = regs2(t281);
							} else {
								t273 = i4bf9c5552f1e3c80(l, lid0, t265, x0b, x0i, x1, x20, t266, x3, x4, x6);
							}
							x6 = bsl_r(t265, t273, x6);
							if x2 {
								res = bsl_r(t265, x6, res);
								live = live & !t265;
							}
						}
						let t284 = t250 & live;
						let t285 = x20;
						x20 = x20 - t284;
						t250 = t250 & live;
					}
					let t286 = t237 & live;
					if any(&t286) {
						res = bsl_r(t286, x6, res);
						live = live & !t286;
					}
				}
			}
			if any(&live) {
				let t287: R<2>;
				let t288 = bits(&live);
				if t288.count_ones() <= 2 {
					let mut t289 = [0u32; 8];
					let mut t290 = t288;
					while t290 != 0 {
						let j = t290.trailing_zeros() as usize;
						t290 &= t290 - 1;
						let t291: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
						let t292 = i42e73497ad22bcfd(l, lid0, splat(u32::MAX), t291);
						t289[j] = if t292 { u32::MAX } else { 0 };
					}
					t287 = regs2(t289);
				} else {
					t287 = i794d36bde36f8a6e(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i);
				}
				let t293 = !t287;
				let t294 = live & t293;
				{
					res = bsl_r(t294, t6, res);
					live = live & !t294;
				}
				if any(&live) {
					let t295 = ix_on(live, t0);
					let t296 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t295, 88);
					let t297: R<2>;
					let t298 = bits(&live);
					if t298.count_ones() <= 2 {
						let t299 = words4(t296);
						let t300 = words2(x5);
						let mut t301 = [0u32; 8];
						let mut t302 = t298;
						while t302 != 0 {
							let j = t302.trailing_zeros() as usize;
							t302 &= t302 - 1;
							let t303 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t299[8 + j] as u64) << 32 | t299[j] as u64) as usize as *const u8, t300[j], 2u32);
							t301[j] = t303;
						}
						t297 = regs2(t301);
					} else {
						t297 = iac98e9ce7091c25a(l, lid0, live, t296, x5, 2u32);
					}
					x21 = bsl_r(live, t297, x21);
					let t304 = ix_on(live, t0);
					let t305 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t304, 88);
					let t306: R<2>;
					let t307 = bits(&live);
					if t307.count_ones() <= 2 {
						let t308 = words4(t305);
						let t309 = words2(x5);
						let mut t310 = [0u32; 8];
						let mut t311 = t307;
						while t311 != 0 {
							let j = t311.trailing_zeros() as usize;
							t311 &= t311 - 1;
							let t312 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t308[8 + j] as u64) << 32 | t308[j] as u64) as usize as *const u8, t309[j], 3u32);
							t310[j] = t312;
						}
						t306 = regs2(t310);
					} else {
						t306 = iac98e9ce7091c25a(l, lid0, live, t305, x5, 3u32);
					}
					x22 = t306;
					let t313 = ix_on(live, t0);
					let t314 = ld_u64(x0b as *const u8, t313, 88);
					let t315: R<2>;
					let t316 = bits(&live);
					if t316.count_ones() <= 2 {
						let t317 = words4(t314);
						let t318 = words2(x21);
						let mut t319 = [0u32; 8];
						let mut t320 = t316;
						while t320 != 0 {
							let j = t320.trailing_zeros() as usize;
							t320 &= t320 - 1;
							let t321 = ifee354f3b36d2602(l, lid0, splat(u32::MAX), ((t317[8 + j] as u64) << 32 | t317[j] as u64) as usize as *const u8, t318[j]);
							t319[j] = vgetq_lane_u32::<0>(t321[0]);
						}
						t315 = regs2(t319);
					} else {
						t315 = icc4964c5f18c2c5d(l, lid0, live, t314, x21);
					}
					x23 = t315;
					let t322 = ix_on(live, t0);
					let t323 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t322, 88);
					let t324: R<2>;
					let t325 = bits(&live);
					if t325.count_ones() <= 2 {
						let t326 = words4(t323);
						let t327 = words2(x1);
						let mut t328 = [0u32; 8];
						let mut t329 = t325;
						while t329 != 0 {
							let j = t329.trailing_zeros() as usize;
							t329 &= t329 - 1;
							let t330 = ia5d73a627542e81d(l, lid0, splat(u32::MAX), ((t326[8 + j] as u64) << 32 | t326[j] as u64) as usize as *const u8, t327[j]);
							t328[j] = if t330 { u32::MAX } else { 0 };
						}
						t324 = regs2(t328);
					} else {
						t324 = i263e13c2604cb973(l, lid0, live, t323, x1);
					}
					let mut t331 = Z2;
					let t332 = live & t324;
					let t333 = live & !t324;
					{
						let t334 = splat((-1i32) as u32);
						t331 = bsl_r(t332, t334, t331);
					}
					{
						let t335 = splat(1i32 as u32);
						t331 = bsl_r(t333, t335, t331);
					}
					x24 = t331;
					let t336: R<2>;
					let t337 = bits(&live);
					if t337.count_ones() <= 2 {
						let mut t338 = [0u32; 8];
						let mut t339 = t337;
						while t339 != 0 {
							let j = t339.trailing_zeros() as usize;
							t339 &= t339 - 1;
							let t340 = ife18e799b38e75b0(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)));
							t338[j] = vgetq_lane_u32::<0>(t340[0]);
						}
						t336 = regs2(t338);
					} else {
						t336 = i48b4841372ac79e4(l, lid0, live, x0b, x0i);
					}
					x25 = bsl_r(live, t336, x25);
					let t341: R<2>;
					let t342 = bits(&live);
					if t342.count_ones() <= 2 {
						let t343 = words2(x24);
						let t344 = words2(x25);
						let mut t345 = [0u32; 8];
						let mut t346 = t342;
						while t346 != 0 {
							let j = t346.trailing_zeros() as usize;
							t346 &= t346 - 1;
							let t347: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
							let t348 = i3bf1a4d00f9b7fff(l, lid0, splat(u32::MAX), t347, t343[j] as i32, t344[j] != 0);
							t345[j] = if t348 { u32::MAX } else { 0 };
						}
						t341 = regs2(t345);
					} else {
						t341 = icf08129370bd50b9(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, x24, x25);
					}
					x26 = t341;
					let t349: R<2> = R(core::array::from_fn(|r| vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[r])))));
					let t350: R<2>;
					let t351 = bits(&live);
					if t351.count_ones() <= 2 {
						let t352 = words2(t349);
						let t353 = words2(x25);
						let mut t354 = [0u32; 8];
						let mut t355 = t351;
						while t355 != 0 {
							let j = t355.trailing_zeros() as usize;
							t355 &= t355 - 1;
							let t356: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
							let t357 = i3bf1a4d00f9b7fff(l, lid0, splat(u32::MAX), t356, t352[j] as i32, t353[j] != 0);
							t354[j] = if t357 { u32::MAX } else { 0 };
						}
						t350 = regs2(t354);
					} else {
						t350 = icf08129370bd50b9(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, t349, x25);
					}
					x27 = t350;
					let t358 = ceq_r(x22, t7);
					let t359 = live & t358;
					if any(&t359) {
						let t360 = ceq_r(x21, t7);
						let t361 = !x27;
						let t362 = t360 | t361;
						let t363 = t359 & t362;
						{
							res = bsl_r(t363, t6, res);
							live = live & !t363;
						}
						let t364 = t359 & live;
						if any(&t364) {
							let t365 = ix_on(t364, t0);
							let t366 = ld_u64(x0b as *const u8, t365, 88);
							let t367 = ia1afbec9bd292aa2(l, lid0, t364, t366, x21);
							x29 = i9a60df6b8741e415(l, lid0, t364, t367.as_ptr() as *const u8, 0u32);
							let mut t368 = t364;
							loop {
								let t369 = cne_r(x29, t7);
								t368 = t368 & t369;
								if !any(&t368) { break; }
								let mut t370 = Z2;
								let t371 = ifc2b43ec5d4d5bd0(l, lid0, t368, x0b, x0i, x1, x5, x21, x29);
								let t372 = !t371;
								let t373 = t368 & !t372;
								let mut t374: R<2> = t372;
								if any(&t373) {
									let t375 = i8134d7ec9cbf6042(l, lid0, t373, x0b, x0i, x1, x5, x29, -1i32);
									let t376 = !t375;
									t374 = bsl_r(t373, t376, t374);
								}
								let t377 = t368 & t374;
								if any(&t377) {
									t370 = t370 | t377;
								}
								let t378: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t368[r], live[r]), t370[r])));
								if any(&t378) {
									let t379: R<2> = R(core::array::from_fn(|r| vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[r])))));
									let t380: R<2>;
									let t381 = bits(&t378);
									if t381.count_ones() <= 2 {
										let t382 = words2(x1);
										let t383 = words2(x29);
										let t384 = words2(t379);
										let t385 = words4(x3);
										let t386 = words2(x4);
										let t387 = words2(x6);
										let mut t388 = [0u32; 8];
										let mut t389 = t381;
										while t389 != 0 {
											let j = t389.trailing_zeros() as usize;
											t389 &= t389 - 1;
											let t390 = ibb76d9f04fa9ab38(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t382[j], t383[j], t384[j] as i32, ((t385[8 + j] as u64) << 32 | t385[j] as u64) as usize as *const u8, t386[j], t387[j]);
											t388[j] = t390;
										}
										t380 = regs2(t388);
									} else {
										t380 = i4bf9c5552f1e3c80(l, lid0, t378, x0b, x0i, x1, x29, t379, x3, x4, x6);
									}
									x6 = bsl_r(t378, t380, x6);
									if x2 {
										res = bsl_r(t378, x6, res);
										live = live & !t378;
									}
								}
								let t391 = t368 & live;
								let t392 = i9a60df6b8741e415(l, lid0, t391, t367.as_ptr() as *const u8, 0u32);
								x29 = bsl_r(t391, t392, x29);
								t368 = t368 & live;
							}
							let t393 = t364 & live;
							if any(&t393) {
								res = bsl_r(t393, x6, res);
								live = live & !t393;
							}
						}
					}
					if any(&live) {
						let t394 = ix_on(live, t0);
						let t395 = ld_u64(x0b as *const u8, t394, 88);
						let t396: R<4>;
						let t397 = bits(&live);
						if t397.count_ones() <= 2 {
							let t398 = words4(t395);
							let mut t399 = [0u32; 16];
							let mut t400 = t397;
							while t400 != 0 {
								let j = t400.trailing_zeros() as usize;
								t400 &= t400 - 1;
								let t401 = id5db5c6602de181a(l, lid0, splat(u32::MAX), ((t398[8 + j] as u64) << 32 | t398[j] as u64) as usize as *const u8);
								let t402: u64 = t401 as usize as u64;
								t399[j] = t402 as u32;
								t399[8 + j] = (t402 >> 32) as u32;
							}
							t396 = regs4(t399);
						} else {
							t396 = i2f5f39f1efc582e8(l, lid0, live, t395);
						}
						x30 = t396;
						let t403 = addrs_w(x30, live);
						x31 = bsl_r(live, x23, x31);
						let mut t404 = Z2;
						let t405 = live & x26;
						let t406 = live & !x26;
						if any(&t405) {
							let t407 = ix_on(t405, t0);
							let t408 = ld_u64(x0b as *const u8, t407, 88);
							let t409: R<2>;
							let t410 = bits(&t405);
							if t410.count_ones() <= 2 {
								let t411 = words4(t408);
								let t412 = words2(x22);
								let mut t413 = [0u32; 8];
								let mut t414 = t410;
								while t414 != 0 {
									let j = t414.trailing_zeros() as usize;
									t414 &= t414 - 1;
									let t415 = ifee354f3b36d2602(l, lid0, splat(u32::MAX), ((t411[8 + j] as u64) << 32 | t411[j] as u64) as usize as *const u8, t412[j]);
									t413[j] = vgetq_lane_u32::<0>(t415[0]);
								}
								t409 = regs2(t413);
							} else {
								t409 = icc4964c5f18c2c5d(l, lid0, t405, t408, x22);
							}
							t404 = bsl_r(t405, t409, t404);
						}
						{
							t404 = bsl_r(t406, x23, t404);
						}
						x32 = bsl_r(live, t404, x32);
						let mut t416 = live;
						loop {
							let t417 = clt_r(x31, x32);
							t416 = t416 & t417;
							if !any(&t416) { break; }
							let mut t418 = Z2;
							i2d4adda9c378ce6a(l, lid0, t416, x30, 1u32);
							let t419 = ix_on(t416, t0);
							let t420 = ld_u64(x0b as *const u8, t419, 88);
							let t421 = ifd16ebe0544f57d1(l, lid0, t416, t420, x22, x31);
							let t422 = !t421;
							let t423 = t416 & !t422;
							let mut t424: R<2> = t422;
							if any(&t423) {
								let t425 = ifc2b43ec5d4d5bd0(l, lid0, t423, x0b, x0i, x1, x5, x22, x31);
								let t426 = !t425;
								t424 = bsl_r(t423, t426, t424);
							}
							let t427 = t416 & !t424;
							let mut t428: R<2> = t424;
							if any(&t427) {
								let t429 = i8134d7ec9cbf6042(l, lid0, t427, x0b, x0i, x1, x5, x31, 1i32);
								let t430 = !t429;
								t428 = bsl_r(t427, t430, t428);
							}
							let t431 = t416 & t428;
							if any(&t431) {
								t418 = t418 | t431;
							}
							let t432: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t416[r], live[r]), t418[r])));
							if any(&t432) {
								let t433: R<2>;
								let t434 = bits(&t432);
								if t434.count_ones() <= 2 {
									let t435 = words2(x1);
									let t436 = words2(x31);
									let t437 = words2(x24);
									let t438 = words4(x3);
									let t439 = words2(x4);
									let t440 = words2(x6);
									let mut t441 = [0u32; 8];
									let mut t442 = t434;
									while t442 != 0 {
										let j = t442.trailing_zeros() as usize;
										t442 &= t442 - 1;
										let t443 = ibb76d9f04fa9ab38(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t435[j], t436[j], t437[j] as i32, ((t438[8 + j] as u64) << 32 | t438[j] as u64) as usize as *const u8, t439[j], t440[j]);
										t441[j] = t443;
									}
									t433 = regs2(t441);
								} else {
									t433 = i4bf9c5552f1e3c80(l, lid0, t432, x0b, x0i, x1, x31, x24, x3, x4, x6);
								}
								x6 = bsl_r(t432, t433, x6);
								if x2 {
									res = bsl_r(t432, x6, res);
									live = live & !t432;
								}
							}
							let t444 = t416 & live;
							let t445 = x31;
							x31 = x31 - t444;
							t416 = t416 & live;
						}
						if any(&live) {
							let t446 = ceq_r(x21, t7);
							let t447 = !x27;
							let t448 = t446 | t447;
							let t449 = live & t448;
							{
								res = bsl_r(t449, x6, res);
								live = live & !t449;
							}
							if any(&live) {
								x33 = bsl_r(live, x22, x33);
								let mut t450 = live;
								loop {
									let t451 = cne_r(x33, t7);
									let t452 = cne_r(x33, x21);
									let t453 = t451 & t452;
									t450 = t450 & t453;
									if !any(&t450) { break; }
									let t454 = ix_on(t450, t0);
									let t455 = ld_u64(x0b as *const u8, t454, 88);
									let t456 = ief9a5e5d927dcf60(l, lid0, t450, t455, x33);
									let t457 = iota(0u32);
									let t458 = ix_on(t450, t457);
									let t459 = ld_u32((t456.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t458, 80);
									x33 = bsl_r(t450, t459, x33);
								}
								let t460 = ceq_r(x33, x21);
								let t461 = live & t460;
								if any(&t461) {
									x33 = x22;
									let mut t462 = t461;
									loop {
										let t463 = cne_r(x33, x21);
										t462 = t462 & t463;
										if !any(&t462) { break; }
										let mut t464 = Z2;
										let t465 = ix_on(t462, t0);
										let t466 = ld_u64(x0b as *const u8, t465, 88);
										let t467 = ief9a5e5d927dcf60(l, lid0, t462, t466, x33);
										x35 = 0u32;
										let t468: R<2>;
										let t469 = bits(&t462);
										if t469.count_ones() <= 2 {
											let mut t470 = [0u32; 8];
											let mut t471 = t469;
											while t471 != 0 {
												let j = t471.trailing_zeros() as usize;
												t471 &= t471 - 1;
												let t472: *const u8 = ((t467.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
												let t473 = i81b359a77dc94dac(l, lid0, splat(u32::MAX), t472);
												t470[j] = t473;
											}
											t468 = regs2(t470);
										} else {
											t468 = i3236d08c000a06c2(l, lid0, t462, t467.as_ptr() as *const u8, 0u32);
										}
										x36 = t468;
										let mut t474 = t462;
										loop {
											let t475 = splat(x35);
											let t476 = clt_r(t475, x36);
											t474 = t474 & t476;
											if !any(&t474) { break; }
											let mut t477 = Z2;
											i2d4adda9c378ce6a(l, lid0, t474, x30, 1u32);
											let t478 = ix_on(t474, t0);
											let t479 = ld_u64(x0b as *const u8, t478, 88);
											let t480 = splat(x35);
											x37 = i7699d01cdbfde966(l, lid0, t474, t479, t467.as_ptr() as *const u8, 0u32, t480);
											let t481 = ceq_r(x37, t7);
											let t482 = cge_r(x37, x23);
											let t483 = t481 | t482;
											let t484 = t474 & !t483;
											let mut t485: R<2> = t483;
											if any(&t484) {
												let t486 = ix_on(t484, t0);
												let t487 = ld_u64(x0b as *const u8, t486, 88);
												let t488 = iota(0u32);
												let t489 = ix_on(t484, t488);
												let t490 = ld_u32((t467.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t489, 80);
												let t491 = ifd16ebe0544f57d1(l, lid0, t484, t487, t490, x37);
												let t492 = !t491;
												t485 = bsl_r(t484, t492, t485);
											}
											let t493 = t474 & !t485;
											let mut t494: R<2> = t485;
											if any(&t493) {
												let t495 = ifc2b43ec5d4d5bd0(l, lid0, t493, x0b, x0i, x1, x5, x21, x37);
												let t496 = !t495;
												t494 = bsl_r(t493, t496, t494);
											}
											let t497 = t474 & !t494;
											let mut t498: R<2> = t494;
											if any(&t497) {
												let t499 = i8134d7ec9cbf6042(l, lid0, t497, x0b, x0i, x1, x5, x37, -1i32);
												let t500 = !t499;
												t498 = bsl_r(t497, t500, t498);
											}
											let t501 = t474 & t498;
											if any(&t501) {
												t477 = t477 | t501;
											}
											let t502: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t474[r], live[r]), t477[r])));
											if any(&t502) {
												let t503: R<2> = R(core::array::from_fn(|r| vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[r])))));
												let t504: R<2>;
												let t505 = bits(&t502);
												if t505.count_ones() <= 2 {
													let t506 = words2(x1);
													let t507 = words2(x37);
													let t508 = words2(t503);
													let t509 = words4(x3);
													let t510 = words2(x4);
													let t511 = words2(x6);
													let mut t512 = [0u32; 8];
													let mut t513 = t505;
													while t513 != 0 {
														let j = t513.trailing_zeros() as usize;
														t513 &= t513 - 1;
														let t514 = ibb76d9f04fa9ab38(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t506[j], t507[j], t508[j] as i32, ((t509[8 + j] as u64) << 32 | t509[j] as u64) as usize as *const u8, t510[j], t511[j]);
														t512[j] = t514;
													}
													t504 = regs2(t512);
												} else {
													t504 = i4bf9c5552f1e3c80(l, lid0, t502, x0b, x0i, x1, x37, t503, x3, x4, x6);
												}
												x6 = bsl_r(t502, t504, x6);
												if x2 {
													res = bsl_r(t502, x6, res);
													live = live & !t502;
												}
											}
											let t515 = t474 & live;
											let t516 = x35;
											x35 = x35.wrapping_add(1u32);
											t474 = t474 & live;
										}
										let t517: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t462[r], live[r]), t464[r])));
										if any(&t517) {
											let t518 = iota(0u32);
											let t519 = ix_on(t517, t518);
											let t520 = ld_u32((t467.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t519, 80);
											x33 = bsl_r(t517, t520, x33);
										}
										let t521 = t462 & live;
										t462 = t462 & live;
									}
									let t522 = t461 & live;
									if any(&t522) {
										res = bsl_r(t522, x6, res);
										live = live & !t522;
									}
								}
								if any(&live) {
									x38 = 0u32;
									let mut t523 = live;
									loop {
										let t524 = splat(x38);
										let t525 = clt_r(t524, x23);
										t523 = t523 & t525;
										if !any(&t523) { break; }
										let mut t526 = Z2;
										i2d4adda9c378ce6a(l, lid0, t523, x30, 1u32);
										let t527 = ix_on(t523, t0);
										let t528 = ld_u64(x0b as *const u8, t527, 88);
										let t529 = splat(x38);
										let t530 = ifd16ebe0544f57d1(l, lid0, t523, t528, x21, t529);
										let t531 = !t530;
										let t532 = t523 & !t531;
										let mut t533: R<2> = t531;
										if any(&t532) {
											let t534 = ix_on(t532, t0);
											let t535 = ld_u64(x0b as *const u8, t534, 88);
											let t536 = splat(x38);
											let t537 = ifd16ebe0544f57d1(l, lid0, t532, t535, x22, t536);
											t533 = bsl_r(t532, t537, t533);
										}
										let t538 = t523 & !t533;
										let mut t539: R<2> = t533;
										if any(&t538) {
											let t540 = splat(x38);
											let t541 = ifc2b43ec5d4d5bd0(l, lid0, t538, x0b, x0i, x1, x5, x21, t540);
											let t542 = !t541;
											t539 = bsl_r(t538, t542, t539);
										}
										let t543 = t523 & !t539;
										let mut t544: R<2> = t539;
										if any(&t543) {
											let t545 = splat(x38);
											let t546 = i8134d7ec9cbf6042(l, lid0, t543, x0b, x0i, x1, x5, t545, -1i32);
											let t547 = !t546;
											t544 = bsl_r(t543, t547, t544);
										}
										let t548 = t523 & t544;
										if any(&t548) {
											t526 = t526 | t548;
										}
										let t549: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t523[r], live[r]), t526[r])));
										if any(&t549) {
											let t550: R<2> = R(core::array::from_fn(|r| vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[r])))));
											let t551: R<2>;
											let t552 = bits(&t549);
											if t552.count_ones() <= 2 {
												let t553 = words2(x1);
												let t554 = words2(t550);
												let t555 = words4(x3);
												let t556 = words2(x4);
												let t557 = words2(x6);
												let mut t558 = [0u32; 8];
												let mut t559 = t552;
												while t559 != 0 {
													let j = t559.trailing_zeros() as usize;
													t559 &= t559 - 1;
													let t560 = ibb76d9f04fa9ab38(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t553[j], x38, t554[j] as i32, ((t555[8 + j] as u64) << 32 | t555[j] as u64) as usize as *const u8, t556[j], t557[j]);
													t558[j] = t560;
												}
												t551 = regs2(t558);
											} else {
												let t561 = splat(x38);
												t551 = i4bf9c5552f1e3c80(l, lid0, t549, x0b, x0i, x1, t561, t550, x3, x4, x6);
											}
											x6 = bsl_r(t549, t551, x6);
											if x2 {
												res = bsl_r(t549, x6, res);
												live = live & !t549;
											}
										}
										let t562 = t523 & live;
										let t563 = x38;
										x38 = x38.wrapping_add(1u32);
										t523 = t523 & live;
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

/// `wv_px_chains`.
#[inline]
pub(super) unsafe fn i0c3917fae9733cd8(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(520usize) as *const u32).read_unaligned().wrapping_add((x0.wrapping_add(528usize) as *const u32).read_unaligned());
	return res;
}

/// `enc_choice`.
#[inline]
pub(super) unsafe fn i0c792eab0a3eda2b(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> [u8; 64] {
	let mut live = k;
	let mut res: [u8; 64] = [0u8; 64];
	let t0 = iedf2deec86078285(l, lid0, live, x0, x1);
	let t1 = ib4940f469f105292(l, lid0, live, t0.as_ptr(), 4294967295u32);
	let t2 = i3e465b6921b1ab87(l, lid0, live, t1.as_ptr());
	res = (t2.as_ptr() as *const [u8; 64]).read_unaligned();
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

/// `probe_none`.
pub(super) unsafe fn i0cccb5e18f49bcb5(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> [u8; 200] {
	let mut x2 = [0u8; 200];
	let mut live = k;
	let mut res: [u8; 200] = [0u8; 200];
	if !any(&live) { return res; }
	let t0 = words4(x0);
	let t1 = bits(&live);
	if t1 != 0 { let j = 31 - t1.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(((t0[8 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8); }
	let t2 = bits(&live);
	if t2 != 0 {
	    let j = 31 - t2.leading_zeros() as usize;
	    ((x2.as_mut_ptr() as *const u8).wrapping_add(136usize) as *mut u32).write_unaligned(words2(x1)[j]);
	}
	((x2.as_mut_ptr() as *const u8).wrapping_add(140usize) as *mut u32).write_unaligned(4294967295u32);
	let t3 = bits(&live);
	if t3 != 0 {
	    let j = 31 - t3.leading_zeros() as usize;
	    ((x2.as_mut_ptr() as *const u8).wrapping_add(144usize) as *mut u32).write_unaligned(words2(x1)[j]);
	}
	((x2.as_mut_ptr() as *const u8).wrapping_add(132usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(148usize) as *mut u32).write_unaligned(2u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(152usize) as *mut u32).write_unaligned(4294967295u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(156usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(160usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(164usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(168usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(176usize) as *mut u64).write_unaligned(0u64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(184usize) as *mut u32).write_unaligned(4294967295u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(192usize) as *mut i64).write_unaligned(0i64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(0u64 as u64 as usize as *const u8);
	((x2.as_mut_ptr() as *const u8).wrapping_add(128usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(96usize) as *mut i64).write_unaligned(0i64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(104usize) as *mut i64).write_unaligned(0i64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(112usize) as *mut u64).write_unaligned(0u64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(120usize) as *mut u64).write_unaligned(0u64);
	res = ((x2.as_mut_ptr() as *const u8) as *const [u8; 200]).read_unaligned();
	return res;
}

/// `replace_rows_replace_inner`.
pub(super) unsafe fn i0cfc0f44506c7d36(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x15_0: u32 = 0;
	let mut x15_4: u32 = 0;
	let mut x15_8: u64 = 0;
	let mut x15_16: u32 = 0;
	let mut x15_20: u32 = 0;
	let mut x15_24: u32 = 0;
	let mut x15_28: u32 = 0;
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
	x15_0 = (arg2 as *const u32).read_unaligned();
	x15_4 = (arg2.wrapping_add(4) as *const u32).read_unaligned();
	x15_8 = (arg2.wrapping_add(8) as *const u64).read_unaligned();
	x15_16 = (arg2.wrapping_add(16) as *const u32).read_unaligned();
	x15_20 = (arg2.wrapping_add(20) as *const u32).read_unaligned();
	x15_24 = (arg2.wrapping_add(24) as *const u32).read_unaligned();
	x15_28 = (arg2.wrapping_add(28) as *const u32).read_unaligned();
	let mut t15 = [0u8; 32];
	(t15.as_mut_ptr().add(0) as *mut u32).write_unaligned(x15_0);
	(t15.as_mut_ptr().add(4) as *mut u32).write_unaligned(x15_4);
	(t15.as_mut_ptr().add(8) as *mut u64).write_unaligned(x15_8);
	(t15.as_mut_ptr().add(16) as *mut u32).write_unaligned(x15_16);
	(t15.as_mut_ptr().add(20) as *mut u32).write_unaligned(x15_20);
	(t15.as_mut_ptr().add(24) as *mut u32).write_unaligned(x15_24);
	(t15.as_mut_ptr().add(28) as *mut u32).write_unaligned(x15_28);
	let t16 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	i2000e6544ca4cd03(l, lid0, arg0, t15.as_ptr(), t16.wrapping_add(x15_8 as usize), t17, x9, x10, arg8, arg8_x7);
}

/// `ukl_clz64`.
#[inline]
pub(super) unsafe fn i0cfeab65699c236e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = R(core::array::from_fn(|r| vbslq_u32(vceqzq_u32(x0[r + 2]), vaddq_u32(vclzq_u32(x0[r]), vdupq_n_u32(32)), vclzq_u32(x0[r + 2]))));
	return res;
}

/// `house_probe_items_n`.
#[inline]
pub(super) unsafe fn i0cff7413b5063a74(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `merge_encsum_items_n`.
pub(super) unsafe fn i0d013c999dfcb5da(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_96: u32 = 0;
	let mut x9_100: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i967e50dd4d3dab34(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, (t0.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
	let t5 = i2fe4c665d2f99699(l, lid0, live, t3, t0.as_ptr(), t4);
	x9_96 = (t5.as_ptr().wrapping_add(96) as *const u32).read_unaligned();
	x9_100 = (t5.as_ptr().wrapping_add(100) as *const u32).read_unaligned();
	let t6 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t7: u32;
	if t6 {
		t7 = 0u32;
	} else {
		t7 = x9_100.wrapping_mul(x9_96).wrapping_mul(6u32);
	}
	res = t7;
	return res;
}

/// `merge_header_items_inner`.
pub(super) unsafe fn i0d219ae3ed7f9749(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = idfc176ee4725f05b(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = idfc176ee4725f05b(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `rr_entry`.
pub(super) unsafe fn i0d21aa6378918d48(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(24u64);
	let t1 = lda_u64(t0, live);
	let t2 = x0 + splat64(8u64);
	let t3 = lda_u64(t2, live);
	let t4 = x0 + splat64(32u64);
	let t5 = i6ee6f88f6e6b6aa5(l, lid0, live, t3, t4, x1);
	let t6 = splat(4u32);
	let t7 = t6 * t5;
	let t8 = splat(336u32);
	let t9 = t8 + t7;
	let t10: R<2> = lo(t9);
	let t11 = t1 + cat_w(t10, Z2);
	res = lda_u32(t11, live);
	return res;
}

/// `ch_loc_col`.
#[inline]
pub(super) unsafe fn i0e1cf35503f2806a(l: &Launch, lid0: u32, k: R<2>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = x0.wrapping_shr(16u32 as u32) & 255u32;
	return res;
}

/// `ukl_reduce64`.
pub(super) unsafe fn i0e61047c43d6bf21(l: &Launch, lid0: u32, x0: u32, x1: R<4>, x2: R<4>) -> R<4> {
	let mut x3 = Z2;
	let mut live = splat(u32::MAX);
	let mut res = Z4;
	if ((x0) == (0u32)) {
		res = x1 + x2;
		return res;
	}
	x3 = lt64s(x1, x2);
	let t0: R<4>;
	if ((x0) == (1u32)) {
		let mut t1 = Z4;
		let t2 = !x3;
		{
			t1 = bsl_w(x3, x1, t1);
		}
		{
			t1 = bsl_w(t2, x2, t1);
		}
		t0 = t1;
	} else {
		let mut t3 = Z4;
		let t4 = !x3;
		{
			t3 = bsl_w(x3, x2, t3);
		}
		{
			t3 = bsl_w(t4, x1, t3);
		}
		t0 = t3;
	}
	res = t0;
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

/// `st_side`.
#[inline]
pub(super) unsafe fn i0f1bf1c1546fc93c(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x1.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned().wrapping_shr(8u32 as u32) & 255u32;
	return res;
}

/// `sk_byte`.
pub(super) unsafe fn i0f21845251b93e01(l: &Launch, lid0: u32, x0: *const u8) -> u8 {
	let mut live = splat(u32::MAX);
	let mut res: u8 = 0;
	if (((x0.wrapping_add(8usize) as *const u32).read_unaligned()) >= ((x0.wrapping_add(12usize) as *const u32).read_unaligned())) {
		(x0.wrapping_add(16usize) as *mut bool).write_unaligned(0i32 != 0);
		res = 0u8;
		return res;
	}
	let t0 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	(x0.wrapping_add(8usize) as *mut u32).write_unaligned((x0.wrapping_add(8usize) as *const u32).read_unaligned().wrapping_add(1u32));
	res = ((x0 as *const *const u8).read_unaligned().wrapping_add((t0 as u64) as usize) as *const u8).read_unaligned();
	return res;
}

/// `probe_of_cols`.
pub(super) unsafe fn i0f34dd7eda47b8fd(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<4>, x3: R<2>, x4: R<4>, x5: R<2>) -> [[u8; 200]; 8] {
	let mut x6 = [[0u8; 200]; 8];
	let mut live = k;
	let mut res: [[u8; 200]; 8] = [[0u8; 200]; 8];
	if !any(&live) { return res; }
	let t0 = ia1afbec9bd292aa2(l, lid0, live, x0, x1);
	let t1 = words2(live);
	for j in 0..8 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)), ((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 200); } }
	let t2 = iota(0u32);
	let t3 = words2(t2);
	stj_u32(live, x5, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(132u64 as usize) as *mut u8).add(t3[j] as usize * 200));
	let t4 = words2(t2);
	stj_u64(live, x2, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t4[j] as usize * 200));
	let t5 = words2(t2);
	stj_u32(live, x3, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(128u64 as usize) as *mut u8).add(t5[j] as usize * 200));
	let t6 = words2(t2);
	stj_u64(live, x4, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *mut u8).add(t6[j] as usize * 200));
	let t7 = words2(t2);
	stj_u64(live, x4, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(120u64 as usize) as *mut u8).add(t7[j] as usize * 200));
	for j in 0..8 { { res[j] = (((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *const [u8; 200]).read_unaligned(); } }
	return res;
}

/// `docs_module`.
pub(super) unsafe fn i0f38248479890c42(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = t0 * x1;
	let t2 = Z2;
	let t3 = t1 + t2;
	let t4 = t0 * t3;
	let t5 = splat(352u32);
	let t6 = t5 + t4;
	let t7 = ix_on(live, t6);
	res = ld_u64(x0 as *const u8, t7, 1);
	return res;
}

/// `ukl_tg_exclusive_sum`.
pub(super) unsafe fn i0f499d605d2cc203(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: u32, x2: u32, arg8: *const u8) -> [[u8; 8]; 8] {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let [mut x8, mut x9, mut x10, mut x11, mut x12, mut x7_0, mut x7_4] = [Z2; 7];
	let mut live = k;
	let mut res: [[u8; 8]; 8] = [[0u8; 8]; 8];
	if !any(&live) { return res; }
	x4 = x1 & 7u32;
	x5 = x1 >> 3;
	x6 = x2.checked_div(8u32).unwrap_or(0);
	if ((x6) <= (1u32)) {
		x8 = Z2;
		let t0 = iota(x4);
		x9 = i24f139d26e4ebc99(l, lid0, live, x0, t0, &mut x8);
		x7_0 = x9 - x0;
		x7_4 = x8;
		let mut t1 = [[0u8; 8]; 8];
		let t2 = words2(x7_0);
		let t3 = words2(x7_4);
		for j in 0..8 { (t1[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t2[j]); (t1[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t3[j]); }
		for j in 0..8 { { res[j] = (((t1.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
		return res;
	}
	let t4 = iota(x4);
	x10 = i6febb20068fdc779(l, lid0, live, x0, t4);
	let t5 = splat(7u32);
	let t6 = ceq_r(t4, t5);
	let t7 = live & t6;
	{
		let t8 = bits(&t7);
		if t8 != 0 {
		    let j = 31 - t8.leading_zeros() as usize;
		    (arg8.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(x10)[j]);
		}
	}
	i07563fa947a53de0(l, lid0, live);
	if ((x6) <= (8u32)) {
		let t9 = splat(x6);
		let t10 = clt_r(t4, t9);
		let mut t11 = Z2;
		let t12 = live & t10;
		let t13 = live & !t10;
		if any(&t12) {
			let mut t14: R<2>;
			if all(&t12) {
				let t15 = (arg8 as *const u32).add(x4 as usize);
				t14 = R([vld1q_u32(t15.add(0)), vld1q_u32(t15.add(4))]);
			} else {
				let t16 = ix_on(t12, t4);
				let t17 = arg8 as *const u32;
				let mut t18 = Z2;
				let t19 = words2(t16);
				t18 = ldj_u32(|j| t17.add(t19[j] as usize) as *const u8);
				t14 = t18;
			}
			t11 = bsl_r(t12, t14, t11);
		}
		{
			let t20 = Z2;
			t11 = bsl_r(t13, t20, t11);
		}
		x11 = t11;
		x12 = i6febb20068fdc779(l, lid0, live, x11, t4);
		let t21 = x12 - x11;
		let t22 = splat(x5);
		let t23 = id32fa7f0a36c2bff(l, lid0, live, t21, t22);
		let t24 = t23 + x10;
		x7_0 = t24 - x0;
		x7_4 = id32fa7f0a36c2bff(l, lid0, live, x12, t5);
	} else {
		let t25 = iota(x1);
		let t26 = Z2;
		let t27 = ceq_r(t25, t26);
		let t28 = live & t27;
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
		i07563fa947a53de0(l, lid0, live);
		let t30 = splat((arg8.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t31 = t30 + x10;
		x7_0 = t31 - x0;
		x7_4 = splat((arg8.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	}
	i07563fa947a53de0(l, lid0, live);
	let mut t32 = [[0u8; 8]; 8];
	let t33 = words2(x7_0);
	let t34 = words2(x7_4);
	for j in 0..8 { (t32[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t33[j]); (t32[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t34[j]); }
	for j in 0..8 { { res[j] = (((t32.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
	return res;
}

/// `seq_val`.
pub(super) unsafe fn i0f556075f428d754(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>) -> R<4> {
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x3 = iae6bf2aa31b99726(l, lid0, live, x0b, x0i, x1b, x1i, x2);
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x1b as *const u8, t1, 32);
	let t3 = Z2;
	let t4 = ceq_r(t2, t3);
	let mut t5 = Z4;
	let t6 = live & t4;
	let t7 = live & !t4;
	if any(&t6) {
		let t8 = ix_on(t6, t0);
		let t9 = ld_u32(x1b.wrapping_add(8u64 as usize) as *const u8, t8, 32);
		let t10 = ix_on(t6, t0);
		let t11 = ld_u32(x1b.wrapping_add(8u64 as usize) as *const u8, t10, 32);
		let t12 = splat(3u32);
		let t13 = cge_r(t11, t12);
		let t14 = i6b492f5d116eee6d(l, lid0, t6, x0b, x0i, x1b, x1i, x2, t13);
		let t15: R<4>;
		let t16 = bits(&t6);
		if t16.count_ones() <= 2 {
			let t17 = words2(t9);
			let t18 = words4(x3);
			let t19 = words4(t14);
			let mut t20 = [0u32; 16];
			let mut t21 = t16;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = i71d15240d8745ba2(l, lid0, splat(u32::MAX), t17[j], ((t18[8 + j] as u64) << 32 | t18[j] as u64) as i64, ((t19[8 + j] as u64) << 32 | t19[j] as u64) as i64);
				let t23: u64 = t22 as u64;
				t20[j] = t23 as u32;
				t20[8 + j] = (t23 >> 32) as u32;
			}
			t15 = regs4(t20);
		} else {
			t15 = i442736a7501b38d7(l, lid0, t6, t9, x3, t14);
		}
		t5 = bsl_w(t6, t15, t5);
	}
	{
		t5 = bsl_w(t7, x3, t5);
	}
	res = t5;
	return res;
}

/// `enc_form`.
pub(super) unsafe fn i0f612c864f074189(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<4>, x2: R<4>) -> R<4> {
	let mut x3: i64 = 0;
	let mut live = k;
	let mut res = Z4;
	x3 = 1i64.wrapping_shl(18i64 as u32).wrapping_sub(1i64);
	let t0 = Z2;
	let t1 = ceq_r(x0, t0);
	let t2 = live & t1;
	{
		res = bsl_w(t2, x1, res);
		live = live & !t2;
	}
	if any(&live) {
		let t3 = splat(1u32);
		let t4 = ceq_r(x0, t3);
		let t5 = live & t4;
		{
			let t6 = sar64(x1, 18i64 as u32);
			res = bsl_w(t5, t6, res);
			live = live & !t5;
		}
		if any(&live) {
			let t7 = splat(2u32);
			let t8 = ceq_r(x0, t7);
			let t9 = live & t8;
			{
				let t10 = x1 & splat64(x3 as u64);
				res = bsl_w(t9, t10, res);
				live = live & !t9;
			}
			if any(&live) {
				let t11 = splat(3u32);
				let t12 = ceq_r(x0, t11);
				let t13 = live & t12;
				{
					let t14 = x1 - x2;
					res = bsl_w(t13, t14, res);
					live = live & !t13;
				}
				if any(&live) {
					let t15 = splat(4u32);
					let t16 = ceq_r(x0, t15);
					let t17 = live & t16;
					{
						let t18 = sar64(x1, 18i64 as u32);
						let t19 = sar64(x2, 18i64 as u32);
						let t20 = t18 - t19;
						res = bsl_w(t17, t20, res);
						live = live & !t17;
					}
					if any(&live) {
						let t21 = x1 & splat64(x3 as u64);
						let t22 = x2 & splat64(x3 as u64);
						let t23 = t21 - t22;
						res = bsl_w(live, t23, res);
						live = live & !live;
					}
				}
			}
		}
	}
	res
}

/// `order_open_inner`.
pub(super) unsafe fn i0f63eadfbd5d9e42(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11 = [0u8; 144];
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: u32 = 0;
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
		if any(&live) { core::ptr::copy(t11.as_ptr(), (x11.as_mut_ptr() as *const u8) as *mut u8, 144); }
		x12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t12 = ie2d6c786589e560b(l, lid0, live, x12);
		let t13: u64 = ((x11.as_mut_ptr() as *const u8).wrapping_add(132usize) as *const u32).read_unaligned().wrapping_add(4u32.wrapping_mul(((x11.as_mut_ptr() as *const u8).wrapping_add(108usize) as *const u32).read_unaligned())).wrapping_add(t12) as u64;
		let t14 = i8e0c80718530827d(l, lid0, live, arg5, 1u32, t13);
		if !(t14) {
			return;
		}
		if26a2df008cf06ca(l, lid0, live, x12);
		let t15 = i8ad9f81663debd9f(l, lid0, live, arg0, arg1, arg2);
		if any(&live) { core::ptr::copy(t15.as_ptr(), (x11.as_mut_ptr() as *const u8) as *mut u8, 144); }
		(x12.wrapping_add((((x11.as_mut_ptr() as *const u8).wrapping_add(116usize) as *const u32).read_unaligned() as u64) as usize) as *mut u32).write_unaligned(((x11.as_mut_ptr() as *const u8).wrapping_add(104usize) as *const u32).read_unaligned());
		(x12.wrapping_add((((x11.as_mut_ptr() as *const u8).wrapping_add(116usize) as *const u32).read_unaligned().wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(((x11.as_mut_ptr() as *const u8).wrapping_add(96usize) as *const u32).read_unaligned());
		x13 = 0u32;
		loop {
			if !(x13 < 4u32) { break; }
			(x12.wrapping_add((((x11.as_mut_ptr() as *const u8).wrapping_add(116usize) as *const u32).read_unaligned() as u64) as usize).wrapping_add(8usize).wrapping_add((2u32.wrapping_mul(x13) as u64) as usize) as *mut u16).write_unaligned(((x11.as_mut_ptr() as *const u8).wrapping_add(80usize).wrapping_add((x13 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u16);
			let t16 = x13;
			x13 = x13.wrapping_add(1u32);
		}
		(x12.wrapping_add((((x11.as_mut_ptr() as *const u8).wrapping_add(116usize) as *const u32).read_unaligned().wrapping_add(24u32) as u64) as usize) as *mut u32).write_unaligned(((x11.as_mut_ptr() as *const u8).wrapping_add(108usize) as *const u32).read_unaligned());
		(x12.wrapping_add((((x11.as_mut_ptr() as *const u8).wrapping_add(116usize) as *const u32).read_unaligned().wrapping_add(28u32) as u64) as usize) as *mut u32).write_unaligned(((x11.as_mut_ptr() as *const u8).wrapping_add(112usize) as *const u32).read_unaligned());
		i3493ef7f7b80f384(l, lid0, live, x12, ((x11.as_mut_ptr() as *const u8).wrapping_add(128usize) as *const u32).read_unaligned());
	}
}

/// `replace_rows_replace_items_n`.
#[inline]
pub(super) unsafe fn i0f7d46afe00846ee(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `wv_crows`.
pub(super) unsafe fn i0fa3f854973ec0ad(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> R<2> {
	let [mut x2, mut x3] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(4u32);
	let t1 = t0 * x1;
	let t2 = splat(2u32);
	let t3 = t1 + t2;
	let t4 = t0 * t3;
	let t5 = splat(384u32);
	let t6 = t5 + t4;
	let t7 = ix_on(live, t6);
	let t8 = ld_u32(x0 as *const u8, t7, 1);
	x2 = cat_w(lo(t8), Z2);
	let t9 = t0 * x1;
	let t10 = splat(1u32);
	let t11 = t9 + t10;
	let t12 = t0 * t11;
	let t13 = t5 + t12;
	let t14 = ix_on(live, t13);
	let t15 = ld_u32(x0 as *const u8, t14, 1);
	let t16 = sx64(t15);
	x3 = x2 + t16;
	let t17 = eq64(x2, x3);
	let t18 = live & t17;
	{
		let t19 = Z2;
		res = bsl_r(t18, t19, res);
		live = live & !t18;
	}
	if any(&live) {
		let t20 = lt64s(splat64(0i64 as u64), x2);
		let mut t21 = Z2;
		let t22 = live & t20;
		let t23 = live & !t20;
		{
			t21 = bsl_r(t22, t10, t21);
		}
		{
			let t24 = Z2;
			t21 = bsl_r(t23, t24, t21);
		}
		let t25 = lt64s(splat64(0i64 as u64), x3);
		let mut t26 = Z2;
		let t27 = live & t25;
		let t28 = live & !t25;
		{
			t26 = bsl_r(t27, t10, t26);
		}
		{
			let t29 = Z2;
			t26 = bsl_r(t28, t29, t26);
		}
		let t30 = t21 + t26;
		res = bsl_r(live, t30, res);
		live = live & !live;
	}
	res
}

/// `atoms_find`.
pub(super) unsafe fn i0fe92a222daf68b8(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<4>) -> R<2> {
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
						let t40 = i2bde88909a74ba64(l, lid0, splat(u32::MAX), x0, t37[j], (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(32)));
						t38[j] = vgetq_lane_u32::<0>(t40[0]);
					}
					t35 = regs2(t38);
				} else {
					t35 = ie83aca704b3666ee(l, lid0, t31, x0, t34, x1b, x1i);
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

/// `cache_open_open_items_inner`.
pub(super) unsafe fn i101ef8ad5f21ff8d(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i36c058eb18e83913(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i36c058eb18e83913(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `src_place`.
pub(super) unsafe fn i101f0c51728f6b7a(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2: R<2>, x3: R<2>, x4: R<2>, x5: u32) -> R<2> {
	let [mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15] = [Z2; 10];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(16u32);
	x6 = x4 * t0;
	let t1 = iota(x5);
	let mut t2x = [0u32; 8];
	let mut t2y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t2x.as_mut_ptr().add(4 * r), t1[r]); vst1q_u32(t2y.as_mut_ptr().add(4 * r), x6[r]); }
	for j in 0..8 { t2x[j] = (t2x[j] as u32).checked_div(t2y[j] as u32).unwrap_or(0) as u32; }
	let t3: R<2> = R([vld1q_u32(t2x.as_ptr().add(0)), vld1q_u32(t2x.as_ptr().add(4))]);
	x7 = t3 * x6;
	let mut t4x = [0u32; 8];
	let mut t4y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t4x.as_mut_ptr().add(4 * r), t1[r]); vst1q_u32(t4y.as_mut_ptr().add(4 * r), x4[r]); }
	for j in 0..8 { t4x[j] = (t4x[j] as u32).checked_div(t4y[j] as u32).unwrap_or(0) as u32; }
	let t5: R<2> = R([vld1q_u32(t4x.as_ptr().add(0)), vld1q_u32(t4x.as_ptr().add(4))]);
	x8 = t5 * x4;
	let t6: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x5.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
	let t7 = x2 + t6;
	let t8: R<2> = lo(t7);
	let t9 = x1 + cat_w(t8, Z2);
	x9 = lda_u32(t9, live);
	let t10 = t1 - x8;
	x10 = x7 + t10;
	let t11 = x3 - x7;
	let t12 = clt_r(t11, x6);
	let mut t13 = Z2;
	let t14 = live & t12;
	let t15 = live & !t12;
	{
		t13 = bsl_r(t14, x3, t13);
	}
	{
		let t16 = x7 + x6;
		t13 = bsl_r(t15, t16, t13);
	}
	x11 = t13;
	x12 = x7;
	let mut t17 = live;
	loop {
		let t18 = clt_r(x12, x11);
		t17 = t17 & t18;
		if !any(&t17) { break; }
		let mut t19 = Z2;
		let t20 = ceq_r(x12, x8);
		let t21 = t17 & t20;
		if any(&t21) {
			t19 = t19 | t21;
		}
		let t22: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t17[r], live[r]), t19[r])));
		if any(&t22) {
			x13 = x12;
			let t23 = x11 - x12;
			let t24 = clt_r(t23, x4);
			let mut t25 = Z2;
			let t26 = t22 & t24;
			let t27 = t22 & !t24;
			{
				t25 = bsl_r(t26, x11, t25);
			}
			{
				let t28 = x12 + x4;
				t25 = bsl_r(t27, t28, t25);
			}
			x14 = t25;
			let mut t29 = t22;
			loop {
				let t30 = clt_r(x13, x14);
				t29 = t29 & t30;
				if !any(&t29) { break; }
				let t31 = x13 + x14;
				x15 = R(core::array::from_fn(|r| vshlq_u32(t31[r], vdupq_n_s32(-1))));
				let t32 = splat(4u32);
				let t33 = t32 * x15;
				let t34 = x2 + t33;
				let t35: R<2> = lo(t34);
				let t36 = x1 + cat_w(t35, Z2);
				let t37 = lda_u32(t36, t29);
				let t38 = i09ffbc1ed4fc91da(l, lid0, t29, x0b, x0i, t37, x9);
				let t39 = t29 & t38;
				{
					let t40 = splat(1u32);
					let t41 = x15 + t40;
					x13 = bsl_r(t39, t41, x13);
				}
				let t42 = t29 & !t38;
				{
					x14 = bsl_r(t42, x15, x14);
				}
			}
			let t43 = x13 - x12;
			let t44 = x10 + t43;
			x10 = bsl_r(t22, t44, x10);
		}
		let t45 = t17 & live;
		let t46 = x12 + x4;
		x12 = bsl_r(t45, t46, x12);
	}
	res = x10;
	return res;
}

/// `consolidate_stats_inner`.
pub(super) unsafe fn i102c640f0fad58be(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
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
	let t15 = i2d77f76d95ae4c9c(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 1i32 != 0);
	let t16 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = iota(0u32);
	let t18 = ld_u32((t15.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t17, 40);
	let t19 = ia57580007c500a69(l, lid0, splat(u32::MAX), t16, t18);
	x17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t20 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t21 = i85c279888c4e1613(l, lid0, splat(u32::MAX), t19.as_ptr() as *const u8, 0u32);
	let t22 = i7ecc7e43b0d5e686(l, lid0, splat(u32::MAX), t20, t15.as_ptr() as *const u8, 0u32, t21);
	let t23 = id9f62f4ea96f5e40(l, lid0, splat(u32::MAX), t15.as_ptr() as *const u8, 0u32, x17);
	ic5ce95876e6a5b0b(l, lid0, x17, t22.as_ptr() as *const u8, 0u32, t23.as_ptr() as *const u8, 0u32, x13, x9, x10, arg8_x7);
}

/// `ukl_atomic_add`.
pub(super) unsafe fn i10f8f4ce6b9f29da(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let mut t0 = [0u32; 8];
	for r in 0..2 { vst1q_u32(t0.as_mut_ptr().add(4 * r), live[r]); }
	let mut t1 = [0u32; 8];
	let mut t2 = 0u32;
	for j in 0..8 { t1[j] = t2; t2 += t0[j] & 1; }
	let t3: R<2> = R([vld1q_u32(t1.as_ptr().add(0)), vld1q_u32(t1.as_ptr().add(4))]);
	let t4 = AtomicU32::from_ptr(x0 as *mut u32).fetch_add(x1.wrapping_mul(t2), Relaxed);
	res = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(t4), t3[r], vdupq_n_u32(x1))));
	return res;
}

/// `merge_passes_items_inner`.
pub(super) unsafe fn i1117ca2d07f6991d(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ib95c0bf23d04638e(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ib95c0bf23d04638e(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `ch_item_head`.
#[inline]
pub(super) unsafe fn i11e4c49613bc6079(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(((x0.wrapping_add((x1.wrapping_add(4u32.wrapping_mul((x0.wrapping_add((1200u32.wrapping_add(16u32.wrapping_mul(x2)) as u64) as usize) as *const u32).read_unaligned())) as u64) as usize) as *const u32).read_unaligned().wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `clif_rel_group`.
pub(super) unsafe fn i121ee0d20bc50bf1(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32, x2: u32, x3: R<4>) -> R<4> {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x20: u64 = 0;
	let mut x21: u64 = 0;
	let [mut x6, mut x7, mut x9, mut x10, mut x13, mut x14, mut x17, mut x19, mut x22, mut x23, mut x24, mut x25, mut x26, mut x27, mut x28, mut x29, mut x30, mut x31, mut x32, mut x33, mut x34] = [Z2; 21];
	let [mut x8, mut x18, mut x35, mut x36, mut x37, mut x38, mut x39] = [Z4; 7];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x4 = 0u32;
	x5 = 0u32;
	let t0 = Z2;
	x6 = t0;
	x7 = t0;
	x8 = splat64(0u64);
	x4 = x1;
	x5 = x2;
	x6 = lo(x3);
	let t1 = x0 + splat64(x4.wrapping_add(112u32) as u64);
	x9 = lda_u32(t1, live);
	x10 = x9;
	x11 = x4.wrapping_add(112u32);
	x12 = x11 & (18446744073709551608u64 as u32);
	let t2 = splat(8u32);
	x13 = x10 * t2;
	let t3 = splat(x12);
	x14 = t3 + x13;
	x15 = x5;
	x16 = x15.wrapping_mul(120u32);
	let t4 = splat(x16);
	x7 = x14 + t4;
	let t5 = splat(36u32);
	let t6 = x7 + t5;
	let t7: R<2> = lo(t6);
	let t8 = x0 + cat_w(t7, Z2);
	x17 = lda_u32(t8, live);
	x18 = cat_w(lo(x17), Z2);
	let t9 = eq64(x18, splat64(0u64));
	x19 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t9[r])));
	let t10 = splat(0i32 as u32);
	let t11 = cne_r(x19, t10);
	let t12 = live & t11;
	{
		x20 = 0u64;
		x21 = x20;
		let t13 = splat64(x21);
		x8 = bsl_w(t12, t13, x8);
	}
	let t14 = live & !t11;
	{
		let t15 = splat(24u32);
		let t16 = x7 + t15;
		let t17: R<2> = lo(t16);
		let t18 = x0 + cat_w(t17, Z2);
		x22 = lda_u32(t18, t14);
		x23 = x6 & x22;
		let t19 = splat(32u32);
		let t20 = x7 + t19;
		let t21: R<2> = lo(t20);
		let t22 = x0 + cat_w(t21, Z2);
		x24 = lda_u32(t22, t14);
		x25 = x24;
		x26 = x7 + t19;
		let t23 = splat(18446744073709551612u64 as u32);
		x27 = x26 & t23;
		let t24 = splat(4u32);
		x28 = x25 * t24;
		x29 = x27 + x28;
		let t25: R<2>;
		if ((2u32) < (32u32)) {
			t25 = R(core::array::from_fn(|r| vshlq_u32(x23[r], vdupq_n_s32((2u32 & 31) as i32))));
		} else {
			t25 = t0;
		}
		x30 = t25;
		x31 = x29 + x30;
		let t26: R<2> = lo(x31);
		let t27 = x0 + cat_w(t26, Z2);
		x32 = lda_u32(t27, t14);
		let t28 = x31 + t24;
		let t29: R<2> = lo(t28);
		let t30 = x0 + cat_w(t29, Z2);
		x33 = lda_u32(t30, t14);
		x34 = x33 - x32;
		x35 = cat_w(lo(x32), Z2);
		x36 = shl64(x35, 32u64 as u32);
		x37 = cat_w(lo(x34), Z2);
		x38 = x36 | x37;
		x39 = x38;
		x8 = bsl_w(t14, x39, x8);
	}
	res = x8;
	return res;
}

/// `probe_cmp`.
pub(super) unsafe fn i127c1a5a88677cf8(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let [mut x5, mut x6] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x4);
		let t2 = clt_r(t1, x3);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3: R<2>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let t5 = words4(x0);
			let mut t6 = [0u32; 8];
			let mut t7 = t4;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), ((t5[8 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, x4);
				t6[j] = t8;
			}
			t3 = regs2(t6);
		} else {
			let t9 = splat(x4);
			t3 = icf0024cbfeca44f8(l, lid0, t0, x0, t9);
		}
		x5 = id32b86ce211559fa(l, lid0, t0, x1b, x1i, x2, t3);
		let t10: R<4>;
		let t11 = bits(&t0);
		if t11.count_ones() <= 2 {
			let t12 = words4(x0);
			let mut t13 = [0u32; 16];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i78b4390185000550(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, x4);
				let t16: u64 = t15 as u64;
				t13[j] = t16 as u32;
				t13[8 + j] = (t16 >> 32) as u32;
			}
			t10 = regs4(t13);
		} else {
			t10 = i95408792bd69b80d(l, lid0, t0, x0, x4);
		}
		x6 = t10;
		let t17 = ne64(x5, x6);
		let t18 = t0 & t17;
		{
			let t19 = lt64s(x5, x6);
			let mut t20 = Z2;
			let t21 = t18 & t19;
			let t22 = t18 & !t19;
			{
				let t23 = splat((-1i32) as u32);
				t20 = bsl_r(t21, t23, t20);
			}
			{
				let t24 = splat(1i32 as u32);
				t20 = bsl_r(t22, t24, t20);
			}
			res = bsl_r(t18, t20, res);
			live = live & !t18;
		}
		let t25 = t0 & live;
		let t26 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t27 = splat(0i32 as u32);
		res = bsl_r(live, t27, res);
		live = live & !live;
	}
	res
}

/// `merge_xpasses_more`.
pub(super) unsafe fn i1294b4a702b6d718(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> bool {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: bool = false;
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	let t0 = i967e50dd4d3dab34(l, lid0, splat(u32::MAX), arg0, x1, x2, 0i32 != 0);
	let t1 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, splat(u32::MAX), t1, (t0.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x8 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i736016fbe3cc6873(l, lid0, splat(u32::MAX), t2.as_ptr());
	if t3 {
		res = 0i32 != 0;
		return res;
	}
	let t4 = i09079509f58307b1(l, lid0, splat(u32::MAX), t2.as_ptr());
	x9 = i0ae9de9c8bf4cb17(l, lid0, (t2.as_ptr() as *const *const u8).read_unaligned(), 24u32, t4);
	let t5 = i506ec0c0a150216d(l, lid0, splat(u32::MAX), t0.as_ptr());
	let t6 = i506ec0c0a150216d(l, lid0, splat(u32::MAX), t0.as_ptr());
	let t7 = i5530df9743aa1ba0(l, lid0, splat(u32::MAX), t2.as_ptr());
	let t8: u32 = (t5.as_ptr() as *const u32).read_unaligned().wrapping_add((t6.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned()).wrapping_mul(t7);
	x10 = i0ae9de9c8bf4cb17(l, lid0, (t2.as_ptr() as *const *const u8).read_unaligned(), 32u32, t8);
	let mut t9: bool = x9;
	if !t9 {
		t9 = x10;
	}
	res = t9;
	return res;
}

/// `rr_text`.
pub(super) unsafe fn i12a47b229aff6a48(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> [[u8; 24]; 8] {
	let mut x2_0: *const u8 = core::ptr::null();
	let mut x2_16: bool = false;
	let mut x2_17: u8 = 0;
	let mut x2_18: u16 = 0;
	let mut x2_20: u32 = 0;
	let [mut x2_8, mut x2_12] = [Z2; 2];
	let mut live = k;
	let mut res: [[u8; 24]; 8] = [[0u8; 24]; 8];
	if !any(&live) { return res; }
	x2_0 = 0usize as *const u8;
	let t0 = Z2;
	x2_8 = t0;
	x2_12 = t0;
	x2_16 = false;
	x2_17 = 0u8;
	x2_18 = 0u16;
	x2_20 = 0u32;
	x2_0 = (x0 as *const *const u8).read_unaligned();
	x2_8 = ia509dae4e5390207(l, lid0, live, (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(32usize), x1);
	x2_12 = i311ec5eee0046483(l, lid0, live, (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(32usize), x1);
	x2_16 = 0i32 != 0;
	let mut t1 = [[0u8; 24]; 8];
	let t2 = words2(x2_8);
	let t3 = words2(x2_12);
	for j in 0..8 { (t1[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x2_0); (t1[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t2[j]); (t1[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t3[j]); (t1[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x2_16); (t1[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x2_17); (t1[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x2_18); (t1[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); }
	for j in 0..8 { { res[j] = (((t1.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `layer_get`.
pub(super) unsafe fn i12dd8b8c50acfd93(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t1, 200);
	ieed7a9f8320a919b(l, lid0, live, t2, 1u32);
	let t3 = ix_on(live, t0);
	let t4 = ld_u8(x0b.wrapping_add(64u64 as usize) as *const u8, t3, 200);
	let t5 = tst_r(t4, t4);
	let t6 = live & t5;
	if any(&t6) {
		let t7 = ix_on(t6, t0);
		let t8 = ld_u64(x0b as *const u8, t7, 200);
		let t9 = ix_on(t6, t0);
		let t10 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t9, 200);
		let t11 = x1 - t10;
		let t12: R<4>;
		let t13 = bits(&t6);
		if t13.count_ones() <= 2 {
			let t14 = words4(t8);
			let t15 = words2(t11);
			let t16 = words2(x2);
			let mut t17 = [0u32; 16];
			let mut t18 = t13;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t14[8 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j], t16[j]);
				let t20: u64 = t19 as u64;
				t17[j] = t20 as u32;
				t17[8 + j] = (t20 >> 32) as u32;
			}
			t12 = regs4(t17);
		} else {
			t12 = i1c5ec8f209decd30(l, lid0, t6, t8, t11, x2);
		}
		res = bsl_w(t6, t12, res);
		live = live & !t6;
	}
	if any(&live) {
		let t21 = ix_on(live, t0);
		let t22 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t21, 200);
		let t23 = eq64(t22, splat64(0u64));
		let t24 = live & t23;
		if any(&t24) {
			let t25 = ix_on(t24, t0);
			let t26 = ld_u64(x0b as *const u8, t25, 200);
			let t27: R<4>;
			let t28 = bits(&t24);
			if t28.count_ones() <= 2 {
				let t29 = words4(t26);
				let t30 = words2(x1);
				let t31 = words2(x2);
				let mut t32 = [0u32; 16];
				let mut t33 = t28;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					let t34 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), ((t29[8 + j] as u64) << 32 | t29[j] as u64) as usize as *const u8, t30[j], t31[j]);
					t32[j] = vgetq_lane_u32::<0>(t34[0]);
					t32[8 + j] = vgetq_lane_u32::<0>(t34[2]);
				}
				t27 = regs4(t32);
			} else {
				t27 = iafb2cfadabd7f763(l, lid0, t24, t26, x1, x2);
			}
			res = bsl_w(t24, t27, res);
			live = live & !t24;
		}
		if any(&live) {
			let t35 = ix_on(live, t0);
			let t36 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t35, 200);
			let t37 = splat(2u32);
			let t38 = ceq_r(t36, t37);
			let mut t39 = Z4;
			let t40 = live & t38;
			let t41 = live & !t38;
			if any(&t40) {
				let t42 = ix_on(t40, t0);
				let t43 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t42, 200);
				let t44 = ix_on(t40, t0);
				let t45 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t44, 200);
				let t46 = x1 - t45;
				let t47: R<4>;
				let t48 = bits(&t40);
				if t48.count_ones() <= 2 {
					let t49 = words4(t43);
					let t50 = words2(t46);
					let t51 = words2(x2);
					let mut t52 = [0u32; 16];
					let mut t53 = t48;
					while t53 != 0 {
						let j = t53.trailing_zeros() as usize;
						t53 &= t53 - 1;
						let t54 = ifd4caa56b51b686f(l, lid0, splat(u32::MAX), ((t49[8 + j] as u64) << 32 | t49[j] as u64) as usize as *const u8, t50[j], t51[j]);
						let t55: u64 = t54 as u64;
						t52[j] = t55 as u32;
						t52[8 + j] = (t55 >> 32) as u32;
					}
					t47 = regs4(t52);
				} else {
					t47 = i80d994ca27dbd6c7(l, lid0, t40, t43, t46, x2);
				}
				t39 = bsl_w(t40, t47, t39);
			}
			if any(&t41) {
				let t56 = ix_on(t41, t0);
				let t57 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t56, 200);
				let t58 = ix_on(t41, t0);
				let t59 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t58, 200);
				let t60 = x1 - t59;
				let t61: R<4>;
				let t62 = bits(&t41);
				if t62.count_ones() <= 2 {
					let t63 = words4(t57);
					let t64 = words2(t60);
					let t65 = words2(x2);
					let mut t66 = [0u32; 16];
					let mut t67 = t62;
					while t67 != 0 {
						let j = t67.trailing_zeros() as usize;
						t67 &= t67 - 1;
						let t68 = i725d74c5282a2592(l, lid0, splat(u32::MAX), ((t63[8 + j] as u64) << 32 | t63[j] as u64) as usize as *const u8, t64[j], t65[j]);
						let t69: u64 = t68 as u64;
						t66[j] = t69 as u32;
						t66[8 + j] = (t69 >> 32) as u32;
					}
					t61 = regs4(t66);
				} else {
					t61 = i65892bd76409583f(l, lid0, t41, t57, t60, x2);
				}
				t39 = bsl_w(t41, t61, t39);
			}
			res = bsl_w(live, t39, res);
			live = live & !live;
		}
	}
	res
}

/// `order_passes_items_inner`.
pub(super) unsafe fn i13029dde3846fd5b(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ie3a42947ca1a5272(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ie3a42947ca1a5272(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `ch_sk`.
pub(super) unsafe fn i13051206617fb895(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> R<4> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat64(a0 as usize as u64);
	let t1 = splat(a1);
	let t2 = splat(2u32);
	res = ib22974c45b223b2c(l, lid0, live, t0, t1, x1, t2);
	return res;
}

/// `cache_order`.
#[inline]
pub(super) unsafe fn i131a5e37e2071bfb(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: *const u8) -> u32 {
    let a0: u32 = (x2.wrapping_add(96usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = i4cdfbbebd37ec974(l, lid0, live, x0, x1, a0, x2.wrapping_add(80usize));
	return res;
}

/// `k0_pass_scan_items_n`.
#[inline]
pub(super) unsafe fn i131cb315b1b13886(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

