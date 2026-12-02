//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wv_xwalk`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if91b447952bf3606(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: bool, x3: R<2>, x4: R<1>) -> R<1> {
	let mut x11: u32 = 0;
	let mut x17: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x26: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x12, mut x13, mut x14, mut x15, mut x16, mut x18, mut x19, mut x20, mut x21, mut x24, mut x25] = [Z1; 17];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 40);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 40);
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
		let t11 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t10, 40);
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
			let t23 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t22, 40);
			let t24 = ix_on(t21, t0);
			let t25 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t24, 40);
			let t26: R<1>;
			let t27 = bits(&t21);
			if t27.count_ones() <= 2 {
				let t28 = core::mem::transmute::<R<2>, [u32; 32]>(t25);
				let t29 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
				let mut t30 = [0u32; 16];
				let mut t31 = t27;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					let t32 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t28[16 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8, t29[j]);
					t30[j] = t32;
				}
				t26 = core::mem::transmute::<[u32; 16], R<1>>(t30);
			} else {
				t26 = i4e7f85ed6c92bde8(l, lid0, t21, t25, x1);
			}
			let t33 = ix_on(t21, t0);
			let t34 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t33, 40);
			let t35 = ix_on(t21, t0);
			let t36 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t35, 40);
			let t37 = ix_on(t21, t0);
			let t38 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t37, 40);
			let t39: R<1>;
			let t40 = bits(&t21);
			if t40.count_ones() <= 2 {
				let t41 = core::mem::transmute::<R<2>, [u32; 32]>(t36);
				let t42 = core::mem::transmute::<R<1>, [u32; 16]>(t38);
				let mut t43 = [0u32; 16];
				let mut t44 = t40;
				while t44 != 0 {
					let j = t44.trailing_zeros() as usize;
					t44 &= t44 - 1;
					let t45 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t41[16 + j] as u64) << 32 | t41[j] as u64) as usize as *const u8, t42[j], 2u32);
					t43[j] = t45;
				}
				t39 = core::mem::transmute::<[u32; 16], R<1>>(t43);
			} else {
				t39 = i5eb6b67aede8ef98(l, lid0, t21, t36, t38, t19);
			}
			let t46: R<1> = R([t39[0]]);
			let t47 = t34 + cat_w(t46, Z1);
			let t48 = lda_u32(t47, t21);
			let t49: R<1>;
			let t50 = bits(&t21);
			if t50.count_ones() <= 2 {
				let t51 = core::mem::transmute::<R<2>, [u32; 32]>(t23);
				let t52 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
				let t53 = core::mem::transmute::<R<1>, [u32; 16]>(t26);
				let t54 = core::mem::transmute::<R<1>, [u32; 16]>(t48);
				let mut t55 = [0u32; 16];
				let mut t56 = t50;
				while t56 != 0 {
					let j = t56.trailing_zeros() as usize;
					t56 &= t56 - 1;
					let t57 = i470b51067f3ebedb(l, lid0, splat(u32::MAX), ((t51[16 + j] as u64) << 32 | t51[j] as u64) as usize as *const u8, t52[j], t53[j], t54[j] as i32);
					t55[j] = t57;
				}
				t49 = core::mem::transmute::<[u32; 16], R<1>>(t55);
			} else {
				t49 = i4513f9771e8a7a63(l, lid0, t21, t23, x5, t26, t48);
			}
			x7 = t49;
			let t58: R<1> = R([vceqq_u32(x7[0], t7[0])]);
			let t59: R<1> = R([vandq_u32(t21[0], t58[0])]);
			{
				res = R([vbslq_u32(t59[0], t6[0], res[0])]);
				live = R([vbicq_u32(live[0], t59[0])]);
			}
			let t60: R<1> = R([vandq_u32(t21[0], live[0])]);
			if any(&t60) {
				let t61 = ix_on(t60, t0);
				let t62 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t61, 40);
				let t63: R<1>;
				let t64 = bits(&t60);
				if t64.count_ones() <= 2 {
					let t65 = core::mem::transmute::<R<2>, [u32; 32]>(t62);
					let t66 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
					let mut t67 = [0u32; 16];
					let mut t68 = t64;
					while t68 != 0 {
						let j = t68.trailing_zeros() as usize;
						t68 &= t68 - 1;
						let t69 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t65[16 + j] as u64) << 32 | t65[j] as u64) as usize as *const u8, t66[j]);
						t67[j] = t69;
					}
					t63 = core::mem::transmute::<[u32; 16], R<1>>(t67);
				} else {
					t63 = i4e7f85ed6c92bde8(l, lid0, t60, t62, x1);
				}
				let t70 = splat(4u32);
				x8 = R([vceqq_u32(t63[0], t70[0])]);
				let t71 = ix_on(t60, t0);
				let t72 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t71, 40);
				let t73: R<1>;
				let t74 = bits(&t60);
				if t74.count_ones() <= 2 {
					let t75 = core::mem::transmute::<R<2>, [u32; 32]>(t72);
					let t76 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
					let mut t77 = [0u32; 16];
					let mut t78 = t74;
					while t78 != 0 {
						let j = t78.trailing_zeros() as usize;
						t78 &= t78 - 1;
						let t79 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t75[16 + j] as u64) << 32 | t75[j] as u64) as usize as *const u8, t76[j], 2u32);
						t77[j] = t79;
					}
					t73 = core::mem::transmute::<[u32; 16], R<1>>(t77);
				} else {
					t73 = i5fc9e3d704c246fd(l, lid0, t60, t72, x5, 2u32);
				}
				x9 = t73;
				let t80: R<1> = R([vceqq_u32(x9[0], t7[0])]);
				let t81: R<1> = R([vandq_u32(x8[0], t80[0])]);
				let t82: R<1> = R([vandq_u32(t60[0], t81[0])]);
				{
					res = R([vbslq_u32(t82[0], t6[0], res[0])]);
					live = R([vbicq_u32(live[0], t82[0])]);
				}
				let t83: R<1> = R([vandq_u32(t60[0], live[0])]);
				if any(&t83) {
					let mut t84 = Z1;
					let t85: R<1> = R([vandq_u32(t83[0], x8[0])]);
					let t86: R<1> = R([vbicq_u32(t83[0], x8[0])]);
					if any(&t85) {
						let t87 = ix_on(t85, t0);
						let t88 = ld_u64(x0b as *const u8, t87, 40);
						let t89: R<1>;
						let t90 = bits(&t85);
						if t90.count_ones() <= 2 {
							let t91 = core::mem::transmute::<R<2>, [u32; 32]>(t88);
							let t92 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
							let mut t93 = [0u32; 16];
							let mut t94 = t90;
							while t94 != 0 {
								let j = t94.trailing_zeros() as usize;
								t94 &= t94 - 1;
								let t95 = iee458facd14e4bd0(l, lid0, splat(u32::MAX), ((t91[16 + j] as u64) << 32 | t91[j] as u64) as usize as *const u8, t92[j]);
								t93[j] = vgetq_lane_u32::<0>(t95[0]);
							}
							t89 = core::mem::transmute::<[u32; 16], R<1>>(t93);
						} else {
							t89 = i1076c85d08a18ff8(l, lid0, t85, t88, x9);
						}
						t84 = R([vbslq_u32(t85[0], t89[0], t84[0])]);
					}
					{
						t84 = R([vbslq_u32(t86[0], t6[0], t84[0])]);
					}
					x10 = t84;
					let t96 = ibc74740cceed9b89(l, lid0, t83, x0b, x0i, x1, x5, x7);
					x12 = i5605a1ae00724536(l, lid0, t83, t96.as_ptr() as *const u8, 0u32);
					let mut t97 = t83;
					loop {
						let t98: R<1> = R([vcneq_u32(x12[0], t7[0])]);
						t97 = R([vandq_u32(t97[0], t98[0])]);
						if !any(&t97) { break; }
						let mut t99 = Z1;
						let t100: R<1> = R([vandq_u32(t97[0], x8[0])]);
						let mut t101: R<1> = x8;
						if any(&t100) {
							let t102: R<1> = R([vcgeq_u32(x12[0], x10[0])]);
							let t103: R<1> = R([vbicq_u32(t100[0], t102[0])]);
							let mut t104: R<1> = t102;
							if any(&t103) {
								let t105 = ix_on(t103, t0);
								let t106 = ld_u64(x0b as *const u8, t105, 40);
								let t107 = i7bc7563cee853aa9(l, lid0, t103, t106, x9, x12);
								let t108: R<1> = R([vmvnq_u32(t107[0])]);
								t104 = R([vbslq_u32(t103[0], t108[0], t104[0])]);
							}
							t101 = R([vbslq_u32(t100[0], t104[0], t101[0])]);
						}
						let t109: R<1> = R([vandq_u32(t97[0], t101[0])]);
						if any(&t109) {
							t99 = R([vorrq_u32(t99[0], t109[0])]);
						}
						let t110: R<1> = R([vbicq_u32(vandq_u32(t97[0], live[0]), t99[0])]);
						if any(&t110) {
							let t111 = ia1ae89e3e609e856(l, lid0, t110, x0b, x0i, x1, x5, x7, x12);
							let t112: R<1> = R([vmvnq_u32(t111[0])]);
							let t113: R<1> = R([vandq_u32(t110[0], t112[0])]);
							if any(&t113) {
								t99 = R([vorrq_u32(t99[0], t113[0])]);
							}
							let t114: R<1> = R([vbicq_u32(vandq_u32(t110[0], live[0]), t99[0])]);
							if any(&t114) {
								let t115: R<1>;
								let t116 = bits(&t114);
								if t116.count_ones() <= 2 {
									let t117 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
									let t118 = core::mem::transmute::<R<1>, [u32; 16]>(x12);
									let t119 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
									let t120 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
									let t121 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
									let mut t122 = [0u32; 16];
									let mut t123 = t116;
									while t123 != 0 {
										let j = t123.trailing_zeros() as usize;
										t123 &= t123 - 1;
										let t124 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(40)), t117[j], t118[j], 1i32, ((t119[16 + j] as u64) << 32 | t119[j] as u64) as usize as *const u8, t120[j], t121[j]);
										t122[j] = t124;
									}
									t115 = core::mem::transmute::<[u32; 16], R<1>>(t122);
								} else {
									let t125 = splat(1i32 as u32);
									t115 = i15bc982e42967c0e(l, lid0, t114, x0b, x0i, x1, x12, t125, x3, x4, x6);
								}
								x6 = R([vbslq_u32(t114[0], t115[0], x6[0])]);
								if x2 {
									res = R([vbslq_u32(t114[0], x6[0], res[0])]);
									live = R([vbicq_u32(live[0], t114[0])]);
								}
							}
						}
						let t126: R<1> = R([vandq_u32(t97[0], live[0])]);
						let t127 = i5605a1ae00724536(l, lid0, t126, t96.as_ptr() as *const u8, 0u32);
						x12 = R([vbslq_u32(t126[0], t127[0], x12[0])]);
						t97 = R([vandq_u32(t97[0], live[0])]);
					}
					let t128: R<1> = R([vandq_u32(t83[0], live[0])]);
					if any(&t128) {
						res = R([vbslq_u32(t128[0], x6[0], res[0])]);
						live = R([vbicq_u32(live[0], t128[0])]);
					}
				}
			}
		}
		if any(&live) {
			let t129 = ix_on(live, t0);
			let t130 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t129, 40);
			let t131: R<1>;
			let t132 = bits(&live);
			if t132.count_ones() <= 2 {
				let t133 = core::mem::transmute::<R<2>, [u32; 32]>(t130);
				let t134 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
				let mut t135 = [0u32; 16];
				let mut t136 = t132;
				while t136 != 0 {
					let j = t136.trailing_zeros() as usize;
					t136 &= t136 - 1;
					let t137 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t133[16 + j] as u64) << 32 | t133[j] as u64) as usize as *const u8, t134[j], 2u32);
					t135[j] = t137;
				}
				t131 = core::mem::transmute::<[u32; 16], R<1>>(t135);
			} else {
				t131 = i5fc9e3d704c246fd(l, lid0, live, t130, x5, 2u32);
			}
			x13 = R([vbslq_u32(live[0], t131[0], x13[0])]);
			let t138 = ix_on(live, t0);
			let t139 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t138, 40);
			let t140: R<1>;
			let t141 = bits(&live);
			if t141.count_ones() <= 2 {
				let t142 = core::mem::transmute::<R<2>, [u32; 32]>(t139);
				let t143 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
				let mut t144 = [0u32; 16];
				let mut t145 = t141;
				while t145 != 0 {
					let j = t145.trailing_zeros() as usize;
					t145 &= t145 - 1;
					let t146 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t142[16 + j] as u64) << 32 | t142[j] as u64) as usize as *const u8, t143[j], 3u32);
					t144[j] = t146;
				}
				t140 = core::mem::transmute::<[u32; 16], R<1>>(t144);
			} else {
				t140 = i5fc9e3d704c246fd(l, lid0, live, t139, x5, 3u32);
			}
			x14 = t140;
			let t147 = ix_on(live, t0);
			let t148 = ld_u64(x0b as *const u8, t147, 40);
			let t149: R<1>;
			let t150 = bits(&live);
			if t150.count_ones() <= 2 {
				let t151 = core::mem::transmute::<R<2>, [u32; 32]>(t148);
				let t152 = core::mem::transmute::<R<1>, [u32; 16]>(x13);
				let mut t153 = [0u32; 16];
				let mut t154 = t150;
				while t154 != 0 {
					let j = t154.trailing_zeros() as usize;
					t154 &= t154 - 1;
					let t155 = iee458facd14e4bd0(l, lid0, splat(u32::MAX), ((t151[16 + j] as u64) << 32 | t151[j] as u64) as usize as *const u8, t152[j]);
					t153[j] = vgetq_lane_u32::<0>(t155[0]);
				}
				t149 = core::mem::transmute::<[u32; 16], R<1>>(t153);
			} else {
				t149 = i1076c85d08a18ff8(l, lid0, live, t148, x13);
			}
			x15 = t149;
			let t156 = ix_on(live, t0);
			let t157 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t156, 40);
			let t158: R<1>;
			let t159 = bits(&live);
			if t159.count_ones() <= 2 {
				let t160 = core::mem::transmute::<R<2>, [u32; 32]>(t157);
				let t161 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
				let mut t162 = [0u32; 16];
				let mut t163 = t159;
				while t163 != 0 {
					let j = t163.trailing_zeros() as usize;
					t163 &= t163 - 1;
					let t164 = ia7b8c25dc87fa410(l, lid0, splat(u32::MAX), ((t160[16 + j] as u64) << 32 | t160[j] as u64) as usize as *const u8, t161[j]);
					t162[j] = if t164 { u32::MAX } else { 0 };
				}
				t158 = core::mem::transmute::<[u32; 16], R<1>>(t162);
			} else {
				t158 = i9b718872bf565273(l, lid0, live, t157, x1);
			}
			let mut t165 = Z1;
			let t166: R<1> = R([vandq_u32(live[0], t158[0])]);
			let t167: R<1> = R([vbicq_u32(live[0], t158[0])]);
			{
				let t168 = splat((-1i32) as u32);
				t165 = R([vbslq_u32(t166[0], t168[0], t165[0])]);
			}
			{
				let t169 = splat(1i32 as u32);
				t165 = R([vbslq_u32(t167[0], t169[0], t165[0])]);
			}
			x16 = t165;
			let t170: R<1> = R([vceqq_u32(x14[0], t7[0])]);
			let t171: R<1> = R([vandq_u32(live[0], t170[0])]);
			if any(&t171) {
				let t172: R<1> = R([vceqq_u32(x13[0], t7[0])]);
				let t173: R<1> = R([vandq_u32(t171[0], t172[0])]);
				{
					res = R([vbslq_u32(t173[0], t6[0], res[0])]);
					live = R([vbicq_u32(live[0], t173[0])]);
				}
				let t174: R<1> = R([vandq_u32(t171[0], live[0])]);
				if any(&t174) {
					let t175 = ix_on(t174, t0);
					let t176 = ld_u64(x0b as *const u8, t175, 40);
					let t177 = i3eb5ce835ddec95b(l, lid0, t174, t176, x13);
					x18 = i5605a1ae00724536(l, lid0, t174, t177.as_ptr() as *const u8, 0u32);
					let mut t178 = t174;
					loop {
						let t179: R<1> = R([vcneq_u32(x18[0], t7[0])]);
						t178 = R([vandq_u32(t178[0], t179[0])]);
						if !any(&t178) { break; }
						let mut t180 = Z1;
						let t181 = ia1ae89e3e609e856(l, lid0, t178, x0b, x0i, x1, x5, x13, x18);
						let t182: R<1> = R([vmvnq_u32(t181[0])]);
						let t183: R<1> = R([vbicq_u32(t178[0], t182[0])]);
						let mut t184: R<1> = t182;
						if any(&t183) {
							let t185 = i6b731a603b38b8c6(l, lid0, t183, x0b, x0i, x1, x5, x18, -1i32);
							let t186: R<1> = R([vmvnq_u32(t185[0])]);
							t184 = R([vbslq_u32(t183[0], t186[0], t184[0])]);
						}
						let t187: R<1> = R([vandq_u32(t178[0], t184[0])]);
						if any(&t187) {
							t180 = R([vorrq_u32(t180[0], t187[0])]);
						}
						let t188: R<1> = R([vbicq_u32(vandq_u32(t178[0], live[0]), t180[0])]);
						if any(&t188) {
							let t189: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x16[0])))]);
							let t190: R<1>;
							let t191 = bits(&t188);
							if t191.count_ones() <= 2 {
								let t192 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
								let t193 = core::mem::transmute::<R<1>, [u32; 16]>(x18);
								let t194 = core::mem::transmute::<R<1>, [u32; 16]>(t189);
								let t195 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
								let t196 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
								let t197 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
								let mut t198 = [0u32; 16];
								let mut t199 = t191;
								while t199 != 0 {
									let j = t199.trailing_zeros() as usize;
									t199 &= t199 - 1;
									let t200 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(40)), t192[j], t193[j], t194[j] as i32, ((t195[16 + j] as u64) << 32 | t195[j] as u64) as usize as *const u8, t196[j], t197[j]);
									t198[j] = t200;
								}
								t190 = core::mem::transmute::<[u32; 16], R<1>>(t198);
							} else {
								t190 = i15bc982e42967c0e(l, lid0, t188, x0b, x0i, x1, x18, t189, x3, x4, x6);
							}
							x6 = R([vbslq_u32(t188[0], t190[0], x6[0])]);
							if x2 {
								res = R([vbslq_u32(t188[0], x6[0], res[0])]);
								live = R([vbicq_u32(live[0], t188[0])]);
							}
						}
						let t201: R<1> = R([vandq_u32(t178[0], live[0])]);
						let t202 = i5605a1ae00724536(l, lid0, t201, t177.as_ptr() as *const u8, 0u32);
						x18 = R([vbslq_u32(t201[0], t202[0], x18[0])]);
						t178 = R([vandq_u32(t178[0], live[0])]);
					}
					let t203: R<1> = R([vandq_u32(t174[0], live[0])]);
					if any(&t203) {
						res = R([vbslq_u32(t203[0], x6[0], res[0])]);
						live = R([vbicq_u32(live[0], t203[0])]);
					}
				}
			}
			if any(&live) {
				x19 = R([vbslq_u32(live[0], x15[0], x19[0])]);
				let t204 = ix_on(live, t0);
				let t205 = ld_u64(x0b as *const u8, t204, 40);
				let t206: R<1>;
				let t207 = bits(&live);
				if t207.count_ones() <= 2 {
					let t208 = core::mem::transmute::<R<2>, [u32; 32]>(t205);
					let t209 = core::mem::transmute::<R<1>, [u32; 16]>(x14);
					let mut t210 = [0u32; 16];
					let mut t211 = t207;
					while t211 != 0 {
						let j = t211.trailing_zeros() as usize;
						t211 &= t211 - 1;
						let t212 = iee458facd14e4bd0(l, lid0, splat(u32::MAX), ((t208[16 + j] as u64) << 32 | t208[j] as u64) as usize as *const u8, t209[j]);
						t210[j] = vgetq_lane_u32::<0>(t212[0]);
					}
					t206 = core::mem::transmute::<[u32; 16], R<1>>(t210);
				} else {
					t206 = i1076c85d08a18ff8(l, lid0, live, t205, x14);
				}
				x20 = R([vbslq_u32(live[0], t206[0], x20[0])]);
				let mut t213 = live;
				loop {
					let t214: R<1> = R([vcltq_u32(x19[0], x20[0])]);
					t213 = R([vandq_u32(t213[0], t214[0])]);
					if !any(&t213) { break; }
					let mut t215 = Z1;
					let t216 = ix_on(t213, t0);
					let t217 = ld_u64(x0b as *const u8, t216, 40);
					let t218 = i7bc7563cee853aa9(l, lid0, t213, t217, x14, x19);
					let t219: R<1> = R([vmvnq_u32(t218[0])]);
					let t220: R<1> = R([vbicq_u32(t213[0], t219[0])]);
					let mut t221: R<1> = t219;
					if any(&t220) {
						let t222 = ia1ae89e3e609e856(l, lid0, t220, x0b, x0i, x1, x5, x14, x19);
						let t223: R<1> = R([vmvnq_u32(t222[0])]);
						t221 = R([vbslq_u32(t220[0], t223[0], t221[0])]);
					}
					let t224: R<1> = R([vbicq_u32(t213[0], t221[0])]);
					let mut t225: R<1> = t221;
					if any(&t224) {
						let t226 = i6b731a603b38b8c6(l, lid0, t224, x0b, x0i, x1, x5, x19, 1i32);
						let t227: R<1> = R([vmvnq_u32(t226[0])]);
						t225 = R([vbslq_u32(t224[0], t227[0], t225[0])]);
					}
					let t228: R<1> = R([vandq_u32(t213[0], t225[0])]);
					if any(&t228) {
						t215 = R([vorrq_u32(t215[0], t228[0])]);
					}
					let t229: R<1> = R([vbicq_u32(vandq_u32(t213[0], live[0]), t215[0])]);
					if any(&t229) {
						let t230: R<1>;
						let t231 = bits(&t229);
						if t231.count_ones() <= 2 {
							let t232 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
							let t233 = core::mem::transmute::<R<1>, [u32; 16]>(x19);
							let t234 = core::mem::transmute::<R<1>, [u32; 16]>(x16);
							let t235 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
							let t236 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
							let t237 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
							let mut t238 = [0u32; 16];
							let mut t239 = t231;
							while t239 != 0 {
								let j = t239.trailing_zeros() as usize;
								t239 &= t239 - 1;
								let t240 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(40)), t232[j], t233[j], t234[j] as i32, ((t235[16 + j] as u64) << 32 | t235[j] as u64) as usize as *const u8, t236[j], t237[j]);
								t238[j] = t240;
							}
							t230 = core::mem::transmute::<[u32; 16], R<1>>(t238);
						} else {
							t230 = i15bc982e42967c0e(l, lid0, t229, x0b, x0i, x1, x19, x16, x3, x4, x6);
						}
						x6 = R([vbslq_u32(t229[0], t230[0], x6[0])]);
						if x2 {
							res = R([vbslq_u32(t229[0], x6[0], res[0])]);
							live = R([vbicq_u32(live[0], t229[0])]);
						}
					}
					let t241: R<1> = R([vandq_u32(t213[0], live[0])]);
					let t242 = x19;
					x19 = R([vsubq_u32(x19[0], t241[0])]);
					t213 = R([vandq_u32(t213[0], live[0])]);
				}
				if any(&live) {
					let t243: R<1> = R([vceqq_u32(x13[0], t7[0])]);
					let t244: R<1> = R([vandq_u32(live[0], t243[0])]);
					{
						res = R([vbslq_u32(t244[0], x6[0], res[0])]);
						live = R([vbicq_u32(live[0], t244[0])]);
					}
					if any(&live) {
						x21 = R([vbslq_u32(live[0], x14[0], x21[0])]);
						let mut t245 = live;
						loop {
							let t246: R<1> = R([vcneq_u32(x21[0], t7[0])]);
							let t247: R<1> = R([vcneq_u32(x21[0], x13[0])]);
							let t248: R<1> = R([vandq_u32(t246[0], t247[0])]);
							t245 = R([vandq_u32(t245[0], t248[0])]);
							if !any(&t245) { break; }
							let t249 = ix_on(t245, t0);
							let t250 = ld_u64(x0b as *const u8, t249, 40);
							let t251 = i134db8613b1ab0de(l, lid0, t245, t250, x21);
							let t252 = iota(0u32);
							let t253 = ix_on(t245, t252);
							let t254 = ld_u32((t251.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t253, 80);
							x21 = R([vbslq_u32(t245[0], t254[0], x21[0])]);
						}
						let t255: R<1> = R([vceqq_u32(x21[0], x13[0])]);
						let t256: R<1> = R([vandq_u32(live[0], t255[0])]);
						if any(&t256) {
							x21 = x14;
							let mut t257 = t256;
							loop {
								let t258: R<1> = R([vcneq_u32(x21[0], x13[0])]);
								t257 = R([vandq_u32(t257[0], t258[0])]);
								if !any(&t257) { break; }
								let mut t259 = Z1;
								let t260 = ix_on(t257, t0);
								let t261 = ld_u64(x0b as *const u8, t260, 40);
								let t262 = i134db8613b1ab0de(l, lid0, t257, t261, x21);
								x23 = 0u32;
								let t263: R<1>;
								let t264 = bits(&t257);
								if t264.count_ones() <= 2 {
									let mut t265 = [0u32; 16];
									let mut t266 = t264;
									while t266 != 0 {
										let j = t266.trailing_zeros() as usize;
										t266 &= t266 - 1;
										let t267: *const u8 = ((t262.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
										let t268 = ib1c631c7e82f2595(l, lid0, splat(u32::MAX), t267);
										t265[j] = t268;
									}
									t263 = core::mem::transmute::<[u32; 16], R<1>>(t265);
								} else {
									t263 = i042de1e4b481dca5(l, lid0, t257, t262.as_ptr() as *const u8, 0u32);
								}
								x24 = t263;
								let mut t269 = t257;
								loop {
									let t270 = splat(x23);
									let t271: R<1> = R([vcltq_u32(t270[0], x24[0])]);
									t269 = R([vandq_u32(t269[0], t271[0])]);
									if !any(&t269) { break; }
									let mut t272 = Z1;
									let t273 = ix_on(t269, t0);
									let t274 = ld_u64(x0b as *const u8, t273, 40);
									let t275 = splat(x23);
									x25 = i153c5dcbe3832841(l, lid0, t269, t274, t262.as_ptr() as *const u8, 0u32, t275);
									let t276: R<1> = R([vceqq_u32(x25[0], t7[0])]);
									let t277: R<1> = R([vcgeq_u32(x25[0], x15[0])]);
									let t278: R<1> = R([vorrq_u32(t276[0], t277[0])]);
									let t279: R<1> = R([vbicq_u32(t269[0], t278[0])]);
									let mut t280: R<1> = t278;
									if any(&t279) {
										let t281 = ix_on(t279, t0);
										let t282 = ld_u64(x0b as *const u8, t281, 40);
										let t283 = iota(0u32);
										let t284 = ix_on(t279, t283);
										let t285 = ld_u32((t262.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t284, 80);
										let t286 = i7bc7563cee853aa9(l, lid0, t279, t282, t285, x25);
										let t287: R<1> = R([vmvnq_u32(t286[0])]);
										t280 = R([vbslq_u32(t279[0], t287[0], t280[0])]);
									}
									let t288: R<1> = R([vbicq_u32(t269[0], t280[0])]);
									let mut t289: R<1> = t280;
									if any(&t288) {
										let t290 = ia1ae89e3e609e856(l, lid0, t288, x0b, x0i, x1, x5, x13, x25);
										let t291: R<1> = R([vmvnq_u32(t290[0])]);
										t289 = R([vbslq_u32(t288[0], t291[0], t289[0])]);
									}
									let t292: R<1> = R([vbicq_u32(t269[0], t289[0])]);
									let mut t293: R<1> = t289;
									if any(&t292) {
										let t294 = i6b731a603b38b8c6(l, lid0, t292, x0b, x0i, x1, x5, x25, -1i32);
										let t295: R<1> = R([vmvnq_u32(t294[0])]);
										t293 = R([vbslq_u32(t292[0], t295[0], t293[0])]);
									}
									let t296: R<1> = R([vandq_u32(t269[0], t293[0])]);
									if any(&t296) {
										t272 = R([vorrq_u32(t272[0], t296[0])]);
									}
									let t297: R<1> = R([vbicq_u32(vandq_u32(t269[0], live[0]), t272[0])]);
									if any(&t297) {
										let t298: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x16[0])))]);
										let t299: R<1>;
										let t300 = bits(&t297);
										if t300.count_ones() <= 2 {
											let t301 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
											let t302 = core::mem::transmute::<R<1>, [u32; 16]>(x25);
											let t303 = core::mem::transmute::<R<1>, [u32; 16]>(t298);
											let t304 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
											let t305 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
											let t306 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
											let mut t307 = [0u32; 16];
											let mut t308 = t300;
											while t308 != 0 {
												let j = t308.trailing_zeros() as usize;
												t308 &= t308 - 1;
												let t309 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(40)), t301[j], t302[j], t303[j] as i32, ((t304[16 + j] as u64) << 32 | t304[j] as u64) as usize as *const u8, t305[j], t306[j]);
												t307[j] = t309;
											}
											t299 = core::mem::transmute::<[u32; 16], R<1>>(t307);
										} else {
											t299 = i15bc982e42967c0e(l, lid0, t297, x0b, x0i, x1, x25, t298, x3, x4, x6);
										}
										x6 = R([vbslq_u32(t297[0], t299[0], x6[0])]);
										if x2 {
											res = R([vbslq_u32(t297[0], x6[0], res[0])]);
											live = R([vbicq_u32(live[0], t297[0])]);
										}
									}
									let t310: R<1> = R([vandq_u32(t269[0], live[0])]);
									let t311 = x23;
									x23 = x23.wrapping_add(1u32);
									t269 = R([vandq_u32(t269[0], live[0])]);
								}
								let t312: R<1> = R([vbicq_u32(vandq_u32(t257[0], live[0]), t259[0])]);
								if any(&t312) {
									let t313 = iota(0u32);
									let t314 = ix_on(t312, t313);
									let t315 = ld_u32((t262.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t314, 80);
									x21 = R([vbslq_u32(t312[0], t315[0], x21[0])]);
								}
								let t316: R<1> = R([vandq_u32(t257[0], live[0])]);
								t257 = R([vandq_u32(t257[0], live[0])]);
							}
							let t317: R<1> = R([vandq_u32(t256[0], live[0])]);
							if any(&t317) {
								res = R([vbslq_u32(t317[0], x6[0], res[0])]);
								live = R([vbicq_u32(live[0], t317[0])]);
							}
						}
						if any(&live) {
							x26 = 0u32;
							let mut t318 = live;
							loop {
								let t319 = splat(x26);
								let t320: R<1> = R([vcltq_u32(t319[0], x15[0])]);
								t318 = R([vandq_u32(t318[0], t320[0])]);
								if !any(&t318) { break; }
								let mut t321 = Z1;
								let t322 = ix_on(t318, t0);
								let t323 = ld_u64(x0b as *const u8, t322, 40);
								let t324 = splat(x26);
								let t325 = i7bc7563cee853aa9(l, lid0, t318, t323, x13, t324);
								let t326: R<1> = R([vmvnq_u32(t325[0])]);
								let t327: R<1> = R([vbicq_u32(t318[0], t326[0])]);
								let mut t328: R<1> = t326;
								if any(&t327) {
									let t329 = ix_on(t327, t0);
									let t330 = ld_u64(x0b as *const u8, t329, 40);
									let t331 = splat(x26);
									let t332 = i7bc7563cee853aa9(l, lid0, t327, t330, x14, t331);
									t328 = R([vbslq_u32(t327[0], t332[0], t328[0])]);
								}
								let t333: R<1> = R([vbicq_u32(t318[0], t328[0])]);
								let mut t334: R<1> = t328;
								if any(&t333) {
									let t335 = splat(x26);
									let t336 = ia1ae89e3e609e856(l, lid0, t333, x0b, x0i, x1, x5, x13, t335);
									let t337: R<1> = R([vmvnq_u32(t336[0])]);
									t334 = R([vbslq_u32(t333[0], t337[0], t334[0])]);
								}
								let t338: R<1> = R([vbicq_u32(t318[0], t334[0])]);
								let mut t339: R<1> = t334;
								if any(&t338) {
									let t340 = splat(x26);
									let t341 = i6b731a603b38b8c6(l, lid0, t338, x0b, x0i, x1, x5, t340, -1i32);
									let t342: R<1> = R([vmvnq_u32(t341[0])]);
									t339 = R([vbslq_u32(t338[0], t342[0], t339[0])]);
								}
								let t343: R<1> = R([vandq_u32(t318[0], t339[0])]);
								if any(&t343) {
									t321 = R([vorrq_u32(t321[0], t343[0])]);
								}
								let t344: R<1> = R([vbicq_u32(vandq_u32(t318[0], live[0]), t321[0])]);
								if any(&t344) {
									let t345: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x16[0])))]);
									let t346: R<1>;
									let t347 = bits(&t344);
									if t347.count_ones() <= 2 {
										let t348 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
										let t349 = core::mem::transmute::<R<1>, [u32; 16]>(t345);
										let t350 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
										let t351 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
										let t352 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
										let mut t353 = [0u32; 16];
										let mut t354 = t347;
										while t354 != 0 {
											let j = t354.trailing_zeros() as usize;
											t354 &= t354 - 1;
											let t355 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(40)), t348[j], x26, t349[j] as i32, ((t350[16 + j] as u64) << 32 | t350[j] as u64) as usize as *const u8, t351[j], t352[j]);
											t353[j] = t355;
										}
										t346 = core::mem::transmute::<[u32; 16], R<1>>(t353);
									} else {
										let t356 = splat(x26);
										t346 = i15bc982e42967c0e(l, lid0, t344, x0b, x0i, x1, t356, t345, x3, x4, x6);
									}
									x6 = R([vbslq_u32(t344[0], t346[0], x6[0])]);
									if x2 {
										res = R([vbslq_u32(t344[0], x6[0], res[0])]);
										live = R([vbicq_u32(live[0], t344[0])]);
									}
								}
								let t357: R<1> = R([vandq_u32(t318[0], live[0])]);
								let t358 = x26;
								x26 = x26.wrapping_add(1u32);
								t318 = R([vandq_u32(t318[0], live[0])]);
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
	res
}

/// `enc_field_bits`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if92f26b78b5905cb(l: &Launch, lid0: u32, k: R<1>, x0: u64, x1: u32, x2: u64, x3: u32) -> u64 {
	let mut x4: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	x4 = (x3 as u64).wrapping_mul(64u64);
	let mut t0: bool = x0 >= x4.wrapping_add(64u64);
	if !t0 {
		t0 = x0.wrapping_add(x1 as u64) <= x4;
	}
	if t0 {
		res = 0u64;
		return res;
	}
	let t1: u64;
	if ((x0) >= (x4)) {
		t1 = x2.wrapping_shl(((x0.wrapping_sub(x4) as u32) as u64) as u32);
	} else {
		t1 = x2.wrapping_shr(((x4.wrapping_sub(x0) as u32) as u64) as u32);
	}
	res = t1;
	return res;
}

/// `chains_place_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if944f931467b4c2a(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
	let [mut x13, mut x14, mut x15, mut x18] = [Z1; 4];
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
		let t11 = ib596f4aa5a019139(l, lid0, live, arg0, arg2);
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(16u32).wrapping_add(1200u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(16u32))]);
		let t12 = ix_on(live, x13);
		x14 = ld_u32(x12 as *const u8, t12, 1);
		let t13 = splat(4u32);
		let t14: R<1> = R([vaddq_u32(x13[0], t13[0])]);
		let t15 = ix_on(live, t14);
		x15 = ld_u32(x12 as *const u8, t15, 1);
		x16 = (x12.wrapping_add(488usize) as *const u32).read_unaligned();
		x17 = 0u32;
		let mut t16 = live;
		loop {
			let t17 = splat(x17);
			let t18: R<1> = R([vcltq_u32(t17[0], x15[0])]);
			t16 = R([vandq_u32(t16[0], t18[0])]);
			if !any(&t16) { break; }
			let t19 = splat(x17);
			let t20: R<1> = R([vaddq_u32(x14[0], t19[0])]);
			let t21: R<1> = R([vmulq_u32(t13[0], t20[0])]);
			let t22 = splat(x16);
			let t23: R<1> = R([vaddq_u32(t22[0], t21[0])]);
			let t24 = ix_on(t16, t23);
			let t25 = ld_u32(x12 as *const u8, t24, 1);
			x18 = i77aa13235cfddfe6(l, lid0, t16, t11.as_ptr(), x12, x10, x17, t25);
			let t26 = Z1;
			let t27: R<1> = R([vcneq_u32(x18[0], t26[0])]);
			let t28: R<1> = R([vandq_u32(t16[0], t27[0])]);
			if any(&t28) {
				let t29 = splat(12u32);
				let t30: R<1> = R([vaddq_u32(x13[0], t29[0])]);
				let t31 = words1(t30);
				stj_u32(t28, x18, |j| (x12 as *mut u8).add(t31[j] as usize * 1));
				live = R([vbicq_u32(live[0], t28[0])]);
			}
			let t32: R<1> = R([vandq_u32(t16[0], live[0])]);
			let t33 = x17;
			x17 = x17.wrapping_add(1u32);
			t16 = R([vandq_u32(t16[0], live[0])]);
		}
	}
}

/// `wave_head_count_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if97b19c99a907041(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i6c8e98bfafafbb28(l, lid0, live, t0);
	return res;
}

/// `named_blocks_named_blocks_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if984483fd4c3f8d9(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `rr_first`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if9959241832f8d67(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	res = i83c2795d7adc6a05(l, lid0, live, (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(32usize), x1);
	return res;
}

/// `phase_ixoffs`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if9b9070f606326e6(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: R<1>, x4: u32) {
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11] = [Z1; 7];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x2b.wrapping_add(228u64 as usize) as *const u8, t1, 304);
	let t3 = splat(1u32);
	let t4: R<1> = R([vaddq_u32(t2[0], t3[0])]);
	let t5 = iota(x4);
	let mut t6x = [0u32; 16];
	let mut t6y = [0u32; 16];
	for r in 0..1 { vst1q_u32(t6x.as_mut_ptr().add(16 * r), t5[r]); vst1q_u32(t6y.as_mut_ptr().add(16 * r), t4[r]); }
	for j in 0..16 { t6x[j] = (t6x[j] as u32).checked_div(t6y[j] as u32).unwrap_or(0) as u32; }
	x5 = R([vld1q_u32(t6x.as_ptr().add(0))]);
	let t7 = ix_on(live, t0);
	let t8 = ld_u32(x2b.wrapping_add(228u64 as usize) as *const u8, t7, 304);
	let t9: R<1> = R([vaddq_u32(t8[0], t3[0])]);
	let mut t10x = [0u32; 16];
	let mut t10y = [0u32; 16];
	for r in 0..1 { vst1q_u32(t10x.as_mut_ptr().add(16 * r), t5[r]); vst1q_u32(t10y.as_mut_ptr().add(16 * r), t9[r]); }
	for j in 0..16 { t10x[j] = (t10x[j] as u32).checked_rem(t10y[j] as u32).unwrap_or(0) as u32; }
	x6 = R([vld1q_u32(t10x.as_ptr().add(0))]);
	x7 = i65975e1788e362ae(l, lid0, live, x0, x2b, x2i, x5);
	let t11 = i3723ed3da87e0b22(l, lid0, live, x0, x2b, x2i, x5);
	let t12: R<1> = R([vandq_u32(live[0], t11[0])]);
	{
		live = R([vbicq_u32(live[0], t12[0])]);
	}
	if any(&live) {
		x8 = Z1;
		let t13 = ix_on(live, t0);
		x9 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t13, 304);
		let mut t14 = live;
		loop {
			let t15 = bits(&t14);
			if t15.count_ones() <= 2 {
				let mut t16 = t15;
				while t16 != 0 {
					let j = t16.trailing_zeros() as usize;
					t16 &= t16 - 1;
					let t17 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
					let mut x3_j: u32 = t17[j];
					let t18 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
					let mut x5_j: u32 = t18[j];
					let t19 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
					let mut x6_j: u32 = t19[j];
					let t20 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
					let mut x8_j: u32 = t20[j];
					let t21 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
					let mut x9_j: u32 = t21[j];
					let t22 = core::mem::transmute::<R<1>, [u32; 16]>(x10);
					let mut x10_j: u32 = t22[j];
					let t23 = core::mem::transmute::<R<1>, [u32; 16]>(x11);
					let mut x11_j: u32 = t23[j];
					loop {
						if !(x8_j < x9_j) { break; }
						x10_j = x8_j.wrapping_add(x9_j).checked_div(2u32).unwrap_or(0);
						x11_j = ((((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(104)) as usize as u64) as *const *const u8).read_unaligned().wrapping_add((x3_j.wrapping_add(4u32.wrapping_mul(x5_j.wrapping_mul(((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(304)) as usize as u64) as u64).wrapping_add(220u64) as *const u32).read_unaligned()).wrapping_add(x10_j))) as u64) as usize) as *const u32).read_unaligned();
						if (((((((((((x1b as *const u8).wrapping_add((((x1i).wrapping_add(j as u32)) as usize).wrapping_mul(104))) as usize as u64) as *const *const u8).read_unaligned().wrapping_add(((((((((((x1b as *const u8).wrapping_add((((x1i).wrapping_add(j as u32)) as usize).wrapping_mul(104))) as usize as u64)) as u64)).wrapping_add(20u64) as *const u32).read_unaligned()).wrapping_add((8u32).wrapping_mul(x11_j))) as u64) as usize) as *const u64).read_unaligned()) as u32)) & (((((((((x2b as *const u8).wrapping_add((((x2i).wrapping_add(j as u32)) as usize).wrapping_mul(304))) as usize as u64)) as u64)).wrapping_add(228u64) as *const u32).read_unaligned()).wrapping_sub(1u32)))) < (x6_j)) {
							x8_j = x10_j.wrapping_add(1u32);
						} else {
							x9_j = x10_j;
						}
					}
					let mut t24 = words1(x8);
					t24[j] = x8_j as u32;
					x8 = regs1(t24);
					let mut t25 = words1(x9);
					t25[j] = x9_j as u32;
					x9 = regs1(t25);
					let mut t26 = words1(x10);
					t26[j] = x10_j as u32;
					x10 = regs1(t26);
					let mut t27 = words1(x11);
					t27[j] = x11_j as u32;
					x11 = regs1(t27);
				}
				break;
			}
			let t28: R<1> = R([vcltq_u32(x8[0], x9[0])]);
			t14 = R([vandq_u32(t14[0], t28[0])]);
			if !any(&t14) { break; }
			let t29: R<1> = R([vaddq_u32(x8[0], x9[0])]);
			x10 = R([vshlq_u32(t29[0], vdupq_n_s32(-1))]);
			let t30 = iota(x1i);
			let t31 = ix_on(t14, t30);
			let t32 = ld_u64(x1b as *const u8, t31, 104);
			let t33 = ix_on(t14, t0);
			let t34 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t33, 304);
			let t35: R<1> = R([vmulq_u32(x5[0], t34[0])]);
			let t36: R<1> = R([vaddq_u32(t35[0], x10[0])]);
			let t37 = splat(4u32);
			let t38: R<1> = R([vmulq_u32(t37[0], t36[0])]);
			let t39: R<1> = R([vaddq_u32(x3[0], t38[0])]);
			let t40: R<1> = R([t39[0]]);
			let t41 = t32 + cat_w(t40, Z1);
			x11 = lda_u32(t41, t14);
			let t42 = ix_on(t14, t30);
			let t43 = ld_u64(x1b as *const u8, t42, 104);
			let t44 = ix_on(t14, t30);
			let t45 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t44, 104);
			let t46 = splat(8u32);
			let t47: R<1> = R([vmulq_u32(t46[0], x11[0])]);
			let t48: R<1> = R([vaddq_u32(t45[0], t47[0])]);
			let t49: R<1> = R([t48[0]]);
			let t50 = t43 + cat_w(t49, Z1);
			let t51 = lda_u64(t50, t14);
			let t52: R<1> = R([t51[0]]);
			let t53 = ix_on(t14, t0);
			let t54 = ld_u32(x2b.wrapping_add(228u64 as usize) as *const u8, t53, 304);
			let t55: R<1> = R([vsubq_u32(t54[0], t3[0])]);
			let t56: R<1> = R([vandq_u32(t52[0], t55[0])]);
			let t57: R<1> = R([vcltq_u32(t56[0], x6[0])]);
			let t58: R<1> = R([vandq_u32(t14[0], t57[0])]);
			{
				let t59: R<1> = R([vaddq_u32(x10[0], t3[0])]);
				x8 = R([vbslq_u32(t58[0], t59[0], x8[0])]);
			}
			let t60: R<1> = R([vbicq_u32(t14[0], t57[0])]);
			{
				x9 = R([vbslq_u32(t60[0], x10[0], x9[0])]);
			}
		}
		let t61 = splat(32u32);
		let t62: R<1> = R([vaddq_u32(x7[0], t61[0])]);
		let t63 = splat64(x0 as usize as u64);
		let t64 = i9b1c3f4b861184ea(l, lid0, live, t63, t62, 4u32);
		let t65 = splat(4u32);
		let t66: R<1> = R([vmulq_u32(t65[0], x6[0])]);
		let t67: R<1> = R([vaddq_u32(t64[0], t66[0])]);
		let t68 = words1(t67);
		stj_u32(live, x8, |j| (x0 as *mut u8).add(t68[j] as usize * 1));
	}
}

/// `refused`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if9cb0dc09e4ef856(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> bool {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	res = (a0.wrapping_add(8usize) as *const u32).read_unaligned() != 0u32;
	return res;
}

/// `src_item`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifa0d24b2f422e795(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, mut x1: R<1>, x2: &mut R<1>, x3: &mut R<1>) -> [[u8; 80]; 16] {
	let mut x4 = [[0u8; 80]; 16];
	let mut x5: u32 = 0;
	let [mut x6, mut x7] = [Z1; 2];
	let mut live = k;
	let mut res: [[u8; 80]; 16] = [[0u8; 80]; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 40);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(24u64 as usize) as *const u8, t3, 40);
	let t5 = i134db8613b1ab0de(l, lid0, live, t2, t4);
	let t6 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t6[j] != 0 { core::ptr::copy(((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 80); } }
	x5 = 0u32;
	let mut t7 = live;
	loop {
		let t8 = splat(if true { u32::MAX } else { 0 });
		t7 = R([vandq_u32(t7[0], t8[0])]);
		if !any(&t7) { break; }
		let t9 = iota(0u32);
		let t10 = ix_on(t7, t9);
		let t11 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t10, 80);
		let t12 = ix_on(t7, t9);
		let t13 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t12, 80);
		x6 = R([vsubq_u32(t11[0], t13[0])]);
		let t14: R<1>;
		let t15 = bits(&t7);
		if t15.count_ones() <= 2 {
			let mut t16 = [0u32; 16];
			let mut t17 = t15;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
				let t19 = iee711960cdf35c4e(l, lid0, splat(u32::MAX), t18);
				t16[j] = t19;
			}
			t14 = core::mem::transmute::<[u32; 16], R<1>>(t16);
		} else {
			t14 = i80798cef8da89bec(l, lid0, t7, x4.as_mut_ptr() as *const u8, 0u32);
		}
		x7 = t14;
		let t20: R<1> = R([vaddq_u32(x6[0], x7[0])]);
		let t21: R<1> = R([vcltq_u32(x1[0], t20[0])]);
		let t22 = ix_on(t7, t0);
		let t23 = ld_u32(x0b.wrapping_add(28u64 as usize) as *const u8, t22, 40);
		let t24 = splat(x5.wrapping_add(1u32));
		let t25: R<1> = R([vceqq_u32(t24[0], t23[0])]);
		let t26: R<1> = R([vorrq_u32(t21[0], t25[0])]);
		let t27: R<1> = R([vandq_u32(t7[0], t26[0])]);
		if any(&t27) {
			let t28: R<1> = R([vcgeq_u32(x1[0], x6[0])]);
			(*x3) = R([vbslq_u32(t27[0], t28[0], (*x3)[0])]);
			let mut t29 = Z1;
			let t30: R<1> = R([vandq_u32(t27[0], (*x3)[0])]);
			let t31: R<1> = R([vbicq_u32(t27[0], (*x3)[0])]);
			if any(&t30) {
				let t32 = ix_on(t30, t9);
				let t33 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t32, 80);
				let t34 = ix_on(t30, t9);
				let t35 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t34, 80);
				let t36: R<1>;
				let t37 = bits(&t30);
				if t37.count_ones() <= 2 {
					let t38 = core::mem::transmute::<R<2>, [u32; 32]>(t35);
					let mut t39 = [0u32; 16];
					let mut t40 = t37;
					while t40 != 0 {
						let j = t40.trailing_zeros() as usize;
						t40 &= t40 - 1;
						let t41 = ie713fe6cb41d6eb5(l, lid0, splat(u32::MAX), ((t38[16 + j] as u64) << 32 | t38[j] as u64) as usize as *const u8);
						t39[j] = t41;
					}
					t36 = core::mem::transmute::<[u32; 16], R<1>>(t39);
				} else {
					t36 = i802454d4e888592b(l, lid0, t30, t35);
				}
				let t42: R<1> = R([vaddq_u32(t36[0], x1[0])]);
				let t43: R<1> = R([vsubq_u32(t42[0], x6[0])]);
				let t44: R<2>;
				let t45 = bits(&t30);
				if t45.count_ones() <= 2 {
					let t46 = core::mem::transmute::<R<2>, [u32; 32]>(t33);
					let t47 = core::mem::transmute::<R<1>, [u32; 16]>(t43);
					let mut t48 = [0u32; 32];
					let mut t49 = t45;
					while t49 != 0 {
						let j = t49.trailing_zeros() as usize;
						t49 &= t49 - 1;
						let t50 = i5b1c99225d1588e5(l, lid0, splat(u32::MAX), ((t46[16 + j] as u64) << 32 | t46[j] as u64) as usize as *const u8, t47[j], 1u32);
						t48[j] = vgetq_lane_u32::<0>(t50[0]);
						t48[16 + j] = vgetq_lane_u32::<0>(t50[1]);
					}
					t44 = core::mem::transmute::<[u32; 32], R<2>>(t48);
				} else {
					let t51 = splat(1u32);
					t44 = ifcc406ae282bdf4e(l, lid0, t30, t33, t43, t51);
				}
				let t52: R<1> = R([t44[0]]);
				t29 = R([vbslq_u32(t30[0], t52[0], t29[0])]);
			}
			if any(&t31) {
				let t53 = ix_on(t31, t9);
				let t54 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t53, 80);
				let t55: R<1> = R([vaddq_u32(t54[0], x1[0])]);
				t29 = R([vbslq_u32(t31[0], t55[0], t29[0])]);
			}
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t27[0], t29[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
			let t56 = core::mem::transmute::<R<1>, [u32; 16]>(t27);
			for j in 0..16 { if t56[j] != 0 { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
			live = R([vbicq_u32(live[0], t27[0])]);
		}
		let t57: R<1> = R([vandq_u32(t7[0], live[0])]);
		if any(&t57) {
			let t58: R<1> = R([vaddq_u32(x6[0], x7[0])]);
			x1 = R([vsubq_u32(x1[0], t58[0])]);
			let t59 = ix_on(t57, t0);
			let t60 = ld_u64(x0b as *const u8, t59, 40);
			let t61 = ix_on(t57, t9);
			let t62 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t61, 80);
			let t63 = i134db8613b1ab0de(l, lid0, t57, t60, t62);
			let t64 = core::mem::transmute::<R<1>, [u32; 16]>(t57);
			for j in 0..16 { if t64[j] != 0 { core::ptr::copy(((t63.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 80); } }
		}
		let t65: R<1> = R([vandq_u32(t7[0], live[0])]);
		let t66 = x5;
		x5 = x5.wrapping_add(1u32);
		t7 = R([vandq_u32(t7[0], live[0])]);
	}
	res
}

/// `merge_passes_again_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifa3b6735141053ba(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
						let t23 = i4464444c16b1aa87(l, lid0, arg0, t19, t20, x3, t21, t22);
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
								let t41 = i6a433352db224481(l, lid0, splat(u32::MAX), arg0, t37, t38, x3, t39, t40);
								t35[j] = t41;
							}
							t33 = core::mem::transmute::<[u32; 16], R<1>>(t35);
						} else {
							let t42: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t43: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t44: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t45: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t46 = i6a433352db224481(l, lid0, t31, arg0, t42, t43, x3, t44, t45);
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

/// `change_rows_header_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifa758b5c08dc570e(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `i128_line`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifab0b3874f00805b(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: R<2>) -> [[u8; 16]; 16] {
	let [mut x2, mut x3, mut x4_0, mut x4_8] = [Z2; 4];
	let mut live = k;
	let mut res: [[u8; 16]; 16] = [[0u8; 16]; 16];
	if !any(&live) { return res; }
	let t0: R<1> = R([x0[0]]);
	x2 = cat_w(t0, Z1) * x1;
	let t1 = cat_w(lo(x0), Z1);
	let t2 = i3944897c5860e7e7(l, lid0, live, t1, x1);
	let t3 = lt64s(x1, splat64(0i64 as u64));
	let mut t4 = Z2;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	{
		let t7 = cat_w(lo(x0), Z1);
		t4 = R(core::array::from_fn(|r| vbslq_u32(t5[0], t7[r], t4[r])));
	}
	{
		let t8 = splat64(0u64);
		t4 = R(core::array::from_fn(|r| vbslq_u32(t6[0], t8[r], t4[r])));
	}
	x3 = t2 - t4;
	let t9 = shr64(x2, 16u64 as u32);
	let t10 = shl64(x3, 48u64 as u32);
	x4_0 = t9 | t10;
	x4_8 = sar64(x3, 16i64 as u32);
	let mut t11 = [[0u8; 16]; 16];
	let t12 = core::mem::transmute::<R<2>, [u32; 32]>(x4_0);
	let t13 = core::mem::transmute::<R<2>, [u32; 32]>(x4_8);
	for j in 0..16 { (t11[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t12[16 + j] as u64) << 32 | t12[j] as u64); (t11[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t13[16 + j] as u64) << 32 | t13[j] as u64) as i64); }
	for j in 0..16 { { res[j] = (((t11.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `src_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifaba7d5af93e6f82(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<2> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z1; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 112);
	let t3 = ne64(t2, splat64(0u64));
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t5, 112);
		let t7: R<2>;
		let t8 = bits(&t4);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<2>, [u32; 32]>(t6);
			let t10 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let t11 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t12 = [0u32; 32];
			let mut t13 = t8;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t9[16 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j], t11[j]);
				let t15: u64 = t14 as u64;
				t12[j] = t15 as u32;
				t12[16 + j] = (t15 >> 32) as u32;
			}
			t7 = core::mem::transmute::<[u32; 32], R<2>>(t12);
		} else {
			t7 = ida10d64194e4ab8c(l, lid0, t4, t6, x1, x2);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(t4[0], t7[r], res[r])));
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t16 = i27e78b1a7127ecbf(l, lid0, live, x0b, x0i, x1, &mut x3, &mut x4);
		let mut t17 = Z2;
		let t18: R<1> = R([vandq_u32(live[0], x4[0])]);
		let t19: R<1> = R([vbicq_u32(live[0], x4[0])]);
		if any(&t18) {
			let t20 = ix_on(t18, t0);
			let t21 = ld_u64(x0b as *const u8, t20, 112);
			let t22 = ix_on(t18, t0);
			let t23 = ld_u32(x0b.wrapping_add(24u64 as usize) as *const u8, t22, 112);
			let t24 = i82db13a05fa554d4(l, lid0, t18, t21, t23, x3, x2);
			t17 = R(core::array::from_fn(|r| vbslq_u32(t18[0], t24[r], t17[r])));
		}
		if any(&t19) {
			let t25 = i81ec57fa4bfb0930(l, lid0, t19, t16.as_ptr() as *const u8, 0u32, x3, x2);
			t17 = R(core::array::from_fn(|r| vbslq_u32(t19[0], t25[r], t17[r])));
		}
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t17[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `atom_is`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifabaa51b158064ca(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: *const u8) -> R<1> {
    let a0: u32 = (x2.wrapping_add(8usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x6, mut x7, mut x8] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = if4f8b1f886891105(l, lid0, live, x0, 88u32, 1u32);
	let t0: u32;
	if ((x1) == (0u32)) {
		t0 = 0u32;
	} else {
		t0 = i8eaea66ddcbc26ce(l, lid0, live, x0, x1.wrapping_sub(1u32));
	}
	x4 = t0;
	x5 = i8eaea66ddcbc26ce(l, lid0, live, x0, x1);
	x6 = splat(a0);
	let mut t1 = live;
	loop {
		let t2 = ibe52f8ac600b8d44(l, lid0, t1, x2, &mut x6, &mut x7);
		x8 = R([vbslq_u32(t1[0], t2[0], x8[0])]);
		let t3 = Z1;
		let t4: R<1> = R([vcneq_u32(t2[0], t3[0])]);
		let t5 = splat(4294967295u32);
		let t6: R<1> = R([vcneq_u32(x8[0], t5[0])]);
		let t7: R<1> = R([vandq_u32(t4[0], t6[0])]);
		t1 = R([vandq_u32(t1[0], t7[0])]);
		if !any(&t1) { break; }
		x9 = 0u32;
		let mut t8 = t1;
		loop {
			let t9 = splat(x9);
			let t10: R<1> = R([vcltq_u32(t9[0], x8[0])]);
			t8 = R([vandq_u32(t8[0], t10[0])]);
			if !any(&t8) { break; }
			let mut t11 = splat(if x4 >= x5 { u32::MAX } else { 0 });
			if !(((x4) >= (x5))) {
				let t12: R<1> = R([vshlq_u32(x7[0], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x9) & 31) as i32)))]);
				let t13 = splat(255u32);
				let t14: R<1> = R([vandq_u32(t12[0], t13[0])]);
				let t15 = splat((a1.wrapping_add((x3.wrapping_add(x4) as u64) as usize) as *const u8).read_unaligned() as u32);
				t11 = R([vcneq_u32(t15[0], t14[0])]);
			}
			let t16: R<1> = R([vandq_u32(t11[0], t8[0])]);
			if any(&t16) {
				let t17 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t8[0], t17[0], res[0])]);
				live = R([vbicq_u32(live[0], t8[0])]);
			}
			let t18: R<1> = R([vandq_u32(t8[0], live[0])]);
			let t19 = x9;
			x9 = x9.wrapping_add(1u32);
			let t20 = x4;
			x4 = x4.wrapping_add(1u32);
			t8 = R([vandq_u32(t8[0], live[0])]);
		}
		t1 = R([vandq_u32(t1[0], live[0])]);
	}
	if any(&live) {
		let t21 = Z1;
		let t22: R<1> = R([vceqq_u32(x8[0], t21[0])]);
		let t23 = splat(if x4 == x5 { u32::MAX } else { 0 });
		let t24: R<1> = R([vandq_u32(t22[0], t23[0])]);
		res = R([vbslq_u32(live[0], t24[0], res[0])]);
		return res;
	}
	res
}

/// `k0_places`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifaeaa7447b81b56f(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 400u32.wrapping_add(4u32.wrapping_mul(x0.wrapping_add(1u32)));
	return res;
}

/// `sw_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifaf1a6fbb6f826b8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<1>) -> [[u8; 104]; 16] {
	let mut x3 = [[0u8; 104]; 16];
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x4_0, mut x4_8, mut x4_12] = [Z1; 8];
	let mut live = k;
	let mut res: [[u8; 104]; 16] = [[0u8; 104]; 16];
	if !any(&live) { return res; }
	let t0 = splat64(x0 as usize as u64);
	let t1 = iota(0u32);
	let t2 = words1(t1);
	stj_u64(live, t0, |j| ((x3.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 104));
	let t3 = i62c20ef25663bf5f(l, lid0, live, x1b, x1i);
	let t4 = ix_on(live, t1);
	x4_0 = ld_u32((t3.as_ptr() as *const u8) as *const u8, t4, 216);
	let t5 = ix_on(live, t1);
	x4_8 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(8) as *const u8, t5, 216);
	let t6 = ix_on(live, t1);
	x4_12 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(12) as *const u8, t6, 216);
	let t7 = iota(x1i);
	let t8 = ix_on(live, t7);
	x5 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t8, 40);
	let t9: R<1> = R([vaddq_u32(x4_0[0], x4_8[0])]);
	x6 = R([vmulq_u32(t9[0], x2[0])]);
	let t10 = i90a502af94061c4f(l, lid0, live, 320u32);
	x7 = splat(t10.wrapping_add(4194304u32));
	let t11 = splat(64u32);
	let t12: R<1> = R([vaddq_u32(x5[0], t11[0])]);
	let t13 = splat(1u32);
	let t14: R<1> = R([vsubq_u32(t12[0], t13[0])]);
	x8 = R([vshlq_u32(t14[0], vdupq_n_s32(-6))]);
	let t15 = words1(t1);
	stj_u32(live, x7, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t15[j] as usize * 104));
	let t16 = splat(8u32);
	let t17: R<1> = R([vmulq_u32(t16[0], x5[0])]);
	let t18: R<1> = R([vaddq_u32(x7[0], t17[0])]);
	x7 = icf62698554079511(l, lid0, live, t18);
	let t19 = words1(t1);
	stj_u32(live, x7, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(12u64 as usize) as *mut u8).add(t19[j] as usize * 104));
	let t20: R<1> = R([vaddq_u32(x8[0], t13[0])]);
	let t21: R<1> = R([vmulq_u32(t16[0], t20[0])]);
	let t22: R<1> = R([vaddq_u32(x7[0], t21[0])]);
	x7 = icf62698554079511(l, lid0, live, t22);
	let t23 = words1(t1);
	stj_u32(live, x7, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t23[j] as usize * 104));
	let t24 = i395bdb0745a0efda(l, lid0, live, x5);
	let t25 = splat(16u32);
	let t26: R<1> = R([vmulq_u32(t25[0], t24[0])]);
	let t27: R<1> = R([vaddq_u32(x7[0], t26[0])]);
	x7 = icf62698554079511(l, lid0, live, t27);
	let t28 = words1(t1);
	stj_u32(live, x7, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(20u64 as usize) as *mut u8).add(t28[j] as usize * 104));
	let t29: R<1> = R([vmulq_u32(t16[0], x6[0])]);
	let t30: R<1> = R([vaddq_u32(x7[0], t29[0])]);
	x7 = icf62698554079511(l, lid0, live, t30);
	let t31 = words1(t1);
	stj_u32(live, x7, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t31[j] as usize * 104));
	let t32 = splat(4u32);
	let t33: R<1> = R([vmulq_u32(t32[0], x6[0])]);
	let t34: R<1> = R([vaddq_u32(x7[0], t33[0])]);
	x7 = icf62698554079511(l, lid0, live, t34);
	let t35 = words1(t1);
	stj_u32(live, x7, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(28u64 as usize) as *mut u8).add(t35[j] as usize * 104));
	let t36: R<1> = R([vmulq_u32(t32[0], x6[0])]);
	let t37: R<1> = R([vaddq_u32(x7[0], t36[0])]);
	x7 = icf62698554079511(l, lid0, live, t37);
	let t38 = words1(t1);
	stj_u32(live, x2, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(64u64 as usize) as *mut u8).add(t38[j] as usize * 104));
	let t39 = i19ec44f86206fddd(l, lid0, live, x1b, x1i);
	let t40 = words1(t1);
	stj_u32(live, t39, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(68u64 as usize) as *mut u8).add(t40[j] as usize * 104));
	let t41 = ix_on(live, t7);
	let t42 = ld_u64(x1b.wrapping_add(16u64 as usize) as *const u8, t41, 40);
	let t43 = t42 + splat64(12u64);
	let t44 = lda_u32(t43, live);
	let t45 = words1(t1);
	stj_u32(live, t44, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize) as *mut u8).add(t45[j] as usize * 104));
	let t46 = words1(t1);
	stj_u32(live, x4_12, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(76u64 as usize) as *mut u8).add(t46[j] as usize * 104));
	let t47 = words1(t1);
	stj_u32(live, x4_8, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(80u64 as usize) as *mut u8).add(t47[j] as usize * 104));
	let t48 = words1(t1);
	stj_u32(live, x4_0, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(84u64 as usize) as *mut u8).add(t48[j] as usize * 104));
	let t49 = splat(128u32);
	let t50: R<1> = R([vaddq_u32(x2[0], t49[0])]);
	let t51: R<1> = R([vsubq_u32(t50[0], t13[0])]);
	let t52: R<1> = R([vshlq_u32(t51[0], vdupq_n_s32(-7))]);
	let t53 = words1(t1);
	stj_u32(live, t52, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(88u64 as usize) as *mut u8).add(t53[j] as usize * 104));
	let t54: R<1> = R([vaddq_u32(x2[0], t49[0])]);
	let t55: R<1> = R([vshlq_u32(t54[0], vdupq_n_s32(-7))]);
	let t56 = words1(t1);
	stj_u32(live, t55, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(92u64 as usize) as *mut u8).add(t56[j] as usize * 104));
	let t57 = ix_on(live, t1);
	let t58 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize) as *const u8, t57, 104);
	let t59 = splat(2u32);
	let t60: R<1> = R([vceqq_u32(t58[0], t59[0])]);
	let mut t61 = Z1;
	let t62: R<1> = R([vandq_u32(live[0], t60[0])]);
	let t63: R<1> = R([vbicq_u32(live[0], t60[0])]);
	{
		let t64 = splat(4096u32);
		let t65: R<1> = R([vaddq_u32(x2[0], t64[0])]);
		let t66: R<1> = R([vsubq_u32(t65[0], t13[0])]);
		let t67: R<1> = R([vshlq_u32(t66[0], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))]);
		t61 = R([vbslq_u32(t62[0], t67[0], t61[0])]);
	}
	{
		t61 = R([vbslq_u32(t63[0], t13[0], t61[0])]);
	}
	let t68 = words1(t1);
	stj_u32(live, t61, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *mut u8).add(t68[j] as usize * 104));
	let t69 = ix_on(live, t1);
	let t70 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize) as *const u8, t69, 104);
	let t71 = Z1;
	let t72: R<1> = R([vceqq_u32(t70[0], t71[0])]);
	let mut t73 = Z1;
	let t74: R<1> = R([vandq_u32(live[0], t72[0])]);
	let t75: R<1> = R([vbicq_u32(live[0], t72[0])]);
	{
		t73 = R([vbslq_u32(t74[0], t71[0], t73[0])]);
	}
	if any(&t75) {
		let t76 = ix_on(t75, t1);
		let t77 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(68u64 as usize) as *const u8, t76, 104);
		let t78 = ix_on(t75, t1);
		let t79 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(80u64 as usize) as *const u8, t78, 104);
		let t80: R<1> = R([vmulq_u32(t59[0], t79[0])]);
		let t81: R<1> = R([vaddq_u32(t77[0], t80[0])]);
		t73 = R([vbslq_u32(t75[0], t81[0], t73[0])]);
	}
	let t82 = words1(t1);
	stj_u32(live, t73, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(100u64 as usize) as *mut u8).add(t82[j] as usize * 104));
	let t83 = ix_on(live, t1);
	let t84 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize) as *const u8, t83, 104);
	let t85: R<1> = R([vceqq_u32(t84[0], t59[0])]);
	let mut t86 = Z1;
	let t87: R<1> = R([vandq_u32(live[0], t85[0])]);
	let t88: R<1> = R([vbicq_u32(live[0], t85[0])]);
	if any(&t87) {
		let t89 = ix_on(t87, t1);
		let t90 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(68u64 as usize) as *const u8, t89, 104);
		let t91: R<1> = R([vmulq_u32(t59[0], t90[0])]);
		let t92 = ix_on(t87, t1);
		let t93 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *const u8, t92, 104);
		let t94: R<1> = R([vmulq_u32(t91[0], t93[0])]);
		t86 = R([vbslq_u32(t87[0], t94[0], t86[0])]);
	}
	if any(&t88) {
		let t95 = ix_on(t88, t1);
		let t96 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(68u64 as usize) as *const u8, t95, 104);
		let t97: R<1> = R([vmulq_u32(t32[0], t96[0])]);
		let t98 = ix_on(t88, t1);
		let t99 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(76u64 as usize) as *const u8, t98, 104);
		let t100 = splat(6u32);
		let t101: R<1> = R([vmulq_u32(t100[0], t99[0])]);
		let t102: R<1> = R([vaddq_u32(t97[0], t101[0])]);
		t86 = R([vbslq_u32(t88[0], t102[0], t86[0])]);
	}
	x9 = t86;
	let t103 = words1(t1);
	stj_u32(live, x7, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(36u64 as usize) as *mut u8).add(t103[j] as usize * 104));
	let t104 = ix_on(live, t1);
	let t105 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(100u64 as usize) as *const u8, t104, 104);
	let t106 = splat(384u32);
	let t107: R<1> = R([vmulq_u32(t106[0], t105[0])]);
	let t108 = ix_on(live, t1);
	let t109 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(88u64 as usize) as *const u8, t108, 104);
	let t110: R<1> = R([vmulq_u32(t107[0], t109[0])]);
	let t111: R<1> = R([vaddq_u32(x7[0], t110[0])]);
	x7 = icf62698554079511(l, lid0, live, t111);
	let t112 = words1(t1);
	stj_u32(live, x7, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t112[j] as usize * 104));
	let t113 = ix_on(live, t1);
	let t114 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(100u64 as usize) as *const u8, t113, 104);
	let t115 = splat(768u32);
	let t116: R<1> = R([vmulq_u32(t115[0], t114[0])]);
	let t117 = ix_on(live, t1);
	let t118 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *const u8, t117, 104);
	let t119: R<1> = R([vmulq_u32(t116[0], t118[0])]);
	let t120: R<1> = R([vaddq_u32(x7[0], t119[0])]);
	x7 = icf62698554079511(l, lid0, live, t120);
	let t121 = words1(t1);
	stj_u32(live, x7, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *mut u8).add(t121[j] as usize * 104));
	let t122 = ix_on(live, t1);
	let t123 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(76u64 as usize) as *const u8, t122, 104);
	let t124: R<1> = R([vmulq_u32(t49[0], t123[0])]);
	let t125 = ix_on(live, t1);
	let t126 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(92u64 as usize) as *const u8, t125, 104);
	let t127: R<1> = R([vmulq_u32(t124[0], t126[0])]);
	let t128: R<1> = R([vaddq_u32(x7[0], t127[0])]);
	x7 = icf62698554079511(l, lid0, live, t128);
	let t129 = words1(t1);
	stj_u32(live, x7, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *mut u8).add(t129[j] as usize * 104));
	let t130 = ix_on(live, t1);
	let t131 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(76u64 as usize) as *const u8, t130, 104);
	let t132 = splat(256u32);
	let t133: R<1> = R([vmulq_u32(t132[0], t131[0])]);
	let t134: R<1> = R([vaddq_u32(x7[0], t133[0])]);
	x7 = icf62698554079511(l, lid0, live, t134);
	let t135 = words1(t1);
	stj_u32(live, x7, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *mut u8).add(t135[j] as usize * 104));
	let t136 = ix_on(live, t1);
	let t137 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(80u64 as usize) as *const u8, t136, 104);
	let t138: R<1> = R([vmulq_u32(t32[0], t137[0])]);
	let t139: R<1> = R([vaddq_u32(x2[0], t13[0])]);
	let t140: R<1> = R([vmulq_u32(t138[0], t139[0])]);
	let t141: R<1> = R([vaddq_u32(x7[0], t140[0])]);
	x7 = icf62698554079511(l, lid0, live, t141);
	let t142 = words1(t1);
	stj_u32(live, x7, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as *mut u8).add(t142[j] as usize * 104));
	let t143 = ix_on(live, t1);
	let t144 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(80u64 as usize) as *const u8, t143, 104);
	let t145: R<1> = R([vmulq_u32(t16[0], t144[0])]);
	let t146: R<1> = R([vmulq_u32(t145[0], x2[0])]);
	let t147: R<1> = R([vaddq_u32(x7[0], t146[0])]);
	x7 = icf62698554079511(l, lid0, live, t147);
	let t148 = words1(t1);
	stj_u32(live, x7, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(60u64 as usize) as *mut u8).add(t148[j] as usize * 104));
	let t149: R<1> = R([vaddq_u32(x7[0], t11[0])]);
	let t150 = splat(32u32);
	let t151: R<1> = R([vmulq_u32(t150[0], x9[0])]);
	let t152: R<1> = R([vaddq_u32(t149[0], t151[0])]);
	x7 = icf62698554079511(l, lid0, live, t152);
	let t153 = words1(t1);
	stj_u32(live, x7, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t153[j] as usize * 104));
	for j in 0..16 { { res[j] = (((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(104)) as *const [u8; 104]).read_unaligned(); } }
	return res;
}

/// `rr_view`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifbc44c644352c743(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>) {
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6, mut x8] = [Z1; 5];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = x0 + splat64(36u64);
	x3 = lda_u8(t0, live);
	let t1 = x0 + splat64(37u64);
	x4 = lda_u8(t1, live);
	let t2 = x0 + splat64(38u64);
	x5 = lda_u8(t2, live);
	let t3: R<1> = R([vshlq_u32(x4[0], vdupq_n_s32((4u32 & 31) as i32))]);
	let t4: R<1> = R([vorrq_u32(x3[0], t3[0])]);
	let t5: R<1> = R([vshlq_u32(x5[0], vdupq_n_s32((8u32 & 31) as i32))]);
	let t6: R<1> = R([vorrq_u32(t4[0], t5[0])]);
	let t7 = x0 + splat64(10u64);
	let t8 = lda_u8(t7, live);
	let t9: R<1> = R([vshlq_u32(t8[0], vdupq_n_s32((12u32 & 31) as i32))]);
	x6 = R([vorrq_u32(t6[0], t9[0])]);
	x7 = 0u32;
	loop {
		if !(x7 < 4u32) { break; }
		let t10 = x0 + splat64(32u32.wrapping_add(x7) as u64);
		let t11 = lda_u8(t10, live);
		let t12: R<1> = R([vshlq_u32(t11[0], vdupq_n_s32((16u32.wrapping_add(4u32.wrapping_mul(x7)) & 31) as i32))]);
		x6 = R([vorrq_u32(x6[0], t12[0])]);
		let t13 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	x8 = i0802e85d949ee57f(l, lid0, live, x0, 84u64);
	x9 = 0u32;
	loop {
		if !(x9 < 34u32) { break; }
		let t14 = x2 + splat64((x9 as u64).wrapping_mul(4u64));
		let t15 = Z1;
		sta_u32(t14, live, t15);
		let t16 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	let t17 = i0802e85d949ee57f(l, lid0, live, x0, 24u64);
	let t18 = x2 + splat64(1u64.wrapping_mul(4u64));
	sta_u32(t18, live, t17);
	let t19 = x2 + splat64(3u64.wrapping_mul(4u64));
	let t20 = splat(16u32);
	sta_u32(t19, live, t20);
	let t21 = x2 + splat64(4u64.wrapping_mul(4u64));
	sta_u32(t21, live, x6);
	let t22 = i0802e85d949ee57f(l, lid0, live, x0, 44u64);
	let t23 = x2 + splat64(5u64.wrapping_mul(4u64));
	sta_u32(t23, live, t22);
	let t24 = x2 + splat64(6u64.wrapping_mul(4u64));
	let t25 = splat(1u32);
	sta_u32(t24, live, t25);
	let t26: R<1> = R([vaddq_u32(t25[0], x3[0])]);
	let t27 = x2 + splat64(7u64.wrapping_mul(4u64));
	sta_u32(t27, live, t26);
	let t28: R<1> = R([vaddq_u32(t25[0], x3[0])]);
	let t29: R<1> = R([vaddq_u32(t28[0], x4[0])]);
	let t30 = x2 + splat64(8u64.wrapping_mul(4u64));
	sta_u32(t30, live, t29);
	let t31: R<1> = R([vaddq_u32(t25[0], x3[0])]);
	let t32: R<1> = R([vaddq_u32(t31[0], x4[0])]);
	let t33: R<1> = R([vaddq_u32(t32[0], x5[0])]);
	let t34 = x2 + splat64(9u64.wrapping_mul(4u64));
	sta_u32(t34, live, t33);
	let t35 = i0802e85d949ee57f(l, lid0, live, x0, 40u64);
	let t36 = x2 + splat64(10u64.wrapping_mul(4u64));
	sta_u32(t36, live, t35);
	x10 = 0u32;
	loop {
		if !(x10 < 8u32) { break; }
		let t37 = i0802e85d949ee57f(l, lid0, live, x0, 48u32.wrapping_add(4u32.wrapping_mul(x10)) as u64);
		let t38 = x2 + splat64((11u32.wrapping_add(x10) as u64).wrapping_mul(4u64));
		sta_u32(t38, live, t37);
		let t39 = x10;
		x10 = x10.wrapping_add(1u32);
	}
	let t40 = x2 + splat64(19u64.wrapping_mul(4u64));
	let t41 = splat(255u32);
	sta_u32(t40, live, t41);
	let t42 = x2 + splat64(20u64.wrapping_mul(4u64));
	let t43 = splat(14641u32);
	sta_u32(t42, live, t43);
	let t44 = i0802e85d949ee57f(l, lid0, live, x0, 16u64);
	let t45 = x2 + splat64(23u64.wrapping_mul(4u64));
	sta_u32(t45, live, t44);
	let t46 = i0802e85d949ee57f(l, lid0, live, x0, 80u64);
	let t47 = x2 + splat64(24u64.wrapping_mul(4u64));
	sta_u32(t47, live, t46);
	let t48 = i0802e85d949ee57f(l, lid0, live, x0, 12u64);
	let t49: R<1> = R([vaddq_u32(t48[0], t25[0])]);
	let t50 = x2 + splat64(25u64.wrapping_mul(4u64));
	sta_u32(t50, live, t49);
	let t51: R<1> = R([x8[0]]);
	let t52 = lt64(cat_w(t51, Z1), x1);
	let mut t53 = Z1;
	let t54: R<1> = R([vandq_u32(live[0], t52[0])]);
	let t55: R<1> = R([vbicq_u32(live[0], t52[0])]);
	{
		let t56 = splat(7u32);
		let t57: R<1> = R([vaddq_u32(x8[0], t56[0])]);
		let t58: R<1> = R([vshlq_u32(t57[0], vdupq_n_s32(-3))]);
		let t59 = splat(8u32);
		let t60: R<1> = R([vmulq_u32(t58[0], t59[0])]);
		t53 = R([vbslq_u32(t54[0], t60[0], t53[0])]);
	}
	{
		let t61 = Z1;
		t53 = R([vbslq_u32(t55[0], t61[0], t53[0])]);
	}
	let t62 = x2 + splat64(30u64.wrapping_mul(4u64));
	sta_u32(t62, live, t53);
}

/// `sk_page_at`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifc23fee657993e91(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>) -> R<1> {
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x2 = x1 - splat64((x0.wrapping_add(24usize) as *const i64).read_unaligned() as u64);
	let t0 = ge64s(x1, splat64((x0.wrapping_add(24usize) as *const i64).read_unaligned() as u64));
	let t1 = ge64s(x2, splat64(0i64 as u64));
	let t2: R<1> = R([vandq_u32(t0[0], t1[0])]);
	let t3 = lt64s(x2, splat64(4096i64 as u64));
	let t4: R<1> = R([vandq_u32(t2[0], t3[0])]);
	let mut t5 = Z1;
	let t6: R<1> = R([vandq_u32(live[0], t4[0])]);
	let t7: R<1> = R([vbicq_u32(live[0], t4[0])]);
	{
		let t8: R<1> = R([x2[0]]);
		t5 = R([vbslq_u32(t6[0], t8[0], t5[0])]);
	}
	{
		let t9 = splat(4294967295u32);
		t5 = R([vbslq_u32(t7[0], t9[0], t5[0])]);
	}
	res = t5;
	return res;
}

/// `probe_of_cols`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifc457491170dec7d(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<2>, x3: R<1>, x4: R<2>, x5: R<1>) -> [[u8; 184]; 16] {
	let mut x6 = [[0u8; 184]; 16];
	let mut live = k;
	let mut res: [[u8; 184]; 16] = [[0u8; 184]; 16];
	if !any(&live) { return res; }
	let t0 = i3eb5ce835ddec95b(l, lid0, live, x0, x1);
	let t1 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(184)), ((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(184)) as *mut u8, 184); } }
	let t2 = iota(0u32);
	let t3 = words1(t2);
	stj_u32(live, x5, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(132u64 as usize) as *mut u8).add(t3[j] as usize * 184));
	let t4 = words1(t2);
	stj_u64(live, x2, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t4[j] as usize * 184));
	let t5 = words1(t2);
	stj_u32(live, x3, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(128u64 as usize) as *mut u8).add(t5[j] as usize * 184));
	let t6 = words1(t2);
	stj_u64(live, x4, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *mut u8).add(t6[j] as usize * 184));
	let t7 = words1(t2);
	stj_u64(live, x4, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(120u64 as usize) as *mut u8).add(t7[j] as usize * 184));
	for j in 0..16 { { res[j] = (((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(184)) as *const [u8; 184]).read_unaligned(); } }
	return res;
}

/// `st_col`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifc74e0efb45e3bd0(l: &Launch, lid0: u32, k: R<1>, x0: u32, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = x0.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(x1))));
	return res;
}

/// `rel_get`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifcc406ae282bdf4e(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = i08049516ad3b5730(l, lid0, live, x0, 0u32, x1, x2, 0u64);
	return res;
}

/// `consolidate_count_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifd2b927ad665128e(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i30c826419577f56a(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i30c826419577f56a(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `enc_join`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifd7334d3d827c0dc(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>) {
	let mut x4 = [[0u8; 88]; 16];
	let mut x6: u32 = 0;
	let [mut x5, mut x7, mut x8, mut x13] = [Z1; 4];
	let [mut x3, mut x9, mut x10, mut x11_0, mut x12_0, mut x11_8, mut x12_8] = [Z2; 7];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x3 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t1, 184);
	let t2 = addrs_w(x3, live);
	let t3 = splat64(9223372036854775807i64 as u64);
	let t4 = iota(0u32);
	let t5 = words1(t4);
	stj_u64(live, t3, |j| ((x4.as_mut_ptr() as *const u8) as *mut u8).add(t5[j] as usize * 88));
	let t6 = splat64((-9223372036854775807i64).wrapping_sub(1i64) as u64);
	let t7 = words1(t4);
	stj_u64(live, t6, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t7[j] as usize * 88));
	let t8 = ix_on(live, t4);
	let t9 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t8, 88);
	let t10 = words1(t4);
	stj_u64(live, t9, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t10[j] as usize * 88));
	let t11 = i657546445d0f8f16(l, lid0, live);
	let t12 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t12[j] != 0 { core::ptr::copy(t11.as_ptr(), ((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(88)) as *mut u8, 16); } }
	let t13 = i80c55c8148687ae7(l, lid0, live);
	let t14 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t14[j] != 0 { core::ptr::copy(t13.as_ptr(), ((x4.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(88)) as *mut u8, 16); } }
	let t15 = splat64(0u64);
	let t16 = words1(t4);
	stj_u64(live, t15, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize) as *mut u8).add(t16[j] as usize * 88));
	let t17 = Z1;
	let t18 = words1(t4);
	stj_u32(live, t17, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(80u64 as usize) as *mut u8).add(t18[j] as usize * 88));
	let t19 = iota(x1i);
	let t20 = ix_on(live, t19);
	let t21 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t20, 32);
	let t22 = words1(t4);
	stj_u32(live, t21, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(84u64 as usize) as *mut u8).add(t22[j] as usize * 88));
	x5 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
	x6 = 0u32;
	let mut t23 = live;
	loop {
		let t24 = ix_on(t23, t19);
		let t25 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t24, 32);
		let t26 = splat(x6.wrapping_mul(128u32));
		let t27: R<1> = R([vcltq_u32(t26[0], t25[0])]);
		t23 = R([vandq_u32(t23[0], t27[0])]);
		if !any(&t23) { break; }
		let t28 = ix_on(t23, t19);
		let t29 = ld_u32(x1b.wrapping_add(24u64 as usize) as *const u8, t28, 32);
		let t30 = ix_on(t23, t19);
		let t31 = ld_u32(x1b.wrapping_add(28u64 as usize) as *const u8, t30, 32);
		let t32 = splat(x6);
		let t33: R<1> = R([vmulq_u32(t32[0], t31[0])]);
		x7 = R([vaddq_u32(t29[0], t33[0])]);
		let t34 = ix_on(t23, t19);
		let t35 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t34, 32);
		let t36 = splat(x6.wrapping_mul(128u32));
		let t37: R<1> = R([vsubq_u32(t35[0], t36[0])]);
		let t38: R<1>;
		let t39 = bits(&t23);
		if t39.count_ones() <= 2 {
			let t40 = core::mem::transmute::<R<1>, [u32; 16]>(t37);
			let mut t41 = [0u32; 16];
			let mut t42 = t39;
			while t42 != 0 {
				let j = t42.trailing_zeros() as usize;
				t42 &= t42 - 1;
				let t43 = if2bb1c37882e3a77(l, lid0, splat(u32::MAX), 128u32, t40[j]);
				t41[j] = t43;
			}
			t38 = core::mem::transmute::<[u32; 16], R<1>>(t41);
		} else {
			let t44 = splat(128u32);
			t38 = i64966da535ac2d9c(l, lid0, t23, t44, t37);
		}
		x8 = t38;
		let t45: R<1> = R([x7[0]]);
		let t46 = x3 + cat_w(t45, Z1);
		x9 = lda_u64(t46, t23);
		let t47 = splat(8u32);
		let t48: R<1> = R([vaddq_u32(x7[0], t47[0])]);
		let t49: R<1> = R([t48[0]]);
		let t50 = x3 + cat_w(t49, Z1);
		x10 = lda_u64(t50, t23);
		let t51 = splat(16u32);
		let t52: R<1> = R([vaddq_u32(x7[0], t51[0])]);
		let t53: R<1> = R([t52[0]]);
		let t54 = x3 + cat_w(t53, Z1);
		x11_0 = lda_u64(t54, t23);
		let t55 = splat(24u32);
		let t56: R<1> = R([vaddq_u32(x7[0], t55[0])]);
		let t57: R<1> = R([t56[0]]);
		let t58 = x3 + cat_w(t57, Z1);
		x11_8 = lda_u64(t58, t23);
		let t59 = splat(32u32);
		let t60: R<1> = R([vaddq_u32(x7[0], t59[0])]);
		let t61: R<1> = R([t60[0]]);
		let t62 = x3 + cat_w(t61, Z1);
		x12_0 = lda_u64(t62, t23);
		let t63 = splat(40u32);
		let t64: R<1> = R([vaddq_u32(x7[0], t63[0])]);
		let t65: R<1> = R([t64[0]]);
		let t66 = x3 + cat_w(t65, Z1);
		x12_8 = lda_u64(t66, t23);
		let t67 = splat(56u32);
		let t68: R<1> = R([vaddq_u32(x7[0], t67[0])]);
		let t69: R<1> = R([t68[0]]);
		let t70 = x3 + cat_w(t69, Z1);
		x13 = lda_u32(t70, t23);
		let t71 = ix_on(t23, t4);
		let t72 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize) as *const u8, t71, 88);
		let t73 = splat(48u32);
		let t74: R<1> = R([vaddq_u32(x7[0], t73[0])]);
		let t75: R<1> = R([t74[0]]);
		let t76 = x3 + cat_w(t75, Z1);
		sta_u64(t76, t23, t72);
		let t77 = ix_on(t23, t4);
		let t78 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(80u64 as usize) as *const u8, t77, 88);
		let t79 = splat(60u32);
		let t80: R<1> = R([vaddq_u32(x7[0], t79[0])]);
		let t81: R<1> = R([t80[0]]);
		let t82 = x3 + cat_w(t81, Z1);
		sta_u32(t82, t23, t78);
		let t83 = ix_on(t23, t4);
		let t84 = ld_u64((x4.as_mut_ptr() as *const u8) as *const u8, t83, 88);
		let t85 = lt64s(x9, t84);
		let mut t86 = Z2;
		let t87: R<1> = R([vandq_u32(t23[0], t85[0])]);
		let t88: R<1> = R([vbicq_u32(t23[0], t85[0])]);
		{
			t86 = R(core::array::from_fn(|r| vbslq_u32(t87[0], x9[r], t86[r])));
		}
		if any(&t88) {
			let t89 = ix_on(t88, t4);
			let t90 = ld_u64((x4.as_mut_ptr() as *const u8) as *const u8, t89, 88);
			t86 = R(core::array::from_fn(|r| vbslq_u32(t88[0], t90[r], t86[r])));
		}
		let t91 = words1(t4);
		stj_u64(t23, t86, |j| ((x4.as_mut_ptr() as *const u8) as *mut u8).add(t91[j] as usize * 88));
		let t92 = ix_on(t23, t4);
		let t93 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t92, 88);
		let t94 = lt64s(t93, x10);
		let mut t95 = Z2;
		let t96: R<1> = R([vandq_u32(t23[0], t94[0])]);
		let t97: R<1> = R([vbicq_u32(t23[0], t94[0])]);
		{
			t95 = R(core::array::from_fn(|r| vbslq_u32(t96[0], x10[r], t95[r])));
		}
		if any(&t97) {
			let t98 = ix_on(t97, t4);
			let t99 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t98, 88);
			t95 = R(core::array::from_fn(|r| vbslq_u32(t97[0], t99[r], t95[r])));
		}
		let t100 = words1(t4);
		stj_u64(t23, t95, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t100[j] as usize * 88));
		let t101 = ix_on(t23, t4);
		let t102 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t101, 88);
		let t103 = lt64s(t102, x9);
		let mut t104 = Z2;
		let t105: R<1> = R([vandq_u32(t23[0], t103[0])]);
		let t106: R<1> = R([vbicq_u32(t23[0], t103[0])]);
		{
			t104 = R(core::array::from_fn(|r| vbslq_u32(t105[0], x9[r], t104[r])));
		}
		if any(&t106) {
			let t107 = ix_on(t106, t4);
			let t108 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t107, 88);
			t104 = R(core::array::from_fn(|r| vbslq_u32(t106[0], t108[r], t104[r])));
		}
		let t109 = words1(t4);
		stj_u64(t23, t104, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t109[j] as usize * 88));
		let mut t110 = [[0u8; 16]; 16];
		let t111 = core::mem::transmute::<R<2>, [u32; 32]>(x11_0);
		let t112 = core::mem::transmute::<R<2>, [u32; 32]>(x11_8);
		for j in 0..16 { (t110[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t111[16 + j] as u64) << 32 | t111[j] as u64); (t110[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t112[16 + j] as u64) << 32 | t112[j] as u64) as i64); }
		let t113 = i0753fbe25baac0cb(l, lid0, t23, (x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize), 0u32, t110.as_ptr() as *const u8, 0u32);
		let t114 = core::mem::transmute::<R<1>, [u32; 16]>(t23);
		for j in 0..16 { if t114[j] != 0 { core::ptr::copy(((t113.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)), ((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(88)) as *mut u8, 16); } }
		let mut t115 = [[0u8; 16]; 16];
		let t116 = core::mem::transmute::<R<2>, [u32; 32]>(x12_0);
		let t117 = core::mem::transmute::<R<2>, [u32; 32]>(x12_8);
		for j in 0..16 { (t115[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t116[16 + j] as u64) << 32 | t116[j] as u64); (t115[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t117[16 + j] as u64) << 32 | t117[j] as u64) as i64); }
		let t118 = ib7941644cf46671e(l, lid0, t23, (x4.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize), 0u32, t115.as_ptr() as *const u8, 0u32);
		let t119 = core::mem::transmute::<R<1>, [u32; 16]>(t23);
		for j in 0..16 { if t119[j] != 0 { core::ptr::copy(((t118.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)), ((x4.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(88)) as *mut u8, 16); } }
		let t120 = ix_on(t23, t4);
		let t121 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(80u64 as usize) as *const u8, t120, 88);
		let t122 = splat(65535u32);
		let t123: R<1> = R([vandq_u32(x13[0], t122[0])]);
		let t124: R<1> = R([vaddq_u32(t121[0], t123[0])]);
		let t125 = words1(t4);
		stj_u32(t23, t124, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(80u64 as usize) as *mut u8).add(t125[j] as usize * 88));
		let t126 = ix_on(t23, t4);
		let t127 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize) as *const u8, t126, 88);
		let t128 = x10 - x9;
		let t129: R<1>;
		let t130 = bits(&t23);
		if t130.count_ones() <= 2 {
			let t131 = core::mem::transmute::<R<2>, [u32; 32]>(t128);
			let mut t132 = [0u32; 16];
			let mut t133 = t130;
			while t133 != 0 {
				let j = t133.trailing_zeros() as usize;
				t133 &= t133 - 1;
				let t134 = i8e8c8f05a0dfba13(l, lid0, splat(u32::MAX), (t131[16 + j] as u64) << 32 | t131[j] as u64);
				t132[j] = t134;
			}
			t129 = core::mem::transmute::<[u32; 16], R<1>>(t132);
		} else {
			t129 = i36ce1f07c91d220a(l, lid0, t23, t128);
		}
		let t135: R<1> = R([x8[0]]);
		let t136: R<1> = R([t129[0]]);
		let t137 = cat_w(t135, Z1) * cat_w(t136, Z1);
		let t138 = t127 + t137;
		let t139 = words1(t4);
		stj_u64(t23, t138, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize) as *mut u8).add(t139[j] as usize * 88));
		let t140: R<1> = R([vshlq_u32(x13[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
		let t141: R<1> = R([vcneq_u32(t140[0], t17[0])]);
		let t142: R<1> = R([vorrq_u32(x5[0], t141[0])]);
		x5 = R([vbslq_u32(t23[0], t142[0], x5[0])]);
		let t143: R<1> = R([vandq_u32(t23[0], live[0])]);
		let t144 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t145 = ix_on(live, t19);
	let t146 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t145, 32);
	let t147: R<1> = R([vceqq_u32(t146[0], t17[0])]);
	let mut t148 = Z2;
	let t149: R<1> = R([vandq_u32(live[0], t147[0])]);
	let t150: R<1> = R([vbicq_u32(live[0], t147[0])]);
	{
		let t151 = splat64(0i64 as u64);
		t148 = R(core::array::from_fn(|r| vbslq_u32(t149[0], t151[r], t148[r])));
	}
	if any(&t150) {
		let t152 = if713f41a201846b2(l, lid0, t150, x0b, x0i, x1b, x1i, t17);
		t148 = R(core::array::from_fn(|r| vbslq_u32(t150[0], t152[r], t148[r])));
	}
	let t153 = words1(t4);
	stj_u64(live, t148, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t153[j] as usize * 88));
	let t154 = ix_on(live, t19);
	let t155 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t154, 32);
	let t156: R<1> = R([vceqq_u32(t155[0], t17[0])]);
	let mut t157 = Z2;
	let t158: R<1> = R([vandq_u32(live[0], t156[0])]);
	let t159: R<1> = R([vbicq_u32(live[0], t156[0])]);
	{
		let t160 = splat64(0i64 as u64);
		t157 = R(core::array::from_fn(|r| vbslq_u32(t158[0], t160[r], t157[r])));
	}
	if any(&t159) {
		let t161 = ix_on(t159, t4);
		let t162 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t161, 88);
		let t163 = ix_on(t159, t19);
		let t164 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t163, 32);
		let t165 = splat(1u32);
		let t166: R<1> = R([vsubq_u32(t164[0], t165[0])]);
		let t167 = if713f41a201846b2(l, lid0, t159, x0b, x0i, x1b, x1i, t166);
		let t168 = ix_on(t159, t19);
		let t169 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t168, 32);
		let t170: R<2>;
		let t171 = bits(&t159);
		if t171.count_ones() <= 2 {
			let t172 = core::mem::transmute::<R<2>, [u32; 32]>(t162);
			let t173 = core::mem::transmute::<R<2>, [u32; 32]>(t167);
			let t174 = core::mem::transmute::<R<1>, [u32; 16]>(t169);
			let mut t175 = [0u32; 32];
			let mut t176 = t171;
			while t176 != 0 {
				let j = t176.trailing_zeros() as usize;
				t176 &= t176 - 1;
				let t177 = i477b64830f37bf10(l, lid0, splat(u32::MAX), ((t172[16 + j] as u64) << 32 | t172[j] as u64) as i64, ((t173[16 + j] as u64) << 32 | t173[j] as u64) as i64, t174[j]);
				let t178: u64 = t177 as u64;
				t175[j] = t178 as u32;
				t175[16 + j] = (t178 >> 32) as u32;
			}
			t170 = core::mem::transmute::<[u32; 32], R<2>>(t175);
		} else {
			t170 = i183e8f1f6f98dd0f(l, lid0, t159, t162, t167, t169);
		}
		t157 = R(core::array::from_fn(|r| vbslq_u32(t159[0], t170[r], t157[r])));
	}
	let t179 = words1(t4);
	stj_u64(live, t157, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t179[j] as usize * 88));
	let t180 = ix_on(live, t4);
	let t181 = ld_u64((x4.as_mut_ptr() as *const u8) as *const u8, t180, 88);
	let t182: R<1> = R([x2[0]]);
	let t183 = x3 + cat_w(t182, Z1);
	sta_u64(t183, live, t181);
	let t184 = ix_on(live, t4);
	let t185 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t184, 88);
	let t186 = splat(8u32);
	let t187: R<1> = R([vaddq_u32(x2[0], t186[0])]);
	let t188: R<1> = R([t187[0]]);
	let t189 = x3 + cat_w(t188, Z1);
	sta_u64(t189, live, t185);
	let t190 = ix_on(live, t4);
	let t191 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t190, 88);
	let t192 = splat(16u32);
	let t193: R<1> = R([vaddq_u32(x2[0], t192[0])]);
	let t194: R<1> = R([t193[0]]);
	let t195 = x3 + cat_w(t194, Z1);
	sta_u64(t195, live, t191);
	let t196 = ix_on(live, t4);
	let t197 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize).wrapping_add(8u64 as usize) as *const u8, t196, 88);
	let t198 = splat(24u32);
	let t199: R<1> = R([vaddq_u32(x2[0], t198[0])]);
	let t200: R<1> = R([t199[0]]);
	let t201 = x3 + cat_w(t200, Z1);
	sta_u64(t201, live, t197);
	let t202 = ix_on(live, t4);
	let t203 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as *const u8, t202, 88);
	let t204 = splat(32u32);
	let t205: R<1> = R([vaddq_u32(x2[0], t204[0])]);
	let t206: R<1> = R([t205[0]]);
	let t207 = x3 + cat_w(t206, Z1);
	sta_u64(t207, live, t203);
	let t208 = ix_on(live, t4);
	let t209 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize).wrapping_add(8u64 as usize) as *const u8, t208, 88);
	let t210 = splat(40u32);
	let t211: R<1> = R([vaddq_u32(x2[0], t210[0])]);
	let t212: R<1> = R([t211[0]]);
	let t213 = x3 + cat_w(t212, Z1);
	sta_u64(t213, live, t209);
	let t214 = ix_on(live, t4);
	let t215 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize) as *const u8, t214, 88);
	let t216 = splat(48u32);
	let t217: R<1> = R([vaddq_u32(x2[0], t216[0])]);
	let t218: R<1> = R([t217[0]]);
	let t219 = x3 + cat_w(t218, Z1);
	sta_u64(t219, live, t215);
	let t220 = ix_on(live, t4);
	let t221 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(80u64 as usize) as *const u8, t220, 88);
	let t222 = splat(56u32);
	let t223: R<1> = R([vaddq_u32(x2[0], t222[0])]);
	let t224: R<1> = R([t223[0]]);
	let t225 = x3 + cat_w(t224, Z1);
	sta_u32(t225, live, t221);
	let t226 = ix_on(live, t4);
	let t227 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(84u64 as usize) as *const u8, t226, 88);
	let t228 = splat(60u32);
	let t229: R<1> = R([vaddq_u32(x2[0], t228[0])]);
	let t230: R<1> = R([t229[0]]);
	let t231 = x3 + cat_w(t230, Z1);
	sta_u32(t231, live, t227);
	let t232 = ix_on(live, t4);
	let t233 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t232, 88);
	let t234 = splat(64u32);
	let t235: R<1> = R([vaddq_u32(x2[0], t234[0])]);
	let t236: R<1> = R([t235[0]]);
	let t237 = x3 + cat_w(t236, Z1);
	sta_u64(t237, live, t233);
	let t238 = ix_on(live, t4);
	let t239 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t238, 88);
	let t240 = splat(72u32);
	let t241: R<1> = R([vaddq_u32(x2[0], t240[0])]);
	let t242: R<1> = R([t241[0]]);
	let t243 = x3 + cat_w(t242, Z1);
	sta_u64(t243, live, t239);
	let t244 = ix_on(live, t4);
	let t245 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t244, 88);
	let t246 = splat(80u32);
	let t247: R<1> = R([vaddq_u32(x2[0], t246[0])]);
	let t248: R<1> = R([t247[0]]);
	let t249 = x3 + cat_w(t248, Z1);
	sta_u64(t249, live, t245);
	let mut t250 = Z1;
	let t251: R<1> = R([vandq_u32(live[0], x5[0])]);
	let t252: R<1> = R([vbicq_u32(live[0], x5[0])]);
	{
		let t253 = splat(1u32);
		t250 = R([vbslq_u32(t251[0], t253[0], t250[0])]);
	}
	{
		t250 = R([vbslq_u32(t252[0], t17[0], t250[0])]);
	}
	let t254 = splat(88u32);
	let t255: R<1> = R([vaddq_u32(x2[0], t254[0])]);
	let t256: R<1> = R([t255[0]]);
	let t257 = x3 + cat_w(t256, Z1);
	sta_u32(t257, live, t250);
}

/// `clif_f16_length`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifd7e6fb1a0319aa7(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 21], x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i097996eee91be24d(l, lid0, live, x0, &mut (*x1), 2u32, x2);
	res = R([t0[0]]);
	return res;
}

/// `atoms_set`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifd980862627f80c9(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32) {
	let mut live = splat(u32::MAX);
	((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(8usize) as *const u32).read_unaligned().wrapping_add(x1) as u64) as usize) as *mut u64).write_unaligned(x2 as u64);
}

/// `probe_may`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifdb46eb232545f15(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> bool {
	let mut x2: *const u8 = core::ptr::null();
	let mut x3: *const u8 = core::ptr::null();
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u64 = 0;
	let mut x9: bool = false;
	let mut x10: u32 = 0;
	let mut x11: i64 = 0;
	let mut x12: u64 = 0;
	let mut x13: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x2 = i23fa898e87babca6(l, lid0, live, (x0 as *const *const u8).read_unaligned(), x1);
	x3 = x2.wrapping_add(432usize);
	x4 = 0u32;
	x5 = (x3.wrapping_add(24usize) as *const u32).read_unaligned();
	't0: loop {
		if !(x4 < x5) { break; }
		't1: {
			x6 = 64u32.wrapping_add(x4.wrapping_mul(16u32));
			x7 = (x3.wrapping_add((x6.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
			x8 = (x2.wrapping_add((400u32.wrapping_add(8u32.wrapping_mul(x4)) as u64) as usize) as *const u64).read_unaligned();
			let mut t2: bool = ((x3.wrapping_add((x6 as u64) as usize) as *const u32).read_unaligned() & 16u32) != 0u32;
			if t2 {
				t2 = x7 == (x0.wrapping_add(132usize) as *const u32).read_unaligned();
			}
			let mut t3: bool = t2;
			if t3 {
				t3 = x8 != 0u64;
			}
			x9 = t3;
			x10 = 0u32;
			loop {
				let mut t4: bool = x10 < x7;
				if t4 {
					t4 = x9;
				}
				if !t4 { break; }
				let t5 = ia5c16cbc3ac1a6ed(l, lid0, live, x0, x10);
				x9 = ((x3.wrapping_add((x6.wrapping_add(8u32).wrapping_add(x10) as u64) as usize) as *const u8).read_unaligned() as u32) == t5;
				let t6 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			if !(x9) {
				break 't1;
			}
			x11 = ic9d296e850b525cf(l, lid0, live, x0, 0u32);
			if (((x0.wrapping_add(132usize) as *const u32).read_unaligned()) > (1u32)) {
				x12 = 2611923443488327891u64;
				x13 = 0u32;
				loop {
					if !(x13 < (x0.wrapping_add(132usize) as *const u32).read_unaligned()) { break; }
					let t7 = ic9d296e850b525cf(l, lid0, live, x0, x13);
					x12 = iaf83e601bf64e9f9(l, lid0, live, 0u64 as u64 as usize as *const u8, 0u32, x12, t7 as u64);
					let t8 = x13;
					x13 = x13.wrapping_add(1u32);
				}
				let t9 = iaf83e601bf64e9f9(l, lid0, live, 0u64 as u64 as usize as *const u8, 0u32, x12, 24301u64);
				x11 = t9 as i64;
			}
			let t10 = i18bd3816eefd2f18(l, lid0, live, 0u64 as u64 as usize as *const u8, 0u32, x11 as u64);
			let t11 = i345e5da101564836(l, lid0, live, x2, x8 as u32, t10);
			if ((t11) == (0u32)) {
				res = 0i32 != 0;
				return res;
			}
		}
		let t12 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	res = 1i32 != 0;
	return res;
}

/// `atoms_end`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifdd4ef724b8c941a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<1> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = if4f8b1f886891105(l, lid0, live, x0, 64u32, 8u32);
	let t1 = splat(8u32);
	let t2: R<1> = R([vmulq_u32(t1[0], x1[0])]);
	let t3 = splat(t0);
	let t4: R<1> = R([vaddq_u32(t3[0], t2[0])]);
	let t5 = ix_on(live, t4);
	res = ld_u32(a0 as *const u8, t5, 1);
	return res;
}

/// `clif_f16_parent`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifdd5201f30056a9e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> R<1> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z1;
	x3 = ic395575d6c67cf6b(l, lid0, live, x0, x1, x2);
	let mut t0 = live;
	loop {
		let t1 = x3 & splat64(1u64.wrapping_shl(32u64 as u32));
		let t2 = ne64(t1, splat64(0u64));
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3: R<1> = R([x3[0]]);
		let t4: R<2>;
		let t5 = bits(&t0);
		if t5.count_ones() <= 2 {
			let t6 = core::mem::transmute::<R<1>, [u32; 16]>(t3);
			let mut t7 = [0u32; 32];
			let mut t8 = t5;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = ic395575d6c67cf6b(l, lid0, splat(u32::MAX), x0, x1, t6[j]);
				t7[j] = vgetq_lane_u32::<0>(t9[0]);
				t7[16 + j] = vgetq_lane_u32::<0>(t9[1]);
			}
			t4 = core::mem::transmute::<[u32; 32], R<2>>(t7);
		} else {
			let t10 = splat64(x0 as usize as u64);
			let t11 = splat64(x1 as usize as u64);
			t4 = i1e4ab50ce1c36d56(l, lid0, t0, t10, t11, t3);
		}
		x3 = R(core::array::from_fn(|r| vbslq_u32(t0[0], t4[r], x3[r])));
	}
	res = R([x3[0]]);
	return res;
}

/// `clif_f16_ld`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifdf990ae77f4e02b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	res = i026e828e67d22b49(l, lid0, live, x0, x2, x3, x4);
	return res;
}

/// `atom_mix`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ife2bf14dc6f25c97(l: &Launch, lid0: u32, k: R<1>, mut x0: u64, x1: u64) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	x0 = (x0 ^ x1).wrapping_mul(11400714819323198485u64);
	res = x0 ^ x0.wrapping_shr(29u64 as u32);
	return res;
}

/// `rr_view`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ife3eae1a980f51a3(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u64, x2: *const u8) {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x3 = (x0.wrapping_add(36usize) as *const u8).read_unaligned() as u32;
	x4 = (x0.wrapping_add(37usize) as *const u8).read_unaligned() as u32;
	x5 = (x0.wrapping_add(38usize) as *const u8).read_unaligned() as u32;
	x6 = ((x3 | x4.wrapping_shl(4u32 as u32)) | x5.wrapping_shl(8u32 as u32)) | ((x0.wrapping_add(10usize) as *const u8).read_unaligned() as u32).wrapping_shl(12u32 as u32);
	x7 = 0u32;
	loop {
		if !(x7 < 4u32) { break; }
		x6 = x6 | ((x0.wrapping_add((32u32.wrapping_add(x7) as u64) as usize) as *const u8).read_unaligned() as u32).wrapping_shl(16u32.wrapping_add(4u32.wrapping_mul(x7)) as u32);
		let t0 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	x8 = i0d692dfd4793cfb8(l, lid0, live, x0, 84u64);
	x9 = 0u32;
	loop {
		if !(x9 < 34u32) { break; }
		(x2.wrapping_add((x9 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(0u32);
		let t1 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	let t2 = i0d692dfd4793cfb8(l, lid0, live, x0, 24u64);
	(x2.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t2);
	(x2.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(16u32);
	(x2.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x6);
	let t3 = i0d692dfd4793cfb8(l, lid0, live, x0, 44u64);
	(x2.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t3);
	(x2.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
	(x2.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32.wrapping_add(x3));
	(x2.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32.wrapping_add(x3).wrapping_add(x4));
	(x2.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32.wrapping_add(x3).wrapping_add(x4).wrapping_add(x5));
	let t4 = i0d692dfd4793cfb8(l, lid0, live, x0, 40u64);
	(x2.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t4);
	x10 = 0u32;
	loop {
		if !(x10 < 8u32) { break; }
		let t5 = i0d692dfd4793cfb8(l, lid0, live, x0, 48u32.wrapping_add(4u32.wrapping_mul(x10)) as u64);
		(x2.wrapping_add((11u32.wrapping_add(x10) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t5);
		let t6 = x10;
		x10 = x10.wrapping_add(1u32);
	}
	(x2.wrapping_add(19u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(255u32);
	(x2.wrapping_add(20u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(14641u32);
	let t7 = i0d692dfd4793cfb8(l, lid0, live, x0, 16u64);
	(x2.wrapping_add(23u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t7);
	let t8 = i0d692dfd4793cfb8(l, lid0, live, x0, 80u64);
	(x2.wrapping_add(24u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t8);
	let t9 = i0d692dfd4793cfb8(l, lid0, live, x0, 12u64);
	(x2.wrapping_add(25u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t9.wrapping_add(1u32));
	let t10: u32;
	if ((x1) > (((x8) as u64))) {
		t10 = x8.wrapping_add(7u32).checked_div(8u32).unwrap_or(0).wrapping_mul(8u32);
	} else {
		t10 = 0u32;
	}
	(x2.wrapping_add(30u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t10);
}

/// `replace_rows_header_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ife56772a4ee966b6(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `merge_header_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifea4f497b5a074dc(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		i98c0c782d35841cc(l, lid0, live, t11, arg2.wrapping_add(8usize), 1u32);
	}
}

