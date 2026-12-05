//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `ic_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2cab3e7538638aa3(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<2> {
	let [mut x2, mut x3, mut x4, mut x6, mut x7, mut x8, mut x11, mut x15] = [Z1; 8];
	let [mut x5, mut x9, mut x10, mut x12, mut x13, mut x14, mut x16, mut x17] = [Z2; 8];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(0u64);
	x2 = lda_u32(t0, live);
	let t1 = x0 + splat64(4u64);
	x3 = lda_u32(t1, live);
	let t2 = x0 + splat64(12u64);
	x4 = lda_u32(t2, live);
	let t3 = x0 + splat64(24u64);
	x5 = lda_u64(t3, live);
	let t4 = Z1;
	let t5: R<1> = R([vceqq_u32(x2[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
	{
		res = R(core::array::from_fn(|r| vbslq_u32(t6[0], x5[r], res[r])));
		live = R([vbicq_u32(live[0], t6[0])]);
	}
	if any(&live) {
		let t7 = splat(1u32);
		let t8: R<1> = R([vceqq_u32(x2[0], t7[0])]);
		let t9: R<1> = R([vandq_u32(live[0], t8[0])]);
		if any(&t9) {
			let t10: R<2>;
			let t11 = bits(&t9);
			if t11.count_ones() <= 2 {
				let t12 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
				let mut t13 = [0u32; 16];
				let mut t14 = t11;
				while t14 != 0 {
					let j = t14.trailing_zeros() as usize;
					t14 &= t14 - 1;
					let t15 = i9f64ced9b7cb9384(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8);
					let t16: u64 = t15 as usize as u64;
					t13[j] = t16 as u32;
					t13[8 + j] = (t16 >> 32) as u32;
				}
				t10 = core::mem::transmute::<[u32; 16], R<2>>(t13);
			} else {
				t10 = iebac7ddb61a85bb8(l, lid0, t9, x0);
			}
			let t17: R<1> = R([x1[0]]);
			let t18: R<1> = R([x3[0]]);
			let t19 = cat_w(t17, Z1) * cat_w(t18, Z1);
			let t20: R<2>;
			let t21 = bits(&t9);
			if t21.count_ones() <= 2 {
				let t22 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
				let mut t23 = [0u32; 16];
				let mut t24 = t21;
				while t24 != 0 {
					let j = t24.trailing_zeros() as usize;
					t24 &= t24 - 1;
					let t25 = i889334a4d0167dda(l, lid0, splat(u32::MAX), t22[j]);
					let t26: u64 = t25;
					t23[j] = t26 as u32;
					t23[8 + j] = (t26 >> 32) as u32;
				}
				t20 = core::mem::transmute::<[u32; 16], R<2>>(t23);
			} else {
				t20 = i5ea57dfc800e1234(l, lid0, t9, x3);
			}
			let t27: R<2>;
			let t28 = bits(&t9);
			if t28.count_ones() <= 2 {
				let t29 = core::mem::transmute::<R<2>, [u32; 16]>(t10);
				let t30 = core::mem::transmute::<R<2>, [u32; 16]>(t19);
				let t31 = core::mem::transmute::<R<2>, [u32; 16]>(t20);
				let mut t32 = [0u32; 16];
				let mut t33 = t28;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					let t34 = i8c3f977d400ef2df(l, lid0, splat(u32::MAX), ((t29[8 + j] as u64) << 32 | t29[j] as u64) as usize as *const u8, (t30[8 + j] as u64) << 32 | t30[j] as u64, (t31[8 + j] as u64) << 32 | t31[j] as u64);
					let t35: u64 = t34;
					t32[j] = t35 as u32;
					t32[8 + j] = (t35 >> 32) as u32;
				}
				t27 = core::mem::transmute::<[u32; 16], R<2>>(t32);
			} else {
				t27 = i800022d4b7c7e079(l, lid0, t9, t10, t19, t20);
			}
			let t36 = x5 + t27;
			res = R(core::array::from_fn(|r| vbslq_u32(t9[0], t36[r], res[r])));
			live = R([vbicq_u32(live[0], t9[0])]);
		}
		if any(&live) {
			let t37 = splat(2u32);
			let t38: R<1> = R([vceqq_u32(x2[0], t37[0])]);
			let t39: R<1> = R([vandq_u32(live[0], t38[0])]);
			if any(&t39) {
				x6 = t4;
				let t40 = x0 + splat64(16u64);
				x7 = lda_u32(t40, t39);
				let mut t41 = t39;
				loop {
					let t42: R<1> = R([vsubq_u32(x7[0], x6[0])]);
					let t43: R<1> = R([vcgtq_u32(t42[0], t7[0])]);
					t41 = R([vandq_u32(t41[0], t43[0])]);
					if !any(&t41) { break; }
					let t44: R<1> = R([vaddq_u32(x6[0], x7[0])]);
					x8 = R([vshlq_u32(t44[0], vdupq_n_s32(-1))]);
					let t45: R<1>;
					let t46 = bits(&t41);
					if t46.count_ones() <= 2 {
						let t47 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
						let t48 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
						let mut t49 = [0u32; 8];
						let mut t50 = t46;
						while t50 != 0 {
							let j = t50.trailing_zeros() as usize;
							t50 &= t50 - 1;
							let t51 = i17b04bd68410dd2f(l, lid0, splat(u32::MAX), ((t47[8 + j] as u64) << 32 | t47[j] as u64) as usize as *const u8, t48[j]);
							t49[j] = t51;
						}
						t45 = core::mem::transmute::<[u32; 8], R<1>>(t49);
					} else {
						t45 = i8975444dc3212fe9(l, lid0, t41, x0, x8);
					}
					let t52: R<1> = R([vcleq_u32(t45[0], x1[0])]);
					let t53: R<1> = R([vandq_u32(t41[0], t52[0])]);
					{
						x6 = R([vbslq_u32(t53[0], x8[0], x6[0])]);
					}
					let t54: R<1> = R([vbicq_u32(t41[0], t52[0])]);
					{
						x7 = R([vbslq_u32(t54[0], x8[0], x7[0])]);
					}
				}
				let t55: R<2>;
				let t56 = bits(&t39);
				if t56.count_ones() <= 2 {
					let t57 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
					let mut t58 = [0u32; 16];
					let mut t59 = t56;
					while t59 != 0 {
						let j = t59.trailing_zeros() as usize;
						t59 &= t59 - 1;
						let t60 = i9f64ced9b7cb9384(l, lid0, splat(u32::MAX), ((t57[8 + j] as u64) << 32 | t57[j] as u64) as usize as *const u8);
						let t61: u64 = t60 as usize as u64;
						t58[j] = t61 as u32;
						t58[8 + j] = (t61 >> 32) as u32;
					}
					t55 = core::mem::transmute::<[u32; 16], R<2>>(t58);
				} else {
					t55 = iebac7ddb61a85bb8(l, lid0, t39, x0);
				}
				let t62: R<1> = R([x6[0]]);
				let t63: R<1> = R([x3[0]]);
				let t64 = cat_w(t62, Z1) * cat_w(t63, Z1);
				let t65: R<2>;
				let t66 = bits(&t39);
				if t66.count_ones() <= 2 {
					let t67 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
					let mut t68 = [0u32; 16];
					let mut t69 = t66;
					while t69 != 0 {
						let j = t69.trailing_zeros() as usize;
						t69 &= t69 - 1;
						let t70 = i889334a4d0167dda(l, lid0, splat(u32::MAX), t67[j]);
						let t71: u64 = t70;
						t68[j] = t71 as u32;
						t68[8 + j] = (t71 >> 32) as u32;
					}
					t65 = core::mem::transmute::<[u32; 16], R<2>>(t68);
				} else {
					t65 = i5ea57dfc800e1234(l, lid0, t39, x3);
				}
				let t72: R<2>;
				let t73 = bits(&t39);
				if t73.count_ones() <= 2 {
					let t74 = core::mem::transmute::<R<2>, [u32; 16]>(t55);
					let t75 = core::mem::transmute::<R<2>, [u32; 16]>(t64);
					let t76 = core::mem::transmute::<R<2>, [u32; 16]>(t65);
					let mut t77 = [0u32; 16];
					let mut t78 = t73;
					while t78 != 0 {
						let j = t78.trailing_zeros() as usize;
						t78 &= t78 - 1;
						let t79 = i8c3f977d400ef2df(l, lid0, splat(u32::MAX), ((t74[8 + j] as u64) << 32 | t74[j] as u64) as usize as *const u8, (t75[8 + j] as u64) << 32 | t75[j] as u64, (t76[8 + j] as u64) << 32 | t76[j] as u64);
						let t80: u64 = t79;
						t77[j] = t80 as u32;
						t77[8 + j] = (t80 >> 32) as u32;
					}
					t72 = core::mem::transmute::<[u32; 16], R<2>>(t77);
				} else {
					t72 = i800022d4b7c7e079(l, lid0, t39, t55, t64, t65);
				}
				let t81 = x5 + t72;
				res = R(core::array::from_fn(|r| vbslq_u32(t39[0], t81[r], res[r])));
				live = R([vbicq_u32(live[0], t39[0])]);
			}
			if any(&live) {
				let t82 = splat(3u32);
				let t83: R<1> = R([vceqq_u32(x2[0], t82[0])]);
				let t84: R<1> = R([vandq_u32(live[0], t83[0])]);
				if any(&t84) {
					let t85: R<1> = R([vceqq_u32(x3[0], t4[0])]);
					let mut t86 = Z2;
					let t87: R<1> = R([vandq_u32(t84[0], t85[0])]);
					let t88: R<1> = R([vbicq_u32(t84[0], t85[0])]);
					{
						let t89 = splat64(0u64);
						t86 = R(core::array::from_fn(|r| vbslq_u32(t87[0], t89[r], t86[r])));
					}
					if any(&t88) {
						let t90: R<2>;
						let t91 = bits(&t88);
						if t91.count_ones() <= 2 {
							let t92 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
							let mut t93 = [0u32; 16];
							let mut t94 = t91;
							while t94 != 0 {
								let j = t94.trailing_zeros() as usize;
								t94 &= t94 - 1;
								let t95 = i9f64ced9b7cb9384(l, lid0, splat(u32::MAX), ((t92[8 + j] as u64) << 32 | t92[j] as u64) as usize as *const u8);
								let t96: u64 = t95 as usize as u64;
								t93[j] = t96 as u32;
								t93[8 + j] = (t96 >> 32) as u32;
							}
							t90 = core::mem::transmute::<[u32; 16], R<2>>(t93);
						} else {
							t90 = iebac7ddb61a85bb8(l, lid0, t88, x0);
						}
						let t97: R<1> = R([x1[0]]);
						let t98: R<1> = R([x3[0]]);
						let t99 = cat_w(t97, Z1) * cat_w(t98, Z1);
						let t100: R<2>;
						let t101 = bits(&t88);
						if t101.count_ones() <= 2 {
							let t102 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
							let mut t103 = [0u32; 16];
							let mut t104 = t101;
							while t104 != 0 {
								let j = t104.trailing_zeros() as usize;
								t104 &= t104 - 1;
								let t105 = i889334a4d0167dda(l, lid0, splat(u32::MAX), t102[j]);
								let t106: u64 = t105;
								t103[j] = t106 as u32;
								t103[8 + j] = (t106 >> 32) as u32;
							}
							t100 = core::mem::transmute::<[u32; 16], R<2>>(t103);
						} else {
							t100 = i5ea57dfc800e1234(l, lid0, t88, x3);
						}
						let t107: R<2>;
						let t108 = bits(&t88);
						if t108.count_ones() <= 2 {
							let t109 = core::mem::transmute::<R<2>, [u32; 16]>(t90);
							let t110 = core::mem::transmute::<R<2>, [u32; 16]>(t99);
							let t111 = core::mem::transmute::<R<2>, [u32; 16]>(t100);
							let mut t112 = [0u32; 16];
							let mut t113 = t108;
							while t113 != 0 {
								let j = t113.trailing_zeros() as usize;
								t113 &= t113 - 1;
								let t114 = i8c3f977d400ef2df(l, lid0, splat(u32::MAX), ((t109[8 + j] as u64) << 32 | t109[j] as u64) as usize as *const u8, (t110[8 + j] as u64) << 32 | t110[j] as u64, (t111[8 + j] as u64) << 32 | t111[j] as u64);
								let t115: u64 = t114;
								t112[j] = t115 as u32;
								t112[8 + j] = (t115 >> 32) as u32;
							}
							t107 = core::mem::transmute::<[u32; 16], R<2>>(t112);
						} else {
							t107 = i800022d4b7c7e079(l, lid0, t88, t90, t99, t100);
						}
						t86 = R(core::array::from_fn(|r| vbslq_u32(t88[0], t107[r], t86[r])));
					}
					x9 = t86;
					let t116 = x0 + splat64(32u64);
					let t117 = lda_u64(t116, t84);
					let t118: R<2>;
					let t119 = bits(&t84);
					if t119.count_ones() <= 2 {
						let t120 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
						let t121 = core::mem::transmute::<R<2>, [u32; 16]>(t117);
						let mut t122 = [0u32; 16];
						let mut t123 = t119;
						while t123 != 0 {
							let j = t123.trailing_zeros() as usize;
							t123 &= t123 - 1;
							let t124 = ib8e16e74bc527b71(l, lid0, splat(u32::MAX), t120[j], ((t121[8 + j] as u64) << 32 | t121[j] as u64) as i64);
							let t125: u64 = t124 as u64;
							t122[j] = t125 as u32;
							t122[8 + j] = (t125 >> 32) as u32;
						}
						t118 = core::mem::transmute::<[u32; 16], R<2>>(t122);
					} else {
						t118 = ic6522407b9f492f1(l, lid0, t84, x1, t117);
					}
					let t126 = x5 + t118;
					let t127 = x0 + splat64(40u64);
					let t128 = lda_u64(t127, t84);
					let t129 = t126 + t128;
					let t130 = t129 + x9;
					res = R(core::array::from_fn(|r| vbslq_u32(t84[0], t130[r], res[r])));
					live = R([vbicq_u32(live[0], t84[0])]);
				}
				if any(&live) {
					let t131 = splat(4u32);
					let t132: R<1> = R([vceqq_u32(x2[0], t131[0])]);
					let t133: R<1> = R([vandq_u32(live[0], t132[0])]);
					if any(&t133) {
						let t134: R<2>;
						let t135 = bits(&t133);
						if t135.count_ones() <= 2 {
							let t136 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
							let mut t137 = [0u32; 16];
							let mut t138 = t135;
							while t138 != 0 {
								let j = t138.trailing_zeros() as usize;
								t138 &= t138 - 1;
								let t139 = ibe3b12774145c74b(l, lid0, splat(u32::MAX), ((t136[8 + j] as u64) << 32 | t136[j] as u64) as usize as *const u8);
								let t140: u64 = t139 as usize as u64;
								t137[j] = t140 as u32;
								t137[8 + j] = (t140 >> 32) as u32;
							}
							t134 = core::mem::transmute::<[u32; 16], R<2>>(t137);
						} else {
							t134 = ibb3056cac68f2731(l, lid0, t133, x0);
						}
						x10 = t134;
						let t141 = addrs_w(x10, t133);
						x11 = R([vshlq_u32(x1[0], vnegq_s32(vdupq_n_s32((7u32 & 31) as i32)))]);
						let t142 = x0 + splat64(16u64);
						let t143 = lda_u32(t142, t133);
						let t144: R<2>;
						let t145 = bits(&t133);
						if t145.count_ones() <= 2 {
							let t146 = core::mem::transmute::<R<1>, [u32; 8]>(t143);
							let t147 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
							let mut t148 = [0u32; 16];
							let mut t149 = t145;
							while t149 != 0 {
								let j = t149.trailing_zeros() as usize;
								t149 &= t149 - 1;
								let t150 = i0923fb02808295b1(l, lid0, splat(u32::MAX), (t146[j] as usize).wrapping_mul(1) as u64, t147[j]);
								let t151: u64 = t150;
								t148[j] = t151 as u32;
								t148[8 + j] = (t151 >> 32) as u32;
							}
							t144 = core::mem::transmute::<[u32; 16], R<2>>(t148);
						} else {
							let t152 = cat_w(lo(t143), Z1);
							t144 = if6dd6dcdac8c3b8a(l, lid0, t133, t152, x3);
						}
						x12 = t144 * splat64(64u64);
						let t153: R<1> = R([x11[0]]);
						let t154: R<1> = R([x3[0]]);
						let t155 = cat_w(t153, Z1) * cat_w(t154, Z1);
						let t156: R<2>;
						let t157 = bits(&t133);
						if t157.count_ones() <= 2 {
							let t158 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
							let mut t159 = [0u32; 16];
							let mut t160 = t157;
							while t160 != 0 {
								let j = t160.trailing_zeros() as usize;
								t160 &= t160 - 1;
								let t161 = i889334a4d0167dda(l, lid0, splat(u32::MAX), t158[j]);
								let t162: u64 = t161;
								t159[j] = t162 as u32;
								t159[8 + j] = (t162 >> 32) as u32;
							}
							t156 = core::mem::transmute::<[u32; 16], R<2>>(t159);
						} else {
							t156 = i5ea57dfc800e1234(l, lid0, t133, x3);
						}
						let t163: R<2>;
						let t164 = bits(&t133);
						if t164.count_ones() <= 2 {
							let t165 = core::mem::transmute::<R<2>, [u32; 16]>(x10);
							let t166 = core::mem::transmute::<R<2>, [u32; 16]>(t155);
							let t167 = core::mem::transmute::<R<2>, [u32; 16]>(t156);
							let mut t168 = [0u32; 16];
							let mut t169 = t164;
							while t169 != 0 {
								let j = t169.trailing_zeros() as usize;
								t169 &= t169 - 1;
								let t170 = i8c3f977d400ef2df(l, lid0, splat(u32::MAX), ((t165[8 + j] as u64) << 32 | t165[j] as u64) as usize as *const u8, (t166[8 + j] as u64) << 32 | t166[j] as u64, (t167[8 + j] as u64) << 32 | t167[j] as u64);
								let t171: u64 = t170;
								t168[j] = t171 as u32;
								t168[8 + j] = (t171 >> 32) as u32;
							}
							t163 = core::mem::transmute::<[u32; 16], R<2>>(t168);
						} else {
							t163 = i800022d4b7c7e079(l, lid0, t133, x10, t155, t156);
						}
						x13 = t163;
						let t172: R<1> = R([x11[0]]);
						let t173: R<1> = R([x4[0]]);
						let t174 = cat_w(t172, Z1) * cat_w(t173, Z1);
						let t175 = x12 + t174;
						let t176: R<2>;
						let t177 = bits(&t133);
						if t177.count_ones() <= 2 {
							let t178 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
							let mut t179 = [0u32; 16];
							let mut t180 = t177;
							while t180 != 0 {
								let j = t180.trailing_zeros() as usize;
								t180 &= t180 - 1;
								let t181 = i889334a4d0167dda(l, lid0, splat(u32::MAX), t178[j]);
								let t182: u64 = t181;
								t179[j] = t182 as u32;
								t179[8 + j] = (t182 >> 32) as u32;
							}
							t176 = core::mem::transmute::<[u32; 16], R<2>>(t179);
						} else {
							t176 = i5ea57dfc800e1234(l, lid0, t133, x4);
						}
						let t183: R<2>;
						let t184 = bits(&t133);
						if t184.count_ones() <= 2 {
							let t185 = core::mem::transmute::<R<2>, [u32; 16]>(x10);
							let t186 = core::mem::transmute::<R<2>, [u32; 16]>(t175);
							let t187 = core::mem::transmute::<R<2>, [u32; 16]>(t176);
							let mut t188 = [0u32; 16];
							let mut t189 = t184;
							while t189 != 0 {
								let j = t189.trailing_zeros() as usize;
								t189 &= t189 - 1;
								let t190 = i8c3f977d400ef2df(l, lid0, splat(u32::MAX), ((t185[8 + j] as u64) << 32 | t185[j] as u64) as usize as *const u8, (t186[8 + j] as u64) << 32 | t186[j] as u64, (t187[8 + j] as u64) << 32 | t187[j] as u64);
								let t191: u64 = t190;
								t188[j] = t191 as u32;
								t188[8 + j] = (t191 >> 32) as u32;
							}
							t183 = core::mem::transmute::<[u32; 16], R<2>>(t188);
						} else {
							t183 = i800022d4b7c7e079(l, lid0, t133, x10, t175, t176);
						}
						x14 = t183;
						let t192 = splat(127u32);
						x15 = R([vandq_u32(x14[0], t192[0])]);
						let t193: R<2>;
						let t194 = bits(&t133);
						if t194.count_ones() <= 2 {
							let t195 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
							let mut t196 = [0u32; 16];
							let mut t197 = t194;
							while t197 != 0 {
								let j = t197.trailing_zeros() as usize;
								t197 &= t197 - 1;
								let t198 = i9f64ced9b7cb9384(l, lid0, splat(u32::MAX), ((t195[8 + j] as u64) << 32 | t195[j] as u64) as usize as *const u8);
								let t199: u64 = t198 as usize as u64;
								t196[j] = t199 as u32;
								t196[8 + j] = (t199 >> 32) as u32;
							}
							t193 = core::mem::transmute::<[u32; 16], R<2>>(t196);
						} else {
							t193 = iebac7ddb61a85bb8(l, lid0, t133, x0);
						}
						let t200 = shr64(x14, 7u64 as u32);
						let t201: R<1> = R([vandq_u32(x1[0], t192[0])]);
						let t202: R<1> = R([t201[0]]);
						let t203: R<1> = R([x15[0]]);
						let t204 = cat_w(t202, Z1) * cat_w(t203, Z1);
						let t205 = t200 + t204;
						let t206: R<2>;
						let t207 = bits(&t133);
						if t207.count_ones() <= 2 {
							let t208 = core::mem::transmute::<R<1>, [u32; 8]>(x15);
							let mut t209 = [0u32; 16];
							let mut t210 = t207;
							while t210 != 0 {
								let j = t210.trailing_zeros() as usize;
								t210 &= t210 - 1;
								let t211 = i889334a4d0167dda(l, lid0, splat(u32::MAX), t208[j]);
								let t212: u64 = t211;
								t209[j] = t212 as u32;
								t209[8 + j] = (t212 >> 32) as u32;
							}
							t206 = core::mem::transmute::<[u32; 16], R<2>>(t209);
						} else {
							t206 = i5ea57dfc800e1234(l, lid0, t133, x15);
						}
						let t213: R<2>;
						let t214 = bits(&t133);
						if t214.count_ones() <= 2 {
							let t215 = core::mem::transmute::<R<2>, [u32; 16]>(t193);
							let t216 = core::mem::transmute::<R<2>, [u32; 16]>(t205);
							let t217 = core::mem::transmute::<R<2>, [u32; 16]>(t206);
							let mut t218 = [0u32; 16];
							let mut t219 = t214;
							while t219 != 0 {
								let j = t219.trailing_zeros() as usize;
								t219 &= t219 - 1;
								let t220 = i8c3f977d400ef2df(l, lid0, splat(u32::MAX), ((t215[8 + j] as u64) << 32 | t215[j] as u64) as usize as *const u8, (t216[8 + j] as u64) << 32 | t216[j] as u64, (t217[8 + j] as u64) << 32 | t217[j] as u64);
								let t221: u64 = t220;
								t218[j] = t221 as u32;
								t218[8 + j] = (t221 >> 32) as u32;
							}
							t213 = core::mem::transmute::<[u32; 16], R<2>>(t218);
						} else {
							t213 = i800022d4b7c7e079(l, lid0, t133, t193, t205, t206);
						}
						x16 = t213;
						let t222 = x5 + x13;
						let t223 = t222 + x16;
						res = R(core::array::from_fn(|r| vbslq_u32(t133[0], t223[r], res[r])));
						live = R([vbicq_u32(live[0], t133[0])]);
					}
					if any(&live) {
						let t224: R<2>;
						let t225 = bits(&live);
						if t225.count_ones() <= 2 {
							let t226 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
							let mut t227 = [0u32; 16];
							let mut t228 = t225;
							while t228 != 0 {
								let j = t228.trailing_zeros() as usize;
								t228 &= t228 - 1;
								let t229 = i9f64ced9b7cb9384(l, lid0, splat(u32::MAX), ((t226[8 + j] as u64) << 32 | t226[j] as u64) as usize as *const u8);
								let t230: u64 = t229 as usize as u64;
								t227[j] = t230 as u32;
								t227[8 + j] = (t230 >> 32) as u32;
							}
							t224 = core::mem::transmute::<[u32; 16], R<2>>(t227);
						} else {
							t224 = iebac7ddb61a85bb8(l, lid0, live, x0);
						}
						let t231: R<1> = R([x1[0]]);
						let t232: R<1> = R([x4[0]]);
						let t233 = cat_w(t231, Z1) * cat_w(t232, Z1);
						let t234: R<2>;
						let t235 = bits(&live);
						if t235.count_ones() <= 2 {
							let t236 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
							let mut t237 = [0u32; 16];
							let mut t238 = t235;
							while t238 != 0 {
								let j = t238.trailing_zeros() as usize;
								t238 &= t238 - 1;
								let t239 = i889334a4d0167dda(l, lid0, splat(u32::MAX), t236[j]);
								let t240: u64 = t239;
								t237[j] = t240 as u32;
								t237[8 + j] = (t240 >> 32) as u32;
							}
							t234 = core::mem::transmute::<[u32; 16], R<2>>(t237);
						} else {
							t234 = i5ea57dfc800e1234(l, lid0, live, x4);
						}
						let t241: R<2>;
						let t242 = bits(&live);
						if t242.count_ones() <= 2 {
							let t243 = core::mem::transmute::<R<2>, [u32; 16]>(t224);
							let t244 = core::mem::transmute::<R<2>, [u32; 16]>(t233);
							let t245 = core::mem::transmute::<R<2>, [u32; 16]>(t234);
							let mut t246 = [0u32; 16];
							let mut t247 = t242;
							while t247 != 0 {
								let j = t247.trailing_zeros() as usize;
								t247 &= t247 - 1;
								let t248 = i8c3f977d400ef2df(l, lid0, splat(u32::MAX), ((t243[8 + j] as u64) << 32 | t243[j] as u64) as usize as *const u8, (t244[8 + j] as u64) << 32 | t244[j] as u64, (t245[8 + j] as u64) << 32 | t245[j] as u64);
								let t249: u64 = t248;
								t246[j] = t249 as u32;
								t246[8 + j] = (t249 >> 32) as u32;
							}
							t241 = core::mem::transmute::<[u32; 16], R<2>>(t246);
						} else {
							t241 = i800022d4b7c7e079(l, lid0, live, t224, t233, t234);
						}
						x17 = t241;
						let t250: R<2>;
						let t251 = bits(&live);
						if t251.count_ones() <= 2 {
							let t252 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
							let mut t253 = [0u32; 16];
							let mut t254 = t251;
							while t254 != 0 {
								let j = t254.trailing_zeros() as usize;
								t254 &= t254 - 1;
								let t255 = ibe3b12774145c74b(l, lid0, splat(u32::MAX), ((t252[8 + j] as u64) << 32 | t252[j] as u64) as usize as *const u8);
								let t256: u64 = t255 as usize as u64;
								t253[j] = t256 as u32;
								t253[8 + j] = (t256 >> 32) as u32;
							}
							t250 = core::mem::transmute::<[u32; 16], R<2>>(t253);
						} else {
							t250 = ibb3056cac68f2731(l, lid0, live, x0);
						}
						let t257: R<1> = R([x3[0]]);
						let t258 = x17 * cat_w(t257, Z1);
						let t259: R<2>;
						let t260 = bits(&live);
						if t260.count_ones() <= 2 {
							let t261 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
							let mut t262 = [0u32; 16];
							let mut t263 = t260;
							while t263 != 0 {
								let j = t263.trailing_zeros() as usize;
								t263 &= t263 - 1;
								let t264 = i889334a4d0167dda(l, lid0, splat(u32::MAX), t261[j]);
								let t265: u64 = t264;
								t262[j] = t265 as u32;
								t262[8 + j] = (t265 >> 32) as u32;
							}
							t259 = core::mem::transmute::<[u32; 16], R<2>>(t262);
						} else {
							t259 = i5ea57dfc800e1234(l, lid0, live, x3);
						}
						let t266: R<2>;
						let t267 = bits(&live);
						if t267.count_ones() <= 2 {
							let t268 = core::mem::transmute::<R<2>, [u32; 16]>(t250);
							let t269 = core::mem::transmute::<R<2>, [u32; 16]>(t258);
							let t270 = core::mem::transmute::<R<2>, [u32; 16]>(t259);
							let mut t271 = [0u32; 16];
							let mut t272 = t267;
							while t272 != 0 {
								let j = t272.trailing_zeros() as usize;
								t272 &= t272 - 1;
								let t273 = i8c3f977d400ef2df(l, lid0, splat(u32::MAX), ((t268[8 + j] as u64) << 32 | t268[j] as u64) as usize as *const u8, (t269[8 + j] as u64) << 32 | t269[j] as u64, (t270[8 + j] as u64) << 32 | t270[j] as u64);
								let t274: u64 = t273;
								t271[j] = t274 as u32;
								t271[8 + j] = (t274 >> 32) as u32;
							}
							t266 = core::mem::transmute::<[u32; 16], R<2>>(t271);
						} else {
							t266 = i800022d4b7c7e079(l, lid0, live, t250, t258, t259);
						}
						let t275 = x5 + t266;
						res = R(core::array::from_fn(|r| vbslq_u32(live[0], t275[r], res[r])));
						live = R([vbicq_u32(live[0], live[0])]);
					}
				}
			}
		}
	}
	res
}

/// `delta_runs_end`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2d39d3493fc836ce(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u64) -> u64 {
	let mut x3: u64 = 0;
	let mut x4: u32 = 0;
	let mut x5: u64 = 0;
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	if !any(&live) { return res; }
	x3 = i6d83eb77cf3ec40b(l, lid0, live, 1032u64);
	x4 = 0u32;
	loop {
		if !(x4 < x1) { break; }
		let t0: u32;
		if (((((x0.wrapping_add((((376u32).wrapping_add(x4)) as u64) as usize) as *const u8).read_unaligned()) as u32)) == (1u32)) {
			t0 = 8u32;
		} else {
			t0 = 4u32;
		}
		x3 = i6d83eb77cf3ec40b(l, lid0, live, x3.wrapping_add((t0 as u64).wrapping_mul(x2)));
		let t1 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t2 = i6d83eb77cf3ec40b(l, lid0, live, x3.wrapping_add(4u64.wrapping_mul(x2)));
	x3 = i6d83eb77cf3ec40b(l, lid0, live, t2.wrapping_add(4u64.wrapping_mul(x2)));
	x5 = i146fdf561b41165f(l, lid0, live, x2);
	let t3 = i6d83eb77cf3ec40b(l, lid0, live, x3.wrapping_add(4u64.wrapping_mul(x5)));
	x3 = i6d83eb77cf3ec40b(l, lid0, live, t3.wrapping_add(4u64.wrapping_mul(x5)));
	x6 = 0u32;
	loop {
		if !(x6 < x1) { break; }
		let t4 = i67207689baed5b99(l, lid0, live, x0, x6);
		if t4 {
			let t5 = i6d83eb77cf3ec40b(l, lid0, live, x3.wrapping_add(4u64.wrapping_mul(x5)));
			x3 = i6d83eb77cf3ec40b(l, lid0, live, t5.wrapping_add(4u64.wrapping_mul(x2)));
		}
		let t6 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = x3;
	return res;
}

/// `sk_reading`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2d7cbaa65459ba1f(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3: &mut [R<2>; 3]) -> R<1> {
	let mut x4 = [[0u8; 24]; 8];
	let mut x10: u32 = 0;
	let mut x12: u32 = 0;
	let mut x18: u64 = 0;
	let mut x21: u64 = 0;
	let mut x24: u64 = 0;
	let mut x28: u64 = 0;
	let [mut x5, mut x9, mut x11] = [Z1; 3];
	let [mut x6, mut x7, mut x8, mut x13, mut x14, mut x15, mut x16, mut x17, mut x19, mut x20, mut x22, mut x23, mut x25, mut x26, mut x27, mut x29, mut x30] = [Z2; 17];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(0u32);
	let t1 = words1(t0);
	stj_u64(live, x0, |j| ((x4.as_mut_ptr() as *const u8) as *mut u8).add(t1[j] as usize * 24));
	let t2 = words1(t0);
	stj_u32(live, x1, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t2[j] as usize * 24));
	let t3 = words1(t0);
	stj_u32(live, x2, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(12u64 as usize) as *mut u8).add(t3[j] as usize * 24));
	let t4 = splat(if 1i32 != 0 { 1 } else { 0 });
	let t5 = words1(t0);
	stj_u8(live, t4, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t5[j] as usize * 24));
	let t6 = ic6e841ff9eba1675(l, lid0, live, x4.as_mut_ptr() as *const u8, 0u32);
	let t7 = splat(1u32);
	let t8: R<1> = R([vcneq_u32(t6[0], t7[0])]);
	let t9: R<1> = R([vandq_u32(live[0], t8[0])]);
	{
		let t10 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t9[0], t10[0], res[0])]);
		live = R([vbicq_u32(live[0], t9[0])]);
	}
	if any(&live) {
		x5 = ic6e841ff9eba1675(l, lid0, live, x4.as_mut_ptr() as *const u8, 0u32);
		let t11: R<2>;
		let t12 = bits(&live);
		if t12.count_ones() <= 2 {
			let mut t13 = [0u32; 16];
			let mut t14 = t12;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
				let t16 = i5ad7abb50c6bcaf2(l, lid0, t15);
				let t17: u64 = t16;
				t13[j] = t17 as u32;
				t13[8 + j] = (t17 >> 32) as u32;
			}
			t11 = core::mem::transmute::<[u32; 16], R<2>>(t13);
		} else {
			t11 = i1420ba1b9add0390(l, lid0, live, x4.as_mut_ptr() as *const u8, 0u32);
		}
		x6 = t11;
		let t18 = splat64(0u64);
		x7 = t18;
		x8 = t18;
		let t19 = Z1;
		x9 = t19;
		x10 = 0u32;
		loop {
			if !(x10 < 256u32) { break; }
			x11 = ic6e841ff9eba1675(l, lid0, live, x4.as_mut_ptr() as *const u8, 0u32);
			let t20: R<2>;
			let t21 = bits(&live);
			if t21.count_ones() <= 2 {
				let t22 = core::mem::transmute::<R<1>, [u32; 8]>(x11);
				let mut t23 = [0u32; 16];
				let mut t24 = t21;
				while t24 != 0 {
					let j = t24.trailing_zeros() as usize;
					t24 &= t24 - 1;
					let t25 = i488fb76ad6429a6c(l, lid0, splat(u32::MAX), t22[j]);
					let t26: u64 = t25;
					t23[j] = t26 as u32;
					t23[8 + j] = (t26 >> 32) as u32;
				}
				t20 = core::mem::transmute::<[u32; 16], R<2>>(t23);
			} else {
				t20 = i1ba7e7d4a9126123(l, lid0, live, x11);
			}
			x7 = x7 + t20;
			let t27: R<1> = R([vceqq_u32(x11[0], t19[0])]);
			let mut t28 = Z1;
			let t29: R<1> = R([vandq_u32(live[0], t27[0])]);
			let t30: R<1> = R([vbicq_u32(live[0], t27[0])]);
			{
				t28 = R([vbslq_u32(t29[0], t7[0], t28[0])]);
			}
			{
				t28 = R([vbslq_u32(t30[0], t19[0], t28[0])]);
			}
			x9 = R([vaddq_u32(x9[0], t28[0])]);
			let t31 = x10;
			x10 = x10.wrapping_add(1u32);
		}
		x12 = 0u32;
		loop {
			if !(x12 < 256u32) { break; }
			let t32: R<2>;
			let t33 = bits(&live);
			if t33.count_ones() <= 2 {
				let mut t34 = [0u32; 16];
				let mut t35 = t33;
				while t35 != 0 {
					let j = t35.trailing_zeros() as usize;
					t35 &= t35 - 1;
					let t36: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
					let t37 = i5ad7abb50c6bcaf2(l, lid0, t36);
					let t38: u64 = t37;
					t34[j] = t38 as u32;
					t34[8 + j] = (t38 >> 32) as u32;
				}
				t32 = core::mem::transmute::<[u32; 16], R<2>>(t34);
			} else {
				t32 = i1420ba1b9add0390(l, lid0, live, x4.as_mut_ptr() as *const u8, 0u32);
			}
			let t39: R<2>;
			let t40 = bits(&live);
			if t40.count_ones() <= 2 {
				let t41 = core::mem::transmute::<R<2>, [u32; 16]>(t32);
				let mut t42 = [0u32; 16];
				let mut t43 = t40;
				while t43 != 0 {
					let j = t43.trailing_zeros() as usize;
					t43 &= t43 - 1;
					let t44 = icb1710e31fa870c1(l, lid0, splat(u32::MAX), (t41[8 + j] as u64) << 32 | t41[j] as u64);
					let t45: u64 = t44 as u64;
					t42[j] = t45 as u32;
					t42[8 + j] = (t45 >> 32) as u32;
				}
				t39 = core::mem::transmute::<[u32; 16], R<2>>(t42);
			} else {
				t39 = icf9216f333892545(l, lid0, live, t32);
			}
			let t46: R<1> = R([t39[0]]);
			x13 = sx64(t46);
			let t47 = lt64s(x13, splat64(0i64 as u64));
			let mut t48 = Z2;
			let t49: R<1> = R([vandq_u32(live[0], t47[0])]);
			let t50: R<1> = R([vbicq_u32(live[0], t47[0])]);
			{
				let t51 = splat64(0u64) - x13;
				t48 = R(core::array::from_fn(|r| vbslq_u32(t49[0], t51[r], t48[r])));
			}
			{
				t48 = R(core::array::from_fn(|r| vbslq_u32(t50[0], x13[r], t48[r])));
			}
			x14 = t48;
			let t52 = x14 * x14;
			let t53: R<2>;
			let t54 = bits(&live);
			if t54.count_ones() <= 2 {
				let t55 = core::mem::transmute::<R<2>, [u32; 16]>(x8);
				let t56 = core::mem::transmute::<R<2>, [u32; 16]>(t52);
				let mut t57 = [0u32; 16];
				let mut t58 = t54;
				while t58 != 0 {
					let j = t58.trailing_zeros() as usize;
					t58 &= t58 - 1;
					let t59 = ic48619a771d6bc6f(l, lid0, splat(u32::MAX), (t55[8 + j] as u64) << 32 | t55[j] as u64, (t56[8 + j] as u64) << 32 | t56[j] as u64);
					let t60: u64 = t59;
					t57[j] = t60 as u32;
					t57[8 + j] = (t60 >> 32) as u32;
				}
				t53 = core::mem::transmute::<[u32; 16], R<2>>(t57);
			} else {
				t53 = ifb0ed58d024ed8fa(l, lid0, live, x8, t52);
			}
			x8 = t53;
			let t61 = x12;
			x12 = x12.wrapping_add(1u32);
		}
		let t62: R<2>;
		let t63 = bits(&live);
		if t63.count_ones() <= 2 {
			let mut t64 = [0u32; 16];
			let mut t65 = t63;
			while t65 != 0 {
				let j = t65.trailing_zeros() as usize;
				t65 &= t65 - 1;
				let t66: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
				let t67 = i5ad7abb50c6bcaf2(l, lid0, t66);
				let t68: u64 = t67;
				t64[j] = t68 as u32;
				t64[8 + j] = (t68 >> 32) as u32;
			}
			t62 = core::mem::transmute::<[u32; 16], R<2>>(t64);
		} else {
			t62 = i1420ba1b9add0390(l, lid0, live, x4.as_mut_ptr() as *const u8, 0u32);
		}
		x15 = t62;
		x16 = t18;
		x17 = t18;
		let t69 = ix_on(live, t0);
		let t70 = ld_u8((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t69, 24);
		let t71: R<1> = R([vceqzq_u32(t70[0])]);
		let t72: R<1> = R([vandq_u32(live[0], t71[0])]);
		{
			let t73 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t72[0], t73[0], res[0])]);
			live = R([vbicq_u32(live[0], t72[0])]);
		}
		if any(&live) {
			let t74: R<1> = R([vceqq_u32(x5[0], t19[0])]);
			let t75: R<1> = R([vandq_u32(live[0], t74[0])]);
			if any(&t75) {
				let t76 = lt64(splat64(64u64), x15);
				let t77: R<1> = R([vandq_u32(t75[0], t76[0])]);
				{
					let t78 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = R([vbslq_u32(t77[0], t78[0], res[0])]);
					live = R([vbicq_u32(live[0], t77[0])]);
				}
				let t79: R<1> = R([vandq_u32(t75[0], live[0])]);
				if any(&t79) {
					x18 = 0u64;
					let mut t80 = t79;
					loop {
						let t81 = lt64(splat64(x18), x15);
						let t82: R<1> = R([vandq_u32(t80[0], t81[0])]);
						let mut t83: R<1> = t81;
						if any(&t82) {
							let t84 = ix_on(t82, t0);
							let t85 = ld_u8((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t84, 24);
							let t86: R<1> = R([vtstq_u32(t85[0], t85[0])]);
							t83 = R([vbslq_u32(t82[0], t86[0], t83[0])]);
						}
						t80 = R([vandq_u32(t80[0], t83[0])]);
						if !any(&t80) { break; }
						let t87: R<2>;
						let t88 = bits(&t80);
						if t88.count_ones() <= 2 {
							let mut t89 = [0u32; 16];
							let mut t90 = t88;
							while t90 != 0 {
								let j = t90.trailing_zeros() as usize;
								t90 &= t90 - 1;
								let t91: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
								let t92 = i5ad7abb50c6bcaf2(l, lid0, t91);
								let t93: u64 = t92;
								t89[j] = t93 as u32;
								t89[8 + j] = (t93 >> 32) as u32;
							}
							t87 = core::mem::transmute::<[u32; 16], R<2>>(t89);
						} else {
							t87 = i1420ba1b9add0390(l, lid0, t80, x4.as_mut_ptr() as *const u8, 0u32);
						}
						let t94: R<2>;
						let t95 = bits(&t80);
						if t95.count_ones() <= 2 {
							let mut t96 = [0u32; 16];
							let mut t97 = t95;
							while t97 != 0 {
								let j = t97.trailing_zeros() as usize;
								t97 &= t97 - 1;
								let t98: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
								let t99 = i5ad7abb50c6bcaf2(l, lid0, t98);
								let t100: u64 = t99;
								t96[j] = t100 as u32;
								t96[8 + j] = (t100 >> 32) as u32;
							}
							t94 = core::mem::transmute::<[u32; 16], R<2>>(t96);
						} else {
							t94 = i1420ba1b9add0390(l, lid0, t80, x4.as_mut_ptr() as *const u8, 0u32);
						}
						x19 = t94;
						let t101 = lt64s(splat64(0i64 as u64), x19);
						let mut t102 = Z1;
						let t103: R<1> = R([vandq_u32(t80[0], t101[0])]);
						let t104: R<1> = R([vbicq_u32(t80[0], t101[0])]);
						{
							t102 = R([vbslq_u32(t103[0], t7[0], t102[0])]);
						}
						{
							t102 = R([vbslq_u32(t104[0], t19[0], t102[0])]);
						}
						let t105: R<1> = R([t102[0]]);
						let t106 = x16 + cat_w(t105, Z1);
						x16 = R(core::array::from_fn(|r| vbslq_u32(t80[0], t106[r], x16[r])));
						let t107 = x19 * x19;
						let t108 = x17 + t107;
						x17 = R(core::array::from_fn(|r| vbslq_u32(t80[0], t108[r], x17[r])));
						let t109: R<1> = R([vandq_u32(t80[0], live[0])]);
						let t110 = x18;
						x18 = x18.wrapping_add(1u64);
					}
				}
			}
			let t111: R<1> = R([vbicq_u32(live[0], t74[0])]);
			if any(&t111) {
				let t112: R<1> = R([vceqq_u32(x5[0], t7[0])]);
				let t113: R<1> = R([vandq_u32(t111[0], t112[0])]);
				if any(&t113) {
					let t114: R<2>;
					let t115 = bits(&t113);
					if t115.count_ones() <= 2 {
						let mut t116 = [0u32; 16];
						let mut t117 = t115;
						while t117 != 0 {
							let j = t117.trailing_zeros() as usize;
							t117 &= t117 - 1;
							let t118: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
							let t119 = i5ad7abb50c6bcaf2(l, lid0, t118);
							let t120: u64 = t119;
							t116[j] = t120 as u32;
							t116[8 + j] = (t120 >> 32) as u32;
						}
						t114 = core::mem::transmute::<[u32; 16], R<2>>(t116);
					} else {
						t114 = i1420ba1b9add0390(l, lid0, t113, x4.as_mut_ptr() as *const u8, 0u32);
					}
					x20 = t18;
					x21 = 0u64;
					let mut t121 = t113;
					loop {
						let t122 = lt64(splat64(x21), x15);
						let t123: R<1> = R([vandq_u32(t121[0], t122[0])]);
						let mut t124: R<1> = t122;
						if any(&t123) {
							let t125 = ix_on(t123, t0);
							let t126 = ld_u8((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t125, 24);
							let t127: R<1> = R([vtstq_u32(t126[0], t126[0])]);
							t124 = R([vbslq_u32(t123[0], t127[0], t124[0])]);
						}
						t121 = R([vandq_u32(t121[0], t124[0])]);
						if !any(&t121) { break; }
						let t128: R<2>;
						let t129 = bits(&t121);
						if t129.count_ones() <= 2 {
							let mut t130 = [0u32; 16];
							let mut t131 = t129;
							while t131 != 0 {
								let j = t131.trailing_zeros() as usize;
								t131 &= t131 - 1;
								let t132: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
								let t133 = i5ad7abb50c6bcaf2(l, lid0, t132);
								let t134: u64 = t133;
								t130[j] = t134 as u32;
								t130[8 + j] = (t134 >> 32) as u32;
							}
							t128 = core::mem::transmute::<[u32; 16], R<2>>(t130);
						} else {
							t128 = i1420ba1b9add0390(l, lid0, t121, x4.as_mut_ptr() as *const u8, 0u32);
						}
						x22 = t128;
						x20 = x20 + x22;
						let t135 = eq64(x22, splat64(0u64));
						let t136: R<1> = R([vandq_u32(vdupq_n_u32(if x21 > 0u64 { u32::MAX } else { 0 }), t135[0])]);
						let t137 = ge64(x20, splat64(4096u64));
						let t138: R<1> = R([vorrq_u32(t136[0], t137[0])]);
						let t139: R<1> = R([vandq_u32(t121[0], t138[0])]);
						{
							let t140 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							res = R([vbslq_u32(t139[0], t140[0], res[0])]);
							live = R([vbicq_u32(live[0], t139[0])]);
						}
						let t141: R<1> = R([vandq_u32(t121[0], live[0])]);
						if any(&t141) {
							let t142: R<2>;
							let t143 = bits(&t141);
							if t143.count_ones() <= 2 {
								let mut t144 = [0u32; 16];
								let mut t145 = t143;
								while t145 != 0 {
									let j = t145.trailing_zeros() as usize;
									t145 &= t145 - 1;
									let t146: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
									let t147 = i5ad7abb50c6bcaf2(l, lid0, t146);
									let t148: u64 = t147;
									t144[j] = t148 as u32;
									t144[8 + j] = (t148 >> 32) as u32;
								}
								t142 = core::mem::transmute::<[u32; 16], R<2>>(t144);
							} else {
								t142 = i1420ba1b9add0390(l, lid0, t141, x4.as_mut_ptr() as *const u8, 0u32);
							}
							x23 = t142;
							let t149 = x23 * x23;
							let t150 = x17 + t149;
							x17 = R(core::array::from_fn(|r| vbslq_u32(t141[0], t150[r], x17[r])));
						}
						let t151: R<1> = R([vandq_u32(t121[0], live[0])]);
						let t152 = x21;
						x21 = x21.wrapping_add(1u64);
						t121 = R([vandq_u32(t121[0], live[0])]);
					}
					let t153: R<1> = R([vandq_u32(t113[0], live[0])]);
					if any(&t153) {
						x16 = R(core::array::from_fn(|r| vbslq_u32(t153[0], x15[r], x16[r])));
					}
				}
				let t154: R<1> = R([vbicq_u32(t111[0], t112[0])]);
				if any(&t154) {
					let t155 = splat(2u32);
					let t156: R<1> = R([vceqq_u32(x5[0], t155[0])]);
					let t157: R<1> = R([vandq_u32(t154[0], t156[0])]);
					if any(&t157) {
						x24 = 0u64;
						let mut t158 = t157;
						loop {
							let t159 = lt64(splat64(x24), x15);
							let t160: R<1> = R([vandq_u32(t158[0], t159[0])]);
							let mut t161: R<1> = t159;
							if any(&t160) {
								let t162 = ix_on(t160, t0);
								let t163 = ld_u8((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t162, 24);
								let t164: R<1> = R([vtstq_u32(t163[0], t163[0])]);
								t161 = R([vbslq_u32(t160[0], t164[0], t161[0])]);
							}
							t158 = R([vandq_u32(t158[0], t161[0])]);
							if !any(&t158) { break; }
							let t165: R<2>;
							let t166 = bits(&t158);
							if t166.count_ones() <= 2 {
								let mut t167 = [0u32; 16];
								let mut t168 = t166;
								while t168 != 0 {
									let j = t168.trailing_zeros() as usize;
									t168 &= t168 - 1;
									let t169: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
									let t170 = i5ad7abb50c6bcaf2(l, lid0, t169);
									let t171: u64 = t170;
									t167[j] = t171 as u32;
									t167[8 + j] = (t171 >> 32) as u32;
								}
								t165 = core::mem::transmute::<[u32; 16], R<2>>(t167);
							} else {
								t165 = i1420ba1b9add0390(l, lid0, t158, x4.as_mut_ptr() as *const u8, 0u32);
							}
							x25 = t165;
							let t172: R<2>;
							let t173 = bits(&t158);
							if t173.count_ones() <= 2 {
								let mut t174 = [0u32; 16];
								let mut t175 = t173;
								while t175 != 0 {
									let j = t175.trailing_zeros() as usize;
									t175 &= t175 - 1;
									let t176: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
									let t177 = i5ad7abb50c6bcaf2(l, lid0, t176);
									let t178: u64 = t177;
									t174[j] = t178 as u32;
									t174[8 + j] = (t178 >> 32) as u32;
								}
								t172 = core::mem::transmute::<[u32; 16], R<2>>(t174);
							} else {
								t172 = i1420ba1b9add0390(l, lid0, t158, x4.as_mut_ptr() as *const u8, 0u32);
							}
							x26 = t172;
							let t179 = ge64(x25, splat64(4294967296u64));
							let t180: R<1> = R([vandq_u32(t158[0], t179[0])]);
							{
								let t181 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								res = R([vbslq_u32(t180[0], t181[0], res[0])]);
								live = R([vbicq_u32(live[0], t180[0])]);
							}
							let t182: R<1> = R([vandq_u32(t158[0], live[0])]);
							if any(&t182) {
								let t183 = lt64(splat64(0u64), x26);
								let t184: R<1> = R([vandq_u32(t182[0], t183[0])]);
								{
									let t185 = x16 + splat64(1u64);
									let t186 = x16;
									x16 = R(core::array::from_fn(|r| vbslq_u32(t184[0], t185[r], x16[r])));
									let t187 = x26 * x26;
									let t188 = x17 + t187;
									x17 = R(core::array::from_fn(|r| vbslq_u32(t184[0], t188[r], x17[r])));
								}
							}
							let t189: R<1> = R([vandq_u32(t158[0], live[0])]);
							let t190 = x24;
							x24 = x24.wrapping_add(1u64);
							t158 = R([vandq_u32(t158[0], live[0])]);
						}
						let t191: R<1> = R([vandq_u32(t157[0], live[0])]);
						if any(&t191) {
							let t192 = lt64(splat64(1024u64), x15);
							let t193: R<1> = R([vandq_u32(t191[0], t192[0])]);
							{
								let t194 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								res = R([vbslq_u32(t193[0], t194[0], res[0])]);
								live = R([vbicq_u32(live[0], t193[0])]);
							}
						}
					}
					let t195: R<1> = R([vbicq_u32(t154[0], t156[0])]);
					if any(&t195) {
						let t196 = splat(3u32);
						let t197: R<1> = R([vceqq_u32(x5[0], t196[0])]);
						let t198: R<1> = R([vandq_u32(t195[0], t197[0])]);
						if any(&t198) {
							x27 = t18;
							x28 = 0u64;
							let mut t199 = t198;
							loop {
								let t200 = lt64(splat64(x28), x15);
								let t201: R<1> = R([vandq_u32(t199[0], t200[0])]);
								let mut t202: R<1> = t200;
								if any(&t201) {
									let t203 = ix_on(t201, t0);
									let t204 = ld_u8((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t203, 24);
									let t205: R<1> = R([vtstq_u32(t204[0], t204[0])]);
									t202 = R([vbslq_u32(t201[0], t205[0], t202[0])]);
								}
								t199 = R([vandq_u32(t199[0], t202[0])]);
								if !any(&t199) { break; }
								let t206: R<2>;
								let t207 = bits(&t199);
								if t207.count_ones() <= 2 {
									let mut t208 = [0u32; 16];
									let mut t209 = t207;
									while t209 != 0 {
										let j = t209.trailing_zeros() as usize;
										t209 &= t209 - 1;
										let t210: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
										let t211 = i5ad7abb50c6bcaf2(l, lid0, t210);
										let t212: u64 = t211;
										t208[j] = t212 as u32;
										t208[8 + j] = (t212 >> 32) as u32;
									}
									t206 = core::mem::transmute::<[u32; 16], R<2>>(t208);
								} else {
									t206 = i1420ba1b9add0390(l, lid0, t199, x4.as_mut_ptr() as *const u8, 0u32);
								}
								x29 = t206;
								x27 = x27 + x29;
								let t213 = eq64(x29, splat64(0u64));
								let t214: R<1> = R([vandq_u32(vdupq_n_u32(if x28 > 0u64 { u32::MAX } else { 0 }), t213[0])]);
								let t215 = ge64(x27, splat64(256u64.wrapping_mul(32u64)));
								let t216: R<1> = R([vorrq_u32(t214[0], t215[0])]);
								let t217: R<1> = R([vandq_u32(t199[0], t216[0])]);
								{
									let t218 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
									res = R([vbslq_u32(t217[0], t218[0], res[0])]);
									live = R([vbicq_u32(live[0], t217[0])]);
								}
								let t219: R<1> = R([vandq_u32(t199[0], live[0])]);
								if any(&t219) {
									let t220: R<2>;
									let t221 = bits(&t219);
									if t221.count_ones() <= 2 {
										let mut t222 = [0u32; 16];
										let mut t223 = t221;
										while t223 != 0 {
											let j = t223.trailing_zeros() as usize;
											t223 &= t223 - 1;
											let t224: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
											let t225 = i5ad7abb50c6bcaf2(l, lid0, t224);
											let t226: u64 = t225;
											t222[j] = t226 as u32;
											t222[8 + j] = (t226 >> 32) as u32;
										}
										t220 = core::mem::transmute::<[u32; 16], R<2>>(t222);
									} else {
										t220 = i1420ba1b9add0390(l, lid0, t219, x4.as_mut_ptr() as *const u8, 0u32);
									}
								}
								let t227: R<1> = R([vandq_u32(t199[0], live[0])]);
								let t228 = x28;
								x28 = x28.wrapping_add(1u64);
								t199 = R([vandq_u32(t199[0], live[0])]);
							}
							let t229: R<1> = R([vandq_u32(t198[0], live[0])]);
							if any(&t229) {
								let t230: R<2>;
								let t231 = bits(&t229);
								if t231.count_ones() <= 2 {
									let t232 = core::mem::transmute::<R<2>, [u32; 16]>(x7);
									let t233 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
									let t234 = core::mem::transmute::<R<2>, [u32; 16]>(x6);
									let mut t235 = [0u32; 16];
									let mut t236 = t231;
									while t236 != 0 {
										let j = t236.trailing_zeros() as usize;
										t236 &= t236 - 1;
										let t237 = i13b420b068968acb(l, lid0, splat(u32::MAX), (t232[8 + j] as u64) << 32 | t232[j] as u64, t233[j], (t234[8 + j] as u64) << 32 | t234[j] as u64);
										let t238: u64 = t237;
										t235[j] = t238 as u32;
										t235[8 + j] = (t238 >> 32) as u32;
									}
									t230 = core::mem::transmute::<[u32; 16], R<2>>(t235);
								} else {
									t230 = i9bbaa6425ba6f401(l, lid0, t229, x7, x9, x6);
								}
								x16 = R(core::array::from_fn(|r| vbslq_u32(t229[0], t230[r], x16[r])));
								let t239: R<2>;
								let t240 = bits(&t229);
								if t240.count_ones() <= 2 {
									let t241 = core::mem::transmute::<R<2>, [u32; 16]>(x6);
									let t242 = core::mem::transmute::<R<2>, [u32; 16]>(x6);
									let mut t243 = [0u32; 16];
									let mut t244 = t240;
									while t244 != 0 {
										let j = t244.trailing_zeros() as usize;
										t244 &= t244 - 1;
										let t245 = i656208bb0ca58c3e(l, lid0, splat(u32::MAX), (t241[8 + j] as u64) << 32 | t241[j] as u64, (t242[8 + j] as u64) << 32 | t242[j] as u64);
										let t246: u64 = t245;
										t243[j] = t246 as u32;
										t243[8 + j] = (t246 >> 32) as u32;
									}
									t239 = core::mem::transmute::<[u32; 16], R<2>>(t243);
								} else {
									t239 = i10d091c8a05d7d02(l, lid0, t229, x6, x6);
								}
								x30 = t239;
								let t247 = lt64(x8, x6);
								let mut t248 = Z2;
								let t249: R<1> = R([vandq_u32(t229[0], t247[0])]);
								let t250: R<1> = R([vbicq_u32(t229[0], t247[0])]);
								{
									t248 = R(core::array::from_fn(|r| vbslq_u32(t249[0], x6[r], t248[r])));
								}
								{
									let t251 = lt64(x30, x8);
									let mut t252 = Z2;
									let t253: R<1> = R([vandq_u32(t250[0], t251[0])]);
									let t254: R<1> = R([vbicq_u32(t250[0], t251[0])]);
									{
										t252 = R(core::array::from_fn(|r| vbslq_u32(t253[0], x30[r], t252[r])));
									}
									{
										t252 = R(core::array::from_fn(|r| vbslq_u32(t254[0], x8[r], t252[r])));
									}
									t248 = R(core::array::from_fn(|r| vbslq_u32(t250[0], t252[r], t248[r])));
								}
								x17 = R(core::array::from_fn(|r| vbslq_u32(t229[0], t248[r], x17[r])));
							}
						}
						let t255: R<1> = R([vbicq_u32(t195[0], t197[0])]);
						{
							let t256 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							res = R([vbslq_u32(t255[0], t256[0], res[0])]);
							live = R([vbicq_u32(live[0], t255[0])]);
						}
					}
				}
			}
			if any(&live) {
				let t257 = ix_on(live, t0);
				let t258 = ld_u8((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t257, 24);
				let t259: R<1> = R([vceqzq_u32(t258[0])]);
				let t260: R<1> = R([vbicq_u32(live[0], t259[0])]);
				let mut t261: R<1> = t259;
				if any(&t260) {
					let t262 = ix_on(t260, t0);
					let t263 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t262, 24);
					let t264: R<1> = R([vcneq_u32(t263[0], x2[0])]);
					t261 = R([vbslq_u32(t260[0], t264[0], t261[0])]);
				}
				let t265: R<1> = R([vandq_u32(live[0], t261[0])]);
				{
					let t266 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = R([vbslq_u32(t265[0], t266[0], res[0])]);
					live = R([vbicq_u32(live[0], t265[0])]);
				}
				if any(&live) {
					(*x3)[0] = R(core::array::from_fn(|r| vbslq_u32(live[0], x6[r], (*x3)[0][r])));
					(*x3)[1] = R(core::array::from_fn(|r| vbslq_u32(live[0], x16[r], (*x3)[1][r])));
					(*x3)[2] = R(core::array::from_fn(|r| vbslq_u32(live[0], x17[r], (*x3)[2][r])));
					let t267 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
					res = R([vbslq_u32(live[0], t267[0], res[0])]);
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

/// `merge_seal_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2de518733628896a(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z1;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z1;
		let t2: R<1> = R([vcneq_u32(t0[0], t1[0])]);
		let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
		{
			live = R([vbicq_u32(live[0], t3[0])]);
		}
		if any(&live) {
			if (((x3 as *const u32).read_unaligned()) == (0u32)) {
				let t4 = bits(&live);
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					i07c9c1b771c1a842(l, lid0, arg0);
				}
			}
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t7: R<1>;
					let t8 = bits(&live);
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = core::mem::transmute::<[u32; 8], R<1>>(t9);
					t6 = R([vmvnq_u32(t7[0])]);
				}
				x10 = t6;
				let t12: R<1> = R([vandq_u32(x10[0], live[0])]);
				if any(&t12) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t13 = Z1;
				let t14: R<1> = R([vandq_u32(live[0], x10[0])]);
				let t15: R<1> = R([vbicq_u32(live[0], x10[0])]);
				if any(&t14) {
					let t16: R<1>;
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
							let t24 = if35e1a0d8dddc37a(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = if35e1a0d8dddc37a(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = R([vbslq_u32(t14[0], t16[0], t13[0])]);
				}
				{
					t13 = R([vbslq_u32(t15[0], t1[0], t13[0])]);
				}
				let t30 = bits(&live);
				let t31 = core::mem::transmute::<R<1>, [u32; 8]>(t13);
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

/// `consolidate_encwords_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2dedd807cbd4514d(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_0: *const u8 = core::ptr::null();
	let mut x9_60: u32 = 0;
	let mut x9_100: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i25387e31e9d877d6(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
	let t5 = ice8caa1ae42aa2e5(l, lid0, live, t3, t0.as_ptr(), t4);
	x9_0 = (t5.as_ptr() as *const *const u8).read_unaligned();
	x9_60 = (t5.as_ptr().wrapping_add(60) as *const u32).read_unaligned();
	x9_100 = (t5.as_ptr().wrapping_add(100) as *const u32).read_unaligned();
	let t6 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t7: u32;
	if t6 {
		t7 = 0u32;
	} else {
		let t8: u32;
		if ((x9_100) != (0u32)) {
			t8 = (x9_0.wrapping_add((x9_60.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
		} else {
			t8 = 0u32;
		}
		t7 = t8;
	}
	res = t7;
	return res;
}

/// `consolidate_ranks_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2e0d299148c046fb(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = ifbbe90139f8bcd0b(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t14, 48);
		let t16 = ia88c326129157283(l, lid0, live, t12, t15);
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = i437c2f88c596cfdc(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = ix_on(live, t13);
		let t21 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t20, 64);
		let t22 = t21 + splat64(20u64);
		let t23 = lda_u32(t22, live);
		let t24: R<1> = R([vcltq_u32(t0[0], t23[0])]);
		let t25: R<1> = R([vandq_u32(live[0], t24[0])]);
		if any(&t25) {
			i13167410a28b6e93(l, lid0, t25, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, t19.as_ptr() as *const u8, 0u32, x13, x10);
		}
		let t26 = iafa774092d0910a3(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t27: R<1> = R([vcltq_u32(t0[0], t26[0])]);
		let t28: R<1> = R([vandq_u32(live[0], t27[0])]);
		if any(&t28) {
			let t29 = ix_on(t28, t13);
			let t30 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t29, 64);
			let t31 = ix_on(t28, t13);
			let t32 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t31, 64);
			let t33 = i86bfd904adce98a5(l, lid0, t28, t16.as_ptr() as *const u8, 0u32);
			let t34: R<1>;
			let t35 = bits(&t28);
			if t35.count_ones() <= 2 {
				let mut t36 = [0u32; 8];
				let mut t37 = t35;
				while t37 != 0 {
					let j = t37.trailing_zeros() as usize;
					t37 &= t37 - 1;
					let t38: *const u8 = ((t16.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
					let t39 = i31094903b6b44f74(l, lid0, splat(u32::MAX), t38);
					t36[j] = t39;
				}
				t34 = core::mem::transmute::<[u32; 8], R<1>>(t36);
			} else {
				t34 = iafa774092d0910a3(l, lid0, t28, t16.as_ptr() as *const u8, 0u32);
			}
			let t40: R<1>;
			let t41 = bits(&t28);
			if t41.count_ones() <= 2 {
				let t42 = core::mem::transmute::<R<1>, [u32; 8]>(t34);
				let mut t43 = [0u32; 8];
				let mut t44 = t41;
				while t44 != 0 {
					let j = t44.trailing_zeros() as usize;
					t44 &= t44 - 1;
					let t45: *const u8 = ((t33.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16));
					let t46 = i722995c195125eb2(l, lid0, t45, t42[j], x10.wrapping_add(j as u32));
					t43[j] = t46;
				}
				t40 = core::mem::transmute::<[u32; 8], R<1>>(t43);
			} else {
				t40 = ibaf11408bb982f28(l, lid0, t28, t33.as_ptr() as *const u8, 0u32, t34, x10);
			}
			let t47 = splat(4u32);
			let t48: R<1> = R([vmulq_u32(t47[0], t40[0])]);
			let t49: R<1> = R([vaddq_u32(t32[0], t48[0])]);
			let t50: R<1> = R([t49[0]]);
			let t51 = t30 + cat_w(t50, Z1);
			sta_u32(t51, t28, t0);
		}
		let t52 = i0dde794b64ee3e35(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t53 = ix_on(live, t13);
		let t54 = ld_u32((t52.as_ptr() as *const u8) as *const u8, t53, 216);
		let t55 = i0dde794b64ee3e35(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t56 = ix_on(live, t13);
		let t57 = ld_u32((t55.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t56, 216);
		let t58: R<1> = R([vaddq_u32(t54[0], t57[0])]);
		let t59 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t60: R<1> = R([vmulq_u32(t58[0], t59[0])]);
		let t61: R<1> = R([vcltq_u32(t0[0], t60[0])]);
		let t62: R<1> = R([vandq_u32(live[0], t61[0])]);
		if any(&t62) {
			let t63 = ix_on(t62, t13);
			let t64 = ld_u64((t19.as_ptr() as *const u8) as *const u8, t63, 104);
			let t65 = ix_on(t62, t13);
			let t66 = ld_u32((t19.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t65, 104);
			let t67 = id5ea74a56baa53b1(l, lid0, t62, t11.as_ptr() as *const u8, 0u32, x13);
			let t68 = idbc23eb20085591f(l, lid0, t62, t19.as_ptr() as *const u8, 0u32, t67.as_ptr() as *const u8, 0u32, x13);
			let t69 = i0dde794b64ee3e35(l, lid0, t62, t11.as_ptr() as *const u8, 0u32);
			let t70 = ix_on(t62, t13);
			let t71 = ld_u32((t69.as_ptr() as *const u8) as *const u8, t70, 216);
			let t72 = i0dde794b64ee3e35(l, lid0, t62, t11.as_ptr() as *const u8, 0u32);
			let t73 = ix_on(t62, t13);
			let t74 = ld_u32((t72.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t73, 216);
			let t75: R<1> = R([vaddq_u32(t71[0], t74[0])]);
			let t76: R<1>;
			let t77 = bits(&t62);
			if t77.count_ones() <= 2 {
				let mut t78 = [0u32; 8];
				let mut t79 = t77;
				while t79 != 0 {
					let j = t79.trailing_zeros() as usize;
					t79 &= t79 - 1;
					let t80: *const u8 = ((t16.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
					let t81 = ibb398414e703c345(l, lid0, splat(u32::MAX), t80);
					t78[j] = t81;
				}
				t76 = core::mem::transmute::<[u32; 8], R<1>>(t78);
			} else {
				t76 = iea67eccbc5506dda(l, lid0, t62, t16.as_ptr() as *const u8, 0u32);
			}
			let t82: R<1> = R([vmulq_u32(t75[0], t76[0])]);
			let t83 = ic8095228b0cf4e38(l, lid0, t62, t68.as_ptr() as *const u8, 0u32, t82, x10);
			let t84 = splat(4u32);
			let t85: R<1> = R([vmulq_u32(t84[0], t83[0])]);
			let t86: R<1> = R([vaddq_u32(t66[0], t85[0])]);
			let t87: R<1> = R([t86[0]]);
			let t88 = t64 + cat_w(t87, Z1);
			sta_u32(t88, t62, t0);
		}
	}
}

/// `k0_text`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2e36442fbb214c05(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = id7ff4ee21ded30b0(l, lid0, live, x0, x1);
	res = cat_w(lo(t0), Z1);
	return res;
}

/// `room_add`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2e84f57bfd1057f1(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: &mut [R<1>; 9]) {
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [Z1; 2];
	let mut live = k;
	if !any(&live) { return; }
	x3 = i44128ef393e709a1(l, lid0, live, x0, x1);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vceqq_u32(x3[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		x4 = 0u32;
		let t3 = splat(24u32);
		let t4: R<1> = R([vaddq_u32(x3[0], t3[0])]);
		let t5 = ix_on(live, t4);
		x5 = ld_u32(x0 as *const u8, t5, 1);
		let mut t6 = live;
		loop {
			let t7 = splat(x4);
			let t8: R<1> = R([vcltq_u32(t7[0], x5[0])]);
			let t9 = splat(if x4 < 9u32 { u32::MAX } else { 0 });
			let t10: R<1> = R([vandq_u32(t8[0], t9[0])]);
			t6 = R([vandq_u32(t6[0], t10[0])]);
			if !any(&t6) { break; }
			let t11 = x4 as usize;
			let t12 = splat(32u32);
			let t13: R<1> = R([vaddq_u32(x3[0], t12[0])]);
			let t14 = splat(4u32.wrapping_mul(x4));
			let t15: R<1> = R([vaddq_u32(t13[0], t14[0])]);
			let t16 = ix_on(t6, t15);
			let t17 = ld_u32(x0 as *const u8, t16, 1);
			let t18: R<1> = R([vaddq_u32((*x2)[t11][0], t17[0])]);
			(*x2)[t11] = R([vbslq_u32(t6[0], t18[0], (*x2)[t11][0])]);
			let t19: R<1> = R([vandq_u32(t6[0], live[0])]);
			let t20 = x4;
			x4 = x4.wrapping_add(1u32);
		}
	}
}

/// `ic_len`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2e9b44fd035b876b(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(8u64);
	res = lda_u32(t0, live);
	return res;
}

/// `probe_bound`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2ea6c39812691e26(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<1> {
	let mut x3: u32 = 0;
	let mut x17: u32 = 0;
	let mut x21: u32 = 0;
	let mut x24: u32 = 0;
	let mut x28: u32 = 0;
	let mut x30: u32 = 0;
	let [mut x1, mut x2, mut x4, mut x5, mut x7, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x18, mut x20, mut x25, mut x27, mut x23_0, mut x23_4] = [Z1; 19];
	let [mut x6, mut x8, mut x19, mut x22, mut x26, mut x29] = [Z2; 6];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = Z1;
	x1 = t0;
	let t1 = iota(x0i);
	let t2 = ix_on(live, t1);
	x2 = ld_u32(x0b.wrapping_add(140u64 as usize) as *const u8, t2, 200);
	let mut t3 = live;
	loop {
		let t4 = splat(4294967295u32);
		let t5: R<1> = R([vcneq_u32(x2[0], t4[0])]);
		t3 = R([vandq_u32(t3[0], t5[0])]);
		if !any(&t3) { break; }
		let mut t6 = Z1;
		let t7 = ix_on(t3, t1);
		let t8 = ld_u64(x0b as *const u8, t7, 200);
		let t9 = i6822bfd85dc4834e(l, lid0, t3, t8, x2);
		x4 = x2;
		let t10 = iota(0u32);
		let t11 = ix_on(t3, t10);
		let t12 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t11, 80);
		let t13 = ix_on(t3, t10);
		let t14 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t13, 80);
		x5 = R([vsubq_u32(t12[0], t14[0])]);
		let t15 = ix_on(t3, t10);
		let t16 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t15, 80);
		x2 = R([vbslq_u32(t3[0], t16[0], x2[0])]);
		let t17 = core::mem::transmute::<R<1>, [u32; 8]>(t3);
		for j in 0..8 { if t17[j] != 0 { core::ptr::copy(((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), (x0b.wrapping_add(16u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 80); } }
		let t18: R<1> = R([vceqq_u32(x5[0], t0[0])]);
		let t19: R<1> = R([vandq_u32(t3[0], t18[0])]);
		if any(&t19) {
			t6 = R([vorrq_u32(t6[0], t19[0])]);
		}
		let t20: R<1> = R([vbicq_u32(vandq_u32(t3[0], live[0]), t6[0])]);
		if any(&t20) {
			let t21 = ix_on(t20, t10);
			let t22 = ld_u8((t9.as_ptr() as *const u8).wrapping_add(64u64 as usize) as *const u8, t21, 80);
			let t23: R<1> = R([vtstq_u32(t22[0], t22[0])]);
			let t24: R<1> = R([vandq_u32(t20[0], t23[0])]);
			if any(&t24) {
				let t25 = ix_on(t24, t1);
				let t26 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t25, 200);
				let t27: R<1> = R([vcneq_u32(t26[0], t0[0])]);
				let mut t28 = Z2;
				let t29: R<1> = R([vandq_u32(t24[0], t27[0])]);
				let t30: R<1> = R([vbicq_u32(t24[0], t27[0])]);
				if any(&t29) {
					let t31 = ix_on(t29, t10);
					let t32 = ld_u64((t9.as_ptr() as *const u8) as *const u8, t31, 80);
					let t33: R<1>;
					let t34 = bits(&t29);
					if t34.count_ones() <= 2 {
						let mut t35 = [0u32; 8];
						let mut t36 = t34;
						while t36 != 0 {
							let j = t36.trailing_zeros() as usize;
							t36 &= t36 - 1;
							let t37 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
							t35[j] = t37;
						}
						t33 = core::mem::transmute::<[u32; 8], R<1>>(t35);
					} else {
						let t38: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
						let t39: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
						let t40 = cat_w(lo(t38), lo(t39));
						let t41 = splat64(x0b as usize as u64) + t40;
						let t42 = cat_w(lo(t41), hi(t41));
						t33 = i046cb95311d890c8(l, lid0, t29, t42, t0);
					}
					let t43 = splat(8u32);
					let t44: R<1> = R([vmulq_u32(t43[0], t33[0])]);
					let t45 = splat(648u32);
					let t46: R<1> = R([vaddq_u32(t45[0], t44[0])]);
					let t47: R<1> = R([t46[0]]);
					let t48 = t32 + cat_w(t47, Z1);
					let t49 = lda_u64(t48, t29);
					t28 = R(core::array::from_fn(|r| vbslq_u32(t29[0], t49[r], t28[r])));
				}
				{
					let t50 = splat64(0u64);
					t28 = R(core::array::from_fn(|r| vbslq_u32(t30[0], t50[r], t28[r])));
				}
				x6 = t28;
				let t51 = eq64(x6, splat64(0u64));
				let t52: R<1> = R([vandq_u32(t24[0], t51[0])]);
				if any(&t52) {
					let t53: R<1> = R([vaddq_u32(x1[0], x5[0])]);
					x1 = R([vbslq_u32(t52[0], t53[0], x1[0])]);
					t6 = R([vorrq_u32(t6[0], t52[0])]);
				}
				let t54: R<1> = R([vbicq_u32(vandq_u32(t24[0], live[0]), t6[0])]);
				if any(&t54) {
					let t55 = ix_on(t54, t10);
					let t56 = ld_u64((t9.as_ptr() as *const u8) as *const u8, t55, 80);
					let t57 = t56 + splat64(632u64);
					x7 = lda_u32(t57, t54);
					let t58: R<2>;
					let t59 = bits(&t54);
					if t59.count_ones() <= 2 {
						let t60 = core::mem::transmute::<R<2>, [u32; 16]>(x6);
						let t61 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
						let mut t62 = [0u32; 16];
						let mut t63 = t59;
						while t63 != 0 {
							let j = t63.trailing_zeros() as usize;
							t63 &= t63 - 1;
							let t64 = i76770aa9d4fe605b(l, lid0, splat(u32::MAX), (t60[8 + j] as u64) << 32 | t60[j] as u64, t61[j]);
							let t65: u64 = t64;
							t62[j] = t65 as u32;
							t62[8 + j] = (t65 >> 32) as u32;
						}
						t58 = core::mem::transmute::<[u32; 16], R<2>>(t62);
					} else {
						t58 = i37f75ddbc29308b4(l, lid0, t54, x6, x7);
					}
					x8 = t58;
					let t66 = ix_on(t54, t10);
					let t67 = ld_u64((t9.as_ptr() as *const u8) as *const u8, t66, 80);
					let t68: R<2>;
					let t69 = bits(&t54);
					if t69.count_ones() <= 2 {
						let mut t70 = [0u32; 16];
						let mut t71 = t69;
						while t71 != 0 {
							let j = t71.trailing_zeros() as usize;
							t71 &= t71 - 1;
							let t72 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
							let t73: u64 = t72 as u64;
							t70[j] = t73 as u32;
							t70[8 + j] = (t73 >> 32) as u32;
						}
						t68 = core::mem::transmute::<[u32; 16], R<2>>(t70);
					} else {
						let t74: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
						let t75: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
						let t76 = cat_w(lo(t74), lo(t75));
						let t77 = splat64(x0b as usize as u64) + t76;
						let t78 = cat_w(lo(t77), hi(t77));
						t68 = ib450a0b110bca58b(l, lid0, t54, t78, 0u32);
					}
					let t79: R<1>;
					let t80 = bits(&t54);
					if t80.count_ones() <= 2 {
						let t81 = core::mem::transmute::<R<2>, [u32; 16]>(t68);
						let t82 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
						let mut t83 = [0u32; 8];
						let mut t84 = t80;
						while t84 != 0 {
							let j = t84.trailing_zeros() as usize;
							t84 &= t84 - 1;
							let t85 = i87318ad3e22927be(l, lid0, splat(u32::MAX), ((t81[8 + j] as u64) << 32 | t81[j] as u64) as i64, t82[j]);
							t83[j] = t85;
						}
						t79 = core::mem::transmute::<[u32; 8], R<1>>(t83);
					} else {
						t79 = i3e5aa0d5c66006d2(l, lid0, t54, t68, x7);
					}
					let t86 = splat(4u32);
					let t87: R<1> = R([vmulq_u32(t86[0], t79[0])]);
					let t88: R<1> = R([t87[0]]);
					let t89 = x6 + cat_w(t88, Z1);
					let t90 = t67 + t89;
					x9 = lda_u32(t90, t54);
					let mut t91 = t54;
					loop {
						let t92: R<1> = R([vcneq_u32(x9[0], t0[0])]);
						t91 = R([vandq_u32(t91[0], t92[0])]);
						if !any(&t91) { break; }
						let t93 = ix_on(t91, t10);
						let t94 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t93, 80);
						let t95: R<1> = R([vaddq_u32(t94[0], x9[0])]);
						let t96 = splat(1u32);
						let t97: R<1> = R([vsubq_u32(t95[0], t96[0])]);
						let t98 = ix_on(t91, t1);
						let t99 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t98, 200);
						let t100: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
						let t101: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
						let t102 = cat_w(lo(t100), lo(t101));
						let t103 = splat64(x0b as usize as u64) + t102;
						let t104 = cat_w(lo(t103), hi(t103));
						let t105 = i086b432f25f1b3e0(l, lid0, t91, t104, t9.as_ptr() as *const u8, 0u32, t97, t99);
						let t106 = splat(0i32 as u32);
						let t107: R<1> = R([vceqq_u32(t105[0], t106[0])]);
						let t108: R<1> = R([vandq_u32(t91[0], t107[0])]);
						let mut t109: R<1> = t107;
						if any(&t108) {
							let t110 = ix_on(t108, t10);
							let t111 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t110, 80);
							let t112: R<1> = R([vaddq_u32(t111[0], x9[0])]);
							let t113: R<1> = R([vsubq_u32(t112[0], t96[0])]);
							let t114: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
							let t115: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
							let t116 = cat_w(lo(t114), lo(t115));
							let t117 = splat64(x0b as usize as u64) + t116;
							let t118 = cat_w(lo(t117), hi(t117));
							let t119 = i5c814ff8e9f4ea49(l, lid0, t108, t118, t9.as_ptr() as *const u8, 0u32, t113);
							let t120: R<1> = R([vmvnq_u32(t119[0])]);
							t109 = R([vbslq_u32(t108[0], t120[0], t109[0])]);
						}
						let t121: R<1> = R([vandq_u32(t91[0], t109[0])]);
						{
							let t122 = x1;
							x1 = R([vsubq_u32(x1[0], t121[0])]);
						}
						let t123: R<1> = R([vandq_u32(t91[0], live[0])]);
						if any(&t123) {
							let t124 = ix_on(t123, t10);
							let t125 = ld_u64((t9.as_ptr() as *const u8) as *const u8, t124, 80);
							let t126: R<1> = R([vsubq_u32(x9[0], t96[0])]);
							let t127: R<1> = R([vmulq_u32(t86[0], t126[0])]);
							let t128: R<1> = R([t127[0]]);
							let t129 = x8 + cat_w(t128, Z1);
							let t130 = t125 + t129;
							let t131 = lda_u32(t130, t123);
							x9 = R([vbslq_u32(t123[0], t131[0], x9[0])]);
						}
					}
					t6 = R([vorrq_u32(t6[0], t54[0])]);
				}
			}
			let t132: R<1> = R([vbicq_u32(vandq_u32(t20[0], live[0]), t6[0])]);
			if any(&t132) {
				let t133 = ix_on(t132, t1);
				let t134 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t133, 200);
				let t135: R<1> = R([vcneq_u32(t134[0], t0[0])]);
				let t136: R<1> = R([vandq_u32(t132[0], t135[0])]);
				let mut t137: R<1> = t135;
				if any(&t136) {
					let t138: R<1>;
					let t139 = bits(&t136);
					if t139.count_ones() <= 2 {
						let t140 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
						let mut t141 = [0u32; 8];
						let mut t142 = t139;
						while t142 != 0 {
							let j = t142.trailing_zeros() as usize;
							t142 &= t142 - 1;
							let t143 = i97abe7a30354f859(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t140[j]);
							t141[j] = if t143 { u32::MAX } else { 0 };
						}
						t138 = core::mem::transmute::<[u32; 8], R<1>>(t141);
					} else {
						t138 = i9b9ba94d3f9c3003(l, lid0, t136, x0b, x0i, x4);
					}
					let t144: R<1> = R([vmvnq_u32(t138[0])]);
					t137 = R([vbslq_u32(t136[0], t144[0], t137[0])]);
				}
				let t145: R<1> = R([vandq_u32(t132[0], t137[0])]);
				if any(&t145) {
					t6 = R([vorrq_u32(t6[0], t145[0])]);
				}
				let t146: R<1> = R([vbicq_u32(vandq_u32(t132[0], live[0]), t6[0])]);
				if any(&t146) {
					let t147 = i2628139c258db149(l, lid0, t146, x0b, x0i, t9.as_ptr() as *const u8, 0u32);
					let t148: R<1> = R([vandq_u32(t146[0], t147[0])]);
					if any(&t148) {
						let t149 = ix_on(t148, t1);
						let t150 = ld_u32(x0b.wrapping_add(164u64 as usize) as *const u8, t149, 200);
						let t151 = ix_on(t148, t1);
						let t152 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t151, 200);
						let t153: R<1> = R([vsubq_u32(t150[0], t152[0])]);
						let t154: R<1> = R([vaddq_u32(x1[0], t153[0])]);
						x1 = R([vbslq_u32(t148[0], t154[0], x1[0])]);
						t6 = R([vorrq_u32(t6[0], t148[0])]);
					}
					let t155: R<1> = R([vbicq_u32(vandq_u32(t146[0], live[0]), t6[0])]);
					if any(&t155) {
						let t156 = ix_on(t155, t1);
						let t157 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t156, 200);
						let t158: R<1> = R([vceqq_u32(t157[0], t0[0])]);
						let t159: R<1> = R([vandq_u32(t155[0], t158[0])]);
						if any(&t159) {
							let t160: R<1> = R([vaddq_u32(x1[0], x5[0])]);
							x1 = R([vbslq_u32(t159[0], t160[0], x1[0])]);
							t6 = R([vorrq_u32(t6[0], t159[0])]);
						}
						let t161: R<1> = R([vbicq_u32(vandq_u32(t155[0], live[0]), t6[0])]);
						if any(&t161) {
							x10 = t0;
							let mut t162 = t161;
							loop {
								let t163 = ix_on(t162, t1);
								let t164 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t163, 200);
								let t165: R<1> = R([vcltq_u32(x10[0], t164[0])]);
								let t166: R<1> = R([vandq_u32(t162[0], t165[0])]);
								let mut t167: R<1> = t165;
								if any(&t166) {
									let t168 = ix_on(t166, t10);
									let t169 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(56u64 as usize) as *const u8, t168, 80);
									let t170: R<1> = R([vcltq_u32(x10[0], t169[0])]);
									t167 = R([vbslq_u32(t166[0], t170[0], t167[0])]);
								}
								let t171: R<1> = R([vandq_u32(t162[0], t167[0])]);
								let mut t172: R<1> = t167;
								if any(&t171) {
									let t173 = ix_on(t171, t10);
									let t174 = ld_u64((t9.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t173, 80);
									let t175: R<1> = R([x10[0]]);
									let t176 = t174 + cat_w(t175, Z1);
									let t177 = lda_u8(t176, t171);
									let t178: R<1>;
									let t179 = bits(&t171);
									if t179.count_ones() <= 2 {
										let t180 = core::mem::transmute::<R<1>, [u32; 8]>(x10);
										let mut t181 = [0u32; 8];
										let mut t182 = t179;
										while t182 != 0 {
											let j = t182.trailing_zeros() as usize;
											t182 &= t182 - 1;
											let t183 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t180[j]);
											t181[j] = t183;
										}
										t178 = core::mem::transmute::<[u32; 8], R<1>>(t181);
									} else {
										let t184: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
										let t185: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
										let t186 = cat_w(lo(t184), lo(t185));
										let t187 = splat64(x0b as usize as u64) + t186;
										let t188 = cat_w(lo(t187), hi(t187));
										t178 = i046cb95311d890c8(l, lid0, t171, t188, x10);
									}
									let t189: R<1> = R([vceqq_u32(t177[0], t178[0])]);
									t172 = R([vbslq_u32(t171[0], t189[0], t172[0])]);
								}
								t162 = R([vandq_u32(t162[0], t172[0])]);
								if !any(&t162) { break; }
								let t190 = x10;
								x10 = R([vsubq_u32(x10[0], t162[0])]);
							}
							let t191 = ix_on(t161, t1);
							let t192 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t191, 200);
							let t193: R<1> = R([vceqq_u32(x10[0], t192[0])]);
							let t194: R<1> = R([vandq_u32(t161[0], t193[0])]);
							if any(&t194) {
								let t195 = ix_on(t194, t10);
								x11 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t195, 80);
								let t196 = ix_on(t194, t10);
								x12 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t196, 80);
								let mut t197 = t194;
								loop {
									let t198: R<1> = R([vcltq_u32(x11[0], x12[0])]);
									t197 = R([vandq_u32(t197[0], t198[0])]);
									if !any(&t197) { break; }
									let t199: R<1> = R([vaddq_u32(x11[0], x12[0])]);
									x13 = R([vshlq_u32(t199[0], vdupq_n_s32(-1))]);
									let t200: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
									let t201: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
									let t202 = cat_w(lo(t200), lo(t201));
									let t203 = splat64(x0b as usize as u64) + t202;
									let t204 = cat_w(lo(t203), hi(t203));
									let t205 = i086b432f25f1b3e0(l, lid0, t197, t204, t9.as_ptr() as *const u8, 0u32, x13, x10);
									let t206 = splat(0i32 as u32);
									let t207: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t205[0]), vreinterpretq_s32_u32(t206[0]))]);
									let t208: R<1> = R([vandq_u32(t197[0], t207[0])]);
									{
										let t209 = splat(1u32);
										let t210: R<1> = R([vaddq_u32(x13[0], t209[0])]);
										x11 = R([vbslq_u32(t208[0], t210[0], x11[0])]);
									}
									let t211: R<1> = R([vbicq_u32(t197[0], t207[0])]);
									{
										x12 = R([vbslq_u32(t211[0], x13[0], x12[0])]);
									}
								}
								x14 = x11;
								let t212 = ix_on(t194, t10);
								x12 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t212, 80);
								let mut t213 = t194;
								loop {
									let t214: R<1> = R([vcltq_u32(x11[0], x12[0])]);
									t213 = R([vandq_u32(t213[0], t214[0])]);
									if !any(&t213) { break; }
									let t215: R<1> = R([vaddq_u32(x11[0], x12[0])]);
									x15 = R([vshlq_u32(t215[0], vdupq_n_s32(-1))]);
									let t216: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
									let t217: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
									let t218 = cat_w(lo(t216), lo(t217));
									let t219 = splat64(x0b as usize as u64) + t218;
									let t220 = cat_w(lo(t219), hi(t219));
									let t221 = i086b432f25f1b3e0(l, lid0, t213, t220, t9.as_ptr() as *const u8, 0u32, x15, x10);
									let t222 = splat(0i32 as u32);
									let t223: R<1> = R([vcleq_s32(vreinterpretq_s32_u32(t221[0]), vreinterpretq_s32_u32(t222[0]))]);
									let t224: R<1> = R([vandq_u32(t213[0], t223[0])]);
									{
										let t225 = splat(1u32);
										let t226: R<1> = R([vaddq_u32(x15[0], t225[0])]);
										x11 = R([vbslq_u32(t224[0], t226[0], x11[0])]);
									}
									let t227: R<1> = R([vbicq_u32(t213[0], t223[0])]);
									{
										x12 = R([vbslq_u32(t227[0], x15[0], x12[0])]);
									}
								}
								let t228: R<1> = R([vsubq_u32(x11[0], x14[0])]);
								let t229: R<1> = R([vaddq_u32(x1[0], t228[0])]);
								x1 = R([vbslq_u32(t194[0], t229[0], x1[0])]);
								t6 = R([vorrq_u32(t6[0], t194[0])]);
							}
							let t230: R<1> = R([vbicq_u32(vandq_u32(t161[0], live[0]), t6[0])]);
							if any(&t230) {
								x16 = t4;
								x17 = 0u32;
								let t231: R<1>;
								let t232 = bits(&t230);
								if t232.count_ones() <= 2 {
									let mut t233 = [0u32; 8];
									let mut t234 = t232;
									while t234 != 0 {
										let j = t234.trailing_zeros() as usize;
										t234 &= t234 - 1;
										let t235: *const u8 = ((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
										let t236 = id58af15ebada9a13(l, lid0, splat(u32::MAX), t235);
										t233[j] = t236;
									}
									t231 = core::mem::transmute::<[u32; 8], R<1>>(t233);
								} else {
									t231 = i1d154bedb7f4de09(l, lid0, t230, t9.as_ptr() as *const u8, 0u32);
								}
								x18 = t231;
								let mut t237 = t230;
								loop {
									let t238 = splat(x17);
									let t239: R<1> = R([vcltq_u32(t238[0], x18[0])]);
									let t240: R<1> = R([vceqq_u32(x16[0], t4[0])]);
									let t241: R<1> = R([vandq_u32(t239[0], t240[0])]);
									t237 = R([vandq_u32(t237[0], t241[0])]);
									if !any(&t237) { break; }
									let mut t242 = Z1;
									let t243: R<2>;
									let t244 = bits(&t237);
									if t244.count_ones() <= 2 {
										let mut t245 = [0u32; 16];
										let mut t246 = t244;
										while t246 != 0 {
											let j = t246.trailing_zeros() as usize;
											t246 &= t246 - 1;
											let t247: *const u8 = ((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
											let t248 = i2c591d154bbbacce(l, lid0, splat(u32::MAX), t247, x17);
											let t249: u64 = t248 as usize as u64;
											t245[j] = t249 as u32;
											t245[8 + j] = (t249 >> 32) as u32;
										}
										t243 = core::mem::transmute::<[u32; 16], R<2>>(t245);
									} else {
										t243 = i8c672693af5a6bcf(l, lid0, t237, t9.as_ptr() as *const u8, 0u32, x17);
									}
									x19 = t243;
									let t250 = addrs_w(x19, t237);
									let t251 = x19 + splat64(4u64);
									let t252: [usize; 8] = core::array::from_fn(|j| t250[j].wrapping_add(4u64 as u64 as usize));
									let t253 = ldj_u32(|j| (t252[j] as *const u8) as *const u8);
									let t254 = splat(2u32);
									let t255: R<1> = R([vceqq_u32(t253[0], t254[0])]);
									let t256: R<1> = R([vandq_u32(t237[0], t255[0])]);
									let mut t257: R<1> = t255;
									if any(&t256) {
										let t258 = x19 + splat64(0u64);
										let t259: [usize; 8] = core::array::from_fn(|j| t250[j].wrapping_add(0u64 as u64 as usize));
										let t260 = ldj_u32(|j| (t259[j] as *const u8) as *const u8);
										let t261 = ix_on(t256, t1);
										let t262 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t261, 200);
										let t263: R<1> = R([vcgeq_u32(t260[0], t262[0])]);
										t257 = R([vbslq_u32(t256[0], t263[0], t257[0])]);
									}
									x20 = t257;
									x21 = 0u32;
									let mut t264 = t237;
									loop {
										let t265 = ix_on(t264, t1);
										let t266 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t265, 200);
										let t267 = splat(x21);
										let t268: R<1> = R([vcltq_u32(t267[0], t266[0])]);
										let t269: R<1> = R([vandq_u32(t268[0], x20[0])]);
										t264 = R([vandq_u32(t264[0], t269[0])]);
										if !any(&t264) { break; }
										let t270: R<1>;
										let t271 = bits(&t264);
										if t271.count_ones() <= 2 {
											let t272 = core::mem::transmute::<R<2>, [u32; 16]>(x19);
											let mut t273 = [0u32; 8];
											let mut t274 = t271;
											while t274 != 0 {
												let j = t274.trailing_zeros() as usize;
												t274 &= t274 - 1;
												let t275 = i812924939c0dbe85(l, lid0, splat(u32::MAX), ((t272[8 + j] as u64) << 32 | t272[j] as u64) as usize as *const u8, x21);
												t273[j] = t275;
											}
											t270 = core::mem::transmute::<[u32; 8], R<1>>(t273);
										} else {
											let t276 = splat(x21);
											t270 = i71630803d8011a34(l, lid0, t264, x19, t276);
										}
										let t277: R<1>;
										let t278 = bits(&t264);
										if t278.count_ones() <= 2 {
											let mut t279 = [0u32; 8];
											let mut t280 = t278;
											while t280 != 0 {
												let j = t280.trailing_zeros() as usize;
												t280 &= t280 - 1;
												let t281 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), x21);
												t279[j] = t281;
											}
											t277 = core::mem::transmute::<[u32; 8], R<1>>(t279);
										} else {
											let t282: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
											let t283: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
											let t284 = cat_w(lo(t282), lo(t283));
											let t285 = splat64(x0b as usize as u64) + t284;
											let t286 = cat_w(lo(t285), hi(t285));
											let t287 = splat(x21);
											t277 = i046cb95311d890c8(l, lid0, t264, t286, t287);
										}
										let t288: R<1> = R([vceqq_u32(t270[0], t277[0])]);
										x20 = R([vbslq_u32(t264[0], t288[0], x20[0])]);
										let t289: R<1> = R([vandq_u32(t264[0], live[0])]);
										let t290 = x21;
										x21 = x21.wrapping_add(1u32);
									}
									let t291: R<1> = R([vmvnq_u32(x20[0])]);
									let t292: R<1> = R([vandq_u32(t237[0], t291[0])]);
									if any(&t292) {
										t242 = R([vorrq_u32(t242[0], t292[0])]);
									}
									let t293: R<1> = R([vbicq_u32(vandq_u32(t237[0], live[0]), t242[0])]);
									if any(&t293) {
										let t294: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
										let t295: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
										let t296 = cat_w(lo(t294), lo(t295));
										let t297 = splat64(x0b as usize as u64) + t296;
										let t298 = cat_w(lo(t297), hi(t297));
										i6e690359883eab30(l, lid0, t293, t298, x19);
										let t299 = ix_on(t293, t1);
										let t300 = ld_u32(x0b.wrapping_add(164u64 as usize) as *const u8, t299, 200);
										let t301 = ix_on(t293, t1);
										let t302 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t301, 200);
										let t303: R<1> = R([vsubq_u32(t300[0], t302[0])]);
										x16 = R([vbslq_u32(t293[0], t303[0], x16[0])]);
									}
									let t304: R<1> = R([vandq_u32(t237[0], live[0])]);
									let t305 = x17;
									x17 = x17.wrapping_add(1u32);
								}
								let t306: R<1> = R([vceqq_u32(x16[0], t4[0])]);
								let t307: R<1> = R([vandq_u32(t230[0], t306[0])]);
								let mut t308: R<1> = t306;
								if any(&t307) {
									let t309 = ix_on(t307, t1);
									let t310 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t309, 200);
									let t311 = splat(1u32);
									let t312: R<1> = R([vceqq_u32(t310[0], t311[0])]);
									t308 = R([vbslq_u32(t307[0], t312[0], t308[0])]);
								}
								let t313: R<1> = R([vandq_u32(t230[0], t308[0])]);
								let mut t314: R<1> = t308;
								if any(&t313) {
									let t315 = ix_on(t313, t10);
									let t316 = ld_u64((t9.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t315, 80);
									let t317 = ne64(t316, splat64(0u64));
									t314 = R([vbslq_u32(t313[0], t317[0], t314[0])]);
								}
								let t318: R<1> = R([vandq_u32(t230[0], t314[0])]);
								let mut t319: R<1> = t314;
								if any(&t318) {
									let t320 = ix_on(t318, t10);
									let t321 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t320, 80);
									let t322 = splat(2u32);
									let t323: R<1> = R([vcneq_u32(t321[0], t322[0])]);
									t319 = R([vbslq_u32(t318[0], t323[0], t319[0])]);
								}
								let t324: R<1> = R([vandq_u32(t230[0], t319[0])]);
								if any(&t324) {
									let t325 = ix_on(t324, t10);
									let t326 = ld_u64((t9.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t325, 80);
									let t327: R<1>;
									let t328 = bits(&t324);
									if t328.count_ones() <= 2 {
										let mut t329 = [0u32; 8];
										let mut t330 = t328;
										while t330 != 0 {
											let j = t330.trailing_zeros() as usize;
											t330 &= t330 - 1;
											let t331 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
											t329[j] = t331;
										}
										t327 = core::mem::transmute::<[u32; 8], R<1>>(t329);
									} else {
										let t332: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
										let t333: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
										let t334 = cat_w(lo(t332), lo(t333));
										let t335 = splat64(x0b as usize as u64) + t334;
										let t336 = cat_w(lo(t335), hi(t335));
										t327 = i046cb95311d890c8(l, lid0, t324, t336, t0);
									}
									let t337: R<2>;
									let t338 = bits(&t324);
									if t338.count_ones() <= 2 {
										let t339 = core::mem::transmute::<R<2>, [u32; 16]>(t326);
										let t340 = core::mem::transmute::<R<1>, [u32; 8]>(t327);
										let mut t341 = [0u32; 16];
										let mut t342 = t338;
										while t342 != 0 {
											let j = t342.trailing_zeros() as usize;
											t342 &= t342 - 1;
											let t343 = i82c196956b6d4d35(l, lid0, splat(u32::MAX), ((t339[8 + j] as u64) << 32 | t339[j] as u64) as usize as *const u8, t340[j]);
											let t344: u64 = t343 as usize as u64;
											t341[j] = t344 as u32;
											t341[8 + j] = (t344 >> 32) as u32;
										}
										t337 = core::mem::transmute::<[u32; 16], R<2>>(t341);
									} else {
										t337 = i041a820f3f3153ad(l, lid0, t324, t326, t327);
									}
									x22 = t337;
									let t345 = addrs_w(x22, t324);
									let t346 = ne64(x22, splat64(0u64));
									let t347: R<1> = R([vandq_u32(t324[0], t346[0])]);
									if any(&t347) {
										let t348: R<2>;
										let t349 = bits(&t347);
										if t349.count_ones() <= 2 {
											let mut t350 = [0u32; 16];
											let mut t351 = t349;
											while t351 != 0 {
												let j = t351.trailing_zeros() as usize;
												t351 &= t351 - 1;
												let t352 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
												let t353: u64 = t352 as u64;
												t350[j] = t353 as u32;
												t350[8 + j] = (t353 >> 32) as u32;
											}
											t348 = core::mem::transmute::<[u32; 16], R<2>>(t350);
										} else {
											let t354: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
											let t355: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
											let t356 = cat_w(lo(t354), lo(t355));
											let t357 = splat64(x0b as usize as u64) + t356;
											let t358 = cat_w(lo(t357), hi(t357));
											t348 = ib450a0b110bca58b(l, lid0, t347, t358, 0u32);
										}
										let t359 = i76916c19f6a6947e(l, lid0, t347, x22, t348);
										let t360 = ix_on(t347, t10);
										let t361 = ld_u32((t359.as_ptr() as *const u8) as *const u8, t360, 8);
										x23_0 = R([vbslq_u32(t347[0], t361[0], x23_0[0])]);
										let t362 = ix_on(t347, t10);
										let t363 = ld_u32((t359.as_ptr() as *const u8).wrapping_add(4) as *const u8, t362, 8);
										x23_4 = R([vbslq_u32(t347[0], t363[0], x23_4[0])]);
										let t364: R<1> = R([vsubq_u32(x23_4[0], x23_0[0])]);
										x16 = R([vbslq_u32(t347[0], t364[0], x16[0])]);
									}
								}
								x24 = 0u32;
								let t365: R<1>;
								let t366 = bits(&t230);
								if t366.count_ones() <= 2 {
									let mut t367 = [0u32; 8];
									let mut t368 = t366;
									while t368 != 0 {
										let j = t368.trailing_zeros() as usize;
										t368 &= t368 - 1;
										let t369: *const u8 = ((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
										let t370 = id58af15ebada9a13(l, lid0, splat(u32::MAX), t369);
										t367[j] = t370;
									}
									t365 = core::mem::transmute::<[u32; 8], R<1>>(t367);
								} else {
									t365 = i1d154bedb7f4de09(l, lid0, t230, t9.as_ptr() as *const u8, 0u32);
								}
								x25 = t365;
								let mut t371 = t230;
								loop {
									let t372 = splat(x24);
									let t373: R<1> = R([vcltq_u32(t372[0], x25[0])]);
									let t374: R<1> = R([vceqq_u32(x16[0], t4[0])]);
									let t375: R<1> = R([vandq_u32(t373[0], t374[0])]);
									t371 = R([vandq_u32(t371[0], t375[0])]);
									if !any(&t371) { break; }
									let mut t376 = Z1;
									let t377: R<2>;
									let t378 = bits(&t371);
									if t378.count_ones() <= 2 {
										let mut t379 = [0u32; 16];
										let mut t380 = t378;
										while t380 != 0 {
											let j = t380.trailing_zeros() as usize;
											t380 &= t380 - 1;
											let t381: *const u8 = ((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
											let t382 = i2c591d154bbbacce(l, lid0, splat(u32::MAX), t381, x24);
											let t383: u64 = t382 as usize as u64;
											t379[j] = t383 as u32;
											t379[8 + j] = (t383 >> 32) as u32;
										}
										t377 = core::mem::transmute::<[u32; 16], R<2>>(t379);
									} else {
										t377 = i8c672693af5a6bcf(l, lid0, t371, t9.as_ptr() as *const u8, 0u32, x24);
									}
									x26 = t377;
									let t384 = addrs_w(x26, t371);
									let t385 = x26 + splat64(4u64);
									let t386: [usize; 8] = core::array::from_fn(|j| t384[j].wrapping_add(4u64 as u64 as usize));
									let t387 = ldj_u32(|j| (t386[j] as *const u8) as *const u8);
									let t388: R<1> = R([vceqq_u32(t387[0], t0[0])]);
									let t389: R<1> = R([vandq_u32(t371[0], t388[0])]);
									let mut t390: R<1> = t388;
									if any(&t389) {
										let t391 = x26 + splat64(0u64);
										let t392: [usize; 8] = core::array::from_fn(|j| t384[j].wrapping_add(0u64 as u64 as usize));
										let t393 = ldj_u32(|j| (t392[j] as *const u8) as *const u8);
										let t394 = ix_on(t389, t1);
										let t395 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t394, 200);
										let t396: R<1> = R([vceqq_u32(t393[0], t395[0])]);
										t390 = R([vbslq_u32(t389[0], t396[0], t390[0])]);
									}
									x27 = t390;
									x28 = 0u32;
									let mut t397 = t371;
									loop {
										let t398 = ix_on(t397, t1);
										let t399 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t398, 200);
										let t400 = splat(x28);
										let t401: R<1> = R([vcltq_u32(t400[0], t399[0])]);
										let t402: R<1> = R([vandq_u32(t401[0], x27[0])]);
										t397 = R([vandq_u32(t397[0], t402[0])]);
										if !any(&t397) { break; }
										let t403: R<1>;
										let t404 = bits(&t397);
										if t404.count_ones() <= 2 {
											let t405 = core::mem::transmute::<R<2>, [u32; 16]>(x26);
											let mut t406 = [0u32; 8];
											let mut t407 = t404;
											while t407 != 0 {
												let j = t407.trailing_zeros() as usize;
												t407 &= t407 - 1;
												let t408 = i812924939c0dbe85(l, lid0, splat(u32::MAX), ((t405[8 + j] as u64) << 32 | t405[j] as u64) as usize as *const u8, x28);
												t406[j] = t408;
											}
											t403 = core::mem::transmute::<[u32; 8], R<1>>(t406);
										} else {
											let t409 = splat(x28);
											t403 = i71630803d8011a34(l, lid0, t397, x26, t409);
										}
										let t410: R<1>;
										let t411 = bits(&t397);
										if t411.count_ones() <= 2 {
											let mut t412 = [0u32; 8];
											let mut t413 = t411;
											while t413 != 0 {
												let j = t413.trailing_zeros() as usize;
												t413 &= t413 - 1;
												let t414 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), x28);
												t412[j] = t414;
											}
											t410 = core::mem::transmute::<[u32; 8], R<1>>(t412);
										} else {
											let t415: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
											let t416: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
											let t417 = cat_w(lo(t415), lo(t416));
											let t418 = splat64(x0b as usize as u64) + t417;
											let t419 = cat_w(lo(t418), hi(t418));
											let t420 = splat(x28);
											t410 = i046cb95311d890c8(l, lid0, t397, t419, t420);
										}
										let t421: R<1> = R([vceqq_u32(t403[0], t410[0])]);
										x27 = R([vbslq_u32(t397[0], t421[0], x27[0])]);
										let t422: R<1> = R([vandq_u32(t397[0], live[0])]);
										let t423 = x28;
										x28 = x28.wrapping_add(1u32);
									}
									let t424: R<1> = R([vmvnq_u32(x27[0])]);
									let t425: R<1> = R([vandq_u32(t371[0], t424[0])]);
									if any(&t425) {
										t376 = R([vorrq_u32(t376[0], t425[0])]);
									}
									let t426: R<1> = R([vbicq_u32(vandq_u32(t371[0], live[0]), t376[0])]);
									if any(&t426) {
										x29 = splat64(2611923443488327891u64);
										x30 = 0u32;
										let mut t427 = t426;
										loop {
											let t428 = ix_on(t427, t1);
											let t429 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t428, 200);
											let t430 = splat(x30);
											let t431: R<1> = R([vcltq_u32(t430[0], t429[0])]);
											t427 = R([vandq_u32(t427[0], t431[0])]);
											if !any(&t427) { break; }
											let t432 = ix_on(t427, t10);
											let t433 = ld_u64((t9.as_ptr() as *const u8) as *const u8, t432, 80);
											let t434: R<2>;
											let t435 = bits(&t427);
											if t435.count_ones() <= 2 {
												let mut t436 = [0u32; 16];
												let mut t437 = t435;
												while t437 != 0 {
													let j = t437.trailing_zeros() as usize;
													t437 &= t437 - 1;
													let t438 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), x30);
													let t439: u64 = t438 as u64;
													t436[j] = t439 as u32;
													t436[8 + j] = (t439 >> 32) as u32;
												}
												t434 = core::mem::transmute::<[u32; 16], R<2>>(t436);
											} else {
												let t440: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
												let t441: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
												let t442 = cat_w(lo(t440), lo(t441));
												let t443 = splat64(x0b as usize as u64) + t442;
												let t444 = cat_w(lo(t443), hi(t443));
												t434 = ib450a0b110bca58b(l, lid0, t427, t444, x30);
											}
											let t445: R<2>;
											let t446 = bits(&t427);
											if t446.count_ones() <= 2 {
												let t447 = core::mem::transmute::<R<2>, [u32; 16]>(t433);
												let t448 = core::mem::transmute::<R<2>, [u32; 16]>(x29);
												let t449 = core::mem::transmute::<R<2>, [u32; 16]>(t434);
												let mut t450 = [0u32; 16];
												let mut t451 = t446;
												while t451 != 0 {
													let j = t451.trailing_zeros() as usize;
													t451 &= t451 - 1;
													let t452 = iaf83e601bf64e9f9(l, lid0, splat(u32::MAX), ((t447[8 + j] as u64) << 32 | t447[j] as u64) as usize as *const u8, 0u32, (t448[8 + j] as u64) << 32 | t448[j] as u64, (t449[8 + j] as u64) << 32 | t449[j] as u64);
													let t453: u64 = t452;
													t450[j] = t453 as u32;
													t450[8 + j] = (t453 >> 32) as u32;
												}
												t445 = core::mem::transmute::<[u32; 16], R<2>>(t450);
											} else {
												t445 = i9746db4fcee249a6(l, lid0, t427, t433, 0u32, x29, t434);
											}
											x29 = R(core::array::from_fn(|r| vbslq_u32(t427[0], t445[r], x29[r])));
											let t454: R<1> = R([vandq_u32(t427[0], live[0])]);
											let t455 = x30;
											x30 = x30.wrapping_add(1u32);
										}
										let t456 = ix_on(t426, t10);
										let t457 = ld_u64((t9.as_ptr() as *const u8) as *const u8, t456, 80);
										let t458: R<2>;
										let t459 = bits(&t426);
										if t459.count_ones() <= 2 {
											let t460 = core::mem::transmute::<R<2>, [u32; 16]>(t457);
											let t461 = core::mem::transmute::<R<2>, [u32; 16]>(x29);
											let mut t462 = [0u32; 16];
											let mut t463 = t459;
											while t463 != 0 {
												let j = t463.trailing_zeros() as usize;
												t463 &= t463 - 1;
												let t464 = i3d892b08e7df27b8(l, lid0, splat(u32::MAX), ((t460[8 + j] as u64) << 32 | t460[j] as u64) as usize as *const u8, 0u32, x24, (t461[8 + j] as u64) << 32 | t461[j] as u64);
												let t465: u64 = t464;
												t462[j] = t465 as u32;
												t462[8 + j] = (t465 >> 32) as u32;
											}
											t458 = core::mem::transmute::<[u32; 16], R<2>>(t462);
										} else {
											t458 = ic27d7adb93d375ca(l, lid0, t426, t457, 0u32, x24, x29);
										}
										let t466: R<1> = R([t458[0]]);
										x16 = R([vbslq_u32(t426[0], t466[0], x16[0])]);
									}
									let t467: R<1> = R([vandq_u32(t371[0], live[0])]);
									let t468 = x24;
									x24 = x24.wrapping_add(1u32);
								}
								let t469: R<1> = R([vceqq_u32(x16[0], t4[0])]);
								let mut t470 = Z1;
								let t471: R<1> = R([vandq_u32(t230[0], t469[0])]);
								let t472: R<1> = R([vbicq_u32(t230[0], t469[0])]);
								{
									t470 = R([vbslq_u32(t471[0], x5[0], t470[0])]);
								}
								{
									t470 = R([vbslq_u32(t472[0], x16[0], t470[0])]);
								}
								let t473: R<1> = R([vaddq_u32(x1[0], t470[0])]);
								x1 = R([vbslq_u32(t230[0], t473[0], x1[0])]);
							}
						}
					}
				}
			}
		}
		let t474: R<1> = R([vandq_u32(t3[0], live[0])]);
	}
	res = x1;
	return res;
}

/// `st_view`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2eefbc2c77567abc(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x1.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned() & 255u32;
	return res;
}

/// `wv_pcol`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2f40d1b7ade6a9fb(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<1> {
    let a0: u32 = (x0.wrapping_add(100usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a2: u32 = (x0.wrapping_add(116usize) as *const u32).read_unaligned();
	let mut x2: u32 = 0;
	let [mut x3, mut x4] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	if ((a0) == (4294967295u32)) {
		res = splat(4294967295u32);
		return res;
	}
	x2 = 0u32;
	let mut t0 = live;
	loop {
		let t1: R<1>;
		let t2 = bits(&t0);
		if t2.count_ones() <= 2 {
			let mut t3 = [0u32; 8];
			let mut t4 = t2;
			while t4 != 0 {
				let j = t4.trailing_zeros() as usize;
				t4 &= t4 - 1;
				let t5 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), a1, a0);
				t3[j] = t5;
			}
			t1 = core::mem::transmute::<[u32; 8], R<1>>(t3);
		} else {
			let t6 = iab2b78b9b400bc01(l, lid0, t0, a1, a0);
			t1 = splat(t6);
		}
		let t7 = splat(x2);
		let t8: R<1> = R([vcltq_u32(t7[0], t1[0])]);
		t0 = R([vandq_u32(t0[0], t8[0])]);
		if !any(&t0) { break; }
		let t9: R<1>;
		let t10 = bits(&t0);
		if t10.count_ones() <= 2 {
			let mut t11 = [0u32; 8];
			let mut t12 = t10;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), a0, x2);
				t11[j] = t13;
			}
			t9 = core::mem::transmute::<[u32; 8], R<1>>(t11);
		} else {
			let t14 = ifc74e0efb45e3bd0(l, lid0, t0, a0, x2);
			t9 = splat(t14);
		}
		x3 = t9;
		let t15 = splat(4u32);
		let t16: R<1> = R([vaddq_u32(x3[0], t15[0])]);
		let t17 = ix_on(t0, t16);
		x4 = ld_u32(a1 as *const u8, t17, 1);
		let t18 = ix_on(t0, x3);
		let t19 = ld_u32(a1 as *const u8, t18, 1);
		let t20 = splat(2u32);
		let t21: R<1> = R([vceqq_u32(t19[0], t20[0])]);
		let t22: R<1> = R([vandq_u32(t0[0], t21[0])]);
		let mut t23: R<1> = t21;
		if any(&t22) {
			let t24 = splat(255u32);
			let t25: R<1> = R([vandq_u32(x4[0], t24[0])]);
			let t26 = splat(a2);
			let t27: R<1> = R([vceqq_u32(t25[0], t26[0])]);
			t23 = R([vbslq_u32(t22[0], t27[0], t23[0])]);
		}
		let t28: R<1> = R([vshlq_u32(x4[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
		let t29 = splat(255u32);
		let t30: R<1> = R([vandq_u32(t28[0], t29[0])]);
		let t31 = splat(x1);
		let t32: R<1> = R([vceqq_u32(t30[0], t31[0])]);
		let t33: R<1> = R([vandq_u32(t23[0], t32[0])]);
		let t34: R<1> = R([vandq_u32(t0[0], t33[0])]);
		{
			let t35 = splat(x2);
			res = R([vbslq_u32(t34[0], t35[0], res[0])]);
			live = R([vbicq_u32(live[0], t34[0])]);
		}
		let t36: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t37 = x2;
		x2 = x2.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t38 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t38[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `ch_fn_pattern`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2f67da6e2516d6c6(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>, x3: R<1>, x4: R<1>, x5: &mut R<1>) -> R<1> {
	let mut x10: u32 = 0;
	let mut x12: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x9, mut x11, mut x13] = [Z1; 6];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(4294967295u32);
	(*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t0[0], (*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0].0[0])]);
	let t1 = Z1;
	let t2: R<1> = R([vceqq_u32(x2[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		res = R([vbslq_u32(t3[0], t0[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t4 = splat(1u32);
		x6 = R([vsubq_u32(x2[0], t4[0])]);
		let t5: R<1>;
		let t6 = bits(&live);
		if t6.count_ones() <= 2 {
			let t7 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t8 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
			let t9 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
			let mut t10 = [0u32; 8];
			let mut t11 = t6;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i2a83bac6d980d9bb(l, lid0, splat(u32::MAX), ((t7[8 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, ((t8[8 + j] as u64) << 32 | t8[j] as u64) as i64, t9[j]);
				t10[j] = t12;
			}
			t5 = core::mem::transmute::<[u32; 8], R<1>>(t10);
		} else {
			t5 = i54286c8e57405a0f(l, lid0, live, x0, x1, x6);
		}
		(*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t5[0], (*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0].0[0])]);
		let t13: R<1> = R([vceqq_u32((*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0].0[0], t0[0])]);
		let t14: R<1> = R([vandq_u32(live[0], t13[0])]);
		{
			res = R([vbslq_u32(t14[0], t0[0], res[0])]);
			live = R([vbicq_u32(live[0], t14[0])]);
		}
		if any(&live) {
			let t15: R<1>;
			let t16 = bits(&live);
			if t16.count_ones() <= 2 {
				let t17 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
				let t18 = core::mem::transmute::<R<1>, [u32; 8]>((*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0]);
				let mut t19 = [0u32; 8];
				let mut t20 = t16;
				while t20 != 0 {
					let j = t20.trailing_zeros() as usize;
					t20 &= t20 - 1;
					let t21 = i2ff0bb08fdfb6826(l, lid0, splat(u32::MAX), ((t17[8 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8, t18[j]);
					t19[j] = if t21 { u32::MAX } else { 0 };
				}
				t15 = core::mem::transmute::<[u32; 8], R<1>>(t19);
			} else {
				t15 = if8216ae3a36ffdfc(l, lid0, live, x0, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0]);
			}
			x7 = t15;
			let t22: R<1> = R([vshlq_u32(t4[0], vreinterpretq_s32_u32(vandq_u32(x6[0], vdupq_n_u32(31))))]);
			x8 = R([vsubq_u32(t22[0], t4[0])]);
			x9 = t1;
			x10 = 0u32;
			let mut t23 = live;
			loop {
				let t24 = splat(x10);
				let t25: R<1> = R([vcltq_u32(t24[0], x6[0])]);
				t23 = R([vandq_u32(t23[0], t25[0])]);
				if !any(&t23) { break; }
				let t26: R<1> = R([vshlq_u32(x3[0], vnegq_s32(vdupq_n_s32((x10 & 31) as i32)))]);
				let t27: R<1> = R([vandq_u32(t26[0], t4[0])]);
				let t28: R<1> = R([vcneq_u32(t27[0], t1[0])]);
				let t29: R<1> = R([vandq_u32(t23[0], t28[0])]);
				{
					let t30: R<1>;
					let t31 = bits(&t29);
					if t31.count_ones() <= 2 {
						let t32 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
						let mut t33 = [0u32; 8];
						let mut t34 = t31;
						while t34 != 0 {
							let j = t34.trailing_zeros() as usize;
							t34 &= t34 - 1;
							let t35 = i78ce11b17dacbd26(l, lid0, splat(u32::MAX), x10, t32[j] != 0);
							t33[j] = t35;
						}
						t30 = core::mem::transmute::<[u32; 8], R<1>>(t33);
					} else {
						let t36 = splat(x10);
						t30 = i64bf722434a89e9e(l, lid0, t29, t36, x7);
					}
					let t37: R<1> = R([vshlq_u32(t4[0], vreinterpretq_s32_u32(vandq_u32(t30[0], vdupq_n_u32(31))))]);
					let t38: R<1> = R([vorrq_u32(x9[0], t37[0])]);
					x9 = R([vbslq_u32(t29[0], t38[0], x9[0])]);
				}
				let t39: R<1> = R([vandq_u32(t23[0], live[0])]);
				let t40 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			let t41: R<1> = R([vandq_u32(x4[0], x8[0])]);
			let t42: R<1> = R([vcneq_u32(t41[0], t1[0])]);
			let t43: R<1> = R([vandq_u32(live[0], t42[0])]);
			{
				res = R([vbslq_u32(t43[0], t0[0], res[0])]);
				live = R([vbicq_u32(live[0], t43[0])]);
			}
			if any(&live) {
				let t44: R<1> = R([vandq_u32(x9[0], x8[0])]);
				let t45: R<1> = R([vceqq_u32(t44[0], x8[0])]);
				let t46: R<1> = R([vandq_u32(live[0], t45[0])]);
				{
					res = R([vbslq_u32(t46[0], t1[0], res[0])]);
					live = R([vbicq_u32(live[0], t46[0])]);
				}
				if any(&live) {
					let t47: R<1> = R([vmvnq_u32(x9[0])]);
					x11 = R([vandq_u32(x8[0], t47[0])]);
					let t48: R<1> = R([vshlq_u32(x3[0], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(x6[0], vdupq_n_u32(31)))))]);
					let t49: R<1> = R([vandq_u32(t48[0], t4[0])]);
					let t50: R<1> = R([vceqq_u32(t49[0], t1[0])]);
					let t51: R<1> = R([vsubq_u32(x11[0], t4[0])]);
					let t52: R<1> = R([vandq_u32(x11[0], t51[0])]);
					let t53: R<1> = R([vcneq_u32(t52[0], t1[0])]);
					let t54: R<1> = R([vorrq_u32(t50[0], t53[0])]);
					let t55: R<1> = R([vandq_u32(live[0], t54[0])]);
					{
						res = R([vbslq_u32(t55[0], t0[0], res[0])]);
						live = R([vbicq_u32(live[0], t55[0])]);
					}
					if any(&live) {
						x12 = 1u32;
						let mut t56 = live;
						loop {
							let t57 = splat(if x12 < 3u32 { u32::MAX } else { 0 });
							t56 = R([vandq_u32(t56[0], t57[0])]);
							if !any(&t56) { break; }
							let t58: R<1>;
							let t59 = bits(&t56);
							if t59.count_ones() <= 2 {
								let t60 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
								let t61 = core::mem::transmute::<R<1>, [u32; 8]>((*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0]);
								let mut t62 = [0u32; 8];
								let mut t63 = t59;
								while t63 != 0 {
									let j = t63.trailing_zeros() as usize;
									t63 &= t63 - 1;
									let t64 = i0497aa5f31fe3e14(l, lid0, splat(u32::MAX), ((t60[8 + j] as u64) << 32 | t60[j] as u64) as usize as *const u8, t61[j], 1u32.wrapping_add(x12));
									t62[j] = t64;
								}
								t58 = core::mem::transmute::<[u32; 8], R<1>>(t62);
							} else {
								let t65 = splat(1u32.wrapping_add(x12));
								t58 = ifd3afb788f5e3f41(l, lid0, t56, x0, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0], t65);
							}
							x13 = t58;
							let t66: R<1> = R([vcneq_u32(x13[0], t1[0])]);
							let t67 = splat(15u32);
							let t68: R<1> = R([vandq_u32(x13[0], t67[0])]);
							let t69: R<1> = R([vandq_u32(x9[0], x8[0])]);
							let t70: R<1> = R([vceqq_u32(t68[0], t69[0])]);
							let t71: R<1> = R([vandq_u32(t66[0], t70[0])]);
							let t72: R<1> = R([vshlq_u32(x13[0], vnegq_s32(vdupq_n_s32((4u32 & 31) as i32)))]);
							let t73: R<1> = R([vandq_u32(t72[0], t67[0])]);
							let t74: R<1> = R([vshlq_u32(t4[0], vreinterpretq_s32_u32(vandq_u32(t73[0], vdupq_n_u32(31))))]);
							let t75: R<1> = R([vceqq_u32(x11[0], t74[0])]);
							let t76: R<1> = R([vandq_u32(t71[0], t75[0])]);
							let t77: R<1> = R([vandq_u32(t56[0], t76[0])]);
							{
								let t78 = splat(x12);
								res = R([vbslq_u32(t77[0], t78[0], res[0])]);
								live = R([vbicq_u32(live[0], t77[0])]);
							}
							let t79: R<1> = R([vandq_u32(t56[0], live[0])]);
							let t80 = x12;
							x12 = x12.wrapping_add(1u32);
							t56 = R([vandq_u32(t56[0], live[0])]);
						}
						if any(&live) {
							res = R([vbslq_u32(live[0], t0[0], res[0])]);
							live = R([vbicq_u32(live[0], live[0])]);
						}
					}
				}
			}
		}
	}
	res
}

/// `sk_register`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2f6b5b8a9d68cfaf(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u8 {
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

/// `parts_len`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2f8ba3661375c634(l: &Launch, lid0: u32, x0: *const u8) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	res = (x0.wrapping_add(328usize) as *const u64).read_unaligned() as u32;
	return res;
}

