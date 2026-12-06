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

/// `wv_rbound`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2cb7673343f4ae1d(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<1> {
	let mut x10 = [[0u8; 208]; 8];
	let mut x18 = [[0u8; 208]; 8];
	let mut x21: u32 = 0;
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x19, mut x20] = [Z1; 17];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 144);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 144);
	let t5 = i7c06c1558ed043dc(l, lid0, live, t4, x1);
	x2 = id5731f759ce68c43(l, lid0, live, t2, t5);
	let t6 = ix_on(live, t0);
	let t7 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t6, 144);
	x3 = i4e7f85ed6c92bde8(l, lid0, live, t7, x1);
	let t8 = splat(4294967295u32);
	let t9: R<1> = R([vceqq_u32(x2[0], t8[0])]);
	let t10: R<1> = R([vandq_u32(live[0], t9[0])]);
	{
		let t11 = Z1;
		res = R([vbslq_u32(t10[0], t11[0], res[0])]);
		live = R([vbicq_u32(live[0], t10[0])]);
	}
	if any(&live) {
		let t12 = splat(2u32);
		let t13: R<1> = R([vceqq_u32(x3[0], t12[0])]);
		let t14: R<1> = R([vandq_u32(live[0], t13[0])]);
		if any(&t14) {
			let t15 = ix_on(t14, t0);
			let t16 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t15, 144);
			let t17: R<1>;
			let t18 = bits(&t14);
			if t18.count_ones() <= 2 {
				let t19 = core::mem::transmute::<R<2>, [u32; 16]>(t16);
				let t20 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut t21 = [0u32; 8];
				let mut t22 = t18;
				while t22 != 0 {
					let j = t22.trailing_zeros() as usize;
					t22 &= t22 - 1;
					let t23: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144));
					let t24 = i9485cf7ab08bfcc9(l, lid0, splat(u32::MAX), ((t19[8 + j] as u64) << 32 | t19[j] as u64) as usize as *const u8, t23, t20[j]);
					t21[j] = t24;
				}
				t17 = core::mem::transmute::<[u32; 8], R<1>>(t21);
			} else {
				t17 = i9de3ebb6eb66c3a8(l, lid0, t14, t16, x0b.wrapping_add(40u64 as usize), x0i, x2);
			}
			x4 = t17;
			let t25: R<1> = R([vcneq_u32(x4[0], t8[0])]);
			let t26: R<1> = R([vandq_u32(t14[0], t25[0])]);
			if any(&t26) {
				let t27: R<1>;
				let t28 = bits(&t26);
				if t28.count_ones() <= 2 {
					let t29 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
					let mut t30 = [0u32; 8];
					let mut t31 = t28;
					while t31 != 0 {
						let j = t31.trailing_zeros() as usize;
						t31 &= t31 - 1;
						let t32: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144));
						let t33 = i652e6620f433241a(l, lid0, splat(u32::MAX), t32, t29[j]);
						t30[j] = t33;
					}
					t27 = core::mem::transmute::<[u32; 8], R<1>>(t30);
				} else {
					t27 = i6690f53b58199138(l, lid0, t26, x0b.wrapping_add(40u64 as usize), x0i, x4);
				}
				x5 = t27;
				let t34: R<1>;
				let t35 = bits(&t26);
				if t35.count_ones() <= 2 {
					let t36 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
					let mut t37 = [0u32; 8];
					let mut t38 = t35;
					while t38 != 0 {
						let j = t38.trailing_zeros() as usize;
						t38 &= t38 - 1;
						let t39: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144));
						let t40 = i7081941516efe9cd(l, lid0, splat(u32::MAX), t39, t36[j]);
						t37[j] = t40;
					}
					t34 = core::mem::transmute::<[u32; 8], R<1>>(t37);
				} else {
					t34 = id5eba206e02f9d0a(l, lid0, t26, x0b.wrapping_add(40u64 as usize), x0i, x4);
				}
				x6 = t34;
				let t41: R<1> = R([vcltq_u32(x5[0], x6[0])]);
				let mut t42 = Z1;
				let t43: R<1> = R([vandq_u32(t26[0], t41[0])]);
				let t44: R<1> = R([vbicq_u32(t26[0], t41[0])]);
				{
					let t45: R<1> = R([vsubq_u32(x6[0], x5[0])]);
					t42 = R([vbslq_u32(t43[0], t45[0], t42[0])]);
				}
				{
					let t46 = Z1;
					t42 = R([vbslq_u32(t44[0], t46[0], t42[0])]);
				}
				res = R([vbslq_u32(t26[0], t42[0], res[0])]);
				live = R([vbicq_u32(live[0], t26[0])]);
			}
			let t47: R<1> = R([vandq_u32(t14[0], live[0])]);
			if any(&t47) {
				let t48: R<1>;
				let t49 = bits(&t47);
				if t49.count_ones() <= 2 {
					let mut t50 = [0u32; 8];
					let mut t51 = t49;
					while t51 != 0 {
						let j = t51.trailing_zeros() as usize;
						t51 &= t51 - 1;
						let t52: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144));
						let t53 = i1f502b1cead83b08(l, lid0, splat(u32::MAX), t52);
						t50[j] = if t53 { u32::MAX } else { 0 };
					}
					t48 = core::mem::transmute::<[u32; 8], R<1>>(t50);
				} else {
					t48 = i880963914f6e299e(l, lid0, t47, x0b.wrapping_add(40u64 as usize), x0i);
				}
				let t54: R<1> = R([vmvnq_u32(t48[0])]);
				let t55: R<1> = R([vandq_u32(t47[0], t54[0])]);
				{
					let t56 = Z1;
					res = R([vbslq_u32(t55[0], t56[0], res[0])]);
					live = R([vbicq_u32(live[0], t55[0])]);
				}
			}
		}
		let t57: R<1> = R([vbicq_u32(live[0], t13[0])]);
		if any(&t57) {
			let t58 = ix_on(t57, t0);
			let t59 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t58, 144);
			let t60 = ix_on(t57, t0);
			let t61 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t60, 144);
			let t62 = ix_on(t57, t0);
			let t63 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t62, 144);
			let t64: R<1>;
			let t65 = bits(&t57);
			if t65.count_ones() <= 2 {
				let t66 = core::mem::transmute::<R<2>, [u32; 16]>(t61);
				let t67 = core::mem::transmute::<R<1>, [u32; 8]>(t63);
				let mut t68 = [0u32; 8];
				let mut t69 = t65;
				while t69 != 0 {
					let j = t69.trailing_zeros() as usize;
					t69 &= t69 - 1;
					let t70 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t66[8 + j] as u64) << 32 | t66[j] as u64) as usize as *const u8, t67[j], 2u32);
					t68[j] = t70;
				}
				t64 = core::mem::transmute::<[u32; 8], R<1>>(t68);
			} else {
				t64 = i5eb6b67aede8ef98(l, lid0, t57, t61, t63, t12);
			}
			let t71: R<1> = R([t64[0]]);
			let t72 = t59 + cat_w(t71, Z1);
			let t73 = lda_u32(t72, t57);
			let t74: R<1>;
			let t75 = bits(&t57);
			if t75.count_ones() <= 2 {
				let t76 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let t77 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
				let t78 = core::mem::transmute::<R<1>, [u32; 8]>(t73);
				let mut t79 = [0u32; 8];
				let mut t80 = t75;
				while t80 != 0 {
					let j = t80.trailing_zeros() as usize;
					t80 &= t80 - 1;
					let t81 = i754bee682957cf06(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144)), t76[j], t77[j], t78[j] as i32);
					t79[j] = t81;
				}
				t74 = core::mem::transmute::<[u32; 8], R<1>>(t79);
			} else {
				t74 = if887195a38fa21e0(l, lid0, t57, x0b, x0i, x2, x3, t73);
			}
			x7 = t74;
			let t82 = ix_on(t57, t0);
			let t83 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t82, 144);
			let t84: R<1>;
			let t85 = bits(&t57);
			if t85.count_ones() <= 2 {
				let t86 = core::mem::transmute::<R<2>, [u32; 16]>(t83);
				let t87 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut t88 = [0u32; 8];
				let mut t89 = t85;
				while t89 != 0 {
					let j = t89.trailing_zeros() as usize;
					t89 &= t89 - 1;
					let t90: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144));
					let t91 = i621bfe29fa52caec(l, lid0, splat(u32::MAX), ((t86[8 + j] as u64) << 32 | t86[j] as u64) as usize as *const u8, t90, t87[j]);
					t88[j] = t91;
				}
				t84 = core::mem::transmute::<[u32; 8], R<1>>(t88);
			} else {
				t84 = i3f87a0e7ca9dd3a7(l, lid0, t57, t83, x0b.wrapping_add(40u64 as usize), x0i, x2);
			}
			x8 = t84;
			let t92: R<1> = R([vcneq_u32(x8[0], t8[0])]);
			let mut t93 = Z1;
			let t94: R<1> = R([vandq_u32(t57[0], t92[0])]);
			let t95: R<1> = R([vbicq_u32(t57[0], t92[0])]);
			if any(&t94) {
				let t96 = i22ff26f8d6558dc9(l, lid0, t94, x0b, x0i, x1, x8);
				t93 = R([vbslq_u32(t94[0], t96[0], t93[0])]);
			}
			{
				let t97 = Z1;
				t93 = R([vbslq_u32(t95[0], t97[0], t93[0])]);
			}
			x9 = t93;
			let t98: R<1> = R([vceqq_u32(x7[0], t8[0])]);
			let t99: R<1> = R([vandq_u32(t57[0], t98[0])]);
			{
				res = R([vbslq_u32(t99[0], x9[0], res[0])]);
				live = R([vbicq_u32(live[0], t99[0])]);
			}
			let t100: R<1> = R([vandq_u32(t57[0], live[0])]);
			if any(&t100) {
				let t101 = splat(4u32);
				let t102: R<1> = R([vceqq_u32(x3[0], t101[0])]);
				let t103: R<1> = R([vandq_u32(t100[0], t102[0])]);
				let mut t104: R<1> = t102;
				if any(&t103) {
					let t105 = ix_on(t103, t0);
					let t106 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t105, 144);
					let t107: R<1>;
					let t108 = bits(&t103);
					if t108.count_ones() <= 2 {
						let t109 = core::mem::transmute::<R<2>, [u32; 16]>(t106);
						let t110 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
						let mut t111 = [0u32; 8];
						let mut t112 = t108;
						while t112 != 0 {
							let j = t112.trailing_zeros() as usize;
							t112 &= t112 - 1;
							let t113 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t109[8 + j] as u64) << 32 | t109[j] as u64) as usize as *const u8, t110[j], 2u32);
							t111[j] = t113;
						}
						t107 = core::mem::transmute::<[u32; 8], R<1>>(t111);
					} else {
						t107 = i5fc9e3d704c246fd(l, lid0, t103, t106, x2, 2u32);
					}
					let t114: R<1> = R([vceqq_u32(t107[0], t8[0])]);
					t104 = R([vbslq_u32(t103[0], t114[0], t104[0])]);
				}
				let t115: R<1> = R([vandq_u32(t100[0], t104[0])]);
				{
					let t116 = Z1;
					res = R([vbslq_u32(t115[0], t116[0], res[0])]);
					live = R([vbicq_u32(live[0], t115[0])]);
				}
				let t117: R<1> = R([vandq_u32(t100[0], live[0])]);
				if any(&t117) {
					let t118 = i2d05cd09ae1b52ea(l, lid0, t117, x0b, x0i, x1, x2, x7);
					let t119 = core::mem::transmute::<R<1>, [u32; 8]>(t117);
					for j in 0..8 { if t119[j] != 0 { core::ptr::copy(((t118.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x10.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
					if485147a98c7b4b0(l, lid0, t117, x0b, x0i, x10.as_mut_ptr() as *const u8, 0u32, x1, x2, x8);
					let t120 = i1495900b12b142cb(l, lid0, t117, x10.as_mut_ptr() as *const u8, 0u32);
					let t121: R<1> = R([vaddq_u32(t120[0], x9[0])]);
					res = R([vbslq_u32(t117[0], t121[0], res[0])]);
					live = R([vbicq_u32(live[0], t117[0])]);
				}
			}
		}
		if any(&live) {
			let t122 = ix_on(live, t0);
			let t123 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t122, 144);
			let t124: R<1>;
			let t125 = bits(&live);
			if t125.count_ones() <= 2 {
				let t126 = core::mem::transmute::<R<2>, [u32; 16]>(t123);
				let t127 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut t128 = [0u32; 8];
				let mut t129 = t125;
				while t129 != 0 {
					let j = t129.trailing_zeros() as usize;
					t129 &= t129 - 1;
					let t130 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t126[8 + j] as u64) << 32 | t126[j] as u64) as usize as *const u8, t127[j], 2u32);
					t128[j] = t130;
				}
				t124 = core::mem::transmute::<[u32; 8], R<1>>(t128);
			} else {
				t124 = i5fc9e3d704c246fd(l, lid0, live, t123, x2, 2u32);
			}
			x11 = t124;
			let t131 = ix_on(live, t0);
			let t132 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t131, 144);
			let t133: R<1>;
			let t134 = bits(&live);
			if t134.count_ones() <= 2 {
				let t135 = core::mem::transmute::<R<2>, [u32; 16]>(t132);
				let t136 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut t137 = [0u32; 8];
				let mut t138 = t134;
				while t138 != 0 {
					let j = t138.trailing_zeros() as usize;
					t138 &= t138 - 1;
					let t139 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t135[8 + j] as u64) << 32 | t135[j] as u64) as usize as *const u8, t136[j], 3u32);
					t137[j] = t139;
				}
				t133 = core::mem::transmute::<[u32; 8], R<1>>(t137);
			} else {
				t133 = i5fc9e3d704c246fd(l, lid0, live, t132, x2, 3u32);
			}
			x12 = t133;
			let t140 = ix_on(live, t0);
			let t141 = ld_u64(x0b as *const u8, t140, 144);
			let t142: R<1>;
			let t143 = bits(&live);
			if t143.count_ones() <= 2 {
				let t144 = core::mem::transmute::<R<2>, [u32; 16]>(t141);
				let t145 = core::mem::transmute::<R<1>, [u32; 8]>(x11);
				let mut t146 = [0u32; 8];
				let mut t147 = t143;
				while t147 != 0 {
					let j = t147.trailing_zeros() as usize;
					t147 &= t147 - 1;
					let t148 = i9301eb663a8d2ccb(l, lid0, splat(u32::MAX), ((t144[8 + j] as u64) << 32 | t144[j] as u64) as usize as *const u8, t145[j]);
					t146[j] = vgetq_lane_u32::<0>(t148[0]);
				}
				t142 = core::mem::transmute::<[u32; 8], R<1>>(t146);
			} else {
				t142 = ia931b8b27c609d86(l, lid0, live, t141, x11);
			}
			x13 = t142;
			let t149 = ix_on(live, t0);
			let t150 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t149, 144);
			let t151: R<1>;
			let t152 = bits(&live);
			if t152.count_ones() <= 2 {
				let t153 = core::mem::transmute::<R<2>, [u32; 16]>(t150);
				let t154 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let mut t155 = [0u32; 8];
				let mut t156 = t152;
				while t156 != 0 {
					let j = t156.trailing_zeros() as usize;
					t156 &= t156 - 1;
					let t157 = ia7b8c25dc87fa410(l, lid0, splat(u32::MAX), ((t153[8 + j] as u64) << 32 | t153[j] as u64) as usize as *const u8, t154[j]);
					t155[j] = if t157 { u32::MAX } else { 0 };
				}
				t151 = core::mem::transmute::<[u32; 8], R<1>>(t155);
			} else {
				t151 = i9b718872bf565273(l, lid0, live, t150, x1);
			}
			let mut t158 = Z1;
			let t159: R<1> = R([vandq_u32(live[0], t151[0])]);
			let t160: R<1> = R([vbicq_u32(live[0], t151[0])]);
			{
				let t161 = splat((-1i32) as u32);
				t158 = R([vbslq_u32(t159[0], t161[0], t158[0])]);
			}
			{
				let t162 = splat(1i32 as u32);
				t158 = R([vbslq_u32(t160[0], t162[0], t158[0])]);
			}
			x14 = t158;
			let t163: R<1>;
			let t164 = bits(&live);
			if t164.count_ones() <= 2 {
				let mut t165 = [0u32; 8];
				let mut t166 = t164;
				while t166 != 0 {
					let j = t166.trailing_zeros() as usize;
					t166 &= t166 - 1;
					let t167 = i52f5e057e1108c9d(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144)));
					t165[j] = vgetq_lane_u32::<0>(t167[0]);
				}
				t163 = core::mem::transmute::<[u32; 8], R<1>>(t165);
			} else {
				t163 = i68d6a0e176631844(l, lid0, live, x0b, x0i);
			}
			x15 = t163;
			let t168: R<1>;
			let t169 = bits(&live);
			if t169.count_ones() <= 2 {
				let t170 = core::mem::transmute::<R<1>, [u32; 8]>(x14);
				let t171 = core::mem::transmute::<R<1>, [u32; 8]>(x15);
				let mut t172 = [0u32; 8];
				let mut t173 = t169;
				while t173 != 0 {
					let j = t173.trailing_zeros() as usize;
					t173 &= t173 - 1;
					let t174: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144));
					let t175 = if9baf0ef4d8a2ea8(l, lid0, splat(u32::MAX), t174, t170[j] as i32, t171[j] != 0);
					t172[j] = if t175 { u32::MAX } else { 0 };
				}
				t168 = core::mem::transmute::<[u32; 8], R<1>>(t172);
			} else {
				t168 = i66fbb463a08bfaf3(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, x14, x15);
			}
			x16 = t168;
			let t176: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x14[0])))]);
			let t177: R<1>;
			let t178 = bits(&live);
			if t178.count_ones() <= 2 {
				let t179 = core::mem::transmute::<R<1>, [u32; 8]>(t176);
				let t180 = core::mem::transmute::<R<1>, [u32; 8]>(x15);
				let mut t181 = [0u32; 8];
				let mut t182 = t178;
				while t182 != 0 {
					let j = t182.trailing_zeros() as usize;
					t182 &= t182 - 1;
					let t183: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144));
					let t184 = if9baf0ef4d8a2ea8(l, lid0, splat(u32::MAX), t183, t179[j] as i32, t180[j] != 0);
					t181[j] = if t184 { u32::MAX } else { 0 };
				}
				t177 = core::mem::transmute::<[u32; 8], R<1>>(t181);
			} else {
				t177 = i66fbb463a08bfaf3(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, t176, x15);
			}
			x17 = t177;
			let t185: R<1> = R([vceqq_u32(x12[0], t8[0])]);
			let t186: R<1> = R([vandq_u32(live[0], t185[0])]);
			if any(&t186) {
				let t187: R<1> = R([vceqq_u32(x11[0], t8[0])]);
				let t188: R<1> = R([vmvnq_u32(x17[0])]);
				let t189: R<1> = R([vorrq_u32(t187[0], t188[0])]);
				let t190: R<1> = R([vandq_u32(t186[0], t189[0])]);
				{
					let t191 = Z1;
					res = R([vbslq_u32(t190[0], t191[0], res[0])]);
					live = R([vbicq_u32(live[0], t190[0])]);
				}
				let t192: R<1> = R([vandq_u32(t186[0], live[0])]);
				if any(&t192) {
					let t193 = ix_on(t192, t0);
					let t194 = ld_u64(x0b as *const u8, t193, 144);
					let t195 = i759d10f533d75784(l, lid0, t192, t194, x11);
					let t196 = core::mem::transmute::<R<1>, [u32; 8]>(t192);
					for j in 0..8 { if t196[j] != 0 { core::ptr::copy(((t195.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x18.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
					let t197 = i1495900b12b142cb(l, lid0, t192, x18.as_mut_ptr() as *const u8, 0u32);
					res = R([vbslq_u32(t192[0], t197[0], res[0])]);
					live = R([vbicq_u32(live[0], t192[0])]);
				}
			}
			if any(&live) {
				let mut t198 = Z1;
				let t199: R<1> = R([vandq_u32(live[0], x16[0])]);
				let t200: R<1> = R([vbicq_u32(live[0], x16[0])]);
				if any(&t199) {
					let t201 = ix_on(t199, t0);
					let t202 = ld_u64(x0b as *const u8, t201, 144);
					let t203: R<1>;
					let t204 = bits(&t199);
					if t204.count_ones() <= 2 {
						let t205 = core::mem::transmute::<R<2>, [u32; 16]>(t202);
						let t206 = core::mem::transmute::<R<1>, [u32; 8]>(x12);
						let mut t207 = [0u32; 8];
						let mut t208 = t204;
						while t208 != 0 {
							let j = t208.trailing_zeros() as usize;
							t208 &= t208 - 1;
							let t209 = i9301eb663a8d2ccb(l, lid0, splat(u32::MAX), ((t205[8 + j] as u64) << 32 | t205[j] as u64) as usize as *const u8, t206[j]);
							t207[j] = vgetq_lane_u32::<0>(t209[0]);
						}
						t203 = core::mem::transmute::<[u32; 8], R<1>>(t207);
					} else {
						t203 = ia931b8b27c609d86(l, lid0, t199, t202, x12);
					}
					let t210: R<1> = R([vsubq_u32(t203[0], x13[0])]);
					t198 = R([vbslq_u32(t199[0], t210[0], t198[0])]);
				}
				{
					let t211 = Z1;
					t198 = R([vbslq_u32(t200[0], t211[0], t198[0])]);
				}
				x19 = t198;
				let t212: R<1> = R([vceqq_u32(x11[0], t8[0])]);
				let t213: R<1> = R([vmvnq_u32(x17[0])]);
				let t214: R<1> = R([vorrq_u32(t212[0], t213[0])]);
				let t215: R<1> = R([vandq_u32(live[0], t214[0])]);
				{
					res = R([vbslq_u32(t215[0], x19[0], res[0])]);
					live = R([vbicq_u32(live[0], t215[0])]);
				}
				if any(&live) {
					x20 = x12;
					let mut t216 = live;
					loop {
						let t217: R<1> = R([vcneq_u32(x20[0], t8[0])]);
						let t218: R<1> = R([vcneq_u32(x20[0], x11[0])]);
						let t219: R<1> = R([vandq_u32(t217[0], t218[0])]);
						t216 = R([vandq_u32(t216[0], t219[0])]);
						if !any(&t216) { break; }
						let t220 = ix_on(t216, t0);
						let t221 = ld_u64(x0b as *const u8, t220, 144);
						let t222 = i8606449c724b172b(l, lid0, t216, t221, x20);
						let t223 = iota(0u32);
						let t224 = ix_on(t216, t223);
						let t225 = ld_u32((t222.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t224, 80);
						x20 = R([vbslq_u32(t216[0], t225[0], x20[0])]);
					}
					let t226: R<1> = R([vcneq_u32(x20[0], x11[0])]);
					let t227: R<1> = R([vandq_u32(live[0], t226[0])]);
					{
						let t228: R<1> = R([vaddq_u32(x19[0], x13[0])]);
						res = R([vbslq_u32(t227[0], t228[0], res[0])]);
						live = R([vbicq_u32(live[0], t227[0])]);
					}
					if any(&live) {
						x20 = x12;
						let mut t229 = live;
						loop {
							let t230: R<1> = R([vcneq_u32(x20[0], x11[0])]);
							t229 = R([vandq_u32(t229[0], t230[0])]);
							if !any(&t229) { break; }
							let t231 = ix_on(t229, t0);
							let t232 = ld_u64(x0b as *const u8, t231, 144);
							let t233 = i8606449c724b172b(l, lid0, t229, t232, x20);
							let t234: R<1>;
							let t235 = bits(&t229);
							if t235.count_ones() <= 2 {
								let mut t236 = [0u32; 8];
								let mut t237 = t235;
								while t237 != 0 {
									let j = t237.trailing_zeros() as usize;
									t237 &= t237 - 1;
									let t238: *const u8 = ((t233.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
									let t239 = ib1c631c7e82f2595(l, lid0, splat(u32::MAX), t238);
									t236[j] = t239;
								}
								t234 = core::mem::transmute::<[u32; 8], R<1>>(t236);
							} else {
								t234 = i54e2521cc0e44927(l, lid0, t229, t233.as_ptr() as *const u8, 0u32);
							}
							let t240: R<1> = R([vaddq_u32(x19[0], t234[0])]);
							x19 = R([vbslq_u32(t229[0], t240[0], x19[0])]);
							let t241 = iota(0u32);
							let t242 = ix_on(t229, t241);
							x20 = ld_u32((t233.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t242, 80);
							let t243: R<1> = R([vandq_u32(t229[0], live[0])]);
						}
						res = R([vbslq_u32(live[0], x19[0], res[0])]);
						live = R([vbicq_u32(live[0], live[0])]);
					}
				}
			}
		}
	}
	res
}

/// `wv_xprobe`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2d05cd09ae1b52ea(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: R<1>) -> [[u8; 208]; 8] {
	let mut x11 = [[0u8; 208]; 8];
	let mut x9: u32 = 0;
	let [mut x4, mut x5, mut x6, mut x10] = [Z1; 4];
	let [mut x7, mut x8] = [Z2; 2];
	let mut live = k;
	let mut res: [[u8; 208]; 8] = [[0u8; 208]; 8];
	if !any(&live) { return res; }
	let t0 = Z1;
	x4 = t0;
	x5 = t0;
	x6 = t0;
	let t1 = splat64(0i64 as u64);
	x7 = t1;
	x8 = t1;
	x9 = 0u32;
	let mut t2 = live;
	loop {
		let t3 = iota(x0i);
		let t4 = ix_on(t2, t3);
		let t5 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t4, 144);
		let t6: R<1>;
		let t7 = bits(&t2);
		if t7.count_ones() <= 2 {
			let t8 = core::mem::transmute::<R<2>, [u32; 16]>(t5);
			let t9 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let mut t10 = [0u32; 8];
			let mut t11 = t7;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), ((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, t9[j]);
				t10[j] = t12;
			}
			t6 = core::mem::transmute::<[u32; 8], R<1>>(t10);
		} else {
			t6 = i6b371e870e33c626(l, lid0, t2, t5, x1);
		}
		let t13 = splat(x9);
		let t14: R<1> = R([vcltq_u32(t13[0], t6[0])]);
		let t15 = splat(2u32);
		let t16: R<1> = R([vcltq_u32(x4[0], t15[0])]);
		let t17: R<1> = R([vandq_u32(t14[0], t16[0])]);
		t2 = R([vandq_u32(t2[0], t17[0])]);
		if !any(&t2) { break; }
		let mut t18 = Z1;
		let t19 = ix_on(t2, t3);
		let t20 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t19, 144);
		let t21: R<1>;
		let t22 = bits(&t2);
		if t22.count_ones() <= 2 {
			let t23 = core::mem::transmute::<R<2>, [u32; 16]>(t20);
			let t24 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t25 = [0u32; 8];
			let mut t26 = t22;
			while t26 != 0 {
				let j = t26.trailing_zeros() as usize;
				t26 &= t26 - 1;
				let t27 = ie84852a50376faf2(l, lid0, splat(u32::MAX), ((t23[8 + j] as u64) << 32 | t23[j] as u64) as usize as *const u8, t24[j], x9);
				t25[j] = t27;
			}
			t21 = core::mem::transmute::<[u32; 8], R<1>>(t25);
		} else {
			let t28 = splat(x9);
			t21 = i7c5854f00846a4b7(l, lid0, t2, t20, x2, t28);
		}
		x10 = t21;
		let t29 = splat(4294967295u32);
		let t30: R<1> = R([vceqq_u32(x10[0], t29[0])]);
		let t31: R<1> = R([vbicq_u32(t2[0], t30[0])]);
		let mut t32: R<1> = t30;
		if any(&t31) {
			let t33: R<1>;
			let t34 = bits(&t31);
			if t34.count_ones() <= 2 {
				let t35 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let mut t36 = [0u32; 8];
				let mut t37 = t34;
				while t37 != 0 {
					let j = t37.trailing_zeros() as usize;
					t37 &= t37 - 1;
					let t38 = i27e77896c472f21b(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144)), t35[j], x9);
					t36[j] = vgetq_lane_u32::<0>(t38[0]);
				}
				t33 = core::mem::transmute::<[u32; 8], R<1>>(t36);
			} else {
				let t39 = splat(x9);
				t33 = if42c2bbd4113e547(l, lid0, t31, x0b, x0i, x1, t39);
			}
			let t40: R<1> = R([vmvnq_u32(t33[0])]);
			t32 = R([vbslq_u32(t31[0], t40[0], t32[0])]);
		}
		let t41: R<1> = R([vandq_u32(t2[0], t32[0])]);
		if any(&t41) {
			t18 = R([vorrq_u32(t18[0], t41[0])]);
		}
		let t42: R<1> = R([vbicq_u32(vandq_u32(t2[0], live[0]), t18[0])]);
		if any(&t42) {
			let t43: R<1> = R([vceqq_u32(x4[0], t0[0])]);
			let t44: R<1> = R([vandq_u32(t42[0], t43[0])]);
			if any(&t44) {
				x5 = R([vbslq_u32(t44[0], x10[0], x5[0])]);
				let t45 = splat(x9);
				let t46 = i610e16c11703d3c7(l, lid0, t44, x0b, x0i, x1, t45);
				x7 = R(core::array::from_fn(|r| vbslq_u32(t44[0], t46[r], x7[r])));
			}
			let t47: R<1> = R([vbicq_u32(t42[0], t43[0])]);
			if any(&t47) {
				x6 = R([vbslq_u32(t47[0], x10[0], x6[0])]);
				let t48 = splat(x9);
				let t49 = i610e16c11703d3c7(l, lid0, t47, x0b, x0i, x1, t48);
				x8 = R(core::array::from_fn(|r| vbslq_u32(t47[0], t49[r], x8[r])));
			}
			let t50 = x4;
			x4 = R([vsubq_u32(x4[0], t42[0])]);
		}
		let t51: R<1> = R([vandq_u32(t2[0], live[0])]);
		let t52 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	let t53 = iota(x0i);
	let t54 = ix_on(live, t53);
	let t55 = ld_u64(x0b as *const u8, t54, 144);
	let t56 = i759d10f533d75784(l, lid0, live, t55, x3);
	let t57 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t57[j] != 0 { core::ptr::copy(((t56.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x11.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
	let t58 = iota(0u32);
	let t59 = words1(t58);
	stj_u32(live, x4, |j| ((x11.as_mut_ptr() as *const u8).wrapping_add(136u64 as usize) as *mut u8).add(t59[j] as usize * 208));
	let t60: R<1> = R([x6[0]]);
	let t61 = shl64(cat_w(t60, Z1), 4u64 as u32);
	let t62: R<1> = R([x5[0]]);
	let t63 = cat_w(t62, Z1) | t61;
	let t64 = words1(t58);
	stj_u64(live, t63, |j| ((x11.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *mut u8).add(t64[j] as usize * 208));
	let t65 = words1(t58);
	stj_u64(live, x7, |j| ((x11.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *mut u8).add(t65[j] as usize * 208));
	let t66 = words1(t58);
	stj_u64(live, x8, |j| ((x11.as_mut_ptr() as *const u8).wrapping_add(104u64 as usize) as *mut u8).add(t66[j] as usize * 208));
	for j in 0..8 { { res[j] = (((x11.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *const [u8; 208]).read_unaligned(); } }
	return res;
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

/// `k0_places`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2d4fed3c19337585(l: &Launch, lid0: u32, k: R<1>, x0: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(1u32);
	let t1: R<1> = R([vaddq_u32(x0[0], t0[0])]);
	let t2 = splat(4u32);
	let t3: R<1> = R([vmulq_u32(t2[0], t1[0])]);
	let t4 = splat(428u32);
	res = R([vaddq_u32(t4[0], t3[0])]);
	return res;
}

/// `po_line`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2d64a4e1c23110d7(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: R<1>, x6: u64) {
	let mut x14: u32 = 0;
	let mut x38: u32 = 0;
	let [mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x21, mut x22, mut x23, mut x24, mut x25, mut x26, mut x27, mut x28, mut x29, mut x30, mut x31, mut x32, mut x33, mut x35, mut x36, mut x37, mut x39] = [Z1; 24];
	let [mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x34] = [Z2; 7];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(4u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x5[0])]);
	let t2 = splat((x1.wrapping_add(520usize) as *const u32).read_unaligned());
	let t3: R<1> = R([vaddq_u32(t2[0], t1[0])]);
	let t4 = ix_on(live, t3);
	x7 = ld_u32(x1 as *const u8, t4, 1);
	let t5 = splat(1704u32);
	let t6: R<1> = R([vmulq_u32(t5[0], x5[0])]);
	let t7 = splat(336u32);
	x8 = R([vaddq_u32(t7[0], t6[0])]);
	let t8 = splat(16u32);
	let t9: R<1> = R([vaddq_u32(x7[0], t8[0])]);
	let t10 = ix_on(live, t9);
	x9 = ld_u32(x1 as *const u8, t10, 1);
	let t11 = splat(20u32);
	let t12: R<1> = R([vaddq_u32(x7[0], t11[0])]);
	let t13 = ix_on(live, t12);
	x10 = ld_u32(x1 as *const u8, t13, 1);
	let t14 = splat(36u32);
	let t15: R<1> = R([vaddq_u32(x7[0], t14[0])]);
	let t16 = ix_on(live, t15);
	x11 = ld_u32(x1 as *const u8, t16, 1);
	let t17 = splat(40u32);
	let t18: R<1> = R([vaddq_u32(x7[0], t17[0])]);
	let t19 = ix_on(live, t18);
	x12 = ld_u32(x1 as *const u8, t19, 1);
	let t20 = splat(416u32);
	let t21: R<1> = R([vaddq_u32(x8[0], t20[0])]);
	let t22 = ix_on(live, t21);
	x13 = ld_u32(x2 as *const u8, t22, 1);
	let t23: R<1> = R([vaddq_u32(x8[0], t20[0])]);
	let t24 = Z1;
	let t25 = words1(t23);
	stj_u32(live, t24, |j| (x2 as *mut u8).add(t25[j] as usize * 1));
	let t26 = ie725779460f5d0f8(l, lid0, live, x10);
	let t27: R<1> = R([vmvnq_u32(t26[0])]);
	let t28 = splat(24u32);
	let t29: R<1> = R([vmulq_u32(t28[0], x11[0])]);
	let t30 = splat(2560u32);
	let t31: R<1> = R([vaddq_u32(t30[0], t29[0])]);
	let t32 = splat(12u32);
	let t33: R<1> = R([vaddq_u32(t31[0], t32[0])]);
	let t34 = ix_on(live, t33);
	let t35 = ld_u32(x1 as *const u8, t34, 1);
	let t36: R<1> = R([vcneq_u32(t35[0], t24[0])]);
	let t37: R<1> = R([vorrq_u32(t27[0], t36[0])]);
	let t38: R<1> = R([vandq_u32(live[0], t37[0])]);
	if any(&t38) {
		let t39: R<1> = R([vaddq_u32(x8[0], t8[0])]);
		let t40 = words1(t39);
		stj_u32(t38, t24, |j| (x2 as *mut u8).add(t40[j] as usize * 1));
		live = R([vbicq_u32(live[0], t38[0])]);
	}
	if any(&live) {
		let t41 = i844a7b7996afdb3b(l, lid0, live, x0, x1, x3, x2, x5, x7);
		let t42 = iota(0u32);
		let t43 = ix_on(live, t42);
		let t44 = ld_u32((t41.as_ptr() as *const u8).wrapping_add(64u64 as usize) as *const u8, t43, 128);
		let t45: R<1> = R([vceqq_u32(t44[0], t24[0])]);
		let t46: R<1> = R([vandq_u32(live[0], t45[0])]);
		{
			live = R([vbicq_u32(live[0], t46[0])]);
		}
		if any(&live) {
			let t47 = splat(4294967295u32);
			let t48: R<1> = R([vceqq_u32(x9[0], t47[0])]);
			let mut t49 = Z2;
			let t50: R<1> = R([vandq_u32(live[0], t48[0])]);
			let t51: R<1> = R([vbicq_u32(live[0], t48[0])]);
			{
				let t52 = splat64(0u64);
				t49 = R(core::array::from_fn(|r| vbslq_u32(t50[0], t52[r], t49[r])));
			}
			{
				let t53: R<1> = R([x9[0]]);
				let t54 = shlv64(splat64(1u64), t53);
				t49 = R(core::array::from_fn(|r| vbslq_u32(t51[0], t54[r], t49[r])));
			}
			x15 = t49;
			let t55 = splat(420u32);
			let t56: R<1> = R([vaddq_u32(x8[0], t55[0])]);
			let t57 = ix_on(live, t56);
			let t58 = ld_u32(x2 as *const u8, t57, 1);
			x16 = cat_w(lo(t58), Z1);
			let t59 = eq64(x16, splat64(0u64));
			let t60: R<1> = R([vandq_u32(live[0], t59[0])]);
			{
				let t61 = splat64(1u64);
				x16 = R(core::array::from_fn(|r| vbslq_u32(t60[0], t61[r], x16[r])));
			}
			let t62 = splat64(0u64);
			x17 = t62;
			x18 = t62;
			x19 = t62;
			x20 = t62;
			x22 = t24;
			x23 = t24;
			x24 = t24;
			x25 = t24;
			x26 = t24;
			x27 = t24;
			x28 = t24;
			x29 = t24;
			if ((x6) != (0u64)) {
				ie51ef951ba3c88d5(l, lid0, live, x2, x8, x6, x5);
				x21 = t0;
			} else {
				let t63 = t41.as_ptr() as *const u8;
				let t64 = 0i32 != 0;
				x30 = i7ddcc46eb2abf9bc(l, lid0, live, x0, t63, 0u32, x15, t24, &mut x18, &mut x26, x2, t64, &mut x23);
				let t65: R<1> = R([vandq_u32(live[0], x30[0])]);
				let mut t66: R<1> = x30;
				if any(&t65) {
					let t67 = splat(1u32);
					let t68 = t41.as_ptr() as *const u8;
					let t69 = 0i32 != 0;
					let t70 = i7ddcc46eb2abf9bc(l, lid0, t65, x0, t68, 0u32, x15, t67, &mut x19, &mut x27, x2, t69, &mut x24);
					t66 = R([vbslq_u32(t65[0], t70[0], t66[0])]);
				}
				x31 = t66;
				let t71: R<1> = R([vmvnq_u32(x30[0])]);
				let t72: R<1> = R([vmvnq_u32(x31[0])]);
				let t73: R<1> = R([vorrq_u32(t71[0], t72[0])]);
				let t74: R<1> = R([vandq_u32(live[0], t73[0])]);
				{
					let t75 = bits(&t74);
					if t75.count_ones() <= 2 {
						let t76 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
						let mut t77 = t75;
						while t77 != 0 {
							let j = t77.trailing_zeros() as usize;
							t77 &= t77 - 1;
							i36b8b2a33dc85f4b(l, lid0, splat(u32::MAX), x2, t76[j]);
						}
					} else {
						i552d74c646e1f3d0(l, lid0, t74, x2, x8);
					}
					x18 = R(core::array::from_fn(|r| vbslq_u32(t74[0], t62[r], x18[r])));
					let t78 = splat(3u32);
					x21 = R([vbslq_u32(t74[0], t78[0], x21[0])]);
				}
				let t79: R<1> = R([vbicq_u32(live[0], t73[0])]);
				if any(&t79) {
					let t80: R<1>;
					let t81 = bits(&t79);
					if t81.count_ones() <= 2 {
						let t82 = core::mem::transmute::<R<1>, [u32; 8]>(x27);
						let t83 = core::mem::transmute::<R<2>, [u32; 16]>(x19);
						let t84 = core::mem::transmute::<R<1>, [u32; 8]>(x26);
						let t85 = core::mem::transmute::<R<2>, [u32; 16]>(x18);
						let mut t86 = [0u32; 8];
						let mut t87 = t81;
						while t87 != 0 {
							let j = t87.trailing_zeros() as usize;
							t87 &= t87 - 1;
							let t88 = ie92512bdf004e97e(l, lid0, splat(u32::MAX), t82[j], (t83[8 + j] as u64) << 32 | t83[j] as u64, t84[j], (t85[8 + j] as u64) << 32 | t85[j] as u64);
							t86[j] = if t88 { u32::MAX } else { 0 };
						}
						t80 = core::mem::transmute::<[u32; 8], R<1>>(t86);
					} else {
						t80 = i47a8a42b160e4bc0(l, lid0, t79, x27, x19, x26, x18);
					}
					x32 = t80;
					let mut t89 = Z1;
					let t90: R<1> = R([vandq_u32(t79[0], x32[0])]);
					let t91: R<1> = R([vbicq_u32(t79[0], x32[0])]);
					{
						let t92 = splat(1u32);
						t89 = R([vbslq_u32(t90[0], t92[0], t89[0])]);
					}
					{
						t89 = R([vbslq_u32(t91[0], t24[0], t89[0])]);
					}
					x33 = t89;
					let mut t93 = Z2;
					let t94: R<1> = R([vandq_u32(t79[0], x32[0])]);
					let t95: R<1> = R([vbicq_u32(t79[0], x32[0])]);
					{
						t93 = R(core::array::from_fn(|r| vbslq_u32(t94[0], x19[r], t93[r])));
					}
					{
						t93 = R(core::array::from_fn(|r| vbslq_u32(t95[0], x18[r], t93[r])));
					}
					x34 = t93;
					let mut t96 = Z1;
					let t97: R<1> = R([vandq_u32(t79[0], x32[0])]);
					let t98: R<1> = R([vbicq_u32(t79[0], x32[0])]);
					{
						t96 = R([vbslq_u32(t97[0], x27[0], t96[0])]);
					}
					{
						t96 = R([vbslq_u32(t98[0], x26[0], t96[0])]);
					}
					x35 = t96;
					let mut t99 = Z1;
					let t100: R<1> = R([vandq_u32(t79[0], x32[0])]);
					let t101: R<1> = R([vbicq_u32(t79[0], x32[0])]);
					{
						let t102 = splat(2u32);
						t99 = R([vbslq_u32(t100[0], t102[0], t99[0])]);
					}
					{
						let t103 = splat(1u32);
						t99 = R([vbslq_u32(t101[0], t103[0], t99[0])]);
					}
					x21 = R([vbslq_u32(t79[0], t99[0], x21[0])]);
					let t104 = splat(2u32);
					let t105: R<1> = R([vceqq_u32(x13[0], t104[0])]);
					let t106: R<1> = R([vbicq_u32(t79[0], t105[0])]);
					let mut t107: R<1> = t105;
					if any(&t106) {
						let t108 = shr64(x19, 16u64 as u32);
						let t109: R<2>;
						let t110 = bits(&t106);
						if t110.count_ones() <= 2 {
							let t111 = core::mem::transmute::<R<2>, [u32; 16]>(t108);
							let t112 = core::mem::transmute::<R<2>, [u32; 16]>(x16);
							let mut t113 = [0u32; 16];
							let mut t114 = t110;
							while t114 != 0 {
								let j = t114.trailing_zeros() as usize;
								t114 &= t114 - 1;
								let t115 = i656208bb0ca58c3e(l, lid0, splat(u32::MAX), (t111[8 + j] as u64) << 32 | t111[j] as u64, (t112[8 + j] as u64) << 32 | t112[j] as u64);
								let t116: u64 = t115;
								t113[j] = t116 as u32;
								t113[8 + j] = (t116 >> 32) as u32;
							}
							t109 = core::mem::transmute::<[u32; 16], R<2>>(t113);
						} else {
							t109 = i10d091c8a05d7d02(l, lid0, t106, t108, x16);
						}
						let t117 = ge64(t109, splat64(250u64));
						t107 = R([vbslq_u32(t106[0], t117[0], t107[0])]);
					}
					let t118: R<1> = R([vandq_u32(t79[0], t107[0])]);
					let mut t119: R<1> = t107;
					if any(&t118) {
						let t120 = splat(114704u32);
						let t121: R<1> = R([vmulq_u32(t120[0], x5[0])]);
						let t122 = splat(320u32);
						let t123: R<1> = R([vaddq_u32(t122[0], t121[0])]);
						let t124 = iadecff27048de339(l, lid0, t118, x0, t41.as_ptr() as *const u8, 0u32, x15, x4, t123, x2);
						t119 = R([vbslq_u32(t118[0], t124[0], t119[0])]);
					}
					let t125: R<1> = R([vandq_u32(t79[0], t119[0])]);
					let mut t126: R<1> = t119;
					if any(&t125) {
						let t127 = t41.as_ptr() as *const u8;
						let t128 = 0i32 != 0;
						let t129 = i7ddcc46eb2abf9bc(l, lid0, t125, x0, t127, 0u32, x15, t104, &mut x20, &mut x28, x2, t128, &mut x25);
						t126 = R([vbslq_u32(t125[0], t129[0], t126[0])]);
					}
					let t130: R<1> = R([vandq_u32(t79[0], t126[0])]);
					let mut t131: R<1> = t126;
					if any(&t130) {
						let t132: R<1>;
						let t133 = bits(&t130);
						if t133.count_ones() <= 2 {
							let t134 = core::mem::transmute::<R<1>, [u32; 8]>(x28);
							let t135 = core::mem::transmute::<R<2>, [u32; 16]>(x20);
							let t136 = core::mem::transmute::<R<1>, [u32; 8]>(x35);
							let t137 = core::mem::transmute::<R<2>, [u32; 16]>(x34);
							let mut t138 = [0u32; 8];
							let mut t139 = t133;
							while t139 != 0 {
								let j = t139.trailing_zeros() as usize;
								t139 &= t139 - 1;
								let t140 = ie92512bdf004e97e(l, lid0, splat(u32::MAX), t134[j], (t135[8 + j] as u64) << 32 | t135[j] as u64, t136[j], (t137[8 + j] as u64) << 32 | t137[j] as u64);
								t138[j] = if t140 { u32::MAX } else { 0 };
							}
							t132 = core::mem::transmute::<[u32; 8], R<1>>(t138);
						} else {
							t132 = i47a8a42b160e4bc0(l, lid0, t130, x28, x20, x35, x34);
						}
						t131 = R([vbslq_u32(t130[0], t132[0], t131[0])]);
					}
					let t141: R<1> = R([vandq_u32(t79[0], t131[0])]);
					{
						x33 = R([vbslq_u32(t141[0], t104[0], x33[0])]);
						let t142 = splat(5u32);
						x21 = R([vbslq_u32(t141[0], t142[0], x21[0])]);
					}
					let t143 = t41.as_ptr() as *const u8;
					let t144 = 1i32 != 0;
					let t145 = i7ddcc46eb2abf9bc(l, lid0, t79, x0, t143, 0u32, x15, x33, &mut x17, &mut x29, x2, t144, &mut x22);
				}
			}
			let t146 = shr64(x17, 16u64 as u32);
			let t147: R<1> = R([vaddq_u32(x8[0], t24[0])]);
			let t148 = words1(t147);
			stj_u64(live, t146, |j| (x2 as *mut u8).add(t148[j] as usize * 1));
			let t149 = shr64(x18, 16u64 as u32);
			let t150 = splat(8u32);
			let t151: R<1> = R([vaddq_u32(x8[0], t150[0])]);
			let t152 = words1(t151);
			stj_u64(live, t149, |j| (x2 as *mut u8).add(t152[j] as usize * 1));
			let t153: R<1> = R([vaddq_u32(x8[0], t8[0])]);
			let t154 = words1(t153);
			stj_u32(live, x21, |j| (x2 as *mut u8).add(t154[j] as usize * 1));
			let t155: R<1> = R([vaddq_u32(x8[0], t11[0])]);
			let t156 = words1(t155);
			stj_u32(live, x22, |j| (x2 as *mut u8).add(t156[j] as usize * 1));
			let t157 = splat(44u32);
			let t158: R<1> = R([vaddq_u32(x7[0], t157[0])]);
			let t159 = ix_on(live, t158);
			x36 = ld_u32(x1 as *const u8, t159, 1);
			let t160 = splat(48u32);
			x37 = R([vaddq_u32(x7[0], t160[0])]);
			x38 = 0u32;
			let mut t161 = live;
			loop {
				let t162 = bits(&t161);
				if t162.count_ones() <= 2 {
					let mut t163 = t162;
					while t163 != 0 {
						let j = t163.trailing_zeros() as usize;
						t163 &= t163 - 1;
						let t164 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
						let mut x7_j: u32 = t164[j];
						let t165 = core::mem::transmute::<R<1>, [u32; 8]>(x37);
						let mut x37_j: u32 = t165[j];
						let mut x38_j: u32 = x38;
						loop {
							if !(x38_j < (x1.wrapping_add((x7_j.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned()) { break; }
							x37_j = x37_j.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul((x1.wrapping_add((x37_j.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned()))));
							let t166 = x38_j;
							x38_j = x38_j.wrapping_add(1u32);
						}
						let mut t167 = words1(x37);
						t167[j] = x37_j as u32;
						x37 = regs1(t167);
					}
					break;
				}
				let t168: R<1> = R([vaddq_u32(x7[0], t28[0])]);
				let t169 = ix_on(t161, t168);
				let t170 = ld_u32(x1 as *const u8, t169, 1);
				let t171 = splat(x38);
				let t172: R<1> = R([vcltq_u32(t171[0], t170[0])]);
				t161 = R([vandq_u32(t161[0], t172[0])]);
				if !any(&t161) { break; }
				let t173: R<1> = R([vaddq_u32(x37[0], t150[0])]);
				let t174 = ix_on(t161, t173);
				let t175 = ld_u32(x1 as *const u8, t174, 1);
				let t176: R<1> = R([vmulq_u32(t0[0], t175[0])]);
				let t177: R<1> = R([vaddq_u32(t150[0], t176[0])]);
				let t178: R<1> = R([vmulq_u32(t0[0], t177[0])]);
				let t179: R<1> = R([vaddq_u32(x37[0], t178[0])]);
				x37 = R([vbslq_u32(t161[0], t179[0], x37[0])]);
				let t180: R<1> = R([vandq_u32(t161[0], live[0])]);
				let t181 = x38;
				x38 = x38.wrapping_add(1u32);
			}
			let t182: R<1> = R([vaddq_u32(x37[0], t32[0])]);
			let t183 = ix_on(live, t182);
			let t184 = ld_u32(x1 as *const u8, t183, 1);
			let t185 = splat(16777216u32);
			x39 = R([vandq_u32(t184[0], t185[0])]);
			let t186: R<1> = R([vaddq_u32(x8[0], t28[0])]);
			let t187 = iaef3e5929303abaf(l, lid0, live, x0, x1, x11, x12, x7, x2, t186, 1i32 != 0);
			let t188: R<1> = R([vcneq_u32(t187[0], t24[0])]);
			let t189: R<1> = R([vandq_u32(live[0], t188[0])]);
			if any(&t189) {
				let t190: R<1> = R([vaddq_u32(x8[0], t28[0])]);
				let t191 = iaef3e5929303abaf(l, lid0, t189, x0, x1, x11, x12, x7, x2, t190, 0i32 != 0);
				let t192: R<1> = R([vaddq_u32(x8[0], t8[0])]);
				let t193 = splat(3u32);
				let t194 = words1(t192);
				stj_u32(t189, t193, |j| (x2 as *mut u8).add(t194[j] as usize * 1));
			}
			let t195: R<1> = R([vaddq_u32(x7[0], t157[0])]);
			let t196 = words1(t195);
			stj_u32(live, x36, |j| (x1 as *mut u8).add(t196[j] as usize * 1));
			let t197: R<1> = R([vaddq_u32(x37[0], t32[0])]);
			let t198 = ix_on(live, t197);
			let t199 = ld_u32(x1 as *const u8, t198, 1);
			let t200: R<1> = R([vorrq_u32(t199[0], x39[0])]);
			let t201 = words1(t197);
			stj_u32(live, t200, |j| (x1 as *mut u8).add(t201[j] as usize * 1));
		}
	}
}

/// `wn_probe`.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2d6e439a1cf63473(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32, x3: *const u8, x4: u32) -> u32 {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: bool = false;
	let mut x13: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	let t0 = i53c0e79bb0082c87(l, lid0, splat(u32::MAX), x0, x1);
	x5 = t0.wrapping_sub(1u32);
	x6 = i50dc967f3b286518(l, lid0, splat(u32::MAX), x0, x1);
	x7 = ibad98e62980ed6dd(l, lid0, splat(u32::MAX), x0, x1);
	let t1 = ic01821c842b5722d(l, lid0, x2, x3, x4);
	x8 = t1 & x5;
	x9 = 0u32;
	't2: loop {
		if !(x9 <= x5) { break; }
		x10 = x6.wrapping_add(x8.wrapping_mul(x7));
		x11 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), x0.wrapping_add((x10 as u64) as usize));
		if ((x11) == (0u32)) {
			res = 4294967295u32;
			return res;
		}
		if ((x11) == (1u32)) {
			i072aa7279677628a(l, lid0, splat(u32::MAX));
			x12 = (x0.wrapping_add((x10.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() == x2;
			x13 = 0u32;
			loop {
				let mut t3: bool = x13 < x4;
				if t3 {
					t3 = x12;
				}
				if !t3 { break; }
				x12 = (x0.wrapping_add((x10.wrapping_add(8u32).wrapping_add(8u32.wrapping_mul(x13)) as u64) as usize) as *const i64).read_unaligned() == (x3.wrapping_add((x13 as u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
				let t4 = x13;
				x13 = x13.wrapping_add(1u32);
			}
			if x12 {
				res = x10;
				return res;
			}
		}
		x8 = x8.wrapping_add(1u32) & x5;
		let t5 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	res = 4294967295u32;
	return res;
}

/// `wv_cemit`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2dc6c7ab2e7ae24b(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: bool, x4: R<1>, x5: R<1>, x6: R<1>, x7: R<2>, x8: R<1>, mut x9: R<1>) -> R<1> {
	let mut x10 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	if !(x3) {
		res = i922f1c433f833dbd(l, lid0, live, x0b, x0i, x1, x4, x5, x7, x8, x9);
		return res;
	}
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 144);
	let t3 = i6b371e870e33c626(l, lid0, live, t2, x1);
	let t4 = splat(1u32);
	x10 = R([vsubq_u32(t3[0], t4[0])]);
	let t5 = if42c2bbd4113e547(l, lid0, live, x0b, x0i, x1, x10);
	let t6: R<1> = R([vmvnq_u32(t5[0])]);
	let t7: R<1> = R([vbicq_u32(live[0], t6[0])]);
	let mut t8: R<1> = t6;
	if any(&t7) {
		let t9 = ix_on(t7, t0);
		let t10 = ld_u64(x0b as *const u8, t9, 144);
		let t11 = ix_on(t7, t0);
		let t12 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t11, 144);
		let t13 = ica9710b0a36b9977(l, lid0, t7, t10, t12, x2, x6, x4, x10);
		let t14 = i6883986c801583a5(l, lid0, t7, x0b, x0i, x1, x10);
		let t15 = eq64(t13, t14);
		t8 = R([vbslq_u32(t7[0], t15[0], t8[0])]);
	}
	let t16: R<1> = R([vandq_u32(live[0], t8[0])]);
	if any(&t16) {
		let t17: R<1>;
		let t18 = bits(&t16);
		if t18.count_ones() <= 2 {
			let t19 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let t20 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
			let t21 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
			let t22 = core::mem::transmute::<R<2>, [u32; 16]>(x7);
			let t23 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
			let t24 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
			let mut t25 = [0u32; 8];
			let mut t26 = t18;
			while t26 != 0 {
				let j = t26.trailing_zeros() as usize;
				t26 &= t26 - 1;
				let t27 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144)), t19[j], t20[j], t21[j] as i32, ((t22[8 + j] as u64) << 32 | t22[j] as u64) as usize as *const u8, t23[j], t24[j]);
				t25[j] = t27;
			}
			t17 = core::mem::transmute::<[u32; 8], R<1>>(t25);
		} else {
			t17 = i922f1c433f833dbd(l, lid0, t16, x0b, x0i, x1, x4, x5, x7, x8, x9);
		}
		x9 = R([vbslq_u32(t16[0], t17[0], x9[0])]);
	}
	let t28 = i08044b308cd56229(l, lid0, live, x0b, x0i, x1);
	let t29: R<1> = R([vandq_u32(live[0], t28[0])]);
	let mut t30: R<1> = t28;
	if any(&t29) {
		let t31: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x5[0])))]);
		let t32: R<1>;
		let t33 = bits(&t29);
		if t33.count_ones() <= 2 {
			let t34 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let t35 = core::mem::transmute::<R<1>, [u32; 8]>(t31);
			let mut t36 = [0u32; 8];
			let mut t37 = t33;
			while t37 != 0 {
				let j = t37.trailing_zeros() as usize;
				t37 &= t37 - 1;
				let t38 = i754bee682957cf06(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144)), t34[j], 2u32, t35[j] as i32);
				t36[j] = t38;
			}
			t32 = core::mem::transmute::<[u32; 8], R<1>>(t36);
		} else {
			let t39 = splat(2u32);
			t32 = if887195a38fa21e0(l, lid0, t29, x0b, x0i, x2, t39, t31);
		}
		let t40 = ic697ce09d1584382(l, lid0, t29, x0b, x0i, x1, x2, t32, x6, x4);
		let t41: R<1> = R([vmvnq_u32(t40[0])]);
		t30 = R([vbslq_u32(t29[0], t41[0], t30[0])]);
	}
	let t42: R<1> = R([vandq_u32(live[0], t30[0])]);
	if any(&t42) {
		let t43 = splat(1073741824u32);
		let t44: R<1> = R([vorrq_u32(x4[0], t43[0])]);
		let t45: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x5[0])))]);
		let t46: R<1>;
		let t47 = bits(&t42);
		if t47.count_ones() <= 2 {
			let t48 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let t49 = core::mem::transmute::<R<1>, [u32; 8]>(t44);
			let t50 = core::mem::transmute::<R<1>, [u32; 8]>(t45);
			let t51 = core::mem::transmute::<R<2>, [u32; 16]>(x7);
			let t52 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
			let t53 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
			let mut t54 = [0u32; 8];
			let mut t55 = t47;
			while t55 != 0 {
				let j = t55.trailing_zeros() as usize;
				t55 &= t55 - 1;
				let t56 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144)), t48[j], t49[j], t50[j] as i32, ((t51[8 + j] as u64) << 32 | t51[j] as u64) as usize as *const u8, t52[j], t53[j]);
				t54[j] = t56;
			}
			t46 = core::mem::transmute::<[u32; 8], R<1>>(t54);
		} else {
			t46 = i922f1c433f833dbd(l, lid0, t42, x0b, x0i, x1, t44, t45, x7, x8, x9);
		}
		x9 = R([vbslq_u32(t42[0], t46[0], x9[0])]);
	}
	res = x9;
	return res;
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

/// `wv_counts`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2de9e6798f17b39e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32) -> R<1> {
	let mut x6: u32 = 0;
	let mut x5 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x5 = ic45fcc2ffc47b020(l, lid0, live, x0, x1, x2, x3, x4);
	let t0 = ida1ddee9d697f8f3(l, lid0, live, x2, x3, 0u32);
	x6 = i6c26bb9a131a7cc4(l, lid0, live, x0, (x2.wrapping_add((t0 as u64) as usize) as *const u32).read_unaligned(), x4);
	let t1 = splat(4294967295u32);
	let t2: R<1> = R([vceqq_u32(x5[0], t1[0])]);
	let t3: R<1> = R([vbicq_u32(live[0], t2[0])]);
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
				let t9 = if0ed75b927b07bcc(l, lid0, splat(u32::MAX), x0, x6);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = core::mem::transmute::<[u32; 8], R<1>>(t7);
		} else {
			let t10 = if0ed75b927b07bcc(l, lid0, t3, x0, x6);
			t5 = splat(if t10 { u32::MAX } else { 0 });
		}
		let t11: R<1> = R([vmvnq_u32(t5[0])]);
		t4 = R([vbslq_u32(t3[0], t11[0], t4[0])]);
	}
	let t12: R<1> = R([vbicq_u32(live[0], t4[0])]);
	let mut t13: R<1> = t4;
	if any(&t12) {
		let t14: R<1>;
		let t15 = bits(&t12);
		if t15.count_ones() <= 2 {
			let mut t16 = [0u32; 8];
			let mut t17 = t15;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = ibd14fec1350702d3(l, lid0, splat(u32::MAX), x0, x6);
				t16[j] = if t18 { u32::MAX } else { 0 };
			}
			t14 = core::mem::transmute::<[u32; 8], R<1>>(t16);
		} else {
			let t19 = ibd14fec1350702d3(l, lid0, t12, x0, x6);
			t14 = splat(if t19 { u32::MAX } else { 0 });
		}
		t13 = R([vbslq_u32(t12[0], t14[0], t13[0])]);
	}
	let t20: R<1> = R([vbicq_u32(live[0], t13[0])]);
	let mut t21: R<1> = t13;
	if any(&t20) {
		let t22: R<1>;
		let t23 = bits(&t20);
		if t23.count_ones() <= 2 {
			let mut t24 = [0u32; 8];
			let mut t25 = t23;
			while t25 != 0 {
				let j = t25.trailing_zeros() as usize;
				t25 &= t25 - 1;
				let t26 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x2, x3, 0u32);
				t24[j] = t26;
			}
			t22 = core::mem::transmute::<[u32; 8], R<1>>(t24);
		} else {
			let t27 = ida1ddee9d697f8f3(l, lid0, t20, x2, x3, 0u32);
			t22 = splat(t27);
		}
		let t28 = ix_on(t20, t22);
		let t29 = ld_u32(x2 as *const u8, t28, 1);
		let t30: R<1>;
		let t31 = bits(&t20);
		if t31.count_ones() <= 2 {
			let t32 = core::mem::transmute::<R<1>, [u32; 8]>(t29);
			let mut t33 = [0u32; 8];
			let mut t34 = t31;
			while t34 != 0 {
				let j = t34.trailing_zeros() as usize;
				t34 &= t34 - 1;
				let t35 = i57b7276913479113(l, lid0, splat(u32::MAX), x0, t32[j]);
				t33[j] = if t35 { u32::MAX } else { 0 };
			}
			t30 = core::mem::transmute::<[u32; 8], R<1>>(t33);
		} else {
			t30 = i44a1e57209d3f4f7(l, lid0, t20, x0, t29);
		}
		t21 = R([vbslq_u32(t20[0], t30[0], t21[0])]);
	}
	let t36: R<1> = R([vandq_u32(live[0], t21[0])]);
	{
		res = R([vbslq_u32(t36[0], t1[0], res[0])]);
		live = R([vbicq_u32(live[0], t36[0])]);
	}
	if any(&live) {
		let t37: R<1>;
		let t38 = bits(&live);
		if t38.count_ones() <= 2 {
			let t39 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
			let mut t40 = [0u32; 8];
			let mut t41 = t38;
			while t41 != 0 {
				let j = t41.trailing_zeros() as usize;
				t41 &= t41 - 1;
				let t42 = i096e30986a79374c(l, lid0, splat(u32::MAX), x1, t39[j], 7u32);
				t40[j] = t42;
			}
			t37 = core::mem::transmute::<[u32; 8], R<1>>(t40);
		} else {
			let t43 = splat64(x1 as usize as u64);
			t37 = i5fc9e3d704c246fd(l, lid0, live, t43, x5, 7u32);
		}
		res = R([vbslq_u32(live[0], t37[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `wv_end`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2deab225c6df8a25(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: R<1>, x4: u32, x5: u32) -> R<1> {
	let [mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12] = [Z1; 7];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(x2 as usize as u64);
	let t1 = Z1;
	let t2 = i5eb6b67aede8ef98(l, lid0, live, t0, x3, t1);
	let t3 = ix_on(live, t2);
	x6 = ld_u32(x2 as *const u8, t3, 1);
	let t4 = splat64(x0 as usize as u64);
	let t5 = splat(x4);
	x7 = ibc0c30cbf3bd0e8e(l, lid0, live, t4, x6, t5);
	let t6 = splat64(x0 as usize as u64);
	let t7 = ie3f59bb709e17b41(l, lid0, live, t6, x7);
	let t8 = i432ee795c44c84ee(l, lid0, live, t7);
	let t9: R<1> = R([vmvnq_u32(t8[0])]);
	let t10: R<1> = R([vandq_u32(live[0], t9[0])]);
	{
		let t11 = splat(4294967295u32);
		res = R([vbslq_u32(t10[0], t11[0], res[0])]);
		live = R([vbicq_u32(live[0], t10[0])]);
	}
	if any(&live) {
		let t12: R<1>;
		let t13 = bits(&live);
		if t13.count_ones() <= 2 {
			let t14 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
			let mut t15 = [0u32; 8];
			let mut t16 = t13;
			while t16 != 0 {
				let j = t16.trailing_zeros() as usize;
				t16 &= t16 - 1;
				let t17 = ic848a1b9e59e9e96(l, lid0, splat(u32::MAX), x0, t14[j]);
				t15[j] = t17;
			}
			t12 = core::mem::transmute::<[u32; 8], R<1>>(t15);
		} else {
			let t18 = splat64(x0 as usize as u64);
			t12 = ie3f59bb709e17b41(l, lid0, live, t18, x7);
		}
		let t19 = splat(8u32);
		let t20: R<1> = R([vceqq_u32(t12[0], t19[0])]);
		let t21: R<1> = R([vandq_u32(live[0], t20[0])]);
		{
			let t22 = splat(4294967294u32);
			res = R([vbslq_u32(t21[0], t22[0], res[0])]);
			live = R([vbicq_u32(live[0], t21[0])]);
		}
		if any(&live) {
			let t23: R<1>;
			let t24 = bits(&live);
			if t24.count_ones() <= 2 {
				let t25 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
				let mut t26 = [0u32; 8];
				let mut t27 = t24;
				while t27 != 0 {
					let j = t27.trailing_zeros() as usize;
					t27 &= t27 - 1;
					let t28 = ibd14fec1350702d3(l, lid0, splat(u32::MAX), x0, t25[j]);
					t26[j] = if t28 { u32::MAX } else { 0 };
				}
				t23 = core::mem::transmute::<[u32; 8], R<1>>(t26);
			} else {
				t23 = id37f2151bf82602a(l, lid0, live, x0, x7);
			}
			let t29: R<1> = R([vandq_u32(live[0], t23[0])]);
			let mut t30: R<1> = t23;
			if any(&t29) {
				let t31: R<1>;
				let t32 = bits(&t29);
				if t32.count_ones() <= 2 {
					let t33 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
					let mut t34 = [0u32; 8];
					let mut t35 = t32;
					while t35 != 0 {
						let j = t35.trailing_zeros() as usize;
						t35 &= t35 - 1;
						let t36 = if14f6669d904bb9c(l, lid0, splat(u32::MAX), x0, t33[j]);
						t34[j] = t36;
					}
					t31 = core::mem::transmute::<[u32; 8], R<1>>(t34);
				} else {
					t31 = icd90e39e546fe129(l, lid0, t29, x0, x6);
				}
				let t37: R<1> = R([vcneq_u32(t31[0], t1[0])]);
				t30 = R([vbslq_u32(t29[0], t37[0], t30[0])]);
			}
			let t38: R<1> = R([vandq_u32(live[0], t30[0])]);
			if any(&t38) {
				let t39: R<1>;
				let t40 = bits(&t38);
				if t40.count_ones() <= 2 {
					let t41 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
					let mut t42 = [0u32; 8];
					let mut t43 = t40;
					while t43 != 0 {
						let j = t43.trailing_zeros() as usize;
						t43 &= t43 - 1;
						let t44 = i45f0b33370fd0a0b(l, lid0, splat(u32::MAX), x0, t41[j]);
						t42[j] = t44;
					}
					t39 = core::mem::transmute::<[u32; 8], R<1>>(t42);
				} else {
					let t45 = splat64(x0 as usize as u64);
					t39 = i7c06c1558ed043dc(l, lid0, t38, t45, x7);
				}
				let t46 = splat(1u32);
				let t47: R<1> = R([vsubq_u32(t39[0], t46[0])]);
				let t48: R<1> = R([vaddq_u32(t47[0], t1[0])]);
				let t49: R<1>;
				let t50 = bits(&t38);
				if t50.count_ones() <= 2 {
					let t51 = core::mem::transmute::<R<1>, [u32; 8]>(t48);
					let mut t52 = [0u32; 8];
					let mut t53 = t50;
					while t53 != 0 {
						let j = t53.trailing_zeros() as usize;
						t53 &= t53 - 1;
						let t54 = i0eef5517b0747716(l, lid0, splat(u32::MAX), x1, t51[j]);
						t52[j] = vgetq_lane_u32::<0>(t54[0]);
					}
					t49 = core::mem::transmute::<[u32; 8], R<1>>(t52);
				} else {
					let t55 = splat64(x1 as usize as u64);
					t49 = id5731f759ce68c43(l, lid0, t38, t55, t48);
				}
				x9 = t49;
				let t56 = splat(4294967295u32);
				let t57: R<1> = R([vceqq_u32(x9[0], t56[0])]);
				let t58: R<1> = R([vbicq_u32(t38[0], t57[0])]);
				let mut t59: R<1> = t57;
				if any(&t58) {
					let t60: R<1>;
					let t61 = bits(&t58);
					if t61.count_ones() <= 2 {
						let t62 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
						let mut t63 = [0u32; 8];
						let mut t64 = t61;
						while t64 != 0 {
							let j = t64.trailing_zeros() as usize;
							t64 &= t64 - 1;
							let t65 = i096e30986a79374c(l, lid0, splat(u32::MAX), x1, t62[j], 4u32);
							t63[j] = t65;
						}
						t60 = core::mem::transmute::<[u32; 8], R<1>>(t63);
					} else {
						let t66 = splat64(x1 as usize as u64);
						t60 = i5fc9e3d704c246fd(l, lid0, t58, t66, x9, 4u32);
					}
					let t67: R<1> = R([vceqq_u32(t60[0], t56[0])]);
					t59 = R([vbslq_u32(t58[0], t67[0], t59[0])]);
				}
				let t68: R<1> = R([vandq_u32(t38[0], t59[0])]);
				{
					let t69 = splat(4294967293u32);
					res = R([vbslq_u32(t68[0], t69[0], res[0])]);
					live = R([vbicq_u32(live[0], t68[0])]);
				}
				let t70: R<1> = R([vandq_u32(t38[0], live[0])]);
				if any(&t70) {
					let t71: R<1>;
					let t72 = bits(&t70);
					if t72.count_ones() <= 2 {
						let t73 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
						let mut t74 = [0u32; 8];
						let mut t75 = t72;
						while t75 != 0 {
							let j = t75.trailing_zeros() as usize;
							t75 &= t75 - 1;
							let t76 = i096e30986a79374c(l, lid0, splat(u32::MAX), x1, t73[j], 4u32);
							t74[j] = t76;
						}
						t71 = core::mem::transmute::<[u32; 8], R<1>>(t74);
					} else {
						let t77 = splat64(x1 as usize as u64);
						t71 = i5fc9e3d704c246fd(l, lid0, t70, t77, x9, 4u32);
					}
					x8 = R([vbslq_u32(t70[0], t71[0], x8[0])]);
					let t78: R<1> = R([vshlq_u32(x8[0], vdupq_n_s32(-3))]);
					let t79 = splat(x5);
					let t80: R<1> = R([vceqq_u32(t78[0], t79[0])]);
					let mut t81 = Z1;
					let t82: R<1> = R([vandq_u32(t70[0], t80[0])]);
					let t83: R<1> = R([vbicq_u32(t70[0], t80[0])]);
					{
						let t84: R<1> = R([vandq_u32(x8[0], vdupq_n_u32(7u32))]);
						t81 = R([vbslq_u32(t82[0], t84[0], t81[0])]);
					}
					{
						t81 = R([vbslq_u32(t83[0], t56[0], t81[0])]);
					}
					res = R([vbslq_u32(t70[0], t81[0], res[0])]);
					live = R([vbicq_u32(live[0], t70[0])]);
				}
			}
			if any(&live) {
				let t85 = splat(4294967295u32);
				x10 = t85;
				let t86: R<1>;
				let t87 = bits(&live);
				if t87.count_ones() <= 2 {
					let t88 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
					let mut t89 = [0u32; 8];
					let mut t90 = t87;
					while t90 != 0 {
						let j = t90.trailing_zeros() as usize;
						t90 &= t90 - 1;
						let t91 = if14f6669d904bb9c(l, lid0, splat(u32::MAX), x0, t88[j]);
						t89[j] = t91;
					}
					t86 = core::mem::transmute::<[u32; 8], R<1>>(t89);
				} else {
					t86 = icd90e39e546fe129(l, lid0, live, x0, x6);
				}
				let t92: R<1> = R([vceqq_u32(t86[0], t1[0])]);
				let t93: R<1> = R([vandq_u32(live[0], t92[0])]);
				if any(&t93) {
					let t94: R<1>;
					let t95 = bits(&t93);
					if t95.count_ones() <= 2 {
						let t96 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
						let mut t97 = [0u32; 8];
						let mut t98 = t95;
						while t98 != 0 {
							let j = t98.trailing_zeros() as usize;
							t98 &= t98 - 1;
							let t99 = iee1d838fefbc5380(l, lid0, splat(u32::MAX), x0, t96[j]);
							t97[j] = t99;
						}
						t94 = core::mem::transmute::<[u32; 8], R<1>>(t97);
					} else {
						let t100 = splat64(x0 as usize as u64);
						t94 = i3efa102eeb2d1d20(l, lid0, t93, t100, x6);
					}
					let t101 = splat(44u32);
					let t102: R<1> = R([vaddq_u32(t94[0], t101[0])]);
					let t103 = ix_on(t93, t102);
					let t104 = ld_u32(x0 as *const u8, t103, 1);
					x8 = R([vbslq_u32(t93[0], t104[0], x8[0])]);
				}
				let t105: R<1> = R([vbicq_u32(live[0], t92[0])]);
				if any(&t105) {
					let t106: R<1>;
					let t107 = bits(&t105);
					if t107.count_ones() <= 2 {
						let t108 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
						let mut t109 = [0u32; 8];
						let mut t110 = t107;
						while t110 != 0 {
							let j = t110.trailing_zeros() as usize;
							t110 &= t110 - 1;
							let t111 = i45f0b33370fd0a0b(l, lid0, splat(u32::MAX), x0, t108[j]);
							t109[j] = t111;
						}
						t106 = core::mem::transmute::<[u32; 8], R<1>>(t109);
					} else {
						let t112 = splat64(x0 as usize as u64);
						t106 = i7c06c1558ed043dc(l, lid0, t105, t112, x7);
					}
					let t113: R<1>;
					let t114 = bits(&t105);
					if t114.count_ones() <= 2 {
						let t115 = core::mem::transmute::<R<1>, [u32; 8]>(t106);
						let mut t116 = [0u32; 8];
						let mut t117 = t114;
						while t117 != 0 {
							let j = t117.trailing_zeros() as usize;
							t117 &= t117 - 1;
							let t118 = i0eef5517b0747716(l, lid0, splat(u32::MAX), x1, t115[j]);
							t116[j] = vgetq_lane_u32::<0>(t118[0]);
						}
						t113 = core::mem::transmute::<[u32; 8], R<1>>(t116);
					} else {
						let t119 = splat64(x1 as usize as u64);
						t113 = id5731f759ce68c43(l, lid0, t105, t119, t106);
					}
					x10 = R([vbslq_u32(t105[0], t113[0], x10[0])]);
					let t120: R<1> = R([vceqq_u32(x10[0], t85[0])]);
					let t121: R<1> = R([vbicq_u32(t105[0], t120[0])]);
					let mut t122: R<1> = t120;
					if any(&t121) {
						let t123: R<1>;
						let t124 = bits(&t121);
						if t124.count_ones() <= 2 {
							let t125 = core::mem::transmute::<R<1>, [u32; 8]>(x10);
							let mut t126 = [0u32; 8];
							let mut t127 = t124;
							while t127 != 0 {
								let j = t127.trailing_zeros() as usize;
								t127 &= t127 - 1;
								let t128 = i096e30986a79374c(l, lid0, splat(u32::MAX), x1, t125[j], 4u32);
								t126[j] = t128;
							}
							t123 = core::mem::transmute::<[u32; 8], R<1>>(t126);
						} else {
							let t129 = splat64(x1 as usize as u64);
							t123 = i5fc9e3d704c246fd(l, lid0, t121, t129, x10, 4u32);
						}
						let t130: R<1> = R([vceqq_u32(t123[0], t85[0])]);
						t122 = R([vbslq_u32(t121[0], t130[0], t122[0])]);
					}
					let t131: R<1> = R([vandq_u32(t105[0], t122[0])]);
					{
						let t132 = splat(4294967293u32);
						res = R([vbslq_u32(t131[0], t132[0], res[0])]);
						live = R([vbicq_u32(live[0], t131[0])]);
					}
					let t133: R<1> = R([vandq_u32(t105[0], live[0])]);
					if any(&t133) {
						let t134: R<1>;
						let t135 = bits(&t133);
						if t135.count_ones() <= 2 {
							let t136 = core::mem::transmute::<R<1>, [u32; 8]>(x10);
							let mut t137 = [0u32; 8];
							let mut t138 = t135;
							while t138 != 0 {
								let j = t138.trailing_zeros() as usize;
								t138 &= t138 - 1;
								let t139 = i096e30986a79374c(l, lid0, splat(u32::MAX), x1, t136[j], 4u32);
								t137[j] = t139;
							}
							t134 = core::mem::transmute::<[u32; 8], R<1>>(t137);
						} else {
							let t140 = splat64(x1 as usize as u64);
							t134 = i5fc9e3d704c246fd(l, lid0, t133, t140, x10, 4u32);
						}
						x8 = R([vbslq_u32(t133[0], t134[0], x8[0])]);
					}
				}
				if any(&live) {
					let t141: R<1> = R([vceqq_u32(x8[0], t85[0])]);
					let t142: R<1> = R([vshlq_u32(x8[0], vdupq_n_s32(-3))]);
					let t143 = splat(x5);
					let t144: R<1> = R([vcneq_u32(t142[0], t143[0])]);
					let t145: R<1> = R([vorrq_u32(t141[0], t144[0])]);
					let t146: R<1> = R([vandq_u32(live[0], t145[0])]);
					{
						res = R([vbslq_u32(t146[0], t85[0], res[0])]);
						live = R([vbicq_u32(live[0], t146[0])]);
					}
					if any(&live) {
						let t147: R<1> = R([vcneq_u32(x10[0], t85[0])]);
						let t148: R<1> = R([vandq_u32(live[0], t147[0])]);
						let mut t149: R<1> = t147;
						if any(&t148) {
							let t150: R<1>;
							let t151 = bits(&t148);
							if t151.count_ones() <= 2 {
								let t152 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
								let mut t153 = [0u32; 8];
								let mut t154 = t151;
								while t154 != 0 {
									let j = t154.trailing_zeros() as usize;
									t154 &= t154 - 1;
									let t155 = if0ed75b927b07bcc(l, lid0, splat(u32::MAX), x0, t152[j]);
									t153[j] = if t155 { u32::MAX } else { 0 };
								}
								t150 = core::mem::transmute::<[u32; 8], R<1>>(t153);
							} else {
								let t156 = splat64(x0 as usize as u64);
								t150 = ie8d2e14df6c802c5(l, lid0, t148, t156, x7);
							}
							t149 = R([vbslq_u32(t148[0], t150[0], t149[0])]);
						}
						let t157: R<1> = R([vandq_u32(live[0], t149[0])]);
						let mut t158: R<1> = t149;
						if any(&t157) {
							let t159: R<1>;
							let t160 = bits(&t157);
							if t160.count_ones() <= 2 {
								let t161 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
								let mut t162 = [0u32; 8];
								let mut t163 = t160;
								while t163 != 0 {
									let j = t163.trailing_zeros() as usize;
									t163 &= t163 - 1;
									let t164 = i57b7276913479113(l, lid0, splat(u32::MAX), x0, t161[j]);
									t162[j] = if t164 { u32::MAX } else { 0 };
								}
								t159 = core::mem::transmute::<[u32; 8], R<1>>(t162);
							} else {
								t159 = i44a1e57209d3f4f7(l, lid0, t157, x0, x6);
							}
							let t165: R<1> = R([vmvnq_u32(t159[0])]);
							t158 = R([vbslq_u32(t157[0], t165[0], t158[0])]);
						}
						let t166: R<1> = R([vandq_u32(live[0], t158[0])]);
						if any(&t166) {
							let t167: R<1>;
							let t168 = bits(&t166);
							if t168.count_ones() <= 2 {
								let t169 = core::mem::transmute::<R<1>, [u32; 8]>(x10);
								let mut t170 = [0u32; 8];
								let mut t171 = t168;
								while t171 != 0 {
									let j = t171.trailing_zeros() as usize;
									t171 &= t171 - 1;
									let t172 = i096e30986a79374c(l, lid0, splat(u32::MAX), x1, t169[j], 7u32);
									t170[j] = t172;
								}
								t167 = core::mem::transmute::<[u32; 8], R<1>>(t170);
							} else {
								let t173 = splat64(x1 as usize as u64);
								t167 = i5fc9e3d704c246fd(l, lid0, t166, t173, x10, 7u32);
							}
							x11 = t167;
							let t174: R<1> = R([vceqq_u32(x11[0], t85[0])]);
							let mut t175 = Z1;
							let t176: R<1> = R([vandq_u32(t166[0], t174[0])]);
							let t177: R<1> = R([vbicq_u32(t166[0], t174[0])]);
							{
								t175 = R([vbslq_u32(t176[0], t85[0], t175[0])]);
							}
							if any(&t177) {
								let t178: R<1>;
								let t179 = bits(&t177);
								if t179.count_ones() <= 2 {
									let t180 = core::mem::transmute::<R<1>, [u32; 8]>(x11);
									let mut t181 = [0u32; 8];
									let mut t182 = t179;
									while t182 != 0 {
										let j = t182.trailing_zeros() as usize;
										t182 &= t182 - 1;
										let t183 = i096e30986a79374c(l, lid0, splat(u32::MAX), x1, t180[j], 4u32);
										t181[j] = t183;
									}
									t178 = core::mem::transmute::<[u32; 8], R<1>>(t181);
								} else {
									let t184 = splat64(x1 as usize as u64);
									t178 = i5fc9e3d704c246fd(l, lid0, t177, t184, x11, 4u32);
								}
								t175 = R([vbslq_u32(t177[0], t178[0], t175[0])]);
							}
							x12 = t175;
							let t185: R<1> = R([vceqq_u32(x12[0], t85[0])]);
							let t186: R<1> = R([vshlq_u32(x12[0], vdupq_n_s32(-3))]);
							let t187 = splat(x5);
							let t188: R<1> = R([vcneq_u32(t186[0], t187[0])]);
							let t189: R<1> = R([vorrq_u32(t185[0], t188[0])]);
							let t190: R<1> = R([vandq_u32(t166[0], t189[0])]);
							{
								let t191 = splat(4294967292u32);
								res = R([vbslq_u32(t190[0], t191[0], res[0])]);
								live = R([vbicq_u32(live[0], t190[0])]);
							}
						}
						if any(&live) {
							let t192: R<1> = R([vandq_u32(x8[0], vdupq_n_u32(7u32))]);
							res = R([vbslq_u32(live[0], t192[0], res[0])]);
							live = R([vbicq_u32(live[0], live[0])]);
						}
					}
				}
			}
		}
	}
	res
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

/// `wv_proposer`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2e99c03d4adf9ab0(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: &mut R<1>, x3: &mut R<1>) -> R<1> {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let [mut x4, mut x5, mut x6, mut x9] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i93e19698855619d2(l, lid0, live, x0b, x0i, x1);
	(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t0[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
	let t1 = Z1;
	(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t1[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
	let t2 = iota(x0i);
	let t3 = ix_on(live, t2);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 144);
	let t5 = splat(12u32);
	let t6: R<1> = R([vaddq_u32(x1[0], t5[0])]);
	let t7: R<1> = R([t6[0]]);
	let t8 = t4 + cat_w(t7, Z1);
	let t9 = lda_u32(t8, live);
	let t10 = splat(33423360u32);
	let t11: R<1> = R([vandq_u32(t9[0], t10[0])]);
	x4 = R([vshlq_u32(t11[0], vnegq_s32(vdupq_n_s32((17u32 & 31) as i32)))]);
	let t12 = splat(4294967295u32);
	x5 = t12;
	x6 = x1;
	let t13 = ix_on(live, t2);
	let t14 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t13, 144);
	let t15 = ie3f59bb709e17b41(l, lid0, live, t14, x1);
	let t16 = splat(2u32);
	let t17: R<1> = R([vcneq_u32(t15[0], t16[0])]);
	let t18: R<1> = R([vceqq_u32(x4[0], t1[0])]);
	let t19: R<1> = R([vorrq_u32(t17[0], t18[0])]);
	let t20: R<1> = R([vbicq_u32(live[0], t19[0])]);
	let mut t21: R<1> = t19;
	if any(&t20) {
		let t22: R<1>;
		let t23 = bits(&t20);
		if t23.count_ones() <= 2 {
			let t24 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let mut t25 = [0u32; 8];
			let mut t26 = t23;
			while t26 != 0 {
				let j = t26.trailing_zeros() as usize;
				t26 &= t26 - 1;
				let t27 = id5b9587707a81144(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144)), t24[j]);
				t25[j] = vgetq_lane_u32::<0>(t27[0]);
			}
			t22 = core::mem::transmute::<[u32; 8], R<1>>(t25);
		} else {
			t22 = i00d639a3fc2f5c0b(l, lid0, t20, x0b, x0i, x1);
		}
		t21 = R([vbslq_u32(t20[0], t22[0], t21[0])]);
	}
	let t28: R<1> = R([vandq_u32(live[0], t21[0])]);
	{
		res = R([vbslq_u32(t28[0], t12[0], res[0])]);
		live = R([vbicq_u32(live[0], t28[0])]);
	}
	if any(&live) {
		let t29 = ix_on(live, t2);
		let t30 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t29, 144);
		let t31: R<1>;
		let t32 = bits(&live);
		if t32.count_ones() <= 2 {
			let t33 = core::mem::transmute::<R<2>, [u32; 16]>(t30);
			let t34 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let mut t35 = [0u32; 8];
			let mut t36 = t32;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				let t37 = ic5dbd219deeb38f0(l, lid0, splat(u32::MAX), ((t33[8 + j] as u64) << 32 | t33[j] as u64) as usize as *const u8, t34[j]);
				t35[j] = t37;
			}
			t31 = core::mem::transmute::<[u32; 8], R<1>>(t35);
		} else {
			t31 = iad5df55d7c5124bd(l, lid0, live, t30, x1);
		}
		let t38 = i9578202902f62476(l, lid0, live, x0b, x0i, t31, t12, t1, t1, t1, t12);
		x8 = 0u32;
		let mut t39 = live;
		loop {
			let t40: R<1> = R([vshlq_u32(x4[0], vnegq_s32(vdupq_n_s32((x8 & 31) as i32)))]);
			let t41: R<1> = R([vcneq_u32(t40[0], t1[0])]);
			let t42: R<1> = R([vandq_u32(vdupq_n_u32(if x8 < 8u32 { u32::MAX } else { 0 }), t41[0])]);
			t39 = R([vandq_u32(t39[0], t42[0])]);
			if !any(&t39) { break; }
			let mut t43 = Z1;
			let t44 = ix_on(t39, t2);
			let t45 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t44, 144);
			let t46: R<1>;
			let t47 = bits(&t39);
			if t47.count_ones() <= 2 {
				let t48 = core::mem::transmute::<R<2>, [u32; 16]>(t45);
				let t49 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
				let mut t50 = [0u32; 8];
				let mut t51 = t47;
				while t51 != 0 {
					let j = t51.trailing_zeros() as usize;
					t51 &= t51 - 1;
					let t52 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), ((t48[8 + j] as u64) << 32 | t48[j] as u64) as usize as *const u8, t49[j]);
					t50[j] = t52;
				}
				t46 = core::mem::transmute::<[u32; 8], R<1>>(t50);
			} else {
				t46 = i6b371e870e33c626(l, lid0, t39, t45, x6);
			}
			let t53 = splat(4u32);
			let t54: R<1> = R([vmulq_u32(t53[0], t46[0])]);
			let t55 = splat(8u32);
			let t56: R<1> = R([vaddq_u32(t55[0], t54[0])]);
			let t57: R<1> = R([vmulq_u32(t53[0], t56[0])]);
			let t58: R<1> = R([vaddq_u32(x6[0], t57[0])]);
			x6 = R([vbslq_u32(t39[0], t58[0], x6[0])]);
			let t59: R<1> = R([vshlq_u32(x4[0], vnegq_s32(vdupq_n_s32((x8 & 31) as i32)))]);
			let t60 = splat(1u32);
			let t61: R<1> = R([vandq_u32(t59[0], t60[0])]);
			let t62: R<1> = R([vceqq_u32(t61[0], t1[0])]);
			let t63: R<1> = R([vbicq_u32(t39[0], t62[0])]);
			let mut t64: R<1> = t62;
			if any(&t63) {
				let t65: R<1>;
				let t66 = bits(&t63);
				if t66.count_ones() <= 2 {
					let t67 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
					let mut t68 = [0u32; 8];
					let mut t69 = t66;
					while t69 != 0 {
						let j = t69.trailing_zeros() as usize;
						t69 &= t69 - 1;
						let t70 = id5b9587707a81144(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144)), t67[j]);
						t68[j] = vgetq_lane_u32::<0>(t70[0]);
					}
					t65 = core::mem::transmute::<[u32; 8], R<1>>(t68);
				} else {
					t65 = i00d639a3fc2f5c0b(l, lid0, t63, x0b, x0i, x6);
				}
				t64 = R([vbslq_u32(t63[0], t65[0], t64[0])]);
			}
			let t71: R<1> = R([vandq_u32(t39[0], t64[0])]);
			if any(&t71) {
				t43 = R([vorrq_u32(t43[0], t71[0])]);
			}
			let t72: R<1> = R([vbicq_u32(vandq_u32(t39[0], live[0]), t43[0])]);
			if any(&t72) {
				let t73: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0], t60[0])]);
				(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t72[0], t73[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
				x9 = i93e19698855619d2(l, lid0, t72, t38.as_ptr() as *const u8, 0u32, x6);
				let t74: R<1> = R([vcltq_u32(x9[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
				let t75: R<1> = R([vandq_u32(t72[0], t74[0])]);
				{
					(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t75[0], x9[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
					x5 = R([vbslq_u32(t75[0], x6[0], x5[0])]);
				}
			}
			let t76: R<1> = R([vandq_u32(t39[0], live[0])]);
			let t77 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		res = R([vbslq_u32(live[0], x5[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `po_cols`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2e9ab732d7aaed49(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<1>, x3: R<2>, x4: &mut R<1>) -> R<1> {
	let mut x9: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x11, mut x12, mut x13] = [Z1; 7];
	let mut x10 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = Z1;
	x5 = t0;
	x6 = t0;
	x7 = t0;
	x8 = i7b01f2ac2bfbaf36(l, lid0, live, x0, x1b, x1i, x2);
	let t1 = splat(1u32);
	(*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t1[0], (*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0].0[0])]);
	x9 = 0u32;
	let mut t2 = live;
	loop {
		let t3 = splat(x9);
		let t4: R<1> = R([vcltq_u32(t3[0], x8[0])]);
		let t5 = splat(if x9 < 16u32 { u32::MAX } else { 0 });
		let t6: R<1> = R([vandq_u32(t4[0], t5[0])]);
		t2 = R([vandq_u32(t2[0], t6[0])]);
		if !any(&t2) { break; }
		x11 = icb81af459328f6f0(l, lid0, t2, x0, x1b, x1i, x2, x9, &mut x10);
		let t7 = splat(4u32);
		let t8: R<1> = R([vceqq_u32(x11[0], t7[0])]);
		let t9 = splat(5u32);
		let t10: R<1> = R([vceqq_u32(x11[0], t9[0])]);
		let t11: R<1> = R([vorrq_u32(t8[0], t10[0])]);
		let t12: R<1> = R([vandq_u32(t2[0], t11[0])]);
		{
			let t13 = splat(1u32.wrapping_shl(x9 as u32));
			let t14: R<1> = R([vorrq_u32(x5[0], t13[0])]);
			x5 = R([vbslq_u32(t12[0], t14[0], x5[0])]);
		}
		let t15: R<1> = R([vbicq_u32(t2[0], t11[0])]);
		if any(&t15) {
			let t16: R<1> = R([vceqq_u32(x11[0], t1[0])]);
			let t17: R<1> = R([vandq_u32(t15[0], t16[0])]);
			let mut t18: R<1> = t16;
			if any(&t17) {
				let t19 = i2a3e1b41756e1d31(l, lid0, t17, x0, x1b, x1i, x10, x3);
				t18 = R([vbslq_u32(t17[0], t19[0], t18[0])]);
			}
			let t20: R<1> = R([vandq_u32(t15[0], t18[0])]);
			{
				let t21 = splat(1u32.wrapping_shl(x9 as u32));
				let t22: R<1> = R([vorrq_u32(x5[0], t21[0])]);
				x5 = R([vbslq_u32(t20[0], t22[0], x5[0])]);
			}
			let t23: R<1> = R([vbicq_u32(t15[0], t18[0])]);
			{
				let t24: R<1> = R([vceqq_u32(x11[0], t1[0])]);
				let t25: R<1> = R([vandq_u32(t23[0], t24[0])]);
				{
					(*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t25[0], t0[0], (*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0].0[0])]);
				}
				let t26: R<1> = R([vbicq_u32(t23[0], t24[0])]);
				{
					let t27 = splat(6u32);
					let t28: R<1> = R([vceqq_u32(x11[0], t27[0])]);
					let t29: R<1> = R([vandq_u32(t26[0], t28[0])]);
					{
						let t30 = splat(1u32.wrapping_shl(x9 as u32));
						let t31: R<1> = R([vorrq_u32(x6[0], t30[0])]);
						x6 = R([vbslq_u32(t29[0], t31[0], x6[0])]);
					}
					let t32: R<1> = R([vbicq_u32(t26[0], t28[0])]);
					{
						let t33: R<1> = R([vceqq_u32(x11[0], t0[0])]);
						let t34 = splat(x9.wrapping_add(1u32));
						let t35: R<1> = R([vcltq_u32(t34[0], x8[0])]);
						let t36: R<1> = R([vandq_u32(t33[0], t35[0])]);
						let t37: R<1> = R([vandq_u32(t32[0], t36[0])]);
						{
							x7 = R([vbslq_u32(t37[0], t1[0], x7[0])]);
						}
					}
				}
			}
		}
		let t38: R<1> = R([vandq_u32(t2[0], live[0])]);
		let t39 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	let t40 = i8685deecc548af0a(l, lid0, live, x0, x1b, x1i, x2);
	let t41 = iota(x1i);
	let t42 = ix_on(live, t41);
	let t43 = ld_u64(x1b as *const u8, t42, 128);
	let t44 = i3101405974d17494(l, lid0, live, t43, 27u32);
	let t45 = eq64(t40, t44);
	let t46: R<1> = R([vandq_u32(live[0], t45[0])]);
	if any(&t46) {
		let t47: R<1> = R([vceqq_u32(x7[0], t0[0])]);
		let t48: R<1> = R([vandq_u32(t46[0], t47[0])]);
		let mut t49: R<1> = t47;
		if any(&t48) {
			let t50 = ix_on(t48, t41);
			let t51 = ld_u64(x1b as *const u8, t50, 128);
			let t52 = i9c16d0930b1dc95d(l, lid0, t48, x0, x1b, x1i, x2);
			let t53 = ic30c50c8b55f097b(l, lid0, t48, t51, t52, x8, x5, x6, &mut x12);
			let t54 = splat(4294967295u32);
			let t55: R<1> = R([vcneq_u32(t53[0], t54[0])]);
			t49 = R([vbslq_u32(t48[0], t55[0], t49[0])]);
		}
		let mut t56 = Z1;
		let t57: R<1> = R([vandq_u32(t46[0], t49[0])]);
		let t58: R<1> = R([vbicq_u32(t46[0], t49[0])]);
		{
			t56 = R([vbslq_u32(t57[0], t1[0], t56[0])]);
		}
		{
			t56 = R([vbslq_u32(t58[0], t0[0], t56[0])]);
		}
		(*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t46[0], t56[0], (*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0].0[0])]);
	}
	x13 = i6c1637656712ba25(l, lid0, live, x0, x1b, x1i, x2, x3);
	let t59 = splat(2u32);
	let t60: R<1> = R([vcneq_u32(x13[0], t59[0])]);
	let t61: R<1> = R([vandq_u32(live[0], t60[0])]);
	{
		(*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t61[0], x13[0], (*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0].0[0])]);
	}
	res = x5;
	return res;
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

/// `merge_encplan_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2eb1f395379c12f5(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = i25387e31e9d877d6(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = i69f60da5feb217b2(l, lid0, live, t12, (t11.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t15 = ibb398414e703c345(l, lid0, live, t13.as_ptr());
		let t16 = ice8caa1ae42aa2e5(l, lid0, live, t14, t11.as_ptr(), t15);
		let t17 = id7694b18c1ef7a03(l, lid0, live, t11.as_ptr(), t13.as_ptr(), x13, t16.as_ptr());
		ief39eaf41f7ed303(l, lid0, live, t17.as_ptr(), x13, arg5);
	}
}

/// `wv_doc`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2ee4e9086b3243d5(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: *const u8, x4: *const u8) -> [[u8; 176]; 8] {
	let mut x5 = [[0u8; 176]; 8];
	let mut live = k;
	let mut res: [[u8; 176]; 8] = [[0u8; 176]; 8];
	if !any(&live) { return res; }
	let t0: u32 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x2).wrapping_add(1u32))) as u64) as usize) as *const u64).read_unaligned() as u32;
	let t1 = i23fa898e87babca6(l, lid0, live, x0, t0);
	let t2: u32 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x2).wrapping_add(2u32))) as u64) as usize) as *const u64).read_unaligned() as u32;
	let t3 = i23fa898e87babca6(l, lid0, live, x0, t2);
	let t4: u32 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x2).wrapping_add(3u32))) as u64) as usize) as *const u64).read_unaligned() as u32;
	let t5 = i23fa898e87babca6(l, lid0, live, x0, t4);
	let t6: u64 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x2).wrapping_add(4u32))) as u64) as usize) as *const u64).read_unaligned();
	let t7: u64 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x2).wrapping_add(6u32))) as u64) as usize) as *const u64).read_unaligned();
	let t8: u64 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x2).wrapping_add(7u32))) as u64) as usize) as *const u64).read_unaligned();
	let t9 = i97a15a2d241c17f2(l, lid0, live, t1, t6, t3, t7, t8, t5, x3);
	let t10 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t10[j] != 0 { core::ptr::copy(((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176)), ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176)) as *mut u8, 176); } }
	let t11 = splat64(x4 as usize as u64);
	let t12 = iota(0u32);
	let t13 = words1(t12);
	stj_u64(live, t11, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t13[j] as usize * 176));
	for j in 0..8 { { res[j] = (((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176)) as *const [u8; 176]).read_unaligned(); } }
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

