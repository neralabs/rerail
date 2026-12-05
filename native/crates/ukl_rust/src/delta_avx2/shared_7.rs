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

/// `text_byte`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1b547d04eb2a2a8d(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(36u64);
	let t1 = lda_u32(t0, live);
	let t2 = x0 + splat64(32u64);
	let t3 = lda_u32(t2, live);
	let t4: R<1> = R([vceqq_u32(t1[0], t3[0])]);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	if any(&t5) {
		let t6 = x0 + splat64(24u64);
		let t7 = x0 + splat64(28u64);
		let t8: R<1>;
		let t9 = bits(&t5);
		if t9.count_ones() <= 2 {
			let t10 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t11 = core::mem::transmute::<R<2>, [u32; 16]>(t6);
			let t12 = core::mem::transmute::<R<2>, [u32; 16]>(t7);
			let mut t13 = [0u32; 8];
			let mut t14 = t9;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i20314e11e3ac2a15(l, lid0, ((t10[8 + j] as u64) << 32 | t10[j] as u64) as usize as *const u8, ((t11[8 + j] as u64) << 32 | t11[j] as u64) as u64 as usize as *const u8, ((t12[8 + j] as u64) << 32 | t12[j] as u64) as u64 as usize as *const u8);
				t13[j] = t15;
			}
			t8 = core::mem::transmute::<[u32; 8], R<1>>(t13);
		} else {
			t8 = i831277b73933cdc4(l, lid0, t5, x0, t6, t7);
		}
		let t16 = x0 + splat64(32u64);
		sta_u32(t16, t5, t8);
		let t17 = x0 + splat64(36u64);
		let t18 = Z1;
		sta_u32(t17, t5, t18);
		let t19 = x0 + splat64(32u64);
		let t20 = lda_u32(t19, t5);
		let t21: R<1> = R([vceqq_u32(t20[0], t18[0])]);
		let t22: R<1> = R([vandq_u32(t5[0], t21[0])]);
		{
			let t23 = splat((-1i32) as u32);
			res = R([vbslq_u32(t22[0], t23[0], res[0])]);
			live = R([vbicq_u32(live[0], t22[0])]);
		}
		let t24: R<1> = R([vandq_u32(t5[0], live[0])]);
		if any(&t24) {
			let t25 = x0 + splat64(32u64);
			let t26 = lda_u32(t25, t24);
			let t27 = splat(4294967295u32);
			let t28: R<1> = R([vceqq_u32(t26[0], t27[0])]);
			let t29: R<1> = R([vandq_u32(t24[0], t28[0])]);
			{
				let t30 = splat((-2i32) as u32);
				res = R([vbslq_u32(t29[0], t30[0], res[0])]);
				live = R([vbicq_u32(live[0], t29[0])]);
			}
		}
	}
	if any(&live) {
		let t31 = x0 + splat64(28u64);
		let t32 = lda_u32(t31, live);
		let t33 = x0 + splat64(36u64);
		let t34 = lda_u32(t33, live);
		let t35 = t34;
		let t36 = splat(1u32);
		let t37: R<1> = R([vaddq_u32(t34[0], t36[0])]);
		sta_u32(t33, live, t37);
		let t38 = splat(8u32);
		let t39: R<1> = R([vmulq_u32(t38[0], t35[0])]);
		let t40: R<1> = R([vshlq_u32(t32[0], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(t39[0], vdupq_n_u32(31)))))]);
		let t41 = splat(255u32);
		let t42: R<1> = R([vandq_u32(t40[0], t41[0])]);
		res = R([vbslq_u32(live[0], t42[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `own_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1b5dcff95fbfc99d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>) -> R<2> {
    let a0: bool = (x0.wrapping_add(24usize) as *const bool).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a2: u32 = (x0.wrapping_add(20usize) as *const u32).read_unaligned();
    let a3: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a4: u32 = (x0.wrapping_add(16usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0: R<2>;
	if a0 {
		let t1 = splat(4u32);
		let t2: R<1> = R([vmulq_u32(t1[0], x1[0])]);
		let t3 = splat(a2);
		let t4: R<1> = R([vaddq_u32(t3[0], t2[0])]);
		let t5 = ix_on(live, t4);
		let t6 = ld_u32(a1 as *const u8, t5, 1);
		t0 = i8d68aff918e83681(l, lid0, live, x0.wrapping_add(32usize), t6, x2);
	} else {
		let t7 = splat64(a3 as usize as u64);
		let t8 = splat(a4);
		t0 = i5d27fc58b0be2896(l, lid0, live, t7, t8, x1, x2);
	}
	res = t0;
	return res;
}

/// `layer_serves`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1b7af77037dc3ee4(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u64, x2: u32) -> bool {
    let a0: u32 = (x0.wrapping_add(56usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(24usize) as *const *const u8).read_unaligned();
    let a2: *const u8 = (x0.wrapping_add(32usize) as *const *const u8).read_unaligned();
    let a3: u32 = (x0.wrapping_add(40usize) as *const u32).read_unaligned();
	let mut x3: bool = false;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: *const u8 = core::ptr::null();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: bool = false;
	let mut x11: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	if ((x2) == (0u32)) {
		res = 0i32 != 0;
		return res;
	}
	x3 = x2 <= a0;
	x4 = 0u32;
	loop {
		let mut t0: bool = x4 < x2;
		if t0 {
			t0 = x3;
		}
		if !t0 { break; }
		x3 = ((a1.wrapping_add((x4 as u64) as usize) as *const u8).read_unaligned() as u32) == ((x1.wrapping_shr((4u32.wrapping_mul(x4) as u64) as u32) as u32) & 15u32);
		let t1 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	if x3 {
		res = 1i32 != 0;
		return res;
	}
	let mut t2: bool = x2 == 1u32;
	if t2 {
		t2 = a2 != (0u64 as u64 as usize as *const u8);
	}
	let mut t3: bool = t2;
	if t3 {
		t3 = a3 != 2u32;
	}
	let mut t4: bool = t3;
	if t4 {
		let t5 = i82c196956b6d4d35(l, lid0, live, a2, (x1 as u32) & 15u32);
		t4 = t5 != (0u64 as u64 as usize as *const u8);
	}
	if t4 {
		res = 1i32 != 0;
		return res;
	}
	x5 = 0u32;
	x6 = id58af15ebada9a13(l, lid0, live, x0);
	't6: loop {
		if !(x5 < x6) { break; }
		x7 = i2c591d154bbbacce(l, lid0, live, x0, x5);
		x8 = (x7.wrapping_add(0usize) as *const u32).read_unaligned();
		x9 = (x7.wrapping_add(4usize) as *const u32).read_unaligned();
		let mut t7: bool = x9 == 2u32;
		if !t7 {
			t7 = x9 == 3u32;
		}
		let t8: i32;
		if t7 {
			t8 = (x8 >= x2) as i32;
		} else {
			let mut t9: bool = x9 == 0u32;
			if t9 {
				t9 = x8 == x2;
			}
			t8 = t9 as i32;
		}
		x10 = t8 != 0;
		x11 = 0u32;
		loop {
			let mut t10: bool = x11 < x2;
			if t10 {
				t10 = x10;
			}
			if !t10 { break; }
			let t11 = i812924939c0dbe85(l, lid0, live, x7, x11);
			x10 = t11 == ((x1.wrapping_shr((4u32.wrapping_mul(x11) as u64) as u32) as u32) & 15u32);
			let t12 = x11;
			x11 = x11.wrapping_add(1u32);
		}
		if x10 {
			res = 1i32 != 0;
			return res;
		}
		let t13 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res = 0i32 != 0;
	return res;
}

/// `sk_rho`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1b82f67f19904546(l: &Launch, lid0: u32, k: R<1>, x0: u64) -> u32 {
	let mut x1: u64 = 0;
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x1 = x0.wrapping_shl(8u64 as u32) | 128u64;
	x2 = 0u32;
	loop {
		if !((x1 & 9223372036854775808u64) == 0u64) { break; }
		x1 = x1.wrapping_shl(1u64 as u32);
		let t0 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	res = x2.wrapping_add(1u32);
	return res;
}

/// `wv_down`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1b84dd4e4cb489a6(l: &Launch, lid0: u32, k: R<1>, x0: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(6u32);
	res = R([vcneq_u32(x0[0], t0[0])]);
	return res;
}

/// `k0_walk`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1b8c5c95f07709cb(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>, x3: &mut R<1>) -> R<1> {
	let mut x27: u32 = 0;
	let mut x31: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x25, mut x26, mut x28, mut x29, mut x30, mut x32, mut x33] = [Z1; 26];
	let [mut x4, mut x8] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(296))]);
	let t2: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(296))]);
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = splat64(x0b as usize as u64) + t3;
	x4 = cat_w(lo(t4), hi(t4));
	let t5 = addrs_w(x4, live);
	let t6 = i0ab18af2c3fe31c4(l, lid0, live, x0b, x0i, x2);
	let t7: R<1> = R([vandq_u32(live[0], t6[0])]);
	if any(&t7) {
		let t8 = ia29b3bdf2eb3de99(l, lid0, t7, x0b, x0i, x1b, x1i, x2, &mut (*x3));
		res = R([vbslq_u32(t7[0], t8[0], res[0])]);
		live = R([vbicq_u32(live[0], t7[0])]);
	}
	if any(&live) {
		let t9: R<1>;
		let t10 = bits(&live);
		if t10.count_ones() <= 2 {
			let t11 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
			let t12 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t13 = [0u32; 8];
			let mut t14 = t10;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = id93b383fcb895123(l, lid0, splat(u32::MAX), ((t11[8 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8, t12[j]);
				t13[j] = vgetq_lane_u32::<0>(t15[0]);
			}
			t9 = core::mem::transmute::<[u32; 8], R<1>>(t13);
		} else {
			t9 = ib8c1577fa9db923f(l, lid0, live, x4, x2);
		}
		let t16 = splat(21u32);
		let t17: R<1> = R([vcneq_u32(t9[0], t16[0])]);
		let t18: R<1> = R([vandq_u32(live[0], t17[0])]);
		if any(&t18) {
			let mut t19 = t18;
			loop {
				(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t19[0], x2[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
				let t20 = splat(4u32);
				res = R([vbslq_u32(t19[0], t20[0], res[0])]);
				live = R([vbicq_u32(live[0], t19[0])]);
				t19 = R([vandq_u32(t19[0], live[0])]);
				if any(&t19) {
					let t21 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					t19 = R([vandq_u32(t19[0], t21[0])]);
				}
				if !any(&t19) { break; }
			}
		}
		if any(&live) {
			let t22 = splat(4294967295u32);
			x5 = t22;
			let t23 = Z1;
			x6 = t23;
			let t24: R<1>;
			let t25 = bits(&live);
			if t25.count_ones() <= 2 {
				let t26 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
				let t27 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut t28 = [0u32; 8];
				let mut t29 = t25;
				while t29 != 0 {
					let j = t29.trailing_zeros() as usize;
					t29 &= t29 - 1;
					let t30 = i8b8f2f81eb506d91(l, lid0, splat(u32::MAX), ((t26[8 + j] as u64) << 32 | t26[j] as u64) as usize as *const u8, t27[j]);
					t28[j] = vgetq_lane_u32::<0>(t30[0]);
				}
				t24 = core::mem::transmute::<[u32; 8], R<1>>(t28);
			} else {
				t24 = i48200f3fbc85d630(l, lid0, live, x4, x2);
			}
			x7 = t24;
			let mut t31 = live;
			loop {
				let t32: R<1> = R([vcneq_u32(x7[0], t22[0])]);
				t31 = R([vandq_u32(t31[0], t32[0])]);
				if !any(&t31) { break; }
				let t33: R<1>;
				let t34 = bits(&t31);
				if t34.count_ones() <= 2 {
					let t35 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
					let t36 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
					let mut t37 = [0u32; 8];
					let mut t38 = t34;
					while t38 != 0 {
						let j = t38.trailing_zeros() as usize;
						t38 &= t38 - 1;
						let t39 = i36459058a5d01fbd(l, lid0, splat(u32::MAX), ((t35[8 + j] as u64) << 32 | t35[j] as u64) as usize as *const u8, t36[j]);
						t37[j] = vgetq_lane_u32::<0>(t39[0]);
					}
					t33 = core::mem::transmute::<[u32; 8], R<1>>(t37);
				} else {
					t33 = ifafffa1b7f841489(l, lid0, t31, x4, x7);
				}
				let t40 = splat(26u32);
				let t41: R<1> = R([vceqq_u32(t33[0], t40[0])]);
				let t42: R<1> = R([vandq_u32(t31[0], t41[0])]);
				{
					let t43: R<1> = R([vceqq_u32(x6[0], t23[0])]);
					let mut t44 = Z1;
					let t45: R<1> = R([vandq_u32(t42[0], t43[0])]);
					let t46: R<1> = R([vbicq_u32(t42[0], t43[0])]);
					{
						t44 = R([vbslq_u32(t45[0], x7[0], t44[0])]);
					}
					{
						t44 = R([vbslq_u32(t46[0], x5[0], t44[0])]);
					}
					x5 = R([vbslq_u32(t42[0], t44[0], x5[0])]);
					let t47 = x6;
					x6 = R([vsubq_u32(x6[0], t42[0])]);
				}
				let t48: R<1> = R([vandq_u32(t31[0], live[0])]);
				let t49: R<1>;
				let t50 = bits(&t48);
				if t50.count_ones() <= 2 {
					let t51 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
					let t52 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
					let t53 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
					let mut t54 = [0u32; 8];
					let mut t55 = t50;
					while t55 != 0 {
						let j = t55.trailing_zeros() as usize;
						t55 &= t55 - 1;
						let t56 = i12baef0a07bfcedf(l, lid0, splat(u32::MAX), ((t51[8 + j] as u64) << 32 | t51[j] as u64) as usize as *const u8, t52[j], t53[j]);
						t54[j] = vgetq_lane_u32::<0>(t56[0]);
					}
					t49 = core::mem::transmute::<[u32; 8], R<1>>(t54);
				} else {
					t49 = iaac5add01b2a5aa3(l, lid0, t48, x4, x2, x7);
				}
				x7 = t49;
			}
			let t57 = splat(1u32);
			let t58: R<1> = R([vcneq_u32(x6[0], t57[0])]);
			let t59: R<1> = R([vandq_u32(live[0], t58[0])]);
			if any(&t59) {
				let mut t60 = t59;
				loop {
					(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t60[0], x2[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
					let t61 = splat(5u32);
					res = R([vbslq_u32(t60[0], t61[0], res[0])]);
					live = R([vbicq_u32(live[0], t60[0])]);
					t60 = R([vandq_u32(t60[0], live[0])]);
					if any(&t60) {
						let t62 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						t60 = R([vandq_u32(t60[0], t62[0])]);
					}
					if !any(&t60) { break; }
				}
			}
			if any(&live) {
				let t63: R<1>;
				let t64 = bits(&live);
				if t64.count_ones() <= 2 {
					let t65 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
					let t66 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
					let mut t67 = [0u32; 8];
					let mut t68 = t64;
					while t68 != 0 {
						let j = t68.trailing_zeros() as usize;
						t68 &= t68 - 1;
						let t69 = i3d0fc5d036c0fbdf(l, lid0, splat(u32::MAX), ((t65[8 + j] as u64) << 32 | t65[j] as u64) as usize as *const u8, t66[j], 29u32);
						t67[j] = vgetq_lane_u32::<0>(t69[0]);
					}
					t63 = core::mem::transmute::<[u32; 8], R<1>>(t67);
				} else {
					t63 = i37e09437ae8703eb(l, lid0, live, x4, x5, 29u32);
				}
				let t70: R<1> = R([vcneq_u32(t63[0], t22[0])]);
				let t71: R<1> = R([vandq_u32(live[0], t70[0])]);
				if any(&t71) {
					let mut t72 = t71;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t72[0], x5[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
						let t73 = splat(6u32);
						res = R([vbslq_u32(t72[0], t73[0], res[0])]);
						live = R([vbicq_u32(live[0], t72[0])]);
						t72 = R([vandq_u32(t72[0], live[0])]);
						if any(&t72) {
							let t74 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t72 = R([vandq_u32(t72[0], t74[0])]);
						}
						if !any(&t72) { break; }
					}
				}
				if any(&live) {
					let t75: R<1>;
					let t76 = bits(&live);
					if t76.count_ones() <= 2 {
						let t77 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
						let t78 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
						let mut t79 = [0u32; 8];
						let mut t80 = t76;
						while t80 != 0 {
							let j = t80.trailing_zeros() as usize;
							t80 &= t80 - 1;
							let t81 = i3d0fc5d036c0fbdf(l, lid0, splat(u32::MAX), ((t77[8 + j] as u64) << 32 | t77[j] as u64) as usize as *const u8, t78[j], 28u32);
							t79[j] = vgetq_lane_u32::<0>(t81[0]);
						}
						t75 = core::mem::transmute::<[u32; 8], R<1>>(t79);
					} else {
						t75 = i37e09437ae8703eb(l, lid0, live, x4, x2, 28u32);
					}
					let t82: R<1> = R([vcneq_u32(t75[0], t22[0])]);
					let t83: R<1> = R([vandq_u32(live[0], t82[0])]);
					if any(&t83) {
						let mut t84 = t83;
						loop {
							(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t84[0], x2[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
							let t85 = splat(7u32);
							res = R([vbslq_u32(t84[0], t85[0], res[0])]);
							live = R([vbicq_u32(live[0], t84[0])]);
							t84 = R([vandq_u32(t84[0], live[0])]);
							if any(&t84) {
								let t86 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								t84 = R([vandq_u32(t84[0], t86[0])]);
							}
							if !any(&t84) { break; }
						}
					}
					if any(&live) {
						let mut t87 = live;
						loop {
							x9 = i22c0714e30222ab7(l, lid0, t87, x0b, x0i, x5, &mut x8, &mut (*x3));
							let t88: R<1> = R([vcneq_u32(x9[0], t22[0])]);
							let t89: R<1> = R([vandq_u32(t87[0], t88[0])]);
							{
								res = R([vbslq_u32(t89[0], x9[0], res[0])]);
								live = R([vbicq_u32(live[0], t89[0])]);
							}
							t87 = R([vandq_u32(t87[0], live[0])]);
							if any(&t87) {
								let t90 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								t87 = R([vandq_u32(t87[0], t90[0])]);
							}
							if !any(&t87) { break; }
						}
						if any(&live) {
							let t91 = ix_on(live, t0);
							let t92 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t91, 296);
							let t93 = cat_w(lo(x2), Z1);
							let t94 = splat64(0i64 as u64);
							i84643caefc2cab0a(l, lid0, live, x1b, x1i, 0u32, t92, t93, x8, t94, t94, t94);
							let t95: R<1>;
							let t96 = bits(&live);
							if t96.count_ones() <= 2 {
								let t97 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
								let t98 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
								let mut t99 = [0u32; 8];
								let mut t100 = t96;
								while t100 != 0 {
									let j = t100.trailing_zeros() as usize;
									t100 &= t100 - 1;
									let t101 = i3d0fc5d036c0fbdf(l, lid0, splat(u32::MAX), ((t97[8 + j] as u64) << 32 | t97[j] as u64) as usize as *const u8, t98[j], 30u32);
									t99[j] = vgetq_lane_u32::<0>(t101[0]);
								}
								t95 = core::mem::transmute::<[u32; 8], R<1>>(t99);
							} else {
								t95 = i37e09437ae8703eb(l, lid0, live, x4, x5, 30u32);
							}
							x10 = t95;
							let t102: R<1> = R([vcneq_u32(x10[0], t22[0])]);
							let t103: R<1> = R([vandq_u32(live[0], t102[0])]);
							if any(&t103) {
								let mut t104 = t103;
								loop {
									let t105 = splat((-1i32) as u32);
									x11 = i41fc51e3e7207742(l, lid0, t104, x0b, x0i, x1b, x1i, x2, t105, x10, &mut (*x3));
									let t106: R<1> = R([vcneq_u32(x11[0], t22[0])]);
									let t107: R<1> = R([vandq_u32(t104[0], t106[0])]);
									{
										res = R([vbslq_u32(t107[0], x11[0], res[0])]);
										live = R([vbicq_u32(live[0], t107[0])]);
									}
									t104 = R([vandq_u32(t104[0], live[0])]);
									if any(&t104) {
										let t108 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
										t104 = R([vandq_u32(t104[0], t108[0])]);
									}
									if !any(&t104) { break; }
								}
							}
							if any(&live) {
								let t109: R<1>;
								let t110 = bits(&live);
								if t110.count_ones() <= 2 {
									let t111 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
									let t112 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
									let mut t113 = [0u32; 8];
									let mut t114 = t110;
									while t114 != 0 {
										let j = t114.trailing_zeros() as usize;
										t114 &= t114 - 1;
										let t115 = i3d0fc5d036c0fbdf(l, lid0, splat(u32::MAX), ((t111[8 + j] as u64) << 32 | t111[j] as u64) as usize as *const u8, t112[j], 27u32);
										t113[j] = vgetq_lane_u32::<0>(t115[0]);
									}
									t109 = core::mem::transmute::<[u32; 8], R<1>>(t113);
								} else {
									t109 = i37e09437ae8703eb(l, lid0, live, x4, x2, 27u32);
								}
								x12 = t109;
								let t116: R<1> = R([vceqq_u32(x12[0], t22[0])]);
								let t117: R<1> = R([vandq_u32(live[0], t116[0])]);
								{
									res = R([vbslq_u32(t117[0], t22[0], res[0])]);
									live = R([vbicq_u32(live[0], t117[0])]);
								}
								if any(&live) {
									let t118: R<1>;
									let t119 = bits(&live);
									if t119.count_ones() <= 2 {
										let t120 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
										let t121 = core::mem::transmute::<R<1>, [u32; 8]>(x12);
										let mut t122 = [0u32; 8];
										let mut t123 = t119;
										while t123 != 0 {
											let j = t123.trailing_zeros() as usize;
											t123 &= t123 - 1;
											let t124 = id93b383fcb895123(l, lid0, splat(u32::MAX), ((t120[8 + j] as u64) << 32 | t120[j] as u64) as usize as *const u8, t121[j]);
											t122[j] = vgetq_lane_u32::<0>(t124[0]);
										}
										t118 = core::mem::transmute::<[u32; 8], R<1>>(t122);
									} else {
										t118 = ib8c1577fa9db923f(l, lid0, live, x4, x12);
									}
									let t125 = splat(23u32);
									let t126: R<1> = R([vcneq_u32(t118[0], t125[0])]);
									let t127: R<1> = R([vandq_u32(live[0], t126[0])]);
									if any(&t127) {
										let mut t128 = t127;
										loop {
											(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t128[0], x12[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
											let t129 = splat(8u32);
											res = R([vbslq_u32(t128[0], t129[0], res[0])]);
											live = R([vbicq_u32(live[0], t128[0])]);
											t128 = R([vandq_u32(t128[0], live[0])]);
											if any(&t128) {
												let t130 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
												t128 = R([vandq_u32(t128[0], t130[0])]);
											}
											if !any(&t128) { break; }
										}
									}
									if any(&live) {
										x13 = splat(0i32 as u32);
										let t131: R<1>;
										let t132 = bits(&live);
										if t132.count_ones() <= 2 {
											let t133 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
											let t134 = core::mem::transmute::<R<1>, [u32; 8]>(x12);
											let mut t135 = [0u32; 8];
											let mut t136 = t132;
											while t136 != 0 {
												let j = t136.trailing_zeros() as usize;
												t136 &= t136 - 1;
												let t137 = i8b8f2f81eb506d91(l, lid0, splat(u32::MAX), ((t133[8 + j] as u64) << 32 | t133[j] as u64) as usize as *const u8, t134[j]);
												t135[j] = vgetq_lane_u32::<0>(t137[0]);
											}
											t131 = core::mem::transmute::<[u32; 8], R<1>>(t135);
										} else {
											t131 = i48200f3fbc85d630(l, lid0, live, x4, x12);
										}
										x14 = t131;
										let mut t138 = live;
										loop {
											let t139: R<1> = R([vcneq_u32(x14[0], t22[0])]);
											t138 = R([vandq_u32(t138[0], t139[0])]);
											if !any(&t138) { break; }
											let mut t140 = Z1;
											let t141: R<1>;
											let t142 = bits(&t138);
											if t142.count_ones() <= 2 {
												let t143 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
												let t144 = core::mem::transmute::<R<1>, [u32; 8]>(x14);
												let mut t145 = [0u32; 8];
												let mut t146 = t142;
												while t146 != 0 {
													let j = t146.trailing_zeros() as usize;
													t146 &= t146 - 1;
													let t147 = ie2a2cba7e0a1fbb0(l, lid0, splat(u32::MAX), ((t143[8 + j] as u64) << 32 | t143[j] as u64) as usize as *const u8, t144[j]);
													t145[j] = vgetq_lane_u32::<0>(t147[0]);
												}
												t141 = core::mem::transmute::<[u32; 8], R<1>>(t145);
											} else {
												t141 = ic4129425cb16892e(l, lid0, t138, x4, x14);
											}
											let t148: R<1> = R([vmvnq_u32(t141[0])]);
											let t149: R<1> = R([vandq_u32(t138[0], t148[0])]);
											if any(&t149) {
												t140 = R([vorrq_u32(t140[0], t149[0])]);
											}
											let t150: R<1> = R([vbicq_u32(vandq_u32(t138[0], live[0]), t140[0])]);
											if any(&t150) {
												let t151: R<1>;
												let t152 = bits(&t150);
												if t152.count_ones() <= 2 {
													let t153 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
													let t154 = core::mem::transmute::<R<1>, [u32; 8]>(x14);
													let mut t155 = [0u32; 8];
													let mut t156 = t152;
													while t156 != 0 {
														let j = t156.trailing_zeros() as usize;
														t156 &= t156 - 1;
														let t157 = id93b383fcb895123(l, lid0, splat(u32::MAX), ((t153[8 + j] as u64) << 32 | t153[j] as u64) as usize as *const u8, t154[j]);
														t155[j] = vgetq_lane_u32::<0>(t157[0]);
													}
													t151 = core::mem::transmute::<[u32; 8], R<1>>(t155);
												} else {
													t151 = ib8c1577fa9db923f(l, lid0, t150, x4, x14);
												}
												x15 = t151;
												let t158 = splat(25u32);
												let t159: R<1> = R([vceqq_u32(x15[0], t158[0])]);
												let t160: R<1> = R([vandq_u32(t150[0], t159[0])]);
												if any(&t160) {
													let mut t161 = t160;
													loop {
														let t162 = ix_on(t161, t0);
														let t163 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t162, 296);
														x16 = i4c56e30581399d92(l, lid0, t161, x0b, x0i, x1b, x1i, x2, x13, t163, x14, &mut (*x3));
														let t164: R<1> = R([vcneq_u32(x16[0], t22[0])]);
														let t165: R<1> = R([vandq_u32(t161[0], t164[0])]);
														{
															res = R([vbslq_u32(t165[0], x16[0], res[0])]);
															live = R([vbicq_u32(live[0], t165[0])]);
														}
														t161 = R([vandq_u32(t161[0], live[0])]);
														if any(&t161) {
															let t166 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
															t161 = R([vandq_u32(t161[0], t166[0])]);
														}
														if !any(&t161) { break; }
													}
												}
												let t167: R<1> = R([vbicq_u32(t150[0], t159[0])]);
												if any(&t167) {
													let t168 = splat(26u32);
													let t169: R<1> = R([vceqq_u32(x15[0], t168[0])]);
													let t170: R<1> = R([vandq_u32(t167[0], t169[0])]);
													if any(&t170) {
														let t171: R<1>;
														let t172 = bits(&t170);
														if t172.count_ones() <= 2 {
															let t173 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
															let t174 = core::mem::transmute::<R<1>, [u32; 8]>(x14);
															let mut t175 = [0u32; 8];
															let mut t176 = t172;
															while t176 != 0 {
																let j = t176.trailing_zeros() as usize;
																t176 &= t176 - 1;
																let t177 = i3d0fc5d036c0fbdf(l, lid0, splat(u32::MAX), ((t173[8 + j] as u64) << 32 | t173[j] as u64) as usize as *const u8, t174[j], 33u32);
																t175[j] = vgetq_lane_u32::<0>(t177[0]);
															}
															t171 = core::mem::transmute::<[u32; 8], R<1>>(t175);
														} else {
															t171 = i37e09437ae8703eb(l, lid0, t170, x4, x14, 33u32);
														}
														x17 = t171;
														let t178: R<1> = R([vceqq_u32(x17[0], t22[0])]);
														let t179: R<1> = R([vandq_u32(t170[0], t178[0])]);
														if any(&t179) {
															let mut t180 = t179;
															loop {
																(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t180[0], x14[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
																let t181 = splat(9u32);
																res = R([vbslq_u32(t180[0], t181[0], res[0])]);
																live = R([vbicq_u32(live[0], t180[0])]);
																t180 = R([vandq_u32(t180[0], live[0])]);
																if any(&t180) {
																	let t182 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t180 = R([vandq_u32(t180[0], t182[0])]);
																}
																if !any(&t180) { break; }
															}
														}
														let t183: R<1> = R([vbicq_u32(vandq_u32(t170[0], live[0]), t140[0])]);
														if any(&t183) {
															let t184: R<1>;
															let t185 = bits(&t183);
															if t185.count_ones() <= 2 {
																let t186 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
																let t187 = core::mem::transmute::<R<1>, [u32; 8]>(x17);
																let mut t188 = [0u32; 8];
																let mut t189 = t185;
																while t189 != 0 {
																	let j = t189.trailing_zeros() as usize;
																	t189 &= t189 - 1;
																	let t190 = id93b383fcb895123(l, lid0, splat(u32::MAX), ((t186[8 + j] as u64) << 32 | t186[j] as u64) as usize as *const u8, t187[j]);
																	t188[j] = vgetq_lane_u32::<0>(t190[0]);
																}
																t184 = core::mem::transmute::<[u32; 8], R<1>>(t188);
															} else {
																t184 = ib8c1577fa9db923f(l, lid0, t183, x4, x17);
															}
															let t191: R<1> = R([vcneq_u32(t184[0], t158[0])]);
															let t192: R<1> = R([vandq_u32(t183[0], t191[0])]);
															if any(&t192) {
																let mut t193 = t192;
																loop {
																	(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t193[0], x17[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
																	let t194 = splat(10u32);
																	res = R([vbslq_u32(t193[0], t194[0], res[0])]);
																	live = R([vbicq_u32(live[0], t193[0])]);
																	t193 = R([vandq_u32(t193[0], live[0])]);
																	if any(&t193) {
																		let t195 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																		t193 = R([vandq_u32(t193[0], t195[0])]);
																	}
																	if !any(&t193) { break; }
																}
															}
															let t196: R<1> = R([vbicq_u32(vandq_u32(t183[0], live[0]), t140[0])]);
															if any(&t196) {
																let mut t197 = t196;
																loop {
																	let t198 = ix_on(t197, t0);
																	let t199 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t198, 296);
																	x18 = i4c56e30581399d92(l, lid0, t197, x0b, x0i, x1b, x1i, x2, x13, t199, x17, &mut (*x3));
																	let t200: R<1> = R([vcneq_u32(x18[0], t22[0])]);
																	let t201: R<1> = R([vandq_u32(t197[0], t200[0])]);
																	{
																		res = R([vbslq_u32(t201[0], x18[0], res[0])]);
																		live = R([vbicq_u32(live[0], t201[0])]);
																	}
																	t197 = R([vandq_u32(t197[0], live[0])]);
																	if any(&t197) {
																		let t202 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																		t197 = R([vandq_u32(t197[0], t202[0])]);
																	}
																	if !any(&t197) { break; }
																}
															}
														}
													}
													let t203: R<1> = R([vbicq_u32(t167[0], t169[0])]);
													if any(&t203) {
														let t204 = splat(27u32);
														let t205: R<1> = R([vceqq_u32(x15[0], t204[0])]);
														let t206: R<1> = R([vandq_u32(t203[0], t205[0])]);
														if any(&t206) {
															let t207: R<1>;
															let t208 = bits(&t206);
															if t208.count_ones() <= 2 {
																let t209 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
																let t210 = core::mem::transmute::<R<1>, [u32; 8]>(x14);
																let mut t211 = [0u32; 8];
																let mut t212 = t208;
																while t212 != 0 {
																	let j = t212.trailing_zeros() as usize;
																	t212 &= t212 - 1;
																	let t213 = i3d0fc5d036c0fbdf(l, lid0, splat(u32::MAX), ((t209[8 + j] as u64) << 32 | t209[j] as u64) as usize as *const u8, t210[j], 35u32);
																	t211[j] = vgetq_lane_u32::<0>(t213[0]);
																}
																t207 = core::mem::transmute::<[u32; 8], R<1>>(t211);
															} else {
																t207 = i37e09437ae8703eb(l, lid0, t206, x4, x14, 35u32);
															}
															x19 = t207;
															let t214: R<1> = R([vceqq_u32(x19[0], t22[0])]);
															let t215: R<1> = R([vandq_u32(t206[0], t214[0])]);
															if any(&t215) {
																let mut t216 = t215;
																loop {
																	(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t216[0], x14[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
																	let t217 = splat(11u32);
																	res = R([vbslq_u32(t216[0], t217[0], res[0])]);
																	live = R([vbicq_u32(live[0], t216[0])]);
																	t216 = R([vandq_u32(t216[0], live[0])]);
																	if any(&t216) {
																		let t218 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																		t216 = R([vandq_u32(t216[0], t218[0])]);
																	}
																	if !any(&t216) { break; }
																}
															}
															let t219: R<1> = R([vbicq_u32(vandq_u32(t206[0], live[0]), t140[0])]);
															if any(&t219) {
																let t220: R<1>;
																let t221 = bits(&t219);
																if t221.count_ones() <= 2 {
																	let t222 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
																	let t223 = core::mem::transmute::<R<1>, [u32; 8]>(x14);
																	let mut t224 = [0u32; 8];
																	let mut t225 = t221;
																	while t225 != 0 {
																		let j = t225.trailing_zeros() as usize;
																		t225 &= t225 - 1;
																		let t226 = i3d0fc5d036c0fbdf(l, lid0, splat(u32::MAX), ((t222[8 + j] as u64) << 32 | t222[j] as u64) as usize as *const u8, t223[j], 36u32);
																		t224[j] = vgetq_lane_u32::<0>(t226[0]);
																	}
																	t220 = core::mem::transmute::<[u32; 8], R<1>>(t224);
																} else {
																	t220 = i37e09437ae8703eb(l, lid0, t219, x4, x14, 36u32);
																}
																x20 = t220;
																let t227: R<1> = R([vceqq_u32(x20[0], t22[0])]);
																let mut t228 = Z1;
																let t229: R<1> = R([vandq_u32(t219[0], t227[0])]);
																let t230: R<1> = R([vbicq_u32(t219[0], t227[0])]);
																{
																	t228 = R([vbslq_u32(t229[0], t23[0], t228[0])]);
																}
																if any(&t230) {
																	let t231: R<1>;
																	let t232 = bits(&t230);
																	if t232.count_ones() <= 2 {
																		let t233 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
																		let t234 = core::mem::transmute::<R<1>, [u32; 8]>(x20);
																		let mut t235 = [0u32; 8];
																		let mut t236 = t232;
																		while t236 != 0 {
																			let j = t236.trailing_zeros() as usize;
																			t236 &= t236 - 1;
																			let t237 = id93b383fcb895123(l, lid0, splat(u32::MAX), ((t233[8 + j] as u64) << 32 | t233[j] as u64) as usize as *const u8, t234[j]);
																			t235[j] = vgetq_lane_u32::<0>(t237[0]);
																		}
																		t231 = core::mem::transmute::<[u32; 8], R<1>>(t235);
																	} else {
																		t231 = ib8c1577fa9db923f(l, lid0, t230, x4, x20);
																	}
																	t228 = R([vbslq_u32(t230[0], t231[0], t228[0])]);
																}
																x21 = t228;
																let t238 = splat(31u32);
																let t239: R<1> = R([vceqq_u32(x21[0], t238[0])]);
																let t240 = splat(32u32);
																let t241: R<1> = R([vceqq_u32(x21[0], t240[0])]);
																let t242: R<1> = R([vorrq_u32(t239[0], t241[0])]);
																let t243: R<1> = R([vandq_u32(t219[0], t242[0])]);
																let mut t244: R<1> = t242;
																if any(&t243) {
																	let t245: R<2>;
																	let t246 = bits(&t243);
																	if t246.count_ones() <= 2 {
																		let t247 = core::mem::transmute::<R<1>, [u32; 8]>(x19);
																		let mut t248 = [0u32; 16];
																		let mut t249 = t246;
																		while t249 != 0 {
																			let j = t249.trailing_zeros() as usize;
																			t249 &= t249 - 1;
																			let t250 = icd45087a90455ab4(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(296)), t247[j]);
																			let t251: u64 = t250 as u64;
																			t248[j] = t251 as u32;
																			t248[8 + j] = (t251 >> 32) as u32;
																		}
																		t245 = core::mem::transmute::<[u32; 16], R<2>>(t248);
																	} else {
																		let t252: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(296))]);
																		let t253: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(296))]);
																		let t254 = cat_w(lo(t252), lo(t253));
																		let t255 = splat64(x0b as usize as u64) + t254;
																		let t256 = cat_w(lo(t255), hi(t255));
																		t245 = i2e36442fbb214c05(l, lid0, t243, t256, x19);
																	}
																	let t257 = ix_on(t243, t0);
																	let t258 = ld_u64(x0b.wrapping_add(216u64 as usize) as *const u8, t257, 296);
																	let t259 = eq64(t245, t258);
																	t244 = R([vbslq_u32(t243[0], t259[0], t244[0])]);
																}
																let t260: R<1> = R([vandq_u32(t219[0], t244[0])]);
																if any(&t260) {
																	let t261: R<1>;
																	let t262 = bits(&t260);
																	if t262.count_ones() <= 2 {
																		let t263 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
																		let t264 = core::mem::transmute::<R<1>, [u32; 8]>(x14);
																		let mut t265 = [0u32; 8];
																		let mut t266 = t262;
																		while t266 != 0 {
																			let j = t266.trailing_zeros() as usize;
																			t266 &= t266 - 1;
																			let t267 = i3d0fc5d036c0fbdf(l, lid0, splat(u32::MAX), ((t263[8 + j] as u64) << 32 | t263[j] as u64) as usize as *const u8, t264[j], 34u32);
																			t265[j] = vgetq_lane_u32::<0>(t267[0]);
																		}
																		t261 = core::mem::transmute::<[u32; 8], R<1>>(t265);
																	} else {
																		t261 = i37e09437ae8703eb(l, lid0, t260, x4, x14, 34u32);
																	}
																	x22 = t261;
																	let t268: R<1> = R([vceqq_u32(x22[0], t22[0])]);
																	let t269: R<1> = R([vandq_u32(t260[0], t268[0])]);
																	if any(&t269) {
																		let mut t270 = t269;
																		loop {
																			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t270[0], x14[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
																			let t271 = splat(12u32);
																			res = R([vbslq_u32(t270[0], t271[0], res[0])]);
																			live = R([vbicq_u32(live[0], t270[0])]);
																			t270 = R([vandq_u32(t270[0], live[0])]);
																			if any(&t270) {
																				let t272 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																				t270 = R([vandq_u32(t270[0], t272[0])]);
																			}
																			if !any(&t270) { break; }
																		}
																	}
																	let t273: R<1> = R([vbicq_u32(vandq_u32(t260[0], live[0]), t140[0])]);
																	if any(&t273) {
																		let t274: R<1> = R([vceqq_u32(x21[0], t238[0])]);
																		let t275: R<1> = R([vandq_u32(t273[0], t274[0])]);
																		if any(&t275) {
																			let t276: R<1>;
																			let t277 = bits(&t275);
																			if t277.count_ones() <= 2 {
																				let t278 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
																				let t279 = core::mem::transmute::<R<1>, [u32; 8]>(x20);
																				let mut t280 = [0u32; 8];
																				let mut t281 = t277;
																				while t281 != 0 {
																					let j = t281.trailing_zeros() as usize;
																					t281 &= t281 - 1;
																					let t282 = i3d0fc5d036c0fbdf(l, lid0, splat(u32::MAX), ((t278[8 + j] as u64) << 32 | t278[j] as u64) as usize as *const u8, t279[j], 39u32);
																					t280[j] = vgetq_lane_u32::<0>(t282[0]);
																				}
																				t276 = core::mem::transmute::<[u32; 8], R<1>>(t280);
																			} else {
																				t276 = i37e09437ae8703eb(l, lid0, t275, x4, x20, 39u32);
																			}
																			x23 = t276;
																			let t283: R<1> = R([vceqq_u32(x23[0], t22[0])]);
																			let t284: R<1> = R([vandq_u32(t275[0], t283[0])]);
																			if any(&t284) {
																				let mut t285 = t284;
																				loop {
																					(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t285[0], x20[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
																					let t286 = splat(16u32);
																					res = R([vbslq_u32(t285[0], t286[0], res[0])]);
																					live = R([vbicq_u32(live[0], t285[0])]);
																					t285 = R([vandq_u32(t285[0], live[0])]);
																					if any(&t285) {
																						let t287 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																						t285 = R([vandq_u32(t285[0], t287[0])]);
																					}
																					if !any(&t285) { break; }
																				}
																			}
																			let t288: R<1> = R([vbicq_u32(vandq_u32(t275[0], live[0]), t140[0])]);
																			if any(&t288) {
																				let t289 = ix_on(t288, t0);
																				let t290 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t289, 296);
																				let t291 = sx64(x13);
																				let t292 = ix_on(t288, t0);
																				let t293 = ld_u64(x0b.wrapping_add(208u64 as usize) as *const u8, t292, 296);
																				let t294: R<2>;
																				let t295 = bits(&t288);
																				if t295.count_ones() <= 2 {
																					let t296 = core::mem::transmute::<R<1>, [u32; 8]>(x23);
																					let mut t297 = [0u32; 16];
																					let mut t298 = t295;
																					while t298 != 0 {
																						let j = t298.trailing_zeros() as usize;
																						t298 &= t298 - 1;
																						let t299 = icd45087a90455ab4(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(296)), t296[j]);
																						let t300: u64 = t299 as u64;
																						t297[j] = t300 as u32;
																						t297[8 + j] = (t300 >> 32) as u32;
																					}
																					t294 = core::mem::transmute::<[u32; 16], R<2>>(t297);
																				} else {
																					let t301: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(296))]);
																					let t302: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(296))]);
																					let t303 = cat_w(lo(t301), lo(t302));
																					let t304 = splat64(x0b as usize as u64) + t303;
																					let t305 = cat_w(lo(t304), hi(t304));
																					t294 = i2e36442fbb214c05(l, lid0, t288, t305, x23);
																				}
																				let t306 = cat_w(lo(x2), Z1);
																				let t307 = splat64(((-1i32) as i64) as u64);
																				i84643caefc2cab0a(l, lid0, t288, x1b, x1i, 1u32, t290, t306, t291, t307, t293, t294);
																				let t308: R<1>;
																				let t309 = bits(&t288);
																				if t309.count_ones() <= 2 {
																					let t310 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
																					let t311 = core::mem::transmute::<R<1>, [u32; 8]>(x20);
																					let mut t312 = [0u32; 8];
																					let mut t313 = t309;
																					while t313 != 0 {
																						let j = t313.trailing_zeros() as usize;
																						t313 &= t313 - 1;
																						let t314 = i3d0fc5d036c0fbdf(l, lid0, splat(u32::MAX), ((t310[8 + j] as u64) << 32 | t310[j] as u64) as usize as *const u8, t311[j], 30u32);
																						t312[j] = vgetq_lane_u32::<0>(t314[0]);
																					}
																					t308 = core::mem::transmute::<[u32; 8], R<1>>(t312);
																				} else {
																					t308 = i37e09437ae8703eb(l, lid0, t288, x4, x20, 30u32);
																				}
																				x24 = t308;
																				let t315: R<1> = R([vcneq_u32(x24[0], t22[0])]);
																				let t316: R<1> = R([vandq_u32(t288[0], t315[0])]);
																				if any(&t316) {
																					let mut t317 = t316;
																					loop {
																						x25 = i41fc51e3e7207742(l, lid0, t317, x0b, x0i, x1b, x1i, x2, x13, x24, &mut (*x3));
																						let t318: R<1> = R([vcneq_u32(x25[0], t22[0])]);
																						let t319: R<1> = R([vandq_u32(t317[0], t318[0])]);
																						{
																							res = R([vbslq_u32(t319[0], x25[0], res[0])]);
																							live = R([vbicq_u32(live[0], t319[0])]);
																						}
																						t317 = R([vandq_u32(t317[0], live[0])]);
																						if any(&t317) {
																							let t320 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																							t317 = R([vandq_u32(t317[0], t320[0])]);
																						}
																						if !any(&t317) { break; }
																					}
																				}
																			}
																		}
																		let t321: R<1> = R([vbicq_u32(t273[0], t274[0])]);
																		if any(&t321) {
																			let t322: R<1>;
																			let t323 = bits(&t321);
																			if t323.count_ones() <= 2 {
																				let t324 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
																				let t325 = core::mem::transmute::<R<1>, [u32; 8]>(x20);
																				let mut t326 = [0u32; 8];
																				let mut t327 = t323;
																				while t327 != 0 {
																					let j = t327.trailing_zeros() as usize;
																					t327 &= t327 - 1;
																					let t328 = i3d0fc5d036c0fbdf(l, lid0, splat(u32::MAX), ((t324[8 + j] as u64) << 32 | t324[j] as u64) as usize as *const u8, t325[j], 35u32);
																					t326[j] = vgetq_lane_u32::<0>(t328[0]);
																				}
																				t322 = core::mem::transmute::<[u32; 8], R<1>>(t326);
																			} else {
																				t322 = i37e09437ae8703eb(l, lid0, t321, x4, x20, 35u32);
																			}
																			x26 = t322;
																			let t329: R<1> = R([vceqq_u32(x26[0], t22[0])]);
																			let t330: R<1> = R([vandq_u32(t321[0], t329[0])]);
																			if any(&t330) {
																				let mut t331 = t330;
																				loop {
																					(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t331[0], x20[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
																					let t332 = splat(17u32);
																					res = R([vbslq_u32(t331[0], t332[0], res[0])]);
																					live = R([vbicq_u32(live[0], t331[0])]);
																					t331 = R([vandq_u32(t331[0], live[0])]);
																					if any(&t331) {
																						let t333 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																						t331 = R([vandq_u32(t331[0], t333[0])]);
																					}
																					if !any(&t331) { break; }
																				}
																			}
																			let t334: R<1> = R([vbicq_u32(vandq_u32(t321[0], live[0]), t140[0])]);
																			if any(&t334) {
																				let t335 = ix_on(t334, t0);
																				let t336 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t335, 296);
																				let t337 = sx64(x13);
																				let t338 = ix_on(t334, t0);
																				let t339 = ld_u64(x0b.wrapping_add(208u64 as usize) as *const u8, t338, 296);
																				let t340: R<2>;
																				let t341 = bits(&t334);
																				if t341.count_ones() <= 2 {
																					let t342 = core::mem::transmute::<R<1>, [u32; 8]>(x26);
																					let mut t343 = [0u32; 16];
																					let mut t344 = t341;
																					while t344 != 0 {
																						let j = t344.trailing_zeros() as usize;
																						t344 &= t344 - 1;
																						let t345 = icd45087a90455ab4(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(296)), t342[j]);
																						let t346: u64 = t345 as u64;
																						t343[j] = t346 as u32;
																						t343[8 + j] = (t346 >> 32) as u32;
																					}
																					t340 = core::mem::transmute::<[u32; 16], R<2>>(t343);
																				} else {
																					let t347: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(296))]);
																					let t348: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(296))]);
																					let t349 = cat_w(lo(t347), lo(t348));
																					let t350 = splat64(x0b as usize as u64) + t349;
																					let t351 = cat_w(lo(t350), hi(t350));
																					t340 = i2e36442fbb214c05(l, lid0, t334, t351, x26);
																				}
																				let t352 = cat_w(lo(x2), Z1);
																				let t353 = splat64(((-1i32) as i64) as u64);
																				i84643caefc2cab0a(l, lid0, t334, x1b, x1i, 1u32, t336, t352, t337, t353, t339, t340);
																				x27 = 0u32;
																				let mut t354 = t334;
																				loop {
																					let t355 = splat(if x27 < 2u32 { u32::MAX } else { 0 });
																					t354 = R([vandq_u32(t354[0], t355[0])]);
																					if !any(&t354) { break; }
																					let t356: u32;
																					if ((x27) == (0u32)) {
																						t356 = 34u32;
																					} else {
																						t356 = 36u32;
																					}
																					let t357: R<1>;
																					let t358 = bits(&t354);
																					if t358.count_ones() <= 2 {
																						let t359 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
																						let t360 = core::mem::transmute::<R<1>, [u32; 8]>(x20);
																						let mut t361 = [0u32; 8];
																						let mut t362 = t358;
																						while t362 != 0 {
																							let j = t362.trailing_zeros() as usize;
																							t362 &= t362 - 1;
																							let t363 = i3d0fc5d036c0fbdf(l, lid0, splat(u32::MAX), ((t359[8 + j] as u64) << 32 | t359[j] as u64) as usize as *const u8, t360[j], t356);
																							t361[j] = vgetq_lane_u32::<0>(t363[0]);
																						}
																						t357 = core::mem::transmute::<[u32; 8], R<1>>(t361);
																					} else {
																						t357 = i37e09437ae8703eb(l, lid0, t354, x4, x20, t356);
																					}
																					x28 = t357;
																					let t364: R<1> = R([vceqq_u32(x28[0], t22[0])]);
																					let t365: R<1> = R([vandq_u32(t354[0], t364[0])]);
																					if any(&t365) {
																						let mut t366 = t365;
																						loop {
																							(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t366[0], x20[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
																							let t367 = splat(18u32);
																							res = R([vbslq_u32(t366[0], t367[0], res[0])]);
																							live = R([vbicq_u32(live[0], t366[0])]);
																							t366 = R([vandq_u32(t366[0], live[0])]);
																							if any(&t366) {
																								let t368 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																								t366 = R([vandq_u32(t366[0], t368[0])]);
																							}
																							if !any(&t366) { break; }
																						}
																					}
																					let t369: R<1> = R([vandq_u32(t354[0], live[0])]);
																					if any(&t369) {
																						let t370 = ix_on(t369, t0);
																						let t371 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t370, 296);
																						let t372 = sx64(x13);
																						let t373 = cat_w(lo(x2), Z1);
																						let t374 = splat64(((-1i32) as i64) as u64);
																						let t375 = splat64((x27 as i64) as u64);
																						let t376 = cat_w(lo(x28), Z1);
																						i84643caefc2cab0a(l, lid0, t369, x1b, x1i, 2u32, t371, t373, t372, t374, t375, t376);
																						let mut t377 = t369;
																						loop {
																							x29 = i8ac26e8f71c643fb(l, lid0, t377, x0b, x0i, x1b, x1i, x28, &mut (*x3));
																							let t378: R<1> = R([vcneq_u32(x29[0], t22[0])]);
																							let t379: R<1> = R([vandq_u32(t377[0], t378[0])]);
																							{
																								res = R([vbslq_u32(t379[0], x29[0], res[0])]);
																								live = R([vbicq_u32(live[0], t379[0])]);
																							}
																							t377 = R([vandq_u32(t377[0], live[0])]);
																							if any(&t377) {
																								let t380 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																								t377 = R([vandq_u32(t377[0], t380[0])]);
																							}
																							if !any(&t377) { break; }
																						}
																					}
																					let t381: R<1> = R([vandq_u32(t354[0], live[0])]);
																					let t382 = x27;
																					x27 = x27.wrapping_add(1u32);
																					t354 = R([vandq_u32(t354[0], live[0])]);
																				}
																			}
																		}
																		let t383: R<1> = R([vbicq_u32(vandq_u32(t273[0], live[0]), t140[0])]);
																		if any(&t383) {
																			let t384 = ix_on(t383, t0);
																			let t385 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t384, 296);
																			let t386 = sx64(x13);
																			let t387 = cat_w(lo(x2), Z1);
																			let t388 = splat64(((-1i32) as i64) as u64);
																			let t389 = splat64(((-1i32) as i64) as u64);
																			let t390 = cat_w(lo(x22), Z1);
																			i84643caefc2cab0a(l, lid0, t383, x1b, x1i, 2u32, t385, t387, t386, t388, t389, t390);
																			let mut t391 = t383;
																			loop {
																				x30 = i8ac26e8f71c643fb(l, lid0, t391, x0b, x0i, x1b, x1i, x22, &mut (*x3));
																				let t392: R<1> = R([vcneq_u32(x30[0], t22[0])]);
																				let t393: R<1> = R([vandq_u32(t391[0], t392[0])]);
																				{
																					res = R([vbslq_u32(t393[0], x30[0], res[0])]);
																					live = R([vbicq_u32(live[0], t393[0])]);
																				}
																				t391 = R([vandq_u32(t391[0], live[0])]);
																				if any(&t391) {
																					let t394 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																					t391 = R([vandq_u32(t391[0], t394[0])]);
																				}
																				if !any(&t391) { break; }
																			}
																			let t395: R<1> = R([vbicq_u32(vandq_u32(t383[0], live[0]), t140[0])]);
																			if any(&t395) {
																				let t396 = x13;
																				x13 = R([vsubq_u32(x13[0], t395[0])]);
																				t140 = R([vorrq_u32(t140[0], t395[0])]);
																			}
																		}
																	}
																}
																let t397: R<1> = R([vbicq_u32(vandq_u32(t219[0], live[0]), t140[0])]);
																if any(&t397) {
																	let t398 = ix_on(t397, t0);
																	let t399 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t398, 296);
																	let t400 = sx64(x13);
																	let t401 = ix_on(t397, t0);
																	let t402 = ld_u64(x0b.wrapping_add(200u64 as usize) as *const u8, t401, 296);
																	let t403: R<2>;
																	let t404 = bits(&t397);
																	if t404.count_ones() <= 2 {
																		let t405 = core::mem::transmute::<R<1>, [u32; 8]>(x19);
																		let mut t406 = [0u32; 16];
																		let mut t407 = t404;
																		while t407 != 0 {
																			let j = t407.trailing_zeros() as usize;
																			t407 &= t407 - 1;
																			let t408 = icd45087a90455ab4(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(296)), t405[j]);
																			let t409: u64 = t408 as u64;
																			t406[j] = t409 as u32;
																			t406[8 + j] = (t409 >> 32) as u32;
																		}
																		t403 = core::mem::transmute::<[u32; 16], R<2>>(t406);
																	} else {
																		let t410: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(296))]);
																		let t411: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(296))]);
																		let t412 = cat_w(lo(t410), lo(t411));
																		let t413 = splat64(x0b as usize as u64) + t412;
																		let t414 = cat_w(lo(t413), hi(t413));
																		t403 = i2e36442fbb214c05(l, lid0, t397, t414, x19);
																	}
																	let t415 = cat_w(lo(x2), Z1);
																	let t416 = splat64(((-1i32) as i64) as u64);
																	i84643caefc2cab0a(l, lid0, t397, x1b, x1i, 1u32, t399, t415, t400, t416, t402, t403);
																	x31 = 0u32;
																	let mut t417 = t397;
																	loop {
																		let t418 = splat(if x31 < 2u32 { u32::MAX } else { 0 });
																		t417 = R([vandq_u32(t417[0], t418[0])]);
																		if !any(&t417) { break; }
																		let t419: u32;
																		if ((x31) == (0u32)) {
																			t419 = 34u32;
																		} else {
																			t419 = 36u32;
																		}
																		let t420: R<1>;
																		let t421 = bits(&t417);
																		if t421.count_ones() <= 2 {
																			let t422 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
																			let t423 = core::mem::transmute::<R<1>, [u32; 8]>(x14);
																			let mut t424 = [0u32; 8];
																			let mut t425 = t421;
																			while t425 != 0 {
																				let j = t425.trailing_zeros() as usize;
																				t425 &= t425 - 1;
																				let t426 = i3d0fc5d036c0fbdf(l, lid0, splat(u32::MAX), ((t422[8 + j] as u64) << 32 | t422[j] as u64) as usize as *const u8, t423[j], t419);
																				t424[j] = vgetq_lane_u32::<0>(t426[0]);
																			}
																			t420 = core::mem::transmute::<[u32; 8], R<1>>(t424);
																		} else {
																			t420 = i37e09437ae8703eb(l, lid0, t417, x4, x14, t419);
																		}
																		x32 = t420;
																		let t427: R<1> = R([vceqq_u32(x32[0], t22[0])]);
																		let t428: R<1> = R([vandq_u32(t417[0], t427[0])]);
																		if any(&t428) {
																			let mut t429 = t428;
																			loop {
																				(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t429[0], x14[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
																				let t430 = splat(12u32);
																				res = R([vbslq_u32(t429[0], t430[0], res[0])]);
																				live = R([vbicq_u32(live[0], t429[0])]);
																				t429 = R([vandq_u32(t429[0], live[0])]);
																				if any(&t429) {
																					let t431 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																					t429 = R([vandq_u32(t429[0], t431[0])]);
																				}
																				if !any(&t429) { break; }
																			}
																		}
																		let t432: R<1> = R([vandq_u32(t417[0], live[0])]);
																		if any(&t432) {
																			let t433 = ix_on(t432, t0);
																			let t434 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t433, 296);
																			let t435 = sx64(x13);
																			let t436 = cat_w(lo(x2), Z1);
																			let t437 = splat64(((-1i32) as i64) as u64);
																			let t438 = splat64((x31 as i64) as u64);
																			let t439 = cat_w(lo(x32), Z1);
																			i84643caefc2cab0a(l, lid0, t432, x1b, x1i, 2u32, t434, t436, t435, t437, t438, t439);
																			let mut t440 = t432;
																			loop {
																				x33 = i8ac26e8f71c643fb(l, lid0, t440, x0b, x0i, x1b, x1i, x32, &mut (*x3));
																				let t441: R<1> = R([vcneq_u32(x33[0], t22[0])]);
																				let t442: R<1> = R([vandq_u32(t440[0], t441[0])]);
																				{
																					res = R([vbslq_u32(t442[0], x33[0], res[0])]);
																					live = R([vbicq_u32(live[0], t442[0])]);
																				}
																				t440 = R([vandq_u32(t440[0], live[0])]);
																				if any(&t440) {
																					let t443 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																					t440 = R([vandq_u32(t440[0], t443[0])]);
																				}
																				if !any(&t440) { break; }
																			}
																		}
																		let t444: R<1> = R([vandq_u32(t417[0], live[0])]);
																		let t445 = x31;
																		x31 = x31.wrapping_add(1u32);
																		t417 = R([vandq_u32(t417[0], live[0])]);
																	}
																}
															}
														}
														let t446: R<1> = R([vbicq_u32(t203[0], t205[0])]);
														if any(&t446) {
															let mut t447 = t446;
															loop {
																(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t447[0], x14[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
																let t448 = splat(13u32);
																res = R([vbslq_u32(t447[0], t448[0], res[0])]);
																live = R([vbicq_u32(live[0], t447[0])]);
																t447 = R([vandq_u32(t447[0], live[0])]);
																if any(&t447) {
																	let t449 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t447 = R([vandq_u32(t447[0], t449[0])]);
																}
																if !any(&t447) { break; }
															}
														}
													}
												}
												let t450: R<1> = R([vbicq_u32(vandq_u32(t150[0], live[0]), t140[0])]);
												if any(&t450) {
													let t451 = x13;
													x13 = R([vsubq_u32(x13[0], t450[0])]);
												}
											}
											let t452: R<1> = R([vandq_u32(t138[0], live[0])]);
											let t453: R<1>;
											let t454 = bits(&t452);
											if t454.count_ones() <= 2 {
												let t455 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
												let t456 = core::mem::transmute::<R<1>, [u32; 8]>(x12);
												let t457 = core::mem::transmute::<R<1>, [u32; 8]>(x14);
												let mut t458 = [0u32; 8];
												let mut t459 = t454;
												while t459 != 0 {
													let j = t459.trailing_zeros() as usize;
													t459 &= t459 - 1;
													let t460 = i12baef0a07bfcedf(l, lid0, splat(u32::MAX), ((t455[8 + j] as u64) << 32 | t455[j] as u64) as usize as *const u8, t456[j], t457[j]);
													t458[j] = vgetq_lane_u32::<0>(t460[0]);
												}
												t453 = core::mem::transmute::<[u32; 8], R<1>>(t458);
											} else {
												t453 = iaac5add01b2a5aa3(l, lid0, t452, x4, x12, x14);
											}
											x14 = R([vbslq_u32(t452[0], t453[0], x14[0])]);
											t138 = R([vandq_u32(t138[0], live[0])]);
										}
										if any(&live) {
											res = R([vbslq_u32(live[0], t22[0], res[0])]);
											live = R([vbicq_u32(live[0], live[0])]);
										}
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

/// `sk_share`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1ba7e7d4a9126123(l: &Launch, lid0: u32, k: R<1>, x0: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(40u32);
	let t1: R<1> = R([vcgtq_u32(x0[0], t0[0])]);
	let mut t2 = Z2;
	let t3: R<1> = R([vandq_u32(live[0], t1[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], t1[0])]);
	{
		let t5 = splat64(0u64);
		t2 = R(core::array::from_fn(|r| vbslq_u32(t3[0], t5[r], t2[r])));
	}
	{
		let t6: R<1> = R([vsubq_u32(t0[0], x0[0])]);
		let t7: R<1> = R([t6[0]]);
		let t8 = shlv64(splat64(1u64), t7);
		t2 = R(core::array::from_fn(|r| vbslq_u32(t4[0], t8[r], t2[r])));
	}
	res = t2;
	return res;
}

/// `po_colset`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1bd796c3afc4e9c0(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: R<1>, x2: &mut R<1>) -> R<2> {
	let mut x4: u32 = 0;
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = splat64(0u64);
	let t0 = Z1;
	(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t0[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
	x4 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = splat(x4);
		let t3: R<1> = R([vcltq_u32(t2[0], x0[0])]);
		let t4 = splat(if x4 < 16u32 { u32::MAX } else { 0 });
		let t5: R<1> = R([vandq_u32(t3[0], t4[0])]);
		t1 = R([vandq_u32(t1[0], t5[0])]);
		if !any(&t1) { break; }
		let t6: R<1> = R([vshlq_u32(x1[0], vnegq_s32(vdupq_n_s32((x4 & 31) as i32)))]);
		let t7 = splat(1u32);
		let t8: R<1> = R([vandq_u32(t6[0], t7[0])]);
		let t9: R<1> = R([vcneq_u32(t8[0], t0[0])]);
		let t10: R<1> = R([vandq_u32(t1[0], t9[0])]);
		{
			let t11 = splat(4u32);
			let t12: R<1> = R([vmulq_u32(t11[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
			let t13: R<1> = R([t12[0]]);
			let t14 = shlv64(splat64(x4 as u64), t13);
			let t15 = x3 | t14;
			x3 = R(core::array::from_fn(|r| vbslq_u32(t10[0], t15[r], x3[r])));
			let t16: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0], t7[0])]);
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t10[0], t16[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
		}
		let t17: R<1> = R([vandq_u32(t1[0], live[0])]);
		let t18 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	res = x3;
	return res;
}

/// `runs_sign`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1c16358baa90b734(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(600u64);
	let t1 = lda_u64(t0, live);
	let t2 = splat(4u32);
	let t3: R<1> = R([vmulq_u32(t2[0], x1[0])]);
	let t4: R<1> = R([t3[0]]);
	let t5 = t1 + cat_w(t4, Z1);
	let t6 = x0 + t5;
	res = lda_u32(t6, live);
	return res;
}

/// `intern_made_hash_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1c1cf1f80b45fbef(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x14 = [[0u8; 24]; 8];
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x15 = Z1;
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
	let t2: R<1> = R([vcgeq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vmvnq_u32(t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5: R<1>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 8];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = core::mem::transmute::<[u32; 8], R<1>>(t7);
		} else {
			let t10 = i43961c6d73e6846f(l, lid0, t3, arg5);
			t5 = splat(if t10 { u32::MAX } else { 0 });
		}
		t4 = R([vbslq_u32(t3[0], t5[0], t4[0])]);
	}
	{
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		x11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t12 = i2854445ffed4a333(l, lid0, live, t11);
		x13 = x10.wrapping_add((x11.wrapping_add(324usize) as *const u32).read_unaligned());
		let t13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = iota(x13);
		let t15 = i9f8491e4bfd2f016(l, lid0, live, x11, t13, t14, x14.as_mut_ptr() as *const u8, 0u32);
		let t16: R<1> = R([vmvnq_u32(t15[0])]);
		let t17: R<1> = R([vandq_u32(live[0], t16[0])]);
		{
			live = R([vbicq_u32(live[0], t17[0])]);
		}
		if any(&live) {
			let t18 = i92bd740b9b48a3c7(l, lid0, live, x14.as_mut_ptr() as *const u8, 0u32);
			x15 = i51c533c4ff92e897(l, lid0, live, t12.as_ptr(), x14.as_mut_ptr() as *const u8, 0u32, t18);
			let t19 = splat(4294967295u32);
			let t20: R<1> = R([vcneq_u32(x15[0], t19[0])]);
			let t21: R<1> = R([vandq_u32(live[0], t20[0])]);
			{
				let t22 = cat_w(lo(x15), Z1);
				let t23: R<1> = R([vmlaq_u32(vdupq_n_u32(x13.wrapping_mul(16u32).wrapping_add(384u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(16u32))]);
				let t24 = words1(t23);
				stj_u64(t21, t22, |j| (x11 as *mut u8).add(t24[j] as usize * 1));
			}
		}
	}
}

/// `runs_row_digest`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1c5d84544a6fd7f4(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<2> {
	let mut x3: u32 = 0;
	let mut x4 = Z1;
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z2;
	x2 = splat64(2611923443488327891u64);
	x3 = 0u32;
	x4 = i6cd760f636978dbc(l, lid0, live, x0);
	loop {
		let t0 = splat(x3);
		let t1: R<1> = R([vcltq_u32(t0[0], x4[0])]);
		let t2: R<1> = R([vandq_u32(t1[0], live[0])]);
		if !any(&t2) { break; }
		let t3 = splat(x3);
		let t4 = ida10d64194e4ab8c(l, lid0, live, x0, x1, t3);
		let t5 = splat64(0u64);
		x2 = i9746db4fcee249a6(l, lid0, live, t5, 0u32, x2, t4);
		let t6 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	let t7 = splat64(0u64);
	let t8 = splat64(24301u64);
	res = i9746db4fcee249a6(l, lid0, live, t7, 0u32, x2, t8);
	return res;
}

/// `scan_marked`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1c5feefa5ebdf020(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<1>, mut x3: R<1>) -> R<1> {
	let mut x4 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(2u32);
	let t1: R<1> = R([vaddq_u32(x2[0], t0[0])]);
	let t2: R<1> = R([vcltq_u32(x3[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		let t4 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t3[0], t4[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t5: R<1> = R([vaddq_u32(x2[0], t0[0])]);
		x3 = R([vsubq_u32(x3[0], t5[0])]);
		let t6: R<1> = R([vshlq_u32(x3[0], vdupq_n_s32(-1))]);
		let t7: R<2>;
		let t8 = bits(&live);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<1>, [u32; 8]>(t6);
			let mut t10 = [0u32; 16];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i1a98d90487dd19e9(l, lid0, splat(u32::MAX), x0, t9[j]);
				let t13: u64 = t12;
				t10[j] = t13 as u32;
				t10[8 + j] = (t13 >> 32) as u32;
			}
			t7 = core::mem::transmute::<[u32; 16], R<2>>(t10);
		} else {
			let t14 = splat64(x0 as usize as u64);
			t7 = ie94bf0d23aeb4259(l, lid0, live, t14, t6);
		}
		let t15: R<1> = R([t7[0]]);
		let t16: R<1> = R([vandq_u32(x3[0], vdupq_n_u32(1u32))]);
		let t17 = splat(4u32);
		let t18: R<1> = R([vmulq_u32(t17[0], t16[0])]);
		let t19: R<1> = R([vaddq_u32(t15[0], t18[0])]);
		let t20 = ix_on(live, t19);
		x4 = ld_u32(x1 as *const u8, t20, 1);
		let t21: R<1> = R([vandq_u32(x3[0], vdupq_n_u32(1u32))]);
		let t22 = splat(1u32);
		let t23: R<1> = R([vceqq_u32(t21[0], t22[0])]);
		let mut t24 = Z1;
		let t25: R<1> = R([vandq_u32(live[0], t23[0])]);
		let t26: R<1> = R([vbicq_u32(live[0], t23[0])]);
		{
			let t27 = splat(4294967295u32);
			let t28: R<1> = R([vceqq_u32(x4[0], t27[0])]);
			let t29: R<1> = R([vshrq_n_u32::<31>(t28[0])]);
			t24 = R([vbslq_u32(t25[0], t29[0], t24[0])]);
		}
		{
			let t30 = splat(4294967295u32);
			let t31: R<1> = R([vceqq_u32(x4[0], t30[0])]);
			let t32 = splat(4294967294u32);
			let t33: R<1> = R([vceqq_u32(x4[0], t32[0])]);
			let t34: R<1> = R([vorrq_u32(t31[0], t33[0])]);
			let t35: R<1> = R([vshrq_n_u32::<31>(t34[0])]);
			t24 = R([vbslq_u32(t26[0], t35[0], t24[0])]);
		}
		let t36: R<1> = R([vtstq_u32(t24[0], t24[0])]);
		res = R([vbslq_u32(live[0], t36[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

