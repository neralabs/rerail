//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wv_run_walk`.
pub(super) unsafe fn ic544ea5b03cc53b5(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: bool, x4: R<4>, x5: R<2>, mut x6: R<2>) -> R<2> {
	let mut x12: u32 = 0;
	let mut x15: u32 = 0;
	let mut x23: u32 = 0;
	let [mut x7, mut x10, mut x11, mut x13, mut x14, mut x16, mut x17, mut x18, mut x20, mut x21, mut x22] = [Z2; 11];
	let [mut x8, mut x9, mut x19] = [Z4; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(8u64 as usize) as *const u8, t1, 88);
	let t3 = t2 + splat64(360u64);
	x7 = lda_u32(t3, live);
	let t4 = Z2;
	let t5 = ceq_r(x7, t4);
	let t6 = live & t5;
	{
		res = bsl_r(t6, x6, res);
		live = live & !t6;
	}
	if any(&live) {
		let t7 = ix_on(live, t0);
		x8 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(16u64 as usize) as *const u8, t7, 88);
		let t8 = addrs_w(x8, live);
		let t9 = ix_on(live, t0);
		let t10 = ld_u64(x0b as *const u8, t9, 88);
		let t11: R<4>;
		let t12 = bits(&live);
		if t12.count_ones() <= 2 {
			let t13 = words4(t10);
			let t14 = words2(x2);
			let mut t15 = [0u32; 16];
			let mut t16 = t12;
			while t16 != 0 {
				let j = t16.trailing_zeros() as usize;
				t16 &= t16 - 1;
				let t17: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
				let t18 = i1ad727a5708afe63(l, lid0, splat(u32::MAX), ((t13[8 + j] as u64) << 32 | t13[j] as u64) as usize as *const u8, t17, t14[j]);
				let t19: u64 = t18 as usize as u64;
				t15[j] = t19 as u32;
				t15[8 + j] = (t19 >> 32) as u32;
			}
			t11 = regs4(t15);
		} else {
			t11 = ie66122626463e28e(l, lid0, live, t10, x0b.wrapping_add(40u64 as usize), x0i, x2);
		}
		x9 = t11;
		let t20 = addrs_w(x9, live);
		let t21 = ix_on(live, t0);
		let t22 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t21, 88);
		let t23: R<2>;
		let t24 = bits(&live);
		if t24.count_ones() <= 2 {
			let t25 = words4(t22);
			let t26 = words2(x1);
			let mut t27 = [0u32; 8];
			let mut t28 = t24;
			while t28 != 0 {
				let j = t28.trailing_zeros() as usize;
				t28 &= t28 - 1;
				let t29 = i5c98f649f3f9f57b(l, lid0, splat(u32::MAX), ((t25[8 + j] as u64) << 32 | t25[j] as u64) as usize as *const u8, t26[j]);
				t27[j] = vgetq_lane_u32::<0>(t29[0]);
			}
			t23 = regs2(t27);
		} else {
			t23 = ife986f66a3317ca9(l, lid0, live, t22, x1);
		}
		x10 = t23;
		let t30 = splat(4294967295u32);
		x11 = t30;
		x12 = 0u32;
		let t31: R<2>;
		let t32 = bits(&live);
		if t32.count_ones() <= 2 {
			let t33 = words2(x7);
			let mut t34 = [0u32; 8];
			let mut t35 = t32;
			while t35 != 0 {
				let j = t35.trailing_zeros() as usize;
				t35 &= t35 - 1;
				let t36 = ifecf60dd9925c101(l, lid0, splat(u32::MAX), t33[j]);
				t34[j] = t36;
			}
			t31 = regs2(t34);
		} else {
			t31 = i74cc5bcae0ac2465(l, lid0, live, x7);
		}
		let t37: R<2> = lo(t31);
		let t38 = x8 + cat_w(t37, Z2);
		x13 = lda_u32(t38, live);
		let mut t39 = live;
		loop {
			let t40 = splat(x12);
			let t41 = clt_r(t40, x13);
			let t42 = ceq_r(x11, t30);
			let t43 = t41 & t42;
			t39 = t39 & t43;
			if !any(&t39) { break; }
			let t44: R<2>;
			let t45 = bits(&t39);
			if t45.count_ones() <= 2 {
				let t46 = words4(x8);
				let t47 = words2(x7);
				let mut t48 = [0u32; 8];
				let mut t49 = t45;
				while t49 != 0 {
					let j = t49.trailing_zeros() as usize;
					t49 &= t49 - 1;
					let t50 = i69957f11a11cb526(l, lid0, splat(u32::MAX), ((t46[8 + j] as u64) << 32 | t46[j] as u64) as usize as *const u8, t47[j], x12, 0u32);
					t48[j] = t50;
				}
				t44 = regs2(t48);
			} else {
				let t51 = splat(x12);
				t44 = i67c4fd54a45ab1bb(l, lid0, t39, x8, x7, t51, 0u32);
			}
			let t52 = ceq_r(t44, x2);
			let t53 = t39 & t52;
			let mut t54: R<2> = t52;
			if any(&t53) {
				let t55: R<2>;
				let t56 = bits(&t53);
				if t56.count_ones() <= 2 {
					let t57 = words4(x8);
					let t58 = words2(x7);
					let mut t59 = [0u32; 8];
					let mut t60 = t56;
					while t60 != 0 {
						let j = t60.trailing_zeros() as usize;
						t60 &= t60 - 1;
						let t61 = i69957f11a11cb526(l, lid0, splat(u32::MAX), ((t57[8 + j] as u64) << 32 | t57[j] as u64) as usize as *const u8, t58[j], x12, 1u32);
						t59[j] = t61;
					}
					t55 = regs2(t59);
				} else {
					let t62 = splat(x12);
					t55 = i67c4fd54a45ab1bb(l, lid0, t53, x8, x7, t62, 1u32);
				}
				let t63 = ceq_r(t55, x10);
				t54 = bsl_r(t53, t63, t54);
			}
			let t64 = t39 & t54;
			{
				let t65 = splat(x12);
				x11 = bsl_r(t64, t65, x11);
			}
			let t66 = t39 & live;
			let t67 = x12;
			x12 = x12.wrapping_add(1u32);
		}
		let t68 = ceq_r(x11, t30);
		let t69 = live & t68;
		{
			res = bsl_r(t69, x6, res);
			live = live & !t69;
		}
		if any(&live) {
			let t70: R<2> = R(core::array::from_fn(|r| vshlq_u32(x10[r], vdupq_n_s32((8u32 & 31) as i32))));
			let t71 = x2 | t70;
			let t72 = splat(2654435769u32);
			x14 = t72 ^ t71;
			x15 = 0u32;
			let mut t73 = live;
			loop {
				let t74 = ix_on(t73, t0);
				let t75 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t74, 88);
				let t76: R<2>;
				let t77 = bits(&t73);
				if t77.count_ones() <= 2 {
					let t78 = words4(t75);
					let t79 = words2(x1);
					let mut t80 = [0u32; 8];
					let mut t81 = t77;
					while t81 != 0 {
						let j = t81.trailing_zeros() as usize;
						t81 &= t81 - 1;
						let t82 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), ((t78[8 + j] as u64) << 32 | t78[j] as u64) as usize as *const u8, t79[j]);
						t80[j] = t82;
					}
					t76 = regs2(t80);
				} else {
					t76 = icbe997ebadc373c4(l, lid0, t73, t75, x1);
				}
				let t83 = splat(x15);
				let t84 = clt_r(t83, t76);
				t73 = t73 & t84;
				if !any(&t73) { break; }
				let t85: R<2> = R(core::array::from_fn(|r| vshlq_u32(x10[r], vnegq_s32(vdupq_n_s32((x15 & 31) as i32)))));
				let t86 = splat(1u32);
				let t87 = t85 & t86;
				let t88 = cne_r(t87, t4);
				let t89 = t73 & t88;
				if any(&t89) {
					let t90: R<2>;
					let t91 = bits(&t89);
					if t91.count_ones() <= 2 {
						let t92 = words2(x1);
						let mut t93 = [0u32; 8];
						let mut t94 = t91;
						while t94 != 0 {
							let j = t94.trailing_zeros() as usize;
							t94 &= t94 - 1;
							let t95 = i810d499c41928af9(l, lid0, splat(u32::MAX), t92[j], x15);
							t93[j] = t95;
						}
						t90 = regs2(t93);
					} else {
						let t96 = splat(x15);
						t90 = ia1359a0fdae0f49b(l, lid0, t89, x1, t96);
					}
					let t97 = i74c5d6a03cba888e(l, lid0, t89, x0b, x0i, t90);
					let t98: R<2>;
					let t99 = bits(&t89);
					if t99.count_ones() <= 2 {
						let t100 = words2(x14);
						let t101 = words4(t97);
						let mut t102 = [0u32; 8];
						let mut t103 = t99;
						while t103 != 0 {
							let j = t103.trailing_zeros() as usize;
							t103 &= t103 - 1;
							let t104 = if3e6ac3194b83575(l, lid0, splat(u32::MAX), t100[j], ((t101[8 + j] as u64) << 32 | t101[j] as u64) as i64);
							t102[j] = t104;
						}
						t98 = regs2(t102);
					} else {
						t98 = i025fb9e8d7c8f80d(l, lid0, t89, x14, t97);
					}
					x14 = bsl_r(t89, t98, x14);
				}
				let t105 = t73 & live;
				let t106 = x15;
				x15 = x15.wrapping_add(1u32);
			}
			let t107: R<2> = R(core::array::from_fn(|r| vshlq_u32(x14[r], vnegq_s32(vdupq_n_s32((15u32 & 31) as i32)))));
			x14 = x14 ^ t107;
			let t108: R<2>;
			let t109 = bits(&live);
			if t109.count_ones() <= 2 {
				let t110 = words4(x9);
				let mut t111 = [0u32; 8];
				let mut t112 = t109;
				while t112 != 0 {
					let j = t112.trailing_zeros() as usize;
					t112 &= t112 - 1;
					let t113 = i41f7a573c6422e95(l, lid0, splat(u32::MAX), ((t110[8 + j] as u64) << 32 | t110[j] as u64) as usize as *const u8);
					t111[j] = t113;
				}
				t108 = regs2(t111);
			} else {
				t108 = i61236e0dd72aa90f(l, lid0, live, x9);
			}
			let t114 = splat(1u32);
			x16 = t108 - t114;
			let t115: R<2>;
			let t116 = bits(&live);
			if t116.count_ones() <= 2 {
				let t117 = words4(x8);
				let t118 = words2(x7);
				let t119 = words2(x11);
				let mut t120 = [0u32; 8];
				let mut t121 = t116;
				while t121 != 0 {
					let j = t121.trailing_zeros() as usize;
					t121 &= t121 - 1;
					let t122 = i69957f11a11cb526(l, lid0, splat(u32::MAX), ((t117[8 + j] as u64) << 32 | t117[j] as u64) as usize as *const u8, t118[j], t119[j], 4u32);
					t120[j] = t122;
				}
				t115 = regs2(t120);
			} else {
				t115 = i67c4fd54a45ab1bb(l, lid0, live, x8, x7, x11, 4u32);
			}
			x17 = t115;
			let t123: R<2>;
			let t124 = bits(&live);
			if t124.count_ones() <= 2 {
				let t125 = words4(x8);
				let t126 = words2(x7);
				let t127 = words2(x11);
				let mut t128 = [0u32; 8];
				let mut t129 = t124;
				while t129 != 0 {
					let j = t129.trailing_zeros() as usize;
					t129 &= t129 - 1;
					let t130 = i69957f11a11cb526(l, lid0, splat(u32::MAX), ((t125[8 + j] as u64) << 32 | t125[j] as u64) as usize as *const u8, t126[j], t127[j], 3u32);
					t128[j] = t130;
				}
				t123 = regs2(t128);
			} else {
				t123 = i67c4fd54a45ab1bb(l, lid0, live, x8, x7, x11, 3u32);
			}
			let t131: R<2>;
			let t132 = bits(&live);
			if t132.count_ones() <= 2 {
				let t133 = words4(x8);
				let t134 = words2(x7);
				let t135 = words2(x11);
				let mut t136 = [0u32; 8];
				let mut t137 = t132;
				while t137 != 0 {
					let j = t137.trailing_zeros() as usize;
					t137 &= t137 - 1;
					let t138 = i69957f11a11cb526(l, lid0, splat(u32::MAX), ((t133[8 + j] as u64) << 32 | t133[j] as u64) as usize as *const u8, t134[j], t135[j], 2u32);
					t136[j] = t138;
				}
				t131 = regs2(t136);
			} else {
				t131 = i67c4fd54a45ab1bb(l, lid0, live, x8, x7, x11, 2u32);
			}
			let t139 = t131 - t114;
			let t140 = x14 & t139;
			let t141 = splat(4u32);
			let t142 = t141 * t140;
			x18 = t123 + t142;
			let t143 = ix_on(live, t0);
			let t144 = ld_u64(x0b as *const u8, t143, 88);
			let t145: R<4>;
			let t146 = bits(&live);
			if t146.count_ones() <= 2 {
				let t147 = words4(t144);
				let mut t148 = [0u32; 16];
				let mut t149 = t146;
				while t149 != 0 {
					let j = t149.trailing_zeros() as usize;
					t149 &= t149 - 1;
					let t150 = id5db5c6602de181a(l, lid0, splat(u32::MAX), ((t147[8 + j] as u64) << 32 | t147[j] as u64) as usize as *const u8);
					let t151: u64 = t150 as usize as u64;
					t148[j] = t151 as u32;
					t148[8 + j] = (t151 >> 32) as u32;
				}
				t145 = regs4(t148);
			} else {
				t145 = i2f5f39f1efc582e8(l, lid0, live, t144);
			}
			x19 = t145;
			let t152 = addrs_w(x19, live);
			let t153: R<2> = lo(x18);
			let t154 = x8 + cat_w(t153, Z2);
			x20 = lda_u32(t154, live);
			let mut t155 = live;
			loop {
				let t156 = cne_r(x20, t4);
				t155 = t155 & t156;
				if !any(&t155) { break; }
				let mut t157 = Z2;
				x21 = x20 - t114;
				x22 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				x23 = 0u32;
				let mut t158 = t155;
				loop {
					let t159 = ix_on(t158, t0);
					let t160 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t159, 88);
					let t161: R<2>;
					let t162 = bits(&t158);
					if t162.count_ones() <= 2 {
						let t163 = words4(t160);
						let t164 = words2(x1);
						let mut t165 = [0u32; 8];
						let mut t166 = t162;
						while t166 != 0 {
							let j = t166.trailing_zeros() as usize;
							t166 &= t166 - 1;
							let t167 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), ((t163[8 + j] as u64) << 32 | t163[j] as u64) as usize as *const u8, t164[j]);
							t165[j] = t167;
						}
						t161 = regs2(t165);
					} else {
						t161 = icbe997ebadc373c4(l, lid0, t158, t160, x1);
					}
					let t168 = splat(x23);
					let t169 = clt_r(t168, t161);
					let t170 = t169 & x22;
					t158 = t158 & t170;
					if !any(&t158) { break; }
					let t171: R<2> = R(core::array::from_fn(|r| vshlq_u32(x10[r], vnegq_s32(vdupq_n_s32((x23 & 31) as i32)))));
					let t172 = t171 & t114;
					let t173 = cne_r(t172, t4);
					let t174 = t158 & t173;
					if any(&t174) {
						let t175: R<4>;
						let t176 = bits(&t174);
						if t176.count_ones() <= 2 {
							let t177 = words4(x9);
							let t178 = words2(x21);
							let mut t179 = [0u32; 16];
							let mut t180 = t176;
							while t180 != 0 {
								let j = t180.trailing_zeros() as usize;
								t180 &= t180 - 1;
								let t181 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t177[8 + j] as u64) << 32 | t177[j] as u64) as usize as *const u8, t178[j], x23);
								let t182: u64 = t181 as u64;
								t179[j] = t182 as u32;
								t179[8 + j] = (t182 >> 32) as u32;
							}
							t175 = regs4(t179);
						} else {
							let t183 = splat(x23);
							t175 = i1c5ec8f209decd30(l, lid0, t174, x9, x21, t183);
						}
						let t184: R<2>;
						let t185 = bits(&t174);
						if t185.count_ones() <= 2 {
							let t186 = words2(x1);
							let mut t187 = [0u32; 8];
							let mut t188 = t185;
							while t188 != 0 {
								let j = t188.trailing_zeros() as usize;
								t188 &= t188 - 1;
								let t189 = i810d499c41928af9(l, lid0, splat(u32::MAX), t186[j], x23);
								t187[j] = t189;
							}
							t184 = regs2(t187);
						} else {
							let t190 = splat(x23);
							t184 = ia1359a0fdae0f49b(l, lid0, t174, x1, t190);
						}
						let t191 = i74c5d6a03cba888e(l, lid0, t174, x0b, x0i, t184);
						let t192 = eq64(t175, t191);
						x22 = bsl_r(t174, t192, x22);
					}
					let t193 = t158 & live;
					let t194 = x23;
					x23 = x23.wrapping_add(1u32);
				}
				let t195 = t155 & x22;
				{
					i9495b31cd8f4dbb3(l, lid0, t195, x19, 1u32);
				}
				let t196: R<2>;
				let t197 = bits(&t155);
				if t197.count_ones() <= 2 {
					let t198 = words4(x9);
					let t199 = words2(x21);
					let mut t200 = [0u32; 8];
					let mut t201 = t197;
					while t201 != 0 {
						let j = t201.trailing_zeros() as usize;
						t201 &= t201 - 1;
						let t202 = i529b6981f76f2f69(l, lid0, splat(u32::MAX), ((t198[8 + j] as u64) << 32 | t198[j] as u64) as usize as *const u8, t199[j]);
						t200[j] = t202 as u32;
					}
					t196 = regs2(t200);
				} else {
					t196 = i3a9a1e2bf6fa96be(l, lid0, t155, x9, x21);
				}
				let t203 = splat(0i32 as u32);
				let t204: R<2> = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(t196[r]), vreinterpretq_s32_u32(t203[r]))));
				let t205 = t155 & t204;
				if any(&t205) {
					t157 = t157 | t205;
				}
				let t206: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t155[r], live[r]), t157[r])));
				if any(&t206) {
					let t207: R<2>;
					let t208 = bits(&t206);
					if t208.count_ones() <= 2 {
						let mut t209 = [0u32; 8];
						let mut t210 = t208;
						while t210 != 0 {
							let j = t210.trailing_zeros() as usize;
							t210 &= t210 - 1;
							let t211: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
							let t212 = i18605706a9b4bec2(l, lid0, splat(u32::MAX), t211);
							t209[j] = if t212 { u32::MAX } else { 0 };
						}
						t207 = regs2(t209);
					} else {
						t207 = iffc1a83b28f522b4(l, lid0, t206, x0b.wrapping_add(40u64 as usize), x0i);
					}
					let t213 = t206 & t207;
					let mut t214: R<2> = t207;
					if any(&t213) {
						let t215: R<4>;
						let t216 = bits(&t213);
						if t216.count_ones() <= 2 {
							let t217 = words4(x9);
							let t218 = words2(x21);
							let t219 = words2(x16);
							let mut t220 = [0u32; 16];
							let mut t221 = t216;
							while t221 != 0 {
								let j = t221.trailing_zeros() as usize;
								t221 &= t221 - 1;
								let t222 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t217[8 + j] as u64) << 32 | t217[j] as u64) as usize as *const u8, t218[j], t219[j]);
								let t223: u64 = t222 as u64;
								t220[j] = t223 as u32;
								t220[8 + j] = (t223 >> 32) as u32;
							}
							t215 = regs4(t220);
						} else {
							t215 = i1c5ec8f209decd30(l, lid0, t213, x9, x21, x16);
						}
						let t224 = ix_on(t213, t0);
						let t225 = ld_u32(x0b.wrapping_add(40u64 as usize).wrapping_add(40u64 as usize) as *const u8, t224, 88);
						let t226: R<2> = lo(t225);
						let t227 = ge64s(t215, cat_w(t226, Z2));
						t214 = bsl_r(t213, t227, t214);
					}
					let t228 = t206 & t214;
					if any(&t228) {
						t157 = t157 | t228;
					}
					let t229: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t206[r], live[r]), t157[r])));
					if any(&t229) {
						let t230 = i828844b383d0d098(l, lid0, t229, x0b, x0i, x1, x9, x21);
						let t231 = !t230;
						let t232 = t229 & t231;
						if any(&t232) {
							t157 = t157 | t232;
						}
						let t233: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t229[r], live[r]), t157[r])));
						if any(&t233) {
							let t234 = splat(2147483648u32);
							let t235 = x21 | t234;
							let t236: R<2>;
							let t237 = bits(&t233);
							if t237.count_ones() <= 2 {
								let t238 = words2(x1);
								let t239 = words2(t235);
								let t240 = words4(x4);
								let t241 = words2(x5);
								let t242 = words2(x6);
								let mut t243 = [0u32; 8];
								let mut t244 = t237;
								while t244 != 0 {
									let j = t244.trailing_zeros() as usize;
									t244 &= t244 - 1;
									let t245 = ibb76d9f04fa9ab38(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t238[j], t239[j], 1i32, ((t240[8 + j] as u64) << 32 | t240[j] as u64) as usize as *const u8, t241[j], t242[j]);
									t243[j] = t245;
								}
								t236 = regs2(t243);
							} else {
								let t246 = splat(1i32 as u32);
								t236 = i95be87d7b8a83887(l, lid0, t233, x0b, x0i, x1, t235, t246, x4, x5, x6);
							}
							x6 = bsl_r(t233, t236, x6);
							if x3 {
								res = bsl_r(t233, x6, res);
								live = live & !t233;
							}
						}
					}
				}
				let t247 = t155 & live;
				if any(&t247) {
					let t248 = x20 - t114;
					let t249 = t141 * t248;
					let t250 = x17 + t249;
					let t251: R<2> = lo(t250);
					let t252 = x8 + cat_w(t251, Z2);
					let t253 = lda_u32(t252, t247);
					x20 = bsl_r(t247, t253, x20);
				}
				t155 = t155 & live;
			}
			if any(&live) {
				res = bsl_r(live, x6, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `k0_pass_docs_inner`.
pub(super) unsafe fn ic5998b3cd168d2d8(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x15: *const u8 = core::ptr::null();
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x23: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let [mut x22, mut x24] = [Z2; 2];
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
	x15 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x16 = ib13af61765e5a2b3(l, lid0, splat(u32::MAX), arg0, arg2);
	x17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = i6416d751ff0676a5(l, lid0, splat(u32::MAX), x16);
	let t15 = ia4ac07dfdbc72a06(l, lid0, splat(u32::MAX), x18);
	let t16 = i8e0c80718530827d(l, lid0, splat(u32::MAX), arg5, 2u32, t15 as u64);
	if !(t16) {
		return;
	}
	let t17 = iota(x9);
	let t18 = Z2;
	let t19 = ceq_r(t17, t18);
	let t20: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x13 == 0u32 { u32::MAX } else { 0 }), t19[r])));
	if any(&t20) {
		let t21: R<4>;
		let t22 = bits(&t20);
		let mut t23 = [0u32; 16];
		let mut t24 = t22;
		while t24 != 0 {
			let j = t24.trailing_zeros() as usize;
			t24 &= t24 - 1;
			let t25 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t26: u64 = t25 as usize as u64;
			t23[j] = t26 as u32;
			t23[8 + j] = (t26 >> 32) as u32;
		}
		t21 = regs4(t23);
		let t27 = i617288eb7810a06e(l, lid0, t20, t21);
		x20 = 0u32;
		loop {
			if !(x20 < 3u32) { break; }
			let t28: R<2>;
			let t29 = bits(&t20);
			let mut t30 = [0u32; 8];
			let mut t31 = t29;
			while t31 != 0 {
				let j = t31.trailing_zeros() as usize;
				t31 &= t31 - 1;
				let t32 = i5f254c85d9d175fc(l, lid0, splat(u32::MAX), x17);
				t30[j] = t32;
			}
			t28 = regs2(t30);
			let t33 = splat(3u32);
			let t34 = t28 - t33;
			let t35 = splat(x20);
			let t36 = t34 + t35;
			let t37 = i2e3e7e94b9cf091a(l, lid0, t20, x17, t36);
			let t38: R<4>;
			let t39 = bits(&t20);
			let mut t40 = [0u32; 16];
			let mut t41 = t39;
			while t41 != 0 {
				let j = t41.trailing_zeros() as usize;
				t41 &= t41 - 1;
				let t42: *const u8 = ((t37.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
				let t43 = i4dba60c571212b6a(l, lid0, splat(u32::MAX), t42);
				t40[j] = vgetq_lane_u32::<0>(t43[0]);
				t40[8 + j] = vgetq_lane_u32::<0>(t43[2]);
			}
			t38 = regs4(t40);
			let t44: R<2>;
			let t45 = bits(&t20);
			let t46 = words4(t38);
			let mut t47 = [0u32; 8];
			let mut t48 = t45;
			while t48 != 0 {
				let j = t48.trailing_zeros() as usize;
				t48 &= t48 - 1;
				let t49: *const u8 = ((t27.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16));
				let t50: *const u8 = ((t37.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
				let t51 = i4b62cc365a9eee01(l, lid0, splat(u32::MAX), t49, t50, (t46[8 + j] as u64) << 32 | t46[j] as u64);
				t47[j] = vgetq_lane_u32::<0>(t51[0]);
			}
			t44 = regs2(t47);
			x22 = t44;
			let t52 = splat(4294967295u32);
			let t53 = ceq_r(x22, t52);
			let mut t54 = Z2;
			let t55 = t20 & t53;
			let t56 = t20 & !t53;
			{
				t54 = bsl_r(t55, t18, t54);
			}
			{
				t54 = bsl_r(t56, x22, t54);
			}
			let t57 = bits(&t20);
			if t57 != 0 {
			    let j = 31 - t57.leading_zeros() as usize;
			    (x15.wrapping_add((384u32.wrapping_add(4u32.wrapping_mul(x20)) as u64) as usize) as *mut u32).write_unaligned(words2(t54)[j]);
			}
			let t58 = x20;
			x20 = x20.wrapping_add(1u32);
		}
	}
	let t59 = i29b600bfa9ac520f(l, lid0, arg0, x16, x17, x13);
	x24 = t18;
	x25 = i7e1e5d25ad7f6620(l, lid0, arg0, x16, x13);
	x26 = x9;
	loop {
		let t60 = iota(x26);
		let t61 = splat(x25);
		let t62 = clt_r(t60, t61);
		if !all(&t62) { break; }
		let t63 = ia6f2b339628e867c(l, lid0, splat(u32::MAX), t59.as_ptr(), x26);
		let mut t64 = Z2;
		let t65 = !t63;
		{
			let t66 = splat(1u32);
			t64 = bsl_r(t63, t66, t64);
		}
		{
			t64 = bsl_r(t65, t18, t64);
		}
		x24 = x24 + t64;
		x26 = x26.wrapping_add(x10);
	}
	let mut t67 = live;
	loop {
		let t68 = iota(x26);
		let t69 = splat(x25);
		let t70 = clt_r(t68, t69);
		t67 = t67 & t70;
		if !any(&t67) { break; }
		let t71: R<2>;
		let t72 = bits(&t67);
		if t72.count_ones() <= 2 {
			let mut t73 = [0u32; 8];
			let mut t74 = t72;
			while t74 != 0 {
				let j = t74.trailing_zeros() as usize;
				t74 &= t74 - 1;
				let t75 = i54e2463060880eb8(l, lid0, t59.as_ptr(), x26.wrapping_add(j as u32));
				t73[j] = vgetq_lane_u32::<0>(t75[0]);
			}
			t71 = regs2(t73);
		} else {
			t71 = ia6f2b339628e867c(l, lid0, t67, t59.as_ptr(), x26);
		}
		let mut t76 = Z2;
		let t77 = t67 & t71;
		let t78 = t67 & !t71;
		{
			let t79 = splat(1u32);
			t76 = bsl_r(t77, t79, t76);
		}
		{
			t76 = bsl_r(t78, t18, t76);
		}
		let t80 = x24 + t76;
		x24 = bsl_r(t67, t80, x24);
		let t81 = t67 & live;
		x26 = x26.wrapping_add(x10);
	}
	let t82 = i095ce40603a4dd25(l, lid0, splat(u32::MAX), x24, x9, x10, arg8);
	x24 = splat(t82);
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t83 = ceq_r(t17, t18);
		let t84 = live & t83;
		{
			let t85 = bits(&t84);
			if t85 != 0 {
			    let j = 31 - t85.leading_zeros() as usize;
			    (x15.wrapping_add((400u32.wrapping_add(4u32.wrapping_mul(x13)) as u64) as usize) as *mut u32).write_unaligned(words2(x24)[j]);
			}
		}
	}
}

/// `rr_extra`.
#[inline]
pub(super) unsafe fn ic5c78929f8acc955(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = ied776bcf0e71166d(l, lid0, live, x0, x1);
	let t1 = splat(2147483648u32);
	let t2 = t0 & t1;
	let t3 = Z2;
	res = cne_r(t2, t3);
	return res;
}

/// `layer_part_of`.
pub(super) unsafe fn ic5ca0aa7741e77d0(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(60u64 as usize) as *const u8, t1, 184);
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
		let t10 = ld_u32(x0b.wrapping_add(60u64 as usize) as *const u8, t9, 184);
		let t11 = i7cec9011636168fb(l, lid0, t7, x0b, x0i, x1, t10);
		t5 = bsl_w(t7, t11, t5);
	}
	res = t5;
	return res;
}

/// `i128_of`.
pub(super) unsafe fn ic5cb638050d1e405(l: &Launch, lid0: u32, k: R<2>, x0: i64) -> [u8; 16] {
	let mut x1_0: u64 = 0;
	let mut x1_8: i64 = 0;
	let mut live = k;
	let mut res: [u8; 16] = [0u8; 16];
	if !any(&live) { return res; }
	x1_0 = x0 as u64;
	x1_8 = x0.wrapping_shr(63i64 as u32);
	let mut t0 = [0u8; 16];
	(t0.as_mut_ptr().add(0) as *mut u64).write_unaligned(x1_0);
	(t0.as_mut_ptr().add(8) as *mut i64).write_unaligned(x1_8);
	res = (t0.as_ptr() as *const [u8; 16]).read_unaligned();
	return res;
}

/// `consolidate_ranges_items_inner`.
pub(super) unsafe fn ic5cbd4689b2deec1(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ib65f5feda66aacbd(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ib65f5feda66aacbd(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `phase_stats`.
pub(super) unsafe fn ic5ce95876e6a5b0b(l: &Launch, lid0: u32, x0: *const u8, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: u32, x4: u32, x5: u32, arg8_x6: *const u8) {
	let [mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x15] = [Z2; 7];
	let [mut x13, mut x14, mut x16] = [Z4; 3];
	let mut live = splat(u32::MAX);
	let t0 = Z2;
	x7 = t0;
	x8 = splat(x3);
	let mut t1 = live;
	loop {
		let t2 = bits(&t1);
		if t2.count_ones() <= 2 {
			let mut t3 = t2;
			while t3 != 0 {
				let j = t3.trailing_zeros() as usize;
				t3 &= t3 - 1;
				let t4 = words2(x7);
				let mut x7_j: u32 = t4[j];
				let t5 = words2(x8);
				let mut x8_j: u32 = t5[j];
				loop {
					if !(x8_j >= ((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(112)) as usize as u64) as u64).wrapping_add(12u64).wrapping_add((x7_j as u64).wrapping_mul(4u64)) as *const u32).read_unaligned().wrapping_mul(((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(112)) as usize as u64) as u64).wrapping_add(24u64).wrapping_add((x7_j as u64).wrapping_mul(4u64)) as *const u32).read_unaligned())) { break; }
					x8_j = x8_j.wrapping_sub(((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(112)) as usize as u64) as u64).wrapping_add(12u64).wrapping_add((x7_j as u64).wrapping_mul(4u64)) as *const u32).read_unaligned().wrapping_mul(((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(112)) as usize as u64) as u64).wrapping_add(24u64).wrapping_add((x7_j as u64).wrapping_mul(4u64)) as *const u32).read_unaligned()));
					let t6 = x7_j;
					x7_j = x7_j.wrapping_add(1u32);
				}
				let mut t7 = words2(x7);
				t7[j] = x7_j as u32;
				x7 = regs2(t7);
				let mut t8 = words2(x8);
				t8[j] = x8_j as u32;
				x8 = regs2(t8);
			}
			break;
		}
		let t9 = iota(x2i);
		let t10: R<2> = R(core::array::from_fn(|r| vmulq_u32(t9[r], vdupq_n_u32(112))));
		let t11: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t9[r], vdupq_n_u32(112))));
		let t12 = cat_w(lo(t10), lo(t11));
		let t13 = splat64(x2b.wrapping_add(12u64 as usize) as usize as u64) + t12;
		let t14 = cat_w(lo(t13), hi(t13));
		let t15: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x7[r])));
		let t16: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x7[r])));
		let t17 = cat_w(t15, t16);
		let t18 = t14 + t17;
		let t19 = lda_u32(t18, t1);
		let t20: R<2> = R(core::array::from_fn(|r| vmulq_u32(t9[r], vdupq_n_u32(112))));
		let t21: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t9[r], vdupq_n_u32(112))));
		let t22 = cat_w(lo(t20), lo(t21));
		let t23 = splat64(x2b.wrapping_add(24u64 as usize) as usize as u64) + t22;
		let t24 = cat_w(lo(t23), hi(t23));
		let t25: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x7[r])));
		let t26: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x7[r])));
		let t27 = cat_w(t25, t26);
		let t28 = t24 + t27;
		let t29 = lda_u32(t28, t1);
		let t30 = t19 * t29;
		let t31 = cge_r(x8, t30);
		t1 = t1 & t31;
		if !any(&t1) { break; }
		let t32: R<2> = R(core::array::from_fn(|r| vmulq_u32(t9[r], vdupq_n_u32(112))));
		let t33: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t9[r], vdupq_n_u32(112))));
		let t34 = cat_w(lo(t32), lo(t33));
		let t35 = splat64(x2b.wrapping_add(12u64 as usize) as usize as u64) + t34;
		let t36 = cat_w(lo(t35), hi(t35));
		let t37: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x7[r])));
		let t38: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x7[r])));
		let t39 = cat_w(t37, t38);
		let t40 = t36 + t39;
		let t41 = lda_u32(t40, t1);
		let t42: R<2> = R(core::array::from_fn(|r| vmulq_u32(t9[r], vdupq_n_u32(112))));
		let t43: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t9[r], vdupq_n_u32(112))));
		let t44 = cat_w(lo(t42), lo(t43));
		let t45 = splat64(x2b.wrapping_add(24u64 as usize) as usize as u64) + t44;
		let t46 = cat_w(lo(t45), hi(t45));
		let t47: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x7[r])));
		let t48: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x7[r])));
		let t49 = cat_w(t47, t48);
		let t50 = t46 + t49;
		let t51 = lda_u32(t50, t1);
		let t52 = t41 * t51;
		let t53 = x8 - t52;
		x8 = bsl_r(t1, t53, x8);
		let t54 = x7;
		x7 = x7 - t1;
	}
	let t55 = iota(x2i);
	let t56: R<2> = R(core::array::from_fn(|r| vmulq_u32(t55[r], vdupq_n_u32(112))));
	let t57: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t55[r], vdupq_n_u32(112))));
	let t58 = cat_w(lo(t56), lo(t57));
	let t59 = splat64(x2b.wrapping_add(24u64 as usize) as usize as u64) + t58;
	let t60 = cat_w(lo(t59), hi(t59));
	let t61: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x7[r])));
	let t62: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x7[r])));
	let t63 = cat_w(t61, t62);
	let t64 = t60 + t63;
	let t65 = lda_u32(t64, splat(u32::MAX));
	let mut t66x = [0u32; 8];
	let mut t66y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t66x.as_mut_ptr().add(4 * r), x8[r]); vst1q_u32(t66y.as_mut_ptr().add(4 * r), t65[r]); }
	for j in 0..8 { t66x[j] = (t66x[j] as u32).checked_div(t66y[j] as u32).unwrap_or(0) as u32; }
	x9 = R([vld1q_u32(t66x.as_ptr().add(0)), vld1q_u32(t66x.as_ptr().add(4))]);
	let t67: R<2> = R(core::array::from_fn(|r| vmulq_u32(t55[r], vdupq_n_u32(112))));
	let t68: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t55[r], vdupq_n_u32(112))));
	let t69 = cat_w(lo(t67), lo(t68));
	let t70 = splat64(x2b.wrapping_add(24u64 as usize) as usize as u64) + t69;
	let t71 = cat_w(lo(t70), hi(t70));
	let t72: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x7[r])));
	let t73: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x7[r])));
	let t74 = cat_w(t72, t73);
	let t75 = t71 + t74;
	let t76 = lda_u32(t75, splat(u32::MAX));
	let mut t77x = [0u32; 8];
	let mut t77y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t77x.as_mut_ptr().add(4 * r), x8[r]); vst1q_u32(t77y.as_mut_ptr().add(4 * r), t76[r]); }
	for j in 0..8 { t77x[j] = (t77x[j] as u32).checked_rem(t77y[j] as u32).unwrap_or(0) as u32; }
	x10 = R([vld1q_u32(t77x.as_ptr().add(0)), vld1q_u32(t77x.as_ptr().add(4))]);
	let t78 = ceq_r(x7, t0);
	let mut t79 = Z2;
	let t80 = !t78;
	if any(&t78) {
		let t81: R<2>;
		let t82 = bits(&t78);
		if t82.count_ones() <= 2 {
			let mut t83 = [0u32; 8];
			let mut t84 = t82;
			while t84 != 0 {
				let j = t84.trailing_zeros() as usize;
				t84 &= t84 - 1;
				let t85: *const u8 = (x2b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(112));
				let t86 = id0f7700759e2e227(l, lid0, splat(u32::MAX), t85);
				t83[j] = t86;
			}
			t81 = regs2(t83);
		} else {
			t81 = i59e1b4e9d550cef2(l, lid0, t78, x2b.wrapping_add(40u64 as usize), x2i);
		}
		t79 = bsl_r(t78, t81, t79);
	}
	if any(&t80) {
		let t87: R<2> = R(core::array::from_fn(|r| vmulq_u32(t55[r], vdupq_n_u32(112))));
		let t88: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t55[r], vdupq_n_u32(112))));
		let t89 = cat_w(lo(t87), lo(t88));
		let t90 = splat64(x2b as usize as u64) + t89;
		let t91 = cat_w(lo(t90), hi(t90));
		let t92: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x7[r])));
		let t93: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x7[r])));
		let t94 = cat_w(t92, t93);
		let t95 = t91 + t94;
		let t96 = lda_u32(t95, t80);
		let t97: R<2>;
		let t98 = bits(&t80);
		if t98.count_ones() <= 2 {
			let t99 = words2(t96);
			let mut t100 = [0u32; 8];
			let mut t101 = t98;
			while t101 != 0 {
				let j = t101.trailing_zeros() as usize;
				t101 &= t101 - 1;
				let t102 = iab27b13fd62717fc(l, lid0, splat(u32::MAX), x0, t99[j]);
				t100[j] = t102;
			}
			t97 = regs2(t100);
		} else {
			let t103 = splat64(x0 as usize as u64);
			t97 = if7097fcf22841b78(l, lid0, t80, t103, t96);
		}
		t79 = bsl_r(t80, t97, t79);
	}
	x11 = t79;
	let t104 = splat(1u32);
	let t105 = x10 + t104;
	let t106 = splat(1024u32);
	let t107 = t105 * t106;
	let t108 = clt_r(t107, x11);
	let mut t109 = Z2;
	let t110 = !t108;
	{
		let t111 = x10 + t104;
		let t112 = t111 * t106;
		t109 = bsl_r(t108, t112, t109);
	}
	{
		t109 = bsl_r(t110, x11, t109);
	}
	x12 = t109;
	x13 = splat64(9223372036854775807i64 as u64);
	x14 = splat64((-9223372036854775807i64).wrapping_sub(1i64) as u64);
	let t113 = x10 * t106;
	let t114 = iota(x4);
	x15 = t113 + t114;
	let mut t115 = live;
	loop {
		let t116 = clt_r(x15, x12);
		t115 = t115 & t116;
		if !any(&t115) { break; }
		let t117 = ceq_r(x7, t0);
		let mut t118 = Z4;
		let t119 = t115 & t117;
		let t120 = t115 & !t117;
		if any(&t119) {
			let t121 = i447eb7a72be9b80f(l, lid0, t119, x2b.wrapping_add(40u64 as usize), x2i, x15, x9);
			t118 = bsl_w(t119, t121, t118);
		}
		if any(&t120) {
			let t122: R<2> = R(core::array::from_fn(|r| vmulq_u32(t55[r], vdupq_n_u32(112))));
			let t123: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t55[r], vdupq_n_u32(112))));
			let t124 = cat_w(lo(t122), lo(t123));
			let t125 = splat64(x2b as usize as u64) + t124;
			let t126 = cat_w(lo(t125), hi(t125));
			let t127: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x7[r])));
			let t128: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x7[r])));
			let t129 = cat_w(t127, t128);
			let t130 = t126 + t129;
			let t131 = lda_u32(t130, t120);
			let t132: R<4>;
			let t133 = bits(&t120);
			if t133.count_ones() <= 2 {
				let t134 = words2(t131);
				let t135 = words2(x15);
				let t136 = words2(x9);
				let mut t137 = [0u32; 16];
				let mut t138 = t133;
				while t138 != 0 {
					let j = t138.trailing_zeros() as usize;
					t138 &= t138 - 1;
					let t139 = i2a7d88ba22bba310(l, lid0, splat(u32::MAX), x0, t134[j], t135[j], t136[j]);
					t137[j] = vgetq_lane_u32::<0>(t139[0]);
					t137[8 + j] = vgetq_lane_u32::<0>(t139[2]);
				}
				t132 = regs4(t137);
			} else {
				let t140 = splat64(x0 as usize as u64);
				t132 = i947fcedc5fa78b41(l, lid0, t120, t140, t131, x15, x9);
			}
			t118 = bsl_w(t120, t132, t118);
		}
		x16 = t118;
		let t141 = lt64s(x16, x13);
		let mut t142 = Z4;
		let t143 = t115 & t141;
		let t144 = t115 & !t141;
		{
			t142 = bsl_w(t143, x16, t142);
		}
		{
			t142 = bsl_w(t144, x13, t142);
		}
		x13 = bsl_w(t115, t142, x13);
		let t145 = lt64s(x14, x16);
		let mut t146 = Z4;
		let t147 = t115 & t145;
		let t148 = t115 & !t145;
		{
			t146 = bsl_w(t147, x16, t146);
		}
		{
			t146 = bsl_w(t148, x14, t146);
		}
		x14 = bsl_w(t115, t146, x14);
		let t149 = t115 & live;
		let t150 = splat(x5);
		x15 = x15 + t150;
	}
	x13 = i24871e9c6b1eb006(l, lid0, 1u32, x13, x4, x5, arg8_x6);
	x14 = i24871e9c6b1eb006(l, lid0, 2u32, x14, x4, x5, arg8_x6);
	if (((x4) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 7))) {
		return;
	} else {
		let t151 = cne_r(t114, t0);
		let t152 = live & t151;
		{
			live = live & !t152;
		}
		if any(&live) {
			let t153 = iota(x1i);
			let t154 = ix_on(live, t153);
			let t155 = ld_u64(x1b as *const u8, t154, 104);
			let t156 = ix_on(live, t153);
			let t157 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t156, 104);
			let t158 = splat(16u32.wrapping_mul(x3));
			let t159 = t157 + t158;
			let t160: R<2> = lo(t159);
			let t161 = t155 + cat_w(t160, Z2);
			sta_u64(t161, live, x13);
			let t162 = ix_on(live, t153);
			let t163 = ld_u64(x1b as *const u8, t162, 104);
			let t164 = ix_on(live, t153);
			let t165 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t164, 104);
			let t166 = splat(16u32.wrapping_mul(x3));
			let t167 = t165 + t166;
			let t168 = splat(8u32);
			let t169 = t167 + t168;
			let t170: R<2> = lo(t169);
			let t171 = t163 + cat_w(t170, Z2);
			sta_u64(t171, live, x14);
		}
	}
}

/// `cache_index_one`.
pub(super) unsafe fn ic5d8ae5b97cc6aea(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) {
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

/// `sk_vput`.
pub(super) unsafe fn ic5de1b2bef998174(l: &Launch, lid0: u32, x0: *const u8, mut x1: u32, mut x2: u64) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	loop {
		if !(x2 >= 128u64) { break; }
		let t0 = x1;
		x1 = x1.wrapping_add(1u32);
		(x0.wrapping_add((t0 as u64) as usize) as *mut u8).write_unaligned((x2 | 128u64) as u8);
		x2 = x2.wrapping_shr(7u64 as u32);
	}
	let t1 = x1;
	x1 = x1.wrapping_add(1u32);
	(x0.wrapping_add((t1 as u64) as usize) as *mut u8).write_unaligned(x2 as u8);
	res = x1;
	return res;
}

/// `blob_find`.
pub(super) unsafe fn ic6309b5fd54cdbba(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: &mut [R<4>; 4], x3: &mut [R<2>; 3]) -> R<2> {
	let mut x4: u32 = 0;
	let mut x7: u32 = 0;
	let [mut x5, mut x6] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = 0u64.wrapping_mul(8u64) as usize / 8;
	let t1 = i0a64e6086920f776(l, lid0, live, x0, x1, 0u32, (*x2)[t0]);
	x5 = i00f7acb1d50f9f1b(l, lid0, live, t1.as_ptr() as *const u8, 0u32);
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
			let t9 = ib22974c45b223b2c(l, lid0, t6, x0, x1, x5, t8);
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
			let t18 = ib22974c45b223b2c(l, lid0, t16, x0, x1, x5, t17);
			let t19: R<2> = lo(t18);
			(*x3)[0] = bsl_r(t16, t19, (*x3)[0]);
			let t20 = splat(5u32);
			let t21 = ib22974c45b223b2c(l, lid0, t16, x0, x1, x5, t20);
			let t22: R<2> = lo(t21);
			(*x3)[1] = bsl_r(t16, t22, (*x3)[1]);
			let t23 = splat(6u32);
			let t24 = ib22974c45b223b2c(l, lid0, t16, x0, x1, x5, t23);
			let t25: R<2> = lo(t24);
			(*x3)[2] = bsl_r(t16, t25, (*x3)[2]);
			let t26 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t16, t26, res);
			live = live & !t16;
		}
		let t27 = t2 & live;
		let t28 = i00f7acb1d50f9f1b(l, lid0, t27, t1.as_ptr() as *const u8, 0u32);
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

/// `seq_line`.
pub(super) unsafe fn ic63f7646e8e2e8e9(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: R<2>) -> [[u8; 32]; 8] {
	let mut x4_28: u32 = 0;
	let [mut x4_0, mut x4_4, mut x4_8, mut x4_12, mut x4_16, mut x4_20, mut x4_24] = [Z2; 7];
	let mut live = k;
	let mut res: [[u8; 32]; 8] = [[0u8; 32]; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(68u64 as usize) as *const u8, t1, 184);
	let t3 = clt_r(x1, t2);
	let mut t4 = Z2;
	let t5 = live & t3;
	let t6 = live & !t3;
	{
		let t7 = Z2;
		t4 = bsl_r(t5, t7, t4);
	}
	if any(&t6) {
		let t8 = ix_on(t6, t0);
		let t9 = ld_u32(x0b.wrapping_add(68u64 as usize) as *const u8, t8, 184);
		let t10 = ix_on(t6, t0);
		let t11 = ld_u32(x0b.wrapping_add(80u64 as usize) as *const u8, t10, 184);
		let t12 = t9 + t11;
		let t13 = clt_r(x1, t12);
		let mut t14 = Z2;
		let t15 = t6 & t13;
		let t16 = t6 & !t13;
		{
			let t17 = splat(1u32);
			t14 = bsl_r(t15, t17, t14);
		}
		{
			let t18 = splat(2u32);
			t14 = bsl_r(t16, t18, t14);
		}
		t4 = bsl_r(t6, t14, t4);
	}
	x4_0 = t4;
	x4_4 = x1;
	x4_8 = x2;
	let t19 = ix_on(live, t0);
	let t20 = ld_u32(x0b.wrapping_add(68u64 as usize) as *const u8, t19, 184);
	let t21 = clt_r(x1, t20);
	let mut t22 = Z2;
	let t23 = live & t21;
	let t24 = live & !t21;
	{
		let t25 = Z2;
		t22 = bsl_r(t23, t25, t22);
	}
	if any(&t24) {
		let t26 = ix_on(t24, t0);
		let t27 = ld_u32(x0b.wrapping_add(68u64 as usize) as *const u8, t26, 184);
		let t28 = ix_on(t24, t0);
		let t29 = ld_u32(x0b.wrapping_add(80u64 as usize) as *const u8, t28, 184);
		let t30 = t27 + t29;
		let t31 = clt_r(x1, t30);
		let mut t32 = Z2;
		let t33 = t24 & t31;
		let t34 = t24 & !t31;
		if any(&t33) {
			let t35 = ix_on(t33, t0);
			let t36 = ld_u32(x0b.wrapping_add(68u64 as usize) as *const u8, t35, 184);
			let t37 = x1 - t36;
			t32 = bsl_r(t33, t37, t32);
		}
		if any(&t34) {
			let t38 = ix_on(t34, t0);
			let t39 = ld_u32(x0b.wrapping_add(68u64 as usize) as *const u8, t38, 184);
			let t40 = x1 - t39;
			let t41 = ix_on(t34, t0);
			let t42 = ld_u32(x0b.wrapping_add(80u64 as usize) as *const u8, t41, 184);
			let t43 = t40 - t42;
			t32 = bsl_r(t34, t43, t32);
		}
		t22 = bsl_r(t24, t32, t22);
	}
	x4_12 = t22;
	let t44 = ix_on(live, t0);
	let t45 = ld_u32(x0b.wrapping_add(72u64 as usize) as *const u8, t44, 184);
	let t46 = splat(2u32);
	let t47 = ceq_r(t45, t46);
	let mut t48 = Z2;
	let t49 = live & t47;
	let t50 = live & !t47;
	{
		let t51: R<2> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vdupq_n_s32((12u32 & 31) as i32))));
		t48 = bsl_r(t49, t51, t48);
	}
	{
		let t52 = Z2;
		t48 = bsl_r(t50, t52, t48);
	}
	x4_16 = t48;
	let t53 = ix_on(live, t0);
	let t54 = ld_u32(x0b.wrapping_add(72u64 as usize) as *const u8, t53, 184);
	let t55 = ceq_r(t54, t46);
	let mut t56 = Z2;
	let t57 = live & t55;
	let t58 = live & !t55;
	if any(&t57) {
		let t59 = ix_on(t57, t0);
		let t60 = ld_u32(x0b.wrapping_add(64u64 as usize) as *const u8, t59, 184);
		let t61 = t60 - x4_16;
		let t62: R<2>;
		let t63 = bits(&t57);
		if t63.count_ones() <= 2 {
			let t64 = words2(t61);
			let mut t65 = [0u32; 8];
			let mut t66 = t63;
			while t66 != 0 {
				let j = t66.trailing_zeros() as usize;
				t66 &= t66 - 1;
				let t67 = i5448c2ef59dd0f74(l, lid0, splat(u32::MAX), 4096u32, t64[j]);
				t65[j] = t67;
			}
			t62 = regs2(t65);
		} else {
			let t68 = splat(4096u32);
			t62 = i3fbb7c903d16894b(l, lid0, t57, t68, t61);
		}
		t56 = bsl_r(t57, t62, t56);
	}
	if any(&t58) {
		let t69 = ix_on(t58, t0);
		let t70 = ld_u32(x0b.wrapping_add(64u64 as usize) as *const u8, t69, 184);
		t56 = bsl_r(t58, t70, t56);
	}
	x4_20 = t56;
	let t71: R<2> = R(core::array::from_fn(|r| vshlq_u32(x4_16[r], vdupq_n_s32(-7))));
	x4_24 = i9dc3d0eee19dc4fc(l, lid0, live, x0b, x0i, x1, t71, x2);
	x4_28 = 384u32;
	let mut t72 = [[0u8; 32]; 8];
	let t73 = words2(x4_0);
	let t74 = words2(x4_4);
	let t75 = words2(x4_8);
	let t76 = words2(x4_12);
	let t77 = words2(x4_16);
	let t78 = words2(x4_20);
	let t79 = words2(x4_24);
	for j in 0..8 { (t72[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t73[j]); (t72[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t74[j]); (t72[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t75[j]); (t72[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t76[j]); (t72[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t77[j]); (t72[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t78[j]); (t72[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t79[j]); (t72[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x4_28); }
	for j in 0..8 { { res[j] = (((t72.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
	return res;
}

/// `clif_f16_ld`.
#[inline]
pub(super) unsafe fn ic65a01c882b55ec6(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>, x3: R<2>, x4: u32) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	res = ic854225e04112459(l, lid0, live, x0, x2, x3, x4);
	return res;
}

/// `delta_sort_to`.
pub(super) unsafe fn ic69443f126937187(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if (((x0.wrapping_add((((x1).wrapping_add(4u32)) as u64) as usize) as *const u32).read_unaligned()) != (0u32)) {
		t0 = x2;
	} else {
		t0 = x3;
	}
	res = t0;
	return res;
}

/// `wave_head_size_inner`.
pub(super) unsafe fn ic6ddbb9628d49b48(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: *const u8 = core::ptr::null();
	let mut x16: u32 = 0;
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
		x11 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = 0u32;
		x13 = 16u32;
		x14 = 0u32;
		let mut t11 = live;
		loop {
			let t12: R<2>;
			let t13 = bits(&t11);
			if t13.count_ones() <= 2 {
				let mut t14 = [0u32; 8];
				let mut t15 = t13;
				while t15 != 0 {
					let j = t15.trailing_zeros() as usize;
					t15 &= t15 - 1;
					let t16 = ib088d4c63183690b(l, lid0, splat(u32::MAX), x11);
					t14[j] = t16;
				}
				t12 = regs2(t14);
			} else {
				let t17 = ib088d4c63183690b(l, lid0, t11, x11);
				t12 = splat(t17);
			}
			let t18 = splat(x14);
			let t19 = clt_r(t18, t12);
			t11 = t11 & t19;
			if !any(&t11) { break; }
			let t20: R<2>;
			let t21 = bits(&t11);
			if t21.count_ones() <= 2 {
				let mut t22 = [0u32; 8];
				let mut t23 = t21;
				while t23 != 0 {
					let j = t23.trailing_zeros() as usize;
					t23 &= t23 - 1;
					let t24 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x11, x14, 3u32);
					t22[j] = t24;
				}
				t20 = regs2(t22);
			} else {
				let t25 = i42df9b8a8d868343(l, lid0, t11, x11, x14, 3u32);
				t20 = splat(t25);
			}
			let t26 = ix_on(t11, t20);
			let t27 = ld_u32(x11 as *const u8, t26, 1);
			let t28: R<2> = R(core::array::from_fn(|r| vshlq_u32(t27[r], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))));
			let t29 = splat(6u32);
			let t30 = ceq_r(t28, t29);
			let t31 = t30 & t11;
			if any(&t31) {
				let t32 = x12;
				x12 = x12.wrapping_add(1u32);
			}
			let t33 = t11 & live;
			let t34 = x14;
			x14 = x14.wrapping_add(1u32);
		}
		loop {
			if !(x13 < 2u32.wrapping_mul(x12)) { break; }
			x13 = x13.wrapping_mul(2u32);
		}
		let t35 = i8e0c80718530827d(l, lid0, live, arg5, 4u32, 384u32.wrapping_add(16u32.wrapping_mul(x13)) as u64);
		if !(t35) {
			return;
		}
		x15 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		(x15.wrapping_add(320usize) as *mut u32).write_unaligned(x13);
		x16 = 0u32;
		loop {
			if !(x16 < 4u32.wrapping_mul(x13)) { break; }
			(x15.wrapping_add((384u32.wrapping_add(4u32.wrapping_mul(x16)) as u64) as usize) as *mut u32).write_unaligned(0u32);
			let t36 = x16;
			x16 = x16.wrapping_add(1u32);
		}
	}
}

/// `ch_before`.
#[inline]
pub(super) unsafe fn ic715c7a72311d0df(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<4>, x3: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = lt64s(x0, x2);
	let t1 = eq64(x0, x2);
	let t2 = lt64s(x1, x3);
	let t3 = t1 & t2;
	res = t0 | t3;
	return res;
}

/// `wave_head_scan_inner`.
pub(super) unsafe fn ic7201f9d72083930(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: *const u8 = core::ptr::null();
	let mut x14: *const u8 = core::ptr::null();
	let mut x15: *const u8 = core::ptr::null();
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: u32 = 0;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x21: u32 = 0;
	let mut x23: u32 = 0;
	let mut x25: *const u8 = core::ptr::null();
	let mut x28: u32 = 0;
	let mut x30: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: u32 = 0;
	let mut x38: u32 = 0;
	let mut x44: u32 = 0;
	let mut x47: u32 = 0;
	let mut x49: u32 = 0;
	let mut x56: u32 = 0;
	let mut x57: u32 = 0;
	let mut x59: u32 = 0;
	let mut x63: u32 = 0;
	let mut x65: u32 = 0;
	let mut x66: u32 = 0;
	let mut x68: u32 = 0;
	let mut x71: u32 = 0;
	let [mut x20, mut x24, mut x26, mut x27, mut x31, mut x32, mut x33, mut x34, mut x37, mut x39, mut x41, mut x42, mut x45, mut x46, mut x48, mut x50, mut x51, mut x52, mut x54, mut x55, mut x58, mut x60, mut x61, mut x62, mut x64, mut x67, mut x69, mut x70] = [Z2; 28];
	let [mut x22, mut x29, mut x40, mut x43, mut x53] = [Z4; 5];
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
		x17 = (arg2 as *const u32).read_unaligned();
		x18 = (arg2.wrapping_add(12usize) as *const u32).read_unaligned();
		x19 = ib088d4c63183690b(l, lid0, live, x15);
		let t11 = Z2;
		x20 = t11;
		let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = i3155d5f1660c1e67(l, lid0, live, arg1, t12, t13, 5u32, x18, 2u32);
		x22 = splat64(0u64);
		x23 = 0u32;
		loop {
			if !(x23 < x19) { break; }
			let t15 = i343a98448a0b0659(l, lid0, live, x11, x14, x15, x23, x17, x18);
			let t16 = splat(4294967295u32);
			let t17 = cne_r(t15, t16);
			let t18 = live & t17;
			let mut t19: R<2> = t17;
			if any(&t18) {
				let t20: R<2>;
				let t21 = bits(&t18);
				if t21.count_ones() <= 2 {
					let mut t22 = [0u32; 8];
					let mut t23 = t21;
					while t23 != 0 {
						let j = t23.trailing_zeros() as usize;
						t23 &= t23 - 1;
						let t24 = i55481fb557eee282(l, lid0, splat(u32::MAX), x11, x14, x15, x23, x17);
						t22[j] = vgetq_lane_u32::<0>(t24[0]);
					}
					t20 = regs2(t22);
				} else {
					t20 = i55481fb557eee282(l, lid0, t18, x11, x14, x15, x23, x17);
				}
				t19 = bsl_r(t18, t20, t19);
			}
			let t25 = live & t19;
			{
				let t26 = x20;
				x20 = x20 - t25;
			}
			let t27 = x23;
			x23 = x23.wrapping_add(1u32);
		}
		let t28 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t29 = id97af64fc56f8a79(l, lid0, live, t28);
		x24 = splat(t29);
		let t30 = cgt_r(x20, t11);
		let t31 = live & t30;
		let mut t32: R<2> = t30;
		if any(&t31) {
			let t33 = x24 + x20;
			let t34 = splat(32u32);
			let t35 = t34 * t33;
			let t36 = splat(448u32);
			let t37 = t36 + t35;
			let t38 = cat_w(lo(t37), Z2);
			let t39 = i232d6db3e563b71e(l, lid0, t31, arg5, 14u32, t38);
			let t40 = !t39;
			t32 = bsl_r(t31, t40, t32);
		}
		let t41 = live & t32;
		{
			live = live & !t41;
		}
		if any(&live) {
			x25 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let mut t42: bool = (x25.wrapping_add(352usize) as *const u32).read_unaligned() != 0u32;
			if t42 {
				t42 = (x25.wrapping_add(360usize) as *const u32).read_unaligned() == 0u32;
			}
			if t42 {
				x26 = t11;
				x27 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x28 = 0u32;
				loop {
					if !(x28 < 8u32) { break; }
					let mut t43 = Z2;
					let t44 = icc4d9245d95b658a(l, lid0, live, x14, x18.wrapping_mul(8u32).wrapping_add(x28));
					if !(t44) {
						t43 = t43 | live;
					}
					let t45: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(live[r], live[r]), t43[r])));
					if any(&t45) {
						let t46 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						x27 = bsl_r(t45, t46, x27);
						let t47: R<4>;
						let t48 = bits(&t45);
						if t48.count_ones() <= 2 {
							let mut t49 = [0u32; 16];
							let mut t50 = t48;
							while t50 != 0 {
								let j = t50.trailing_zeros() as usize;
								t50 &= t50 - 1;
								let t51: u32 = (arg1.wrapping_add((5u32.wrapping_add(x28) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
								let t52 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, t51);
								let t53: u64 = t52 as usize as u64;
								t49[j] = t53 as u32;
								t49[8 + j] = (t53 >> 32) as u32;
							}
							t47 = regs4(t49);
						} else {
							let t54: u32 = (arg1.wrapping_add((5u32.wrapping_add(x28) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
							let t55 = if760e5411abc21d8(l, lid0, t45, arg0, t54);
							t47 = splat64(t55 as usize as u64);
						}
						x29 = t47;
						let t56 = addrs_w(x29, t45);
						let t57: R<2>;
						let t58 = bits(&t45);
						if t58.count_ones() <= 2 {
							let t59 = words4(x29);
							let mut t60 = [0u32; 8];
							let mut t61 = t58;
							while t61 != 0 {
								let j = t61.trailing_zeros() as usize;
								t61 &= t61 - 1;
								let t62 = idd17666eae9f8eed(l, lid0, splat(u32::MAX), ((t59[8 + j] as u64) << 32 | t59[j] as u64) as usize as *const u8);
								t60[j] = if t62 { u32::MAX } else { 0 };
							}
							t57 = regs2(t60);
						} else {
							t57 = idf1bf0d3e4699a50(l, lid0, t45, x29);
						}
						let t63 = t45 & t57;
						{
							let t64 = x29 + splat64(332u64);
							let t65: [usize; 8] = core::array::from_fn(|j| t56[j].wrapping_add(332u64 as u64 as usize));
							let t66 = ldj_u32(|j| (t65[j] as *const u8) as *const u8);
							let t67 = x26 + t66;
							x26 = bsl_r(t63, t67, x26);
						}
					}
					let t68 = x28;
					x28 = x28.wrapping_add(1u32);
				}
				x30 = 0u32;
				let mut t69 = live;
				loop {
					let t70: R<2>;
					let t71 = bits(&t69);
					if t71.count_ones() <= 2 {
						let mut t72 = [0u32; 8];
						let mut t73 = t71;
						while t73 != 0 {
							let j = t73.trailing_zeros() as usize;
							t73 &= t73 - 1;
							let t74 = i5970ec8cf571d498(l, lid0, splat(u32::MAX), x14);
							t72[j] = t74;
						}
						t70 = regs2(t72);
					} else {
						let t75 = i5970ec8cf571d498(l, lid0, t69, x14);
						t70 = splat(t75);
					}
					let t76 = splat(x30);
					let t77 = clt_r(t76, t70);
					t69 = t69 & t77;
					if !any(&t69) { break; }
					let t78: R<2>;
					let t79 = bits(&t69);
					if t79.count_ones() <= 2 {
						let mut t80 = [0u32; 8];
						let mut t81 = t79;
						while t81 != 0 {
							let j = t81.trailing_zeros() as usize;
							t81 &= t81 - 1;
							let t82 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x14, x30, 4u32);
							t80[j] = t82;
						}
						t78 = regs2(t80);
					} else {
						let t83 = i4e5e03d51a50f3d7(l, lid0, t69, x14, x30, 4u32);
						t78 = splat(t83);
					}
					x31 = t78;
					let t84 = splat(4294967295u32);
					let t85 = cne_r(x31, t84);
					let t86: R<2> = R(core::array::from_fn(|r| vshlq_u32(x31[r], vdupq_n_s32(-3))));
					let t87 = splat(x18);
					let t88 = ceq_r(t86, t87);
					let t89 = t85 & t88;
					let t90 = t69 & t89;
					let mut t91: R<2> = t89;
					if any(&t90) {
						let t92: R<2>;
						let t93 = bits(&t90);
						if t93.count_ones() <= 2 {
							let t94 = words2(x31);
							let mut t95 = [0u32; 8];
							let mut t96 = t93;
							while t96 != 0 {
								let j = t96.trailing_zeros() as usize;
								t96 &= t96 - 1;
								let t97 = icc4d9245d95b658a(l, lid0, splat(u32::MAX), x14, t94[j]);
								t95[j] = if t97 { u32::MAX } else { 0 };
							}
							t92 = regs2(t95);
						} else {
							let t98 = splat64(x14 as usize as u64);
							t92 = i8012ae76150c141c(l, lid0, t90, t98, x31);
						}
						t91 = bsl_r(t90, t92, t91);
					}
					let t99 = t69 & t91;
					if any(&t99) {
						let t100: R<2>;
						let t101 = bits(&t99);
						if t101.count_ones() <= 2 {
							let mut t102 = [0u32; 8];
							let mut t103 = t101;
							while t103 != 0 {
								let j = t103.trailing_zeros() as usize;
								t103 &= t103 - 1;
								let t104 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x14, x30, 2u32);
								t102[j] = t104;
							}
							t100 = regs2(t102);
						} else {
							let t105 = i4e5e03d51a50f3d7(l, lid0, t99, x14, x30, 2u32);
							t100 = splat(t105);
						}
						let t106: R<2>;
						let t107 = bits(&t99);
						if t107.count_ones() <= 2 {
							let t108 = words2(t100);
							let mut t109 = [0u32; 8];
							let mut t110 = t107;
							while t110 != 0 {
								let j = t110.trailing_zeros() as usize;
								t110 &= t110 - 1;
								let t111 = ifdbc22b1ff5e4746(l, lid0, splat(u32::MAX), arg0, t108[j]);
								t109[j] = t111;
							}
							t106 = regs2(t109);
						} else {
							let t112 = splat64(arg0 as usize as u64);
							t106 = if026991bc18d4f25(l, lid0, t99, t112, t100);
						}
						let t113 = x26 + t106;
						x26 = bsl_r(t99, t113, x26);
					}
					let t114 = t69 & live;
					let t115 = x30;
					x30 = x30.wrapping_add(1u32);
				}
				let t116 = live & x27;
				if any(&t116) {
					let t117 = splat(16u32);
					x32 = t117;
					let mut t118 = t116;
					loop {
						let t119 = bits(&t118);
						if t119.count_ones() <= 2 {
							let mut t120 = t119;
							while t120 != 0 {
								let j = t120.trailing_zeros() as usize;
								t120 &= t120 - 1;
								let t121 = words2(x26);
								let mut x26_j: u32 = t121[j];
								let t122 = words2(x32);
								let mut x32_j: u32 = t122[j];
								loop {
									if !(x32_j < 2u32.wrapping_mul(x26_j)) { break; }
									x32_j = x32_j.wrapping_mul(2u32);
								}
								let mut t123 = words2(x32);
								t123[j] = x32_j as u32;
								x32 = regs2(t123);
							}
							break;
						}
						let t124 = splat(2u32);
						let t125 = t124 * x26;
						let t126 = clt_r(x32, t125);
						t118 = t118 & t126;
						if !any(&t118) { break; }
						let t127 = x32 * t124;
						x32 = bsl_r(t118, t127, x32);
					}
					x33 = t11;
					let t128: R<2>;
					let t129 = bits(&t116);
					if t129.count_ones() <= 2 {
						let t130 = words2(x32);
						let mut t131 = [0u32; 8];
						let mut t132 = t129;
						while t132 != 0 {
							let j = t132.trailing_zeros() as usize;
							t132 &= t132 - 1;
							let t133 = ifecf60dd9925c101(l, lid0, splat(u32::MAX), t130[j]);
							t131[j] = t133;
						}
						t128 = regs2(t131);
					} else {
						t128 = i74cc5bcae0ac2465(l, lid0, t116, x32);
					}
					let t134 = splat(4u32);
					let t135 = t128 + t134;
					let t136 = splat(160u32);
					x34 = t135 + t136;
					x35 = (x11.wrapping_add(520usize) as *const u32).read_unaligned();
					x36 = 0u32;
					't137: loop {
						if !(x36 < x35) { break; }
						let t138: R<2>;
						let t139 = bits(&t116);
						if t139.count_ones() <= 2 {
							let mut t140 = [0u32; 8];
							let mut t141 = t139;
							while t141 != 0 {
								let j = t141.trailing_zeros() as usize;
								t141 &= t141 - 1;
								let t142 = id0261111f972eda2(l, lid0, splat(u32::MAX), x11, 520u32, x36);
								t140[j] = t142;
							}
							t138 = regs2(t140);
						} else {
							let t143 = id0261111f972eda2(l, lid0, t116, x11, 520u32, x36);
							t138 = splat(t143);
						}
						let t144: R<2>;
						let t145 = bits(&t116);
						if t145.count_ones() <= 2 {
							let t146 = words2(t138);
							let mut t147 = [0u32; 8];
							let mut t148 = t145;
							while t148 != 0 {
								let j = t148.trailing_zeros() as usize;
								t148 &= t148 - 1;
								let t149 = i62155d9512bf46fa(l, lid0, splat(u32::MAX), x11, t146[j]);
								t147[j] = t149;
							}
							t144 = regs2(t147);
						} else {
							let t150 = splat64(x11 as usize as u64);
							t144 = i3235ebf0dfd9f4aa(l, lid0, t116, t150, t138);
						}
						let t151 = splat(24u32);
						let t152 = t144 + t151;
						let t153 = ix_on(t116, t152);
						x37 = ld_u32(x11 as *const u8, t153, 1);
						x38 = 1u32;
						let mut t154 = t116;
						loop {
							let t155 = splat(x38);
							let t156 = clt_r(t155, x37);
							t154 = t154 & t156;
							if !any(&t154) { break; }
							let mut t157 = Z2;
							let t158: R<2>;
							let t159 = bits(&t154);
							if t159.count_ones() <= 2 {
								let mut t160 = [0u32; 8];
								let mut t161 = t159;
								while t161 != 0 {
									let j = t161.trailing_zeros() as usize;
									t161 &= t161 - 1;
									let t162 = ic2b53ac4928f2e10(l, lid0, splat(u32::MAX), x11, x14, x18, x36, x38);
									t160[j] = vgetq_lane_u32::<0>(t162[0]);
								}
								t158 = regs2(t160);
							} else {
								t158 = ic2b53ac4928f2e10(l, lid0, t154, x11, x14, x18, x36, x38);
							}
							x39 = t158;
							let t163 = ceq_r(x39, t11);
							let t164 = t154 & !t163;
							let mut t165: R<2> = t163;
							if any(&t164) {
								let t166: R<2>;
								let t167 = bits(&t164);
								if t167.count_ones() <= 2 {
									let t168 = words2(x39);
									let mut t169 = [0u32; 8];
									let mut t170 = t167;
									while t170 != 0 {
										let j = t170.trailing_zeros() as usize;
										t170 &= t170 - 1;
										let t171 = ifdcd743e7e9dcd35(l, lid0, splat(u32::MAX), x11, x14, x18, x36, x38, t168[j]);
										t169[j] = vgetq_lane_u32::<0>(t171[0]);
									}
									t166 = regs2(t169);
								} else {
									t166 = i0d6a1372de3724cd(l, lid0, t164, x11, x14, x18, x36, x38, x39);
								}
								let t172 = !t166;
								t165 = bsl_r(t164, t172, t165);
							}
							let t173 = t154 & t165;
							if any(&t173) {
								t157 = t157 | t173;
							}
							let t174: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t154[r], live[r]), t157[r])));
							if any(&t174) {
								let t175 = splat(1u32);
								let t176 = x39 - t175;
								let t177 = splat(255u32);
								let t178 = t176 & t177;
								let t179 = splat(5u32);
								let t180 = t179 + t178;
								let t181 = ix_on(t174, t180);
								let t182 = arg1 as *const u32;
								let mut t183 = Z2;
								let t184 = words2(t181);
								t183 = ldj_u32(|j| t182.add(t184[j] as usize) as *const u8);
								let t185: R<4>;
								let t186 = bits(&t174);
								if t186.count_ones() <= 2 {
									let t187 = words2(t183);
									let mut t188 = [0u32; 16];
									let mut t189 = t186;
									while t189 != 0 {
										let j = t189.trailing_zeros() as usize;
										t189 &= t189 - 1;
										let t190 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, t187[j]);
										let t191: u64 = t190 as usize as u64;
										t188[j] = t191 as u32;
										t188[8 + j] = (t191 >> 32) as u32;
									}
									t185 = regs4(t188);
								} else {
									let t192 = splat64(arg0 as usize as u64);
									t185 = i09ae6b003498f218(l, lid0, t174, t192, t183);
								}
								x40 = t185;
								let t193 = addrs_w(x40, t174);
								let t194: R<2>;
								let t195 = bits(&t174);
								if t195.count_ones() <= 2 {
									let t196 = words4(x40);
									let mut t197 = [0u32; 8];
									let mut t198 = t195;
									while t198 != 0 {
										let j = t198.trailing_zeros() as usize;
										t198 &= t198 - 1;
										let t199 = idd17666eae9f8eed(l, lid0, splat(u32::MAX), ((t196[8 + j] as u64) << 32 | t196[j] as u64) as usize as *const u8);
										t197[j] = if t199 { u32::MAX } else { 0 };
									}
									t194 = regs2(t197);
								} else {
									t194 = idf1bf0d3e4699a50(l, lid0, t174, x40);
								}
								let mut t200 = Z2;
								let t201 = t174 & t194;
								let t202 = t174 & !t194;
								{
									let t203 = x40 + splat64(332u64);
									let t204: [usize; 8] = core::array::from_fn(|j| t193[j].wrapping_add(332u64 as u64 as usize));
									let t205 = ldj_u32(|j| (t204[j] as *const u8) as *const u8);
									t200 = bsl_r(t201, t205, t200);
								}
								{
									t200 = bsl_r(t202, t11, t200);
								}
								x41 = t200;
								x42 = t117;
								let mut t206 = t174;
								loop {
									let t207 = bits(&t206);
									if t207.count_ones() <= 2 {
										let mut t208 = t207;
										while t208 != 0 {
											let j = t208.trailing_zeros() as usize;
											t208 &= t208 - 1;
											let t209 = words2(x41);
											let mut x41_j: u32 = t209[j];
											let t210 = words2(x42);
											let mut x42_j: u32 = t210[j];
											loop {
												if !(x42_j < 2u32.wrapping_mul(x41_j)) { break; }
												x42_j = x42_j.wrapping_mul(2u32);
											}
											let mut t211 = words2(x42);
											t211[j] = x42_j as u32;
											x42 = regs2(t211);
										}
										break;
									}
									let t212 = splat(2u32);
									let t213 = t212 * x41;
									let t214 = clt_r(x42, t213);
									t206 = t206 & t214;
									if !any(&t206) { break; }
									let t215 = x42 * t212;
									x42 = bsl_r(t206, t215, x42);
								}
								let t216 = x33;
								x33 = x33 - t174;
								let t217 = x42 + x41;
								let t218 = t134 * t217;
								let t219 = x34 + t218;
								x34 = bsl_r(t174, t219, x34);
							}
							let t220 = t154 & live;
							let t221 = x38;
							x38 = x38.wrapping_add(1u32);
						}
						let t222 = x36;
						x36 = x36.wrapping_add(1u32);
					}
					let t223 = splat(8u32);
					let t224 = cgt_r(x33, t223);
					let t225 = t116 & t224;
					if any(&t225) {
						ie156a8186161e7b1(l, lid0, t225, x25, arg5, 5u32);
						live = live & !t225;
					}
					let t226 = t116 & live;
					if any(&t226) {
						let t227 = cat_w(lo(x34), Z2);
						let t228 = i232d6db3e563b71e(l, lid0, t226, arg5, 15u32, t227);
						let t229 = !t228;
						let t230 = t226 & t229;
						{
							live = live & !t230;
						}
						let t231 = t226 & live;
						if any(&t231) {
							let t232: R<4>;
							let t233 = bits(&t231);
							if t233.count_ones() <= 2 {
								let mut t234 = [0u32; 16];
								let mut t235 = t233;
								while t235 != 0 {
									let j = t235.trailing_zeros() as usize;
									t235 &= t235 - 1;
									let t236 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
									let t237: u64 = t236 as usize as u64;
									t234[j] = t237 as u32;
									t234[8 + j] = (t237 >> 32) as u32;
								}
								t232 = regs4(t234);
							} else {
								let t238 = if760e5411abc21d8(l, lid0, t231, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
								t232 = splat64(t238 as usize as u64);
							}
							x43 = t232;
							let t239 = addrs_w(x43, t231);
							x44 = 0u32;
							let mut t240 = t231;
							loop {
								let t241 = splat(x44);
								let t242 = clt_r(t241, x32);
								t240 = t240 & t242;
								if !any(&t240) { break; }
								let t243 = x43 + splat64(328u32.wrapping_add(4u32.wrapping_mul(x44)) as u64);
								let t244: [usize; 8] = core::array::from_fn(|j| t239[j].wrapping_add((328u32.wrapping_add(4u32.wrapping_mul(x44)) as u64) as u64 as usize));
								sta_u32(t243, t240, t11);
								let t245 = t240 & live;
								let t246 = x44;
								x44 = x44.wrapping_add(1u32);
							}
							let t247 = x43 + splat64(320u64);
							let t248: [usize; 8] = core::array::from_fn(|j| t239[j].wrapping_add(320u64 as u64 as usize));
							sta_u32(t247, t231, x32);
							let t249: R<2>;
							let t250 = bits(&t231);
							if t250.count_ones() <= 2 {
								let t251 = words2(x32);
								let mut t252 = [0u32; 8];
								let mut t253 = t250;
								while t253 != 0 {
									let j = t253.trailing_zeros() as usize;
									t253 &= t253 - 1;
									let t254 = ifecf60dd9925c101(l, lid0, splat(u32::MAX), t251[j]);
									t252[j] = t254;
								}
								t249 = regs2(t252);
							} else {
								t249 = i74cc5bcae0ac2465(l, lid0, t231, x32);
							}
							let t255: R<2> = lo(t249);
							let t256 = x43 + cat_w(t255, Z2);
							sta_u32(t256, t231, x33);
							x45 = t11;
							let t257: R<2>;
							let t258 = bits(&t231);
							if t258.count_ones() <= 2 {
								let t259 = words2(x32);
								let mut t260 = [0u32; 8];
								let mut t261 = t258;
								while t261 != 0 {
									let j = t261.trailing_zeros() as usize;
									t261 &= t261 - 1;
									let t262 = ifecf60dd9925c101(l, lid0, splat(u32::MAX), t259[j]);
									t260[j] = t262;
								}
								t257 = regs2(t260);
							} else {
								t257 = i74cc5bcae0ac2465(l, lid0, t231, x32);
							}
							let t263 = t257 + t134;
							x46 = t263 + t136;
							x47 = 0u32;
							't264: loop {
								if !(x47 < x35) { break; }
								let t265: R<2>;
								let t266 = bits(&t231);
								if t266.count_ones() <= 2 {
									let mut t267 = [0u32; 8];
									let mut t268 = t266;
									while t268 != 0 {
										let j = t268.trailing_zeros() as usize;
										t268 &= t268 - 1;
										let t269 = id0261111f972eda2(l, lid0, splat(u32::MAX), x11, 520u32, x47);
										t267[j] = t269;
									}
									t265 = regs2(t267);
								} else {
									let t270 = id0261111f972eda2(l, lid0, t231, x11, 520u32, x47);
									t265 = splat(t270);
								}
								let t271: R<2>;
								let t272 = bits(&t231);
								if t272.count_ones() <= 2 {
									let t273 = words2(t265);
									let mut t274 = [0u32; 8];
									let mut t275 = t272;
									while t275 != 0 {
										let j = t275.trailing_zeros() as usize;
										t275 &= t275 - 1;
										let t276 = i62155d9512bf46fa(l, lid0, splat(u32::MAX), x11, t273[j]);
										t274[j] = t276;
									}
									t271 = regs2(t274);
								} else {
									let t277 = splat64(x11 as usize as u64);
									t271 = i3235ebf0dfd9f4aa(l, lid0, t231, t277, t265);
								}
								let t278 = splat(24u32);
								let t279 = t271 + t278;
								let t280 = ix_on(t231, t279);
								x48 = ld_u32(x11 as *const u8, t280, 1);
								x49 = 1u32;
								let mut t281 = t231;
								loop {
									let t282 = splat(x49);
									let t283 = clt_r(t282, x48);
									t281 = t281 & t283;
									if !any(&t281) { break; }
									let mut t284 = Z2;
									let t285: R<2>;
									let t286 = bits(&t281);
									if t286.count_ones() <= 2 {
										let mut t287 = [0u32; 8];
										let mut t288 = t286;
										while t288 != 0 {
											let j = t288.trailing_zeros() as usize;
											t288 &= t288 - 1;
											let t289 = ic2b53ac4928f2e10(l, lid0, splat(u32::MAX), x11, x14, x18, x47, x49);
											t287[j] = vgetq_lane_u32::<0>(t289[0]);
										}
										t285 = regs2(t287);
									} else {
										t285 = ic2b53ac4928f2e10(l, lid0, t281, x11, x14, x18, x47, x49);
									}
									x50 = t285;
									let t290 = ceq_r(x50, t11);
									let t291 = t281 & !t290;
									let mut t292: R<2> = t290;
									if any(&t291) {
										let t293: R<2>;
										let t294 = bits(&t291);
										if t294.count_ones() <= 2 {
											let t295 = words2(x50);
											let mut t296 = [0u32; 8];
											let mut t297 = t294;
											while t297 != 0 {
												let j = t297.trailing_zeros() as usize;
												t297 &= t297 - 1;
												let t298 = ifdcd743e7e9dcd35(l, lid0, splat(u32::MAX), x11, x14, x18, x47, x49, t295[j]);
												t296[j] = vgetq_lane_u32::<0>(t298[0]);
											}
											t293 = regs2(t296);
										} else {
											t293 = i0d6a1372de3724cd(l, lid0, t291, x11, x14, x18, x47, x49, x50);
										}
										let t299 = !t293;
										t292 = bsl_r(t291, t299, t292);
									}
									let t300 = t281 & t292;
									if any(&t300) {
										t284 = t284 | t300;
									}
									let t301: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t281[r], live[r]), t284[r])));
									if any(&t301) {
										let t302 = splat(1u32);
										let t303 = x50 - t302;
										let t304 = splat(255u32);
										x51 = t303 & t304;
										let t305: R<2>;
										let t306 = bits(&t301);
										if t306.count_ones() <= 2 {
											let t307 = words2(x32);
											let mut t308 = [0u32; 8];
											let mut t309 = t306;
											while t309 != 0 {
												let j = t309.trailing_zeros() as usize;
												t309 &= t309 - 1;
												let t310 = ifecf60dd9925c101(l, lid0, splat(u32::MAX), t307[j]);
												t308[j] = t310;
											}
											t305 = regs2(t308);
										} else {
											t305 = i74cc5bcae0ac2465(l, lid0, t301, x32);
										}
										let t311 = t305 + t134;
										let t312 = splat(20u32);
										let t313 = t312 * x45;
										x52 = t311 + t313;
										let t314 = splat(5u32);
										let t315 = t314 + x51;
										let t316 = ix_on(t301, t315);
										let t317 = arg1 as *const u32;
										let mut t318 = Z2;
										let t319 = words2(t316);
										t318 = ldj_u32(|j| t317.add(t319[j] as usize) as *const u8);
										let t320: R<4>;
										let t321 = bits(&t301);
										if t321.count_ones() <= 2 {
											let t322 = words2(t318);
											let mut t323 = [0u32; 16];
											let mut t324 = t321;
											while t324 != 0 {
												let j = t324.trailing_zeros() as usize;
												t324 &= t324 - 1;
												let t325 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, t322[j]);
												let t326: u64 = t325 as usize as u64;
												t323[j] = t326 as u32;
												t323[8 + j] = (t326 >> 32) as u32;
											}
											t320 = regs4(t323);
										} else {
											let t327 = splat64(arg0 as usize as u64);
											t320 = i09ae6b003498f218(l, lid0, t301, t327, t318);
										}
										x53 = t320;
										let t328 = addrs_w(x53, t301);
										let t329: R<2>;
										let t330 = bits(&t301);
										if t330.count_ones() <= 2 {
											let t331 = words4(x53);
											let mut t332 = [0u32; 8];
											let mut t333 = t330;
											while t333 != 0 {
												let j = t333.trailing_zeros() as usize;
												t333 &= t333 - 1;
												let t334 = idd17666eae9f8eed(l, lid0, splat(u32::MAX), ((t331[8 + j] as u64) << 32 | t331[j] as u64) as usize as *const u8);
												t332[j] = if t334 { u32::MAX } else { 0 };
											}
											t329 = regs2(t332);
										} else {
											t329 = idf1bf0d3e4699a50(l, lid0, t301, x53);
										}
										let mut t335 = Z2;
										let t336 = t301 & t329;
										let t337 = t301 & !t329;
										{
											let t338 = x53 + splat64(332u64);
											let t339: [usize; 8] = core::array::from_fn(|j| t328[j].wrapping_add(332u64 as u64 as usize));
											let t340 = ldj_u32(|j| (t339[j] as *const u8) as *const u8);
											t335 = bsl_r(t336, t340, t335);
										}
										{
											t335 = bsl_r(t337, t11, t335);
										}
										x54 = t335;
										x55 = t117;
										let mut t341 = t301;
										loop {
											let t342 = bits(&t341);
											if t342.count_ones() <= 2 {
												let mut t343 = t342;
												while t343 != 0 {
													let j = t343.trailing_zeros() as usize;
													t343 &= t343 - 1;
													let t344 = words2(x54);
													let mut x54_j: u32 = t344[j];
													let t345 = words2(x55);
													let mut x55_j: u32 = t345[j];
													loop {
														if !(x55_j < 2u32.wrapping_mul(x54_j)) { break; }
														x55_j = x55_j.wrapping_mul(2u32);
													}
													let mut t346 = words2(x55);
													t346[j] = x55_j as u32;
													x55 = regs2(t346);
												}
												break;
											}
											let t347 = splat(2u32);
											let t348 = t347 * x54;
											let t349 = clt_r(x55, t348);
											t341 = t341 & t349;
											if !any(&t341) { break; }
											let t350 = x55 * t347;
											x55 = bsl_r(t341, t350, x55);
										}
										let t351 = x52 + t11;
										let t352: R<2> = lo(t351);
										let t353 = x43 + cat_w(t352, Z2);
										sta_u32(t353, t301, x51);
										let t354 = x50 - t302;
										let t355: R<2> = R(core::array::from_fn(|r| vshlq_u32(t354[r], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))));
										let t356 = x52 + t134;
										let t357: R<2> = lo(t356);
										let t358 = x43 + cat_w(t357, Z2);
										sta_u32(t358, t301, t355);
										let t359 = x52 + t223;
										let t360: R<2> = lo(t359);
										let t361 = x43 + cat_w(t360, Z2);
										sta_u32(t361, t301, x55);
										let t362 = splat(12u32);
										let t363 = x52 + t362;
										let t364: R<2> = lo(t363);
										let t365 = x43 + cat_w(t364, Z2);
										sta_u32(t365, t301, x46);
										let t366 = t134 * x55;
										let t367 = x46 + t366;
										let t368 = x52 + t117;
										let t369: R<2> = lo(t368);
										let t370 = x43 + cat_w(t369, Z2);
										sta_u32(t370, t301, t367);
										x56 = 0u32;
										let mut t371 = t301;
										loop {
											let t372 = splat(x56);
											let t373 = clt_r(t372, x55);
											t371 = t371 & t373;
											if !any(&t371) { break; }
											let t374 = splat(4u32.wrapping_mul(x56));
											let t375 = x46 + t374;
											let t376: R<2> = lo(t375);
											let t377 = x43 + cat_w(t376, Z2);
											sta_u32(t377, t371, t11);
											let t378 = t371 & live;
											let t379 = x56;
											x56 = x56.wrapping_add(1u32);
										}
										let t380 = x55 + x54;
										let t381 = t134 * t380;
										let t382 = x46 + t381;
										x46 = bsl_r(t301, t382, x46);
										let t383 = x45;
										x45 = x45 - t301;
									}
									let t384 = t281 & live;
									let t385 = x49;
									x49 = x49.wrapping_add(1u32);
								}
								let t386 = x47;
								x47 = x47.wrapping_add(1u32);
							}
							let t387 = bits(&t231);
							if t387 != 0 {
							    let j = 31 - t387.leading_zeros() as usize;
							    (x25.wrapping_add(360usize) as *mut u32).write_unaligned(words2(x32)[j]);
							}
						}
					}
				}
			}
			if any(&live) {
				x57 = 0u32;
				let mut t388 = live;
				loop {
					let t389 = splat(if x57 < 8u32 { u32::MAX } else { 0 });
					t388 = t388 & t389;
					if !any(&t388) { break; }
					let mut t390 = Z2;
					x58 = t11;
					x59 = 0u32;
					loop {
						if !(x59 < x19) { break; }
						x60 = ic786d3ea340adc44(l, lid0, t388, arg0, x11, x12, x13, x14, t14.as_ptr(), x15, x16, x59, x17, x18);
						let t391 = splat(4294967295u32);
						let t392 = cne_r(x60, t391);
						let t393 = t388 & t392;
						let mut t394: R<2> = t392;
						if any(&t393) {
							let t395: R<2>;
							let t396 = bits(&t393);
							if t396.count_ones() <= 2 {
								let mut t397 = [0u32; 8];
								let mut t398 = t396;
								while t398 != 0 {
									let j = t398.trailing_zeros() as usize;
									t398 &= t398 - 1;
									let t399 = i32dd34eb1ed10d30(l, lid0, splat(u32::MAX), x11, x14, x15, x59, x17);
									t397[j] = vgetq_lane_u32::<0>(t399[0]);
								}
								t395 = regs2(t397);
							} else {
								t395 = i32dd34eb1ed10d30(l, lid0, t393, x11, x14, x15, x59, x17);
							}
							let t400 = splat(x57);
							let t401 = ceq_r(t395, t400);
							t394 = bsl_r(t393, t401, t394);
						}
						let t402 = t388 & t394;
						if any(&t402) {
							let t403: R<2>;
							let t404 = bits(&t402);
							if t404.count_ones() <= 2 {
								let t405 = words2(x60);
								let mut t406 = [0u32; 8];
								let mut t407 = t404;
								while t407 != 0 {
									let j = t407.trailing_zeros() as usize;
									t407 &= t407 - 1;
									let t408 = i6549bc509e090438(l, lid0, splat(u32::MAX), x16, t405[j]);
									t406[j] = t408;
								}
								t403 = regs2(t406);
							} else {
								t403 = i0fa3f854973ec0ad(l, lid0, t402, x16, x60);
							}
							let t409 = x58 + t403;
							x58 = bsl_r(t402, t409, x58);
						}
						let t410 = x59;
						x59 = x59.wrapping_add(1u32);
					}
					let t411 = ceq_r(x58, t11);
					let t412 = t388 & t411;
					if any(&t412) {
						t390 = t390 | t412;
					}
					let t413: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t388[r], live[r]), t390[r])));
					if any(&t413) {
						let t414: R<4>;
						let t415 = bits(&t413);
						if t415.count_ones() <= 2 {
							let mut t416 = [0u32; 16];
							let mut t417 = t415;
							while t417 != 0 {
								let j = t417.trailing_zeros() as usize;
								t417 &= t417 - 1;
								let t418: u32 = (arg1.wrapping_add((5u32.wrapping_add(x57) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
								let t419 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, t418);
								let t420: u64 = t419 as usize as u64;
								t416[j] = t420 as u32;
								t416[8 + j] = (t420 >> 32) as u32;
							}
							t414 = regs4(t416);
						} else {
							let t421: u32 = (arg1.wrapping_add((5u32.wrapping_add(x57) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
							let t422 = if760e5411abc21d8(l, lid0, t413, arg0, t421);
							t414 = splat64(t422 as usize as u64);
						}
						x61 = ifdd8b38b53c3bef1(l, lid0, t413, t414, x58);
						let t423 = splat(4294967295u32);
						let t424 = ceq_r(x61, t423);
						let mut t425 = Z2;
						let t426 = t413 & t424;
						let t427 = t413 & !t424;
						{
							let t428 = splat(268435455u32);
							t425 = bsl_r(t426, t428, t425);
						}
						{
							t425 = bsl_r(t427, x61, t425);
						}
						x62 = t425;
						x63 = 0u32;
						let mut t429 = t413;
						loop {
							let t430 = splat(if x63 < x19 { u32::MAX } else { 0 });
							t429 = t429 & t430;
							if !any(&t429) { break; }
							let mut t431 = Z2;
							x64 = ic786d3ea340adc44(l, lid0, t429, arg0, x11, x12, x13, x14, t14.as_ptr(), x15, x16, x63, x17, x18);
							let t432 = ceq_r(x64, t423);
							let t433 = t429 & !t432;
							let mut t434: R<2> = t432;
							if any(&t433) {
								let t435: R<2>;
								let t436 = bits(&t433);
								if t436.count_ones() <= 2 {
									let mut t437 = [0u32; 8];
									let mut t438 = t436;
									while t438 != 0 {
										let j = t438.trailing_zeros() as usize;
										t438 &= t438 - 1;
										let t439 = i32dd34eb1ed10d30(l, lid0, splat(u32::MAX), x11, x14, x15, x63, x17);
										t437[j] = vgetq_lane_u32::<0>(t439[0]);
									}
									t435 = regs2(t437);
								} else {
									t435 = i32dd34eb1ed10d30(l, lid0, t433, x11, x14, x15, x63, x17);
								}
								let t440 = splat(x57);
								let t441 = cne_r(t435, t440);
								t434 = bsl_r(t433, t441, t434);
							}
							let t442 = t429 & !t434;
							let mut t443: R<2> = t434;
							if any(&t442) {
								let t444: R<2>;
								let t445 = bits(&t442);
								if t445.count_ones() <= 2 {
									let t446 = words2(x64);
									let mut t447 = [0u32; 8];
									let mut t448 = t445;
									while t448 != 0 {
										let j = t448.trailing_zeros() as usize;
										t448 &= t448 - 1;
										let t449 = i6549bc509e090438(l, lid0, splat(u32::MAX), x16, t446[j]);
										t447[j] = t449;
									}
									t444 = regs2(t447);
								} else {
									t444 = i0fa3f854973ec0ad(l, lid0, t442, x16, x64);
								}
								let t450 = ceq_r(t444, t11);
								t443 = bsl_r(t442, t450, t443);
							}
							let t451 = t429 & t443;
							if any(&t451) {
								t431 = t431 | t451;
							}
							let t452: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t429[r], live[r]), t431[r])));
							if any(&t452) {
								let t453 = splat(4u32);
								let t454 = t453 * x64;
								let t455 = splat(3u32);
								let t456 = t454 + t455;
								let t457 = t453 * t456;
								let t458 = splat(384u32);
								let t459 = t458 + t457;
								let t460 = words2(t459);
								stj_u32(t452, x62, |j| (x16 as *mut u8).add(t460[j] as usize * 1));
								let t461 = splat(268435455u32);
								let t462 = cne_r(x62, t461);
								let t463 = t452 & t462;
								if any(&t463) {
									let t464: R<2>;
									let t465 = bits(&t463);
									if t465.count_ones() <= 2 {
										let t466 = words2(x64);
										let mut t467 = [0u32; 8];
										let mut t468 = t465;
										while t468 != 0 {
											let j = t468.trailing_zeros() as usize;
											t468 &= t468 - 1;
											let t469 = i6549bc509e090438(l, lid0, splat(u32::MAX), x16, t466[j]);
											t467[j] = t469;
										}
										t464 = regs2(t467);
									} else {
										t464 = i0fa3f854973ec0ad(l, lid0, t463, x16, x64);
									}
									let t470 = x62 + t464;
									x62 = bsl_r(t463, t470, x62);
									let t471: R<2>;
									let t472 = bits(&t463);
									if t472.count_ones() <= 2 {
										let t473 = words2(x64);
										let mut t474 = [0u32; 8];
										let mut t475 = t472;
										while t475 != 0 {
											let j = t475.trailing_zeros() as usize;
											t475 &= t475 - 1;
											let t476 = i6549bc509e090438(l, lid0, splat(u32::MAX), x16, t473[j]);
											t474[j] = t476;
										}
										t471 = regs2(t474);
									} else {
										t471 = i0fa3f854973ec0ad(l, lid0, t463, x16, x64);
									}
									let t477: R<2> = lo(t471);
									let t478 = x22 + cat_w(t477, Z2);
									x22 = bsl_w(t463, t478, x22);
								}
							}
							let t479 = t429 & live;
							let t480 = x63;
							x63 = x63.wrapping_add(1u32);
						}
					}
					let t481 = t388 & live;
					let t482 = x57;
					x57 = x57.wrapping_add(1u32);
				}
				x65 = 0u32;
				let mut t483 = live;
				loop {
					let t484 = splat(if x65 < x19 { u32::MAX } else { 0 });
					t483 = t483 & t484;
					if !any(&t483) { break; }
					let mut t485 = Z2;
					let t486: R<2>;
					let t487 = bits(&t483);
					if t487.count_ones() <= 2 {
						let mut t488 = [0u32; 8];
						let mut t489 = t487;
						while t489 != 0 {
							let j = t489.trailing_zeros() as usize;
							t489 &= t489 - 1;
							let t490 = i343a98448a0b0659(l, lid0, splat(u32::MAX), x11, x14, x15, x65, x17, x18);
							t488[j] = vgetq_lane_u32::<0>(t490[0]);
						}
						t486 = regs2(t488);
					} else {
						t486 = i343a98448a0b0659(l, lid0, t483, x11, x14, x15, x65, x17, x18);
					}
					let t491 = splat(4294967295u32);
					let t492 = ceq_r(t486, t491);
					let t493 = t483 & !t492;
					let mut t494: R<2> = t492;
					if any(&t493) {
						let t495: R<2>;
						let t496 = bits(&t493);
						if t496.count_ones() <= 2 {
							let mut t497 = [0u32; 8];
							let mut t498 = t496;
							while t498 != 0 {
								let j = t498.trailing_zeros() as usize;
								t498 &= t498 - 1;
								let t499 = i55481fb557eee282(l, lid0, splat(u32::MAX), x11, x14, x15, x65, x17);
								t497[j] = vgetq_lane_u32::<0>(t499[0]);
							}
							t495 = regs2(t497);
						} else {
							t495 = i55481fb557eee282(l, lid0, t493, x11, x14, x15, x65, x17);
						}
						let t500 = !t495;
						t494 = bsl_r(t493, t500, t494);
					}
					let t501 = t483 & t494;
					if any(&t501) {
						t485 = t485 | t501;
					}
					let t502: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t483[r], live[r]), t485[r])));
					if any(&t502) {
						let t503 = splat(1610612736u32);
						let t504 = t503 | x24;
						let t505: R<2>;
						let t506 = bits(&t502);
						if t506.count_ones() <= 2 {
							let mut t507 = [0u32; 8];
							let mut t508 = t506;
							while t508 != 0 {
								let j = t508.trailing_zeros() as usize;
								t508 &= t508 - 1;
								let t509 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x15, x65, 3u32);
								t507[j] = t509;
							}
							t505 = regs2(t507);
						} else {
							let t510 = i42df9b8a8d868343(l, lid0, t502, x15, x65, 3u32);
							t505 = splat(t510);
						}
						let t511 = words2(t505);
						stj_u32(t502, t504, |j| (x15 as *mut u8).add(t511[j] as usize * 1));
						let t512 = x24;
						x24 = x24 - t502;
					}
					let t513 = t483 & live;
					let t514 = x65;
					x65 = x65.wrapping_add(1u32);
				}
				let t515 = bits(&live);
				if t515 != 0 {
				    let j = 31 - t515.leading_zeros() as usize;
				    (x25.wrapping_add(320usize) as *mut u32).write_unaligned(words2(x24)[j]);
				}
				x66 = 0u32;
				let mut t516 = live;
				loop {
					let t517 = splat(if x66 < 8u32 { u32::MAX } else { 0 });
					t516 = t516 & t517;
					if !any(&t516) { break; }
					let mut t518 = Z2;
					x67 = t11;
					x68 = 0u32;
					loop {
						if !(x68 < x19) { break; }
						let t519: R<2>;
						let t520 = bits(&t516);
						if t520.count_ones() <= 2 {
							let mut t521 = [0u32; 8];
							let mut t522 = t520;
							while t522 != 0 {
								let j = t522.trailing_zeros() as usize;
								t522 &= t522 - 1;
								let t523 = i343a98448a0b0659(l, lid0, splat(u32::MAX), x11, x14, x15, x68, x17, x18);
								t521[j] = vgetq_lane_u32::<0>(t523[0]);
							}
							t519 = regs2(t521);
						} else {
							t519 = i343a98448a0b0659(l, lid0, t516, x11, x14, x15, x68, x17, x18);
						}
						let t524 = splat(x66);
						let t525 = ceq_r(t519, t524);
						let t526 = t516 & t525;
						let mut t527: R<2> = t525;
						if any(&t526) {
							let t528: R<2>;
							let t529 = bits(&t526);
							if t529.count_ones() <= 2 {
								let mut t530 = [0u32; 8];
								let mut t531 = t529;
								while t531 != 0 {
									let j = t531.trailing_zeros() as usize;
									t531 &= t531 - 1;
									let t532 = i55481fb557eee282(l, lid0, splat(u32::MAX), x11, x14, x15, x68, x17);
									t530[j] = vgetq_lane_u32::<0>(t532[0]);
								}
								t528 = regs2(t530);
							} else {
								t528 = i55481fb557eee282(l, lid0, t526, x11, x14, x15, x68, x17);
							}
							let t533 = !t528;
							t527 = bsl_r(t526, t533, t527);
						}
						let t534 = t516 & t527;
						{
							let t535 = x67;
							x67 = x67 - t534;
						}
						let t536 = x68;
						x68 = x68.wrapping_add(1u32);
					}
					let t537 = ceq_r(x67, t11);
					let t538 = t516 & t537;
					if any(&t538) {
						t518 = t518 | t538;
					}
					let t539: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t516[r], live[r]), t518[r])));
					if any(&t539) {
						let t540: R<4>;
						let t541 = bits(&t539);
						if t541.count_ones() <= 2 {
							let mut t542 = [0u32; 16];
							let mut t543 = t541;
							while t543 != 0 {
								let j = t543.trailing_zeros() as usize;
								t543 &= t543 - 1;
								let t544: u32 = (arg1.wrapping_add((5u32.wrapping_add(x66) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
								let t545 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, t544);
								let t546: u64 = t545 as usize as u64;
								t542[j] = t546 as u32;
								t542[8 + j] = (t546 >> 32) as u32;
							}
							t540 = regs4(t542);
						} else {
							let t547: u32 = (arg1.wrapping_add((5u32.wrapping_add(x66) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
							let t548 = if760e5411abc21d8(l, lid0, t539, arg0, t547);
							t540 = splat64(t548 as usize as u64);
						}
						x69 = ifdd8b38b53c3bef1(l, lid0, t539, t540, x67);
						let t549 = splat(4294967295u32);
						let t550 = ceq_r(x69, t549);
						let mut t551 = Z2;
						let t552 = t539 & t550;
						let t553 = t539 & !t550;
						{
							let t554 = splat(268435455u32);
							t551 = bsl_r(t552, t554, t551);
						}
						{
							t551 = bsl_r(t553, x69, t551);
						}
						x70 = t551;
						x71 = 0u32;
						let mut t555 = t539;
						loop {
							let t556 = splat(if x71 < x19 { u32::MAX } else { 0 });
							t555 = t555 & t556;
							if !any(&t555) { break; }
							let mut t557 = Z2;
							let t558: R<2>;
							let t559 = bits(&t555);
							if t559.count_ones() <= 2 {
								let mut t560 = [0u32; 8];
								let mut t561 = t559;
								while t561 != 0 {
									let j = t561.trailing_zeros() as usize;
									t561 &= t561 - 1;
									let t562 = i343a98448a0b0659(l, lid0, splat(u32::MAX), x11, x14, x15, x71, x17, x18);
									t560[j] = vgetq_lane_u32::<0>(t562[0]);
								}
								t558 = regs2(t560);
							} else {
								t558 = i343a98448a0b0659(l, lid0, t555, x11, x14, x15, x71, x17, x18);
							}
							let t563 = splat(x66);
							let t564 = cne_r(t558, t563);
							let t565 = t555 & !t564;
							let mut t566: R<2> = t564;
							if any(&t565) {
								let t567: R<2>;
								let t568 = bits(&t565);
								if t568.count_ones() <= 2 {
									let mut t569 = [0u32; 8];
									let mut t570 = t568;
									while t570 != 0 {
										let j = t570.trailing_zeros() as usize;
										t570 &= t570 - 1;
										let t571 = i55481fb557eee282(l, lid0, splat(u32::MAX), x11, x14, x15, x71, x17);
										t569[j] = vgetq_lane_u32::<0>(t571[0]);
									}
									t567 = regs2(t569);
								} else {
									t567 = i55481fb557eee282(l, lid0, t565, x11, x14, x15, x71, x17);
								}
								t566 = bsl_r(t565, t567, t566);
							}
							let t572 = t555 & t566;
							if any(&t572) {
								t557 = t557 | t572;
							}
							let t573: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t555[r], live[r]), t557[r])));
							if any(&t573) {
								let t574 = splat(1610612736u32);
								let t575 = t574 | x70;
								let t576: R<2>;
								let t577 = bits(&t573);
								if t577.count_ones() <= 2 {
									let mut t578 = [0u32; 8];
									let mut t579 = t577;
									while t579 != 0 {
										let j = t579.trailing_zeros() as usize;
										t579 &= t579 - 1;
										let t580 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x15, x71, 3u32);
										t578[j] = t580;
									}
									t576 = regs2(t578);
								} else {
									let t581 = i42df9b8a8d868343(l, lid0, t573, x15, x71, 3u32);
									t576 = splat(t581);
								}
								let t582 = words2(t576);
								stj_u32(t573, t575, |j| (x15 as *mut u8).add(t582[j] as usize * 1));
								let t583 = splat(268435455u32);
								let t584 = cne_r(x70, t583);
								let t585 = t573 & t584;
								{
									let t586 = x70;
									x70 = x70 - t585;
									let t587 = x22 + splat64(1u64);
									let t588 = x22;
									x22 = bsl_w(t585, t587, x22);
								}
							}
							let t589 = t555 & live;
							let t590 = x71;
							x71 = x71.wrapping_add(1u32);
						}
					}
					let t591 = t516 & live;
					let t592 = x66;
					x66 = x66.wrapping_add(1u32);
				}
				let t593 = splat64((x25.wrapping_add(344usize) as *const u64).read_unaligned()) + x22;
				let t594 = words4(t593);
				let t595 = bits(&live);
				if t595 != 0 { let j = 31 - t595.leading_zeros() as usize; (x25.wrapping_add(344usize) as *mut u64).write_unaligned((t594[8 + j] as u64) << 32 | t594[j] as u64); }
			}
		}
	}
}

/// `parts_get`.
#[inline]
pub(super) unsafe fn ic7474d6b40a5db1b(l: &Launch, lid0: u32, x0: *const u8, x1: u32) -> i64 {
	let mut live = splat(u32::MAX);
	let mut res: i64 = 0;
	res = (x0.wrapping_add((336u32.wrapping_add(8u32.wrapping_mul(x1)) as u64) as usize) as *const i64).read_unaligned();
	return res;
}

/// `layer_entry`.
#[inline]
pub(super) unsafe fn ic74a0ba20f882411(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> *const u8 {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	let t0 = ie0ed307f4b175115(l, lid0, live, a0, 112u32, 8u32);
	res = a0.wrapping_add((t0 as u64) as usize).wrapping_add((x1.wrapping_mul(120u32) as u64) as usize);
	return res;
}

/// `text_utf8`.
pub(super) unsafe fn ic7522f5274724e6c(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: &mut R<2>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = splat(128u32);
	let t1 = clt_r(x0, t0);
	let t2 = t1 & live;
	if any(&t2) {
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, x0, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
		res = 1u32;
		return res;
	}
	let t3 = splat(2048u32);
	let t4 = clt_r(x0, t3);
	let t5 = t4 & live;
	if any(&t5) {
		let t6: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))));
		let t7 = splat(192u32);
		let t8 = t7 | t6;
		let t9 = splat(63u32);
		let t10 = x0 & t9;
		let t11 = t0 | t10;
		let t12: R<2> = R(core::array::from_fn(|r| vshlq_u32(t11[r], vdupq_n_s32((8u32 & 31) as i32))));
		let t13 = t8 | t12;
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, t13, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
		res = 2u32;
		return res;
	}
	let t14 = splat(65536u32);
	let t15 = clt_r(x0, t14);
	let t16 = t15 & live;
	if any(&t16) {
		let t17: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))));
		let t18 = splat(224u32);
		let t19 = t18 | t17;
		let t20: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))));
		let t21 = splat(63u32);
		let t22 = t20 & t21;
		let t23 = t0 | t22;
		let t24: R<2> = R(core::array::from_fn(|r| vshlq_u32(t23[r], vdupq_n_s32((8u32 & 31) as i32))));
		let t25 = t19 | t24;
		let t26 = x0 & t21;
		let t27 = t0 | t26;
		let t28: R<2> = R(core::array::from_fn(|r| vshlq_u32(t27[r], vdupq_n_s32((16u32 & 31) as i32))));
		let t29 = t25 | t28;
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, t29, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
		res = 3u32;
		return res;
	}
	let t30: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((18u32 & 31) as i32)))));
	let t31 = splat(240u32);
	let t32 = t31 | t30;
	let t33: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))));
	let t34 = splat(63u32);
	let t35 = t33 & t34;
	let t36 = t0 | t35;
	let t37: R<2> = R(core::array::from_fn(|r| vshlq_u32(t36[r], vdupq_n_s32((8u32 & 31) as i32))));
	let t38 = t32 | t37;
	let t39: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))));
	let t40 = t39 & t34;
	let t41 = t0 | t40;
	let t42: R<2> = R(core::array::from_fn(|r| vshlq_u32(t41[r], vdupq_n_s32((16u32 & 31) as i32))));
	let t43 = t38 | t42;
	let t44 = x0 & t34;
	let t45 = t0 | t44;
	let t46: R<2> = R(core::array::from_fn(|r| vshlq_u32(t45[r], vdupq_n_s32((24u32 & 31) as i32))));
	let t47 = t43 | t46;
	(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, t47, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
	res = 4u32;
	return res;
}

/// `merge_rowsout_inner`.
pub(super) unsafe fn ic7747f127d57d758(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: *const u8 = core::ptr::null();
	let mut x14: u32 = 0;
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
		let t11 = i2d77f76d95ae4c9c(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t14, 40);
		let t16 = ia57580007c500a69(l, lid0, live, t12, t15);
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = i85c279888c4e1613(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = i7ecc7e43b0d5e686(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = i64061235876550ca(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t21 = clt_r(t0, t20);
		let t22 = live & t21;
		if any(&t22) {
			if380f3eeab09bbc1(l, lid0, t22, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x10);
			i6282aad003073696(l, lid0, t22, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x10);
		}
		let t23 = id620926582a9821e(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t24 = ix_on(live, t13);
		let t25 = ld_u32((t23.as_ptr() as *const u8) as *const u8, t24, 216);
		let t26 = id620926582a9821e(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t27 = ix_on(live, t13);
		let t28 = ld_u32((t26.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t27, 216);
		let t29 = t25 + t28;
		let t30 = i85c279888c4e1613(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t31 = t29 * t30;
		let t32 = clt_r(t0, t31);
		let t33 = live & t32;
		if any(&t33) {
			let t34 = ib168dc9bf30b59ac(l, lid0, t33, t11.as_ptr() as *const u8, 0u32, x13);
			i2c853073d605a91a(l, lid0, t33, x13, t19.as_ptr() as *const u8, 0u32, t34.as_ptr() as *const u8, 0u32, x10);
		}
		let t35 = ix_on(live, t13);
		let t36 = ld_u64((t11.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t35, 40);
		let t37 = ie97465fd132fcc5e(l, lid0, live, t36);
		let t38 = i85c279888c4e1613(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t39 = id6a5a87afdb46d2f(l, lid0, live, t38);
		let t40 = t37 * t39;
		let t41 = clt_r(t0, t40);
		let t42 = live & t41;
		if any(&t42) {
			let t43 = ib168dc9bf30b59ac(l, lid0, t42, t11.as_ptr() as *const u8, 0u32, x13);
			let t44 = bits(&t42);
			if t44.count_ones() <= 2 {
				let mut t45 = t44;
				while t45 != 0 {
					let j = t45.trailing_zeros() as usize;
					t45 &= t45 - 1;
					let t46: *const u8 = ((t11.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40));
					let t47: *const u8 = ((t43.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(304));
					i64d6ece3a8b3b436(l, lid0, t46, x13, t47, x10.wrapping_add(j as u32));
				}
			} else {
				i604982a30a931dde(l, lid0, t42, t11.as_ptr() as *const u8, 0u32, x13, t43.as_ptr() as *const u8, 0u32, x10);
			}
		}
	}
}

