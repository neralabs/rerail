//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wv_level`.
pub(super) unsafe fn i7fa18e168355310d(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: u32) -> R<4> {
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
							let t273 = ia4c7ba2e38eb0621(l, lid0, t238, t272, t254, x13, t271);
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

/// `work_of`.
pub(super) unsafe fn i8011cc25480912c7(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> [u8; 64] {
	let mut x3: u32 = 0;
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
	let mut x2_48: u32 = 0;
	let mut x2_52: u32 = 0;
	let mut x2_56: u32 = 0;
	let mut x2_60: u32 = 0;
	let mut live = k;
	let mut res: [u8; 64] = [0u8; 64];
	if !any(&live) { return res; }
	let t0 = id485d043f084d5f2(l, lid0, live, 560u32);
	x2_0 = x0.wrapping_add((t0 as u64) as usize);
	x2_8 = x1;
	x2_12 = x1.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
	x3 = 64u32;
	x2_16 = x3;
	x3 = id485d043f084d5f2(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1)));
	x2_20 = x3;
	x3 = id485d043f084d5f2(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1)));
	x2_24 = x3;
	x3 = id485d043f084d5f2(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1)));
	x2_28 = x3;
	x3 = id485d043f084d5f2(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x2_12.wrapping_add(1u32))));
	x2_32 = x3;
	x3 = id485d043f084d5f2(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x2_12.wrapping_add(1u32))));
	x2_36 = x3;
	x3 = id485d043f084d5f2(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1)));
	x2_40 = x3;
	x3 = id485d043f084d5f2(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1)));
	x2_44 = x3;
	x3 = id485d043f084d5f2(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1)));
	x2_48 = x3;
	x3 = id485d043f084d5f2(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1.wrapping_add(1u32))));
	x2_52 = x3;
	x3 = id485d043f084d5f2(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1)));
	x2_56 = x3;
	x3 = id485d043f084d5f2(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1.wrapping_add(1u32))));
	x2_60 = x3;
	let mut t1 = [0u8; 64];
	(t1.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x2_0);
	(t1.as_mut_ptr().add(8) as *mut u32).write_unaligned(x2_8);
	(t1.as_mut_ptr().add(12) as *mut u32).write_unaligned(x2_12);
	(t1.as_mut_ptr().add(16) as *mut u32).write_unaligned(x2_16);
	(t1.as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20);
	(t1.as_mut_ptr().add(24) as *mut u32).write_unaligned(x2_24);
	(t1.as_mut_ptr().add(28) as *mut u32).write_unaligned(x2_28);
	(t1.as_mut_ptr().add(32) as *mut u32).write_unaligned(x2_32);
	(t1.as_mut_ptr().add(36) as *mut u32).write_unaligned(x2_36);
	(t1.as_mut_ptr().add(40) as *mut u32).write_unaligned(x2_40);
	(t1.as_mut_ptr().add(44) as *mut u32).write_unaligned(x2_44);
	(t1.as_mut_ptr().add(48) as *mut u32).write_unaligned(x2_48);
	(t1.as_mut_ptr().add(52) as *mut u32).write_unaligned(x2_52);
	(t1.as_mut_ptr().add(56) as *mut u32).write_unaligned(x2_56);
	(t1.as_mut_ptr().add(60) as *mut u32).write_unaligned(x2_60);
	res = (t1.as_ptr() as *const [u8; 64]).read_unaligned();
	return res;
}

/// `wv_levelled`.
pub(super) unsafe fn i8012ae76150c141c(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(324u64);
	let t1 = lda_u32(t0, live);
	let t2 = splat(128u32);
	let t3 = t2 * x1;
	let t4 = t1 + t3;
	let t5 = splat(8u32);
	let t6 = t4 + t5;
	let t7: R<2> = lo(t6);
	let t8 = x0 + cat_w(t7, Z2);
	let t9 = lda_u32(t8, live);
	let t10 = Z2;
	res = cne_r(t9, t10);
	return res;
}

/// `wv_put`.
pub(super) unsafe fn i801f0b8e448c8dac(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: *const u8, x3: u32, x4: i32, x5: u32, x6: u32) {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x7 = if736152a29a6eb13(l, lid0, live, x0);
	x8 = i42df9b8a8d868343(l, lid0, live, x2, x3, 0u32);
	x9 = 0u32;
	loop {
		if !(x9 < x7) { break; }
		let t0: u32;
		if ((x9) == (3u32)) {
			t0 = 0u32;
		} else {
			let t1 = i42df9b8a8d868343(l, lid0, live, x0, x1, x9);
			t0 = (x0.wrapping_add((t1 as u64) as usize) as *const u32).read_unaligned();
		}
		(x2.wrapping_add((x8.wrapping_add(4u32.wrapping_mul(x9)) as u64) as usize) as *mut u32).write_unaligned(t0);
		let t2 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	let t3 = i42df9b8a8d868343(l, lid0, live, x0, x1, 2u32);
	(x2.wrapping_add((x8.wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(((x0.wrapping_add((t3 as u64) as usize) as *const u32).read_unaligned() as i32).wrapping_mul(x4) as u32);
	if ((x5) != (4294967295u32)) {
		(x2.wrapping_add((x8.wrapping_add(4u32.wrapping_mul(4u32.wrapping_add(x5))) as u64) as usize) as *mut u32).write_unaligned(x6);
	}
}

/// `sk_register`.
pub(super) unsafe fn i8023114378e37f59(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> R<2> {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x2 = 32u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if x2 > 0u32 { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let t2 = splat(32u32);
		let t3 = x1 * t2;
		let t4 = splat(x2);
		let t5 = t3 + t4;
		let t6 = splat(1u32);
		let t7 = t5 - t6;
		let t8 = ix_on(t0, t7);
		let t9 = x0.wrapping_add(51536usize) as *const u32;
		let mut t10 = Z2;
		let t11 = words2(t8);
		t10 = ldj_u32(|j| t9.add(t11[j] as usize) as *const u8);
		let t12 = Z2;
		let t13 = cgt_r(t10, t12);
		let t14 = t0 & t13;
		{
			let t15 = splat((x2 as u8) as u32);
			res = bsl_r(t14, t15, res);
			live = live & !t14;
		}
		let t16 = t0 & live;
		let t17 = x2;
		x2 = x2.wrapping_sub(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t18 = splat(0u8 as u32);
		res = bsl_r(live, t18, res);
		live = live & !live;
	}
	res
}

/// `ch_pv_key`.
pub(super) unsafe fn i808c742637b2f003(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2b: *const u8, x2i: u32, x3: R<2>, x4: &mut R<4>, x5: &mut R<4>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(4294967294u32);
	let t1 = ceq_r(x3, t0);
	let t2 = live & t1;
	if any(&t2) {
		let t3 = iota(x2i);
		let t4 = ix_on(t2, t3);
		let t5 = ld_u32(x2b.wrapping_add(32u64 as usize) as *const u8, t4, 128);
		let t6: R<4>;
		let t7 = bits(&t2);
		if t7.count_ones() <= 2 {
			let t8 = words4(x1);
			let t9 = words2(t5);
			let mut t10 = [0u32; 16];
			let mut t11 = t7;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = if359ff6b56e8e44a(l, lid0, splat(u32::MAX), ((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, t9[j]);
				let t13: u64 = t12 as u64;
				t10[j] = t13 as u32;
				t10[8 + j] = (t13 >> 32) as u32;
			}
			t6 = regs4(t10);
		} else {
			t6 = i1e933406717761bf(l, lid0, t2, x1, t5);
		}
		(*(core::ptr::addr_of_mut!(*x4) as *mut [R<4>; 1]))[0] = bsl_w(t2, t6, (*(core::ptr::addr_of_mut!(*x4) as *mut [R<4>; 1]))[0]);
		let t14 = splat64(((-2i32) as i64) as u64);
		(*(core::ptr::addr_of_mut!(*x5) as *mut [R<4>; 1]))[0] = bsl_w(t2, t14, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<4>; 1]))[0]);
		live = live & !t2;
	}
	if any(&live) {
		let t15 = i13051206617fb895(l, lid0, live, x0, x3);
		(*(core::ptr::addr_of_mut!(*x4) as *mut [R<4>; 1]))[0] = bsl_w(live, t15, (*(core::ptr::addr_of_mut!(*x4) as *mut [R<4>; 1]))[0]);
		let t16 = i01879d3765351561(l, lid0, live, x0, x3);
		(*(core::ptr::addr_of_mut!(*x5) as *mut [R<4>; 1]))[0] = bsl_w(live, t16, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<4>; 1]))[0]);
	}
}

/// `sk_register`.
pub(super) unsafe fn i80c36ebfa4a2e5c8(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u8 {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u8 = 0;
	if !any(&live) { return res; }
	x2 = 32u32;
	't0: loop {
		if !(x2 > 0u32) { break; }
		if (((x0.wrapping_add(51536usize).wrapping_add(((((((x1).wrapping_mul(32u32)).wrapping_add(x2)).wrapping_sub(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) > (0u32)) {
			res = x2 as u8;
			return res;
		}
		let t1 = x2;
		x2 = x2.wrapping_sub(1u32);
	}
	res = 0u8;
	return res;
}

/// `sk_log2_q30`.
pub(super) unsafe fn i80d8433f1d113168(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: R<2>) -> R<4> {
	let mut x4: u32 = 0;
	let [mut x1, mut x2, mut x3] = [Z4; 3];
	let mut live = k;
	let mut res = Z4;
	let t0: R<2> = lo(x0i);
	let t1 = splat64(x0b as usize as u64) + cat_w(t0, Z2);
	let t2 = cat_w(lo(t1), hi(t1));
	let t3 = i0cfeab65699c236e(l, lid0, live, t2);
	let t4: R<2> = lo(t3);
	x1 = splat64(63u64) - cat_w(t4, Z2);
	let t5: R<2> = lo(x0i);
	let t6 = splat64(x0b as usize as u64) + cat_w(t5, Z2);
	let t7 = cat_w(lo(t6), hi(t6));
	let t8 = shl64(t7, 30u64 as u32);
	let t9: R<2> = lo(x1);
	x2 = shrv64(t8, t9);
	x3 = splat64(0u64);
	x4 = 0u32;
	loop {
		if !(x4 < 30u32) { break; }
		let t10 = x2 * x2;
		x2 = shr64(t10, 30u64 as u32);
		x3 = shl64(x3, 1u64 as u32);
		let t11 = ge64(x2, splat64(1u64.wrapping_shl(31u64 as u32)));
		let t12 = live & t11;
		{
			let t13 = shr64(x2, 1u64 as u32);
			x2 = bsl_w(t12, t13, x2);
			let t14 = x3 | splat64(1u64);
			x3 = bsl_w(t12, t14, x3);
		}
		let t15 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t16 = shl64(x1, 30u64 as u32);
	res = t16 | x3;
	return res;
}

/// `ranged_get`.
pub(super) unsafe fn i80d994ca27dbd6c7(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<4> {
	let [mut x5, mut x6] = [Z2; 2];
	let [mut x3, mut x4, mut x7, mut x8] = [Z4; 4];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = i1c43e472eaa43ec5(l, lid0, live, x0, t0, 4u32);
	let t2: R<2> = lo(t1);
	let t3 = x0 + cat_w(t2, Z2);
	let t4 = splat(24u32);
	let t5 = x2 * t4;
	let t6: R<2> = lo(t5);
	x3 = t3 + cat_w(t6, Z2);
	let t7 = addrs_w(x3, live);
	let t8 = splat(16u32);
	let t9 = i1c43e472eaa43ec5(l, lid0, live, x3, t8, 8u32);
	let t10: R<2> = lo(t9);
	x4 = x3 + cat_w(t10, Z2);
	let t11 = addrs_w(x4, live);
	x5 = R(core::array::from_fn(|r| vshlq_u32(x1[r], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))));
	let t12 = splat(4095u32);
	x6 = x1 & t12;
	let t13 = x3 + splat64(8u64);
	let t14: [usize; 8] = core::array::from_fn(|j| t7[j].wrapping_add(8u64 as u64 as usize));
	let t15 = ldj_u32(|j| (t14[j] as *const u8) as *const u8);
	let t16 = splat(1u32);
	let t17 = ceq_r(t15, t16);
	let t18 = live & t17;
	if any(&t18) {
		let t19 = splat(64u32);
		let t20 = x5 * t19;
		let t21: R<2> = lo(t20);
		let t22 = x4 + cat_w(t21, Z2);
		let t23: R<4>;
		let t24 = bits(&t18);
		if t24.count_ones() <= 2 {
			let t25 = words4(t22);
			let t26 = words2(x6);
			let mut t27 = [0u32; 16];
			let mut t28 = t24;
			while t28 != 0 {
				let j = t28.trailing_zeros() as usize;
				t28 &= t28 - 1;
				let t29 = i858d8ff0e83197a8(l, lid0, splat(u32::MAX), ((t25[8 + j] as u64) << 32 | t25[j] as u64) as u64 as usize as *const u8, t26[j]);
				let t30: u64 = t29 as u64;
				t27[j] = t30 as u32;
				t27[8 + j] = (t30 >> 32) as u32;
			}
			t23 = regs4(t27);
		} else {
			t23 = i9429ea1a8ac414d9(l, lid0, t18, t22, x6);
		}
		res = bsl_w(t18, t23, res);
		live = live & !t18;
	}
	if any(&live) {
		let t31 = splat(2u32);
		let t32 = t31 * x5;
		let t33 = splat(64u32);
		let t34 = t32 * t33;
		let t35: R<2> = lo(t34);
		let t36 = x4 + cat_w(t35, Z2);
		let t37: R<4>;
		let t38 = bits(&live);
		if t38.count_ones() <= 2 {
			let t39 = words4(t36);
			let t40 = words2(x6);
			let mut t41 = [0u32; 16];
			let mut t42 = t38;
			while t42 != 0 {
				let j = t42.trailing_zeros() as usize;
				t42 &= t42 - 1;
				let t43 = i858d8ff0e83197a8(l, lid0, splat(u32::MAX), ((t39[8 + j] as u64) << 32 | t39[j] as u64) as u64 as usize as *const u8, t40[j]);
				let t44: u64 = t43 as u64;
				t41[j] = t44 as u32;
				t41[8 + j] = (t44 >> 32) as u32;
			}
			t37 = regs4(t41);
		} else {
			t37 = i9429ea1a8ac414d9(l, lid0, live, t36, x6);
		}
		x7 = t37;
		let t45 = t31 * x5;
		let t46 = t45 + t16;
		let t47 = t46 * t33;
		let t48: R<2> = lo(t47);
		let t49 = x4 + cat_w(t48, Z2);
		let t50: R<4>;
		let t51 = bits(&live);
		if t51.count_ones() <= 2 {
			let t52 = words4(t49);
			let t53 = words2(x6);
			let mut t54 = [0u32; 16];
			let mut t55 = t51;
			while t55 != 0 {
				let j = t55.trailing_zeros() as usize;
				t55 &= t55 - 1;
				let t56 = i858d8ff0e83197a8(l, lid0, splat(u32::MAX), ((t52[8 + j] as u64) << 32 | t52[j] as u64) as u64 as usize as *const u8, t53[j]);
				let t57: u64 = t56 as u64;
				t54[j] = t57 as u32;
				t54[8 + j] = (t57 >> 32) as u32;
			}
			t50 = regs4(t54);
		} else {
			t50 = i9429ea1a8ac414d9(l, lid0, live, t49, x6);
		}
		x8 = t50;
		let t58 = x3 + splat64(4u64);
		let t59: [usize; 8] = core::array::from_fn(|j| t7[j].wrapping_add(4u64 as u64 as usize));
		let t60 = ldj_u32(|j| (t59[j] as *const u8) as *const u8);
		let t61: R<2> = lo(t60);
		let t62 = shlv64(x7, t61);
		let t63 = t62 | x8;
		res = bsl_w(live, t63, res);
		live = live & !live;
	}
	res
}

/// `st_col`.
#[inline]
pub(super) unsafe fn i810d499c41928af9(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = x0.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(x1))));
	return res;
}

/// `wave_source_count_inner`.
pub(super) unsafe fn i811754538de41993(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		x13 = i5c42c030236a75e3(l, lid0, live, x11, t11, x12, x10, (arg2 as *const u32).read_unaligned(), 1u32);
		let t12 = splat(4294967295u32);
		let t13 = ceq_r(x13, t12);
		let t14 = live & t13;
		{
			live = live & !t14;
		}
		if any(&live) {
			let t15 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t16 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t17 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(18u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t18 = ibd9704073a446717(l, lid0, live, arg1, t15, t16, 8u32, (arg2.wrapping_add(12usize) as *const u32).read_unaligned(), (arg2.wrapping_add(8usize) as *const u32).read_unaligned(), t17);
			let t19 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t20 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t21 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t22 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x15 = i09beb5125d7c2441(l, lid0, live, arg0, x11, t19, t20, t21, t22, t18.as_ptr(), x12, x10, x13, 1u32);
			let t23 = splat(268435456u32);
			let t24 = t23 | x15;
			let t25 = splat64(x12 as usize as u64);
			let t26 = splat(3u32);
			let t27 = i3440cf059c1b5924(l, lid0, live, t25, t0, t26);
			let t28 = words2(t27);
			stj_u32(live, t24, |j| (x12 as *mut u8).add(t28[j] as usize * 1));
		}
	}
}

/// `ukl_atomic_cas`.
#[inline]
pub(super) unsafe fn i813e3ae44051dae3(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let mut t0 = [0u32; 8];
	let t1 = words2(live);
	for j in 0..8 { if t1[j] != 0 { t0[j] = AtomicU32::from_ptr(x0 as *mut u32).compare_exchange(x1 as u32, x2 as u32, Relaxed, Relaxed).unwrap_or_else(|x| x) as u32; } }
	res = R([vld1q_u32(t0.as_ptr().add(0)), vld1q_u32(t0.as_ptr().add(4))]);
	return res;
}

/// `scan_gather`.
pub(super) unsafe fn i81449de98578a493(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<2>, x3: R<2>, x4: u32, x5: *const u8, x6: u32, x7: u32, arg8: *const u8) -> u64 {
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x15: u32 = 0;
	let [mut x13, mut x14_0, mut x14_4] = [Z2; 3];
	let mut live = k;
	let mut res: u64 = 0;
	if !any(&live) { return res; }
	x9 = 0u32;
	let t0 = splat(x4);
	x10 = ie582e0d07ffefe09(l, lid0, live, t0, x6, arg8);
	x11 = ie582e0d07ffefe09(l, lid0, live, x3, x6, arg8);
	loop {
		let mut t1: bool = x9 < x7;
		if t1 {
			t1 = x10 < x11;
		}
		if !t1 { break; }
		x12 = x6.wrapping_add(x10);
		let t2 = iota(x12);
		let t3 = clt_r(t2, x3);
		let t4 = live & t3;
		let mut t5: R<2> = t3;
		if any(&t4) {
			let t6: R<2>;
			let t7 = bits(&t4);
			if t7.count_ones() <= 2 {
				let t8 = words2(x2);
				let mut t9 = [0u32; 8];
				let mut t10 = t7;
				while t10 != 0 {
					let j = t10.trailing_zeros() as usize;
					t10 &= t10 - 1;
					let t11 = id24ae86ab81fe725(l, lid0, x0, x1, t8[j], x12.wrapping_add(j as u32));
					t9[j] = if t11 { u32::MAX } else { 0 };
				}
				t6 = regs2(t9);
			} else {
				t6 = icd652ada8d801c58(l, lid0, t4, x0, x1, x2, t2);
			}
			t5 = bsl_r(t4, t6, t5);
		}
		x13 = t5;
		let mut t12 = Z2;
		let t13 = live & x13;
		let t14 = live & !x13;
		{
			let t15 = splat(1u32);
			t12 = bsl_r(t13, t15, t12);
		}
		{
			let t16 = Z2;
			t12 = bsl_r(t14, t16, t12);
		}
		let t17 = i0f499d605d2cc203(l, lid0, live, t12, x6, x7, arg8);
		let t18 = iota(0u32);
		let t19 = ix_on(live, t18);
		x14_0 = ld_u32((t17.as_ptr() as *const u8) as *const u8, t19, 8);
		let t20 = ix_on(live, t18);
		x14_4 = ld_u32((t17.as_ptr() as *const u8).wrapping_add(4) as *const u8, t20, 8);
		let t21 = splat(x9);
		let t22 = t21 + x14_0;
		let t23 = splat(x7);
		let t24 = clt_r(t22, t23);
		let t25 = x13 & t24;
		let t26 = live & t25;
		{
			let t27 = splat(x9);
			let t28 = t27 + x14_0;
			let t29 = words2(t28);
			stj_u32(t26, t2, |j| (x5 as *mut u32).add(t29[j] as usize) as *mut u8);
		}
		let t30 = splat(x9);
		let t31 = t30 + x14_0;
		let t32 = splat(x7);
		let t33 = cge_r(t31, t32);
		let t34 = x13 & t33;
		let mut t35 = Z2;
		let t36 = live & t34;
		let t37 = live & !t34;
		{
			t35 = bsl_r(t36, t2, t35);
		}
		{
			let t38 = splat(4294967295u32);
			t35 = bsl_r(t37, t38, t35);
		}
		x15 = i2e0b654f51d69200(l, lid0, live, t35, x6, x7, arg8);
		let t39: u32;
		if ((x15) != (4294967295u32)) {
			t39 = x15;
		} else {
			let t40: u32;
			if (((x10).wrapping_add(x7)) < (x11)) {
				t40 = x10.wrapping_add(x7);
			} else {
				t40 = x11;
			}
			t39 = t40;
		}
		let t41 = splat(t39);
		x10 = ie582e0d07ffefe09(l, lid0, live, t41, x6, arg8);
		let t42 = splat(x9);
		let t43 = t42 + x14_4;
		let t44 = splat(x7);
		let t45 = clt_r(t43, t44);
		let mut t46 = Z2;
		let t47 = live & t45;
		let t48 = live & !t45;
		{
			let t49 = splat(x9);
			let t50 = t49 + x14_4;
			t46 = bsl_r(t47, t50, t46);
		}
		{
			let t51 = splat(x7);
			t46 = bsl_r(t48, t51, t46);
		}
		x9 = ie582e0d07ffefe09(l, lid0, live, t46, x6, arg8);
	}
	i07563fa947a53de0(l, lid0, live);
	res = (x10 as u64).wrapping_shl(32u64 as u32) | (x9 as u64);
	return res;
}

/// `wv_xknown`.
pub(super) unsafe fn i815c852c082d6460(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: u32) -> R<2> {
	let [mut x3, mut x4] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(x2);
	x3 = ia1359a0fdae0f49b(l, lid0, live, x1, t0);
	let t1 = iota(x0i);
	let t2 = ix_on(live, t1);
	let t3 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t2, 120);
	let t4: R<2> = lo(x3);
	let t5 = t3 + cat_w(t4, Z2);
	x4 = lda_u32(t5, live);
	let t6 = splat(1u32);
	let t7 = ceq_r(x4, t6);
	let t8 = live & t7;
	if any(&t8) {
		let t9: R<2>;
		let t10 = bits(&t8);
		if t10.count_ones() <= 2 {
			let mut t11 = [0u32; 8];
			let mut t12 = t10;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = ib88a51519cfe81f0(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), x2);
				t11[j] = vgetq_lane_u32::<0>(t13[0]);
			}
			t9 = regs2(t11);
		} else {
			t9 = icadaa54a69ffa514(l, lid0, t8, x0b, x0i, x2);
		}
		let t14 = splat(4294967295u32);
		let t15 = cne_r(t9, t14);
		res = bsl_r(t8, t15, res);
		live = live & !t8;
	}
	if any(&live) {
		let t16 = splat(2u32);
		let t17 = ceq_r(x4, t16);
		let t18 = ix_on(live, t1);
		let t19 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t18, 120);
		let t20 = splat(4u32);
		let t21 = x3 + t20;
		let t22: R<2> = lo(t21);
		let t23 = t19 + cat_w(t22, Z2);
		let t24 = lda_u32(t23, live);
		let t25 = splat(255u32);
		let t26 = t24 & t25;
		let t27 = ix_on(live, t1);
		let t28 = ld_u32(x0b.wrapping_add(96u64 as usize) as *const u8, t27, 120);
		let t29 = ceq_r(t26, t28);
		let t30 = t17 & t29;
		let t31 = live & t30;
		{
			let t32 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t31, t32, res);
			live = live & !t31;
		}
		if any(&live) {
			let t33 = ix_on(live, t1);
			let t34 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t33, 120);
			let t35: R<2>;
			let t36 = bits(&live);
			if t36.count_ones() <= 2 {
				let t37 = words4(t34);
				let t38 = words2(x3);
				let mut t39 = [0u32; 8];
				let mut t40 = t36;
				while t40 != 0 {
					let j = t40.trailing_zeros() as usize;
					t40 &= t40 - 1;
					let t41 = ib45829c242896b34(l, lid0, splat(u32::MAX), ((t37[8 + j] as u64) << 32 | t37[j] as u64) as usize as *const u8, t38[j]);
					t39[j] = if t41 { u32::MAX } else { 0 };
				}
				t35 = regs2(t39);
			} else {
				t35 = i6fc59f1b4ef46230(l, lid0, live, t34, x3);
			}
			res = bsl_r(live, t35, res);
			live = live & !live;
		}
	}
	res
}

/// `ord_passes`.
pub(super) unsafe fn i81a1ec6efbb41758(l: &Launch, lid0: u32, k: R<2>, x0: u32) -> u32 {
	let mut x1: u32 = 0;
	let mut x2: u64 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x1 = 0u32;
	x2 = 64u64;
	loop {
		if !(x2 < (x0 as u64)) { break; }
		let t0 = x1;
		x1 = x1.wrapping_add(1u32);
		x2 = x2.wrapping_mul(16u64);
	}
	res = x1;
	return res;
}

/// `member_kills_n`.
pub(super) unsafe fn i81b359a77dc94dac(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
    let a0: bool = (x0.wrapping_add(64usize) as *const bool).read_unaligned();
    let a1: u32 = (x0.wrapping_add(48usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a3: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if a0 {
		t0 = a1.wrapping_sub(a2);
	} else {
		let t1 = i75e0822080ef6781(l, lid0, live, a3);
		let t2 = i155e2e3d3c310fd2(l, lid0, live, a3);
		t0 = t1.wrapping_sub(t2);
	}
	res = t0;
	return res;
}

/// `clif_f16_columns`.
#[inline]
pub(super) unsafe fn i81d4b4ae07135b6b(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = iac9fa283c5a82b22(l, lid0, live, x0, x1, 20u32.wrapping_add(4u32.wrapping_mul(x2)));
	return res;
}

/// `consolidate_segments_inner`.
pub(super) unsafe fn i8202dff7d8dd47fa(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = i7761051ecbad1227(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t14, 48);
		let t16 = ia57580007c500a69(l, lid0, live, t12, t15);
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		i205e1cb4f68ef3ae(l, lid0, live, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x10);
	}
}

/// `runs_slot`.
#[inline]
pub(super) unsafe fn i82bd232b6bfb46f6(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x0.wrapping_add(608usize) as *const u64).read_unaligned().wrapping_add(4u32.wrapping_mul(x1) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `sk_hash`.
#[inline]
pub(super) unsafe fn i82d5e9f9a24ae36f(l: &Launch, lid0: u32, k: R<2>, x0: i64) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	res = i8e2182a05471c889(l, lid0, live, 0u64 as u64 as usize as *const u8, 0u32, x0 as u64);
	return res;
}

/// `runs_set`.
pub(super) unsafe fn i82f47eb9807485e2(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<4>) {
	let mut x4 = Z4;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(8u32);
	let t1 = t0 * x2;
	let t2 = splat(472u32);
	let t3 = t2 + t1;
	let t4: R<2> = lo(t3);
	let t5 = x0 + cat_w(t4, Z2);
	x4 = lda_u64(t5, live);
	let t6 = splat(376u32);
	let t7 = t6 + x2;
	let t8: R<2> = lo(t7);
	let t9 = x0 + cat_w(t8, Z2);
	let t10 = lda_u8(t9, live);
	let t11 = Z2;
	let t12 = cne_r(t10, t11);
	let t13 = t12 & live;
	if any(&t13) {
		let t14 = t0 * x1;
		let t15: R<2> = lo(t14);
		let t16 = x4 + cat_w(t15, Z2);
		let t17 = x0 + t16;
		sta_u64(t17, live, x3);
	} else {
		let t18: R<2> = lo(x3);
		let t19 = splat(4u32);
		let t20 = t19 * x1;
		let t21: R<2> = lo(t20);
		let t22 = x4 + cat_w(t21, Z2);
		let t23 = x0 + t22;
		sta_u32(t23, live, t18);
	}
}

/// `wv_px_first`.
pub(super) unsafe fn i82fab63c310d2a14(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32, x5: u32) -> R<2> {
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x7 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x6 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if x6 <= x3 { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let t2: R<2>;
		let t3 = bits(&t0);
		if t3.count_ones() <= 2 {
			let mut t4 = [0u32; 8];
			let mut t5 = t3;
			while t5 != 0 {
				let j = t5.trailing_zeros() as usize;
				t5 &= t5 - 1;
				let t6 = i41c38be3e37bfd23(l, lid0, splat(u32::MAX), x0, x6);
				t4[j] = t6;
			}
			t2 = regs2(t4);
		} else {
			let t7 = i41c38be3e37bfd23(l, lid0, t0, x0, x6);
			t2 = splat(t7);
		}
		let t8: R<2>;
		let t9 = bits(&t0);
		if t9.count_ones() <= 2 {
			let t10 = words2(t2);
			let mut t11 = [0u32; 8];
			let mut t12 = t9;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = i5360d3009e6c665d(l, lid0, splat(u32::MAX), x0, t10[j]);
				t11[j] = t13;
			}
			t8 = regs2(t11);
		} else {
			let t14 = splat64(x0 as usize as u64);
			t8 = ic4722b9aa74024dd(l, lid0, t0, t14, t2);
		}
		let t15 = splat(24u32);
		let t16 = t8 + t15;
		let t17 = ix_on(t0, t16);
		x7 = ld_u32(x0 as *const u8, t17, 1);
		x8 = 1u32;
		let mut t18 = t0;
		loop {
			let t19 = splat(x8);
			let t20 = clt_r(t19, x7);
			let mut t21: bool = x6 < x3;
			if !t21 {
				t21 = x8 < x4;
			}
			let t22 = splat(if t21 { u32::MAX } else { 0 });
			let t23 = t20 & t22;
			t18 = t18 & t23;
			if !any(&t18) { break; }
			let t24: R<2>;
			let t25 = bits(&t18);
			if t25.count_ones() <= 2 {
				let mut t26 = [0u32; 8];
				let mut t27 = t25;
				while t27 != 0 {
					let j = t27.trailing_zeros() as usize;
					t27 &= t27 - 1;
					let t28 = i4fbac0142d7a0b01(l, lid0, splat(u32::MAX), x0, x1, x2, x6, x8);
					t26[j] = vgetq_lane_u32::<0>(t28[0]);
				}
				t24 = regs2(t26);
			} else {
				t24 = i4fbac0142d7a0b01(l, lid0, t18, x0, x1, x2, x6, x8);
			}
			let t29 = splat(x5);
			let t30 = ceq_r(t24, t29);
			let t31 = t18 & t30;
			{
				let t32 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t31, t32, res);
				live = live & !t31;
			}
			let t33 = t18 & live;
			let t34 = x8;
			x8 = x8.wrapping_add(1u32);
			t18 = t18 & live;
		}
		let t35 = t0 & live;
		let t36 = x6;
		x6 = x6.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t37 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t37, res);
		live = live & !live;
	}
	res
}

/// `clif_t_hop`.
pub(super) unsafe fn i82fb0a6a0a57f8c2(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x2 + x3;
	let t1 = splat(1u32);
	let t2 = x2 + t1;
	let t3 = i5e81ecd502428075(l, lid0, live, t0, t2);
	let t4 = x1 + splat64((4u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t5 = lda_u32(t4, live);
	let t6 = if09668606600aa7b(l, lid0, live, t3, t5);
	let t7 = x2 + t1;
	res = i5e81ecd502428075(l, lid0, live, t6, t7);
	return res;
}

/// `wv_run_get`.
#[inline]
pub(super) unsafe fn i831563435a69735f(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: *const u8, x2: R<2>, x3: R<2>, x4: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = iff24b5ab0e9fa887(l, lid0, live, x0, x1, x2);
	let t1 = splat(268435455u32);
	let t2 = x3 & t1;
	res = i1c5ec8f209decd30(l, lid0, live, t0, t2, x4);
	return res;
}

/// `clif_f16_start`.
pub(super) unsafe fn i83c91bf0d058a1d6(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i8761ef5d4acfda15(l, lid0, live, x0, x1, x2);
	let t1 = x1 + splat64((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t2 = lda_u32(t1, live);
	res = if09668606600aa7b(l, lid0, live, t0, t2);
	return res;
}

/// `enc_first_field`.
#[inline]
pub(super) unsafe fn i84708bc6268f454b(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = (x0 as u64).wrapping_mul(64u64).checked_div(x1 as u64).unwrap_or(0) as u32;
	return res;
}

/// `intern_made_hash_items_inner`.
pub(super) unsafe fn i84a944545b0bd9e0(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i6de3f7c1bbefd496(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i6de3f7c1bbefd496(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `k0_relation`.
pub(super) unsafe fn i84d31ea10e7221d1(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 36], x1: R<2>, x2: &mut R<4>, x3: &mut R<2>) -> R<2> {
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = i860bfbfeb8515542(l, lid0, live, &mut (*x0), x1, 7u32);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x4, t0);
	let t2 = live & t1;
	if any(&t2) {
		let mut t3 = t2;
		loop {
			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t3, x1, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
			let t4 = splat(3u32);
			res = bsl_r(t3, t4, res);
			live = live & !t3;
			t3 = t3 & live;
			if any(&t3) {
				let t5 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				t3 = t3 & t5;
			}
			if !any(&t3) { break; }
		}
	}
	if any(&live) {
		let t6 = ide7203f96e6b3b64(l, lid0, live, &mut (*x0), x4);
		(*(core::ptr::addr_of_mut!(*x2) as *mut [R<4>; 1]))[0] = bsl_w(live, t6, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<4>; 1]))[0]);
		res = bsl_r(live, t0, res);
		live = live & !live;
	}
	res
}

/// `text_it`.
pub(super) unsafe fn i84e508317d5a7390(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> [[u8; 40]; 8] {
	let mut x1_28: u32 = 0;
	let mut x1_32: u32 = 0;
	let mut x1_36: u32 = 0;
	let [mut x1_0, mut x1_4, mut x1_8, mut x1_12, mut x1_16, mut x1_20, mut x1_24] = [Z2; 7];
	let mut live = k;
	let mut res: [[u8; 40]; 8] = [[0u8; 40]; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x1_0 = ld_u32(x0b as *const u8, t1, 32);
	let t2 = ix_on(live, t0);
	x1_4 = ld_u32(x0b.wrapping_add(4) as *const u8, t2, 32);
	let t3 = ix_on(live, t0);
	x1_8 = ld_u32(x0b.wrapping_add(8) as *const u8, t3, 32);
	let t4 = ix_on(live, t0);
	x1_12 = ld_u32(x0b.wrapping_add(12) as *const u8, t4, 32);
	let t5 = ix_on(live, t0);
	x1_16 = ld_u32(x0b.wrapping_add(16) as *const u8, t5, 32);
	let t6 = ix_on(live, t0);
	x1_20 = ld_u32(x0b.wrapping_add(20) as *const u8, t6, 32);
	let t7 = ix_on(live, t0);
	x1_24 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t7, 32);
	x1_28 = 0u32;
	x1_32 = 0u32;
	x1_36 = 0u32;
	let mut t8 = [[0u8; 40]; 8];
	let t9 = words2(x1_0);
	let t10 = words2(x1_4);
	let t11 = words2(x1_8);
	let t12 = words2(x1_12);
	let t13 = words2(x1_16);
	let t14 = words2(x1_20);
	let t15 = words2(x1_24);
	for j in 0..8 { (t8[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t9[j]); (t8[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t10[j]); (t8[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t11[j]); (t8[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t12[j]); (t8[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t13[j]); (t8[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t14[j]); (t8[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t15[j]); (t8[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x1_28); (t8[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x1_32); (t8[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(x1_36); }
	for j in 0..8 { { res[j] = (((t8.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40)) as *const [u8; 40]).read_unaligned(); } }
	return res;
}

/// `atoms_end`.
pub(super) unsafe fn i85189773dee835a0(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = ib161abb0e61ee47a(l, lid0, live, x0, 64u32, 8u32);
	let t1 = splat(8u32);
	let t2 = t1 * x1;
	let t3 = splat(t0);
	let t4 = t3 + t2;
	let t5 = ix_on(live, t4);
	res = ld_u32(a0 as *const u8, t5, 1);
	return res;
}

/// `desc_row`.
pub(super) unsafe fn i851c09288cf0ff52(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
	let [mut x2, mut x4, mut x5, mut x6] = [Z2; 4];
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = addrs_w(x0, live);
	x2 = ldj_u32(|j| (t0[j] as *const u8) as *const u8);
	let t1 = x0 + splat64(8u64);
	let t2: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(8u64 as u64 as usize));
	x3 = t1;
	let t3 = addrs_w(x3, live);
	x4 = Z2;
	x5 = x2;
	loop {
		let t4 = clt_r(x4, x5);
		let t5 = t4 & live;
		if !any(&t5) { break; }
		let t6 = x4 + x5;
		x6 = R(core::array::from_fn(|r| vshlq_u32(t6[r], vdupq_n_s32(-1))));
		let t7: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(x6[r])));
		let t8: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(x6[r])));
		let t9 = cat_w(t7, t8);
		let t10 = x3 + t9;
		let t11 = lda_u32(t10, live);
		let t12 = clt_r(t11, x1);
		let t13 = t12 & live;
		if any(&t13) {
			let t14 = splat(1u32);
			x4 = x6 + t14;
		} else {
			x5 = x6;
		}
	}
	let t15 = clt_r(x4, x2);
	let t16: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(x4[r])));
	let t17: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(x4[r])));
	let t18 = cat_w(t16, t17);
	let t19 = x3 + t18;
	let t20 = lda_u32(t19, live);
	let t21 = ceq_r(t20, x1);
	let t22 = t15 & t21;
	let mut t23 = Z4;
	let t24 = live & t22;
	let t25 = live & !t22;
	{
		let t26: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(x4[r])));
		let t27: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(x4[r])));
		let t28 = cat_w(t26, t27);
		let t29 = x3 + t28;
		t23 = bsl_w(t24, t29, t23);
	}
	{
		let t30 = splat64(0u64);
		t23 = bsl_w(t25, t30, t23);
	}
	res = t23;
	return res;
}

/// `consolidate_ranges_items_inner`.
pub(super) unsafe fn i851cadab31e49571(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ie002853f2fa487ed(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ie002853f2fa487ed(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `wv_count_before`.
pub(super) unsafe fn i851e9d3568c214b0(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: R<2>, x4: R<2>, x5: R<2>) -> R<4> {
	let [mut x6, mut x7] = [Z2; 2];
	let mut live = k;
	let mut res = Z4;
	let t0 = splat64(x1 as usize as u64);
	x6 = iac98e9ce7091c25a(l, lid0, live, t0, x5, 2u32);
	x7 = i085c362a2c90aa67(l, lid0, live, arg0, x2, x3, x4, x6);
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

/// `wv_xemit`.
pub(super) unsafe fn i855e1c2692ab0c5d(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: R<2>, x4: R<4>, x5: R<2>, x6: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = ne64(x4, splat64(0u64));
	let t1 = live & t0;
	if any(&t1) {
		let t2 = iota(x0i);
		let t3 = ix_on(t1, t2);
		let t4 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t3, 120);
		let t5 = ix_on(t1, t2);
		let t6 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t5, 120);
		let t7 = x5 + x6;
		let t8 = ix_on(t1, t2);
		let t9 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t8, 120);
		let t10: R<2>;
		let t11 = bits(&t1);
		if t11.count_ones() <= 2 {
			let t12 = words4(t9);
			let t13 = words2(x1);
			let mut t14 = [0u32; 8];
			let mut t15 = t11;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = ia8c1ceacce0f0c69(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, t13[j]);
				t14[j] = t16;
			}
			t10 = regs2(t14);
		} else {
			t10 = ic0feac778f5355a9(l, lid0, t1, t9, x1);
		}
		let t17 = bits(&t1);
		if t17.count_ones() <= 2 {
			let t18 = words4(t4);
			let t19 = words2(t6);
			let t20 = words4(x4);
			let t21 = words2(t7);
			let t22 = words2(x3);
			let t23 = words2(t10);
			let t24 = words2(x2);
			let mut t25 = t17;
			while t25 != 0 {
				let j = t25.trailing_zeros() as usize;
				t25 &= t25 - 1;
				i801f0b8e448c8dac(l, lid0, splat(u32::MAX), ((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j], ((t20[8 + j] as u64) << 32 | t20[j] as u64) as usize as *const u8, t21[j], t22[j] as i32, t23[j], t24[j]);
			}
		} else {
			i3256699002eb6545(l, lid0, t1, t4, t6, x4, t7, x3, t10, x2);
		}
	}
	let t26 = splat(1u32);
	res = x6 + t26;
	return res;
}

/// `ch_pv_head_rel`.
pub(super) unsafe fn i85821e166e0294cb(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32) -> R<4> {
	let [mut x2, mut x3] = [Z2; 2];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x1b.wrapping_add(28u64 as usize) as *const u8, t1, 128);
	let t3 = Z2;
	let t4 = ceq_r(t2, t3);
	let t5 = live & t4;
	if any(&t5) {
		let t6 = ix_on(t5, t0);
		let t7 = ld_u64(x1b.wrapping_add(16u64 as usize) as *const u8, t6, 128);
		res = bsl_w(t5, t7, res);
		live = live & !t5;
	}
	if any(&live) {
		let t8 = ix_on(live, t0);
		let t9 = ld_u32(x1b.wrapping_add(32u64 as usize) as *const u8, t8, 128);
		let t10: R<2>;
		let t11 = bits(&live);
		if t11.count_ones() <= 2 {
			let t12 = words2(t9);
			let mut t13 = [0u32; 8];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), x0, t12[j], 8u32);
				t13[j] = t15;
			}
			t10 = regs2(t13);
		} else {
			let t16 = splat64(x0 as usize as u64);
			t10 = i1d6107b802806e0e(l, lid0, live, t16, t9, 8u32);
		}
		x2 = t10;
		let t17 = ix_on(live, t0);
		let t18 = ld_u32(x1b.wrapping_add(32u64 as usize) as *const u8, t17, 128);
		let t19: R<2>;
		let t20 = bits(&live);
		if t20.count_ones() <= 2 {
			let t21 = words2(t18);
			let mut t22 = [0u32; 8];
			let mut t23 = t20;
			while t23 != 0 {
				let j = t23.trailing_zeros() as usize;
				t23 &= t23 - 1;
				let t24 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), x0, t21[j], 4u32);
				t22[j] = t24;
			}
			t19 = regs2(t22);
		} else {
			let t25 = splat64(x0 as usize as u64);
			t19 = i1d6107b802806e0e(l, lid0, live, t25, t18, 4u32);
		}
		x3 = t19;
		let t26 = ix_on(live, t0);
		let t27 = ld_u32(x1b.wrapping_add(28u64 as usize) as *const u8, t26, 128);
		let t28 = splat(1u32);
		let t29 = ceq_r(t27, t28);
		let t30 = live & t29;
		if any(&t30) {
			let t31 = ix_on(t30, t0);
			let t32 = ld_u32(x1b.wrapping_add(24u64 as usize) as *const u8, t31, 128);
			let t33: R<2>;
			let t34 = bits(&t30);
			if t34.count_ones() <= 2 {
				let t35 = words2(t32);
				let t36 = words2(x2);
				let mut t37 = [0u32; 8];
				let mut t38 = t34;
				while t38 != 0 {
					let j = t38.trailing_zeros() as usize;
					t38 &= t38 - 1;
					let t39 = i3d262e0f29fd5481(l, lid0, splat(u32::MAX), t35[j], t36[j], 2u32);
					t37[j] = t39;
				}
				t33 = regs2(t37);
			} else {
				let t40 = splat(2u32);
				t33 = i4b434390852ada62(l, lid0, t30, t32, x2, t40);
			}
			let t41 = cat_w(lo(t33), Z2);
			res = bsl_w(t30, t41, res);
			live = live & !t30;
		}
		if any(&live) {
			let t42 = ix_on(live, t0);
			let t43 = ld_u32(x1b.wrapping_add(24u64 as usize) as *const u8, t42, 128);
			let t44 = splat(3u32);
			let t45 = ceq_r(x3, t44);
			let t46 = splat(4u32);
			let t47 = ceq_r(x3, t46);
			let t48 = t45 | t47;
			let mut t49 = Z2;
			let t50 = live & t48;
			let t51 = live & !t48;
			{
				t49 = bsl_r(t50, t28, t49);
			}
			{
				t49 = bsl_r(t51, t3, t49);
			}
			let t52: R<2>;
			let t53 = bits(&live);
			if t53.count_ones() <= 2 {
				let t54 = words2(t43);
				let t55 = words2(x2);
				let t56 = words2(t49);
				let mut t57 = [0u32; 8];
				let mut t58 = t53;
				while t58 != 0 {
					let j = t58.trailing_zeros() as usize;
					t58 &= t58 - 1;
					let t59 = i3d262e0f29fd5481(l, lid0, splat(u32::MAX), t54[j], t55[j], t56[j]);
					t57[j] = t59;
				}
				t52 = regs2(t57);
			} else {
				t52 = i4b434390852ada62(l, lid0, live, t43, x2, t49);
			}
			let t60 = cat_w(lo(t52), Z2);
			res = bsl_w(live, t60, res);
			live = live & !live;
		}
	}
	res
}

/// `ic_get`.
pub(super) unsafe fn i858d8ff0e83197a8(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> i64 {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: i64 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u64 = 0;
	let mut x10: *const u8 = core::ptr::null();
	let mut x11: u32 = 0;
	let mut x12: u64 = 0;
	let mut x13: u64 = 0;
	let mut x14: u64 = 0;
	let mut x15: u32 = 0;
	let mut x16: u64 = 0;
	let mut x17: u64 = 0;
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add(0usize) as *const u32).read_unaligned();
	x3 = (x0.wrapping_add(4usize) as *const u32).read_unaligned();
	x4 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	x5 = (x0.wrapping_add(24usize) as *const i64).read_unaligned();
	if ((x2) == (0u32)) {
		res = x5;
		return res;
	}
	if ((x2) == (1u32)) {
		let t0 = i4d701c88fb99c125(l, lid0, live, x0);
		let t1 = i7f6e73bf88b6e7ad(l, lid0, live, x3);
		let t2 = i2227fffacd1c5c72(l, lid0, live, t0, (x1 as u64).wrapping_mul(x3 as u64), t1);
		res = x5.wrapping_add(t2 as i64);
		return res;
	}
	if ((x2) == (2u32)) {
		x6 = 0u32;
		x7 = (x0.wrapping_add(16usize) as *const u32).read_unaligned();
		loop {
			if !(x7.wrapping_sub(x6) > 1u32) { break; }
			x8 = x6.wrapping_add(x7).checked_div(2u32).unwrap_or(0);
			let t3 = ia8b423c11546ccb5(l, lid0, live, x0, x8);
			if ((t3) <= (x1)) {
				x6 = x8;
			} else {
				x7 = x8;
			}
		}
		let t4 = i4d701c88fb99c125(l, lid0, live, x0);
		let t5 = i7f6e73bf88b6e7ad(l, lid0, live, x3);
		let t6 = i2227fffacd1c5c72(l, lid0, live, t4, (x6 as u64).wrapping_mul(x3 as u64), t5);
		res = x5.wrapping_add(t6 as i64);
		return res;
	}
	if ((x2) == (3u32)) {
		let t7: u64;
		if ((x3) == (0u32)) {
			t7 = 0u64;
		} else {
			let t8 = i4d701c88fb99c125(l, lid0, live, x0);
			let t9 = i7f6e73bf88b6e7ad(l, lid0, live, x3);
			t7 = i2227fffacd1c5c72(l, lid0, live, t8, (x1 as u64).wrapping_mul(x3 as u64), t9);
		}
		x9 = t7;
		let t10 = i65def697ce86e620(l, lid0, live, x1, (x0.wrapping_add(32usize) as *const i64).read_unaligned());
		res = x5.wrapping_add(t10).wrapping_add((x0.wrapping_add(40usize) as *const i64).read_unaligned()).wrapping_add(x9 as i64);
		return res;
	}
	if ((x2) == (4u32)) {
		x10 = i29b115a976c7bf8e(l, lid0, live, x0);
		x11 = x1.wrapping_shr(7u32 as u32);
		let t11 = ic5274842bcb4f6c2(l, lid0, live, (x0.wrapping_add(16usize) as *const u32).read_unaligned() as u64, x3);
		x12 = t11.wrapping_mul(64u64);
		let t12 = i7f6e73bf88b6e7ad(l, lid0, live, x3);
		x13 = i2227fffacd1c5c72(l, lid0, live, x10, (x11 as u64).wrapping_mul(x3 as u64), t12);
		let t13 = i7f6e73bf88b6e7ad(l, lid0, live, x4);
		x14 = i2227fffacd1c5c72(l, lid0, live, x10, x12.wrapping_add((x11 as u64).wrapping_mul(x4 as u64)), t13);
		x15 = (x14 & 127u64) as u32;
		let t14 = i4d701c88fb99c125(l, lid0, live, x0);
		let t15 = i7f6e73bf88b6e7ad(l, lid0, live, x15);
		let t16: u64 = x14.wrapping_shr(7u64 as u32).wrapping_add(((x1 & 127u32) as u64).wrapping_mul(x15 as u64));
		x16 = i2227fffacd1c5c72(l, lid0, live, t14, t16, t15);
		res = x5.wrapping_add(x13 as i64).wrapping_add(x16 as i64);
		return res;
	}
	let t17 = i4d701c88fb99c125(l, lid0, live, x0);
	let t18 = i7f6e73bf88b6e7ad(l, lid0, live, x4);
	x17 = i2227fffacd1c5c72(l, lid0, live, t17, (x1 as u64).wrapping_mul(x4 as u64), t18);
	let t19 = i29b115a976c7bf8e(l, lid0, live, x0);
	let t20 = i7f6e73bf88b6e7ad(l, lid0, live, x3);
	let t21 = i2227fffacd1c5c72(l, lid0, live, t19, x17.wrapping_mul(x3 as u64), t20);
	res = x5.wrapping_add(t21 as i64);
	return res;
}

/// `state_get`.
#[inline]
pub(super) unsafe fn i85a42443cdd6af6a(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = ia684d7ad60807054(l, lid0, live, x0, x1, x2);
	let t1 = i65a42414a609f36e(l, lid0, live, x0, t0);
	res = i28cd41d04e698da9(l, lid0, live, t1.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
}

/// `n_add`.
pub(super) unsafe fn i85c279888c4e1613(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 64);
	let t3 = t2 + splat64(4u64);
	res = lda_u32(t3, live);
	return res;
}

/// `ch_view_node_col`.
pub(super) unsafe fn i85d1fdb37ae7eb81(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(2u32);
	let t1 = ceq_r(x0, t0);
	let mut t2 = Z2;
	let t3 = live & t1;
	let t4 = live & !t1;
	{
		let t5 = splat(3u32);
		t2 = bsl_r(t3, t5, t2);
	}
	{
		let t6 = splat(3u32);
		let t7 = ceq_r(x0, t6);
		let mut t8 = Z2;
		let t9 = t4 & t7;
		let t10 = t4 & !t7;
		{
			t8 = bsl_r(t9, t0, t8);
		}
		{
			let t11 = splat(6u32);
			let t12 = ceq_r(x0, t11);
			let mut t13 = Z2;
			let t14 = t10 & t12;
			let t15 = t10 & !t12;
			{
				let t16 = splat(4294967295u32);
				t13 = bsl_r(t14, t16, t13);
			}
			{
				let t17 = splat(1u32);
				t13 = bsl_r(t15, t17, t13);
			}
			t8 = bsl_r(t10, t13, t8);
		}
		t2 = bsl_r(t4, t8, t2);
	}
	res = t2;
	return res;
}

/// `wave_filter_scan_items_inner`.
pub(super) unsafe fn i85f2f30359ba5709(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i032d8f467052d4eb(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i032d8f467052d4eb(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `rr_child`.
pub(super) unsafe fn i860bfbfeb8515542(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 36], x1: R<2>, x2: u32) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	x3 = id7b78e7d020d5b1a(l, lid0, live, &mut (*x0), x1);
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x3, t1);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = i79663a4cc72b7b73(l, lid0, t0, &mut (*x0), x3);
		let t4 = splat(x2);
		let t5 = ceq_r(t3, t4);
		let t6 = t0 & t5;
		{
			res = bsl_r(t6, x3, res);
			live = live & !t6;
		}
		let t7 = t0 & live;
		x3 = i9c7fe64791786153(l, lid0, t7, &mut (*x0), x1, x3);
		t0 = t0 & live;
	}
	if any(&live) {
		let t8 = splat(4294967295u32);
		res = bsl_r(live, t8, res);
		live = live & !live;
	}
	res
}

/// `probe_order`.
pub(super) unsafe fn i861a343857d6449d(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>) {
	let mut x14: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x21] = [Z2; 17];
	let [mut x2, mut x13] = [Z4; 2];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = x0 + splat64(16u64);
	x2 = lda_u64(t0, live);
	let t1 = addrs_w(x2, live);
	let t2 = x1 - x2;
	let t3: u64 = 1i64 as u64;
	let t4 = splat(t3 as u32);
	let t5 = splat((t3 >> 32) as u32);
	let (mut t6xl, mut t6xh, mut t6yl, mut t6yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
	vst1q_u32(t6xl.as_mut_ptr().add(0), t2[0]); vst1q_u32(t6xh.as_mut_ptr().add(0), t2[2]); vst1q_u32(t6yl.as_mut_ptr().add(0), t4[0]); vst1q_u32(t6yh.as_mut_ptr().add(0), t5[0]);
	vst1q_u32(t6xl.as_mut_ptr().add(4), t2[1]); vst1q_u32(t6xh.as_mut_ptr().add(4), t2[3]); vst1q_u32(t6yl.as_mut_ptr().add(4), t4[1]); vst1q_u32(t6yh.as_mut_ptr().add(4), t5[1]);
	for j in 0..8 { let q = (((t6xh[j] as u64) << 32 | t6xl[j] as u64) as i64).checked_div(((t6yh[j] as u64) << 32 | t6yl[j] as u64) as i64).unwrap_or(0) as u64; t6xl[j] = q as u32; t6xh[j] = (q >> 32) as u32; }
	let t7: R<2> = R([vld1q_u32(t6xl.as_ptr().add(0)), vld1q_u32(t6xl.as_ptr().add(4))]);
	let t8: R<2> = R([vld1q_u32(t6xh.as_ptr().add(0)), vld1q_u32(t6xh.as_ptr().add(4))]);
	let t9 = cat_w(t7, t8);
	x3 = lo(t9);
	let t10 = splat(40u32);
	let t11 = x3 + t10;
	x4 = ie9d32d32f2cbad6b(l, lid0, live, x2, t11);
	let t12 = splat(56u32);
	let t13 = x3 + t12;
	x5 = ie9d32d32f2cbad6b(l, lid0, live, x2, t13);
	let t14 = x3 + t10;
	let t15 = i1c43e472eaa43ec5(l, lid0, live, x2, t14, 4u32);
	let t16 = x0 + splat64(172u64);
	sta_u32(t16, live, t15);
	let t17 = Z2;
	x6 = t17;
	x7 = x4;
	let t18 = cne_r(x5, t17);
	let t19 = live & t18;
	{
		let t20 = x3 + t12;
		let t21: R<2>;
		let t22 = bits(&t19);
		if t22.count_ones() <= 2 {
			let t23 = words4(x2);
			let t24 = words2(t20);
			let mut t25 = [0u32; 8];
			let mut t26 = t22;
			while t26 != 0 {
				let j = t26.trailing_zeros() as usize;
				t26 &= t26 - 1;
				let t27 = ie0ed307f4b175115(l, lid0, splat(u32::MAX), ((t23[8 + j] as u64) << 32 | t23[j] as u64) as usize as *const u8, t24[j], 8u32);
				t25[j] = t27;
			}
			t21 = regs2(t25);
		} else {
			t21 = i1c43e472eaa43ec5(l, lid0, t19, x2, t20, 8u32);
		}
		x8 = t21;
		x9 = t17;
		let mut t28 = t19;
		loop {
			let t29 = clt_r(x9, x5);
			let t30 = t28 & t29;
			let mut t31: R<2> = t29;
			if any(&t30) {
				let t32 = splat(8u32);
				let t33 = t32 * x9;
				let t34 = x8 + t33;
				let t35: R<2> = lo(t34);
				let t36 = x2 + cat_w(t35, Z2);
				let t37 = lda_u64(t36, t30);
				let t38: R<4>;
				let t39 = bits(&t30);
				if t39.count_ones() <= 2 {
					let t40 = words4(x0);
					let mut t41 = [0u32; 16];
					let mut t42 = t39;
					while t42 != 0 {
						let j = t42.trailing_zeros() as usize;
						t42 &= t42 - 1;
						let t43 = ic0ae91276da04f33(l, lid0, splat(u32::MAX), ((t40[8 + j] as u64) << 32 | t40[j] as u64) as usize as *const u8, 0u32);
						let t44: u64 = t43 as u64;
						t41[j] = t44 as u32;
						t41[8 + j] = (t44 >> 32) as u32;
					}
					t38 = regs4(t41);
				} else {
					t38 = i67f0783701390ef3(l, lid0, t30, x0, 0u32);
				}
				let t45 = lt64s(t37, t38);
				t31 = bsl_r(t30, t45, t31);
			}
			t28 = t28 & t31;
			if !any(&t28) { break; }
			let t46 = x9;
			x9 = x9 - t28;
		}
		x10 = x9;
		let mut t47 = t19;
		loop {
			let t48 = clt_r(x10, x5);
			let t49 = t47 & t48;
			let mut t50: R<2> = t48;
			if any(&t49) {
				let t51 = splat(8u32);
				let t52 = t51 * x10;
				let t53 = x8 + t52;
				let t54: R<2> = lo(t53);
				let t55 = x2 + cat_w(t54, Z2);
				let t56 = lda_u64(t55, t49);
				let t57: R<4>;
				let t58 = bits(&t49);
				if t58.count_ones() <= 2 {
					let t59 = words4(x0);
					let mut t60 = [0u32; 16];
					let mut t61 = t58;
					while t61 != 0 {
						let j = t61.trailing_zeros() as usize;
						t61 &= t61 - 1;
						let t62 = ic0ae91276da04f33(l, lid0, splat(u32::MAX), ((t59[8 + j] as u64) << 32 | t59[j] as u64) as usize as *const u8, 0u32);
						let t63: u64 = t62 as u64;
						t60[j] = t63 as u32;
						t60[8 + j] = (t63 >> 32) as u32;
					}
					t57 = regs4(t60);
				} else {
					t57 = i67f0783701390ef3(l, lid0, t49, x0, 0u32);
				}
				let t64 = eq64(t56, t57);
				t50 = bsl_r(t49, t64, t50);
			}
			t47 = t47 & t50;
			if !any(&t47) { break; }
			let t65 = x10;
			x10 = x10 - t47;
		}
		let t66 = cgt_r(x9, t17);
		let mut t67 = Z2;
		let t68 = t19 & t66;
		let t69 = t19 & !t66;
		{
			let t70 = splat(1u32);
			let t71 = x9 - t70;
			t67 = bsl_r(t68, t71, t67);
		}
		{
			t67 = bsl_r(t69, t17, t67);
		}
		let t72 = splat(64u32);
		let t73 = t67 * t72;
		x6 = bsl_r(t19, t73, x6);
		let t74 = x10 * t72;
		let t75 = clt_r(t74, x4);
		let mut t76 = Z2;
		let t77 = t19 & t75;
		let t78 = t19 & !t75;
		{
			let t79 = x10 * t72;
			t76 = bsl_r(t77, t79, t76);
		}
		{
			t76 = bsl_r(t78, x4, t76);
		}
		x7 = bsl_r(t19, t76, x7);
	}
	let t80 = x1 + splat64(0u64);
	x11 = lda_u32(t80, live);
	let t81 = splat(72u32);
	let t82 = x3 + t81;
	x12 = ie9d32d32f2cbad6b(l, lid0, live, x2, t82);
	let t83 = cne_r(x12, t17);
	let t84 = x0 + splat64(136u64);
	let t85 = lda_u32(t84, live);
	let t86 = cge_r(t85, x11);
	let t87 = t83 & t86;
	let t88 = live & t87;
	if any(&t88) {
		x13 = splat64(2685821657736338717u64);
		x14 = 0u32;
		let mut t89 = t88;
		loop {
			let t90 = splat(x14);
			let t91 = clt_r(t90, x11);
			t89 = t89 & t91;
			if !any(&t89) { break; }
			let t92: R<4>;
			let t93 = bits(&t89);
			if t93.count_ones() <= 2 {
				let t94 = words4(x0);
				let mut t95 = [0u32; 16];
				let mut t96 = t93;
				while t96 != 0 {
					let j = t96.trailing_zeros() as usize;
					t96 &= t96 - 1;
					let t97 = ic0ae91276da04f33(l, lid0, splat(u32::MAX), ((t94[8 + j] as u64) << 32 | t94[j] as u64) as usize as *const u8, x14);
					let t98: u64 = t97 as u64;
					t95[j] = t98 as u32;
					t95[8 + j] = (t98 >> 32) as u32;
				}
				t92 = regs4(t95);
			} else {
				t92 = i67f0783701390ef3(l, lid0, t89, x0, x14);
			}
			let t99 = x13 ^ t92;
			let t100 = t99 * splat64(15485907386658061715u64);
			x13 = bsl_w(t89, t100, x13);
			let t101 = t89 & live;
			let t102 = x14;
			x14 = x14.wrapping_add(1u32);
		}
		let t103 = x3 + t81;
		let t104: R<2>;
		let t105 = bits(&t88);
		if t105.count_ones() <= 2 {
			let t106 = words4(x2);
			let t107 = words2(t103);
			let mut t108 = [0u32; 8];
			let mut t109 = t105;
			while t109 != 0 {
				let j = t109.trailing_zeros() as usize;
				t109 &= t109 - 1;
				let t110 = ie0ed307f4b175115(l, lid0, splat(u32::MAX), ((t106[8 + j] as u64) << 32 | t106[j] as u64) as usize as *const u8, t107[j], 1u32);
				t108[j] = t110;
			}
			t104 = regs2(t108);
		} else {
			t104 = i1c43e472eaa43ec5(l, lid0, t88, x2, t103, 1u32);
		}
		x15 = t104;
		let t111 = shr64(x13, 56u64 as u32);
		x16 = lo(t111);
		x17 = x7;
		x18 = x6;
		let mut t112 = t88;
		let mut t113 = Z2;
		loop {
			let t114 = clt_r(x18, x7);
			t112 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t112[r], t113[r]), t114[r])));
			if !any(&t112) { break; }
			let t115 = x15 + x18;
			let t116: R<2> = lo(t115);
			let t117 = x2 + cat_w(t116, Z2);
			let t118 = lda_u8(t117, t112);
			let t119 = ceq_r(t118, x16);
			let t120 = t112 & t119;
			let mut t121: R<2> = t119;
			if any(&t120) {
				let t122 = iccc16d8e4f114e74(l, lid0, t120, x0, x18, x11);
				let t123 = splat(0i32 as u32);
				let t124 = ceq_r(t122, t123);
				t121 = bsl_r(t120, t124, t121);
			}
			let t125 = t112 & t121;
			if any(&t125) {
				x17 = bsl_r(t125, x18, x17);
				t113 = t113 | t125;
			}
			let t126: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t112[r], live[r]), t113[r])));
			let t127 = splat(1u32);
			let t128 = x18 + t127;
			let t129 = x18;
			x18 = t128;
		}
		x19 = x17;
		let t130 = clt_r(x17, x7);
		let t131 = t88 & t130;
		{
			let t132 = splat(1u32);
			let t133 = x17 + t132;
			x19 = bsl_r(t131, t133, x19);
			let mut t134 = t131;
			loop {
				let t135 = bits(&t134);
				if t135.count_ones() <= 2 {
					let mut t136 = t135;
					while t136 != 0 {
						let j = t136.trailing_zeros() as usize;
						t136 &= t136 - 1;
						let t137 = words4(x2);
						let mut x2_j: *const u8 = ((t137[8 + j] as u64) << 32 | t137[j] as u64) as usize as *const u8;
						let t138 = words2(x7);
						let mut x7_j: u32 = t138[j];
						let t139 = words2(x15);
						let mut x15_j: u32 = t139[j];
						let t140 = words2(x16);
						let mut x16_j: u32 = t140[j];
						let t141 = words2(x19);
						let mut x19_j: u32 = t141[j];
						loop {
							let mut t142: bool = x19_j < x7_j;
							if t142 {
								t142 = ((x2_j.wrapping_add((x15_j.wrapping_add(x19_j) as u64) as usize) as *const u8).read_unaligned() as u32) == x16_j;
							}
							if !t142 { break; }
							let t143 = x19_j;
							x19_j = x19_j.wrapping_add(1u32);
						}
						let mut t144 = words2(x19);
						t144[j] = x19_j as u32;
						x19 = regs2(t144);
					}
					break;
				}
				let t145 = clt_r(x19, x7);
				let t146 = x15 + x19;
				let t147: R<2> = lo(t146);
				let t148 = x2 + cat_w(t147, Z2);
				let t149 = lda_u8(t148, t134);
				let t150 = ceq_r(t149, x16);
				let t151 = t145 & t150;
				t134 = t134 & t151;
				if !any(&t134) { break; }
				let t152 = x19;
				x19 = x19 - t134;
			}
			let mut t153 = t131;
			loop {
				let t154 = x17 + t132;
				let t155 = cgt_r(x19, t154);
				let t156 = t153 & t155;
				let mut t157: R<2> = t155;
				if any(&t156) {
					let t158 = x19 - t132;
					let t159 = iccc16d8e4f114e74(l, lid0, t156, x0, t158, x11);
					let t160 = splat(0i32 as u32);
					let t161 = cne_r(t159, t160);
					t157 = bsl_r(t156, t161, t157);
				}
				t153 = t153 & t157;
				if !any(&t153) { break; }
				let t162 = x19;
				x19 = x19 + t153;
			}
		}
		let t163 = x0 + splat64(160u64);
		sta_u32(t163, t88, x17);
		let t164 = x0 + splat64(164u64);
		sta_u32(t164, t88, x19);
		live = live & !t88;
	}
	if any(&live) {
		let mut t165 = live;
		loop {
			let t166 = clt_r(x6, x7);
			t165 = t165 & t166;
			if !any(&t165) { break; }
			let t167 = x6 + x7;
			x20 = R(core::array::from_fn(|r| vshlq_u32(t167[r], vdupq_n_s32(-1))));
			let t168 = x0 + splat64(136u64);
			let t169 = lda_u32(t168, t165);
			let t170 = iccc16d8e4f114e74(l, lid0, t165, x0, x20, t169);
			let t171 = splat(0i32 as u32);
			let t172: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(t170[r]), vreinterpretq_s32_u32(t171[r]))));
			let t173 = t165 & t172;
			{
				let t174 = splat(1u32);
				let t175 = x20 + t174;
				x6 = bsl_r(t173, t175, x6);
			}
			let t176 = t165 & !t172;
			{
				x7 = bsl_r(t176, x20, x7);
			}
		}
		x21 = x6;
		let mut t177 = live;
		loop {
			let t178 = clt_r(x21, x4);
			let t179 = t177 & t178;
			let mut t180: R<2> = t178;
			if any(&t179) {
				let t181 = x0 + splat64(136u64);
				let t182 = lda_u32(t181, t179);
				let t183 = iccc16d8e4f114e74(l, lid0, t179, x0, x21, t182);
				let t184 = splat(0i32 as u32);
				let t185 = ceq_r(t183, t184);
				t180 = bsl_r(t179, t185, t180);
			}
			t177 = t177 & t180;
			if !any(&t177) { break; }
			let t186 = x21;
			x21 = x21 - t177;
		}
		let t187 = x0 + splat64(160u64);
		sta_u32(t187, live, x6);
		let t188 = x0 + splat64(164u64);
		sta_u32(t188, live, x21);
	}
}

/// `wv_owner`.
pub(super) unsafe fn i8651d39cc92f5b48(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = if0a5a4c89b79c623(l, lid0, live, x0, x1);
	let t1 = i3abc32d4dd4c7f9e(l, lid0, live, t0);
	let t2: u32;
	if t1 {
		t2 = 5u32;
	} else {
		let t3 = if0a5a4c89b79c623(l, lid0, live, x0, x1);
		t2 = if32a785b3af23fd0(l, lid0, live, t3);
	}
	res = t2;
	return res;
}

/// `sk_clear_form`.
pub(super) unsafe fn i8658ba6f8ff7fb00(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32, x5: u32) {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut live = splat(u32::MAX);
	let t0: u32;
	if (((x3).wrapping_sub(x2)) >= (2u32)) {
		t0 = (x1.wrapping_add((x2.wrapping_add(1u32) as u64) as usize) as *const u8).read_unaligned() as u32;
	} else {
		t0 = 4294967295u32;
	}
	x6 = t0;
	if ((x6) == (1u32)) {
		x7 = x4;
		loop {
			let t1 = iota(x7);
			let t2 = splat(4096u32);
			let t3 = clt_r(t1, t2);
			if !all(&t3) { break; }
			let t4 = Z2;
			let t5 = (x0.wrapping_add(2384usize) as *mut u32).add(x7 as usize);
			vst1q_u32(t5.add(0), t4[0]);
			vst1q_u32(t5.add(4), t4[1]);
			x7 = x7.wrapping_add(x5);
		}
		let mut t6 = live;
		loop {
			let t7 = iota(x7);
			let t8 = splat(4096u32);
			let t9 = clt_r(t7, t8);
			t6 = t6 & t9;
			if !any(&t6) { break; }
			let t10 = Z2;
			let t11 = (x0.wrapping_add(2384usize) as *mut u32).add(x7 as usize);
			if all(&t6) {
				vst1q_u32(t11.add(0), t10[0]);
				vst1q_u32(t11.add(4), t10[1]);
			} else {
				stj_u32(t6, t10, |j| t11.add(j) as *mut u8);
			}
			let t12 = t6 & live;
			x7 = x7.wrapping_add(x5);
		}
	}
	if ((x6) == (3u32)) {
		x8 = x4;
		loop {
			let t13 = iota(x8);
			let t14 = splat(8192u32);
			let t15 = clt_r(t13, t14);
			if !all(&t15) { break; }
			let t16 = Z2;
			let t17 = (x0.wrapping_add(51536usize) as *mut u32).add(x8 as usize);
			vst1q_u32(t17.add(0), t16[0]);
			vst1q_u32(t17.add(4), t16[1]);
			x8 = x8.wrapping_add(x5);
		}
		let mut t18 = live;
		loop {
			let t19 = iota(x8);
			let t20 = splat(8192u32);
			let t21 = clt_r(t19, t20);
			t18 = t18 & t21;
			if !any(&t18) { break; }
			let t22 = Z2;
			let t23 = (x0.wrapping_add(51536usize) as *mut u32).add(x8 as usize);
			if all(&t18) {
				vst1q_u32(t23.add(0), t22[0]);
				vst1q_u32(t23.add(4), t22[1]);
			} else {
				stj_u32(t18, t22, |j| t23.add(j) as *mut u8);
			}
			let t24 = t18 & live;
			x8 = x8.wrapping_add(x5);
		}
	}
}

/// `k0_pass_count_items_n`.
pub(super) unsafe fn i869413db8f06df9c(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: *const u8 = core::ptr::null();
	let mut x7: *const u8 = core::ptr::null();
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x6 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = ib13af61765e5a2b3(l, lid0, live, arg0, x2);
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x9 = i6416d751ff0676a5(l, lid0, live, x7);
	res = i73aee4535311dec9(l, lid0, live, x6, x9);
	return res;
}

/// `bloom_words`.
pub(super) unsafe fn i86be5c68b4e5ff9a(l: &Launch, lid0: u32, k: R<2>, x0: u32) -> u32 {
	let mut x1: u32 = 0;
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x1 = x0.wrapping_mul(10u32).wrapping_add(63u32).checked_div(64u32).unwrap_or(0);
	x2 = 1u32;
	loop {
		if !(x2 < x1) { break; }
		x2 = x2.wrapping_mul(2u32);
	}
	res = x2;
	return res;
}

/// `layer_get`.
pub(super) unsafe fn i86d79f21cbc1c474(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: R<2>, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = ix_on(live, x0i);
	let t1 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t0, 80);
	ieed7a9f8320a919b(l, lid0, live, t1, 1u32);
	let t2 = ix_on(live, x0i);
	let t3 = ld_u8(x0b.wrapping_add(64u64 as usize) as *const u8, t2, 80);
	let t4 = tst_r(t3, t3);
	let t5 = live & t4;
	if any(&t5) {
		let t6 = ix_on(t5, x0i);
		let t7 = ld_u64(x0b as *const u8, t6, 80);
		let t8 = ix_on(t5, x0i);
		let t9 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t8, 80);
		let t10 = x1 - t9;
		let t11: R<4>;
		let t12 = bits(&t5);
		if t12.count_ones() <= 2 {
			let t13 = words4(t7);
			let t14 = words2(t10);
			let t15 = words2(x2);
			let mut t16 = [0u32; 16];
			let mut t17 = t12;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t13[8 + j] as u64) << 32 | t13[j] as u64) as usize as *const u8, t14[j], t15[j]);
				let t19: u64 = t18 as u64;
				t16[j] = t19 as u32;
				t16[8 + j] = (t19 >> 32) as u32;
			}
			t11 = regs4(t16);
		} else {
			t11 = i1c5ec8f209decd30(l, lid0, t5, t7, t10, x2);
		}
		res = bsl_w(t5, t11, res);
		live = live & !t5;
	}
	if any(&live) {
		let t20 = ix_on(live, x0i);
		let t21 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t20, 80);
		let t22 = eq64(t21, splat64(0u64));
		let t23 = live & t22;
		if any(&t23) {
			let t24 = ix_on(t23, x0i);
			let t25 = ld_u64(x0b as *const u8, t24, 80);
			let t26: R<4>;
			let t27 = bits(&t23);
			if t27.count_ones() <= 2 {
				let t28 = words4(t25);
				let t29 = words2(x1);
				let t30 = words2(x2);
				let mut t31 = [0u32; 16];
				let mut t32 = t27;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					let t33 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), ((t28[8 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8, t29[j], t30[j]);
					t31[j] = vgetq_lane_u32::<0>(t33[0]);
					t31[8 + j] = vgetq_lane_u32::<0>(t33[2]);
				}
				t26 = regs4(t31);
			} else {
				t26 = iafb2cfadabd7f763(l, lid0, t23, t25, x1, x2);
			}
			res = bsl_w(t23, t26, res);
			live = live & !t23;
		}
		if any(&live) {
			let t34 = ix_on(live, x0i);
			let t35 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t34, 80);
			let t36 = splat(2u32);
			let t37 = ceq_r(t35, t36);
			let mut t38 = Z4;
			let t39 = live & t37;
			let t40 = live & !t37;
			if any(&t39) {
				let t41 = ix_on(t39, x0i);
				let t42 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t41, 80);
				let t43 = ix_on(t39, x0i);
				let t44 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t43, 80);
				let t45 = x1 - t44;
				let t46: R<4>;
				let t47 = bits(&t39);
				if t47.count_ones() <= 2 {
					let t48 = words4(t42);
					let t49 = words2(t45);
					let t50 = words2(x2);
					let mut t51 = [0u32; 16];
					let mut t52 = t47;
					while t52 != 0 {
						let j = t52.trailing_zeros() as usize;
						t52 &= t52 - 1;
						let t53 = ifd4caa56b51b686f(l, lid0, splat(u32::MAX), ((t48[8 + j] as u64) << 32 | t48[j] as u64) as usize as *const u8, t49[j], t50[j]);
						let t54: u64 = t53 as u64;
						t51[j] = t54 as u32;
						t51[8 + j] = (t54 >> 32) as u32;
					}
					t46 = regs4(t51);
				} else {
					t46 = i80d994ca27dbd6c7(l, lid0, t39, t42, t45, x2);
				}
				t38 = bsl_w(t39, t46, t38);
			}
			if any(&t40) {
				let t55 = ix_on(t40, x0i);
				let t56 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t55, 80);
				let t57 = ix_on(t40, x0i);
				let t58 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t57, 80);
				let t59 = x1 - t58;
				let t60: R<4>;
				let t61 = bits(&t40);
				if t61.count_ones() <= 2 {
					let t62 = words4(t56);
					let t63 = words2(t59);
					let t64 = words2(x2);
					let mut t65 = [0u32; 16];
					let mut t66 = t61;
					while t66 != 0 {
						let j = t66.trailing_zeros() as usize;
						t66 &= t66 - 1;
						let t67 = i725d74c5282a2592(l, lid0, splat(u32::MAX), ((t62[8 + j] as u64) << 32 | t62[j] as u64) as usize as *const u8, t63[j], t64[j]);
						let t68: u64 = t67 as u64;
						t65[j] = t68 as u32;
						t65[8 + j] = (t68 >> 32) as u32;
					}
					t60 = regs4(t65);
				} else {
					t60 = i65892bd76409583f(l, lid0, t40, t56, t59, x2);
				}
				t38 = bsl_w(t40, t60, t38);
			}
			res = bsl_w(live, t38, res);
			live = live & !live;
		}
	}
	res
}

/// `clif_rel_get`.
pub(super) unsafe fn i86f245fc0d0797d7(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32, x2: R<2>, x3: R<2>, x4: u64) -> R<4> {
	let mut x5: u32 = 0;
	let mut x8: u32 = 0;
	let mut x16: u32 = 0;
	let mut x41: u32 = 0;
	let [mut x6, mut x7, mut x10, mut x11, mut x12, mut x15, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x26, mut x27, mut x28, mut x29, mut x30, mut x31, mut x32, mut x33, mut x34, mut x35, mut x36, mut x39, mut x40] = [Z2; 27];
	let [mut x9, mut x13, mut x14, mut x25, mut x37, mut x38, mut x42, mut x43] = [Z4; 8];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x5 = 0u32;
	let t0 = Z2;
	x6 = t0;
	x7 = t0;
	x8 = 0u32;
	let t1 = splat64(0u64);
	x9 = t1;
	x10 = t0;
	x11 = t0;
	x12 = t0;
	x13 = t1;
	x5 = x1;
	x6 = x2;
	x7 = x3;
	x8 = x4 as u32;
	let t2 = x0 + splat64(x5.wrapping_add(144u32) as u64);
	x14 = lda_u64(t2, live);
	let t3 = ne64(x14, splat64(0u64));
	x15 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t3[r])));
	let t4 = splat(0i32 as u32);
	let t5 = cne_r(x15, t4);
	let t6 = live & t5;
	if any(&t6) {
		x16 = x5;
		x10 = splat(x16);
		let mut t7 = t6;
		let mut t8 = Z2;
		loop {
			let t9 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			t7 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t7[r], t8[r]), t9[r])));
			if !any(&t7) { break; }
			let mut t10 = Z2;
			let t11 = splat(8u32);
			let t12 = x10 + t11;
			let t13: R<2> = lo(t12);
			let t14 = x0 + cat_w(t13, Z2);
			x17 = lda_u32(t14, t7);
			let t15 = splat(144u32);
			let t16 = x10 + t15;
			let t17: R<2> = lo(t16);
			let t18 = x0 + cat_w(t17, Z2);
			x13 = lda_u64(t18, t7);
			let t19 = clt_r(x6, x17);
			x18 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t19[r])));
			let t20 = ne64(x13, splat64(0u64));
			x19 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t20[r])));
			let t21 = x18 & x19;
			x20 = R(core::array::from_fn(|r| vandq_u32(t21[r], vdupq_n_u32(255))));
			let t22 = cne_r(x20, t4);
			let t23 = t7 & t22;
			if any(&t23) {
				let t24 = splat(4u32);
				let t25 = x10 + t24;
				let t26: R<2> = lo(t25);
				let t27 = x0 + cat_w(t26, Z2);
				x21 = lda_u32(t27, t23);
				let t28 = splat(64u32);
				x22 = x21 & t28;
				let t29 = cne_r(x22, t0);
				let mut t30 = Z2;
				let t31 = t23 & t29;
				let t32 = t23 & !t29;
				{
					let t33 = splat(x8);
					t30 = bsl_r(t31, t33, t30);
				}
				{
					t30 = bsl_r(t32, x10, t30);
				}
				x23 = t30;
				let t34: R<2> = lo(x13);
				x24 = x23 + t34;
				let t35 = splat(152u32);
				let t36 = x10 + t35;
				let t37: R<2> = lo(t36);
				let t38 = x0 + cat_w(t37, Z2);
				x25 = lda_u64(t38, t23);
				let t39 = splat(160u32);
				let t40 = x10 + t39;
				let t41: R<2> = lo(t40);
				let t42 = x0 + cat_w(t41, Z2);
				x26 = lda_u32(t42, t23);
				let t43 = ne64(x25, splat64(0u64));
				x27 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t43[r])));
				let t44 = clt_r(x6, x26);
				x28 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t44[r])));
				let t45 = x27 & x28;
				x29 = R(core::array::from_fn(|r| vandq_u32(t45[r], vdupq_n_u32(255))));
				let t46: R<2> = lo(x25);
				x30 = x10 + t46;
				let t47 = cne_r(x29, t4);
				let mut t48 = Z2;
				let t49 = t23 & t47;
				let t50 = t23 & !t47;
				{
					t48 = bsl_r(t49, x30, t48);
				}
				{
					t48 = bsl_r(t50, x24, t48);
				}
				x31 = t48;
				x32 = x31;
				x10 = bsl_r(t23, x32, x10);
				t10 = t10 | t23;
			}
			let t51 = t7 & !t22;
			if any(&t51) {
				x33 = x10;
				x34 = x17;
				x11 = bsl_r(t51, x33, x11);
				x12 = bsl_r(t51, x34, x12);
				t8 = t8 | t51;
			}
		}
		x35 = x6 - x12;
		let t52 = splat(40u32);
		x36 = x11 + t52;
		let t53: R<4>;
		let t54 = bits(&t6);
		if t54.count_ones() <= 2 {
			let t55 = words4(x0);
			let t56 = words2(x36);
			let t57 = words2(x35);
			let t58 = words2(x7);
			let mut t59 = [0u32; 16];
			let mut t60 = t54;
			while t60 != 0 {
				let j = t60.trailing_zeros() as usize;
				t60 &= t60 - 1;
				let t61 = i6480e056465cad7e(l, lid0, splat(u32::MAX), ((t55[8 + j] as u64) << 32 | t55[j] as u64) as usize as *const u8, t56[j], t57[j], t58[j]);
				t59[j] = vgetq_lane_u32::<0>(t61[0]);
				t59[8 + j] = vgetq_lane_u32::<0>(t61[2]);
			}
			t53 = regs4(t59);
		} else {
			t53 = id99151583d553e8f(l, lid0, t6, x0, x36, x35, x7);
		}
		x37 = t53;
		x38 = x37;
		x9 = bsl_w(t6, x38, x9);
	}
	let t62 = live & !t5;
	if any(&t62) {
		let t63 = x0 + splat64(x5.wrapping_add(8u32) as u64);
		x39 = lda_u32(t63, t62);
		x40 = x6 - x39;
		x41 = x5.wrapping_add(40u32);
		let t64: R<4>;
		let t65 = bits(&t62);
		if t65.count_ones() <= 2 {
			let t66 = words4(x0);
			let t67 = words2(x40);
			let t68 = words2(x7);
			let mut t69 = [0u32; 16];
			let mut t70 = t65;
			while t70 != 0 {
				let j = t70.trailing_zeros() as usize;
				t70 &= t70 - 1;
				let t71 = i6480e056465cad7e(l, lid0, splat(u32::MAX), ((t66[8 + j] as u64) << 32 | t66[j] as u64) as usize as *const u8, x41, t67[j], t68[j]);
				t69[j] = vgetq_lane_u32::<0>(t71[0]);
				t69[8 + j] = vgetq_lane_u32::<0>(t71[2]);
			}
			t64 = regs4(t69);
		} else {
			let t72 = splat(x41);
			t64 = id99151583d553e8f(l, lid0, t62, x0, t72, x40, x7);
		}
		x42 = t64;
		x43 = x42;
		x9 = bsl_w(t62, x43, x9);
	}
	res = x9;
	return res;
}

/// `sk_label_put`.
pub(super) unsafe fn i86f4914f715e4109(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: i64, x2: u64) {
	let mut x3: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	if ((x2) == (0u64)) {
		return;
	}
	icb9bd5c53a915464(l, lid0, live, x0);
	x3 = if1e07663626b592f(l, lid0, live, x0, x1);
	if (((x0.wrapping_add(18768usize).wrapping_add((((x3) as u64)).wrapping_mul(16u64) as usize).wrapping_add((0u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()) == (-1i64)) {
		let t0 = (x0.wrapping_add(56usize) as *const u64).read_unaligned();
		(x0.wrapping_add(56usize) as *mut u64).write_unaligned((x0.wrapping_add(56usize) as *const u64).read_unaligned().wrapping_add(1u64));
	}
	(x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(x1);
	(x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(x2 as i64);
	(x0.wrapping_add(64usize) as *mut u64).write_unaligned((x0.wrapping_add(64usize) as *const u64).read_unaligned().wrapping_add(x2.wrapping_mul(x2)));
}

/// `po_cheaper`.
pub(super) unsafe fn i87327cd8dd0f58b9(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: u64, x2: u32, x3: u64) -> bool {
	let mut live = k;
	let mut res: bool = false;
	let mut t0: bool = x0 < x2;
	if !t0 {
		let mut t1: bool = x0 == x2;
		if t1 {
			t1 = x1 < x3;
		}
		t0 = t1;
	}
	res = t0;
	return res;
}

/// `rr_leaf`.
pub(super) unsafe fn i873dec13b6db2788(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i19c8965c019fef68(l, lid0, live, x0, x1);
	let t1 = !t0;
	let t2 = live & t1;
	let mut t3: R<2> = t1;
	if any(&t2) {
		let t4: R<2>;
		let t5 = bits(&t2);
		if t5.count_ones() <= 2 {
			let mut t6 = [0u32; 8];
			let mut t7 = t5;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = ie34c4b48ba7d2636(l, lid0, splat(u32::MAX), (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(40usize), x1);
				t6[j] = vgetq_lane_u32::<0>(t8[0]);
			}
			t4 = regs2(t6);
		} else {
			t4 = ie34c4b48ba7d2636(l, lid0, t2, (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(40usize), x1);
		}
		let t9 = splat(4294967295u32);
		let t10 = ceq_r(t4, t9);
		t3 = bsl_r(t2, t10, t3);
	}
	res = t3;
	return res;
}

/// `clif_f16_start_stated`.
#[inline(never)]
pub(super) unsafe fn i8761ef5d4acfda15(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
	let [mut x3, mut x5, mut x6, mut x12] = [Z2; 4];
	let [mut x4, mut x7, mut x8, mut x9, mut x10, mut x11] = [Z4; 6];
	let mut live = k;
	let mut res = Z2;
	x3 = R(core::array::from_fn(|r| vshlq_u32(x2[r], vnegq_s32(vdupq_n_s32((3u32 & 31) as i32)))));
	x4 = id5a932b1465afc85(l, lid0, live, x0, x1, x3);
	let t0 = splat(8u32);
	x5 = x3 * t0;
	x6 = x2 - x5;
	let t1 = Z2;
	let t2 = ceq_r(x6, t1);
	let t3 = live & t2;
	{
		let t4: R<2> = lo(x4);
		res = bsl_r(t3, t4, res);
		live = live & !t3;
	}
	if any(&live) {
		let t5: R<2>;
		let t6 = bits(&live);
		if t6.count_ones() <= 2 {
			let t7 = words4(x0);
			let t8 = words4(x1);
			let mut t9 = [0u32; 8];
			let mut t10 = t6;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = i05d8562f3c727123(l, lid0, splat(u32::MAX), ((t7[8 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, ((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, 1u32);
				t9[j] = t11;
			}
			t5 = regs2(t9);
		} else {
			t5 = ibf12e0dfc47d0513(l, lid0, live, x0, x1, 1u32);
		}
		let t12 = splat(1u32);
		let t13 = ceq_r(t5, t12);
		let t14 = t13 & live;
		if any(&t14) {
			let t15: R<2> = R(core::array::from_fn(|r| vshlq_u32(x5[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
			let t16: R<2>;
			let t17 = bits(&live);
			if t17.count_ones() <= 2 {
				let t18 = words4(x0);
				let t19 = words4(x1);
				let t20 = words2(t15);
				let mut t21 = [0u32; 8];
				let mut t22 = t17;
				while t22 != 0 {
					let j = t22.trailing_zeros() as usize;
					t22 &= t22 - 1;
					let t23 = iaeda6d3dce6dac8f(l, lid0, splat(u32::MAX), ((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, ((t19[8 + j] as u64) << 32 | t19[j] as u64) as usize as *const u8, 2u32, t20[j]);
					t21[j] = t23;
				}
				t16 = regs2(t21);
			} else {
				t16 = i8c4b0bf47ab15e17(l, lid0, live, x0, x1, 2u32, t15);
			}
			let t24 = splat(1023u32);
			let t25 = x5 & t24;
			let t26: R<4>;
			let t27 = bits(&live);
			if t27.count_ones() <= 2 {
				let t28 = words4(x0);
				let t29 = words4(x1);
				let t30 = words2(t16);
				let t31 = words2(t25);
				let mut t32 = [0u32; 16];
				let mut t33 = t27;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					let t34 = id24ad362ddeee67f(l, lid0, splat(u32::MAX), ((t28[8 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8, ((t29[8 + j] as u64) << 32 | t29[j] as u64) as usize as *const u8, t30[j], t31[j], 8u32);
					let t35: u64 = t34;
					t32[j] = t35 as u32;
					t32[8 + j] = (t35 >> 32) as u32;
				}
				t26 = regs4(t32);
			} else {
				t26 = ic65a01c882b55ec6(l, lid0, live, x0, x1, t16, t25, 8u32);
			}
			x7 = t26;
			let t36 = splat(7u32);
			let t37 = t36 - x6;
			let t38 = t37 * t0;
			let t39: R<2> = lo(t38);
			let t40 = shrv64(splat64(!0u64), t39);
			x8 = t40 & splat64(!255u64);
			x7 = x7 & x8;
			x9 = R(core::array::from_fn(|r| vmvnq_u32(x7[r])));
			let t41 = x9 & splat64(9187201950435737471u64);
			let t42 = t41 + splat64(9187201950435737471u64);
			let t43 = t42 | x9;
			let t44 = !t43;
			x10 = t44 & splat64(9259542123273814144u64);
			let t45 = x10 & x8;
			let t46 = eq64(t45, splat64(0u64));
			let t47 = live & t46;
			if any(&t47) {
				let t48 = x7 & splat64(71777214294589695u64);
				let t49 = shr64(x7, 8u64 as u32);
				let t50 = t49 & splat64(71777214294589695u64);
				let t51 = t48 + t50;
				x7 = bsl_w(t47, t51, x7);
				let t52 = x7 & splat64(281470681808895u64);
				let t53 = shr64(x7, 16u64 as u32);
				let t54 = t53 & splat64(281470681808895u64);
				let t55 = t52 + t54;
				x7 = bsl_w(t47, t55, x7);
				let t56 = splat(4294967295u32);
				let t57 = lo(x7) & t56;
				let t58 = shr64(x7, 32u64 as u32);
				let t59 = cat_w(t57, Z2) + t58;
				x7 = bsl_w(t47, t59, x7);
				let t60 = x4 + x7;
				let t61: R<2> = lo(t60);
				res = bsl_r(t47, t61, res);
				live = live & !t47;
			}
		}
		if any(&live) {
			x11 = x4;
			x12 = x5 + t12;
			let mut t62 = live;
			loop {
				let t63 = cle_r(x12, x2);
				t62 = t62 & t63;
				if !any(&t62) { break; }
				let t64: R<4>;
				let t65 = bits(&t62);
				if t65.count_ones() <= 2 {
					let t66 = words4(x0);
					let t67 = words4(x1);
					let t68 = words2(x12);
					let mut t69 = [0u32; 16];
					let mut t70 = t65;
					while t70 != 0 {
						let j = t70.trailing_zeros() as usize;
						t70 &= t70 - 1;
						let t71 = i7403ab9df5a606ff(l, lid0, splat(u32::MAX), ((t66[8 + j] as u64) << 32 | t66[j] as u64) as usize as *const u8, ((t67[8 + j] as u64) << 32 | t67[j] as u64) as usize as *const u8, 1u32, t68[j]);
						t69[j] = vgetq_lane_u32::<0>(t71[0]);
						t69[8 + j] = vgetq_lane_u32::<0>(t71[2]);
					}
					t64 = regs4(t69);
				} else {
					t64 = ib08d0af99551e023(l, lid0, t62, x0, x1, 1u32, x12);
				}
				let t72 = x11 + t64;
				x11 = bsl_w(t62, t72, x11);
				let t73 = t62 & live;
				let t74 = x12 + t12;
				let t75 = x12;
				x12 = t74;
			}
			let t76: R<2> = lo(x11);
			res = bsl_r(live, t76, res);
			live = live & !live;
		}
	}
	res
}

/// `atoms_end`.
#[inline]
pub(super) unsafe fn i8789064763663711(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = ib161abb0e61ee47a(l, lid0, live, x0, 64u32, 8u32);
	res = (a0.wrapping_add((t0.wrapping_add(8u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

