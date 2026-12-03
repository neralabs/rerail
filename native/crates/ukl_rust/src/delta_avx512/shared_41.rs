//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wv_xwalk`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icb3489c77e89f6f9(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: bool, x3: R<2>, x4: R<1>) -> R<1> {
	let mut x14: u32 = 0;
	let mut x28: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x37: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x15, mut x16, mut x17, mut x18, mut x20, mut x21, mut x22, mut x23, mut x24, mut x25, mut x26, mut x27, mut x29, mut x30, mut x31, mut x32, mut x35, mut x36] = [Z1; 27];
	let mut x19 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t1, 256);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t3, 256);
	let t5 = i7c06c1558ed043dc(l, lid0, live, t4, x1);
	x5 = id498eff907f92423(l, lid0, live, t2, t5);
	let t6 = Z1;
	x6 = t6;
	let t7 = splat(4294967295u32);
	let t8: R<1> = R([vceqq_u32(x5[0], t7[0])]);
	let t9: R<1> = R([vandq_u32(live[0], t8[0])]);
	{
		res = R([vbslq_u32(t9[0], t6[0], res[0])]);
		live = R([vbicq_u32(live[0], t9[0])]);
	}
	if any(&live) {
		let t10 = ix_on(live, t0);
		let t11 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t10, 256);
		let t12: R<1>;
		let t13 = bits(&live);
		if t13.count_ones() <= 2 {
			let t14 = core::mem::transmute::<R<2>, [u32; 32]>(t11);
			let t15 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let mut t16 = [0u32; 16];
			let mut t17 = t13;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t14[16 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j]);
				t16[j] = t18;
			}
			t12 = core::mem::transmute::<[u32; 16], R<1>>(t16);
		} else {
			t12 = i4e7f85ed6c92bde8(l, lid0, live, t11, x1);
		}
		let t19 = splat(2u32);
		let t20: R<1> = R([vcneq_u32(t12[0], t19[0])]);
		let t21: R<1> = R([vandq_u32(live[0], t20[0])]);
		if any(&t21) {
			let t22 = ix_on(t21, t0);
			let t23 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t22, 256);
			let t24: R<1>;
			let t25 = bits(&t21);
			if t25.count_ones() <= 2 {
				let t26 = core::mem::transmute::<R<2>, [u32; 32]>(t23);
				let t27 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
				let mut t28 = [0u32; 16];
				let mut t29 = t25;
				while t29 != 0 {
					let j = t29.trailing_zeros() as usize;
					t29 &= t29 - 1;
					let t30 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t26[16 + j] as u64) << 32 | t26[j] as u64) as usize as *const u8, t27[j]);
					t28[j] = t30;
				}
				t24 = core::mem::transmute::<[u32; 16], R<1>>(t28);
			} else {
				t24 = i4e7f85ed6c92bde8(l, lid0, t21, t23, x1);
			}
			let t31 = ix_on(t21, t0);
			let t32 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t31, 256);
			let t33 = ix_on(t21, t0);
			let t34 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t33, 256);
			let t35 = ix_on(t21, t0);
			let t36 = ld_u32(x0b.wrapping_add(200u64 as usize) as *const u8, t35, 256);
			let t37: R<1>;
			let t38 = bits(&t21);
			if t38.count_ones() <= 2 {
				let t39 = core::mem::transmute::<R<2>, [u32; 32]>(t34);
				let t40 = core::mem::transmute::<R<1>, [u32; 16]>(t36);
				let mut t41 = [0u32; 16];
				let mut t42 = t38;
				while t42 != 0 {
					let j = t42.trailing_zeros() as usize;
					t42 &= t42 - 1;
					let t43 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t39[16 + j] as u64) << 32 | t39[j] as u64) as usize as *const u8, t40[j], 2u32);
					t41[j] = t43;
				}
				t37 = core::mem::transmute::<[u32; 16], R<1>>(t41);
			} else {
				t37 = i5eb6b67aede8ef98(l, lid0, t21, t34, t36, t19);
			}
			let t44: R<1> = R([t37[0]]);
			let t45 = t32 + cat_w(t44, Z1);
			let t46 = lda_u32(t45, t21);
			let t47: R<1>;
			let t48 = bits(&t21);
			if t48.count_ones() <= 2 {
				let t49 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
				let t50 = core::mem::transmute::<R<1>, [u32; 16]>(t24);
				let t51 = core::mem::transmute::<R<1>, [u32; 16]>(t46);
				let mut t52 = [0u32; 16];
				let mut t53 = t48;
				while t53 != 0 {
					let j = t53.trailing_zeros() as usize;
					t53 &= t53 - 1;
					let t54 = i1bd9421cf38d5430(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t49[j], t50[j], t51[j] as i32);
					t52[j] = t54;
				}
				t47 = core::mem::transmute::<[u32; 16], R<1>>(t52);
			} else {
				t47 = i3a2ca23612121d7f(l, lid0, t21, x0b, x0i, x5, t24, t46);
			}
			x7 = t47;
			let t55 = ix_on(t21, t0);
			let t56 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t55, 256);
			let t57: R<1>;
			let t58 = bits(&t21);
			if t58.count_ones() <= 2 {
				let t59 = core::mem::transmute::<R<2>, [u32; 32]>(t56);
				let t60 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
				let mut t61 = [0u32; 16];
				let mut t62 = t58;
				while t62 != 0 {
					let j = t62.trailing_zeros() as usize;
					t62 &= t62 - 1;
					let t63: *const u8 = (x0b.wrapping_add(208u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256));
					let t64 = iee2fb2b318d67f17(l, lid0, splat(u32::MAX), ((t59[16 + j] as u64) << 32 | t59[j] as u64) as usize as *const u8, t63, t60[j]);
					t61[j] = t64;
				}
				t57 = core::mem::transmute::<[u32; 16], R<1>>(t61);
			} else {
				t57 = i78c69e5467424192(l, lid0, t21, t56, x0b.wrapping_add(208u64 as usize), x0i, x5);
			}
			x8 = t57;
			let t65: R<1> = R([vceqq_u32(x7[0], t7[0])]);
			let t66: R<1> = R([vandq_u32(t21[0], t65[0])]);
			if any(&t66) {
				let t67: R<1> = R([vcneq_u32(x8[0], t7[0])]);
				let mut t68 = Z1;
				let t69: R<1> = R([vandq_u32(t66[0], t67[0])]);
				let t70: R<1> = R([vbicq_u32(t66[0], t67[0])]);
				if any(&t69) {
					let t71 = i71eb3bd27a557db6(l, lid0, t69, x0b, x0i, x1, x8, x2, x3, x4, t6);
					t68 = R([vbslq_u32(t69[0], t71[0], t68[0])]);
				}
				{
					t68 = R([vbslq_u32(t70[0], t6[0], t68[0])]);
				}
				res = R([vbslq_u32(t66[0], t68[0], res[0])]);
				live = R([vbicq_u32(live[0], t66[0])]);
			}
			let t72: R<1> = R([vandq_u32(t21[0], live[0])]);
			if any(&t72) {
				let t73 = ix_on(t72, t0);
				let t74 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t73, 256);
				let t75: R<1>;
				let t76 = bits(&t72);
				if t76.count_ones() <= 2 {
					let t77 = core::mem::transmute::<R<2>, [u32; 32]>(t74);
					let t78 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
					let mut t79 = [0u32; 16];
					let mut t80 = t76;
					while t80 != 0 {
						let j = t80.trailing_zeros() as usize;
						t80 &= t80 - 1;
						let t81 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t77[16 + j] as u64) << 32 | t77[j] as u64) as usize as *const u8, t78[j]);
						t79[j] = t81;
					}
					t75 = core::mem::transmute::<[u32; 16], R<1>>(t79);
				} else {
					t75 = i4e7f85ed6c92bde8(l, lid0, t72, t74, x1);
				}
				let t82 = splat(4u32);
				x9 = R([vceqq_u32(t75[0], t82[0])]);
				let t83 = ix_on(t72, t0);
				let t84 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t83, 256);
				let t85: R<1>;
				let t86 = bits(&t72);
				if t86.count_ones() <= 2 {
					let t87 = core::mem::transmute::<R<2>, [u32; 32]>(t84);
					let t88 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
					let mut t89 = [0u32; 16];
					let mut t90 = t86;
					while t90 != 0 {
						let j = t90.trailing_zeros() as usize;
						t90 &= t90 - 1;
						let t91 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t87[16 + j] as u64) << 32 | t87[j] as u64) as usize as *const u8, t88[j], 2u32);
						t89[j] = t91;
					}
					t85 = core::mem::transmute::<[u32; 16], R<1>>(t89);
				} else {
					t85 = i5fc9e3d704c246fd(l, lid0, t72, t84, x5, 2u32);
				}
				x10 = t85;
				let t92: R<1> = R([vceqq_u32(x10[0], t7[0])]);
				let t93: R<1> = R([vandq_u32(x9[0], t92[0])]);
				let t94: R<1> = R([vandq_u32(t72[0], t93[0])]);
				{
					res = R([vbslq_u32(t94[0], t6[0], res[0])]);
					live = R([vbicq_u32(live[0], t94[0])]);
				}
				let t95: R<1> = R([vandq_u32(t72[0], live[0])]);
				if any(&t95) {
					let mut t96 = Z1;
					let t97: R<1> = R([vandq_u32(t95[0], x9[0])]);
					let t98: R<1> = R([vbicq_u32(t95[0], x9[0])]);
					if any(&t97) {
						let t99: R<1>;
						let t100 = bits(&t97);
						if t100.count_ones() <= 2 {
							let t101 = core::mem::transmute::<R<1>, [u32; 16]>(x10);
							let mut t102 = [0u32; 16];
							let mut t103 = t100;
							while t103 != 0 {
								let j = t103.trailing_zeros() as usize;
								t103 &= t103 - 1;
								let t104 = i4bdd1b4523bec06e(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t101[j]);
								t102[j] = vgetq_lane_u32::<0>(t104[0]);
							}
							t99 = core::mem::transmute::<[u32; 16], R<1>>(t102);
						} else {
							t99 = i760d682b6c1910a7(l, lid0, t97, x0b, x0i, x10);
						}
						t96 = R([vbslq_u32(t97[0], t99[0], t96[0])]);
					}
					{
						t96 = R([vbslq_u32(t98[0], t6[0], t96[0])]);
					}
					x11 = t96;
					let t105 = ix_on(t95, t0);
					let t106 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t105, 256);
					let t107: R<1>;
					let t108 = bits(&t95);
					if t108.count_ones() <= 2 {
						let t109 = core::mem::transmute::<R<2>, [u32; 32]>(t106);
						let t110 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
						let mut t111 = [0u32; 16];
						let mut t112 = t108;
						while t112 != 0 {
							let j = t112.trailing_zeros() as usize;
							t112 &= t112 - 1;
							let t113: *const u8 = (x0b.wrapping_add(208u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256));
							let t114 = iee2fb2b318d67f17(l, lid0, splat(u32::MAX), ((t109[16 + j] as u64) << 32 | t109[j] as u64) as usize as *const u8, t113, t110[j]);
							t111[j] = t114;
						}
						t107 = core::mem::transmute::<[u32; 16], R<1>>(t111);
					} else {
						t107 = i78c69e5467424192(l, lid0, t95, t106, x0b.wrapping_add(208u64 as usize), x0i, x5);
					}
					x12 = t107;
					let t115 = ix_on(t95, t0);
					let t116 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t115, 256);
					let t117: R<1>;
					let t118 = bits(&t95);
					if t118.count_ones() <= 2 {
						let t119 = core::mem::transmute::<R<2>, [u32; 32]>(t116);
						let t120 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
						let mut t121 = [0u32; 16];
						let mut t122 = t118;
						while t122 != 0 {
							let j = t122.trailing_zeros() as usize;
							t122 &= t122 - 1;
							let t123 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t119[16 + j] as u64) << 32 | t119[j] as u64) as usize as *const u8, t120[j]);
							t121[j] = t123;
						}
						t117 = core::mem::transmute::<[u32; 16], R<1>>(t121);
					} else {
						t117 = i4e7f85ed6c92bde8(l, lid0, t95, t116, x1);
					}
					let t124 = splat(3u32);
					let t125: R<1> = R([vceqq_u32(t117[0], t124[0])]);
					let t126: R<1> = R([vandq_u32(t95[0], t125[0])]);
					let mut t127: R<1> = t125;
					if any(&t126) {
						let t128 = ix_on(t126, t0);
						let t129 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t128, 256);
						let t130 = ix_on(t126, t0);
						let t131 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t130, 256);
						let t132 = ix_on(t126, t0);
						let t133 = ld_u32(x0b.wrapping_add(200u64 as usize) as *const u8, t132, 256);
						let t134: R<1>;
						let t135 = bits(&t126);
						if t135.count_ones() <= 2 {
							let t136 = core::mem::transmute::<R<2>, [u32; 32]>(t131);
							let t137 = core::mem::transmute::<R<1>, [u32; 16]>(t133);
							let mut t138 = [0u32; 16];
							let mut t139 = t135;
							while t139 != 0 {
								let j = t139.trailing_zeros() as usize;
								t139 &= t139 - 1;
								let t140 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t136[16 + j] as u64) << 32 | t136[j] as u64) as usize as *const u8, t137[j], 2u32);
								t138[j] = t140;
							}
							t134 = core::mem::transmute::<[u32; 16], R<1>>(t138);
						} else {
							t134 = i5eb6b67aede8ef98(l, lid0, t126, t131, t133, t19);
						}
						let t141: R<1> = R([t134[0]]);
						let t142 = t129 + cat_w(t141, Z1);
						let t143 = lda_u32(t142, t126);
						let t144 = splat(0i32 as u32);
						let t145: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t143[0]), vreinterpretq_s32_u32(t144[0]))]);
						t127 = R([vbslq_u32(t126[0], t145[0], t127[0])]);
					}
					x13 = t127;
					let t146 = i43c6179a35c1d4f4(l, lid0, t95, x0b, x0i, x1, x5, x7);
					x15 = ic4212d2e419de5ad(l, lid0, t95, t146.as_ptr() as *const u8, 0u32);
					let mut t147 = t95;
					loop {
						let t148: R<1> = R([vcneq_u32(x15[0], t7[0])]);
						t147 = R([vandq_u32(t147[0], t148[0])]);
						if !any(&t147) { break; }
						let mut t149 = Z1;
						let t150: R<1> = R([vandq_u32(t147[0], x9[0])]);
						let mut t151: R<1> = x9;
						if any(&t150) {
							let t152: R<1> = R([vcgeq_u32(x15[0], x11[0])]);
							let t153: R<1> = R([vbicq_u32(t150[0], t152[0])]);
							let mut t154: R<1> = t152;
							if any(&t153) {
								let t155 = i33b9af235c2a1c4f(l, lid0, t153, x0b, x0i, x10, x15);
								let t156: R<1> = R([vmvnq_u32(t155[0])]);
								t154 = R([vbslq_u32(t153[0], t156[0], t154[0])]);
							}
							t151 = R([vbslq_u32(t150[0], t154[0], t151[0])]);
						}
						let t157: R<1> = R([vandq_u32(t147[0], t151[0])]);
						if any(&t157) {
							t149 = R([vorrq_u32(t149[0], t157[0])]);
						}
						let t158: R<1> = R([vbicq_u32(vandq_u32(t147[0], live[0]), t149[0])]);
						if any(&t158) {
							let t159 = i72b0e8ce43e2d2cc(l, lid0, t158, x0b, x0i, x1, x5, x7, x15);
							let t160: R<1> = R([vmvnq_u32(t159[0])]);
							let t161: R<1> = R([vandq_u32(t158[0], t160[0])]);
							if any(&t161) {
								t149 = R([vorrq_u32(t149[0], t161[0])]);
							}
							let t162: R<1> = R([vbicq_u32(vandq_u32(t158[0], live[0]), t149[0])]);
							if any(&t162) {
								let t163: R<1> = R([vcneq_u32(x12[0], t7[0])]);
								let t164: R<1> = R([vandq_u32(t162[0], t163[0])]);
								let mut t165: R<1> = t163;
								if any(&t164) {
									let t166 = ix_on(t164, t0);
									let t167 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t166, 256);
									let t168 = i1aa073f7a9003506(l, lid0, t164, x0b, x0i, t167, x0b.wrapping_add(208u64 as usize), x0i, x5, x12, x7, x15, x13);
									let t169: R<1> = R([vmvnq_u32(t168[0])]);
									t165 = R([vbslq_u32(t164[0], t169[0], t165[0])]);
								}
								let t170: R<1> = R([vandq_u32(t162[0], t165[0])]);
								if any(&t170) {
									t149 = R([vorrq_u32(t149[0], t170[0])]);
								}
								let t171: R<1> = R([vbicq_u32(vandq_u32(t162[0], live[0]), t149[0])]);
								if any(&t171) {
									let t172: R<1>;
									let t173 = bits(&t171);
									if t173.count_ones() <= 2 {
										let t174 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
										let t175 = core::mem::transmute::<R<1>, [u32; 16]>(x15);
										let t176 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
										let t177 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
										let t178 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
										let mut t179 = [0u32; 16];
										let mut t180 = t173;
										while t180 != 0 {
											let j = t180.trailing_zeros() as usize;
											t180 &= t180 - 1;
											let t181 = ibe627aafb2231ddd(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t174[j], t175[j], 1i32, ((t176[16 + j] as u64) << 32 | t176[j] as u64) as usize as *const u8, t177[j], t178[j]);
											t179[j] = t181;
										}
										t172 = core::mem::transmute::<[u32; 16], R<1>>(t179);
									} else {
										let t182 = splat(1i32 as u32);
										t172 = i5e8bc610cf261746(l, lid0, t171, x0b, x0i, x1, x15, t182, x3, x4, x6);
									}
									x6 = R([vbslq_u32(t171[0], t172[0], x6[0])]);
									if x2 {
										res = R([vbslq_u32(t171[0], x6[0], res[0])]);
										live = R([vbicq_u32(live[0], t171[0])]);
									}
								}
							}
						}
						let t183: R<1> = R([vandq_u32(t147[0], live[0])]);
						let t184 = ic4212d2e419de5ad(l, lid0, t183, t146.as_ptr() as *const u8, 0u32);
						x15 = R([vbslq_u32(t183[0], t184[0], x15[0])]);
						t147 = R([vandq_u32(t147[0], live[0])]);
					}
					let t185: R<1> = R([vandq_u32(t95[0], live[0])]);
					if any(&t185) {
						let t186: R<1> = R([vcneq_u32(x12[0], t7[0])]);
						let mut t187 = Z1;
						let t188: R<1> = R([vandq_u32(t185[0], t186[0])]);
						let t189: R<1> = R([vbicq_u32(t185[0], t186[0])]);
						if any(&t188) {
							let t190 = i71eb3bd27a557db6(l, lid0, t188, x0b, x0i, x1, x12, x2, x3, x4, x6);
							t187 = R([vbslq_u32(t188[0], t190[0], t187[0])]);
						}
						{
							t187 = R([vbslq_u32(t189[0], x6[0], t187[0])]);
						}
						res = R([vbslq_u32(t185[0], t187[0], res[0])]);
						live = R([vbicq_u32(live[0], t185[0])]);
					}
				}
			}
		}
		if any(&live) {
			let t191 = ix_on(live, t0);
			let t192 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t191, 256);
			let t193: R<1>;
			let t194 = bits(&live);
			if t194.count_ones() <= 2 {
				let t195 = core::mem::transmute::<R<2>, [u32; 32]>(t192);
				let t196 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
				let mut t197 = [0u32; 16];
				let mut t198 = t194;
				while t198 != 0 {
					let j = t198.trailing_zeros() as usize;
					t198 &= t198 - 1;
					let t199: *const u8 = (x0b.wrapping_add(208u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256));
					let t200 = icdb8a3469405e6fc(l, lid0, splat(u32::MAX), ((t195[16 + j] as u64) << 32 | t195[j] as u64) as usize as *const u8, t199, t196[j]);
					t197[j] = t200;
				}
				t193 = core::mem::transmute::<[u32; 16], R<1>>(t197);
			} else {
				t193 = i0cf6bfea34c9fcbb(l, lid0, live, t192, x0b.wrapping_add(208u64 as usize), x0i, x5);
			}
			x16 = t193;
			let t201: R<1> = R([vcneq_u32(x16[0], t7[0])]);
			let t202: R<1> = R([vandq_u32(live[0], t201[0])]);
			if any(&t202) {
				let t203: R<1>;
				let t204 = bits(&t202);
				if t204.count_ones() <= 2 {
					let t205 = core::mem::transmute::<R<1>, [u32; 16]>(x16);
					let mut t206 = [0u32; 16];
					let mut t207 = t204;
					while t207 != 0 {
						let j = t207.trailing_zeros() as usize;
						t207 &= t207 - 1;
						let t208: *const u8 = (x0b.wrapping_add(208u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256));
						let t209 = i652e6620f433241a(l, lid0, splat(u32::MAX), t208, t205[j]);
						t206[j] = t209;
					}
					t203 = core::mem::transmute::<[u32; 16], R<1>>(t206);
				} else {
					t203 = i9a59188e17211526(l, lid0, t202, x0b.wrapping_add(208u64 as usize), x0i, x16);
				}
				x17 = t203;
				let t210: R<1>;
				let t211 = bits(&t202);
				if t211.count_ones() <= 2 {
					let t212 = core::mem::transmute::<R<1>, [u32; 16]>(x16);
					let mut t213 = [0u32; 16];
					let mut t214 = t211;
					while t214 != 0 {
						let j = t214.trailing_zeros() as usize;
						t214 &= t214 - 1;
						let t215: *const u8 = (x0b.wrapping_add(208u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256));
						let t216 = i3e0b48153e3edc2e(l, lid0, splat(u32::MAX), t215, t212[j]);
						t213[j] = t216;
					}
					t210 = core::mem::transmute::<[u32; 16], R<1>>(t213);
				} else {
					t210 = iac484e3e92c7f526(l, lid0, t202, x0b.wrapping_add(208u64 as usize), x0i, x16);
				}
				x18 = t210;
				let t217: R<1> = R([vcgeq_u32(x17[0], x18[0])]);
				let t218: R<1> = R([vandq_u32(t202[0], t217[0])]);
				{
					res = R([vbslq_u32(t218[0], t6[0], res[0])]);
					live = R([vbicq_u32(live[0], t218[0])]);
				}
				let t219: R<1> = R([vandq_u32(t202[0], live[0])]);
				if any(&t219) {
					let t220: R<2>;
					let t221 = bits(&t219);
					if t221.count_ones() <= 2 {
						let t222 = core::mem::transmute::<R<1>, [u32; 16]>(x16);
						let mut t223 = [0u32; 32];
						let mut t224 = t221;
						while t224 != 0 {
							let j = t224.trailing_zeros() as usize;
							t224 &= t224 - 1;
							let t225: *const u8 = (x0b.wrapping_add(208u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256));
							let t226 = i2c7db2cdd5a0dede(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t225, t222[j]);
							let t227: u64 = t226 as usize as u64;
							t223[j] = t227 as u32;
							t223[16 + j] = (t227 >> 32) as u32;
						}
						t220 = core::mem::transmute::<[u32; 32], R<2>>(t223);
					} else {
						t220 = if9fed1566d49fb25(l, lid0, t219, x0b, x0i, x0b.wrapping_add(208u64 as usize), x0i, x16);
					}
					x19 = t220;
					let t228 = addrs_w(x19, t219);
					x20 = x17;
					let mut t229 = t219;
					loop {
						let t230: R<1> = R([vcltq_u32(x20[0], x18[0])]);
						t229 = R([vandq_u32(t229[0], t230[0])]);
						if !any(&t229) { break; }
						let mut t231 = Z1;
						let t232 = ib610d56ad876d2ad(l, lid0, t229, x0b, x0i, x1, x19, x20);
						let t233: R<1> = R([vmvnq_u32(t232[0])]);
						let t234: R<1> = R([vandq_u32(t229[0], t233[0])]);
						if any(&t234) {
							t231 = R([vorrq_u32(t231[0], t234[0])]);
						}
						let t235: R<1> = R([vbicq_u32(vandq_u32(t229[0], live[0]), t231[0])]);
						if any(&t235) {
							let t236: R<1>;
							let t237 = bits(&t235);
							if t237.count_ones() <= 2 {
								let t238 = core::mem::transmute::<R<2>, [u32; 32]>(x19);
								let t239 = core::mem::transmute::<R<1>, [u32; 16]>(x20);
								let mut t240 = [0u32; 16];
								let mut t241 = t237;
								while t241 != 0 {
									let j = t241.trailing_zeros() as usize;
									t241 &= t241 - 1;
									let t242 = i831f1dd950df02ec(l, lid0, splat(u32::MAX), ((t238[16 + j] as u64) << 32 | t238[j] as u64) as usize as *const u8, t239[j]);
									t240[j] = t242 as u32;
								}
								t236 = core::mem::transmute::<[u32; 16], R<1>>(t240);
							} else {
								t236 = i1c16358baa90b734(l, lid0, t235, x19, x20);
							}
							let t243: R<1>;
							let t244 = bits(&t235);
							if t244.count_ones() <= 2 {
								let t245 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
								let t246 = core::mem::transmute::<R<1>, [u32; 16]>(x20);
								let t247 = core::mem::transmute::<R<1>, [u32; 16]>(t236);
								let t248 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
								let t249 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
								let t250 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
								let mut t251 = [0u32; 16];
								let mut t252 = t244;
								while t252 != 0 {
									let j = t252.trailing_zeros() as usize;
									t252 &= t252 - 1;
									let t253 = ibe627aafb2231ddd(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t245[j], t246[j], t247[j] as i32, ((t248[16 + j] as u64) << 32 | t248[j] as u64) as usize as *const u8, t249[j], t250[j]);
									t251[j] = t253;
								}
								t243 = core::mem::transmute::<[u32; 16], R<1>>(t251);
							} else {
								t243 = i5e8bc610cf261746(l, lid0, t235, x0b, x0i, x1, x20, t236, x3, x4, x6);
							}
							x6 = R([vbslq_u32(t235[0], t243[0], x6[0])]);
							if x2 {
								res = R([vbslq_u32(t235[0], x6[0], res[0])]);
								live = R([vbicq_u32(live[0], t235[0])]);
							}
						}
						let t254: R<1> = R([vandq_u32(t229[0], live[0])]);
						let t255 = x20;
						x20 = R([vsubq_u32(x20[0], t254[0])]);
						t229 = R([vandq_u32(t229[0], live[0])]);
					}
					let t256: R<1> = R([vandq_u32(t219[0], live[0])]);
					if any(&t256) {
						res = R([vbslq_u32(t256[0], x6[0], res[0])]);
						live = R([vbicq_u32(live[0], t256[0])]);
					}
				}
			}
			if any(&live) {
				let t257: R<1>;
				let t258 = bits(&live);
				if t258.count_ones() <= 2 {
					let mut t259 = [0u32; 16];
					let mut t260 = t258;
					while t260 != 0 {
						let j = t260.trailing_zeros() as usize;
						t260 &= t260 - 1;
						let t261: *const u8 = (x0b.wrapping_add(208u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256));
						let t262 = ic95fc8ed205069ce(l, lid0, splat(u32::MAX), t261);
						t259[j] = if t262 { u32::MAX } else { 0 };
					}
					t257 = core::mem::transmute::<[u32; 16], R<1>>(t259);
				} else {
					t257 = i84972b558a15952e(l, lid0, live, x0b.wrapping_add(208u64 as usize), x0i);
				}
				let t263: R<1> = R([vmvnq_u32(t257[0])]);
				let t264: R<1> = R([vandq_u32(live[0], t263[0])]);
				{
					res = R([vbslq_u32(t264[0], t6[0], res[0])]);
					live = R([vbicq_u32(live[0], t264[0])]);
				}
				if any(&live) {
					let t265 = ix_on(live, t0);
					let t266 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t265, 256);
					let t267: R<1>;
					let t268 = bits(&live);
					if t268.count_ones() <= 2 {
						let t269 = core::mem::transmute::<R<2>, [u32; 32]>(t266);
						let t270 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
						let mut t271 = [0u32; 16];
						let mut t272 = t268;
						while t272 != 0 {
							let j = t272.trailing_zeros() as usize;
							t272 &= t272 - 1;
							let t273 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t269[16 + j] as u64) << 32 | t269[j] as u64) as usize as *const u8, t270[j], 2u32);
							t271[j] = t273;
						}
						t267 = core::mem::transmute::<[u32; 16], R<1>>(t271);
					} else {
						t267 = i5fc9e3d704c246fd(l, lid0, live, t266, x5, 2u32);
					}
					x21 = R([vbslq_u32(live[0], t267[0], x21[0])]);
					let t274 = ix_on(live, t0);
					let t275 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t274, 256);
					let t276: R<1>;
					let t277 = bits(&live);
					if t277.count_ones() <= 2 {
						let t278 = core::mem::transmute::<R<2>, [u32; 32]>(t275);
						let t279 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
						let mut t280 = [0u32; 16];
						let mut t281 = t277;
						while t281 != 0 {
							let j = t281.trailing_zeros() as usize;
							t281 &= t281 - 1;
							let t282 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t278[16 + j] as u64) << 32 | t278[j] as u64) as usize as *const u8, t279[j], 3u32);
							t280[j] = t282;
						}
						t276 = core::mem::transmute::<[u32; 16], R<1>>(t280);
					} else {
						t276 = i5fc9e3d704c246fd(l, lid0, live, t275, x5, 3u32);
					}
					x22 = t276;
					let t283: R<1>;
					let t284 = bits(&live);
					if t284.count_ones() <= 2 {
						let t285 = core::mem::transmute::<R<1>, [u32; 16]>(x21);
						let mut t286 = [0u32; 16];
						let mut t287 = t284;
						while t287 != 0 {
							let j = t287.trailing_zeros() as usize;
							t287 &= t287 - 1;
							let t288 = i4bdd1b4523bec06e(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t285[j]);
							t286[j] = vgetq_lane_u32::<0>(t288[0]);
						}
						t283 = core::mem::transmute::<[u32; 16], R<1>>(t286);
					} else {
						t283 = i760d682b6c1910a7(l, lid0, live, x0b, x0i, x21);
					}
					x23 = t283;
					let t289 = ix_on(live, t0);
					let t290 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t289, 256);
					let t291: R<1>;
					let t292 = bits(&live);
					if t292.count_ones() <= 2 {
						let t293 = core::mem::transmute::<R<2>, [u32; 32]>(t290);
						let t294 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
						let mut t295 = [0u32; 16];
						let mut t296 = t292;
						while t296 != 0 {
							let j = t296.trailing_zeros() as usize;
							t296 &= t296 - 1;
							let t297 = ia7b8c25dc87fa410(l, lid0, splat(u32::MAX), ((t293[16 + j] as u64) << 32 | t293[j] as u64) as usize as *const u8, t294[j]);
							t295[j] = if t297 { u32::MAX } else { 0 };
						}
						t291 = core::mem::transmute::<[u32; 16], R<1>>(t295);
					} else {
						t291 = i9b718872bf565273(l, lid0, live, t290, x1);
					}
					let mut t298 = Z1;
					let t299: R<1> = R([vandq_u32(live[0], t291[0])]);
					let t300: R<1> = R([vbicq_u32(live[0], t291[0])]);
					{
						let t301 = splat((-1i32) as u32);
						t298 = R([vbslq_u32(t299[0], t301[0], t298[0])]);
					}
					{
						let t302 = splat(1i32 as u32);
						t298 = R([vbslq_u32(t300[0], t302[0], t298[0])]);
					}
					x24 = t298;
					let t303: R<1>;
					let t304 = bits(&live);
					if t304.count_ones() <= 2 {
						let mut t305 = [0u32; 16];
						let mut t306 = t304;
						while t306 != 0 {
							let j = t306.trailing_zeros() as usize;
							t306 &= t306 - 1;
							let t307 = ib4631358308821c4(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)));
							t305[j] = vgetq_lane_u32::<0>(t307[0]);
						}
						t303 = core::mem::transmute::<[u32; 16], R<1>>(t305);
					} else {
						t303 = i5116d00a38abc290(l, lid0, live, x0b, x0i);
					}
					x25 = R([vbslq_u32(live[0], t303[0], x25[0])]);
					let t308: R<1>;
					let t309 = bits(&live);
					if t309.count_ones() <= 2 {
						let t310 = core::mem::transmute::<R<1>, [u32; 16]>(x24);
						let t311 = core::mem::transmute::<R<1>, [u32; 16]>(x25);
						let mut t312 = [0u32; 16];
						let mut t313 = t309;
						while t313 != 0 {
							let j = t313.trailing_zeros() as usize;
							t313 &= t313 - 1;
							let t314: *const u8 = (x0b.wrapping_add(208u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256));
							let t315 = i41f8e7476d06a35e(l, lid0, splat(u32::MAX), t314, t310[j] as i32, t311[j] != 0);
							t312[j] = if t315 { u32::MAX } else { 0 };
						}
						t308 = core::mem::transmute::<[u32; 16], R<1>>(t312);
					} else {
						t308 = i72401449152173c3(l, lid0, live, x0b.wrapping_add(208u64 as usize), x0i, x24, x25);
					}
					x26 = t308;
					let t316: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[0])))]);
					let t317: R<1>;
					let t318 = bits(&live);
					if t318.count_ones() <= 2 {
						let t319 = core::mem::transmute::<R<1>, [u32; 16]>(t316);
						let t320 = core::mem::transmute::<R<1>, [u32; 16]>(x25);
						let mut t321 = [0u32; 16];
						let mut t322 = t318;
						while t322 != 0 {
							let j = t322.trailing_zeros() as usize;
							t322 &= t322 - 1;
							let t323: *const u8 = (x0b.wrapping_add(208u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256));
							let t324 = i41f8e7476d06a35e(l, lid0, splat(u32::MAX), t323, t319[j] as i32, t320[j] != 0);
							t321[j] = if t324 { u32::MAX } else { 0 };
						}
						t317 = core::mem::transmute::<[u32; 16], R<1>>(t321);
					} else {
						t317 = i72401449152173c3(l, lid0, live, x0b.wrapping_add(208u64 as usize), x0i, t316, x25);
					}
					x27 = t317;
					let t325: R<1> = R([vceqq_u32(x22[0], t7[0])]);
					let t326: R<1> = R([vandq_u32(live[0], t325[0])]);
					if any(&t326) {
						let t327: R<1> = R([vceqq_u32(x21[0], t7[0])]);
						let t328: R<1> = R([vmvnq_u32(x27[0])]);
						let t329: R<1> = R([vorrq_u32(t327[0], t328[0])]);
						let t330: R<1> = R([vandq_u32(t326[0], t329[0])]);
						{
							res = R([vbslq_u32(t330[0], t6[0], res[0])]);
							live = R([vbicq_u32(live[0], t330[0])]);
						}
						let t331: R<1> = R([vandq_u32(t326[0], live[0])]);
						if any(&t331) {
							let t332 = ibeffc0f2eb158a8f(l, lid0, t331, x0b, x0i, x21);
							x29 = ic4212d2e419de5ad(l, lid0, t331, t332.as_ptr() as *const u8, 0u32);
							let mut t333 = t331;
							loop {
								let t334: R<1> = R([vcneq_u32(x29[0], t7[0])]);
								t333 = R([vandq_u32(t333[0], t334[0])]);
								if !any(&t333) { break; }
								let mut t335 = Z1;
								let t336 = i72b0e8ce43e2d2cc(l, lid0, t333, x0b, x0i, x1, x5, x21, x29);
								let t337: R<1> = R([vmvnq_u32(t336[0])]);
								let t338: R<1> = R([vbicq_u32(t333[0], t337[0])]);
								let mut t339: R<1> = t337;
								if any(&t338) {
									let t340 = iceabe2fdb3603cbb(l, lid0, t338, x0b, x0i, x1, x5, x29, -1i32);
									let t341: R<1> = R([vmvnq_u32(t340[0])]);
									t339 = R([vbslq_u32(t338[0], t341[0], t339[0])]);
								}
								let t342: R<1> = R([vandq_u32(t333[0], t339[0])]);
								if any(&t342) {
									t335 = R([vorrq_u32(t335[0], t342[0])]);
								}
								let t343: R<1> = R([vbicq_u32(vandq_u32(t333[0], live[0]), t335[0])]);
								if any(&t343) {
									let t344: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[0])))]);
									let t345: R<1>;
									let t346 = bits(&t343);
									if t346.count_ones() <= 2 {
										let t347 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
										let t348 = core::mem::transmute::<R<1>, [u32; 16]>(x29);
										let t349 = core::mem::transmute::<R<1>, [u32; 16]>(t344);
										let t350 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
										let t351 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
										let t352 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
										let mut t353 = [0u32; 16];
										let mut t354 = t346;
										while t354 != 0 {
											let j = t354.trailing_zeros() as usize;
											t354 &= t354 - 1;
											let t355 = ibe627aafb2231ddd(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t347[j], t348[j], t349[j] as i32, ((t350[16 + j] as u64) << 32 | t350[j] as u64) as usize as *const u8, t351[j], t352[j]);
											t353[j] = t355;
										}
										t345 = core::mem::transmute::<[u32; 16], R<1>>(t353);
									} else {
										t345 = i5e8bc610cf261746(l, lid0, t343, x0b, x0i, x1, x29, t344, x3, x4, x6);
									}
									x6 = R([vbslq_u32(t343[0], t345[0], x6[0])]);
									if x2 {
										res = R([vbslq_u32(t343[0], x6[0], res[0])]);
										live = R([vbicq_u32(live[0], t343[0])]);
									}
								}
								let t356: R<1> = R([vandq_u32(t333[0], live[0])]);
								let t357 = ic4212d2e419de5ad(l, lid0, t356, t332.as_ptr() as *const u8, 0u32);
								x29 = R([vbslq_u32(t356[0], t357[0], x29[0])]);
								t333 = R([vandq_u32(t333[0], live[0])]);
							}
							let t358: R<1> = R([vandq_u32(t331[0], live[0])]);
							if any(&t358) {
								res = R([vbslq_u32(t358[0], x6[0], res[0])]);
								live = R([vbicq_u32(live[0], t358[0])]);
							}
						}
					}
					if any(&live) {
						x30 = R([vbslq_u32(live[0], x23[0], x30[0])]);
						let mut t359 = Z1;
						let t360: R<1> = R([vandq_u32(live[0], x26[0])]);
						let t361: R<1> = R([vbicq_u32(live[0], x26[0])]);
						if any(&t360) {
							let t362: R<1>;
							let t363 = bits(&t360);
							if t363.count_ones() <= 2 {
								let t364 = core::mem::transmute::<R<1>, [u32; 16]>(x22);
								let mut t365 = [0u32; 16];
								let mut t366 = t363;
								while t366 != 0 {
									let j = t366.trailing_zeros() as usize;
									t366 &= t366 - 1;
									let t367 = i4bdd1b4523bec06e(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t364[j]);
									t365[j] = vgetq_lane_u32::<0>(t367[0]);
								}
								t362 = core::mem::transmute::<[u32; 16], R<1>>(t365);
							} else {
								t362 = i760d682b6c1910a7(l, lid0, t360, x0b, x0i, x22);
							}
							t359 = R([vbslq_u32(t360[0], t362[0], t359[0])]);
						}
						{
							t359 = R([vbslq_u32(t361[0], x23[0], t359[0])]);
						}
						x31 = R([vbslq_u32(live[0], t359[0], x31[0])]);
						let mut t368 = live;
						loop {
							let t369: R<1> = R([vcltq_u32(x30[0], x31[0])]);
							t368 = R([vandq_u32(t368[0], t369[0])]);
							if !any(&t368) { break; }
							let mut t370 = Z1;
							let t371 = i33b9af235c2a1c4f(l, lid0, t368, x0b, x0i, x22, x30);
							let t372: R<1> = R([vmvnq_u32(t371[0])]);
							let t373: R<1> = R([vbicq_u32(t368[0], t372[0])]);
							let mut t374: R<1> = t372;
							if any(&t373) {
								let t375 = i72b0e8ce43e2d2cc(l, lid0, t373, x0b, x0i, x1, x5, x22, x30);
								let t376: R<1> = R([vmvnq_u32(t375[0])]);
								t374 = R([vbslq_u32(t373[0], t376[0], t374[0])]);
							}
							let t377: R<1> = R([vbicq_u32(t368[0], t374[0])]);
							let mut t378: R<1> = t374;
							if any(&t377) {
								let t379 = iceabe2fdb3603cbb(l, lid0, t377, x0b, x0i, x1, x5, x30, 1i32);
								let t380: R<1> = R([vmvnq_u32(t379[0])]);
								t378 = R([vbslq_u32(t377[0], t380[0], t378[0])]);
							}
							let t381: R<1> = R([vandq_u32(t368[0], t378[0])]);
							if any(&t381) {
								t370 = R([vorrq_u32(t370[0], t381[0])]);
							}
							let t382: R<1> = R([vbicq_u32(vandq_u32(t368[0], live[0]), t370[0])]);
							if any(&t382) {
								let t383: R<1>;
								let t384 = bits(&t382);
								if t384.count_ones() <= 2 {
									let t385 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
									let t386 = core::mem::transmute::<R<1>, [u32; 16]>(x30);
									let t387 = core::mem::transmute::<R<1>, [u32; 16]>(x24);
									let t388 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
									let t389 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
									let t390 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
									let mut t391 = [0u32; 16];
									let mut t392 = t384;
									while t392 != 0 {
										let j = t392.trailing_zeros() as usize;
										t392 &= t392 - 1;
										let t393 = ibe627aafb2231ddd(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t385[j], t386[j], t387[j] as i32, ((t388[16 + j] as u64) << 32 | t388[j] as u64) as usize as *const u8, t389[j], t390[j]);
										t391[j] = t393;
									}
									t383 = core::mem::transmute::<[u32; 16], R<1>>(t391);
								} else {
									t383 = i5e8bc610cf261746(l, lid0, t382, x0b, x0i, x1, x30, x24, x3, x4, x6);
								}
								x6 = R([vbslq_u32(t382[0], t383[0], x6[0])]);
								if x2 {
									res = R([vbslq_u32(t382[0], x6[0], res[0])]);
									live = R([vbicq_u32(live[0], t382[0])]);
								}
							}
							let t394: R<1> = R([vandq_u32(t368[0], live[0])]);
							let t395 = x30;
							x30 = R([vsubq_u32(x30[0], t394[0])]);
							t368 = R([vandq_u32(t368[0], live[0])]);
						}
						if any(&live) {
							let t396: R<1> = R([vceqq_u32(x21[0], t7[0])]);
							let t397: R<1> = R([vmvnq_u32(x27[0])]);
							let t398: R<1> = R([vorrq_u32(t396[0], t397[0])]);
							let t399: R<1> = R([vandq_u32(live[0], t398[0])]);
							{
								res = R([vbslq_u32(t399[0], x6[0], res[0])]);
								live = R([vbicq_u32(live[0], t399[0])]);
							}
							if any(&live) {
								x32 = R([vbslq_u32(live[0], x22[0], x32[0])]);
								let mut t400 = live;
								loop {
									let t401: R<1> = R([vcneq_u32(x32[0], t7[0])]);
									let t402: R<1> = R([vcneq_u32(x32[0], x21[0])]);
									let t403: R<1> = R([vandq_u32(t401[0], t402[0])]);
									t400 = R([vandq_u32(t400[0], t403[0])]);
									if !any(&t400) { break; }
									let t404 = i740f697df271c840(l, lid0, t400, x0b, x0i, x32);
									let t405 = iota(0u32);
									let t406 = ix_on(t400, t405);
									let t407 = ld_u32((t404.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t406, 80);
									x32 = R([vbslq_u32(t400[0], t407[0], x32[0])]);
								}
								let t408: R<1> = R([vceqq_u32(x32[0], x21[0])]);
								let t409: R<1> = R([vandq_u32(live[0], t408[0])]);
								if any(&t409) {
									x32 = x22;
									let mut t410 = t409;
									loop {
										let t411: R<1> = R([vcneq_u32(x32[0], x21[0])]);
										t410 = R([vandq_u32(t410[0], t411[0])]);
										if !any(&t410) { break; }
										let mut t412 = Z1;
										let t413 = i740f697df271c840(l, lid0, t410, x0b, x0i, x32);
										x34 = 0u32;
										let t414: R<1>;
										let t415 = bits(&t410);
										if t415.count_ones() <= 2 {
											let mut t416 = [0u32; 16];
											let mut t417 = t415;
											while t417 != 0 {
												let j = t417.trailing_zeros() as usize;
												t417 &= t417 - 1;
												let t418: *const u8 = ((t413.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
												let t419 = i699709ce2f8a9546(l, lid0, splat(u32::MAX), t418);
												t416[j] = t419;
											}
											t414 = core::mem::transmute::<[u32; 16], R<1>>(t416);
										} else {
											t414 = iaa12a17f2374d4ed(l, lid0, t410, t413.as_ptr() as *const u8, 0u32);
										}
										x35 = t414;
										let mut t420 = t410;
										loop {
											let t421 = splat(x34);
											let t422: R<1> = R([vcltq_u32(t421[0], x35[0])]);
											t420 = R([vandq_u32(t420[0], t422[0])]);
											if !any(&t420) { break; }
											let mut t423 = Z1;
											let t424 = splat(x34);
											x36 = i229bef71633f1d9e(l, lid0, t420, x0b, x0i, t413.as_ptr() as *const u8, 0u32, t424);
											let t425: R<1> = R([vceqq_u32(x36[0], t7[0])]);
											let t426: R<1> = R([vcgeq_u32(x36[0], x23[0])]);
											let t427: R<1> = R([vorrq_u32(t425[0], t426[0])]);
											let t428: R<1> = R([vbicq_u32(t420[0], t427[0])]);
											let mut t429: R<1> = t427;
											if any(&t428) {
												let t430 = iota(0u32);
												let t431 = ix_on(t428, t430);
												let t432 = ld_u32((t413.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t431, 80);
												let t433 = i33b9af235c2a1c4f(l, lid0, t428, x0b, x0i, t432, x36);
												let t434: R<1> = R([vmvnq_u32(t433[0])]);
												t429 = R([vbslq_u32(t428[0], t434[0], t429[0])]);
											}
											let t435: R<1> = R([vbicq_u32(t420[0], t429[0])]);
											let mut t436: R<1> = t429;
											if any(&t435) {
												let t437 = i72b0e8ce43e2d2cc(l, lid0, t435, x0b, x0i, x1, x5, x21, x36);
												let t438: R<1> = R([vmvnq_u32(t437[0])]);
												t436 = R([vbslq_u32(t435[0], t438[0], t436[0])]);
											}
											let t439: R<1> = R([vbicq_u32(t420[0], t436[0])]);
											let mut t440: R<1> = t436;
											if any(&t439) {
												let t441 = iceabe2fdb3603cbb(l, lid0, t439, x0b, x0i, x1, x5, x36, -1i32);
												let t442: R<1> = R([vmvnq_u32(t441[0])]);
												t440 = R([vbslq_u32(t439[0], t442[0], t440[0])]);
											}
											let t443: R<1> = R([vandq_u32(t420[0], t440[0])]);
											if any(&t443) {
												t423 = R([vorrq_u32(t423[0], t443[0])]);
											}
											let t444: R<1> = R([vbicq_u32(vandq_u32(t420[0], live[0]), t423[0])]);
											if any(&t444) {
												let t445: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[0])))]);
												let t446: R<1>;
												let t447 = bits(&t444);
												if t447.count_ones() <= 2 {
													let t448 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
													let t449 = core::mem::transmute::<R<1>, [u32; 16]>(x36);
													let t450 = core::mem::transmute::<R<1>, [u32; 16]>(t445);
													let t451 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
													let t452 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
													let t453 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
													let mut t454 = [0u32; 16];
													let mut t455 = t447;
													while t455 != 0 {
														let j = t455.trailing_zeros() as usize;
														t455 &= t455 - 1;
														let t456 = ibe627aafb2231ddd(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t448[j], t449[j], t450[j] as i32, ((t451[16 + j] as u64) << 32 | t451[j] as u64) as usize as *const u8, t452[j], t453[j]);
														t454[j] = t456;
													}
													t446 = core::mem::transmute::<[u32; 16], R<1>>(t454);
												} else {
													t446 = i5e8bc610cf261746(l, lid0, t444, x0b, x0i, x1, x36, t445, x3, x4, x6);
												}
												x6 = R([vbslq_u32(t444[0], t446[0], x6[0])]);
												if x2 {
													res = R([vbslq_u32(t444[0], x6[0], res[0])]);
													live = R([vbicq_u32(live[0], t444[0])]);
												}
											}
											let t457: R<1> = R([vandq_u32(t420[0], live[0])]);
											let t458 = x34;
											x34 = x34.wrapping_add(1u32);
											t420 = R([vandq_u32(t420[0], live[0])]);
										}
										let t459: R<1> = R([vbicq_u32(vandq_u32(t410[0], live[0]), t412[0])]);
										if any(&t459) {
											let t460 = iota(0u32);
											let t461 = ix_on(t459, t460);
											let t462 = ld_u32((t413.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t461, 80);
											x32 = R([vbslq_u32(t459[0], t462[0], x32[0])]);
										}
										let t463: R<1> = R([vandq_u32(t410[0], live[0])]);
										t410 = R([vandq_u32(t410[0], live[0])]);
									}
									let t464: R<1> = R([vandq_u32(t409[0], live[0])]);
									if any(&t464) {
										res = R([vbslq_u32(t464[0], x6[0], res[0])]);
										live = R([vbicq_u32(live[0], t464[0])]);
									}
								}
								if any(&live) {
									x37 = 0u32;
									let mut t465 = live;
									loop {
										let t466 = splat(x37);
										let t467: R<1> = R([vcltq_u32(t466[0], x23[0])]);
										t465 = R([vandq_u32(t465[0], t467[0])]);
										if !any(&t465) { break; }
										let mut t468 = Z1;
										let t469 = splat(x37);
										let t470 = i33b9af235c2a1c4f(l, lid0, t465, x0b, x0i, x21, t469);
										let t471: R<1> = R([vmvnq_u32(t470[0])]);
										let t472: R<1> = R([vbicq_u32(t465[0], t471[0])]);
										let mut t473: R<1> = t471;
										if any(&t472) {
											let t474 = splat(x37);
											let t475 = i33b9af235c2a1c4f(l, lid0, t472, x0b, x0i, x22, t474);
											t473 = R([vbslq_u32(t472[0], t475[0], t473[0])]);
										}
										let t476: R<1> = R([vbicq_u32(t465[0], t473[0])]);
										let mut t477: R<1> = t473;
										if any(&t476) {
											let t478 = splat(x37);
											let t479 = i72b0e8ce43e2d2cc(l, lid0, t476, x0b, x0i, x1, x5, x21, t478);
											let t480: R<1> = R([vmvnq_u32(t479[0])]);
											t477 = R([vbslq_u32(t476[0], t480[0], t477[0])]);
										}
										let t481: R<1> = R([vbicq_u32(t465[0], t477[0])]);
										let mut t482: R<1> = t477;
										if any(&t481) {
											let t483 = splat(x37);
											let t484 = iceabe2fdb3603cbb(l, lid0, t481, x0b, x0i, x1, x5, t483, -1i32);
											let t485: R<1> = R([vmvnq_u32(t484[0])]);
											t482 = R([vbslq_u32(t481[0], t485[0], t482[0])]);
										}
										let t486: R<1> = R([vandq_u32(t465[0], t482[0])]);
										if any(&t486) {
											t468 = R([vorrq_u32(t468[0], t486[0])]);
										}
										let t487: R<1> = R([vbicq_u32(vandq_u32(t465[0], live[0]), t468[0])]);
										if any(&t487) {
											let t488: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[0])))]);
											let t489: R<1>;
											let t490 = bits(&t487);
											if t490.count_ones() <= 2 {
												let t491 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
												let t492 = core::mem::transmute::<R<1>, [u32; 16]>(t488);
												let t493 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
												let t494 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
												let t495 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
												let mut t496 = [0u32; 16];
												let mut t497 = t490;
												while t497 != 0 {
													let j = t497.trailing_zeros() as usize;
													t497 &= t497 - 1;
													let t498 = ibe627aafb2231ddd(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t491[j], x37, t492[j] as i32, ((t493[16 + j] as u64) << 32 | t493[j] as u64) as usize as *const u8, t494[j], t495[j]);
													t496[j] = t498;
												}
												t489 = core::mem::transmute::<[u32; 16], R<1>>(t496);
											} else {
												let t499 = splat(x37);
												t489 = i5e8bc610cf261746(l, lid0, t487, x0b, x0i, x1, t499, t488, x3, x4, x6);
											}
											x6 = R([vbslq_u32(t487[0], t489[0], x6[0])]);
											if x2 {
												res = R([vbslq_u32(t487[0], x6[0], res[0])]);
												live = R([vbicq_u32(live[0], t487[0])]);
											}
										}
										let t500: R<1> = R([vandq_u32(t465[0], live[0])]);
										let t501 = x37;
										x37 = x37.wrapping_add(1u32);
										t465 = R([vandq_u32(t465[0], live[0])]);
									}
									if any(&live) {
										res = R([vbslq_u32(live[0], x6[0], res[0])]);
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
	res
}

/// `rr_next`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icb6bb76a1189b5ac(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(8u64);
	let t1 = lda_u64(t0, live);
	let t2 = x0 + splat64(32u64);
	let t3 = x0 + splat64(8u64);
	let t4 = lda_u64(t3, live);
	x3 = i16e2d0b78715a033(l, lid0, live, t1, t2, t4, x2);
	let t5 = x0 + splat64(8u64);
	let t6 = lda_u64(t5, live);
	let t7 = x0 + splat64(32u64);
	let t8 = x0 + splat64(8u64);
	let t9 = lda_u64(t8, live);
	let t10 = i16e2d0b78715a033(l, lid0, live, t6, t7, t9, x1);
	let t11: R<1> = R([vcltq_u32(x3[0], t10[0])]);
	let mut t12 = Z1;
	let t13: R<1> = R([vandq_u32(live[0], t11[0])]);
	let t14: R<1> = R([vbicq_u32(live[0], t11[0])]);
	{
		t12 = R([vbslq_u32(t13[0], x3[0], t12[0])]);
	}
	{
		let t15 = splat(4294967295u32);
		t12 = R([vbslq_u32(t14[0], t15[0], t12[0])]);
	}
	res = t12;
	return res;
}

/// `perm_span`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icba029c2629288b7(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>) -> [[u8; 8]; 16] {
	let [mut x4, mut x5_0, mut x5_4] = [Z1; 3];
	let [mut x2, mut x3] = [Z2; 2];
	let mut live = k;
	let mut res: [[u8; 8]; 16] = [[0u8; 8]; 16];
	if !any(&live) { return res; }
	x2 = x0 + splat64(8u64);
	let t0 = addrs_w(x2, live);
	x3 = x0 + splat64(72u64);
	let t1 = addrs_w(x3, live);
	x4 = i7f72b3d970a19051(l, lid0, live, x2, x1);
	let t2 = Z1;
	x5_0 = t2;
	x5_4 = t2;
	x5_0 = t2;
	x5_4 = t2;
	let t3 = i2e9b44fd035b876b(l, lid0, live, x2);
	let t4: R<1> = R([vcltq_u32(x4[0], t3[0])]);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	let mut t6: R<1> = t4;
	if any(&t5) {
		let t7: R<2>;
		let t8 = bits(&t5);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
			let t10 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
			let mut t11 = [0u32; 32];
			let mut t12 = t8;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = i69b7e33750a67faf(l, lid0, splat(u32::MAX), ((t9[16 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j]);
				let t14: u64 = t13 as u64;
				t11[j] = t14 as u32;
				t11[16 + j] = (t14 >> 32) as u32;
			}
			t7 = core::mem::transmute::<[u32; 32], R<2>>(t11);
		} else {
			t7 = icfc42eae69312c46(l, lid0, t5, x2, x4);
		}
		let t15 = eq64(t7, x1);
		t6 = R([vbslq_u32(t5[0], t15[0], t6[0])]);
	}
	let t16: R<1> = R([vandq_u32(live[0], t6[0])]);
	{
		let t17: R<2>;
		let t18 = bits(&t16);
		if t18.count_ones() <= 2 {
			let t19 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
			let t20 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
			let mut t21 = [0u32; 32];
			let mut t22 = t18;
			while t22 != 0 {
				let j = t22.trailing_zeros() as usize;
				t22 &= t22 - 1;
				let t23 = i69b7e33750a67faf(l, lid0, splat(u32::MAX), ((t19[16 + j] as u64) << 32 | t19[j] as u64) as usize as *const u8, t20[j]);
				let t24: u64 = t23 as u64;
				t21[j] = t24 as u32;
				t21[16 + j] = (t24 >> 32) as u32;
			}
			t17 = core::mem::transmute::<[u32; 32], R<2>>(t21);
		} else {
			t17 = icfc42eae69312c46(l, lid0, t16, x3, x4);
		}
		let t25: R<1> = R([t17[0]]);
		x5_0 = R([vbslq_u32(t16[0], t25[0], x5_0[0])]);
		let t26 = splat(1u32);
		let t27: R<1> = R([vaddq_u32(x4[0], t26[0])]);
		let t28: R<2>;
		let t29 = bits(&t16);
		if t29.count_ones() <= 2 {
			let t30 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
			let t31 = core::mem::transmute::<R<1>, [u32; 16]>(t27);
			let mut t32 = [0u32; 32];
			let mut t33 = t29;
			while t33 != 0 {
				let j = t33.trailing_zeros() as usize;
				t33 &= t33 - 1;
				let t34 = i69b7e33750a67faf(l, lid0, splat(u32::MAX), ((t30[16 + j] as u64) << 32 | t30[j] as u64) as usize as *const u8, t31[j]);
				let t35: u64 = t34 as u64;
				t32[j] = t35 as u32;
				t32[16 + j] = (t35 >> 32) as u32;
			}
			t28 = core::mem::transmute::<[u32; 32], R<2>>(t32);
		} else {
			t28 = icfc42eae69312c46(l, lid0, t16, x3, t27);
		}
		let t36: R<1> = R([t28[0]]);
		x5_4 = R([vbslq_u32(t16[0], t36[0], x5_4[0])]);
	}
	let mut t37 = [[0u8; 8]; 16];
	let t38 = core::mem::transmute::<R<1>, [u32; 16]>(x5_0);
	let t39 = core::mem::transmute::<R<1>, [u32; 16]>(x5_4);
	for j in 0..16 { (t37[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t38[j]); (t37[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t39[j]); }
	for j in 0..16 { { res[j] = (((t37.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
	return res;
}

/// `delta_sort_to`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icbb71b0266e4bfc8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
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

/// `enc_first_field`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icbc7c08dd4988d52(l: &Launch, lid0: u32, k: R<1>, x0: u32, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = (x0 as u64).wrapping_mul(64u64).checked_div(x1 as u64).unwrap_or(0) as u32;
	return res;
}

/// `text_ascii`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icc0dace0c7c15dc1(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3: u32) -> R<1> {
	let [mut x4, mut x5] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(x3);
	let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
	x4 = core::mem::transmute::<[u32; 16], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 16>(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(live)), ::rerail_ukl_lanes::of32::<u32, 16>(core::mem::transmute::<R<1>, [u32; 16]>(t1)), ::rerail_ukl_lanes::of32::<u32, 16>(core::mem::transmute::<R<1>, [u32; 16]>(x2)))));
	x5 = x1;
	let mut t2 = live;
	loop {
		let t3: R<1> = R([vcltq_u32(x5[0], x4[0])]);
		t2 = R([vandq_u32(t2[0], t3[0])]);
		if !any(&t2) { break; }
		let t4: R<1> = R([x5[0]]);
		let t5 = x0 + cat_w(t4, Z1);
		let t6 = lda_u8(t5, t2);
		let t7 = splat(128u32);
		let t8: R<1> = R([vcgeq_u32(t6[0], t7[0])]);
		let t9: R<1> = R([vandq_u32(t8[0], t2[0])]);
		if any(&t9) {
			let t10 = splat(4294967295u32);
			res = R([vbslq_u32(t2[0], t10[0], res[0])]);
			live = R([vbicq_u32(live[0], t2[0])]);
		}
		let t11: R<1> = R([vandq_u32(t2[0], live[0])]);
		let t12 = splat(1u32);
		let t13: R<1> = R([vaddq_u32(x5[0], t12[0])]);
		let t14 = x5;
		x5 = t13;
		t2 = R([vandq_u32(t2[0], live[0])]);
	}
	if any(&live) {
		res = R([vbslq_u32(live[0], x4[0], res[0])]);
		return res;
	}
	res
}

/// `text_unicode`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icc13021450c372d7(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: &mut R<1>) -> R<1> {
    let a0: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z1; 7];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x2 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
	let t0 = splat(a0);
	let t1: R<1> = R([vcltq_u32(x2[0], t0[0])]);
	let t2 = ix_on(live, x2);
	let t3 = ld_u8(a1 as *const u8, t2, 1);
	let t4 = splat(123i32 as u32);
	let t5: R<1> = R([vceqq_u32(t3[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(t1[0], t5[0])]);
	let t7: R<1> = R([vandq_u32(t6[0], live[0])]);
	if any(&t7) {
		let t8 = splat(1u32);
		x3 = R([vaddq_u32(x2[0], t8[0])]);
		x4 = x3;
		loop {
			let t9: R<1> = R([vcltq_u32(x4[0], t0[0])]);
			let t10 = ix_on(live, x4);
			let t11 = ld_u8(a1 as *const u8, t10, 1);
			let t12 = splat(125i32 as u32);
			let t13: R<1> = R([vcneq_u32(t11[0], t12[0])]);
			let t14: R<1> = R([vandq_u32(t9[0], t13[0])]);
			let t15: R<1> = R([vandq_u32(t14[0], live[0])]);
			if !any(&t15) { break; }
			let t16: R<1> = R([vaddq_u32(x4[0], t8[0])]);
			let t17 = x4;
			x4 = t16;
		}
		let t18: R<1> = R([vcltq_u32(x4[0], t0[0])]);
		let mut t19 = Z1;
		let t20: R<1> = R([vandq_u32(live[0], t18[0])]);
		let t21: R<1> = R([vbicq_u32(live[0], t18[0])]);
		{
			let t22: R<1> = R([vaddq_u32(x4[0], t8[0])]);
			t19 = R([vbslq_u32(t20[0], t22[0], t19[0])]);
		}
		{
			t19 = R([vbslq_u32(t21[0], x4[0], t19[0])]);
		}
		x5 = t19;
	} else {
		x3 = x2;
		let t23 = splat64(a1 as usize as u64);
		let t24 = icc0dace0c7c15dc1(l, lid0, live, t23, x2, t0, 4u32);
		x5 = t24;
		x4 = t24;
		let t25 = splat(4294967295u32);
		let t26: R<1> = R([vceqq_u32(x4[0], t25[0])]);
		let t27: R<1> = R([vandq_u32(t26[0], live[0])]);
		if any(&t27) {
			res = t25;
			return res;
		}
	}
	let t28 = splat64(a1 as usize as u64);
	x6 = if26bc68000b767d6(l, lid0, live, t28, x3, x4);
	(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], x5[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
	let t29 = splat(4294967295u32);
	let t30: R<1> = R([vceqq_u32(x6[0], t29[0])]);
	let t31: R<1> = R([vandq_u32(t30[0], live[0])]);
	if any(&t31) {
		res = t29;
		return res;
	}
	let t32 = splat(55296u32);
	let t33: R<1> = R([vcgeq_u32(x6[0], t32[0])]);
	let t34 = splat(56320u32);
	let t35: R<1> = R([vcltq_u32(x6[0], t34[0])]);
	let t36: R<1> = R([vandq_u32(t33[0], t35[0])]);
	let t37 = splat(1u32);
	let t38: R<1> = R([vaddq_u32(x5[0], t37[0])]);
	let t39: R<1> = R([vcltq_u32(t38[0], t0[0])]);
	let t40: R<1> = R([vandq_u32(t36[0], t39[0])]);
	let t41 = ix_on(live, x5);
	let t42 = ld_u8(a1 as *const u8, t41, 1);
	let t43 = splat(92i32 as u32);
	let t44: R<1> = R([vceqq_u32(t42[0], t43[0])]);
	let t45: R<1> = R([vandq_u32(t40[0], t44[0])]);
	let t46: R<1> = R([vaddq_u32(x5[0], t37[0])]);
	let t47 = ix_on(live, t46);
	let t48 = ld_u8(a1 as *const u8, t47, 1);
	let t49 = splat(117i32 as u32);
	let t50: R<1> = R([vceqq_u32(t48[0], t49[0])]);
	let t51: R<1> = R([vandq_u32(t45[0], t50[0])]);
	let t52: R<1> = R([vandq_u32(t51[0], live[0])]);
	if any(&t52) {
		let t53 = splat(2u32);
		let t54: R<1> = R([vaddq_u32(x5[0], t53[0])]);
		x7 = icc0dace0c7c15dc1(l, lid0, live, t28, t54, t0, 4u32);
		let t55: R<1> = R([vceqq_u32(x7[0], t29[0])]);
		let mut t56 = Z1;
		let t57: R<1> = R([vandq_u32(live[0], t55[0])]);
		let t58: R<1> = R([vbicq_u32(live[0], t55[0])]);
		{
			t56 = R([vbslq_u32(t57[0], t29[0], t56[0])]);
		}
		if any(&t58) {
			let t59: R<1> = R([vaddq_u32(x5[0], t53[0])]);
			let t60: R<1>;
			let t61 = bits(&t58);
			if t61.count_ones() <= 2 {
				let t62 = core::mem::transmute::<R<1>, [u32; 16]>(t59);
				let t63 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
				let mut t64 = [0u32; 16];
				let mut t65 = t61;
				while t65 != 0 {
					let j = t65.trailing_zeros() as usize;
					t65 &= t65 - 1;
					let t66 = ie82998d9b2da8f8a(l, lid0, splat(u32::MAX), a1, t62[j], t63[j]);
					t64[j] = t66;
				}
				t60 = core::mem::transmute::<[u32; 16], R<1>>(t64);
			} else {
				t60 = if26bc68000b767d6(l, lid0, t58, t28, t59, x7);
			}
			t56 = R([vbslq_u32(t58[0], t60[0], t56[0])]);
		}
		x8 = t56;
		let t67: R<1> = R([vcgeq_u32(x8[0], t34[0])]);
		let t68 = splat(57344u32);
		let t69: R<1> = R([vcltq_u32(x8[0], t68[0])]);
		let t70: R<1> = R([vandq_u32(t67[0], t69[0])]);
		let t71: R<1> = R([vandq_u32(t70[0], live[0])]);
		if any(&t71) {
			(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], x7[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
			let t72: R<1> = R([vsubq_u32(x6[0], t32[0])]);
			let t73: R<1> = R([vshlq_u32(t72[0], vdupq_n_s32((10u32 & 31) as i32))]);
			let t74 = splat(65536u32);
			let t75: R<1> = R([vaddq_u32(t74[0], t73[0])]);
			let t76: R<1> = R([vsubq_u32(x8[0], t34[0])]);
			res = R([vaddq_u32(t75[0], t76[0])]);
			return res;
		}
	}
	let t77 = i917c19a67cad7346(l, lid0, live, x6);
	let mut t78 = Z1;
	let t79: R<1> = R([vandq_u32(live[0], t77[0])]);
	let t80: R<1> = R([vbicq_u32(live[0], t77[0])]);
	{
		t78 = R([vbslq_u32(t79[0], x6[0], t78[0])]);
	}
	{
		t78 = R([vbslq_u32(t80[0], t29[0], t78[0])]);
	}
	res = t78;
	return res;
}

/// `extra_col`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icc902e6f7f316a22(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, mut x1: R<1>) -> R<1> {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x2 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = x0 + splat64(24u64);
		let t2 = lda_u32(t1, t0);
		let t3 = splat(x2);
		let t4: R<1> = R([vcltq_u32(t3[0], t2[0])]);
		t0 = R([vandq_u32(t0[0], t4[0])]);
		if !any(&t0) { break; }
		let t5: R<1>;
		let t6 = bits(&t0);
		if t6.count_ones() <= 2 {
			let t7 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let mut t8 = [0u32; 16];
			let mut t9 = t6;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i369924d78e255c9f(l, lid0, splat(u32::MAX), ((t7[16 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, x2);
				t8[j] = t10;
			}
			t5 = core::mem::transmute::<[u32; 16], R<1>>(t8);
		} else {
			t5 = ib506404988dba191(l, lid0, t0, x0, x2);
		}
		let t11 = splat(32u32);
		let t12: R<1> = R([vceqq_u32(t5[0], t11[0])]);
		let t13: R<1> = R([vandq_u32(t0[0], t12[0])]);
		let mut t14: R<1> = t12;
		if any(&t13) {
			let t15 = x1;
			x1 = R([vaddq_u32(x1[0], t13[0])]);
			let t16 = Z1;
			let t17: R<1> = R([vceqq_u32(t15[0], t16[0])]);
			t14 = R([vbslq_u32(t13[0], t17[0], t14[0])]);
		}
		let t18: R<1> = R([vandq_u32(t0[0], t14[0])]);
		{
			let t19 = x0 + splat64(64u32.wrapping_add(x2.wrapping_mul(16u32)).wrapping_add(8u32) as u64);
			let t20 = lda_u8(t19, t18);
			res = R([vbslq_u32(t18[0], t20[0], res[0])]);
			live = R([vbicq_u32(live[0], t18[0])]);
		}
		let t21: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t22 = x2;
		x2 = x2.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		res = R([vbslq_u32(live[0], x1[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `semi_flipped`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iccfa373ce87741b5(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: bool, x4: R<1>, x5: &mut R<2>) -> R<1> {
    let a0: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
    let a1: u32 = (x1 as *const u32).read_unaligned();
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0: u32;
	if x3 {
		t0 = a0;
	} else {
		t0 = a1;
	}
	x6 = t0;
	let t1: u32;
	if x3 {
		t1 = a1;
	} else {
		t1 = a0;
	}
	x7 = t1;
	let t2 = splat(x6);
	let t3 = idcf550366de98f15(l, lid0, live, x0, t2, x4);
	let t4: R<1> = R([vmvnq_u32(t3[0])]);
	let t5: R<1> = R([vbicq_u32(live[0], t4[0])]);
	let mut t6: R<1> = t4;
	if any(&t5) {
		let t7 = splat(x7);
		let t8 = idcf550366de98f15(l, lid0, t5, x0, t7, x4);
		t6 = R([vbslq_u32(t5[0], t8[0], t6[0])]);
	}
	let t9: R<1> = R([vandq_u32(live[0], t6[0])]);
	{
		let t10 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t9[0], t10[0], res[0])]);
		live = R([vbicq_u32(live[0], t9[0])]);
	}
	if any(&live) {
		let t11 = splat(x6);
		let t12 = splat(x2);
		let t13 = iaf3a50785aea83a3(l, lid0, live, x0, t11, x4, t12);
		(*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0] = R(core::array::from_fn(|r| vbslq_u32(live[0], t13[r], (*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0].0[r])));
		let t14 = i7f300b2a5bf9ee92(l, lid0, live, x0, x7, x2, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0]);
		let t15: R<1> = R([vmvnq_u32(t14[0])]);
		let t16: R<1> = R([vandq_u32(live[0], t15[0])]);
		let mut t17: R<1> = t15;
		if any(&t16) {
			let t18 = i52629d8554c0e30b(l, lid0, t16, x0, x6, x2, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0]);
			let t19: R<1> = R([vceqq_u32(t18[0], x4[0])]);
			t17 = R([vbslq_u32(t16[0], t19[0], t17[0])]);
		}
		res = R([vbslq_u32(live[0], t17[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `k0_text`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icd45087a90455ab4(l: &Launch, lid0: u32, x0: *const u8, x1: u32) -> i64 {
	let mut live = splat(u32::MAX);
	let mut res: i64 = 0;
	let t0 = i1cba9b614f67d330(l, lid0, splat(u32::MAX), x0, x1);
	res = t0 as i64;
	return res;
}

/// `enc_region`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icd6fecdc31029bc9(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: u32, x5: u32, x6: u32, x7: u32) {
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x8 = ((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(60usize) as *const u32).read_unaligned() as u64) as usize) as *const u32).read_unaligned();
	x9 = (x0.wrapping_add(60usize) as *const u32).read_unaligned().wrapping_add(64u32).wrapping_add(x8.wrapping_mul(32u32));
	((x0 as *const *const u8).read_unaligned().wrapping_add((x9 as u64) as usize) as *mut u32).write_unaligned(x1);
	((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(x2);
	((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(60usize) as *const u32).read_unaligned().wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned());
	((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(12u32) as u64) as usize) as *mut u32).write_unaligned(x3);
	((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(16u32) as u64) as usize) as *mut u32).write_unaligned(x4);
	((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(20u32) as u64) as usize) as *mut u32).write_unaligned(x5);
	((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(24u32) as u64) as usize) as *mut u32).write_unaligned(x6);
	((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(28u32) as u64) as usize) as *mut u32).write_unaligned(x7);
	((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(60usize) as *const u32).read_unaligned() as u64) as usize) as *mut u32).write_unaligned(x8.wrapping_add(1u32));
	((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(60usize) as *const u32).read_unaligned().wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(60usize) as *const u32).read_unaligned().wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned().wrapping_add(x2));
}

/// `consolidate_ranges_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icd7fb691f56c353b(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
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
	let t0 = i8ed26b9395511df8(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	x30 = i1cd563c92c82b2cd(l, lid0, arg5, ph, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i4c2ae06c35142095(l, lid0, arg5, ph, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x32 = x28.wrapping_add(x27.wrapping_sub(x31).wrapping_mul(16u32));
	let t1 = iota(x32);
	let t2 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3: R<1> = R([vcgeq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vmvnq_u32(t3[0])]);
	let mut t5: R<1> = t3;
	if any(&t4) {
		let t6: R<1>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 16];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t8[j] = if t10 { u32::MAX } else { 0 };
			}
			t6 = core::mem::transmute::<[u32; 16], R<1>>(t8);
		} else {
			let t11 = i43961c6d73e6846f(l, lid0, t4, arg5);
			t6 = splat(if t11 { u32::MAX } else { 0 });
		}
		t5 = R([vbslq_u32(t4[0], t6[0], t5[0])]);
	}
	{
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t12 = i7fb54eae4240f8ad(l, lid0, live, t0.as_ptr(), arg1, arg2, 1i32 != 0);
		let t13 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t12.as_ptr() as *const u8).wrapping_add(204u64 as usize) as *const u8, t15, 208);
		let t17 = i9f1df5d194b99a0f(l, lid0, live, t13, t16);
		x35 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t19 = iea67eccbc5506dda(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t20 = i9c84a482678b7404(l, lid0, live, t18, t12.as_ptr() as *const u8, 0u32, t19);
		let t21 = ieca28be3e006d6f7(l, lid0, live, t12.as_ptr() as *const u8, 0u32);
		let t22 = splat(8u32);
		let t23: R<1> = R([vaddq_u32(t21[0], t22[0])]);
		let t24: R<1> = R([vcltq_u32(t1[0], t23[0])]);
		let t25: R<1> = R([vandq_u32(live[0], t24[0])]);
		if any(&t25) {
			let t26 = i76d4fae68de8f749(l, lid0, t25, t12.as_ptr() as *const u8, 0u32, x35);
			let t27 = bits(&t25);
			if t27.count_ones() <= 2 {
				let mut t28 = t27;
				while t28 != 0 {
					let j = t28.trailing_zeros() as usize;
					t28 &= t28 - 1;
					let t29: *const u8 = ((t20.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(104));
					let t30: *const u8 = ((t26.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(280));
					if06b8ef10f4b7d90(l, lid0, x35, t29, t30, x32.wrapping_add(j as u32));
				}
			} else {
				i2d31efdaf4cfffad(l, lid0, t25, x35, t20.as_ptr() as *const u8, 0u32, t26.as_ptr() as *const u8, 0u32, x32);
			}
		}
		let t31 = ic85aaf6ebadab4d8(l, lid0, live, t12.as_ptr() as *const u8, 0u32);
		let t32 = ix_on(live, t14);
		let t33 = ld_u32((t31.as_ptr() as *const u8) as *const u8, t32, 216);
		let t34 = ic85aaf6ebadab4d8(l, lid0, live, t12.as_ptr() as *const u8, 0u32);
		let t35 = ix_on(live, t14);
		let t36 = ld_u32((t34.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t35, 216);
		let t37: R<1> = R([vaddq_u32(t33[0], t36[0])]);
		let t38 = iea67eccbc5506dda(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t39: R<1> = R([vmulq_u32(t37[0], t38[0])]);
		let t40: R<1> = R([vcltq_u32(t1[0], t39[0])]);
		let t41: R<1> = R([vandq_u32(live[0], t40[0])]);
		if any(&t41) {
			let t42 = i10e20b43aee6eb82(l, lid0, t41, t12.as_ptr() as *const u8, 0u32, x35);
			let t43 = ix_on(t41, t14);
			let t44 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t43, 64);
			let t45 = ix_on(t41, t14);
			let t46 = ld_u32((t20.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t45, 104);
			let t47 = ix_on(t41, t14);
			let t48 = ld_u32((t20.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t47, 104);
			let t49: R<1>;
			let t50 = bits(&t41);
			if t50.count_ones() <= 2 {
				let t51 = core::mem::transmute::<R<2>, [u32; 32]>(t44);
				let t52 = core::mem::transmute::<R<1>, [u32; 16]>(t46);
				let t53 = core::mem::transmute::<R<1>, [u32; 16]>(t48);
				let mut t54 = [0u32; 16];
				let mut t55 = t50;
				while t55 != 0 {
					let j = t55.trailing_zeros() as usize;
					t55 &= t55 - 1;
					let t56 = ied48224a11c59d7f(l, lid0, splat(u32::MAX), ((t51[16 + j] as u64) << 32 | t51[j] as u64) as usize as *const u8, 32u32, t52[j], t53[j]);
					t54[j] = t56;
				}
				t49 = core::mem::transmute::<[u32; 16], R<1>>(t54);
			} else {
				t49 = i869658fcd4733343(l, lid0, t41, t44, 32u32, t46, t48);
			}
			ie9c1dd1fefa1223a(l, lid0, t41, x35, t20.as_ptr() as *const u8, 0u32, t42.as_ptr() as *const u8, 0u32, t49, x32);
		}
	}
}

/// `ukl_sg_inclusive_sum`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icd8e507a95feb1e1(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	res = ib77537da819f33f2(l, lid0, live, x0, x1);
	return res;
}

/// `delta_batch_out_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icda0a42bb35c065b(l: &Launch, lid0: u32, bp: &BatchP, meter: *mut u32, batch: *mut u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = bp.w;
    let a1: u32 = bp.launch;
    let a2: u32 = bp.ns;
    let a3: u32 = bp.map_at;
	let mut x4: u32 = 0;
	let mut x5: *const u8 = core::ptr::null();
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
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
			x4 = 0u32;
			loop {
				if !(x4 < a0) { break; }
				x5 = (meter as *const u8).wrapping_add((x4.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let t4: R<1>;
				let t5 = bits(&live);
				let mut t6 = [0u32; 16];
				let mut t7 = t5;
				while t7 != 0 {
					let j = t7.trailing_zeros() as usize;
					t7 &= t7 - 1;
					let t8 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x5);
					t6[j] = if t8 { u32::MAX } else { 0 };
				}
				t4 = core::mem::transmute::<[u32; 16], R<1>>(t6);
				let t9 = splat(if ((batch as *const u8).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() == 0u32 { u32::MAX } else { 0 });
				let t10: R<1> = R([vandq_u32(t4[0], t9[0])]);
				let t11: R<1> = R([vandq_u32(t10[0], live[0])]);
				if any(&t11) {
					let t12: u32;
					if (((x5.wrapping_add((90u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) {
						t12 = 1u32;
					} else {
						t12 = 0u32;
					}
					let t13: u32;
					if (((x5.wrapping_add((91u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) {
						t13 = 2u32;
					} else {
						t13 = 0u32;
					}
					((batch as *const u8).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((a1.wrapping_shl(2u32 as u32) | t12) | t13);
					((batch as *const u8).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
				}
				x6 = 0u32;
				loop {
					if !(x6 < a2) { break; }
					x7 = ((batch as *const u8).wrapping_add((a3.wrapping_add(x4.wrapping_mul(a2)).wrapping_add(x6) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
					if ((x7) != (4294967295u32)) {
						((batch as *const u8).wrapping_add((72u32.wrapping_add(x7) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x5.wrapping_add((60u32.wrapping_add(x6) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					}
					let t14 = x6;
					x6 = x6.wrapping_add(1u32);
				}
				let t15 = x4;
				x4 = x4.wrapping_add(1u32);
			}
		}
	}
}

/// `fx_own`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icdb8a3469405e6fc(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> u32 {
    let a0: u32 = (x1.wrapping_add(28usize) as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = i096e30986a79374c(l, lid0, live, x0, x2, 4u32);
	let mut t0: bool = x3 != 4294967295u32;
	if t0 {
		t0 = x3.checked_div(8u32).unwrap_or(0) == a0;
	}
	let t1: u32;
	if t0 {
		t1 = x3.checked_rem(8u32).unwrap_or(0);
	} else {
		t1 = 4294967295u32;
	}
	res = t1;
	return res;
}

/// `clif_f16_end_of`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icdd2e8c5d7422f6e(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i2e7f63a25e56ec95(l, lid0, live, x0, x1, x2, x3);
	res = i93106c2f3c4efde2(l, lid0, live, x0, x1, x2, x3, t0);
	return res;
}

/// `cache_slots`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icdebbcf750390b4c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut x1: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x1 = (x0.wrapping_add(360usize) as *const u64).read_unaligned() as u32;
	let t0: u32;
	if ((x1) == (0u32)) {
		t0 = 0u32;
	} else {
		t0 = (x0.wrapping_add((x1.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
	}
	res = t0;
	return res;
}

/// `wave_head_count_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ice0337cbe6e0feb1(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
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
	let mut x36: *const u8 = core::ptr::null();
	let mut x37: u32 = 0;
	let mut x39: u32 = 0;
	let mut x38 = Z1;
	let mut x40 = Z2;
	let mut live = splat(u32::MAX);
	let t0 = i8ed26b9395511df8(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	x30 = i1cd563c92c82b2cd(l, lid0, arg5, ph, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i4c2ae06c35142095(l, lid0, arg5, ph, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x32 = x28.wrapping_add(x27.wrapping_sub(x31).wrapping_mul(16u32));
	let t1 = iota(x32);
	let t2 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3: R<1> = R([vcgeq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vmvnq_u32(t3[0])]);
	let mut t5: R<1> = t3;
	if any(&t4) {
		let t6: R<1>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 16];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t8[j] = if t10 { u32::MAX } else { 0 };
			}
			t6 = core::mem::transmute::<[u32; 16], R<1>>(t8);
		} else {
			let t11 = i43961c6d73e6846f(l, lid0, t4, arg5);
			t6 = splat(if t11 { u32::MAX } else { 0 });
		}
		t5 = R([vbslq_u32(t4[0], t6[0], t5[0])]);
	}
	{
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		x33 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x34 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x35 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x36 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x37 = (arg2.wrapping_add(12usize) as *const u32).read_unaligned();
		x38 = i29423a9b7faae022(l, lid0, live, x35, x36, x33, t1, (arg2 as *const u32).read_unaligned(), x37);
		let t12 = ic1ed42fd1b467e8a(l, lid0, live, x38);
		let mut t13 = Z1;
		let t14: R<1> = R([vandq_u32(live[0], t12[0])]);
		let t15: R<1> = R([vbicq_u32(live[0], t12[0])]);
		{
			let t16 = splat(1610612737u32);
			t13 = R([vbslq_u32(t14[0], t16[0], t13[0])]);
		}
		{
			let t17 = Z1;
			t13 = R([vbslq_u32(t15[0], t17[0], t13[0])]);
		}
		let t18 = splat64(x33 as usize as u64);
		let t19 = splat(3u32);
		let t20 = i5eb6b67aede8ef98(l, lid0, live, t18, t1, t19);
		let t21 = words1(t20);
		stj_u32(live, t13, |j| (x33 as *mut u8).add(t21[j] as usize * 1));
		let t22 = splat(4294967294u32);
		let t23: R<1> = R([vceqq_u32(x38[0], t22[0])]);
		let t24: R<1> = R([vandq_u32(live[0], t23[0])]);
		if any(&t24) {
			let t25: R<2>;
			let t26 = bits(&t24);
			if t26.count_ones() <= 2 {
				let mut t27 = [0u32; 32];
				let mut t28 = t26;
				while t28 != 0 {
					let j = t28.trailing_zeros() as usize;
					t28 &= t28 - 1;
					let t29 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					let t30: u64 = t29 as usize as u64;
					t27[j] = t30 as u32;
					t27[16 + j] = (t30 >> 32) as u32;
				}
				t25 = core::mem::transmute::<[u32; 32], R<2>>(t27);
			} else {
				let t31 = i3263a9b19f7c8ac8(l, lid0, t24, t0.as_ptr(), (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				t25 = splat64(t31 as usize as u64);
			}
			let t32 = id372fcee3b6545ed(l, lid0, t24, arg1, x34, t25, 5u32, x37, 2u32);
			let t33: R<1>;
			let t34 = bits(&t24);
			if t34.count_ones() <= 2 {
				let mut t35 = [0u32; 16];
				let mut t36 = t34;
				while t36 != 0 {
					let j = t36.trailing_zeros() as usize;
					t36 &= t36 - 1;
					let t37 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x33, x32.wrapping_add(j as u32), 1u32);
					t35[j] = t37;
				}
				t33 = core::mem::transmute::<[u32; 16], R<1>>(t35);
			} else {
				let t38 = splat64(x33 as usize as u64);
				let t39 = splat(1u32);
				t33 = i5eb6b67aede8ef98(l, lid0, t24, t38, t1, t39);
			}
			let t40 = ix_on(t24, t33);
			let t41 = ld_u32(x33 as *const u8, t40, 1);
			let t42 = splat(8u32);
			let t43: R<1> = R([vmulq_u32(t42[0], t41[0])]);
			let t44 = splat(2u32);
			let t45: R<1> = R([vaddq_u32(t43[0], t44[0])]);
			let t46 = splat(4u32);
			let t47: R<1> = R([vmulq_u32(t46[0], t45[0])]);
			let t48: R<1> = R([t47[0]]);
			let t49 = splat64(x34.wrapping_add(448usize) as usize as u64) + cat_w(t48, Z1);
			x40 = cat_w(lo(t49), hi(t49));
			let t50 = addrs_w(x40, t24);
			let t51 = i470e5e84c76903c2(l, lid0, t24, t0.as_ptr(), x35, x36, t32.as_ptr() as *const u8, 0u32, x33, x32);
			let t52: R<1> = R([t51[0]]);
			let t53 = splat(4294967295u32);
			let t54: R<1> = R([vsubq_u32(t53[0], t52[0])]);
			let t55 = core::mem::transmute::<[u32; 16], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_max(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(t24)), ::rerail_ukl_lanes::of64::<usize, 16>(core::mem::transmute::<R<2>, [[u32; 16]; 2]>(x40)), ::rerail_ukl_lanes::of32::<u32, 16>(core::mem::transmute::<R<1>, [u32; 16]>(t54)))));
		}
		let t56: R<1> = R([vbicq_u32(live[0], t23[0])]);
		{
			let t57 = splat(4294967293u32);
			let t58: R<1> = R([vceqq_u32(x38[0], t57[0])]);
			let t59: R<1> = R([vandq_u32(t56[0], t58[0])]);
			{
				i62f18beddb83bb58(l, lid0, t59, x34, arg5, 1u32);
			}
			let t60: R<1> = R([vbicq_u32(t56[0], t58[0])]);
			{
				let t61 = splat(4294967292u32);
				let t62: R<1> = R([vceqq_u32(x38[0], t61[0])]);
				let t63: R<1> = R([vandq_u32(t60[0], t62[0])]);
				{
					i62f18beddb83bb58(l, lid0, t63, x34, arg5, 4u32);
				}
			}
		}
	}
}

/// `wv_flips`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iceabe2fdb3603cbb(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: R<1>, x4: i32) -> R<1> {
	let [mut x5, mut x6] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t1, 256);
	let t3 = i9b718872bf565273(l, lid0, live, t2, x1);
	let t4: R<1> = R([vmvnq_u32(t3[0])]);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	{
		let t6 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t5[0], t6[0], res[0])]);
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t7 = ix_on(live, t0);
		let t8 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t7, 256);
		let t9: u32;
		if ((x4) > (0i32)) {
			t9 = 3u32;
		} else {
			t9 = 2u32;
		}
		let t10: R<1>;
		let t11 = bits(&live);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<2>, [u32; 32]>(t8);
			let t13 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t14 = [0u32; 16];
			let mut t15 = t11;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t12[16 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, t13[j], t9);
				t14[j] = t16;
			}
			t10 = core::mem::transmute::<[u32; 16], R<1>>(t14);
		} else {
			t10 = i5fc9e3d704c246fd(l, lid0, live, t8, x2, t9);
		}
		x5 = t10;
		let t17 = ix_on(live, t0);
		let t18 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t17, 256);
		let t19: u32;
		if ((x4) > (0i32)) {
			t19 = 2u32;
		} else {
			t19 = 3u32;
		}
		let t20: R<1>;
		let t21 = bits(&live);
		if t21.count_ones() <= 2 {
			let t22 = core::mem::transmute::<R<2>, [u32; 32]>(t18);
			let t23 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t24 = [0u32; 16];
			let mut t25 = t21;
			while t25 != 0 {
				let j = t25.trailing_zeros() as usize;
				t25 &= t25 - 1;
				let t26 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t22[16 + j] as u64) << 32 | t22[j] as u64) as usize as *const u8, t23[j], t19);
				t24[j] = t26;
			}
			t20 = core::mem::transmute::<[u32; 16], R<1>>(t24);
		} else {
			t20 = i5fc9e3d704c246fd(l, lid0, live, t18, x2, t19);
		}
		x6 = t20;
		let t27 = ib22061087bbc1954(l, lid0, live, x0b, x0i, x1, x2, x5, x3, x6);
		let t28 = splat(4294967295u32);
		let t29: R<1> = R([vceqq_u32(t27[0], t28[0])]);
		let t30: R<1> = R([vandq_u32(live[0], t29[0])]);
		let mut t31: R<1> = t29;
		if any(&t30) {
			let t32 = ib22061087bbc1954(l, lid0, t30, x0b, x0i, x1, x2, x5, x3, x5);
			let t33: R<1> = R([vceqq_u32(t32[0], x3[0])]);
			t31 = R([vbslq_u32(t30[0], t33[0], t31[0])]);
		}
		res = R([vbslq_u32(live[0], t31[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `ukl_sg_shuffle_up`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icf257d22f1f2ed3a(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: u32) -> R<1> {
	let mut x2 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = bits(&live);
	let t1 = core::mem::transmute::<R<1>, [u32; 16]>(x0);
	let t2 = splat(x1);
	let t3 = core::mem::transmute::<R<1>, [u32; 16]>(t2);
	let mut t4 = [0u32; 16];
	for j in 0..16 { let v: u32 = match (j as usize).checked_sub(t3[j] as usize) { Some(s) if (t0 >> s) & 1 != 0 => t1[s], Some(_) if !true => 0, _ => t1[j] }; t4[j] = v; }
	x2 = core::mem::transmute::<[u32; 16], R<1>>(t4);
	let t5 = iota(lid0);
	let t6 = splat(x1);
	let t7: R<1> = R([vcgeq_u32(t5[0], t6[0])]);
	let mut t8 = Z1;
	let t9: R<1> = R([vandq_u32(live[0], t7[0])]);
	let t10: R<1> = R([vbicq_u32(live[0], t7[0])]);
	{
		t8 = R([vbslq_u32(t9[0], x2[0], t8[0])]);
	}
	{
		t8 = R([vbslq_u32(t10[0], x0[0], t8[0])]);
	}
	res = t8;
	return res;
}

/// `r64`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icf62698554079511(l: &Launch, lid0: u32, k: R<1>, x0: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(63u32);
	let t1: R<1> = R([vaddq_u32(x0[0], t0[0])]);
	let t2 = splat(!63u32);
	res = R([vandq_u32(t1[0], t2[0])]);
	return res;
}

/// `text_next`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icf84b48cbd84a746(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32) -> R<1> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x1b as *const u8, t1, 40);
	let t3 = iota(x0i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t4, 40);
	let t6: R<1> = R([vcgeq_u32(t2[0], t5[0])]);
	let t7: R<1> = R([vandq_u32(live[0], t6[0])]);
	{
		let t8 = Z1;
		res = R([vbslq_u32(t7[0], t8[0], res[0])]);
		live = R([vbicq_u32(live[0], t7[0])]);
	}
	if any(&live) {
		let t9 = ix_on(live, t3);
		let t10 = ld_u64(x0b as *const u8, t9, 40);
		let t11 = ix_on(live, t0);
		let t12 = ld_u32(x1b as *const u8, t11, 40);
		let t13 = t12;
		let t14 = splat(1u32);
		let t15: R<1> = R([vaddq_u32(t12[0], t14[0])]);
		let t16 = words1(t0);
		stj_u32(live, t15, |j| (x1b as *mut u8).add(t16[j] as usize * 40));
		let t17: R<1> = R([t13[0]]);
		let t18 = t10 + cat_w(t17, Z1);
		x3 = lda_u8(t18, live);
		let t19 = ix_on(live, t3);
		let t20 = ld_u8(x0b.wrapping_add(16u64 as usize) as *const u8, t19, 40);
		let t21: R<1> = R([vceqzq_u32(t20[0])]);
		let t22 = splat(92u32);
		let t23: R<1> = R([vcneq_u32(x3[0], t22[0])]);
		let t24: R<1> = R([vorrq_u32(t21[0], t23[0])]);
		let t25: R<1> = R([vandq_u32(live[0], t24[0])]);
		if any(&t25) {
			let t26 = splat(128u32);
			let t27: R<1> = R([vcltq_u32(x3[0], t26[0])]);
			let mut t28 = Z1;
			let t29: R<1> = R([vandq_u32(t25[0], t27[0])]);
			let t30: R<1> = R([vbicq_u32(t25[0], t27[0])]);
			{
				t28 = R([vbslq_u32(t29[0], t14[0], t28[0])]);
			}
			{
				let t31 = splat(224u32);
				let t32: R<1> = R([vcltq_u32(x3[0], t31[0])]);
				let mut t33 = Z1;
				let t34: R<1> = R([vandq_u32(t30[0], t32[0])]);
				let t35: R<1> = R([vbicq_u32(t30[0], t32[0])]);
				{
					let t36 = splat(2u32);
					t33 = R([vbslq_u32(t34[0], t36[0], t33[0])]);
				}
				{
					let t37 = splat(240u32);
					let t38: R<1> = R([vcltq_u32(x3[0], t37[0])]);
					let mut t39 = Z1;
					let t40: R<1> = R([vandq_u32(t35[0], t38[0])]);
					let t41: R<1> = R([vbicq_u32(t35[0], t38[0])]);
					{
						let t42 = splat(3u32);
						t39 = R([vbslq_u32(t40[0], t42[0], t39[0])]);
					}
					{
						let t43 = splat(4u32);
						t39 = R([vbslq_u32(t41[0], t43[0], t39[0])]);
					}
					t33 = R([vbslq_u32(t35[0], t39[0], t33[0])]);
				}
				t28 = R([vbslq_u32(t30[0], t33[0], t28[0])]);
			}
			x4 = t28;
			let t44 = iota(x2i);
			let t45 = words1(t44);
			stj_u32(t25, x3, |j| (x2b as *mut u8).add(t45[j] as usize * 40));
			x5 = 1u32;
			let mut t46 = t25;
			loop {
				let t47 = splat(x5);
				let t48: R<1> = R([vcltq_u32(t47[0], x4[0])]);
				let t49 = ix_on(t46, t0);
				let t50 = ld_u32(x1b as *const u8, t49, 40);
				let t51 = ix_on(t46, t3);
				let t52 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t51, 40);
				let t53: R<1> = R([vcltq_u32(t50[0], t52[0])]);
				let t54: R<1> = R([vandq_u32(t48[0], t53[0])]);
				t46 = R([vandq_u32(t46[0], t54[0])]);
				if !any(&t46) { break; }
				let t55 = ix_on(t46, t44);
				let t56 = ld_u32(x2b as *const u8, t55, 40);
				let t57 = ix_on(t46, t3);
				let t58 = ld_u64(x0b as *const u8, t57, 40);
				let t59 = ix_on(t46, t0);
				let t60 = ld_u32(x1b as *const u8, t59, 40);
				let t61 = t60;
				let t62: R<1> = R([vaddq_u32(t60[0], t14[0])]);
				let t63 = words1(t0);
				stj_u32(t46, t62, |j| (x1b as *mut u8).add(t63[j] as usize * 40));
				let t64: R<1> = R([t61[0]]);
				let t65 = t58 + cat_w(t64, Z1);
				let t66 = lda_u8(t65, t46);
				let t67: R<1> = R([vshlq_u32(t66[0], vdupq_n_s32((8u32.wrapping_mul(x5) & 31) as i32))]);
				let t68: R<1> = R([vorrq_u32(t56[0], t67[0])]);
				let t69 = words1(t44);
				stj_u32(t46, t68, |j| (x2b as *mut u8).add(t69[j] as usize * 40));
				let t70: R<1> = R([vandq_u32(t46[0], live[0])]);
				let t71 = x5;
				x5 = x5.wrapping_add(1u32);
			}
			res = R([vbslq_u32(t25[0], x4[0], res[0])]);
			live = R([vbicq_u32(live[0], t25[0])]);
		}
		if any(&live) {
			let t72 = ix_on(live, t0);
			let t73 = ld_u32(x1b as *const u8, t72, 40);
			let t74 = ix_on(live, t3);
			let t75 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t74, 40);
			let t76: R<1> = R([vcgeq_u32(t73[0], t75[0])]);
			let t77: R<1> = R([vandq_u32(live[0], t76[0])]);
			if any(&t77) {
				let t78: R<1>;
				let t79 = bits(&t77);
				if t79.count_ones() <= 2 {
					let mut t80 = [0u32; 16];
					let mut t81 = t79;
					while t81 != 0 {
						let j = t81.trailing_zeros() as usize;
						t81 &= t81 - 1;
						let t82 = id3f687ad0e2f3038(l, lid0, splat(u32::MAX), 92u32, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(40)));
						t80[j] = t82;
					}
					t78 = core::mem::transmute::<[u32; 16], R<1>>(t80);
				} else {
					t78 = iffd6f69c934f0972(l, lid0, t77, t22, x2b, x2i);
				}
				res = R([vbslq_u32(t77[0], t78[0], res[0])]);
				live = R([vbicq_u32(live[0], t77[0])]);
			}
			if any(&live) {
				let t83 = ix_on(live, t3);
				let t84 = ld_u64(x0b as *const u8, t83, 40);
				let t85 = ix_on(live, t0);
				let t86 = ld_u32(x1b as *const u8, t85, 40);
				let t87 = t86;
				let t88: R<1> = R([vaddq_u32(t86[0], t14[0])]);
				let t89 = words1(t0);
				stj_u32(live, t88, |j| (x1b as *mut u8).add(t89[j] as usize * 40));
				let t90: R<1> = R([t87[0]]);
				let t91 = t84 + cat_w(t90, Z1);
				x6 = lda_u8(t91, live);
				let t92 = R([vdupq_n_u32(6)]);
				let t93: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(117u32)), vdupq_n_u32(5), t92[0])]);
				let t94: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(114u32)), vdupq_n_u32(4), t93[0])]);
				let t95: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(116u32)), vdupq_n_u32(3), t94[0])]);
				let t96: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(110u32)), vdupq_n_u32(2), t95[0])]);
				let t97: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(92u32)), vdupq_n_u32(1), t96[0])]);
				let t98: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(34u32)), Z, t97[0])]);
				let t99 = t98;
				't100: {
					let t101: R<1> = R([vandq_u32(live[0], vcleq_u32(t99[0], Z))]);
					if any(&t101) {
						let t102: R<1>;
						let t103 = bits(&t101);
						if t103.count_ones() <= 2 {
							let mut t104 = [0u32; 16];
							let mut t105 = t103;
							while t105 != 0 {
								let j = t105.trailing_zeros() as usize;
								t105 &= t105 - 1;
								let t106 = id3f687ad0e2f3038(l, lid0, splat(u32::MAX), 34u32, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(40)));
								t104[j] = t106;
							}
							t102 = core::mem::transmute::<[u32; 16], R<1>>(t104);
						} else {
							let t107 = splat(34u32);
							t102 = iffd6f69c934f0972(l, lid0, t101, t107, x2b, x2i);
						}
						res = R([vbslq_u32(t101[0], t102[0], res[0])]);
						live = R([vbicq_u32(live[0], t101[0])]);
					}
					let t108: R<1> = R([vandq_u32(live[0], vcleq_u32(t99[0], vdupq_n_u32(1)))]);
					if any(&t108) {
						let t109: R<1>;
						let t110 = bits(&t108);
						if t110.count_ones() <= 2 {
							let mut t111 = [0u32; 16];
							let mut t112 = t110;
							while t112 != 0 {
								let j = t112.trailing_zeros() as usize;
								t112 &= t112 - 1;
								let t113 = id3f687ad0e2f3038(l, lid0, splat(u32::MAX), 92u32, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(40)));
								t111[j] = t113;
							}
							t109 = core::mem::transmute::<[u32; 16], R<1>>(t111);
						} else {
							t109 = iffd6f69c934f0972(l, lid0, t108, t22, x2b, x2i);
						}
						res = R([vbslq_u32(t108[0], t109[0], res[0])]);
						live = R([vbicq_u32(live[0], t108[0])]);
					}
					let t114: R<1> = R([vandq_u32(live[0], vcleq_u32(t99[0], vdupq_n_u32(2)))]);
					if any(&t114) {
						let t115: R<1>;
						let t116 = bits(&t114);
						if t116.count_ones() <= 2 {
							let mut t117 = [0u32; 16];
							let mut t118 = t116;
							while t118 != 0 {
								let j = t118.trailing_zeros() as usize;
								t118 &= t118 - 1;
								let t119 = id3f687ad0e2f3038(l, lid0, splat(u32::MAX), 10u32, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(40)));
								t117[j] = t119;
							}
							t115 = core::mem::transmute::<[u32; 16], R<1>>(t117);
						} else {
							let t120 = splat(10u32);
							t115 = iffd6f69c934f0972(l, lid0, t114, t120, x2b, x2i);
						}
						res = R([vbslq_u32(t114[0], t115[0], res[0])]);
						live = R([vbicq_u32(live[0], t114[0])]);
					}
					let t121: R<1> = R([vandq_u32(live[0], vcleq_u32(t99[0], vdupq_n_u32(3)))]);
					if any(&t121) {
						let t122: R<1>;
						let t123 = bits(&t121);
						if t123.count_ones() <= 2 {
							let mut t124 = [0u32; 16];
							let mut t125 = t123;
							while t125 != 0 {
								let j = t125.trailing_zeros() as usize;
								t125 &= t125 - 1;
								let t126 = id3f687ad0e2f3038(l, lid0, splat(u32::MAX), 9u32, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(40)));
								t124[j] = t126;
							}
							t122 = core::mem::transmute::<[u32; 16], R<1>>(t124);
						} else {
							let t127 = splat(9u32);
							t122 = iffd6f69c934f0972(l, lid0, t121, t127, x2b, x2i);
						}
						res = R([vbslq_u32(t121[0], t122[0], res[0])]);
						live = R([vbicq_u32(live[0], t121[0])]);
					}
					let t128: R<1> = R([vandq_u32(live[0], vcleq_u32(t99[0], vdupq_n_u32(4)))]);
					if any(&t128) {
						let t129: R<1>;
						let t130 = bits(&t128);
						if t130.count_ones() <= 2 {
							let mut t131 = [0u32; 16];
							let mut t132 = t130;
							while t132 != 0 {
								let j = t132.trailing_zeros() as usize;
								t132 &= t132 - 1;
								let t133 = id3f687ad0e2f3038(l, lid0, splat(u32::MAX), 13u32, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(40)));
								t131[j] = t133;
							}
							t129 = core::mem::transmute::<[u32; 16], R<1>>(t131);
						} else {
							let t134 = splat(13u32);
							t129 = iffd6f69c934f0972(l, lid0, t128, t134, x2b, x2i);
						}
						res = R([vbslq_u32(t128[0], t129[0], res[0])]);
						live = R([vbicq_u32(live[0], t128[0])]);
					}
					let t135: R<1> = R([vandq_u32(live[0], vcleq_u32(t99[0], vdupq_n_u32(5)))]);
					if any(&t135) {
						let t136: R<1>;
						let t137 = bits(&t135);
						if t137.count_ones() <= 2 {
							let mut t138 = [0u32; 16];
							let mut t139 = t137;
							while t139 != 0 {
								let j = t139.trailing_zeros() as usize;
								t139 &= t139 - 1;
								let t140 = i21474ae777e5271c(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(40)), (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(40)));
								t138[j] = t140;
							}
							t136 = core::mem::transmute::<[u32; 16], R<1>>(t138);
						} else {
							t136 = i50fb786749ec73d7(l, lid0, t135, x0b, x0i, x1b, x1i);
						}
						x7 = R([vbslq_u32(t135[0], t136[0], x7[0])]);
						let t141 = splat(4294967295u32);
						let t142: R<1> = R([vceqq_u32(x7[0], t141[0])]);
						let mut t143 = Z1;
						let t144: R<1> = R([vandq_u32(t135[0], t142[0])]);
						let t145: R<1> = R([vbicq_u32(t135[0], t142[0])]);
						{
							t143 = R([vbslq_u32(t144[0], t141[0], t143[0])]);
						}
						if any(&t145) {
							let t146: R<1>;
							let t147 = bits(&t145);
							if t147.count_ones() <= 2 {
								let t148 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
								let mut t149 = [0u32; 16];
								let mut t150 = t147;
								while t150 != 0 {
									let j = t150.trailing_zeros() as usize;
									t150 &= t150 - 1;
									let t151 = id3f687ad0e2f3038(l, lid0, splat(u32::MAX), t148[j], (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(40)));
									t149[j] = t151;
								}
								t146 = core::mem::transmute::<[u32; 16], R<1>>(t149);
							} else {
								t146 = iffd6f69c934f0972(l, lid0, t145, x7, x2b, x2i);
							}
							t143 = R([vbslq_u32(t145[0], t146[0], t143[0])]);
						}
						res = R([vbslq_u32(t135[0], t143[0], res[0])]);
						live = R([vbicq_u32(live[0], t135[0])]);
					}
					let t152: R<1> = R([vandq_u32(live[0], vcleq_u32(t99[0], vdupq_n_u32(6)))]);
					if any(&t152) {
						let t153 = ix_on(t152, t0);
						let t154 = ld_u32(x1b as *const u8, t153, 40);
						let t155 = t154;
						let t156: R<1> = R([vsubq_u32(t154[0], t14[0])]);
						let t157 = words1(t0);
						stj_u32(t152, t156, |j| (x1b as *mut u8).add(t157[j] as usize * 40));
						let t158: R<1>;
						let t159 = bits(&t152);
						if t159.count_ones() <= 2 {
							let mut t160 = [0u32; 16];
							let mut t161 = t159;
							while t161 != 0 {
								let j = t161.trailing_zeros() as usize;
								t161 &= t161 - 1;
								let t162 = id3f687ad0e2f3038(l, lid0, splat(u32::MAX), 92u32, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(40)));
								t160[j] = t162;
							}
							t158 = core::mem::transmute::<[u32; 16], R<1>>(t160);
						} else {
							t158 = iffd6f69c934f0972(l, lid0, t152, t22, x2b, x2i);
						}
						res = R([vbslq_u32(t152[0], t158[0], res[0])]);
						live = R([vbicq_u32(live[0], t152[0])]);
					}
				}
			}
		}
	}
	res
}

/// `rr_number`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icfb6b0424d89ae8e(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: &mut R<2>) -> R<1> {
	let [mut x4, mut x5, mut x8, mut x3_8, mut x3_12] = [Z1; 5];
	let [mut x6, mut x7, mut x3_0] = [Z2; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i925df3a2d2868c91(l, lid0, live, x0, x1);
	let t1 = splat(44u32);
	let t2: R<1> = R([vcneq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		let t4 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t3[0], t4[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t5 = i27f94065a738a2b7(l, lid0, live, x0, x1);
		let t6 = iota(0u32);
		let t7 = ix_on(live, t6);
		x3_0 = ld_u64((t5.as_ptr() as *const u8) as *const u8, t7, 24);
		let t8 = addrs_w(x3_0, live);
		let t9 = ix_on(live, t6);
		x3_8 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(8) as *const u8, t9, 24);
		let t10 = ix_on(live, t6);
		x3_12 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(12) as *const u8, t10, 24);
		x4 = x3_8;
		let t11: R<1> = R([vcltq_u32(x4[0], x3_12[0])]);
		let t12: R<1> = R([x4[0]]);
		let t13 = x3_0 + cat_w(t12, Z1);
		let t14 = lda_u8(t13, live);
		let t15 = splat(45i32 as u32);
		let t16: R<1> = R([vceqq_u32(t14[0], t15[0])]);
		x5 = R([vandq_u32(t11[0], t16[0])]);
		let t17: R<1> = R([vcltq_u32(x4[0], x3_12[0])]);
		let t18: R<1> = R([x4[0]]);
		let t19 = x3_0 + cat_w(t18, Z1);
		let t20 = lda_u8(t19, live);
		let t21: R<1> = R([vceqq_u32(t20[0], t15[0])]);
		let t22: R<1> = R([x4[0]]);
		let t23 = x3_0 + cat_w(t22, Z1);
		let t24 = lda_u8(t23, live);
		let t25 = splat(43i32 as u32);
		let t26: R<1> = R([vceqq_u32(t24[0], t25[0])]);
		let t27: R<1> = R([vorrq_u32(t21[0], t26[0])]);
		let t28: R<1> = R([vandq_u32(t17[0], t27[0])]);
		let t29: R<1> = R([vandq_u32(live[0], t28[0])]);
		{
			let t30 = x4;
			x4 = R([vsubq_u32(x4[0], t29[0])]);
		}
		let t31: R<1> = R([vceqq_u32(x4[0], x3_12[0])]);
		let t32: R<1> = R([vandq_u32(live[0], t31[0])]);
		{
			let t33 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t32[0], t33[0], res[0])]);
			live = R([vbicq_u32(live[0], t32[0])]);
		}
		if any(&live) {
			x6 = splat64(0u64);
			let mut t34 = Z2;
			let t35: R<1> = R([vandq_u32(live[0], x5[0])]);
			let t36: R<1> = R([vbicq_u32(live[0], x5[0])]);
			{
				let t37 = splat64(9223372036854775808u64);
				t34 = R(core::array::from_fn(|r| vbslq_u32(t35[0], t37[r], t34[r])));
			}
			{
				let t38 = splat64(9223372036854775807u64);
				t34 = R(core::array::from_fn(|r| vbslq_u32(t36[0], t38[r], t34[r])));
			}
			x7 = t34;
			let mut t39 = live;
			loop {
				let t40: R<1> = R([vcltq_u32(x4[0], x3_12[0])]);
				t39 = R([vandq_u32(t39[0], t40[0])]);
				if !any(&t39) { break; }
				let t41: R<1> = R([x4[0]]);
				let t42 = x3_0 + cat_w(t41, Z1);
				let t43 = lda_u8(t42, t39);
				let t44 = splat(48u32);
				x8 = R([vsubq_u32(t43[0], t44[0])]);
				let t45 = splat(9u32);
				let t46: R<1> = R([vcgtq_u32(x8[0], t45[0])]);
				let t47: R<1> = R([x8[0]]);
				let t48 = x7 - cat_w(t47, Z1);
				let t49 = splat(10u32);
				let (mut t50xl, mut t50xh, mut t50yl, mut t50yh) = ([0u32; 16], [0u32; 16], [0u32; 16], [0u32; 16]);
				vst1q_u32(t50xl.as_mut_ptr().add(0), t48[0]); vst1q_u32(t50xh.as_mut_ptr().add(0), t48[1]); vst1q_u32(t50yl.as_mut_ptr().add(0), t49[0]); vst1q_u32(t50yh.as_mut_ptr().add(0), Z);
				for j in 0..16 { let q = (((t50xh[j] as u64) << 32 | t50xl[j] as u64) as u64).checked_div(((t50yh[j] as u64) << 32 | t50yl[j] as u64) as u64).unwrap_or(0) as u64; t50xl[j] = q as u32; t50xh[j] = (q >> 32) as u32; }
				let t51: R<1> = R([vld1q_u32(t50xl.as_ptr().add(0))]);
				let t52: R<1> = R([vld1q_u32(t50xh.as_ptr().add(0))]);
				let t53 = cat_w(t51, t52);
				let t54 = lt64(t53, x6);
				let t55: R<1> = R([vorrq_u32(t46[0], t54[0])]);
				let t56: R<1> = R([vandq_u32(t39[0], t55[0])]);
				{
					let t57 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = R([vbslq_u32(t56[0], t57[0], res[0])]);
					live = R([vbicq_u32(live[0], t56[0])]);
				}
				let t58: R<1> = R([vandq_u32(t39[0], live[0])]);
				if any(&t58) {
					let t59 = x6 * splat64(10u64);
					let t60: R<1> = R([x8[0]]);
					let t61 = t59 + cat_w(t60, Z1);
					x6 = R(core::array::from_fn(|r| vbslq_u32(t58[0], t61[r], x6[r])));
				}
				let t62: R<1> = R([vandq_u32(t39[0], live[0])]);
				let t63 = splat(1u32);
				let t64: R<1> = R([vaddq_u32(x4[0], t63[0])]);
				let t65 = x4;
				x4 = t64;
				t39 = R([vandq_u32(t39[0], live[0])]);
			}
			if any(&live) {
				let mut t66 = Z2;
				let t67: R<1> = R([vandq_u32(live[0], x5[0])]);
				let t68: R<1> = R([vbicq_u32(live[0], x5[0])]);
				{
					let t69 = splat64(0u64) - x6;
					t66 = R(core::array::from_fn(|r| vbslq_u32(t67[0], t69[r], t66[r])));
				}
				{
					t66 = R(core::array::from_fn(|r| vbslq_u32(t68[0], x6[r], t66[r])));
				}
				(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = R(core::array::from_fn(|r| vbslq_u32(live[0], t66[r], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0].0[r])));
				let t70 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(live[0], t70[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `cache_next`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icfbf9a2ce19e136f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add((x1.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
	x3 = (x0.wrapping_add((x1.wrapping_add(28u32) as u64) as usize) as *const u32).read_unaligned();
	res = x1.wrapping_add(32u32).wrapping_add(4u32.wrapping_mul(x2).wrapping_add(7u32) & (!7u32)).wrapping_add(8u32.wrapping_mul(x3));
	return res;
}

