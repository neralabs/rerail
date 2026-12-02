//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `ic_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d8e22c89f7a3c7c(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<2> {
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
				let t12 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
				let mut t13 = [0u32; 32];
				let mut t14 = t11;
				while t14 != 0 {
					let j = t14.trailing_zeros() as usize;
					t14 &= t14 - 1;
					let t15 = i9f64ced9b7cb9384(l, lid0, splat(u32::MAX), ((t12[16 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8);
					let t16: u64 = t15 as usize as u64;
					t13[j] = t16 as u32;
					t13[16 + j] = (t16 >> 32) as u32;
				}
				t10 = core::mem::transmute::<[u32; 32], R<2>>(t13);
			} else {
				t10 = iebac7ddb61a85bb8(l, lid0, t9, x0);
			}
			let t17: R<1> = R([x1[0]]);
			let t18: R<1> = R([x3[0]]);
			let t19 = cat_w(t17, Z1) * cat_w(t18, Z1);
			let t20: R<2>;
			let t21 = bits(&t9);
			if t21.count_ones() <= 2 {
				let t22 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
				let mut t23 = [0u32; 32];
				let mut t24 = t21;
				while t24 != 0 {
					let j = t24.trailing_zeros() as usize;
					t24 &= t24 - 1;
					let t25 = i889334a4d0167dda(l, lid0, splat(u32::MAX), t22[j]);
					let t26: u64 = t25;
					t23[j] = t26 as u32;
					t23[16 + j] = (t26 >> 32) as u32;
				}
				t20 = core::mem::transmute::<[u32; 32], R<2>>(t23);
			} else {
				t20 = i5ea57dfc800e1234(l, lid0, t9, x3);
			}
			let t27: R<2>;
			let t28 = bits(&t9);
			if t28.count_ones() <= 2 {
				let t29 = core::mem::transmute::<R<2>, [u32; 32]>(t10);
				let t30 = core::mem::transmute::<R<2>, [u32; 32]>(t19);
				let t31 = core::mem::transmute::<R<2>, [u32; 32]>(t20);
				let mut t32 = [0u32; 32];
				let mut t33 = t28;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					let t34 = i8c3f977d400ef2df(l, lid0, splat(u32::MAX), ((t29[16 + j] as u64) << 32 | t29[j] as u64) as usize as *const u8, (t30[16 + j] as u64) << 32 | t30[j] as u64, (t31[16 + j] as u64) << 32 | t31[j] as u64);
					let t35: u64 = t34;
					t32[j] = t35 as u32;
					t32[16 + j] = (t35 >> 32) as u32;
				}
				t27 = core::mem::transmute::<[u32; 32], R<2>>(t32);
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
						let t47 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
						let t48 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
						let mut t49 = [0u32; 16];
						let mut t50 = t46;
						while t50 != 0 {
							let j = t50.trailing_zeros() as usize;
							t50 &= t50 - 1;
							let t51 = i17b04bd68410dd2f(l, lid0, splat(u32::MAX), ((t47[16 + j] as u64) << 32 | t47[j] as u64) as usize as *const u8, t48[j]);
							t49[j] = t51;
						}
						t45 = core::mem::transmute::<[u32; 16], R<1>>(t49);
					} else {
						t45 = i9093d58b20966ed4(l, lid0, t41, x0, x8);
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
					let t57 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
					let mut t58 = [0u32; 32];
					let mut t59 = t56;
					while t59 != 0 {
						let j = t59.trailing_zeros() as usize;
						t59 &= t59 - 1;
						let t60 = i9f64ced9b7cb9384(l, lid0, splat(u32::MAX), ((t57[16 + j] as u64) << 32 | t57[j] as u64) as usize as *const u8);
						let t61: u64 = t60 as usize as u64;
						t58[j] = t61 as u32;
						t58[16 + j] = (t61 >> 32) as u32;
					}
					t55 = core::mem::transmute::<[u32; 32], R<2>>(t58);
				} else {
					t55 = iebac7ddb61a85bb8(l, lid0, t39, x0);
				}
				let t62: R<1> = R([x6[0]]);
				let t63: R<1> = R([x3[0]]);
				let t64 = cat_w(t62, Z1) * cat_w(t63, Z1);
				let t65: R<2>;
				let t66 = bits(&t39);
				if t66.count_ones() <= 2 {
					let t67 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
					let mut t68 = [0u32; 32];
					let mut t69 = t66;
					while t69 != 0 {
						let j = t69.trailing_zeros() as usize;
						t69 &= t69 - 1;
						let t70 = i889334a4d0167dda(l, lid0, splat(u32::MAX), t67[j]);
						let t71: u64 = t70;
						t68[j] = t71 as u32;
						t68[16 + j] = (t71 >> 32) as u32;
					}
					t65 = core::mem::transmute::<[u32; 32], R<2>>(t68);
				} else {
					t65 = i5ea57dfc800e1234(l, lid0, t39, x3);
				}
				let t72: R<2>;
				let t73 = bits(&t39);
				if t73.count_ones() <= 2 {
					let t74 = core::mem::transmute::<R<2>, [u32; 32]>(t55);
					let t75 = core::mem::transmute::<R<2>, [u32; 32]>(t64);
					let t76 = core::mem::transmute::<R<2>, [u32; 32]>(t65);
					let mut t77 = [0u32; 32];
					let mut t78 = t73;
					while t78 != 0 {
						let j = t78.trailing_zeros() as usize;
						t78 &= t78 - 1;
						let t79 = i8c3f977d400ef2df(l, lid0, splat(u32::MAX), ((t74[16 + j] as u64) << 32 | t74[j] as u64) as usize as *const u8, (t75[16 + j] as u64) << 32 | t75[j] as u64, (t76[16 + j] as u64) << 32 | t76[j] as u64);
						let t80: u64 = t79;
						t77[j] = t80 as u32;
						t77[16 + j] = (t80 >> 32) as u32;
					}
					t72 = core::mem::transmute::<[u32; 32], R<2>>(t77);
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
							let t92 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
							let mut t93 = [0u32; 32];
							let mut t94 = t91;
							while t94 != 0 {
								let j = t94.trailing_zeros() as usize;
								t94 &= t94 - 1;
								let t95 = i9f64ced9b7cb9384(l, lid0, splat(u32::MAX), ((t92[16 + j] as u64) << 32 | t92[j] as u64) as usize as *const u8);
								let t96: u64 = t95 as usize as u64;
								t93[j] = t96 as u32;
								t93[16 + j] = (t96 >> 32) as u32;
							}
							t90 = core::mem::transmute::<[u32; 32], R<2>>(t93);
						} else {
							t90 = iebac7ddb61a85bb8(l, lid0, t88, x0);
						}
						let t97: R<1> = R([x1[0]]);
						let t98: R<1> = R([x3[0]]);
						let t99 = cat_w(t97, Z1) * cat_w(t98, Z1);
						let t100: R<2>;
						let t101 = bits(&t88);
						if t101.count_ones() <= 2 {
							let t102 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
							let mut t103 = [0u32; 32];
							let mut t104 = t101;
							while t104 != 0 {
								let j = t104.trailing_zeros() as usize;
								t104 &= t104 - 1;
								let t105 = i889334a4d0167dda(l, lid0, splat(u32::MAX), t102[j]);
								let t106: u64 = t105;
								t103[j] = t106 as u32;
								t103[16 + j] = (t106 >> 32) as u32;
							}
							t100 = core::mem::transmute::<[u32; 32], R<2>>(t103);
						} else {
							t100 = i5ea57dfc800e1234(l, lid0, t88, x3);
						}
						let t107: R<2>;
						let t108 = bits(&t88);
						if t108.count_ones() <= 2 {
							let t109 = core::mem::transmute::<R<2>, [u32; 32]>(t90);
							let t110 = core::mem::transmute::<R<2>, [u32; 32]>(t99);
							let t111 = core::mem::transmute::<R<2>, [u32; 32]>(t100);
							let mut t112 = [0u32; 32];
							let mut t113 = t108;
							while t113 != 0 {
								let j = t113.trailing_zeros() as usize;
								t113 &= t113 - 1;
								let t114 = i8c3f977d400ef2df(l, lid0, splat(u32::MAX), ((t109[16 + j] as u64) << 32 | t109[j] as u64) as usize as *const u8, (t110[16 + j] as u64) << 32 | t110[j] as u64, (t111[16 + j] as u64) << 32 | t111[j] as u64);
								let t115: u64 = t114;
								t112[j] = t115 as u32;
								t112[16 + j] = (t115 >> 32) as u32;
							}
							t107 = core::mem::transmute::<[u32; 32], R<2>>(t112);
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
						let t120 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
						let t121 = core::mem::transmute::<R<2>, [u32; 32]>(t117);
						let mut t122 = [0u32; 32];
						let mut t123 = t119;
						while t123 != 0 {
							let j = t123.trailing_zeros() as usize;
							t123 &= t123 - 1;
							let t124 = ib8e16e74bc527b71(l, lid0, splat(u32::MAX), t120[j], ((t121[16 + j] as u64) << 32 | t121[j] as u64) as i64);
							let t125: u64 = t124 as u64;
							t122[j] = t125 as u32;
							t122[16 + j] = (t125 >> 32) as u32;
						}
						t118 = core::mem::transmute::<[u32; 32], R<2>>(t122);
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
							let t136 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
							let mut t137 = [0u32; 32];
							let mut t138 = t135;
							while t138 != 0 {
								let j = t138.trailing_zeros() as usize;
								t138 &= t138 - 1;
								let t139 = ibe3b12774145c74b(l, lid0, splat(u32::MAX), ((t136[16 + j] as u64) << 32 | t136[j] as u64) as usize as *const u8);
								let t140: u64 = t139 as usize as u64;
								t137[j] = t140 as u32;
								t137[16 + j] = (t140 >> 32) as u32;
							}
							t134 = core::mem::transmute::<[u32; 32], R<2>>(t137);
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
							let t146 = core::mem::transmute::<R<1>, [u32; 16]>(t143);
							let t147 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
							let mut t148 = [0u32; 32];
							let mut t149 = t145;
							while t149 != 0 {
								let j = t149.trailing_zeros() as usize;
								t149 &= t149 - 1;
								let t150 = i0923fb02808295b1(l, lid0, splat(u32::MAX), (t146[j] as usize).wrapping_mul(1) as u64, t147[j]);
								let t151: u64 = t150;
								t148[j] = t151 as u32;
								t148[16 + j] = (t151 >> 32) as u32;
							}
							t144 = core::mem::transmute::<[u32; 32], R<2>>(t148);
						} else {
							t144 = if7e741eac89b11f0(l, lid0, t133, core::ptr::null::<u8>(), t143, x3);
						}
						x12 = t144 * splat64(64u64);
						let t152: R<1> = R([x11[0]]);
						let t153: R<1> = R([x3[0]]);
						let t154 = cat_w(t152, Z1) * cat_w(t153, Z1);
						let t155: R<2>;
						let t156 = bits(&t133);
						if t156.count_ones() <= 2 {
							let t157 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
							let mut t158 = [0u32; 32];
							let mut t159 = t156;
							while t159 != 0 {
								let j = t159.trailing_zeros() as usize;
								t159 &= t159 - 1;
								let t160 = i889334a4d0167dda(l, lid0, splat(u32::MAX), t157[j]);
								let t161: u64 = t160;
								t158[j] = t161 as u32;
								t158[16 + j] = (t161 >> 32) as u32;
							}
							t155 = core::mem::transmute::<[u32; 32], R<2>>(t158);
						} else {
							t155 = i5ea57dfc800e1234(l, lid0, t133, x3);
						}
						let t162: R<2>;
						let t163 = bits(&t133);
						if t163.count_ones() <= 2 {
							let t164 = core::mem::transmute::<R<2>, [u32; 32]>(x10);
							let t165 = core::mem::transmute::<R<2>, [u32; 32]>(t154);
							let t166 = core::mem::transmute::<R<2>, [u32; 32]>(t155);
							let mut t167 = [0u32; 32];
							let mut t168 = t163;
							while t168 != 0 {
								let j = t168.trailing_zeros() as usize;
								t168 &= t168 - 1;
								let t169 = i8c3f977d400ef2df(l, lid0, splat(u32::MAX), ((t164[16 + j] as u64) << 32 | t164[j] as u64) as usize as *const u8, (t165[16 + j] as u64) << 32 | t165[j] as u64, (t166[16 + j] as u64) << 32 | t166[j] as u64);
								let t170: u64 = t169;
								t167[j] = t170 as u32;
								t167[16 + j] = (t170 >> 32) as u32;
							}
							t162 = core::mem::transmute::<[u32; 32], R<2>>(t167);
						} else {
							t162 = i800022d4b7c7e079(l, lid0, t133, x10, t154, t155);
						}
						x13 = t162;
						let t171: R<1> = R([x11[0]]);
						let t172: R<1> = R([x4[0]]);
						let t173 = cat_w(t171, Z1) * cat_w(t172, Z1);
						let t174 = x12 + t173;
						let t175: R<2>;
						let t176 = bits(&t133);
						if t176.count_ones() <= 2 {
							let t177 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
							let mut t178 = [0u32; 32];
							let mut t179 = t176;
							while t179 != 0 {
								let j = t179.trailing_zeros() as usize;
								t179 &= t179 - 1;
								let t180 = i889334a4d0167dda(l, lid0, splat(u32::MAX), t177[j]);
								let t181: u64 = t180;
								t178[j] = t181 as u32;
								t178[16 + j] = (t181 >> 32) as u32;
							}
							t175 = core::mem::transmute::<[u32; 32], R<2>>(t178);
						} else {
							t175 = i5ea57dfc800e1234(l, lid0, t133, x4);
						}
						let t182: R<2>;
						let t183 = bits(&t133);
						if t183.count_ones() <= 2 {
							let t184 = core::mem::transmute::<R<2>, [u32; 32]>(x10);
							let t185 = core::mem::transmute::<R<2>, [u32; 32]>(t174);
							let t186 = core::mem::transmute::<R<2>, [u32; 32]>(t175);
							let mut t187 = [0u32; 32];
							let mut t188 = t183;
							while t188 != 0 {
								let j = t188.trailing_zeros() as usize;
								t188 &= t188 - 1;
								let t189 = i8c3f977d400ef2df(l, lid0, splat(u32::MAX), ((t184[16 + j] as u64) << 32 | t184[j] as u64) as usize as *const u8, (t185[16 + j] as u64) << 32 | t185[j] as u64, (t186[16 + j] as u64) << 32 | t186[j] as u64);
								let t190: u64 = t189;
								t187[j] = t190 as u32;
								t187[16 + j] = (t190 >> 32) as u32;
							}
							t182 = core::mem::transmute::<[u32; 32], R<2>>(t187);
						} else {
							t182 = i800022d4b7c7e079(l, lid0, t133, x10, t174, t175);
						}
						x14 = t182;
						let t191 = splat(127u32);
						x15 = R([vandq_u32(x14[0], t191[0])]);
						let t192: R<2>;
						let t193 = bits(&t133);
						if t193.count_ones() <= 2 {
							let t194 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
							let mut t195 = [0u32; 32];
							let mut t196 = t193;
							while t196 != 0 {
								let j = t196.trailing_zeros() as usize;
								t196 &= t196 - 1;
								let t197 = i9f64ced9b7cb9384(l, lid0, splat(u32::MAX), ((t194[16 + j] as u64) << 32 | t194[j] as u64) as usize as *const u8);
								let t198: u64 = t197 as usize as u64;
								t195[j] = t198 as u32;
								t195[16 + j] = (t198 >> 32) as u32;
							}
							t192 = core::mem::transmute::<[u32; 32], R<2>>(t195);
						} else {
							t192 = iebac7ddb61a85bb8(l, lid0, t133, x0);
						}
						let t199 = shr64(x14, 7u64 as u32);
						let t200: R<1> = R([vandq_u32(x1[0], t191[0])]);
						let t201: R<1> = R([t200[0]]);
						let t202: R<1> = R([x15[0]]);
						let t203 = cat_w(t201, Z1) * cat_w(t202, Z1);
						let t204 = t199 + t203;
						let t205: R<2>;
						let t206 = bits(&t133);
						if t206.count_ones() <= 2 {
							let t207 = core::mem::transmute::<R<1>, [u32; 16]>(x15);
							let mut t208 = [0u32; 32];
							let mut t209 = t206;
							while t209 != 0 {
								let j = t209.trailing_zeros() as usize;
								t209 &= t209 - 1;
								let t210 = i889334a4d0167dda(l, lid0, splat(u32::MAX), t207[j]);
								let t211: u64 = t210;
								t208[j] = t211 as u32;
								t208[16 + j] = (t211 >> 32) as u32;
							}
							t205 = core::mem::transmute::<[u32; 32], R<2>>(t208);
						} else {
							t205 = i5ea57dfc800e1234(l, lid0, t133, x15);
						}
						let t212: R<2>;
						let t213 = bits(&t133);
						if t213.count_ones() <= 2 {
							let t214 = core::mem::transmute::<R<2>, [u32; 32]>(t192);
							let t215 = core::mem::transmute::<R<2>, [u32; 32]>(t204);
							let t216 = core::mem::transmute::<R<2>, [u32; 32]>(t205);
							let mut t217 = [0u32; 32];
							let mut t218 = t213;
							while t218 != 0 {
								let j = t218.trailing_zeros() as usize;
								t218 &= t218 - 1;
								let t219 = i8c3f977d400ef2df(l, lid0, splat(u32::MAX), ((t214[16 + j] as u64) << 32 | t214[j] as u64) as usize as *const u8, (t215[16 + j] as u64) << 32 | t215[j] as u64, (t216[16 + j] as u64) << 32 | t216[j] as u64);
								let t220: u64 = t219;
								t217[j] = t220 as u32;
								t217[16 + j] = (t220 >> 32) as u32;
							}
							t212 = core::mem::transmute::<[u32; 32], R<2>>(t217);
						} else {
							t212 = i800022d4b7c7e079(l, lid0, t133, t192, t204, t205);
						}
						x16 = t212;
						let t221 = x5 + x13;
						let t222 = t221 + x16;
						res = R(core::array::from_fn(|r| vbslq_u32(t133[0], t222[r], res[r])));
						live = R([vbicq_u32(live[0], t133[0])]);
					}
					if any(&live) {
						let t223: R<2>;
						let t224 = bits(&live);
						if t224.count_ones() <= 2 {
							let t225 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
							let mut t226 = [0u32; 32];
							let mut t227 = t224;
							while t227 != 0 {
								let j = t227.trailing_zeros() as usize;
								t227 &= t227 - 1;
								let t228 = i9f64ced9b7cb9384(l, lid0, splat(u32::MAX), ((t225[16 + j] as u64) << 32 | t225[j] as u64) as usize as *const u8);
								let t229: u64 = t228 as usize as u64;
								t226[j] = t229 as u32;
								t226[16 + j] = (t229 >> 32) as u32;
							}
							t223 = core::mem::transmute::<[u32; 32], R<2>>(t226);
						} else {
							t223 = iebac7ddb61a85bb8(l, lid0, live, x0);
						}
						let t230: R<1> = R([x1[0]]);
						let t231: R<1> = R([x4[0]]);
						let t232 = cat_w(t230, Z1) * cat_w(t231, Z1);
						let t233: R<2>;
						let t234 = bits(&live);
						if t234.count_ones() <= 2 {
							let t235 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
							let mut t236 = [0u32; 32];
							let mut t237 = t234;
							while t237 != 0 {
								let j = t237.trailing_zeros() as usize;
								t237 &= t237 - 1;
								let t238 = i889334a4d0167dda(l, lid0, splat(u32::MAX), t235[j]);
								let t239: u64 = t238;
								t236[j] = t239 as u32;
								t236[16 + j] = (t239 >> 32) as u32;
							}
							t233 = core::mem::transmute::<[u32; 32], R<2>>(t236);
						} else {
							t233 = i5ea57dfc800e1234(l, lid0, live, x4);
						}
						let t240: R<2>;
						let t241 = bits(&live);
						if t241.count_ones() <= 2 {
							let t242 = core::mem::transmute::<R<2>, [u32; 32]>(t223);
							let t243 = core::mem::transmute::<R<2>, [u32; 32]>(t232);
							let t244 = core::mem::transmute::<R<2>, [u32; 32]>(t233);
							let mut t245 = [0u32; 32];
							let mut t246 = t241;
							while t246 != 0 {
								let j = t246.trailing_zeros() as usize;
								t246 &= t246 - 1;
								let t247 = i8c3f977d400ef2df(l, lid0, splat(u32::MAX), ((t242[16 + j] as u64) << 32 | t242[j] as u64) as usize as *const u8, (t243[16 + j] as u64) << 32 | t243[j] as u64, (t244[16 + j] as u64) << 32 | t244[j] as u64);
								let t248: u64 = t247;
								t245[j] = t248 as u32;
								t245[16 + j] = (t248 >> 32) as u32;
							}
							t240 = core::mem::transmute::<[u32; 32], R<2>>(t245);
						} else {
							t240 = i800022d4b7c7e079(l, lid0, live, t223, t232, t233);
						}
						x17 = t240;
						let t249: R<2>;
						let t250 = bits(&live);
						if t250.count_ones() <= 2 {
							let t251 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
							let mut t252 = [0u32; 32];
							let mut t253 = t250;
							while t253 != 0 {
								let j = t253.trailing_zeros() as usize;
								t253 &= t253 - 1;
								let t254 = ibe3b12774145c74b(l, lid0, splat(u32::MAX), ((t251[16 + j] as u64) << 32 | t251[j] as u64) as usize as *const u8);
								let t255: u64 = t254 as usize as u64;
								t252[j] = t255 as u32;
								t252[16 + j] = (t255 >> 32) as u32;
							}
							t249 = core::mem::transmute::<[u32; 32], R<2>>(t252);
						} else {
							t249 = ibb3056cac68f2731(l, lid0, live, x0);
						}
						let t256: R<1> = R([x3[0]]);
						let t257 = x17 * cat_w(t256, Z1);
						let t258: R<2>;
						let t259 = bits(&live);
						if t259.count_ones() <= 2 {
							let t260 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
							let mut t261 = [0u32; 32];
							let mut t262 = t259;
							while t262 != 0 {
								let j = t262.trailing_zeros() as usize;
								t262 &= t262 - 1;
								let t263 = i889334a4d0167dda(l, lid0, splat(u32::MAX), t260[j]);
								let t264: u64 = t263;
								t261[j] = t264 as u32;
								t261[16 + j] = (t264 >> 32) as u32;
							}
							t258 = core::mem::transmute::<[u32; 32], R<2>>(t261);
						} else {
							t258 = i5ea57dfc800e1234(l, lid0, live, x3);
						}
						let t265: R<2>;
						let t266 = bits(&live);
						if t266.count_ones() <= 2 {
							let t267 = core::mem::transmute::<R<2>, [u32; 32]>(t249);
							let t268 = core::mem::transmute::<R<2>, [u32; 32]>(t257);
							let t269 = core::mem::transmute::<R<2>, [u32; 32]>(t258);
							let mut t270 = [0u32; 32];
							let mut t271 = t266;
							while t271 != 0 {
								let j = t271.trailing_zeros() as usize;
								t271 &= t271 - 1;
								let t272 = i8c3f977d400ef2df(l, lid0, splat(u32::MAX), ((t267[16 + j] as u64) << 32 | t267[j] as u64) as usize as *const u8, (t268[16 + j] as u64) << 32 | t268[j] as u64, (t269[16 + j] as u64) << 32 | t269[j] as u64);
								let t273: u64 = t272;
								t270[j] = t273 as u32;
								t270[16 + j] = (t273 >> 32) as u32;
							}
							t265 = core::mem::transmute::<[u32; 32], R<2>>(t270);
						} else {
							t265 = i800022d4b7c7e079(l, lid0, live, t249, t257, t258);
						}
						let t274 = x5 + t265;
						res = R(core::array::from_fn(|r| vbslq_u32(live[0], t274[r], res[r])));
						live = R([vbicq_u32(live[0], live[0])]);
					}
				}
			}
		}
	}
	res
}

/// `house_probe_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4e08250c9b31b211(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `ukl_tg_reduce64`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4e10f74ab2c336b8(l: &Launch, lid0: u32, x0: u32, mut x1: R<2>, x2: u32, x3: u32, arg8_x4: *const u8) -> R<2> {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u64 = 0;
	let mut x10: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	x5 = x2 & 15u32;
	x6 = x2 >> 4;
	x7 = x3.checked_div(16u32).unwrap_or(0);
	x8 = 1u32;
	loop {
		if !(x8 < 16u32) { break; }
		let t0 = i662b0223043f9759(l, lid0, x1, x8);
		x1 = i0c8f0abfc36d3c6c(l, lid0, x0, x1, t0);
		x8 = x8.wrapping_shl(1u32 as u32);
	}
	if ((x7) <= (1u32)) {
		res = x1;
		return res;
	}
	if (((x5) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x5) as u64) || ((0u32) as u64) > ((x5) as u64 + 15))) {
	} else {
		let t1 = iota(x5);
		let t2 = Z1;
		let t3: R<1> = R([vceqq_u32(t1[0], t2[0])]);
		let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
		{
			let t5: R<1> = R([x1[0]]);
			let t6 = bits(&t4);
			if t6 != 0 {
			    let j = 31 - t6.leading_zeros() as usize;
			    (arg8_x4.wrapping_add((2u32.wrapping_mul(x6) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t5)[j]);
			}
			let t7 = shr64(x1, 32u64 as u32);
			let t8: R<1> = R([t7[0]]);
			let t9 = bits(&t4);
			if t9 != 0 {
			    let j = 31 - t9.leading_zeros() as usize;
			    (arg8_x4.wrapping_add((2u32.wrapping_mul(x6).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t8)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x9 = ((arg8_x4.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl(32u64 as u32) | ((arg8_x4.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64);
	x10 = 1u32;
	loop {
		if !(x10 < x7) { break; }
		let t10: u64 = ((arg8_x4.wrapping_add((2u32.wrapping_mul(x10).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl(32u64 as u32) | ((arg8_x4.wrapping_add((2u32.wrapping_mul(x10) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64);
		x9 = if46d1f2ab5c86547(l, lid0, x0, x9, t10);
		let t11 = x10;
		x10 = x10.wrapping_add(1u32);
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	res = splat64(x9);
	return res;
}

/// `k0_pass_docs_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4e4e09772ec9ec45(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = i57debe07090db760(l, lid0, live, arg0, x2);
	res = iedeb8262966b3b5c(l, lid0, live, t0);
	return res;
}

/// `rel_end`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ea0ba58beddf592(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i802454d4e888592b(l, lid0, live, x0);
	let t1 = i4fc4a558b1a67e64(l, lid0, live, x0, 0u32);
	res = R([vaddq_u32(t0[0], t1[0])]);
	return res;
}

/// `side_b`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ecaf2ebb6448d25(l: &Launch, lid0: u32, k: R<1>, arg2: *const u8) -> [u8; 8] {
	let mut x1_0: u32 = 0;
	let mut x1_4: u32 = 0;
	let mut live = k;
	let mut res: [u8; 8] = [0u8; 8];
	if !any(&live) { return res; }
	x1_0 = 0u32;
	x1_4 = 0u32;
	x1_0 = (arg2.wrapping_add(16usize) as *const u64).read_unaligned() as u32;
	x1_4 = (arg2.wrapping_add(24usize) as *const u64).read_unaligned() as u32;
	let mut t0 = [0u8; 8];
	(t0.as_mut_ptr().add(0) as *mut u32).write_unaligned(x1_0);
	(t0.as_mut_ptr().add(4) as *mut u32).write_unaligned(x1_4);
	res = (t0.as_ptr() as *const [u8; 8]).read_unaligned();
	return res;
}

/// `change_rows_header_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ed785b49774c94f(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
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
	x10 = x7.wrapping_add(x6.wrapping_sub(x9).wrapping_mul(16u32));
	let t0 = iota(x10);
	let t1 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2: R<1> = R([vcgeq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vmvnq_u32(t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5: R<1>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 16];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = core::mem::transmute::<[u32; 16], R<1>>(t7);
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
		if ((((((arg2.wrapping_add(56usize) as *const u32).read_unaligned()).wrapping_shr((0u32) as u32)) & (1u32))) != 0) {
			let t11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg2.wrapping_add(8usize) as *const u64).read_unaligned() as u32);
			i8173ce7b6f0c2fdd(l, lid0, live, t11, t12);
			let t13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t14 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t13, (t14.wrapping_add(24usize) as *const u64).read_unaligned());
		}
	}
}

/// `runs_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4f183bad7316eb74(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> i64 {
	let mut x3: u64 = 0;
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	x3 = (x0.wrapping_add((472u32.wrapping_add(8u32.wrapping_mul(x2)) as u64) as usize) as *const u64).read_unaligned();
	let t0: i64;
	if (((((x0.wrapping_add((((376u32).wrapping_add(x2)) as u64) as usize) as *const u8).read_unaligned()) as u32)) != (0u32)) {
		t0 = (x0.wrapping_add(x3.wrapping_add(8u32.wrapping_mul(x1) as u64) as usize) as *const i64).read_unaligned();
	} else {
		t0 = (x0.wrapping_add(x3.wrapping_add(4u32.wrapping_mul(x1) as u64) as usize) as *const i32).read_unaligned() as i64;
	}
	res = t0;
	return res;
}

/// `own_print`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4f339804fbc3438f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>, x3: R<2>, x4: R<1>) -> R<1> {
	let mut x6: u32 = 0;
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x5 = splat64(2685821657736338717u64);
	x6 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x6);
		let t2: R<1> = R([vcltq_u32(t1[0], x4[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3 = x3 + splat64((x6 as u64).wrapping_mul(4u64));
		let t4 = lda_u32(t3, t0);
		let t5: R<2>;
		let t6 = bits(&t0);
		if t6.count_ones() <= 2 {
			let t7 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let t8 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let t9 = core::mem::transmute::<R<1>, [u32; 16]>(t4);
			let mut t10 = [0u32; 32];
			let mut t11 = t6;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i7e5ffe48d8d65498(l, lid0, splat(u32::MAX), x0, t7[j], t8[j], t9[j]);
				t10[j] = vgetq_lane_u32::<0>(t12[0]);
				t10[16 + j] = vgetq_lane_u32::<0>(t12[1]);
			}
			t5 = core::mem::transmute::<[u32; 32], R<2>>(t10);
		} else {
			let t13 = splat64(x0 as usize as u64);
			t5 = ic3bf9e2590c16834(l, lid0, t0, t13, x1, x2, t4);
		}
		let t14 = x5 ^ t5;
		let t15 = t14 * splat64(15485907386658061715u64);
		x5 = R(core::array::from_fn(|r| vbslq_u32(t0[0], t15[r], x5[r])));
		let t16: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t17 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t18 = shr64(x5, 56u64 as u32);
	res = R([t18[0]]);
	return res;
}

/// `own_live`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4f64707a11e3fece(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3b: *const u8, x3i: u32, x4: R<1>) -> R<1> {
	let mut x7: u32 = 0;
	let mut x6 = Z1;
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iabe914117c9e64c2(l, lid0, live, x3b, x3i, x4);
	let t1: R<1> = R([vmvnq_u32(t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		x5 = i782abacecafa7970(l, lid0, live, x3b, x3i, x4);
		x6 = x1;
		let mut t4 = live;
		loop {
			let t5: R<1> = R([vcneq_u32(x6[0], x2[0])]);
			t4 = R([vandq_u32(t4[0], t5[0])]);
			if !any(&t4) { break; }
			let t6 = i134db8613b1ab0de(l, lid0, t4, x0, x6);
			let t7 = i5107a2f4904bd545(l, lid0, t4, t6.as_ptr() as *const u8, 0u32, x3b, x3i, x5, x4);
			let t8: R<1> = R([vandq_u32(t4[0], t7[0])]);
			{
				let t9 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t8[0], t9[0], res[0])]);
				live = R([vbicq_u32(live[0], t8[0])]);
			}
			let t10: R<1> = R([vandq_u32(t4[0], live[0])]);
			if any(&t10) {
				let t11 = iota(0u32);
				let t12 = ix_on(t10, t11);
				x6 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t12, 80);
			}
			let t13: R<1> = R([vandq_u32(t4[0], live[0])]);
			t4 = R([vandq_u32(t4[0], live[0])]);
		}
		if any(&live) {
			let t14 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t14[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `order_fences_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4f6e7ebdc759de23(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
	x10 = x7.wrapping_add(x6.wrapping_sub(x9).wrapping_mul(16u32));
	let t0 = iota(x10);
	let t1 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2: R<1> = R([vcgeq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vmvnq_u32(t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5: R<1>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 16];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = core::mem::transmute::<[u32; 16], R<1>>(t7);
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
		let t11 = ic2162f4df4cdfd21(l, lid0, live, arg0, arg1, arg2);
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t12: R<1>;
		if (4u32.wrapping_mul(64u32)) == 4u32 && ((x10.wrapping_mul(4u32).wrapping_mul(64u32).wrapping_add((t11.as_ptr().wrapping_add(120usize) as *const u32).read_unaligned())) as u64) + 15 * ((4u32.wrapping_mul(64u32)) as u64) <= u32::MAX as u64 && all(&live) {
			let t13 = (x12 as *const u8).add((x10.wrapping_mul(4u32).wrapping_mul(64u32).wrapping_add((t11.as_ptr().wrapping_add(120usize) as *const u32).read_unaligned()) as usize) * 1);
			t12 = R(core::array::from_fn(|r| vld1q_u32((t13 as *const u32).add(16 * r))));
		} else {
			let mut t14 = Z1;
			if ((x10.wrapping_mul(4u32).wrapping_mul(64u32).wrapping_add((t11.as_ptr().wrapping_add(120usize) as *const u32).read_unaligned())) as u64) + 15 * ((4u32.wrapping_mul(64u32)) as u64) <= u32::MAX as u64 && all(&live) {
				let t15 = (x12 as *const u8).add((x10.wrapping_mul(4u32).wrapping_mul(64u32).wrapping_add((t11.as_ptr().wrapping_add(120usize) as *const u32).read_unaligned()) as usize) * 1);
				let t16 = (4u32.wrapping_mul(64u32) as usize) * 1;
				t14 = ldj_u32(|j| t15.add(j * t16) as *const u8);
			} else {
				let t17: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(4u32).wrapping_mul(64u32).wrapping_add((t11.as_ptr().wrapping_add(120usize) as *const u32).read_unaligned())), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32.wrapping_mul(64u32)))]);
				let t18 = ix_on(live, t17);
				t14 = ld_u32(x12 as *const u8, t18, 1);
			}
			t12 = t14;
		}
		let t19: u32 = (t11.as_ptr().wrapping_add(80usize).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		let t20 = splat(t19);
		let t21 = i02beee025e17739f(l, lid0, live, t11.as_ptr(), t12, t20);
		let t22: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(8u32).wrapping_add((t11.as_ptr().wrapping_add(124usize) as *const u32).read_unaligned())), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32))]);
		let t23 = words1(t22);
		stj_u64(live, t21, |j| (x12 as *mut u8).add(t23[j] as usize * 1));
	}
}

/// `consolidate_digests_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4fa40c66adce8de2(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z1;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 15))) {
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
					i45ec392597444c18(l, lid0, arg0);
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
					let mut t9 = [0u32; 16];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = core::mem::transmute::<[u32; 16], R<1>>(t9);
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
						let mut t18 = [0u32; 16];
						let mut t19 = t17;
						while t19 != 0 {
							let j = t19.trailing_zeros() as usize;
							t19 &= t19 - 1;
							let t20: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t22: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24 = id7cd226a45c67ca2(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = id7cd226a45c67ca2(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = R([vbslq_u32(t14[0], t16[0], t13[0])]);
				}
				{
					t13 = R([vbslq_u32(t15[0], t1[0], t13[0])]);
				}
				let t30 = bits(&live);
				let t31 = core::mem::transmute::<R<1>, [u32; 16]>(t13);
				let mut t32 = t30;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					i64171258a33c2bed(l, lid0, x8, x3, t31[j]);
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

/// `clif_rel_len`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4fc4a558b1a67e64(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32) -> R<1> {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4 = Z1;
	let mut live = k;
	let mut res = Z1;
	x2 = 0u32;
	x2 = x1;
	x3 = x2.wrapping_add(40u32);
	x4 = ia453644f7f2680f4(l, lid0, live, x0, x3);
	res = x4;
	return res;
}

/// `sk_register`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4fcc8480e509d425(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<1> {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x2 = 32u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if x2 > 0u32 { u32::MAX } else { 0 });
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		let t2 = splat(32u32);
		let t3: R<1> = R([vmulq_u32(x1[0], t2[0])]);
		let t4 = splat(x2);
		let t5: R<1> = R([vaddq_u32(t3[0], t4[0])]);
		let t6 = splat(1u32);
		let t7: R<1> = R([vsubq_u32(t5[0], t6[0])]);
		let t8 = ix_on(t0, t7);
		let t9 = x0.wrapping_add(51536usize) as *const u32;
		let mut t10 = Z1;
		let t11 = words1(t8);
		t10 = ldj_u32(|j| t9.add(t11[j] as usize) as *const u8);
		let t12 = Z1;
		let t13: R<1> = R([vcgtq_u32(t10[0], t12[0])]);
		let t14: R<1> = R([vandq_u32(t0[0], t13[0])]);
		{
			let t15 = splat((x2 as u8) as u32);
			res = R([vbslq_u32(t14[0], t15[0], res[0])]);
			live = R([vbicq_u32(live[0], t14[0])]);
		}
		let t16: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t17 = x2;
		x2 = x2.wrapping_sub(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t18 = splat(0u8 as u32);
		res = R([vbslq_u32(live[0], t18[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `rr_next`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i503ec0dac976738b(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 25], x1: R<1>, x2: R<1>) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = (*x0)[1];
	x3 = iddff6e8696b0d798(l, lid0, live, t0, &mut (*((*x0)[4..].as_mut_ptr() as *mut [R<2>; 21])), x2);
	let t1 = (*x0)[1];
	let t2 = iddff6e8696b0d798(l, lid0, live, t1, &mut (*((*x0)[4..].as_mut_ptr() as *mut [R<2>; 21])), x1);
	let t3: R<1> = R([vcltq_u32(x3[0], t2[0])]);
	let mut t4 = Z1;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	{
		t4 = R([vbslq_u32(t5[0], x3[0], t4[0])]);
	}
	{
		let t7 = splat(4294967295u32);
		t4 = R([vbslq_u32(t6[0], t7[0], t4[0])]);
	}
	res = t4;
	return res;
}

/// `merge_xpasses_again_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i506a4c270ddd5ca8(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z1;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 15))) {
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
			x7 = 0u32;
			't4: loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				't5: {
					x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() == 0u32 { u32::MAX } else { 0 });
					if !((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32))) {
						let t7: R<1>;
						let t8 = bits(&live);
						let mut t9 = [0u32; 16];
						let mut t10 = t8;
						while t10 != 0 {
							let j = t10.trailing_zeros() as usize;
							t10 &= t10 - 1;
							let t11 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
							t9[j] = if t11 { u32::MAX } else { 0 };
						}
						t7 = core::mem::transmute::<[u32; 16], R<1>>(t9);
						t6 = t7;
					}
					let t12: R<1> = R([vandq_u32(t6[0], live[0])]);
					if any(&t12) {
						let t13 = bits(&live);
						let mut t14 = t13;
						while t14 != 0 {
							let j = t14.trailing_zeros() as usize;
							t14 &= t14 - 1;
							i64171258a33c2bed(l, lid0, x8, x3, 0u32);
						}
						break 't5;
					}
					let t15: R<1>;
					let t16 = bits(&live);
					let mut t17 = [0u32; 16];
					let mut t18 = t16;
					while t18 != 0 {
						let j = t18.trailing_zeros() as usize;
						t18 &= t18 - 1;
						let t19: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t20: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t21: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t22: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t23 = ifba18799eddc2af0(l, lid0, arg0, t19, t20, x3, t21, t22);
						t17[j] = if t23 { u32::MAX } else { 0 };
					}
					t15 = core::mem::transmute::<[u32; 16], R<1>>(t17);
					x10 = t15;
					let mut t24 = Z1;
					let t25: R<1> = R([vandq_u32(live[0], x10[0])]);
					let t26: R<1> = R([vbicq_u32(live[0], x10[0])]);
					{
						let t27 = splat(1u32);
						t24 = R([vbslq_u32(t25[0], t27[0], t24[0])]);
					}
					{
						t24 = R([vbslq_u32(t26[0], t1[0], t24[0])]);
					}
					let t28 = bits(&live);
					if t28 != 0 {
					    let j = 31 - t28.leading_zeros() as usize;
					    (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t24)[j]);
					}
					let t29: R<1> = R([vandq_u32(x10[0], live[0])]);
					if any(&t29) {
						(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
					}
					let mut t30 = Z1;
					let t31: R<1> = R([vandq_u32(live[0], x10[0])]);
					let t32: R<1> = R([vbicq_u32(live[0], x10[0])]);
					if any(&t31) {
						let t33: R<1>;
						let t34 = bits(&t31);
						if t34.count_ones() <= 2 {
							let mut t35 = [0u32; 16];
							let mut t36 = t34;
							while t36 != 0 {
								let j = t36.trailing_zeros() as usize;
								t36 &= t36 - 1;
								let t37: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
								let t38: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
								let t39: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t40: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t41 = i7c0636ff8476edc8(l, lid0, splat(u32::MAX), arg0, t37, t38, x3, t39, t40);
								t35[j] = t41;
							}
							t33 = core::mem::transmute::<[u32; 16], R<1>>(t35);
						} else {
							let t42: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t43: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t44: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t45: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t46 = i7c0636ff8476edc8(l, lid0, t31, arg0, t42, t43, x3, t44, t45);
							t33 = splat(t46);
						}
						t30 = R([vbslq_u32(t31[0], t33[0], t30[0])]);
					}
					{
						t30 = R([vbslq_u32(t32[0], t1[0], t30[0])]);
					}
					let t47 = bits(&live);
					let t48 = core::mem::transmute::<R<1>, [u32; 16]>(t30);
					let mut t49 = t47;
					while t49 != 0 {
						let j = t49.trailing_zeros() as usize;
						t49 &= t49 - 1;
						i64171258a33c2bed(l, lid0, x8, x3, t48[j]);
					}
				}
				let t50 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			let t51 = bits(&live);
			let mut t52 = t51;
			while t52 != 0 {
				let j = t52.trailing_zeros() as usize;
				t52 &= t52 - 1;
				i8a5db54fa690bdfb(l, lid0, arg5, x3);
			}
		}
	}
}

/// `digest_before`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i50e0d49614263c19(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>) -> R<2> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = iafa774092d0910a3(l, lid0, live, x0b, x0i);
	let t0: R<1> = R([vceqq_u32(x2[0], x3[0])]);
	let t1: R<1> = R([vandq_u32(live[0], t0[0])]);
	if any(&t1) {
		let t2 = iota(x1i);
		let t3 = ix_on(t1, t2);
		let t4 = ld_u64(x1b as *const u8, t3, 40);
		let t5 = ix_on(t1, t2);
		let t6 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t5, 40);
		let t7 = splat(64u32);
		let t8: R<1> = R([vaddq_u32(x3[0], t7[0])]);
		let t9 = splat(1u32);
		let t10: R<1> = R([vsubq_u32(t8[0], t9[0])]);
		let t11: R<1> = R([vshlq_u32(t10[0], vdupq_n_s32(-6))]);
		let t12 = splat(8u32);
		let t13: R<1> = R([vmulq_u32(t12[0], t11[0])]);
		let t14: R<1> = R([vaddq_u32(t6[0], t13[0])]);
		let t15: R<1> = R([t14[0]]);
		let t16 = t4 + cat_w(t15, Z1);
		let t17 = lda_u64(t16, t1);
		res = R(core::array::from_fn(|r| vbslq_u32(t1[0], t17[r], res[r])));
		live = R([vbicq_u32(live[0], t1[0])]);
	}
	if any(&live) {
		let t18 = iota(x1i);
		let t19 = ix_on(live, t18);
		let t20 = ld_u64(x1b as *const u8, t19, 40);
		let t21 = ix_on(live, t18);
		let t22 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t21, 40);
		let t23: R<1> = R([vshlq_u32(x2[0], vdupq_n_s32(-6))]);
		let t24 = splat(8u32);
		let t25: R<1> = R([vmulq_u32(t24[0], t23[0])]);
		let t26: R<1> = R([vaddq_u32(t22[0], t25[0])]);
		let t27: R<1> = R([t26[0]]);
		let t28 = t20 + cat_w(t27, Z1);
		let t29 = lda_u64(t28, live);
		let t30 = ix_on(live, t18);
		let t31 = ld_u64(x1b as *const u8, t30, 40);
		let t32 = ix_on(live, t18);
		let t33 = ld_u32(x1b.wrapping_add(8u64 as usize) as *const u8, t32, 40);
		let t34: R<1> = R([vmulq_u32(t24[0], x2[0])]);
		let t35: R<1> = R([vaddq_u32(t33[0], t34[0])]);
		let t36: R<1> = R([t35[0]]);
		let t37 = t31 + cat_w(t36, Z1);
		let t38 = lda_u64(t37, live);
		let t39 = t29 + t38;
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t39[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `member_kills`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5107a2f4904bd545(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<1>) -> R<1> {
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
		let t7 = i343e46ca725084db(l, lid0, t5, x0b, x0i, x1b, x1i, x3);
		let t8 = splat(0i32 as u32);
		let t9: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t7[0]), vreinterpretq_s32_u32(t8[0]))]);
		let t10: R<1> = R([vshrq_n_u32::<31>(t9[0])]);
		t4 = R([vbslq_u32(t5[0], t10[0], t4[0])]);
	}
	if any(&t6) {
		let t11 = idbd867a245bca7d3(l, lid0, t6, x0b, x0i, x2, x3);
		let t12: R<1> = R([vshrq_n_u32::<31>(t11[0])]);
		t4 = R([vbslq_u32(t6[0], t12[0], t4[0])]);
	}
	res = R([vtstq_u32(t4[0], t4[0])]);
	return res;
}

/// `replace_rows_replace_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i51499d663f91626f(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `phase_freeze`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5166cead32f7f180(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8) {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut live = k;
	if !any(&live) { return; }
	let t0 = i5d1e6755a9f85b05(l, lid0, live, x1);
	let t1 = i261e1876d75e3f4c(l, lid0, live, x0);
	if34c62a603e7e2dc(l, lid0, live, x1, t0, (a0.wrapping_add(48usize) as *const u8).read_unaligned() as u32, (t1.as_ptr() as *const u32).read_unaligned());
	let t2 = ib8f6ffb1bfcd4b89(l, lid0, live, x1);
	if34c62a603e7e2dc(l, lid0, live, x1, t2, 0u32, 0u32);
	let t3 = i5f24ed675e925d7d(l, lid0, live, x1);
	if34c62a603e7e2dc(l, lid0, live, x1, t3, 0u32, 0u32);
}

/// `delta_work`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i524ceb8a82eb5d04(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<2> {
	let [mut x1, mut x2] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = addrs_w(x0, live);
	x1 = ldj_u64(|j| (t0[j] as *const u8) as *const u8);
	let t1 = x0 + splat64(8u64);
	let t2: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(8u64 as u64 as usize));
	let t3 = x1 - splat64(1u64);
	let t4 = t3 * splat64(32u64);
	x2 = t1 + t4;
	let t5 = addrs_w(x2, live);
	let t6 = ne64(x1, splat64(0u64));
	let t7 = ldj_u32(|j| (t5[j] as *const u8) as *const u8);
	let t8 = splat(4294967295u32);
	let t9: R<1> = R([vceqq_u32(t7[0], t8[0])]);
	let t10: R<1> = R([vandq_u32(t6[0], t9[0])]);
	let mut t11 = Z2;
	let t12: R<1> = R([vandq_u32(live[0], t10[0])]);
	let t13: R<1> = R([vbicq_u32(live[0], t10[0])]);
	{
		let t14 = x2 + splat64(16u64);
		let t15: [usize; 16] = core::array::from_fn(|j| t5[j].wrapping_add(16u64 as u64 as usize));
		let t16 = ldj_u64(|j| (t15[j] as *const u8) as *const u8);
		let t17 = t16 + splat64(320u64);
		t11 = R(core::array::from_fn(|r| vbslq_u32(t12[0], t17[r], t11[r])));
	}
	{
		let t18 = splat64(0u64);
		t11 = R(core::array::from_fn(|r| vbslq_u32(t13[0], t18[r], t11[r])));
	}
	res = t11;
	return res;
}

/// `clif_bloom_hash`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i524dbc1ccc23b93c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: R<2>) -> R<2> {
	let mut x3: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20] = [Z1; 16];
	let [mut x4, mut x21, mut x22, mut x23, mut x24] = [Z2; 5];
	let mut live = k;
	let mut res = Z2;
	x3 = 0u32;
	x4 = splat64(0u64);
	x3 = x1;
	x4 = x2;
	x5 = R([x4[0]]);
	let t0 = shr64(x4, 32u64 as u32);
	x6 = R([t0[0]]);
	x7 = x6;
	let t1 = splat(18446744072069020081u64 as u32);
	x8 = R([vmulq_u32(x7[0], t1[0])]);
	x9 = R([veorq_u32(x5[0], x8[0])]);
	x10 = R([vshlq_u32(x9[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
	x11 = R([veorq_u32(x9[0], x10[0])]);
	let t2 = splat(18446744071661406827u64 as u32);
	x12 = R([vmulq_u32(x11[0], t2[0])]);
	x13 = R([vshlq_u32(x12[0], vnegq_s32(vdupq_n_s32((13u32 & 31) as i32)))]);
	x14 = R([veorq_u32(x12[0], x13[0])]);
	let t3 = splat(18446744072681074229u64 as u32);
	x15 = R([vmulq_u32(x14[0], t3[0])]);
	x16 = R([vshlq_u32(x15[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
	x17 = R([veorq_u32(x15[0], x16[0])]);
	let t4 = splat(668265263u32);
	x18 = R([vmulq_u32(x17[0], t4[0])]);
	x19 = R([vshlq_u32(x18[0], vnegq_s32(vdupq_n_s32((15u32 & 31) as i32)))]);
	x20 = R([veorq_u32(x18[0], x19[0])]);
	x21 = cat_w(lo(x17), Z1);
	x22 = cat_w(lo(x20), Z1);
	x23 = shl64(x22, 32u64 as u32);
	x24 = x23 | x21;
	res = x24;
	return res;
}

/// `ord_a1`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5251d5b53e91f8ab(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
    let a0: u32 = (x0.wrapping_add(108usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(132usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(120usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = iedb8ce0982f937db(l, lid0, live, a0);
	let t1: u32;
	if (((t0).checked_rem(2u32).unwrap_or(0)) == (0u32)) {
		t1 = a1;
	} else {
		t1 = a2;
	}
	res = t1;
	return res;
}

/// `atoms_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i53284a6378676c6b(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> [[u8; 16]; 16] {
	let mut x1_12: u32 = 0;
	let mut x1_8 = Z1;
	let mut x1_0 = Z2;
	let mut live = k;
	let mut res: [[u8; 16]; 16] = [[0u8; 16]; 16];
	if !any(&live) { return res; }
	x1_0 = splat64((0usize as *const u8) as usize as u64);
	let t0 = addrs_w(x1_0, live);
	x1_8 = Z1;
	x1_12 = 0u32;
	x1_0 = x0;
	let t1 = addrs_w(x1_0, live);
	let t2 = x0 + splat64(40u64);
	x1_8 = lda_u32(t2, live);
	let mut t3 = [[0u8; 16]; 16];
	let t4 = core::mem::transmute::<R<2>, [u32; 32]>(x1_0);
	let t5 = core::mem::transmute::<R<1>, [u32; 16]>(x1_8);
	for j in 0..16 { (t3[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t4[16 + j] as u64) << 32 | t4[j] as u64) as usize as *const u8); (t3[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t5[j]); (t3[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(x1_12); }
	for j in 0..16 { { res[j] = (((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `clif_f16_first_child`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i53c03162cf6633c4(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 21], x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i470fea5e6f80edb7(l, lid0, live, x0, &mut (*x1), x2);
	let t1 = splat(1u32);
	let t2: R<1> = R([vcgtq_u32(t0[0], t1[0])]);
	let mut t3 = Z1;
	let t4: R<1> = R([vandq_u32(live[0], t2[0])]);
	let t5: R<1> = R([vbicq_u32(live[0], t2[0])]);
	{
		let t6: R<1> = R([vaddq_u32(x2[0], t1[0])]);
		t3 = R([vbslq_u32(t4[0], t6[0], t3[0])]);
	}
	{
		let t7 = splat(4294967295u32);
		t3 = R([vbslq_u32(t5[0], t7[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `own_live`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i53c2d1a8e6c04246(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3b: *const u8, x3i: u32, x4: R<1>) -> R<1> {
	let mut x7: u32 = 0;
	let mut x6 = Z1;
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ice2c97a2e3df69ac(l, lid0, live, x3b, x3i, x4);
	let t1: R<1> = R([vmvnq_u32(t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		x5 = i65846f11cbc48745(l, lid0, live, x3b, x3i, x4);
		x6 = x1;
		let mut t4 = live;
		loop {
			let t5: R<1> = R([vcneq_u32(x6[0], x2[0])]);
			t4 = R([vandq_u32(t4[0], t5[0])]);
			if !any(&t4) { break; }
			let t6 = id592e9fd1849dd25(l, lid0, t4, x0, x6);
			let t7 = i6911fd4028cfc7e7(l, lid0, t4, t6.as_ptr(), x3b, x3i, x5, x4);
			let t8: R<1> = R([vandq_u32(t4[0], t7[0])]);
			{
				let t9 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t8[0], t9[0], res[0])]);
				live = R([vbicq_u32(live[0], t8[0])]);
			}
			let t10: R<1> = R([vandq_u32(t4[0], live[0])]);
			if any(&t10) {
				x6 = splat((t6.as_ptr().wrapping_add(52usize) as *const u32).read_unaligned());
			}
			let t11: R<1> = R([vandq_u32(t4[0], live[0])]);
			t4 = R([vandq_u32(t4[0], live[0])]);
		}
		if any(&live) {
			let t12 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t12[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `clif_f16_side`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i54b9f244462bc013(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 21], x2: u32, x3: R<1>) -> R<2> {
	let mut x16: u64 = 0;
	let [mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x18, mut x19, mut x23, mut x24, mut x25, mut x26] = [Z1; 18];
	let [mut x17, mut x20, mut x21, mut x22] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	let t0 = 44u32.wrapping_add(4u32.wrapping_mul(x2));
	x4 = i8b1d068e472eaaf5(l, lid0, live, x0, &mut (*x1), t0);
	let t1 = 60u32.wrapping_add(4u32.wrapping_mul(x2));
	x5 = i8b1d068e472eaaf5(l, lid0, live, x0, &mut (*x1), t1);
	x6 = R([vshlq_u32(x3[0], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))]);
	let t2 = splat(4u32);
	let t3: R<1> = R([vmulq_u32(x6[0], t2[0])]);
	let t4 = ic78b82b75579f94e(l, lid0, live, x0, &mut (*x1), x5, t3, 4u32);
	x7 = R([t4[0]]);
	let t5: R<1> = R([vmulq_u32(x6[0], t2[0])]);
	let t6: R<1> = R([vaddq_u32(t5[0], t2[0])]);
	let t7 = ic78b82b75579f94e(l, lid0, live, x0, &mut (*x1), x5, t6, 4u32);
	x8 = R([t7[0]]);
	let t8 = i8b1d068e472eaaf5(l, lid0, live, x0, &mut (*x1), 4u32);
	let t9 = splat(255u32);
	let t10: R<1> = R([vaddq_u32(t8[0], t9[0])]);
	x9 = R([vshlq_u32(t10[0], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))]);
	let t11: R<1> = R([vmulq_u32(x6[0], t2[0])]);
	let t12: R<1> = R([vsubq_u32(x9[0], t11[0])]);
	x10 = idac1e0f63776b4cc(l, lid0, live, t2, t12);
	let t13: R<1> = R([vshlq_u32(x3[0], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))]);
	let t14 = splat(3u32);
	x11 = R([vandq_u32(t13[0], t14[0])]);
	let t15 = Z1;
	let t16: R<1> = R([vceqq_u32(x11[0], t15[0])]);
	let mut t17 = Z1;
	let t18: R<1> = R([vandq_u32(live[0], t16[0])]);
	let t19: R<1> = R([vbicq_u32(live[0], t16[0])]);
	{
		t17 = R([vbslq_u32(t18[0], t15[0], t17[0])]);
	}
	if any(&t19) {
		let t20 = splat(1u32);
		let t21: R<1> = R([vsubq_u32(x11[0], t20[0])]);
		let t22 = splat(2u32);
		let t23: R<1> = R([vmulq_u32(t22[0], t21[0])]);
		let t24: R<1> = R([vaddq_u32(x7[0], t23[0])]);
		let t25: R<1>;
		let t26 = bits(&t19);
		if t26.count_ones() <= 2 {
			let t27 = core::mem::transmute::<R<1>, [u32; 16]>(t24);
			let t28 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
			let mut t29 = [0u32; 16];
			let mut t30 = t26;
			while t30 != 0 {
				let j = t30.trailing_zeros() as usize;
				t30 &= t30 - 1;
				let t31 = i5a8e63d4f8652547(l, lid0, splat(u32::MAX), t27[j], t28[j]);
				t29[j] = t31;
			}
			t25 = core::mem::transmute::<[u32; 16], R<1>>(t29);
		} else {
			t25 = idac1e0f63776b4cc(l, lid0, t19, t24, x8);
		}
		let t32 = ic78b82b75579f94e(l, lid0, t19, x0, &mut (*x1), x4, t25, 2u32);
		let t33: R<1> = R([t32[0]]);
		t17 = R([vbslq_u32(t19[0], t33[0], t17[0])]);
	}
	x12 = t17;
	let t34 = splat(2u32);
	let t35: R<1> = R([vmulq_u32(t34[0], x11[0])]);
	let t36: R<1> = R([vaddq_u32(x7[0], t35[0])]);
	let t37 = idac1e0f63776b4cc(l, lid0, live, t36, x8);
	let t38 = ic78b82b75579f94e(l, lid0, live, x0, &mut (*x1), x4, t37, 2u32);
	x13 = R([t38[0]]);
	let t39: R<1> = R([vmulq_u32(t34[0], x10[0])]);
	x14 = R([vaddq_u32(x7[0], t39[0])]);
	x15 = R([vandq_u32(x3[0], t9[0])]);
	x16 = 9259542123273814144u64;
	let t40: R<1> = R([x15[0]]);
	x17 = cat_w(t40, Z1) * splat64(72340172838076673u64);
	x18 = x12;
	x19 = x12;
	let mut t41 = live;
	loop {
		let t42: R<1> = R([vcltq_u32(x19[0], x13[0])]);
		t41 = R([vandq_u32(t41[0], t42[0])]);
		if !any(&t41) { break; }
		let t43: R<1> = R([vaddq_u32(x14[0], x19[0])]);
		let t44: R<1>;
		let t45 = bits(&t41);
		if t45.count_ones() <= 2 {
			let t46 = core::mem::transmute::<R<1>, [u32; 16]>(t43);
			let t47 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
			let mut t48 = [0u32; 16];
			let mut t49 = t45;
			while t49 != 0 {
				let j = t49.trailing_zeros() as usize;
				t49 &= t49 - 1;
				let t50 = i5a8e63d4f8652547(l, lid0, splat(u32::MAX), t46[j], t47[j]);
				t48[j] = t50;
			}
			t44 = core::mem::transmute::<[u32; 16], R<1>>(t48);
		} else {
			t44 = idac1e0f63776b4cc(l, lid0, t41, t43, x8);
		}
		x20 = ic78b82b75579f94e(l, lid0, t41, x0, &mut (*x1), x4, t44, 8u32);
		let t51 = x20 | splat64(x16);
		let t52 = x17 & splat64(!x16);
		x21 = t51 - t52;
		let t53: R<2> = R(core::array::from_fn(|r| vmvnq_u32(x20[r])));
		let t54 = t53 & x17;
		let t55 = x20 ^ x17;
		let t56 = !t55;
		let t57 = !x21;
		let t58 = t56 & t57;
		let t59 = t54 | t58;
		x22 = splat64(x16) & t59;
		x23 = R([vsubq_u32(x13[0], x19[0])]);
		let t60 = splat(8u32);
		let t61: R<1> = R([vcgeq_u32(x23[0], t60[0])]);
		let mut t62 = Z2;
		let t63: R<1> = R([vandq_u32(t41[0], t61[0])]);
		let t64: R<1> = R([vbicq_u32(t41[0], t61[0])]);
		{
			t62 = R(core::array::from_fn(|r| vbslq_u32(t63[0], x22[r], t62[r])));
		}
		{
			let t65: R<1> = R([vmulq_u32(t60[0], x23[0])]);
			let t66: R<1> = R([t65[0]]);
			let t67 = shlv64(splat64(1u64), t66);
			let t68 = t67 - splat64(1u64);
			let t69 = x22 & t68;
			t62 = R(core::array::from_fn(|r| vbslq_u32(t64[0], t69[r], t62[r])));
		}
		let t70: R<1>;
		let t71 = bits(&t41);
		if t71.count_ones() <= 2 {
			let t72 = core::mem::transmute::<R<2>, [u32; 32]>(t62);
			let mut t73 = [0u32; 16];
			let mut t74 = t71;
			while t74 != 0 {
				let j = t74.trailing_zeros() as usize;
				t74 &= t74 - 1;
				let t75 = i810d938260f55650(l, lid0, splat(u32::MAX), (t72[16 + j] as u64) << 32 | t72[j] as u64);
				t73[j] = t75;
			}
			t70 = core::mem::transmute::<[u32; 16], R<1>>(t73);
		} else {
			t70 = i20c3911fd564d54f(l, lid0, t41, t62);
		}
		let t76: R<1> = R([vaddq_u32(x18[0], t70[0])]);
		x18 = R([vbslq_u32(t41[0], t76[0], x18[0])]);
		let t77: R<1> = R([vandq_u32(t41[0], live[0])]);
		x19 = R([vaddq_u32(x19[0], t60[0])]);
	}
	x12 = x18;
	let t78 = i8b1d068e472eaaf5(l, lid0, live, x0, &mut (*x1), 16u32);
	let t79: R<1> = R([vshlq_u32(t78[0], vnegq_s32(vdupq_n_s32(((4u32.wrapping_mul(x2).wrapping_add(16u32) & 31u32) & 31) as i32)))]);
	let t80 = splat(15u32);
	x24 = R([vandq_u32(t79[0], t80[0])]);
	let t81 = splat(1u32);
	let t82: R<1> = R([vsubq_u32(x10[0], t81[0])]);
	let t83: R<1> = R([vmulq_u32(t34[0], t82[0])]);
	let t84: R<1> = R([vaddq_u32(x7[0], t83[0])]);
	let t85 = idac1e0f63776b4cc(l, lid0, live, t84, x8);
	let t86 = ic78b82b75579f94e(l, lid0, live, x0, &mut (*x1), x4, t85, 2u32);
	x25 = R([t86[0]]);
	let t87: R<1> = R([vaddq_u32(x14[0], x25[0])]);
	let t88: R<1> = R([vmulq_u32(x12[0], x24[0])]);
	let t89: R<1> = R([vaddq_u32(t87[0], t88[0])]);
	x26 = idac1e0f63776b4cc(l, lid0, live, t89, x8);
	let t90 = ic78b82b75579f94e(l, lid0, live, x0, &mut (*x1), x4, x26, 8u32);
	let t91 = i021962cfc8765814(l, lid0, live, x24);
	res = t90 & t91;
	return res;
}

/// `clif_f16_end`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i54cd4115f7e83a6a(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = ie70256970ca01312(l, lid0, live, x0, x1, x2);
	let t0 = ib237630f2c2650c3(l, lid0, live, x0, x1, x2);
	let t1 = i1ffe33dbef75b232(l, lid0, live, t0, x3);
	let t2 = x1 + splat64((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t3 = lda_u32(t2, live);
	res = idac1e0f63776b4cc(l, lid0, live, t1, t3);
	return res;
}

/// `replace_rows_replace_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i54d52aa4ace18332(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	if (((x9) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 15))) {
	} else {
		let t0 = iota(x9);
		let t1 = Z1;
		let t2: R<1> = R([vceqq_u32(t0[0], t1[0])]);
		let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
		{
			let mut t4 = splat(if x13 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x13) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t5: R<1>;
				let t6 = bits(&t3);
				let mut t7 = [0u32; 16];
				let mut t8 = t6;
				while t8 != 0 {
					let j = t8.trailing_zeros() as usize;
					t8 &= t8 - 1;
					let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
					t7[j] = if t9 { u32::MAX } else { 0 };
				}
				t5 = core::mem::transmute::<[u32; 16], R<1>>(t7);
				t4 = t5;
			}
			let mut t10 = Z1;
			let t11: R<1> = R([vandq_u32(t3[0], t4[0])]);
			let t12: R<1> = R([vbicq_u32(t3[0], t4[0])]);
			{
				let t13 = splat(1u32);
				t10 = R([vbslq_u32(t11[0], t13[0], t10[0])]);
			}
			{
				t10 = R([vbslq_u32(t12[0], t1[0], t10[0])]);
			}
			let t14 = bits(&t3);
			if t14 != 0 {
			    let j = 31 - t14.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t10)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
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
	let t16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	idc9cea8787aa3212(l, lid0, arg0, t15.as_ptr(), t16.wrapping_add(x15_8 as usize), t17, x9, x10, arg8, arg8_x7);
}

/// `text_unicode`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5530767f3090da99(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: &mut R<1>) -> R<1> {
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z1; 7];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x2 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 56);
	let t3: R<1> = R([vcltq_u32(x2[0], t2[0])]);
	let t4 = ix_on(live, t0);
	let t5 = ld_u64(x0b as *const u8, t4, 56);
	let t6: R<1> = R([x2[0]]);
	let t7 = t5 + cat_w(t6, Z1);
	let t8 = lda_u8(t7, live);
	let t9 = splat(123i32 as u32);
	let t10: R<1> = R([vceqq_u32(t8[0], t9[0])]);
	let t11: R<1> = R([vandq_u32(t3[0], t10[0])]);
	let t12: R<1> = R([vandq_u32(live[0], t11[0])]);
	if any(&t12) {
		let t13 = splat(1u32);
		let t14: R<1> = R([vaddq_u32(x2[0], t13[0])]);
		x3 = R([vbslq_u32(t12[0], t14[0], x3[0])]);
		x4 = R([vbslq_u32(t12[0], x3[0], x4[0])]);
		let mut t15 = t12;
		loop {
			let t16 = bits(&t15);
			if t16.count_ones() <= 2 {
				let mut t17 = t16;
				while t17 != 0 {
					let j = t17.trailing_zeros() as usize;
					t17 &= t17 - 1;
					let t18 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
					let mut x4_j: u32 = t18[j];
					loop {
						let mut t19: bool = x4_j < ((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(56)) as usize as u64) as u64).wrapping_add(12u64) as *const u32).read_unaligned();
						if t19 {
							t19 = (((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(56)) as usize as u64) as *const *const u8).read_unaligned().wrapping_add((x4_j as u64) as usize) as *const u8).read_unaligned() as i32) != 125i32;
						}
						if !t19 { break; }
						let t20 = x4_j;
						x4_j = x4_j.wrapping_add(1u32);
					}
					let mut t21 = words1(x4);
					t21[j] = x4_j as u32;
					x4 = regs1(t21);
				}
				break;
			}
			let t22 = ix_on(t15, t0);
			let t23 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t22, 56);
			let t24: R<1> = R([vcltq_u32(x4[0], t23[0])]);
			let t25 = ix_on(t15, t0);
			let t26 = ld_u64(x0b as *const u8, t25, 56);
			let t27: R<1> = R([x4[0]]);
			let t28 = t26 + cat_w(t27, Z1);
			let t29 = lda_u8(t28, t15);
			let t30 = splat(125i32 as u32);
			let t31: R<1> = R([vcneq_u32(t29[0], t30[0])]);
			let t32: R<1> = R([vandq_u32(t24[0], t31[0])]);
			t15 = R([vandq_u32(t15[0], t32[0])]);
			if !any(&t15) { break; }
			let t33: R<1> = R([vandq_u32(t15[0], live[0])]);
			let t34 = x4;
			x4 = R([vsubq_u32(x4[0], t33[0])]);
		}
		let t35 = ix_on(t12, t0);
		let t36 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t35, 56);
		let t37: R<1> = R([vcltq_u32(x4[0], t36[0])]);
		let mut t38 = Z1;
		let t39: R<1> = R([vandq_u32(t12[0], t37[0])]);
		let t40: R<1> = R([vbicq_u32(t12[0], t37[0])]);
		{
			let t41: R<1> = R([vaddq_u32(x4[0], t13[0])]);
			t38 = R([vbslq_u32(t39[0], t41[0], t38[0])]);
		}
		{
			t38 = R([vbslq_u32(t40[0], x4[0], t38[0])]);
		}
		x5 = R([vbslq_u32(t12[0], t38[0], x5[0])]);
	}
	let t42: R<1> = R([vbicq_u32(live[0], t11[0])]);
	if any(&t42) {
		x3 = R([vbslq_u32(t42[0], x2[0], x3[0])]);
		let t43 = ix_on(t42, t0);
		let t44 = ld_u64(x0b as *const u8, t43, 56);
		let t45 = ix_on(t42, t0);
		let t46 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t45, 56);
		let t47: R<1>;
		let t48 = bits(&t42);
		if t48.count_ones() <= 2 {
			let t49 = core::mem::transmute::<R<2>, [u32; 32]>(t44);
			let t50 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let t51 = core::mem::transmute::<R<1>, [u32; 16]>(t46);
			let mut t52 = [0u32; 16];
			let mut t53 = t48;
			while t53 != 0 {
				let j = t53.trailing_zeros() as usize;
				t53 &= t53 - 1;
				let t54 = i9ff7f83863c5fd9d(l, lid0, splat(u32::MAX), ((t49[16 + j] as u64) << 32 | t49[j] as u64) as usize as *const u8, t50[j], t51[j], 4u32);
				t52[j] = t54;
			}
			t47 = core::mem::transmute::<[u32; 16], R<1>>(t52);
		} else {
			t47 = i10dfb54ebaf6a1b2(l, lid0, t42, t44, x2, t46, 4u32);
		}
		x5 = R([vbslq_u32(t42[0], t47[0], x5[0])]);
		x4 = R([vbslq_u32(t42[0], t47[0], x4[0])]);
		let t55 = splat(4294967295u32);
		let t56: R<1> = R([vceqq_u32(x4[0], t55[0])]);
		let t57: R<1> = R([vandq_u32(t42[0], t56[0])]);
		{
			res = R([vbslq_u32(t57[0], t55[0], res[0])]);
			live = R([vbicq_u32(live[0], t57[0])]);
		}
	}
	if any(&live) {
		let t58 = ix_on(live, t0);
		let t59 = ld_u64(x0b as *const u8, t58, 56);
		let t60: R<1>;
		let t61 = bits(&live);
		if t61.count_ones() <= 2 {
			let t62 = core::mem::transmute::<R<2>, [u32; 32]>(t59);
			let t63 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let t64 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
			let mut t65 = [0u32; 16];
			let mut t66 = t61;
			while t66 != 0 {
				let j = t66.trailing_zeros() as usize;
				t66 &= t66 - 1;
				let t67 = ie82998d9b2da8f8a(l, lid0, splat(u32::MAX), ((t62[16 + j] as u64) << 32 | t62[j] as u64) as usize as *const u8, t63[j], t64[j]);
				t65[j] = t67;
			}
			t60 = core::mem::transmute::<[u32; 16], R<1>>(t65);
		} else {
			t60 = i44b6451f94dd9343(l, lid0, live, t59, x3, x4);
		}
		x6 = t60;
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], x5[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
		let t68 = splat(4294967295u32);
		let t69: R<1> = R([vceqq_u32(x6[0], t68[0])]);
		let t70: R<1> = R([vandq_u32(live[0], t69[0])]);
		{
			res = R([vbslq_u32(t70[0], t68[0], res[0])]);
			live = R([vbicq_u32(live[0], t70[0])]);
		}
		if any(&live) {
			let t71 = splat(55296u32);
			let t72: R<1> = R([vcgeq_u32(x6[0], t71[0])]);
			let t73 = splat(56320u32);
			let t74: R<1> = R([vcltq_u32(x6[0], t73[0])]);
			let t75: R<1> = R([vandq_u32(t72[0], t74[0])]);
			let t76 = splat(1u32);
			let t77: R<1> = R([vaddq_u32(x5[0], t76[0])]);
			let t78 = ix_on(live, t0);
			let t79 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t78, 56);
			let t80: R<1> = R([vcltq_u32(t77[0], t79[0])]);
			let t81: R<1> = R([vandq_u32(t75[0], t80[0])]);
			let t82 = ix_on(live, t0);
			let t83 = ld_u64(x0b as *const u8, t82, 56);
			let t84: R<1> = R([x5[0]]);
			let t85 = t83 + cat_w(t84, Z1);
			let t86 = lda_u8(t85, live);
			let t87 = splat(92i32 as u32);
			let t88: R<1> = R([vceqq_u32(t86[0], t87[0])]);
			let t89: R<1> = R([vandq_u32(t81[0], t88[0])]);
			let t90 = ix_on(live, t0);
			let t91 = ld_u64(x0b as *const u8, t90, 56);
			let t92: R<1> = R([vaddq_u32(x5[0], t76[0])]);
			let t93: R<1> = R([t92[0]]);
			let t94 = t91 + cat_w(t93, Z1);
			let t95 = lda_u8(t94, live);
			let t96 = splat(117i32 as u32);
			let t97: R<1> = R([vceqq_u32(t95[0], t96[0])]);
			let t98: R<1> = R([vandq_u32(t89[0], t97[0])]);
			let t99: R<1> = R([vandq_u32(live[0], t98[0])]);
			if any(&t99) {
				let t100 = ix_on(t99, t0);
				let t101 = ld_u64(x0b as *const u8, t100, 56);
				let t102 = splat(2u32);
				let t103: R<1> = R([vaddq_u32(x5[0], t102[0])]);
				let t104 = ix_on(t99, t0);
				let t105 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t104, 56);
				let t106: R<1>;
				let t107 = bits(&t99);
				if t107.count_ones() <= 2 {
					let t108 = core::mem::transmute::<R<2>, [u32; 32]>(t101);
					let t109 = core::mem::transmute::<R<1>, [u32; 16]>(t103);
					let t110 = core::mem::transmute::<R<1>, [u32; 16]>(t105);
					let mut t111 = [0u32; 16];
					let mut t112 = t107;
					while t112 != 0 {
						let j = t112.trailing_zeros() as usize;
						t112 &= t112 - 1;
						let t113 = i9ff7f83863c5fd9d(l, lid0, splat(u32::MAX), ((t108[16 + j] as u64) << 32 | t108[j] as u64) as usize as *const u8, t109[j], t110[j], 4u32);
						t111[j] = t113;
					}
					t106 = core::mem::transmute::<[u32; 16], R<1>>(t111);
				} else {
					t106 = i10dfb54ebaf6a1b2(l, lid0, t99, t101, t103, t105, 4u32);
				}
				x7 = t106;
				let t114: R<1> = R([vceqq_u32(x7[0], t68[0])]);
				let mut t115 = Z1;
				let t116: R<1> = R([vandq_u32(t99[0], t114[0])]);
				let t117: R<1> = R([vbicq_u32(t99[0], t114[0])]);
				{
					t115 = R([vbslq_u32(t116[0], t68[0], t115[0])]);
				}
				if any(&t117) {
					let t118 = ix_on(t117, t0);
					let t119 = ld_u64(x0b as *const u8, t118, 56);
					let t120: R<1> = R([vaddq_u32(x5[0], t102[0])]);
					let t121: R<1>;
					let t122 = bits(&t117);
					if t122.count_ones() <= 2 {
						let t123 = core::mem::transmute::<R<2>, [u32; 32]>(t119);
						let t124 = core::mem::transmute::<R<1>, [u32; 16]>(t120);
						let t125 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
						let mut t126 = [0u32; 16];
						let mut t127 = t122;
						while t127 != 0 {
							let j = t127.trailing_zeros() as usize;
							t127 &= t127 - 1;
							let t128 = ie82998d9b2da8f8a(l, lid0, splat(u32::MAX), ((t123[16 + j] as u64) << 32 | t123[j] as u64) as usize as *const u8, t124[j], t125[j]);
							t126[j] = t128;
						}
						t121 = core::mem::transmute::<[u32; 16], R<1>>(t126);
					} else {
						t121 = i44b6451f94dd9343(l, lid0, t117, t119, t120, x7);
					}
					t115 = R([vbslq_u32(t117[0], t121[0], t115[0])]);
				}
				x8 = t115;
				let t129: R<1> = R([vcgeq_u32(x8[0], t73[0])]);
				let t130 = splat(57344u32);
				let t131: R<1> = R([vcltq_u32(x8[0], t130[0])]);
				let t132: R<1> = R([vandq_u32(t129[0], t131[0])]);
				let t133: R<1> = R([vandq_u32(t99[0], t132[0])]);
				if any(&t133) {
					(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t133[0], x7[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
					let t134: R<1> = R([vsubq_u32(x6[0], t71[0])]);
					let t135: R<1> = R([vshlq_u32(t134[0], vdupq_n_s32((10u32 & 31) as i32))]);
					let t136 = splat(65536u32);
					let t137: R<1> = R([vaddq_u32(t136[0], t135[0])]);
					let t138: R<1> = R([vsubq_u32(x8[0], t73[0])]);
					let t139: R<1> = R([vaddq_u32(t137[0], t138[0])]);
					res = R([vbslq_u32(t133[0], t139[0], res[0])]);
					live = R([vbicq_u32(live[0], t133[0])]);
				}
			}
			if any(&live) {
				let t140: R<1>;
				let t141 = bits(&live);
				if t141.count_ones() <= 2 {
					let t142 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
					let mut t143 = [0u32; 16];
					let mut t144 = t141;
					while t144 != 0 {
						let j = t144.trailing_zeros() as usize;
						t144 &= t144 - 1;
						let t145 = i79dee5d0bcb56b80(l, lid0, splat(u32::MAX), t142[j]);
						t143[j] = if t145 { u32::MAX } else { 0 };
					}
					t140 = core::mem::transmute::<[u32; 16], R<1>>(t143);
				} else {
					t140 = i917c19a67cad7346(l, lid0, live, x6);
				}
				let mut t146 = Z1;
				let t147: R<1> = R([vandq_u32(live[0], t140[0])]);
				let t148: R<1> = R([vbicq_u32(live[0], t140[0])]);
				{
					t146 = R([vbslq_u32(t147[0], x6[0], t146[0])]);
				}
				{
					t146 = R([vbslq_u32(t148[0], t68[0], t146[0])]);
				}
				res = R([vbslq_u32(live[0], t146[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `layer_kills`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i55db01af5e119f11(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<1>) -> R<1> {
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z1; 6];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = i17ca2dbdc74675fe(l, lid0, live, x0b, x0i, x1);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vceqq_u32(x3[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t4 = iota(x0i);
		let t5 = ix_on(live, t4);
		let t6 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t5, 80);
		let t7: R<1>;
		let t8 = bits(&live);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<2>, [u32; 32]>(t6);
			let mut t10 = [0u32; 16];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = ie713fe6cb41d6eb5(l, lid0, splat(u32::MAX), ((t9[16 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8);
				t10[j] = t12;
			}
			t7 = core::mem::transmute::<[u32; 16], R<1>>(t10);
		} else {
			t7 = i802454d4e888592b(l, lid0, live, t6);
		}
		let t13 = ix_on(live, t4);
		let t14 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t13, 80);
		let t15: R<2>;
		let t16 = bits(&live);
		if t16.count_ones() <= 2 {
			let t17 = core::mem::transmute::<R<2>, [u32; 32]>(t14);
			let t18 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let mut t19 = [0u32; 32];
			let mut t20 = t16;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = i5b1c99225d1588e5(l, lid0, splat(u32::MAX), ((t17[16 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8, t18[j], 5u32);
				t19[j] = vgetq_lane_u32::<0>(t21[0]);
				t19[16 + j] = vgetq_lane_u32::<0>(t21[1]);
			}
			t15 = core::mem::transmute::<[u32; 32], R<2>>(t19);
		} else {
			let t22 = splat(5u32);
			t15 = ifcc406ae282bdf4e(l, lid0, live, t14, x3, t22);
		}
		let t23: R<1> = R([t15[0]]);
		x4 = R([vaddq_u32(t7[0], t23[0])]);
		let t24 = ix_on(live, t4);
		let t25 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t24, 80);
		let t26: R<2>;
		let t27 = bits(&live);
		if t27.count_ones() <= 2 {
			let t28 = core::mem::transmute::<R<2>, [u32; 32]>(t25);
			let t29 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let mut t30 = [0u32; 32];
			let mut t31 = t27;
			while t31 != 0 {
				let j = t31.trailing_zeros() as usize;
				t31 &= t31 - 1;
				let t32 = i5b1c99225d1588e5(l, lid0, splat(u32::MAX), ((t28[16 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8, t29[j], 3u32);
				t30[j] = vgetq_lane_u32::<0>(t32[0]);
				t30[16 + j] = vgetq_lane_u32::<0>(t32[1]);
			}
			t26 = core::mem::transmute::<[u32; 32], R<2>>(t30);
		} else {
			let t33 = splat(3u32);
			t26 = ifcc406ae282bdf4e(l, lid0, live, t25, x3, t33);
		}
		x5 = R([t26[0]]);
		x6 = x4;
		x7 = R([vaddq_u32(x4[0], x5[0])]);
		let mut t34 = live;
		loop {
			let t35: R<1> = R([vcltq_u32(x6[0], x7[0])]);
			t34 = R([vandq_u32(t34[0], t35[0])]);
			if !any(&t34) { break; }
			let t36: R<1> = R([vaddq_u32(x6[0], x7[0])]);
			x8 = R([vshlq_u32(t36[0], vdupq_n_s32(-1))]);
			let t37 = ix_on(t34, t4);
			let t38 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t37, 80);
			i86173b322fc9a2a3(l, lid0, t34, t38, 1u32);
			let t39 = ix_on(t34, t4);
			let t40 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t39, 80);
			let t41: R<2>;
			let t42 = bits(&t34);
			if t42.count_ones() <= 2 {
				let t43 = core::mem::transmute::<R<2>, [u32; 32]>(t40);
				let t44 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
				let mut t45 = [0u32; 32];
				let mut t46 = t42;
				while t46 != 0 {
					let j = t46.trailing_zeros() as usize;
					t46 &= t46 - 1;
					let t47 = i5b1c99225d1588e5(l, lid0, splat(u32::MAX), ((t43[16 + j] as u64) << 32 | t43[j] as u64) as usize as *const u8, t44[j], 1u32);
					t45[j] = vgetq_lane_u32::<0>(t47[0]);
					t45[16 + j] = vgetq_lane_u32::<0>(t47[1]);
				}
				t41 = core::mem::transmute::<[u32; 32], R<2>>(t45);
			} else {
				let t48 = splat(1u32);
				t41 = ifcc406ae282bdf4e(l, lid0, t34, t40, x8, t48);
			}
			let t49: R<1> = R([t41[0]]);
			let t50: R<1> = R([vcltq_u32(t49[0], x2[0])]);
			let t51: R<1> = R([vandq_u32(t34[0], t50[0])]);
			{
				let t52 = splat(1u32);
				let t53: R<1> = R([vaddq_u32(x8[0], t52[0])]);
				x6 = R([vbslq_u32(t51[0], t53[0], x6[0])]);
			}
			let t54: R<1> = R([vbicq_u32(t34[0], t50[0])]);
			{
				x7 = R([vbslq_u32(t54[0], x8[0], x7[0])]);
			}
		}
		let t55: R<1> = R([vaddq_u32(x4[0], x5[0])]);
		let t56: R<1> = R([vcltq_u32(x6[0], t55[0])]);
		let t57: R<1> = R([vandq_u32(live[0], t56[0])]);
		let mut t58: R<1> = t56;
		if any(&t57) {
			let t59 = ix_on(t57, t4);
			let t60 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t59, 80);
			let t61: R<2>;
			let t62 = bits(&t57);
			if t62.count_ones() <= 2 {
				let t63 = core::mem::transmute::<R<2>, [u32; 32]>(t60);
				let t64 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
				let mut t65 = [0u32; 32];
				let mut t66 = t62;
				while t66 != 0 {
					let j = t66.trailing_zeros() as usize;
					t66 &= t66 - 1;
					let t67 = i5b1c99225d1588e5(l, lid0, splat(u32::MAX), ((t63[16 + j] as u64) << 32 | t63[j] as u64) as usize as *const u8, t64[j], 1u32);
					t65[j] = vgetq_lane_u32::<0>(t67[0]);
					t65[16 + j] = vgetq_lane_u32::<0>(t67[1]);
				}
				t61 = core::mem::transmute::<[u32; 32], R<2>>(t65);
			} else {
				let t68 = splat(1u32);
				t61 = ifcc406ae282bdf4e(l, lid0, t57, t60, x6, t68);
			}
			let t69: R<1> = R([t61[0]]);
			let t70: R<1> = R([vceqq_u32(t69[0], x2[0])]);
			t58 = R([vbslq_u32(t57[0], t70[0], t58[0])]);
		}
		res = R([vbslq_u32(live[0], t58[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `sk_bucket`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i55fab4fe745dd830(l: &Launch, lid0: u32, k: R<1>, x0: u64) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = (x0.wrapping_shr(8u64 as u32) & 255u64) as u32;
	return res;
}

/// `cache_index_one`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5603100753022c9b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) {
	let mut x5: [R<1>; 4] = [Z1; 4];
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7 = Z1;
	let mut live = k;
	if !any(&live) { return; }
	x2 = icdebbcf750390b4c(l, lid0, live, x0);
	x3 = i6a300a9cb5326aca(l, lid0, live, x0);
	x4 = (x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
	x6 = 0u32;
	loop {
		if !(x6 < 4u32) { break; }
		let t0 = iedeb92724043aa38(l, lid0, live, x0, x1, x6);
		let t1 = (x6 as u64).wrapping_mul(4u64) as usize / 4;
		let t2 = splat(t0);
		x5[t1] = R([vbslq_u32(live[0], t2[0], x5[t1][0])]);
		let t3 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t4 = splat((x0.wrapping_add((x1 as u64) as usize) as *const u32).read_unaligned());
	let t5 = i80d297bd6c8e7a1c(l, lid0, live, t4, x4, &mut x5);
	let t6 = splat(x2.wrapping_sub(1u32));
	x7 = R([vandq_u32(t5[0], t6[0])]);
	let mut t7 = live;
	loop {
		let t8 = bits(&t7);
		if t8.count_ones() <= 2 {
			let mut t9 = t8;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
				let mut x7_j: u32 = t10[j];
				loop {
					if !((x0.wrapping_add((x3.wrapping_add(4u32.wrapping_mul(x7_j)) as u64) as usize) as *const u32).read_unaligned() != 0u32) { break; }
					x7_j = x7_j.wrapping_add(1u32) & x2.wrapping_sub(1u32);
				}
				let mut t11 = words1(x7);
				t11[j] = x7_j as u32;
				x7 = regs1(t11);
			}
			break;
		}
		let t12 = splat(4u32);
		let t13: R<1> = R([vmulq_u32(t12[0], x7[0])]);
		let t14 = splat(x3);
		let t15: R<1> = R([vaddq_u32(t14[0], t13[0])]);
		let t16 = ix_on(t7, t15);
		let t17 = ld_u32(x0 as *const u8, t16, 1);
		let t18 = Z1;
		let t19: R<1> = R([vcneq_u32(t17[0], t18[0])]);
		t7 = R([vandq_u32(t7[0], t19[0])]);
		if !any(&t7) { break; }
		let t20 = splat(1u32);
		let t21: R<1> = R([vaddq_u32(x7[0], t20[0])]);
		let t22 = splat(x2.wrapping_sub(1u32));
		let t23: R<1> = R([vandq_u32(t21[0], t22[0])]);
		x7 = R([vbslq_u32(t7[0], t23[0], x7[0])]);
	}
	let t24 = splat(4u32);
	let t25: R<1> = R([vmulq_u32(t24[0], x7[0])]);
	let t26 = splat(x3);
	let t27: R<1> = R([vaddq_u32(t26[0], t25[0])]);
	let t28 = splat(x1);
	let t29 = words1(t27);
	stj_u32(live, t28, |j| (x0 as *mut u8).add(t29[j] as usize * 1));
	(x0.wrapping_add(368usize) as *mut u64).write_unaligned((x0.wrapping_add(368usize) as *const u64).read_unaligned().wrapping_add(1u64));
}

/// `cache_find`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5616f881f1d09f69(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: *const u8) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = icdebbcf750390b4c(l, lid0, live, x0);
	if ((x4) == (0u32)) {
		res = 4294967295u32;
		return res;
	}
	x5 = i6a300a9cb5326aca(l, lid0, live, x0);
	let t0 = if6c95a7c3fe7bfbf(l, lid0, live, x1, x2, x3);
	x6 = t0 & x4.wrapping_sub(1u32);
	't1: loop {
		if !true { break; }
		x7 = (x0.wrapping_add((x5.wrapping_add(4u32.wrapping_mul(x6)) as u64) as usize) as *const u32).read_unaligned();
		if ((x7) == (0u32)) {
			res = 4294967295u32;
			return res;
		}
		let t2 = i811c2976aac694ba(l, lid0, live, x0, x7, x1, x2, x3);
		if t2 {
			res = x7;
			return res;
		}
		x6 = x6.wrapping_add(1u32) & x4.wrapping_sub(1u32);
	}
	res
}

/// `ix_entry`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5636de7399881a06(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> u32 {
    let a0: u32 = (x1.wrapping_add(208usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = idbd574e8f70b9cd0(l, lid0, live, x0, a0.wrapping_add(112u32), 8u32);
	res = t0.wrapping_add(x2.wrapping_mul(120u32));
	return res;
}

/// `merge_passes_again_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i56a117bdd75b0385(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z1;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 15))) {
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
			x7 = 0u32;
			't4: loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				't5: {
					x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() == 0u32 { u32::MAX } else { 0 });
					if !((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32))) {
						let t7: R<1>;
						let t8 = bits(&live);
						let mut t9 = [0u32; 16];
						let mut t10 = t8;
						while t10 != 0 {
							let j = t10.trailing_zeros() as usize;
							t10 &= t10 - 1;
							let t11 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
							t9[j] = if t11 { u32::MAX } else { 0 };
						}
						t7 = core::mem::transmute::<[u32; 16], R<1>>(t9);
						t6 = t7;
					}
					let t12: R<1> = R([vandq_u32(t6[0], live[0])]);
					if any(&t12) {
						let t13 = bits(&live);
						let mut t14 = t13;
						while t14 != 0 {
							let j = t14.trailing_zeros() as usize;
							t14 &= t14 - 1;
							i64171258a33c2bed(l, lid0, x8, x3, 0u32);
						}
						break 't5;
					}
					let t15: R<1>;
					let t16 = bits(&live);
					let mut t17 = [0u32; 16];
					let mut t18 = t16;
					while t18 != 0 {
						let j = t18.trailing_zeros() as usize;
						t18 &= t18 - 1;
						let t19: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t20: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t21: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t22: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t23 = if44ae4f772ec049b(l, lid0, arg0, t19, t20, x3, t21, t22);
						t17[j] = if t23 { u32::MAX } else { 0 };
					}
					t15 = core::mem::transmute::<[u32; 16], R<1>>(t17);
					x10 = t15;
					let mut t24 = Z1;
					let t25: R<1> = R([vandq_u32(live[0], x10[0])]);
					let t26: R<1> = R([vbicq_u32(live[0], x10[0])]);
					{
						let t27 = splat(1u32);
						t24 = R([vbslq_u32(t25[0], t27[0], t24[0])]);
					}
					{
						t24 = R([vbslq_u32(t26[0], t1[0], t24[0])]);
					}
					let t28 = bits(&live);
					if t28 != 0 {
					    let j = 31 - t28.leading_zeros() as usize;
					    (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t24)[j]);
					}
					let t29: R<1> = R([vandq_u32(x10[0], live[0])]);
					if any(&t29) {
						(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
					}
					let mut t30 = Z1;
					let t31: R<1> = R([vandq_u32(live[0], x10[0])]);
					let t32: R<1> = R([vbicq_u32(live[0], x10[0])]);
					if any(&t31) {
						let t33: R<1>;
						let t34 = bits(&t31);
						if t34.count_ones() <= 2 {
							let mut t35 = [0u32; 16];
							let mut t36 = t34;
							while t36 != 0 {
								let j = t36.trailing_zeros() as usize;
								t36 &= t36 - 1;
								let t37: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
								let t38: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
								let t39: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t40: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t41 = ic2d446e918d1c5f5(l, lid0, splat(u32::MAX), arg0, t37, t38, x3, t39, t40);
								t35[j] = t41;
							}
							t33 = core::mem::transmute::<[u32; 16], R<1>>(t35);
						} else {
							let t42: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t43: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t44: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t45: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t46 = ic2d446e918d1c5f5(l, lid0, t31, arg0, t42, t43, x3, t44, t45);
							t33 = splat(t46);
						}
						t30 = R([vbslq_u32(t31[0], t33[0], t30[0])]);
					}
					{
						t30 = R([vbslq_u32(t32[0], t1[0], t30[0])]);
					}
					let t47 = bits(&live);
					let t48 = core::mem::transmute::<R<1>, [u32; 16]>(t30);
					let mut t49 = t47;
					while t49 != 0 {
						let j = t49.trailing_zeros() as usize;
						t49 &= t49 - 1;
						i64171258a33c2bed(l, lid0, x8, x3, t48[j]);
					}
				}
				let t50 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			let t51 = bits(&live);
			let mut t52 = t51;
			while t52 != 0 {
				let j = t52.trailing_zeros() as usize;
				t52 &= t52 - 1;
				i8a5db54fa690bdfb(l, lid0, arg5, x3);
			}
		}
	}
}

/// `runs_keys`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i57147dbb4485bbdb(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(616u64);
	let t1 = lda_u64(t0, live);
	res = x0 + t1;
	return res;
}

/// `sk_rank_put`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5762d2261d77eb42(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: i64, x2: u64) {
	let mut x3: u64 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x3 = i39a4a961c3a90a2e(l, lid0, live, x1);
	let t0 = i3baf8410a39a5cfd(l, lid0, live, x3);
	let t1 = i1b82f67f19904546(l, lid0, live, x3);
	let t2 = i02c133942fbd0384(l, lid0, live, t0, t1);
	(x0.wrapping_add(51536usize).wrapping_add((t2 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x0.wrapping_add(51536usize).wrapping_add((t2 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(x2 as u32));
}

/// `k0_docs`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i57debe07090db760(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8) -> *const u8 {
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	res = i23fa898e87babca6(l, lid0, live, arg0, (x1 as *const u64).read_unaligned() as u32);
	return res;
}

/// `house_probe_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i58559fb7d80a2f4b(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: *const u8 = core::ptr::null();
	let mut x19: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x15_8: u32 = 0;
	let [mut x20, mut x24, mut x27, mut x29, mut x28_0, mut x28_4] = [Z1; 6];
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
	if (((x9) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 15))) {
	} else {
		let t0 = iota(x9);
		let t1 = Z1;
		let t2: R<1> = R([vceqq_u32(t0[0], t1[0])]);
		let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
		{
			let mut t4 = splat(if x13 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x13) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t5: R<1>;
				let t6 = bits(&t3);
				let mut t7 = [0u32; 16];
				let mut t8 = t6;
				while t8 != 0 {
					let j = t8.trailing_zeros() as usize;
					t8 &= t8 - 1;
					let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
					t7[j] = if t9 { u32::MAX } else { 0 };
				}
				t5 = core::mem::transmute::<[u32; 16], R<1>>(t7);
				t4 = t5;
			}
			let mut t10 = Z1;
			let t11: R<1> = R([vandq_u32(t3[0], t4[0])]);
			let t12: R<1> = R([vbicq_u32(t3[0], t4[0])]);
			{
				let t13 = splat(1u32);
				t10 = R([vbslq_u32(t11[0], t13[0], t10[0])]);
			}
			{
				t10 = R([vbslq_u32(t12[0], t1[0], t10[0])]);
			}
			let t14 = bits(&t3);
			if t14 != 0 {
			    let j = 31 - t14.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t10)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	x15_8 = (arg2.wrapping_add(8) as *const u32).read_unaligned();
	x16 = id6cb6480bc2e3961(l, lid0, splat(u32::MAX), arg1, arg0, arg2);
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x19 = idb16c44b2d552bb4(l, lid0, splat(u32::MAX), x16);
	let t15 = Z1;
	x20 = t15;
	x21 = idb16c44b2d552bb4(l, lid0, splat(u32::MAX), x18);
	x22 = x9;
	loop {
		let t16 = iota(x22);
		let t17 = splat(x19);
		let t18: R<1> = R([vcltq_u32(t16[0], t17[0])]);
		if !all(&t18) { break; }
		let t19 = i4b63e5ce045c1249(l, lid0, splat(u32::MAX), arg0, x17, x18, x21, x15_8, x22);
		let mut t20 = Z1;
		let t21: R<1> = R([vmvnq_u32(t19[0])]);
		{
			let t22 = splat(1u32);
			t20 = R([vbslq_u32(t19[0], t22[0], t20[0])]);
		}
		{
			t20 = R([vbslq_u32(t21[0], t15[0], t20[0])]);
		}
		x20 = R([vaddq_u32(x20[0], t20[0])]);
		x22 = x22.wrapping_add(x10);
	}
	let mut t23 = live;
	loop {
		let t24 = iota(x22);
		let t25 = splat(x19);
		let t26: R<1> = R([vcltq_u32(t24[0], t25[0])]);
		t23 = R([vandq_u32(t23[0], t26[0])]);
		if !any(&t23) { break; }
		let t27 = i4b63e5ce045c1249(l, lid0, t23, arg0, x17, x18, x21, x15_8, x22);
		let mut t28 = Z1;
		let t29: R<1> = R([vandq_u32(t23[0], t27[0])]);
		let t30: R<1> = R([vbicq_u32(t23[0], t27[0])]);
		{
			let t31 = splat(1u32);
			t28 = R([vbslq_u32(t29[0], t31[0], t28[0])]);
		}
		{
			t28 = R([vbslq_u32(t30[0], t15[0], t28[0])]);
		}
		let t32: R<1> = R([vaddq_u32(x20[0], t28[0])]);
		x20 = R([vbslq_u32(t23[0], t32[0], x20[0])]);
		let t33: R<1> = R([vandq_u32(t23[0], live[0])]);
		x22 = x22.wrapping_add(x10);
	}
	let t34 = i1900aeba042390b3(l, lid0, splat(u32::MAX), x20, x9, x10, arg8);
	x20 = splat(t34);
	if (((x9) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 15))) {
	} else {
		let t35 = iota(x9);
		let t36: R<1> = R([vceqq_u32(t35[0], t15[0])]);
		let t37: R<1> = R([vandq_u32(live[0], t36[0])]);
		{
			let t38 = splat64(x18 as usize as u64);
			let t39 = i5867f467bf142651(l, lid0, t37, t38, x20);
			let t40 = bits(&t37);
			if t40 != 0 {
			    let j = 31 - t40.leading_zeros() as usize;
			    (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t39)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x23 = (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	x24 = t15;
	x25 = 0u32;
	loop {
		if !(x25 < x19) { break; }
		x26 = x9.wrapping_add(x25);
		let t41 = iota(x26);
		let t42 = splat(x19);
		let t43: R<1> = R([vcltq_u32(t41[0], t42[0])]);
		let mut t44: R<1> = t43;
		if any(&t43) {
			let t45 = i4b63e5ce045c1249(l, lid0, t43, arg0, x17, x18, x21, x15_8, x26);
			t44 = R([vbslq_u32(t43[0], t45[0], t44[0])]);
		}
		let mut t46 = Z1;
		let t47: R<1> = R([vmvnq_u32(t44[0])]);
		{
			let t48 = splat(1u32);
			t46 = R([vbslq_u32(t44[0], t48[0], t46[0])]);
		}
		{
			t46 = R([vbslq_u32(t47[0], t15[0], t46[0])]);
		}
		x27 = t46;
		let t49 = ic28e8299ae6df8b2(l, lid0, splat(u32::MAX), x27, x9, x10, arg8);
		let t50 = iota(0u32);
		x28_0 = ld_u32((t49.as_ptr() as *const u8) as *const u8, t50, 8);
		x28_4 = ld_u32((t49.as_ptr() as *const u8).wrapping_add(4) as *const u8, t50, 8);
		let t51: R<1> = R([vcneq_u32(x27[0], t15[0])]);
		let t52 = splat(if x23 != 4294967295u32 { u32::MAX } else { 0 });
		let t53: R<1> = R([vandq_u32(t51[0], t52[0])]);
		if any(&t53) {
			let t54 = splat(x23);
			let t55: R<1> = R([vaddq_u32(t54[0], x24[0])]);
			x29 = R([vaddq_u32(t55[0], x28_0[0])]);
			x30 = 0u32;
			loop {
				if !(x30 < 4u32) { break; }
				let t56: R<2>;
				let t57 = bits(&t53);
				if t57.count_ones() <= 2 {
					let mut t58 = [0u32; 32];
					let mut t59 = t57;
					while t59 != 0 {
						let j = t59.trailing_zeros() as usize;
						t59 &= t59 - 1;
						let t60 = i9289edb44abadcb5(l, lid0, splat(u32::MAX), x17, x26.wrapping_add(j as u32), x30);
						let t61: u64 = t60 as u64;
						t58[j] = t61 as u32;
						t58[16 + j] = (t61 >> 32) as u32;
					}
					t56 = core::mem::transmute::<[u32; 32], R<2>>(t58);
				} else {
					t56 = ibe660331f38e0100(l, lid0, t53, x17, x26, x30);
				}
				let t62 = bits(&t53);
				if t62.count_ones() <= 2 {
					let t63 = core::mem::transmute::<R<1>, [u32; 16]>(x29);
					let t64 = core::mem::transmute::<R<2>, [u32; 32]>(t56);
					let mut t65 = t62;
					while t65 != 0 {
						let j = t65.trailing_zeros() as usize;
						t65 &= t65 - 1;
						ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x18, t63[j], x30, ((t64[16 + j] as u64) << 32 | t64[j] as u64) as i64);
					}
				} else {
					let t66 = splat64(x18 as usize as u64);
					iafb49baa218721ba(l, lid0, t53, t66, x29, x30, t56);
				}
				let t67 = x30;
				x30 = x30.wrapping_add(1u32);
			}
			x31 = 0u32;
			loop {
				if !(x31 < 3u32) { break; }
				let t68: R<2>;
				let t69 = bits(&t53);
				if t69.count_ones() <= 2 {
					let mut t70 = [0u32; 32];
					let mut t71 = t69;
					while t71 != 0 {
						let j = t71.trailing_zeros() as usize;
						t71 &= t71 - 1;
						let t72 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), x16, x26.wrapping_add(j as u32), x31);
						let t73: u64 = t72 as u64;
						t70[j] = t73 as u32;
						t70[16 + j] = (t73 >> 32) as u32;
					}
					t68 = core::mem::transmute::<[u32; 32], R<2>>(t70);
				} else {
					let t74 = splat64(x16 as usize as u64);
					let t75 = splat(x31);
					t68 = ida10d64194e4ab8c(l, lid0, t53, t74, t41, t75);
				}
				let t76 = bits(&t53);
				if t76.count_ones() <= 2 {
					let t77 = core::mem::transmute::<R<1>, [u32; 16]>(x29);
					let t78 = core::mem::transmute::<R<2>, [u32; 32]>(t68);
					let mut t79 = t76;
					while t79 != 0 {
						let j = t79.trailing_zeros() as usize;
						t79 &= t79 - 1;
						ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x18, t77[j], 4u32.wrapping_add(x31), ((t78[16 + j] as u64) << 32 | t78[j] as u64) as i64);
					}
				} else {
					let t80 = splat64(x18 as usize as u64);
					iafb49baa218721ba(l, lid0, t53, t80, x29, 4u32.wrapping_add(x31), t68);
				}
				let t81 = x31;
				x31 = x31.wrapping_add(1u32);
			}
			let t82 = splat64(x18 as usize as u64);
			let t83 = splat(1i32 as u32);
			i08f29643d6b14a44(l, lid0, t53, t82, x29, t83);
		}
		if (((x26) as u64 + 15) <= u32::MAX as u64 && ((x26) as u64) >= ((x19) as u64)) {
		} else if ((x26) as u64 + 15) < ((x19) as u64) {
			let t84: R<1> = R([vcneq_u32(x27[0], t15[0])]);
			let t85 = splat(if x23 != 4294967295u32 { u32::MAX } else { 0 });
			let t86: R<1> = R([vandq_u32(t84[0], t85[0])]);
			let mut t87 = Z1;
			let t88: R<1> = R([vmvnq_u32(t86[0])]);
			{
				let t89 = splat(1u32);
				t87 = R([vbslq_u32(t86[0], t89[0], t87[0])]);
			}
			{
				t87 = R([vbslq_u32(t88[0], t15[0], t87[0])]);
			}
			let t90: R<1> = R([vmlaq_u32(vdupq_n_u32(x26.wrapping_mul(40u32).wrapping_add(320u32).wrapping_add(32u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(40u32))]);
			let t91 = words1(t90);
			stjf_u32(t87, |j| (x17 as *mut u8).add(t91[j] as usize * 1));
		} else {
			let t92 = splat(x19);
			let t93: R<1> = R([vcltq_u32(t41[0], t92[0])]);
			let t94: R<1> = R([vandq_u32(live[0], t93[0])]);
			{
				let t95: R<1> = R([vcneq_u32(x27[0], t15[0])]);
				let t96 = splat(if x23 != 4294967295u32 { u32::MAX } else { 0 });
				let t97: R<1> = R([vandq_u32(t95[0], t96[0])]);
				let mut t98 = Z1;
				let t99: R<1> = R([vandq_u32(t94[0], t97[0])]);
				let t100: R<1> = R([vbicq_u32(t94[0], t97[0])]);
				{
					let t101 = splat(1u32);
					t98 = R([vbslq_u32(t99[0], t101[0], t98[0])]);
				}
				{
					t98 = R([vbslq_u32(t100[0], t15[0], t98[0])]);
				}
				let t102: R<1> = R([vmlaq_u32(vdupq_n_u32(x26.wrapping_mul(40u32).wrapping_add(320u32).wrapping_add(32u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(40u32))]);
				let t103 = words1(t102);
				stj_u32(t94, t98, |j| (x17 as *mut u8).add(t103[j] as usize * 1));
			}
		}
		x24 = R([vaddq_u32(x24[0], x28_4[0])]);
		x25 = x25.wrapping_add(x10);
	}
}

