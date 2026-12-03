//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wv_level`.
pub(super) unsafe fn ic2ee795d7844de37(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: u32) -> R<4> {
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x6, mut x7, mut x11, mut x12, mut x13, mut x14] = [Z2; 6];
	let [mut x9, mut x15, mut x16] = [Z4; 3];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat64(x4 as usize as u64);
	let t1 = iota(x5);
	let t2 = Z2;
	let t3 = i3440cf059c1b5924(l, lid0, live, t0, t1, t2);
	let t4 = ix_on(live, t3);
	x6 = ld_u32(x4 as *const u8, t4, 1);
	let t5 = splat64(x1 as usize as u64);
	let t6 = i3235ebf0dfd9f4aa(l, lid0, live, t5, x6);
	let t7 = splat(24u32);
	let t8 = t6 + t7;
	let t9 = ix_on(live, t8);
	x7 = ld_u32(x1 as *const u8, t9, 1);
	let t10 = ib7be403ab6eb630b(l, lid0, live, x0, x1, x2, x4, t1, x3);
	x9 = splat64(0i64 as u64);
	x10 = 0u32;
	let mut t11 = live;
	let mut t12 = Z2;
	loop {
		let t13 = splat(x10);
		let t14 = clt_r(t13, x7);
		t11 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t11[r], t12[r]), t14[r])));
		if !any(&t11) { break; }
		let mut t15 = Z2;
		let t16: R<2>;
		let t17 = bits(&t11);
		if t17.count_ones() <= 2 {
			let t18 = words2(x6);
			let mut t19 = [0u32; 8];
			let mut t20 = t17;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = ice037572c33bfb1c(l, lid0, splat(u32::MAX), x1, t18[j], x10);
				t19[j] = t21;
			}
			t16 = regs2(t19);
		} else {
			let t22 = splat64(x1 as usize as u64);
			let t23 = splat(x10);
			t16 = i5ad524bd31389b49(l, lid0, t11, t22, x6, t23);
		}
		x11 = t16;
		let t24: R<2>;
		let t25 = bits(&t11);
		if t25.count_ones() <= 2 {
			let t26 = words2(x11);
			let mut t27 = [0u32; 8];
			let mut t28 = t25;
			while t28 != 0 {
				let j = t28.trailing_zeros() as usize;
				t28 &= t28 - 1;
				let t29 = if0a5a4c89b79c623(l, lid0, splat(u32::MAX), x1, t26[j]);
				t27[j] = t29;
			}
			t24 = regs2(t27);
		} else {
			let t30 = splat64(x1 as usize as u64);
			t24 = i57573a10148c7564(l, lid0, t11, t30, x11);
		}
		let t31: R<2>;
		let t32 = bits(&t11);
		if t32.count_ones() <= 2 {
			let t33 = words2(t24);
			let mut t34 = [0u32; 8];
			let mut t35 = t32;
			while t35 != 0 {
				let j = t35.trailing_zeros() as usize;
				t35 &= t35 - 1;
				let t36 = i3abc32d4dd4c7f9e(l, lid0, splat(u32::MAX), t33[j]);
				t34[j] = if t36 { u32::MAX } else { 0 };
			}
			t31 = regs2(t34);
		} else {
			t31 = i9bf1d2051ef4eca5(l, lid0, t11, t24);
		}
		let t37 = t11 & t31;
		if any(&t37) {
			t12 = t12 | t37;
		}
		let t38: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t11[r], live[r]), t12[r]), t15[r])));
		if any(&t38) {
			let t39: R<2>;
			let t40 = bits(&t38);
			if t40.count_ones() <= 2 {
				let t41 = words2(x11);
				let mut t42 = [0u32; 8];
				let mut t43 = t40;
				while t43 != 0 {
					let j = t43.trailing_zeros() as usize;
					t43 &= t43 - 1;
					let t44 = ia8c1ceacce0f0c69(l, lid0, splat(u32::MAX), x1, t41[j]);
					t42[j] = t44;
				}
				t39 = regs2(t42);
			} else {
				let t45 = splat64(x1 as usize as u64);
				t39 = ic0feac778f5355a9(l, lid0, t38, t45, x11);
			}
			let t46 = splat(4294967295u32);
			let t47 = ceq_r(t39, t46);
			let t48 = t38 & !t47;
			let mut t49: R<2> = t47;
			if any(&t48) {
				let t50: R<2>;
				let t51 = bits(&t48);
				if t51.count_ones() <= 2 {
					let t52 = words2(x11);
					let mut t53 = [0u32; 8];
					let mut t54 = t51;
					while t54 != 0 {
						let j = t54.trailing_zeros() as usize;
						t54 &= t54 - 1;
						let t55 = ifb066e14d7cc12e7(l, lid0, splat(u32::MAX), x1, t52[j]);
						t53[j] = t55;
					}
					t50 = regs2(t53);
				} else {
					let t56 = splat64(x1 as usize as u64);
					t50 = i64766a7a4af7cd88(l, lid0, t48, t56, x11);
				}
				let t57 = splat(255u32);
				let t58 = cne_r(t50, t57);
				t49 = bsl_r(t48, t58, t49);
			}
			let t59 = t38 & !t49;
			let mut t60: R<2> = t49;
			if any(&t59) {
				let t61: R<2>;
				let t62 = bits(&t59);
				if t62.count_ones() <= 2 {
					let t63 = words2(x11);
					let mut t64 = [0u32; 8];
					let mut t65 = t62;
					while t65 != 0 {
						let j = t65.trailing_zeros() as usize;
						t65 &= t65 - 1;
						let t66 = if0a5a4c89b79c623(l, lid0, splat(u32::MAX), x1, t63[j]);
						t64[j] = t66;
					}
					t61 = regs2(t64);
				} else {
					let t67 = splat64(x1 as usize as u64);
					t61 = i57573a10148c7564(l, lid0, t59, t67, x11);
				}
				let t68 = splat(7u32);
				let t69 = ceq_r(t61, t68);
				t60 = bsl_r(t59, t69, t60);
			}
			let t70 = t38 & t60;
			if any(&t70) {
				t15 = t15 | t70;
			}
			let t71: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t38[r], live[r]), t12[r]), t15[r])));
			if any(&t71) {
				let t72: R<2>;
				let t73 = bits(&t71);
				if t73.count_ones() <= 2 {
					let t74 = words2(x11);
					let mut t75 = [0u32; 8];
					let mut t76 = t73;
					while t76 != 0 {
						let j = t76.trailing_zeros() as usize;
						t76 &= t76 - 1;
						let t77 = i363b06b5ed58c25c(l, lid0, splat(u32::MAX), x1, t74[j]);
						t75[j] = t77;
					}
					t72 = regs2(t75);
				} else {
					let t78 = splat64(x1 as usize as u64);
					t72 = id903ea0259d66032(l, lid0, t71, t78, x11);
				}
				let t79: R<2>;
				let t80 = bits(&t71);
				if t80.count_ones() <= 2 {
					let t81 = words2(t72);
					let mut t82 = [0u32; 8];
					let mut t83 = t80;
					while t83 != 0 {
						let j = t83.trailing_zeros() as usize;
						t83 &= t83 - 1;
						let t84 = i2b9699e1792e407b(l, lid0, splat(u32::MAX), x2, t81[j]);
						t82[j] = vgetq_lane_u32::<0>(t84[0]);
					}
					t79 = regs2(t82);
				} else {
					let t85 = splat64(x2 as usize as u64);
					t79 = i1a46d011370c78c3(l, lid0, t71, t85, t72);
				}
				x12 = t79;
				let t86 = ceq_r(x12, t46);
				let t87 = t71 & !t86;
				let mut t88: R<2> = t86;
				if any(&t87) {
					let t89: R<2>;
					let t90 = bits(&t87);
					if t90.count_ones() <= 2 {
						let t91 = words2(x12);
						let mut t92 = [0u32; 8];
						let mut t93 = t90;
						while t93 != 0 {
							let j = t93.trailing_zeros() as usize;
							t93 &= t93 - 1;
							let t94 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x2, t91[j], 4u32);
							t92[j] = t94;
						}
						t89 = regs2(t92);
					} else {
						let t95 = splat64(x2 as usize as u64);
						t89 = iac98e9ce7091c25a(l, lid0, t87, t95, x12, 4u32);
					}
					let t96 = ceq_r(t89, t46);
					t88 = bsl_r(t87, t96, t88);
				}
				let t97 = t71 & !t88;
				let mut t98: R<2> = t88;
				if any(&t97) {
					let t99: R<2>;
					let t100 = bits(&t97);
					if t100.count_ones() <= 2 {
						let t101 = words2(x12);
						let mut t102 = [0u32; 8];
						let mut t103 = t100;
						while t103 != 0 {
							let j = t103.trailing_zeros() as usize;
							t103 &= t103 - 1;
							let t104 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x2, t101[j], 4u32);
							t102[j] = t104;
						}
						t99 = regs2(t102);
					} else {
						let t105 = splat64(x2 as usize as u64);
						t99 = iac98e9ce7091c25a(l, lid0, t97, t105, x12, 4u32);
					}
					let t106: R<2>;
					let t107 = bits(&t97);
					if t107.count_ones() <= 2 {
						let t108 = words2(t99);
						let mut t109 = [0u32; 8];
						let mut t110 = t107;
						while t110 != 0 {
							let j = t110.trailing_zeros() as usize;
							t110 &= t110 - 1;
							let t111 = icc4d9245d95b658a(l, lid0, splat(u32::MAX), x2, t108[j]);
							t109[j] = if t111 { u32::MAX } else { 0 };
						}
						t106 = regs2(t109);
					} else {
						let t112 = splat64(x2 as usize as u64);
						t106 = i8012ae76150c141c(l, lid0, t97, t112, t99);
					}
					let t113 = !t106;
					t98 = bsl_r(t97, t113, t98);
				}
				let t114 = t71 & t98;
				if any(&t114) {
					t15 = t15 | t114;
				}
				let t115: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t71[r], live[r]), t12[r]), t15[r])));
				if any(&t115) {
					let t116: R<2>;
					let t117 = bits(&t115);
					if t117.count_ones() <= 2 {
						let t118 = words2(x11);
						let mut t119 = [0u32; 8];
						let mut t120 = t117;
						while t120 != 0 {
							let j = t120.trailing_zeros() as usize;
							t120 &= t120 - 1;
							let t121 = ia8c1ceacce0f0c69(l, lid0, splat(u32::MAX), x1, t118[j]);
							t119[j] = t121;
						}
						t116 = regs2(t119);
					} else {
						let t122 = splat64(x1 as usize as u64);
						t116 = ic0feac778f5355a9(l, lid0, t115, t122, x11);
					}
					let t123 = splat(4u32);
					let t124 = t123 + t116;
					let t125: R<2>;
					let t126 = bits(&t115);
					if t126.count_ones() <= 2 {
						let t127 = words2(t124);
						let mut t128 = [0u32; 8];
						let mut t129 = t126;
						while t129 != 0 {
							let j = t129.trailing_zeros() as usize;
							t129 &= t129 - 1;
							let t130 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x4, x5.wrapping_add(j as u32), t127[j]);
							t128[j] = t130;
						}
						t125 = regs2(t128);
					} else {
						let t131 = splat64(x4 as usize as u64);
						t125 = i3440cf059c1b5924(l, lid0, t115, t131, t1, t124);
					}
					let t132 = ix_on(t115, t125);
					x13 = ld_u32(x4 as *const u8, t132, 1);
					let t133: R<2>;
					let t134 = bits(&t115);
					if t134.count_ones() <= 2 {
						let t135 = words2(x11);
						let mut t136 = [0u32; 8];
						let mut t137 = t134;
						while t137 != 0 {
							let j = t137.trailing_zeros() as usize;
							t137 &= t137 - 1;
							let t138 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), x1, t135[j]);
							t136[j] = t138;
						}
						t133 = regs2(t136);
					} else {
						let t139 = splat64(x1 as usize as u64);
						t133 = i781c451ddbdf025e(l, lid0, t115, t139, x11);
					}
					let t140 = splat(2u32);
					let t141 = ceq_r(t133, t140);
					let mut t142 = Z2;
					let t143 = t115 & t141;
					let t144 = t115 & !t141;
					if any(&t143) {
						let t145: R<2>;
						let t146 = bits(&t143);
						if t146.count_ones() <= 2 {
							let t147 = words2(x12);
							let mut t148 = [0u32; 8];
							let mut t149 = t146;
							while t149 != 0 {
								let j = t149.trailing_zeros() as usize;
								t149 &= t149 - 1;
								let t150 = i7c39b2c8a27be3d3(l, lid0, splat(u32::MAX), x2, x3, t147[j]);
								t148[j] = t150;
							}
							t145 = regs2(t148);
						} else {
							let t151 = splat64(x2 as usize as u64);
							t145 = i733c711fdad5643c(l, lid0, t143, t151, x3, x12);
						}
						t142 = bsl_r(t143, t145, t142);
					}
					{
						t142 = bsl_r(t144, t46, t142);
					}
					x14 = t142;
					let t152 = ceq_r(x14, t46);
					let t153 = splat(2147483648u32);
					let t154 = x13 & t153;
					let t155 = cne_r(t154, t2);
					let t156 = t152 & t155;
					let t157 = t115 & t156;
					let mut t158: R<2> = t156;
					if any(&t157) {
						let t159: R<2>;
						let t160 = bits(&t157);
						if t160.count_ones() <= 2 {
							let t161 = words2(x12);
							let mut t162 = [0u32; 8];
							let mut t163 = t160;
							while t163 != 0 {
								let j = t163.trailing_zeros() as usize;
								t163 &= t163 - 1;
								let t164 = i2a5caffcd67de917(l, lid0, splat(u32::MAX), x2, x3, t161[j]);
								t162[j] = t164;
							}
							t159 = regs2(t162);
						} else {
							let t165 = splat64(x2 as usize as u64);
							t159 = i032360d89eef3118(l, lid0, t157, t165, x3, x12);
						}
						let t166 = cne_r(t159, t46);
						t158 = bsl_r(t157, t166, t158);
					}
					let t167 = t115 & t158;
					if any(&t167) {
						let t168: R<2>;
						let t169 = bits(&t167);
						if t169.count_ones() <= 2 {
							let t170 = words2(x12);
							let mut t171 = [0u32; 8];
							let mut t172 = t169;
							while t172 != 0 {
								let j = t172.trailing_zeros() as usize;
								t172 &= t172 - 1;
								let t173 = i2a5caffcd67de917(l, lid0, splat(u32::MAX), x2, x3, t170[j]);
								t171[j] = t173;
							}
							t168 = regs2(t171);
						} else {
							let t174 = splat64(x2 as usize as u64);
							t168 = i032360d89eef3118(l, lid0, t167, t174, x3, x12);
						}
						let t175: R<2>;
						let t176 = bits(&t167);
						if t176.count_ones() <= 2 {
							let t177 = words2(x12);
							let mut t178 = [0u32; 8];
							let mut t179 = t176;
							while t179 != 0 {
								let j = t179.trailing_zeros() as usize;
								t179 &= t179 - 1;
								let t180 = i2a5caffcd67de917(l, lid0, splat(u32::MAX), x2, x3, t177[j]);
								t178[j] = t180;
							}
							t175 = regs2(t178);
						} else {
							let t181 = splat64(x2 as usize as u64);
							t175 = i032360d89eef3118(l, lid0, t167, t181, x3, x12);
						}
						let t182: R<4>;
						let t183 = bits(&t167);
						if t183.count_ones() <= 2 {
							let t184 = words2(t175);
							let mut t185 = [0u32; 16];
							let mut t186 = t183;
							while t186 != 0 {
								let j = t186.trailing_zeros() as usize;
								t186 &= t186 - 1;
								let t187 = ice4b29b35e9a9851(l, lid0, splat(u32::MAX), x0, x3, t184[j]);
								let t188: u64 = t187 as usize as u64;
								t185[j] = t188 as u32;
								t185[8 + j] = (t188 >> 32) as u32;
							}
							t182 = regs4(t185);
						} else {
							t182 = i74c98d6871be6a1d(l, lid0, t167, x0, x3, t175);
						}
						let t189: R<2>;
						let t190 = bits(&t167);
						if t190.count_ones() <= 2 {
							let t191 = words4(t182);
							let mut t192 = [0u32; 8];
							let mut t193 = t190;
							while t193 != 0 {
								let j = t193.trailing_zeros() as usize;
								t193 &= t193 - 1;
								let t194 = i41f7a573c6422e95(l, lid0, splat(u32::MAX), ((t191[8 + j] as u64) << 32 | t191[j] as u64) as usize as *const u8);
								t192[j] = t194;
							}
							t189 = regs2(t192);
						} else {
							t189 = i61236e0dd72aa90f(l, lid0, t167, t182);
						}
						let t195 = splat(1u32);
						let t196 = t189 - t195;
						let t197: R<4>;
						let t198 = bits(&t167);
						if t198.count_ones() <= 2 {
							let t199 = words2(t168);
							let t200 = words2(x13);
							let t201 = words2(t196);
							let mut t202 = [0u32; 16];
							let mut t203 = t198;
							while t203 != 0 {
								let j = t203.trailing_zeros() as usize;
								t203 &= t203 - 1;
								let t204 = idf54c48554557a98(l, lid0, splat(u32::MAX), x0, x3, t199[j], t200[j], t201[j]);
								let t205: u64 = t204 as u64;
								t202[j] = t205 as u32;
								t202[8 + j] = (t205 >> 32) as u32;
							}
							t197 = regs4(t202);
						} else {
							t197 = i190637ef3affed7b(l, lid0, t167, x0, x3, t168, x13, t196);
						}
						x15 = bsl_w(t167, t197, x15);
					}
					let t206 = t115 & !t158;
					if any(&t206) {
						let t207 = cne_r(x14, t46);
						let t208 = t206 & t207;
						if any(&t208) {
							let t209: R<4>;
							let t210 = bits(&t208);
							if t210.count_ones() <= 2 {
								let t211 = words2(x14);
								let mut t212 = [0u32; 16];
								let mut t213 = t210;
								while t213 != 0 {
									let j = t213.trailing_zeros() as usize;
									t213 &= t213 - 1;
									let t214 = ice4b29b35e9a9851(l, lid0, splat(u32::MAX), x0, x3, t211[j]);
									let t215: u64 = t214 as usize as u64;
									t212[j] = t215 as u32;
									t212[8 + j] = (t215 >> 32) as u32;
								}
								t209 = regs4(t212);
							} else {
								t209 = i74c98d6871be6a1d(l, lid0, t208, x0, x3, x14);
							}
							x16 = t209;
							let t216 = addrs_w(x16, t208);
							let t217: R<2>;
							let t218 = bits(&t208);
							if t218.count_ones() <= 2 {
								let t219 = words4(x16);
								let mut t220 = [0u32; 8];
								let mut t221 = t218;
								while t221 != 0 {
									let j = t221.trailing_zeros() as usize;
									t221 &= t221 - 1;
									let t222 = i41f7a573c6422e95(l, lid0, splat(u32::MAX), ((t219[8 + j] as u64) << 32 | t219[j] as u64) as usize as *const u8);
									t220[j] = t222;
								}
								t217 = regs2(t220);
							} else {
								t217 = i61236e0dd72aa90f(l, lid0, t208, x16);
							}
							let t223 = splat(1u32);
							let t224 = t217 - t223;
							let t225: R<4>;
							let t226 = bits(&t208);
							if t226.count_ones() <= 2 {
								let t227 = words4(x16);
								let t228 = words2(x13);
								let t229 = words2(t224);
								let mut t230 = [0u32; 16];
								let mut t231 = t226;
								while t231 != 0 {
									let j = t231.trailing_zeros() as usize;
									t231 &= t231 - 1;
									let t232 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t227[8 + j] as u64) << 32 | t227[j] as u64) as usize as *const u8, t228[j], t229[j]);
									let t233: u64 = t232 as u64;
									t230[j] = t233 as u32;
									t230[8 + j] = (t233 >> 32) as u32;
								}
								t225 = regs4(t230);
							} else {
								t225 = i1c5ec8f209decd30(l, lid0, t208, x16, x13, t224);
							}
							x15 = bsl_w(t208, t225, x15);
						}
						let t234 = t206 & !t207;
						if any(&t234) {
							let t235: R<2>;
							let t236 = bits(&t234);
							if t236.count_ones() <= 2 {
								let t237 = words2(x11);
								let mut t238 = [0u32; 8];
								let mut t239 = t236;
								while t239 != 0 {
									let j = t239.trailing_zeros() as usize;
									t239 &= t239 - 1;
									let t240 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), x1, t237[j]);
									t238[j] = t240;
								}
								t235 = regs2(t238);
							} else {
								let t241 = splat64(x1 as usize as u64);
								t235 = i781c451ddbdf025e(l, lid0, t234, t241, x11);
							}
							let t242: R<2>;
							let t243 = bits(&t234);
							if t243.count_ones() <= 2 {
								let mut t244 = [0u32; 8];
								let mut t245 = t243;
								while t245 != 0 {
									let j = t245.trailing_zeros() as usize;
									t245 &= t245 - 1;
									let t246 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x4, x5.wrapping_add(j as u32), 2u32);
									t244[j] = t246;
								}
								t242 = regs2(t244);
							} else {
								let t247 = splat64(x4 as usize as u64);
								t242 = i3440cf059c1b5924(l, lid0, t234, t247, t1, t140);
							}
							let t248 = ix_on(t234, t242);
							let t249 = ld_u32(x4 as *const u8, t248, 1);
							let t250: R<2>;
							let t251 = bits(&t234);
							if t251.count_ones() <= 2 {
								let t252 = words2(x12);
								let t253 = words2(t235);
								let t254 = words2(t249);
								let mut t255 = [0u32; 8];
								let mut t256 = t251;
								while t256 != 0 {
									let j = t256.trailing_zeros() as usize;
									t256 &= t256 - 1;
									let t257: *const u8 = ((t10.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(256));
									let t258 = i683b2cbf1e3ae082(l, lid0, splat(u32::MAX), t257, t252[j], t253[j], t254[j] as i32);
									t255[j] = t258;
								}
								t250 = regs2(t255);
							} else {
								t250 = i60fd7db60c238969(l, lid0, t234, t10.as_ptr() as *const u8, 0u32, x12, t235, t249);
							}
							let t259: R<2>;
							let t260 = bits(&t234);
							if t260.count_ones() <= 2 {
								let t261 = words2(x12);
								let mut t262 = [0u32; 8];
								let mut t263 = t260;
								while t263 != 0 {
									let j = t263.trailing_zeros() as usize;
									t263 &= t263 - 1;
									let t264 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x2, t261[j], 1u32);
									t262[j] = t264;
								}
								t259 = regs2(t262);
							} else {
								let t265 = splat64(x2 as usize as u64);
								t259 = iac98e9ce7091c25a(l, lid0, t234, t265, x12, 1u32);
							}
							let t266 = splat(1u32);
							let t267 = t259 - t266;
							let t268 = i2b13f9cbe198b186(l, lid0, t234, x0, t250, x13, t267);
							x15 = bsl_w(t234, t268, x15);
						}
					}
					let t269 = lt64s(x9, x15);
					let t270 = t115 & t269;
					{
						x9 = bsl_w(t270, x15, x9);
					}
				}
			}
		}
		let t271: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t11[r], live[r]), t12[r])));
		let t272 = x10;
		x10 = x10.wrapping_add(1u32);
	}
	res = x9 + splat64(1i64 as u64);
	return res;
}

/// `wave_semi_write_inner`.
pub(super) unsafe fn ic2f329f9a2d2bdf6(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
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
	let mut x38: u32 = 0;
	let [mut x35, mut x37] = [Z2; 2];
	let mut x39 = Z4;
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
		x33 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x34 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t12 = splat64(x34 as usize as u64);
		let t13 = splat(3u32);
		let t14 = i3440cf059c1b5924(l, lid0, live, t12, t1, t13);
		let t15 = ix_on(live, t14);
		x35 = ld_u32(x34 as *const u8, t15, 1);
		x36 = (arg2 as *const u32).read_unaligned();
		let t16: R<2> = R(core::array::from_fn(|r| vshlq_u32(x35[r], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))));
		let t17 = cne_r(t16, t13);
		let t18 = live & t17;
		{
			live = live & !t18;
		}
		if any(&live) {
			let t19 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x37 = i6e2333e4d98b90e2(l, lid0, live, x33, t19, x34, x32, x36, 3u32);
			let t20 = splat(4294967295u32);
			let t21 = ceq_r(x37, t20);
			let t22 = live & t21;
			{
				live = live & !t22;
			}
			if any(&live) {
				let t23 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t24 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t25 = i3155d5f1660c1e67(l, lid0, live, arg1, t23, t24, 8u32, (arg2.wrapping_add(12usize) as *const u32).read_unaligned(), (arg2.wrapping_add(8usize) as *const u32).read_unaligned());
				let t26 = ifeb5f9410ca8fe92(l, lid0, live, x33, x34, x32, x36);
				let mut t27 = Z4;
				let t28 = live & t26;
				let t29 = live & !t26;
				if any(&t28) {
					let t30: R<4>;
					let t31 = bits(&t28);
					if t31.count_ones() <= 2 {
						let mut t32 = [0u32; 16];
						let mut t33 = t31;
						while t33 != 0 {
							let j = t33.trailing_zeros() as usize;
							t33 &= t33 - 1;
							let t34 = if229e26828adcf7e(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t35: u64 = t34 as usize as u64;
							t32[j] = t35 as u32;
							t32[8 + j] = (t35 >> 32) as u32;
						}
						t30 = regs4(t32);
					} else {
						let t36 = if229e26828adcf7e(l, lid0, t28, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t30 = splat64(t36 as usize as u64);
					}
					t27 = bsl_w(t28, t30, t27);
				}
				if any(&t29) {
					let t37: R<4>;
					let t38 = bits(&t29);
					if t38.count_ones() <= 2 {
						let mut t39 = [0u32; 16];
						let mut t40 = t38;
						while t40 != 0 {
							let j = t40.trailing_zeros() as usize;
							t40 &= t40 - 1;
							let t41 = if229e26828adcf7e(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t42: u64 = t41 as usize as u64;
							t39[j] = t42 as u32;
							t39[8 + j] = (t42 >> 32) as u32;
						}
						t37 = regs4(t39);
					} else {
						let t43 = if229e26828adcf7e(l, lid0, t29, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t37 = splat64(t43 as usize as u64);
					}
					t27 = bsl_w(t29, t37, t27);
				}
				x39 = t27;
				let t44 = addrs_w(x39, live);
				let t45 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t46 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t47 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t48 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t49 = splat(268435455u32);
				let t50 = x35 & t49;
				let t51 = i53d34ed800d7d3b9(l, lid0, live, t0.as_ptr(), x33, t45, t46, t47, t48, t25.as_ptr(), x34, x32, x37, 3u32, x39, t50);
			}
		}
	}
}

/// `wv_parent`.
pub(super) unsafe fn ic310a2dfe5f706f2(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(8u64);
	let t1 = lda_u64(t0, live);
	let t2 = x0 + splat64(32u64);
	let t3 = x0 + splat64(8u64);
	let t4 = lda_u64(t3, live);
	x2 = i1a56c6aace6b0c86(l, lid0, live, t1, t2, t4, x1);
	let t5 = splat(4294967295u32);
	let t6 = ceq_r(x2, t5);
	let mut t7 = Z2;
	let t8 = live & t6;
	let t9 = live & !t6;
	{
		t7 = bsl_r(t8, t5, t7);
	}
	{
		t7 = bsl_r(t9, x2, t7);
	}
	res = t7;
	return res;
}

/// `chunks_hold`.
pub(super) unsafe fn ic32376666e416898(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<2>) -> R<4> {
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z4;
	x2 = R(core::array::from_fn(|r| vshlq_u32(x0[r], vdupq_n_s32(-2))));
	let t0: R<2> = lo(x2);
	let t1 = shlv64(splat64(1u64), t0);
	let t2 = t1 - splat64(1u64);
	let t3: R<2> = lo(x1);
	let t4 = shlv64(t2, t3);
	let t5: R<2> = R(core::array::from_fn(|r| vandq_u32(x0[r], vdupq_n_u32(3u32))));
	let t6 = i7854d5b16008f027(l, lid0, live, x0, x1);
	let t7: R<2> = lo(t5);
	let t8 = cat_w(t7, Z2) * t6;
	res = t4 + t8;
	return res;
}

/// `clif_f17_end`.
pub(super) unsafe fn ic38c77929f25f67b(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<4>, x3: R<2>) -> R<2> {
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = if00c666353ccaec5(l, lid0, live, x0, x1, x2, x3);
	let t0 = ia83487d291fabe93(l, lid0, live, x0, x1, x2, x3);
	let t1 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_max::<u32, _, _, _, 8>(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(t0)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(x4)))));
	let t2 = x1 + splat64((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t3 = lda_u32(t2, live);
	res = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 8>(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(t1)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(t3)))));
	return res;
}

/// `phase_ixplace`.
pub(super) unsafe fn ic3b3a7ec556d5d2f(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: R<2>, x4: u32) {
	let [mut x5, mut x6, mut x7, mut x8, mut x9] = [Z2; 5];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t1, 472);
	let t3 = iota(x4);
	let mut t4x = [0u32; 8];
	let mut t4y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t4x.as_mut_ptr().add(4 * r), t3[r]); vst1q_u32(t4y.as_mut_ptr().add(4 * r), t2[r]); }
	for j in 0..8 { t4x[j] = (t4x[j] as u32).checked_div(t4y[j] as u32).unwrap_or(0) as u32; }
	x5 = R([vld1q_u32(t4x.as_ptr().add(0)), vld1q_u32(t4x.as_ptr().add(4))]);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t5, 472);
	let mut t7x = [0u32; 8];
	let mut t7y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t7x.as_mut_ptr().add(4 * r), t3[r]); vst1q_u32(t7y.as_mut_ptr().add(4 * r), t6[r]); }
	for j in 0..8 { t7x[j] = (t7x[j] as u32).checked_rem(t7y[j] as u32).unwrap_or(0) as u32; }
	x6 = R([vld1q_u32(t7x.as_ptr().add(0)), vld1q_u32(t7x.as_ptr().add(4))]);
	let t8 = ix_on(live, t0);
	let t9 = ld_u32(x2b as *const u8, t8, 472);
	let t10 = cge_r(x5, t9);
	let t11 = live & t10;
	{
		live = live & !t11;
	}
	if any(&live) {
		x7 = i188bcfe8cc51045a(l, lid0, live, x0, x2b, x2i, x5);
		let t12 = iota(x1i);
		let t13 = ix_on(live, t12);
		let t14 = ld_u64(x1b as *const u8, t13, 104);
		let t15: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x4.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
		let t16 = x3 + t15;
		let t17: R<2> = lo(t16);
		let t18 = t14 + cat_w(t17, Z2);
		x8 = lda_u32(t18, live);
		let t19 = ix_on(live, t0);
		let t20 = ld_u32(x2b.wrapping_add(4u64 as usize) as *const u8, t19, 472);
		let t21 = cge_r(x5, t20);
		let t22 = live & t21;
		if any(&t22) {
			let t23 = ix_on(t22, t0);
			let t24 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t23, 472);
			let mut t25x = [0u32; 8];
			let mut t25y = [0u32; 8];
			for r in 0..2 { vst1q_u32(t25x.as_mut_ptr().add(4 * r), x8[r]); vst1q_u32(t25y.as_mut_ptr().add(4 * r), t24[r]); }
			for j in 0..8 { t25x[j] = (t25x[j] as u32).checked_rem(t25y[j] as u32).unwrap_or(0) as u32; }
			x9 = R([vld1q_u32(t25x.as_ptr().add(0)), vld1q_u32(t25x.as_ptr().add(4))]);
			let t26 = ix_on(t22, t0);
			let t27 = ld_u32(x2b.wrapping_add(224u64 as usize) as *const u8, t26, 472);
			let t28 = t27 + x9;
			let t29 = splat(40u32);
			let t30 = x7 + t29;
			let t31: R<2>;
			let t32 = bits(&t22);
			if t32.count_ones() <= 2 {
				let t33 = words2(t30);
				let mut t34 = [0u32; 8];
				let mut t35 = t32;
				while t35 != 0 {
					let j = t35.trailing_zeros() as usize;
					t35 &= t35 - 1;
					let t36 = ie0ed307f4b175115(l, lid0, splat(u32::MAX), x0, t33[j], 4u32);
					t34[j] = t36;
				}
				t31 = regs2(t34);
			} else {
				let t37 = splat64(x0 as usize as u64);
				t31 = i1c43e472eaa43ec5(l, lid0, t22, t37, t30, 4u32);
			}
			let t38 = splat(4u32);
			let t39 = t38 * x6;
			let t40 = t31 + t39;
			let t41 = words2(t40);
			stj_u32(t22, t28, |j| (x0 as *mut u8).add(t41[j] as usize * 1));
			let t42 = splat(72u32);
			let t43 = x7 + t42;
			let t44: R<2>;
			let t45 = bits(&t22);
			if t45.count_ones() <= 2 {
				let t46 = words2(t43);
				let mut t47 = [0u32; 8];
				let mut t48 = t45;
				while t48 != 0 {
					let j = t48.trailing_zeros() as usize;
					t48 &= t48 - 1;
					let t49 = i73dce52077d13813(l, lid0, splat(u32::MAX), x0, t46[j]);
					t47[j] = t49;
				}
				t44 = regs2(t47);
			} else {
				let t50 = splat64(x0 as usize as u64);
				t44 = ie9d32d32f2cbad6b(l, lid0, t22, t50, t43);
			}
			let t51 = Z2;
			let t52 = cne_r(t44, t51);
			let t53 = t22 & t52;
			if any(&t53) {
				let t54: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(472))));
				let t55: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(472))));
				let t56 = cat_w(lo(t54), lo(t55));
				let t57 = splat64(x2b.wrapping_add(56u64 as usize) as usize as u64) + t56;
				let t58 = cat_w(lo(t57), hi(t57));
				let t59: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(x5[r])));
				let t60: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(x5[r])));
				let t61 = cat_w(t59, t60);
				let t62 = t58 + t61;
				let t63: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(472))));
				let t64: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(472))));
				let t65 = cat_w(lo(t63), lo(t64));
				let t66 = splat64(x2b.wrapping_add(16u64 as usize) as usize as u64) + t65;
				let t67 = cat_w(lo(t66), hi(t66));
				let t68: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x5[r])));
				let t69: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x5[r])));
				let t70 = cat_w(t68, t69);
				let t71 = t67 + t70;
				let t72 = lda_u32(t71, t53);
				let t73 = i66e3a9bffdf839aa(l, lid0, t53, x2b.wrapping_add(232u64 as usize), x2i, x9, t62, t72);
				let t74: R<2> = R(core::array::from_fn(|r| vandq_u32(t73[r], vdupq_n_u32(255))));
				let t75 = x7 + t42;
				let t76: R<2>;
				let t77 = bits(&t53);
				if t77.count_ones() <= 2 {
					let t78 = words2(t75);
					let mut t79 = [0u32; 8];
					let mut t80 = t77;
					while t80 != 0 {
						let j = t80.trailing_zeros() as usize;
						t80 &= t80 - 1;
						let t81 = ie0ed307f4b175115(l, lid0, splat(u32::MAX), x0, t78[j], 1u32);
						t79[j] = t81;
					}
					t76 = regs2(t79);
				} else {
					let t82 = splat64(x0 as usize as u64);
					t76 = i1c43e472eaa43ec5(l, lid0, t53, t82, t75, 1u32);
				}
				let t83: R<2> = lo(t76);
				let t84 = splat64(x0 as usize as u64) + cat_w(t83, Z2);
				let t85 = cat_w(lo(t84), hi(t84));
				let t86: R<2> = lo(x6);
				let t87 = t85 + cat_w(t86, Z2);
				sta_u8(t87, t53, t74);
			}
			let t88 = splat(56u32);
			let t89 = x7 + t88;
			let t90: R<2>;
			let t91 = bits(&t22);
			if t91.count_ones() <= 2 {
				let t92 = words2(t89);
				let mut t93 = [0u32; 8];
				let mut t94 = t91;
				while t94 != 0 {
					let j = t94.trailing_zeros() as usize;
					t94 &= t94 - 1;
					let t95 = i73dce52077d13813(l, lid0, splat(u32::MAX), x0, t92[j]);
					t93[j] = t95;
				}
				t90 = regs2(t93);
			} else {
				let t96 = splat64(x0 as usize as u64);
				t90 = ie9d32d32f2cbad6b(l, lid0, t22, t96, t89);
			}
			let t97 = cne_r(t90, t51);
			let t98: R<2> = R(core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(63u32))));
			let t99 = ceq_r(t98, t51);
			let t100 = t97 & t99;
			let t101 = t22 & t100;
			if any(&t101) {
				let t102: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(472))));
				let t103: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(472))));
				let t104 = cat_w(lo(t102), lo(t103));
				let t105 = splat64(x2b.wrapping_add(56u64 as usize) as usize as u64) + t104;
				let t106 = cat_w(lo(t105), hi(t105));
				let t107: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(x5[r])));
				let t108: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(x5[r])));
				let t109 = cat_w(t107, t108);
				let t110 = t106 + t109;
				let t111 = t110 + splat64(0u64.wrapping_mul(4u64));
				let t112 = lda_u32(t111, t101);
				let t113 = i03ec347f477c009f(l, lid0, t101, x2b.wrapping_add(232u64 as usize), x2i, x9, t112);
				let t114 = x7 + t88;
				let t115: R<2>;
				let t116 = bits(&t101);
				if t116.count_ones() <= 2 {
					let t117 = words2(t114);
					let mut t118 = [0u32; 8];
					let mut t119 = t116;
					while t119 != 0 {
						let j = t119.trailing_zeros() as usize;
						t119 &= t119 - 1;
						let t120 = ie0ed307f4b175115(l, lid0, splat(u32::MAX), x0, t117[j], 8u32);
						t118[j] = t120;
					}
					t115 = regs2(t118);
				} else {
					let t121 = splat64(x0 as usize as u64);
					t115 = i1c43e472eaa43ec5(l, lid0, t101, t121, t114, 8u32);
				}
				let t122: R<2> = R(core::array::from_fn(|r| vshlq_u32(x6[r], vdupq_n_s32(-6))));
				let t123 = splat(8u32);
				let t124 = t123 * t122;
				let t125 = t115 + t124;
				let t126 = words2(t125);
				stj_u64(t101, t113, |j| (x0 as *mut u8).add(t126[j] as usize * 1));
			}
			live = live & !t22;
		}
		if any(&live) {
			let t127 = id8bd3836257e5e22(l, lid0, live, x0, x2b, x2i, x5);
			let t128 = live & t127;
			{
				live = live & !t128;
			}
			if any(&live) {
				let t129 = ix_on(live, t0);
				let t130 = ld_u32(x2b.wrapping_add(224u64 as usize) as *const u8, t129, 472);
				let t131 = ix_on(live, t0);
				let t132 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t131, 472);
				let mut t133x = [0u32; 8];
				let mut t133y = [0u32; 8];
				for r in 0..2 { vst1q_u32(t133x.as_mut_ptr().add(4 * r), x8[r]); vst1q_u32(t133y.as_mut_ptr().add(4 * r), t132[r]); }
				for j in 0..8 { t133x[j] = (t133x[j] as u32).checked_rem(t133y[j] as u32).unwrap_or(0) as u32; }
				let t134: R<2> = R([vld1q_u32(t133x.as_ptr().add(0)), vld1q_u32(t133x.as_ptr().add(4))]);
				let t135 = t130 + t134;
				let t136 = splat(40u32);
				let t137 = x7 + t136;
				let t138 = splat64(x0 as usize as u64);
				let t139 = i1c43e472eaa43ec5(l, lid0, live, t138, t137, 4u32);
				let t140 = splat(4u32);
				let t141 = t140 * x6;
				let t142 = t139 + t141;
				let t143 = words2(t142);
				stj_u32(live, t135, |j| (x0 as *mut u8).add(t143[j] as usize * 1));
				let t144 = ix_on(live, t12);
				let t145 = ld_u64(x1b as *const u8, t144, 104);
				let t146 = ix_on(live, t12);
				let t147 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t146, 104);
				let t148 = splat(8u32);
				let t149 = t148 * x8;
				let t150 = t147 + t149;
				let t151: R<2> = lo(t150);
				let t152 = t145 + cat_w(t151, Z2);
				let t153 = lda_u64(t152, live);
				let t154 = shr64(t153, 32u64 as u32);
				let t155: R<2> = lo(t154);
				let t156 = splat(!1u32);
				let t157 = t155 & t156;
				let t158 = splat(48u32);
				let t159 = x7 + t158;
				let t160 = splat64(x0 as usize as u64);
				let t161 = i1c43e472eaa43ec5(l, lid0, live, t160, t159, 4u32);
				let t162 = t140 * x6;
				let t163 = t161 + t162;
				let t164 = words2(t163);
				stj_u32(live, t157, |j| (x0 as *mut u8).add(t164[j] as usize * 1));
			}
		}
	}
}

/// `own_live`.
pub(super) unsafe fn ic3e02af50e7b2c8a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>, x3b: *const u8, x3i: u32, x4: R<2>) -> R<2> {
	let mut x7: u32 = 0;
	let mut x6 = Z2;
	let mut x5 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i0428c6ca28cada51(l, lid0, live, x3b, x3i, x4);
	let t1 = !t0;
	let t2 = live & t1;
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		x5 = i474ec8bca84a22d1(l, lid0, live, x3b, x3i, x4);
		x6 = x1;
		let mut t4 = live;
		loop {
			let t5 = cne_r(x6, x2);
			t4 = t4 & t5;
			if !any(&t4) { break; }
			let t6 = ie71f38bf8aa650ac(l, lid0, t4, x0, x6);
			let t7 = iafd0534e1f83b5a6(l, lid0, t4, t6.as_ptr() as *const u8, 0u32, x3b, x3i, x5, x4);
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

/// `merge_pscan_items_n`.
pub(super) unsafe fn ic3ffd0fab3271eb0(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x6_204: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = ie27c81ffc5e4013b(l, lid0, live, x0, x1, x2, 0i32 != 0);
	x6_204 = (t0.as_ptr().wrapping_add(204) as *const u32).read_unaligned();
	let t1 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, x6_204);
	x8 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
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

/// `order_open_items_n`.
pub(super) unsafe fn ic4a51403a1fd8a09(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: *const u8 = core::ptr::null();
	let mut x6_136: bool = false;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i82acf252ea7e1c6e(l, lid0, live, x0, x1, x2);
	x6_136 = (t0.as_ptr().wrapping_add(136) as *const bool).read_unaligned();
	x7 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t1: u32;
	if x6_136 {
		t1 = 0u32;
	} else {
		t1 = 1u32;
	}
	res = t1;
	return res;
}

/// `consolidate_ranks_inner`.
pub(super) unsafe fn ic4d79302acc086fe(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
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
		let t12 = i8b7ca0d1cd88d51d(l, lid0, live, t0.as_ptr(), arg1, arg2, 1i32 != 0);
		let t13 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t12.as_ptr() as *const u8).wrapping_add(204u64 as usize) as *const u8, t15, 208);
		let t17 = ia57580007c500a69(l, lid0, live, t13, t16);
		x35 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t19 = i85c279888c4e1613(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t20 = i5935b28153691759(l, lid0, live, t18, t12.as_ptr() as *const u8, 0u32, t19);
		let t21 = ix_on(live, t14);
		let t22 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t21, 64);
		let t23 = t22 + splat64(20u64);
		let t24 = lda_u32(t23, live);
		let t25 = clt_r(t1, t24);
		let t26 = live & t25;
		if any(&t26) {
			i4d9b3b230e00d933(l, lid0, t26, t12.as_ptr() as *const u8, 0u32, t17.as_ptr() as *const u8, 0u32, t20.as_ptr() as *const u8, 0u32, x35, x32);
		}
		let t27 = i64061235876550ca(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t28 = clt_r(t1, t27);
		let t29 = live & t28;
		if any(&t29) {
			let t30 = ix_on(t29, t14);
			let t31 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t30, 64);
			let t32 = ix_on(t29, t14);
			let t33 = ld_u32((t17.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t32, 64);
			let t34 = i4b04de308366e025(l, lid0, t29, t17.as_ptr() as *const u8, 0u32);
			let t35: R<2>;
			let t36 = bits(&t29);
			if t36.count_ones() <= 2 {
				let mut t37 = [0u32; 8];
				let mut t38 = t36;
				while t38 != 0 {
					let j = t38.trailing_zeros() as usize;
					t38 &= t38 - 1;
					let t39: *const u8 = ((t17.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
					let t40 = i09079509f58307b1(l, lid0, splat(u32::MAX), t39);
					t37[j] = t40;
				}
				t35 = regs2(t37);
			} else {
				t35 = i64061235876550ca(l, lid0, t29, t17.as_ptr() as *const u8, 0u32);
			}
			let t41: R<2>;
			let t42 = bits(&t29);
			if t42.count_ones() <= 2 {
				let t43 = words2(t35);
				let mut t44 = [0u32; 8];
				let mut t45 = t42;
				while t45 != 0 {
					let j = t45.trailing_zeros() as usize;
					t45 &= t45 - 1;
					let t46: *const u8 = ((t34.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16));
					let t47 = i60602e4611bc1d82(l, lid0, t46, t43[j], x32.wrapping_add(j as u32));
					t44[j] = t47;
				}
				t41 = regs2(t44);
			} else {
				t41 = i8e4fe1c72b7f27c6(l, lid0, t29, t34.as_ptr() as *const u8, 0u32, t35, x32);
			}
			let t48 = splat(4u32);
			let t49 = t48 * t41;
			let t50 = t33 + t49;
			let t51: R<2> = lo(t50);
			let t52 = t31 + cat_w(t51, Z2);
			sta_u32(t52, t29, t1);
		}
		let t53 = if85a690812588ab6(l, lid0, live, t12.as_ptr() as *const u8, 0u32);
		let t54 = ix_on(live, t14);
		let t55 = ld_u32((t53.as_ptr() as *const u8) as *const u8, t54, 216);
		let t56 = if85a690812588ab6(l, lid0, live, t12.as_ptr() as *const u8, 0u32);
		let t57 = ix_on(live, t14);
		let t58 = ld_u32((t56.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t57, 216);
		let t59 = t55 + t58;
		let t60 = i85c279888c4e1613(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t61 = t59 * t60;
		let t62 = clt_r(t1, t61);
		let t63 = live & t62;
		if any(&t63) {
			let t64 = ix_on(t63, t14);
			let t65 = ld_u64((t20.as_ptr() as *const u8) as *const u8, t64, 104);
			let t66 = ix_on(t63, t14);
			let t67 = ld_u32((t20.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t66, 104);
			let t68 = i3bbe83a530e7703e(l, lid0, t63, t12.as_ptr() as *const u8, 0u32, x35);
			let t69 = i4fc6d37ff04e70c4(l, lid0, t63, t20.as_ptr() as *const u8, 0u32, t68.as_ptr() as *const u8, 0u32, x35);
			let t70 = if85a690812588ab6(l, lid0, t63, t12.as_ptr() as *const u8, 0u32);
			let t71 = ix_on(t63, t14);
			let t72 = ld_u32((t70.as_ptr() as *const u8) as *const u8, t71, 216);
			let t73 = if85a690812588ab6(l, lid0, t63, t12.as_ptr() as *const u8, 0u32);
			let t74 = ix_on(t63, t14);
			let t75 = ld_u32((t73.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t74, 216);
			let t76 = t72 + t75;
			let t77: R<2>;
			let t78 = bits(&t63);
			if t78.count_ones() <= 2 {
				let mut t79 = [0u32; 8];
				let mut t80 = t78;
				while t80 != 0 {
					let j = t80.trailing_zeros() as usize;
					t80 &= t80 - 1;
					let t81: *const u8 = ((t17.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
					let t82 = i5530df9743aa1ba0(l, lid0, splat(u32::MAX), t81);
					t79[j] = t82;
				}
				t77 = regs2(t79);
			} else {
				t77 = i85c279888c4e1613(l, lid0, t63, t17.as_ptr() as *const u8, 0u32);
			}
			let t83 = t76 * t77;
			let t84 = ia8e9b0a5a8dbb5ca(l, lid0, t63, t69.as_ptr() as *const u8, 0u32, t83, x32);
			let t85 = splat(4u32);
			let t86 = t85 * t84;
			let t87 = t67 + t86;
			let t88: R<2> = lo(t87);
			let t89 = t65 + cat_w(t88, Z2);
			sta_u32(t89, t63, t1);
		}
	}
}

/// `ord_a1`.
pub(super) unsafe fn ic4e8741f44147df2(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
    let a0: u32 = (x0.wrapping_add(108usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(132usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(120usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i81a1ec6efbb41758(l, lid0, live, a0);
	let t1: u32;
	if (((t0).checked_rem(2u32).unwrap_or(0)) == (0u32)) {
		t1 = a1;
	} else {
		t1 = a2;
	}
	res = t1;
	return res;
}

/// `own_live`.
pub(super) unsafe fn ic5036009b3926d61(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3b: *const u8, x3i: u32, x4: R<2>) -> R<2> {
	let mut x7: u32 = 0;
	let mut x6 = Z2;
	let mut x5 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i0428c6ca28cada51(l, lid0, live, x3b, x3i, x4);
	let t1 = !t0;
	let t2 = live & t1;
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		x5 = i474ec8bca84a22d1(l, lid0, live, x3b, x3i, x4);
		x6 = x1;
		let mut t4 = live;
		loop {
			let t5 = cne_r(x6, x2);
			t4 = t4 & t5;
			if !any(&t4) { break; }
			let t6 = i31f277cb8ee6b3ec(l, lid0, t4, x0b, x0i, x6);
			let t7 = iafd0534e1f83b5a6(l, lid0, t4, t6.as_ptr() as *const u8, 0u32, x3b, x3i, x5, x4);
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

/// `ic_words`.
#[inline]
pub(super) unsafe fn ic5274842bcb4f6c2(l: &Launch, lid0: u32, k: R<2>, x0: u64, x1: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	res = x0.wrapping_mul(x1 as u64).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
	return res;
}

/// `text_same`.
pub(super) unsafe fn ic539752b812f6beb(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8) -> bool {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: i32 = 0;
	let mut x5: i32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let t0 = i1f71eeb1ac36348e(l, lid0, live, x0);
	let t1 = i1f71eeb1ac36348e(l, lid0, live, x1);
	't2: loop {
		if !true { break; }
		x4 = ie89ec2652a5774db(l, lid0, live, t0.as_ptr());
		x5 = ie89ec2652a5774db(l, lid0, live, t1.as_ptr());
		if ((x4) != (x5)) {
			res = 0i32 != 0;
			return res;
		}
		if ((x4) < (0i32)) {
			res = x4 == (-1i32);
			return res;
		}
	}
	res
}

/// `clif_f17_cell`.
pub(super) unsafe fn ic541a76e5282e165(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<4>, x3: R<2>, x4: R<2>, x5: u32, x6: u32, x7: R<2>) -> R<2> {
	let mut x8 = Z2;
	let mut live = k;
	let mut res = Z2;
	let t0 = i093945812fe99b45(l, lid0, live, x0, x1, x2, x5);
	let t1 = t0 + x4;
	x8 = regs2(::rerail_ukl_lanes::words32(::rerail_reads::lanes::clif_f17_byte(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(x0)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(x1)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(x2)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(x3)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(t1)))));
	let t2 = splat(255u32);
	let t3 = cne_r(x8, t2);
	let mut t4 = Z2;
	let t5 = live & t3;
	let t6 = live & !t3;
	{
		t4 = bsl_r(t5, x8, t4);
	}
	if any(&t6) {
		let t7: R<2>;
		let t8 = bits(&t6);
		if t8.count_ones() <= 2 {
			let t9 = words4(x0);
			let t10 = words4(x1);
			let t11 = words4(x2);
			let t12 = words2(x7);
			let mut t13 = [0u32; 8];
			let mut t14 = t8;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = ib6c209cf5bbf4463(l, lid0, ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, ((t10[8 + j] as u64) << 32 | t10[j] as u64) as usize as *const u8, ((t11[8 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8, x6, t12[j]);
				t13[j] = t15;
			}
			t7 = regs2(t13);
		} else {
			t7 = i0d67d11bdd74819b(l, lid0, t6, x0, x1, x2, x6, x7);
		}
		t4 = bsl_r(t6, t7, t4);
	}
	res = t4;
	return res;
}

/// `consolidate_ranges_items_inner`.
pub(super) unsafe fn ic5475c6ab9bd5d62(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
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
							let t25 = i3de5566580df1131(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = regs2(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = i3de5566580df1131(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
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

/// `merge_ranks_inner`.
pub(super) unsafe fn ic548bc9c162bf4a1(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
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
		let t23 = t22 + splat64(20u64);
		let t24 = lda_u32(t23, live);
		let t25 = clt_r(t1, t24);
		let t26 = live & t25;
		if any(&t26) {
			i4d9b3b230e00d933(l, lid0, t26, t12.as_ptr() as *const u8, 0u32, t17.as_ptr() as *const u8, 0u32, t20.as_ptr() as *const u8, 0u32, x35, x32);
		}
		let t27 = i64061235876550ca(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t28 = clt_r(t1, t27);
		let t29 = live & t28;
		if any(&t29) {
			let t30 = ix_on(t29, t14);
			let t31 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t30, 64);
			let t32 = ix_on(t29, t14);
			let t33 = ld_u32((t17.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t32, 64);
			let t34 = i4b04de308366e025(l, lid0, t29, t17.as_ptr() as *const u8, 0u32);
			let t35: R<2>;
			let t36 = bits(&t29);
			if t36.count_ones() <= 2 {
				let mut t37 = [0u32; 8];
				let mut t38 = t36;
				while t38 != 0 {
					let j = t38.trailing_zeros() as usize;
					t38 &= t38 - 1;
					let t39: *const u8 = ((t17.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
					let t40 = i09079509f58307b1(l, lid0, splat(u32::MAX), t39);
					t37[j] = t40;
				}
				t35 = regs2(t37);
			} else {
				t35 = i64061235876550ca(l, lid0, t29, t17.as_ptr() as *const u8, 0u32);
			}
			let t41: R<2>;
			let t42 = bits(&t29);
			if t42.count_ones() <= 2 {
				let t43 = words2(t35);
				let mut t44 = [0u32; 8];
				let mut t45 = t42;
				while t45 != 0 {
					let j = t45.trailing_zeros() as usize;
					t45 &= t45 - 1;
					let t46: *const u8 = ((t34.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16));
					let t47 = i60602e4611bc1d82(l, lid0, t46, t43[j], x32.wrapping_add(j as u32));
					t44[j] = t47;
				}
				t41 = regs2(t44);
			} else {
				t41 = i8e4fe1c72b7f27c6(l, lid0, t29, t34.as_ptr() as *const u8, 0u32, t35, x32);
			}
			let t48 = splat(4u32);
			let t49 = t48 * t41;
			let t50 = t33 + t49;
			let t51: R<2> = lo(t50);
			let t52 = t31 + cat_w(t51, Z2);
			sta_u32(t52, t29, t1);
		}
		let t53 = if85a690812588ab6(l, lid0, live, t12.as_ptr() as *const u8, 0u32);
		let t54 = ix_on(live, t14);
		let t55 = ld_u32((t53.as_ptr() as *const u8) as *const u8, t54, 216);
		let t56 = if85a690812588ab6(l, lid0, live, t12.as_ptr() as *const u8, 0u32);
		let t57 = ix_on(live, t14);
		let t58 = ld_u32((t56.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t57, 216);
		let t59 = t55 + t58;
		let t60 = i85c279888c4e1613(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t61 = t59 * t60;
		let t62 = clt_r(t1, t61);
		let t63 = live & t62;
		if any(&t63) {
			let t64 = ix_on(t63, t14);
			let t65 = ld_u64((t20.as_ptr() as *const u8) as *const u8, t64, 104);
			let t66 = ix_on(t63, t14);
			let t67 = ld_u32((t20.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t66, 104);
			let t68 = i3bbe83a530e7703e(l, lid0, t63, t12.as_ptr() as *const u8, 0u32, x35);
			let t69 = i4fc6d37ff04e70c4(l, lid0, t63, t20.as_ptr() as *const u8, 0u32, t68.as_ptr() as *const u8, 0u32, x35);
			let t70 = if85a690812588ab6(l, lid0, t63, t12.as_ptr() as *const u8, 0u32);
			let t71 = ix_on(t63, t14);
			let t72 = ld_u32((t70.as_ptr() as *const u8) as *const u8, t71, 216);
			let t73 = if85a690812588ab6(l, lid0, t63, t12.as_ptr() as *const u8, 0u32);
			let t74 = ix_on(t63, t14);
			let t75 = ld_u32((t73.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t74, 216);
			let t76 = t72 + t75;
			let t77: R<2>;
			let t78 = bits(&t63);
			if t78.count_ones() <= 2 {
				let mut t79 = [0u32; 8];
				let mut t80 = t78;
				while t80 != 0 {
					let j = t80.trailing_zeros() as usize;
					t80 &= t80 - 1;
					let t81: *const u8 = ((t17.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
					let t82 = i5530df9743aa1ba0(l, lid0, splat(u32::MAX), t81);
					t79[j] = t82;
				}
				t77 = regs2(t79);
			} else {
				t77 = i85c279888c4e1613(l, lid0, t63, t17.as_ptr() as *const u8, 0u32);
			}
			let t83 = t76 * t77;
			let t84 = ia8e9b0a5a8dbb5ca(l, lid0, t63, t69.as_ptr() as *const u8, 0u32, t83, x32);
			let t85 = splat(4u32);
			let t86 = t85 * t84;
			let t87 = t67 + t86;
			let t88: R<2> = lo(t87);
			let t89 = t65 + cat_w(t88, Z2);
			sta_u32(t89, t63, t1);
		}
	}
}

/// `sw_of`.
pub(super) unsafe fn ic5c5ee0475732fa7(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> [u8; 104] {
    let a0: u32 = (x1.wrapping_add(204usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x1.wrapping_add(184usize) as *const *const u8).read_unaligned();
	let mut x3 = [0u8; 104];
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x4_0: u32 = 0;
	let mut x4_8: u32 = 0;
	let mut x4_12: u32 = 0;
	let mut live = k;
	let mut res: [u8; 104] = [0u8; 104];
	if !any(&live) { return res; }
	((x3.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(x0);
	let t0 = if17a590662572542(l, lid0, live, x1);
	x4_0 = (t0.as_ptr() as *const u32).read_unaligned();
	x4_8 = (t0.as_ptr().wrapping_add(8) as *const u32).read_unaligned();
	x4_12 = (t0.as_ptr().wrapping_add(12) as *const u32).read_unaligned();
	x5 = a0;
	x6 = x4_0.wrapping_add(x4_8).wrapping_mul(x2);
	let t1 = id485d043f084d5f2(l, lid0, live, 320u32);
	x7 = t1.wrapping_add(4194304u32);
	x8 = x5.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
	((x3.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut u32).write_unaligned(x7);
	x7 = id485d043f084d5f2(l, lid0, live, x7.wrapping_add(8u32.wrapping_mul(x5)));
	((x3.as_mut_ptr() as *const u8).wrapping_add(12usize) as *mut u32).write_unaligned(x7);
	x7 = id485d043f084d5f2(l, lid0, live, x7.wrapping_add(8u32.wrapping_mul(x8.wrapping_add(1u32))));
	((x3.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut u32).write_unaligned(x7);
	let t2 = i407b4bff98b9e255(l, lid0, live, x5);
	x7 = id485d043f084d5f2(l, lid0, live, x7.wrapping_add(16u32.wrapping_mul(t2)));
	((x3.as_mut_ptr() as *const u8).wrapping_add(20usize) as *mut u32).write_unaligned(x7);
	x7 = id485d043f084d5f2(l, lid0, live, x7.wrapping_add(8u32.wrapping_mul(x6)));
	((x3.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut u32).write_unaligned(x7);
	x7 = id485d043f084d5f2(l, lid0, live, x7.wrapping_add(4u32.wrapping_mul(x6)));
	((x3.as_mut_ptr() as *const u8).wrapping_add(28usize) as *mut u32).write_unaligned(x7);
	x7 = id485d043f084d5f2(l, lid0, live, x7.wrapping_add(4u32.wrapping_mul(x6)));
	((x3.as_mut_ptr() as *const u8).wrapping_add(64usize) as *mut u32).write_unaligned(x2);
	let t3 = ib8d61d524b324278(l, lid0, live, x1);
	((x3.as_mut_ptr() as *const u8).wrapping_add(68usize) as *mut u32).write_unaligned(t3);
	((x3.as_mut_ptr() as *const u8).wrapping_add(72usize) as *mut u32).write_unaligned((a1.wrapping_add(12usize) as *const u32).read_unaligned());
	((x3.as_mut_ptr() as *const u8).wrapping_add(76usize) as *mut u32).write_unaligned(x4_12);
	((x3.as_mut_ptr() as *const u8).wrapping_add(80usize) as *mut u32).write_unaligned(x4_8);
	((x3.as_mut_ptr() as *const u8).wrapping_add(84usize) as *mut u32).write_unaligned(x4_0);
	((x3.as_mut_ptr() as *const u8).wrapping_add(88usize) as *mut u32).write_unaligned(x2.wrapping_add(128u32).wrapping_sub(1u32).checked_div(128u32).unwrap_or(0));
	((x3.as_mut_ptr() as *const u8).wrapping_add(92usize) as *mut u32).write_unaligned(x2.wrapping_add(128u32).checked_div(128u32).unwrap_or(0));
	let t4: u32;
	if ((((x3.as_mut_ptr() as *const u8).wrapping_add(72usize) as *const u32).read_unaligned()) == (2u32)) {
		t4 = x2.wrapping_add(4096u32).wrapping_sub(1u32).wrapping_shr(12u32 as u32);
	} else {
		t4 = 1u32;
	}
	((x3.as_mut_ptr() as *const u8).wrapping_add(96usize) as *mut u32).write_unaligned(t4);
	let t5: u32;
	if ((((x3.as_mut_ptr() as *const u8).wrapping_add(72usize) as *const u32).read_unaligned()) == (0u32)) {
		t5 = 0u32;
	} else {
		t5 = ((x3.as_mut_ptr() as *const u8).wrapping_add(68usize) as *const u32).read_unaligned().wrapping_add(2u32.wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(80usize) as *const u32).read_unaligned()));
	}
	((x3.as_mut_ptr() as *const u8).wrapping_add(100usize) as *mut u32).write_unaligned(t5);
	let t6: u32;
	if ((((x3.as_mut_ptr() as *const u8).wrapping_add(72usize) as *const u32).read_unaligned()) == (2u32)) {
		t6 = 2u32.wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(68usize) as *const u32).read_unaligned()).wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(96usize) as *const u32).read_unaligned());
	} else {
		t6 = 4u32.wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(68usize) as *const u32).read_unaligned()).wrapping_add(6u32.wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(76usize) as *const u32).read_unaligned()));
	}
	x9 = t6;
	((x3.as_mut_ptr() as *const u8).wrapping_add(36usize) as *mut u32).write_unaligned(x7);
	let t7: u32 = x7.wrapping_add(384u32.wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(100usize) as *const u32).read_unaligned()).wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(88usize) as *const u32).read_unaligned()));
	x7 = id485d043f084d5f2(l, lid0, live, t7);
	((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u32).write_unaligned(x7);
	let t8: u32 = x7.wrapping_add(768u32.wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(100usize) as *const u32).read_unaligned()).wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(96usize) as *const u32).read_unaligned()));
	x7 = id485d043f084d5f2(l, lid0, live, t8);
	((x3.as_mut_ptr() as *const u8).wrapping_add(44usize) as *mut u32).write_unaligned(x7);
	let t9: u32 = x7.wrapping_add(128u32.wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(76usize) as *const u32).read_unaligned()).wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(92usize) as *const u32).read_unaligned()));
	x7 = id485d043f084d5f2(l, lid0, live, t9);
	((x3.as_mut_ptr() as *const u8).wrapping_add(48usize) as *mut u32).write_unaligned(x7);
	let t10: u32 = x7.wrapping_add(256u32.wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(76usize) as *const u32).read_unaligned()));
	x7 = id485d043f084d5f2(l, lid0, live, t10);
	((x3.as_mut_ptr() as *const u8).wrapping_add(52usize) as *mut u32).write_unaligned(x7);
	let t11: u32 = x7.wrapping_add(4u32.wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(80usize) as *const u32).read_unaligned()).wrapping_mul(x2.wrapping_add(1u32)));
	x7 = id485d043f084d5f2(l, lid0, live, t11);
	((x3.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut u32).write_unaligned(x7);
	let t12: u32 = x7.wrapping_add(8u32.wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(80usize) as *const u32).read_unaligned()).wrapping_mul(x2));
	x7 = id485d043f084d5f2(l, lid0, live, t12);
	((x3.as_mut_ptr() as *const u8).wrapping_add(60usize) as *mut u32).write_unaligned(x7);
	x7 = id485d043f084d5f2(l, lid0, live, x7.wrapping_add(64u32).wrapping_add(32u32.wrapping_mul(x9)));
	((x3.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut u32).write_unaligned(x7);
	res = ((x3.as_mut_ptr() as *const u8) as *const [u8; 104]).read_unaligned();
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

/// `fx_rounds_own`.
pub(super) unsafe fn ic60f8ba94bde5405(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1b: *const u8, x1i: u32, x2: R<2>) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i2b2ca66abf4c9f9f(l, lid0, live, x0, x1b, x1i, x2);
	let t0 = splat(4294967295u32);
	let t1 = cne_r(x3, t0);
	let t2 = iota(x1i);
	let t3 = ix_on(live, t2);
	let t4 = ld_u32(x1b.wrapping_add(32u64 as usize) as *const u8, t3, 256);
	let t5 = Z2;
	let t6 = cne_r(t4, t5);
	let t7 = t1 & t6;
	let t8 = live & t7;
	let mut t9: R<2> = t7;
	if any(&t8) {
		let t10 = ix_on(t8, t2);
		let t11 = ld_u32(x1b.wrapping_add(28u64 as usize) as *const u8, t10, 256);
		let t12 = splat(8u32);
		let t13 = t11 * t12;
		let t14 = t13 + x3;
		let t15: R<2>;
		let t16 = bits(&t8);
		if t16.count_ones() <= 2 {
			let t17 = words4(x0);
			let t18 = words2(t14);
			let mut t19 = [0u32; 8];
			let mut t20 = t16;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = icc4d9245d95b658a(l, lid0, splat(u32::MAX), ((t17[8 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8, t18[j]);
				t19[j] = if t21 { u32::MAX } else { 0 };
			}
			t15 = regs2(t19);
		} else {
			t15 = i8012ae76150c141c(l, lid0, t8, x0, t14);
		}
		t9 = bsl_r(t8, t15, t9);
	}
	let mut t22 = Z2;
	let t23 = live & t9;
	let t24 = live & !t9;
	{
		t22 = bsl_r(t23, x3, t22);
	}
	{
		t22 = bsl_r(t24, t0, t22);
	}
	res = t22;
	return res;
}

/// `wv_run_get`.
#[inline]
pub(super) unsafe fn ic6334d2f2b0f6c88(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<2>, x4: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = i81cebc37b9e827ea(l, lid0, live, x0b, x0i, x1b, x1i, x2);
	let t1 = splat(268435455u32);
	let t2 = x3 & t1;
	res = i1c5ec8f209decd30(l, lid0, live, t0, t2, x4);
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

/// `clif_f16_start_stated`.
#[inline(never)]
pub(super) unsafe fn ic69f3374a77fccea(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: R<4>, x3: R<2>) -> R<2> {
	let [mut x4, mut x6, mut x7, mut x13] = [Z2; 4];
	let [mut x5, mut x8, mut x9, mut x10, mut x11, mut x12] = [Z4; 6];
	let mut live = k;
	let mut res = Z2;
	x4 = R(core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32((3u32 & 31) as i32)))));
	x5 = i527ee514261f6b3e(l, lid0, live, x0, &mut (*x1), x2, x4);
	let t0 = splat(8u32);
	x6 = x4 * t0;
	x7 = x3 - x6;
	let t1 = Z2;
	let t2 = ceq_r(x7, t1);
	let t3 = live & t2;
	{
		let t4: R<2> = lo(x5);
		res = bsl_r(t3, t4, res);
		live = live & !t3;
	}
	if any(&live) {
		let t5 = i519f1e8d01e9d809(l, lid0, live, x0, &mut (*x1), x2, 1u32);
		let t6 = splat(1u32);
		let t7 = ceq_r(t5, t6);
		let t8 = live & t7;
		if any(&t8) {
			let t9: R<2> = R(core::array::from_fn(|r| vshlq_u32(x6[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
			let t10 = ia3ea3b873bcc775e(l, lid0, t8, x0, &mut (*x1), x2, 2u32, t9);
			let t11 = splat(1023u32);
			let t12 = x6 & t11;
			x8 = ie14263f264ff1a77(l, lid0, t8, x0, &mut (*x1), x2, t10, t12, 8u32);
			let t13 = splat(7u32);
			let t14 = t13 - x7;
			let t15 = t14 * t0;
			let t16: R<2> = lo(t15);
			let t17 = shrv64(splat64(!0u64), t16);
			x9 = t17 & splat64(!255u64);
			x8 = x8 & x9;
			x10 = R(core::array::from_fn(|r| vmvnq_u32(x8[r])));
			let t18 = x10 & splat64(9187201950435737471u64);
			let t19 = t18 + splat64(9187201950435737471u64);
			let t20 = t19 | x10;
			let t21 = !t20;
			x11 = t21 & splat64(9259542123273814144u64);
			let t22 = x11 & x9;
			let t23 = eq64(t22, splat64(0u64));
			let t24 = t8 & t23;
			if any(&t24) {
				let t25 = x8 & splat64(71777214294589695u64);
				let t26 = shr64(x8, 8u64 as u32);
				let t27 = t26 & splat64(71777214294589695u64);
				let t28 = t25 + t27;
				x8 = bsl_w(t24, t28, x8);
				let t29 = x8 & splat64(281470681808895u64);
				let t30 = shr64(x8, 16u64 as u32);
				let t31 = t30 & splat64(281470681808895u64);
				let t32 = t29 + t31;
				x8 = bsl_w(t24, t32, x8);
				let t33 = splat(4294967295u32);
				let t34 = lo(x8) & t33;
				let t35 = shr64(x8, 32u64 as u32);
				let t36 = cat_w(t34, Z2) + t35;
				x8 = bsl_w(t24, t36, x8);
				let t37 = x5 + x8;
				let t38: R<2> = lo(t37);
				res = bsl_r(t24, t38, res);
				live = live & !t24;
			}
		}
		if any(&live) {
			x12 = x5;
			x13 = x6 + t6;
			let mut t39 = live;
			loop {
				let t40 = cle_r(x13, x3);
				t39 = t39 & t40;
				if !any(&t39) { break; }
				let t41 = i068131c3cb8c4781(l, lid0, t39, x0, &mut (*x1), x2, 1u32, x13);
				let t42 = x12 + t41;
				x12 = bsl_w(t39, t42, x12);
				let t43 = t39 & live;
				let t44 = x13 + t6;
				let t45 = x13;
				x13 = t44;
			}
			let t46: R<2> = lo(x12);
			res = bsl_r(live, t46, res);
			live = live & !live;
		}
	}
	res
}

/// `refs_header_inner`.
pub(super) unsafe fn ic6b69ccbc3daa1ed(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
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
		let t12 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		i1d8114d53f61549b(l, lid0, live, t12, arg2.wrapping_add(0usize), 30u32);
	}
}

/// `item_digest`.
pub(super) unsafe fn ic6c1da34b38c359b(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<4> {
	let mut x3: u32 = 0;
	let mut x4 = Z2;
	let mut x2 = Z4;
	let mut live = k;
	let mut res = Z4;
	x2 = splat64(2611923443488327891u64);
	x3 = 0u32;
	x4 = ia3b1b984ff61bdd8(l, lid0, live, x0b, x0i);
	let mut t0 = live;
	loop {
		let t1 = splat(x3);
		let t2 = clt_r(t1, x4);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = splat(x3);
		let t4 = icf42319eb68de945(l, lid0, t0, x0b, x0i, x1, t3);
		let t5 = core::mem::transmute::<[[u32; 8]; 2], R<4>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_rel_key_mix(::rerail_ukl_lanes::of_mask::<8>(words2(t0)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>((0u64 as u64 as usize as *const u8) as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(0u32), ::rerail_ukl_lanes::of64::<u64, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(x2)), ::rerail_ukl_lanes::of64::<u64, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(t4)))));
		x2 = bsl_w(t0, t5, x2);
		let t6 = t0 & live;
		let t7 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	res = core::mem::transmute::<[[u32; 8]; 2], R<4>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_rel_key_mix(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>((0u64 as u64 as usize as *const u8) as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(0u32), ::rerail_ukl_lanes::of64::<u64, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(x2)), ::rerail_ukl_lanes::V::<u64, ::rerail_ukl_lanes::U, 8>(24301u64))));
	return res;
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

/// `blob_find`.
pub(super) unsafe fn ic72f4b8c6004d68e(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: &mut [R<4>; 4], x3: &mut [R<2>; 3]) -> R<2> {
	let mut x4: u32 = 0;
	let mut x7: u32 = 0;
	let [mut x5, mut x6] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = 0u64.wrapping_mul(8u64) as usize / 8;
	let t1 = iba0984d9d19021d1(l, lid0, live, x0, x1, 0u32, (*x2)[t0]);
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
			let t9 = i2b13f9cbe198b186(l, lid0, t6, x0, x1, x5, t8);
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
			let t18 = i2b13f9cbe198b186(l, lid0, t16, x0, x1, x5, t17);
			let t19: R<2> = lo(t18);
			(*x3)[0] = bsl_r(t16, t19, (*x3)[0]);
			let t20 = splat(5u32);
			let t21 = i2b13f9cbe198b186(l, lid0, t16, x0, x1, x5, t20);
			let t22: R<2> = lo(t21);
			(*x3)[1] = bsl_r(t16, t22, (*x3)[1]);
			let t23 = splat(6u32);
			let t24 = i2b13f9cbe198b186(l, lid0, t16, x0, x1, x5, t23);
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

/// `enc_dict`.
pub(super) unsafe fn ic79195024b802ffd(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> [u8; 64] {
    let a0: u32 = (x0.wrapping_add(84usize) as *const u32).read_unaligned();
    let a1: i64 = (x0 as *const i64).read_unaligned();
    let a2: bool = (x0.wrapping_add(88usize) as *const bool).read_unaligned();
    let a3: u32 = (x0.wrapping_add(160usize) as *const u32).read_unaligned();
    let a4: u64 = (x0.wrapping_add(240usize) as *const u64).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u64 = 0;
	let mut x5: u64 = 0;
	let mut x2_0: u32 = 0;
	let mut x2_4: u32 = 0;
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
	let mut x2_48: u64 = 0;
	let mut x2_56: u64 = 0;
	let mut live = k;
	let mut res: [u8; 64] = [0u8; 64];
	if !any(&live) { return res; }
	let t0 = i1c37e5db077bc1a4(l, lid0, live, a0, a1);
	x2_0 = (t0.as_ptr() as *const u32).read_unaligned();
	x2_4 = (t0.as_ptr().wrapping_add(4) as *const u32).read_unaligned();
	x2_8 = (t0.as_ptr().wrapping_add(8) as *const u32).read_unaligned();
	x2_12 = (t0.as_ptr().wrapping_add(12) as *const u32).read_unaligned();
	x2_16 = (t0.as_ptr().wrapping_add(16) as *const u32).read_unaligned();
	x2_20 = (t0.as_ptr().wrapping_add(20) as *const u32).read_unaligned();
	x2_24 = (t0.as_ptr().wrapping_add(24) as *const u32).read_unaligned();
	x2_28 = (t0.as_ptr().wrapping_add(28) as *const u32).read_unaligned();
	x2_32 = (t0.as_ptr().wrapping_add(32) as *const u32).read_unaligned();
	x2_36 = (t0.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
	x2_40 = (t0.as_ptr().wrapping_add(40) as *const u32).read_unaligned();
	x2_44 = (t0.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
	x2_48 = (t0.as_ptr().wrapping_add(48) as *const u64).read_unaligned();
	x2_56 = (t0.as_ptr().wrapping_add(56) as *const u64).read_unaligned();
	let mut t1: bool = a2;
	if !t1 {
		t1 = x1 < 2u32;
	}
	if t1 {
		let mut t2 = [0u8; 64];
		(t2.as_mut_ptr().add(0) as *mut u32).write_unaligned(x2_0);
		(t2.as_mut_ptr().add(4) as *mut u32).write_unaligned(x2_4);
		(t2.as_mut_ptr().add(8) as *mut u32).write_unaligned(x2_8);
		(t2.as_mut_ptr().add(12) as *mut u32).write_unaligned(x2_12);
		(t2.as_mut_ptr().add(16) as *mut u32).write_unaligned(x2_16);
		(t2.as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20);
		(t2.as_mut_ptr().add(24) as *mut u32).write_unaligned(x2_24);
		(t2.as_mut_ptr().add(28) as *mut u32).write_unaligned(x2_28);
		(t2.as_mut_ptr().add(32) as *mut u32).write_unaligned(x2_32);
		(t2.as_mut_ptr().add(36) as *mut u32).write_unaligned(x2_36);
		(t2.as_mut_ptr().add(40) as *mut u32).write_unaligned(x2_40);
		(t2.as_mut_ptr().add(44) as *mut u32).write_unaligned(x2_44);
		(t2.as_mut_ptr().add(48) as *mut u64).write_unaligned(x2_48);
		(t2.as_mut_ptr().add(56) as *mut u64).write_unaligned(x2_56);
		res = (t2.as_ptr() as *const [u8; 64]).read_unaligned();
		return res;
	}
	x3 = if225c84a66c80da6(l, lid0, live, x1.wrapping_sub(1u32) as u64);
	x4 = ic5274842bcb4f6c2(l, lid0, live, a0 as u64, x3);
	x5 = ic5274842bcb4f6c2(l, lid0, live, x1 as u64, a3);
	if (((x4).wrapping_add(x5)) >= (a4)) {
		let mut t3 = [0u8; 64];
		(t3.as_mut_ptr().add(0) as *mut u32).write_unaligned(x2_0);
		(t3.as_mut_ptr().add(4) as *mut u32).write_unaligned(x2_4);
		(t3.as_mut_ptr().add(8) as *mut u32).write_unaligned(x2_8);
		(t3.as_mut_ptr().add(12) as *mut u32).write_unaligned(x2_12);
		(t3.as_mut_ptr().add(16) as *mut u32).write_unaligned(x2_16);
		(t3.as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20);
		(t3.as_mut_ptr().add(24) as *mut u32).write_unaligned(x2_24);
		(t3.as_mut_ptr().add(28) as *mut u32).write_unaligned(x2_28);
		(t3.as_mut_ptr().add(32) as *mut u32).write_unaligned(x2_32);
		(t3.as_mut_ptr().add(36) as *mut u32).write_unaligned(x2_36);
		(t3.as_mut_ptr().add(40) as *mut u32).write_unaligned(x2_40);
		(t3.as_mut_ptr().add(44) as *mut u32).write_unaligned(x2_44);
		(t3.as_mut_ptr().add(48) as *mut u64).write_unaligned(x2_48);
		(t3.as_mut_ptr().add(56) as *mut u64).write_unaligned(x2_56);
		res = (t3.as_ptr() as *const [u8; 64]).read_unaligned();
		return res;
	}
	x2_0 = 5u32;
	x2_4 = a3;
	x2_8 = x3;
	x2_12 = x1;
	x2_48 = x4;
	x2_56 = x5;
	let mut t4 = [0u8; 64];
	(t4.as_mut_ptr().add(0) as *mut u32).write_unaligned(x2_0);
	(t4.as_mut_ptr().add(4) as *mut u32).write_unaligned(x2_4);
	(t4.as_mut_ptr().add(8) as *mut u32).write_unaligned(x2_8);
	(t4.as_mut_ptr().add(12) as *mut u32).write_unaligned(x2_12);
	(t4.as_mut_ptr().add(16) as *mut u32).write_unaligned(x2_16);
	(t4.as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20);
	(t4.as_mut_ptr().add(24) as *mut u32).write_unaligned(x2_24);
	(t4.as_mut_ptr().add(28) as *mut u32).write_unaligned(x2_28);
	(t4.as_mut_ptr().add(32) as *mut u32).write_unaligned(x2_32);
	(t4.as_mut_ptr().add(36) as *mut u32).write_unaligned(x2_36);
	(t4.as_mut_ptr().add(40) as *mut u32).write_unaligned(x2_40);
	(t4.as_mut_ptr().add(44) as *mut u32).write_unaligned(x2_44);
	(t4.as_mut_ptr().add(48) as *mut u64).write_unaligned(x2_48);
	(t4.as_mut_ptr().add(56) as *mut u64).write_unaligned(x2_56);
	res = (t4.as_ptr() as *const [u8; 64]).read_unaligned();
	return res;
}

/// `delta_sort_from`.
pub(super) unsafe fn ic7aab19cdb1ec431(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32, x2: R<2>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(x1.wrapping_add(4u32) as u64);
	let t1 = lda_u32(t0, live);
	let t2 = Z2;
	let t3 = cne_r(t1, t2);
	let mut t4 = Z2;
	let t5 = live & t3;
	let t6 = live & !t3;
	{
		t4 = bsl_r(t5, x3, t4);
	}
	{
		t4 = bsl_r(t6, x2, t4);
	}
	res = t4;
	return res;
}

/// `k0_index_one`.
pub(super) unsafe fn ic7e1c7e7612d833f(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) {
	let mut x4 = [0u8; 16];
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x5 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	x2 = if6cfa2182ee8fe25(l, lid0, live, x0);
	x3 = ia472937c579aa773(l, lid0, live, x0);
	if any(&live) { core::ptr::write_bytes((x4.as_mut_ptr() as *const u8) as *mut u8, 0, 16); }
	((x4.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(0u32);
	((x4.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u32).write_unaligned(0u32);
	((x4.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u32).write_unaligned(0u32);
	((x4.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u32).write_unaligned(0u32);
	let t0 = ix_on(live, x1);
	let t1 = ld_u32(x0 as *const u8, t0, 1);
	let t2 = id5f3bfe3600ac355(l, lid0, live, t1, 0u32, x4.as_mut_ptr() as *const u8);
	let t3 = splat(x2.wrapping_sub(1u32));
	x5 = t2 & t3;
	let mut t4 = live;
	loop {
		let t5 = splat(if true { u32::MAX } else { 0 });
		t4 = t4 & t5;
		if !any(&t4) { break; }
		let t6 = splat(4u32);
		let t7 = t6 * x5;
		let t8 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_cas(::rerail_ukl_lanes::of_mask::<8>(words2(t4)), ::rerail_ukl_lanes::addr::<::rerail_ukl_lanes::L, 1, false, 8>(x0.wrapping_add((x3 as u64) as usize) as usize, ::rerail_ukl_lanes::of32::<u32, 8>(words2(t7))), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(0u32), ::rerail_ukl_lanes::of32::<u32, 8>(words2(x1)))));
		let t9 = Z2;
		let t10 = ceq_r(t8, t9);
		let t11 = t4 & t10;
		{
			live = live & !t11;
		}
		let t12 = t4 & live;
		let t13 = splat(1u32);
		let t14 = x5 + t13;
		let t15 = splat(x2.wrapping_sub(1u32));
		x5 = t14 & t15;
		t4 = t4 & live;
	}
}

/// `rr_extra`.
#[inline]
pub(super) unsafe fn ic7eb50bf3034b773(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i5b6c1ac8cba5399c(l, lid0, live, x0, x1);
	let t1 = splat(2147483648u32);
	let t2 = t0 & t1;
	let t3 = Z2;
	res = cne_r(t2, t3);
	return res;
}

/// `wave_seed_seed_inner`.
pub(super) unsafe fn ic7efc0446eddf2ce(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: *const u8 = core::ptr::null();
	let mut x34: *const u8 = core::ptr::null();
	let mut x35: *const u8 = core::ptr::null();
	let mut x36: u32 = 0;
	let mut x37: u32 = 0;
	let mut x42: u32 = 0;
	let mut x43: u32 = 0;
	let mut x44: u32 = 0;
	let [mut x38, mut x39, mut x40, mut x41] = [Z2; 4];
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
		x33 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x34 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x35 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x36 = (arg2.wrapping_add(8usize) as *const u32).read_unaligned();
		x37 = if736152a29a6eb13(l, lid0, live, x35);
		let t12 = splat64(x35 as usize as u64);
		let t13 = Z2;
		x38 = i3440cf059c1b5924(l, lid0, live, t12, t1, t13);
		x40 = t13;
		x41 = t13;
		if ((x36) == (0u32)) {
			x42 = (x33.wrapping_add(500usize) as *const u32).read_unaligned();
			let t14 = splat(x42);
			let mut t15x = [0u32; 8];
			let mut t15y = [0u32; 8];
			for r in 0..2 { vst1q_u32(t15x.as_mut_ptr().add(4 * r), t1[r]); vst1q_u32(t15y.as_mut_ptr().add(4 * r), t14[r]); }
			for j in 0..8 { t15x[j] = (t15x[j] as u32).checked_rem(t15y[j] as u32).unwrap_or(0) as u32; }
			let t16: R<2> = R([vld1q_u32(t15x.as_ptr().add(0)), vld1q_u32(t15x.as_ptr().add(4))]);
			x39 = i44c9d32aa4862b75(l, lid0, live, x33, 500u32, t16);
			let t17 = splat(x42);
			let mut t18x = [0u32; 8];
			let mut t18y = [0u32; 8];
			for r in 0..2 { vst1q_u32(t18x.as_mut_ptr().add(4 * r), t1[r]); vst1q_u32(t18y.as_mut_ptr().add(4 * r), t17[r]); }
			for j in 0..8 { t18x[j] = (t18x[j] as u32).checked_div(t18y[j] as u32).unwrap_or(0) as u32; }
			x40 = R([vld1q_u32(t18x.as_ptr().add(0)), vld1q_u32(t18x.as_ptr().add(4))]);
		} else {
			if ((x36) == (1u32)) {
				x39 = i44c9d32aa4862b75(l, lid0, live, x33, 512u32, t1);
			} else {
				if ((x36) == (2u32)) {
					let t19 = i40aaead3a3d64864(l, lid0, live, x33, x34);
					let t20 = iota(x32.wrapping_add(t19));
					x39 = i44c9d32aa4862b75(l, lid0, live, x33, 520u32, t20);
				} else {
					x43 = (x33.wrapping_add(528usize) as *const u32).read_unaligned();
					let t21 = splat(x43);
					let mut t22x = [0u32; 8];
					let mut t22y = [0u32; 8];
					for r in 0..2 { vst1q_u32(t22x.as_mut_ptr().add(4 * r), t1[r]); vst1q_u32(t22y.as_mut_ptr().add(4 * r), t21[r]); }
					for j in 0..8 { t22x[j] = (t22x[j] as u32).checked_rem(t22y[j] as u32).unwrap_or(0) as u32; }
					let t23: R<2> = R([vld1q_u32(t22x.as_ptr().add(0)), vld1q_u32(t22x.as_ptr().add(4))]);
					x39 = i44c9d32aa4862b75(l, lid0, live, x33, 528u32, t23);
					let t24: R<2>;
					if (((x34.wrapping_add(352usize) as *const u32).read_unaligned()) != (0u32)) {
						let t25 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						let t26 = splat(x43);
						let mut t27x = [0u32; 8];
						let mut t27y = [0u32; 8];
						for r in 0..2 { vst1q_u32(t27x.as_mut_ptr().add(4 * r), t1[r]); vst1q_u32(t27y.as_mut_ptr().add(4 * r), t26[r]); }
						for j in 0..8 { t27x[j] = (t27x[j] as u32).checked_div(t27y[j] as u32).unwrap_or(0) as u32; }
						let t28: R<2> = R([vld1q_u32(t27x.as_ptr().add(0)), vld1q_u32(t27x.as_ptr().add(4))]);
						let t29 = splat(4u32);
						let t30 = t29 * t28;
						let t31 = splat(384u32);
						let t32 = t31 + t30;
						let t33 = ix_on(live, t32);
						t24 = ld_u32(t25 as *const u8, t33, 1);
					} else {
						let t34 = splat(x43);
						let mut t35x = [0u32; 8];
						let mut t35y = [0u32; 8];
						for r in 0..2 { vst1q_u32(t35x.as_mut_ptr().add(4 * r), t1[r]); vst1q_u32(t35y.as_mut_ptr().add(4 * r), t34[r]); }
						for j in 0..8 { t35x[j] = (t35x[j] as u32).checked_div(t35y[j] as u32).unwrap_or(0) as u32; }
						t24 = R([vld1q_u32(t35x.as_ptr().add(0)), vld1q_u32(t35x.as_ptr().add(4))]);
					}
					x40 = t24;
					let t36 = splat(8u32);
					let t37 = t36 * x40;
					let t38 = splat(1u32);
					let t39 = t37 + t38;
					let t40 = splat(4u32);
					let t41 = t40 * t39;
					let t42 = splat(448u32);
					let t43 = t42 + t41;
					let t44 = ix_on(live, t43);
					x41 = ld_u32(x34 as *const u8, t44, 1);
				}
			}
		}
		x44 = 0u32;
		loop {
			if !(x44 < x37) { break; }
			let t45 = splat(4u32.wrapping_mul(x44));
			let t46 = x38 + t45;
			let t47 = words2(t46);
			stj_u32(live, t13, |j| (x35 as *mut u8).add(t47[j] as usize * 1));
			let t48 = x44;
			x44 = x44.wrapping_add(1u32);
		}
		let t49 = x38 + t13;
		let t50 = words2(t49);
		stj_u32(live, x39, |j| (x35 as *mut u8).add(t50[j] as usize * 1));
		let t51 = splat(4u32);
		let t52 = x38 + t51;
		let t53 = words2(t52);
		stj_u32(live, x40, |j| (x35 as *mut u8).add(t53[j] as usize * 1));
		let t54 = splat(8u32);
		let t55 = x38 + t54;
		let t56 = splat(1u32);
		let t57 = words2(t55);
		stj_u32(live, t56, |j| (x35 as *mut u8).add(t57[j] as usize * 1));
		if ((x37) > (4u32)) {
			let t58 = splat(16u32);
			let t59 = x38 + t58;
			let t60 = words2(t59);
			stj_u32(live, x41, |j| (x35 as *mut u8).add(t60[j] as usize * 1));
		}
	}
}

/// `merge_open_inner`.
pub(super) unsafe fn ic807fbcff5e7abac(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, shared: *const u8, shared_x28: *const u8, x29: u32, x30: u32, x31: u32) {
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
		let t31 = i5530df9743aa1ba0(l, lid0, live, t18.as_ptr());
		let t32 = ic5c5ee0475732fa7(l, lid0, live, t30, t16.as_ptr(), t31);
		i2bd9c1decf980ab3(l, lid0, live, t16.as_ptr(), t18.as_ptr(), x39, t32.as_ptr(), 2u32, arg5);
		let t33 = ia64281cdbdba3f28(l, lid0, live, arg5);
		if !(t33) {
			let t34 = i7fbb56baed770f6c(l, lid0, live, t16.as_ptr(), x39);
			i334eb25ba820783b(l, lid0, live, x39, t34.as_ptr(), arg5);
		}
		let t35 = ia64281cdbdba3f28(l, lid0, live, arg5);
		if !(t35) {
			let t36 = i7fbb56baed770f6c(l, lid0, live, t16.as_ptr(), x39);
			i09ec851510c4be90(l, lid0, live, t16.as_ptr(), x39, t36.as_ptr(), arg5);
		}
	}
}

/// `src_get`.
pub(super) unsafe fn ic81afe8f3f032668(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<4> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z2; 2];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t1, 352);
	let t3 = ne64(t2, splat64(0u64));
	let t4 = live & t3;
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t5, 352);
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
		let t16 = ieb24f410bb980201(l, lid0, live, x0b, x0i, x1, &mut x3, &mut x4);
		let mut t17 = Z4;
		let t18 = live & x4;
		let t19 = live & !x4;
		if any(&t18) {
			let t20 = ix_on(t18, t0);
			let t21 = ld_u32(x0b.wrapping_add(192u64 as usize) as *const u8, t20, 352);
			let t22 = i4f1f32eb6df9aaee(l, lid0, t18, x0b, x0i, t21, x3, x2);
			t17 = bsl_w(t18, t22, t17);
		}
		if any(&t19) {
			let t23 = ib124984319f09d93(l, lid0, t19, t16.as_ptr() as *const u8, 0u32, x3, x2);
			t17 = bsl_w(t19, t23, t17);
		}
		res = bsl_w(live, t17, res);
		live = live & !live;
	}
	res
}

/// `clif_f16_end`.
pub(super) unsafe fn ic8257b48e2376b7e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<4>, x3: R<2>) -> R<2> {
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = i6b6cfd36ef32df75(l, lid0, live, x0, x1, x2, x3);
	let t0 = ib0ea4bb283d6cc7e(l, lid0, live, x0, x1, x2, x3);
	let t1 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_max::<u32, _, _, _, 8>(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(t0)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(x4)))));
	let t2 = x1 + splat64((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t3 = lda_u32(t2, live);
	res = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 8>(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(t1)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(t3)))));
	return res;
}

/// `clif_f17_parent`.
pub(super) unsafe fn ic8691e057f5f26d4(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> R<2> {
	let mut x4: u64 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11 = Z2;
	let mut live = k;
	let mut res = Z2;
	x4 = iba8482cf12b98d0b(l, lid0, live, x0, x1, x2, x3);
	x5 = x4.wrapping_shr(32u64 as u32) as u32;
	x6 = x4 as u32;
	let t0 = icc8941f011b8f63a(l, lid0, live, x0, x1, x2, 3u32);
	x7 = t0.wrapping_add(x6);
	x8 = ::rerail_reads::lanes::clif_f17_byte(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(x0 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(x1 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(x2 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(x5), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(x7)).0;
	let mut t1: bool = x8 >= 240u32;
	if t1 {
		t1 = x8 != 255u32;
	}
	let t2: u32;
	if t1 {
		t2 = x8.wrapping_sub(239u32);
	} else {
		t2 = 0u32;
	}
	x9 = t2;
	x10 = x3.wrapping_sub(x9);
	let t3 = ::rerail_reads::lanes::clif_f17_byte(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(x0 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(x1 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(x2 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(x5), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(x7.wrapping_sub(x9))).0;
	x11 = splat(t3);
	let t4 = splat(255u32);
	let t5 = ceq_r(x11, t4);
	let t6 = live & t5;
	{
		let t7: R<2>;
		let t8 = bits(&t6);
		let mut t9 = [0u32; 8];
		let mut t10 = t8;
		while t10 != 0 {
			let j = t10.trailing_zeros() as usize;
			t10 &= t10 - 1;
			let t11 = ib6c209cf5bbf4463(l, lid0, x0, x1, x2, 4u32, x10);
			t9[j] = t11;
		}
		t7 = regs2(t9);
		x11 = bsl_r(t6, t7, x11);
	}
	let t12 = Z2;
	let t13 = ceq_r(x11, t12);
	let t14 = splat(x10);
	let t15 = cgt_r(x11, t14);
	let t16 = t13 | t15;
	let mut t17 = Z2;
	let t18 = live & t16;
	let t19 = live & !t16;
	{
		let t20 = splat(4294967295u32);
		t17 = bsl_r(t18, t20, t17);
	}
	{
		let t21 = splat(x10);
		let t22 = t21 - x11;
		t17 = bsl_r(t19, t22, t17);
	}
	res = t17;
	return res;
}

/// `shape_ix_kind`.
#[inline]
pub(super) unsafe fn ic8b6703c8ebe9a0a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((64u32.wrapping_add(x1.wrapping_mul(16u32)) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

