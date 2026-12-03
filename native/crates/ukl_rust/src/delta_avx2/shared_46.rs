//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wv_xwalk`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifdd20af51b5a4d32(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: bool, x3: R<2>, x4: R<1>) -> R<1> {
	let mut x14: u32 = 0;
	let mut x28: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x38: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x15, mut x16, mut x17, mut x18, mut x20, mut x21, mut x22, mut x23, mut x24, mut x25, mut x26, mut x27, mut x29, mut x31, mut x32, mut x33, mut x36, mut x37] = [Z1; 27];
	let [mut x19, mut x30] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 88);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 88);
	let t5 = i7c06c1558ed043dc(l, lid0, live, t4, x1);
	x5 = id5731f759ce68c43(l, lid0, live, t2, t5);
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
		let t11 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t10, 88);
		let t12: R<1>;
		let t13 = bits(&live);
		if t13.count_ones() <= 2 {
			let t14 = core::mem::transmute::<R<2>, [u32; 16]>(t11);
			let t15 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let mut t16 = [0u32; 8];
			let mut t17 = t13;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t14[8 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j]);
				t16[j] = t18;
			}
			t12 = core::mem::transmute::<[u32; 8], R<1>>(t16);
		} else {
			t12 = i4e7f85ed6c92bde8(l, lid0, live, t11, x1);
		}
		let t19 = splat(2u32);
		let t20: R<1> = R([vcneq_u32(t12[0], t19[0])]);
		let t21: R<1> = R([vandq_u32(live[0], t20[0])]);
		if any(&t21) {
			let t22 = ix_on(t21, t0);
			let t23 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t22, 88);
			let t24: R<1>;
			let t25 = bits(&t21);
			if t25.count_ones() <= 2 {
				let t26 = core::mem::transmute::<R<2>, [u32; 16]>(t23);
				let t27 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let mut t28 = [0u32; 8];
				let mut t29 = t25;
				while t29 != 0 {
					let j = t29.trailing_zeros() as usize;
					t29 &= t29 - 1;
					let t30 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t26[8 + j] as u64) << 32 | t26[j] as u64) as usize as *const u8, t27[j]);
					t28[j] = t30;
				}
				t24 = core::mem::transmute::<[u32; 8], R<1>>(t28);
			} else {
				t24 = i4e7f85ed6c92bde8(l, lid0, t21, t23, x1);
			}
			let t31 = ix_on(t21, t0);
			let t32 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t31, 88);
			let t33 = ix_on(t21, t0);
			let t34 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t33, 88);
			let t35 = ix_on(t21, t0);
			let t36 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t35, 88);
			let t37: R<1>;
			let t38 = bits(&t21);
			if t38.count_ones() <= 2 {
				let t39 = core::mem::transmute::<R<2>, [u32; 16]>(t34);
				let t40 = core::mem::transmute::<R<1>, [u32; 8]>(t36);
				let mut t41 = [0u32; 8];
				let mut t42 = t38;
				while t42 != 0 {
					let j = t42.trailing_zeros() as usize;
					t42 &= t42 - 1;
					let t43 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t39[8 + j] as u64) << 32 | t39[j] as u64) as usize as *const u8, t40[j], 2u32);
					t41[j] = t43;
				}
				t37 = core::mem::transmute::<[u32; 8], R<1>>(t41);
			} else {
				t37 = i5eb6b67aede8ef98(l, lid0, t21, t34, t36, t19);
			}
			let t44: R<1> = R([t37[0]]);
			let t45 = t32 + cat_w(t44, Z1);
			let t46 = lda_u32(t45, t21);
			let t47: R<1>;
			let t48 = bits(&t21);
			if t48.count_ones() <= 2 {
				let t49 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
				let t50 = core::mem::transmute::<R<1>, [u32; 8]>(t24);
				let t51 = core::mem::transmute::<R<1>, [u32; 8]>(t46);
				let mut t52 = [0u32; 8];
				let mut t53 = t48;
				while t53 != 0 {
					let j = t53.trailing_zeros() as usize;
					t53 &= t53 - 1;
					let t54 = ic539ad46c1a64814(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t49[j], t50[j], t51[j] as i32);
					t52[j] = t54;
				}
				t47 = core::mem::transmute::<[u32; 8], R<1>>(t52);
			} else {
				t47 = i5b54aea518ae52a9(l, lid0, t21, x0b, x0i, x5, t24, t46);
			}
			x7 = t47;
			let t55 = ix_on(t21, t0);
			let t56 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t55, 88);
			let t57: R<1>;
			let t58 = bits(&t21);
			if t58.count_ones() <= 2 {
				let t59 = core::mem::transmute::<R<2>, [u32; 16]>(t56);
				let t60 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
				let mut t61 = [0u32; 8];
				let mut t62 = t58;
				while t62 != 0 {
					let j = t62.trailing_zeros() as usize;
					t62 &= t62 - 1;
					let t63: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
					let t64 = iee2fb2b318d67f17(l, lid0, splat(u32::MAX), ((t59[8 + j] as u64) << 32 | t59[j] as u64) as usize as *const u8, t63, t60[j]);
					t61[j] = t64;
				}
				t57 = core::mem::transmute::<[u32; 8], R<1>>(t61);
			} else {
				t57 = i43f6c8d4c7fa56ef(l, lid0, t21, t56, x0b.wrapping_add(40u64 as usize), x0i, x5);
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
					let t71 = ie520913e88edc025(l, lid0, t69, x0b, x0i, x1, x8, x2, x3, x4, t6);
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
				let t74 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t73, 88);
				let t75: R<1>;
				let t76 = bits(&t72);
				if t76.count_ones() <= 2 {
					let t77 = core::mem::transmute::<R<2>, [u32; 16]>(t74);
					let t78 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
					let mut t79 = [0u32; 8];
					let mut t80 = t76;
					while t80 != 0 {
						let j = t80.trailing_zeros() as usize;
						t80 &= t80 - 1;
						let t81 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t77[8 + j] as u64) << 32 | t77[j] as u64) as usize as *const u8, t78[j]);
						t79[j] = t81;
					}
					t75 = core::mem::transmute::<[u32; 8], R<1>>(t79);
				} else {
					t75 = i4e7f85ed6c92bde8(l, lid0, t72, t74, x1);
				}
				let t82 = splat(4u32);
				x9 = R([vceqq_u32(t75[0], t82[0])]);
				let t83 = ix_on(t72, t0);
				let t84 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t83, 88);
				let t85: R<1>;
				let t86 = bits(&t72);
				if t86.count_ones() <= 2 {
					let t87 = core::mem::transmute::<R<2>, [u32; 16]>(t84);
					let t88 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
					let mut t89 = [0u32; 8];
					let mut t90 = t86;
					while t90 != 0 {
						let j = t90.trailing_zeros() as usize;
						t90 &= t90 - 1;
						let t91 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t87[8 + j] as u64) << 32 | t87[j] as u64) as usize as *const u8, t88[j], 2u32);
						t89[j] = t91;
					}
					t85 = core::mem::transmute::<[u32; 8], R<1>>(t89);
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
						let t99 = ix_on(t97, t0);
						let t100 = ld_u64(x0b as *const u8, t99, 88);
						let t101: R<1>;
						let t102 = bits(&t97);
						if t102.count_ones() <= 2 {
							let t103 = core::mem::transmute::<R<2>, [u32; 16]>(t100);
							let t104 = core::mem::transmute::<R<1>, [u32; 8]>(x10);
							let mut t105 = [0u32; 8];
							let mut t106 = t102;
							while t106 != 0 {
								let j = t106.trailing_zeros() as usize;
								t106 &= t106 - 1;
								let t107 = i9301eb663a8d2ccb(l, lid0, splat(u32::MAX), ((t103[8 + j] as u64) << 32 | t103[j] as u64) as usize as *const u8, t104[j]);
								t105[j] = vgetq_lane_u32::<0>(t107[0]);
							}
							t101 = core::mem::transmute::<[u32; 8], R<1>>(t105);
						} else {
							t101 = ia931b8b27c609d86(l, lid0, t97, t100, x10);
						}
						t96 = R([vbslq_u32(t97[0], t101[0], t96[0])]);
					}
					{
						t96 = R([vbslq_u32(t98[0], t6[0], t96[0])]);
					}
					x11 = t96;
					let t108 = ix_on(t95, t0);
					let t109 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t108, 88);
					let t110: R<1>;
					let t111 = bits(&t95);
					if t111.count_ones() <= 2 {
						let t112 = core::mem::transmute::<R<2>, [u32; 16]>(t109);
						let t113 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
						let mut t114 = [0u32; 8];
						let mut t115 = t111;
						while t115 != 0 {
							let j = t115.trailing_zeros() as usize;
							t115 &= t115 - 1;
							let t116: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
							let t117 = iee2fb2b318d67f17(l, lid0, splat(u32::MAX), ((t112[8 + j] as u64) << 32 | t112[j] as u64) as usize as *const u8, t116, t113[j]);
							t114[j] = t117;
						}
						t110 = core::mem::transmute::<[u32; 8], R<1>>(t114);
					} else {
						t110 = i43f6c8d4c7fa56ef(l, lid0, t95, t109, x0b.wrapping_add(40u64 as usize), x0i, x5);
					}
					x12 = t110;
					let t118 = ix_on(t95, t0);
					let t119 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t118, 88);
					let t120: R<1>;
					let t121 = bits(&t95);
					if t121.count_ones() <= 2 {
						let t122 = core::mem::transmute::<R<2>, [u32; 16]>(t119);
						let t123 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
						let mut t124 = [0u32; 8];
						let mut t125 = t121;
						while t125 != 0 {
							let j = t125.trailing_zeros() as usize;
							t125 &= t125 - 1;
							let t126 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t122[8 + j] as u64) << 32 | t122[j] as u64) as usize as *const u8, t123[j]);
							t124[j] = t126;
						}
						t120 = core::mem::transmute::<[u32; 8], R<1>>(t124);
					} else {
						t120 = i4e7f85ed6c92bde8(l, lid0, t95, t119, x1);
					}
					let t127 = splat(3u32);
					let t128: R<1> = R([vceqq_u32(t120[0], t127[0])]);
					let t129: R<1> = R([vandq_u32(t95[0], t128[0])]);
					let mut t130: R<1> = t128;
					if any(&t129) {
						let t131 = ix_on(t129, t0);
						let t132 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t131, 88);
						let t133 = ix_on(t129, t0);
						let t134 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t133, 88);
						let t135 = ix_on(t129, t0);
						let t136 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t135, 88);
						let t137: R<1>;
						let t138 = bits(&t129);
						if t138.count_ones() <= 2 {
							let t139 = core::mem::transmute::<R<2>, [u32; 16]>(t134);
							let t140 = core::mem::transmute::<R<1>, [u32; 8]>(t136);
							let mut t141 = [0u32; 8];
							let mut t142 = t138;
							while t142 != 0 {
								let j = t142.trailing_zeros() as usize;
								t142 &= t142 - 1;
								let t143 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t139[8 + j] as u64) << 32 | t139[j] as u64) as usize as *const u8, t140[j], 2u32);
								t141[j] = t143;
							}
							t137 = core::mem::transmute::<[u32; 8], R<1>>(t141);
						} else {
							t137 = i5eb6b67aede8ef98(l, lid0, t129, t134, t136, t19);
						}
						let t144: R<1> = R([t137[0]]);
						let t145 = t132 + cat_w(t144, Z1);
						let t146 = lda_u32(t145, t129);
						let t147 = splat(0i32 as u32);
						let t148: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t146[0]), vreinterpretq_s32_u32(t147[0]))]);
						t130 = R([vbslq_u32(t129[0], t148[0], t130[0])]);
					}
					x13 = t130;
					let t149 = id1b14b18bca27f73(l, lid0, t95, x0b, x0i, x1, x5, x7);
					let t150 = bits(&t95);
					if t150.count_ones() <= 2 {
						let t151 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
						let t152 = core::mem::transmute::<R<1>, [u32; 8]>(x12);
						let mut t153 = t150;
						while t153 != 0 {
							let j = t153.trailing_zeros() as usize;
							t153 &= t153 - 1;
							let t154: *const u8 = ((t149.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200));
							i8e574a2edd9c500c(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t154, t151[j], t152[j]);
						}
					} else {
						let t155 = iota(0u32);
						let t156: R<1> = R([vmulq_u32(t155[0], vdupq_n_u32(200))]);
						let t157: R<1> = R([vmulhiq_u32(t155[0], vdupq_n_u32(200))]);
						let t158 = cat_w(lo(t156), lo(t157));
						let t159 = splat64((t149.as_ptr() as *const u8) as usize as u64) + t158;
						let t160 = cat_w(lo(t159), hi(t159));
						ied402825c99d5578(l, lid0, t95, x0b, x0i, t160, x5, x12);
					}
					x15 = i740320eb72c95b90(l, lid0, t95, t149.as_ptr() as *const u8, 0u32);
					let mut t161 = t95;
					loop {
						let t162: R<1> = R([vcneq_u32(x15[0], t7[0])]);
						t161 = R([vandq_u32(t161[0], t162[0])]);
						if !any(&t161) { break; }
						let mut t163 = Z1;
						let t164: R<1> = R([vandq_u32(t161[0], x9[0])]);
						let mut t165: R<1> = x9;
						if any(&t164) {
							let t166: R<1> = R([vcgeq_u32(x15[0], x11[0])]);
							let t167: R<1> = R([vbicq_u32(t164[0], t166[0])]);
							let mut t168: R<1> = t166;
							if any(&t167) {
								let t169 = ix_on(t167, t0);
								let t170 = ld_u64(x0b as *const u8, t169, 88);
								let t171 = idef096152e91649b(l, lid0, t167, t170, x10, x15);
								let t172: R<1> = R([vmvnq_u32(t171[0])]);
								t168 = R([vbslq_u32(t167[0], t172[0], t168[0])]);
							}
							t165 = R([vbslq_u32(t164[0], t168[0], t165[0])]);
						}
						let t173: R<1> = R([vandq_u32(t161[0], t165[0])]);
						if any(&t173) {
							t163 = R([vorrq_u32(t163[0], t173[0])]);
						}
						let t174: R<1> = R([vbicq_u32(vandq_u32(t161[0], live[0]), t163[0])]);
						if any(&t174) {
							let t175 = ibed51bb947383449(l, lid0, t174, x0b, x0i, x1, x5, x7, x15);
							let t176: R<1> = R([vmvnq_u32(t175[0])]);
							let t177: R<1> = R([vandq_u32(t174[0], t176[0])]);
							if any(&t177) {
								t163 = R([vorrq_u32(t163[0], t177[0])]);
							}
							let t178: R<1> = R([vbicq_u32(vandq_u32(t174[0], live[0]), t163[0])]);
							if any(&t178) {
								let t179: R<1> = R([vcneq_u32(x12[0], t7[0])]);
								let t180: R<1> = R([vandq_u32(t178[0], t179[0])]);
								let mut t181: R<1> = t179;
								if any(&t180) {
									let t182 = ix_on(t180, t0);
									let t183 = ld_u64(x0b as *const u8, t182, 88);
									let t184 = ix_on(t180, t0);
									let t185 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t184, 88);
									let t186 = id588d4b625d43c27(l, lid0, t180, t183, t185, x0b.wrapping_add(40u64 as usize), x0i, x5, x12, x7, x15, x13);
									let t187: R<1> = R([vmvnq_u32(t186[0])]);
									t181 = R([vbslq_u32(t180[0], t187[0], t181[0])]);
								}
								let t188: R<1> = R([vandq_u32(t178[0], t181[0])]);
								if any(&t188) {
									t163 = R([vorrq_u32(t163[0], t188[0])]);
								}
								let t189: R<1> = R([vbicq_u32(vandq_u32(t178[0], live[0]), t163[0])]);
								if any(&t189) {
									let t190: R<1>;
									let t191 = bits(&t189);
									if t191.count_ones() <= 2 {
										let t192 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
										let t193 = core::mem::transmute::<R<1>, [u32; 8]>(x15);
										let t194 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
										let t195 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
										let t196 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
										let mut t197 = [0u32; 8];
										let mut t198 = t191;
										while t198 != 0 {
											let j = t198.trailing_zeros() as usize;
											t198 &= t198 - 1;
											let t199 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t192[j], t193[j], 1i32, ((t194[8 + j] as u64) << 32 | t194[j] as u64) as usize as *const u8, t195[j], t196[j]);
											t197[j] = t199;
										}
										t190 = core::mem::transmute::<[u32; 8], R<1>>(t197);
									} else {
										let t200 = splat(1i32 as u32);
										t190 = i1db6f251ab9851b5(l, lid0, t189, x0b, x0i, x1, x15, t200, x3, x4, x6);
									}
									x6 = R([vbslq_u32(t189[0], t190[0], x6[0])]);
									if x2 {
										res = R([vbslq_u32(t189[0], x6[0], res[0])]);
										live = R([vbicq_u32(live[0], t189[0])]);
									}
								}
							}
						}
						let t201: R<1> = R([vandq_u32(t161[0], live[0])]);
						let t202 = i740320eb72c95b90(l, lid0, t201, t149.as_ptr() as *const u8, 0u32);
						x15 = R([vbslq_u32(t201[0], t202[0], x15[0])]);
						t161 = R([vandq_u32(t161[0], live[0])]);
					}
					let t203: R<1> = R([vandq_u32(t95[0], live[0])]);
					if any(&t203) {
						let t204: R<1> = R([vcneq_u32(x12[0], t7[0])]);
						let mut t205 = Z1;
						let t206: R<1> = R([vandq_u32(t203[0], t204[0])]);
						let t207: R<1> = R([vbicq_u32(t203[0], t204[0])]);
						if any(&t206) {
							let t208 = ie520913e88edc025(l, lid0, t206, x0b, x0i, x1, x12, x2, x3, x4, x6);
							t205 = R([vbslq_u32(t206[0], t208[0], t205[0])]);
						}
						{
							t205 = R([vbslq_u32(t207[0], x6[0], t205[0])]);
						}
						res = R([vbslq_u32(t203[0], t205[0], res[0])]);
						live = R([vbicq_u32(live[0], t203[0])]);
					}
				}
			}
		}
		if any(&live) {
			let t209 = ix_on(live, t0);
			let t210 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t209, 88);
			let t211: R<1>;
			let t212 = bits(&live);
			if t212.count_ones() <= 2 {
				let t213 = core::mem::transmute::<R<2>, [u32; 16]>(t210);
				let t214 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
				let mut t215 = [0u32; 8];
				let mut t216 = t212;
				while t216 != 0 {
					let j = t216.trailing_zeros() as usize;
					t216 &= t216 - 1;
					let t217: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
					let t218 = icdb8a3469405e6fc(l, lid0, splat(u32::MAX), ((t213[8 + j] as u64) << 32 | t213[j] as u64) as usize as *const u8, t217, t214[j]);
					t215[j] = t218;
				}
				t211 = core::mem::transmute::<[u32; 8], R<1>>(t215);
			} else {
				t211 = ie2eafda16d6e3230(l, lid0, live, t210, x0b.wrapping_add(40u64 as usize), x0i, x5);
			}
			x16 = t211;
			let t219: R<1> = R([vcneq_u32(x16[0], t7[0])]);
			let t220: R<1> = R([vandq_u32(live[0], t219[0])]);
			if any(&t220) {
				let t221: R<1>;
				let t222 = bits(&t220);
				if t222.count_ones() <= 2 {
					let t223 = core::mem::transmute::<R<1>, [u32; 8]>(x16);
					let mut t224 = [0u32; 8];
					let mut t225 = t222;
					while t225 != 0 {
						let j = t225.trailing_zeros() as usize;
						t225 &= t225 - 1;
						let t226: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
						let t227 = i652e6620f433241a(l, lid0, splat(u32::MAX), t226, t223[j]);
						t224[j] = t227;
					}
					t221 = core::mem::transmute::<[u32; 8], R<1>>(t224);
				} else {
					t221 = i9f7bdbe58f46332b(l, lid0, t220, x0b.wrapping_add(40u64 as usize), x0i, x16);
				}
				x17 = t221;
				let t228: R<1>;
				let t229 = bits(&t220);
				if t229.count_ones() <= 2 {
					let t230 = core::mem::transmute::<R<1>, [u32; 8]>(x16);
					let mut t231 = [0u32; 8];
					let mut t232 = t229;
					while t232 != 0 {
						let j = t232.trailing_zeros() as usize;
						t232 &= t232 - 1;
						let t233: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
						let t234 = if8f43676eb316925(l, lid0, splat(u32::MAX), t233, t230[j]);
						t231[j] = t234;
					}
					t228 = core::mem::transmute::<[u32; 8], R<1>>(t231);
				} else {
					t228 = i0c267048319444d5(l, lid0, t220, x0b.wrapping_add(40u64 as usize), x0i, x16);
				}
				x18 = t228;
				let t235: R<1> = R([vcgeq_u32(x17[0], x18[0])]);
				let t236: R<1> = R([vandq_u32(t220[0], t235[0])]);
				{
					res = R([vbslq_u32(t236[0], t6[0], res[0])]);
					live = R([vbicq_u32(live[0], t236[0])]);
				}
				let t237: R<1> = R([vandq_u32(t220[0], live[0])]);
				if any(&t237) {
					let t238 = ix_on(t237, t0);
					let t239 = ld_u64(x0b as *const u8, t238, 88);
					let t240: R<2>;
					let t241 = bits(&t237);
					if t241.count_ones() <= 2 {
						let t242 = core::mem::transmute::<R<2>, [u32; 16]>(t239);
						let t243 = core::mem::transmute::<R<1>, [u32; 8]>(x16);
						let mut t244 = [0u32; 16];
						let mut t245 = t241;
						while t245 != 0 {
							let j = t245.trailing_zeros() as usize;
							t245 &= t245 - 1;
							let t246: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
							let t247 = ib6fb8de835a43ea0(l, lid0, splat(u32::MAX), ((t242[8 + j] as u64) << 32 | t242[j] as u64) as usize as *const u8, t246, t243[j]);
							let t248: u64 = t247 as usize as u64;
							t244[j] = t248 as u32;
							t244[8 + j] = (t248 >> 32) as u32;
						}
						t240 = core::mem::transmute::<[u32; 16], R<2>>(t244);
					} else {
						t240 = i102499986f683236(l, lid0, t237, t239, x0b.wrapping_add(40u64 as usize), x0i, x16);
					}
					x19 = t240;
					let t249 = addrs_w(x19, t237);
					x20 = x17;
					let mut t250 = t237;
					loop {
						let t251: R<1> = R([vcltq_u32(x20[0], x18[0])]);
						t250 = R([vandq_u32(t250[0], t251[0])]);
						if !any(&t250) { break; }
						let mut t252 = Z1;
						let t253 = ix_on(t250, t0);
						let t254 = ld_u64(x0b as *const u8, t253, 88);
						let t255: R<2>;
						let t256 = bits(&t250);
						if t256.count_ones() <= 2 {
							let t257 = core::mem::transmute::<R<2>, [u32; 16]>(t254);
							let mut t258 = [0u32; 16];
							let mut t259 = t256;
							while t259 != 0 {
								let j = t259.trailing_zeros() as usize;
								t259 &= t259 - 1;
								let t260 = i3190d2aeec91e013(l, lid0, splat(u32::MAX), ((t257[8 + j] as u64) << 32 | t257[j] as u64) as usize as *const u8);
								let t261: u64 = t260 as usize as u64;
								t258[j] = t261 as u32;
								t258[8 + j] = (t261 >> 32) as u32;
							}
							t255 = core::mem::transmute::<[u32; 16], R<2>>(t258);
						} else {
							t255 = i69fd804c4ed87f4a(l, lid0, t250, t254);
						}
						i7055dc65d8783df3(l, lid0, t250, t255, 1u32);
						let t262 = i227d7224d460d9db(l, lid0, t250, x0b, x0i, x1, x19, x20);
						let t263: R<1> = R([vmvnq_u32(t262[0])]);
						let t264: R<1> = R([vandq_u32(t250[0], t263[0])]);
						if any(&t264) {
							t252 = R([vorrq_u32(t252[0], t264[0])]);
						}
						let t265: R<1> = R([vbicq_u32(vandq_u32(t250[0], live[0]), t252[0])]);
						if any(&t265) {
							let t266: R<1>;
							let t267 = bits(&t265);
							if t267.count_ones() <= 2 {
								let t268 = core::mem::transmute::<R<2>, [u32; 16]>(x19);
								let t269 = core::mem::transmute::<R<1>, [u32; 8]>(x20);
								let mut t270 = [0u32; 8];
								let mut t271 = t267;
								while t271 != 0 {
									let j = t271.trailing_zeros() as usize;
									t271 &= t271 - 1;
									let t272 = i831f1dd950df02ec(l, lid0, splat(u32::MAX), ((t268[8 + j] as u64) << 32 | t268[j] as u64) as usize as *const u8, t269[j]);
									t270[j] = t272 as u32;
								}
								t266 = core::mem::transmute::<[u32; 8], R<1>>(t270);
							} else {
								t266 = i1c16358baa90b734(l, lid0, t265, x19, x20);
							}
							let t273: R<1>;
							let t274 = bits(&t265);
							if t274.count_ones() <= 2 {
								let t275 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
								let t276 = core::mem::transmute::<R<1>, [u32; 8]>(x20);
								let t277 = core::mem::transmute::<R<1>, [u32; 8]>(t266);
								let t278 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
								let t279 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
								let t280 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
								let mut t281 = [0u32; 8];
								let mut t282 = t274;
								while t282 != 0 {
									let j = t282.trailing_zeros() as usize;
									t282 &= t282 - 1;
									let t283 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t275[j], t276[j], t277[j] as i32, ((t278[8 + j] as u64) << 32 | t278[j] as u64) as usize as *const u8, t279[j], t280[j]);
									t281[j] = t283;
								}
								t273 = core::mem::transmute::<[u32; 8], R<1>>(t281);
							} else {
								t273 = i1db6f251ab9851b5(l, lid0, t265, x0b, x0i, x1, x20, t266, x3, x4, x6);
							}
							x6 = R([vbslq_u32(t265[0], t273[0], x6[0])]);
							if x2 {
								res = R([vbslq_u32(t265[0], x6[0], res[0])]);
								live = R([vbicq_u32(live[0], t265[0])]);
							}
						}
						let t284: R<1> = R([vandq_u32(t250[0], live[0])]);
						let t285 = x20;
						x20 = R([vsubq_u32(x20[0], t284[0])]);
						t250 = R([vandq_u32(t250[0], live[0])]);
					}
					let t286: R<1> = R([vandq_u32(t237[0], live[0])]);
					if any(&t286) {
						res = R([vbslq_u32(t286[0], x6[0], res[0])]);
						live = R([vbicq_u32(live[0], t286[0])]);
					}
				}
			}
			if any(&live) {
				let t287: R<1>;
				let t288 = bits(&live);
				if t288.count_ones() <= 2 {
					let mut t289 = [0u32; 8];
					let mut t290 = t288;
					while t290 != 0 {
						let j = t290.trailing_zeros() as usize;
						t290 &= t290 - 1;
						let t291: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
						let t292 = ic95fc8ed205069ce(l, lid0, splat(u32::MAX), t291);
						t289[j] = if t292 { u32::MAX } else { 0 };
					}
					t287 = core::mem::transmute::<[u32; 8], R<1>>(t289);
				} else {
					t287 = i8e38b58981893d2e(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i);
				}
				let t293: R<1> = R([vmvnq_u32(t287[0])]);
				let t294: R<1> = R([vandq_u32(live[0], t293[0])]);
				{
					res = R([vbslq_u32(t294[0], t6[0], res[0])]);
					live = R([vbicq_u32(live[0], t294[0])]);
				}
				if any(&live) {
					let t295 = ix_on(live, t0);
					let t296 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t295, 88);
					let t297: R<1>;
					let t298 = bits(&live);
					if t298.count_ones() <= 2 {
						let t299 = core::mem::transmute::<R<2>, [u32; 16]>(t296);
						let t300 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
						let mut t301 = [0u32; 8];
						let mut t302 = t298;
						while t302 != 0 {
							let j = t302.trailing_zeros() as usize;
							t302 &= t302 - 1;
							let t303 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t299[8 + j] as u64) << 32 | t299[j] as u64) as usize as *const u8, t300[j], 2u32);
							t301[j] = t303;
						}
						t297 = core::mem::transmute::<[u32; 8], R<1>>(t301);
					} else {
						t297 = i5fc9e3d704c246fd(l, lid0, live, t296, x5, 2u32);
					}
					x21 = R([vbslq_u32(live[0], t297[0], x21[0])]);
					let t304 = ix_on(live, t0);
					let t305 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t304, 88);
					let t306: R<1>;
					let t307 = bits(&live);
					if t307.count_ones() <= 2 {
						let t308 = core::mem::transmute::<R<2>, [u32; 16]>(t305);
						let t309 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
						let mut t310 = [0u32; 8];
						let mut t311 = t307;
						while t311 != 0 {
							let j = t311.trailing_zeros() as usize;
							t311 &= t311 - 1;
							let t312 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t308[8 + j] as u64) << 32 | t308[j] as u64) as usize as *const u8, t309[j], 3u32);
							t310[j] = t312;
						}
						t306 = core::mem::transmute::<[u32; 8], R<1>>(t310);
					} else {
						t306 = i5fc9e3d704c246fd(l, lid0, live, t305, x5, 3u32);
					}
					x22 = t306;
					let t313 = ix_on(live, t0);
					let t314 = ld_u64(x0b as *const u8, t313, 88);
					let t315: R<1>;
					let t316 = bits(&live);
					if t316.count_ones() <= 2 {
						let t317 = core::mem::transmute::<R<2>, [u32; 16]>(t314);
						let t318 = core::mem::transmute::<R<1>, [u32; 8]>(x21);
						let mut t319 = [0u32; 8];
						let mut t320 = t316;
						while t320 != 0 {
							let j = t320.trailing_zeros() as usize;
							t320 &= t320 - 1;
							let t321 = i9301eb663a8d2ccb(l, lid0, splat(u32::MAX), ((t317[8 + j] as u64) << 32 | t317[j] as u64) as usize as *const u8, t318[j]);
							t319[j] = vgetq_lane_u32::<0>(t321[0]);
						}
						t315 = core::mem::transmute::<[u32; 8], R<1>>(t319);
					} else {
						t315 = ia931b8b27c609d86(l, lid0, live, t314, x21);
					}
					x23 = t315;
					let t322 = ix_on(live, t0);
					let t323 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t322, 88);
					let t324: R<1>;
					let t325 = bits(&live);
					if t325.count_ones() <= 2 {
						let t326 = core::mem::transmute::<R<2>, [u32; 16]>(t323);
						let t327 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
						let mut t328 = [0u32; 8];
						let mut t329 = t325;
						while t329 != 0 {
							let j = t329.trailing_zeros() as usize;
							t329 &= t329 - 1;
							let t330 = ia7b8c25dc87fa410(l, lid0, splat(u32::MAX), ((t326[8 + j] as u64) << 32 | t326[j] as u64) as usize as *const u8, t327[j]);
							t328[j] = if t330 { u32::MAX } else { 0 };
						}
						t324 = core::mem::transmute::<[u32; 8], R<1>>(t328);
					} else {
						t324 = i9b718872bf565273(l, lid0, live, t323, x1);
					}
					let mut t331 = Z1;
					let t332: R<1> = R([vandq_u32(live[0], t324[0])]);
					let t333: R<1> = R([vbicq_u32(live[0], t324[0])]);
					{
						let t334 = splat((-1i32) as u32);
						t331 = R([vbslq_u32(t332[0], t334[0], t331[0])]);
					}
					{
						let t335 = splat(1i32 as u32);
						t331 = R([vbslq_u32(t333[0], t335[0], t331[0])]);
					}
					x24 = t331;
					let t336: R<1>;
					let t337 = bits(&live);
					if t337.count_ones() <= 2 {
						let mut t338 = [0u32; 8];
						let mut t339 = t337;
						while t339 != 0 {
							let j = t339.trailing_zeros() as usize;
							t339 &= t339 - 1;
							let t340 = i2f3ce20c262c4bff(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)));
							t338[j] = vgetq_lane_u32::<0>(t340[0]);
						}
						t336 = core::mem::transmute::<[u32; 8], R<1>>(t338);
					} else {
						t336 = i86dfb1cfb598a9c2(l, lid0, live, x0b, x0i);
					}
					x25 = R([vbslq_u32(live[0], t336[0], x25[0])]);
					let t341: R<1>;
					let t342 = bits(&live);
					if t342.count_ones() <= 2 {
						let t343 = core::mem::transmute::<R<1>, [u32; 8]>(x24);
						let t344 = core::mem::transmute::<R<1>, [u32; 8]>(x25);
						let mut t345 = [0u32; 8];
						let mut t346 = t342;
						while t346 != 0 {
							let j = t346.trailing_zeros() as usize;
							t346 &= t346 - 1;
							let t347: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
							let t348 = i41f8e7476d06a35e(l, lid0, splat(u32::MAX), t347, t343[j] as i32, t344[j] != 0);
							t345[j] = if t348 { u32::MAX } else { 0 };
						}
						t341 = core::mem::transmute::<[u32; 8], R<1>>(t345);
					} else {
						t341 = i88ad238efce0cfa7(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, x24, x25);
					}
					x26 = t341;
					let t349: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[0])))]);
					let t350: R<1>;
					let t351 = bits(&live);
					if t351.count_ones() <= 2 {
						let t352 = core::mem::transmute::<R<1>, [u32; 8]>(t349);
						let t353 = core::mem::transmute::<R<1>, [u32; 8]>(x25);
						let mut t354 = [0u32; 8];
						let mut t355 = t351;
						while t355 != 0 {
							let j = t355.trailing_zeros() as usize;
							t355 &= t355 - 1;
							let t356: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
							let t357 = i41f8e7476d06a35e(l, lid0, splat(u32::MAX), t356, t352[j] as i32, t353[j] != 0);
							t354[j] = if t357 { u32::MAX } else { 0 };
						}
						t350 = core::mem::transmute::<[u32; 8], R<1>>(t354);
					} else {
						t350 = i88ad238efce0cfa7(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, t349, x25);
					}
					x27 = t350;
					let t358: R<1> = R([vceqq_u32(x22[0], t7[0])]);
					let t359: R<1> = R([vandq_u32(live[0], t358[0])]);
					if any(&t359) {
						let t360: R<1> = R([vceqq_u32(x21[0], t7[0])]);
						let t361: R<1> = R([vmvnq_u32(x27[0])]);
						let t362: R<1> = R([vorrq_u32(t360[0], t361[0])]);
						let t363: R<1> = R([vandq_u32(t359[0], t362[0])]);
						{
							res = R([vbslq_u32(t363[0], t6[0], res[0])]);
							live = R([vbicq_u32(live[0], t363[0])]);
						}
						let t364: R<1> = R([vandq_u32(t359[0], live[0])]);
						if any(&t364) {
							let t365 = ix_on(t364, t0);
							let t366 = ld_u64(x0b as *const u8, t365, 88);
							let t367 = i834f346c3d6670a6(l, lid0, t364, t366, x21);
							x29 = i740320eb72c95b90(l, lid0, t364, t367.as_ptr() as *const u8, 0u32);
							let mut t368 = t364;
							loop {
								let t369: R<1> = R([vcneq_u32(x29[0], t7[0])]);
								t368 = R([vandq_u32(t368[0], t369[0])]);
								if !any(&t368) { break; }
								let mut t370 = Z1;
								let t371 = ibed51bb947383449(l, lid0, t368, x0b, x0i, x1, x5, x21, x29);
								let t372: R<1> = R([vmvnq_u32(t371[0])]);
								let t373: R<1> = R([vbicq_u32(t368[0], t372[0])]);
								let mut t374: R<1> = t372;
								if any(&t373) {
									let t375 = i79e6a8b421acaf62(l, lid0, t373, x0b, x0i, x1, x5, x29, -1i32);
									let t376: R<1> = R([vmvnq_u32(t375[0])]);
									t374 = R([vbslq_u32(t373[0], t376[0], t374[0])]);
								}
								let t377: R<1> = R([vandq_u32(t368[0], t374[0])]);
								if any(&t377) {
									t370 = R([vorrq_u32(t370[0], t377[0])]);
								}
								let t378: R<1> = R([vbicq_u32(vandq_u32(t368[0], live[0]), t370[0])]);
								if any(&t378) {
									let t379: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[0])))]);
									let t380: R<1>;
									let t381 = bits(&t378);
									if t381.count_ones() <= 2 {
										let t382 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
										let t383 = core::mem::transmute::<R<1>, [u32; 8]>(x29);
										let t384 = core::mem::transmute::<R<1>, [u32; 8]>(t379);
										let t385 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
										let t386 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
										let t387 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
										let mut t388 = [0u32; 8];
										let mut t389 = t381;
										while t389 != 0 {
											let j = t389.trailing_zeros() as usize;
											t389 &= t389 - 1;
											let t390 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t382[j], t383[j], t384[j] as i32, ((t385[8 + j] as u64) << 32 | t385[j] as u64) as usize as *const u8, t386[j], t387[j]);
											t388[j] = t390;
										}
										t380 = core::mem::transmute::<[u32; 8], R<1>>(t388);
									} else {
										t380 = i1db6f251ab9851b5(l, lid0, t378, x0b, x0i, x1, x29, t379, x3, x4, x6);
									}
									x6 = R([vbslq_u32(t378[0], t380[0], x6[0])]);
									if x2 {
										res = R([vbslq_u32(t378[0], x6[0], res[0])]);
										live = R([vbicq_u32(live[0], t378[0])]);
									}
								}
								let t391: R<1> = R([vandq_u32(t368[0], live[0])]);
								let t392 = i740320eb72c95b90(l, lid0, t391, t367.as_ptr() as *const u8, 0u32);
								x29 = R([vbslq_u32(t391[0], t392[0], x29[0])]);
								t368 = R([vandq_u32(t368[0], live[0])]);
							}
							let t393: R<1> = R([vandq_u32(t364[0], live[0])]);
							if any(&t393) {
								res = R([vbslq_u32(t393[0], x6[0], res[0])]);
								live = R([vbicq_u32(live[0], t393[0])]);
							}
						}
					}
					if any(&live) {
						let t394 = ix_on(live, t0);
						let t395 = ld_u64(x0b as *const u8, t394, 88);
						let t396: R<2>;
						let t397 = bits(&live);
						if t397.count_ones() <= 2 {
							let t398 = core::mem::transmute::<R<2>, [u32; 16]>(t395);
							let mut t399 = [0u32; 16];
							let mut t400 = t397;
							while t400 != 0 {
								let j = t400.trailing_zeros() as usize;
								t400 &= t400 - 1;
								let t401 = i3190d2aeec91e013(l, lid0, splat(u32::MAX), ((t398[8 + j] as u64) << 32 | t398[j] as u64) as usize as *const u8);
								let t402: u64 = t401 as usize as u64;
								t399[j] = t402 as u32;
								t399[8 + j] = (t402 >> 32) as u32;
							}
							t396 = core::mem::transmute::<[u32; 16], R<2>>(t399);
						} else {
							t396 = i69fd804c4ed87f4a(l, lid0, live, t395);
						}
						x30 = t396;
						let t403 = addrs_w(x30, live);
						x31 = R([vbslq_u32(live[0], x23[0], x31[0])]);
						let mut t404 = Z1;
						let t405: R<1> = R([vandq_u32(live[0], x26[0])]);
						let t406: R<1> = R([vbicq_u32(live[0], x26[0])]);
						if any(&t405) {
							let t407 = ix_on(t405, t0);
							let t408 = ld_u64(x0b as *const u8, t407, 88);
							let t409: R<1>;
							let t410 = bits(&t405);
							if t410.count_ones() <= 2 {
								let t411 = core::mem::transmute::<R<2>, [u32; 16]>(t408);
								let t412 = core::mem::transmute::<R<1>, [u32; 8]>(x22);
								let mut t413 = [0u32; 8];
								let mut t414 = t410;
								while t414 != 0 {
									let j = t414.trailing_zeros() as usize;
									t414 &= t414 - 1;
									let t415 = i9301eb663a8d2ccb(l, lid0, splat(u32::MAX), ((t411[8 + j] as u64) << 32 | t411[j] as u64) as usize as *const u8, t412[j]);
									t413[j] = vgetq_lane_u32::<0>(t415[0]);
								}
								t409 = core::mem::transmute::<[u32; 8], R<1>>(t413);
							} else {
								t409 = ia931b8b27c609d86(l, lid0, t405, t408, x22);
							}
							t404 = R([vbslq_u32(t405[0], t409[0], t404[0])]);
						}
						{
							t404 = R([vbslq_u32(t406[0], x23[0], t404[0])]);
						}
						x32 = R([vbslq_u32(live[0], t404[0], x32[0])]);
						let mut t416 = live;
						loop {
							let t417: R<1> = R([vcltq_u32(x31[0], x32[0])]);
							t416 = R([vandq_u32(t416[0], t417[0])]);
							if !any(&t416) { break; }
							let mut t418 = Z1;
							i7055dc65d8783df3(l, lid0, t416, x30, 1u32);
							let t419 = ix_on(t416, t0);
							let t420 = ld_u64(x0b as *const u8, t419, 88);
							let t421 = idef096152e91649b(l, lid0, t416, t420, x22, x31);
							let t422: R<1> = R([vmvnq_u32(t421[0])]);
							let t423: R<1> = R([vbicq_u32(t416[0], t422[0])]);
							let mut t424: R<1> = t422;
							if any(&t423) {
								let t425 = ibed51bb947383449(l, lid0, t423, x0b, x0i, x1, x5, x22, x31);
								let t426: R<1> = R([vmvnq_u32(t425[0])]);
								t424 = R([vbslq_u32(t423[0], t426[0], t424[0])]);
							}
							let t427: R<1> = R([vbicq_u32(t416[0], t424[0])]);
							let mut t428: R<1> = t424;
							if any(&t427) {
								let t429 = i79e6a8b421acaf62(l, lid0, t427, x0b, x0i, x1, x5, x31, 1i32);
								let t430: R<1> = R([vmvnq_u32(t429[0])]);
								t428 = R([vbslq_u32(t427[0], t430[0], t428[0])]);
							}
							let t431: R<1> = R([vandq_u32(t416[0], t428[0])]);
							if any(&t431) {
								t418 = R([vorrq_u32(t418[0], t431[0])]);
							}
							let t432: R<1> = R([vbicq_u32(vandq_u32(t416[0], live[0]), t418[0])]);
							if any(&t432) {
								let t433: R<1>;
								let t434 = bits(&t432);
								if t434.count_ones() <= 2 {
									let t435 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
									let t436 = core::mem::transmute::<R<1>, [u32; 8]>(x31);
									let t437 = core::mem::transmute::<R<1>, [u32; 8]>(x24);
									let t438 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
									let t439 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
									let t440 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
									let mut t441 = [0u32; 8];
									let mut t442 = t434;
									while t442 != 0 {
										let j = t442.trailing_zeros() as usize;
										t442 &= t442 - 1;
										let t443 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t435[j], t436[j], t437[j] as i32, ((t438[8 + j] as u64) << 32 | t438[j] as u64) as usize as *const u8, t439[j], t440[j]);
										t441[j] = t443;
									}
									t433 = core::mem::transmute::<[u32; 8], R<1>>(t441);
								} else {
									t433 = i1db6f251ab9851b5(l, lid0, t432, x0b, x0i, x1, x31, x24, x3, x4, x6);
								}
								x6 = R([vbslq_u32(t432[0], t433[0], x6[0])]);
								if x2 {
									res = R([vbslq_u32(t432[0], x6[0], res[0])]);
									live = R([vbicq_u32(live[0], t432[0])]);
								}
							}
							let t444: R<1> = R([vandq_u32(t416[0], live[0])]);
							let t445 = x31;
							x31 = R([vsubq_u32(x31[0], t444[0])]);
							t416 = R([vandq_u32(t416[0], live[0])]);
						}
						if any(&live) {
							let t446: R<1> = R([vceqq_u32(x21[0], t7[0])]);
							let t447: R<1> = R([vmvnq_u32(x27[0])]);
							let t448: R<1> = R([vorrq_u32(t446[0], t447[0])]);
							let t449: R<1> = R([vandq_u32(live[0], t448[0])]);
							{
								res = R([vbslq_u32(t449[0], x6[0], res[0])]);
								live = R([vbicq_u32(live[0], t449[0])]);
							}
							if any(&live) {
								x33 = R([vbslq_u32(live[0], x22[0], x33[0])]);
								let mut t450 = live;
								loop {
									let t451: R<1> = R([vcneq_u32(x33[0], t7[0])]);
									let t452: R<1> = R([vcneq_u32(x33[0], x21[0])]);
									let t453: R<1> = R([vandq_u32(t451[0], t452[0])]);
									t450 = R([vandq_u32(t450[0], t453[0])]);
									if !any(&t450) { break; }
									let t454 = ix_on(t450, t0);
									let t455 = ld_u64(x0b as *const u8, t454, 88);
									let t456 = i8606449c724b172b(l, lid0, t450, t455, x33);
									let t457 = iota(0u32);
									let t458 = ix_on(t450, t457);
									let t459 = ld_u32((t456.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t458, 80);
									x33 = R([vbslq_u32(t450[0], t459[0], x33[0])]);
								}
								let t460: R<1> = R([vceqq_u32(x33[0], x21[0])]);
								let t461: R<1> = R([vandq_u32(live[0], t460[0])]);
								if any(&t461) {
									x33 = x22;
									let mut t462 = t461;
									loop {
										let t463: R<1> = R([vcneq_u32(x33[0], x21[0])]);
										t462 = R([vandq_u32(t462[0], t463[0])]);
										if !any(&t462) { break; }
										let mut t464 = Z1;
										let t465 = ix_on(t462, t0);
										let t466 = ld_u64(x0b as *const u8, t465, 88);
										let t467 = i8606449c724b172b(l, lid0, t462, t466, x33);
										x35 = 0u32;
										let t468: R<1>;
										let t469 = bits(&t462);
										if t469.count_ones() <= 2 {
											let mut t470 = [0u32; 8];
											let mut t471 = t469;
											while t471 != 0 {
												let j = t471.trailing_zeros() as usize;
												t471 &= t471 - 1;
												let t472: *const u8 = ((t467.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
												let t473 = ib1c631c7e82f2595(l, lid0, splat(u32::MAX), t472);
												t470[j] = t473;
											}
											t468 = core::mem::transmute::<[u32; 8], R<1>>(t470);
										} else {
											t468 = i54e2521cc0e44927(l, lid0, t462, t467.as_ptr() as *const u8, 0u32);
										}
										x36 = t468;
										let mut t474 = t462;
										loop {
											let t475 = splat(x35);
											let t476: R<1> = R([vcltq_u32(t475[0], x36[0])]);
											t474 = R([vandq_u32(t474[0], t476[0])]);
											if !any(&t474) { break; }
											let mut t477 = Z1;
											i7055dc65d8783df3(l, lid0, t474, x30, 1u32);
											let t478 = ix_on(t474, t0);
											let t479 = ld_u64(x0b as *const u8, t478, 88);
											let t480 = splat(x35);
											x37 = i2c9da2e86d51bc89(l, lid0, t474, t479, t467.as_ptr() as *const u8, 0u32, t480);
											let t481: R<1> = R([vceqq_u32(x37[0], t7[0])]);
											let t482: R<1> = R([vcgeq_u32(x37[0], x23[0])]);
											let t483: R<1> = R([vorrq_u32(t481[0], t482[0])]);
											let t484: R<1> = R([vbicq_u32(t474[0], t483[0])]);
											let mut t485: R<1> = t483;
											if any(&t484) {
												let t486 = ix_on(t484, t0);
												let t487 = ld_u64(x0b as *const u8, t486, 88);
												let t488 = iota(0u32);
												let t489 = ix_on(t484, t488);
												let t490 = ld_u32((t467.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t489, 80);
												let t491 = idef096152e91649b(l, lid0, t484, t487, t490, x37);
												let t492: R<1> = R([vmvnq_u32(t491[0])]);
												t485 = R([vbslq_u32(t484[0], t492[0], t485[0])]);
											}
											let t493: R<1> = R([vbicq_u32(t474[0], t485[0])]);
											let mut t494: R<1> = t485;
											if any(&t493) {
												let t495 = ibed51bb947383449(l, lid0, t493, x0b, x0i, x1, x5, x21, x37);
												let t496: R<1> = R([vmvnq_u32(t495[0])]);
												t494 = R([vbslq_u32(t493[0], t496[0], t494[0])]);
											}
											let t497: R<1> = R([vbicq_u32(t474[0], t494[0])]);
											let mut t498: R<1> = t494;
											if any(&t497) {
												let t499 = i79e6a8b421acaf62(l, lid0, t497, x0b, x0i, x1, x5, x37, -1i32);
												let t500: R<1> = R([vmvnq_u32(t499[0])]);
												t498 = R([vbslq_u32(t497[0], t500[0], t498[0])]);
											}
											let t501: R<1> = R([vandq_u32(t474[0], t498[0])]);
											if any(&t501) {
												t477 = R([vorrq_u32(t477[0], t501[0])]);
											}
											let t502: R<1> = R([vbicq_u32(vandq_u32(t474[0], live[0]), t477[0])]);
											if any(&t502) {
												let t503: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[0])))]);
												let t504: R<1>;
												let t505 = bits(&t502);
												if t505.count_ones() <= 2 {
													let t506 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
													let t507 = core::mem::transmute::<R<1>, [u32; 8]>(x37);
													let t508 = core::mem::transmute::<R<1>, [u32; 8]>(t503);
													let t509 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
													let t510 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
													let t511 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
													let mut t512 = [0u32; 8];
													let mut t513 = t505;
													while t513 != 0 {
														let j = t513.trailing_zeros() as usize;
														t513 &= t513 - 1;
														let t514 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t506[j], t507[j], t508[j] as i32, ((t509[8 + j] as u64) << 32 | t509[j] as u64) as usize as *const u8, t510[j], t511[j]);
														t512[j] = t514;
													}
													t504 = core::mem::transmute::<[u32; 8], R<1>>(t512);
												} else {
													t504 = i1db6f251ab9851b5(l, lid0, t502, x0b, x0i, x1, x37, t503, x3, x4, x6);
												}
												x6 = R([vbslq_u32(t502[0], t504[0], x6[0])]);
												if x2 {
													res = R([vbslq_u32(t502[0], x6[0], res[0])]);
													live = R([vbicq_u32(live[0], t502[0])]);
												}
											}
											let t515: R<1> = R([vandq_u32(t474[0], live[0])]);
											let t516 = x35;
											x35 = x35.wrapping_add(1u32);
											t474 = R([vandq_u32(t474[0], live[0])]);
										}
										let t517: R<1> = R([vbicq_u32(vandq_u32(t462[0], live[0]), t464[0])]);
										if any(&t517) {
											let t518 = iota(0u32);
											let t519 = ix_on(t517, t518);
											let t520 = ld_u32((t467.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t519, 80);
											x33 = R([vbslq_u32(t517[0], t520[0], x33[0])]);
										}
										let t521: R<1> = R([vandq_u32(t462[0], live[0])]);
										t462 = R([vandq_u32(t462[0], live[0])]);
									}
									let t522: R<1> = R([vandq_u32(t461[0], live[0])]);
									if any(&t522) {
										res = R([vbslq_u32(t522[0], x6[0], res[0])]);
										live = R([vbicq_u32(live[0], t522[0])]);
									}
								}
								if any(&live) {
									x38 = 0u32;
									let mut t523 = live;
									loop {
										let t524 = splat(x38);
										let t525: R<1> = R([vcltq_u32(t524[0], x23[0])]);
										t523 = R([vandq_u32(t523[0], t525[0])]);
										if !any(&t523) { break; }
										let mut t526 = Z1;
										i7055dc65d8783df3(l, lid0, t523, x30, 1u32);
										let t527 = ix_on(t523, t0);
										let t528 = ld_u64(x0b as *const u8, t527, 88);
										let t529 = splat(x38);
										let t530 = idef096152e91649b(l, lid0, t523, t528, x21, t529);
										let t531: R<1> = R([vmvnq_u32(t530[0])]);
										let t532: R<1> = R([vbicq_u32(t523[0], t531[0])]);
										let mut t533: R<1> = t531;
										if any(&t532) {
											let t534 = ix_on(t532, t0);
											let t535 = ld_u64(x0b as *const u8, t534, 88);
											let t536 = splat(x38);
											let t537 = idef096152e91649b(l, lid0, t532, t535, x22, t536);
											t533 = R([vbslq_u32(t532[0], t537[0], t533[0])]);
										}
										let t538: R<1> = R([vbicq_u32(t523[0], t533[0])]);
										let mut t539: R<1> = t533;
										if any(&t538) {
											let t540 = splat(x38);
											let t541 = ibed51bb947383449(l, lid0, t538, x0b, x0i, x1, x5, x21, t540);
											let t542: R<1> = R([vmvnq_u32(t541[0])]);
											t539 = R([vbslq_u32(t538[0], t542[0], t539[0])]);
										}
										let t543: R<1> = R([vbicq_u32(t523[0], t539[0])]);
										let mut t544: R<1> = t539;
										if any(&t543) {
											let t545 = splat(x38);
											let t546 = i79e6a8b421acaf62(l, lid0, t543, x0b, x0i, x1, x5, t545, -1i32);
											let t547: R<1> = R([vmvnq_u32(t546[0])]);
											t544 = R([vbslq_u32(t543[0], t547[0], t544[0])]);
										}
										let t548: R<1> = R([vandq_u32(t523[0], t544[0])]);
										if any(&t548) {
											t526 = R([vorrq_u32(t526[0], t548[0])]);
										}
										let t549: R<1> = R([vbicq_u32(vandq_u32(t523[0], live[0]), t526[0])]);
										if any(&t549) {
											let t550: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[0])))]);
											let t551: R<1>;
											let t552 = bits(&t549);
											if t552.count_ones() <= 2 {
												let t553 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
												let t554 = core::mem::transmute::<R<1>, [u32; 8]>(t550);
												let t555 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
												let t556 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
												let t557 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
												let mut t558 = [0u32; 8];
												let mut t559 = t552;
												while t559 != 0 {
													let j = t559.trailing_zeros() as usize;
													t559 &= t559 - 1;
													let t560 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t553[j], x38, t554[j] as i32, ((t555[8 + j] as u64) << 32 | t555[j] as u64) as usize as *const u8, t556[j], t557[j]);
													t558[j] = t560;
												}
												t551 = core::mem::transmute::<[u32; 8], R<1>>(t558);
											} else {
												let t561 = splat(x38);
												t551 = i1db6f251ab9851b5(l, lid0, t549, x0b, x0i, x1, t561, t550, x3, x4, x6);
											}
											x6 = R([vbslq_u32(t549[0], t551[0], x6[0])]);
											if x2 {
												res = R([vbslq_u32(t549[0], x6[0], res[0])]);
												live = R([vbicq_u32(live[0], t549[0])]);
											}
										}
										let t562: R<1> = R([vandq_u32(t523[0], live[0])]);
										let t563 = x38;
										x38 = x38.wrapping_add(1u32);
										t523 = R([vandq_u32(t523[0], live[0])]);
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

/// `atoms_end`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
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

/// `clif_f16_ld`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifdf990ae77f4e02b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	res = i026e828e67d22b49(l, lid0, live, x0, x2, x3, x4);
	return res;
}

/// `ukl_sg_sum_native`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifdfcf46e126f7f02(l: &Launch, lid0: u32, k: R<1>, x0: R<1>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = bits(&live);
	let t1 = core::mem::transmute::<R<1>, [u32; 8]>(x0);
	let mut t2: u32 = 0;
	for j in 0..8 { if (t0 >> j) & 1 != 0 { let (r, x) = (t2, t1[j] as u32); t2 = r.wrapping_add(x); } }
	res = t2 as u32;
	return res;
}

/// `atom_mix`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ife2bf14dc6f25c97(l: &Launch, lid0: u32, k: R<1>, mut x0: u64, x1: u64) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	x0 = (x0 ^ x1).wrapping_mul(11400714819323198485u64);
	res = x0 ^ x0.wrapping_shr(29u64 as u32);
	return res;
}

/// `rr_view`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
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
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ife56772a4ee966b6(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `state_owner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff259f092900a0ad(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
	let mut x4_44: u32 = 0;
	let mut x4_48: u32 = 0;
	let mut x4_52: u32 = 0;
	let mut x3 = Z1;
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
		let t3 = i0b6c449cdedff4b9(l, lid0, t0, x0, x3);
		x4_44 = (t3.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
		x4_48 = (t3.as_ptr().wrapping_add(48) as *const u32).read_unaligned();
		x4_52 = (t3.as_ptr().wrapping_add(52) as *const u32).read_unaligned();
		let t4 = splat(x4_44);
		let t5: R<1> = R([vcgeq_u32(x2[0], t4[0])]);
		let t6: R<1> = R([vandq_u32(t0[0], t5[0])]);
		{
			let t7 = splat(x4_48);
			let t8: R<1> = R([vcltq_u32(x2[0], t7[0])]);
			let mut t9 = Z1;
			let t10: R<1> = R([vandq_u32(t6[0], t8[0])]);
			let t11: R<1> = R([vbicq_u32(t6[0], t8[0])]);
			{
				t9 = R([vbslq_u32(t10[0], x3[0], t9[0])]);
			}
			{
				t9 = R([vbslq_u32(t11[0], t1[0], t9[0])]);
			}
			res = R([vbslq_u32(t6[0], t9[0], res[0])]);
			live = R([vbicq_u32(live[0], t6[0])]);
		}
		let t12: R<1> = R([vandq_u32(t0[0], live[0])]);
		if any(&t12) {
			x3 = splat(x4_52);
		}
		let t13: R<1> = R([vandq_u32(t0[0], live[0])]);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t14 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t14[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `clif_f16_size`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff269e26c8f9e34e(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>) -> R<1> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z1;
	x3 = ida58100b7d8436d2(l, lid0, live, x0, x1, x2);
	let t0 = splat(1u32);
	let t1: R<1> = R([vandq_u32(x3[0], t0[0])]);
	let t2 = ne64(cat_w(t1, Z1), splat64(0u64));
	let mut t3 = Z1;
	let t4: R<1> = R([vandq_u32(live[0], t2[0])]);
	let t5: R<1> = R([vbicq_u32(live[0], t2[0])]);
	{
		t3 = R([vbslq_u32(t4[0], t0[0], t3[0])]);
	}
	if any(&t5) {
		let t6 = shr64(x3, 1u64 as u32);
		let t7: R<1> = R([t6[0]]);
		let t8: R<1>;
		let t9 = bits(&t5);
		if t9.count_ones() <= 2 {
			let t10 = core::mem::transmute::<R<1>, [u32; 8]>(t7);
			let mut t11 = [0u32; 8];
			let mut t12 = t9;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = ic4e8f11043595ce3(l, lid0, splat(u32::MAX), t10[j], 1u32);
				t11[j] = t13;
			}
			t8 = core::mem::transmute::<[u32; 8], R<1>>(t11);
		} else {
			t8 = i1ffe33dbef75b232(l, lid0, t5, t7, t0);
		}
		t3 = R([vbslq_u32(t5[0], t8[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `consolidate_sort_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff48137593b1d884(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i815b680a5681f277(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i815b680a5681f277(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `stat_max`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff5b739eb61316d8(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 24u32.wrapping_mul(x0.checked_div(1024u32).unwrap_or(0).wrapping_add(1u32));
	return res;
}

/// `rel_get`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff84610868c66a6c(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = icb50dad11b4d16d0(l, lid0, live, x0, 0u32, x1, x2, 0u64);
	return res;
}

/// `ukl_mask64`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff8cac079a8055fb(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	let t0: u64;
	if ((x0) >= (64u32)) {
		t0 = !0u64;
	} else {
		t0 = 1u64.wrapping_shl((x0 as u64) as u32).wrapping_sub(1u64);
	}
	res = t0;
	return res;
}

/// `delta_net_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff9882b37294cfe0(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x9] = [Z1; 4];
	let [mut x3, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = splat64(2611923443488327891u64);
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = iota(x1i);
		let t2 = ix_on(t0, t1);
		let t3 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t2, 80);
		let t4 = splat(x4);
		let t5: R<1> = R([vcltq_u32(t4[0], t3[0])]);
		t0 = R([vandq_u32(t0[0], t5[0])]);
		if !any(&t0) { break; }
		let t6 = splat(x4);
		let t7 = ie6dfbb56dc12d7be(l, lid0, t0, x1b, x1i, x2, t6);
		let t8: R<2>;
		let t9 = bits(&t0);
		if t9.count_ones() <= 2 {
			let t10 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
			let t11 = core::mem::transmute::<R<2>, [u32; 16]>(t7);
			let mut t12 = [0u32; 16];
			let mut t13 = t9;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = iaf83e601bf64e9f9(l, lid0, splat(u32::MAX), 0u64 as u64 as usize as *const u8, 0u32, (t10[8 + j] as u64) << 32 | t10[j] as u64, (t11[8 + j] as u64) << 32 | t11[j] as u64);
				let t15: u64 = t14;
				t12[j] = t15 as u32;
				t12[8 + j] = (t15 >> 32) as u32;
			}
			t8 = core::mem::transmute::<[u32; 16], R<2>>(t12);
		} else {
			let t16 = splat64(0u64);
			t8 = i9746db4fcee249a6(l, lid0, t0, t16, 0u32, x3, t7);
		}
		x3 = R(core::array::from_fn(|r| vbslq_u32(t0[0], t8[r], x3[r])));
		let t17: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t18 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t19 = splat64(0u64);
	let t20 = splat64(24301u64);
	x3 = i9746db4fcee249a6(l, lid0, live, t19, 0u32, x3, t20);
	let t21 = iota(x0i);
	let t22 = ix_on(live, t21);
	let t23 = ld_u64(x0b as *const u8, t22, 80);
	x5 = i57147dbb4485bbdb(l, lid0, live, t23);
	let t24 = addrs_w(x5, live);
	let t25 = ix_on(live, t21);
	let t26 = ld_u64(x0b as *const u8, t25, 80);
	let t27 = t26 + splat64(632u64);
	x6 = lda_u32(t27, live);
	let t28: R<1> = R([x3[0]]);
	x7 = R([vandq_u32(t28[0], x6[0])]);
	let mut t29 = live;
	loop {
		let t30 = splat(if true { u32::MAX } else { 0 });
		t29 = R([vandq_u32(t29[0], t30[0])]);
		if !any(&t29) { break; }
		let t31: R<1> = R([vshlq_n_u32::<2>(x7[0])]);
		let t32: R<1> = R([vshrq_n_u32::<30>(x7[0])]);
		let t33 = cat_w(t31, t32);
		let t34 = x5 + t33;
		let t35: R<1>;
		let t36 = bits(&t29);
		if t36.count_ones() <= 2 {
			let t37 = core::mem::transmute::<R<2>, [u32; 16]>(t34);
			let mut t38 = [0u32; 8];
			let mut t39 = t36;
			while t39 != 0 {
				let j = t39.trailing_zeros() as usize;
				t39 &= t39 - 1;
				let t40 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t37[8 + j] as u64) << 32 | t37[j] as u64) as u64 as usize as *const u8);
				t38[j] = t40;
			}
			t35 = core::mem::transmute::<[u32; 8], R<1>>(t38);
		} else {
			t35 = i37864869d0862691(l, lid0, t29, t34);
		}
		x8 = t35;
		let t41 = Z1;
		let t42: R<1> = R([vceqq_u32(x8[0], t41[0])]);
		let t43: R<1> = R([vandq_u32(t29[0], t42[0])]);
		{
			let t44 = splat(0i32 as u32);
			res = R([vbslq_u32(t43[0], t44[0], res[0])]);
			live = R([vbicq_u32(live[0], t43[0])]);
		}
		let t45: R<1> = R([vandq_u32(t29[0], live[0])]);
		if any(&t45) {
			x9 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			x10 = 0u32;
			let mut t46 = t45;
			loop {
				let t47 = iota(x1i);
				let t48 = ix_on(t46, t47);
				let t49 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t48, 80);
				let t50 = splat(x10);
				let t51: R<1> = R([vcltq_u32(t50[0], t49[0])]);
				let t52: R<1> = R([vandq_u32(t51[0], x9[0])]);
				t46 = R([vandq_u32(t46[0], t52[0])]);
				if !any(&t46) { break; }
				let t53 = ix_on(t46, t21);
				let t54 = ld_u64(x0b as *const u8, t53, 80);
				let t55 = splat(1u32);
				let t56: R<1> = R([vsubq_u32(x8[0], t55[0])]);
				let t57: R<2>;
				let t58 = bits(&t46);
				if t58.count_ones() <= 2 {
					let t59 = core::mem::transmute::<R<2>, [u32; 16]>(t54);
					let t60 = core::mem::transmute::<R<1>, [u32; 8]>(t56);
					let mut t61 = [0u32; 16];
					let mut t62 = t58;
					while t62 != 0 {
						let j = t62.trailing_zeros() as usize;
						t62 &= t62 - 1;
						let t63 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t59[8 + j] as u64) << 32 | t59[j] as u64) as usize as *const u8, t60[j], x10);
						let t64: u64 = t63 as u64;
						t61[j] = t64 as u32;
						t61[8 + j] = (t64 >> 32) as u32;
					}
					t57 = core::mem::transmute::<[u32; 16], R<2>>(t61);
				} else {
					let t65 = splat(x10);
					t57 = ida10d64194e4ab8c(l, lid0, t46, t54, t56, t65);
				}
				let t66 = splat(x10);
				let t67 = ie6dfbb56dc12d7be(l, lid0, t46, x1b, x1i, x2, t66);
				let t68 = eq64(t57, t67);
				x9 = R([vbslq_u32(t46[0], t68[0], x9[0])]);
				let t69: R<1> = R([vandq_u32(t46[0], live[0])]);
				let t70 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			let t71: R<1> = R([vandq_u32(t45[0], x9[0])]);
			if any(&t71) {
				let t72 = ix_on(t71, t21);
				let t73 = ld_u64(x0b as *const u8, t72, 80);
				let t74: R<1>;
				let t75 = bits(&t71);
				if t75.count_ones() <= 2 {
					let t76 = core::mem::transmute::<R<2>, [u32; 16]>(t73);
					let t77 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
					let mut t78 = [0u32; 8];
					let mut t79 = t75;
					while t79 != 0 {
						let j = t79.trailing_zeros() as usize;
						t79 &= t79 - 1;
						let t80 = i97e47de068cd17ae(l, lid0, splat(u32::MAX), ((t76[8 + j] as u64) << 32 | t76[j] as u64) as usize as *const u8, t77[j]);
						t78[j] = t80 as u32;
					}
					t74 = core::mem::transmute::<[u32; 8], R<1>>(t78);
				} else {
					t74 = icf1759c879d72208(l, lid0, t71, t73, x7);
				}
				res = R([vbslq_u32(t71[0], t74[0], res[0])]);
				live = R([vbicq_u32(live[0], t71[0])]);
			}
		}
		let t81: R<1> = R([vandq_u32(t29[0], live[0])]);
		let t82 = splat(1u32);
		let t83: R<1> = R([vaddq_u32(x7[0], t82[0])]);
		x7 = R([vandq_u32(t83[0], x6[0])]);
		t29 = R([vandq_u32(t29[0], live[0])]);
	}
	res
}

/// `sk_group_add_own_rows`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iffa7858e852c7994(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32) {
	let mut x5: u32 = 0;
	let mut live = k;
	x5 = x3;
	loop {
		if !(x5 < x4) { break; }
		let t0 = i7d4b505f1daedcf6(l, lid0, live, x1, x5, x2);
		i365bc05819eaba37(l, lid0, live, x0, t0, 1u64);
		let t1 = x5;
		x5 = x5.wrapping_add(1u32);
	}
}

/// `probe_bound`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iffc3b03e6e8b9fa5(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<1> {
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
		let t9 = i8606449c724b172b(l, lid0, t3, t8, x2);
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
						let t105 = i485640264fbfc78d(l, lid0, t91, t104, t9.as_ptr() as *const u8, 0u32, t97, t99);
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
							let t119 = if46f2e325768bb54(l, lid0, t108, t118, t9.as_ptr() as *const u8, 0u32, t113);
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
						let t144: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
						let t145: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
						let t146 = cat_w(lo(t144), lo(t145));
						let t147 = splat64(x0b as usize as u64) + t146;
						let t148 = cat_w(lo(t147), hi(t147));
						t138 = ica8b8c72f8ba672b(l, lid0, t136, t148, x4);
					}
					let t149: R<1> = R([vmvnq_u32(t138[0])]);
					t137 = R([vbslq_u32(t136[0], t149[0], t137[0])]);
				}
				let t150: R<1> = R([vandq_u32(t132[0], t137[0])]);
				if any(&t150) {
					t6 = R([vorrq_u32(t6[0], t150[0])]);
				}
				let t151: R<1> = R([vbicq_u32(vandq_u32(t132[0], live[0]), t6[0])]);
				if any(&t151) {
					let t152: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
					let t153: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
					let t154 = cat_w(lo(t152), lo(t153));
					let t155 = splat64(x0b as usize as u64) + t154;
					let t156 = cat_w(lo(t155), hi(t155));
					let t157 = idb31d9144a9a6af4(l, lid0, t151, t156, t9.as_ptr() as *const u8, 0u32);
					let t158: R<1> = R([vandq_u32(t151[0], t157[0])]);
					if any(&t158) {
						let t159 = ix_on(t158, t1);
						let t160 = ld_u32(x0b.wrapping_add(164u64 as usize) as *const u8, t159, 200);
						let t161 = ix_on(t158, t1);
						let t162 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t161, 200);
						let t163: R<1> = R([vsubq_u32(t160[0], t162[0])]);
						let t164: R<1> = R([vaddq_u32(x1[0], t163[0])]);
						x1 = R([vbslq_u32(t158[0], t164[0], x1[0])]);
						t6 = R([vorrq_u32(t6[0], t158[0])]);
					}
					let t165: R<1> = R([vbicq_u32(vandq_u32(t151[0], live[0]), t6[0])]);
					if any(&t165) {
						let t166 = ix_on(t165, t1);
						let t167 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t166, 200);
						let t168: R<1> = R([vceqq_u32(t167[0], t0[0])]);
						let t169: R<1> = R([vandq_u32(t165[0], t168[0])]);
						if any(&t169) {
							let t170: R<1> = R([vaddq_u32(x1[0], x5[0])]);
							x1 = R([vbslq_u32(t169[0], t170[0], x1[0])]);
							t6 = R([vorrq_u32(t6[0], t169[0])]);
						}
						let t171: R<1> = R([vbicq_u32(vandq_u32(t165[0], live[0]), t6[0])]);
						if any(&t171) {
							x10 = t0;
							let mut t172 = t171;
							loop {
								let t173 = ix_on(t172, t1);
								let t174 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t173, 200);
								let t175: R<1> = R([vcltq_u32(x10[0], t174[0])]);
								let t176 = ix_on(t172, t10);
								let t177 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(56u64 as usize) as *const u8, t176, 80);
								let t178: R<1> = R([vcltq_u32(x10[0], t177[0])]);
								let t179: R<1> = R([vandq_u32(t175[0], t178[0])]);
								let t180: R<1> = R([vandq_u32(t172[0], t179[0])]);
								let mut t181: R<1> = t179;
								if any(&t180) {
									let t182 = ix_on(t180, t10);
									let t183 = ld_u64((t9.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t182, 80);
									let t184: R<1> = R([x10[0]]);
									let t185 = t183 + cat_w(t184, Z1);
									let t186 = lda_u8(t185, t180);
									let t187: R<1>;
									let t188 = bits(&t180);
									if t188.count_ones() <= 2 {
										let t189 = core::mem::transmute::<R<1>, [u32; 8]>(x10);
										let mut t190 = [0u32; 8];
										let mut t191 = t188;
										while t191 != 0 {
											let j = t191.trailing_zeros() as usize;
											t191 &= t191 - 1;
											let t192 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t189[j]);
											t190[j] = t192;
										}
										t187 = core::mem::transmute::<[u32; 8], R<1>>(t190);
									} else {
										let t193: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
										let t194: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
										let t195 = cat_w(lo(t193), lo(t194));
										let t196 = splat64(x0b as usize as u64) + t195;
										let t197 = cat_w(lo(t196), hi(t196));
										t187 = i046cb95311d890c8(l, lid0, t180, t197, x10);
									}
									let t198: R<1> = R([vceqq_u32(t186[0], t187[0])]);
									t181 = R([vbslq_u32(t180[0], t198[0], t181[0])]);
								}
								t172 = R([vandq_u32(t172[0], t181[0])]);
								if !any(&t172) { break; }
								let t199 = x10;
								x10 = R([vsubq_u32(x10[0], t172[0])]);
							}
							let t200 = ix_on(t171, t1);
							let t201 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t200, 200);
							let t202: R<1> = R([vceqq_u32(x10[0], t201[0])]);
							let t203: R<1> = R([vandq_u32(t171[0], t202[0])]);
							if any(&t203) {
								let t204 = ix_on(t203, t10);
								x11 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t204, 80);
								let t205 = ix_on(t203, t10);
								x12 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t205, 80);
								let mut t206 = t203;
								loop {
									let t207: R<1> = R([vcltq_u32(x11[0], x12[0])]);
									t206 = R([vandq_u32(t206[0], t207[0])]);
									if !any(&t206) { break; }
									let t208: R<1> = R([vaddq_u32(x11[0], x12[0])]);
									x13 = R([vshlq_u32(t208[0], vdupq_n_s32(-1))]);
									let t209: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
									let t210: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
									let t211 = cat_w(lo(t209), lo(t210));
									let t212 = splat64(x0b as usize as u64) + t211;
									let t213 = cat_w(lo(t212), hi(t212));
									let t214 = i485640264fbfc78d(l, lid0, t206, t213, t9.as_ptr() as *const u8, 0u32, x13, x10);
									let t215 = splat(0i32 as u32);
									let t216: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t214[0]), vreinterpretq_s32_u32(t215[0]))]);
									let t217: R<1> = R([vandq_u32(t206[0], t216[0])]);
									{
										let t218 = splat(1u32);
										let t219: R<1> = R([vaddq_u32(x13[0], t218[0])]);
										x11 = R([vbslq_u32(t217[0], t219[0], x11[0])]);
									}
									let t220: R<1> = R([vbicq_u32(t206[0], t216[0])]);
									{
										x12 = R([vbslq_u32(t220[0], x13[0], x12[0])]);
									}
								}
								x14 = x11;
								let t221 = ix_on(t203, t10);
								x12 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t221, 80);
								let mut t222 = t203;
								loop {
									let t223: R<1> = R([vcltq_u32(x11[0], x12[0])]);
									t222 = R([vandq_u32(t222[0], t223[0])]);
									if !any(&t222) { break; }
									let t224: R<1> = R([vaddq_u32(x11[0], x12[0])]);
									x15 = R([vshlq_u32(t224[0], vdupq_n_s32(-1))]);
									let t225: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
									let t226: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
									let t227 = cat_w(lo(t225), lo(t226));
									let t228 = splat64(x0b as usize as u64) + t227;
									let t229 = cat_w(lo(t228), hi(t228));
									let t230 = i485640264fbfc78d(l, lid0, t222, t229, t9.as_ptr() as *const u8, 0u32, x15, x10);
									let t231 = splat(0i32 as u32);
									let t232: R<1> = R([vcleq_s32(vreinterpretq_s32_u32(t230[0]), vreinterpretq_s32_u32(t231[0]))]);
									let t233: R<1> = R([vandq_u32(t222[0], t232[0])]);
									{
										let t234 = splat(1u32);
										let t235: R<1> = R([vaddq_u32(x15[0], t234[0])]);
										x11 = R([vbslq_u32(t233[0], t235[0], x11[0])]);
									}
									let t236: R<1> = R([vbicq_u32(t222[0], t232[0])]);
									{
										x12 = R([vbslq_u32(t236[0], x15[0], x12[0])]);
									}
								}
								let t237: R<1> = R([vsubq_u32(x11[0], x14[0])]);
								let t238: R<1> = R([vaddq_u32(x1[0], t237[0])]);
								x1 = R([vbslq_u32(t203[0], t238[0], x1[0])]);
								t6 = R([vorrq_u32(t6[0], t203[0])]);
							}
							let t239: R<1> = R([vbicq_u32(vandq_u32(t171[0], live[0]), t6[0])]);
							if any(&t239) {
								x16 = t4;
								x17 = 0u32;
								let t240: R<1>;
								let t241 = bits(&t239);
								if t241.count_ones() <= 2 {
									let mut t242 = [0u32; 8];
									let mut t243 = t241;
									while t243 != 0 {
										let j = t243.trailing_zeros() as usize;
										t243 &= t243 - 1;
										let t244: *const u8 = ((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
										let t245 = id58af15ebada9a13(l, lid0, splat(u32::MAX), t244);
										t242[j] = t245;
									}
									t240 = core::mem::transmute::<[u32; 8], R<1>>(t242);
								} else {
									t240 = i1d154bedb7f4de09(l, lid0, t239, t9.as_ptr() as *const u8, 0u32);
								}
								x18 = t240;
								let mut t246 = t239;
								loop {
									let t247 = splat(x17);
									let t248: R<1> = R([vcltq_u32(t247[0], x18[0])]);
									let t249: R<1> = R([vceqq_u32(x16[0], t4[0])]);
									let t250: R<1> = R([vandq_u32(t248[0], t249[0])]);
									t246 = R([vandq_u32(t246[0], t250[0])]);
									if !any(&t246) { break; }
									let mut t251 = Z1;
									let t252: R<2>;
									let t253 = bits(&t246);
									if t253.count_ones() <= 2 {
										let mut t254 = [0u32; 16];
										let mut t255 = t253;
										while t255 != 0 {
											let j = t255.trailing_zeros() as usize;
											t255 &= t255 - 1;
											let t256: *const u8 = ((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
											let t257 = i2c591d154bbbacce(l, lid0, splat(u32::MAX), t256, x17);
											let t258: u64 = t257 as usize as u64;
											t254[j] = t258 as u32;
											t254[8 + j] = (t258 >> 32) as u32;
										}
										t252 = core::mem::transmute::<[u32; 16], R<2>>(t254);
									} else {
										t252 = i8c672693af5a6bcf(l, lid0, t246, t9.as_ptr() as *const u8, 0u32, x17);
									}
									x19 = t252;
									let t259 = addrs_w(x19, t246);
									let t260 = x19 + splat64(4u64);
									let t261: [usize; 8] = core::array::from_fn(|j| t259[j].wrapping_add(4u64 as u64 as usize));
									let t262 = ldj_u32(|j| (t261[j] as *const u8) as *const u8);
									let t263 = splat(2u32);
									let t264: R<1> = R([vceqq_u32(t262[0], t263[0])]);
									let t265 = x19 + splat64(0u64);
									let t266: [usize; 8] = core::array::from_fn(|j| t259[j].wrapping_add(0u64 as u64 as usize));
									let t267 = ldj_u32(|j| (t266[j] as *const u8) as *const u8);
									let t268 = ix_on(t246, t1);
									let t269 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t268, 200);
									let t270: R<1> = R([vcgeq_u32(t267[0], t269[0])]);
									x20 = R([vandq_u32(t264[0], t270[0])]);
									x21 = 0u32;
									let mut t271 = t246;
									loop {
										let t272 = ix_on(t271, t1);
										let t273 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t272, 200);
										let t274 = splat(x21);
										let t275: R<1> = R([vcltq_u32(t274[0], t273[0])]);
										let t276: R<1> = R([vandq_u32(t275[0], x20[0])]);
										t271 = R([vandq_u32(t271[0], t276[0])]);
										if !any(&t271) { break; }
										let t277: R<1>;
										let t278 = bits(&t271);
										if t278.count_ones() <= 2 {
											let t279 = core::mem::transmute::<R<2>, [u32; 16]>(x19);
											let mut t280 = [0u32; 8];
											let mut t281 = t278;
											while t281 != 0 {
												let j = t281.trailing_zeros() as usize;
												t281 &= t281 - 1;
												let t282 = i812924939c0dbe85(l, lid0, splat(u32::MAX), ((t279[8 + j] as u64) << 32 | t279[j] as u64) as usize as *const u8, x21);
												t280[j] = t282;
											}
											t277 = core::mem::transmute::<[u32; 8], R<1>>(t280);
										} else {
											let t283 = splat(x21);
											t277 = i71630803d8011a34(l, lid0, t271, x19, t283);
										}
										let t284: R<1>;
										let t285 = bits(&t271);
										if t285.count_ones() <= 2 {
											let mut t286 = [0u32; 8];
											let mut t287 = t285;
											while t287 != 0 {
												let j = t287.trailing_zeros() as usize;
												t287 &= t287 - 1;
												let t288 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), x21);
												t286[j] = t288;
											}
											t284 = core::mem::transmute::<[u32; 8], R<1>>(t286);
										} else {
											let t289: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
											let t290: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
											let t291 = cat_w(lo(t289), lo(t290));
											let t292 = splat64(x0b as usize as u64) + t291;
											let t293 = cat_w(lo(t292), hi(t292));
											let t294 = splat(x21);
											t284 = i046cb95311d890c8(l, lid0, t271, t293, t294);
										}
										let t295: R<1> = R([vceqq_u32(t277[0], t284[0])]);
										x20 = R([vbslq_u32(t271[0], t295[0], x20[0])]);
										let t296: R<1> = R([vandq_u32(t271[0], live[0])]);
										let t297 = x21;
										x21 = x21.wrapping_add(1u32);
									}
									let t298: R<1> = R([vmvnq_u32(x20[0])]);
									let t299: R<1> = R([vandq_u32(t246[0], t298[0])]);
									if any(&t299) {
										t251 = R([vorrq_u32(t251[0], t299[0])]);
									}
									let t300: R<1> = R([vbicq_u32(vandq_u32(t246[0], live[0]), t251[0])]);
									if any(&t300) {
										let t301: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
										let t302: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
										let t303 = cat_w(lo(t301), lo(t302));
										let t304 = splat64(x0b as usize as u64) + t303;
										let t305 = cat_w(lo(t304), hi(t304));
										i2bf616801962a084(l, lid0, t300, t305, x19);
										let t306 = ix_on(t300, t1);
										let t307 = ld_u32(x0b.wrapping_add(164u64 as usize) as *const u8, t306, 200);
										let t308 = ix_on(t300, t1);
										let t309 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t308, 200);
										let t310: R<1> = R([vsubq_u32(t307[0], t309[0])]);
										x16 = R([vbslq_u32(t300[0], t310[0], x16[0])]);
									}
									let t311: R<1> = R([vandq_u32(t246[0], live[0])]);
									let t312 = x17;
									x17 = x17.wrapping_add(1u32);
								}
								let t313: R<1> = R([vceqq_u32(x16[0], t4[0])]);
								let t314 = ix_on(t239, t1);
								let t315 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t314, 200);
								let t316 = splat(1u32);
								let t317: R<1> = R([vceqq_u32(t315[0], t316[0])]);
								let t318: R<1> = R([vandq_u32(t313[0], t317[0])]);
								let t319 = ix_on(t239, t10);
								let t320 = ld_u64((t9.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t319, 80);
								let t321 = ne64(t320, splat64(0u64));
								let t322: R<1> = R([vandq_u32(t318[0], t321[0])]);
								let t323 = ix_on(t239, t10);
								let t324 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t323, 80);
								let t325 = splat(2u32);
								let t326: R<1> = R([vcneq_u32(t324[0], t325[0])]);
								let t327: R<1> = R([vandq_u32(t322[0], t326[0])]);
								let t328: R<1> = R([vandq_u32(t239[0], t327[0])]);
								if any(&t328) {
									let t329 = ix_on(t328, t10);
									let t330 = ld_u64((t9.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t329, 80);
									let t331: R<1>;
									let t332 = bits(&t328);
									if t332.count_ones() <= 2 {
										let mut t333 = [0u32; 8];
										let mut t334 = t332;
										while t334 != 0 {
											let j = t334.trailing_zeros() as usize;
											t334 &= t334 - 1;
											let t335 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
											t333[j] = t335;
										}
										t331 = core::mem::transmute::<[u32; 8], R<1>>(t333);
									} else {
										let t336: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
										let t337: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
										let t338 = cat_w(lo(t336), lo(t337));
										let t339 = splat64(x0b as usize as u64) + t338;
										let t340 = cat_w(lo(t339), hi(t339));
										t331 = i046cb95311d890c8(l, lid0, t328, t340, t0);
									}
									let t341: R<2>;
									let t342 = bits(&t328);
									if t342.count_ones() <= 2 {
										let t343 = core::mem::transmute::<R<2>, [u32; 16]>(t330);
										let t344 = core::mem::transmute::<R<1>, [u32; 8]>(t331);
										let mut t345 = [0u32; 16];
										let mut t346 = t342;
										while t346 != 0 {
											let j = t346.trailing_zeros() as usize;
											t346 &= t346 - 1;
											let t347 = i82c196956b6d4d35(l, lid0, splat(u32::MAX), ((t343[8 + j] as u64) << 32 | t343[j] as u64) as usize as *const u8, t344[j]);
											let t348: u64 = t347 as usize as u64;
											t345[j] = t348 as u32;
											t345[8 + j] = (t348 >> 32) as u32;
										}
										t341 = core::mem::transmute::<[u32; 16], R<2>>(t345);
									} else {
										t341 = i041a820f3f3153ad(l, lid0, t328, t330, t331);
									}
									x22 = t341;
									let t349 = addrs_w(x22, t328);
									let t350 = ne64(x22, splat64(0u64));
									let t351: R<1> = R([vandq_u32(t328[0], t350[0])]);
									if any(&t351) {
										let t352: R<2>;
										let t353 = bits(&t351);
										if t353.count_ones() <= 2 {
											let mut t354 = [0u32; 16];
											let mut t355 = t353;
											while t355 != 0 {
												let j = t355.trailing_zeros() as usize;
												t355 &= t355 - 1;
												let t356 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
												let t357: u64 = t356 as u64;
												t354[j] = t357 as u32;
												t354[8 + j] = (t357 >> 32) as u32;
											}
											t352 = core::mem::transmute::<[u32; 16], R<2>>(t354);
										} else {
											let t358: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
											let t359: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
											let t360 = cat_w(lo(t358), lo(t359));
											let t361 = splat64(x0b as usize as u64) + t360;
											let t362 = cat_w(lo(t361), hi(t361));
											t352 = ib450a0b110bca58b(l, lid0, t351, t362, 0u32);
										}
										let t363 = i76916c19f6a6947e(l, lid0, t351, x22, t352);
										let t364 = ix_on(t351, t10);
										let t365 = ld_u32((t363.as_ptr() as *const u8) as *const u8, t364, 8);
										x23_0 = R([vbslq_u32(t351[0], t365[0], x23_0[0])]);
										let t366 = ix_on(t351, t10);
										let t367 = ld_u32((t363.as_ptr() as *const u8).wrapping_add(4) as *const u8, t366, 8);
										x23_4 = R([vbslq_u32(t351[0], t367[0], x23_4[0])]);
										let t368: R<1> = R([vsubq_u32(x23_4[0], x23_0[0])]);
										x16 = R([vbslq_u32(t351[0], t368[0], x16[0])]);
									}
								}
								x24 = 0u32;
								let t369: R<1>;
								let t370 = bits(&t239);
								if t370.count_ones() <= 2 {
									let mut t371 = [0u32; 8];
									let mut t372 = t370;
									while t372 != 0 {
										let j = t372.trailing_zeros() as usize;
										t372 &= t372 - 1;
										let t373: *const u8 = ((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
										let t374 = id58af15ebada9a13(l, lid0, splat(u32::MAX), t373);
										t371[j] = t374;
									}
									t369 = core::mem::transmute::<[u32; 8], R<1>>(t371);
								} else {
									t369 = i1d154bedb7f4de09(l, lid0, t239, t9.as_ptr() as *const u8, 0u32);
								}
								x25 = t369;
								let mut t375 = t239;
								loop {
									let t376 = splat(x24);
									let t377: R<1> = R([vcltq_u32(t376[0], x25[0])]);
									let t378: R<1> = R([vceqq_u32(x16[0], t4[0])]);
									let t379: R<1> = R([vandq_u32(t377[0], t378[0])]);
									t375 = R([vandq_u32(t375[0], t379[0])]);
									if !any(&t375) { break; }
									let mut t380 = Z1;
									let t381: R<2>;
									let t382 = bits(&t375);
									if t382.count_ones() <= 2 {
										let mut t383 = [0u32; 16];
										let mut t384 = t382;
										while t384 != 0 {
											let j = t384.trailing_zeros() as usize;
											t384 &= t384 - 1;
											let t385: *const u8 = ((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
											let t386 = i2c591d154bbbacce(l, lid0, splat(u32::MAX), t385, x24);
											let t387: u64 = t386 as usize as u64;
											t383[j] = t387 as u32;
											t383[8 + j] = (t387 >> 32) as u32;
										}
										t381 = core::mem::transmute::<[u32; 16], R<2>>(t383);
									} else {
										t381 = i8c672693af5a6bcf(l, lid0, t375, t9.as_ptr() as *const u8, 0u32, x24);
									}
									x26 = t381;
									let t388 = addrs_w(x26, t375);
									let t389 = x26 + splat64(4u64);
									let t390: [usize; 8] = core::array::from_fn(|j| t388[j].wrapping_add(4u64 as u64 as usize));
									let t391 = ldj_u32(|j| (t390[j] as *const u8) as *const u8);
									let t392: R<1> = R([vceqq_u32(t391[0], t0[0])]);
									let t393 = x26 + splat64(0u64);
									let t394: [usize; 8] = core::array::from_fn(|j| t388[j].wrapping_add(0u64 as u64 as usize));
									let t395 = ldj_u32(|j| (t394[j] as *const u8) as *const u8);
									let t396 = ix_on(t375, t1);
									let t397 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t396, 200);
									let t398: R<1> = R([vceqq_u32(t395[0], t397[0])]);
									x27 = R([vandq_u32(t392[0], t398[0])]);
									x28 = 0u32;
									let mut t399 = t375;
									loop {
										let t400 = ix_on(t399, t1);
										let t401 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t400, 200);
										let t402 = splat(x28);
										let t403: R<1> = R([vcltq_u32(t402[0], t401[0])]);
										let t404: R<1> = R([vandq_u32(t403[0], x27[0])]);
										t399 = R([vandq_u32(t399[0], t404[0])]);
										if !any(&t399) { break; }
										let t405: R<1>;
										let t406 = bits(&t399);
										if t406.count_ones() <= 2 {
											let t407 = core::mem::transmute::<R<2>, [u32; 16]>(x26);
											let mut t408 = [0u32; 8];
											let mut t409 = t406;
											while t409 != 0 {
												let j = t409.trailing_zeros() as usize;
												t409 &= t409 - 1;
												let t410 = i812924939c0dbe85(l, lid0, splat(u32::MAX), ((t407[8 + j] as u64) << 32 | t407[j] as u64) as usize as *const u8, x28);
												t408[j] = t410;
											}
											t405 = core::mem::transmute::<[u32; 8], R<1>>(t408);
										} else {
											let t411 = splat(x28);
											t405 = i71630803d8011a34(l, lid0, t399, x26, t411);
										}
										let t412: R<1>;
										let t413 = bits(&t399);
										if t413.count_ones() <= 2 {
											let mut t414 = [0u32; 8];
											let mut t415 = t413;
											while t415 != 0 {
												let j = t415.trailing_zeros() as usize;
												t415 &= t415 - 1;
												let t416 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), x28);
												t414[j] = t416;
											}
											t412 = core::mem::transmute::<[u32; 8], R<1>>(t414);
										} else {
											let t417: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
											let t418: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
											let t419 = cat_w(lo(t417), lo(t418));
											let t420 = splat64(x0b as usize as u64) + t419;
											let t421 = cat_w(lo(t420), hi(t420));
											let t422 = splat(x28);
											t412 = i046cb95311d890c8(l, lid0, t399, t421, t422);
										}
										let t423: R<1> = R([vceqq_u32(t405[0], t412[0])]);
										x27 = R([vbslq_u32(t399[0], t423[0], x27[0])]);
										let t424: R<1> = R([vandq_u32(t399[0], live[0])]);
										let t425 = x28;
										x28 = x28.wrapping_add(1u32);
									}
									let t426: R<1> = R([vmvnq_u32(x27[0])]);
									let t427: R<1> = R([vandq_u32(t375[0], t426[0])]);
									if any(&t427) {
										t380 = R([vorrq_u32(t380[0], t427[0])]);
									}
									let t428: R<1> = R([vbicq_u32(vandq_u32(t375[0], live[0]), t380[0])]);
									if any(&t428) {
										x29 = splat64(2611923443488327891u64);
										x30 = 0u32;
										let mut t429 = t428;
										loop {
											let t430 = ix_on(t429, t1);
											let t431 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t430, 200);
											let t432 = splat(x30);
											let t433: R<1> = R([vcltq_u32(t432[0], t431[0])]);
											t429 = R([vandq_u32(t429[0], t433[0])]);
											if !any(&t429) { break; }
											let t434 = ix_on(t429, t10);
											let t435 = ld_u64((t9.as_ptr() as *const u8) as *const u8, t434, 80);
											let t436: R<2>;
											let t437 = bits(&t429);
											if t437.count_ones() <= 2 {
												let mut t438 = [0u32; 16];
												let mut t439 = t437;
												while t439 != 0 {
													let j = t439.trailing_zeros() as usize;
													t439 &= t439 - 1;
													let t440 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), x30);
													let t441: u64 = t440 as u64;
													t438[j] = t441 as u32;
													t438[8 + j] = (t441 >> 32) as u32;
												}
												t436 = core::mem::transmute::<[u32; 16], R<2>>(t438);
											} else {
												let t442: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
												let t443: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
												let t444 = cat_w(lo(t442), lo(t443));
												let t445 = splat64(x0b as usize as u64) + t444;
												let t446 = cat_w(lo(t445), hi(t445));
												t436 = ib450a0b110bca58b(l, lid0, t429, t446, x30);
											}
											let t447: R<2>;
											let t448 = bits(&t429);
											if t448.count_ones() <= 2 {
												let t449 = core::mem::transmute::<R<2>, [u32; 16]>(t435);
												let t450 = core::mem::transmute::<R<2>, [u32; 16]>(x29);
												let t451 = core::mem::transmute::<R<2>, [u32; 16]>(t436);
												let mut t452 = [0u32; 16];
												let mut t453 = t448;
												while t453 != 0 {
													let j = t453.trailing_zeros() as usize;
													t453 &= t453 - 1;
													let t454 = iaf83e601bf64e9f9(l, lid0, splat(u32::MAX), ((t449[8 + j] as u64) << 32 | t449[j] as u64) as usize as *const u8, 0u32, (t450[8 + j] as u64) << 32 | t450[j] as u64, (t451[8 + j] as u64) << 32 | t451[j] as u64);
													let t455: u64 = t454;
													t452[j] = t455 as u32;
													t452[8 + j] = (t455 >> 32) as u32;
												}
												t447 = core::mem::transmute::<[u32; 16], R<2>>(t452);
											} else {
												t447 = i9746db4fcee249a6(l, lid0, t429, t435, 0u32, x29, t436);
											}
											x29 = R(core::array::from_fn(|r| vbslq_u32(t429[0], t447[r], x29[r])));
											let t456: R<1> = R([vandq_u32(t429[0], live[0])]);
											let t457 = x30;
											x30 = x30.wrapping_add(1u32);
										}
										let t458 = ix_on(t428, t10);
										let t459 = ld_u64((t9.as_ptr() as *const u8) as *const u8, t458, 80);
										let t460: R<2>;
										let t461 = bits(&t428);
										if t461.count_ones() <= 2 {
											let t462 = core::mem::transmute::<R<2>, [u32; 16]>(t459);
											let t463 = core::mem::transmute::<R<2>, [u32; 16]>(x29);
											let mut t464 = [0u32; 16];
											let mut t465 = t461;
											while t465 != 0 {
												let j = t465.trailing_zeros() as usize;
												t465 &= t465 - 1;
												let t466 = i3d892b08e7df27b8(l, lid0, splat(u32::MAX), ((t462[8 + j] as u64) << 32 | t462[j] as u64) as usize as *const u8, 0u32, x24, (t463[8 + j] as u64) << 32 | t463[j] as u64);
												let t467: u64 = t466;
												t464[j] = t467 as u32;
												t464[8 + j] = (t467 >> 32) as u32;
											}
											t460 = core::mem::transmute::<[u32; 16], R<2>>(t464);
										} else {
											t460 = ic27d7adb93d375ca(l, lid0, t428, t459, 0u32, x24, x29);
										}
										let t468: R<1> = R([t460[0]]);
										x16 = R([vbslq_u32(t428[0], t468[0], x16[0])]);
									}
									let t469: R<1> = R([vandq_u32(t375[0], live[0])]);
									let t470 = x24;
									x24 = x24.wrapping_add(1u32);
								}
								let t471: R<1> = R([vceqq_u32(x16[0], t4[0])]);
								let mut t472 = Z1;
								let t473: R<1> = R([vandq_u32(t239[0], t471[0])]);
								let t474: R<1> = R([vbicq_u32(t239[0], t471[0])]);
								{
									t472 = R([vbslq_u32(t473[0], x5[0], t472[0])]);
								}
								{
									t472 = R([vbslq_u32(t474[0], x16[0], t472[0])]);
								}
								let t475: R<1> = R([vaddq_u32(x1[0], t472[0])]);
								x1 = R([vbslq_u32(t239[0], t475[0], x1[0])]);
							}
						}
					}
				}
			}
		}
		let t476: R<1> = R([vandq_u32(t3[0], live[0])]);
	}
	res = x1;
	return res;
}

/// `merge_encwords_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iffce67cb700a6c49(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_0: *const u8 = core::ptr::null();
	let mut x9_60: u32 = 0;
	let mut x9_100: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if8f9aedd80c5c525(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
	let t5 = i8529fe52b165be2c(l, lid0, live, t3, t0.as_ptr(), t4);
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

/// `text_utf8`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iffd6f69c934f0972(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1b: *const u8, x1i: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(128u32);
	let t1: R<1> = R([vcltq_u32(x0[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	if any(&t2) {
		let t3 = iota(x1i);
		let t4 = words1(t3);
		stj_u32(t2, x0, |j| (x1b as *mut u8).add(t4[j] as usize * 40));
		let t5 = splat(1u32);
		res = R([vbslq_u32(t2[0], t5[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t6 = splat(2048u32);
		let t7: R<1> = R([vcltq_u32(x0[0], t6[0])]);
		let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
		if any(&t8) {
			let t9: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))]);
			let t10 = splat(192u32);
			let t11: R<1> = R([vorrq_u32(t10[0], t9[0])]);
			let t12 = splat(63u32);
			let t13: R<1> = R([vandq_u32(x0[0], t12[0])]);
			let t14: R<1> = R([vorrq_u32(t0[0], t13[0])]);
			let t15: R<1> = R([vshlq_u32(t14[0], vdupq_n_s32((8u32 & 31) as i32))]);
			let t16: R<1> = R([vorrq_u32(t11[0], t15[0])]);
			let t17 = iota(x1i);
			let t18 = words1(t17);
			stj_u32(t8, t16, |j| (x1b as *mut u8).add(t18[j] as usize * 40));
			let t19 = splat(2u32);
			res = R([vbslq_u32(t8[0], t19[0], res[0])]);
			live = R([vbicq_u32(live[0], t8[0])]);
		}
		if any(&live) {
			let t20 = splat(65536u32);
			let t21: R<1> = R([vcltq_u32(x0[0], t20[0])]);
			let t22: R<1> = R([vandq_u32(live[0], t21[0])]);
			if any(&t22) {
				let t23: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))]);
				let t24 = splat(224u32);
				let t25: R<1> = R([vorrq_u32(t24[0], t23[0])]);
				let t26: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))]);
				let t27 = splat(63u32);
				let t28: R<1> = R([vandq_u32(t26[0], t27[0])]);
				let t29: R<1> = R([vorrq_u32(t0[0], t28[0])]);
				let t30: R<1> = R([vshlq_u32(t29[0], vdupq_n_s32((8u32 & 31) as i32))]);
				let t31: R<1> = R([vorrq_u32(t25[0], t30[0])]);
				let t32: R<1> = R([vandq_u32(x0[0], t27[0])]);
				let t33: R<1> = R([vorrq_u32(t0[0], t32[0])]);
				let t34: R<1> = R([vshlq_u32(t33[0], vdupq_n_s32((16u32 & 31) as i32))]);
				let t35: R<1> = R([vorrq_u32(t31[0], t34[0])]);
				let t36 = iota(x1i);
				let t37 = words1(t36);
				stj_u32(t22, t35, |j| (x1b as *mut u8).add(t37[j] as usize * 40));
				let t38 = splat(3u32);
				res = R([vbslq_u32(t22[0], t38[0], res[0])]);
				live = R([vbicq_u32(live[0], t22[0])]);
			}
			if any(&live) {
				let t39: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((18u32 & 31) as i32)))]);
				let t40 = splat(240u32);
				let t41: R<1> = R([vorrq_u32(t40[0], t39[0])]);
				let t42: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))]);
				let t43 = splat(63u32);
				let t44: R<1> = R([vandq_u32(t42[0], t43[0])]);
				let t45: R<1> = R([vorrq_u32(t0[0], t44[0])]);
				let t46: R<1> = R([vshlq_u32(t45[0], vdupq_n_s32((8u32 & 31) as i32))]);
				let t47: R<1> = R([vorrq_u32(t41[0], t46[0])]);
				let t48: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))]);
				let t49: R<1> = R([vandq_u32(t48[0], t43[0])]);
				let t50: R<1> = R([vorrq_u32(t0[0], t49[0])]);
				let t51: R<1> = R([vshlq_u32(t50[0], vdupq_n_s32((16u32 & 31) as i32))]);
				let t52: R<1> = R([vorrq_u32(t47[0], t51[0])]);
				let t53: R<1> = R([vandq_u32(x0[0], t43[0])]);
				let t54: R<1> = R([vorrq_u32(t0[0], t53[0])]);
				let t55: R<1> = R([vshlq_u32(t54[0], vdupq_n_s32((24u32 & 31) as i32))]);
				let t56: R<1> = R([vorrq_u32(t52[0], t55[0])]);
				let t57 = iota(x1i);
				let t58 = words1(t57);
				stj_u32(live, t56, |j| (x1b as *mut u8).add(t58[j] as usize * 40));
				let t59 = splat(4u32);
				res = R([vbslq_u32(live[0], t59[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

