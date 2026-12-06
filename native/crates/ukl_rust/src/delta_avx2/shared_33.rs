//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wv_level`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i889e002d4b3e62b4(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3b: *const u8, x3i: u32, x4: *const u8, x5: u32) -> R<2> {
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
	let t6 = i3efa102eeb2d1d20(l, lid0, live, t5, x6);
	let t7 = splat(24u32);
	let t8: R<1> = R([vaddq_u32(t6[0], t7[0])]);
	let t9 = ix_on(live, t8);
	x7 = ld_u32(x1 as *const u8, t9, 1);
	let t10 = splat64(x2 as usize as u64);
	let t11 = i162a4a9e125be16c(l, lid0, live, arg0, x1, t10, x4, t1, x3b, x3i);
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
				let t22 = i6c26bb9a131a7cc4(l, lid0, splat(u32::MAX), x1, t19[j], x10);
				t20[j] = t22;
			}
			t17 = core::mem::transmute::<[u32; 8], R<1>>(t20);
		} else {
			let t23 = splat64(x1 as usize as u64);
			let t24 = splat(x10);
			t17 = ibc0c30cbf3bd0e8e(l, lid0, t12, t23, x6, t24);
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
								let t151 = i9485cf7ab08bfcc9(l, lid0, splat(u32::MAX), x2, (x3b as *const u8).wrapping_add((x3i.wrapping_add(j as u32) as usize).wrapping_mul(56)), t148[j]);
								t149[j] = t151;
							}
							t146 = core::mem::transmute::<[u32; 8], R<1>>(t149);
						} else {
							let t152 = splat64(x2 as usize as u64);
							t146 = ie1eeaa6b4dd15968(l, lid0, t144, t152, x3b, x3i, x12);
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
								let t165 = i621bfe29fa52caec(l, lid0, splat(u32::MAX), x2, (x3b as *const u8).wrapping_add((x3i.wrapping_add(j as u32) as usize).wrapping_mul(56)), t162[j]);
								t163[j] = t165;
							}
							t160 = core::mem::transmute::<[u32; 8], R<1>>(t163);
						} else {
							let t166 = splat64(x2 as usize as u64);
							t160 = i2f13e460f4056634(l, lid0, t158, t166, x3b, x3i, x12);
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
								let t174 = i621bfe29fa52caec(l, lid0, splat(u32::MAX), x2, (x3b as *const u8).wrapping_add((x3i.wrapping_add(j as u32) as usize).wrapping_mul(56)), t171[j]);
								t172[j] = t174;
							}
							t169 = core::mem::transmute::<[u32; 8], R<1>>(t172);
						} else {
							let t175 = splat64(x2 as usize as u64);
							t169 = i2f13e460f4056634(l, lid0, t168, t175, x3b, x3i, x12);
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
								let t181 = i621bfe29fa52caec(l, lid0, splat(u32::MAX), x2, (x3b as *const u8).wrapping_add((x3i.wrapping_add(j as u32) as usize).wrapping_mul(56)), t178[j]);
								t179[j] = t181;
							}
							t176 = core::mem::transmute::<[u32; 8], R<1>>(t179);
						} else {
							let t182 = splat64(x2 as usize as u64);
							t176 = i2f13e460f4056634(l, lid0, t168, t182, x3b, x3i, x12);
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
								let t188 = ic7abe6beb690d881(l, lid0, splat(u32::MAX), arg0, (x3b as *const u8).wrapping_add((x3i.wrapping_add(j as u32) as usize).wrapping_mul(56)), t185[j]);
								let t189: u64 = t188 as usize as u64;
								t186[j] = t189 as u32;
								t186[8 + j] = (t189 >> 32) as u32;
							}
							t183 = core::mem::transmute::<[u32; 16], R<2>>(t186);
						} else {
							let t190 = splat64(arg0 as usize as u64);
							t183 = i1dcd8fe2aa850743(l, lid0, t168, t190, x3b, x3i, t176);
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
								let t206 = i303338d114a2f49b(l, lid0, splat(u32::MAX), arg0, (x3b as *const u8).wrapping_add((x3i.wrapping_add(j as u32) as usize).wrapping_mul(56)), t201[j], t202[j], t203[j]);
								let t207: u64 = t206 as u64;
								t204[j] = t207 as u32;
								t204[8 + j] = (t207 >> 32) as u32;
							}
							t199 = core::mem::transmute::<[u32; 16], R<2>>(t204);
						} else {
							let t208 = splat64(arg0 as usize as u64);
							t199 = idc16b9573ad81433(l, lid0, t168, t208, x3b, x3i, t169, x13, t198);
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
									let t217 = ic7abe6beb690d881(l, lid0, splat(u32::MAX), arg0, (x3b as *const u8).wrapping_add((x3i.wrapping_add(j as u32) as usize).wrapping_mul(56)), t214[j]);
									let t218: u64 = t217 as usize as u64;
									t215[j] = t218 as u32;
									t215[8 + j] = (t218 >> 32) as u32;
								}
								t212 = core::mem::transmute::<[u32; 16], R<2>>(t215);
							} else {
								let t219 = splat64(arg0 as usize as u64);
								t212 = i1dcd8fe2aa850743(l, lid0, t211, t219, x3b, x3i, x14);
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
									let t261: *const u8 = ((t11.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(144));
									let t262 = i754bee682957cf06(l, lid0, splat(u32::MAX), t261, t256[j], t257[j], t258[j] as i32);
									t259[j] = t262;
								}
								t254 = core::mem::transmute::<[u32; 8], R<1>>(t259);
							} else {
								t254 = if887195a38fa21e0(l, lid0, t238, t11.as_ptr() as *const u8, 0u32, x12, t239, t253);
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
							let t273 = ie66e47c31f67939d(l, lid0, t238, t272, t254, x13, t271);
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

/// `po_before`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i88c4d3d95ec680bf(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<1>, x3: R<2>, x4: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(4u32);
	let t1: R<1> = R([vceqq_u32(x2[0], t0[0])]);
	let t2 = splat(5u32);
	let t3: R<1> = R([vceqq_u32(x2[0], t2[0])]);
	let t4: R<1> = R([vorrq_u32(t1[0], t3[0])]);
	let t5: R<1> = R([vbicq_u32(live[0], t4[0])]);
	let mut t6: R<1> = t4;
	if any(&t5) {
		let t7 = splat(1u32);
		let t8: R<1> = R([vceqq_u32(x2[0], t7[0])]);
		let t9: R<1> = R([vandq_u32(t5[0], t8[0])]);
		let mut t10: R<1> = t8;
		if any(&t9) {
			let t11 = i2a3e1b41756e1d31(l, lid0, t9, x0, x1b, x1i, x3, x4);
			t10 = R([vbslq_u32(t9[0], t11[0], t10[0])]);
		}
		t6 = R([vbslq_u32(t5[0], t10[0], t6[0])]);
	}
	res = t6;
	return res;
}

/// `wv_pcol`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i88d618e5f0d8cef2(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<1> {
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
		let t22 = splat(255u32);
		let t23: R<1> = R([vandq_u32(x4[0], t22[0])]);
		let t24 = splat(a2);
		let t25: R<1> = R([vceqq_u32(t23[0], t24[0])]);
		let t26: R<1> = R([vandq_u32(t21[0], t25[0])]);
		let t27: R<1> = R([vshlq_u32(x4[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
		let t28: R<1> = R([vandq_u32(t27[0], t22[0])]);
		let t29 = splat(x1);
		let t30: R<1> = R([vceqq_u32(t28[0], t29[0])]);
		let t31: R<1> = R([vandq_u32(t26[0], t30[0])]);
		let t32: R<1> = R([vandq_u32(t0[0], t31[0])]);
		{
			let t33 = splat(x2);
			res = R([vbslq_u32(t32[0], t33[0], res[0])]);
			live = R([vbicq_u32(live[0], t32[0])]);
		}
		let t34: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t35 = x2;
		x2 = x2.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t36 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t36[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `phase_bloom_clear`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i88dabee63633c43e(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: *const u8, x2b: *const u8, x2i: u32, x3: u32) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 48);
	let t3 = iota(x2i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t4, 312);
	let t6 = i5bed1daace9e24c3(l, lid0, live, t5);
	let t7 = iota(x3);
	let t8 = i738952f6d3377b6b(l, lid0, live, x1, t2, t6, t7);
	let t9 = splat64(0u64);
	let t10 = words1(t8);
	stj_u64(live, t9, |j| (x1 as *mut u8).add(t10[j] as usize * 1));
}

/// `clif_f16_number`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i88e5986025fa4661(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> R<1> {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5 = Z1;
	let mut live = k;
	let mut res = Z1;
	let t0 = i232915115eac4db6(l, lid0, live, x0, x1, 0u32, x2.wrapping_shr(10u32 as u32));
	let t1 = ifdf990ae77f4e02b(l, lid0, live, x0, x1, t0, x2 & 1023u32, 1u32);
	x3 = t1 as u32;
	x4 = i8efd9c99f6e4b838(l, lid0, live, x0, x1, 76u32);
	if ((x3) < (x4)) {
		res = splat(x3);
		return res;
	}
	let t2: R<2>;
	let t3 = bits(&live);
	let mut t4 = [0u32; 16];
	let mut t5 = t3;
	while t5 != 0 {
		let j = t5.trailing_zeros() as usize;
		t5 &= t5 - 1;
		let t6 = ibda2be0d5585d43e(l, lid0, x0, x1, 0u32, x2);
		let t7: u64 = t6;
		t4[j] = t7 as u32;
		t4[8 + j] = (t7 >> 32) as u32;
	}
	t2 = core::mem::transmute::<[u32; 16], R<2>>(t4);
	x5 = R([t2[0]]);
	let t8 = i8efd9c99f6e4b838(l, lid0, live, x0, x1, 80u32);
	let t9 = splat(x4.wrapping_add(x3.wrapping_sub(x4).wrapping_mul(t8)));
	res = R([vaddq_u32(t9[0], x5[0])]);
	return res;
}

/// `clif_f16_end_stated`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i88ea015cc7f8dcef(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i7695187dc5b9870f(l, lid0, live, x0, x1, x2);
	let t1 = i79569cdd1e46beb2(l, lid0, live, x0, x1, x2);
	res = R([vaddq_u32(t0[0], t1[0])]);
	return res;
}

/// `own_len`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i88ff56e119611bbf(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(24u64 as usize) as *const u8, t1, 120);
	let t3: R<1> = R([vtstq_u32(t2[0], t2[0])]);
	let mut t4 = Z1;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	if any(&t5) {
		let t7 = ix_on(t5, t0);
		let t8 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t7, 120);
		let t9 = t8 + splat64(4u64);
		let t10 = lda_u32(t9, t5);
		t4 = R([vbslq_u32(t5[0], t10[0], t4[0])]);
	}
	if any(&t6) {
		let t11 = ix_on(t6, t0);
		let t12 = ld_u64(x0b as *const u8, t11, 120);
		let t13 = ix_on(t6, t0);
		let t14 = ld_u32(x0b.wrapping_add(16u64 as usize) as *const u8, t13, 120);
		let t15: R<1>;
		let t16 = bits(&t6);
		if t16.count_ones() <= 2 {
			let t17 = core::mem::transmute::<R<2>, [u32; 16]>(t12);
			let t18 = core::mem::transmute::<R<1>, [u32; 8]>(t14);
			let mut t19 = [0u32; 8];
			let mut t20 = t16;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = iae1f517d99912b43(l, lid0, splat(u32::MAX), ((t17[8 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8, t18[j]);
				t19[j] = t21;
			}
			t15 = core::mem::transmute::<[u32; 8], R<1>>(t19);
		} else {
			t15 = i3f17f166ad8bc938(l, lid0, t6, t12, t14);
		}
		t4 = R([vbslq_u32(t6[0], t15[0], t4[0])]);
	}
	res = t4;
	return res;
}

/// `clif_f16_side`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8912502233fac193(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: u32, x3: R<1>) -> R<2> {
	let mut x16: u64 = 0;
	let [mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x18, mut x19, mut x23, mut x24, mut x25, mut x26] = [Z1; 18];
	let [mut x17, mut x20, mut x21, mut x22] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	x4 = ibec2856a1e328437(l, lid0, live, x0, x1, 44u32.wrapping_add(4u32.wrapping_mul(x2)));
	x5 = ibec2856a1e328437(l, lid0, live, x0, x1, 60u32.wrapping_add(4u32.wrapping_mul(x2)));
	x6 = R([vshlq_u32(x3[0], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))]);
	let t0 = splat(4u32);
	let t1: R<1> = R([vmulq_u32(x6[0], t0[0])]);
	let t2 = id54357cdfcf8d192(l, lid0, live, x0, x1, x5, t1, 4u32);
	x7 = R([t2[0]]);
	let t3: R<1> = R([vmulq_u32(x6[0], t0[0])]);
	let t4: R<1> = R([vaddq_u32(t3[0], t0[0])]);
	let t5 = id54357cdfcf8d192(l, lid0, live, x0, x1, x5, t4, 4u32);
	x8 = R([t5[0]]);
	let t6 = ibec2856a1e328437(l, lid0, live, x0, x1, 4u32);
	let t7 = splat(255u32);
	let t8: R<1> = R([vaddq_u32(t6[0], t7[0])]);
	x9 = R([vshlq_u32(t8[0], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))]);
	let t9: R<1> = R([vmulq_u32(x6[0], t0[0])]);
	let t10: R<1> = R([vsubq_u32(x9[0], t9[0])]);
	x10 = idac1e0f63776b4cc(l, lid0, live, t0, t10);
	let t11: R<1> = R([vshlq_u32(x3[0], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))]);
	let t12 = splat(3u32);
	x11 = R([vandq_u32(t11[0], t12[0])]);
	let t13 = Z1;
	let t14: R<1> = R([vceqq_u32(x11[0], t13[0])]);
	let mut t15 = Z1;
	let t16: R<1> = R([vandq_u32(live[0], t14[0])]);
	let t17: R<1> = R([vbicq_u32(live[0], t14[0])]);
	{
		t15 = R([vbslq_u32(t16[0], t13[0], t15[0])]);
	}
	if any(&t17) {
		let t18 = splat(1u32);
		let t19: R<1> = R([vsubq_u32(x11[0], t18[0])]);
		let t20 = splat(2u32);
		let t21: R<1> = R([vmulq_u32(t20[0], t19[0])]);
		let t22: R<1> = R([vaddq_u32(x7[0], t21[0])]);
		let t23: R<1>;
		let t24 = bits(&t17);
		if t24.count_ones() <= 2 {
			let t25 = core::mem::transmute::<R<1>, [u32; 8]>(t22);
			let t26 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
			let mut t27 = [0u32; 8];
			let mut t28 = t24;
			while t28 != 0 {
				let j = t28.trailing_zeros() as usize;
				t28 &= t28 - 1;
				let t29 = i5a8e63d4f8652547(l, lid0, splat(u32::MAX), t25[j], t26[j]);
				t27[j] = t29;
			}
			t23 = core::mem::transmute::<[u32; 8], R<1>>(t27);
		} else {
			t23 = idac1e0f63776b4cc(l, lid0, t17, t22, x8);
		}
		let t30: R<2>;
		let t31 = bits(&t17);
		if t31.count_ones() <= 2 {
			let t32 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t33 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
			let t34 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
			let t35 = core::mem::transmute::<R<1>, [u32; 8]>(t23);
			let mut t36 = [0u32; 16];
			let mut t37 = t31;
			while t37 != 0 {
				let j = t37.trailing_zeros() as usize;
				t37 &= t37 - 1;
				let t38 = ifdf990ae77f4e02b(l, lid0, splat(u32::MAX), ((t32[8 + j] as u64) << 32 | t32[j] as u64) as usize as *const u8, ((t33[8 + j] as u64) << 32 | t33[j] as u64) as usize as *const u8, t34[j], t35[j], 2u32);
				let t39: u64 = t38;
				t36[j] = t39 as u32;
				t36[8 + j] = (t39 >> 32) as u32;
			}
			t30 = core::mem::transmute::<[u32; 16], R<2>>(t36);
		} else {
			t30 = id54357cdfcf8d192(l, lid0, t17, x0, x1, x4, t23, 2u32);
		}
		let t40: R<1> = R([t30[0]]);
		t15 = R([vbslq_u32(t17[0], t40[0], t15[0])]);
	}
	x12 = t15;
	let t41 = splat(2u32);
	let t42: R<1> = R([vmulq_u32(t41[0], x11[0])]);
	let t43: R<1> = R([vaddq_u32(x7[0], t42[0])]);
	let t44 = idac1e0f63776b4cc(l, lid0, live, t43, x8);
	let t45 = id54357cdfcf8d192(l, lid0, live, x0, x1, x4, t44, 2u32);
	x13 = R([t45[0]]);
	let t46: R<1> = R([vmulq_u32(t41[0], x10[0])]);
	x14 = R([vaddq_u32(x7[0], t46[0])]);
	x15 = R([vandq_u32(x3[0], t7[0])]);
	x16 = 9259542123273814144u64;
	let t47: R<1> = R([x15[0]]);
	x17 = cat_w(t47, Z1) * splat64(72340172838076673u64);
	x18 = x12;
	x19 = x12;
	let mut t48 = live;
	loop {
		let t49: R<1> = R([vcltq_u32(x19[0], x13[0])]);
		t48 = R([vandq_u32(t48[0], t49[0])]);
		if !any(&t48) { break; }
		let t50: R<1> = R([vaddq_u32(x14[0], x19[0])]);
		let t51: R<1>;
		let t52 = bits(&t48);
		if t52.count_ones() <= 2 {
			let t53 = core::mem::transmute::<R<1>, [u32; 8]>(t50);
			let t54 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
			let mut t55 = [0u32; 8];
			let mut t56 = t52;
			while t56 != 0 {
				let j = t56.trailing_zeros() as usize;
				t56 &= t56 - 1;
				let t57 = i5a8e63d4f8652547(l, lid0, splat(u32::MAX), t53[j], t54[j]);
				t55[j] = t57;
			}
			t51 = core::mem::transmute::<[u32; 8], R<1>>(t55);
		} else {
			t51 = idac1e0f63776b4cc(l, lid0, t48, t50, x8);
		}
		let t58: R<2>;
		let t59 = bits(&t48);
		if t59.count_ones() <= 2 {
			let t60 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t61 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
			let t62 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
			let t63 = core::mem::transmute::<R<1>, [u32; 8]>(t51);
			let mut t64 = [0u32; 16];
			let mut t65 = t59;
			while t65 != 0 {
				let j = t65.trailing_zeros() as usize;
				t65 &= t65 - 1;
				let t66 = ifdf990ae77f4e02b(l, lid0, splat(u32::MAX), ((t60[8 + j] as u64) << 32 | t60[j] as u64) as usize as *const u8, ((t61[8 + j] as u64) << 32 | t61[j] as u64) as usize as *const u8, t62[j], t63[j], 8u32);
				let t67: u64 = t66;
				t64[j] = t67 as u32;
				t64[8 + j] = (t67 >> 32) as u32;
			}
			t58 = core::mem::transmute::<[u32; 16], R<2>>(t64);
		} else {
			t58 = id54357cdfcf8d192(l, lid0, t48, x0, x1, x4, t51, 8u32);
		}
		x20 = t58;
		let t68 = x20 | splat64(x16);
		let t69 = x17 & splat64(!x16);
		x21 = t68 - t69;
		let t70: R<2> = R(core::array::from_fn(|r| vmvnq_u32(x20[r])));
		let t71 = t70 & x17;
		let t72 = x20 ^ x17;
		let t73 = !t72;
		let t74 = !x21;
		let t75 = t73 & t74;
		let t76 = t71 | t75;
		x22 = splat64(x16) & t76;
		x23 = R([vsubq_u32(x13[0], x19[0])]);
		let t77 = splat(8u32);
		let t78: R<1> = R([vcgeq_u32(x23[0], t77[0])]);
		let mut t79 = Z2;
		let t80: R<1> = R([vandq_u32(t48[0], t78[0])]);
		let t81: R<1> = R([vbicq_u32(t48[0], t78[0])]);
		{
			t79 = R(core::array::from_fn(|r| vbslq_u32(t80[0], x22[r], t79[r])));
		}
		{
			let t82: R<1> = R([vmulq_u32(t77[0], x23[0])]);
			let t83: R<1> = R([t82[0]]);
			let t84 = shlv64(splat64(1u64), t83);
			let t85 = t84 - splat64(1u64);
			let t86 = x22 & t85;
			t79 = R(core::array::from_fn(|r| vbslq_u32(t81[0], t86[r], t79[r])));
		}
		let t87: R<1>;
		let t88 = bits(&t48);
		if t88.count_ones() <= 2 {
			let t89 = core::mem::transmute::<R<2>, [u32; 16]>(t79);
			let mut t90 = [0u32; 8];
			let mut t91 = t88;
			while t91 != 0 {
				let j = t91.trailing_zeros() as usize;
				t91 &= t91 - 1;
				let t92 = i810d938260f55650(l, lid0, splat(u32::MAX), (t89[8 + j] as u64) << 32 | t89[j] as u64);
				t90[j] = t92;
			}
			t87 = core::mem::transmute::<[u32; 8], R<1>>(t90);
		} else {
			t87 = i20c3911fd564d54f(l, lid0, t48, t79);
		}
		let t93: R<1> = R([vaddq_u32(x18[0], t87[0])]);
		x18 = R([vbslq_u32(t48[0], t93[0], x18[0])]);
		let t94: R<1> = R([vandq_u32(t48[0], live[0])]);
		x19 = R([vaddq_u32(x19[0], t77[0])]);
	}
	x12 = x18;
	let t95 = ibec2856a1e328437(l, lid0, live, x0, x1, 16u32);
	let t96: R<1> = R([vshlq_u32(t95[0], vnegq_s32(vdupq_n_s32(((4u32.wrapping_mul(x2).wrapping_add(16u32) & 31u32) & 31) as i32)))]);
	let t97 = splat(15u32);
	x24 = R([vandq_u32(t96[0], t97[0])]);
	let t98 = splat(1u32);
	let t99: R<1> = R([vsubq_u32(x10[0], t98[0])]);
	let t100: R<1> = R([vmulq_u32(t41[0], t99[0])]);
	let t101: R<1> = R([vaddq_u32(x7[0], t100[0])]);
	let t102 = idac1e0f63776b4cc(l, lid0, live, t101, x8);
	let t103 = id54357cdfcf8d192(l, lid0, live, x0, x1, x4, t102, 2u32);
	x25 = R([t103[0]]);
	let t104: R<1> = R([vaddq_u32(x14[0], x25[0])]);
	let t105: R<1> = R([vmulq_u32(x12[0], x24[0])]);
	let t106: R<1> = R([vaddq_u32(t104[0], t105[0])]);
	x26 = idac1e0f63776b4cc(l, lid0, live, t106, x8);
	let t107 = id54357cdfcf8d192(l, lid0, live, x0, x1, x4, x26, 8u32);
	let t108 = i021962cfc8765814(l, lid0, live, x24);
	res = t107 & t108;
	return res;
}

/// `wv_known`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8923314ba697ade8(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut x2 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0: R<1> = R([x1[0]]);
	let t1 = x0 + cat_w(t0, Z1);
	x2 = lda_u32(t1, live);
	let t2 = splat(2u32);
	let t3: R<1> = R([vceqq_u32(x2[0], t2[0])]);
	let t4 = splat(4u32);
	let t5: R<1> = R([vceqq_u32(x2[0], t4[0])]);
	let t6: R<1> = R([vorrq_u32(t3[0], t5[0])]);
	let t7 = splat(5u32);
	let t8: R<1> = R([vceqq_u32(x2[0], t7[0])]);
	res = R([vorrq_u32(t6[0], t8[0])]);
	return res;
}

/// `wave_head_header_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i893faceacc7f9a27(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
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
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((0u32) as u32)) & (1u32))) != 0) {
			let t11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x11 = (t11.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul((arg2.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_mul(8u32).wrapping_add(0u32)));
			x12 = 0u32;
			loop {
				if !(x12 < 32u32) { break; }
				let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				(t13.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x12)) as u64) as usize) as *mut u32).write_unaligned((t12.wrapping_add((x11.wrapping_add(4u32.wrapping_mul(x12)) as u64) as usize) as *const u32).read_unaligned());
				let t14 = x12;
				x12 = x12.wrapping_add(1u32);
			}
			let t15 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t16 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t15, (t16.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((1u32) as u32)) & (1u32))) != 0) {
			let t17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x13 = (t17.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul((arg2.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_mul(8u32).wrapping_add(1u32)));
			x14 = 0u32;
			loop {
				if !(x14 < 32u32) { break; }
				let t18 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t19 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				(t19.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x14)) as u64) as usize) as *mut u32).write_unaligned((t18.wrapping_add((x13.wrapping_add(4u32.wrapping_mul(x14)) as u64) as usize) as *const u32).read_unaligned());
				let t20 = x14;
				x14 = x14.wrapping_add(1u32);
			}
			let t21 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t22 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t21, (t22.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((2u32) as u32)) & (1u32))) != 0) {
			let t23 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x15 = (t23.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul((arg2.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_mul(8u32).wrapping_add(2u32)));
			x16 = 0u32;
			loop {
				if !(x16 < 32u32) { break; }
				let t24 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t25 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				(t25.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x16)) as u64) as usize) as *mut u32).write_unaligned((t24.wrapping_add((x15.wrapping_add(4u32.wrapping_mul(x16)) as u64) as usize) as *const u32).read_unaligned());
				let t26 = x16;
				x16 = x16.wrapping_add(1u32);
			}
			let t27 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t28 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t27, (t28.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((3u32) as u32)) & (1u32))) != 0) {
			let t29 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x17 = (t29.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul((arg2.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_mul(8u32).wrapping_add(3u32)));
			x18 = 0u32;
			loop {
				if !(x18 < 32u32) { break; }
				let t30 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t31 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				(t31.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x18)) as u64) as usize) as *mut u32).write_unaligned((t30.wrapping_add((x17.wrapping_add(4u32.wrapping_mul(x18)) as u64) as usize) as *const u32).read_unaligned());
				let t32 = x18;
				x18 = x18.wrapping_add(1u32);
			}
			let t33 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t34 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t33, (t34.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((4u32) as u32)) & (1u32))) != 0) {
			let t35 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x19 = (t35.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul((arg2.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_mul(8u32).wrapping_add(4u32)));
			x20 = 0u32;
			loop {
				if !(x20 < 32u32) { break; }
				let t36 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t37 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				(t37.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x20)) as u64) as usize) as *mut u32).write_unaligned((t36.wrapping_add((x19.wrapping_add(4u32.wrapping_mul(x20)) as u64) as usize) as *const u32).read_unaligned());
				let t38 = x20;
				x20 = x20.wrapping_add(1u32);
			}
			let t39 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t40 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t39, (t40.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((5u32) as u32)) & (1u32))) != 0) {
			let t41 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x21 = (t41.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul((arg2.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_mul(8u32).wrapping_add(5u32)));
			x22 = 0u32;
			loop {
				if !(x22 < 32u32) { break; }
				let t42 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t43 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				(t43.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x22)) as u64) as usize) as *mut u32).write_unaligned((t42.wrapping_add((x21.wrapping_add(4u32.wrapping_mul(x22)) as u64) as usize) as *const u32).read_unaligned());
				let t44 = x22;
				x22 = x22.wrapping_add(1u32);
			}
			let t45 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t46 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t45, (t46.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((6u32) as u32)) & (1u32))) != 0) {
			let t47 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x23 = (t47.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul((arg2.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_mul(8u32).wrapping_add(6u32)));
			x24 = 0u32;
			loop {
				if !(x24 < 32u32) { break; }
				let t48 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t49 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				(t49.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x24)) as u64) as usize) as *mut u32).write_unaligned((t48.wrapping_add((x23.wrapping_add(4u32.wrapping_mul(x24)) as u64) as usize) as *const u32).read_unaligned());
				let t50 = x24;
				x24 = x24.wrapping_add(1u32);
			}
			let t51 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t52 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t51, (t52.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((7u32) as u32)) & (1u32))) != 0) {
			let t53 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x25 = (t53.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul((arg2.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_mul(8u32).wrapping_add(7u32)));
			x26 = 0u32;
			loop {
				if !(x26 < 32u32) { break; }
				let t54 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t55 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				(t55.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x26)) as u64) as usize) as *mut u32).write_unaligned((t54.wrapping_add((x25.wrapping_add(4u32.wrapping_mul(x26)) as u64) as usize) as *const u32).read_unaligned());
				let t56 = x26;
				x26 = x26.wrapping_add(1u32);
			}
			let t57 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t58 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t57, (t58.wrapping_add(24usize) as *const u64).read_unaligned());
		}
	}
}

/// `wv_rfits`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i89486583aa2c84a5(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<2>, x3: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let mut x5 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = iota(x0i);
		let t2 = ix_on(t0, t1);
		let t3 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t2, 144);
		let t4: R<1>;
		let t5 = bits(&t0);
		if t5.count_ones() <= 2 {
			let t6 = core::mem::transmute::<R<2>, [u32; 16]>(t3);
			let t7 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let mut t8 = [0u32; 8];
			let mut t9 = t5;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), ((t6[8 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8, t7[j]);
				t8[j] = t10;
			}
			t4 = core::mem::transmute::<[u32; 8], R<1>>(t8);
		} else {
			t4 = i6b371e870e33c626(l, lid0, t0, t3, x1);
		}
		let t11 = splat(x4);
		let t12: R<1> = R([vcltq_u32(t11[0], t4[0])]);
		t0 = R([vandq_u32(t0[0], t12[0])]);
		if !any(&t0) { break; }
		let t13: R<1>;
		let t14 = bits(&t0);
		if t14.count_ones() <= 2 {
			let t15 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let mut t16 = [0u32; 8];
			let mut t17 = t14;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t15[j], x4);
				t16[j] = t18;
			}
			t13 = core::mem::transmute::<[u32; 8], R<1>>(t16);
		} else {
			let t19 = splat(x4);
			t13 = i76407ef7fb0397e1(l, lid0, t0, x1, t19);
		}
		x5 = t13;
		let t20 = ix_on(t0, t1);
		let t21 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t20, 144);
		let t22: R<1> = R([x5[0]]);
		let t23 = t21 + cat_w(t22, Z1);
		let t24 = lda_u32(t23, t0);
		let t25 = splat(3u32);
		let t26: R<1> = R([vceqq_u32(t24[0], t25[0])]);
		let t27: R<1> = R([vandq_u32(t0[0], t26[0])]);
		if any(&t27) {
			let t28: R<2>;
			let t29 = bits(&t27);
			if t29.count_ones() <= 2 {
				let t30 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
				let t31 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
				let mut t32 = [0u32; 16];
				let mut t33 = t29;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					let t34 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t30[8 + j] as u64) << 32 | t30[j] as u64) as usize as *const u8, t31[j], x4);
					let t35: u64 = t34 as u64;
					t32[j] = t35 as u32;
					t32[8 + j] = (t35 >> 32) as u32;
				}
				t28 = core::mem::transmute::<[u32; 16], R<2>>(t32);
			} else {
				let t36 = splat(x4);
				t28 = ida10d64194e4ab8c(l, lid0, t27, x2, x3, t36);
			}
			let t37 = ix_on(t27, t1);
			let t38 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t37, 144);
			let t39 = splat(4u32);
			let t40: R<1> = R([vaddq_u32(x5[0], t39[0])]);
			let t41: R<1> = R([t40[0]]);
			let t42 = t38 + cat_w(t41, Z1);
			let t43 = lda_u32(t42, t27);
			let t44: R<1> = R([vshlq_u32(t43[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
			let t45 = splat(255u32);
			let t46: R<1> = R([vandq_u32(t44[0], t45[0])]);
			let t47: R<2>;
			let t48 = bits(&t27);
			if t48.count_ones() <= 2 {
				let t49 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
				let t50 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
				let t51 = core::mem::transmute::<R<1>, [u32; 8]>(t46);
				let mut t52 = [0u32; 16];
				let mut t53 = t48;
				while t53 != 0 {
					let j = t53.trailing_zeros() as usize;
					t53 &= t53 - 1;
					let t54 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t49[8 + j] as u64) << 32 | t49[j] as u64) as usize as *const u8, t50[j], t51[j]);
					let t55: u64 = t54 as u64;
					t52[j] = t55 as u32;
					t52[8 + j] = (t55 >> 32) as u32;
				}
				t47 = core::mem::transmute::<[u32; 16], R<2>>(t52);
			} else {
				t47 = ida10d64194e4ab8c(l, lid0, t27, x2, x3, t46);
			}
			let t56 = ne64(t28, t47);
			let t57: R<1> = R([vandq_u32(t27[0], t56[0])]);
			{
				let t58 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t57[0], t58[0], res[0])]);
				live = R([vbicq_u32(live[0], t57[0])]);
			}
		}
		let t59: R<1> = R([vbicq_u32(t0[0], t26[0])]);
		if any(&t59) {
			let t60 = ix_on(t59, t1);
			let t61 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t60, 144);
			let t62: R<1>;
			let t63 = bits(&t59);
			if t63.count_ones() <= 2 {
				let t64 = core::mem::transmute::<R<2>, [u32; 16]>(t61);
				let t65 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
				let mut t66 = [0u32; 8];
				let mut t67 = t63;
				while t67 != 0 {
					let j = t67.trailing_zeros() as usize;
					t67 &= t67 - 1;
					let t68 = id042711a209e12bd(l, lid0, splat(u32::MAX), ((t64[8 + j] as u64) << 32 | t64[j] as u64) as usize as *const u8, t65[j]);
					t66[j] = if t68 { u32::MAX } else { 0 };
				}
				t62 = core::mem::transmute::<[u32; 8], R<1>>(t66);
			} else {
				t62 = i8923314ba697ade8(l, lid0, t59, t61, x5);
			}
			let t69: R<1> = R([vandq_u32(t59[0], t62[0])]);
			let mut t70: R<1> = t62;
			if any(&t69) {
				let t71: R<2>;
				let t72 = bits(&t69);
				if t72.count_ones() <= 2 {
					let t73 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
					let t74 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
					let mut t75 = [0u32; 16];
					let mut t76 = t72;
					while t76 != 0 {
						let j = t76.trailing_zeros() as usize;
						t76 &= t76 - 1;
						let t77 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t73[8 + j] as u64) << 32 | t73[j] as u64) as usize as *const u8, t74[j], x4);
						let t78: u64 = t77 as u64;
						t75[j] = t78 as u32;
						t75[8 + j] = (t78 >> 32) as u32;
					}
					t71 = core::mem::transmute::<[u32; 16], R<2>>(t75);
				} else {
					let t79 = splat(x4);
					t71 = ida10d64194e4ab8c(l, lid0, t69, x2, x3, t79);
				}
				let t80 = ie16a37e3a9783953(l, lid0, t69, x0b, x0i, x5);
				let t81 = ne64(t71, t80);
				t70 = R([vbslq_u32(t69[0], t81[0], t70[0])]);
			}
			let t82: R<1> = R([vandq_u32(t59[0], t70[0])]);
			{
				let t83 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t82[0], t83[0], res[0])]);
				live = R([vbicq_u32(live[0], t82[0])]);
			}
		}
		let t84: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t85 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t86 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t86[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `wv_seeds`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8969a1015fadead2(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: u32) -> u32 {
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x6 = (x2.wrapping_add(352usize) as *const u32).read_unaligned();
	let mut t0: bool = x5 != 3u32;
	if t0 {
		t0 = x5 != 5u32;
	}
	let mut t1: bool = t0;
	if t1 {
		t1 = x6 != 0u32;
	}
	let mut t2: bool = t1;
	if t2 {
		t2 = (x2.wrapping_add(356usize) as *const u32).read_unaligned() != 0u32;
	}
	if t2 {
		res = 0u32;
		return res;
	}
	if ((x5) == (5u32)) {
		let t3 = i95883d5f5c3defea(l, lid0, live, x2);
		res = (x0.wrapping_add(600usize) as *const u32).read_unaligned().wrapping_mul(t3);
		return res;
	}
	if ((x5) == (6u32)) {
		let t4: u32;
		if (((x4.wrapping_add(344usize) as *const u64).read_unaligned()) != (0u64)) {
			t4 = 0u32;
		} else {
			t4 = (x0.wrapping_add(576usize) as *const u32).read_unaligned();
		}
		res = t4;
		return res;
	}
	if ((x5) == (0u32)) {
		let t5 = iedeb8262966b3b5c(l, lid0, live, x1);
		res = (x0.wrapping_add(532usize) as *const u32).read_unaligned().wrapping_add((x0.wrapping_add(592usize) as *const u32).read_unaligned()).wrapping_mul(t5);
		return res;
	}
	if ((x5) == (1u32)) {
		res = (x0.wrapping_add(544usize) as *const u32).read_unaligned().wrapping_add((x0.wrapping_add(576usize) as *const u32).read_unaligned());
		return res;
	}
	let mut t6: bool = x5 == 2u32;
	if t6 {
		t6 = x6 >= 2u32;
	}
	let mut t7: bool = t6;
	if t7 {
		t7 = (x2.wrapping_add(364usize) as *const u32).read_unaligned() != 2u32;
	}
	if t7 {
		let t8 = iaf5fc2e7cff61c76(l, lid0, live, x0, x2);
		res = (x0.wrapping_add(568usize) as *const u32).read_unaligned().wrapping_sub(t8);
		return res;
	}
	if ((x5) == (2u32)) {
		let t9 = iaf5fc2e7cff61c76(l, lid0, live, x0, x2);
		res = (x0.wrapping_add(552usize) as *const u32).read_unaligned().wrapping_sub(t9).wrapping_add((x0.wrapping_add(576usize) as *const u32).read_unaligned());
		return res;
	}
	let mut t10: bool = x5 == 4u32;
	if t10 {
		t10 = (x2.wrapping_add(364usize) as *const u32).read_unaligned() == 0u32;
	}
	if t10 {
		res = 0u32;
		return res;
	}
	if ((x6) != (0u32)) {
		res = (x0.wrapping_add(560usize) as *const u32).read_unaligned().wrapping_mul((x3.wrapping_add(320usize) as *const u32).read_unaligned());
		return res;
	}
	let t11 = i95883d5f5c3defea(l, lid0, live, x2);
	res = (x0.wrapping_add(560usize) as *const u32).read_unaligned().wrapping_mul(t11);
	return res;
}

/// `ic_run_start`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8975444dc3212fe9(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut x2 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(12u64);
	x2 = lda_u32(t0, live);
	let t1 = x0 + splat64(16u64);
	let t2 = lda_u32(t1, live);
	let t3: R<1> = R([vcgeq_u32(x1[0], t2[0])]);
	let mut t4 = Z1;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	if any(&t5) {
		let t7: R<1>;
		let t8 = bits(&t5);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let mut t10 = [0u32; 8];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = ic222c997abfacc75(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8);
				t10[j] = t12;
			}
			t7 = core::mem::transmute::<[u32; 8], R<1>>(t10);
		} else {
			t7 = i2e9b44fd035b876b(l, lid0, t5, x0);
		}
		t4 = R([vbslq_u32(t5[0], t7[0], t4[0])]);
	}
	if any(&t6) {
		let t13: R<2>;
		let t14 = bits(&t6);
		if t14.count_ones() <= 2 {
			let t15 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let mut t16 = [0u32; 16];
			let mut t17 = t14;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = ibe3b12774145c74b(l, lid0, splat(u32::MAX), ((t15[8 + j] as u64) << 32 | t15[j] as u64) as usize as *const u8);
				let t19: u64 = t18 as usize as u64;
				t16[j] = t19 as u32;
				t16[8 + j] = (t19 >> 32) as u32;
			}
			t13 = core::mem::transmute::<[u32; 16], R<2>>(t16);
		} else {
			t13 = ibb3056cac68f2731(l, lid0, t6, x0);
		}
		let t20: R<1> = R([x1[0]]);
		let t21: R<1> = R([x2[0]]);
		let t22 = cat_w(t20, Z1) * cat_w(t21, Z1);
		let t23: R<2>;
		let t24 = bits(&t6);
		if t24.count_ones() <= 2 {
			let t25 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t26 = [0u32; 16];
			let mut t27 = t24;
			while t27 != 0 {
				let j = t27.trailing_zeros() as usize;
				t27 &= t27 - 1;
				let t28 = i889334a4d0167dda(l, lid0, splat(u32::MAX), t25[j]);
				let t29: u64 = t28;
				t26[j] = t29 as u32;
				t26[8 + j] = (t29 >> 32) as u32;
			}
			t23 = core::mem::transmute::<[u32; 16], R<2>>(t26);
		} else {
			t23 = i5ea57dfc800e1234(l, lid0, t6, x2);
		}
		let t30: R<2>;
		let t31 = bits(&t6);
		if t31.count_ones() <= 2 {
			let t32 = core::mem::transmute::<R<2>, [u32; 16]>(t13);
			let t33 = core::mem::transmute::<R<2>, [u32; 16]>(t22);
			let t34 = core::mem::transmute::<R<2>, [u32; 16]>(t23);
			let mut t35 = [0u32; 16];
			let mut t36 = t31;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				let t37 = i8c3f977d400ef2df(l, lid0, splat(u32::MAX), ((t32[8 + j] as u64) << 32 | t32[j] as u64) as usize as *const u8, (t33[8 + j] as u64) << 32 | t33[j] as u64, (t34[8 + j] as u64) << 32 | t34[j] as u64);
				let t38: u64 = t37;
				t35[j] = t38 as u32;
				t35[8 + j] = (t38 >> 32) as u32;
			}
			t30 = core::mem::transmute::<[u32; 16], R<2>>(t35);
		} else {
			t30 = i800022d4b7c7e079(l, lid0, t6, t13, t22, t23);
		}
		let t39: R<1> = R([t30[0]]);
		t4 = R([vbslq_u32(t6[0], t39[0], t4[0])]);
	}
	res = t4;
	return res;
}

/// `clif_f16_length`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i89cb8ce54b744ad9(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i190e9ae4ce8c7bf1(l, lid0, live, x0, x1, 2u32, x2);
	res = R([t0[0]]);
	return res;
}

/// `wv_dvalue`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i89e0db534143f1c2(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>, x3: R<2>, x4: R<1>, x5: R<1>) -> R<2> {
	let [mut x6, mut x7, mut x8, mut x9] = [Z1; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(255u32);
	x6 = R([vandq_u32(x5[0], t0[0])]);
	let t1: R<1> = R([vshlq_u32(x5[0], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))]);
	x7 = R([vandq_u32(t1[0], t0[0])]);
	let t2: R<1> = R([vshlq_u32(x5[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
	x8 = R([vandq_u32(t2[0], t0[0])]);
	let t3: R<1> = R([vceqq_u32(x7[0], t0[0])]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	{
		res = R(core::array::from_fn(|r| vbslq_u32(t4[0], x2[r], res[r])));
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t5 = splat(253u32);
		let t6: R<1> = R([vceqq_u32(x7[0], t5[0])]);
		let t7: R<1> = R([vandq_u32(live[0], t6[0])]);
		if any(&t7) {
			let t8 = x1 + splat64(32u64);
			let t9 = lda_u64(t8, t7);
			let t10 = splat(4u32);
			let t11: R<1> = R([vaddq_u32(t10[0], x6[0])]);
			let t12: R<1>;
			let t13 = bits(&t7);
			if t13.count_ones() <= 2 {
				let t14 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
				let t15 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
				let t16 = core::mem::transmute::<R<1>, [u32; 8]>(t11);
				let mut t17 = [0u32; 8];
				let mut t18 = t13;
				while t18 != 0 {
					let j = t18.trailing_zeros() as usize;
					t18 &= t18 - 1;
					let t19 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t14[8 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j], t16[j]);
					t17[j] = t19;
				}
				t12 = core::mem::transmute::<[u32; 8], R<1>>(t17);
			} else {
				t12 = i5eb6b67aede8ef98(l, lid0, t7, x3, x4, t11);
			}
			let t20: R<1> = R([t12[0]]);
			let t21 = x3 + cat_w(t20, Z1);
			let t22 = lda_u32(t21, t7);
			let t23: R<2>;
			let t24 = bits(&t7);
			if t24.count_ones() <= 2 {
				let t25 = core::mem::transmute::<R<2>, [u32; 16]>(t9);
				let t26 = core::mem::transmute::<R<1>, [u32; 8]>(t22);
				let mut t27 = [0u32; 16];
				let mut t28 = t24;
				while t28 != 0 {
					let j = t28.trailing_zeros() as usize;
					t28 &= t28 - 1;
					let t29 = i358eb926e38b5413(l, lid0, splat(u32::MAX), ((t25[8 + j] as u64) << 32 | t25[j] as u64) as usize as *const u8, t26[j]);
					let t30: u64 = t29 as u64;
					t27[j] = t30 as u32;
					t27[8 + j] = (t30 >> 32) as u32;
				}
				t23 = core::mem::transmute::<[u32; 16], R<2>>(t27);
			} else {
				t23 = i161679ae21517bdb(l, lid0, t7, t9, t22);
			}
			res = R(core::array::from_fn(|r| vbslq_u32(t7[0], t23[r], res[r])));
			live = R([vbicq_u32(live[0], t7[0])]);
		}
		if any(&live) {
			let t31 = splat(6u32);
			let t32: R<1> = R([vceqq_u32(x7[0], t31[0])]);
			let t33: R<1> = R([vceqq_u32(x6[0], t0[0])]);
			let t34: R<1> = R([vorrq_u32(t32[0], t33[0])]);
			let mut t35 = Z1;
			let t36: R<1> = R([vandq_u32(live[0], t34[0])]);
			let t37: R<1> = R([vbicq_u32(live[0], t34[0])]);
			{
				let t38 = Z1;
				t35 = R([vbslq_u32(t36[0], t38[0], t35[0])]);
			}
			if any(&t37) {
				let t39 = splat(4u32);
				let t40: R<1> = R([vaddq_u32(t39[0], x6[0])]);
				let t41: R<1>;
				let t42 = bits(&t37);
				if t42.count_ones() <= 2 {
					let t43 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
					let t44 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
					let t45 = core::mem::transmute::<R<1>, [u32; 8]>(t40);
					let mut t46 = [0u32; 8];
					let mut t47 = t42;
					while t47 != 0 {
						let j = t47.trailing_zeros() as usize;
						t47 &= t47 - 1;
						let t48 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t43[8 + j] as u64) << 32 | t43[j] as u64) as usize as *const u8, t44[j], t45[j]);
						t46[j] = t48;
					}
					t41 = core::mem::transmute::<[u32; 8], R<1>>(t46);
				} else {
					t41 = i5eb6b67aede8ef98(l, lid0, t37, x3, x4, t40);
				}
				let t49: R<1> = R([t41[0]]);
				let t50 = x3 + cat_w(t49, Z1);
				let t51 = lda_u32(t50, t37);
				t35 = R([vbslq_u32(t37[0], t51[0], t35[0])]);
			}
			x9 = t35;
			let t52: R<2>;
			let t53 = bits(&live);
			if t53.count_ones() <= 2 {
				let t54 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
				let t55 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
				let t56 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
				let t57 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
				let t58 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
				let t59 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
				let mut t60 = [0u32; 16];
				let mut t61 = t53;
				while t61 != 0 {
					let j = t61.trailing_zeros() as usize;
					t61 &= t61 - 1;
					let t62 = ic942b5ce8c0200df(l, lid0, splat(u32::MAX), ((t54[8 + j] as u64) << 32 | t54[j] as u64) as usize as *const u8, ((t55[8 + j] as u64) << 32 | t55[j] as u64) as usize as *const u8, ((t56[8 + j] as u64) << 32 | t56[j] as u64) as i64, t57[j], t58[j], t59[j]);
					t60[j] = vgetq_lane_u32::<0>(t62[0]);
					t60[8 + j] = vgetq_lane_u32::<0>(t62[1]);
				}
				t52 = core::mem::transmute::<[u32; 16], R<2>>(t60);
			} else {
				t52 = i9480bf08f79728b4(l, lid0, live, x0, x1, x2, x7, x9, x8);
			}
			res = R(core::array::from_fn(|r| vbslq_u32(live[0], t52[r], res[r])));
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `cache_open_open_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i89f023a06e8963f2(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: u64 = 0;
	let mut x13: bool = false;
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
		x12 = (arg2 as *const u64).read_unaligned();
		let mut t11: bool = (x11.wrapping_add(336usize) as *const u64).read_unaligned() == 0u64;
		if t11 {
			t11 = (x11.wrapping_add(328usize) as *const u64).read_unaligned() == x12;
		}
		x13 = t11;
		(x11.wrapping_add(320usize) as *mut u64).write_unaligned(64u64);
		let t12: u32;
		if x13 {
			t12 = 1u32;
		} else {
			t12 = 0u32;
		}
		(x11.wrapping_add(344usize) as *mut u64).write_unaligned(t12 as u64);
		if !(x13) {
			(x11.wrapping_add(352usize) as *mut u64).write_unaligned(0u64);
			(x11.wrapping_add(360usize) as *mut u64).write_unaligned(0u64);
			(x11.wrapping_add(368usize) as *mut u64).write_unaligned(0u64);
			(x11.wrapping_add(376usize) as *mut u64).write_unaligned(0u64);
			(x11.wrapping_add(328usize) as *mut u64).write_unaligned(0u64);
		}
		(x11.wrapping_add(336usize) as *mut u64).write_unaligned(1u64);
	}
}

/// `delta_wide_grid`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8a5db54fa690bdfb(l: &Launch, lid0: u32, arg5: *const u8, x1: *const u8) {
	let mut x2: *const u8 = core::ptr::null();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = splat(u32::MAX);
	x2 = i17446045e25d06db(l, lid0, arg5, x1);
	x3 = 0u32;
	x4 = 0u32;
	loop {
		if !(x4 < (x1.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
		(x2.wrapping_add((3u32.wrapping_add(x4) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x3);
		x3 = x3.wrapping_add((arg5.wrapping_add((x4.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)).wrapping_add(137u32 & (!15u32)).wrapping_add(64u32).wrapping_add(3u32.wrapping_mul((x1 as *const u32).read_unaligned())) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t0 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	(x2.wrapping_add((3u32.wrapping_add((x1.wrapping_add(8usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x3);
	(x2.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x3);
	(x2.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
	(x2.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
}

/// `consolidate_open_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8a736af0189a1ff8(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `sk_counter_add`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8a9a5e70d8177ca8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: i64) {
	let mut x3 = Z1;
	let mut live = k;
	if !any(&live) { return; }
	x3 = ie2ce9d5c0b08a4d6(l, lid0, live, x1);
	let t0 = ix_on(live, x3);
	let t1 = x0.wrapping_add(336usize) as *const u32;
	let mut t2 = Z1;
	let t3 = words1(t0);
	t2 = ldj_u32(|j| t1.add(t3[j] as usize) as *const u8);
	let t4 = i8fa391c66739d81b(l, lid0, live, x1);
	let t5 = splat(x2 as u32);
	let t6: R<1> = R([vmulq_u32(t4[0], t5[0])]);
	let t7: R<1> = R([vaddq_u32(t2[0], t6[0])]);
	let t8 = words1(x3);
	stj_u32(live, t7, |j| (x0.wrapping_add(336usize) as *mut u32).add(t8[j] as usize) as *mut u8);
}

/// `merge_stats_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8aa58e6b37985b56(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ibdd5359f609cf162(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ibdd5359f609cf162(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `state_get`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8aaa473b7933782c(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i7f11222f6092c9ac(l, lid0, live, x0, x1, x2);
	let t1 = i0b6c449cdedff4b9(l, lid0, live, x0, t0);
	res = ic3ca8016af313954(l, lid0, live, t1.as_ptr(), x2, x3);
	return res;
}

/// `house_probe_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8ac4e926e4182c38(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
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
				let mut t7 = [0u32; 8];
				let mut t8 = t6;
				while t8 != 0 {
					let j = t8.trailing_zeros() as usize;
					t8 &= t8 - 1;
					let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
					t7[j] = if t9 { u32::MAX } else { 0 };
				}
				t5 = core::mem::transmute::<[u32; 8], R<1>>(t7);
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
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t10)[j]);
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
		let t19 = ia9dc8d7a24c2a0e8(l, lid0, splat(u32::MAX), arg0, x17, x18, x21, x15_8, x22);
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
		let t27 = ia9dc8d7a24c2a0e8(l, lid0, t23, arg0, x17, x18, x21, x15_8, x22);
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
	let t34 = i6223205258cc3a4b(l, lid0, splat(u32::MAX), x20, x9, x10, arg8);
	x20 = splat(t34);
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t35 = iota(x9);
		let t36: R<1> = R([vceqq_u32(t35[0], t15[0])]);
		let t37: R<1> = R([vandq_u32(live[0], t36[0])]);
		{
			let t38 = splat64(x18 as usize as u64);
			let t39 = i5e3ec8b09dba24e5(l, lid0, t37, t38, x20);
			let t40 = bits(&t37);
			if t40 != 0 {
			    let j = 31 - t40.leading_zeros() as usize;
			    (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t39)[j]);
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
			let t45 = ia9dc8d7a24c2a0e8(l, lid0, t43, arg0, x17, x18, x21, x15_8, x26);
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
		let t49 = ib959f363e7329cc2(l, lid0, splat(u32::MAX), x27, x9, x10, arg8);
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
					let mut t58 = [0u32; 16];
					let mut t59 = t57;
					while t59 != 0 {
						let j = t59.trailing_zeros() as usize;
						t59 &= t59 - 1;
						let t60 = i9289edb44abadcb5(l, lid0, splat(u32::MAX), x17, x26.wrapping_add(j as u32), x30);
						let t61: u64 = t60 as u64;
						t58[j] = t61 as u32;
						t58[8 + j] = (t61 >> 32) as u32;
					}
					t56 = core::mem::transmute::<[u32; 16], R<2>>(t58);
				} else {
					t56 = i762bee3b00dd7ed0(l, lid0, t53, x17, x26, x30);
				}
				let t62 = bits(&t53);
				if t62.count_ones() <= 2 {
					let t63 = core::mem::transmute::<R<1>, [u32; 8]>(x29);
					let t64 = core::mem::transmute::<R<2>, [u32; 16]>(t56);
					let mut t65 = t62;
					while t65 != 0 {
						let j = t65.trailing_zeros() as usize;
						t65 &= t65 - 1;
						ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x18, t63[j], x30, ((t64[8 + j] as u64) << 32 | t64[j] as u64) as i64);
					}
				} else {
					let t66 = splat64(x18 as usize as u64);
					let t67 = splat(x30);
					ieada0311f9031904(l, lid0, t53, t66, x29, t67, t56);
				}
				let t68 = x30;
				x30 = x30.wrapping_add(1u32);
			}
			x31 = 0u32;
			loop {
				if !(x31 < 3u32) { break; }
				let t69: R<2>;
				let t70 = bits(&t53);
				if t70.count_ones() <= 2 {
					let mut t71 = [0u32; 16];
					let mut t72 = t70;
					while t72 != 0 {
						let j = t72.trailing_zeros() as usize;
						t72 &= t72 - 1;
						let t73 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), x16, x26.wrapping_add(j as u32), x31);
						let t74: u64 = t73 as u64;
						t71[j] = t74 as u32;
						t71[8 + j] = (t74 >> 32) as u32;
					}
					t69 = core::mem::transmute::<[u32; 16], R<2>>(t71);
				} else {
					let t75 = splat64(x16 as usize as u64);
					let t76 = splat(x31);
					t69 = ida10d64194e4ab8c(l, lid0, t53, t75, t41, t76);
				}
				let t77 = bits(&t53);
				if t77.count_ones() <= 2 {
					let t78 = core::mem::transmute::<R<1>, [u32; 8]>(x29);
					let t79 = core::mem::transmute::<R<2>, [u32; 16]>(t69);
					let mut t80 = t77;
					while t80 != 0 {
						let j = t80.trailing_zeros() as usize;
						t80 &= t80 - 1;
						ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x18, t78[j], 4u32.wrapping_add(x31), ((t79[8 + j] as u64) << 32 | t79[j] as u64) as i64);
					}
				} else {
					let t81 = splat64(x18 as usize as u64);
					let t82 = splat(4u32.wrapping_add(x31));
					ieada0311f9031904(l, lid0, t53, t81, x29, t82, t69);
				}
				let t83 = x31;
				x31 = x31.wrapping_add(1u32);
			}
			let t84 = splat64(x18 as usize as u64);
			let t85 = splat(1i32 as u32);
			i1795bd3a2d78c4bf(l, lid0, t53, t84, x29, t85);
		}
		if (((x26) as u64 + 7) <= u32::MAX as u64 && ((x26) as u64) >= ((x19) as u64)) {
		} else if ((x26) as u64 + 7) < ((x19) as u64) {
			let t86: R<1> = R([vcneq_u32(x27[0], t15[0])]);
			let t87 = splat(if x23 != 4294967295u32 { u32::MAX } else { 0 });
			let t88: R<1> = R([vandq_u32(t86[0], t87[0])]);
			let mut t89 = Z1;
			let t90: R<1> = R([vmvnq_u32(t88[0])]);
			{
				let t91 = splat(1u32);
				t89 = R([vbslq_u32(t88[0], t91[0], t89[0])]);
			}
			{
				t89 = R([vbslq_u32(t90[0], t15[0], t89[0])]);
			}
			let t92: R<1> = R([vmlaq_u32(vdupq_n_u32(x26.wrapping_mul(40u32).wrapping_add(320u32).wrapping_add(32u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(40u32))]);
			let t93 = words1(t92);
			stjf_u32(t89, |j| (x17 as *mut u8).add(t93[j] as usize * 1));
		} else {
			let t94 = splat(x19);
			let t95: R<1> = R([vcltq_u32(t41[0], t94[0])]);
			let t96: R<1> = R([vandq_u32(live[0], t95[0])]);
			{
				let t97: R<1> = R([vcneq_u32(x27[0], t15[0])]);
				let t98 = splat(if x23 != 4294967295u32 { u32::MAX } else { 0 });
				let t99: R<1> = R([vandq_u32(t97[0], t98[0])]);
				let mut t100 = Z1;
				let t101: R<1> = R([vandq_u32(t96[0], t99[0])]);
				let t102: R<1> = R([vbicq_u32(t96[0], t99[0])]);
				{
					let t103 = splat(1u32);
					t100 = R([vbslq_u32(t101[0], t103[0], t100[0])]);
				}
				{
					t100 = R([vbslq_u32(t102[0], t15[0], t100[0])]);
				}
				let t104: R<1> = R([vmlaq_u32(vdupq_n_u32(x26.wrapping_mul(40u32).wrapping_add(320u32).wrapping_add(32u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(40u32))]);
				let t105 = words1(t104);
				stj_u32(t96, t100, |j| (x17 as *mut u8).add(t105[j] as usize * 1));
			}
		}
		x24 = R([vaddq_u32(x24[0], x28_4[0])]);
		x25 = x25.wrapping_add(x10);
	}
}

/// `own_print`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8b38224802cf6ea6(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<2>, x3: R<1>) -> R<1> {
	let mut x5: u32 = 0;
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x4 = splat64(2685821657736338717u64);
	x5 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x5);
		let t2: R<1> = R([vcltq_u32(t1[0], x3[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3 = x2 + splat64((x5 as u64).wrapping_mul(4u64));
		let t4 = lda_u32(t3, t0);
		let t5 = ia76361ed1946403f(l, lid0, t0, x0b, x0i, x1, t4);
		let t6 = x4 ^ t5;
		let t7 = t6 * splat64(15485907386658061715u64);
		x4 = R(core::array::from_fn(|r| vbslq_u32(t0[0], t7[r], x4[r])));
		let t8: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t9 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	let t10 = shr64(x4, 56u64 as u32);
	res = R([t10[0]]);
	return res;
}

/// `ch_reaches`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8b527b860516e8ab(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: u32) -> bool {
	let mut x5: u32 = 0;
	let mut x6: bool = false;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: bool = false;
	let mut x11: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x5 = 0u32;
	loop {
		if !(x5 < x1) { break; }
		let t0 = id35bf2747be6f847(l, lid0, live, x0, x5);
		(x0.wrapping_add((2560u32.wrapping_add(24u32.wrapping_mul(x5)).wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(t0 & (!4u32));
		let t1 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	x6 = 1i32 != 0;
	't2: loop {
		if !x6 { break; }
		x6 = 0i32 != 0;
		x7 = 0u32;
		't3: loop {
			if !(x7 < x1) { break; }
			't4: {
				let t5 = ic077ab10d12695df(l, lid0, live, x0, x7);
				let mut t6: bool = !t5;
				if !t6 {
					let t7 = id35bf2747be6f847(l, lid0, live, x0, x7);
					t6 = (t7 & 4u32) != 0u32;
				}
				if t6 {
					break 't4;
				}
				x8 = i60a2dbc96efbf7d7(l, lid0, live, x0, x2, x7);
				x9 = 0u32;
				't8: loop {
					if !(x9 < x1) { break; }
					't9: {
						let t10 = ic077ab10d12695df(l, lid0, live, x0, x9);
						let mut t11: bool = !t10;
						if !t11 {
							let t12 = i60a2dbc96efbf7d7(l, lid0, live, x0, x2, x9);
							let mut t13: bool = t12 != x3;
							if t13 {
								let t14 = id35bf2747be6f847(l, lid0, live, x0, x9);
								t13 = (t14 & 4u32) == 0u32;
							}
							t11 = t13;
						}
						let mut t15 = splat(if t11 { u32::MAX } else { 0 });
						if !(t11) {
							let t16 = i79cdf4edddbe9dd1(l, lid0, live, x0, x2, x9, x8);
							t15 = R([vmvnq_u32(t16[0])]);
						}
						let t17: R<1> = R([vandq_u32(t15[0], live[0])]);
						if any(&t17) {
							break 't9;
						}
						let t18 = id35bf2747be6f847(l, lid0, live, x0, x7);
						(x0.wrapping_add((2560u32.wrapping_add(24u32.wrapping_mul(x7)).wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(t18 | 4u32);
						x6 = 1i32 != 0;
						break 't8;
					}
					let t19 = x9;
					x9 = x9.wrapping_add(1u32);
				}
			}
			let t20 = x7;
			x7 = x7.wrapping_add(1u32);
		}
	}
	x10 = 0i32 != 0;
	x11 = 0u32;
	loop {
		if !(x11 < x1) { break; }
		let t21 = id35bf2747be6f847(l, lid0, live, x0, x11);
		let mut t22: bool = (t21 & 4u32) != 0u32;
		if t22 {
			let t23 = i60a2dbc96efbf7d7(l, lid0, live, x0, x2, x11);
			t22 = t23 == x4;
		}
		if t22 {
			x10 = 1i32 != 0;
		}
		let t24 = id35bf2747be6f847(l, lid0, live, x0, x11);
		(x0.wrapping_add((2560u32.wrapping_add(24u32.wrapping_mul(x11)).wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(t24 & (!4u32));
		let t25 = x11;
		x11 = x11.wrapping_add(1u32);
	}
	res = x10;
	return res;
}

/// `ch_pv_empty`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8b77244ceb7879f3(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2b: *const u8, x2i: u32, x3: R<1>) -> R<1> {
	let mut x4 = Z1;
	let mut live = k;
	let mut res = Z1;
	x4 = ie8cd3526ec4f212f(l, lid0, live, x0, x1, x2b, x2i, x3);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vcneq_u32(x4[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	let mut t3: R<1> = t1;
	if any(&t2) {
		let t4: R<1>;
		let t5 = bits(&t2);
		if t5.count_ones() <= 2 {
			let t6 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
			let t7 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
			let mut t8 = [0u32; 8];
			let mut t9 = t5;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), ((t6[8 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8, t7[j], 4u32);
				t8[j] = t10;
			}
			t4 = core::mem::transmute::<[u32; 8], R<1>>(t8);
		} else {
			t4 = ie9dee7158312ecf0(l, lid0, t2, x1, x4, 4u32);
		}
		let t11 = splat(1u32);
		let t12: R<1> = R([vceqq_u32(t4[0], t11[0])]);
		let t13: R<1> = R([vbicq_u32(t2[0], t12[0])]);
		let mut t14: R<1> = t12;
		if any(&t13) {
			let t15: R<1>;
			let t16 = bits(&t13);
			if t16.count_ones() <= 2 {
				let t17 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
				let t18 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
				let mut t19 = [0u32; 8];
				let mut t20 = t16;
				while t20 != 0 {
					let j = t20.trailing_zeros() as usize;
					t20 &= t20 - 1;
					let t21 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), ((t17[8 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8, t18[j], 4u32);
					t19[j] = t21;
				}
				t15 = core::mem::transmute::<[u32; 8], R<1>>(t19);
			} else {
				t15 = ie9dee7158312ecf0(l, lid0, t13, x1, x4, 4u32);
			}
			let t22 = splat(2u32);
			let t23: R<1> = R([vceqq_u32(t15[0], t22[0])]);
			t14 = R([vbslq_u32(t13[0], t23[0], t14[0])]);
		}
		t3 = R([vbslq_u32(t2[0], t14[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `rr_first`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8b8f2f81eb506d91(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	res = ief41f95d6ccb89c5(l, lid0, live, (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(40usize), x1);
	return res;
}

/// `ch_is_agg`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8b940927d6db7cbc(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: R<1>) -> R<1> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(a0 as usize as u64);
	let t1 = splat(a1);
	let t2 = splat(4u32);
	let t3 = ie66e47c31f67939d(l, lid0, live, t0, t1, x2, t2);
	let t4 = i3101405974d17494(l, lid0, live, x1, 28u32);
	res = eq64(t3, t4);
	return res;
}

/// `atoms_find`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8b9f583bcaa74dcc(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<2>) -> R<1> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let [mut x7, mut x8, mut x9, mut x10] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = ib4824771414547f4(l, lid0, live, x0, 0u32);
	let t0 = ib4824771414547f4(l, lid0, live, x0, 32u32);
	x4 = x3.wrapping_add(t0);
	x5 = ib4824771414547f4(l, lid0, live, x0, 48u32);
	x6 = if4f8b1f886891105(l, lid0, live, x0, 80u32, 8u32);
	let t1 = shr64(x2, 32u64 as u32);
	x7 = R([t1[0]]);
	let t2: R<1> = R([x2[0]]);
	let t3 = splat(x5);
	x8 = R([vandq_u32(t2[0], t3[0])]);
	let mut t4 = live;
	loop {
		let t5 = splat(if true { u32::MAX } else { 0 });
		t4 = R([vandq_u32(t4[0], t5[0])]);
		if !any(&t4) { break; }
		let t6 = splat(8u32);
		let t7: R<1> = R([vmulq_u32(t6[0], x8[0])]);
		let t8 = splat(x6);
		let t9: R<1> = R([vaddq_u32(t8[0], t7[0])]);
		let t10 = ix_on(t4, t9);
		x9 = ld_u32(a0 as *const u8, t10, 1);
		let t11 = Z1;
		let t12: R<1> = R([vceqq_u32(x9[0], t11[0])]);
		let t13: R<1> = R([vandq_u32(t4[0], t12[0])]);
		{
			let t14 = splat(4294967295u32);
			res = R([vbslq_u32(t13[0], t14[0], res[0])]);
			live = R([vbicq_u32(live[0], t13[0])]);
		}
		let t15: R<1> = R([vandq_u32(t4[0], live[0])]);
		if any(&t15) {
			let t16 = splat(1u32);
			x10 = R([vsubq_u32(x9[0], t16[0])]);
			let t17: R<1> = R([vmulq_u32(t6[0], x8[0])]);
			let t18 = splat(x6);
			let t19: R<1> = R([vaddq_u32(t18[0], t17[0])]);
			let t20 = splat(4u32);
			let t21: R<1> = R([vaddq_u32(t19[0], t20[0])]);
			let t22 = ix_on(t15, t21);
			let t23 = ld_u32(a0 as *const u8, t22, 1);
			let t24: R<1> = R([vceqq_u32(t23[0], x7[0])]);
			let t25 = splat(x3);
			let t26: R<1> = R([vcgeq_u32(x10[0], t25[0])]);
			let t27: R<1> = R([vandq_u32(t24[0], t26[0])]);
			let t28 = splat(x4);
			let t29: R<1> = R([vcltq_u32(x10[0], t28[0])]);
			let t30: R<1> = R([vandq_u32(t27[0], t29[0])]);
			let t31: R<1> = R([vandq_u32(t15[0], t30[0])]);
			let mut t32: R<1> = t30;
			if any(&t31) {
				let t33 = splat(x3);
				let t34: R<1> = R([vsubq_u32(x10[0], t33[0])]);
				let t35: R<1>;
				let t36 = bits(&t31);
				if t36.count_ones() <= 2 {
					let t37 = core::mem::transmute::<R<1>, [u32; 8]>(t34);
					let mut t38 = [0u32; 8];
					let mut t39 = t36;
					while t39 != 0 {
						let j = t39.trailing_zeros() as usize;
						t39 &= t39 - 1;
						let t40 = ic3cbac88e427dff6(l, lid0, splat(u32::MAX), x0, t37[j], x1);
						t38[j] = vgetq_lane_u32::<0>(t40[0]);
					}
					t35 = core::mem::transmute::<[u32; 8], R<1>>(t38);
				} else {
					t35 = id60255e2188474b2(l, lid0, t31, x0, t34, x1);
				}
				t32 = R([vbslq_u32(t31[0], t35[0], t32[0])]);
			}
			let t41: R<1> = R([vandq_u32(t15[0], t32[0])]);
			{
				res = R([vbslq_u32(t41[0], x10[0], res[0])]);
				live = R([vbicq_u32(live[0], t41[0])]);
			}
		}
		let t42: R<1> = R([vandq_u32(t4[0], live[0])]);
		let t43 = splat(1u32);
		let t44: R<1> = R([vaddq_u32(x8[0], t43[0])]);
		let t45 = splat(x5);
		x8 = R([vandq_u32(t44[0], t45[0])]);
		t4 = R([vandq_u32(t4[0], live[0])]);
	}
	res
}

/// `po_entry`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8bda7011fb24be45(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<1>, x3: &mut R<1>, x4: &mut R<1>) -> R<1> {
	let mut x8: u32 = 0;
	let [mut x6, mut x7, mut x9] = [Z1; 3];
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x5 = i9c16d0930b1dc95d(l, lid0, live, x0, x1b, x1i, x2);
	let t0 = splat(4294967295u32);
	(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t0[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
	(*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t0[0], (*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0].0[0])]);
	let t1 = iota(x1i);
	let t2 = ix_on(live, t1);
	let t3 = ld_u64(x1b as *const u8, t2, 128);
	let t4 = i7b01f2ac2bfbaf36(l, lid0, live, x0, x1b, x1i, x2);
	let t5 = if1a36b5535dd44a3(l, lid0, live, t3, x5, t4);
	let t6: R<1> = R([vcneq_u32(t5[0], t0[0])]);
	let t7: R<1> = R([vandq_u32(live[0], t6[0])]);
	{
		res = R([vbslq_u32(t7[0], t0[0], res[0])]);
		live = R([vbicq_u32(live[0], t7[0])]);
	}
	if any(&live) {
		x6 = t0;
		x7 = R([x5[0]]);
		x8 = 0u32;
		let t8 = ix_on(live, t1);
		let t9 = ld_u64(x1b.wrapping_add(8u64 as usize) as *const u8, t8, 128);
		let t10 = t9 + splat64(320u64);
		x9 = lda_u32(t10, live);
		let mut t11 = live;
		loop {
			let t12 = bits(&t11);
			if t12.count_ones() <= 2 {
				let mut t13 = t12;
				while t13 != 0 {
					let j = t13.trailing_zeros() as usize;
					t13 &= t13 - 1;
					let t14 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
					let mut x6_j: u32 = t14[j];
					let t15 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
					let mut x7_j: u32 = t15[j];
					let mut x8_j: u32 = x8;
					let t16 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
					let mut x9_j: u32 = t16[j];
					loop {
						let mut t17: bool = x8_j < x9_j;
						if t17 {
							t17 = x6_j == 4294967295u32;
						}
						if !t17 { break; }
						let mut t18: bool = x7_j != 0u32;
						if t18 {
							t18 = (((((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(128)) as usize as u64) as u64).wrapping_add(8u64) as *const *const u8).read_unaligned().wrapping_add((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x8_j).wrapping_add(0u32))) as u64) as usize) as *const u32).read_unaligned() == x7_j;
						}
						if t18 {
							x6_j = x8_j;
						}
						let t19 = x8_j;
						x8_j = x8_j.wrapping_add(1u32);
					}
					let mut t20 = words1(x6);
					t20[j] = x6_j as u32;
					x6 = regs1(t20);
				}
				break;
			}
			let t21 = splat(x8);
			let t22: R<1> = R([vcltq_u32(t21[0], x9[0])]);
			let t23: R<1> = R([vceqq_u32(x6[0], t0[0])]);
			let t24: R<1> = R([vandq_u32(t22[0], t23[0])]);
			t11 = R([vandq_u32(t11[0], t24[0])]);
			if !any(&t11) { break; }
			let t25 = Z1;
			let t26: R<1> = R([vcneq_u32(x7[0], t25[0])]);
			let t27 = ix_on(t11, t1);
			let t28 = ld_u64(x1b.wrapping_add(8u64 as usize) as *const u8, t27, 128);
			let t29 = t28 + splat64(384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x8).wrapping_add(0u32))) as u64);
			let t30 = lda_u32(t29, t11);
			let t31: R<1> = R([vceqq_u32(t30[0], x7[0])]);
			let t32: R<1> = R([vandq_u32(t26[0], t31[0])]);
			let t33: R<1> = R([vandq_u32(t11[0], t32[0])]);
			{
				let t34 = splat(x8);
				x6 = R([vbslq_u32(t33[0], t34[0], x6[0])]);
			}
			let t35: R<1> = R([vandq_u32(t11[0], live[0])]);
			let t36 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t37: R<1> = R([vceqq_u32(x6[0], t0[0])]);
		let t38: R<1> = R([vandq_u32(live[0], t37[0])]);
		{
			res = R([vbslq_u32(t38[0], t0[0], res[0])]);
			live = R([vbicq_u32(live[0], t38[0])]);
		}
		if any(&live) {
			let t39 = ix_on(live, t1);
			let t40 = ld_u64(x1b.wrapping_add(8u64 as usize) as *const u8, t39, 128);
			let t41 = splat(8u32);
			let t42: R<1> = R([vmulq_u32(t41[0], x6[0])]);
			let t43 = splat(3u32);
			let t44: R<1> = R([vaddq_u32(t42[0], t43[0])]);
			let t45 = splat(4u32);
			let t46: R<1> = R([vmulq_u32(t45[0], t44[0])]);
			let t47 = splat(384u32);
			let t48: R<1> = R([vaddq_u32(t47[0], t46[0])]);
			let t49: R<1> = R([t48[0]]);
			let t50 = t40 + cat_w(t49, Z1);
			let t51 = lda_u32(t50, live);
			(*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t51[0], (*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0].0[0])]);
			let t52 = ix_on(live, t1);
			let t53 = ld_u64(x1b.wrapping_add(8u64 as usize) as *const u8, t52, 128);
			let t54: R<1> = R([vmulq_u32(t41[0], x6[0])]);
			let t55 = splat(2u32);
			let t56: R<1> = R([vaddq_u32(t54[0], t55[0])]);
			let t57: R<1> = R([vmulq_u32(t45[0], t56[0])]);
			let t58: R<1> = R([vaddq_u32(t47[0], t57[0])]);
			let t59: R<1> = R([t58[0]]);
			let t60 = t53 + cat_w(t59, Z1);
			let t61 = lda_u32(t60, live);
			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t61[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
			res = R([vbslq_u32(live[0], x6[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `ch_loc_col`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8befe95a94bef25a(l: &Launch, lid0: u32, k: R<1>, x0: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
	let t1 = splat(255u32);
	res = R([vandq_u32(t0[0], t1[0])]);
	return res;
}

/// `live_row`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8c22d796d15d4f22(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = x1;
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2: R<1> = R([vcneq_u32(x3[0], t1[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3 = iota(x0i);
		let t4 = ix_on(t0, t3);
		let t5 = ld_u64(x0b as *const u8, t4, 48);
		let t6 = i8606449c724b172b(l, lid0, t0, t5, x3);
		x5 = i35014abff3753d9e(l, lid0, t0, x0b, x0i, t6.as_ptr() as *const u8, 0u32, x2);
		let t7: R<1> = R([vcneq_u32(x5[0], t1[0])]);
		let t8: R<1> = R([vandq_u32(t0[0], t7[0])]);
		let mut t9: R<1> = t7;
		if any(&t8) {
			let t10 = ix_on(t8, t3);
			let t11 = ld_u64(x0b as *const u8, t10, 48);
			let t12 = i528d0ba5eb22eeb9(l, lid0, t8, t11, x1, x5);
			t9 = R([vbslq_u32(t8[0], t12[0], t9[0])]);
		}
		let t13: R<1> = R([vandq_u32(t0[0], t9[0])]);
		{
			res = R([vbslq_u32(t13[0], x5[0], res[0])]);
			live = R([vbicq_u32(live[0], t13[0])]);
		}
		let t14: R<1> = R([vandq_u32(t0[0], live[0])]);
		if any(&t14) {
			let t15 = iota(0u32);
			let t16 = ix_on(t14, t15);
			x3 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t16, 80);
		}
		let t17: R<1> = R([vandq_u32(t0[0], live[0])]);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t18 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t18[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `k0_nodes`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8c2e34f872a36041(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8, x2: u32) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	let t0: u32 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x2).wrapping_add(2u32))) as u64) as usize) as *const u64).read_unaligned() as u32;
	let t1 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t0);
	let t2: *const u8 = t1.wrapping_add((x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x2).wrapping_add(6u32))) as u64) as usize) as *const u64).read_unaligned() as usize);
	res = i0d692dfd4793cfb8(l, lid0, splat(u32::MAX), t2, 24u64);
	return res;
}

/// `ic_bits`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8c3f977d400ef2df(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u64, x2: u64) -> u64 {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u64 = 0;
	let mut x6: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	if !any(&live) { return res; }
	x3 = x1.wrapping_shr(6u64 as u32) as u32;
	x4 = (x1 & 63u64) as u32;
	x5 = (x0.wrapping_add((8u32.wrapping_mul(x3) as u64) as usize) as *const u64).read_unaligned();
	x6 = (x0.wrapping_add((8u32.wrapping_mul(x3).wrapping_add(8u32) as u64) as usize) as *const u64).read_unaligned();
	res = (x5.wrapping_shr((x4 as u64) as u32) | x6.wrapping_shl(1u64 as u32).wrapping_shl((63u32.wrapping_sub(x4) as u64) as u32)) & x2;
	return res;
}

/// `probe_within`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8c62707096ea8a73(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: i64, x3: i64) {
	let mut live = splat(u32::MAX);
	(x0.wrapping_add(184usize) as *mut u32).write_unaligned(x1);
	(x0.wrapping_add(192usize) as *mut i64).write_unaligned(x2);
	(x0.wrapping_add(200usize) as *mut i64).write_unaligned(x3);
}

/// `layer_entry`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8c672693af5a6bcf(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 80);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b as *const u8, t3, 80);
	let t5 = splat(112u32);
	let t6 = i9b1c3f4b861184ea(l, lid0, live, t4, t5, 8u32);
	let t7: R<1> = R([t6[0]]);
	let t8 = t2 + cat_w(t7, Z1);
	res = t8 + splat64(x1.wrapping_mul(120u32) as u64);
	return res;
}

/// `ch_round_chain`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8c83d117bdb4fef9(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> bool {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x4 = (x0.wrapping_add((x3.wrapping_add(48u32).wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
	x5 = (x0.wrapping_add((x3.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
	let mut t0: bool = x4 == x5;
	if !t0 {
		t0 = i8b527b860516e8ab(l, lid0, live, x0, x1, x2, x4, x5);
	}
	res = t0;
	return res;
}

/// `wave_seed_seed_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8c896a2ac4fc5b8d(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i171ea249febf099e(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i171ea249febf099e(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

