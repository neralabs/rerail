//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wv_level`.
pub(super) unsafe fn i2e34b0699ca6ec09(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: u32) -> R<4> {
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
	let t6 = ic4722b9aa74024dd(l, lid0, live, t5, x6);
	let t7 = splat(24u32);
	let t8 = t6 + t7;
	let t9 = ix_on(live, t8);
	x7 = ld_u32(x1 as *const u8, t9, 1);
	let t10 = splat64(x2 as usize as u64);
	let t11 = ic62722e6e7455203(l, lid0, live, arg0, x1, t10, x4, t1, x3);
	x9 = splat64(0i64 as u64);
	x10 = 0u32;
	let mut t12 = live;
	let mut t13 = Z2;
	loop {
		let t14 = splat(x10);
		let t15 = clt_r(t14, x7);
		t12 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t12[r], t13[r]), t15[r])));
		if !any(&t12) { break; }
		let mut t16 = Z2;
		let t17: R<2>;
		let t18 = bits(&t12);
		if t18.count_ones() <= 2 {
			let t19 = words2(x6);
			let mut t20 = [0u32; 8];
			let mut t21 = t18;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = i8b4ab68150035ed2(l, lid0, splat(u32::MAX), x1, t19[j], x10);
				t20[j] = t22;
			}
			t17 = regs2(t20);
		} else {
			let t23 = splat64(x1 as usize as u64);
			let t24 = splat(x10);
			t17 = iff65a2ae1240dfca(l, lid0, t12, t23, x6, t24);
		}
		x11 = t17;
		let t25: R<2>;
		let t26 = bits(&t12);
		if t26.count_ones() <= 2 {
			let t27 = words2(x11);
			let mut t28 = [0u32; 8];
			let mut t29 = t26;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = if0a5a4c89b79c623(l, lid0, splat(u32::MAX), x1, t27[j]);
				t28[j] = t30;
			}
			t25 = regs2(t28);
		} else {
			let t31 = splat64(x1 as usize as u64);
			t25 = i57573a10148c7564(l, lid0, t12, t31, x11);
		}
		let t32: R<2>;
		let t33 = bits(&t12);
		if t33.count_ones() <= 2 {
			let t34 = words2(t25);
			let mut t35 = [0u32; 8];
			let mut t36 = t33;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				let t37 = i3abc32d4dd4c7f9e(l, lid0, splat(u32::MAX), t34[j]);
				t35[j] = if t37 { u32::MAX } else { 0 };
			}
			t32 = regs2(t35);
		} else {
			t32 = i9bf1d2051ef4eca5(l, lid0, t12, t25);
		}
		let t38 = t12 & t32;
		if any(&t38) {
			t13 = t13 | t38;
		}
		let t39: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t12[r], live[r]), t13[r]), t16[r])));
		if any(&t39) {
			let t40: R<2>;
			let t41 = bits(&t39);
			if t41.count_ones() <= 2 {
				let t42 = words2(x11);
				let mut t43 = [0u32; 8];
				let mut t44 = t41;
				while t44 != 0 {
					let j = t44.trailing_zeros() as usize;
					t44 &= t44 - 1;
					let t45 = ia8c1ceacce0f0c69(l, lid0, splat(u32::MAX), x1, t42[j]);
					t43[j] = t45;
				}
				t40 = regs2(t43);
			} else {
				let t46 = splat64(x1 as usize as u64);
				t40 = ic0feac778f5355a9(l, lid0, t39, t46, x11);
			}
			let t47 = splat(4294967295u32);
			let t48 = ceq_r(t40, t47);
			let t49 = t39 & !t48;
			let mut t50: R<2> = t48;
			if any(&t49) {
				let t51: R<2>;
				let t52 = bits(&t49);
				if t52.count_ones() <= 2 {
					let t53 = words2(x11);
					let mut t54 = [0u32; 8];
					let mut t55 = t52;
					while t55 != 0 {
						let j = t55.trailing_zeros() as usize;
						t55 &= t55 - 1;
						let t56 = ifb066e14d7cc12e7(l, lid0, splat(u32::MAX), x1, t53[j]);
						t54[j] = t56;
					}
					t51 = regs2(t54);
				} else {
					let t57 = splat64(x1 as usize as u64);
					t51 = i64766a7a4af7cd88(l, lid0, t49, t57, x11);
				}
				let t58 = splat(255u32);
				let t59 = cne_r(t51, t58);
				t50 = bsl_r(t49, t59, t50);
			}
			let t60 = t39 & !t50;
			let mut t61: R<2> = t50;
			if any(&t60) {
				let t62: R<2>;
				let t63 = bits(&t60);
				if t63.count_ones() <= 2 {
					let t64 = words2(x11);
					let mut t65 = [0u32; 8];
					let mut t66 = t63;
					while t66 != 0 {
						let j = t66.trailing_zeros() as usize;
						t66 &= t66 - 1;
						let t67 = if0a5a4c89b79c623(l, lid0, splat(u32::MAX), x1, t64[j]);
						t65[j] = t67;
					}
					t62 = regs2(t65);
				} else {
					let t68 = splat64(x1 as usize as u64);
					t62 = i57573a10148c7564(l, lid0, t60, t68, x11);
				}
				let t69 = splat(7u32);
				let t70 = ceq_r(t62, t69);
				t61 = bsl_r(t60, t70, t61);
			}
			let t71 = t39 & t61;
			if any(&t71) {
				t16 = t16 | t71;
			}
			let t72: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t39[r], live[r]), t13[r]), t16[r])));
			if any(&t72) {
				let t73: R<2>;
				let t74 = bits(&t72);
				if t74.count_ones() <= 2 {
					let t75 = words2(x11);
					let mut t76 = [0u32; 8];
					let mut t77 = t74;
					while t77 != 0 {
						let j = t77.trailing_zeros() as usize;
						t77 &= t77 - 1;
						let t78 = i363b06b5ed58c25c(l, lid0, splat(u32::MAX), x1, t75[j]);
						t76[j] = t78;
					}
					t73 = regs2(t76);
				} else {
					let t79 = splat64(x1 as usize as u64);
					t73 = id903ea0259d66032(l, lid0, t72, t79, x11);
				}
				let t80: R<2>;
				let t81 = bits(&t72);
				if t81.count_ones() <= 2 {
					let t82 = words2(t73);
					let mut t83 = [0u32; 8];
					let mut t84 = t81;
					while t84 != 0 {
						let j = t84.trailing_zeros() as usize;
						t84 &= t84 - 1;
						let t85 = i2b9699e1792e407b(l, lid0, splat(u32::MAX), x2, t82[j]);
						t83[j] = vgetq_lane_u32::<0>(t85[0]);
					}
					t80 = regs2(t83);
				} else {
					let t86 = splat64(x2 as usize as u64);
					t80 = i1a46d011370c78c3(l, lid0, t72, t86, t73);
				}
				x12 = t80;
				let t87 = ceq_r(x12, t47);
				let t88 = t72 & !t87;
				let mut t89: R<2> = t87;
				if any(&t88) {
					let t90: R<2>;
					let t91 = bits(&t88);
					if t91.count_ones() <= 2 {
						let t92 = words2(x12);
						let mut t93 = [0u32; 8];
						let mut t94 = t91;
						while t94 != 0 {
							let j = t94.trailing_zeros() as usize;
							t94 &= t94 - 1;
							let t95 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x2, t92[j], 4u32);
							t93[j] = t95;
						}
						t90 = regs2(t93);
					} else {
						let t96 = splat64(x2 as usize as u64);
						t90 = iac98e9ce7091c25a(l, lid0, t88, t96, x12, 4u32);
					}
					let t97 = ceq_r(t90, t47);
					t89 = bsl_r(t88, t97, t89);
				}
				let t98 = t72 & !t89;
				let mut t99: R<2> = t89;
				if any(&t98) {
					let t100: R<2>;
					let t101 = bits(&t98);
					if t101.count_ones() <= 2 {
						let t102 = words2(x12);
						let mut t103 = [0u32; 8];
						let mut t104 = t101;
						while t104 != 0 {
							let j = t104.trailing_zeros() as usize;
							t104 &= t104 - 1;
							let t105 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x2, t102[j], 4u32);
							t103[j] = t105;
						}
						t100 = regs2(t103);
					} else {
						let t106 = splat64(x2 as usize as u64);
						t100 = iac98e9ce7091c25a(l, lid0, t98, t106, x12, 4u32);
					}
					let t107: R<2>;
					let t108 = bits(&t98);
					if t108.count_ones() <= 2 {
						let t109 = words2(t100);
						let mut t110 = [0u32; 8];
						let mut t111 = t108;
						while t111 != 0 {
							let j = t111.trailing_zeros() as usize;
							t111 &= t111 - 1;
							let t112 = icc4d9245d95b658a(l, lid0, splat(u32::MAX), x2, t109[j]);
							t110[j] = if t112 { u32::MAX } else { 0 };
						}
						t107 = regs2(t110);
					} else {
						let t113 = splat64(x2 as usize as u64);
						t107 = i8012ae76150c141c(l, lid0, t98, t113, t100);
					}
					let t114 = !t107;
					t99 = bsl_r(t98, t114, t99);
				}
				let t115 = t72 & t99;
				if any(&t115) {
					t16 = t16 | t115;
				}
				let t116: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t72[r], live[r]), t13[r]), t16[r])));
				if any(&t116) {
					let t117: R<2>;
					let t118 = bits(&t116);
					if t118.count_ones() <= 2 {
						let t119 = words2(x11);
						let mut t120 = [0u32; 8];
						let mut t121 = t118;
						while t121 != 0 {
							let j = t121.trailing_zeros() as usize;
							t121 &= t121 - 1;
							let t122 = ia8c1ceacce0f0c69(l, lid0, splat(u32::MAX), x1, t119[j]);
							t120[j] = t122;
						}
						t117 = regs2(t120);
					} else {
						let t123 = splat64(x1 as usize as u64);
						t117 = ic0feac778f5355a9(l, lid0, t116, t123, x11);
					}
					let t124 = splat(4u32);
					let t125 = t124 + t117;
					let t126: R<2>;
					let t127 = bits(&t116);
					if t127.count_ones() <= 2 {
						let t128 = words2(t125);
						let mut t129 = [0u32; 8];
						let mut t130 = t127;
						while t130 != 0 {
							let j = t130.trailing_zeros() as usize;
							t130 &= t130 - 1;
							let t131 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x4, x5.wrapping_add(j as u32), t128[j]);
							t129[j] = t131;
						}
						t126 = regs2(t129);
					} else {
						let t132 = splat64(x4 as usize as u64);
						t126 = i3440cf059c1b5924(l, lid0, t116, t132, t1, t125);
					}
					let t133 = ix_on(t116, t126);
					x13 = ld_u32(x4 as *const u8, t133, 1);
					let t134: R<2>;
					let t135 = bits(&t116);
					if t135.count_ones() <= 2 {
						let t136 = words2(x11);
						let mut t137 = [0u32; 8];
						let mut t138 = t135;
						while t138 != 0 {
							let j = t138.trailing_zeros() as usize;
							t138 &= t138 - 1;
							let t139 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), x1, t136[j]);
							t137[j] = t139;
						}
						t134 = regs2(t137);
					} else {
						let t140 = splat64(x1 as usize as u64);
						t134 = i781c451ddbdf025e(l, lid0, t116, t140, x11);
					}
					let t141 = splat(2u32);
					let t142 = ceq_r(t134, t141);
					let mut t143 = Z2;
					let t144 = t116 & t142;
					let t145 = t116 & !t142;
					if any(&t144) {
						let t146: R<2>;
						let t147 = bits(&t144);
						if t147.count_ones() <= 2 {
							let t148 = words2(x12);
							let mut t149 = [0u32; 8];
							let mut t150 = t147;
							while t150 != 0 {
								let j = t150.trailing_zeros() as usize;
								t150 &= t150 - 1;
								let t151 = i32782b651db07a7e(l, lid0, splat(u32::MAX), x2, x3, t148[j]);
								t149[j] = t151;
							}
							t146 = regs2(t149);
						} else {
							let t152 = splat64(x2 as usize as u64);
							t146 = ic7bc473933786b7b(l, lid0, t144, t152, x3, x12);
						}
						t143 = bsl_r(t144, t146, t143);
					}
					{
						t143 = bsl_r(t145, t47, t143);
					}
					x14 = t143;
					let t153 = ceq_r(x14, t47);
					let t154 = splat(2147483648u32);
					let t155 = x13 & t154;
					let t156 = cne_r(t155, t2);
					let t157 = t153 & t156;
					let t158 = t116 & t157;
					let mut t159: R<2> = t157;
					if any(&t158) {
						let t160: R<2>;
						let t161 = bits(&t158);
						if t161.count_ones() <= 2 {
							let t162 = words2(x12);
							let mut t163 = [0u32; 8];
							let mut t164 = t161;
							while t164 != 0 {
								let j = t164.trailing_zeros() as usize;
								t164 &= t164 - 1;
								let t165 = i71722801c4105559(l, lid0, splat(u32::MAX), x2, x3, t162[j]);
								t163[j] = t165;
							}
							t160 = regs2(t163);
						} else {
							let t166 = splat64(x2 as usize as u64);
							t160 = ia557c74d307fb81d(l, lid0, t158, t166, x3, x12);
						}
						let t167 = cne_r(t160, t47);
						t159 = bsl_r(t158, t167, t159);
					}
					let t168 = t116 & t159;
					if any(&t168) {
						let t169: R<2>;
						let t170 = bits(&t168);
						if t170.count_ones() <= 2 {
							let t171 = words2(x12);
							let mut t172 = [0u32; 8];
							let mut t173 = t170;
							while t173 != 0 {
								let j = t173.trailing_zeros() as usize;
								t173 &= t173 - 1;
								let t174 = i71722801c4105559(l, lid0, splat(u32::MAX), x2, x3, t171[j]);
								t172[j] = t174;
							}
							t169 = regs2(t172);
						} else {
							let t175 = splat64(x2 as usize as u64);
							t169 = ia557c74d307fb81d(l, lid0, t168, t175, x3, x12);
						}
						let t176: R<2>;
						let t177 = bits(&t168);
						if t177.count_ones() <= 2 {
							let t178 = words2(x12);
							let mut t179 = [0u32; 8];
							let mut t180 = t177;
							while t180 != 0 {
								let j = t180.trailing_zeros() as usize;
								t180 &= t180 - 1;
								let t181 = i71722801c4105559(l, lid0, splat(u32::MAX), x2, x3, t178[j]);
								t179[j] = t181;
							}
							t176 = regs2(t179);
						} else {
							let t182 = splat64(x2 as usize as u64);
							t176 = ia557c74d307fb81d(l, lid0, t168, t182, x3, x12);
						}
						let t183: R<4>;
						let t184 = bits(&t168);
						if t184.count_ones() <= 2 {
							let t185 = words2(t176);
							let mut t186 = [0u32; 16];
							let mut t187 = t184;
							while t187 != 0 {
								let j = t187.trailing_zeros() as usize;
								t187 &= t187 - 1;
								let t188 = iec06a9e3618a3b3a(l, lid0, splat(u32::MAX), arg0, x3, t185[j]);
								let t189: u64 = t188 as usize as u64;
								t186[j] = t189 as u32;
								t186[8 + j] = (t189 >> 32) as u32;
							}
							t183 = regs4(t186);
						} else {
							let t190 = splat64(arg0 as usize as u64);
							t183 = iff24b5ab0e9fa887(l, lid0, t168, t190, x3, t176);
						}
						let t191: R<2>;
						let t192 = bits(&t168);
						if t192.count_ones() <= 2 {
							let t193 = words4(t183);
							let mut t194 = [0u32; 8];
							let mut t195 = t192;
							while t195 != 0 {
								let j = t195.trailing_zeros() as usize;
								t195 &= t195 - 1;
								let t196 = i41f7a573c6422e95(l, lid0, splat(u32::MAX), ((t193[8 + j] as u64) << 32 | t193[j] as u64) as usize as *const u8);
								t194[j] = t196;
							}
							t191 = regs2(t194);
						} else {
							t191 = i61236e0dd72aa90f(l, lid0, t168, t183);
						}
						let t197 = splat(1u32);
						let t198 = t191 - t197;
						let t199: R<4>;
						let t200 = bits(&t168);
						if t200.count_ones() <= 2 {
							let t201 = words2(t169);
							let t202 = words2(x13);
							let t203 = words2(t198);
							let mut t204 = [0u32; 16];
							let mut t205 = t200;
							while t205 != 0 {
								let j = t205.trailing_zeros() as usize;
								t205 &= t205 - 1;
								let t206 = i7e4fbc0894b0a7a0(l, lid0, splat(u32::MAX), arg0, x3, t201[j], t202[j], t203[j]);
								let t207: u64 = t206 as u64;
								t204[j] = t207 as u32;
								t204[8 + j] = (t207 >> 32) as u32;
							}
							t199 = regs4(t204);
						} else {
							let t208 = splat64(arg0 as usize as u64);
							t199 = i831563435a69735f(l, lid0, t168, t208, x3, t169, x13, t198);
						}
						x15 = bsl_w(t168, t199, x15);
					}
					let t209 = t116 & !t159;
					if any(&t209) {
						let t210 = cne_r(x14, t47);
						let t211 = t209 & t210;
						if any(&t211) {
							let t212: R<4>;
							let t213 = bits(&t211);
							if t213.count_ones() <= 2 {
								let t214 = words2(x14);
								let mut t215 = [0u32; 16];
								let mut t216 = t213;
								while t216 != 0 {
									let j = t216.trailing_zeros() as usize;
									t216 &= t216 - 1;
									let t217 = iec06a9e3618a3b3a(l, lid0, splat(u32::MAX), arg0, x3, t214[j]);
									let t218: u64 = t217 as usize as u64;
									t215[j] = t218 as u32;
									t215[8 + j] = (t218 >> 32) as u32;
								}
								t212 = regs4(t215);
							} else {
								let t219 = splat64(arg0 as usize as u64);
								t212 = iff24b5ab0e9fa887(l, lid0, t211, t219, x3, x14);
							}
							x16 = t212;
							let t220 = addrs_w(x16, t211);
							let t221: R<2>;
							let t222 = bits(&t211);
							if t222.count_ones() <= 2 {
								let t223 = words4(x16);
								let mut t224 = [0u32; 8];
								let mut t225 = t222;
								while t225 != 0 {
									let j = t225.trailing_zeros() as usize;
									t225 &= t225 - 1;
									let t226 = i41f7a573c6422e95(l, lid0, splat(u32::MAX), ((t223[8 + j] as u64) << 32 | t223[j] as u64) as usize as *const u8);
									t224[j] = t226;
								}
								t221 = regs2(t224);
							} else {
								t221 = i61236e0dd72aa90f(l, lid0, t211, x16);
							}
							let t227 = splat(1u32);
							let t228 = t221 - t227;
							let t229: R<4>;
							let t230 = bits(&t211);
							if t230.count_ones() <= 2 {
								let t231 = words4(x16);
								let t232 = words2(x13);
								let t233 = words2(t228);
								let mut t234 = [0u32; 16];
								let mut t235 = t230;
								while t235 != 0 {
									let j = t235.trailing_zeros() as usize;
									t235 &= t235 - 1;
									let t236 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t231[8 + j] as u64) << 32 | t231[j] as u64) as usize as *const u8, t232[j], t233[j]);
									let t237: u64 = t236 as u64;
									t234[j] = t237 as u32;
									t234[8 + j] = (t237 >> 32) as u32;
								}
								t229 = regs4(t234);
							} else {
								t229 = i1c5ec8f209decd30(l, lid0, t211, x16, x13, t228);
							}
							x15 = bsl_w(t211, t229, x15);
						}
						let t238 = t209 & !t210;
						if any(&t238) {
							let t239: R<2>;
							let t240 = bits(&t238);
							if t240.count_ones() <= 2 {
								let t241 = words2(x11);
								let mut t242 = [0u32; 8];
								let mut t243 = t240;
								while t243 != 0 {
									let j = t243.trailing_zeros() as usize;
									t243 &= t243 - 1;
									let t244 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), x1, t241[j]);
									t242[j] = t244;
								}
								t239 = regs2(t242);
							} else {
								let t245 = splat64(x1 as usize as u64);
								t239 = i781c451ddbdf025e(l, lid0, t238, t245, x11);
							}
							let t246: R<2>;
							let t247 = bits(&t238);
							if t247.count_ones() <= 2 {
								let mut t248 = [0u32; 8];
								let mut t249 = t247;
								while t249 != 0 {
									let j = t249.trailing_zeros() as usize;
									t249 &= t249 - 1;
									let t250 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x4, x5.wrapping_add(j as u32), 2u32);
									t248[j] = t250;
								}
								t246 = regs2(t248);
							} else {
								let t251 = splat64(x4 as usize as u64);
								t246 = i3440cf059c1b5924(l, lid0, t238, t251, t1, t141);
							}
							let t252 = ix_on(t238, t246);
							let t253 = ld_u32(x4 as *const u8, t252, 1);
							let t254: R<2>;
							let t255 = bits(&t238);
							if t255.count_ones() <= 2 {
								let t256 = words2(x12);
								let t257 = words2(t239);
								let t258 = words2(t253);
								let mut t259 = [0u32; 8];
								let mut t260 = t255;
								while t260 != 0 {
									let j = t260.trailing_zeros() as usize;
									t260 &= t260 - 1;
									let t261: *const u8 = ((t11.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(120));
									let t262 = i93b0ad20c28ad0e4(l, lid0, splat(u32::MAX), t261, t256[j], t257[j], t258[j] as i32);
									t259[j] = t262;
								}
								t254 = regs2(t259);
							} else {
								t254 = i8f09894f348f5fe2(l, lid0, t238, t11.as_ptr() as *const u8, 0u32, x12, t239, t253);
							}
							let t263: R<2>;
							let t264 = bits(&t238);
							if t264.count_ones() <= 2 {
								let t265 = words2(x12);
								let mut t266 = [0u32; 8];
								let mut t267 = t264;
								while t267 != 0 {
									let j = t267.trailing_zeros() as usize;
									t267 &= t267 - 1;
									let t268 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x2, t265[j], 1u32);
									t266[j] = t268;
								}
								t263 = regs2(t266);
							} else {
								let t269 = splat64(x2 as usize as u64);
								t263 = iac98e9ce7091c25a(l, lid0, t238, t269, x12, 1u32);
							}
							let t270 = splat(1u32);
							let t271 = t263 - t270;
							let t272 = splat64(arg0 as usize as u64);
							let t273 = ib22974c45b223b2c(l, lid0, t238, t272, t254, x13, t271);
							x15 = bsl_w(t238, t273, x15);
						}
					}
					let t274 = lt64s(x9, x15);
					let t275 = t116 & t274;
					{
						x9 = bsl_w(t275, x15, x9);
					}
				}
			}
		}
		let t276: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t12[r], live[r]), t13[r])));
		let t277 = x10;
		x10 = x10.wrapping_add(1u32);
	}
	res = x9 + splat64(1i64 as u64);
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

/// `merge_open_inner`.
pub(super) unsafe fn i2e92bb932e896d53(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let t15 = idd32b09375fe1f49(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 0i32 != 0);
	let t16 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = i8011cc25480912c7(l, lid0, splat(u32::MAX), t16, (t15.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	ia8da2ca4a706dc2d(l, lid0, t17.as_ptr(), x9, x10, arg8);
	let t18 = iota(x9);
	let t19 = Z2;
	let t20 = cne_r(t18, t19);
	let t21 = !t20;
	let mut t22: R<2> = t20;
	if any(&t21) {
		let t23: R<2>;
		let t24 = bits(&t21);
		if t24.count_ones() <= 2 {
			let mut t25 = [0u32; 8];
			let mut t26 = t24;
			while t26 != 0 {
				let j = t26.trailing_zeros() as usize;
				t26 &= t26 - 1;
				let t27 = i736016fbe3cc6873(l, lid0, splat(u32::MAX), t17.as_ptr());
				t25[j] = if t27 { u32::MAX } else { 0 };
			}
			t23 = regs2(t25);
		} else {
			let t28 = i736016fbe3cc6873(l, lid0, t21, t17.as_ptr());
			t23 = splat(if t28 { u32::MAX } else { 0 });
		}
		t22 = bsl_r(t21, t23, t22);
	}
	{
		live = live & !t22;
	}
	if any(&live) {
		let t29 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t30 = i414dac7ff152dbf2(l, lid0, live, (t15.as_ptr().wrapping_add(24usize) as *const *const u8).read_unaligned(), t29, (arg2.wrapping_add(16usize) as *const u32).read_unaligned(), x17.wrapping_add(432usize));
		if !(t30) {
			iac92274433ecaf80(l, lid0, live, t17.as_ptr(), 6u32);
			return;
		}
		let t31 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t32 = i5530df9743aa1ba0(l, lid0, live, t17.as_ptr());
		let t33 = i7f6576c8cc8f6078(l, lid0, live, t31, t15.as_ptr(), t32);
		i17ae5b67f67d7b6e(l, lid0, live, t15.as_ptr(), t17.as_ptr(), x17, t33.as_ptr(), 2u32, arg5);
		let t34 = ia64281cdbdba3f28(l, lid0, live, arg5);
		if !(t34) {
			let t35 = ib06c396f4e9470e4(l, lid0, live, t15.as_ptr(), x17);
			iedc95c3f66dd6381(l, lid0, live, x17, t35.as_ptr(), arg5);
		}
		let t36 = ia64281cdbdba3f28(l, lid0, live, arg5);
		if !(t36) {
			let t37 = ib06c396f4e9470e4(l, lid0, live, t15.as_ptr(), x17);
			i68316b089353d6af(l, lid0, live, t15.as_ptr(), x17, t37.as_ptr(), arg5);
		}
	}
}

/// `ch_has_var`.
pub(super) unsafe fn i2e9e1a21b568a077(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: R<4>, x3: R<4>, x4: R<2>, x5: R<4>) -> R<2> {
	let mut x6: u32 = 0;
	let mut x7 = Z2;
	let mut x8 = Z4;
	let mut live = k;
	let mut res = Z2;
	x6 = 0u32;
	let t0 = i13051206617fb895(l, lid0, live, x0, x4);
	let t1 = i01879d3765351561(l, lid0, live, x0, x4);
	x7 = icfb3d2082cf714c9(l, lid0, live, x0, x2, x3, t0, t1);
	let mut t2 = live;
	loop {
		let t3 = splat(x6);
		let t4 = clt_r(t3, x7);
		t2 = t2 & t4;
		if !any(&t2) { break; }
		let t5 = splat(x6);
		let t6 = ic98e7ffd3d19992c(l, lid0, t2, x0, x1, x2, x3, x4, t5, &mut x8);
		let t7 = splat(1u32);
		let t8 = ceq_r(t6, t7);
		let t9 = eq64(x8, x5);
		let t10 = t8 & t9;
		let t11 = t2 & t10;
		{
			let t12 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t11, t12, res);
			live = live & !t11;
		}
		let t13 = t2 & live;
		let t14 = x6;
		x6 = x6.wrapping_add(1u32);
		t2 = t2 & live;
	}
	if any(&live) {
		let t15 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t15, res);
		live = live & !live;
	}
	res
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

/// `wv_xwalk`.
pub(super) unsafe fn i2ee4ce48ff0f1fda(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: bool, x3: R<4>, x4: R<2>) -> R<2> {
	let mut x14 = [[0u8; 208]; 8];
	let mut x28 = [[0u8; 208]; 8];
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
					let t71 = id18cbc8b10bca68f(l, lid0, t69, x0b, x0i, x1, x8, x2, x3, x4, t6);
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
					let t149 = ibc60ef74573db12e(l, lid0, t95, x0b, x0i, x1, x5, x7);
					let t150 = words2(t95);
					for j in 0..8 { if t150[j] != 0 { core::ptr::copy(((t149.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x14.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
					i574993317f645317(l, lid0, t95, x0b, x0i, x14.as_mut_ptr() as *const u8, 0u32, x1, x5, x12);
					x15 = i57f635dfcafdb72d(l, lid0, t95, x14.as_mut_ptr() as *const u8, 0u32);
					let mut t151 = t95;
					loop {
						let t152 = cne_r(x15, t7);
						t151 = t151 & t152;
						if !any(&t151) { break; }
						let mut t153 = Z2;
						let t154 = t151 & x9;
						let mut t155: R<2> = x9;
						if any(&t154) {
							let t156 = cge_r(x15, x11);
							let t157 = t154 & !t156;
							let mut t158: R<2> = t156;
							if any(&t157) {
								let t159 = ix_on(t157, t0);
								let t160 = ld_u64(x0b as *const u8, t159, 120);
								let t161 = ifb4fe82a4a368ba3(l, lid0, t157, t160, x10, x15);
								let t162 = !t161;
								t158 = bsl_r(t157, t162, t158);
							}
							t155 = bsl_r(t154, t158, t155);
						}
						let t163 = t151 & t155;
						if any(&t163) {
							t153 = t153 | t163;
						}
						let t164: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t151[r], live[r]), t153[r])));
						if any(&t164) {
							let t165 = i9ef6478cf20e9c38(l, lid0, t164, x0b, x0i, x1, x5, x7, x15);
							let t166 = !t165;
							let t167 = t164 & t166;
							if any(&t167) {
								t153 = t153 | t167;
							}
							let t168: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t164[r], live[r]), t153[r])));
							if any(&t168) {
								let t169 = cne_r(x12, t7);
								let t170 = t168 & t169;
								let mut t171: R<2> = t169;
								if any(&t170) {
									let t172 = ix_on(t170, t0);
									let t173 = ld_u64(x0b as *const u8, t172, 120);
									let t174 = ix_on(t170, t0);
									let t175 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t174, 120);
									let t176 = i6e17878b31cc4215(l, lid0, t170, t173, t175, x0b.wrapping_add(40u64 as usize), x0i, x5, x12, x7, x15, x13);
									let t177 = !t176;
									t171 = bsl_r(t170, t177, t171);
								}
								let t178 = t168 & t171;
								if any(&t178) {
									t153 = t153 | t178;
								}
								let t179: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t168[r], live[r]), t153[r])));
								if any(&t179) {
									let t180: R<2>;
									let t181 = bits(&t179);
									if t181.count_ones() <= 2 {
										let t182 = words2(x1);
										let t183 = words2(x15);
										let t184 = words4(x3);
										let t185 = words2(x4);
										let t186 = words2(x6);
										let mut t187 = [0u32; 8];
										let mut t188 = t181;
										while t188 != 0 {
											let j = t188.trailing_zeros() as usize;
											t188 &= t188 - 1;
											let t189 = ibb76d9f04fa9ab38(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t182[j], t183[j], 1i32, ((t184[8 + j] as u64) << 32 | t184[j] as u64) as usize as *const u8, t185[j], t186[j]);
											t187[j] = t189;
										}
										t180 = regs2(t187);
									} else {
										let t190 = splat(1i32 as u32);
										t180 = iaca6dcb7086c6fe6(l, lid0, t179, x0b, x0i, x1, x15, t190, x3, x4, x6);
									}
									x6 = bsl_r(t179, t180, x6);
									if x2 {
										res = bsl_r(t179, x6, res);
										live = live & !t179;
									}
								}
							}
						}
						let t191 = t151 & live;
						let t192 = i57f635dfcafdb72d(l, lid0, t191, x14.as_mut_ptr() as *const u8, 0u32);
						x15 = bsl_r(t191, t192, x15);
						t151 = t151 & live;
					}
					let t193 = t95 & live;
					if any(&t193) {
						let t194 = cne_r(x12, t7);
						let mut t195 = Z2;
						let t196 = t193 & t194;
						let t197 = t193 & !t194;
						if any(&t196) {
							let t198 = id18cbc8b10bca68f(l, lid0, t196, x0b, x0i, x1, x12, x2, x3, x4, x6);
							t195 = bsl_r(t196, t198, t195);
						}
						{
							t195 = bsl_r(t197, x6, t195);
						}
						res = bsl_r(t193, t195, res);
						live = live & !t193;
					}
				}
			}
		}
		if any(&live) {
			let t199 = ix_on(live, t0);
			let t200 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t199, 120);
			let t201: R<2>;
			let t202 = bits(&live);
			if t202.count_ones() <= 2 {
				let t203 = words4(t200);
				let t204 = words2(x5);
				let mut t205 = [0u32; 8];
				let mut t206 = t202;
				while t206 != 0 {
					let j = t206.trailing_zeros() as usize;
					t206 &= t206 - 1;
					let t207: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
					let t208 = i32782b651db07a7e(l, lid0, splat(u32::MAX), ((t203[8 + j] as u64) << 32 | t203[j] as u64) as usize as *const u8, t207, t204[j]);
					t205[j] = t208;
				}
				t201 = regs2(t205);
			} else {
				t201 = i9dc78484e9b0ed48(l, lid0, live, t200, x0b.wrapping_add(40u64 as usize), x0i, x5);
			}
			x16 = t201;
			let t209 = cne_r(x16, t7);
			let t210 = live & t209;
			if any(&t210) {
				let t211: R<2>;
				let t212 = bits(&t210);
				if t212.count_ones() <= 2 {
					let t213 = words2(x16);
					let mut t214 = [0u32; 8];
					let mut t215 = t212;
					while t215 != 0 {
						let j = t215.trailing_zeros() as usize;
						t215 &= t215 - 1;
						let t216: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
						let t217 = i96e579cacd6ed857(l, lid0, splat(u32::MAX), t216, t213[j]);
						t214[j] = t217;
					}
					t211 = regs2(t214);
				} else {
					t211 = ib02e2bdb232ec22f(l, lid0, t210, x0b.wrapping_add(40u64 as usize), x0i, x16);
				}
				x17 = t211;
				let t218: R<2>;
				let t219 = bits(&t210);
				if t219.count_ones() <= 2 {
					let t220 = words2(x16);
					let mut t221 = [0u32; 8];
					let mut t222 = t219;
					while t222 != 0 {
						let j = t222.trailing_zeros() as usize;
						t222 &= t222 - 1;
						let t223: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
						let t224 = i37f9ef6056d9171c(l, lid0, splat(u32::MAX), t223, t220[j]);
						t221[j] = t224;
					}
					t218 = regs2(t221);
				} else {
					t218 = i4a9041f1e6132c11(l, lid0, t210, x0b.wrapping_add(40u64 as usize), x0i, x16);
				}
				x18 = t218;
				let t225 = cge_r(x17, x18);
				let t226 = t210 & t225;
				{
					res = bsl_r(t226, t6, res);
					live = live & !t226;
				}
				let t227 = t210 & live;
				if any(&t227) {
					let t228 = ix_on(t227, t0);
					let t229 = ld_u64(x0b as *const u8, t228, 120);
					let t230: R<4>;
					let t231 = bits(&t227);
					if t231.count_ones() <= 2 {
						let t232 = words4(t229);
						let t233 = words2(x16);
						let mut t234 = [0u32; 16];
						let mut t235 = t231;
						while t235 != 0 {
							let j = t235.trailing_zeros() as usize;
							t235 &= t235 - 1;
							let t236: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
							let t237 = iec06a9e3618a3b3a(l, lid0, splat(u32::MAX), ((t232[8 + j] as u64) << 32 | t232[j] as u64) as usize as *const u8, t236, t233[j]);
							let t238: u64 = t237 as usize as u64;
							t234[j] = t238 as u32;
							t234[8 + j] = (t238 >> 32) as u32;
						}
						t230 = regs4(t234);
					} else {
						t230 = i267111b96051d50f(l, lid0, t227, t229, x0b.wrapping_add(40u64 as usize), x0i, x16);
					}
					x19 = t230;
					let t239 = addrs_w(x19, t227);
					x20 = x17;
					let mut t240 = t227;
					loop {
						let t241 = clt_r(x20, x18);
						t240 = t240 & t241;
						if !any(&t240) { break; }
						let mut t242 = Z2;
						let t243 = ix_on(t240, t0);
						let t244 = ld_u64(x0b as *const u8, t243, 120);
						let t245: R<4>;
						let t246 = bits(&t240);
						if t246.count_ones() <= 2 {
							let t247 = words4(t244);
							let mut t248 = [0u32; 16];
							let mut t249 = t246;
							while t249 != 0 {
								let j = t249.trailing_zeros() as usize;
								t249 &= t249 - 1;
								let t250 = id5db5c6602de181a(l, lid0, splat(u32::MAX), ((t247[8 + j] as u64) << 32 | t247[j] as u64) as usize as *const u8);
								let t251: u64 = t250 as usize as u64;
								t248[j] = t251 as u32;
								t248[8 + j] = (t251 >> 32) as u32;
							}
							t245 = regs4(t248);
						} else {
							t245 = i2f5f39f1efc582e8(l, lid0, t240, t244);
						}
						i9495b31cd8f4dbb3(l, lid0, t240, t245, 1u32);
						let t252 = i3fdd4d82911f6a43(l, lid0, t240, x0b, x0i, x1, x19, x20);
						let t253 = !t252;
						let t254 = t240 & t253;
						if any(&t254) {
							t242 = t242 | t254;
						}
						let t255: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t240[r], live[r]), t242[r])));
						if any(&t255) {
							let t256: R<2>;
							let t257 = bits(&t255);
							if t257.count_ones() <= 2 {
								let t258 = words4(x19);
								let t259 = words2(x20);
								let mut t260 = [0u32; 8];
								let mut t261 = t257;
								while t261 != 0 {
									let j = t261.trailing_zeros() as usize;
									t261 &= t261 - 1;
									let t262 = i529b6981f76f2f69(l, lid0, splat(u32::MAX), ((t258[8 + j] as u64) << 32 | t258[j] as u64) as usize as *const u8, t259[j]);
									t260[j] = t262 as u32;
								}
								t256 = regs2(t260);
							} else {
								t256 = i3a9a1e2bf6fa96be(l, lid0, t255, x19, x20);
							}
							let t263: R<2>;
							let t264 = bits(&t255);
							if t264.count_ones() <= 2 {
								let t265 = words2(x1);
								let t266 = words2(x20);
								let t267 = words2(t256);
								let t268 = words4(x3);
								let t269 = words2(x4);
								let t270 = words2(x6);
								let mut t271 = [0u32; 8];
								let mut t272 = t264;
								while t272 != 0 {
									let j = t272.trailing_zeros() as usize;
									t272 &= t272 - 1;
									let t273 = ibb76d9f04fa9ab38(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t265[j], t266[j], t267[j] as i32, ((t268[8 + j] as u64) << 32 | t268[j] as u64) as usize as *const u8, t269[j], t270[j]);
									t271[j] = t273;
								}
								t263 = regs2(t271);
							} else {
								t263 = iaca6dcb7086c6fe6(l, lid0, t255, x0b, x0i, x1, x20, t256, x3, x4, x6);
							}
							x6 = bsl_r(t255, t263, x6);
							if x2 {
								res = bsl_r(t255, x6, res);
								live = live & !t255;
							}
						}
						let t274 = t240 & live;
						let t275 = x20;
						x20 = x20 - t274;
						t240 = t240 & live;
					}
					let t276 = t227 & live;
					if any(&t276) {
						res = bsl_r(t276, x6, res);
						live = live & !t276;
					}
				}
			}
			if any(&live) {
				let t277: R<2>;
				let t278 = bits(&live);
				if t278.count_ones() <= 2 {
					let mut t279 = [0u32; 8];
					let mut t280 = t278;
					while t280 != 0 {
						let j = t280.trailing_zeros() as usize;
						t280 &= t280 - 1;
						let t281: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
						let t282 = ie1b68fc475318d13(l, lid0, splat(u32::MAX), t281);
						t279[j] = if t282 { u32::MAX } else { 0 };
					}
					t277 = regs2(t279);
				} else {
					t277 = id69bfeaa6e3fcff4(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i);
				}
				let t283 = !t277;
				let t284 = live & t283;
				{
					res = bsl_r(t284, t6, res);
					live = live & !t284;
				}
				if any(&live) {
					let t285 = ix_on(live, t0);
					let t286 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t285, 120);
					let t287: R<2>;
					let t288 = bits(&live);
					if t288.count_ones() <= 2 {
						let t289 = words4(t286);
						let t290 = words2(x5);
						let mut t291 = [0u32; 8];
						let mut t292 = t288;
						while t292 != 0 {
							let j = t292.trailing_zeros() as usize;
							t292 &= t292 - 1;
							let t293 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t289[8 + j] as u64) << 32 | t289[j] as u64) as usize as *const u8, t290[j], 2u32);
							t291[j] = t293;
						}
						t287 = regs2(t291);
					} else {
						t287 = iac98e9ce7091c25a(l, lid0, live, t286, x5, 2u32);
					}
					x21 = bsl_r(live, t287, x21);
					let t294 = ix_on(live, t0);
					let t295 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t294, 120);
					let t296: R<2>;
					let t297 = bits(&live);
					if t297.count_ones() <= 2 {
						let t298 = words4(t295);
						let t299 = words2(x5);
						let mut t300 = [0u32; 8];
						let mut t301 = t297;
						while t301 != 0 {
							let j = t301.trailing_zeros() as usize;
							t301 &= t301 - 1;
							let t302 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t298[8 + j] as u64) << 32 | t298[j] as u64) as usize as *const u8, t299[j], 3u32);
							t300[j] = t302;
						}
						t296 = regs2(t300);
					} else {
						t296 = iac98e9ce7091c25a(l, lid0, live, t295, x5, 3u32);
					}
					x22 = t296;
					let t303 = ix_on(live, t0);
					let t304 = ld_u64(x0b as *const u8, t303, 120);
					let t305: R<2>;
					let t306 = bits(&live);
					if t306.count_ones() <= 2 {
						let t307 = words4(t304);
						let t308 = words2(x21);
						let mut t309 = [0u32; 8];
						let mut t310 = t306;
						while t310 != 0 {
							let j = t310.trailing_zeros() as usize;
							t310 &= t310 - 1;
							let t311 = ifee354f3b36d2602(l, lid0, splat(u32::MAX), ((t307[8 + j] as u64) << 32 | t307[j] as u64) as usize as *const u8, t308[j]);
							t309[j] = vgetq_lane_u32::<0>(t311[0]);
						}
						t305 = regs2(t309);
					} else {
						t305 = icc4964c5f18c2c5d(l, lid0, live, t304, x21);
					}
					x23 = t305;
					let t312 = ix_on(live, t0);
					let t313 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t312, 120);
					let t314: R<2>;
					let t315 = bits(&live);
					if t315.count_ones() <= 2 {
						let t316 = words4(t313);
						let t317 = words2(x1);
						let mut t318 = [0u32; 8];
						let mut t319 = t315;
						while t319 != 0 {
							let j = t319.trailing_zeros() as usize;
							t319 &= t319 - 1;
							let t320 = ia5d73a627542e81d(l, lid0, splat(u32::MAX), ((t316[8 + j] as u64) << 32 | t316[j] as u64) as usize as *const u8, t317[j]);
							t318[j] = if t320 { u32::MAX } else { 0 };
						}
						t314 = regs2(t318);
					} else {
						t314 = i263e13c2604cb973(l, lid0, live, t313, x1);
					}
					let mut t321 = Z2;
					let t322 = live & t314;
					let t323 = live & !t314;
					{
						let t324 = splat((-1i32) as u32);
						t321 = bsl_r(t322, t324, t321);
					}
					{
						let t325 = splat(1i32 as u32);
						t321 = bsl_r(t323, t325, t321);
					}
					x24 = t321;
					let t326: R<2>;
					let t327 = bits(&live);
					if t327.count_ones() <= 2 {
						let mut t328 = [0u32; 8];
						let mut t329 = t327;
						while t329 != 0 {
							let j = t329.trailing_zeros() as usize;
							t329 &= t329 - 1;
							let t330 = i706233bc64b08379(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)));
							t328[j] = vgetq_lane_u32::<0>(t330[0]);
						}
						t326 = regs2(t328);
					} else {
						t326 = ic527d3cc2ad0c658(l, lid0, live, x0b, x0i);
					}
					x25 = bsl_r(live, t326, x25);
					let t331: R<2>;
					let t332 = bits(&live);
					if t332.count_ones() <= 2 {
						let t333 = words2(x24);
						let t334 = words2(x25);
						let mut t335 = [0u32; 8];
						let mut t336 = t332;
						while t336 != 0 {
							let j = t336.trailing_zeros() as usize;
							t336 &= t336 - 1;
							let t337: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
							let t338 = i37f8312f771a9f55(l, lid0, splat(u32::MAX), t337, t333[j] as i32, t334[j] != 0);
							t335[j] = if t338 { u32::MAX } else { 0 };
						}
						t331 = regs2(t335);
					} else {
						t331 = i5662ff3d3174ab39(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, x24, x25);
					}
					x26 = t331;
					let t339: R<2> = R(core::array::from_fn(|r| vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[r])))));
					let t340: R<2>;
					let t341 = bits(&live);
					if t341.count_ones() <= 2 {
						let t342 = words2(t339);
						let t343 = words2(x25);
						let mut t344 = [0u32; 8];
						let mut t345 = t341;
						while t345 != 0 {
							let j = t345.trailing_zeros() as usize;
							t345 &= t345 - 1;
							let t346: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
							let t347 = i37f8312f771a9f55(l, lid0, splat(u32::MAX), t346, t342[j] as i32, t343[j] != 0);
							t344[j] = if t347 { u32::MAX } else { 0 };
						}
						t340 = regs2(t344);
					} else {
						t340 = i5662ff3d3174ab39(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, t339, x25);
					}
					x27 = t340;
					let t348 = ceq_r(x22, t7);
					let t349 = live & t348;
					if any(&t349) {
						let t350 = ceq_r(x21, t7);
						let t351 = !x27;
						let t352 = t350 | t351;
						let t353 = t349 & t352;
						{
							res = bsl_r(t353, t6, res);
							live = live & !t353;
						}
						let t354 = t349 & live;
						if any(&t354) {
							let t355 = ix_on(t354, t0);
							let t356 = ld_u64(x0b as *const u8, t355, 120);
							let t357 = i4adc73ec7020fc0b(l, lid0, t354, t356, x21);
							let t358 = words2(t354);
							for j in 0..8 { if t358[j] != 0 { core::ptr::copy(((t357.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x28.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
							x29 = i57f635dfcafdb72d(l, lid0, t354, x28.as_mut_ptr() as *const u8, 0u32);
							let mut t359 = t354;
							loop {
								let t360 = cne_r(x29, t7);
								t359 = t359 & t360;
								if !any(&t359) { break; }
								let mut t361 = Z2;
								let t362 = i9ef6478cf20e9c38(l, lid0, t359, x0b, x0i, x1, x5, x21, x29);
								let t363 = !t362;
								let t364 = t359 & !t363;
								let mut t365: R<2> = t363;
								if any(&t364) {
									let t366 = idd279846b7950cfd(l, lid0, t364, x0b, x0i, x1, x5, x29, -1i32);
									let t367 = !t366;
									t365 = bsl_r(t364, t367, t365);
								}
								let t368 = t359 & t365;
								if any(&t368) {
									t361 = t361 | t368;
								}
								let t369: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t359[r], live[r]), t361[r])));
								if any(&t369) {
									let t370: R<2> = R(core::array::from_fn(|r| vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[r])))));
									let t371: R<2>;
									let t372 = bits(&t369);
									if t372.count_ones() <= 2 {
										let t373 = words2(x1);
										let t374 = words2(x29);
										let t375 = words2(t370);
										let t376 = words4(x3);
										let t377 = words2(x4);
										let t378 = words2(x6);
										let mut t379 = [0u32; 8];
										let mut t380 = t372;
										while t380 != 0 {
											let j = t380.trailing_zeros() as usize;
											t380 &= t380 - 1;
											let t381 = ibb76d9f04fa9ab38(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t373[j], t374[j], t375[j] as i32, ((t376[8 + j] as u64) << 32 | t376[j] as u64) as usize as *const u8, t377[j], t378[j]);
											t379[j] = t381;
										}
										t371 = regs2(t379);
									} else {
										t371 = iaca6dcb7086c6fe6(l, lid0, t369, x0b, x0i, x1, x29, t370, x3, x4, x6);
									}
									x6 = bsl_r(t369, t371, x6);
									if x2 {
										res = bsl_r(t369, x6, res);
										live = live & !t369;
									}
								}
								let t382 = t359 & live;
								let t383 = i57f635dfcafdb72d(l, lid0, t382, x28.as_mut_ptr() as *const u8, 0u32);
								x29 = bsl_r(t382, t383, x29);
								t359 = t359 & live;
							}
							let t384 = t354 & live;
							if any(&t384) {
								res = bsl_r(t384, x6, res);
								live = live & !t384;
							}
						}
					}
					if any(&live) {
						let t385 = ix_on(live, t0);
						let t386 = ld_u64(x0b as *const u8, t385, 120);
						let t387: R<4>;
						let t388 = bits(&live);
						if t388.count_ones() <= 2 {
							let t389 = words4(t386);
							let mut t390 = [0u32; 16];
							let mut t391 = t388;
							while t391 != 0 {
								let j = t391.trailing_zeros() as usize;
								t391 &= t391 - 1;
								let t392 = id5db5c6602de181a(l, lid0, splat(u32::MAX), ((t389[8 + j] as u64) << 32 | t389[j] as u64) as usize as *const u8);
								let t393: u64 = t392 as usize as u64;
								t390[j] = t393 as u32;
								t390[8 + j] = (t393 >> 32) as u32;
							}
							t387 = regs4(t390);
						} else {
							t387 = i2f5f39f1efc582e8(l, lid0, live, t386);
						}
						x30 = t387;
						let t394 = addrs_w(x30, live);
						x31 = bsl_r(live, x23, x31);
						let mut t395 = Z2;
						let t396 = live & x26;
						let t397 = live & !x26;
						if any(&t396) {
							let t398 = ix_on(t396, t0);
							let t399 = ld_u64(x0b as *const u8, t398, 120);
							let t400: R<2>;
							let t401 = bits(&t396);
							if t401.count_ones() <= 2 {
								let t402 = words4(t399);
								let t403 = words2(x22);
								let mut t404 = [0u32; 8];
								let mut t405 = t401;
								while t405 != 0 {
									let j = t405.trailing_zeros() as usize;
									t405 &= t405 - 1;
									let t406 = ifee354f3b36d2602(l, lid0, splat(u32::MAX), ((t402[8 + j] as u64) << 32 | t402[j] as u64) as usize as *const u8, t403[j]);
									t404[j] = vgetq_lane_u32::<0>(t406[0]);
								}
								t400 = regs2(t404);
							} else {
								t400 = icc4964c5f18c2c5d(l, lid0, t396, t399, x22);
							}
							t395 = bsl_r(t396, t400, t395);
						}
						{
							t395 = bsl_r(t397, x23, t395);
						}
						x32 = bsl_r(live, t395, x32);
						let mut t407 = live;
						loop {
							let t408 = clt_r(x31, x32);
							t407 = t407 & t408;
							if !any(&t407) { break; }
							let mut t409 = Z2;
							i9495b31cd8f4dbb3(l, lid0, t407, x30, 1u32);
							let t410 = ix_on(t407, t0);
							let t411 = ld_u64(x0b as *const u8, t410, 120);
							let t412 = ifb4fe82a4a368ba3(l, lid0, t407, t411, x22, x31);
							let t413 = !t412;
							let t414 = t407 & !t413;
							let mut t415: R<2> = t413;
							if any(&t414) {
								let t416 = i9ef6478cf20e9c38(l, lid0, t414, x0b, x0i, x1, x5, x22, x31);
								let t417 = !t416;
								t415 = bsl_r(t414, t417, t415);
							}
							let t418 = t407 & !t415;
							let mut t419: R<2> = t415;
							if any(&t418) {
								let t420 = idd279846b7950cfd(l, lid0, t418, x0b, x0i, x1, x5, x31, 1i32);
								let t421 = !t420;
								t419 = bsl_r(t418, t421, t419);
							}
							let t422 = t407 & t419;
							if any(&t422) {
								t409 = t409 | t422;
							}
							let t423: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t407[r], live[r]), t409[r])));
							if any(&t423) {
								let t424: R<2>;
								let t425 = bits(&t423);
								if t425.count_ones() <= 2 {
									let t426 = words2(x1);
									let t427 = words2(x31);
									let t428 = words2(x24);
									let t429 = words4(x3);
									let t430 = words2(x4);
									let t431 = words2(x6);
									let mut t432 = [0u32; 8];
									let mut t433 = t425;
									while t433 != 0 {
										let j = t433.trailing_zeros() as usize;
										t433 &= t433 - 1;
										let t434 = ibb76d9f04fa9ab38(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t426[j], t427[j], t428[j] as i32, ((t429[8 + j] as u64) << 32 | t429[j] as u64) as usize as *const u8, t430[j], t431[j]);
										t432[j] = t434;
									}
									t424 = regs2(t432);
								} else {
									t424 = iaca6dcb7086c6fe6(l, lid0, t423, x0b, x0i, x1, x31, x24, x3, x4, x6);
								}
								x6 = bsl_r(t423, t424, x6);
								if x2 {
									res = bsl_r(t423, x6, res);
									live = live & !t423;
								}
							}
							let t435 = t407 & live;
							let t436 = x31;
							x31 = x31 - t435;
							t407 = t407 & live;
						}
						if any(&live) {
							let t437 = ceq_r(x21, t7);
							let t438 = !x27;
							let t439 = t437 | t438;
							let t440 = live & t439;
							{
								res = bsl_r(t440, x6, res);
								live = live & !t440;
							}
							if any(&live) {
								x33 = bsl_r(live, x22, x33);
								let mut t441 = live;
								loop {
									let t442 = cne_r(x33, t7);
									let t443 = cne_r(x33, x21);
									let t444 = t442 & t443;
									t441 = t441 & t444;
									if !any(&t441) { break; }
									let t445 = ix_on(t441, t0);
									let t446 = ld_u64(x0b as *const u8, t445, 120);
									let t447 = ief9a5e5d927dcf60(l, lid0, t441, t446, x33);
									let t448 = iota(0u32);
									let t449 = ix_on(t441, t448);
									let t450 = ld_u32((t447.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t449, 80);
									x33 = bsl_r(t441, t450, x33);
								}
								let t451 = ceq_r(x33, x21);
								let t452 = live & t451;
								if any(&t452) {
									x33 = x22;
									let mut t453 = t452;
									loop {
										let t454 = cne_r(x33, x21);
										t453 = t453 & t454;
										if !any(&t453) { break; }
										let mut t455 = Z2;
										let t456 = ix_on(t453, t0);
										let t457 = ld_u64(x0b as *const u8, t456, 120);
										let t458 = ief9a5e5d927dcf60(l, lid0, t453, t457, x33);
										x35 = 0u32;
										let t459: R<2>;
										let t460 = bits(&t453);
										if t460.count_ones() <= 2 {
											let mut t461 = [0u32; 8];
											let mut t462 = t460;
											while t462 != 0 {
												let j = t462.trailing_zeros() as usize;
												t462 &= t462 - 1;
												let t463: *const u8 = ((t458.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
												let t464 = i81b359a77dc94dac(l, lid0, splat(u32::MAX), t463);
												t461[j] = t464;
											}
											t459 = regs2(t461);
										} else {
											t459 = i3236d08c000a06c2(l, lid0, t453, t458.as_ptr() as *const u8, 0u32);
										}
										x36 = t459;
										let mut t465 = t453;
										loop {
											let t466 = splat(x35);
											let t467 = clt_r(t466, x36);
											t465 = t465 & t467;
											if !any(&t465) { break; }
											let mut t468 = Z2;
											i9495b31cd8f4dbb3(l, lid0, t465, x30, 1u32);
											let t469 = ix_on(t465, t0);
											let t470 = ld_u64(x0b as *const u8, t469, 120);
											let t471 = splat(x35);
											x37 = ic714b99d5bb77a49(l, lid0, t465, t470, t458.as_ptr() as *const u8, 0u32, t471);
											let t472 = ceq_r(x37, t7);
											let t473 = cge_r(x37, x23);
											let t474 = t472 | t473;
											let t475 = t465 & !t474;
											let mut t476: R<2> = t474;
											if any(&t475) {
												let t477 = ix_on(t475, t0);
												let t478 = ld_u64(x0b as *const u8, t477, 120);
												let t479 = iota(0u32);
												let t480 = ix_on(t475, t479);
												let t481 = ld_u32((t458.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t480, 80);
												let t482 = ifb4fe82a4a368ba3(l, lid0, t475, t478, t481, x37);
												let t483 = !t482;
												t476 = bsl_r(t475, t483, t476);
											}
											let t484 = t465 & !t476;
											let mut t485: R<2> = t476;
											if any(&t484) {
												let t486 = i9ef6478cf20e9c38(l, lid0, t484, x0b, x0i, x1, x5, x21, x37);
												let t487 = !t486;
												t485 = bsl_r(t484, t487, t485);
											}
											let t488 = t465 & !t485;
											let mut t489: R<2> = t485;
											if any(&t488) {
												let t490 = idd279846b7950cfd(l, lid0, t488, x0b, x0i, x1, x5, x37, -1i32);
												let t491 = !t490;
												t489 = bsl_r(t488, t491, t489);
											}
											let t492 = t465 & t489;
											if any(&t492) {
												t468 = t468 | t492;
											}
											let t493: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t465[r], live[r]), t468[r])));
											if any(&t493) {
												let t494: R<2> = R(core::array::from_fn(|r| vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[r])))));
												let t495: R<2>;
												let t496 = bits(&t493);
												if t496.count_ones() <= 2 {
													let t497 = words2(x1);
													let t498 = words2(x37);
													let t499 = words2(t494);
													let t500 = words4(x3);
													let t501 = words2(x4);
													let t502 = words2(x6);
													let mut t503 = [0u32; 8];
													let mut t504 = t496;
													while t504 != 0 {
														let j = t504.trailing_zeros() as usize;
														t504 &= t504 - 1;
														let t505 = ibb76d9f04fa9ab38(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t497[j], t498[j], t499[j] as i32, ((t500[8 + j] as u64) << 32 | t500[j] as u64) as usize as *const u8, t501[j], t502[j]);
														t503[j] = t505;
													}
													t495 = regs2(t503);
												} else {
													t495 = iaca6dcb7086c6fe6(l, lid0, t493, x0b, x0i, x1, x37, t494, x3, x4, x6);
												}
												x6 = bsl_r(t493, t495, x6);
												if x2 {
													res = bsl_r(t493, x6, res);
													live = live & !t493;
												}
											}
											let t506 = t465 & live;
											let t507 = x35;
											x35 = x35.wrapping_add(1u32);
											t465 = t465 & live;
										}
										let t508: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t453[r], live[r]), t455[r])));
										if any(&t508) {
											let t509 = iota(0u32);
											let t510 = ix_on(t508, t509);
											let t511 = ld_u32((t458.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t510, 80);
											x33 = bsl_r(t508, t511, x33);
										}
										let t512 = t453 & live;
										t453 = t453 & live;
									}
									let t513 = t452 & live;
									if any(&t513) {
										res = bsl_r(t513, x6, res);
										live = live & !t513;
									}
								}
								if any(&live) {
									x38 = 0u32;
									let mut t514 = live;
									loop {
										let t515 = splat(x38);
										let t516 = clt_r(t515, x23);
										t514 = t514 & t516;
										if !any(&t514) { break; }
										let mut t517 = Z2;
										i9495b31cd8f4dbb3(l, lid0, t514, x30, 1u32);
										let t518 = ix_on(t514, t0);
										let t519 = ld_u64(x0b as *const u8, t518, 120);
										let t520 = splat(x38);
										let t521 = ifb4fe82a4a368ba3(l, lid0, t514, t519, x21, t520);
										let t522 = !t521;
										let t523 = t514 & !t522;
										let mut t524: R<2> = t522;
										if any(&t523) {
											let t525 = ix_on(t523, t0);
											let t526 = ld_u64(x0b as *const u8, t525, 120);
											let t527 = splat(x38);
											let t528 = ifb4fe82a4a368ba3(l, lid0, t523, t526, x22, t527);
											t524 = bsl_r(t523, t528, t524);
										}
										let t529 = t514 & !t524;
										let mut t530: R<2> = t524;
										if any(&t529) {
											let t531 = splat(x38);
											let t532 = i9ef6478cf20e9c38(l, lid0, t529, x0b, x0i, x1, x5, x21, t531);
											let t533 = !t532;
											t530 = bsl_r(t529, t533, t530);
										}
										let t534 = t514 & !t530;
										let mut t535: R<2> = t530;
										if any(&t534) {
											let t536 = splat(x38);
											let t537 = idd279846b7950cfd(l, lid0, t534, x0b, x0i, x1, x5, t536, -1i32);
											let t538 = !t537;
											t535 = bsl_r(t534, t538, t535);
										}
										let t539 = t514 & t535;
										if any(&t539) {
											t517 = t517 | t539;
										}
										let t540: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t514[r], live[r]), t517[r])));
										if any(&t540) {
											let t541: R<2> = R(core::array::from_fn(|r| vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[r])))));
											let t542: R<2>;
											let t543 = bits(&t540);
											if t543.count_ones() <= 2 {
												let t544 = words2(x1);
												let t545 = words2(t541);
												let t546 = words4(x3);
												let t547 = words2(x4);
												let t548 = words2(x6);
												let mut t549 = [0u32; 8];
												let mut t550 = t543;
												while t550 != 0 {
													let j = t550.trailing_zeros() as usize;
													t550 &= t550 - 1;
													let t551 = ibb76d9f04fa9ab38(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t544[j], x38, t545[j] as i32, ((t546[8 + j] as u64) << 32 | t546[j] as u64) as usize as *const u8, t547[j], t548[j]);
													t549[j] = t551;
												}
												t542 = regs2(t549);
											} else {
												let t552 = splat(x38);
												t542 = iaca6dcb7086c6fe6(l, lid0, t540, x0b, x0i, x1, t552, t541, x3, x4, x6);
											}
											x6 = bsl_r(t540, t542, x6);
											if x2 {
												res = bsl_r(t540, x6, res);
												live = live & !t540;
											}
										}
										let t553 = t514 & live;
										let t554 = x38;
										x38 = x38.wrapping_add(1u32);
										t514 = t514 & live;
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

/// `parts_len`.
#[inline]
pub(super) unsafe fn i2f8ba3661375c634(l: &Launch, lid0: u32, x0: *const u8) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	res = (x0.wrapping_add(328usize) as *const u64).read_unaligned() as u32;
	return res;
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

/// `k0_term`.
pub(super) unsafe fn i31473e0e80c748a9(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 36], x1b: *const u8, x1i: u32, x2: R<2>, x3: &mut R<2>) -> R<2> {
	let mut x4 = Z2;
	let mut x5 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = i99a4191c8c8b927e(l, lid0, live, &mut (*x0), x2);
	let t0 = splat(42u32);
	let t1 = ceq_r(x4, t0);
	let t2 = live & t1;
	if any(&t2) {
		let t3 = ide7203f96e6b3b64(l, lid0, t2, &mut (*x0), x2);
		let t4 = cat_w(lo(x2), Z2);
		let t5 = splat64(0i64 as u64);
		i291dc1c62342b9aa(l, lid0, t2, x1b, x1i, 3u32, (*x0)[22], t4, t3, t5, t5, t5);
	}
	let t6 = live & !t1;
	if any(&t6) {
		let t7 = splat(46u32);
		let t8 = ceq_r(x4, t7);
		let t9 = t6 & t8;
		if any(&t9) {
			let t10 = i34a3946713e3b5e1(l, lid0, t9, &mut (*x0), x2);
			let t11 = Z2;
			let t12 = ceq_r(t10, t11);
			let t13 = t9 & t12;
			if any(&t13) {
				let mut t14 = t13;
				loop {
					(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t14, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
					res = bsl_r(t14, t11, res);
					live = live & !t14;
					t14 = t14 & live;
					if any(&t14) {
						let t15 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						t14 = t14 & t15;
					}
					if !any(&t14) { break; }
				}
			}
			let t16 = t9 & live;
			if any(&t16) {
				let t17 = i34a3946713e3b5e1(l, lid0, t16, &mut (*x0), x2);
				let t18 = cat_w(lo(x2), Z2);
				let t19 = cat_w(lo(t17), Z2);
				let t20 = splat64(0i64 as u64);
				i291dc1c62342b9aa(l, lid0, t16, x1b, x1i, 4u32, (*x0)[22], t18, t19, t20, t20, t20);
			}
		}
		let t21 = t6 & !t8;
		if any(&t21) {
			let t22 = splat(44u32);
			let t23 = ceq_r(x4, t22);
			let t24 = t21 & t23;
			if any(&t24) {
				let t25 = ic2e68a523d5088c7(l, lid0, t24, &mut (*x0), x2, &mut x5);
				let t26 = !t25;
				let t27 = t24 & t26;
				if any(&t27) {
					let mut t28 = t27;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t28, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
						let t29 = splat(1u32);
						res = bsl_r(t28, t29, res);
						live = live & !t28;
						t28 = t28 & live;
						if any(&t28) {
							let t30 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t28 = t28 & t30;
						}
						if !any(&t28) { break; }
					}
				}
				let t31 = t24 & live;
				if any(&t31) {
					let t32 = cat_w(lo(x2), Z2);
					let t33 = splat64(0i64 as u64);
					i291dc1c62342b9aa(l, lid0, t31, x1b, x1i, 5u32, (*x0)[22], t32, x5, t33, t33, t33);
				}
			}
			let t34 = t21 & !t23;
			if any(&t34) {
				let t35 = splat(43u32);
				let t36 = ceq_r(x4, t35);
				let t37 = t34 & t36;
				if any(&t37) {
					let t38 = cat_w(lo(x2), Z2);
					let t39 = splat64(0i64 as u64);
					i291dc1c62342b9aa(l, lid0, t37, x1b, x1i, 6u32, (*x0)[22], t38, t39, t39, t39, t39);
				}
				let t40 = t34 & !t36;
				if any(&t40) {
					let mut t41 = t40;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t41, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
						let t42 = splat(2u32);
						res = bsl_r(t41, t42, res);
						live = live & !t41;
						t41 = t41 & live;
						if any(&t41) {
							let t43 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t41 = t41 & t43;
						}
						if !any(&t41) { break; }
					}
				}
			}
		}
	}
	if any(&live) {
		let t44 = splat(4294967295u32);
		res = bsl_r(live, t44, res);
		live = live & !live;
	}
	res
}

/// `rr_counted`.
pub(super) unsafe fn i316d2a12fcf9c57d(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 36], x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i1d952a2ee3888a1d(l, lid0, live, &mut (*x0), x1);
	let t1 = !t0;
	let t2 = live & t1;
	let mut t3: R<2> = t1;
	if any(&t2) {
		let t4 = i99a4191c8c8b927e(l, lid0, t2, &mut (*x0), x1);
		let t5 = splat(51u32);
		let t6 = clt_r(t4, t5);
		t3 = bsl_r(t2, t6, t3);
	}
	res = t3;
	return res;
}

/// `own_get`.
pub(super) unsafe fn i31d6201456b8d01e(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(24u64 as usize) as *const u8, t1, 192);
	let t3 = tst_r(t2, t2);
	let mut t4 = Z4;
	let t5 = live & t3;
	let t6 = live & !t3;
	if any(&t5) {
		let t7 = ix_on(t5, t0);
		let t8 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t7, 192);
		let t9 = ix_on(t5, t0);
		let t10 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t9, 192);
		let t11 = splat(4u32);
		let t12 = t11 * x1;
		let t13 = t10 + t12;
		let t14: R<2> = lo(t13);
		let t15 = t8 + cat_w(t14, Z2);
		let t16 = lda_u32(t15, t5);
		let t17 = i5ec7dafa6153cb4f(l, lid0, t5, x0b.wrapping_add(32u64 as usize), x0i, t16, x2);
		t4 = bsl_w(t5, t17, t4);
	}
	if any(&t6) {
		let t18 = ix_on(t6, t0);
		let t19 = ld_u64(x0b as *const u8, t18, 192);
		let t20 = ix_on(t6, t0);
		let t21 = ld_u32(x0b.wrapping_add(16u64 as usize) as *const u8, t20, 192);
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

/// `sw_of`.
pub(super) unsafe fn i31dbde9244ca8182(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<2>) -> [[u8; 104]; 8] {
	let mut x3 = [[0u8; 104]; 8];
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x4_0, mut x4_8, mut x4_12] = [Z2; 8];
	let mut live = k;
	let mut res: [[u8; 104]; 8] = [[0u8; 104]; 8];
	if !any(&live) { return res; }
	let t0 = splat64(x0 as usize as u64);
	let t1 = iota(0u32);
	let t2 = words2(t1);
	stj_u64(live, t0, |j| ((x3.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 104));
	let t3 = if71359aadf1d9fd1(l, lid0, live, x1b, x1i);
	let t4 = ix_on(live, t1);
	x4_0 = ld_u32((t3.as_ptr() as *const u8) as *const u8, t4, 216);
	let t5 = ix_on(live, t1);
	x4_8 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(8) as *const u8, t5, 216);
	let t6 = ix_on(live, t1);
	x4_12 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(12) as *const u8, t6, 216);
	let t7 = iota(x1i);
	let t8 = ix_on(live, t7);
	x5 = ld_u32(x1b.wrapping_add(44u64 as usize) as *const u8, t8, 48);
	let t9 = x4_0 + x4_8;
	x6 = t9 * x2;
	let t10 = id485d043f084d5f2(l, lid0, live, 320u32);
	x7 = splat(t10.wrapping_add(4194304u32));
	let t11 = splat(64u32);
	let t12 = x5 + t11;
	let t13 = splat(1u32);
	let t14 = t12 - t13;
	x8 = R(core::array::from_fn(|r| vshlq_u32(t14[r], vdupq_n_s32(-6))));
	let t15 = words2(t1);
	stj_u32(live, x7, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t15[j] as usize * 104));
	let t16 = splat(8u32);
	let t17 = t16 * x5;
	let t18 = x7 + t17;
	x7 = ibcacd1d7ecc3da61(l, lid0, live, t18);
	let t19 = words2(t1);
	stj_u32(live, x7, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(12u64 as usize) as *mut u8).add(t19[j] as usize * 104));
	let t20 = x8 + t13;
	let t21 = t16 * t20;
	let t22 = x7 + t21;
	x7 = ibcacd1d7ecc3da61(l, lid0, live, t22);
	let t23 = words2(t1);
	stj_u32(live, x7, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t23[j] as usize * 104));
	let t24 = iea78971b3326b1b8(l, lid0, live, x5);
	let t25 = splat(16u32);
	let t26 = t25 * t24;
	let t27 = x7 + t26;
	x7 = ibcacd1d7ecc3da61(l, lid0, live, t27);
	let t28 = words2(t1);
	stj_u32(live, x7, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(20u64 as usize) as *mut u8).add(t28[j] as usize * 104));
	let t29 = t16 * x6;
	let t30 = x7 + t29;
	x7 = ibcacd1d7ecc3da61(l, lid0, live, t30);
	let t31 = words2(t1);
	stj_u32(live, x7, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t31[j] as usize * 104));
	let t32 = splat(4u32);
	let t33 = t32 * x6;
	let t34 = x7 + t33;
	x7 = ibcacd1d7ecc3da61(l, lid0, live, t34);
	let t35 = words2(t1);
	stj_u32(live, x7, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(28u64 as usize) as *mut u8).add(t35[j] as usize * 104));
	let t36 = t32 * x6;
	let t37 = x7 + t36;
	x7 = ibcacd1d7ecc3da61(l, lid0, live, t37);
	let t38 = words2(t1);
	stj_u32(live, x2, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(64u64 as usize) as *mut u8).add(t38[j] as usize * 104));
	let t39 = i2d0516deba327b22(l, lid0, live, x1b, x1i);
	let t40 = words2(t1);
	stj_u32(live, t39, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(68u64 as usize) as *mut u8).add(t40[j] as usize * 104));
	let t41 = ix_on(live, t7);
	let t42 = ld_u64(x1b.wrapping_add(16u64 as usize) as *const u8, t41, 48);
	let t43 = t42 + splat64(12u64);
	let t44 = lda_u32(t43, live);
	let t45 = words2(t1);
	stj_u32(live, t44, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize) as *mut u8).add(t45[j] as usize * 104));
	let t46 = words2(t1);
	stj_u32(live, x4_12, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(76u64 as usize) as *mut u8).add(t46[j] as usize * 104));
	let t47 = words2(t1);
	stj_u32(live, x4_8, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(80u64 as usize) as *mut u8).add(t47[j] as usize * 104));
	let t48 = words2(t1);
	stj_u32(live, x4_0, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(84u64 as usize) as *mut u8).add(t48[j] as usize * 104));
	let t49 = splat(128u32);
	let t50 = x2 + t49;
	let t51 = t50 - t13;
	let t52: R<2> = R(core::array::from_fn(|r| vshlq_u32(t51[r], vdupq_n_s32(-7))));
	let t53 = words2(t1);
	stj_u32(live, t52, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(88u64 as usize) as *mut u8).add(t53[j] as usize * 104));
	let t54 = x2 + t49;
	let t55: R<2> = R(core::array::from_fn(|r| vshlq_u32(t54[r], vdupq_n_s32(-7))));
	let t56 = words2(t1);
	stj_u32(live, t55, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(92u64 as usize) as *mut u8).add(t56[j] as usize * 104));
	let t57 = ix_on(live, t1);
	let t58 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize) as *const u8, t57, 104);
	let t59 = splat(2u32);
	let t60 = ceq_r(t58, t59);
	let mut t61 = Z2;
	let t62 = live & t60;
	let t63 = live & !t60;
	{
		let t64 = splat(4096u32);
		let t65 = x2 + t64;
		let t66 = t65 - t13;
		let t67: R<2> = R(core::array::from_fn(|r| vshlq_u32(t66[r], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))));
		t61 = bsl_r(t62, t67, t61);
	}
	{
		t61 = bsl_r(t63, t13, t61);
	}
	let t68 = words2(t1);
	stj_u32(live, t61, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *mut u8).add(t68[j] as usize * 104));
	let t69 = ix_on(live, t1);
	let t70 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize) as *const u8, t69, 104);
	let t71 = Z2;
	let t72 = ceq_r(t70, t71);
	let mut t73 = Z2;
	let t74 = live & t72;
	let t75 = live & !t72;
	{
		t73 = bsl_r(t74, t71, t73);
	}
	if any(&t75) {
		let t76 = ix_on(t75, t1);
		let t77 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(68u64 as usize) as *const u8, t76, 104);
		let t78 = ix_on(t75, t1);
		let t79 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(80u64 as usize) as *const u8, t78, 104);
		let t80 = t59 * t79;
		let t81 = t77 + t80;
		t73 = bsl_r(t75, t81, t73);
	}
	let t82 = words2(t1);
	stj_u32(live, t73, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(100u64 as usize) as *mut u8).add(t82[j] as usize * 104));
	let t83 = ix_on(live, t1);
	let t84 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize) as *const u8, t83, 104);
	let t85 = ceq_r(t84, t59);
	let mut t86 = Z2;
	let t87 = live & t85;
	let t88 = live & !t85;
	if any(&t87) {
		let t89 = ix_on(t87, t1);
		let t90 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(68u64 as usize) as *const u8, t89, 104);
		let t91 = t59 * t90;
		let t92 = ix_on(t87, t1);
		let t93 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *const u8, t92, 104);
		let t94 = t91 * t93;
		t86 = bsl_r(t87, t94, t86);
	}
	if any(&t88) {
		let t95 = ix_on(t88, t1);
		let t96 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(68u64 as usize) as *const u8, t95, 104);
		let t97 = t32 * t96;
		let t98 = ix_on(t88, t1);
		let t99 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(76u64 as usize) as *const u8, t98, 104);
		let t100 = splat(6u32);
		let t101 = t100 * t99;
		let t102 = t97 + t101;
		t86 = bsl_r(t88, t102, t86);
	}
	x9 = t86;
	let t103 = words2(t1);
	stj_u32(live, x7, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(36u64 as usize) as *mut u8).add(t103[j] as usize * 104));
	let t104 = ix_on(live, t1);
	let t105 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(100u64 as usize) as *const u8, t104, 104);
	let t106 = splat(384u32);
	let t107 = t106 * t105;
	let t108 = ix_on(live, t1);
	let t109 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(88u64 as usize) as *const u8, t108, 104);
	let t110 = t107 * t109;
	let t111 = x7 + t110;
	x7 = ibcacd1d7ecc3da61(l, lid0, live, t111);
	let t112 = words2(t1);
	stj_u32(live, x7, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t112[j] as usize * 104));
	let t113 = ix_on(live, t1);
	let t114 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(100u64 as usize) as *const u8, t113, 104);
	let t115 = splat(768u32);
	let t116 = t115 * t114;
	let t117 = ix_on(live, t1);
	let t118 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *const u8, t117, 104);
	let t119 = t116 * t118;
	let t120 = x7 + t119;
	x7 = ibcacd1d7ecc3da61(l, lid0, live, t120);
	let t121 = words2(t1);
	stj_u32(live, x7, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *mut u8).add(t121[j] as usize * 104));
	let t122 = ix_on(live, t1);
	let t123 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(76u64 as usize) as *const u8, t122, 104);
	let t124 = t49 * t123;
	let t125 = ix_on(live, t1);
	let t126 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(92u64 as usize) as *const u8, t125, 104);
	let t127 = t124 * t126;
	let t128 = x7 + t127;
	x7 = ibcacd1d7ecc3da61(l, lid0, live, t128);
	let t129 = words2(t1);
	stj_u32(live, x7, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *mut u8).add(t129[j] as usize * 104));
	let t130 = ix_on(live, t1);
	let t131 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(76u64 as usize) as *const u8, t130, 104);
	let t132 = splat(256u32);
	let t133 = t132 * t131;
	let t134 = x7 + t133;
	x7 = ibcacd1d7ecc3da61(l, lid0, live, t134);
	let t135 = words2(t1);
	stj_u32(live, x7, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *mut u8).add(t135[j] as usize * 104));
	let t136 = ix_on(live, t1);
	let t137 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(80u64 as usize) as *const u8, t136, 104);
	let t138 = t32 * t137;
	let t139 = x2 + t13;
	let t140 = t138 * t139;
	let t141 = x7 + t140;
	x7 = ibcacd1d7ecc3da61(l, lid0, live, t141);
	let t142 = words2(t1);
	stj_u32(live, x7, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as *mut u8).add(t142[j] as usize * 104));
	let t143 = ix_on(live, t1);
	let t144 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(80u64 as usize) as *const u8, t143, 104);
	let t145 = t16 * t144;
	let t146 = t145 * x2;
	let t147 = x7 + t146;
	x7 = ibcacd1d7ecc3da61(l, lid0, live, t147);
	let t148 = words2(t1);
	stj_u32(live, x7, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(60u64 as usize) as *mut u8).add(t148[j] as usize * 104));
	let t149 = x7 + t11;
	let t150 = splat(32u32);
	let t151 = t150 * x9;
	let t152 = t149 + t151;
	x7 = ibcacd1d7ecc3da61(l, lid0, live, t152);
	let t153 = words2(t1);
	stj_u32(live, x7, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t153[j] as usize * 104));
	for j in 0..8 { { res[j] = (((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(104)) as *const [u8; 104]).read_unaligned(); } }
	return res;
}

/// `atoms_find`.
pub(super) unsafe fn i321969ec677cac39(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<4>) -> R<2> {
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
						let t40 = i2bde88909a74ba64(l, lid0, splat(u32::MAX), x0, t37[j], x1);
						t38[j] = vgetq_lane_u32::<0>(t40[0]);
					}
					t35 = regs2(t38);
				} else {
					t35 = id2a5b9a33af8c319(l, lid0, t31, x0, t34, x1);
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

/// `names_of`.
pub(super) unsafe fn i32298452a094d025(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> [[u8; 56]; 8] {
	let mut x3 = [[0u8; 56]; 8];
	let mut x2 = Z2;
	let mut live = k;
	let mut res: [[u8; 56]; 8] = [[0u8; 56]; 8];
	if !any(&live) { return res; }
	let t0 = splat64(x0 as usize as u64);
	x2 = icd83627117990083(l, lid0, live, t0, x1);
	let t1 = splat64(x0 as usize as u64);
	let t2 = i6f522408235fa469(l, lid0, live, t1, x1);
	let t3 = words2(live);
	for j in 0..8 { if t3[j] != 0 { core::ptr::copy(((t2.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)), ((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56)) as *mut u8, 24); } }
	let t4 = splat(41u32);
	let t5 = ceq_r(x2, t4);
	let t6 = splat(42u32);
	let t7 = ceq_r(x2, t6);
	let t8 = t5 | t7;
	let t9: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t8[r])));
	let t10 = iota(0u32);
	let t11 = words2(t10);
	stj_u8(live, t9, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(49u64 as usize) as *mut u8).add(t11[j] as usize * 56));
	let t12 = ix_on(live, t10);
	let t13 = ld_u8((x3.as_mut_ptr() as *const u8).wrapping_add(49u64 as usize) as *const u8, t12, 56);
	let t14 = tst_r(t13, t13);
	let t15 = live & !t14;
	let mut t16: R<2> = t14;
	if any(&t15) {
		let t17 = splat(51u32);
		let t18 = cge_r(x2, t17);
		let t19 = t15 & t18;
		let mut t20: R<2> = t18;
		if any(&t19) {
			let t21: R<2>;
			let t22 = bits(&t19);
			if t22.count_ones() <= 2 {
				let t23 = words2(x1);
				let mut t24 = [0u32; 8];
				let mut t25 = t22;
				while t25 != 0 {
					let j = t25.trailing_zeros() as usize;
					t25 &= t25 - 1;
					let t26 = i873dec13b6db2788(l, lid0, splat(u32::MAX), x0, t23[j]);
					t24[j] = vgetq_lane_u32::<0>(t26[0]);
				}
				t21 = regs2(t24);
			} else {
				t21 = i8b02d6c3dab11e7e(l, lid0, t19, x0, x1);
			}
			t20 = bsl_r(t19, t21, t20);
		}
		t16 = bsl_r(t15, t20, t16);
	}
	let t27: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t16[r])));
	let t28 = words2(t10);
	stj_u8(live, t27, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *mut u8).add(t28[j] as usize * 56));
	let t29 = splat64(x0 as usize as u64);
	let t30: R<2> = R(core::array::from_fn(|r| vmulq_u32(t10[r], vdupq_n_u32(56))));
	let t31: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t10[r], vdupq_n_u32(56))));
	let t32 = cat_w(lo(t30), lo(t31));
	let t33 = splat64((x3.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as usize as u64) + t32;
	let t34 = cat_w(lo(t33), hi(t33));
	let t35 = i8b1390ab02990557(l, lid0, live, t29, x1, t34);
	let t36: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t35[r])));
	let t37 = words2(t10);
	stj_u8(live, t36, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(50u64 as usize) as *mut u8).add(t37[j] as usize * 56));
	for j in 0..8 { { res[j] = (((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56)) as *const [u8; 56]).read_unaligned(); } }
	return res;
}

