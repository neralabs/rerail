//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wave_head_scan_items_n`.
#[inline]
pub(super) unsafe fn i001e3c11e64b38db(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `wv_level`.
pub(super) unsafe fn i0054fe38483b0e80(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: u32) -> R<4> {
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
	let t10 = i6710d8142efa820f(l, lid0, live, arg0, x1, x2, x4, t1, x3);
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
			t16 = i72803df6c5acb82f(l, lid0, t11, t22, x6, t23);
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
								let t187 = i1ad727a5708afe63(l, lid0, splat(u32::MAX), arg0, x3, t184[j]);
								let t188: u64 = t187 as usize as u64;
								t185[j] = t188 as u32;
								t185[8 + j] = (t188 >> 32) as u32;
							}
							t182 = regs4(t185);
						} else {
							let t189 = splat64(arg0 as usize as u64);
							t182 = i5529e19255337dce(l, lid0, t167, t189, x3, t175);
						}
						let t190: R<2>;
						let t191 = bits(&t167);
						if t191.count_ones() <= 2 {
							let t192 = words4(t182);
							let mut t193 = [0u32; 8];
							let mut t194 = t191;
							while t194 != 0 {
								let j = t194.trailing_zeros() as usize;
								t194 &= t194 - 1;
								let t195 = i41f7a573c6422e95(l, lid0, splat(u32::MAX), ((t192[8 + j] as u64) << 32 | t192[j] as u64) as usize as *const u8);
								t193[j] = t195;
							}
							t190 = regs2(t193);
						} else {
							t190 = i61236e0dd72aa90f(l, lid0, t167, t182);
						}
						let t196 = splat(1u32);
						let t197 = t190 - t196;
						let t198: R<4>;
						let t199 = bits(&t167);
						if t199.count_ones() <= 2 {
							let t200 = words2(t168);
							let t201 = words2(x13);
							let t202 = words2(t197);
							let mut t203 = [0u32; 16];
							let mut t204 = t199;
							while t204 != 0 {
								let j = t204.trailing_zeros() as usize;
								t204 &= t204 - 1;
								let t205 = i4a68c04089fb9f83(l, lid0, splat(u32::MAX), arg0, x3, t200[j], t201[j], t202[j]);
								let t206: u64 = t205 as u64;
								t203[j] = t206 as u32;
								t203[8 + j] = (t206 >> 32) as u32;
							}
							t198 = regs4(t203);
						} else {
							let t207 = splat64(arg0 as usize as u64);
							t198 = i20f3ba70cbfae214(l, lid0, t167, t207, x3, t168, x13, t197);
						}
						x15 = bsl_w(t167, t198, x15);
					}
					let t208 = t115 & !t158;
					if any(&t208) {
						let t209 = cne_r(x14, t46);
						let t210 = t208 & t209;
						if any(&t210) {
							let t211: R<4>;
							let t212 = bits(&t210);
							if t212.count_ones() <= 2 {
								let t213 = words2(x14);
								let mut t214 = [0u32; 16];
								let mut t215 = t212;
								while t215 != 0 {
									let j = t215.trailing_zeros() as usize;
									t215 &= t215 - 1;
									let t216 = i1ad727a5708afe63(l, lid0, splat(u32::MAX), arg0, x3, t213[j]);
									let t217: u64 = t216 as usize as u64;
									t214[j] = t217 as u32;
									t214[8 + j] = (t217 >> 32) as u32;
								}
								t211 = regs4(t214);
							} else {
								let t218 = splat64(arg0 as usize as u64);
								t211 = i5529e19255337dce(l, lid0, t210, t218, x3, x14);
							}
							x16 = t211;
							let t219 = addrs_w(x16, t210);
							let t220: R<2>;
							let t221 = bits(&t210);
							if t221.count_ones() <= 2 {
								let t222 = words4(x16);
								let mut t223 = [0u32; 8];
								let mut t224 = t221;
								while t224 != 0 {
									let j = t224.trailing_zeros() as usize;
									t224 &= t224 - 1;
									let t225 = i41f7a573c6422e95(l, lid0, splat(u32::MAX), ((t222[8 + j] as u64) << 32 | t222[j] as u64) as usize as *const u8);
									t223[j] = t225;
								}
								t220 = regs2(t223);
							} else {
								t220 = i61236e0dd72aa90f(l, lid0, t210, x16);
							}
							let t226 = splat(1u32);
							let t227 = t220 - t226;
							let t228: R<4>;
							let t229 = bits(&t210);
							if t229.count_ones() <= 2 {
								let t230 = words4(x16);
								let t231 = words2(x13);
								let t232 = words2(t227);
								let mut t233 = [0u32; 16];
								let mut t234 = t229;
								while t234 != 0 {
									let j = t234.trailing_zeros() as usize;
									t234 &= t234 - 1;
									let t235 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t230[8 + j] as u64) << 32 | t230[j] as u64) as usize as *const u8, t231[j], t232[j]);
									let t236: u64 = t235 as u64;
									t233[j] = t236 as u32;
									t233[8 + j] = (t236 >> 32) as u32;
								}
								t228 = regs4(t233);
							} else {
								t228 = i1c5ec8f209decd30(l, lid0, t210, x16, x13, t227);
							}
							x15 = bsl_w(t210, t228, x15);
						}
						let t237 = t208 & !t209;
						if any(&t237) {
							let t238: R<2>;
							let t239 = bits(&t237);
							if t239.count_ones() <= 2 {
								let t240 = words2(x11);
								let mut t241 = [0u32; 8];
								let mut t242 = t239;
								while t242 != 0 {
									let j = t242.trailing_zeros() as usize;
									t242 &= t242 - 1;
									let t243 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), x1, t240[j]);
									t241[j] = t243;
								}
								t238 = regs2(t241);
							} else {
								let t244 = splat64(x1 as usize as u64);
								t238 = i781c451ddbdf025e(l, lid0, t237, t244, x11);
							}
							let t245: R<2>;
							let t246 = bits(&t237);
							if t246.count_ones() <= 2 {
								let mut t247 = [0u32; 8];
								let mut t248 = t246;
								while t248 != 0 {
									let j = t248.trailing_zeros() as usize;
									t248 &= t248 - 1;
									let t249 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x4, x5.wrapping_add(j as u32), 2u32);
									t247[j] = t249;
								}
								t245 = regs2(t247);
							} else {
								let t250 = splat64(x4 as usize as u64);
								t245 = i3440cf059c1b5924(l, lid0, t237, t250, t1, t140);
							}
							let t251 = ix_on(t237, t245);
							let t252 = ld_u32(x4 as *const u8, t251, 1);
							let t253: R<2>;
							let t254 = bits(&t237);
							if t254.count_ones() <= 2 {
								let t255 = words2(x12);
								let t256 = words2(t238);
								let t257 = words2(t252);
								let mut t258 = [0u32; 8];
								let mut t259 = t254;
								while t259 != 0 {
									let j = t259.trailing_zeros() as usize;
									t259 &= t259 - 1;
									let t260: *const u8 = ((t10.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(88));
									let t261 = i3603d14c3a3e6d86(l, lid0, splat(u32::MAX), t260, t255[j], t256[j], t257[j] as i32);
									t258[j] = t261;
								}
								t253 = regs2(t258);
							} else {
								t253 = i8e04424586032415(l, lid0, t237, t10.as_ptr() as *const u8, 0u32, x12, t238, t252);
							}
							let t262: R<2>;
							let t263 = bits(&t237);
							if t263.count_ones() <= 2 {
								let t264 = words2(x12);
								let mut t265 = [0u32; 8];
								let mut t266 = t263;
								while t266 != 0 {
									let j = t266.trailing_zeros() as usize;
									t266 &= t266 - 1;
									let t267 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x2, t264[j], 1u32);
									t265[j] = t267;
								}
								t262 = regs2(t265);
							} else {
								let t268 = splat64(x2 as usize as u64);
								t262 = iac98e9ce7091c25a(l, lid0, t237, t268, x12, 1u32);
							}
							let t269 = splat(1u32);
							let t270 = t262 - t269;
							let t271 = splat64(arg0 as usize as u64);
							let t272 = ia4c7ba2e38eb0621(l, lid0, t237, t271, t253, x13, t270);
							x15 = bsl_w(t237, t272, x15);
						}
					}
					let t273 = lt64s(x9, x15);
					let t274 = t115 & t273;
					{
						x9 = bsl_w(t274, x15, x9);
					}
				}
			}
		}
		let t275: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t11[r], live[r]), t12[r])));
		let t276 = x10;
		x10 = x10.wrapping_add(1u32);
	}
	res = x9 + splat64(1i64 as u64);
	return res;
}

/// `k0_item`.
pub(super) unsafe fn i00a54850ffeba4b5(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: R<2>, x4b: *const u8, x4i: u32, x5: &mut R<2>) -> R<2> {
	let mut x6: *const u8 = core::ptr::null();
	let mut x7: *const u8 = core::ptr::null();
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x6 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = ib13af61765e5a2b3(l, lid0, live, arg0, arg2);
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x9 = i6416d751ff0676a5(l, lid0, live, x7);
	let t0 = ia4ac07dfdbc72a06(l, lid0, live, x9);
	let t1 = i1bb0b02f9dad0f9f(l, lid0, live, x6, x9);
	let t2 = splat(2u32);
	let t3 = t2 * x3;
	let t4 = Z2;
	let t5 = t3 + t4;
	let t6 = splat(4u32);
	let t7 = t6 * t5;
	let t8 = splat(t0.wrapping_add(32u32.wrapping_mul(t1)));
	let t9 = t8 + t7;
	let t10 = ix_on(live, t9);
	let t11 = ld_u32(x6 as *const u8, t10, 1);
	(*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0] = bsl_r(live, t11, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0]);
	let t12 = i7bfe21ca43a09ecd(l, lid0, live, arg0, x7, x8, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0]);
	let t13 = words2(live);
	for j in 0..8 { if t13[j] != 0 { core::ptr::copy(((t12.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168)), (x4b as *const u8).wrapping_add((x4i.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 168); } }
	let t14 = i0f38248479890c42(l, lid0, live, x7, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0]);
	let t15 = iota(x4i);
	let t16 = words2(t15);
	stj_u64(live, t14, |j| (x4b.wrapping_add(168u64 as usize) as *mut u8).add(t16[j] as usize * 200));
	let t17 = splat64(((x6.wrapping_add(384usize) as *const u32).read_unaligned() as i64) as u64);
	let t18 = words2(t15);
	stj_u64(live, t17, |j| (x4b.wrapping_add(176u64 as usize) as *mut u8).add(t18[j] as usize * 200));
	let t19 = splat64(((x6.wrapping_add(388usize) as *const u32).read_unaligned() as i64) as u64);
	let t20 = words2(t15);
	stj_u64(live, t19, |j| (x4b.wrapping_add(184u64 as usize) as *mut u8).add(t20[j] as usize * 200));
	let t21 = splat64(((x6.wrapping_add(392usize) as *const u32).read_unaligned() as i64) as u64);
	let t22 = words2(t15);
	stj_u64(live, t21, |j| (x4b.wrapping_add(192u64 as usize) as *mut u8).add(t22[j] as usize * 200));
	let t23 = ia4ac07dfdbc72a06(l, lid0, live, x9);
	let t24 = i1bb0b02f9dad0f9f(l, lid0, live, x6, x9);
	let t25 = t2 * x3;
	let t26 = splat(1u32);
	let t27 = t25 + t26;
	let t28 = t6 * t27;
	let t29 = splat(t23.wrapping_add(32u32.wrapping_mul(t24)));
	let t30 = t29 + t28;
	let t31 = ix_on(live, t30);
	res = ld_u32(x6 as *const u8, t31, 1);
	return res;
}

/// `clif_rel_len`.
pub(super) unsafe fn i00e4ed150a744ef1(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32) -> R<2> {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	x2 = 0u32;
	x2 = x1;
	x3 = x2.wrapping_add(40u32);
	x4 = i1d2b5c29f824b902(l, lid0, live, x0, x3);
	res = x4;
	return res;
}

/// `merge_header_items_inner`.
pub(super) unsafe fn i00eff4410aa91bfb(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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

/// `consolidate_passes_items_inner`.
pub(super) unsafe fn i011191beb2f60d0c(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = if323043c5048612a(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = if323043c5048612a(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `delta_r64`.
#[inline]
pub(super) unsafe fn i0139c86ddb239e64(l: &Launch, lid0: u32, k: R<2>, x0: u64) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	res = x0.wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
	return res;
}

/// `wv_end_rel`.
pub(super) unsafe fn i015342814b0e3cb0(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: R<2>, x4: u32) -> R<2> {
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(x2 as usize as u64);
	let t1 = Z2;
	let t2 = i3440cf059c1b5924(l, lid0, live, t0, x3, t1);
	let t3 = ix_on(live, t2);
	x5 = ld_u32(x2 as *const u8, t3, 1);
	let t4 = i5ea6efd146c1e7fe(l, lid0, live, x0, x5);
	let t5 = ceq_r(t4, t1);
	let mut t6 = Z2;
	let t7 = live & t5;
	let t8 = live & !t5;
	{
		let t9 = splat(4294967295u32);
		t6 = bsl_r(t7, t9, t6);
	}
	if any(&t8) {
		let t10: R<2>;
		let t11 = bits(&t8);
		if t11.count_ones() <= 2 {
			let t12 = words2(x5);
			let mut t13 = [0u32; 8];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = ice037572c33bfb1c(l, lid0, splat(u32::MAX), x0, t12[j], x4);
				t13[j] = t15;
			}
			t10 = regs2(t13);
		} else {
			let t16 = splat64(x0 as usize as u64);
			let t17 = splat(x4);
			t10 = i72803df6c5acb82f(l, lid0, t8, t16, x5, t17);
		}
		let t18: R<2>;
		let t19 = bits(&t8);
		if t19.count_ones() <= 2 {
			let t20 = words2(t10);
			let mut t21 = [0u32; 8];
			let mut t22 = t19;
			while t22 != 0 {
				let j = t22.trailing_zeros() as usize;
				t22 &= t22 - 1;
				let t23 = i363b06b5ed58c25c(l, lid0, splat(u32::MAX), x0, t20[j]);
				t21[j] = t23;
			}
			t18 = regs2(t21);
		} else {
			let t24 = splat64(x0 as usize as u64);
			t18 = id903ea0259d66032(l, lid0, t8, t24, t10);
		}
		let t25: R<2>;
		let t26 = bits(&t8);
		if t26.count_ones() <= 2 {
			let t27 = words2(t18);
			let mut t28 = [0u32; 8];
			let mut t29 = t26;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = i2b9699e1792e407b(l, lid0, splat(u32::MAX), x1, t27[j]);
				t28[j] = vgetq_lane_u32::<0>(t30[0]);
			}
			t25 = regs2(t28);
		} else {
			let t31 = splat64(x1 as usize as u64);
			t25 = i1a46d011370c78c3(l, lid0, t8, t31, t18);
		}
		t6 = bsl_r(t8, t25, t6);
	}
	res = t6;
	return res;
}

/// `order_fences_inner`.
pub(super) unsafe fn i01668dc1daa70ad0(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t12: R<2>;
		if (4u32.wrapping_mul(64u32)) == 4u32 && ((x10.wrapping_mul(4u32).wrapping_mul(64u32).wrapping_add((t11.as_ptr().wrapping_add(120usize) as *const u32).read_unaligned())) as u64) + 7 * ((4u32.wrapping_mul(64u32)) as u64) <= u32::MAX as u64 && all(&live) {
			let t13 = (x12 as *const u8).add((x10.wrapping_mul(4u32).wrapping_mul(64u32).wrapping_add((t11.as_ptr().wrapping_add(120usize) as *const u32).read_unaligned()) as usize) * 1);
			t12 = R(core::array::from_fn(|r| vld1q_u32((t13 as *const u32).add(4 * r))));
		} else {
			let mut t14 = Z2;
			if ((x10.wrapping_mul(4u32).wrapping_mul(64u32).wrapping_add((t11.as_ptr().wrapping_add(120usize) as *const u32).read_unaligned())) as u64) + 7 * ((4u32.wrapping_mul(64u32)) as u64) <= u32::MAX as u64 && all(&live) {
				let t15 = (x12 as *const u8).add((x10.wrapping_mul(4u32).wrapping_mul(64u32).wrapping_add((t11.as_ptr().wrapping_add(120usize) as *const u32).read_unaligned()) as usize) * 1);
				let t16 = (4u32.wrapping_mul(64u32) as usize) * 1;
				t14 = ldj_u32(|j| t15.add(j * t16) as *const u8);
			} else {
				let t17: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(4u32).wrapping_mul(64u32).wrapping_add((t11.as_ptr().wrapping_add(120usize) as *const u32).read_unaligned())), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32.wrapping_mul(64u32)))));
				let t18 = ix_on(live, t17);
				t14 = ld_u32(x12 as *const u8, t18, 1);
			}
			t12 = t14;
		}
		let t19: u32 = (t11.as_ptr().wrapping_add(80usize).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		let t20 = splat(t19);
		let t21 = i594446d77c34e6b4(l, lid0, live, t11.as_ptr(), t12, t20);
		let t22: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(8u32).wrapping_add((t11.as_ptr().wrapping_add(124usize) as *const u32).read_unaligned())), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32))));
		let t23 = words2(t22);
		stj_u64(live, t21, |j| (x12 as *mut u8).add(t23[j] as usize * 1));
	}
}

/// `house_adds`.
pub(super) unsafe fn i01808958710492b3(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32, x5: u32) -> R<2> {
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x15: u32 = 0;
	let [mut x7, mut x10, mut x13, mut x14] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x6 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = iota(x5);
		let t2 = splat(x6);
		let t3 = cgt_r(t1, t2);
		t0 = t0 & t3;
		if !any(&t0) { break; }
		x7 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x8 = 0u32;
		loop {
			if !(x8 < 4u32) { break; }
			let t4 = t0 & x7;
			let mut t5: R<2> = x7;
			if any(&t4) {
				let t6: R<4>;
				let t7 = bits(&t4);
				if t7.count_ones() <= 2 {
					let mut t8 = [0u32; 16];
					let mut t9 = t7;
					while t9 != 0 {
						let j = t9.trailing_zeros() as usize;
						t9 &= t9 - 1;
						let t10 = i0c88de8a5efaa496(l, lid0, splat(u32::MAX), x1, x6, x8);
						let t11: u64 = t10 as u64;
						t8[j] = t11 as u32;
						t8[8 + j] = (t11 >> 32) as u32;
					}
					t6 = regs4(t8);
				} else {
					let t12 = i0c88de8a5efaa496(l, lid0, t4, x1, x6, x8);
					t6 = splat64(t12 as u64);
				}
				let t13: R<4>;
				let t14 = bits(&t4);
				if t14.count_ones() <= 2 {
					let mut t15 = [0u32; 16];
					let mut t16 = t14;
					while t16 != 0 {
						let j = t16.trailing_zeros() as usize;
						t16 &= t16 - 1;
						let t17 = i0c88de8a5efaa496(l, lid0, splat(u32::MAX), x1, x5.wrapping_add(j as u32), x8);
						let t18: u64 = t17 as u64;
						t15[j] = t18 as u32;
						t15[8 + j] = (t18 >> 32) as u32;
					}
					t13 = regs4(t15);
				} else {
					t13 = ia800141171dd07c5(l, lid0, t4, x1, x5, x8);
				}
				let t19 = eq64(t6, t13);
				t5 = bsl_r(t4, t19, t5);
			}
			x7 = t5;
			let t20 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t21 = t0 & x7;
		{
			let t22 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t21, t22, res);
			live = live & !t21;
		}
		let t23 = t0 & live;
		let t24 = x6;
		x6 = x6.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		x9 = 0u32;
		let mut t25 = live;
		loop {
			let t26 = splat(if x9 < x3 { u32::MAX } else { 0 });
			t25 = t25 & t26;
			if !any(&t25) { break; }
			let t27: R<2>;
			let t28 = bits(&t25);
			if t28.count_ones() <= 2 {
				let mut t29 = [0u32; 8];
				let mut t30 = t28;
				while t30 != 0 {
					let j = t30.trailing_zeros() as usize;
					t30 &= t30 - 1;
					let t31 = i529b6981f76f2f69(l, lid0, splat(u32::MAX), x2, x9);
					t29[j] = t31 as u32;
				}
				t27 = regs2(t29);
			} else {
				let t32 = i529b6981f76f2f69(l, lid0, t25, x2, x9);
				t27 = splat(t32 as u32);
			}
			let t33 = splat(0i32 as u32);
			x10 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(t27[r]), vreinterpretq_s32_u32(t33[r]))));
			x11 = 0u32;
			loop {
				if !(x11 < 4u32) { break; }
				let t34 = t25 & x10;
				let mut t35: R<2> = x10;
				if any(&t34) {
					let t36: R<4>;
					let t37 = bits(&t34);
					if t37.count_ones() <= 2 {
						let mut t38 = [0u32; 16];
						let mut t39 = t37;
						while t39 != 0 {
							let j = t39.trailing_zeros() as usize;
							t39 &= t39 - 1;
							let t40 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), x2, x9, x11);
							let t41: u64 = t40 as u64;
							t38[j] = t41 as u32;
							t38[8 + j] = (t41 >> 32) as u32;
						}
						t36 = regs4(t38);
					} else {
						let t42 = i6f40dc79b0e1cf37(l, lid0, t34, x2, x9, x11);
						t36 = splat64(t42 as u64);
					}
					let t43: R<4>;
					let t44 = bits(&t34);
					if t44.count_ones() <= 2 {
						let mut t45 = [0u32; 16];
						let mut t46 = t44;
						while t46 != 0 {
							let j = t46.trailing_zeros() as usize;
							t46 &= t46 - 1;
							let t47 = i0c88de8a5efaa496(l, lid0, splat(u32::MAX), x1, x5.wrapping_add(j as u32), x11);
							let t48: u64 = t47 as u64;
							t45[j] = t48 as u32;
							t45[8 + j] = (t48 >> 32) as u32;
						}
						t43 = regs4(t45);
					} else {
						t43 = ia800141171dd07c5(l, lid0, t34, x1, x5, x11);
					}
					let t49 = eq64(t36, t43);
					t35 = bsl_r(t34, t49, t35);
				}
				x10 = t35;
				let t50 = x11;
				x11 = x11.wrapping_add(1u32);
			}
			let t51 = t25 & x10;
			{
				let t52 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t51, t52, res);
				live = live & !t51;
			}
			let t53 = t25 & live;
			let t54 = x9;
			x9 = x9.wrapping_add(1u32);
			t25 = t25 & live;
		}
		if any(&live) {
			if ((x4) == (4294967295u32)) {
				let t55 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(live, t55, res);
				live = live & !live;
			}
			if any(&live) {
				let t56: R<4>;
				let t57 = bits(&live);
				if t57.count_ones() <= 2 {
					let mut t58 = [0u32; 16];
					let mut t59 = t57;
					while t59 != 0 {
						let j = t59.trailing_zeros() as usize;
						t59 &= t59 - 1;
						let t60 = i0c88de8a5efaa496(l, lid0, splat(u32::MAX), x1, x5.wrapping_add(j as u32), 0u32);
						let t61: u64 = t60 as u64;
						t58[j] = t61 as u32;
						t58[8 + j] = (t61 >> 32) as u32;
					}
					t56 = regs4(t58);
				} else {
					t56 = ia800141171dd07c5(l, lid0, live, x1, x5, 0u32);
				}
				let t62 = splat64(arg0 as usize as u64);
				let t63 = splat(x4);
				let t64 = i7638995851f19fba(l, lid0, live, t62, t63, 0u32, t56);
				x13 = i2485eda944ff29c0(l, lid0, live, t64.as_ptr() as *const u8, 0u32);
				let mut t65 = live;
				loop {
					let t66 = splat(4294967295u32);
					let t67 = cne_r(x13, t66);
					t65 = t65 & t67;
					if !any(&t65) { break; }
					x14 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
					x15 = 1u32;
					loop {
						if !(x15 < 4u32) { break; }
						let t68 = t65 & x14;
						let mut t69: R<2> = x14;
						if any(&t68) {
							let t70 = splat64(arg0 as usize as u64);
							let t71 = splat(x4);
							let t72 = splat(x15);
							let t73 = ia4c7ba2e38eb0621(l, lid0, t68, t70, t71, x13, t72);
							let t74: R<4>;
							let t75 = bits(&t68);
							if t75.count_ones() <= 2 {
								let mut t76 = [0u32; 16];
								let mut t77 = t75;
								while t77 != 0 {
									let j = t77.trailing_zeros() as usize;
									t77 &= t77 - 1;
									let t78 = i0c88de8a5efaa496(l, lid0, splat(u32::MAX), x1, x5.wrapping_add(j as u32), x15);
									let t79: u64 = t78 as u64;
									t76[j] = t79 as u32;
									t76[8 + j] = (t79 >> 32) as u32;
								}
								t74 = regs4(t76);
							} else {
								t74 = ia800141171dd07c5(l, lid0, t68, x1, x5, x15);
							}
							let t80 = eq64(t73, t74);
							t69 = bsl_r(t68, t80, t69);
						}
						x14 = t69;
						let t81 = x15;
						x15 = x15.wrapping_add(1u32);
					}
					let t82 = t65 & x14;
					{
						let t83 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = bsl_r(t82, t83, res);
						live = live & !t82;
					}
					let t84 = t65 & live;
					x13 = i2485eda944ff29c0(l, lid0, t84, t64.as_ptr() as *const u8, 0u32);
					t65 = t65 & live;
				}
				if any(&live) {
					let t85 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
					res = bsl_r(live, t85, res);
					live = live & !live;
				}
			}
		}
	}
	res
}

/// `ch_sj`.
pub(super) unsafe fn i01879d3765351561(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> R<4> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat64(a0 as usize as u64);
	let t1 = splat(a1);
	let t2 = splat(3u32);
	res = ib22974c45b223b2c(l, lid0, live, t0, t1, x1, t2);
	return res;
}

/// `ukl_sg_shuffle_xor_u64`.
pub(super) unsafe fn i019acc75ad7e3ec8(l: &Launch, lid0: u32, x0: R<4>, x1: u32) -> R<4> {
	let [mut x2, mut x3] = [Z2; 2];
	let mut live = splat(u32::MAX);
	let mut res = Z4;
	let t0: R<2> = lo(x0);
	x2 = i02ddb411f03190c7(l, lid0, t0, x1);
	let t1 = shr64(x0, 32u64 as u32);
	let t2: R<2> = lo(t1);
	x3 = i02ddb411f03190c7(l, lid0, t2, x1);
	let t3: R<2> = lo(x3);
	let t4 = shl64(cat_w(t3, Z2), 32u64 as u32);
	let t5: R<2> = lo(x2);
	res = t4 | cat_w(t5, Z2);
	return res;
}

/// `probe_of_cols`.
pub(super) unsafe fn i01b801c5c085083c(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<4>, x3: R<2>, x4: R<4>, x5: R<2>) -> [[u8; 184]; 8] {
	let mut x6 = [[0u8; 184]; 8];
	let mut live = k;
	let mut res: [[u8; 184]; 8] = [[0u8; 184]; 8];
	if !any(&live) { return res; }
	let t0 = i8bfc50d39f56486c(l, lid0, live, x0, x1);
	let t1 = words2(live);
	for j in 0..8 { if t1[j] != 0 { core::ptr::copy(t0.as_ptr(), ((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(184)) as *mut u8, 184); } }
	let t2 = iota(0u32);
	let t3 = words2(t2);
	stj_u32(live, x5, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(132u64 as usize) as *mut u8).add(t3[j] as usize * 184));
	let t4 = words2(t2);
	stj_u64(live, x2, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t4[j] as usize * 184));
	let t5 = words2(t2);
	stj_u32(live, x3, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(128u64 as usize) as *mut u8).add(t5[j] as usize * 184));
	let t6 = words2(t2);
	stj_u64(live, x4, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *mut u8).add(t6[j] as usize * 184));
	let t7 = words2(t2);
	stj_u64(live, x4, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(120u64 as usize) as *mut u8).add(t7[j] as usize * 184));
	for j in 0..8 { { res[j] = (((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(184)) as *const [u8; 184]).read_unaligned(); } }
	return res;
}

/// `extra_col`.
pub(super) unsafe fn i01c3737e505defc3(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, mut x1: R<2>) -> R<2> {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x2 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = x0 + splat64(24u64);
		let t2 = lda_u32(t1, t0);
		let t3 = splat(x2);
		let t4 = clt_r(t3, t2);
		t0 = t0 & t4;
		if !any(&t0) { break; }
		let t5: R<2>;
		let t6 = bits(&t0);
		if t6.count_ones() <= 2 {
			let t7 = words4(x0);
			let mut t8 = [0u32; 8];
			let mut t9 = t6;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = ic8b6703c8ebe9a0a(l, lid0, splat(u32::MAX), ((t7[8 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, x2);
				t8[j] = t10;
			}
			t5 = regs2(t8);
		} else {
			t5 = ie9863a6d6cb49d5e(l, lid0, t0, x0, x2);
		}
		let t11 = splat(32u32);
		let t12 = ceq_r(t5, t11);
		let t13 = t0 & t12;
		let mut t14: R<2> = t12;
		if any(&t13) {
			let t15 = x1;
			x1 = x1 + t13;
			let t16 = Z2;
			let t17 = ceq_r(t15, t16);
			t14 = bsl_r(t13, t17, t14);
		}
		let t18 = t0 & t14;
		{
			let t19 = x0 + splat64(64u32.wrapping_add(x2.wrapping_mul(16u32)).wrapping_add(8u32) as u64);
			let t20 = lda_u8(t19, t18);
			res = bsl_r(t18, t20, res);
			live = live & !t18;
		}
		let t21 = t0 & live;
		let t22 = x2;
		x2 = x2.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		res = bsl_r(live, x1, res);
		live = live & !live;
	}
	res
}

/// `merge_passes_more`.
pub(super) unsafe fn i01e670ff6be8f649(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> bool {
	let mut x8: *const u8 = core::ptr::null();
	let mut x7_0: *const u8 = core::ptr::null();
	let mut x6_36: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	let t0 = i967e50dd4d3dab34(l, lid0, splat(u32::MAX), arg0, x1, x2, 0i32 != 0);
	x6_36 = (t0.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
	let t1 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, splat(u32::MAX), t1, x6_36);
	x7_0 = (t2.as_ptr() as *const *const u8).read_unaligned();
	x8 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i0ae9de9c8bf4cb17(l, lid0, x7_0, 12u32, x6_36);
	return res;
}

/// `rr_tape_u32`.
#[inline]
pub(super) unsafe fn i020a41f1fc91f3cf(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u64) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(x1 as usize) as *const u32).read_unaligned();
	return res;
}

/// `bi_kept`.
pub(super) unsafe fn i02199ce381e56ffe(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: R<2>) -> R<2> {
    let a0: u32 = (x1 as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat(a0);
	let t2 = i3a6737fe9119ad83(l, lid0, live, t0, t1, x2);
	let t3 = live & t2;
	let mut t4: R<2> = t2;
	if any(&t3) {
		let t5 = splat64(arg0 as usize as u64);
		let t6 = splat(a1);
		let t7 = i3a6737fe9119ad83(l, lid0, t3, t5, t6, x2);
		t4 = bsl_r(t3, t7, t4);
	}
	res = t4;
	return res;
}

/// `text_next`.
pub(super) unsafe fn i025a941ee5b8aeb6(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8) -> u32 {
    let a0: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a2: bool = (x0.wrapping_add(16usize) as *const bool).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	if (((x1 as *const u32).read_unaligned()) >= (a0)) {
		res = 0u32;
		return res;
	}
	let t0 = (x1 as *const u32).read_unaligned();
	(x1 as *mut u32).write_unaligned((x1 as *const u32).read_unaligned().wrapping_add(1u32));
	x3 = (a1.wrapping_add((t0 as u64) as usize) as *const u8).read_unaligned() as u32;
	let mut t1: bool = !a2;
	if !t1 {
		t1 = x3 != 92u32;
	}
	if t1 {
		let t2: u32;
		if ((x3) < (128u32)) {
			t2 = 1u32;
		} else {
			let t3: u32;
			if ((x3) < (224u32)) {
				t3 = 2u32;
			} else {
				let t4: u32;
				if ((x3) < (240u32)) {
					t4 = 3u32;
				} else {
					t4 = 4u32;
				}
				t3 = t4;
			}
			t2 = t3;
		}
		x4 = t2;
		(x2 as *mut u32).write_unaligned(x3);
		x5 = 1u32;
		loop {
			let mut t5: bool = x5 < x4;
			if t5 {
				t5 = (x1 as *const u32).read_unaligned() < a0;
			}
			if !t5 { break; }
			let t6 = (x1 as *const u32).read_unaligned();
			(x1 as *mut u32).write_unaligned((x1 as *const u32).read_unaligned().wrapping_add(1u32));
			(x2 as *mut u32).write_unaligned((x2 as *const u32).read_unaligned() | ((a1.wrapping_add((t6 as u64) as usize) as *const u8).read_unaligned() as u32).wrapping_shl(8u32.wrapping_mul(x5) as u32));
			let t7 = x5;
			x5 = x5.wrapping_add(1u32);
		}
		res = x4;
		return res;
	}
	if (((x1 as *const u32).read_unaligned()) >= (a0)) {
		res = iea4ea46c36fcc1b9(l, lid0, live, 92u32, x2);
		return res;
	}
	let t8 = (x1 as *const u32).read_unaligned();
	(x1 as *mut u32).write_unaligned((x1 as *const u32).read_unaligned().wrapping_add(1u32));
	x6 = (a1.wrapping_add((t8 as u64) as usize) as *const u8).read_unaligned() as u32;
	let t9: u32 = match x6 { 34u32 => 0u32, 92u32 => 1u32, 110u32 => 2u32, 116u32 => 3u32, 114u32 => 4u32, 117u32 => 5u32, _ => 6u32 };
	't10: {
		if t9 <= 0u32 {
			res = iea4ea46c36fcc1b9(l, lid0, live, 34u32, x2);
			return res;
		}
		if t9 <= 1u32 {
			res = iea4ea46c36fcc1b9(l, lid0, live, 92u32, x2);
			return res;
		}
		if t9 <= 2u32 {
			res = iea4ea46c36fcc1b9(l, lid0, live, 10u32, x2);
			return res;
		}
		if t9 <= 3u32 {
			res = iea4ea46c36fcc1b9(l, lid0, live, 9u32, x2);
			return res;
		}
		if t9 <= 4u32 {
			res = iea4ea46c36fcc1b9(l, lid0, live, 13u32, x2);
			return res;
		}
		if t9 <= 5u32 {
			x7 = i950209009d5215f6(l, lid0, live, x0, x1);
			let t11: u32;
			if ((x7) == (4294967295u32)) {
				t11 = 4294967295u32;
			} else {
				t11 = iea4ea46c36fcc1b9(l, lid0, live, x7, x2);
			}
			res = t11;
			return res;
		}
		if t9 <= 6u32 {
			let t12 = (x1 as *const u32).read_unaligned();
			(x1 as *mut u32).write_unaligned((x1 as *const u32).read_unaligned().wrapping_sub(1u32));
			res = iea4ea46c36fcc1b9(l, lid0, live, 92u32, x2);
			return res;
		}
	}
	res
}

/// `wv_mix`.
pub(super) unsafe fn i025fb9e8d7c8f80d(l: &Launch, lid0: u32, k: R<2>, mut x0: R<2>, x1: R<4>) -> R<2> {
	let mut x2 = Z4;
	let mut live = k;
	let mut res = Z2;
	x2 = x1;
	let t0: R<2> = lo(x2);
	let t1 = x0 ^ t0;
	let t2 = splat(2246822519u32);
	x0 = t1 * t2;
	let t3 = shr64(x2, 32u64 as u32);
	let t4: R<2> = lo(t3);
	let t5 = x0 ^ t4;
	let t6 = splat(3266489917u32);
	res = t5 * t6;
	return res;
}

/// `ukl_sg_shuffle_xor`.
#[inline]
pub(super) unsafe fn i02ddb411f03190c7(l: &Launch, lid0: u32, x0: R<2>, x1: u32) -> R<2> {
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	let t0 = words2(x0);
	let t1 = splat(x1 & 7u32);
	let t2 = words2(t1);
	let mut t3 = [0u32; 8];
	for j in 0..8 { let v: u32 = match Some((j ^ t2[j] as usize) & 7) { Some(s) if (255u32 >> s) & 1 != 0 => t0[s], Some(_) if !false => 0, _ => 0 }; t3[j] = v; }
	res = regs2(t3);
	return res;
}

/// `fx_rounds_own`.
pub(super) unsafe fn i032360d89eef3118(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: *const u8, x2: R<2>) -> R<2> {
    let a0: u32 = (x1.wrapping_add(32usize) as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(28usize) as *const u32).read_unaligned();
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i733c711fdad5643c(l, lid0, live, x0, x1, x2);
	let t0 = splat(4294967295u32);
	let t1 = cne_r(x3, t0);
	let t2 = splat(if a0 != 0u32 { u32::MAX } else { 0 });
	let t3 = t1 & t2;
	let t4 = live & t3;
	let mut t5: R<2> = t3;
	if any(&t4) {
		let t6 = splat(a1.wrapping_mul(8u32));
		let t7 = t6 + x3;
		let t8: R<2>;
		let t9 = bits(&t4);
		if t9.count_ones() <= 2 {
			let t10 = words4(x0);
			let t11 = words2(t7);
			let mut t12 = [0u32; 8];
			let mut t13 = t9;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = icc4d9245d95b658a(l, lid0, splat(u32::MAX), ((t10[8 + j] as u64) << 32 | t10[j] as u64) as usize as *const u8, t11[j]);
				t12[j] = if t14 { u32::MAX } else { 0 };
			}
			t8 = regs2(t12);
		} else {
			t8 = i8012ae76150c141c(l, lid0, t4, x0, t7);
		}
		t5 = bsl_r(t4, t8, t5);
	}
	let mut t15 = Z2;
	let t16 = live & t5;
	let t17 = live & !t5;
	{
		t15 = bsl_r(t16, x3, t15);
	}
	{
		t15 = bsl_r(t17, t0, t15);
	}
	res = t15;
	return res;
}

/// `wave_filter_scan_items_n`.
#[inline]
pub(super) unsafe fn i032d8f467052d4eb(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `bloom_word_at`.
#[inline]
pub(super) unsafe fn i0364c46fd3f8f4b1(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: u32) -> u32 {
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i189b1b28db1003b4(l, lid0, live, x1, x3.checked_div(x2).unwrap_or(0));
	x4 = (x0.wrapping_add((400u32.wrapping_add(8u32.wrapping_mul(t0)) as u64) as usize) as *const u64).read_unaligned() as u32;
	let t1 = ie0ed307f4b175115(l, lid0, live, x0, x4, 8u32);
	res = t1.wrapping_add(8u32.wrapping_mul(x3.checked_rem(x2).unwrap_or(0)));
	return res;
}

/// `wv_xval`.
pub(super) unsafe fn i03bb673b0967d51e(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> R<4> {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = ix_on(live, x1);
	let t1 = ld_u32(a0 as *const u8, t0, 1);
	let t2 = splat(2u32);
	let t3 = ceq_r(t1, t2);
	let mut t4 = Z4;
	let t5 = live & t3;
	let t6 = live & !t3;
	if any(&t5) {
		let t7 = splat(4u32);
		let t8 = x1 + t7;
		let t9 = ix_on(t5, t8);
		let t10 = ld_u32(a0 as *const u8, t9, 1);
		let t11 = i88da41be1e5792b3(l, lid0, t5, x0, t10);
		t4 = bsl_w(t5, t11, t4);
	}
	if any(&t6) {
		let t12: R<4>;
		let t13 = bits(&t6);
		if t13.count_ones() <= 2 {
			let t14 = words2(x1);
			let mut t15 = [0u32; 16];
			let mut t16 = t13;
			while t16 != 0 {
				let j = t16.trailing_zeros() as usize;
				t16 &= t16 - 1;
				let t17 = i9c44fd97a340ad79(l, lid0, splat(u32::MAX), a0, t14[j]);
				let t18: u64 = t17 as u64;
				t15[j] = t18 as u32;
				t15[8 + j] = (t18 >> 32) as u32;
			}
			t12 = regs4(t15);
		} else {
			let t19 = splat64(a0 as usize as u64);
			t12 = i4cd05dd80ba711de(l, lid0, t6, t19, x1);
		}
		t4 = bsl_w(t6, t12, t4);
	}
	res = t4;
	return res;
}

/// `merge_ranks_inner`.
pub(super) unsafe fn i03c0532e068ae1bb(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t20 = ix_on(live, t13);
		let t21 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t20, 64);
		let t22 = t21 + splat64(20u64);
		let t23 = lda_u32(t22, live);
		let t24 = clt_r(t0, t23);
		let t25 = live & t24;
		if any(&t25) {
			ic2c620df1c81021e(l, lid0, t25, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, t19.as_ptr() as *const u8, 0u32, x13, x10);
		}
		let t26 = i64061235876550ca(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t27 = clt_r(t0, t26);
		let t28 = live & t27;
		if any(&t28) {
			let t29 = ix_on(t28, t13);
			let t30 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t29, 64);
			let t31 = ix_on(t28, t13);
			let t32 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t31, 64);
			let t33 = i4b04de308366e025(l, lid0, t28, t16.as_ptr() as *const u8, 0u32);
			let t34: R<2>;
			let t35 = bits(&t28);
			if t35.count_ones() <= 2 {
				let mut t36 = [0u32; 8];
				let mut t37 = t35;
				while t37 != 0 {
					let j = t37.trailing_zeros() as usize;
					t37 &= t37 - 1;
					let t38: *const u8 = ((t16.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
					let t39 = i09079509f58307b1(l, lid0, splat(u32::MAX), t38);
					t36[j] = t39;
				}
				t34 = regs2(t36);
			} else {
				t34 = i64061235876550ca(l, lid0, t28, t16.as_ptr() as *const u8, 0u32);
			}
			let t40: R<2>;
			let t41 = bits(&t28);
			if t41.count_ones() <= 2 {
				let t42 = words2(t34);
				let mut t43 = [0u32; 8];
				let mut t44 = t41;
				while t44 != 0 {
					let j = t44.trailing_zeros() as usize;
					t44 &= t44 - 1;
					let t45: *const u8 = ((t33.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16));
					let t46 = i60602e4611bc1d82(l, lid0, t45, t42[j], x10.wrapping_add(j as u32));
					t43[j] = t46;
				}
				t40 = regs2(t43);
			} else {
				t40 = i8e4fe1c72b7f27c6(l, lid0, t28, t33.as_ptr() as *const u8, 0u32, t34, x10);
			}
			let t47 = splat(4u32);
			let t48 = t47 * t40;
			let t49 = t32 + t48;
			let t50: R<2> = lo(t49);
			let t51 = t30 + cat_w(t50, Z2);
			sta_u32(t51, t28, t0);
		}
		let t52 = id620926582a9821e(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t53 = ix_on(live, t13);
		let t54 = ld_u32((t52.as_ptr() as *const u8) as *const u8, t53, 216);
		let t55 = id620926582a9821e(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t56 = ix_on(live, t13);
		let t57 = ld_u32((t55.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t56, 216);
		let t58 = t54 + t57;
		let t59 = i85c279888c4e1613(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t60 = t58 * t59;
		let t61 = clt_r(t0, t60);
		let t62 = live & t61;
		if any(&t62) {
			let t63 = ix_on(t62, t13);
			let t64 = ld_u64((t19.as_ptr() as *const u8) as *const u8, t63, 104);
			let t65 = ix_on(t62, t13);
			let t66 = ld_u32((t19.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t65, 104);
			let t67 = ib168dc9bf30b59ac(l, lid0, t62, t11.as_ptr() as *const u8, 0u32, x13);
			let t68 = i425792c10bbc355b(l, lid0, t62, t19.as_ptr() as *const u8, 0u32, t67.as_ptr() as *const u8, 0u32, x13);
			let t69 = id620926582a9821e(l, lid0, t62, t11.as_ptr() as *const u8, 0u32);
			let t70 = ix_on(t62, t13);
			let t71 = ld_u32((t69.as_ptr() as *const u8) as *const u8, t70, 216);
			let t72 = id620926582a9821e(l, lid0, t62, t11.as_ptr() as *const u8, 0u32);
			let t73 = ix_on(t62, t13);
			let t74 = ld_u32((t72.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t73, 216);
			let t75 = t71 + t74;
			let t76: R<2>;
			let t77 = bits(&t62);
			if t77.count_ones() <= 2 {
				let mut t78 = [0u32; 8];
				let mut t79 = t77;
				while t79 != 0 {
					let j = t79.trailing_zeros() as usize;
					t79 &= t79 - 1;
					let t80: *const u8 = ((t16.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
					let t81 = i5530df9743aa1ba0(l, lid0, splat(u32::MAX), t80);
					t78[j] = t81;
				}
				t76 = regs2(t78);
			} else {
				t76 = i85c279888c4e1613(l, lid0, t62, t16.as_ptr() as *const u8, 0u32);
			}
			let t82 = t75 * t76;
			let t83 = i2899defb0f5a352a(l, lid0, t62, t68.as_ptr() as *const u8, 0u32, t82, x10);
			let t84 = splat(4u32);
			let t85 = t84 * t83;
			let t86 = t66 + t85;
			let t87: R<2> = lo(t86);
			let t88 = t64 + cat_w(t87, Z2);
			sta_u32(t88, t62, t0);
		}
	}
}

/// `merge_encruns_items_n`.
pub(super) unsafe fn i044f07b2fefd1ff4(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_80: u32 = 0;
	let mut x9_88: u32 = 0;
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

/// `consolidate_enc_items_n`.
pub(super) unsafe fn i047446f8a6207346(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_88: u32 = 0;
	let mut x9_100: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i967e50dd4d3dab34(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, (t0.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
	let t5 = i2fe4c665d2f99699(l, lid0, live, t3, t0.as_ptr(), t4);
	x9_88 = (t5.as_ptr().wrapping_add(88) as *const u32).read_unaligned();
	x9_100 = (t5.as_ptr().wrapping_add(100) as *const u32).read_unaligned();
	let t6 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t7: u32;
	if t6 {
		t7 = 0u32;
	} else {
		t7 = x9_100.wrapping_mul(x9_88);
	}
	res = t7;
	return res;
}

/// `enc_clear`.
pub(super) unsafe fn i04835d204196c61c(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: u32) {
	let mut x3: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x3 = 0u32;
	loop {
		if !(x3 < x2) { break; }
		let t0 = splat(x3);
		let t1 = x1 + t0;
		let t2 = Z2;
		let t3 = words2(t1);
		stj_u32(live, t2, |j| (x0 as *mut u8).add(t3[j] as usize * 1));
		x3 = x3.wrapping_add(4u32);
	}
}

/// `sk_group_add_own`.
pub(super) unsafe fn i0491c924fc509f51(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32, arg8: *const u8) {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x12: bool = false;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x11 = Z2;
	let [mut x10, mut x13] = [Z4; 2];
	let mut live = splat(u32::MAX);
	x6 = id0f7700759e2e227(l, lid0, splat(u32::MAX), x1);
	x7 = 0u32;
	loop {
		if !(x7 < x6) { break; }
		x8 = x3.wrapping_add(x7);
		x9 = (x0.wrapping_add(8usize) as *const u64).read_unaligned() as u32;
		let t0 = iota(x8);
		let t1 = splat(x6);
		let t2 = clt_r(t0, t1);
		let mut t3 = Z4;
		let t4 = !t2;
		if any(&t2) {
			let t5 = splat(x2);
			let t6 = i99294a4c0f5f55d3(l, lid0, t2, x1, t0, t5);
			t3 = bsl_w(t2, t6, t3);
		}
		{
			let t7 = splat64(0i64 as u64);
			t3 = bsl_w(t4, t7, t3);
		}
		x10 = t3;
		let mut t8 = splat(if x9 == 3u32 { u32::MAX } else { 0 });
		if !(((x9) == (3u32))) {
			let mut t9 = splat(if x9 == 1u32 { u32::MAX } else { 0 });
			if (((x9) == (1u32))) {
				let t10 = splat(x6);
				let t11 = cge_r(t0, t10);
				let t12 = !t11;
				let mut t13: R<2> = t11;
				if any(&t12) {
					let t14: R<2>;
					let t15 = bits(&t12);
					if t15.count_ones() <= 2 {
						let t16 = words4(x10);
						let mut t17 = [0u32; 8];
						let mut t18 = t15;
						while t18 != 0 {
							let j = t18.trailing_zeros() as usize;
							t18 &= t18 - 1;
							let t19 = i5bb967b4933df6de(l, lid0, splat(u32::MAX), x0, ((t16[8 + j] as u64) << 32 | t16[j] as u64) as i64);
							t17[j] = t19;
						}
						t14 = regs2(t17);
					} else {
						t14 = i68763132ef77cfc5(l, lid0, t12, x0, x10);
					}
					let t20 = splat(4294967295u32);
					let t21 = cne_r(t14, t20);
					t13 = bsl_r(t12, t21, t13);
				}
				t9 = t13;
			}
			t8 = t9;
		}
		x11 = t8;
		let mut t22 = Z2;
		let t23 = !x11;
		{
			let t24 = splat(1u32);
			t22 = bsl_r(x11, t24, t22);
		}
		{
			let t25 = Z2;
			t22 = bsl_r(t23, t25, t22);
		}
		let t26 = i2e0b654f51d69200(l, lid0, splat(u32::MAX), t22, x3, x4, arg8);
		let t27 = splat(t26);
		let t28 = ie582e0d07ffefe09(l, lid0, splat(u32::MAX), t27, x3, arg8);
		x12 = t28 != 0u32;
		if x12 {
			let t29 = splat(x6);
			let t30 = clt_r(t0, t29);
			let mut t31 = Z4;
			let t32 = !t30;
			if any(&t30) {
				let t33 = i6fecfff11814710f(l, lid0, t30, x0, x10);
				t31 = bsl_w(t30, t33, t31);
			}
			{
				let t34 = splat64(0u64);
				t31 = bsl_w(t32, t34, t31);
			}
			x13 = t31;
			let t35 = splat(65535u32);
			let t36 = lo(x13) & t35;
			x14 = i095ce40603a4dd25(l, lid0, splat(u32::MAX), t36, x3, x4, arg8);
			let t37 = shr64(x13, 16u64 as u32);
			let t38: R<2> = lo(t37);
			x15 = i095ce40603a4dd25(l, lid0, splat(u32::MAX), t38, x3, x4, arg8);
			let t39 = eq64(x13, splat64(1u64));
			let mut t40 = Z2;
			let t41 = !t39;
			{
				let t42 = splat(1u32);
				t40 = bsl_r(t39, t42, t40);
			}
			{
				let t43 = Z2;
				t40 = bsl_r(t41, t43, t40);
			}
			x16 = i095ce40603a4dd25(l, lid0, splat(u32::MAX), t40, x3, x4, arg8);
			if (((x3) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x3) as u64) || ((0u32) as u64) > ((x3) as u64 + 7))) {
			} else {
				let t44 = iota(x3);
				let t45 = Z2;
				let t46 = ceq_r(t44, t45);
				let t47 = live & t46;
				{
					let t48: u32;
					if (((x6).wrapping_sub(x7)) < (x4)) {
						t48 = x6.wrapping_sub(x7);
					} else {
						t48 = x4;
					}
					if any(&t47) { (x0 as *mut u64).write_unaligned((x0 as *const u64).read_unaligned().wrapping_add(t48 as u64)); }
					if ((x9) == (1u32)) {
						if any(&t47) { (x0.wrapping_add(40usize) as *mut u64).write_unaligned((x0.wrapping_add(40usize) as *const u64).read_unaligned().wrapping_add((x14 as u64).wrapping_add((x15 as u64).wrapping_shl(16u64 as u32)))); }
						if any(&t47) { (x0.wrapping_add(32usize) as *mut u64).write_unaligned((x0.wrapping_add(32usize) as *const u64).read_unaligned().wrapping_add(x16 as u64)); }
					}
				}
			}
		} else {
			let t49 = iota(x3);
			let t50 = Z2;
			let t51 = ceq_r(t49, t50);
			if any(&t51) {
				let t52: u32;
				if (((x6).wrapping_sub(x7)) < (x4)) {
					t52 = x6;
				} else {
					t52 = x7.wrapping_add(x4);
				}
				ic2b7fe42df2b7339(l, lid0, t51, x0, x1, x2, x7, t52);
			}
		}
		i33c4e8cd5e2c45f5(l, lid0, splat(u32::MAX));
		x7 = x7.wrapping_add(x4);
	}
}

/// `clif_f16_columns`.
#[inline]
pub(super) unsafe fn i04a02a0bfd8b94c1(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = 20u32.wrapping_add(4u32.wrapping_mul(x2));
	res = ifae9b95e5cbf8944(l, lid0, live, x0, &mut (*x1), t0);
	return res;
}

/// `wv_fits`.
pub(super) unsafe fn i0541d077dd72c9bb(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: R<4>, x3: *const u8, x4: u32, x5: R<2>, x6: R<2>) -> R<2> {
	let mut x9: u32 = 0;
	let [mut x7, mut x8, mut x10] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(x0 as usize as u64);
	x7 = i64766a7a4af7cd88(l, lid0, live, t0, x5);
	let t1 = splat64(x0 as usize as u64);
	x8 = icbe997ebadc373c4(l, lid0, live, t1, x5);
	let t2 = i9e0220ddaa4b81a1(l, lid0, live, x1, x7, x6);
	let t3 = !t2;
	let t4 = live & t3;
	{
		let t5 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t4, t5, res);
		live = live & !t4;
	}
	if any(&live) {
		x9 = 0u32;
		let mut t6 = live;
		loop {
			let t7 = splat(x9);
			let t8 = clt_r(t7, x8);
			t6 = t6 & t8;
			if !any(&t6) { break; }
			let mut t9 = Z2;
			let t10: R<2>;
			let t11 = bits(&t6);
			if t11.count_ones() <= 2 {
				let t12 = words2(x5);
				let mut t13 = [0u32; 8];
				let mut t14 = t11;
				while t14 != 0 {
					let j = t14.trailing_zeros() as usize;
					t14 &= t14 - 1;
					let t15 = i810d499c41928af9(l, lid0, splat(u32::MAX), t12[j], x9);
					t13[j] = t15;
				}
				t10 = regs2(t13);
			} else {
				let t16 = splat(x9);
				t10 = ia1359a0fdae0f49b(l, lid0, t6, x5, t16);
			}
			x10 = t10;
			let t17 = ix_on(t6, x10);
			let t18 = ld_u32(x0 as *const u8, t17, 1);
			let t19 = splat(3u32);
			let t20 = ceq_r(t18, t19);
			let t21 = t6 & t20;
			if any(&t21) {
				let t22: R<4>;
				let t23 = bits(&t21);
				if t23.count_ones() <= 2 {
					let t24 = words4(x1);
					let t25 = words4(x2);
					let t26 = words2(x7);
					let t27 = words2(x6);
					let mut t28 = [0u32; 16];
					let mut t29 = t23;
					while t29 != 0 {
						let j = t29.trailing_zeros() as usize;
						t29 &= t29 - 1;
						let t30 = ib4fd1cc397b0ff6f(l, lid0, splat(u32::MAX), x0, ((t24[8 + j] as u64) << 32 | t24[j] as u64) as usize as *const u8, ((t25[8 + j] as u64) << 32 | t25[j] as u64) as i64, t26[j], t27[j], x9);
						t28[j] = vgetq_lane_u32::<0>(t30[0]);
						t28[8 + j] = vgetq_lane_u32::<0>(t30[2]);
					}
					t22 = regs4(t28);
				} else {
					let t31 = splat(x9);
					t22 = i1ac3ad522856c133(l, lid0, t21, x0, x1, x2, x7, x6, t31);
				}
				let t32 = splat(4u32);
				let t33 = x10 + t32;
				let t34 = ix_on(t21, t33);
				let t35 = ld_u32(x0 as *const u8, t34, 1);
				let t36: R<2> = R(core::array::from_fn(|r| vshlq_u32(t35[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
				let t37 = splat(255u32);
				let t38 = t36 & t37;
				let t39: R<4>;
				let t40 = bits(&t21);
				if t40.count_ones() <= 2 {
					let t41 = words4(x1);
					let t42 = words4(x2);
					let t43 = words2(x7);
					let t44 = words2(x6);
					let t45 = words2(t38);
					let mut t46 = [0u32; 16];
					let mut t47 = t40;
					while t47 != 0 {
						let j = t47.trailing_zeros() as usize;
						t47 &= t47 - 1;
						let t48 = ib4fd1cc397b0ff6f(l, lid0, splat(u32::MAX), x0, ((t41[8 + j] as u64) << 32 | t41[j] as u64) as usize as *const u8, ((t42[8 + j] as u64) << 32 | t42[j] as u64) as i64, t43[j], t44[j], t45[j]);
						t46[j] = vgetq_lane_u32::<0>(t48[0]);
						t46[8 + j] = vgetq_lane_u32::<0>(t48[2]);
					}
					t39 = regs4(t46);
				} else {
					t39 = i1ac3ad522856c133(l, lid0, t21, x0, x1, x2, x7, x6, t38);
				}
				let t49 = ne64(t22, t39);
				let t50 = t21 & t49;
				{
					let t51 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = bsl_r(t50, t51, res);
					live = live & !t50;
				}
				let t52: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t21[r], live[r]), t9[r])));
				if any(&t52) {
					t9 = t9 | t52;
				}
			}
			let t53: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t6[r], live[r]), t9[r])));
			if any(&t53) {
				let t54: R<2>;
				let t55 = bits(&t53);
				if t55.count_ones() <= 2 {
					let t56 = words2(x10);
					let mut t57 = [0u32; 8];
					let mut t58 = t55;
					while t58 != 0 {
						let j = t58.trailing_zeros() as usize;
						t58 &= t58 - 1;
						let t59 = ib45829c242896b34(l, lid0, splat(u32::MAX), x0, t56[j]);
						t57[j] = if t59 { u32::MAX } else { 0 };
					}
					t54 = regs2(t57);
				} else {
					let t60 = splat64(x0 as usize as u64);
					t54 = i6fc59f1b4ef46230(l, lid0, t53, t60, x10);
				}
				let t61 = t53 & t54;
				let mut t62: R<2> = t54;
				if any(&t61) {
					let t63: R<4>;
					let t64 = bits(&t61);
					if t64.count_ones() <= 2 {
						let t65 = words4(x1);
						let t66 = words4(x2);
						let t67 = words2(x7);
						let t68 = words2(x6);
						let mut t69 = [0u32; 16];
						let mut t70 = t64;
						while t70 != 0 {
							let j = t70.trailing_zeros() as usize;
							t70 &= t70 - 1;
							let t71 = ib4fd1cc397b0ff6f(l, lid0, splat(u32::MAX), x0, ((t65[8 + j] as u64) << 32 | t65[j] as u64) as usize as *const u8, ((t66[8 + j] as u64) << 32 | t66[j] as u64) as i64, t67[j], t68[j], x9);
							t69[j] = vgetq_lane_u32::<0>(t71[0]);
							t69[8 + j] = vgetq_lane_u32::<0>(t71[2]);
						}
						t63 = regs4(t69);
					} else {
						let t72 = splat(x9);
						t63 = i1ac3ad522856c133(l, lid0, t61, x0, x1, x2, x7, x6, t72);
					}
					let t73: R<4>;
					let t74 = bits(&t61);
					if t74.count_ones() <= 2 {
						let t75 = words4(x1);
						let t76 = words4(x2);
						let t77 = words2(x10);
						let mut t78 = [0u32; 16];
						let mut t79 = t74;
						while t79 != 0 {
							let j = t79.trailing_zeros() as usize;
							t79 &= t79 - 1;
							let t80 = id8ca0cc452a728e2(l, lid0, splat(u32::MAX), x0, ((t75[8 + j] as u64) << 32 | t75[j] as u64) as usize as *const u8, ((t76[8 + j] as u64) << 32 | t76[j] as u64) as i64, x3, x4.wrapping_add(j as u32), t77[j]);
							t78[j] = vgetq_lane_u32::<0>(t80[0]);
							t78[8 + j] = vgetq_lane_u32::<0>(t80[2]);
						}
						t73 = regs4(t78);
					} else {
						let t81 = iota(x4);
						t73 = i93e420f144ec6cbe(l, lid0, t61, x0, x1, x2, x3, t81, x10);
					}
					let t82 = ne64(t63, t73);
					t62 = bsl_r(t61, t82, t62);
				}
				let t83 = t53 & t62;
				{
					let t84 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = bsl_r(t83, t84, res);
					live = live & !t83;
				}
			}
			let t85 = t6 & live;
			let t86 = x9;
			x9 = x9.wrapping_add(1u32);
			t6 = t6 & live;
		}
		if any(&live) {
			let t87 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t87, res);
			live = live & !live;
		}
	}
	res
}

/// `delta_key_slot`.
#[inline]
pub(super) unsafe fn i0564154e4e0dd4d3(l: &Launch, lid0: u32, k: R<2>, x0: i64, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = ((x0 as u64).wrapping_mul(11400714819323198485u64).wrapping_shr(32u64 as u32) as u32) & x1;
	return res;
}

/// `unheld_one`.
pub(super) unsafe fn i0566ee45851f1e2e(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: u32, x2: u32, x3: *const u8, x4: u32, x5: u32, x6: *const u8, x7: R<2>) -> R<2> {
	let mut x13: u32 = 0;
	let [mut x9, mut x10, mut x11] = [Z2; 3];
	let [mut x8, mut x12] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat(x1);
	let t2 = iota(x2);
	let t3 = ifd16ebe0544f57d1(l, lid0, live, t0, t1, t2);
	let t4 = !t3;
	let t5 = live & t4;
	{
		let t6 = Z2;
		res = bsl_r(t5, t6, res);
		live = live & !t5;
	}
	if any(&live) {
		let t7 = splat64(arg0 as usize as u64);
		let t8 = splat(x1);
		let t9 = splat(x5);
		x8 = ia4c7ba2e38eb0621(l, lid0, live, t7, t8, t2, t9);
		let t10 = Z2;
		x9 = t10;
		let t11: R<2>;
		let t12 = bits(&live);
		if t12.count_ones() <= 2 {
			let mut t13 = [0u32; 8];
			let mut t14 = t12;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = ib982d6185cf64269(l, lid0, splat(u32::MAX), x3);
				t13[j] = t15;
			}
			t11 = regs2(t13);
		} else {
			let t16 = ib982d6185cf64269(l, lid0, live, x3);
			t11 = splat(t16);
		}
		x10 = t11;
		let mut t17 = live;
		let mut t18 = Z2;
		loop {
			let t19 = clt_r(x9, x10);
			t17 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t17[r], t18[r]), t19[r])));
			if !any(&t17) { break; }
			let t20 = x9 + x10;
			x11 = R(core::array::from_fn(|r| vshlq_u32(t20[r], vdupq_n_s32(-1))));
			let t21: R<4>;
			let t22 = bits(&t17);
			if t22.count_ones() <= 2 {
				let t23 = words2(x11);
				let mut t24 = [0u32; 16];
				let mut t25 = t22;
				while t25 != 0 {
					let j = t25.trailing_zeros() as usize;
					t25 &= t25 - 1;
					let t26 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), x3, t23[j], 0u32);
					let t27: u64 = t26 as u64;
					t24[j] = t27 as u32;
					t24[8 + j] = (t27 >> 32) as u32;
				}
				t21 = regs4(t24);
			} else {
				let t28 = splat64(x3 as usize as u64);
				t21 = i1c5ec8f209decd30(l, lid0, t17, t28, x11, t10);
			}
			x12 = t21;
			let t29 = eq64(x12, x8);
			let t30 = t17 & t29;
			if any(&t30) {
				let t31: R<2>;
				let t32 = bits(&t30);
				if t32.count_ones() <= 2 {
					let t33 = words2(x11);
					let mut t34 = [0u32; 8];
					let mut t35 = t32;
					while t35 != 0 {
						let j = t35.trailing_zeros() as usize;
						t35 &= t35 - 1;
						let t36 = i529b6981f76f2f69(l, lid0, splat(u32::MAX), x3, t33[j]);
						t34[j] = t36 as u32;
					}
					t31 = regs2(t34);
				} else {
					let t37 = splat64(x3 as usize as u64);
					t31 = i3a9a1e2bf6fa96be(l, lid0, t30, t37, x11);
				}
				let t38 = splat(0i32 as u32);
				let t39: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(t31[r]), vreinterpretq_s32_u32(t38[r]))));
				let t40 = t30 & t39;
				{
					res = bsl_r(t40, t10, res);
					live = live & !t40;
				}
				let t41: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t30[r], live[r]), t18[r])));
				if any(&t41) {
					t18 = t18 | t41;
				}
			}
			let t42: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t17[r], live[r]), t18[r])));
			if any(&t42) {
				let t43 = lt64s(x12, x8);
				let t44 = t42 & t43;
				{
					let t45 = splat(1u32);
					let t46 = x11 + t45;
					x9 = bsl_r(t44, t46, x9);
				}
				let t47 = t42 & !t43;
				{
					x10 = bsl_r(t47, x11, x10);
				}
			}
			t17 = t17 & live;
		}
		if any(&live) {
			if ((x6) != (((0u64) as u64 as usize as *const u8))) {
				x13 = 0u32;
				loop {
					if !(x13 < x4) { break; }
					let t48 = splat64(arg0 as usize as u64);
					let t49 = splat(x1);
					let t50 = splat(x13);
					let t51 = ia4c7ba2e38eb0621(l, lid0, live, t48, t49, t2, t50);
					let t52 = bits(&live);
					if t52.count_ones() <= 2 {
						let t53 = words2(x7);
						let t54 = words4(t51);
						let mut t55 = t52;
						while t55 != 0 {
							let j = t55.trailing_zeros() as usize;
							t55 &= t55 - 1;
							ia8276a87e970ddf6(l, lid0, splat(u32::MAX), x6, t53[j], x13, ((t54[8 + j] as u64) << 32 | t54[j] as u64) as i64);
						}
					} else {
						let t56 = splat64(x6 as usize as u64);
						let t57 = splat(x13);
						i7c9459bd73b0d288(l, lid0, live, t56, x7, t57, t51);
					}
					let t58 = x13;
					x13 = x13.wrapping_add(1u32);
				}
				let t59 = splat64(x6 as usize as u64);
				let t60 = splat((-1i32) as u32);
				ifdb3816370b19eb4(l, lid0, live, t59, x7, t60);
			}
			let t61 = splat(1u32);
			res = bsl_r(live, t61, res);
			live = live & !live;
		}
	}
	res
}

/// `consolidate_header_items_n`.
#[inline]
pub(super) unsafe fn i0585a0490821cf16(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `clif_f16_width`.
#[inline]
pub(super) unsafe fn i05d8562f3c727123(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = ie952ef4b7529861b(l, lid0, live, x0, x1, 16u32);
	res = t0.wrapping_shr(4u32.wrapping_mul(x2) as u32) & 15u32;
	return res;
}

/// `merge_place_items_n`.
pub(super) unsafe fn i05e206807addc872(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x6_36: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i967e50dd4d3dab34(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	x6_36 = (t0.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, x6_36);
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		t4 = (t2.as_ptr().wrapping_add(12usize) as *const u32).read_unaligned();
	}
	res = t4;
	return res;
}

/// `enc_join`.
pub(super) unsafe fn i05eb755678f46d75(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) {
    let a0: *const u8 = (x0.wrapping_add(72usize) as *const *const u8).read_unaligned();
    let a1: u32 = (x1.wrapping_add(20usize) as *const u32).read_unaligned();
    let a2: u32 = (x1.wrapping_add(24usize) as *const u32).read_unaligned();
    let a3: u32 = (x1.wrapping_add(28usize) as *const u32).read_unaligned();
	let mut x4 = [0u8; 88];
	let mut x3: *const u8 = core::ptr::null();
	let mut x5: bool = false;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: i64 = 0;
	let mut x10: i64 = 0;
	let mut x13: u32 = 0;
	let mut x11_0: u64 = 0;
	let mut x12_0: u64 = 0;
	let mut x11_8: i64 = 0;
	let mut x12_8: i64 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x3 = a0;
	((x4.as_mut_ptr() as *const u8) as *mut i64).write_unaligned(9223372036854775807i64);
	((x4.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut i64).write_unaligned((-9223372036854775807i64).wrapping_sub(1i64));
	((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut i64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(8usize) as *const i64).read_unaligned());
	let t0 = i2cd832293d347ab1(l, lid0, live);
	if any(&live) { core::ptr::copy(t0.as_ptr(), (x4.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u8, 16); }
	let t1 = i49603c8a2b0ca8f2(l, lid0, live);
	if any(&live) { core::ptr::copy(t1.as_ptr(), (x4.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut u8, 16); }
	((x4.as_mut_ptr() as *const u8).wrapping_add(72usize) as *mut u64).write_unaligned(0u64);
	((x4.as_mut_ptr() as *const u8).wrapping_add(80usize) as *mut u32).write_unaligned(0u32);
	((x4.as_mut_ptr() as *const u8).wrapping_add(84usize) as *mut u32).write_unaligned(a1);
	x5 = 0i32 != 0;
	x6 = 0u32;
	loop {
		if !(x6.wrapping_mul(128u32) < a1) { break; }
		x7 = a2.wrapping_add(x6.wrapping_mul(a3));
		x8 = i5448c2ef59dd0f74(l, lid0, live, 128u32, a1.wrapping_sub(x6.wrapping_mul(128u32)));
		x9 = (x3.wrapping_add((x7 as u64) as usize) as *const i64).read_unaligned();
		x10 = (x3.wrapping_add((x7.wrapping_add(8u32) as u64) as usize) as *const i64).read_unaligned();
		x11_0 = (x3.wrapping_add((x7.wrapping_add(16u32) as u64) as usize) as *const u64).read_unaligned();
		x11_8 = (x3.wrapping_add((x7.wrapping_add(24u32) as u64) as usize) as *const i64).read_unaligned();
		x12_0 = (x3.wrapping_add((x7.wrapping_add(32u32) as u64) as usize) as *const u64).read_unaligned();
		x12_8 = (x3.wrapping_add((x7.wrapping_add(40u32) as u64) as usize) as *const i64).read_unaligned();
		x13 = (x3.wrapping_add((x7.wrapping_add(56u32) as u64) as usize) as *const u32).read_unaligned();
		(x3.wrapping_add((x7.wrapping_add(48u32) as u64) as usize) as *mut u64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(72usize) as *const u64).read_unaligned());
		(x3.wrapping_add((x7.wrapping_add(60u32) as u64) as usize) as *mut u32).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(80usize) as *const u32).read_unaligned());
		let t2: i64;
		if ((x9) < (((x4.as_mut_ptr() as *const u8) as *const i64).read_unaligned())) {
			t2 = x9;
		} else {
			t2 = ((x4.as_mut_ptr() as *const u8) as *const i64).read_unaligned();
		}
		((x4.as_mut_ptr() as *const u8) as *mut i64).write_unaligned(t2);
		let t3: i64;
		if ((x10) > (((x4.as_mut_ptr() as *const u8).wrapping_add(8usize) as *const i64).read_unaligned())) {
			t3 = x10;
		} else {
			t3 = ((x4.as_mut_ptr() as *const u8).wrapping_add(8usize) as *const i64).read_unaligned();
		}
		((x4.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut i64).write_unaligned(t3);
		let t4: i64;
		if ((x9) > (((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const i64).read_unaligned())) {
			t4 = x9;
		} else {
			t4 = ((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const i64).read_unaligned();
		}
		((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut i64).write_unaligned(t4);
		let mut t5 = [0u8; 16];
		(t5.as_mut_ptr().add(0) as *mut u64).write_unaligned(x11_0);
		(t5.as_mut_ptr().add(8) as *mut i64).write_unaligned(x11_8);
		let t6 = icd06b74128c6fbb7(l, lid0, live, (x4.as_mut_ptr() as *const u8).wrapping_add(40usize), t5.as_ptr());
		if any(&live) { core::ptr::copy(t6.as_ptr(), (x4.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u8, 16); }
		let mut t7 = [0u8; 16];
		(t7.as_mut_ptr().add(0) as *mut u64).write_unaligned(x12_0);
		(t7.as_mut_ptr().add(8) as *mut i64).write_unaligned(x12_8);
		let t8 = i6ace19d42906bf5d(l, lid0, live, (x4.as_mut_ptr() as *const u8).wrapping_add(56usize), t7.as_ptr());
		if any(&live) { core::ptr::copy(t8.as_ptr(), (x4.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut u8, 16); }
		((x4.as_mut_ptr() as *const u8).wrapping_add(80usize) as *mut u32).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(80usize) as *const u32).read_unaligned().wrapping_add(x13 & 65535u32));
		let t9 = i5dff316fc1db7073(l, lid0, live, (x10 as u64).wrapping_sub(x9 as u64));
		((x4.as_mut_ptr() as *const u8).wrapping_add(72usize) as *mut u64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(72usize) as *const u64).read_unaligned().wrapping_add((x8 as u64).wrapping_mul(t9 as u64)));
		let mut t10: bool = x5;
		if !t10 {
			t10 = x13.wrapping_shr(16u32 as u32) != 0u32;
		}
		x5 = t10;
		let t11 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t12: i64;
	if ((a1) == (0u32)) {
		t12 = 0i64;
	} else {
		t12 = id529a1d8985e3545(l, lid0, live, x0, x1, 0u32);
	}
	((x4.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut i64).write_unaligned(t12);
	let t13: i64;
	if ((a1) == (0u32)) {
		t13 = 0i64;
	} else {
		let t14 = id529a1d8985e3545(l, lid0, live, x0, x1, a1.wrapping_sub(1u32));
		t13 = ibd7d757c3beef502(l, lid0, live, ((x4.as_mut_ptr() as *const u8).wrapping_add(24usize) as *const i64).read_unaligned(), t14, a1);
	}
	((x4.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut i64).write_unaligned(t13);
	(x3.wrapping_add((x2 as u64) as usize) as *mut i64).write_unaligned(((x4.as_mut_ptr() as *const u8) as *const i64).read_unaligned());
	(x3.wrapping_add((x2.wrapping_add(8u32) as u64) as usize) as *mut i64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(8usize) as *const i64).read_unaligned());
	(x3.wrapping_add((x2.wrapping_add(16u32) as u64) as usize) as *mut u64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(40usize) as *const u64).read_unaligned());
	(x3.wrapping_add((x2.wrapping_add(24u32) as u64) as usize) as *mut i64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(40usize).wrapping_add(8usize) as *const i64).read_unaligned());
	(x3.wrapping_add((x2.wrapping_add(32u32) as u64) as usize) as *mut u64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(56usize) as *const u64).read_unaligned());
	(x3.wrapping_add((x2.wrapping_add(40u32) as u64) as usize) as *mut i64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(56usize).wrapping_add(8usize) as *const i64).read_unaligned());
	(x3.wrapping_add((x2.wrapping_add(48u32) as u64) as usize) as *mut u64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(72usize) as *const u64).read_unaligned());
	(x3.wrapping_add((x2.wrapping_add(56u32) as u64) as usize) as *mut u32).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(80usize) as *const u32).read_unaligned());
	(x3.wrapping_add((x2.wrapping_add(60u32) as u64) as usize) as *mut u32).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(84usize) as *const u32).read_unaligned());
	(x3.wrapping_add((x2.wrapping_add(64u32) as u64) as usize) as *mut i64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const i64).read_unaligned());
	(x3.wrapping_add((x2.wrapping_add(72u32) as u64) as usize) as *mut i64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(24usize) as *const i64).read_unaligned());
	(x3.wrapping_add((x2.wrapping_add(80u32) as u64) as usize) as *mut i64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(32usize) as *const i64).read_unaligned());
	let t15: u32;
	if x5 {
		t15 = 1u32;
	} else {
		t15 = 0u32;
	}
	(x3.wrapping_add((x2.wrapping_add(88u32) as u64) as usize) as *mut u32).write_unaligned(t15);
}

/// `due_to_merge`.
pub(super) unsafe fn i068e497978ae1f36(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: *const u8 = core::ptr::null();
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = x2;
	x4 = 1u32;
	x5 = x1;
	't0: loop {
		if !(x5 != 4294967295u32) { break; }
		x6 = if760e5411abc21d8(l, lid0, live, x0, x5);
		x7 = (x6.wrapping_add(360usize) as *const u32).read_unaligned().wrapping_add((x6.wrapping_add(364usize) as *const u32).read_unaligned());
		if ((x3) <= ((x7).checked_div(2u32).unwrap_or(0))) {
			break 't0;
		}
		x3 = x3.wrapping_add(x7);
		let t1 = x4;
		x4 = x4.wrapping_add(1u32);
		let t2 = i73e42819266dde6d(l, lid0, live, x0, x5);
		x5 = (t2.as_ptr().wrapping_add(52usize) as *const u32).read_unaligned();
	}
	res = x4;
	return res;
}

/// `wv_claimant`.
pub(super) unsafe fn i06c52fe2ca68ac93(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: *const u8, x8: u32, x9: u32, x10: u32) -> R<2> {
	let [mut x11, mut x12] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i42df9b8a8d868343(l, lid0, live, x6, x8, 3u32);
	let mut t1 = splat(if (x6.wrapping_add((t0 as u64) as usize) as *const u32).read_unaligned().wrapping_shr(28u32 as u32) != 6u32 { u32::MAX } else { 0 });
	if !(((((x6.wrapping_add(((t0) as u64) as usize) as *const u32).read_unaligned()).wrapping_shr((28u32) as u32)) != (6u32))) {
		let t2 = i4f49256f8d20c8e1(l, lid0, live, x1, x4, x6, x8, x9);
		let t3 = splat(4294967295u32);
		t1 = ceq_r(t2, t3);
	}
	let t4 = live & t1;
	{
		let t5 = splat(4294967295u32);
		res = bsl_r(t4, t5, res);
		live = live & !t4;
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
				let t10 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x6, x8, 0u32);
				t8[j] = t10;
			}
			t6 = regs2(t8);
		} else {
			let t11 = i42df9b8a8d868343(l, lid0, live, x6, x8, 0u32);
			t6 = splat(t11);
		}
		let t12 = ix_on(live, t6);
		let t13 = ld_u32(x6 as *const u8, t12, 1);
		let t14: R<2>;
		let t15 = bits(&live);
		if t15.count_ones() <= 2 {
			let t16 = words2(t13);
			let mut t17 = [0u32; 8];
			let mut t18 = t15;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = ice037572c33bfb1c(l, lid0, splat(u32::MAX), x1, t16[j], x9);
				t17[j] = t19;
			}
			t14 = regs2(t17);
		} else {
			let t20 = splat64(x1 as usize as u64);
			let t21 = splat(x9);
			t14 = i72803df6c5acb82f(l, lid0, live, t20, t13, t21);
		}
		x11 = t14;
		let t22: R<2>;
		let t23 = bits(&live);
		if t23.count_ones() <= 2 {
			let mut t24 = [0u32; 8];
			let mut t25 = t23;
			while t25 != 0 {
				let j = t25.trailing_zeros() as usize;
				t25 &= t25 - 1;
				let t26 = i32d0bf47eaa29f4a(l, lid0, splat(u32::MAX), x1, x4, x6, x8, x9, x10);
				t24[j] = vgetq_lane_u32::<0>(t26[0]);
			}
			t22 = regs2(t24);
		} else {
			t22 = i32d0bf47eaa29f4a(l, lid0, live, x1, x4, x6, x8, x9, x10);
		}
		let t27 = splat(x8);
		x12 = ib009ba8cd3c02e87(l, lid0, live, arg0, x1, x2, x3, x4, x5, x6, x7, t27, x11, t22, x9, x10);
		let t28 = splat(4294967295u32);
		let t29 = cne_r(x12, t28);
		let t30 = splat(4u32);
		let t31 = t30 * x12;
		let t32 = Z2;
		let t33 = t31 + t32;
		let t34 = t30 * t33;
		let t35 = splat(384u32);
		let t36 = t35 + t34;
		let t37 = ix_on(live, t36);
		let t38 = ld_u32(x7 as *const u8, t37, 1);
		let t39 = splat(x8.wrapping_add(1u32));
		let t40 = ceq_r(t38, t39);
		let t41 = t29 & t40;
		let mut t42 = Z2;
		let t43 = live & t41;
		let t44 = live & !t41;
		{
			t42 = bsl_r(t43, x12, t42);
		}
		{
			t42 = bsl_r(t44, t28, t42);
		}
		res = bsl_r(live, t42, res);
		live = live & !live;
	}
	res
}

/// `text_next`.
pub(super) unsafe fn i06ea902436709e22(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: &mut R<2>, x2: &mut R<2>) -> R<2> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 24);
	let t3 = cge_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t2);
	let t4 = live & t3;
	{
		let t5 = Z2;
		res = bsl_r(t4, t5, res);
		live = live & !t4;
	}
	if any(&live) {
		let t6 = ix_on(live, t0);
		let t7 = ld_u64(x0b as *const u8, t6, 24);
		let t8 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
		let t9 = splat(1u32);
		let t10 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] + t9;
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, t10, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
		let t11: R<2> = lo(t8);
		let t12 = t7 + cat_w(t11, Z2);
		x3 = lda_u8(t12, live);
		let t13 = ix_on(live, t0);
		let t14 = ld_u8(x0b.wrapping_add(16u64 as usize) as *const u8, t13, 24);
		let t15: R<2> = R(core::array::from_fn(|r| vceqzq_u32(t14[r])));
		let t16 = splat(92u32);
		let t17 = cne_r(x3, t16);
		let t18 = t15 | t17;
		let t19 = live & t18;
		if any(&t19) {
			let t20 = splat(128u32);
			let t21 = clt_r(x3, t20);
			let mut t22 = Z2;
			let t23 = t19 & t21;
			let t24 = t19 & !t21;
			{
				t22 = bsl_r(t23, t9, t22);
			}
			{
				let t25 = splat(224u32);
				let t26 = clt_r(x3, t25);
				let mut t27 = Z2;
				let t28 = t24 & t26;
				let t29 = t24 & !t26;
				{
					let t30 = splat(2u32);
					t27 = bsl_r(t28, t30, t27);
				}
				{
					let t31 = splat(240u32);
					let t32 = clt_r(x3, t31);
					let mut t33 = Z2;
					let t34 = t29 & t32;
					let t35 = t29 & !t32;
					{
						let t36 = splat(3u32);
						t33 = bsl_r(t34, t36, t33);
					}
					{
						let t37 = splat(4u32);
						t33 = bsl_r(t35, t37, t33);
					}
					t27 = bsl_r(t29, t33, t27);
				}
				t22 = bsl_r(t24, t27, t22);
			}
			x4 = t22;
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(t19, x3, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
			x5 = 1u32;
			let mut t38 = t19;
			loop {
				let t39 = splat(x5);
				let t40 = clt_r(t39, x4);
				let t41 = ix_on(t38, t0);
				let t42 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t41, 24);
				let t43 = clt_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t42);
				let t44 = t40 & t43;
				t38 = t38 & t44;
				if !any(&t38) { break; }
				let t45 = ix_on(t38, t0);
				let t46 = ld_u64(x0b as *const u8, t45, 24);
				let t47 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
				let t48 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] + t9;
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t38, t48, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
				let t49: R<2> = lo(t47);
				let t50 = t46 + cat_w(t49, Z2);
				let t51 = lda_u8(t50, t38);
				let t52: R<2> = R(core::array::from_fn(|r| vshlq_u32(t51[r], vdupq_n_s32((8u32.wrapping_mul(x5) & 31) as i32))));
				let t53 = (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] | t52;
				(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(t38, t53, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
				let t54 = t38 & live;
				let t55 = x5;
				x5 = x5.wrapping_add(1u32);
			}
			res = bsl_r(t19, x4, res);
			live = live & !t19;
		}
		if any(&live) {
			let t56 = ix_on(live, t0);
			let t57 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t56, 24);
			let t58 = cge_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t57);
			let t59 = live & t58;
			if any(&t59) {
				let t60 = iccbc0c3bac0a0114(l, lid0, t59, t16, &mut (*x2));
				res = bsl_r(t59, t60, res);
				live = live & !t59;
			}
			if any(&live) {
				let t61 = ix_on(live, t0);
				let t62 = ld_u64(x0b as *const u8, t61, 24);
				let t63 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
				let t64 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] + t9;
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, t64, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
				let t65: R<2> = lo(t63);
				let t66 = t62 + cat_w(t65, Z2);
				x6 = lda_u8(t66, live);
				let t67 = R([vdupq_n_u32(6), vdupq_n_u32(6)]);
				let t68: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(117u32)), vdupq_n_u32(5), t67[r])));
				let t69: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(114u32)), vdupq_n_u32(4), t68[r])));
				let t70: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(116u32)), vdupq_n_u32(3), t69[r])));
				let t71: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(110u32)), vdupq_n_u32(2), t70[r])));
				let t72: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(92u32)), vdupq_n_u32(1), t71[r])));
				let t73: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(34u32)), Z, t72[r])));
				let t74 = t73;
				't75: {
					let t76: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], Z))));
					if any(&t76) {
						let t77 = splat(34u32);
						let t78 = iccbc0c3bac0a0114(l, lid0, t76, t77, &mut (*x2));
						res = bsl_r(t76, t78, res);
						live = live & !t76;
					}
					let t79: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(1)))));
					if any(&t79) {
						let t80 = iccbc0c3bac0a0114(l, lid0, t79, t16, &mut (*x2));
						res = bsl_r(t79, t80, res);
						live = live & !t79;
					}
					let t81: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(2)))));
					if any(&t81) {
						let t82 = splat(10u32);
						let t83 = iccbc0c3bac0a0114(l, lid0, t81, t82, &mut (*x2));
						res = bsl_r(t81, t83, res);
						live = live & !t81;
					}
					let t84: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(3)))));
					if any(&t84) {
						let t85 = splat(9u32);
						let t86 = iccbc0c3bac0a0114(l, lid0, t84, t85, &mut (*x2));
						res = bsl_r(t84, t86, res);
						live = live & !t84;
					}
					let t87: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(4)))));
					if any(&t87) {
						let t88 = splat(13u32);
						let t89 = iccbc0c3bac0a0114(l, lid0, t87, t88, &mut (*x2));
						res = bsl_r(t87, t89, res);
						live = live & !t87;
					}
					let t90: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(5)))));
					if any(&t90) {
						let t91 = ibaef8ffa532c78a1(l, lid0, t90, x0b, x0i, &mut (*x1));
						x7 = bsl_r(t90, t91, x7);
						let t92 = splat(4294967295u32);
						let t93 = ceq_r(x7, t92);
						let mut t94 = Z2;
						let t95 = t90 & t93;
						let t96 = t90 & !t93;
						{
							t94 = bsl_r(t95, t92, t94);
						}
						if any(&t96) {
							let t97 = iccbc0c3bac0a0114(l, lid0, t96, x7, &mut (*x2));
							t94 = bsl_r(t96, t97, t94);
						}
						res = bsl_r(t90, t94, res);
						live = live & !t90;
					}
					let t98: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(6)))));
					if any(&t98) {
						let t99 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
						let t100 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] - t9;
						(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t98, t100, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
						let t101 = iccbc0c3bac0a0114(l, lid0, t98, t16, &mut (*x2));
						res = bsl_r(t98, t101, res);
						live = live & !t98;
					}
				}
			}
		}
	}
	res
}

/// `chains_place_inner`.
pub(super) unsafe fn i06f249ee16a96680(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: *const u8 = core::ptr::null();
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let [mut x13, mut x14, mut x15, mut x18] = [Z2; 4];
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
		let t11 = iad38485758c57298(l, lid0, live, arg0, arg2);
		x12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(16u32).wrapping_add(1200u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(16u32))));
		let t12 = ix_on(live, x13);
		x14 = ld_u32(x12 as *const u8, t12, 1);
		let t13 = splat(4u32);
		let t14 = x13 + t13;
		let t15 = ix_on(live, t14);
		x15 = ld_u32(x12 as *const u8, t15, 1);
		x16 = (x12.wrapping_add(488usize) as *const u32).read_unaligned();
		x17 = 0u32;
		let mut t16 = live;
		loop {
			let t17 = splat(x17);
			let t18 = clt_r(t17, x15);
			t16 = t16 & t18;
			if !any(&t16) { break; }
			let t19 = splat(x17);
			let t20 = x14 + t19;
			let t21 = t13 * t20;
			let t22 = splat(x16);
			let t23 = t22 + t21;
			let t24 = ix_on(t16, t23);
			let t25 = ld_u32(x12 as *const u8, t24, 1);
			x18 = ic59c50cb90d28871(l, lid0, t16, t11.as_ptr(), x12, x10, x17, t25);
			let t26 = Z2;
			let t27 = cne_r(x18, t26);
			let t28 = t16 & t27;
			if any(&t28) {
				let t29 = splat(12u32);
				let t30 = x13 + t29;
				let t31 = words2(t30);
				stj_u32(t28, x18, |j| (x12 as *mut u8).add(t31[j] as usize * 1));
				live = live & !t28;
			}
			let t32 = t16 & live;
			let t33 = x17;
			x17 = x17.wrapping_add(1u32);
			t16 = t16 & live;
		}
	}
}

/// `ukl_tg_barrier`.
#[inline]
pub(super) unsafe fn i07563fa947a53de0(l: &Launch, lid0: u32, k: R<2>) {
	let mut live = k;
	if !any(&live) { return; }
}

/// `atoms_word`.
#[inline]
pub(super) unsafe fn i0770a6795668aa05(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (a0.wrapping_add((a1.wrapping_add(x1) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `ukl_sg_sum_native`.
#[inline]
pub(super) unsafe fn i07894f43a3499c32(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = bits(&live);
	let t1 = words2(x0);
	let mut t2: u32 = 0;
	for j in 0..8 { if (t0 >> j) & 1 != 0 { let (r, x) = (t2, t1[j] as u32); t2 = r.wrapping_add(x); } }
	res = t2 as u32;
	return res;
}

/// `probe_cmp`.
pub(super) unsafe fn i07964ecab8a3f0e8(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>, x3: R<2>) -> R<2> {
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
		x5 = ic01afdb743c16e98(l, lid0, t0, x1, x2, t3);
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

/// `consolidate_seal_inner`.
pub(super) unsafe fn i07b6887859aa7417(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: *const u8 = core::ptr::null();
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
		let t11 = i967e50dd4d3dab34(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = i8011cc25480912c7(l, lid0, live, t12, (t11.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let mut t14: bool = 1i32 != 0;
		if t14 {
			t14 = ((t11.as_ptr().wrapping_add(8usize) as *const *const u8).read_unaligned().wrapping_add(340usize) as *const u32).read_unaligned() != 0u32;
		}
		if t14 {
			i6e6ec539398cf4ef(l, lid0, live, t13.as_ptr(), 5u32);
		}
		let t15 = i736016fbe3cc6873(l, lid0, live, t13.as_ptr());
		if !(t15) {
			i4e17779b8e3251a5(l, lid0, live, t11.as_ptr(), x13);
		}
		let t16 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		i3932f4846cef01c9(l, lid0, live, t11.as_ptr(), t13.as_ptr(), x13, t16);
		let t17 = i736016fbe3cc6873(l, lid0, live, t13.as_ptr());
		if !(t17) {
			(arg5.wrapping_add(93u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x13.wrapping_add(320usize) as *const u64).read_unaligned() as u32);
		}
		let t18 = i736016fbe3cc6873(l, lid0, live, t13.as_ptr());
		if t18 {
			(arg5.wrapping_add(90u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(2147483648u32 | ((t13.as_ptr() as *const *const u8).read_unaligned().wrapping_add(8usize) as *const u32).read_unaligned());
		}
	}
}

