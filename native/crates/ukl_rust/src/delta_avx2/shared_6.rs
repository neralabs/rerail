//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wv_level`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1a4c5116f07a9cd5(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: u32) -> R<2> {
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x6, mut x7, mut x11, mut x12, mut x13, mut x14] = [Z1; 6];
	let [mut x9, mut x15, mut x16] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(x4 as usize as u64);
	let t1 = iota(x5);
	let t2 = Z1;
	let t3 = i5eb6b67aede8ef98(l, lid0, live, t0, t1, t2);
	let t4 = ix_on(live, t3);
	x6 = ld_u32(x4 as *const u8, t4, 1);
	let t5 = splat64(x1 as usize as u64);
	let t6 = i8b008846a4031683(l, lid0, live, t5, x6);
	let t7 = splat(24u32);
	let t8: R<1> = R([vaddq_u32(t6[0], t7[0])]);
	let t9 = ix_on(live, t8);
	x7 = ld_u32(x1 as *const u8, t9, 1);
	let t10 = splat64(x2 as usize as u64);
	let t11 = ib4277bccd8f0705b(l, lid0, live, arg0, x1, t10, x4, t1, x3);
	x9 = splat64(0i64 as u64);
	x10 = 0u32;
	let mut t12 = live;
	let mut t13 = Z1;
	loop {
		let t14 = splat(x10);
		let t15: R<1> = R([vcltq_u32(t14[0], x7[0])]);
		t12 = R([vandq_u32(vbicq_u32(t12[0], t13[0]), t15[0])]);
		if !any(&t12) { break; }
		let mut t16 = Z1;
		let t17: R<1>;
		let t18 = bits(&t12);
		if t18.count_ones() <= 2 {
			let t19 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
			let mut t20 = [0u32; 8];
			let mut t21 = t18;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = iefafc038501827ae(l, lid0, splat(u32::MAX), x1, t19[j], x10);
				t20[j] = t22;
			}
			t17 = core::mem::transmute::<[u32; 8], R<1>>(t20);
		} else {
			let t23 = splat64(x1 as usize as u64);
			let t24 = splat(x10);
			t17 = if5c1a8d9aa4812fb(l, lid0, t12, t23, x6, t24);
		}
		x11 = t17;
		let t25: R<1>;
		let t26 = bits(&t12);
		if t26.count_ones() <= 2 {
			let t27 = core::mem::transmute::<R<1>, [u32; 8]>(x11);
			let mut t28 = [0u32; 8];
			let mut t29 = t26;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = ic848a1b9e59e9e96(l, lid0, splat(u32::MAX), x1, t27[j]);
				t28[j] = t30;
			}
			t25 = core::mem::transmute::<[u32; 8], R<1>>(t28);
		} else {
			let t31 = splat64(x1 as usize as u64);
			t25 = ie3f59bb709e17b41(l, lid0, t12, t31, x11);
		}
		let t32: R<1>;
		let t33 = bits(&t12);
		if t33.count_ones() <= 2 {
			let t34 = core::mem::transmute::<R<1>, [u32; 8]>(t25);
			let mut t35 = [0u32; 8];
			let mut t36 = t33;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				let t37 = i094ffa6fb960e195(l, lid0, splat(u32::MAX), t34[j]);
				t35[j] = if t37 { u32::MAX } else { 0 };
			}
			t32 = core::mem::transmute::<[u32; 8], R<1>>(t35);
		} else {
			t32 = i432ee795c44c84ee(l, lid0, t12, t25);
		}
		let t38: R<1> = R([vandq_u32(t12[0], t32[0])]);
		if any(&t38) {
			t13 = R([vorrq_u32(t13[0], t38[0])]);
		}
		let t39: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t12[0], live[0]), t13[0]), t16[0])]);
		if any(&t39) {
			let t40: R<1>;
			let t41 = bits(&t39);
			if t41.count_ones() <= 2 {
				let t42 = core::mem::transmute::<R<1>, [u32; 8]>(x11);
				let mut t43 = [0u32; 8];
				let mut t44 = t41;
				while t44 != 0 {
					let j = t44.trailing_zeros() as usize;
					t44 &= t44 - 1;
					let t45 = ic5dbd219deeb38f0(l, lid0, splat(u32::MAX), x1, t42[j]);
					t43[j] = t45;
				}
				t40 = core::mem::transmute::<[u32; 8], R<1>>(t43);
			} else {
				let t46 = splat64(x1 as usize as u64);
				t40 = iad5df55d7c5124bd(l, lid0, t39, t46, x11);
			}
			let t47 = splat(4294967295u32);
			let t48: R<1> = R([vceqq_u32(t40[0], t47[0])]);
			let t49: R<1> = R([vbicq_u32(t39[0], t48[0])]);
			let mut t50: R<1> = t48;
			if any(&t49) {
				let t51: R<1>;
				let t52 = bits(&t49);
				if t52.count_ones() <= 2 {
					let t53 = core::mem::transmute::<R<1>, [u32; 8]>(x11);
					let mut t54 = [0u32; 8];
					let mut t55 = t52;
					while t55 != 0 {
						let j = t55.trailing_zeros() as usize;
						t55 &= t55 - 1;
						let t56 = i2eefbc2c77567abc(l, lid0, splat(u32::MAX), x1, t53[j]);
						t54[j] = t56;
					}
					t51 = core::mem::transmute::<[u32; 8], R<1>>(t54);
				} else {
					let t57 = splat64(x1 as usize as u64);
					t51 = i1501218a68f73c85(l, lid0, t49, t57, x11);
				}
				let t58 = splat(255u32);
				let t59: R<1> = R([vcneq_u32(t51[0], t58[0])]);
				t50 = R([vbslq_u32(t49[0], t59[0], t50[0])]);
			}
			let t60: R<1> = R([vbicq_u32(t39[0], t50[0])]);
			let mut t61: R<1> = t50;
			if any(&t60) {
				let t62: R<1>;
				let t63 = bits(&t60);
				if t63.count_ones() <= 2 {
					let t64 = core::mem::transmute::<R<1>, [u32; 8]>(x11);
					let mut t65 = [0u32; 8];
					let mut t66 = t63;
					while t66 != 0 {
						let j = t66.trailing_zeros() as usize;
						t66 &= t66 - 1;
						let t67 = ic848a1b9e59e9e96(l, lid0, splat(u32::MAX), x1, t64[j]);
						t65[j] = t67;
					}
					t62 = core::mem::transmute::<[u32; 8], R<1>>(t65);
				} else {
					let t68 = splat64(x1 as usize as u64);
					t62 = ie3f59bb709e17b41(l, lid0, t60, t68, x11);
				}
				let t69 = splat(7u32);
				let t70: R<1> = R([vceqq_u32(t62[0], t69[0])]);
				t61 = R([vbslq_u32(t60[0], t70[0], t61[0])]);
			}
			let t71: R<1> = R([vandq_u32(t39[0], t61[0])]);
			if any(&t71) {
				t16 = R([vorrq_u32(t16[0], t71[0])]);
			}
			let t72: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t39[0], live[0]), t13[0]), t16[0])]);
			if any(&t72) {
				let t73: R<1>;
				let t74 = bits(&t72);
				if t74.count_ones() <= 2 {
					let t75 = core::mem::transmute::<R<1>, [u32; 8]>(x11);
					let mut t76 = [0u32; 8];
					let mut t77 = t74;
					while t77 != 0 {
						let j = t77.trailing_zeros() as usize;
						t77 &= t77 - 1;
						let t78 = i45f0b33370fd0a0b(l, lid0, splat(u32::MAX), x1, t75[j]);
						t76[j] = t78;
					}
					t73 = core::mem::transmute::<[u32; 8], R<1>>(t76);
				} else {
					let t79 = splat64(x1 as usize as u64);
					t73 = i7c06c1558ed043dc(l, lid0, t72, t79, x11);
				}
				let t80: R<1>;
				let t81 = bits(&t72);
				if t81.count_ones() <= 2 {
					let t82 = core::mem::transmute::<R<1>, [u32; 8]>(t73);
					let mut t83 = [0u32; 8];
					let mut t84 = t81;
					while t84 != 0 {
						let j = t84.trailing_zeros() as usize;
						t84 &= t84 - 1;
						let t85 = i0eef5517b0747716(l, lid0, splat(u32::MAX), x2, t82[j]);
						t83[j] = vgetq_lane_u32::<0>(t85[0]);
					}
					t80 = core::mem::transmute::<[u32; 8], R<1>>(t83);
				} else {
					let t86 = splat64(x2 as usize as u64);
					t80 = id5731f759ce68c43(l, lid0, t72, t86, t73);
				}
				x12 = t80;
				let t87: R<1> = R([vceqq_u32(x12[0], t47[0])]);
				let t88: R<1> = R([vbicq_u32(t72[0], t87[0])]);
				let mut t89: R<1> = t87;
				if any(&t88) {
					let t90: R<1>;
					let t91 = bits(&t88);
					if t91.count_ones() <= 2 {
						let t92 = core::mem::transmute::<R<1>, [u32; 8]>(x12);
						let mut t93 = [0u32; 8];
						let mut t94 = t91;
						while t94 != 0 {
							let j = t94.trailing_zeros() as usize;
							t94 &= t94 - 1;
							let t95 = i096e30986a79374c(l, lid0, splat(u32::MAX), x2, t92[j], 4u32);
							t93[j] = t95;
						}
						t90 = core::mem::transmute::<[u32; 8], R<1>>(t93);
					} else {
						let t96 = splat64(x2 as usize as u64);
						t90 = i5fc9e3d704c246fd(l, lid0, t88, t96, x12, 4u32);
					}
					let t97: R<1> = R([vceqq_u32(t90[0], t47[0])]);
					t89 = R([vbslq_u32(t88[0], t97[0], t89[0])]);
				}
				let t98: R<1> = R([vbicq_u32(t72[0], t89[0])]);
				let mut t99: R<1> = t89;
				if any(&t98) {
					let t100: R<1>;
					let t101 = bits(&t98);
					if t101.count_ones() <= 2 {
						let t102 = core::mem::transmute::<R<1>, [u32; 8]>(x12);
						let mut t103 = [0u32; 8];
						let mut t104 = t101;
						while t104 != 0 {
							let j = t104.trailing_zeros() as usize;
							t104 &= t104 - 1;
							let t105 = i096e30986a79374c(l, lid0, splat(u32::MAX), x2, t102[j], 4u32);
							t103[j] = t105;
						}
						t100 = core::mem::transmute::<[u32; 8], R<1>>(t103);
					} else {
						let t106 = splat64(x2 as usize as u64);
						t100 = i5fc9e3d704c246fd(l, lid0, t98, t106, x12, 4u32);
					}
					let t107: R<1>;
					let t108 = bits(&t98);
					if t108.count_ones() <= 2 {
						let t109 = core::mem::transmute::<R<1>, [u32; 8]>(t100);
						let mut t110 = [0u32; 8];
						let mut t111 = t108;
						while t111 != 0 {
							let j = t111.trailing_zeros() as usize;
							t111 &= t111 - 1;
							let t112 = i793a484afe7d18bd(l, lid0, splat(u32::MAX), x2, t109[j]);
							t110[j] = if t112 { u32::MAX } else { 0 };
						}
						t107 = core::mem::transmute::<[u32; 8], R<1>>(t110);
					} else {
						let t113 = splat64(x2 as usize as u64);
						t107 = i34384edc517d1117(l, lid0, t98, t113, t100);
					}
					let t114: R<1> = R([vmvnq_u32(t107[0])]);
					t99 = R([vbslq_u32(t98[0], t114[0], t99[0])]);
				}
				let t115: R<1> = R([vandq_u32(t72[0], t99[0])]);
				if any(&t115) {
					t16 = R([vorrq_u32(t16[0], t115[0])]);
				}
				let t116: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t72[0], live[0]), t13[0]), t16[0])]);
				if any(&t116) {
					let t117: R<1>;
					let t118 = bits(&t116);
					if t118.count_ones() <= 2 {
						let t119 = core::mem::transmute::<R<1>, [u32; 8]>(x11);
						let mut t120 = [0u32; 8];
						let mut t121 = t118;
						while t121 != 0 {
							let j = t121.trailing_zeros() as usize;
							t121 &= t121 - 1;
							let t122 = ic5dbd219deeb38f0(l, lid0, splat(u32::MAX), x1, t119[j]);
							t120[j] = t122;
						}
						t117 = core::mem::transmute::<[u32; 8], R<1>>(t120);
					} else {
						let t123 = splat64(x1 as usize as u64);
						t117 = iad5df55d7c5124bd(l, lid0, t116, t123, x11);
					}
					let t124 = splat(4u32);
					let t125: R<1> = R([vaddq_u32(t124[0], t117[0])]);
					let t126: R<1>;
					let t127 = bits(&t116);
					if t127.count_ones() <= 2 {
						let t128 = core::mem::transmute::<R<1>, [u32; 8]>(t125);
						let mut t129 = [0u32; 8];
						let mut t130 = t127;
						while t130 != 0 {
							let j = t130.trailing_zeros() as usize;
							t130 &= t130 - 1;
							let t131 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x4, x5.wrapping_add(j as u32), t128[j]);
							t129[j] = t131;
						}
						t126 = core::mem::transmute::<[u32; 8], R<1>>(t129);
					} else {
						let t132 = splat64(x4 as usize as u64);
						t126 = i5eb6b67aede8ef98(l, lid0, t116, t132, t1, t125);
					}
					let t133 = ix_on(t116, t126);
					x13 = ld_u32(x4 as *const u8, t133, 1);
					let t134: R<1>;
					let t135 = bits(&t116);
					if t135.count_ones() <= 2 {
						let t136 = core::mem::transmute::<R<1>, [u32; 8]>(x11);
						let mut t137 = [0u32; 8];
						let mut t138 = t135;
						while t138 != 0 {
							let j = t138.trailing_zeros() as usize;
							t138 &= t138 - 1;
							let t139 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), x1, t136[j]);
							t137[j] = t139;
						}
						t134 = core::mem::transmute::<[u32; 8], R<1>>(t137);
					} else {
						let t140 = splat64(x1 as usize as u64);
						t134 = i4e7f85ed6c92bde8(l, lid0, t116, t140, x11);
					}
					let t141 = splat(2u32);
					let t142: R<1> = R([vceqq_u32(t134[0], t141[0])]);
					let mut t143 = Z1;
					let t144: R<1> = R([vandq_u32(t116[0], t142[0])]);
					let t145: R<1> = R([vbicq_u32(t116[0], t142[0])]);
					if any(&t144) {
						let t146: R<1>;
						let t147 = bits(&t144);
						if t147.count_ones() <= 2 {
							let t148 = core::mem::transmute::<R<1>, [u32; 8]>(x12);
							let mut t149 = [0u32; 8];
							let mut t150 = t147;
							while t150 != 0 {
								let j = t150.trailing_zeros() as usize;
								t150 &= t150 - 1;
								let t151 = i9485cf7ab08bfcc9(l, lid0, splat(u32::MAX), x2, x3, t148[j]);
								t149[j] = t151;
							}
							t146 = core::mem::transmute::<[u32; 8], R<1>>(t149);
						} else {
							let t152 = splat64(x2 as usize as u64);
							t146 = i5c6150a3302bb63d(l, lid0, t144, t152, x3, x12);
						}
						t143 = R([vbslq_u32(t144[0], t146[0], t143[0])]);
					}
					{
						t143 = R([vbslq_u32(t145[0], t47[0], t143[0])]);
					}
					x14 = t143;
					let t153: R<1> = R([vceqq_u32(x14[0], t47[0])]);
					let t154 = splat(2147483648u32);
					let t155: R<1> = R([vandq_u32(x13[0], t154[0])]);
					let t156: R<1> = R([vcneq_u32(t155[0], t2[0])]);
					let t157: R<1> = R([vandq_u32(t153[0], t156[0])]);
					let t158: R<1> = R([vandq_u32(t116[0], t157[0])]);
					let mut t159: R<1> = t157;
					if any(&t158) {
						let t160: R<1>;
						let t161 = bits(&t158);
						if t161.count_ones() <= 2 {
							let t162 = core::mem::transmute::<R<1>, [u32; 8]>(x12);
							let mut t163 = [0u32; 8];
							let mut t164 = t161;
							while t164 != 0 {
								let j = t164.trailing_zeros() as usize;
								t164 &= t164 - 1;
								let t165 = i621bfe29fa52caec(l, lid0, splat(u32::MAX), x2, x3, t162[j]);
								t163[j] = t165;
							}
							t160 = core::mem::transmute::<[u32; 8], R<1>>(t163);
						} else {
							let t166 = splat64(x2 as usize as u64);
							t160 = ibbca1f04f095aa2a(l, lid0, t158, t166, x3, x12);
						}
						let t167: R<1> = R([vcneq_u32(t160[0], t47[0])]);
						t159 = R([vbslq_u32(t158[0], t167[0], t159[0])]);
					}
					let t168: R<1> = R([vandq_u32(t116[0], t159[0])]);
					if any(&t168) {
						let t169: R<1>;
						let t170 = bits(&t168);
						if t170.count_ones() <= 2 {
							let t171 = core::mem::transmute::<R<1>, [u32; 8]>(x12);
							let mut t172 = [0u32; 8];
							let mut t173 = t170;
							while t173 != 0 {
								let j = t173.trailing_zeros() as usize;
								t173 &= t173 - 1;
								let t174 = i621bfe29fa52caec(l, lid0, splat(u32::MAX), x2, x3, t171[j]);
								t172[j] = t174;
							}
							t169 = core::mem::transmute::<[u32; 8], R<1>>(t172);
						} else {
							let t175 = splat64(x2 as usize as u64);
							t169 = ibbca1f04f095aa2a(l, lid0, t168, t175, x3, x12);
						}
						let t176: R<1>;
						let t177 = bits(&t168);
						if t177.count_ones() <= 2 {
							let t178 = core::mem::transmute::<R<1>, [u32; 8]>(x12);
							let mut t179 = [0u32; 8];
							let mut t180 = t177;
							while t180 != 0 {
								let j = t180.trailing_zeros() as usize;
								t180 &= t180 - 1;
								let t181 = i621bfe29fa52caec(l, lid0, splat(u32::MAX), x2, x3, t178[j]);
								t179[j] = t181;
							}
							t176 = core::mem::transmute::<[u32; 8], R<1>>(t179);
						} else {
							let t182 = splat64(x2 as usize as u64);
							t176 = ibbca1f04f095aa2a(l, lid0, t168, t182, x3, x12);
						}
						let t183: R<2>;
						let t184 = bits(&t168);
						if t184.count_ones() <= 2 {
							let t185 = core::mem::transmute::<R<1>, [u32; 8]>(t176);
							let mut t186 = [0u32; 16];
							let mut t187 = t184;
							while t187 != 0 {
								let j = t187.trailing_zeros() as usize;
								t187 &= t187 - 1;
								let t188 = ic7abe6beb690d881(l, lid0, splat(u32::MAX), arg0, x3, t185[j]);
								let t189: u64 = t188 as usize as u64;
								t186[j] = t189 as u32;
								t186[8 + j] = (t189 >> 32) as u32;
							}
							t183 = core::mem::transmute::<[u32; 16], R<2>>(t186);
						} else {
							let t190 = splat64(arg0 as usize as u64);
							t183 = i88c3c4bed7b97d71(l, lid0, t168, t190, x3, t176);
						}
						let t191: R<1>;
						let t192 = bits(&t168);
						if t192.count_ones() <= 2 {
							let t193 = core::mem::transmute::<R<2>, [u32; 16]>(t183);
							let mut t194 = [0u32; 8];
							let mut t195 = t192;
							while t195 != 0 {
								let j = t195.trailing_zeros() as usize;
								t195 &= t195 - 1;
								let t196 = i26a8d1968575724a(l, lid0, splat(u32::MAX), ((t193[8 + j] as u64) << 32 | t193[j] as u64) as usize as *const u8);
								t194[j] = t196;
							}
							t191 = core::mem::transmute::<[u32; 8], R<1>>(t194);
						} else {
							t191 = i6cd760f636978dbc(l, lid0, t168, t183);
						}
						let t197 = splat(1u32);
						let t198: R<1> = R([vsubq_u32(t191[0], t197[0])]);
						let t199: R<2>;
						let t200 = bits(&t168);
						if t200.count_ones() <= 2 {
							let t201 = core::mem::transmute::<R<1>, [u32; 8]>(t169);
							let t202 = core::mem::transmute::<R<1>, [u32; 8]>(x13);
							let t203 = core::mem::transmute::<R<1>, [u32; 8]>(t198);
							let mut t204 = [0u32; 16];
							let mut t205 = t200;
							while t205 != 0 {
								let j = t205.trailing_zeros() as usize;
								t205 &= t205 - 1;
								let t206 = i303338d114a2f49b(l, lid0, splat(u32::MAX), arg0, x3, t201[j], t202[j], t203[j]);
								let t207: u64 = t206 as u64;
								t204[j] = t207 as u32;
								t204[8 + j] = (t207 >> 32) as u32;
							}
							t199 = core::mem::transmute::<[u32; 16], R<2>>(t204);
						} else {
							let t208 = splat64(arg0 as usize as u64);
							t199 = i3d250de784828924(l, lid0, t168, t208, x3, t169, x13, t198);
						}
						x15 = R(core::array::from_fn(|r| vbslq_u32(t168[0], t199[r], x15[r])));
					}
					let t209: R<1> = R([vbicq_u32(t116[0], t159[0])]);
					if any(&t209) {
						let t210: R<1> = R([vcneq_u32(x14[0], t47[0])]);
						let t211: R<1> = R([vandq_u32(t209[0], t210[0])]);
						if any(&t211) {
							let t212: R<2>;
							let t213 = bits(&t211);
							if t213.count_ones() <= 2 {
								let t214 = core::mem::transmute::<R<1>, [u32; 8]>(x14);
								let mut t215 = [0u32; 16];
								let mut t216 = t213;
								while t216 != 0 {
									let j = t216.trailing_zeros() as usize;
									t216 &= t216 - 1;
									let t217 = ic7abe6beb690d881(l, lid0, splat(u32::MAX), arg0, x3, t214[j]);
									let t218: u64 = t217 as usize as u64;
									t215[j] = t218 as u32;
									t215[8 + j] = (t218 >> 32) as u32;
								}
								t212 = core::mem::transmute::<[u32; 16], R<2>>(t215);
							} else {
								let t219 = splat64(arg0 as usize as u64);
								t212 = i88c3c4bed7b97d71(l, lid0, t211, t219, x3, x14);
							}
							x16 = t212;
							let t220 = addrs_w(x16, t211);
							let t221: R<1>;
							let t222 = bits(&t211);
							if t222.count_ones() <= 2 {
								let t223 = core::mem::transmute::<R<2>, [u32; 16]>(x16);
								let mut t224 = [0u32; 8];
								let mut t225 = t222;
								while t225 != 0 {
									let j = t225.trailing_zeros() as usize;
									t225 &= t225 - 1;
									let t226 = i26a8d1968575724a(l, lid0, splat(u32::MAX), ((t223[8 + j] as u64) << 32 | t223[j] as u64) as usize as *const u8);
									t224[j] = t226;
								}
								t221 = core::mem::transmute::<[u32; 8], R<1>>(t224);
							} else {
								t221 = i6cd760f636978dbc(l, lid0, t211, x16);
							}
							let t227 = splat(1u32);
							let t228: R<1> = R([vsubq_u32(t221[0], t227[0])]);
							let t229: R<2>;
							let t230 = bits(&t211);
							if t230.count_ones() <= 2 {
								let t231 = core::mem::transmute::<R<2>, [u32; 16]>(x16);
								let t232 = core::mem::transmute::<R<1>, [u32; 8]>(x13);
								let t233 = core::mem::transmute::<R<1>, [u32; 8]>(t228);
								let mut t234 = [0u32; 16];
								let mut t235 = t230;
								while t235 != 0 {
									let j = t235.trailing_zeros() as usize;
									t235 &= t235 - 1;
									let t236 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t231[8 + j] as u64) << 32 | t231[j] as u64) as usize as *const u8, t232[j], t233[j]);
									let t237: u64 = t236 as u64;
									t234[j] = t237 as u32;
									t234[8 + j] = (t237 >> 32) as u32;
								}
								t229 = core::mem::transmute::<[u32; 16], R<2>>(t234);
							} else {
								t229 = ida10d64194e4ab8c(l, lid0, t211, x16, x13, t228);
							}
							x15 = R(core::array::from_fn(|r| vbslq_u32(t211[0], t229[r], x15[r])));
						}
						let t238: R<1> = R([vbicq_u32(t209[0], t210[0])]);
						if any(&t238) {
							let t239: R<1>;
							let t240 = bits(&t238);
							if t240.count_ones() <= 2 {
								let t241 = core::mem::transmute::<R<1>, [u32; 8]>(x11);
								let mut t242 = [0u32; 8];
								let mut t243 = t240;
								while t243 != 0 {
									let j = t243.trailing_zeros() as usize;
									t243 &= t243 - 1;
									let t244 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), x1, t241[j]);
									t242[j] = t244;
								}
								t239 = core::mem::transmute::<[u32; 8], R<1>>(t242);
							} else {
								let t245 = splat64(x1 as usize as u64);
								t239 = i4e7f85ed6c92bde8(l, lid0, t238, t245, x11);
							}
							let t246: R<1>;
							let t247 = bits(&t238);
							if t247.count_ones() <= 2 {
								let mut t248 = [0u32; 8];
								let mut t249 = t247;
								while t249 != 0 {
									let j = t249.trailing_zeros() as usize;
									t249 &= t249 - 1;
									let t250 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x4, x5.wrapping_add(j as u32), 2u32);
									t248[j] = t250;
								}
								t246 = core::mem::transmute::<[u32; 8], R<1>>(t248);
							} else {
								let t251 = splat64(x4 as usize as u64);
								t246 = i5eb6b67aede8ef98(l, lid0, t238, t251, t1, t141);
							}
							let t252 = ix_on(t238, t246);
							let t253 = ld_u32(x4 as *const u8, t252, 1);
							let t254: R<1>;
							let t255 = bits(&t238);
							if t255.count_ones() <= 2 {
								let t256 = core::mem::transmute::<R<1>, [u32; 8]>(x12);
								let t257 = core::mem::transmute::<R<1>, [u32; 8]>(t239);
								let t258 = core::mem::transmute::<R<1>, [u32; 8]>(t253);
								let mut t259 = [0u32; 8];
								let mut t260 = t255;
								while t260 != 0 {
									let j = t260.trailing_zeros() as usize;
									t260 &= t260 - 1;
									let t261: *const u8 = ((t11.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(120));
									let t262 = i754bee682957cf06(l, lid0, splat(u32::MAX), t261, t256[j], t257[j], t258[j] as i32);
									t259[j] = t262;
								}
								t254 = core::mem::transmute::<[u32; 8], R<1>>(t259);
							} else {
								t254 = i7a9abf01ebb4155a(l, lid0, t238, t11.as_ptr() as *const u8, 0u32, x12, t239, t253);
							}
							let t263: R<1>;
							let t264 = bits(&t238);
							if t264.count_ones() <= 2 {
								let t265 = core::mem::transmute::<R<1>, [u32; 8]>(x12);
								let mut t266 = [0u32; 8];
								let mut t267 = t264;
								while t267 != 0 {
									let j = t267.trailing_zeros() as usize;
									t267 &= t267 - 1;
									let t268 = i096e30986a79374c(l, lid0, splat(u32::MAX), x2, t265[j], 1u32);
									t266[j] = t268;
								}
								t263 = core::mem::transmute::<[u32; 8], R<1>>(t266);
							} else {
								let t269 = splat64(x2 as usize as u64);
								t263 = i5fc9e3d704c246fd(l, lid0, t238, t269, x12, 1u32);
							}
							let t270 = splat(1u32);
							let t271: R<1> = R([vsubq_u32(t263[0], t270[0])]);
							let t272 = splat64(arg0 as usize as u64);
							let t273 = ie26c776c012e6ba3(l, lid0, t238, t272, t254, x13, t271);
							x15 = R(core::array::from_fn(|r| vbslq_u32(t238[0], t273[r], x15[r])));
						}
					}
					let t274 = lt64s(x9, x15);
					let t275: R<1> = R([vandq_u32(t116[0], t274[0])]);
					{
						x9 = R(core::array::from_fn(|r| vbslq_u32(t275[0], x15[r], x9[r])));
					}
				}
			}
		}
		let t276: R<1> = R([vbicq_u32(vandq_u32(t12[0], live[0]), t13[0])]);
		let t277 = x10;
		x10 = x10.wrapping_add(1u32);
	}
	res = x9 + splat64(1i64 as u64);
	return res;
}

/// `text_unicode`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1a501dcdb57c7204(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: &mut R<1>) -> R<1> {
    let a0: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z1; 7];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x2 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
	let t0 = splat(a0);
	let t1: R<1> = R([vcltq_u32(x2[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	let mut t3: R<1> = t1;
	if any(&t2) {
		let t4 = ix_on(t2, x2);
		let t5 = ld_u8(a1 as *const u8, t4, 1);
		let t6 = splat(123i32 as u32);
		let t7: R<1> = R([vceqq_u32(t5[0], t6[0])]);
		t3 = R([vbslq_u32(t2[0], t7[0], t3[0])]);
	}
	let t8: R<1> = R([vandq_u32(live[0], t3[0])]);
	if any(&t8) {
		let t9 = splat(1u32);
		let t10: R<1> = R([vaddq_u32(x2[0], t9[0])]);
		x3 = R([vbslq_u32(t8[0], t10[0], x3[0])]);
		x4 = R([vbslq_u32(t8[0], x3[0], x4[0])]);
		let mut t11 = t8;
		loop {
			let t12 = bits(&t11);
			if t12.count_ones() <= 2 {
				let mut t13 = t12;
				while t13 != 0 {
					let j = t13.trailing_zeros() as usize;
					t13 &= t13 - 1;
					let t14 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
					let mut x4_j: u32 = t14[j];
					loop {
						let mut t15: bool = x4_j < a0;
						if t15 {
							t15 = ((a1.wrapping_add((x4_j as u64) as usize) as *const u8).read_unaligned() as i32) != 125i32;
						}
						if !t15 { break; }
						let t16 = x4_j;
						x4_j = x4_j.wrapping_add(1u32);
					}
					let mut t17 = words1(x4);
					t17[j] = x4_j as u32;
					x4 = regs1(t17);
				}
				break;
			}
			let t18: R<1> = R([vcltq_u32(x4[0], t0[0])]);
			let t19: R<1> = R([vandq_u32(t11[0], t18[0])]);
			let mut t20: R<1> = t18;
			if any(&t19) {
				let t21 = ix_on(t19, x4);
				let t22 = ld_u8(a1 as *const u8, t21, 1);
				let t23 = splat(125i32 as u32);
				let t24: R<1> = R([vcneq_u32(t22[0], t23[0])]);
				t20 = R([vbslq_u32(t19[0], t24[0], t20[0])]);
			}
			t11 = R([vandq_u32(t11[0], t20[0])]);
			if !any(&t11) { break; }
			let t25: R<1> = R([vandq_u32(t11[0], live[0])]);
			let t26 = x4;
			x4 = R([vsubq_u32(x4[0], t25[0])]);
		}
		let t27: R<1> = R([vcltq_u32(x4[0], t0[0])]);
		let mut t28 = Z1;
		let t29: R<1> = R([vandq_u32(t8[0], t27[0])]);
		let t30: R<1> = R([vbicq_u32(t8[0], t27[0])]);
		{
			let t31: R<1> = R([vaddq_u32(x4[0], t9[0])]);
			t28 = R([vbslq_u32(t29[0], t31[0], t28[0])]);
		}
		{
			t28 = R([vbslq_u32(t30[0], x4[0], t28[0])]);
		}
		x5 = R([vbslq_u32(t8[0], t28[0], x5[0])]);
	}
	let t32: R<1> = R([vbicq_u32(live[0], t3[0])]);
	if any(&t32) {
		x3 = R([vbslq_u32(t32[0], x2[0], x3[0])]);
		let t33: R<1>;
		let t34 = bits(&t32);
		if t34.count_ones() <= 2 {
			let t35 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t36 = [0u32; 8];
			let mut t37 = t34;
			while t37 != 0 {
				let j = t37.trailing_zeros() as usize;
				t37 &= t37 - 1;
				let t38 = i9ff7f83863c5fd9d(l, lid0, splat(u32::MAX), a1, t35[j], a0, 4u32);
				t36[j] = t38;
			}
			t33 = core::mem::transmute::<[u32; 8], R<1>>(t36);
		} else {
			let t39 = splat64(a1 as usize as u64);
			t33 = i10dfb54ebaf6a1b2(l, lid0, t32, t39, x2, t0, 4u32);
		}
		x5 = R([vbslq_u32(t32[0], t33[0], x5[0])]);
		x4 = R([vbslq_u32(t32[0], t33[0], x4[0])]);
		let t40 = splat(4294967295u32);
		let t41: R<1> = R([vceqq_u32(x4[0], t40[0])]);
		let t42: R<1> = R([vandq_u32(t32[0], t41[0])]);
		{
			res = R([vbslq_u32(t42[0], t40[0], res[0])]);
			live = R([vbicq_u32(live[0], t42[0])]);
		}
	}
	if any(&live) {
		let t43: R<1>;
		let t44 = bits(&live);
		if t44.count_ones() <= 2 {
			let t45 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let t46 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
			let mut t47 = [0u32; 8];
			let mut t48 = t44;
			while t48 != 0 {
				let j = t48.trailing_zeros() as usize;
				t48 &= t48 - 1;
				let t49 = ie82998d9b2da8f8a(l, lid0, splat(u32::MAX), a1, t45[j], t46[j]);
				t47[j] = t49;
			}
			t43 = core::mem::transmute::<[u32; 8], R<1>>(t47);
		} else {
			let t50 = splat64(a1 as usize as u64);
			t43 = ibf118471dbc77c47(l, lid0, live, t50, x3, x4);
		}
		x6 = t43;
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], x5[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
		let t51 = splat(4294967295u32);
		let t52: R<1> = R([vceqq_u32(x6[0], t51[0])]);
		let t53: R<1> = R([vandq_u32(live[0], t52[0])]);
		{
			res = R([vbslq_u32(t53[0], t51[0], res[0])]);
			live = R([vbicq_u32(live[0], t53[0])]);
		}
		if any(&live) {
			let t54 = splat(55296u32);
			let t55: R<1> = R([vcgeq_u32(x6[0], t54[0])]);
			let t56 = splat(56320u32);
			let t57: R<1> = R([vcltq_u32(x6[0], t56[0])]);
			let t58: R<1> = R([vandq_u32(t55[0], t57[0])]);
			let t59: R<1> = R([vandq_u32(live[0], t58[0])]);
			let mut t60: R<1> = t58;
			if any(&t59) {
				let t61 = splat(1u32);
				let t62: R<1> = R([vaddq_u32(x5[0], t61[0])]);
				let t63: R<1> = R([vcltq_u32(t62[0], t0[0])]);
				t60 = R([vbslq_u32(t59[0], t63[0], t60[0])]);
			}
			let t64: R<1> = R([vandq_u32(live[0], t60[0])]);
			let mut t65: R<1> = t60;
			if any(&t64) {
				let t66 = ix_on(t64, x5);
				let t67 = ld_u8(a1 as *const u8, t66, 1);
				let t68 = splat(92i32 as u32);
				let t69: R<1> = R([vceqq_u32(t67[0], t68[0])]);
				t65 = R([vbslq_u32(t64[0], t69[0], t65[0])]);
			}
			let t70: R<1> = R([vandq_u32(live[0], t65[0])]);
			let mut t71: R<1> = t65;
			if any(&t70) {
				let t72 = splat(1u32);
				let t73: R<1> = R([vaddq_u32(x5[0], t72[0])]);
				let t74 = ix_on(t70, t73);
				let t75 = ld_u8(a1 as *const u8, t74, 1);
				let t76 = splat(117i32 as u32);
				let t77: R<1> = R([vceqq_u32(t75[0], t76[0])]);
				t71 = R([vbslq_u32(t70[0], t77[0], t71[0])]);
			}
			let t78: R<1> = R([vandq_u32(live[0], t71[0])]);
			if any(&t78) {
				let t79 = splat(2u32);
				let t80: R<1> = R([vaddq_u32(x5[0], t79[0])]);
				let t81: R<1>;
				let t82 = bits(&t78);
				if t82.count_ones() <= 2 {
					let t83 = core::mem::transmute::<R<1>, [u32; 8]>(t80);
					let mut t84 = [0u32; 8];
					let mut t85 = t82;
					while t85 != 0 {
						let j = t85.trailing_zeros() as usize;
						t85 &= t85 - 1;
						let t86 = i9ff7f83863c5fd9d(l, lid0, splat(u32::MAX), a1, t83[j], a0, 4u32);
						t84[j] = t86;
					}
					t81 = core::mem::transmute::<[u32; 8], R<1>>(t84);
				} else {
					let t87 = splat64(a1 as usize as u64);
					t81 = i10dfb54ebaf6a1b2(l, lid0, t78, t87, t80, t0, 4u32);
				}
				x7 = t81;
				let t88: R<1> = R([vceqq_u32(x7[0], t51[0])]);
				let mut t89 = Z1;
				let t90: R<1> = R([vandq_u32(t78[0], t88[0])]);
				let t91: R<1> = R([vbicq_u32(t78[0], t88[0])]);
				{
					t89 = R([vbslq_u32(t90[0], t51[0], t89[0])]);
				}
				if any(&t91) {
					let t92: R<1> = R([vaddq_u32(x5[0], t79[0])]);
					let t93: R<1>;
					let t94 = bits(&t91);
					if t94.count_ones() <= 2 {
						let t95 = core::mem::transmute::<R<1>, [u32; 8]>(t92);
						let t96 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
						let mut t97 = [0u32; 8];
						let mut t98 = t94;
						while t98 != 0 {
							let j = t98.trailing_zeros() as usize;
							t98 &= t98 - 1;
							let t99 = ie82998d9b2da8f8a(l, lid0, splat(u32::MAX), a1, t95[j], t96[j]);
							t97[j] = t99;
						}
						t93 = core::mem::transmute::<[u32; 8], R<1>>(t97);
					} else {
						let t100 = splat64(a1 as usize as u64);
						t93 = ibf118471dbc77c47(l, lid0, t91, t100, t92, x7);
					}
					t89 = R([vbslq_u32(t91[0], t93[0], t89[0])]);
				}
				x8 = t89;
				let t101: R<1> = R([vcgeq_u32(x8[0], t56[0])]);
				let t102 = splat(57344u32);
				let t103: R<1> = R([vcltq_u32(x8[0], t102[0])]);
				let t104: R<1> = R([vandq_u32(t101[0], t103[0])]);
				let t105: R<1> = R([vandq_u32(t78[0], t104[0])]);
				if any(&t105) {
					(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t105[0], x7[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
					let t106: R<1> = R([vsubq_u32(x6[0], t54[0])]);
					let t107: R<1> = R([vshlq_u32(t106[0], vdupq_n_s32((10u32 & 31) as i32))]);
					let t108 = splat(65536u32);
					let t109: R<1> = R([vaddq_u32(t108[0], t107[0])]);
					let t110: R<1> = R([vsubq_u32(x8[0], t56[0])]);
					let t111: R<1> = R([vaddq_u32(t109[0], t110[0])]);
					res = R([vbslq_u32(t105[0], t111[0], res[0])]);
					live = R([vbicq_u32(live[0], t105[0])]);
				}
			}
			if any(&live) {
				let t112: R<1>;
				let t113 = bits(&live);
				if t113.count_ones() <= 2 {
					let t114 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
					let mut t115 = [0u32; 8];
					let mut t116 = t113;
					while t116 != 0 {
						let j = t116.trailing_zeros() as usize;
						t116 &= t116 - 1;
						let t117 = i79dee5d0bcb56b80(l, lid0, splat(u32::MAX), t114[j]);
						t115[j] = if t117 { u32::MAX } else { 0 };
					}
					t112 = core::mem::transmute::<[u32; 8], R<1>>(t115);
				} else {
					t112 = i917c19a67cad7346(l, lid0, live, x6);
				}
				let mut t118 = Z1;
				let t119: R<1> = R([vandq_u32(live[0], t112[0])]);
				let t120: R<1> = R([vbicq_u32(live[0], t112[0])]);
				{
					t118 = R([vbslq_u32(t119[0], x6[0], t118[0])]);
				}
				{
					t118 = R([vbslq_u32(t120[0], t51[0], t118[0])]);
				}
				res = R([vbslq_u32(live[0], t118[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `xt_full`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1a56240d19f65836(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>, x3: R<2>, x4: R<1>, x5b: *const u8, x5i: u32, x6: R<1>, x7: R<1>, x8: R<1>, x9: R<1>, x10: R<1>, x11: R<1>) -> [[u8; 120]; 8] {
	let mut x12 = [[0u8; 120]; 8];
	let mut live = k;
	let mut res: [[u8; 120]; 8] = [[0u8; 120]; 8];
	if !any(&live) { return res; }
	let t0 = iota(0u32);
	let t1 = words1(t0);
	stj_u64(live, x0, |j| ((x12.as_mut_ptr() as *const u8) as *mut u8).add(t1[j] as usize * 120));
	let t2 = words1(t0);
	stj_u64(live, x1, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t2[j] as usize * 120));
	let t3 = words1(t0);
	stj_u64(live, x2, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t3[j] as usize * 120));
	let t4 = words1(t0);
	stj_u64(live, x3, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t4[j] as usize * 120));
	let t5 = words1(t0);
	stj_u32(live, x4, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t5[j] as usize * 120));
	let t6 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t6[j] != 0 { core::ptr::copy((x5b as *const u8).wrapping_add((x5i.wrapping_add(j as u32) as usize).wrapping_mul(120)), ((x12.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(120)) as *mut u8, 56); } }
	let t7 = words1(t0);
	stj_u32(live, x6, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *mut u8).add(t7[j] as usize * 120));
	let t8 = words1(t0);
	stj_u32(live, x7, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(100u64 as usize) as *mut u8).add(t8[j] as usize * 120));
	let t9 = words1(t0);
	stj_u32(live, x8, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(104u64 as usize) as *mut u8).add(t9[j] as usize * 120));
	let t10 = words1(t0);
	stj_u32(live, x9, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(108u64 as usize) as *mut u8).add(t10[j] as usize * 120));
	let t11 = words1(t0);
	stj_u32(live, x10, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *mut u8).add(t11[j] as usize * 120));
	let t12 = words1(t0);
	stj_u32(live, x11, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(116u64 as usize) as *mut u8).add(t12[j] as usize * 120));
	for j in 0..8 { { res[j] = (((x12.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(120)) as *const [u8; 120]).read_unaligned(); } }
	return res;
}

/// `rr_sym_at`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1a98d90487dd19e9(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	res = 328u32.wrapping_add(8u32.wrapping_mul(x1)) as u64;
	return res;
}

/// `desc_row`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1aa6751cc6d63e6d(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<2> {
	let [mut x2, mut x4, mut x5, mut x6] = [Z1; 4];
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = addrs_w(x0, live);
	x2 = ldj_u32(|j| (t0[j] as *const u8) as *const u8);
	let t1 = x0 + splat64(8u64);
	let t2: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(8u64 as u64 as usize));
	x3 = t1;
	let t3 = addrs_w(x3, live);
	x4 = Z1;
	x5 = x2;
	loop {
		let t4: R<1> = R([vcltq_u32(x4[0], x5[0])]);
		let t5: R<1> = R([vandq_u32(t4[0], live[0])]);
		if !any(&t5) { break; }
		let t6: R<1> = R([vaddq_u32(x4[0], x5[0])]);
		x6 = R([vshlq_u32(t6[0], vdupq_n_s32(-1))]);
		let t7: R<1> = R([vshlq_n_u32::<5>(x6[0])]);
		let t8: R<1> = R([vshrq_n_u32::<27>(x6[0])]);
		let t9 = cat_w(t7, t8);
		let t10 = x3 + t9;
		let t11 = lda_u32(t10, live);
		let t12: R<1> = R([vcltq_u32(t11[0], x1[0])]);
		let t13: R<1> = R([vandq_u32(t12[0], live[0])]);
		if any(&t13) {
			let t14 = splat(1u32);
			x4 = R([vaddq_u32(x6[0], t14[0])]);
		} else {
			x5 = x6;
		}
	}
	let t15: R<1> = R([vcltq_u32(x4[0], x2[0])]);
	let t16: R<1> = R([vandq_u32(live[0], t15[0])]);
	let mut t17: R<1> = t15;
	if any(&t16) {
		let t18: R<1> = R([vshlq_n_u32::<5>(x4[0])]);
		let t19: R<1> = R([vshrq_n_u32::<27>(x4[0])]);
		let t20 = cat_w(t18, t19);
		let t21 = x3 + t20;
		let t22 = lda_u32(t21, t16);
		let t23: R<1> = R([vceqq_u32(t22[0], x1[0])]);
		t17 = R([vbslq_u32(t16[0], t23[0], t17[0])]);
	}
	let mut t24 = Z2;
	let t25: R<1> = R([vandq_u32(live[0], t17[0])]);
	let t26: R<1> = R([vbicq_u32(live[0], t17[0])]);
	{
		let t27: R<1> = R([vshlq_n_u32::<5>(x4[0])]);
		let t28: R<1> = R([vshrq_n_u32::<27>(x4[0])]);
		let t29 = cat_w(t27, t28);
		let t30 = x3 + t29;
		t24 = R(core::array::from_fn(|r| vbslq_u32(t25[0], t30[r], t24[r])));
	}
	{
		let t31 = splat64(0u64);
		t24 = R(core::array::from_fn(|r| vbslq_u32(t26[0], t31[r], t24[r])));
	}
	res = t24;
	return res;
}

/// `atom_is`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1adf0b85fe0ad118(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: *const u8) -> R<1> {
    let a0: u32 = (x2.wrapping_add(8usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x4, mut x5, mut x6, mut x7, mut x8] = [Z1; 5];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = if4f8b1f886891105(l, lid0, live, x0, 88u32, 1u32);
	let t0 = Z1;
	let t1: R<1> = R([vceqq_u32(x1[0], t0[0])]);
	let mut t2 = Z1;
	let t3: R<1> = R([vandq_u32(live[0], t1[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], t1[0])]);
	{
		t2 = R([vbslq_u32(t3[0], t0[0], t2[0])]);
	}
	if any(&t4) {
		let t5 = splat(1u32);
		let t6: R<1> = R([vsubq_u32(x1[0], t5[0])]);
		let t7: R<1>;
		let t8 = bits(&t4);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<1>, [u32; 8]>(t6);
			let mut t10 = [0u32; 8];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i8eaea66ddcbc26ce(l, lid0, splat(u32::MAX), x0, t9[j]);
				t10[j] = t12;
			}
			t7 = core::mem::transmute::<[u32; 8], R<1>>(t10);
		} else {
			t7 = ifdd4ef724b8c941a(l, lid0, t4, x0, t6);
		}
		t2 = R([vbslq_u32(t4[0], t7[0], t2[0])]);
	}
	x4 = t2;
	x5 = ifdd4ef724b8c941a(l, lid0, live, x0, x1);
	x6 = splat(a0);
	let mut t13 = live;
	loop {
		let t14 = i3f6fd0a92e38e31c(l, lid0, t13, x2, &mut x6, &mut x7);
		x8 = R([vbslq_u32(t13[0], t14[0], x8[0])]);
		let t15: R<1> = R([vcneq_u32(t14[0], t0[0])]);
		let t16 = splat(4294967295u32);
		let t17: R<1> = R([vcneq_u32(x8[0], t16[0])]);
		let t18: R<1> = R([vandq_u32(t15[0], t17[0])]);
		t13 = R([vandq_u32(t13[0], t18[0])]);
		if !any(&t13) { break; }
		x9 = 0u32;
		let mut t19 = t13;
		loop {
			let t20 = splat(x9);
			let t21: R<1> = R([vcltq_u32(t20[0], x8[0])]);
			t19 = R([vandq_u32(t19[0], t21[0])]);
			if !any(&t19) { break; }
			let t22: R<1> = R([vcgeq_u32(x4[0], x5[0])]);
			let t23: R<1> = R([vbicq_u32(t19[0], t22[0])]);
			let mut t24: R<1> = t22;
			if any(&t23) {
				let t25 = splat(x3);
				let t26: R<1> = R([vaddq_u32(t25[0], x4[0])]);
				let t27 = ix_on(t23, t26);
				let t28 = ld_u8(a1 as *const u8, t27, 1);
				let t29: R<1> = R([vshlq_u32(x7[0], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x9) & 31) as i32)))]);
				let t30 = splat(255u32);
				let t31: R<1> = R([vandq_u32(t29[0], t30[0])]);
				let t32: R<1> = R([vcneq_u32(t28[0], t31[0])]);
				t24 = R([vbslq_u32(t23[0], t32[0], t24[0])]);
			}
			let t33: R<1> = R([vandq_u32(t24[0], t19[0])]);
			if any(&t33) {
				let t34 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t19[0], t34[0], res[0])]);
				live = R([vbicq_u32(live[0], t19[0])]);
			}
			let t35: R<1> = R([vandq_u32(t19[0], live[0])]);
			let t36 = x9;
			x9 = x9.wrapping_add(1u32);
			let t37 = x4;
			x4 = R([vsubq_u32(x4[0], t35[0])]);
			t19 = R([vandq_u32(t19[0], live[0])]);
		}
		t13 = R([vandq_u32(t13[0], live[0])]);
	}
	if any(&live) {
		let t38: R<1> = R([vceqq_u32(x8[0], t0[0])]);
		let t39: R<1> = R([vceqq_u32(x4[0], x5[0])]);
		let t40: R<1> = R([vandq_u32(t38[0], t39[0])]);
		res = R([vbslq_u32(live[0], t40[0], res[0])]);
		return res;
	}
	res
}

/// `merge_enc_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1ae07010479e9f9d(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_88: u32 = 0;
	let mut x9_100: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i25387e31e9d877d6(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
	let t5 = ice8caa1ae42aa2e5(l, lid0, live, t3, t0.as_ptr(), t4);
	x9_88 = (t5.as_ptr().wrapping_add(88) as *const u32).read_unaligned();
	x9_100 = (t5.as_ptr().wrapping_add(100) as *const u32).read_unaligned();
	let t6 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t7: u32;
	if t6 {
		t7 = 0u32;
	} else {
		t7 = x9_100.wrapping_mul(x9_88);
	}
	res = t7;
	return res;
}

/// `probe_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1b10311cb0d47a03(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: u32, x3: R<2>) -> [[u8; 200]; 8] {
	let mut x4 = [[0u8; 200]; 8];
	let mut live = k;
	let mut res: [[u8; 200]; 8] = [[0u8; 200]; 8];
	if !any(&live) { return res; }
	let t0 = i83b9a2288b0dd3c6(l, lid0, live, x0, x1);
	let t1 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t1[j] != 0 { core::ptr::copy(t0.as_ptr(), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 200); } }
	let t2 = splat(1u32);
	let t3 = iota(0u32);
	let t4 = words1(t3);
	stj_u32(live, t2, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(136u64 as usize) as *mut u8).add(t4[j] as usize * 200));
	let t5 = splat64(x2 as u64);
	let t6 = words1(t3);
	stj_u64(live, t5, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *mut u8).add(t6[j] as usize * 200));
	let t7 = words1(t3);
	stj_u64(live, x3, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *mut u8).add(t7[j] as usize * 200));
	for j in 0..8 { { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *const [u8; 200]).read_unaligned(); } }
	return res;
}

/// `ch_lower`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1b15abe6b7965685(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<1>, x3: R<1>, x4: R<1>, x5: *const u8, x6: R<1>, x7: bool) -> R<1> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x19: bool = false;
	let mut x30: u32 = 0;
	let mut x37: u32 = 0;
	let mut x40: u32 = 0;
	let mut x42: u32 = 0;
	let mut x43: u32 = 0;
	let mut x45: u32 = 0;
	let mut x63: u32 = 0;
	let mut x72: u32 = 0;
	let mut x83: u32 = 0;
	let mut x91: u32 = 0;
	let [mut x11, mut x15, mut x16, mut x17, mut x18, mut x22, mut x23, mut x24, mut x25, mut x26, mut x27, mut x29, mut x31, mut x33, mut x34, mut x35, mut x36, mut x38, mut x39, mut x41, mut x46, mut x48, mut x53, mut x54, mut x55, mut x56, mut x57, mut x58, mut x59, mut x60, mut x61, mut x62, mut x64, mut x66, mut x67, mut x68, mut x69, mut x70, mut x71, mut x73, mut x74, mut x75, mut x76, mut x77, mut x78, mut x80, mut x81, mut x82, mut x84, mut x86, mut x87, mut x88, mut x89, mut x90, mut x92, mut x94, mut x95, mut x96, mut x97] = [Z1; 59];
	let [mut x8, mut x9, mut x10, mut x12, mut x13, mut x14, mut x20, mut x21, mut x28, mut x32, mut x44, mut x47, mut x49, mut x50, mut x51, mut x52, mut x65, mut x79, mut x85, mut x93] = [Z2; 20];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ic1fe778c3b70f869(l, lid0, live, x0, x2);
	let t1 = splat(4294967295u32);
	let t2: R<1> = R([vceqq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		let t4 = Z1;
		res = R([vbslq_u32(t3[0], t4[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t5 = splat64(a0 as usize as u64);
		let t6 = splat(a1);
		let t7 = Z1;
		x8 = ie26c776c012e6ba3(l, lid0, live, t5, t6, x2, t7);
		let t8 = splat(1u32);
		x9 = ie26c776c012e6ba3(l, lid0, live, t5, t6, x2, t8);
		let t9 = splat(2u32);
		x10 = ie26c776c012e6ba3(l, lid0, live, t5, t6, x2, t9);
		x11 = iec90e63457119a67(l, lid0, live, x0, x1, x8, x9);
		let t10: R<2>;
		let t11 = bits(&live);
		if t11.count_ones() <= 2 {
			let mut t12 = [0u32; 16];
			let mut t13 = t11;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 29u32);
				let t15: u64 = t14 as u64;
				t12[j] = t15 as u32;
				t12[8 + j] = (t15 >> 32) as u32;
			}
			t10 = core::mem::transmute::<[u32; 16], R<2>>(t12);
		} else {
			let t16 = i33c18fc931fb820f(l, lid0, live, x1, 29u32);
			t10 = splat64(t16 as u64);
		}
		x12 = t10;
		let t17: R<2>;
		let t18 = bits(&live);
		if t18.count_ones() <= 2 {
			let mut t19 = [0u32; 16];
			let mut t20 = t18;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 28u32);
				let t22: u64 = t21 as u64;
				t19[j] = t22 as u32;
				t19[8 + j] = (t22 >> 32) as u32;
			}
			t17 = core::mem::transmute::<[u32; 16], R<2>>(t19);
		} else {
			let t23 = i33c18fc931fb820f(l, lid0, live, x1, 28u32);
			t17 = splat64(t23 as u64);
		}
		x13 = t17;
		let t24: R<2>;
		let t25 = bits(&live);
		if t25.count_ones() <= 2 {
			let mut t26 = [0u32; 16];
			let mut t27 = t25;
			while t27 != 0 {
				let j = t27.trailing_zeros() as usize;
				t27 &= t27 - 1;
				let t28 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 30u32);
				let t29: u64 = t28 as u64;
				t26[j] = t29 as u32;
				t26[8 + j] = (t29 >> 32) as u32;
			}
			t24 = core::mem::transmute::<[u32; 16], R<2>>(t26);
		} else {
			let t30 = i33c18fc931fb820f(l, lid0, live, x1, 30u32);
			t24 = splat64(t30 as u64);
		}
		x14 = t24;
		x15 = t1;
		x16 = t1;
		x17 = t7;
		x18 = t7;
		x19 = 1i32 != 0;
		let t31 = splat64(0i64 as u64);
		x20 = t31;
		x21 = t31;
		x22 = i4710c361ddf8cade(l, lid0, live, x0, x8, x9, 1i32 != 0, t31, t31);
		let mut t32 = live;
		loop {
			let t33: R<1> = R([vcneq_u32(x22[0], t1[0])]);
			t32 = R([vandq_u32(t32[0], t33[0])]);
			if !any(&t32) { break; }
			x20 = i06075312dc75a2e4(l, lid0, t32, x0, x22);
			x21 = i42f483990c06e008(l, lid0, t32, x0, x22);
			x19 = 0i32 != 0;
			let t34 = splat(a2);
			let t35 = splat(4u32);
			let t36 = ie26c776c012e6ba3(l, lid0, t32, t5, t34, x22, t35);
			let t37 = splat(5u32);
			let t38 = ie26c776c012e6ba3(l, lid0, t32, t5, t34, x22, t37);
			let t39: R<1>;
			let t40 = bits(&t32);
			if t40.count_ones() <= 2 {
				let t41 = core::mem::transmute::<R<2>, [u32; 16]>(t36);
				let t42 = core::mem::transmute::<R<2>, [u32; 16]>(t38);
				let mut t43 = [0u32; 8];
				let mut t44 = t40;
				while t44 != 0 {
					let j = t44.trailing_zeros() as usize;
					t44 &= t44 - 1;
					let t45 = if1d43c2cef214975(l, lid0, splat(u32::MAX), x1, ((t41[8 + j] as u64) << 32 | t41[j] as u64) as i64, ((t42[8 + j] as u64) << 32 | t42[j] as u64) as i64);
					t43[j] = if t45 { u32::MAX } else { 0 };
				}
				t39 = core::mem::transmute::<[u32; 8], R<1>>(t43);
			} else {
				let t46 = splat64(x1 as usize as u64);
				t39 = i5528e4c787dc5f79(l, lid0, t32, t46, t36, t38);
			}
			let t47: R<1> = R([vmvnq_u32(t39[0])]);
			let t48: R<1> = R([vandq_u32(t32[0], t47[0])]);
			{
				let t49 = x18;
				x18 = R([vsubq_u32(x18[0], t48[0])]);
				let t50: R<1> = R([vcgtq_u32(x3[0], t7[0])]);
				let t51: R<1> = R([vceqq_u32(x18[0], x3[0])]);
				let t52: R<1> = R([vandq_u32(t50[0], t51[0])]);
				let t53: R<1> = R([vandq_u32(t48[0], t52[0])]);
				{
					x15 = R([vbslq_u32(t53[0], x22[0], x15[0])]);
					x16 = R([vbslq_u32(t53[0], x17[0], x16[0])]);
				}
			}
			let t54 = x17;
			x17 = R([vsubq_u32(x17[0], t32[0])]);
			let t55: R<1> = R([vandq_u32(t32[0], live[0])]);
			x22 = i4710c361ddf8cade(l, lid0, t55, x0, x8, x9, x19, x20, x21);
		}
		let t56: R<1> = R([vmvnq_u32(x11[0])]);
		let t57: R<1> = R([vaddq_u32(x18[0], t8[0])]);
		let t58: R<1> = R([vceqq_u32(x3[0], t57[0])]);
		x23 = R([vandq_u32(t56[0], t58[0])]);
		let t59 = splat64(((-1i32) as i64) as u64);
		let t60 = splat64(((-1i32) as i64) as u64);
		x24 = ia5d3aec5dfe2a5db(l, lid0, live, x0, x8, x9, t59, t60);
		let t61: R<1> = R([x8[0]]);
		let t62: R<1> = R([vaddq_u32(x4[0], t7[0])]);
		let t63 = words1(t62);
		stj_u32(live, t61, |j| (x1 as *mut u8).add(t63[j] as usize * 1));
		let t64: R<1> = R([x9[0]]);
		let t65 = splat(4u32);
		let t66: R<1> = R([vaddq_u32(x4[0], t65[0])]);
		let t67 = words1(t66);
		stj_u32(live, t64, |j| (x1 as *mut u8).add(t67[j] as usize * 1));
		let t68: R<1> = R([x10[0]]);
		let t69 = splat(8u32);
		let t70: R<1> = R([vaddq_u32(x4[0], t69[0])]);
		let t71 = words1(t70);
		stj_u32(live, t68, |j| (x1 as *mut u8).add(t71[j] as usize * 1));
		let t72 = i98c172d91fd3e365(l, lid0, live, x0, x8);
		let t73 = splat(12u32);
		let t74: R<1> = R([vaddq_u32(x4[0], t73[0])]);
		let t75 = words1(t74);
		stj_u32(live, t72, |j| (x1 as *mut u8).add(t75[j] as usize * 1));
		let t76 = splat(16u32);
		let t77: R<1> = R([vaddq_u32(x4[0], t76[0])]);
		let t78 = words1(t77);
		stj_u32(live, x16, |j| (x1 as *mut u8).add(t78[j] as usize * 1));
		let mut t79 = Z1;
		let t80: R<1> = R([vandq_u32(live[0], x11[0])]);
		let t81: R<1> = R([vbicq_u32(live[0], x11[0])]);
		{
			t79 = R([vbslq_u32(t80[0], t7[0], t79[0])]);
		}
		{
			let mut t82 = Z1;
			let t83: R<1> = R([vandq_u32(t81[0], x23[0])]);
			let t84: R<1> = R([vbicq_u32(t81[0], x23[0])]);
			{
				t82 = R([vbslq_u32(t83[0], t9[0], t82[0])]);
			}
			{
				t82 = R([vbslq_u32(t84[0], t8[0], t82[0])]);
			}
			t79 = R([vbslq_u32(t81[0], t82[0], t79[0])]);
		}
		let t85 = splat(20u32);
		let t86: R<1> = R([vaddq_u32(x4[0], t85[0])]);
		let t87 = words1(t86);
		stj_u32(live, t79, |j| (x1 as *mut u8).add(t87[j] as usize * 1));
		let mut t88 = Z1;
		let t89: R<1> = R([vandq_u32(live[0], x23[0])]);
		let t90: R<1> = R([vbicq_u32(live[0], x23[0])]);
		{
			t88 = R([vbslq_u32(t89[0], t8[0], t88[0])]);
		}
		{
			t88 = R([vbslq_u32(t90[0], t7[0], t88[0])]);
		}
		let t91: R<1> = R([vaddq_u32(x17[0], t88[0])]);
		let t92 = splat(24u32);
		let t93: R<1> = R([vaddq_u32(x4[0], t92[0])]);
		let t94 = words1(t93);
		stj_u32(live, t91, |j| (x1 as *mut u8).add(t94[j] as usize * 1));
		let t95 = splat(28u32);
		let t96: R<1> = R([vaddq_u32(x4[0], t95[0])]);
		let t97 = words1(t96);
		stj_u32(live, t7, |j| (x1 as *mut u8).add(t97[j] as usize * 1));
		let t98 = splat(32u32);
		let t99: R<1> = R([vaddq_u32(x4[0], t98[0])]);
		let t100 = words1(t99);
		stj_u32(live, x24, |j| (x1 as *mut u8).add(t100[j] as usize * 1));
		let t101 = splat(36u32);
		let t102: R<1> = R([vaddq_u32(x4[0], t101[0])]);
		let t103 = words1(t102);
		stj_u32(live, x2, |j| (x1 as *mut u8).add(t103[j] as usize * 1));
		let t104 = splat(40u32);
		let t105: R<1> = R([vaddq_u32(x4[0], t104[0])]);
		let t106 = words1(t105);
		stj_u32(live, x3, |j| (x1 as *mut u8).add(t106[j] as usize * 1));
		let t107 = splat(44u32);
		let t108: R<1> = R([vaddq_u32(x4[0], t107[0])]);
		let t109 = words1(t108);
		stj_u32(live, t7, |j| (x1 as *mut u8).add(t109[j] as usize * 1));
		x25 = t73;
		x26 = t7;
		x27 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x28 = splat64(0u64);
		let t110: R<1> = R([vandq_u32(live[0], x23[0])]);
		if any(&t110) {
			let t111: R<1> = R([vmulq_u32(t65[0], x25[0])]);
			let t112: R<1> = R([vaddq_u32(x4[0], t111[0])]);
			let t113 = splat(7u32);
			let t114 = words1(t112);
			stj_u32(t110, t113, |j| (x1 as *mut u8).add(t114[j] as usize * 1));
			let t115: R<1> = R([x10[0]]);
			let t116: R<1> = R([vaddq_u32(x25[0], t8[0])]);
			let t117: R<1> = R([vmulq_u32(t65[0], t116[0])]);
			let t118: R<1> = R([vaddq_u32(x4[0], t117[0])]);
			let t119 = words1(t118);
			stj_u32(t110, t115, |j| (x1 as *mut u8).add(t119[j] as usize * 1));
			let t120: R<1> = R([vaddq_u32(x25[0], t9[0])]);
			let t121: R<1> = R([vmulq_u32(t65[0], t120[0])]);
			let t122: R<1> = R([vaddq_u32(x4[0], t121[0])]);
			let t123 = words1(t122);
			stj_u32(t110, x24, |j| (x1 as *mut u8).add(t123[j] as usize * 1));
			let t124 = splat(3u32);
			let t125: R<1> = R([vaddq_u32(x25[0], t124[0])]);
			let t126: R<1> = R([vmulq_u32(t65[0], t125[0])]);
			let t127: R<1> = R([vaddq_u32(x4[0], t126[0])]);
			let t128 = splat(511u32);
			let t129 = words1(t127);
			stj_u32(t110, t128, |j| (x1 as *mut u8).add(t129[j] as usize * 1));
			let t130: R<1> = R([vaddq_u32(x25[0], t65[0])]);
			let t131: R<1> = R([vmulq_u32(t65[0], t130[0])]);
			let t132: R<1> = R([vaddq_u32(x4[0], t131[0])]);
			let t133 = words1(t132);
			stj_u32(t110, t1, |j| (x1 as *mut u8).add(t133[j] as usize * 1));
			let t134 = splat(5u32);
			let t135: R<1> = R([vaddq_u32(x25[0], t134[0])]);
			let t136: R<1> = R([vmulq_u32(t65[0], t135[0])]);
			let t137: R<1> = R([vaddq_u32(x4[0], t136[0])]);
			let t138 = words1(t137);
			stj_u32(t110, t1, |j| (x1 as *mut u8).add(t138[j] as usize * 1));
			let t139 = splat(6u32);
			let t140: R<1> = R([vaddq_u32(x25[0], t139[0])]);
			let t141: R<1> = R([vmulq_u32(t65[0], t140[0])]);
			let t142: R<1> = R([vaddq_u32(x4[0], t141[0])]);
			let t143 = words1(t142);
			stj_u32(t110, t7, |j| (x1 as *mut u8).add(t143[j] as usize * 1));
			x29 = t7;
			x30 = 0u32;
			let mut t144 = t110;
			loop {
				let t145 = splat(x30);
				let t146: R<1> = R([vcltq_u32(t145[0], x24[0])]);
				t144 = R([vandq_u32(t144[0], t146[0])]);
				if !any(&t144) { break; }
				let t147 = splat64(((-1i32) as i64) as u64);
				let t148 = splat64(((-1i32) as i64) as u64);
				let t149 = splat64((x30 as i64) as u64);
				x31 = i44b1a49fa3207243(l, lid0, t144, x0, x8, x9, t147, t148, t149);
				let t150: R<1> = R([vceqq_u32(x31[0], t1[0])]);
				let t151: R<1> = R([vandq_u32(t144[0], t150[0])]);
				{
					res = R([vbslq_u32(t151[0], t69[0], res[0])]);
					live = R([vbicq_u32(live[0], t151[0])]);
				}
				let t152: R<1> = R([vandq_u32(t144[0], live[0])]);
				if any(&t152) {
					let t153 = cat_w(lo(x31), Z1);
					x33 = i4b76c1719a32b096(l, lid0, t152, x0, x8, t153, &mut x32);
					x34 = t7;
					let t154: R<1> = R([vaddq_u32(x25[0], t69[0])]);
					let t155 = splat(4u32.wrapping_mul(x30));
					x35 = R([vaddq_u32(t154[0], t155[0])]);
					let t156: R<1> = R([vmulq_u32(t65[0], x35[0])]);
					let t157: R<1> = R([vaddq_u32(x4[0], t156[0])]);
					let t158 = words1(t157);
					stj_u32(t152, t7, |j| (x1 as *mut u8).add(t158[j] as usize * 1));
					let t159: R<1> = R([vceqq_u32(x33[0], t8[0])]);
					let t160: R<1> = R([vandq_u32(t152[0], t159[0])]);
					if any(&t160) {
						let t161: R<1>;
						let t162 = bits(&t160);
						if t162.count_ones() <= 2 {
							let t163 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
							let t164 = core::mem::transmute::<R<1>, [u32; 8]>(x35);
							let t165 = core::mem::transmute::<R<2>, [u32; 16]>(x32);
							let mut t166 = [0u32; 8];
							let mut t167 = t162;
							while t167 != 0 {
								let j = t167.trailing_zeros() as usize;
								t167 &= t167 - 1;
								let t168 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t163[j], t164[j], ((t165[8 + j] as u64) << 32 | t165[j] as u64) as i64);
								t166[j] = t168;
							}
							t161 = core::mem::transmute::<[u32; 8], R<1>>(t166);
						} else {
							t161 = i942dc814623c258a(l, lid0, t160, x1, x4, x35, x32);
						}
						x36 = t161;
						let t169: R<1> = R([vcneq_u32(x36[0], t1[0])]);
						let t170: R<1> = R([vandq_u32(t160[0], t169[0])]);
						if any(&t170) {
							x33 = R([vbslq_u32(t170[0], t124[0], x33[0])]);
							let t171: R<1> = R([vaddq_u32(x36[0], t8[0])]);
							let t172: R<1> = R([vmulq_u32(t65[0], t171[0])]);
							let t173: R<1> = R([vaddq_u32(x4[0], t172[0])]);
							let t174 = ix_on(t170, t173);
							let t175 = ld_u32(x1 as *const u8, t174, 1);
							x34 = R([vbslq_u32(t170[0], t175[0], x34[0])]);
						}
						let t176: R<1> = R([vbicq_u32(t160[0], t169[0])]);
						{
							let t177: R<1>;
							let t178 = bits(&t176);
							if t178.count_ones() <= 2 {
								let mut t179 = [0u32; 8];
								let mut t180 = t178;
								while t180 != 0 {
									let j = t180.trailing_zeros() as usize;
									t180 &= t180 - 1;
									let t181 = ia74b283322bfa4b0(l, lid0, splat(u32::MAX), 0u32, 254u32, x30);
									t179[j] = t181;
								}
								t177 = core::mem::transmute::<[u32; 8], R<1>>(t179);
							} else {
								let t182 = ia74b283322bfa4b0(l, lid0, t176, 0u32, 254u32, x30);
								t177 = splat(t182);
							}
							x34 = R([vbslq_u32(t176[0], t177[0], x34[0])]);
						}
					}
					let t183: R<1> = R([vbicq_u32(t152[0], t159[0])]);
					if any(&t183) {
						let t184: R<1> = R([vceqq_u32(x33[0], t139[0])]);
						let t185: R<1> = R([vandq_u32(t183[0], t184[0])]);
						{
							res = R([vbslq_u32(t185[0], t139[0], res[0])]);
							live = R([vbicq_u32(live[0], t185[0])]);
						}
						let t186: R<1> = R([vbicq_u32(t183[0], t184[0])]);
						if any(&t186) {
							let t187: R<1> = R([vceqq_u32(x33[0], t7[0])]);
							let t188: R<1> = R([vandq_u32(t186[0], t187[0])]);
							{
								res = R([vbslq_u32(t188[0], t69[0], res[0])]);
								live = R([vbicq_u32(live[0], t188[0])]);
							}
						}
					}
					let t189: R<1> = R([vandq_u32(t152[0], live[0])]);
					if any(&t189) {
						let t190: R<1> = R([vceqq_u32(x33[0], t65[0])]);
						let t191: R<1> = R([vceqq_u32(x33[0], t134[0])]);
						let t192: R<1> = R([vorrq_u32(t190[0], t191[0])]);
						let t193: R<1> = R([vandq_u32(t189[0], t192[0])]);
						{
							let t194 = splat(1u32.wrapping_shl(x30 as u32));
							let t195: R<1> = R([vorrq_u32(x29[0], t194[0])]);
							x29 = R([vbslq_u32(t193[0], t195[0], x29[0])]);
						}
						let t196: R<1> = R([vmulq_u32(t65[0], x35[0])]);
						let t197: R<1> = R([vaddq_u32(x4[0], t196[0])]);
						let t198 = words1(t197);
						stj_u32(t189, x33, |j| (x1 as *mut u8).add(t198[j] as usize * 1));
						let t199: R<1> = R([vaddq_u32(x35[0], t8[0])]);
						let t200: R<1> = R([vmulq_u32(t65[0], t199[0])]);
						let t201: R<1> = R([vaddq_u32(x4[0], t200[0])]);
						let t202 = words1(t201);
						stj_u32(t189, x34, |j| (x1 as *mut u8).add(t202[j] as usize * 1));
						let t203: R<1> = R([x32[0]]);
						let t204: R<1> = R([vaddq_u32(x35[0], t9[0])]);
						let t205: R<1> = R([vmulq_u32(t65[0], t204[0])]);
						let t206: R<1> = R([vaddq_u32(x4[0], t205[0])]);
						let t207 = words1(t206);
						stj_u32(t189, t203, |j| (x1 as *mut u8).add(t207[j] as usize * 1));
						let t208 = shr64(x32, 32u64 as u32);
						let t209: R<1> = R([t208[0]]);
						let t210: R<1> = R([vaddq_u32(x35[0], t124[0])]);
						let t211: R<1> = R([vmulq_u32(t65[0], t210[0])]);
						let t212: R<1> = R([vaddq_u32(x4[0], t211[0])]);
						let t213 = words1(t212);
						stj_u32(t189, t209, |j| (x1 as *mut u8).add(t213[j] as usize * 1));
					}
				}
				let t214: R<1> = R([vandq_u32(t144[0], live[0])]);
				let t215 = x30;
				x30 = x30.wrapping_add(1u32);
				t144 = R([vandq_u32(t144[0], live[0])]);
			}
			let t216: R<1> = R([vandq_u32(t110[0], live[0])]);
			if any(&t216) {
				let t217: R<1> = R([vaddq_u32(x25[0], t113[0])]);
				let t218: R<1> = R([vmulq_u32(t65[0], t217[0])]);
				let t219: R<1> = R([vaddq_u32(x4[0], t218[0])]);
				let t220 = words1(t219);
				stj_u32(t216, x29, |j| (x1 as *mut u8).add(t220[j] as usize * 1));
				let t221: R<1> = R([vmulq_u32(t65[0], x24[0])]);
				let t222: R<1> = R([vaddq_u32(t69[0], t221[0])]);
				let t223: R<1> = R([vaddq_u32(x25[0], t222[0])]);
				x25 = R([vbslq_u32(t216[0], t223[0], x25[0])]);
				x26 = R([vbslq_u32(t216[0], t8[0], x26[0])]);
				let t224 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x27 = R([vbslq_u32(t216[0], t224[0], x27[0])]);
			}
		}
		if any(&live) {
			x37 = 0u32;
			let mut t225 = live;
			loop {
				let t226 = splat(x37);
				let t227: R<1> = R([vcltq_u32(t226[0], x17[0])]);
				t225 = R([vandq_u32(t225[0], t227[0])]);
				if !any(&t225) { break; }
				let mut t228 = Z1;
				x38 = t1;
				let t229: R<1> = R([vcneq_u32(x15[0], t1[0])]);
				let t230: R<1> = R([vandq_u32(vdupq_n_u32(if x37 == 0u32 { u32::MAX } else { 0 }), t229[0])]);
				let t231: R<1> = R([vandq_u32(t225[0], t230[0])]);
				{
					x38 = R([vbslq_u32(t231[0], x16[0], x38[0])]);
				}
				let t232: R<1> = R([vbicq_u32(t225[0], t230[0])]);
				if any(&t232) {
					let t233: R<1> = R([vcneq_u32(x15[0], t1[0])]);
					let t234: R<1> = R([vorrq_u32(vdupq_n_u32(if x37 > 0u32 { u32::MAX } else { 0 }), t233[0])]);
					x39 = R([vorrq_u32(t234[0], x23[0])]);
					x40 = 0u32;
					let mut t235 = t232;
					loop {
						let t236 = splat(x40);
						let t237: R<1> = R([vcltq_u32(t236[0], x17[0])]);
						let t238: R<1> = R([vceqq_u32(x38[0], t1[0])]);
						let t239: R<1> = R([vandq_u32(t237[0], t238[0])]);
						let t240: R<1> = R([vandq_u32(t239[0], x39[0])]);
						t235 = R([vandq_u32(t235[0], t240[0])]);
						if !any(&t235) { break; }
						let t241 = shr64(x28, (x40 as u64) as u32);
						let t242: R<1> = R([vandq_u32(t241[0], t8[0])]);
						let t243 = eq64(cat_w(t242, Z1), splat64(0u64));
						let t244: R<1> = R([vandq_u32(t235[0], t243[0])]);
						let mut t245: R<1> = t243;
						if any(&t244) {
							let t246 = splat(x40);
							let t247 = if4d319851b0d938c(l, lid0, t244, x0, x8, x9, t246);
							let t248 = ibc10524b7bea158f(l, lid0, t244, x0, x1, x4, x25, x8, x9, t247, x11, x23, x10);
							t245 = R([vbslq_u32(t244[0], t248[0], t245[0])]);
						}
						let t249: R<1> = R([vandq_u32(t235[0], t245[0])]);
						{
							let t250 = splat(x40);
							x38 = R([vbslq_u32(t249[0], t250[0], x38[0])]);
						}
						let t251: R<1> = R([vandq_u32(t235[0], live[0])]);
						let t252 = x40;
						x40 = x40.wrapping_add(1u32);
					}
					x41 = R([vcneq_u32(x38[0], t1[0])]);
					x42 = 0u32;
					let mut t253 = t232;
					loop {
						let t254 = splat(x42);
						let t255: R<1> = R([vcltq_u32(t254[0], x17[0])]);
						let t256: R<1> = R([vceqq_u32(x38[0], t1[0])]);
						let t257: R<1> = R([vandq_u32(t255[0], t256[0])]);
						t253 = R([vandq_u32(t253[0], t257[0])]);
						if !any(&t253) { break; }
						let t258 = shr64(x28, (x42 as u64) as u32);
						let t259: R<1> = R([vandq_u32(t258[0], t8[0])]);
						let t260 = eq64(cat_w(t259, Z1), splat64(0u64));
						let t261: R<1> = R([vandq_u32(t253[0], t260[0])]);
						let mut t262: R<1> = t260;
						if any(&t261) {
							let t263 = splat(x42);
							let t264 = if4d319851b0d938c(l, lid0, t261, x0, x8, x9, t263);
							let t265 = i5592ac19e78bd451(l, lid0, t261, x0, x1, x4, x25, x8, x9, t264);
							t262 = R([vbslq_u32(t261[0], t265[0], t262[0])]);
						}
						let t266: R<1> = R([vandq_u32(t253[0], t262[0])]);
						{
							let t267 = splat(x42);
							x38 = R([vbslq_u32(t266[0], t267[0], x38[0])]);
						}
						let t268: R<1> = R([vandq_u32(t253[0], live[0])]);
						let t269 = x42;
						x42 = x42.wrapping_add(1u32);
					}
					x43 = 0u32;
					let mut t270 = t232;
					loop {
						let t271 = bits(&t270);
						if t271.count_ones() <= 2 {
							let mut t272 = t271;
							while t272 != 0 {
								let j = t272.trailing_zeros() as usize;
								t272 &= t272 - 1;
								let t273 = core::mem::transmute::<R<1>, [u32; 8]>(x17);
								let mut x17_j: u32 = t273[j];
								let t274 = core::mem::transmute::<R<2>, [u32; 16]>(x28);
								let mut x28_j: u64 = (t274[8 + j] as u64) << 32 | t274[j] as u64;
								let t275 = core::mem::transmute::<R<1>, [u32; 8]>(x38);
								let mut x38_j: u32 = t275[j];
								let mut x43_j: u32 = x43;
								loop {
									let mut t276: bool = x43_j < x17_j;
									if t276 {
										t276 = x38_j == 4294967295u32;
									}
									if !t276 { break; }
									if (((((x28_j).wrapping_shr((((x43_j) as u64)) as u32)) & (1u64))) == (0u64)) {
										x38_j = x43_j;
									}
									let t277 = x43_j;
									x43_j = x43_j.wrapping_add(1u32);
								}
								let mut t278 = words1(x38);
								t278[j] = x38_j as u32;
								x38 = regs1(t278);
							}
							break;
						}
						let t279 = splat(x43);
						let t280: R<1> = R([vcltq_u32(t279[0], x17[0])]);
						let t281: R<1> = R([vceqq_u32(x38[0], t1[0])]);
						let t282: R<1> = R([vandq_u32(t280[0], t281[0])]);
						t270 = R([vandq_u32(t270[0], t282[0])]);
						if !any(&t270) { break; }
						let t283 = shr64(x28, (x43 as u64) as u32);
						let t284: R<1> = R([vandq_u32(t283[0], t8[0])]);
						let t285 = eq64(cat_w(t284, Z1), splat64(0u64));
						let t286: R<1> = R([vandq_u32(t270[0], t285[0])]);
						{
							let t287 = splat(x43);
							x38 = R([vbslq_u32(t286[0], t287[0], x38[0])]);
						}
						let t288: R<1> = R([vandq_u32(t270[0], live[0])]);
						let t289 = x43;
						x43 = x43.wrapping_add(1u32);
					}
					let t290: R<1> = R([vcneq_u32(x38[0], t1[0])]);
					let t291 = splat(if x7 { u32::MAX } else { 0 });
					let t292: R<1> = R([vandq_u32(t290[0], t291[0])]);
					let t293: R<1> = R([vmvnq_u32(x41[0])]);
					let t294: R<1> = R([vandq_u32(t292[0], t293[0])]);
					let t295: R<1> = R([vandq_u32(t232[0], t294[0])]);
					if any(&t295) {
						let t296 = if4d319851b0d938c(l, lid0, t295, x0, x8, x9, x38);
						let t297 = splat(a2);
						x44 = ie26c776c012e6ba3(l, lid0, t295, t5, t297, t296, t65);
						let t298 = ne64(x44, x12);
						let t299 = ne64(x44, x13);
						let t300: R<1> = R([vandq_u32(t298[0], t299[0])]);
						let t301 = ne64(x44, x14);
						let t302: R<1> = R([vandq_u32(t300[0], t301[0])]);
						let t303: R<1> = R([vandq_u32(t295[0], t302[0])]);
						let mut t304: R<1> = t302;
						if any(&t303) {
							let t305 = if4d319851b0d938c(l, lid0, t303, x0, x8, x9, x38);
							let t306 = i5592ac19e78bd451(l, lid0, t303, x0, x1, x4, x25, x8, x9, t305);
							t304 = R([vbslq_u32(t303[0], t306[0], t304[0])]);
						}
						let t307: R<1> = R([vandq_u32(t295[0], t304[0])]);
						if any(&t307) {
							x38 = R([vbslq_u32(t307[0], t1[0], x38[0])]);
							x45 = 0u32;
							let mut t308 = t307;
							loop {
								let t309: R<1> = R([vceqq_u32(x38[0], t1[0])]);
								let t310: R<1> = R([vandq_u32(vdupq_n_u32(if x45 < 64u32 { u32::MAX } else { 0 }), t309[0])]);
								t308 = R([vandq_u32(t308[0], t310[0])]);
								if !any(&t308) { break; }
								let t311 = splat(x45);
								let t312: R<1> = R([vaddq_u32(x6[0], t311[0])]);
								let t313 = ix_on(t308, t312);
								x46 = ld_u8(x5 as *const u8, t313, 1);
								let t314: R<1> = R([vcltq_u32(x46[0], x17[0])]);
								let mut t315 = Z2;
								let t316: R<1> = R([vandq_u32(t308[0], t314[0])]);
								let t317: R<1> = R([vbicq_u32(t308[0], t314[0])]);
								if any(&t316) {
									let t318 = if4d319851b0d938c(l, lid0, t316, x0, x8, x9, x46);
									let t319 = ie26c776c012e6ba3(l, lid0, t316, t5, t297, t318, t65);
									t315 = R(core::array::from_fn(|r| vbslq_u32(t316[0], t319[r], t315[r])));
								}
								{
									t315 = R(core::array::from_fn(|r| vbslq_u32(t317[0], x12[r], t315[r])));
								}
								x47 = t315;
								let t320: R<1> = R([vcltq_u32(x46[0], x17[0])]);
								let t321: R<1> = R([x46[0]]);
								let t322 = shrv64(x28, t321);
								let t323: R<1> = R([vandq_u32(t322[0], t8[0])]);
								let t324 = eq64(cat_w(t323, Z1), splat64(0u64));
								let t325: R<1> = R([vandq_u32(t320[0], t324[0])]);
								let t326 = ne64(x47, x12);
								let t327: R<1> = R([vandq_u32(t325[0], t326[0])]);
								let t328 = ne64(x47, x13);
								let t329: R<1> = R([vandq_u32(t327[0], t328[0])]);
								let t330 = ne64(x47, x14);
								let t331: R<1> = R([vandq_u32(t329[0], t330[0])]);
								let t332: R<1> = R([vandq_u32(t308[0], t331[0])]);
								let mut t333: R<1> = t331;
								if any(&t332) {
									let t334 = if4d319851b0d938c(l, lid0, t332, x0, x8, x9, x46);
									let t335 = i5592ac19e78bd451(l, lid0, t332, x0, x1, x4, x25, x8, x9, t334);
									t333 = R([vbslq_u32(t332[0], t335[0], t333[0])]);
								}
								let t336: R<1> = R([vandq_u32(t308[0], t333[0])]);
								{
									x38 = R([vbslq_u32(t336[0], x46[0], x38[0])]);
								}
								let t337: R<1> = R([vandq_u32(t308[0], live[0])]);
								let t338 = x45;
								x45 = x45.wrapping_add(1u32);
							}
						}
					}
				}
				let t339: R<1> = R([x38[0]]);
				let t340 = shlv64(splat64(1u64), t339);
				let t341 = x28 | t340;
				x28 = R(core::array::from_fn(|r| vbslq_u32(t225[0], t341[r], x28[r])));
				x48 = if4d319851b0d938c(l, lid0, t225, x0, x8, x9, x38);
				x49 = i06075312dc75a2e4(l, lid0, t225, x0, x48);
				x50 = i42f483990c06e008(l, lid0, t225, x0, x48);
				let t342 = splat(a2);
				x51 = ie26c776c012e6ba3(l, lid0, t225, t5, t342, x48, t65);
				let t343 = splat(5u32);
				x52 = ie26c776c012e6ba3(l, lid0, t225, t5, t342, x48, t343);
				x53 = ia5d3aec5dfe2a5db(l, lid0, t225, x0, x8, x9, x49, x50);
				let t344 = eq64(x51, x14);
				let t345: R<1> = R([vandq_u32(t225[0], t344[0])]);
				if any(&t345) {
					x54 = x25;
					x55 = iba62014ca1eff46f(l, lid0, t345, x0, x1, x4, x25, x8, x9, x48, &mut x26, &mut x54);
					let t346: R<1> = R([vcneq_u32(x55[0], t7[0])]);
					let t347: R<1> = R([vandq_u32(t345[0], t346[0])]);
					{
						res = R([vbslq_u32(t347[0], x55[0], res[0])]);
						live = R([vbicq_u32(live[0], t347[0])]);
					}
					let t348: R<1> = R([vbicq_u32(vandq_u32(t345[0], live[0]), t228[0])]);
					if any(&t348) {
						x25 = R([vbslq_u32(t348[0], x54[0], x25[0])]);
						t228 = R([vorrq_u32(t228[0], t348[0])]);
					}
				}
				let t349: R<1> = R([vbicq_u32(vandq_u32(t225[0], live[0]), t228[0])]);
				if any(&t349) {
					let t350: R<1>;
					let t351 = bits(&t349);
					if t351.count_ones() <= 2 {
						let t352 = core::mem::transmute::<R<2>, [u32; 16]>(x51);
						let t353 = core::mem::transmute::<R<2>, [u32; 16]>(x52);
						let mut t354 = [0u32; 8];
						let mut t355 = t351;
						while t355 != 0 {
							let j = t355.trailing_zeros() as usize;
							t355 &= t355 - 1;
							let t356 = i73fa946f29de2e4b(l, lid0, splat(u32::MAX), x1, ((t352[8 + j] as u64) << 32 | t352[j] as u64) as i64, ((t353[8 + j] as u64) << 32 | t353[j] as u64) as i64);
							t354[j] = t356;
						}
						t350 = core::mem::transmute::<[u32; 8], R<1>>(t354);
					} else {
						let t357 = splat64(x1 as usize as u64);
						t350 = ib11963d2e941ea5c(l, lid0, t349, t357, x51, x52);
					}
					x56 = t350;
					let t358: R<1> = R([vcneq_u32(x56[0], t7[0])]);
					let t359: R<1> = R([vandq_u32(t349[0], t358[0])]);
					if any(&t359) {
						x57 = x25;
						let t360: R<1> = R([vceqq_u32(x56[0], t9[0])]);
						let t361 = eq64(x51, x13);
						x58 = ic4d2151a9244ea62(l, lid0, t359, x0, x1, x4, x25, x8, x9, x48, t360, t361, &mut x26, &mut x57);
						let t362: R<1> = R([vcneq_u32(x58[0], t7[0])]);
						let t363: R<1> = R([vandq_u32(t359[0], t362[0])]);
						{
							res = R([vbslq_u32(t363[0], x58[0], res[0])]);
							live = R([vbicq_u32(live[0], t363[0])]);
						}
						let t364: R<1> = R([vbicq_u32(vandq_u32(t359[0], live[0]), t228[0])]);
						if any(&t364) {
							x25 = R([vbslq_u32(t364[0], x57[0], x25[0])]);
							t228 = R([vorrq_u32(t228[0], t364[0])]);
						}
					}
					let t365: R<1> = R([vbicq_u32(vandq_u32(t349[0], live[0]), t228[0])]);
					if any(&t365) {
						let t366: R<1> = R([vcneq_u32(x15[0], t1[0])]);
						x59 = R([vandq_u32(vdupq_n_u32(if x37 == 0u32 { u32::MAX } else { 0 }), t366[0])]);
						let t367: R<1> = R([vceqq_u32(x15[0], t1[0])]);
						let t368 = eq64(x51, x12);
						let t369: R<1> = R([vorrq_u32(t367[0], t368[0])]);
						let mut t370 = Z1;
						let t371: R<1> = R([vandq_u32(t365[0], t369[0])]);
						let t372: R<1> = R([vbicq_u32(t365[0], t369[0])]);
						{
							t370 = R([vbslq_u32(t371[0], t7[0], t370[0])]);
						}
						{
							let mut t373 = Z1;
							let t374: R<1> = R([vandq_u32(t372[0], x59[0])]);
							let t375: R<1> = R([vbicq_u32(t372[0], x59[0])]);
							{
								t373 = R([vbslq_u32(t374[0], t9[0], t373[0])]);
							}
							{
								let t376: R<1> = R([vcltq_u32(x38[0], x16[0])]);
								let mut t377 = Z1;
								let t378: R<1> = R([vandq_u32(t375[0], t376[0])]);
								let t379: R<1> = R([vbicq_u32(t375[0], t376[0])]);
								{
									t377 = R([vbslq_u32(t378[0], t65[0], t377[0])]);
								}
								{
									let t380 = splat(3u32);
									t377 = R([vbslq_u32(t379[0], t380[0], t377[0])]);
								}
								t373 = R([vbslq_u32(t375[0], t377[0], t373[0])]);
							}
							t370 = R([vbslq_u32(t372[0], t373[0], t370[0])]);
						}
						x60 = t370;
						x61 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						x62 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						x63 = 0u32;
						let mut t381 = t365;
						loop {
							let t382 = splat(x63);
							let t383: R<1> = R([vcltq_u32(t382[0], x53[0])]);
							t381 = R([vandq_u32(t381[0], t383[0])]);
							if !any(&t381) { break; }
							let t384 = splat64((x63 as i64) as u64);
							x64 = i44b1a49fa3207243(l, lid0, t381, x0, x8, x9, x49, x50, t384);
							let t385: R<1> = R([vceqq_u32(x64[0], t1[0])]);
							let t386: R<1> = R([vandq_u32(t381[0], t385[0])]);
							{
								res = R([vbslq_u32(t386[0], t69[0], res[0])]);
								live = R([vbicq_u32(live[0], t386[0])]);
							}
							let t387: R<1> = R([vandq_u32(t381[0], live[0])]);
							if any(&t387) {
								let t388 = cat_w(lo(x64), Z1);
								x66 = i4b76c1719a32b096(l, lid0, t387, x0, x8, t388, &mut x65);
								let t389: R<1> = R([vceqq_u32(x66[0], t7[0])]);
								let t390: R<1> = R([vandq_u32(t387[0], t389[0])]);
								{
									res = R([vbslq_u32(t390[0], t69[0], res[0])]);
									live = R([vbicq_u32(live[0], t390[0])]);
								}
								let t391: R<1> = R([vandq_u32(t387[0], live[0])]);
								if any(&t391) {
									let t392: R<1> = R([vceqq_u32(x66[0], t8[0])]);
									let t393: R<1> = R([vandq_u32(t391[0], t392[0])]);
									let mut t394: R<1> = t392;
									if any(&t393) {
										let t395: R<1>;
										let t396 = bits(&t393);
										if t396.count_ones() <= 2 {
											let t397 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
											let t398 = core::mem::transmute::<R<1>, [u32; 8]>(x25);
											let t399 = core::mem::transmute::<R<2>, [u32; 16]>(x65);
											let mut t400 = [0u32; 8];
											let mut t401 = t396;
											while t401 != 0 {
												let j = t401.trailing_zeros() as usize;
												t401 &= t401 - 1;
												let t402 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t397[j], t398[j], ((t399[8 + j] as u64) << 32 | t399[j] as u64) as i64);
												t400[j] = t402;
											}
											t395 = core::mem::transmute::<[u32; 8], R<1>>(t400);
										} else {
											t395 = i942dc814623c258a(l, lid0, t393, x1, x4, x25, x65);
										}
										let t403: R<1> = R([vceqq_u32(t395[0], t1[0])]);
										t394 = R([vbslq_u32(t393[0], t403[0], t394[0])]);
									}
									let t404: R<1> = R([vandq_u32(t391[0], t394[0])]);
									{
										let t405 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
										x61 = R([vbslq_u32(t404[0], t405[0], x61[0])]);
									}
									let t406 = splat(6u32);
									let t407: R<1> = R([vceqq_u32(x66[0], t406[0])]);
									let t408: R<1> = R([vandq_u32(t391[0], t407[0])]);
									{
										let t409 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
										x62 = R([vbslq_u32(t408[0], t409[0], x62[0])]);
									}
								}
							}
							let t410: R<1> = R([vandq_u32(t381[0], live[0])]);
							let t411 = x63;
							x63 = x63.wrapping_add(1u32);
							t381 = R([vandq_u32(t381[0], live[0])]);
						}
						let t412: R<1> = R([vbicq_u32(vandq_u32(t365[0], live[0]), t228[0])]);
						if any(&t412) {
							let t413 = eq64(x51, x12);
							let mut t414 = Z1;
							let t415: R<1> = R([vandq_u32(t412[0], t413[0])]);
							let t416: R<1> = R([vbicq_u32(t412[0], t413[0])]);
							{
								t414 = R([vbslq_u32(t415[0], t1[0], t414[0])]);
							}
							if any(&t416) {
								let t417: R<1>;
								let t418 = bits(&t416);
								if t418.count_ones() <= 2 {
									let t419 = core::mem::transmute::<R<2>, [u32; 16]>(x52);
									let t420 = core::mem::transmute::<R<1>, [u32; 8]>(x53);
									let mut t421 = [0u32; 8];
									let mut t422 = t418;
									while t422 != 0 {
										let j = t422.trailing_zeros() as usize;
										t422 &= t422 - 1;
										let t423 = iad5eb08a509cbcdc(l, lid0, splat(u32::MAX), x1, ((t419[8 + j] as u64) << 32 | t419[j] as u64) as i64, t420[j]);
										t421[j] = t423;
									}
									t417 = core::mem::transmute::<[u32; 8], R<1>>(t421);
								} else {
									let t424 = splat64(x1 as usize as u64);
									t417 = if1a36b5535dd44a3(l, lid0, t416, t424, x52, x53);
								}
								t414 = R([vbslq_u32(t416[0], t417[0], t414[0])]);
							}
							x67 = t414;
							x70 = t7;
							let t425 = eq64(x51, x12);
							let t426: R<1> = R([vandq_u32(t412[0], t425[0])]);
							if any(&t426) {
								x71 = t1;
								x72 = 0u32;
								let mut t427 = t426;
								loop {
									let t428: R<1> = R([vceqq_u32(x71[0], t1[0])]);
									let t429: R<1> = R([vandq_u32(vdupq_n_u32(if x72 < 6u32 { u32::MAX } else { 0 }), t428[0])]);
									t427 = R([vandq_u32(t427[0], t429[0])]);
									if !any(&t427) { break; }
									let t430: R<2>;
									let t431 = bits(&t427);
									if t431.count_ones() <= 2 {
										let mut t432 = [0u32; 16];
										let mut t433 = t431;
										while t433 != 0 {
											let j = t433.trailing_zeros() as usize;
											t433 &= t433 - 1;
											let t434 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x72));
											let t435: u64 = t434 as u64;
											t432[j] = t435 as u32;
											t432[8 + j] = (t435 >> 32) as u32;
										}
										t430 = core::mem::transmute::<[u32; 16], R<2>>(t432);
									} else {
										let t436 = i33c18fc931fb820f(l, lid0, t427, x1, 7u32.wrapping_add(x72));
										t430 = splat64(t436 as u64);
									}
									let t437 = ne64(t430, splat64(0i64 as u64));
									let t438: R<1> = R([vandq_u32(t427[0], t437[0])]);
									let mut t439: R<1> = t437;
									if any(&t438) {
										let t440: R<2>;
										let t441 = bits(&t438);
										if t441.count_ones() <= 2 {
											let mut t442 = [0u32; 16];
											let mut t443 = t441;
											while t443 != 0 {
												let j = t443.trailing_zeros() as usize;
												t443 &= t443 - 1;
												let t444 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x72));
												let t445: u64 = t444 as u64;
												t442[j] = t445 as u32;
												t442[8 + j] = (t445 >> 32) as u32;
											}
											t440 = core::mem::transmute::<[u32; 16], R<2>>(t442);
										} else {
											let t446 = i33c18fc931fb820f(l, lid0, t438, x1, 7u32.wrapping_add(x72));
											t440 = splat64(t446 as u64);
										}
										let t447 = eq64(t440, x52);
										t439 = R([vbslq_u32(t438[0], t447[0], t439[0])]);
									}
									let t448: R<1> = R([vandq_u32(t427[0], t439[0])]);
									{
										let t449 = splat(x72);
										x71 = R([vbslq_u32(t448[0], t449[0], x71[0])]);
									}
									let t450: R<1> = R([vandq_u32(t427[0], live[0])]);
									let t451 = x72;
									x72 = x72.wrapping_add(1u32);
								}
								let t452: R<1> = R([vceqq_u32(x71[0], t1[0])]);
								let t453: R<1> = R([vandq_u32(t426[0], t452[0])]);
								{
									let t454 = splat(7u32);
									res = R([vbslq_u32(t453[0], t454[0], res[0])]);
									live = R([vbicq_u32(live[0], t453[0])]);
								}
								let t455: R<1> = R([vbicq_u32(vandq_u32(t426[0], live[0]), t228[0])]);
								if any(&t455) {
									let t456: R<1> = R([vorrq_u32(x61[0], x62[0])]);
									let t457: R<1> = R([vandq_u32(t455[0], t456[0])]);
									{
										res = R([vbslq_u32(t457[0], t343[0], res[0])]);
										live = R([vbicq_u32(live[0], t457[0])]);
									}
									let t458: R<1> = R([vbicq_u32(vandq_u32(t455[0], live[0]), t228[0])]);
									if any(&t458) {
										x68 = R([vbslq_u32(t458[0], t343[0], x68[0])]);
										x69 = R([vbslq_u32(t458[0], x71[0], x69[0])]);
									}
								}
							}
							let t459: R<1> = R([vbicq_u32(t412[0], t425[0])]);
							if any(&t459) {
								let t460 = eq64(x51, x13);
								let t461: R<1> = R([vandq_u32(t459[0], t460[0])]);
								if any(&t461) {
									let t462: R<1> = R([vmvnq_u32(x59[0])]);
									let t463: R<1> = R([vandq_u32(t462[0], x61[0])]);
									let t464: R<1> = R([vandq_u32(t461[0], t463[0])]);
									{
										res = R([vbslq_u32(t464[0], t65[0], res[0])]);
										live = R([vbicq_u32(live[0], t464[0])]);
									}
									let t465: R<1> = R([vbicq_u32(vandq_u32(t461[0], live[0]), t228[0])]);
									if any(&t465) {
										let mut t466 = Z1;
										let t467: R<1> = R([vandq_u32(t465[0], x59[0])]);
										let t468: R<1> = R([vbicq_u32(t465[0], x59[0])]);
										{
											t466 = R([vbslq_u32(t467[0], t8[0], t466[0])]);
										}
										{
											t466 = R([vbslq_u32(t468[0], t65[0], t466[0])]);
										}
										x68 = R([vbslq_u32(t465[0], t466[0], x68[0])]);
										let t469: R<1> = R([vceqq_u32(x67[0], t1[0])]);
										let mut t470 = Z1;
										let t471: R<1> = R([vandq_u32(t465[0], t469[0])]);
										let t472: R<1> = R([vbicq_u32(t465[0], t469[0])]);
										{
											let t473 = splat(255u32);
											t470 = R([vbslq_u32(t471[0], t473[0], t470[0])]);
										}
										{
											t470 = R([vbslq_u32(t472[0], x67[0], t470[0])]);
										}
										x69 = R([vbslq_u32(t465[0], t470[0], x69[0])]);
										x70 = R([vbslq_u32(t465[0], t8[0], x70[0])]);
									}
								}
								let t474: R<1> = R([vbicq_u32(t459[0], t460[0])]);
								if any(&t474) {
									let t475: R<1> = R([vmvnq_u32(x11[0])]);
									let t476: R<1> = R([vandq_u32(x62[0], t475[0])]);
									let t477: R<1> = R([vmvnq_u32(x23[0])]);
									let t478: R<1> = R([vandq_u32(t476[0], t477[0])]);
									let t479: R<1> = R([vorrq_u32(x61[0], t478[0])]);
									let t480: R<1> = R([vbicq_u32(t474[0], t479[0])]);
									let mut t481: R<1> = t479;
									if any(&t480) {
										let t482: R<1> = R([vmvnq_u32(x11[0])]);
										let t483: R<1> = R([vandq_u32(t480[0], t482[0])]);
										let mut t484: R<1> = t482;
										if any(&t483) {
											let t485 = eq64(x52, x10);
											let t486: R<1> = R([vbicq_u32(t483[0], t485[0])]);
											let mut t487: R<1> = t485;
											if any(&t486) {
												let t488 = i90400e29b7b26154(l, lid0, t486, x0, x52);
												t487 = R([vbslq_u32(t486[0], t488[0], t487[0])]);
											}
											t484 = R([vbslq_u32(t483[0], t487[0], t484[0])]);
										}
										t481 = R([vbslq_u32(t480[0], t484[0], t481[0])]);
									}
									x73 = t481;
									let t489: R<1> = R([vandq_u32(x73[0], x27[0])]);
									let t490: R<1> = R([vorrq_u32(x59[0], t489[0])]);
									let mut t491 = Z1;
									let t492: R<1> = R([vandq_u32(t474[0], t490[0])]);
									let t493: R<1> = R([vbicq_u32(t474[0], t490[0])]);
									{
										t491 = R([vbslq_u32(t492[0], t8[0], t491[0])]);
									}
									{
										let mut t494 = Z1;
										let t495: R<1> = R([vandq_u32(t493[0], x73[0])]);
										let t496: R<1> = R([vbicq_u32(t493[0], x73[0])]);
										{
											t494 = R([vbslq_u32(t495[0], t9[0], t494[0])]);
										}
										{
											let t497 = splat(3u32);
											t494 = R([vbslq_u32(t496[0], t497[0], t494[0])]);
										}
										t491 = R([vbslq_u32(t493[0], t494[0], t491[0])]);
									}
									x68 = R([vbslq_u32(t474[0], t491[0], x68[0])]);
									let t498: R<1> = R([vceqq_u32(x67[0], t1[0])]);
									let mut t499 = Z1;
									let t500: R<1> = R([vandq_u32(t474[0], t498[0])]);
									let t501: R<1> = R([vbicq_u32(t474[0], t498[0])]);
									{
										let t502 = splat(255u32);
										t499 = R([vbslq_u32(t500[0], t502[0], t499[0])]);
									}
									{
										t499 = R([vbslq_u32(t501[0], x67[0], t499[0])]);
									}
									x69 = R([vbslq_u32(t474[0], t499[0], x69[0])]);
								}
							}
							let t503: R<1> = R([vbicq_u32(vandq_u32(t412[0], live[0]), t228[0])]);
							if any(&t503) {
								x74 = t1;
								x75 = splat(255u32);
								let t504: R<1> = R([vceqq_u32(x68[0], t8[0])]);
								let t505: R<1> = R([vceqq_u32(x68[0], t9[0])]);
								let t506: R<1> = R([vorrq_u32(t504[0], t505[0])]);
								let t507: R<1> = R([vandq_u32(t503[0], t506[0])]);
								if any(&t507) {
									let t508: R<1> = R([vceqq_u32(x67[0], t1[0])]);
									let mut t509 = Z1;
									let t510: R<1> = R([vandq_u32(t507[0], t508[0])]);
									let t511: R<1> = R([vbicq_u32(t507[0], t508[0])]);
									{
										t509 = R([vbslq_u32(t510[0], t1[0], t509[0])]);
									}
									if any(&t511) {
										let t512: R<1>;
										let t513 = bits(&t511);
										if t513.count_ones() <= 2 {
											let t514 = core::mem::transmute::<R<1>, [u32; 8]>(x67);
											let mut t515 = [0u32; 8];
											let mut t516 = t513;
											while t516 != 0 {
												let j = t516.trailing_zeros() as usize;
												t516 &= t516 - 1;
												let t517 = i3d6e11819a6812e6(l, lid0, splat(u32::MAX), t514[j]);
												t515[j] = t517;
											}
											t512 = core::mem::transmute::<[u32; 8], R<1>>(t515);
										} else {
											t512 = i353605ab1b6da8e1(l, lid0, t511, x67);
										}
										t509 = R([vbslq_u32(t511[0], t512[0], t509[0])]);
									}
									x76 = t509;
									x77 = t1;
									let t518: R<1> = R([vcneq_u32(x76[0], t1[0])]);
									let t519: R<1> = R([vandq_u32(t507[0], t518[0])]);
									if any(&t519) {
										let t520 = cat_w(lo(x76), Z1);
										x78 = i44b1a49fa3207243(l, lid0, t519, x0, x8, x9, x49, x50, t520);
										let t521: R<1> = R([vcneq_u32(x78[0], t1[0])]);
										let t522: R<1> = R([vandq_u32(t519[0], t521[0])]);
										let mut t523: R<1> = t521;
										if any(&t522) {
											let t524 = cat_w(lo(x78), Z1);
											let t525 = i4b76c1719a32b096(l, lid0, t522, x0, x8, t524, &mut x79);
											let t526: R<1> = R([vceqq_u32(t525[0], t8[0])]);
											t523 = R([vbslq_u32(t522[0], t526[0], t523[0])]);
										}
										let t527: R<1> = R([vandq_u32(t519[0], t523[0])]);
										if any(&t527) {
											let t528: R<1>;
											let t529 = bits(&t527);
											if t529.count_ones() <= 2 {
												let t530 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
												let t531 = core::mem::transmute::<R<1>, [u32; 8]>(x25);
												let t532 = core::mem::transmute::<R<2>, [u32; 16]>(x79);
												let mut t533 = [0u32; 8];
												let mut t534 = t529;
												while t534 != 0 {
													let j = t534.trailing_zeros() as usize;
													t534 &= t534 - 1;
													let t535 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t530[j], t531[j], ((t532[8 + j] as u64) << 32 | t532[j] as u64) as i64);
													t533[j] = t535;
												}
												t528 = core::mem::transmute::<[u32; 8], R<1>>(t533);
											} else {
												t528 = i942dc814623c258a(l, lid0, t527, x1, x4, x25, x79);
											}
											x80 = t528;
											let t536: R<1> = R([vcneq_u32(x80[0], t1[0])]);
											let t537: R<1> = R([vandq_u32(t527[0], t536[0])]);
											if any(&t537) {
												let t538: R<1> = R([vaddq_u32(x80[0], t8[0])]);
												let t539: R<1> = R([vmulq_u32(t65[0], t538[0])]);
												let t540: R<1> = R([vaddq_u32(x4[0], t539[0])]);
												let t541 = ix_on(t537, t540);
												x81 = ld_u32(x1 as *const u8, t541, 1);
												let t542: R<1>;
												let t543 = bits(&t537);
												if t543.count_ones() <= 2 {
													let t544 = core::mem::transmute::<R<1>, [u32; 8]>(x81);
													let mut t545 = [0u32; 8];
													let mut t546 = t543;
													while t546 != 0 {
														let j = t546.trailing_zeros() as usize;
														t546 &= t546 - 1;
														let t547 = i4d7abf1f3b9c786e(l, lid0, splat(u32::MAX), t544[j]);
														t545[j] = t547;
													}
													t542 = core::mem::transmute::<[u32; 8], R<1>>(t545);
												} else {
													t542 = i417e6678c131dda1(l, lid0, t537, x81);
												}
												let t548 = splat(6u32);
												let t549: R<1> = R([vcltq_u32(t542[0], t548[0])]);
												let t550: R<1> = R([vandq_u32(t537[0], t549[0])]);
												let mut t551: R<1> = t549;
												if any(&t550) {
													let t552: R<1>;
													let t553 = bits(&t550);
													if t553.count_ones() <= 2 {
														let t554 = core::mem::transmute::<R<1>, [u32; 8]>(x81);
														let mut t555 = [0u32; 8];
														let mut t556 = t553;
														while t556 != 0 {
															let j = t556.trailing_zeros() as usize;
															t556 &= t556 - 1;
															let t557 = iacc2235152d60125(l, lid0, splat(u32::MAX), t554[j]);
															t555[j] = t557;
														}
														t552 = core::mem::transmute::<[u32; 8], R<1>>(t555);
													} else {
														t552 = i8befe95a94bef25a(l, lid0, t550, x81);
													}
													let t558: R<1>;
													let t559 = bits(&t550);
													if t559.count_ones() <= 2 {
														let t560 = core::mem::transmute::<R<1>, [u32; 8]>(x81);
														let mut t561 = [0u32; 8];
														let mut t562 = t559;
														while t562 != 0 {
															let j = t562.trailing_zeros() as usize;
															t562 &= t562 - 1;
															let t563 = i4d7abf1f3b9c786e(l, lid0, splat(u32::MAX), t560[j]);
															t561[j] = t563;
														}
														t558 = core::mem::transmute::<[u32; 8], R<1>>(t561);
													} else {
														t558 = i417e6678c131dda1(l, lid0, t550, x81);
													}
													let t564: R<1>;
													let t565 = bits(&t550);
													if t565.count_ones() <= 2 {
														let t566 = core::mem::transmute::<R<1>, [u32; 8]>(t558);
														let mut t567 = [0u32; 8];
														let mut t568 = t565;
														while t568 != 0 {
															let j = t568.trailing_zeros() as usize;
															t568 &= t568 - 1;
															let t569 = i3d6e11819a6812e6(l, lid0, splat(u32::MAX), t566[j]);
															t567[j] = t569;
														}
														t564 = core::mem::transmute::<[u32; 8], R<1>>(t567);
													} else {
														t564 = i353605ab1b6da8e1(l, lid0, t550, t558);
													}
													let t570: R<1> = R([vceqq_u32(t552[0], t564[0])]);
													t551 = R([vbslq_u32(t550[0], t570[0], t551[0])]);
												}
												let t571: R<1> = R([vandq_u32(t537[0], t551[0])]);
												{
													x77 = R([vbslq_u32(t571[0], x81[0], x77[0])]);
												}
											}
										}
									}
									let t572: R<1> = R([vcneq_u32(x77[0], t1[0])]);
									let t573: R<1> = R([vandq_u32(t507[0], t572[0])]);
									{
										let t574: R<1>;
										let t575 = bits(&t573);
										if t575.count_ones() <= 2 {
											let t576 = core::mem::transmute::<R<1>, [u32; 8]>(x77);
											let mut t577 = [0u32; 8];
											let mut t578 = t575;
											while t578 != 0 {
												let j = t578.trailing_zeros() as usize;
												t578 &= t578 - 1;
												let t579 = i7e6f951f51af87ab(l, lid0, splat(u32::MAX), t576[j]);
												t577[j] = t579;
											}
											t574 = core::mem::transmute::<[u32; 8], R<1>>(t577);
										} else {
											t574 = iede3aa064b7dd162(l, lid0, t573, x77);
										}
										x75 = R([vbslq_u32(t573[0], t574[0], x75[0])]);
									}
									let t580: R<1> = R([vbicq_u32(t507[0], t572[0])]);
									{
										let t581 = splat(6u32);
										let t582: R<1> = R([vceqq_u32(x67[0], t581[0])]);
										let t583: R<1> = R([vandq_u32(x11[0], t582[0])]);
										let t584: R<1> = R([vmvnq_u32(t583[0])]);
										let t585: R<1> = R([vorrq_u32(t584[0], x59[0])]);
										let t586: R<1> = R([vandq_u32(t580[0], t585[0])]);
										{
											x74 = R([vbslq_u32(t586[0], x26[0], x74[0])]);
											x75 = R([vbslq_u32(t586[0], x26[0], x75[0])]);
											let t587 = x26;
											x26 = R([vsubq_u32(x26[0], t586[0])]);
										}
									}
								}
								let t588: R<1> = R([vmulq_u32(t65[0], x25[0])]);
								let t589: R<1> = R([vaddq_u32(x4[0], t588[0])]);
								let t590 = words1(t589);
								stj_u32(t503, x68, |j| (x1 as *mut u8).add(t590[j] as usize * 1));
								let t591: R<1> = R([x52[0]]);
								let t592: R<1> = R([vaddq_u32(x25[0], t8[0])]);
								let t593: R<1> = R([vmulq_u32(t65[0], t592[0])]);
								let t594: R<1> = R([vaddq_u32(x4[0], t593[0])]);
								let t595 = words1(t594);
								stj_u32(t503, t591, |j| (x1 as *mut u8).add(t595[j] as usize * 1));
								let t596: R<1> = R([vaddq_u32(x25[0], t9[0])]);
								let t597: R<1> = R([vmulq_u32(t65[0], t596[0])]);
								let t598: R<1> = R([vaddq_u32(x4[0], t597[0])]);
								let t599 = words1(t598);
								stj_u32(t503, x53, |j| (x1 as *mut u8).add(t599[j] as usize * 1));
								let t600: R<1> = R([vshlq_u32(x60[0], vdupq_n_s32((8u32 & 31) as i32))]);
								let t601: R<1> = R([vorrq_u32(x69[0], t600[0])]);
								let t602: R<1> = R([vshlq_u32(x70[0], vdupq_n_s32((16u32 & 31) as i32))]);
								let t603: R<1> = R([vorrq_u32(t601[0], t602[0])]);
								let t604 = splat(3u32);
								let t605: R<1> = R([vaddq_u32(x25[0], t604[0])]);
								let t606: R<1> = R([vmulq_u32(t65[0], t605[0])]);
								let t607: R<1> = R([vaddq_u32(x4[0], t606[0])]);
								let t608 = words1(t607);
								stj_u32(t503, t603, |j| (x1 as *mut u8).add(t608[j] as usize * 1));
								let t609: R<1> = R([x49[0]]);
								let t610: R<1> = R([vaddq_u32(x25[0], t65[0])]);
								let t611: R<1> = R([vmulq_u32(t65[0], t610[0])]);
								let t612: R<1> = R([vaddq_u32(x4[0], t611[0])]);
								let t613 = words1(t612);
								stj_u32(t503, t609, |j| (x1 as *mut u8).add(t613[j] as usize * 1));
								let t614: R<1> = R([x50[0]]);
								let t615: R<1> = R([vaddq_u32(x25[0], t343[0])]);
								let t616: R<1> = R([vmulq_u32(t65[0], t615[0])]);
								let t617: R<1> = R([vaddq_u32(x4[0], t616[0])]);
								let t618 = words1(t617);
								stj_u32(t503, t614, |j| (x1 as *mut u8).add(t618[j] as usize * 1));
								let t619 = splat(6u32);
								let t620: R<1> = R([vaddq_u32(x25[0], t619[0])]);
								let t621: R<1> = R([vmulq_u32(t65[0], t620[0])]);
								let t622: R<1> = R([vaddq_u32(x4[0], t621[0])]);
								let t623 = words1(t622);
								stj_u32(t503, x74, |j| (x1 as *mut u8).add(t623[j] as usize * 1));
								x82 = t7;
								x83 = 0u32;
								let mut t624 = t503;
								loop {
									let t625 = splat(x83);
									let t626: R<1> = R([vcltq_u32(t625[0], x53[0])]);
									t624 = R([vandq_u32(t624[0], t626[0])]);
									if !any(&t624) { break; }
									let t627 = splat64((x83 as i64) as u64);
									x84 = i44b1a49fa3207243(l, lid0, t624, x0, x8, x9, x49, x50, t627);
									let t628 = cat_w(lo(x84), Z1);
									x86 = i4b76c1719a32b096(l, lid0, t624, x0, x8, t628, &mut x85);
									x87 = t7;
									let t629: R<1> = R([vaddq_u32(x25[0], t69[0])]);
									let t630 = splat(4u32.wrapping_mul(x83));
									x88 = R([vaddq_u32(t629[0], t630[0])]);
									let t631: R<1> = R([vmulq_u32(t65[0], x88[0])]);
									let t632: R<1> = R([vaddq_u32(x4[0], t631[0])]);
									let t633 = words1(t632);
									stj_u32(t624, t7, |j| (x1 as *mut u8).add(t633[j] as usize * 1));
									let t634: R<1> = R([vceqq_u32(x86[0], t8[0])]);
									let t635: R<1> = R([vandq_u32(t624[0], t634[0])]);
									if any(&t635) {
										let t636: R<1>;
										let t637 = bits(&t635);
										if t637.count_ones() <= 2 {
											let t638 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
											let t639 = core::mem::transmute::<R<1>, [u32; 8]>(x88);
											let t640 = core::mem::transmute::<R<2>, [u32; 16]>(x85);
											let mut t641 = [0u32; 8];
											let mut t642 = t637;
											while t642 != 0 {
												let j = t642.trailing_zeros() as usize;
												t642 &= t642 - 1;
												let t643 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t638[j], t639[j], ((t640[8 + j] as u64) << 32 | t640[j] as u64) as i64);
												t641[j] = t643;
											}
											t636 = core::mem::transmute::<[u32; 8], R<1>>(t641);
										} else {
											t636 = i942dc814623c258a(l, lid0, t635, x1, x4, x88, x85);
										}
										x89 = t636;
										let t644: R<1> = R([vcneq_u32(x89[0], t1[0])]);
										let t645: R<1> = R([vcgeq_u32(x89[0], x25[0])]);
										let t646: R<1> = R([vandq_u32(t644[0], t645[0])]);
										let t647: R<1> = R([vandq_u32(t635[0], t646[0])]);
										if any(&t647) {
											x86 = R([vbslq_u32(t647[0], t604[0], x86[0])]);
											let t648: R<1> = R([vaddq_u32(x89[0], t8[0])]);
											let t649: R<1> = R([vmulq_u32(t65[0], t648[0])]);
											let t650: R<1> = R([vaddq_u32(x4[0], t649[0])]);
											let t651 = ix_on(t647, t650);
											let t652 = ld_u32(x1 as *const u8, t651, 1);
											x87 = R([vbslq_u32(t647[0], t652[0], x87[0])]);
										}
										let t653: R<1> = R([vbicq_u32(t635[0], t646[0])]);
										if any(&t653) {
											let t654: R<1> = R([vcneq_u32(x89[0], t1[0])]);
											let t655: R<1> = R([vandq_u32(t653[0], t654[0])]);
											if any(&t655) {
												x86 = R([vbslq_u32(t655[0], t9[0], x86[0])]);
												let t656: R<1> = R([vaddq_u32(x89[0], t8[0])]);
												let t657: R<1> = R([vmulq_u32(t65[0], t656[0])]);
												let t658: R<1> = R([vaddq_u32(x4[0], t657[0])]);
												let t659 = ix_on(t655, t658);
												let t660 = ld_u32(x1 as *const u8, t659, 1);
												x87 = R([vbslq_u32(t655[0], t660[0], x87[0])]);
											}
											let t661: R<1> = R([vbicq_u32(t653[0], t654[0])]);
											{
												let t662: R<1> = R([vcneq_u32(x67[0], t1[0])]);
												let t663: R<1> = R([vandq_u32(x11[0], t662[0])]);
												let t664 = splat(if x83 == 0u32 { u32::MAX } else { 0 });
												let t665: R<1> = R([vandq_u32(t663[0], t664[0])]);
												let t666: R<1> = R([vandq_u32(t661[0], t665[0])]);
												{
													let t667: R<1>;
													let t668 = bits(&t666);
													if t668.count_ones() <= 2 {
														let mut t669 = [0u32; 8];
														let mut t670 = t668;
														while t670 != 0 {
															let j = t670.trailing_zeros() as usize;
															t670 &= t670 - 1;
															let t671 = ia74b283322bfa4b0(l, lid0, splat(u32::MAX), 255u32, 255u32, 0u32);
															t669[j] = t671;
														}
														t667 = core::mem::transmute::<[u32; 8], R<1>>(t669);
													} else {
														let t672 = ia74b283322bfa4b0(l, lid0, t666, 255u32, 255u32, 0u32);
														t667 = splat(t672);
													}
													x87 = R([vbslq_u32(t666[0], t667[0], x87[0])]);
												}
												let t673: R<1> = R([vbicq_u32(t661[0], t665[0])]);
												{
													let t674: R<1> = R([vceqq_u32(x67[0], t1[0])]);
													let mut t675 = Z1;
													let t676: R<1> = R([vandq_u32(t673[0], t674[0])]);
													let t677: R<1> = R([vbicq_u32(t673[0], t674[0])]);
													{
														let t678 = splat(254u32);
														t675 = R([vbslq_u32(t676[0], t678[0], t675[0])]);
													}
													{
														t675 = R([vbslq_u32(t677[0], x67[0], t675[0])]);
													}
													let t679: R<1>;
													let t680 = bits(&t673);
													if t680.count_ones() <= 2 {
														let t681 = core::mem::transmute::<R<1>, [u32; 8]>(x75);
														let t682 = core::mem::transmute::<R<1>, [u32; 8]>(t675);
														let mut t683 = [0u32; 8];
														let mut t684 = t680;
														while t684 != 0 {
															let j = t684.trailing_zeros() as usize;
															t684 &= t684 - 1;
															let t685 = ia74b283322bfa4b0(l, lid0, splat(u32::MAX), t681[j], t682[j], x83);
															t683[j] = t685;
														}
														t679 = core::mem::transmute::<[u32; 8], R<1>>(t683);
													} else {
														let t686 = splat(x83);
														t679 = i935f4daf2796e405(l, lid0, t673, x75, t675, t686);
													}
													x87 = R([vbslq_u32(t673[0], t679[0], x87[0])]);
												}
											}
										}
									}
									let t687: R<1> = R([vceqq_u32(x86[0], t9[0])]);
									let t688: R<1> = R([vceqq_u32(x86[0], t65[0])]);
									let t689: R<1> = R([vorrq_u32(t687[0], t688[0])]);
									let t690: R<1> = R([vceqq_u32(x86[0], t343[0])]);
									let t691: R<1> = R([vorrq_u32(t689[0], t690[0])]);
									let t692: R<1> = R([vandq_u32(t624[0], t691[0])]);
									{
										let t693 = splat(1u32.wrapping_shl(x83 as u32));
										let t694: R<1> = R([vorrq_u32(x82[0], t693[0])]);
										x82 = R([vbslq_u32(t692[0], t694[0], x82[0])]);
									}
									let t695: R<1> = R([vmulq_u32(t65[0], x88[0])]);
									let t696: R<1> = R([vaddq_u32(x4[0], t695[0])]);
									let t697 = words1(t696);
									stj_u32(t624, x86, |j| (x1 as *mut u8).add(t697[j] as usize * 1));
									let t698: R<1> = R([vaddq_u32(x88[0], t8[0])]);
									let t699: R<1> = R([vmulq_u32(t65[0], t698[0])]);
									let t700: R<1> = R([vaddq_u32(x4[0], t699[0])]);
									let t701 = words1(t700);
									stj_u32(t624, x87, |j| (x1 as *mut u8).add(t701[j] as usize * 1));
									let t702: R<1> = R([x85[0]]);
									let t703: R<1> = R([vaddq_u32(x88[0], t9[0])]);
									let t704: R<1> = R([vmulq_u32(t65[0], t703[0])]);
									let t705: R<1> = R([vaddq_u32(x4[0], t704[0])]);
									let t706 = words1(t705);
									stj_u32(t624, t702, |j| (x1 as *mut u8).add(t706[j] as usize * 1));
									let t707 = shr64(x85, 32u64 as u32);
									let t708: R<1> = R([t707[0]]);
									let t709: R<1> = R([vaddq_u32(x88[0], t604[0])]);
									let t710: R<1> = R([vmulq_u32(t65[0], t709[0])]);
									let t711: R<1> = R([vaddq_u32(x4[0], t710[0])]);
									let t712 = words1(t711);
									stj_u32(t624, t708, |j| (x1 as *mut u8).add(t712[j] as usize * 1));
									let t713: R<1> = R([vandq_u32(t624[0], live[0])]);
									let t714 = x83;
									x83 = x83.wrapping_add(1u32);
								}
								let t715 = splat(7u32);
								let t716: R<1> = R([vaddq_u32(x25[0], t715[0])]);
								let t717: R<1> = R([vmulq_u32(t65[0], t716[0])]);
								let t718: R<1> = R([vaddq_u32(x4[0], t717[0])]);
								let t719 = words1(t718);
								stj_u32(t503, x82, |j| (x1 as *mut u8).add(t719[j] as usize * 1));
								let t720: R<1> = R([vmulq_u32(t65[0], x53[0])]);
								let t721: R<1> = R([vaddq_u32(t69[0], t720[0])]);
								let t722: R<1> = R([vaddq_u32(x25[0], t721[0])]);
								x25 = R([vbslq_u32(t503[0], t722[0], x25[0])]);
								let t723 = ne64(x51, x12);
								let t724: R<1> = R([vandq_u32(t503[0], t723[0])]);
								{
									let t725 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
									x27 = R([vbslq_u32(t724[0], t725[0], x27[0])]);
								}
							}
						}
					}
				}
				let t726: R<1> = R([vandq_u32(t225[0], live[0])]);
				let t727 = x37;
				x37 = x37.wrapping_add(1u32);
				t225 = R([vandq_u32(t225[0], live[0])]);
			}
			if any(&live) {
				let t728: R<1> = R([vandq_u32(live[0], x23[0])]);
				if any(&t728) {
					let t729: R<1> = R([vmulq_u32(t65[0], x25[0])]);
					let t730: R<1> = R([vaddq_u32(x4[0], t729[0])]);
					let t731 = words1(t730);
					stj_u32(t728, t69, |j| (x1 as *mut u8).add(t731[j] as usize * 1));
					let t732: R<1> = R([x10[0]]);
					let t733: R<1> = R([vaddq_u32(x25[0], t8[0])]);
					let t734: R<1> = R([vmulq_u32(t65[0], t733[0])]);
					let t735: R<1> = R([vaddq_u32(x4[0], t734[0])]);
					let t736 = words1(t735);
					stj_u32(t728, t732, |j| (x1 as *mut u8).add(t736[j] as usize * 1));
					let t737: R<1> = R([vaddq_u32(x25[0], t9[0])]);
					let t738: R<1> = R([vmulq_u32(t65[0], t737[0])]);
					let t739: R<1> = R([vaddq_u32(x4[0], t738[0])]);
					let t740 = words1(t739);
					stj_u32(t728, t7, |j| (x1 as *mut u8).add(t740[j] as usize * 1));
					let t741 = splat(3u32);
					let t742: R<1> = R([vaddq_u32(x25[0], t741[0])]);
					let t743: R<1> = R([vmulq_u32(t65[0], t742[0])]);
					let t744: R<1> = R([vaddq_u32(x4[0], t743[0])]);
					let t745 = splat(255u32);
					let t746 = words1(t744);
					stj_u32(t728, t745, |j| (x1 as *mut u8).add(t746[j] as usize * 1));
					let t747: R<1> = R([vaddq_u32(x25[0], t65[0])]);
					let t748: R<1> = R([vmulq_u32(t65[0], t747[0])]);
					let t749: R<1> = R([vaddq_u32(x4[0], t748[0])]);
					let t750 = words1(t749);
					stj_u32(t728, t1, |j| (x1 as *mut u8).add(t750[j] as usize * 1));
					let t751 = splat(5u32);
					let t752: R<1> = R([vaddq_u32(x25[0], t751[0])]);
					let t753: R<1> = R([vmulq_u32(t65[0], t752[0])]);
					let t754: R<1> = R([vaddq_u32(x4[0], t753[0])]);
					let t755 = words1(t754);
					stj_u32(t728, t1, |j| (x1 as *mut u8).add(t755[j] as usize * 1));
					let t756 = splat(6u32);
					let t757: R<1> = R([vaddq_u32(x25[0], t756[0])]);
					let t758: R<1> = R([vmulq_u32(t65[0], t757[0])]);
					let t759: R<1> = R([vaddq_u32(x4[0], t758[0])]);
					let t760 = words1(t759);
					stj_u32(t728, t1, |j| (x1 as *mut u8).add(t760[j] as usize * 1));
					let t761 = splat(7u32);
					let t762: R<1> = R([vaddq_u32(x25[0], t761[0])]);
					let t763: R<1> = R([vmulq_u32(t65[0], t762[0])]);
					let t764: R<1> = R([vaddq_u32(x4[0], t763[0])]);
					let t765 = words1(t764);
					stj_u32(t728, t7, |j| (x1 as *mut u8).add(t765[j] as usize * 1));
					let t766: R<1> = R([vaddq_u32(x4[0], t95[0])]);
					let t767 = words1(t766);
					stj_u32(t728, x26, |j| (x1 as *mut u8).add(t767[j] as usize * 1));
					res = R([vbslq_u32(t728[0], t7[0], res[0])]);
					live = R([vbicq_u32(live[0], t728[0])]);
				}
				if any(&live) {
					let t768: R<1> = R([vmulq_u32(t65[0], x25[0])]);
					let t769: R<1> = R([vaddq_u32(x4[0], t768[0])]);
					let t770 = splat(6u32);
					let t771 = words1(t769);
					stj_u32(live, t770, |j| (x1 as *mut u8).add(t771[j] as usize * 1));
					let t772: R<1> = R([x10[0]]);
					let t773: R<1> = R([vaddq_u32(x25[0], t8[0])]);
					let t774: R<1> = R([vmulq_u32(t65[0], t773[0])]);
					let t775: R<1> = R([vaddq_u32(x4[0], t774[0])]);
					let t776 = words1(t775);
					stj_u32(live, t772, |j| (x1 as *mut u8).add(t776[j] as usize * 1));
					let t777: R<1> = R([vaddq_u32(x25[0], t9[0])]);
					let t778: R<1> = R([vmulq_u32(t65[0], t777[0])]);
					let t779: R<1> = R([vaddq_u32(x4[0], t778[0])]);
					let t780 = words1(t779);
					stj_u32(live, x24, |j| (x1 as *mut u8).add(t780[j] as usize * 1));
					let t781 = splat(3u32);
					let t782: R<1> = R([vaddq_u32(x25[0], t781[0])]);
					let t783: R<1> = R([vmulq_u32(t65[0], t782[0])]);
					let t784: R<1> = R([vaddq_u32(x4[0], t783[0])]);
					let t785 = splat(255u32);
					let t786 = words1(t784);
					stj_u32(live, t785, |j| (x1 as *mut u8).add(t786[j] as usize * 1));
					let t787: R<1> = R([vaddq_u32(x25[0], t65[0])]);
					let t788: R<1> = R([vmulq_u32(t65[0], t787[0])]);
					let t789: R<1> = R([vaddq_u32(x4[0], t788[0])]);
					let t790 = words1(t789);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t790[j] as usize * 1));
					let t791 = splat(5u32);
					let t792: R<1> = R([vaddq_u32(x25[0], t791[0])]);
					let t793: R<1> = R([vmulq_u32(t65[0], t792[0])]);
					let t794: R<1> = R([vaddq_u32(x4[0], t793[0])]);
					let t795 = words1(t794);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t795[j] as usize * 1));
					let t796: R<1> = R([vaddq_u32(x25[0], t770[0])]);
					let t797: R<1> = R([vmulq_u32(t65[0], t796[0])]);
					let t798: R<1> = R([vaddq_u32(x4[0], t797[0])]);
					let t799 = words1(t798);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t799[j] as usize * 1));
					x90 = R([vbslq_u32(live[0], t7[0], x90[0])]);
					x91 = 0u32;
					let mut t800 = live;
					loop {
						let t801 = splat(x91);
						let t802: R<1> = R([vcltq_u32(t801[0], x24[0])]);
						t800 = R([vandq_u32(t800[0], t802[0])]);
						if !any(&t800) { break; }
						let t803 = splat64(((-1i32) as i64) as u64);
						let t804 = splat64(((-1i32) as i64) as u64);
						let t805 = splat64((x91 as i64) as u64);
						x92 = i44b1a49fa3207243(l, lid0, t800, x0, x8, x9, t803, t804, t805);
						let t806: R<1> = R([vceqq_u32(x92[0], t1[0])]);
						let t807: R<1> = R([vandq_u32(t800[0], t806[0])]);
						{
							res = R([vbslq_u32(t807[0], t69[0], res[0])]);
							live = R([vbicq_u32(live[0], t807[0])]);
						}
						let t808: R<1> = R([vandq_u32(t800[0], live[0])]);
						if any(&t808) {
							let t809 = cat_w(lo(x92), Z1);
							x94 = i4b76c1719a32b096(l, lid0, t808, x0, x8, t809, &mut x93);
							x95 = t7;
							let t810: R<1> = R([vaddq_u32(x25[0], t69[0])]);
							let t811 = splat(4u32.wrapping_mul(x91));
							x96 = R([vaddq_u32(t810[0], t811[0])]);
							let t812: R<1> = R([vceqq_u32(x94[0], t8[0])]);
							let t813: R<1> = R([vandq_u32(t808[0], t812[0])]);
							if any(&t813) {
								let t814: R<1>;
								let t815 = bits(&t813);
								if t815.count_ones() <= 2 {
									let t816 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
									let t817 = core::mem::transmute::<R<1>, [u32; 8]>(x25);
									let t818 = core::mem::transmute::<R<2>, [u32; 16]>(x93);
									let mut t819 = [0u32; 8];
									let mut t820 = t815;
									while t820 != 0 {
										let j = t820.trailing_zeros() as usize;
										t820 &= t820 - 1;
										let t821 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t816[j], t817[j], ((t818[8 + j] as u64) << 32 | t818[j] as u64) as i64);
										t819[j] = t821;
									}
									t814 = core::mem::transmute::<[u32; 8], R<1>>(t819);
								} else {
									t814 = i942dc814623c258a(l, lid0, t813, x1, x4, x25, x93);
								}
								x97 = t814;
								let t822: R<1> = R([vceqq_u32(x97[0], t1[0])]);
								let t823: R<1> = R([vandq_u32(t813[0], t822[0])]);
								{
									res = R([vbslq_u32(t823[0], t770[0], res[0])]);
									live = R([vbicq_u32(live[0], t823[0])]);
								}
								let t824: R<1> = R([vandq_u32(t813[0], live[0])]);
								if any(&t824) {
									x94 = R([vbslq_u32(t824[0], t9[0], x94[0])]);
									let t825: R<1> = R([vaddq_u32(x97[0], t8[0])]);
									let t826: R<1> = R([vmulq_u32(t65[0], t825[0])]);
									let t827: R<1> = R([vaddq_u32(x4[0], t826[0])]);
									let t828 = ix_on(t824, t827);
									let t829 = ld_u32(x1 as *const u8, t828, 1);
									x95 = R([vbslq_u32(t824[0], t829[0], x95[0])]);
								}
							}
							let t830: R<1> = R([vbicq_u32(t808[0], t812[0])]);
							if any(&t830) {
								let t831: R<1> = R([vceqq_u32(x94[0], t770[0])]);
								let t832: R<1> = R([vandq_u32(t830[0], t831[0])]);
								{
									res = R([vbslq_u32(t832[0], t770[0], res[0])]);
									live = R([vbicq_u32(live[0], t832[0])]);
								}
								let t833: R<1> = R([vbicq_u32(t830[0], t831[0])]);
								if any(&t833) {
									let t834: R<1> = R([vceqq_u32(x94[0], t7[0])]);
									let t835: R<1> = R([vandq_u32(t833[0], t834[0])]);
									{
										res = R([vbslq_u32(t835[0], t69[0], res[0])]);
										live = R([vbicq_u32(live[0], t835[0])]);
									}
								}
							}
							let t836: R<1> = R([vandq_u32(t808[0], live[0])]);
							if any(&t836) {
								let t837 = splat(1u32.wrapping_shl(x91 as u32));
								let t838: R<1> = R([vorrq_u32(x90[0], t837[0])]);
								x90 = R([vbslq_u32(t836[0], t838[0], x90[0])]);
								let t839: R<1> = R([vmulq_u32(t65[0], x96[0])]);
								let t840: R<1> = R([vaddq_u32(x4[0], t839[0])]);
								let t841 = words1(t840);
								stj_u32(t836, x94, |j| (x1 as *mut u8).add(t841[j] as usize * 1));
								let t842: R<1> = R([vaddq_u32(x96[0], t8[0])]);
								let t843: R<1> = R([vmulq_u32(t65[0], t842[0])]);
								let t844: R<1> = R([vaddq_u32(x4[0], t843[0])]);
								let t845 = words1(t844);
								stj_u32(t836, x95, |j| (x1 as *mut u8).add(t845[j] as usize * 1));
								let t846: R<1> = R([x93[0]]);
								let t847: R<1> = R([vaddq_u32(x96[0], t9[0])]);
								let t848: R<1> = R([vmulq_u32(t65[0], t847[0])]);
								let t849: R<1> = R([vaddq_u32(x4[0], t848[0])]);
								let t850 = words1(t849);
								stj_u32(t836, t846, |j| (x1 as *mut u8).add(t850[j] as usize * 1));
								let t851 = shr64(x93, 32u64 as u32);
								let t852: R<1> = R([t851[0]]);
								let t853: R<1> = R([vaddq_u32(x96[0], t781[0])]);
								let t854: R<1> = R([vmulq_u32(t65[0], t853[0])]);
								let t855: R<1> = R([vaddq_u32(x4[0], t854[0])]);
								let t856 = words1(t855);
								stj_u32(t836, t852, |j| (x1 as *mut u8).add(t856[j] as usize * 1));
							}
						}
						let t857: R<1> = R([vandq_u32(t800[0], live[0])]);
						let t858 = x91;
						x91 = x91.wrapping_add(1u32);
						t800 = R([vandq_u32(t800[0], live[0])]);
					}
					if any(&live) {
						let t859 = splat(7u32);
						let t860: R<1> = R([vaddq_u32(x25[0], t859[0])]);
						let t861: R<1> = R([vmulq_u32(t65[0], t860[0])]);
						let t862: R<1> = R([vaddq_u32(x4[0], t861[0])]);
						let t863 = words1(t862);
						stj_u32(live, x90, |j| (x1 as *mut u8).add(t863[j] as usize * 1));
						let t864: R<1> = R([vaddq_u32(x4[0], t95[0])]);
						let t865 = words1(t864);
						stj_u32(live, x26, |j| (x1 as *mut u8).add(t865[j] as usize * 1));
						res = R([vbslq_u32(live[0], t7[0], res[0])]);
						live = R([vbicq_u32(live[0], live[0])]);
					}
				}
			}
		}
	}
	res
}

/// `rx_name_byte`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1b33f729c510a071(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(60u64 as usize) as *const u8, t1, 64);
	let t3 = Z1;
	let t4: R<1> = R([vcneq_u32(t2[0], t3[0])]);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	let mut t6: R<1> = t4;
	if any(&t5) {
		let t7: R<1>;
		let t8 = bits(&t5);
		if t8.count_ones() <= 2 {
			let mut t9 = [0u32; 8];
			let mut t10 = t8;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = i3d2e7eeda0beb197(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(64)));
				t9[j] = t11 as u32;
			}
			t7 = core::mem::transmute::<[u32; 8], R<1>>(t9);
		} else {
			let t12: R<1> = R([vshlq_n_u32::<6>(t0[0])]);
			let t13: R<1> = R([vshrq_n_u32::<26>(t0[0])]);
			let t14 = cat_w(t12, t13);
			let t15 = splat64(x0b as usize as u64) + t14;
			let t16 = cat_w(lo(t15), hi(t15));
			t7 = i1b547d04eb2a2a8d(l, lid0, t5, t16);
		}
		let t17: R<1> = R([vceqq_u32(t7[0], x1[0])]);
		t6 = R([vbslq_u32(t5[0], t17[0], t6[0])]);
	}
	let t18: R<1> = R([vshrq_n_u32::<31>(t6[0])]);
	let t19 = words1(t0);
	stj_u32(live, t18, |j| (x0b.wrapping_add(60u64 as usize) as *mut u8).add(t19[j] as usize * 64));
}

/// `member_kills`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1b4e6847ec03e2b6(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(64u64 as usize) as *const u8, t1, 80);
	let t3: R<1> = R([vtstq_u32(t2[0], t2[0])]);
	let mut t4 = Z1;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	if any(&t5) {
		let t7 = ie6a6015ddb154afa(l, lid0, t5, x0b, x0i, x1b, x1i, x3);
		let t8 = splat(0i32 as u32);
		let t9: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t7[0]), vreinterpretq_s32_u32(t8[0]))]);
		let t10: R<1> = R([vshrq_n_u32::<31>(t9[0])]);
		t4 = R([vbslq_u32(t5[0], t10[0], t4[0])]);
	}
	if any(&t6) {
		let t11 = i80bbb10da8387740(l, lid0, t6, x0b, x0i, x2, x3);
		let t12: R<1> = R([vshrq_n_u32::<31>(t11[0])]);
		t4 = R([vbslq_u32(t6[0], t12[0], t4[0])]);
	}
	res = R([vtstq_u32(t4[0], t4[0])]);
	return res;
}

