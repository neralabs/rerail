//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wv_xbound`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie39f6d1e22cf09a6(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<1> {
	let mut x10: u32 = 0;
	let mut x18: u32 = 0;
	let mut x21: u32 = 0;
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x19, mut x20] = [Z1; 17];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 88);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 88);
	let t5 = i7c06c1558ed043dc(l, lid0, live, t4, x1);
	x2 = id5731f759ce68c43(l, lid0, live, t2, t5);
	let t6 = ix_on(live, t0);
	let t7 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t6, 88);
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
			let t16 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t15, 88);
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
					let t23: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
					let t24 = icdb8a3469405e6fc(l, lid0, splat(u32::MAX), ((t19[8 + j] as u64) << 32 | t19[j] as u64) as usize as *const u8, t23, t20[j]);
					t21[j] = t24;
				}
				t17 = core::mem::transmute::<[u32; 8], R<1>>(t21);
			} else {
				t17 = ie2eafda16d6e3230(l, lid0, t14, t16, x0b.wrapping_add(40u64 as usize), x0i, x2);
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
						let t32: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
						let t33 = i652e6620f433241a(l, lid0, splat(u32::MAX), t32, t29[j]);
						t30[j] = t33;
					}
					t27 = core::mem::transmute::<[u32; 8], R<1>>(t30);
				} else {
					t27 = i9f7bdbe58f46332b(l, lid0, t26, x0b.wrapping_add(40u64 as usize), x0i, x4);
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
						let t39: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
						let t40 = if8f43676eb316925(l, lid0, splat(u32::MAX), t39, t36[j]);
						t37[j] = t40;
					}
					t34 = core::mem::transmute::<[u32; 8], R<1>>(t37);
				} else {
					t34 = i0c267048319444d5(l, lid0, t26, x0b.wrapping_add(40u64 as usize), x0i, x4);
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
						let t52: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
						let t53 = ic95fc8ed205069ce(l, lid0, splat(u32::MAX), t52);
						t50[j] = if t53 { u32::MAX } else { 0 };
					}
					t48 = core::mem::transmute::<[u32; 8], R<1>>(t50);
				} else {
					t48 = i8e38b58981893d2e(l, lid0, t47, x0b.wrapping_add(40u64 as usize), x0i);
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
			let t59 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t58, 88);
			let t60 = ix_on(t57, t0);
			let t61 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t60, 88);
			let t62 = ix_on(t57, t0);
			let t63 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t62, 88);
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
					let t81 = ic539ad46c1a64814(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t76[j], t77[j], t78[j] as i32);
					t79[j] = t81;
				}
				t74 = core::mem::transmute::<[u32; 8], R<1>>(t79);
			} else {
				t74 = i5b54aea518ae52a9(l, lid0, t57, x0b, x0i, x2, x3, t73);
			}
			x7 = t74;
			let t82 = ix_on(t57, t0);
			let t83 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t82, 88);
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
					let t90: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
					let t91 = iee2fb2b318d67f17(l, lid0, splat(u32::MAX), ((t86[8 + j] as u64) << 32 | t86[j] as u64) as usize as *const u8, t90, t87[j]);
					t88[j] = t91;
				}
				t84 = core::mem::transmute::<[u32; 8], R<1>>(t88);
			} else {
				t84 = i43f6c8d4c7fa56ef(l, lid0, t57, t83, x0b.wrapping_add(40u64 as usize), x0i, x2);
			}
			x8 = t84;
			let t92: R<1> = R([vcneq_u32(x8[0], t8[0])]);
			let mut t93 = Z1;
			let t94: R<1> = R([vandq_u32(t57[0], t92[0])]);
			let t95: R<1> = R([vbicq_u32(t57[0], t92[0])]);
			if any(&t94) {
				let t96 = i6569f6aa544a0cdc(l, lid0, t94, x0b, x0i, x1, x8);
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
					let t106 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t105, 88);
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
					let t118 = id1b14b18bca27f73(l, lid0, t117, x0b, x0i, x1, x2, x7);
					let t119 = bits(&t117);
					if t119.count_ones() <= 2 {
						let t120 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
						let t121 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
						let mut t122 = t119;
						while t122 != 0 {
							let j = t122.trailing_zeros() as usize;
							t122 &= t122 - 1;
							let t123: *const u8 = ((t118.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200));
							i8e574a2edd9c500c(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t123, t120[j], t121[j]);
						}
					} else {
						let t124 = iota(0u32);
						let t125: R<1> = R([vmulq_u32(t124[0], vdupq_n_u32(200))]);
						let t126: R<1> = R([vmulhiq_u32(t124[0], vdupq_n_u32(200))]);
						let t127 = cat_w(lo(t125), lo(t126));
						let t128 = splat64((t118.as_ptr() as *const u8) as usize as u64) + t127;
						let t129 = cat_w(lo(t128), hi(t128));
						ied402825c99d5578(l, lid0, t117, x0b, x0i, t129, x2, x8);
					}
					let t130 = iffc3b03e6e8b9fa5(l, lid0, t117, t118.as_ptr() as *const u8, 0u32);
					let t131: R<1> = R([vaddq_u32(t130[0], x9[0])]);
					res = R([vbslq_u32(t117[0], t131[0], res[0])]);
					live = R([vbicq_u32(live[0], t117[0])]);
				}
			}
		}
		if any(&live) {
			let t132 = ix_on(live, t0);
			let t133 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t132, 88);
			let t134: R<1>;
			let t135 = bits(&live);
			if t135.count_ones() <= 2 {
				let t136 = core::mem::transmute::<R<2>, [u32; 16]>(t133);
				let t137 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut t138 = [0u32; 8];
				let mut t139 = t135;
				while t139 != 0 {
					let j = t139.trailing_zeros() as usize;
					t139 &= t139 - 1;
					let t140 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t136[8 + j] as u64) << 32 | t136[j] as u64) as usize as *const u8, t137[j], 2u32);
					t138[j] = t140;
				}
				t134 = core::mem::transmute::<[u32; 8], R<1>>(t138);
			} else {
				t134 = i5fc9e3d704c246fd(l, lid0, live, t133, x2, 2u32);
			}
			x11 = t134;
			let t141 = ix_on(live, t0);
			let t142 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t141, 88);
			let t143: R<1>;
			let t144 = bits(&live);
			if t144.count_ones() <= 2 {
				let t145 = core::mem::transmute::<R<2>, [u32; 16]>(t142);
				let t146 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut t147 = [0u32; 8];
				let mut t148 = t144;
				while t148 != 0 {
					let j = t148.trailing_zeros() as usize;
					t148 &= t148 - 1;
					let t149 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t145[8 + j] as u64) << 32 | t145[j] as u64) as usize as *const u8, t146[j], 3u32);
					t147[j] = t149;
				}
				t143 = core::mem::transmute::<[u32; 8], R<1>>(t147);
			} else {
				t143 = i5fc9e3d704c246fd(l, lid0, live, t142, x2, 3u32);
			}
			x12 = t143;
			let t150 = ix_on(live, t0);
			let t151 = ld_u64(x0b as *const u8, t150, 88);
			let t152: R<1>;
			let t153 = bits(&live);
			if t153.count_ones() <= 2 {
				let t154 = core::mem::transmute::<R<2>, [u32; 16]>(t151);
				let t155 = core::mem::transmute::<R<1>, [u32; 8]>(x11);
				let mut t156 = [0u32; 8];
				let mut t157 = t153;
				while t157 != 0 {
					let j = t157.trailing_zeros() as usize;
					t157 &= t157 - 1;
					let t158 = i9301eb663a8d2ccb(l, lid0, splat(u32::MAX), ((t154[8 + j] as u64) << 32 | t154[j] as u64) as usize as *const u8, t155[j]);
					t156[j] = vgetq_lane_u32::<0>(t158[0]);
				}
				t152 = core::mem::transmute::<[u32; 8], R<1>>(t156);
			} else {
				t152 = ia931b8b27c609d86(l, lid0, live, t151, x11);
			}
			x13 = t152;
			let t159 = ix_on(live, t0);
			let t160 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t159, 88);
			let t161: R<1>;
			let t162 = bits(&live);
			if t162.count_ones() <= 2 {
				let t163 = core::mem::transmute::<R<2>, [u32; 16]>(t160);
				let t164 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let mut t165 = [0u32; 8];
				let mut t166 = t162;
				while t166 != 0 {
					let j = t166.trailing_zeros() as usize;
					t166 &= t166 - 1;
					let t167 = ia7b8c25dc87fa410(l, lid0, splat(u32::MAX), ((t163[8 + j] as u64) << 32 | t163[j] as u64) as usize as *const u8, t164[j]);
					t165[j] = if t167 { u32::MAX } else { 0 };
				}
				t161 = core::mem::transmute::<[u32; 8], R<1>>(t165);
			} else {
				t161 = i9b718872bf565273(l, lid0, live, t160, x1);
			}
			let mut t168 = Z1;
			let t169: R<1> = R([vandq_u32(live[0], t161[0])]);
			let t170: R<1> = R([vbicq_u32(live[0], t161[0])]);
			{
				let t171 = splat((-1i32) as u32);
				t168 = R([vbslq_u32(t169[0], t171[0], t168[0])]);
			}
			{
				let t172 = splat(1i32 as u32);
				t168 = R([vbslq_u32(t170[0], t172[0], t168[0])]);
			}
			x14 = t168;
			let t173: R<1>;
			let t174 = bits(&live);
			if t174.count_ones() <= 2 {
				let mut t175 = [0u32; 8];
				let mut t176 = t174;
				while t176 != 0 {
					let j = t176.trailing_zeros() as usize;
					t176 &= t176 - 1;
					let t177 = i2f3ce20c262c4bff(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)));
					t175[j] = vgetq_lane_u32::<0>(t177[0]);
				}
				t173 = core::mem::transmute::<[u32; 8], R<1>>(t175);
			} else {
				t173 = i86dfb1cfb598a9c2(l, lid0, live, x0b, x0i);
			}
			x15 = t173;
			let t178: R<1>;
			let t179 = bits(&live);
			if t179.count_ones() <= 2 {
				let t180 = core::mem::transmute::<R<1>, [u32; 8]>(x14);
				let t181 = core::mem::transmute::<R<1>, [u32; 8]>(x15);
				let mut t182 = [0u32; 8];
				let mut t183 = t179;
				while t183 != 0 {
					let j = t183.trailing_zeros() as usize;
					t183 &= t183 - 1;
					let t184: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
					let t185 = i41f8e7476d06a35e(l, lid0, splat(u32::MAX), t184, t180[j] as i32, t181[j] != 0);
					t182[j] = if t185 { u32::MAX } else { 0 };
				}
				t178 = core::mem::transmute::<[u32; 8], R<1>>(t182);
			} else {
				t178 = i88ad238efce0cfa7(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, x14, x15);
			}
			x16 = t178;
			let t186: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x14[0])))]);
			let t187: R<1>;
			let t188 = bits(&live);
			if t188.count_ones() <= 2 {
				let t189 = core::mem::transmute::<R<1>, [u32; 8]>(t186);
				let t190 = core::mem::transmute::<R<1>, [u32; 8]>(x15);
				let mut t191 = [0u32; 8];
				let mut t192 = t188;
				while t192 != 0 {
					let j = t192.trailing_zeros() as usize;
					t192 &= t192 - 1;
					let t193: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
					let t194 = i41f8e7476d06a35e(l, lid0, splat(u32::MAX), t193, t189[j] as i32, t190[j] != 0);
					t191[j] = if t194 { u32::MAX } else { 0 };
				}
				t187 = core::mem::transmute::<[u32; 8], R<1>>(t191);
			} else {
				t187 = i88ad238efce0cfa7(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, t186, x15);
			}
			x17 = t187;
			let t195: R<1> = R([vceqq_u32(x12[0], t8[0])]);
			let t196: R<1> = R([vandq_u32(live[0], t195[0])]);
			if any(&t196) {
				let t197: R<1> = R([vceqq_u32(x11[0], t8[0])]);
				let t198: R<1> = R([vmvnq_u32(x17[0])]);
				let t199: R<1> = R([vorrq_u32(t197[0], t198[0])]);
				let t200: R<1> = R([vandq_u32(t196[0], t199[0])]);
				{
					let t201 = Z1;
					res = R([vbslq_u32(t200[0], t201[0], res[0])]);
					live = R([vbicq_u32(live[0], t200[0])]);
				}
				let t202: R<1> = R([vandq_u32(t196[0], live[0])]);
				if any(&t202) {
					let t203 = ix_on(t202, t0);
					let t204 = ld_u64(x0b as *const u8, t203, 88);
					let t205 = i834f346c3d6670a6(l, lid0, t202, t204, x11);
					let t206 = iffc3b03e6e8b9fa5(l, lid0, t202, t205.as_ptr() as *const u8, 0u32);
					res = R([vbslq_u32(t202[0], t206[0], res[0])]);
					live = R([vbicq_u32(live[0], t202[0])]);
				}
			}
			if any(&live) {
				let mut t207 = Z1;
				let t208: R<1> = R([vandq_u32(live[0], x16[0])]);
				let t209: R<1> = R([vbicq_u32(live[0], x16[0])]);
				if any(&t208) {
					let t210 = ix_on(t208, t0);
					let t211 = ld_u64(x0b as *const u8, t210, 88);
					let t212: R<1>;
					let t213 = bits(&t208);
					if t213.count_ones() <= 2 {
						let t214 = core::mem::transmute::<R<2>, [u32; 16]>(t211);
						let t215 = core::mem::transmute::<R<1>, [u32; 8]>(x12);
						let mut t216 = [0u32; 8];
						let mut t217 = t213;
						while t217 != 0 {
							let j = t217.trailing_zeros() as usize;
							t217 &= t217 - 1;
							let t218 = i9301eb663a8d2ccb(l, lid0, splat(u32::MAX), ((t214[8 + j] as u64) << 32 | t214[j] as u64) as usize as *const u8, t215[j]);
							t216[j] = vgetq_lane_u32::<0>(t218[0]);
						}
						t212 = core::mem::transmute::<[u32; 8], R<1>>(t216);
					} else {
						t212 = ia931b8b27c609d86(l, lid0, t208, t211, x12);
					}
					let t219: R<1> = R([vsubq_u32(t212[0], x13[0])]);
					t207 = R([vbslq_u32(t208[0], t219[0], t207[0])]);
				}
				{
					let t220 = Z1;
					t207 = R([vbslq_u32(t209[0], t220[0], t207[0])]);
				}
				x19 = t207;
				let t221: R<1> = R([vceqq_u32(x11[0], t8[0])]);
				let t222: R<1> = R([vmvnq_u32(x17[0])]);
				let t223: R<1> = R([vorrq_u32(t221[0], t222[0])]);
				let t224: R<1> = R([vandq_u32(live[0], t223[0])]);
				{
					res = R([vbslq_u32(t224[0], x19[0], res[0])]);
					live = R([vbicq_u32(live[0], t224[0])]);
				}
				if any(&live) {
					x20 = x12;
					let mut t225 = live;
					loop {
						let t226: R<1> = R([vcneq_u32(x20[0], t8[0])]);
						let t227: R<1> = R([vcneq_u32(x20[0], x11[0])]);
						let t228: R<1> = R([vandq_u32(t226[0], t227[0])]);
						t225 = R([vandq_u32(t225[0], t228[0])]);
						if !any(&t225) { break; }
						let t229 = ix_on(t225, t0);
						let t230 = ld_u64(x0b as *const u8, t229, 88);
						let t231 = i8606449c724b172b(l, lid0, t225, t230, x20);
						let t232 = iota(0u32);
						let t233 = ix_on(t225, t232);
						let t234 = ld_u32((t231.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t233, 80);
						x20 = R([vbslq_u32(t225[0], t234[0], x20[0])]);
					}
					let t235: R<1> = R([vcneq_u32(x20[0], x11[0])]);
					let t236: R<1> = R([vandq_u32(live[0], t235[0])]);
					{
						let t237: R<1> = R([vaddq_u32(x19[0], x13[0])]);
						res = R([vbslq_u32(t236[0], t237[0], res[0])]);
						live = R([vbicq_u32(live[0], t236[0])]);
					}
					if any(&live) {
						x20 = x12;
						let mut t238 = live;
						loop {
							let t239: R<1> = R([vcneq_u32(x20[0], x11[0])]);
							t238 = R([vandq_u32(t238[0], t239[0])]);
							if !any(&t238) { break; }
							let t240 = ix_on(t238, t0);
							let t241 = ld_u64(x0b as *const u8, t240, 88);
							let t242 = i8606449c724b172b(l, lid0, t238, t241, x20);
							let t243: R<1>;
							let t244 = bits(&t238);
							if t244.count_ones() <= 2 {
								let mut t245 = [0u32; 8];
								let mut t246 = t244;
								while t246 != 0 {
									let j = t246.trailing_zeros() as usize;
									t246 &= t246 - 1;
									let t247: *const u8 = ((t242.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
									let t248 = ib1c631c7e82f2595(l, lid0, splat(u32::MAX), t247);
									t245[j] = t248;
								}
								t243 = core::mem::transmute::<[u32; 8], R<1>>(t245);
							} else {
								t243 = i54e2521cc0e44927(l, lid0, t238, t242.as_ptr() as *const u8, 0u32);
							}
							let t249: R<1> = R([vaddq_u32(x19[0], t243[0])]);
							x19 = R([vbslq_u32(t238[0], t249[0], x19[0])]);
							let t250 = iota(0u32);
							let t251 = ix_on(t238, t250);
							x20 = ld_u32((t242.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t251, 80);
							let t252: R<1> = R([vandq_u32(t238[0], live[0])]);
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

/// `wv_xbound`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie3a9f7ad2da61949(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<1> {
	let mut x10: u32 = 0;
	let mut x18: u32 = 0;
	let mut x21: u32 = 0;
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x19, mut x20] = [Z1; 17];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 88);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 88);
	let t5 = i7c06c1558ed043dc(l, lid0, live, t4, x1);
	x2 = id5731f759ce68c43(l, lid0, live, t2, t5);
	let t6 = ix_on(live, t0);
	let t7 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t6, 88);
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
			let t16 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t15, 88);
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
					let t23: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
					let t24 = icdb8a3469405e6fc(l, lid0, splat(u32::MAX), ((t19[8 + j] as u64) << 32 | t19[j] as u64) as usize as *const u8, t23, t20[j]);
					t21[j] = t24;
				}
				t17 = core::mem::transmute::<[u32; 8], R<1>>(t21);
			} else {
				t17 = ie2eafda16d6e3230(l, lid0, t14, t16, x0b.wrapping_add(40u64 as usize), x0i, x2);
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
						let t32: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
						let t33 = i652e6620f433241a(l, lid0, splat(u32::MAX), t32, t29[j]);
						t30[j] = t33;
					}
					t27 = core::mem::transmute::<[u32; 8], R<1>>(t30);
				} else {
					t27 = i9f7bdbe58f46332b(l, lid0, t26, x0b.wrapping_add(40u64 as usize), x0i, x4);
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
						let t39: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
						let t40 = if8f43676eb316925(l, lid0, splat(u32::MAX), t39, t36[j]);
						t37[j] = t40;
					}
					t34 = core::mem::transmute::<[u32; 8], R<1>>(t37);
				} else {
					t34 = i0c267048319444d5(l, lid0, t26, x0b.wrapping_add(40u64 as usize), x0i, x4);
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
						let t52: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
						let t53 = ic95fc8ed205069ce(l, lid0, splat(u32::MAX), t52);
						t50[j] = if t53 { u32::MAX } else { 0 };
					}
					t48 = core::mem::transmute::<[u32; 8], R<1>>(t50);
				} else {
					t48 = i8e38b58981893d2e(l, lid0, t47, x0b.wrapping_add(40u64 as usize), x0i);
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
			let t59 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t58, 88);
			let t60 = ix_on(t57, t0);
			let t61 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t60, 88);
			let t62 = ix_on(t57, t0);
			let t63 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t62, 88);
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
					let t81 = ic539ad46c1a64814(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t76[j], t77[j], t78[j] as i32);
					t79[j] = t81;
				}
				t74 = core::mem::transmute::<[u32; 8], R<1>>(t79);
			} else {
				t74 = i5b54aea518ae52a9(l, lid0, t57, x0b, x0i, x2, x3, t73);
			}
			x7 = t74;
			let t82 = ix_on(t57, t0);
			let t83 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t82, 88);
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
					let t90: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
					let t91 = iee2fb2b318d67f17(l, lid0, splat(u32::MAX), ((t86[8 + j] as u64) << 32 | t86[j] as u64) as usize as *const u8, t90, t87[j]);
					t88[j] = t91;
				}
				t84 = core::mem::transmute::<[u32; 8], R<1>>(t88);
			} else {
				t84 = i43f6c8d4c7fa56ef(l, lid0, t57, t83, x0b.wrapping_add(40u64 as usize), x0i, x2);
			}
			x8 = t84;
			let t92: R<1> = R([vcneq_u32(x8[0], t8[0])]);
			let mut t93 = Z1;
			let t94: R<1> = R([vandq_u32(t57[0], t92[0])]);
			let t95: R<1> = R([vbicq_u32(t57[0], t92[0])]);
			if any(&t94) {
				let t96 = i64e5bf95a8940397(l, lid0, t94, x0b, x0i, x1, x8);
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
					let t106 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t105, 88);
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
					let t118 = ia8f7d01f4d90149f(l, lid0, t117, x0b, x0i, x1, x2, x7);
					let t119 = bits(&t117);
					if t119.count_ones() <= 2 {
						let t120 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
						let t121 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
						let mut t122 = t119;
						while t122 != 0 {
							let j = t122.trailing_zeros() as usize;
							t122 &= t122 - 1;
							let t123: *const u8 = ((t118.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200));
							i8e574a2edd9c500c(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t123, t120[j], t121[j]);
						}
					} else {
						let t124 = iota(0u32);
						let t125: R<1> = R([vmulq_u32(t124[0], vdupq_n_u32(200))]);
						let t126: R<1> = R([vmulhiq_u32(t124[0], vdupq_n_u32(200))]);
						let t127 = cat_w(lo(t125), lo(t126));
						let t128 = splat64((t118.as_ptr() as *const u8) as usize as u64) + t127;
						let t129 = cat_w(lo(t128), hi(t128));
						ied402825c99d5578(l, lid0, t117, x0b, x0i, t129, x2, x8);
					}
					let t130 = iba4fec34ff56b847(l, lid0, t117, t118.as_ptr() as *const u8, 0u32);
					let t131: R<1> = R([vaddq_u32(t130[0], x9[0])]);
					res = R([vbslq_u32(t117[0], t131[0], res[0])]);
					live = R([vbicq_u32(live[0], t117[0])]);
				}
			}
		}
		if any(&live) {
			let t132 = ix_on(live, t0);
			let t133 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t132, 88);
			let t134: R<1>;
			let t135 = bits(&live);
			if t135.count_ones() <= 2 {
				let t136 = core::mem::transmute::<R<2>, [u32; 16]>(t133);
				let t137 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut t138 = [0u32; 8];
				let mut t139 = t135;
				while t139 != 0 {
					let j = t139.trailing_zeros() as usize;
					t139 &= t139 - 1;
					let t140 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t136[8 + j] as u64) << 32 | t136[j] as u64) as usize as *const u8, t137[j], 2u32);
					t138[j] = t140;
				}
				t134 = core::mem::transmute::<[u32; 8], R<1>>(t138);
			} else {
				t134 = i5fc9e3d704c246fd(l, lid0, live, t133, x2, 2u32);
			}
			x11 = t134;
			let t141 = ix_on(live, t0);
			let t142 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t141, 88);
			let t143: R<1>;
			let t144 = bits(&live);
			if t144.count_ones() <= 2 {
				let t145 = core::mem::transmute::<R<2>, [u32; 16]>(t142);
				let t146 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut t147 = [0u32; 8];
				let mut t148 = t144;
				while t148 != 0 {
					let j = t148.trailing_zeros() as usize;
					t148 &= t148 - 1;
					let t149 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t145[8 + j] as u64) << 32 | t145[j] as u64) as usize as *const u8, t146[j], 3u32);
					t147[j] = t149;
				}
				t143 = core::mem::transmute::<[u32; 8], R<1>>(t147);
			} else {
				t143 = i5fc9e3d704c246fd(l, lid0, live, t142, x2, 3u32);
			}
			x12 = t143;
			let t150 = ix_on(live, t0);
			let t151 = ld_u64(x0b as *const u8, t150, 88);
			let t152: R<1>;
			let t153 = bits(&live);
			if t153.count_ones() <= 2 {
				let t154 = core::mem::transmute::<R<2>, [u32; 16]>(t151);
				let t155 = core::mem::transmute::<R<1>, [u32; 8]>(x11);
				let mut t156 = [0u32; 8];
				let mut t157 = t153;
				while t157 != 0 {
					let j = t157.trailing_zeros() as usize;
					t157 &= t157 - 1;
					let t158 = i9301eb663a8d2ccb(l, lid0, splat(u32::MAX), ((t154[8 + j] as u64) << 32 | t154[j] as u64) as usize as *const u8, t155[j]);
					t156[j] = vgetq_lane_u32::<0>(t158[0]);
				}
				t152 = core::mem::transmute::<[u32; 8], R<1>>(t156);
			} else {
				t152 = ia931b8b27c609d86(l, lid0, live, t151, x11);
			}
			x13 = t152;
			let t159 = ix_on(live, t0);
			let t160 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t159, 88);
			let t161: R<1>;
			let t162 = bits(&live);
			if t162.count_ones() <= 2 {
				let t163 = core::mem::transmute::<R<2>, [u32; 16]>(t160);
				let t164 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let mut t165 = [0u32; 8];
				let mut t166 = t162;
				while t166 != 0 {
					let j = t166.trailing_zeros() as usize;
					t166 &= t166 - 1;
					let t167 = ia7b8c25dc87fa410(l, lid0, splat(u32::MAX), ((t163[8 + j] as u64) << 32 | t163[j] as u64) as usize as *const u8, t164[j]);
					t165[j] = if t167 { u32::MAX } else { 0 };
				}
				t161 = core::mem::transmute::<[u32; 8], R<1>>(t165);
			} else {
				t161 = i9b718872bf565273(l, lid0, live, t160, x1);
			}
			let mut t168 = Z1;
			let t169: R<1> = R([vandq_u32(live[0], t161[0])]);
			let t170: R<1> = R([vbicq_u32(live[0], t161[0])]);
			{
				let t171 = splat((-1i32) as u32);
				t168 = R([vbslq_u32(t169[0], t171[0], t168[0])]);
			}
			{
				let t172 = splat(1i32 as u32);
				t168 = R([vbslq_u32(t170[0], t172[0], t168[0])]);
			}
			x14 = t168;
			let t173: R<1>;
			let t174 = bits(&live);
			if t174.count_ones() <= 2 {
				let mut t175 = [0u32; 8];
				let mut t176 = t174;
				while t176 != 0 {
					let j = t176.trailing_zeros() as usize;
					t176 &= t176 - 1;
					let t177 = i2f3ce20c262c4bff(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)));
					t175[j] = vgetq_lane_u32::<0>(t177[0]);
				}
				t173 = core::mem::transmute::<[u32; 8], R<1>>(t175);
			} else {
				t173 = i86dfb1cfb598a9c2(l, lid0, live, x0b, x0i);
			}
			x15 = t173;
			let t178: R<1>;
			let t179 = bits(&live);
			if t179.count_ones() <= 2 {
				let t180 = core::mem::transmute::<R<1>, [u32; 8]>(x14);
				let t181 = core::mem::transmute::<R<1>, [u32; 8]>(x15);
				let mut t182 = [0u32; 8];
				let mut t183 = t179;
				while t183 != 0 {
					let j = t183.trailing_zeros() as usize;
					t183 &= t183 - 1;
					let t184: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
					let t185 = i41f8e7476d06a35e(l, lid0, splat(u32::MAX), t184, t180[j] as i32, t181[j] != 0);
					t182[j] = if t185 { u32::MAX } else { 0 };
				}
				t178 = core::mem::transmute::<[u32; 8], R<1>>(t182);
			} else {
				t178 = i88ad238efce0cfa7(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, x14, x15);
			}
			x16 = t178;
			let t186: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x14[0])))]);
			let t187: R<1>;
			let t188 = bits(&live);
			if t188.count_ones() <= 2 {
				let t189 = core::mem::transmute::<R<1>, [u32; 8]>(t186);
				let t190 = core::mem::transmute::<R<1>, [u32; 8]>(x15);
				let mut t191 = [0u32; 8];
				let mut t192 = t188;
				while t192 != 0 {
					let j = t192.trailing_zeros() as usize;
					t192 &= t192 - 1;
					let t193: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
					let t194 = i41f8e7476d06a35e(l, lid0, splat(u32::MAX), t193, t189[j] as i32, t190[j] != 0);
					t191[j] = if t194 { u32::MAX } else { 0 };
				}
				t187 = core::mem::transmute::<[u32; 8], R<1>>(t191);
			} else {
				t187 = i88ad238efce0cfa7(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, t186, x15);
			}
			x17 = t187;
			let t195: R<1> = R([vceqq_u32(x12[0], t8[0])]);
			let t196: R<1> = R([vandq_u32(live[0], t195[0])]);
			if any(&t196) {
				let t197: R<1> = R([vceqq_u32(x11[0], t8[0])]);
				let t198: R<1> = R([vmvnq_u32(x17[0])]);
				let t199: R<1> = R([vorrq_u32(t197[0], t198[0])]);
				let t200: R<1> = R([vandq_u32(t196[0], t199[0])]);
				{
					let t201 = Z1;
					res = R([vbslq_u32(t200[0], t201[0], res[0])]);
					live = R([vbicq_u32(live[0], t200[0])]);
				}
				let t202: R<1> = R([vandq_u32(t196[0], live[0])]);
				if any(&t202) {
					let t203 = ix_on(t202, t0);
					let t204 = ld_u64(x0b as *const u8, t203, 88);
					let t205 = i834f346c3d6670a6(l, lid0, t202, t204, x11);
					let t206 = iba4fec34ff56b847(l, lid0, t202, t205.as_ptr() as *const u8, 0u32);
					res = R([vbslq_u32(t202[0], t206[0], res[0])]);
					live = R([vbicq_u32(live[0], t202[0])]);
				}
			}
			if any(&live) {
				let mut t207 = Z1;
				let t208: R<1> = R([vandq_u32(live[0], x16[0])]);
				let t209: R<1> = R([vbicq_u32(live[0], x16[0])]);
				if any(&t208) {
					let t210 = ix_on(t208, t0);
					let t211 = ld_u64(x0b as *const u8, t210, 88);
					let t212: R<1>;
					let t213 = bits(&t208);
					if t213.count_ones() <= 2 {
						let t214 = core::mem::transmute::<R<2>, [u32; 16]>(t211);
						let t215 = core::mem::transmute::<R<1>, [u32; 8]>(x12);
						let mut t216 = [0u32; 8];
						let mut t217 = t213;
						while t217 != 0 {
							let j = t217.trailing_zeros() as usize;
							t217 &= t217 - 1;
							let t218 = i9301eb663a8d2ccb(l, lid0, splat(u32::MAX), ((t214[8 + j] as u64) << 32 | t214[j] as u64) as usize as *const u8, t215[j]);
							t216[j] = vgetq_lane_u32::<0>(t218[0]);
						}
						t212 = core::mem::transmute::<[u32; 8], R<1>>(t216);
					} else {
						t212 = ia931b8b27c609d86(l, lid0, t208, t211, x12);
					}
					let t219: R<1> = R([vsubq_u32(t212[0], x13[0])]);
					t207 = R([vbslq_u32(t208[0], t219[0], t207[0])]);
				}
				{
					let t220 = Z1;
					t207 = R([vbslq_u32(t209[0], t220[0], t207[0])]);
				}
				x19 = t207;
				let t221: R<1> = R([vceqq_u32(x11[0], t8[0])]);
				let t222: R<1> = R([vmvnq_u32(x17[0])]);
				let t223: R<1> = R([vorrq_u32(t221[0], t222[0])]);
				let t224: R<1> = R([vandq_u32(live[0], t223[0])]);
				{
					res = R([vbslq_u32(t224[0], x19[0], res[0])]);
					live = R([vbicq_u32(live[0], t224[0])]);
				}
				if any(&live) {
					x20 = x12;
					let mut t225 = live;
					loop {
						let t226: R<1> = R([vcneq_u32(x20[0], t8[0])]);
						let t227: R<1> = R([vcneq_u32(x20[0], x11[0])]);
						let t228: R<1> = R([vandq_u32(t226[0], t227[0])]);
						t225 = R([vandq_u32(t225[0], t228[0])]);
						if !any(&t225) { break; }
						let t229 = ix_on(t225, t0);
						let t230 = ld_u64(x0b as *const u8, t229, 88);
						let t231 = i8606449c724b172b(l, lid0, t225, t230, x20);
						let t232 = iota(0u32);
						let t233 = ix_on(t225, t232);
						let t234 = ld_u32((t231.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t233, 80);
						x20 = R([vbslq_u32(t225[0], t234[0], x20[0])]);
					}
					let t235: R<1> = R([vcneq_u32(x20[0], x11[0])]);
					let t236: R<1> = R([vandq_u32(live[0], t235[0])]);
					{
						let t237: R<1> = R([vaddq_u32(x19[0], x13[0])]);
						res = R([vbslq_u32(t236[0], t237[0], res[0])]);
						live = R([vbicq_u32(live[0], t236[0])]);
					}
					if any(&live) {
						x20 = x12;
						let mut t238 = live;
						loop {
							let t239: R<1> = R([vcneq_u32(x20[0], x11[0])]);
							t238 = R([vandq_u32(t238[0], t239[0])]);
							if !any(&t238) { break; }
							let t240 = ix_on(t238, t0);
							let t241 = ld_u64(x0b as *const u8, t240, 88);
							let t242 = i8606449c724b172b(l, lid0, t238, t241, x20);
							let t243: R<1>;
							let t244 = bits(&t238);
							if t244.count_ones() <= 2 {
								let mut t245 = [0u32; 8];
								let mut t246 = t244;
								while t246 != 0 {
									let j = t246.trailing_zeros() as usize;
									t246 &= t246 - 1;
									let t247: *const u8 = ((t242.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
									let t248 = ib1c631c7e82f2595(l, lid0, splat(u32::MAX), t247);
									t245[j] = t248;
								}
								t243 = core::mem::transmute::<[u32; 8], R<1>>(t245);
							} else {
								t243 = i54e2521cc0e44927(l, lid0, t238, t242.as_ptr() as *const u8, 0u32);
							}
							let t249: R<1> = R([vaddq_u32(x19[0], t243[0])]);
							x19 = R([vbslq_u32(t238[0], t249[0], x19[0])]);
							let t250 = iota(0u32);
							let t251 = ix_on(t238, t250);
							x20 = ld_u32((t242.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t251, 80);
							let t252: R<1> = R([vandq_u32(t238[0], live[0])]);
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

/// `st_op`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie3f59bb709e17b41(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0: R<1> = R([x1[0]]);
	let t1 = x0 + cat_w(t0, Z1);
	res = lda_u32(t1, live);
	return res;
}

/// `consolidate_open_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie3fb47429be41937(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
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
	let t15 = if8f9aedd80c5c525(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 1i32 != 0);
	let t16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = i69f60da5feb217b2(l, lid0, splat(u32::MAX), t16, (t15.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	i60e4fcb998168fd8(l, lid0, t17.as_ptr(), x9, x10, arg8);
	let t18 = iota(x9);
	let t19 = Z1;
	let t20: R<1> = R([vcneq_u32(t18[0], t19[0])]);
	let t21: R<1> = R([vmvnq_u32(t20[0])]);
	let mut t22: R<1> = t20;
	if any(&t21) {
		let t23: R<1>;
		let t24 = bits(&t21);
		if t24.count_ones() <= 2 {
			let mut t25 = [0u32; 8];
			let mut t26 = t24;
			while t26 != 0 {
				let j = t26.trailing_zeros() as usize;
				t26 &= t26 - 1;
				let t27 = if9cb0dc09e4ef856(l, lid0, splat(u32::MAX), t17.as_ptr());
				t25[j] = if t27 { u32::MAX } else { 0 };
			}
			t23 = core::mem::transmute::<[u32; 8], R<1>>(t25);
		} else {
			let t28 = if9cb0dc09e4ef856(l, lid0, t21, t17.as_ptr());
			t23 = splat(if t28 { u32::MAX } else { 0 });
		}
		t22 = R([vbslq_u32(t21[0], t23[0], t22[0])]);
	}
	{
		live = R([vbicq_u32(live[0], t22[0])]);
	}
	if any(&live) {
		let t29 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t30 = ibb398414e703c345(l, lid0, live, t17.as_ptr());
		let t31 = i8529fe52b165be2c(l, lid0, live, t29, t15.as_ptr(), t30);
		idb2edcc7d3c94492(l, lid0, live, t15.as_ptr(), t17.as_ptr(), x17, t31.as_ptr(), 3u32, arg5);
		let t32 = i43961c6d73e6846f(l, lid0, live, arg5);
		if !(t32) {
			let t33 = i78f67fed557d87ff(l, lid0, live, t15.as_ptr(), x17);
			ib37bb9af0327c48c(l, lid0, live, x17, t33.as_ptr(), arg5);
		}
		let t34 = i43961c6d73e6846f(l, lid0, live, arg5);
		if !(t34) {
			let t35 = i78f67fed557d87ff(l, lid0, live, t15.as_ptr(), x17);
			i8112210e92a1cc94(l, lid0, live, t15.as_ptr(), x17, t35.as_ptr(), arg5);
		}
	}
}

/// `part_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie4101cf0783ba592(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>) -> R<2> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 40);
	let t3 = t2 + splat64(4u64);
	x3 = lda_u32(t3, live);
	let t4 = splat(4294967295u32);
	let t5: R<1> = R([vceqq_u32(x3[0], t4[0])]);
	let mut t6 = Z2;
	let t7: R<1> = R([vandq_u32(live[0], t5[0])]);
	let t8: R<1> = R([vbicq_u32(live[0], t5[0])]);
	{
		let t9 = splat64(0i64 as u64);
		t6 = R(core::array::from_fn(|r| vbslq_u32(t7[0], t9[r], t6[r])));
	}
	if any(&t8) {
		let t10 = iota(x1i);
		let t11 = ix_on(t8, t10);
		let t12 = ld_u64(x1b as *const u8, t11, 64);
		let t13 = ix_on(t8, t10);
		let t14 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t13, 64);
		let t15 = splat(4u32);
		let t16: R<1> = R([vmulq_u32(t15[0], x2[0])]);
		let t17: R<1> = R([vaddq_u32(t14[0], t16[0])]);
		let t18: R<1> = R([t17[0]]);
		let t19 = t12 + cat_w(t18, Z1);
		let t20 = lda_u32(t19, t8);
		let t21 = i218fe4c6db533ea3(l, lid0, t8, x0b, x0i, t20, x3);
		t6 = R(core::array::from_fn(|r| vbslq_u32(t8[0], t21[r], t6[r])));
	}
	res = t6;
	return res;
}

/// `wv_first`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie4128d52277bfd6d(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(1u32);
	let t1: R<1> = R([vceqq_u32(x1[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		res = R([vbslq_u32(t2[0], x2[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t3 = splat(2u32);
		let t4: R<1> = R([vceqq_u32(x1[0], t3[0])]);
		let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
		if any(&t5) {
			let t6: R<1>;
			let t7 = bits(&t5);
			if t7.count_ones() <= 2 {
				let t8 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
				let t9 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut t10 = [0u32; 8];
				let mut t11 = t7;
				while t11 != 0 {
					let j = t11.trailing_zeros() as usize;
					t11 &= t11 - 1;
					let t12 = i4340704f39043bdc(l, lid0, splat(u32::MAX), ((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, t9[j]);
					t10[j] = vgetq_lane_u32::<0>(t12[0]);
				}
				t6 = core::mem::transmute::<[u32; 8], R<1>>(t10);
			} else {
				t6 = i2089b3824962714d(l, lid0, t5, x0, x2);
			}
			res = R([vbslq_u32(t5[0], t6[0], res[0])]);
			live = R([vbicq_u32(live[0], t5[0])]);
		}
		if any(&live) {
			let t13 = splat(3u32);
			let t14: R<1> = R([vceqq_u32(x1[0], t13[0])]);
			let t15: R<1> = R([vandq_u32(live[0], t14[0])]);
			{
				let t16 = Z1;
				res = R([vbslq_u32(t15[0], t16[0], res[0])]);
				live = R([vbicq_u32(live[0], t15[0])]);
			}
			if any(&live) {
				let t17 = splat(4294967295u32);
				res = R([vbslq_u32(live[0], t17[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `delta_r64`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie42f93f679a6950a(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = x0 + splat64(63u64);
	let t1 = splat(64u32);
	let (mut t2xl, mut t2xh, mut t2yl, mut t2yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
	vst1q_u32(t2xl.as_mut_ptr().add(0), t0[0]); vst1q_u32(t2xh.as_mut_ptr().add(0), t0[1]); vst1q_u32(t2yl.as_mut_ptr().add(0), t1[0]); vst1q_u32(t2yh.as_mut_ptr().add(0), Z);
	for j in 0..8 { let q = (((t2xh[j] as u64) << 32 | t2xl[j] as u64) as u64).checked_div(((t2yh[j] as u64) << 32 | t2yl[j] as u64) as u64).unwrap_or(0) as u64; t2xl[j] = q as u32; t2xh[j] = (q >> 32) as u32; }
	let t3: R<1> = R([vld1q_u32(t2xl.as_ptr().add(0))]);
	let t4: R<1> = R([vld1q_u32(t2xh.as_ptr().add(0))]);
	let t5 = cat_w(t3, t4);
	res = t5 * splat64(64u64);
	return res;
}

/// `merge_ranks_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie4520d9793de8d5e(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = i2e8a740feb0b898f(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t14, 40);
		let t16 = ia88c326129157283(l, lid0, live, t12, t15);
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = ib593f34075ff0641(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = ix_on(live, t13);
		let t21 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t20, 64);
		let t22 = t21 + splat64(20u64);
		let t23 = lda_u32(t22, live);
		let t24: R<1> = R([vcltq_u32(t0[0], t23[0])]);
		let t25: R<1> = R([vandq_u32(live[0], t24[0])]);
		if any(&t25) {
			i98e979c636027c15(l, lid0, t25, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, t19.as_ptr() as *const u8, 0u32, x13, x10);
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
		let t52 = i968918f44c0d92e5(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t53 = ix_on(live, t13);
		let t54 = ld_u32((t52.as_ptr() as *const u8) as *const u8, t53, 216);
		let t55 = i968918f44c0d92e5(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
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
			let t67 = id7d19b2a821f1be8(l, lid0, t62, t11.as_ptr() as *const u8, 0u32, x13);
			let t68 = ic71b905d35ba6aeb(l, lid0, t62, t19.as_ptr() as *const u8, 0u32, t67.as_ptr() as *const u8, 0u32, x13);
			let t69 = i968918f44c0d92e5(l, lid0, t62, t11.as_ptr() as *const u8, 0u32);
			let t70 = ix_on(t62, t13);
			let t71 = ld_u32((t69.as_ptr() as *const u8) as *const u8, t70, 216);
			let t72 = i968918f44c0d92e5(l, lid0, t62, t11.as_ptr() as *const u8, 0u32);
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
			let t83 = i9ad87c1796635ff3(l, lid0, t62, t68.as_ptr() as *const u8, 0u32, t82, x10);
			let t84 = splat(4u32);
			let t85: R<1> = R([vmulq_u32(t84[0], t83[0])]);
			let t86: R<1> = R([vaddq_u32(t66[0], t85[0])]);
			let t87: R<1> = R([t86[0]]);
			let t88 = t64 + cat_w(t87, Z1);
			sta_u32(t88, t62, t0);
		}
	}
}

/// `ch_pattern_hash`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie46e91091797adb7(l: &Launch, lid0: u32, k: R<1>, x0: u32, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x2 = x0.wrapping_mul(2654435761u32) ^ x1.wrapping_mul(2246822519u32);
	res = x2 ^ x2.wrapping_shr(15u32 as u32);
	return res;
}

/// `part_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie49a6f64311e5dfe(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>) -> R<2> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 40);
	let t3 = t2 + splat64(4u64);
	x3 = lda_u32(t3, live);
	let t4 = splat(4294967295u32);
	let t5: R<1> = R([vceqq_u32(x3[0], t4[0])]);
	let mut t6 = Z2;
	let t7: R<1> = R([vandq_u32(live[0], t5[0])]);
	let t8: R<1> = R([vbicq_u32(live[0], t5[0])]);
	{
		let t9 = splat64(0i64 as u64);
		t6 = R(core::array::from_fn(|r| vbslq_u32(t7[0], t9[r], t6[r])));
	}
	if any(&t8) {
		let t10 = iota(x1i);
		let t11 = ix_on(t8, t10);
		let t12 = ld_u64(x1b as *const u8, t11, 64);
		let t13 = ix_on(t8, t10);
		let t14 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t13, 64);
		let t15 = splat(4u32);
		let t16: R<1> = R([vmulq_u32(t15[0], x2[0])]);
		let t17: R<1> = R([vaddq_u32(t14[0], t16[0])]);
		let t18: R<1> = R([t17[0]]);
		let t19 = t12 + cat_w(t18, Z1);
		let t20 = lda_u32(t19, t8);
		let t21 = i293ef0e0d0148e6a(l, lid0, t8, x0b, x0i, t20, x3);
		t6 = R(core::array::from_fn(|r| vbslq_u32(t8[0], t21[r], t6[r])));
	}
	res = t6;
	return res;
}

/// `phase_encplan`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie4a12b61c157a27e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, arg5: *const u8) {
	let mut x18 = [0u8; 64];
	let mut x19 = [0u8; 64];
	let mut x3: *const u8 = core::ptr::null();
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x27: u32 = 0;
	let mut x28: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let [mut x9, mut x29] = [Z1; 2];
	let [mut x25, mut x26, mut x24_0, mut x24_8] = [Z2; 4];
	let mut live = k;
	if !any(&live) { return; }
	x3 = (x0.wrapping_add(32usize).wrapping_add(16usize) as *const *const u8).read_unaligned();
	((x0.wrapping_add(72usize) as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(72usize).wrapping_add(60usize) as *const u32).read_unaligned() as u64) as usize) as *mut u32).write_unaligned(0u32);
	((x0.wrapping_add(72usize) as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(72usize).wrapping_add(60usize) as *const u32).read_unaligned().wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(0u32);
	x4 = 0u32;
	loop {
		if !(x4 < (x0.wrapping_add(72usize).wrapping_add(76usize) as *const u32).read_unaligned()) { break; }
		x5 = 0u32;
		loop {
			if !(x5 < 2u32) { break; }
			let t0 = i5bbb94840f076e1b(l, lid0, live, x0.wrapping_add(72usize), x4, x5);
			let t1 = i99c9e386671eeeeb(l, lid0, live, x0.wrapping_add(72usize), x4, x5);
			i0ba134aab910412c(l, lid0, live, x0, t0.as_ptr(), t1);
			let t2 = x5;
			x5 = x5.wrapping_add(1u32);
		}
		let t3 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	x6 = (x1.wrapping_add(392usize) as *const u64).read_unaligned() as u32;
	if (((x0.wrapping_add(72usize).wrapping_add(72usize) as *const u32).read_unaligned()) == (2u32)) {
		x7 = idbd574e8f70b9cd0(l, lid0, live, x1, x6.wrapping_add(8u32), 4u32);
		x8 = 0u32;
		let mut t4 = live;
		loop {
			let t5 = splat(if x8 < (x0.wrapping_add(72usize).wrapping_add(68usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			t4 = R([vandq_u32(t4[0], t5[0])]);
			if !any(&t4) { break; }
			let t6: R<1>;
			let t7 = bits(&t4);
			if t7.count_ones() <= 2 {
				let mut t8 = [0u32; 8];
				let mut t9 = t7;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), x1, x7.wrapping_add(x8.wrapping_mul(24u32)).wrapping_add(16u32), 8u32);
					t8[j] = t10;
				}
				t6 = core::mem::transmute::<[u32; 8], R<1>>(t8);
			} else {
				let t11 = idbd574e8f70b9cd0(l, lid0, t4, x1, x7.wrapping_add(x8.wrapping_mul(24u32)).wrapping_add(16u32), 8u32);
				t6 = splat(t11);
			}
			x9 = t6;
			x10 = 0u32;
			let mut t12 = t4;
			loop {
				let t13 = splat(if x10 < (x0.wrapping_add(72usize).wrapping_add(96usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
				t12 = R([vandq_u32(t12[0], t13[0])]);
				if !any(&t12) { break; }
				let t14 = splat(x10.wrapping_mul(64u32));
				let t15: R<1> = R([vaddq_u32(x9[0], t14[0])]);
				let t16: R<1>;
				let t17 = bits(&t12);
				if t17.count_ones() <= 2 {
					let mut t18 = [0u32; 8];
					let mut t19 = t17;
					while t19 != 0 {
						let j = t19.trailing_zeros() as usize;
						t19 &= t19 - 1;
						let t20 = ie943971df8d11813(l, lid0, splat(u32::MAX), x0.wrapping_add(72usize), x8, x10, 0u32);
						t18[j] = t20;
					}
					t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
				} else {
					let t21 = ie943971df8d11813(l, lid0, t12, x0.wrapping_add(72usize), x8, x10, 0u32);
					t16 = splat(t21);
				}
				let t22 = i612216985ae4b04f(l, lid0, t12, (x0.wrapping_add(72usize) as *const *const u8).read_unaligned(), t16);
				let t23 = Z1;
				let t24 = if8019d6e66fbc845(l, lid0, t12, x1, x0.wrapping_add(72usize), t15, t22.as_ptr(), t23, x8, t23, x10, arg5);
				let t25: R<1> = R([vmvnq_u32(t24[0])]);
				let t26: R<1> = R([vandq_u32(t12[0], t25[0])]);
				{
					live = R([vbicq_u32(live[0], t26[0])]);
				}
				let t27: R<1> = R([vandq_u32(t12[0], live[0])]);
				let t28 = x10;
				x10 = x10.wrapping_add(1u32);
				t12 = R([vandq_u32(t12[0], live[0])]);
			}
			let t29: R<1> = R([vandq_u32(t4[0], live[0])]);
			let t30 = x8;
			x8 = x8.wrapping_add(1u32);
			t4 = R([vandq_u32(t4[0], live[0])]);
		}
		if any(&live) {
			return;
		}
	}
	if any(&live) {
		x11 = idbd574e8f70b9cd0(l, lid0, live, x1, x6.wrapping_add(32u32), 8u32);
		x12 = idbd574e8f70b9cd0(l, lid0, live, x1, x6.wrapping_add(40u32), 8u32);
		x13 = 0u32;
		let mut t31 = live;
		loop {
			let t32 = splat(if x13 < (x0.wrapping_add(72usize).wrapping_add(68usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			t31 = R([vandq_u32(t31[0], t32[0])]);
			if !any(&t31) { break; }
			let mut t33 = Z1;
			x14 = x11.wrapping_add(x13.wrapping_mul(136u32));
			if (((x0.wrapping_add(72usize).wrapping_add(72usize) as *const u32).read_unaligned()) == (3u32)) {
				x15 = (x0.wrapping_add(72usize).wrapping_add(76usize) as *const u32).read_unaligned().wrapping_add(x13);
				let t34: R<1>;
				let t35 = bits(&t31);
				if t35.count_ones() <= 2 {
					let mut t36 = [0u32; 8];
					let mut t37 = t35;
					while t37 != 0 {
						let j = t37.trailing_zeros() as usize;
						t37 &= t37 - 1;
						let t38 = ie943971df8d11813(l, lid0, splat(u32::MAX), x0.wrapping_add(72usize), x13, 0u32, 0u32);
						t36[j] = t38;
					}
					t34 = core::mem::transmute::<[u32; 8], R<1>>(t36);
				} else {
					let t39 = ie943971df8d11813(l, lid0, t31, x0.wrapping_add(72usize), x13, 0u32, 0u32);
					t34 = splat(t39);
				}
				let t40 = i6ce02311172e468e(l, lid0, t31, (x0.wrapping_add(72usize) as *const *const u8).read_unaligned(), t34);
				let t41: R<1>;
				let t42 = bits(&t31);
				if t42.count_ones() <= 2 {
					let mut t43 = [0u32; 8];
					let mut t44 = t42;
					while t44 != 0 {
						let j = t44.trailing_zeros() as usize;
						t44 &= t44 - 1;
						let t45: u32 = (x0.wrapping_add(72usize).wrapping_add(68usize) as *const u32).read_unaligned().wrapping_add(x15);
						let t46 = ie943971df8d11813(l, lid0, splat(u32::MAX), x0.wrapping_add(72usize), t45, 0u32, 0u32);
						t43[j] = t46;
					}
					t41 = core::mem::transmute::<[u32; 8], R<1>>(t43);
				} else {
					let t47: u32 = (x0.wrapping_add(72usize).wrapping_add(68usize) as *const u32).read_unaligned().wrapping_add(x15);
					let t48 = ie943971df8d11813(l, lid0, t31, x0.wrapping_add(72usize), t47, 0u32, 0u32);
					t41 = splat(t48);
				}
				let t49 = splat(56u32);
				let t50: R<1> = R([vaddq_u32(t41[0], t49[0])]);
				let t51 = ix_on(t31, t50);
				let t52 = ld_u32((x0.wrapping_add(72usize) as *const *const u8).read_unaligned() as *const u8, t51, 1);
				let t53 = i5adaee2aacec7037(l, lid0, t31, t40.as_ptr(), t52);
				let t54 = iota(0u32);
				let t55 = ix_on(t31, t54);
				let t56 = ld_u32((t53.as_ptr() as *const u8) as *const u8, t55, 64);
				let t57 = splat(5u32);
				let t58: R<1> = R([vceqq_u32(t56[0], t57[0])]);
				let mut t59 = Z1;
				let t60: R<1> = R([vandq_u32(t31[0], t58[0])]);
				let t61: R<1> = R([vbicq_u32(t31[0], t58[0])]);
				{
					let t62 = splat(2u32);
					t59 = R([vbslq_u32(t60[0], t62[0], t59[0])]);
				}
				{
					let t63 = Z1;
					t59 = R([vbslq_u32(t61[0], t63[0], t59[0])]);
				}
				let t64 = ix_on(t31, t54);
				let t65 = ld_u32((t53.as_ptr() as *const u8) as *const u8, t64, 64);
				let t66: R<1> = R([vceqq_u32(t65[0], t57[0])]);
				let mut t67 = Z1;
				let t68: R<1> = R([vandq_u32(t31[0], t66[0])]);
				let t69: R<1> = R([vbicq_u32(t31[0], t66[0])]);
				{
					let t70 = splat(x15);
					t67 = R([vbslq_u32(t68[0], t70[0], t67[0])]);
				}
				{
					let t71 = Z1;
					t67 = R([vbslq_u32(t69[0], t71[0], t67[0])]);
				}
				let t72 = splat(x14.wrapping_add(8u32));
				let t73 = ieaedb899d4ed0fe0(l, lid0, t31, x1, x0.wrapping_add(72usize), t72, t53.as_ptr() as *const u8, 0u32, t59, x13, t67, 0u32, arg5);
				let t74: R<1> = R([vmvnq_u32(t73[0])]);
				let t75: R<1> = R([vandq_u32(t31[0], t74[0])]);
				{
					live = R([vbicq_u32(live[0], t75[0])]);
				}
				let t76: R<1> = R([vbicq_u32(vandq_u32(t31[0], live[0]), t33[0])]);
				if any(&t76) {
					t33 = R([vorrq_u32(t33[0], t76[0])]);
				}
			}
			let t77: R<1> = R([vbicq_u32(vandq_u32(t31[0], live[0]), t33[0])]);
			if any(&t77) {
				let t78: R<1>;
				let t79 = bits(&t77);
				if t79.count_ones() <= 2 {
					let mut t80 = [0u32; 8];
					let mut t81 = t79;
					while t81 != 0 {
						let j = t81.trailing_zeros() as usize;
						t81 &= t81 - 1;
						let t82 = ie943971df8d11813(l, lid0, splat(u32::MAX), x0.wrapping_add(72usize), x13, 0u32, 0u32);
						t80[j] = t82;
					}
					t78 = core::mem::transmute::<[u32; 8], R<1>>(t80);
				} else {
					let t83 = ie943971df8d11813(l, lid0, t77, x0.wrapping_add(72usize), x13, 0u32, 0u32);
					t78 = splat(t83);
				}
				let t84 = i612216985ae4b04f(l, lid0, t77, (x0.wrapping_add(72usize) as *const *const u8).read_unaligned(), t78);
				if any(&t77) { core::ptr::copy(t84.as_ptr(), (x18.as_mut_ptr() as *const u8) as *mut u8, 64); }
				if any(&t77) { core::ptr::copy(t84.as_ptr(), (x19.as_mut_ptr() as *const u8) as *mut u8, 64); }
				x20 = 0u32;
				x21 = 0u32;
				x22 = 0u32;
				x23 = 0u32;
				let t85: R<1>;
				let t86 = bits(&t77);
				if t86.count_ones() <= 2 {
					let mut t87 = [0u32; 8];
					let mut t88 = t86;
					while t88 != 0 {
						let j = t88.trailing_zeros() as usize;
						t88 &= t88 - 1;
						let t89 = ie943971df8d11813(l, lid0, splat(u32::MAX), x0.wrapping_add(72usize), x13, 0u32, 0u32);
						t87[j] = t89;
					}
					t85 = core::mem::transmute::<[u32; 8], R<1>>(t87);
				} else {
					let t90 = ie943971df8d11813(l, lid0, t77, x0.wrapping_add(72usize), x13, 0u32, 0u32);
					t85 = splat(t90);
				}
				let t91 = i6ce02311172e468e(l, lid0, t77, (x0.wrapping_add(72usize) as *const *const u8).read_unaligned(), t85);
				let t92 = splat64((t91.as_ptr() as *const i64).read_unaligned() as u64);
				x24_0 = R(core::array::from_fn(|r| vbslq_u32(t77[0], t92[r], x24_0[r])));
				let t93 = splat64((t91.as_ptr().wrapping_add(8) as *const i64).read_unaligned() as u64);
				x24_8 = R(core::array::from_fn(|r| vbslq_u32(t77[0], t93[r], x24_8[r])));
				x25 = x24_8 - x24_0;
				let mut t94 = splat(if (x0.wrapping_add(72usize).wrapping_add(64usize) as *const u32).read_unaligned() >= 2u32 { u32::MAX } else { 0 });
				if ((((x0.wrapping_add(72usize).wrapping_add(64usize) as *const u32).read_unaligned()) >= (2u32))) {
					let t95 = lt64s(x24_8, x24_0);
					let mut t96 = Z1;
					let t97: R<1> = R([vandq_u32(t77[0], t95[0])]);
					let t98: R<1> = R([vbicq_u32(t77[0], t95[0])]);
					{
						let t99 = splat(0i32 as u32);
						t96 = R([vbslq_u32(t97[0], t99[0], t96[0])]);
					}
					{
						let t100 = ge64(x25, splat64(1u64.wrapping_shl(18u64 as u32)));
						let t101: R<1> = R([vshrq_n_u32::<31>(t100[0])]);
						t96 = R([vbslq_u32(t98[0], t101[0], t96[0])]);
					}
					t94 = R([vtstq_u32(t96[0], t96[0])]);
				}
				let t102: R<1> = R([vandq_u32(t94[0], t77[0])]);
				if any(&t102) {
					let t103: R<2>;
					let t104 = bits(&t77);
					if t104.count_ones() <= 2 {
						let mut t105 = [0u32; 16];
						let mut t106 = t104;
						while t106 != 0 {
							let j = t106.trailing_zeros() as usize;
							t106 &= t106 - 1;
							let t107 = ie9c6e8adeb442da2(l, lid0, splat(u32::MAX), t84.as_ptr(), t84.as_ptr(), 0i32 != 0);
							let t108: u64 = t107;
							t105[j] = t108 as u32;
							t105[8 + j] = (t108 >> 32) as u32;
						}
						t103 = core::mem::transmute::<[u32; 16], R<2>>(t105);
					} else {
						let t109 = ie9c6e8adeb442da2(l, lid0, t77, t84.as_ptr(), t84.as_ptr(), 0i32 != 0);
						t103 = splat64(t109);
					}
					x26 = R(core::array::from_fn(|r| vbslq_u32(t77[0], t103[r], x26[r])));
					let t110: R<1>;
					let t111 = bits(&t77);
					if t111.count_ones() <= 2 {
						let mut t112 = [0u32; 8];
						let mut t113 = t111;
						while t113 != 0 {
							let j = t113.trailing_zeros() as usize;
							t113 &= t113 - 1;
							let t114 = ie943971df8d11813(l, lid0, splat(u32::MAX), x0.wrapping_add(72usize), x13, 0u32, 1u32);
							t112[j] = t114;
						}
						t110 = core::mem::transmute::<[u32; 8], R<1>>(t112);
					} else {
						let t115 = ie943971df8d11813(l, lid0, t77, x0.wrapping_add(72usize), x13, 0u32, 1u32);
						t110 = splat(t115);
					}
					let t116 = i612216985ae4b04f(l, lid0, t77, (x0.wrapping_add(72usize) as *const *const u8).read_unaligned(), t110);
					let t117: R<1>;
					let t118 = bits(&t77);
					if t118.count_ones() <= 2 {
						let mut t119 = [0u32; 8];
						let mut t120 = t118;
						while t120 != 0 {
							let j = t120.trailing_zeros() as usize;
							t120 &= t120 - 1;
							let t121 = ie943971df8d11813(l, lid0, splat(u32::MAX), x0.wrapping_add(72usize), x13, 0u32, 2u32);
							t119[j] = t121;
						}
						t117 = core::mem::transmute::<[u32; 8], R<1>>(t119);
					} else {
						let t122 = ie943971df8d11813(l, lid0, t77, x0.wrapping_add(72usize), x13, 0u32, 2u32);
						t117 = splat(t122);
					}
					let t123 = i612216985ae4b04f(l, lid0, t77, (x0.wrapping_add(72usize) as *const *const u8).read_unaligned(), t117);
					let t124: R<2>;
					let t125 = bits(&t77);
					if t125.count_ones() <= 2 {
						let mut t126 = [0u32; 16];
						let mut t127 = t125;
						while t127 != 0 {
							let j = t127.trailing_zeros() as usize;
							t127 &= t127 - 1;
							let t128 = ie9c6e8adeb442da2(l, lid0, splat(u32::MAX), t116.as_ptr(), t123.as_ptr(), 1i32 != 0);
							let t129: u64 = t128;
							t126[j] = t129 as u32;
							t126[8 + j] = (t129 >> 32) as u32;
						}
						t124 = core::mem::transmute::<[u32; 16], R<2>>(t126);
					} else {
						let t130 = ie9c6e8adeb442da2(l, lid0, t77, t116.as_ptr(), t123.as_ptr(), 1i32 != 0);
						t124 = splat64(t130);
					}
					let t131 = lt64(t124, x26);
					let t132: R<1> = R([vandq_u32(t131[0], t77[0])]);
					if any(&t132) {
						let t133: R<2>;
						let t134 = bits(&t77);
						if t134.count_ones() <= 2 {
							let mut t135 = [0u32; 16];
							let mut t136 = t134;
							while t136 != 0 {
								let j = t136.trailing_zeros() as usize;
								t136 &= t136 - 1;
								let t137 = ie9c6e8adeb442da2(l, lid0, splat(u32::MAX), t116.as_ptr(), t123.as_ptr(), 1i32 != 0);
								let t138: u64 = t137;
								t135[j] = t138 as u32;
								t135[8 + j] = (t138 >> 32) as u32;
							}
							t133 = core::mem::transmute::<[u32; 16], R<2>>(t135);
						} else {
							let t139 = ie9c6e8adeb442da2(l, lid0, t77, t116.as_ptr(), t123.as_ptr(), 1i32 != 0);
							t133 = splat64(t139);
						}
						x26 = R(core::array::from_fn(|r| vbslq_u32(t77[0], t133[r], x26[r])));
						if any(&t77) { core::ptr::copy(t116.as_ptr(), (x18.as_mut_ptr() as *const u8) as *mut u8, 64); }
						if any(&t77) { core::ptr::copy(t123.as_ptr(), (x19.as_mut_ptr() as *const u8) as *mut u8, 64); }
						x20 = 18u32;
						x22 = 1u32;
						x23 = 2u32;
					}
					let t140: R<1>;
					let t141 = bits(&t77);
					if t141.count_ones() <= 2 {
						let mut t142 = [0u32; 8];
						let mut t143 = t141;
						while t143 != 0 {
							let j = t143.trailing_zeros() as usize;
							t143 &= t143 - 1;
							let t144 = i59c15114f03ac938(l, lid0, splat(u32::MAX), x3, (x0.wrapping_add(72usize).wrapping_add(68usize) as *const u32).read_unaligned(), x13);
							t142[j] = t144;
						}
						t140 = core::mem::transmute::<[u32; 8], R<1>>(t142);
					} else {
						let t145 = i59c15114f03ac938(l, lid0, t77, x3, (x0.wrapping_add(72usize).wrapping_add(68usize) as *const u32).read_unaligned(), x13);
						t140 = splat(t145);
					}
					x29 = t140;
					let t146 = Z1;
					let t147: R<1> = R([vcneq_u32(x29[0], t146[0])]);
					let t148: R<1> = R([vandq_u32(t147[0], t77[0])]);
					if any(&t148) {
						let t149 = splat(2u32);
						let t150: R<1> = R([vceqq_u32(x29[0], t149[0])]);
						let t151: R<1> = R([vbicq_u32(t77[0], t150[0])]);
						let mut t152: R<1> = t150;
						if any(&t151) {
							let t153: R<1>;
							let t154 = bits(&t151);
							if t154.count_ones() <= 2 {
								let mut t155 = [0u32; 8];
								let mut t156 = t154;
								while t156 != 0 {
									let j = t156.trailing_zeros() as usize;
									t156 &= t156 - 1;
									let t157 = ie943971df8d11813(l, lid0, splat(u32::MAX), x0.wrapping_add(72usize), x13, 0u32, 0u32);
									t155[j] = t157;
								}
								t153 = core::mem::transmute::<[u32; 8], R<1>>(t155);
							} else {
								let t158 = ie943971df8d11813(l, lid0, t151, x0.wrapping_add(72usize), x13, 0u32, 0u32);
								t153 = splat(t158);
							}
							let t159 = splat(88u32);
							let t160: R<1> = R([vaddq_u32(t153[0], t159[0])]);
							let t161 = ix_on(t151, t160);
							let t162 = ld_u32((x0.wrapping_add(72usize) as *const *const u8).read_unaligned() as *const u8, t161, 1);
							let t163: R<1> = R([vceqq_u32(t162[0], t146[0])]);
							t152 = R([vbslq_u32(t151[0], t163[0], t152[0])]);
						}
						let t164: R<1> = R([vandq_u32(t152[0], t77[0])]);
						if any(&t164) {
							let t165: R<1>;
							let t166 = bits(&t77);
							if t166.count_ones() <= 2 {
								let mut t167 = [0u32; 8];
								let mut t168 = t166;
								while t168 != 0 {
									let j = t168.trailing_zeros() as usize;
									t168 &= t168 - 1;
									let t169 = ie943971df8d11813(l, lid0, splat(u32::MAX), x0.wrapping_add(72usize), x13, 0u32, 3u32);
									t167[j] = t169;
								}
								t165 = core::mem::transmute::<[u32; 8], R<1>>(t167);
							} else {
								let t170 = ie943971df8d11813(l, lid0, t77, x0.wrapping_add(72usize), x13, 0u32, 3u32);
								t165 = splat(t170);
							}
							let t171 = i612216985ae4b04f(l, lid0, t77, (x0.wrapping_add(72usize) as *const *const u8).read_unaligned(), t165);
							let t172: R<2>;
							let t173 = bits(&t77);
							if t173.count_ones() <= 2 {
								let mut t174 = [0u32; 16];
								let mut t175 = t173;
								while t175 != 0 {
									let j = t175.trailing_zeros() as usize;
									t175 &= t175 - 1;
									let t176 = ie9c6e8adeb442da2(l, lid0, splat(u32::MAX), t171.as_ptr(), t171.as_ptr(), 0i32 != 0);
									let t177: u64 = t176;
									t174[j] = t177 as u32;
									t174[8 + j] = (t177 >> 32) as u32;
								}
								t172 = core::mem::transmute::<[u32; 16], R<2>>(t174);
							} else {
								let t178 = ie9c6e8adeb442da2(l, lid0, t77, t171.as_ptr(), t171.as_ptr(), 0i32 != 0);
								t172 = splat64(t178);
							}
							let t179 = lt64(t172, x26);
							let t180: R<1> = R([vandq_u32(t179[0], t77[0])]);
							if any(&t180) {
								let t181: R<2>;
								let t182 = bits(&t77);
								if t182.count_ones() <= 2 {
									let mut t183 = [0u32; 16];
									let mut t184 = t182;
									while t184 != 0 {
										let j = t184.trailing_zeros() as usize;
										t184 &= t184 - 1;
										let t185 = ie9c6e8adeb442da2(l, lid0, splat(u32::MAX), t171.as_ptr(), t171.as_ptr(), 0i32 != 0);
										let t186: u64 = t185;
										t183[j] = t186 as u32;
										t183[8 + j] = (t186 >> 32) as u32;
									}
									t181 = core::mem::transmute::<[u32; 16], R<2>>(t183);
								} else {
									let t187 = ie9c6e8adeb442da2(l, lid0, t77, t171.as_ptr(), t171.as_ptr(), 0i32 != 0);
									t181 = splat64(t187);
								}
								x26 = R(core::array::from_fn(|r| vbslq_u32(t77[0], t181[r], x26[r])));
								if any(&t77) { core::ptr::copy(t171.as_ptr(), (x18.as_mut_ptr() as *const u8) as *mut u8, 64); }
								x20 = 0u32;
								x21 = 1u32;
								x22 = 3u32;
							}
						}
						let t188: R<1>;
						let t189 = bits(&t77);
						if t189.count_ones() <= 2 {
							let mut t190 = [0u32; 8];
							let mut t191 = t189;
							while t191 != 0 {
								let j = t191.trailing_zeros() as usize;
								t191 &= t191 - 1;
								let t192 = ie943971df8d11813(l, lid0, splat(u32::MAX), x0.wrapping_add(72usize), x13, 0u32, 4u32);
								t190[j] = t192;
							}
							t188 = core::mem::transmute::<[u32; 8], R<1>>(t190);
						} else {
							let t193 = ie943971df8d11813(l, lid0, t77, x0.wrapping_add(72usize), x13, 0u32, 4u32);
							t188 = splat(t193);
						}
						let t194 = i612216985ae4b04f(l, lid0, t77, (x0.wrapping_add(72usize) as *const *const u8).read_unaligned(), t188);
						let t195: R<1>;
						let t196 = bits(&t77);
						if t196.count_ones() <= 2 {
							let mut t197 = [0u32; 8];
							let mut t198 = t196;
							while t198 != 0 {
								let j = t198.trailing_zeros() as usize;
								t198 &= t198 - 1;
								let t199 = ie943971df8d11813(l, lid0, splat(u32::MAX), x0.wrapping_add(72usize), x13, 0u32, 5u32);
								t197[j] = t199;
							}
							t195 = core::mem::transmute::<[u32; 8], R<1>>(t197);
						} else {
							let t200 = ie943971df8d11813(l, lid0, t77, x0.wrapping_add(72usize), x13, 0u32, 5u32);
							t195 = splat(t200);
						}
						let t201 = i612216985ae4b04f(l, lid0, t77, (x0.wrapping_add(72usize) as *const *const u8).read_unaligned(), t195);
						let t202: R<2>;
						let t203 = bits(&t77);
						if t203.count_ones() <= 2 {
							let mut t204 = [0u32; 16];
							let mut t205 = t203;
							while t205 != 0 {
								let j = t205.trailing_zeros() as usize;
								t205 &= t205 - 1;
								let t206 = ie9c6e8adeb442da2(l, lid0, splat(u32::MAX), t194.as_ptr(), t201.as_ptr(), 1i32 != 0);
								let t207: u64 = t206;
								t204[j] = t207 as u32;
								t204[8 + j] = (t207 >> 32) as u32;
							}
							t202 = core::mem::transmute::<[u32; 16], R<2>>(t204);
						} else {
							let t208 = ie9c6e8adeb442da2(l, lid0, t77, t194.as_ptr(), t201.as_ptr(), 1i32 != 0);
							t202 = splat64(t208);
						}
						let t209 = lt64(t202, x26);
						let t210: R<1> = R([vandq_u32(t209[0], t77[0])]);
						if any(&t210) {
							if any(&t77) { core::ptr::copy(t194.as_ptr(), (x18.as_mut_ptr() as *const u8) as *mut u8, 64); }
							if any(&t77) { core::ptr::copy(t201.as_ptr(), (x19.as_mut_ptr() as *const u8) as *mut u8, 64); }
							x20 = 18u32;
							x21 = 1u32;
							x22 = 4u32;
							x23 = 5u32;
						}
					}
				}
				if any(&t77) { (x1.wrapping_add((x14.wrapping_add(0u32) as u64) as usize) as *mut u32).write_unaligned(x20); }
				if any(&t77) { (x1.wrapping_add((x14.wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(x21); }
				let t211 = icb7c57d74bbd43cb(l, lid0, t77, x1, x0.wrapping_add(72usize), x14.wrapping_add(8u32), x18.as_mut_ptr() as *const u8, 0u32, x13, x22, 0u32, arg5);
				let t212: R<1> = R([vmvnq_u32(t211[0])]);
				let t213: R<1> = R([vandq_u32(t77[0], t212[0])]);
				{
					live = R([vbicq_u32(live[0], t213[0])]);
				}
				let t214: R<1> = R([vbicq_u32(vandq_u32(t77[0], live[0]), t33[0])]);
				if any(&t214) {
					let mut t215 = splat(if x20 != 0u32 { u32::MAX } else { 0 });
					if (((x20) != (0u32))) {
						let t216 = icb7c57d74bbd43cb(l, lid0, t214, x1, x0.wrapping_add(72usize), x14.wrapping_add(72u32), x19.as_mut_ptr() as *const u8, 0u32, x13, x23, 0u32, arg5);
						t215 = R([vmvnq_u32(t216[0])]);
					}
					let t217: R<1> = R([vandq_u32(t214[0], t215[0])]);
					{
						live = R([vbicq_u32(live[0], t217[0])]);
					}
				}
			}
			let t218: R<1> = R([vandq_u32(t31[0], live[0])]);
			let t219 = x13;
			x13 = x13.wrapping_add(1u32);
			t31 = R([vandq_u32(t31[0], live[0])]);
		}
		if any(&live) {
			x33 = 0u32;
			let mut t220 = live;
			loop {
				let t221 = splat(if x33 < (x0.wrapping_add(72usize).wrapping_add(76usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
				t220 = R([vandq_u32(t220[0], t221[0])]);
				if !any(&t220) { break; }
				x34 = x12.wrapping_add(x33.wrapping_mul(200u32));
				let t222: R<1>;
				let t223 = bits(&t220);
				if t223.count_ones() <= 2 {
					let mut t224 = [0u32; 8];
					let mut t225 = t223;
					while t225 != 0 {
						let j = t225.trailing_zeros() as usize;
						t225 &= t225 - 1;
						let t226 = i99c9e386671eeeeb(l, lid0, splat(u32::MAX), x0.wrapping_add(72usize), x33, 0u32);
						t224[j] = t226;
					}
					t222 = core::mem::transmute::<[u32; 8], R<1>>(t224);
				} else {
					let t227 = i99c9e386671eeeeb(l, lid0, t220, x0.wrapping_add(72usize), x33, 0u32);
					t222 = splat(t227);
				}
				let t228 = i612216985ae4b04f(l, lid0, t220, (x0.wrapping_add(72usize) as *const *const u8).read_unaligned(), t222);
				let t229 = icb7c57d74bbd43cb(l, lid0, t220, x1, x0.wrapping_add(72usize), x34.wrapping_add(8u32), t228.as_ptr(), 1u32, x33, 0u32, 0u32, arg5);
				let t230: R<1> = R([vmvnq_u32(t229[0])]);
				let t231: R<1> = R([vandq_u32(t220[0], t230[0])]);
				{
					live = R([vbicq_u32(live[0], t231[0])]);
				}
				let t232: R<1> = R([vandq_u32(t220[0], live[0])]);
				if any(&t232) {
					let t233: R<1>;
					let t234 = bits(&t232);
					if t234.count_ones() <= 2 {
						let mut t235 = [0u32; 8];
						let mut t236 = t234;
						while t236 != 0 {
							let j = t236.trailing_zeros() as usize;
							t236 &= t236 - 1;
							let t237 = i99c9e386671eeeeb(l, lid0, splat(u32::MAX), x0.wrapping_add(72usize), x33, 1u32);
							t235[j] = t237;
						}
						t233 = core::mem::transmute::<[u32; 8], R<1>>(t235);
					} else {
						let t238 = i99c9e386671eeeeb(l, lid0, t232, x0.wrapping_add(72usize), x33, 1u32);
						t233 = splat(t238);
					}
					let t239 = i612216985ae4b04f(l, lid0, t232, (x0.wrapping_add(72usize) as *const *const u8).read_unaligned(), t233);
					let t240 = icb7c57d74bbd43cb(l, lid0, t232, x1, x0.wrapping_add(72usize), x34.wrapping_add(72u32), t239.as_ptr(), 1u32, x33, 1u32, 0u32, arg5);
					let t241: R<1> = R([vmvnq_u32(t240[0])]);
					let t242: R<1> = R([vandq_u32(t232[0], t241[0])]);
					{
						live = R([vbicq_u32(live[0], t242[0])]);
					}
					let t243: R<1> = R([vandq_u32(t232[0], live[0])]);
					if any(&t243) {
						let t244: R<1>;
						let t245 = bits(&t243);
						if t245.count_ones() <= 2 {
							let mut t246 = [0u32; 8];
							let mut t247 = t245;
							while t247 != 0 {
								let j = t247.trailing_zeros() as usize;
								t247 &= t247 - 1;
								let t248: u32 = (x0.wrapping_add(72usize).wrapping_add(68usize) as *const u32).read_unaligned().wrapping_add((x0.wrapping_add(72usize).wrapping_add(80usize) as *const u32).read_unaligned()).wrapping_add(x33);
								let t249 = ie943971df8d11813(l, lid0, splat(u32::MAX), x0.wrapping_add(72usize), t248, 0u32, 0u32);
								t246[j] = t249;
							}
							t244 = core::mem::transmute::<[u32; 8], R<1>>(t246);
						} else {
							let t250: u32 = (x0.wrapping_add(72usize).wrapping_add(68usize) as *const u32).read_unaligned().wrapping_add((x0.wrapping_add(72usize).wrapping_add(80usize) as *const u32).read_unaligned()).wrapping_add(x33);
							let t251 = ie943971df8d11813(l, lid0, t243, x0.wrapping_add(72usize), t250, 0u32, 0u32);
							t244 = splat(t251);
						}
						let t252 = i612216985ae4b04f(l, lid0, t243, (x0.wrapping_add(72usize) as *const *const u8).read_unaligned(), t244);
						let t253: u32 = (x0.wrapping_add(72usize).wrapping_add(68usize) as *const u32).read_unaligned().wrapping_add((x0.wrapping_add(72usize).wrapping_add(80usize) as *const u32).read_unaligned()).wrapping_add(x33);
						let t254 = icb7c57d74bbd43cb(l, lid0, t243, x1, x0.wrapping_add(72usize), x34.wrapping_add(136u32), t252.as_ptr(), 0u32, t253, 0u32, 0u32, arg5);
						let t255: R<1> = R([vmvnq_u32(t254[0])]);
						let t256: R<1> = R([vandq_u32(t243[0], t255[0])]);
						{
							live = R([vbicq_u32(live[0], t256[0])]);
						}
					}
				}
				let t257: R<1> = R([vandq_u32(t220[0], live[0])]);
				let t258 = x33;
				x33 = x33.wrapping_add(1u32);
				t220 = R([vandq_u32(t220[0], live[0])]);
			}
		}
	}
}

/// `src_item`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie513e820767d760f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, mut x1: R<1>, x2: &mut R<1>, x3: &mut R<1>) -> [[u8; 80]; 8] {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(24usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(28usize) as *const u32).read_unaligned();
	let mut x4 = [[0u8; 80]; 8];
	let mut x5: u32 = 0;
	let [mut x6, mut x7] = [Z1; 2];
	let mut live = k;
	let mut res: [[u8; 80]; 8] = [[0u8; 80]; 8];
	if !any(&live) { return res; }
	let t0 = i16b54f199ba73658(l, lid0, live, a0, a1);
	let t1 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 80); } }
	x5 = 0u32;
	let mut t2 = live;
	loop {
		let t3 = splat(if true { u32::MAX } else { 0 });
		t2 = R([vandq_u32(t2[0], t3[0])]);
		if !any(&t2) { break; }
		let t4 = iota(0u32);
		let t5 = ix_on(t2, t4);
		let t6 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t5, 80);
		let t7 = ix_on(t2, t4);
		let t8 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t7, 80);
		x6 = R([vsubq_u32(t6[0], t8[0])]);
		let t9: R<1>;
		let t10 = bits(&t2);
		if t10.count_ones() <= 2 {
			let mut t11 = [0u32; 8];
			let mut t12 = t10;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
				let t14 = iee711960cdf35c4e(l, lid0, splat(u32::MAX), t13);
				t11[j] = t14;
			}
			t9 = core::mem::transmute::<[u32; 8], R<1>>(t11);
		} else {
			t9 = i509417f24d424a76(l, lid0, t2, x4.as_mut_ptr() as *const u8, 0u32);
		}
		x7 = t9;
		let t15: R<1> = R([vaddq_u32(x6[0], x7[0])]);
		let t16: R<1> = R([vcltq_u32(x1[0], t15[0])]);
		let t17 = splat(if x5.wrapping_add(1u32) == a2 { u32::MAX } else { 0 });
		let t18: R<1> = R([vorrq_u32(t16[0], t17[0])]);
		let t19: R<1> = R([vandq_u32(t2[0], t18[0])]);
		if any(&t19) {
			let t20: R<1> = R([vcgeq_u32(x1[0], x6[0])]);
			(*x3) = R([vbslq_u32(t19[0], t20[0], (*x3)[0])]);
			let mut t21 = Z1;
			let t22: R<1> = R([vandq_u32(t19[0], (*x3)[0])]);
			let t23: R<1> = R([vbicq_u32(t19[0], (*x3)[0])]);
			if any(&t22) {
				let t24 = ix_on(t22, t4);
				let t25 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t24, 80);
				let t26 = ix_on(t22, t4);
				let t27 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t26, 80);
				let t28: R<1>;
				let t29 = bits(&t22);
				if t29.count_ones() <= 2 {
					let t30 = core::mem::transmute::<R<2>, [u32; 16]>(t27);
					let mut t31 = [0u32; 8];
					let mut t32 = t29;
					while t32 != 0 {
						let j = t32.trailing_zeros() as usize;
						t32 &= t32 - 1;
						let t33 = ie713fe6cb41d6eb5(l, lid0, splat(u32::MAX), ((t30[8 + j] as u64) << 32 | t30[j] as u64) as usize as *const u8);
						t31[j] = t33;
					}
					t28 = core::mem::transmute::<[u32; 8], R<1>>(t31);
				} else {
					t28 = i802454d4e888592b(l, lid0, t22, t27);
				}
				let t34: R<1> = R([vaddq_u32(t28[0], x1[0])]);
				let t35: R<1> = R([vsubq_u32(t34[0], x6[0])]);
				let t36: R<2>;
				let t37 = bits(&t22);
				if t37.count_ones() <= 2 {
					let t38 = core::mem::transmute::<R<2>, [u32; 16]>(t25);
					let t39 = core::mem::transmute::<R<1>, [u32; 8]>(t35);
					let mut t40 = [0u32; 16];
					let mut t41 = t37;
					while t41 != 0 {
						let j = t41.trailing_zeros() as usize;
						t41 &= t41 - 1;
						let t42 = i3a417d984f1399d3(l, lid0, splat(u32::MAX), ((t38[8 + j] as u64) << 32 | t38[j] as u64) as usize as *const u8, t39[j], 1u32);
						t40[j] = vgetq_lane_u32::<0>(t42[0]);
						t40[8 + j] = vgetq_lane_u32::<0>(t42[1]);
					}
					t36 = core::mem::transmute::<[u32; 16], R<2>>(t40);
				} else {
					let t43 = splat(1u32);
					t36 = i8662c43f4e55a1aa(l, lid0, t22, t25, t35, t43);
				}
				let t44: R<1> = R([t36[0]]);
				t21 = R([vbslq_u32(t22[0], t44[0], t21[0])]);
			}
			if any(&t23) {
				let t45 = ix_on(t23, t4);
				let t46 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t45, 80);
				let t47: R<1> = R([vaddq_u32(t46[0], x1[0])]);
				t21 = R([vbslq_u32(t23[0], t47[0], t21[0])]);
			}
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t19[0], t21[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
			let t48 = core::mem::transmute::<R<1>, [u32; 8]>(t19);
			for j in 0..8 { if t48[j] != 0 { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
			live = R([vbicq_u32(live[0], t19[0])]);
		}
		let t49: R<1> = R([vandq_u32(t2[0], live[0])]);
		if any(&t49) {
			let t50: R<1> = R([vaddq_u32(x6[0], x7[0])]);
			x1 = R([vsubq_u32(x1[0], t50[0])]);
			let t51 = ix_on(t49, t4);
			let t52 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t51, 80);
			let t53 = splat64(a0 as usize as u64);
			let t54 = i8606449c724b172b(l, lid0, t49, t53, t52);
			let t55 = core::mem::transmute::<R<1>, [u32; 8]>(t49);
			for j in 0..8 { if t55[j] != 0 { core::ptr::copy(((t54.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 80); } }
		}
		let t56: R<1> = R([vandq_u32(t2[0], live[0])]);
		let t57 = x5;
		x5 = x5.wrapping_add(1u32);
		t2 = R([vandq_u32(t2[0], live[0])]);
	}
	res
}

/// `po_drawn`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie51ef951ba3c88d5(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: u64, x3: R<1>) {
	let mut x5: u32 = 0;
	let [mut x7, mut x8] = [Z1; 2];
	let [mut x4, mut x6] = [Z2; 2];
	let mut live = k;
	if !any(&live) { return; }
	i552d74c646e1f3d0(l, lid0, live, x0, x1);
	let t0: R<1> = R([x3[0]]);
	let t1 = cat_w(t0, Z1) * splat64(11400714819323198485u64);
	x4 = splat64(x2) ^ t1;
	x5 = 63u32;
	loop {
		if !(x5 >= 1u32) { break; }
		x4 = x4 + splat64(11400714819323198485u64);
		x6 = x4;
		let t2 = shr64(x6, 30u64 as u32);
		let t3 = x6 ^ t2;
		x6 = t3 * splat64(13787848793156543929u64);
		let t4 = shr64(x6, 27u64 as u32);
		let t5 = x6 ^ t4;
		x6 = t5 * splat64(10723151780598845931u64);
		let t6 = shr64(x6, 31u64 as u32);
		x6 = x6 ^ t6;
		let t7: u64 = x5.wrapping_add(1u32) as u64;
		let t8 = splat(t7 as u32);
		let t9 = splat((t7 >> 32) as u32);
		let (mut t10xl, mut t10xh, mut t10yl, mut t10yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
		vst1q_u32(t10xl.as_mut_ptr().add(0), x6[0]); vst1q_u32(t10xh.as_mut_ptr().add(0), x6[1]); vst1q_u32(t10yl.as_mut_ptr().add(0), t8[0]); vst1q_u32(t10yh.as_mut_ptr().add(0), t9[0]);
		for j in 0..8 { let q = (((t10xh[j] as u64) << 32 | t10xl[j] as u64) as u64).checked_rem(((t10yh[j] as u64) << 32 | t10yl[j] as u64) as u64).unwrap_or(0) as u64; t10xl[j] = q as u32; t10xh[j] = (q >> 32) as u32; }
		let t11: R<1> = R([vld1q_u32(t10xl.as_ptr().add(0))]);
		let t12: R<1> = R([vld1q_u32(t10xh.as_ptr().add(0))]);
		let t13 = cat_w(t11, t12);
		x7 = R([t13[0]]);
		let t14 = splat(24u32);
		let t15: R<1> = R([vaddq_u32(x1[0], t14[0])]);
		let t16 = splat(x5);
		let t17: R<1> = R([vaddq_u32(t15[0], t16[0])]);
		let t18 = ix_on(live, t17);
		x8 = ld_u8(x0 as *const u8, t18, 1);
		let t19: R<1> = R([vaddq_u32(x1[0], t14[0])]);
		let t20: R<1> = R([vaddq_u32(t19[0], x7[0])]);
		let t21 = ix_on(live, t20);
		let t22 = ld_u8(x0 as *const u8, t21, 1);
		let t23: R<1> = R([vaddq_u32(x1[0], t14[0])]);
		let t24 = splat(x5);
		let t25: R<1> = R([vaddq_u32(t23[0], t24[0])]);
		let t26 = words1(t25);
		stj_u8(live, t22, |j| (x0 as *mut u8).add(t26[j] as usize * 1));
		let t27: R<1> = R([vaddq_u32(x1[0], t14[0])]);
		let t28: R<1> = R([vaddq_u32(t27[0], x7[0])]);
		let t29 = words1(t28);
		stj_u8(live, x8, |j| (x0 as *mut u8).add(t29[j] as usize * 1));
		let t30 = x5;
		x5 = x5.wrapping_sub(1u32);
	}
}

/// `wv_run_walk`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie520913e88edc025(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: bool, x4: R<2>, x5: R<1>, mut x6: R<1>) -> R<1> {
	let [mut x7, mut x8, mut x11, mut x13, mut x14, mut x15] = [Z1; 6];
	let [mut x9, mut x10, mut x12] = [Z2; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iadb7f030fcd238ef(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i);
	let t1: R<1> = R([vandq_u32(live[0], t0[0])]);
	{
		res = R([vbslq_u32(t1[0], x6[0], res[0])]);
		live = R([vbicq_u32(live[0], t1[0])]);
	}
	if any(&live) {
		let t2 = Z1;
		x7 = t2;
		x8 = i4788c1015e49cff6(l, lid0, live, x0b, x0i, x1, x2, &mut x7);
		let t3 = splat(4294967295u32);
		let t4: R<1> = R([vceqq_u32(x8[0], t3[0])]);
		let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
		{
			res = R([vbslq_u32(t5[0], x6[0], res[0])]);
			live = R([vbicq_u32(live[0], t5[0])]);
		}
		if any(&live) {
			let t6 = iota(x0i);
			let t7 = ix_on(live, t6);
			x9 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(16u64 as usize) as *const u8, t7, 88);
			let t8 = addrs_w(x9, live);
			let t9 = ix_on(live, t6);
			let t10 = ld_u64(x0b as *const u8, t9, 88);
			let t11: R<2>;
			let t12 = bits(&live);
			if t12.count_ones() <= 2 {
				let t13 = core::mem::transmute::<R<2>, [u32; 16]>(t10);
				let t14 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut t15 = [0u32; 16];
				let mut t16 = t12;
				while t16 != 0 {
					let j = t16.trailing_zeros() as usize;
					t16 &= t16 - 1;
					let t17: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
					let t18 = ib6fb8de835a43ea0(l, lid0, splat(u32::MAX), ((t13[8 + j] as u64) << 32 | t13[j] as u64) as usize as *const u8, t17, t14[j]);
					let t19: u64 = t18 as usize as u64;
					t15[j] = t19 as u32;
					t15[8 + j] = (t19 >> 32) as u32;
				}
				t11 = core::mem::transmute::<[u32; 16], R<2>>(t15);
			} else {
				t11 = i102499986f683236(l, lid0, live, t10, x0b.wrapping_add(40u64 as usize), x0i, x2);
			}
			x10 = t11;
			let t20 = addrs_w(x10, live);
			let t21: R<1>;
			let t22 = bits(&live);
			if t22.count_ones() <= 2 {
				let t23 = core::mem::transmute::<R<2>, [u32; 16]>(x10);
				let mut t24 = [0u32; 8];
				let mut t25 = t22;
				while t25 != 0 {
					let j = t25.trailing_zeros() as usize;
					t25 &= t25 - 1;
					let t26 = i26a8d1968575724a(l, lid0, splat(u32::MAX), ((t23[8 + j] as u64) << 32 | t23[j] as u64) as usize as *const u8);
					t24[j] = t26;
				}
				t21 = core::mem::transmute::<[u32; 8], R<1>>(t24);
			} else {
				t21 = i6cd760f636978dbc(l, lid0, live, x10);
			}
			let t27 = splat(1u32);
			x11 = R([vsubq_u32(t21[0], t27[0])]);
			let t28 = ix_on(live, t6);
			let t29 = ld_u64(x0b as *const u8, t28, 88);
			let t30: R<2>;
			let t31 = bits(&live);
			if t31.count_ones() <= 2 {
				let t32 = core::mem::transmute::<R<2>, [u32; 16]>(t29);
				let mut t33 = [0u32; 16];
				let mut t34 = t31;
				while t34 != 0 {
					let j = t34.trailing_zeros() as usize;
					t34 &= t34 - 1;
					let t35 = i3190d2aeec91e013(l, lid0, splat(u32::MAX), ((t32[8 + j] as u64) << 32 | t32[j] as u64) as usize as *const u8);
					let t36: u64 = t35 as usize as u64;
					t33[j] = t36 as u32;
					t33[8 + j] = (t36 >> 32) as u32;
				}
				t30 = core::mem::transmute::<[u32; 16], R<2>>(t33);
			} else {
				t30 = i69fd804c4ed87f4a(l, lid0, live, t29);
			}
			x12 = t30;
			let t37 = addrs_w(x12, live);
			let t38: R<1> = R([x8[0]]);
			let t39 = x9 + cat_w(t38, Z1);
			x13 = lda_u32(t39, live);
			let mut t40 = live;
			loop {
				let t41: R<1> = R([vcneq_u32(x13[0], t2[0])]);
				t40 = R([vandq_u32(t40[0], t41[0])]);
				if !any(&t40) { break; }
				let mut t42 = Z1;
				x14 = R([vsubq_u32(x13[0], t27[0])]);
				x15 = ic57bd94cbd32bbe2(l, lid0, t40, x0b, x0i, x1, x10, x14);
				let t43: R<1> = R([vandq_u32(t40[0], x15[0])]);
				{
					i7055dc65d8783df3(l, lid0, t43, x12, 1u32);
				}
				let t44: R<1>;
				let t45 = bits(&t40);
				if t45.count_ones() <= 2 {
					let t46 = core::mem::transmute::<R<2>, [u32; 16]>(x10);
					let t47 = core::mem::transmute::<R<1>, [u32; 8]>(x14);
					let mut t48 = [0u32; 8];
					let mut t49 = t45;
					while t49 != 0 {
						let j = t49.trailing_zeros() as usize;
						t49 &= t49 - 1;
						let t50 = i831f1dd950df02ec(l, lid0, splat(u32::MAX), ((t46[8 + j] as u64) << 32 | t46[j] as u64) as usize as *const u8, t47[j]);
						t48[j] = t50 as u32;
					}
					t44 = core::mem::transmute::<[u32; 8], R<1>>(t48);
				} else {
					t44 = i1c16358baa90b734(l, lid0, t40, x10, x14);
				}
				let t51 = splat(0i32 as u32);
				let t52: R<1> = R([vcleq_s32(vreinterpretq_s32_u32(t44[0]), vreinterpretq_s32_u32(t51[0]))]);
				let t53: R<1> = R([vandq_u32(t40[0], t52[0])]);
				if any(&t53) {
					t42 = R([vorrq_u32(t42[0], t53[0])]);
				}
				let t54: R<1> = R([vbicq_u32(vandq_u32(t40[0], live[0]), t42[0])]);
				if any(&t54) {
					let t55: R<1>;
					let t56 = bits(&t54);
					if t56.count_ones() <= 2 {
						let mut t57 = [0u32; 8];
						let mut t58 = t56;
						while t58 != 0 {
							let j = t58.trailing_zeros() as usize;
							t58 &= t58 - 1;
							let t59: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
							let t60 = iaa91abd5026983eb(l, lid0, splat(u32::MAX), t59);
							t57[j] = if t60 { u32::MAX } else { 0 };
						}
						t55 = core::mem::transmute::<[u32; 8], R<1>>(t57);
					} else {
						t55 = i100cc1eab74b242c(l, lid0, t54, x0b.wrapping_add(40u64 as usize), x0i);
					}
					let t61: R<1> = R([vandq_u32(t54[0], t55[0])]);
					let mut t62: R<1> = t55;
					if any(&t61) {
						let t63: R<2>;
						let t64 = bits(&t61);
						if t64.count_ones() <= 2 {
							let t65 = core::mem::transmute::<R<2>, [u32; 16]>(x10);
							let t66 = core::mem::transmute::<R<1>, [u32; 8]>(x14);
							let t67 = core::mem::transmute::<R<1>, [u32; 8]>(x11);
							let mut t68 = [0u32; 16];
							let mut t69 = t64;
							while t69 != 0 {
								let j = t69.trailing_zeros() as usize;
								t69 &= t69 - 1;
								let t70 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t65[8 + j] as u64) << 32 | t65[j] as u64) as usize as *const u8, t66[j], t67[j]);
								let t71: u64 = t70 as u64;
								t68[j] = t71 as u32;
								t68[8 + j] = (t71 >> 32) as u32;
							}
							t63 = core::mem::transmute::<[u32; 16], R<2>>(t68);
						} else {
							t63 = ida10d64194e4ab8c(l, lid0, t61, x10, x14, x11);
						}
						let t72 = ix_on(t61, t6);
						let t73 = ld_u32(x0b.wrapping_add(40u64 as usize).wrapping_add(40u64 as usize) as *const u8, t72, 88);
						let t74: R<1> = R([t73[0]]);
						let t75 = lt64s(cat_w(t74, Z1), t63);
						t62 = R([vbslq_u32(t61[0], t75[0], t62[0])]);
					}
					let t76: R<1> = R([vandq_u32(t54[0], t62[0])]);
					if any(&t76) {
						t42 = R([vorrq_u32(t42[0], t76[0])]);
					}
					let t77: R<1> = R([vbicq_u32(vandq_u32(t54[0], live[0]), t42[0])]);
					if any(&t77) {
						let t78 = i227d7224d460d9db(l, lid0, t77, x0b, x0i, x1, x10, x14);
						let t79: R<1> = R([vmvnq_u32(t78[0])]);
						let t80: R<1> = R([vandq_u32(t77[0], t79[0])]);
						if any(&t80) {
							t42 = R([vorrq_u32(t42[0], t80[0])]);
						}
						let t81: R<1> = R([vbicq_u32(vandq_u32(t77[0], live[0]), t42[0])]);
						if any(&t81) {
							let t82 = splat(2147483648u32);
							let t83: R<1> = R([vorrq_u32(x14[0], t82[0])]);
							let t84: R<1>;
							let t85 = bits(&t81);
							if t85.count_ones() <= 2 {
								let t86 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
								let t87 = core::mem::transmute::<R<1>, [u32; 8]>(t83);
								let t88 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
								let t89 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
								let t90 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
								let mut t91 = [0u32; 8];
								let mut t92 = t85;
								while t92 != 0 {
									let j = t92.trailing_zeros() as usize;
									t92 &= t92 - 1;
									let t93 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t86[j], t87[j], 1i32, ((t88[8 + j] as u64) << 32 | t88[j] as u64) as usize as *const u8, t89[j], t90[j]);
									t91[j] = t93;
								}
								t84 = core::mem::transmute::<[u32; 8], R<1>>(t91);
							} else {
								let t94 = splat(1i32 as u32);
								t84 = i1db6f251ab9851b5(l, lid0, t81, x0b, x0i, x1, t83, t94, x4, x5, x6);
							}
							x6 = R([vbslq_u32(t81[0], t84[0], x6[0])]);
							if x3 {
								res = R([vbslq_u32(t81[0], x6[0], res[0])]);
								live = R([vbicq_u32(live[0], t81[0])]);
							}
						}
					}
				}
				let t95: R<1> = R([vandq_u32(t40[0], live[0])]);
				if any(&t95) {
					let t96: R<1> = R([vsubq_u32(x13[0], t27[0])]);
					let t97 = splat(4u32);
					let t98: R<1> = R([vmulq_u32(t97[0], t96[0])]);
					let t99: R<1> = R([vaddq_u32(x7[0], t98[0])]);
					let t100: R<1> = R([t99[0]]);
					let t101 = x9 + cat_w(t100, Z1);
					let t102 = lda_u32(t101, t95);
					x13 = R([vbslq_u32(t95[0], t102[0], x13[0])]);
				}
				t40 = R([vandq_u32(t40[0], live[0])]);
			}
			if any(&live) {
				res = R([vbslq_u32(live[0], x6[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `sk_remove`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie58a16a09f51e41b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, mut x2: u64) {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u64 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x4, mut x5, mut x11, mut x12] = [Z1; 4];
	let mut x3 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	let t0: u64;
	if ((x2) < ((x0 as *const u64).read_unaligned())) {
		t0 = x2;
	} else {
		t0 = (x0 as *const u64).read_unaligned();
	}
	x2 = t0;
	if ((x2) == (0u64)) {
		return;
	}
	x3 = i2359ab7ea0ed9f54(l, lid0, live, x1);
	x4 = i5aa00a19c3fbfef0(l, lid0, live, x3);
	x5 = i29557fe04999b2a7(l, lid0, live, x3);
	i399d9dc57ea65b75(l, lid0, live, x0, x3, (x2 as i64).wrapping_neg());
	(x0 as *mut u64).write_unaligned((x0 as *const u64).read_unaligned().wrapping_sub(x2));
	if (((x0.wrapping_add(8usize) as *const u64).read_unaligned()) == (2u64)) {
		i1d3b6fefd414058f(l, lid0, live, x0, x1, x2);
	} else {
		if (((x0.wrapping_add(8usize) as *const u64).read_unaligned()) == (1u64)) {
			ibc27f6f1b4d57d64(l, lid0, live, x0, x1, x2);
		} else {
			if (((x0.wrapping_add(8usize) as *const u64).read_unaligned()) == (0u64)) {
				let t1 = if4ff76c662f2ffb5(l, lid0, live, x0, x1, x2 as i64);
				let t2 = ne64(t1, splat64(0i64 as u64));
				let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
				{
					live = R([vbicq_u32(live[0], t3[0])]);
				}
				if any(&live) {
					x6 = 0u32;
					loop {
						if !(x6 < 256u32) { break; }
						(x0.wrapping_add(80usize).wrapping_add((x6 as u64) as usize) as *mut u8).write_unaligned(0u8);
						let t4 = x6;
						x6 = x6.wrapping_add(1u32);
					}
					x7 = 0u32;
					't5: loop {
						if !((x7 as u64) < (x0.wrapping_add(16usize) as *const u64).read_unaligned()) { break; }
						't6: {
							if (((x0.wrapping_add(1360usize).wrapping_add((((x7) as u64)).wrapping_mul(16u64) as usize).wrapping_add((1u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()) <= (0i64)) {
								break 't6;
							}
							let t7: i64 = (x0.wrapping_add(1360usize).wrapping_add((x7 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
							x8 = i39a4a961c3a90a2e(l, lid0, live, t7);
							x9 = i3baf8410a39a5cfd(l, lid0, live, x8);
							x10 = i1b82f67f19904546(l, lid0, live, x8);
							if ((x10) > ((((x0.wrapping_add(80usize).wrapping_add(((x9) as u64) as usize) as *const u8).read_unaligned()) as u32))) {
								(x0.wrapping_add(80usize).wrapping_add((x9 as u64) as usize) as *mut u8).write_unaligned(x10 as u8);
							}
						}
						let t8 = x7;
						x7 = x7.wrapping_add(1u32);
					}
				}
			} else {
				x11 = if322c36acae7367f(l, lid0, live, x4, x5);
				let t9 = ix_on(live, x11);
				let t10 = x0.wrapping_add(51536usize) as *const u32;
				let mut t11 = Z1;
				let t12 = words1(t9);
				t11 = ldj_u32(|j| t10.add(t12[j] as usize) as *const u8);
				let t13 = splat(x2 as u32);
				let t14: R<1> = R([vcgtq_u32(t11[0], t13[0])]);
				let mut t15 = Z1;
				let t16: R<1> = R([vandq_u32(live[0], t14[0])]);
				let t17: R<1> = R([vbicq_u32(live[0], t14[0])]);
				if any(&t16) {
					let t18 = ix_on(t16, x11);
					let t19 = x0.wrapping_add(51536usize) as *const u32;
					let mut t20 = Z1;
					let t21 = words1(t18);
					t20 = ldj_u32(|j| t19.add(t21[j] as usize) as *const u8);
					let t22 = splat(x2 as u32);
					let t23: R<1> = R([vsubq_u32(t20[0], t22[0])]);
					t15 = R([vbslq_u32(t16[0], t23[0], t15[0])]);
				}
				{
					let t24 = Z1;
					t15 = R([vbslq_u32(t17[0], t24[0], t15[0])]);
				}
				let t25 = words1(x11);
				stj_u32(live, t15, |j| (x0.wrapping_add(51536usize) as *mut u32).add(t25[j] as usize) as *mut u8);
				let t26 = splat(32u32);
				let t27: R<1> = R([vcltq_u32(x5[0], t26[0])]);
				let mut t28 = Z1;
				let t29: R<1> = R([vandq_u32(live[0], t27[0])]);
				let t30: R<1> = R([vbicq_u32(live[0], t27[0])]);
				{
					t28 = R([vbslq_u32(t29[0], x5[0], t28[0])]);
				}
				{
					t28 = R([vbslq_u32(t30[0], t26[0], t28[0])]);
				}
				x12 = t28;
				let t31 = ix_on(live, x11);
				let t32 = x0.wrapping_add(51536usize) as *const u32;
				let mut t33 = Z1;
				let t34 = words1(t31);
				t33 = ldj_u32(|j| t32.add(t34[j] as usize) as *const u8);
				let t35 = Z1;
				let t36: R<1> = R([vceqq_u32(t33[0], t35[0])]);
				let t37 = ix_on(live, x4);
				let t38 = ld_u8(x0.wrapping_add(80usize) as *const u8, t37, 1);
				let t39: R<1> = R([vcgeq_u32(x12[0], t38[0])]);
				let t40: R<1> = R([vandq_u32(t36[0], t39[0])]);
				let t41: R<1> = R([vandq_u32(live[0], t40[0])]);
				if any(&t41) {
					let t42 = i4fcc8480e509d425(l, lid0, t41, x0, x4);
					let t43 = words1(x4);
					stj_u8(t41, t42, |j| (x0.wrapping_add(80usize) as *mut u8).add(t43[j] as usize * 1));
				}
			}
		}
	}
}

/// `clif_f16_end`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie5f5e6748fa9c4c4(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = ic9547b89660574b4(l, lid0, live, x0, x1, x2);
	let t0 = i88ea015cc7f8dcef(l, lid0, live, x0, x1, x2);
	let t1 = i1ffe33dbef75b232(l, lid0, live, t0, x3);
	let t2: u32 = (x1.wrapping_add((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	let t3 = splat(t2);
	res = idac1e0f63776b4cc(l, lid0, live, t1, t3);
	return res;
}

/// `sk_log2_q30`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie602c99a527ef66b(l: &Launch, lid0: u32, k: R<1>, x0: u64) -> u64 {
	let mut x1: u64 = 0;
	let mut x2: u64 = 0;
	let mut x3: u64 = 0;
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	let t0 = i5923df5ac12442c6(l, lid0, live, x0);
	x1 = 63u64.wrapping_sub(t0 as u64);
	x2 = x0.wrapping_shl(30u64 as u32).wrapping_shr(x1 as u32);
	x3 = 0u64;
	x4 = 0u32;
	loop {
		if !(x4 < 30u32) { break; }
		x2 = x2.wrapping_mul(x2).wrapping_shr(30u64 as u32);
		x3 = x3.wrapping_shl(1u64 as u32);
		if ((x2) >= ((1u64).wrapping_shl((31u64) as u32))) {
			x2 = x2.wrapping_shr(1u64 as u32);
			x3 = x3 | 1u64;
		}
		let t1 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	res = x1.wrapping_shl(30u64 as u32) | x3;
	return res;
}

