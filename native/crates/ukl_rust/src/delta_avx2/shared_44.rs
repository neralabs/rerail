//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wv_key_lowest`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if95b3582f1a0fb2e(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: R<1>, x4: R<1>, x5: R<1>) -> R<1> {
	let mut x15 = [[0u8; 200]; 8];
	let mut x11: u32 = 0;
	let mut x19: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x12, mut x13, mut x16, mut x17, mut x18, mut x20, mut x21] = [Z1; 10];
	let [mut x9, mut x10, mut x14] = [Z2; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vceqq_u32(x5[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		res = R([vbslq_u32(t2[0], t0[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t3 = Z1;
		x6 = t3;
		x7 = t3;
		x8 = t3;
		let t4 = splat64(0i64 as u64);
		x9 = t4;
		x10 = t4;
		x11 = 0u32;
		let mut t5 = live;
		loop {
			let t6 = iota(x0i);
			let t7 = ix_on(t5, t6);
			let t8 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t7, 88);
			let t9: R<1>;
			let t10 = bits(&t5);
			if t10.count_ones() <= 2 {
				let t11 = core::mem::transmute::<R<2>, [u32; 16]>(t8);
				let t12 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let mut t13 = [0u32; 8];
				let mut t14 = t10;
				while t14 != 0 {
					let j = t14.trailing_zeros() as usize;
					t14 &= t14 - 1;
					let t15 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), ((t11[8 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8, t12[j]);
					t13[j] = t15;
				}
				t9 = core::mem::transmute::<[u32; 8], R<1>>(t13);
			} else {
				t9 = i6b371e870e33c626(l, lid0, t5, t8, x1);
			}
			let t16 = splat(x11);
			let t17: R<1> = R([vcltq_u32(t16[0], t9[0])]);
			let t18 = splat(2u32);
			let t19: R<1> = R([vcltq_u32(x6[0], t18[0])]);
			let t20: R<1> = R([vandq_u32(t17[0], t19[0])]);
			t5 = R([vandq_u32(t5[0], t20[0])]);
			if !any(&t5) { break; }
			let mut t21 = Z1;
			let t22 = ix_on(t5, t6);
			let t23 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t22, 88);
			let t24: R<1>;
			let t25 = bits(&t5);
			if t25.count_ones() <= 2 {
				let t26 = core::mem::transmute::<R<2>, [u32; 16]>(t23);
				let t27 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut t28 = [0u32; 8];
				let mut t29 = t25;
				while t29 != 0 {
					let j = t29.trailing_zeros() as usize;
					t29 &= t29 - 1;
					let t30 = ie84852a50376faf2(l, lid0, splat(u32::MAX), ((t26[8 + j] as u64) << 32 | t26[j] as u64) as usize as *const u8, t27[j], x11);
					t28[j] = t30;
				}
				t24 = core::mem::transmute::<[u32; 8], R<1>>(t28);
			} else {
				let t31 = splat(x11);
				t24 = i7c5854f00846a4b7(l, lid0, t5, t23, x2, t31);
			}
			x12 = t24;
			let t32 = ix_on(t5, t6);
			let t33 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t32, 88);
			let t34: R<1>;
			let t35 = bits(&t5);
			if t35.count_ones() <= 2 {
				let t36 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let mut t37 = [0u32; 8];
				let mut t38 = t35;
				while t38 != 0 {
					let j = t38.trailing_zeros() as usize;
					t38 &= t38 - 1;
					let t39 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t36[j], x11);
					t37[j] = t39;
				}
				t34 = core::mem::transmute::<[u32; 8], R<1>>(t37);
			} else {
				let t40 = splat(x11);
				t34 = i76407ef7fb0397e1(l, lid0, t5, x1, t40);
			}
			let t41: R<1> = R([t34[0]]);
			let t42 = t33 + cat_w(t41, Z1);
			x13 = lda_u32(t42, t5);
			let t43: R<1> = R([vceqq_u32(x12[0], t0[0])]);
			let t44 = splat(1u32);
			let t45: R<1> = R([vcneq_u32(x13[0], t44[0])]);
			let t46 = splat(4u32);
			let t47: R<1> = R([vcneq_u32(x13[0], t46[0])]);
			let t48: R<1> = R([vandq_u32(t45[0], t47[0])]);
			let t49 = splat(5u32);
			let t50: R<1> = R([vcneq_u32(x13[0], t49[0])]);
			let t51: R<1> = R([vandq_u32(t48[0], t50[0])]);
			let t52: R<1> = R([vorrq_u32(t43[0], t51[0])]);
			let t53: R<1> = R([vandq_u32(t5[0], t52[0])]);
			if any(&t53) {
				t21 = R([vorrq_u32(t21[0], t53[0])]);
			}
			let t54: R<1> = R([vbicq_u32(vandq_u32(t5[0], live[0]), t21[0])]);
			if any(&t54) {
				let t55: R<1> = R([vceqq_u32(x13[0], t44[0])]);
				let mut t56 = Z2;
				let t57: R<1> = R([vandq_u32(t54[0], t55[0])]);
				let t58: R<1> = R([vbicq_u32(t54[0], t55[0])]);
				if any(&t57) {
					let t59 = ix_on(t57, t6);
					let t60 = ld_u64(x0b as *const u8, t59, 88);
					let t61 = ix_on(t57, t6);
					let t62 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t61, 88);
					let t63 = splat(x11);
					let t64 = i63bb7d88164dfb91(l, lid0, t57, t60, t62, x2, x3, x4, t63);
					t56 = R(core::array::from_fn(|r| vbslq_u32(t57[0], t64[r], t56[r])));
				}
				if any(&t58) {
					let t65 = ix_on(t58, t6);
					let t66 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t65, 88);
					let t67: R<1>;
					let t68 = bits(&t58);
					if t68.count_ones() <= 2 {
						let t69 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
						let mut t70 = [0u32; 8];
						let mut t71 = t68;
						while t71 != 0 {
							let j = t71.trailing_zeros() as usize;
							t71 &= t71 - 1;
							let t72 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t69[j], x11);
							t70[j] = t72;
						}
						t67 = core::mem::transmute::<[u32; 8], R<1>>(t70);
					} else {
						let t73 = splat(x11);
						t67 = i76407ef7fb0397e1(l, lid0, t58, x1, t73);
					}
					let t74: R<2>;
					let t75 = bits(&t58);
					if t75.count_ones() <= 2 {
						let t76 = core::mem::transmute::<R<2>, [u32; 16]>(t66);
						let t77 = core::mem::transmute::<R<1>, [u32; 8]>(t67);
						let mut t78 = [0u32; 16];
						let mut t79 = t75;
						while t79 != 0 {
							let j = t79.trailing_zeros() as usize;
							t79 &= t79 - 1;
							let t80 = idc02e0ed499a2234(l, lid0, splat(u32::MAX), ((t76[8 + j] as u64) << 32 | t76[j] as u64) as usize as *const u8, t77[j]);
							let t81: u64 = t80 as u64;
							t78[j] = t81 as u32;
							t78[8 + j] = (t81 >> 32) as u32;
						}
						t74 = core::mem::transmute::<[u32; 16], R<2>>(t78);
					} else {
						t74 = i6b87902b078cd66c(l, lid0, t58, t66, t67);
					}
					t56 = R(core::array::from_fn(|r| vbslq_u32(t58[0], t74[r], t56[r])));
				}
				x14 = t56;
				let t82: R<1> = R([vceqq_u32(x6[0], t3[0])]);
				let t83: R<1> = R([vandq_u32(t54[0], t82[0])]);
				{
					x7 = R([vbslq_u32(t83[0], x12[0], x7[0])]);
					x9 = R(core::array::from_fn(|r| vbslq_u32(t83[0], x14[r], x9[r])));
				}
				let t84: R<1> = R([vbicq_u32(t54[0], t82[0])]);
				{
					x8 = R([vbslq_u32(t84[0], x12[0], x8[0])]);
					x10 = R(core::array::from_fn(|r| vbslq_u32(t84[0], x14[r], x10[r])));
				}
				let t85 = x6;
				x6 = R([vsubq_u32(x6[0], t54[0])]);
			}
			let t86: R<1> = R([vandq_u32(t5[0], live[0])]);
			let t87 = x11;
			x11 = x11.wrapping_add(1u32);
		}
		let t88 = iota(x0i);
		let t89 = ix_on(live, t88);
		let t90 = ld_u64(x0b as *const u8, t89, 88);
		let t91 = i834f346c3d6670a6(l, lid0, live, t90, x5);
		let t92 = core::mem::transmute::<R<1>, [u32; 8]>(live);
		for j in 0..8 { if t92[j] != 0 { core::ptr::copy(((t91.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)), ((x15.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 200); } }
		let t93 = iota(0u32);
		let t94 = words1(t93);
		stj_u32(live, x6, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(136u64 as usize) as *mut u8).add(t94[j] as usize * 200));
		let t95: R<1> = R([x8[0]]);
		let t96 = shl64(cat_w(t95, Z1), 4u64 as u32);
		let t97: R<1> = R([x7[0]]);
		let t98 = cat_w(t97, Z1) | t96;
		let t99 = words1(t93);
		stj_u64(live, t98, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *mut u8).add(t99[j] as usize * 200));
		let t100 = words1(t93);
		stj_u64(live, x9, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *mut u8).add(t100[j] as usize * 200));
		let t101 = words1(t93);
		stj_u64(live, x10, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(104u64 as usize) as *mut u8).add(t101[j] as usize * 200));
		x16 = t0;
		x17 = i740320eb72c95b90(l, lid0, live, x15.as_mut_ptr() as *const u8, 0u32);
		let mut t102 = live;
		loop {
			let t103: R<1> = R([vcneq_u32(x17[0], t0[0])]);
			t102 = R([vandq_u32(t102[0], t103[0])]);
			if !any(&t102) { break; }
			let mut t104 = Z1;
			let t105: R<1> = R([vcgeq_u32(x17[0], x16[0])]);
			let t106: R<1> = R([vandq_u32(t102[0], t105[0])]);
			if any(&t106) {
				t104 = R([vorrq_u32(t104[0], t106[0])]);
			}
			let t107: R<1> = R([vbicq_u32(vandq_u32(t102[0], live[0]), t104[0])]);
			if any(&t107) {
				x18 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				x19 = 0u32;
				let mut t108 = t107;
				loop {
					let t109 = ix_on(t108, t88);
					let t110 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t109, 88);
					let t111: R<1>;
					let t112 = bits(&t108);
					if t112.count_ones() <= 2 {
						let t113 = core::mem::transmute::<R<2>, [u32; 16]>(t110);
						let t114 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
						let mut t115 = [0u32; 8];
						let mut t116 = t112;
						while t116 != 0 {
							let j = t116.trailing_zeros() as usize;
							t116 &= t116 - 1;
							let t117 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), ((t113[8 + j] as u64) << 32 | t113[j] as u64) as usize as *const u8, t114[j]);
							t115[j] = t117;
						}
						t111 = core::mem::transmute::<[u32; 8], R<1>>(t115);
					} else {
						t111 = i6b371e870e33c626(l, lid0, t108, t110, x1);
					}
					let t118 = splat(x19);
					let t119: R<1> = R([vcltq_u32(t118[0], t111[0])]);
					let t120: R<1> = R([vandq_u32(t119[0], x18[0])]);
					t108 = R([vandq_u32(t108[0], t120[0])]);
					if !any(&t108) { break; }
					let t121: R<1>;
					let t122 = bits(&t108);
					if t122.count_ones() <= 2 {
						let t123 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
						let mut t124 = [0u32; 8];
						let mut t125 = t122;
						while t125 != 0 {
							let j = t125.trailing_zeros() as usize;
							t125 &= t125 - 1;
							let t126 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t123[j], x19);
							t124[j] = t126;
						}
						t121 = core::mem::transmute::<[u32; 8], R<1>>(t124);
					} else {
						let t127 = splat(x19);
						t121 = i76407ef7fb0397e1(l, lid0, t108, x1, t127);
					}
					x20 = t121;
					let t128 = ix_on(t108, t88);
					let t129 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t128, 88);
					let t130: R<1> = R([x20[0]]);
					let t131 = t129 + cat_w(t130, Z1);
					x21 = lda_u32(t131, t108);
					let t132 = splat(3u32);
					let t133: R<1> = R([vceqq_u32(x21[0], t132[0])]);
					let t134: R<1> = R([vandq_u32(t108[0], t133[0])]);
					if any(&t134) {
						let t135 = ix_on(t134, t88);
						let t136 = ld_u64(x0b as *const u8, t135, 88);
						let t137 = ix_on(t134, t88);
						let t138 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t137, 88);
						let t139 = splat(x19);
						let t140 = i63bb7d88164dfb91(l, lid0, t134, t136, t138, x2, x5, x17, t139);
						let t141 = ix_on(t134, t88);
						let t142 = ld_u64(x0b as *const u8, t141, 88);
						let t143 = ix_on(t134, t88);
						let t144 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t143, 88);
						let t145 = ix_on(t134, t88);
						let t146 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t145, 88);
						let t147 = splat(4u32);
						let t148: R<1> = R([vaddq_u32(x20[0], t147[0])]);
						let t149: R<1> = R([t148[0]]);
						let t150 = t146 + cat_w(t149, Z1);
						let t151 = lda_u32(t150, t134);
						let t152: R<1> = R([vshlq_u32(t151[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
						let t153 = splat(255u32);
						let t154: R<1> = R([vandq_u32(t152[0], t153[0])]);
						let t155 = i63bb7d88164dfb91(l, lid0, t134, t142, t144, x2, x5, x17, t154);
						let t156 = eq64(t140, t155);
						x18 = R([vbslq_u32(t134[0], t156[0], x18[0])]);
					}
					let t157: R<1> = R([vbicq_u32(t108[0], t133[0])]);
					if any(&t157) {
						let t158 = splat(4u32);
						let t159: R<1> = R([vceqq_u32(x21[0], t158[0])]);
						let t160 = splat(5u32);
						let t161: R<1> = R([vceqq_u32(x21[0], t160[0])]);
						let t162: R<1> = R([vorrq_u32(t159[0], t161[0])]);
						let t163: R<1> = R([vandq_u32(t157[0], t162[0])]);
						if any(&t163) {
							let t164 = ix_on(t163, t88);
							let t165 = ld_u64(x0b as *const u8, t164, 88);
							let t166 = ix_on(t163, t88);
							let t167 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t166, 88);
							let t168 = splat(x19);
							let t169 = i63bb7d88164dfb91(l, lid0, t163, t165, t167, x2, x5, x17, t168);
							let t170 = ix_on(t163, t88);
							let t171 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t170, 88);
							let t172: R<2>;
							let t173 = bits(&t163);
							if t173.count_ones() <= 2 {
								let t174 = core::mem::transmute::<R<2>, [u32; 16]>(t171);
								let t175 = core::mem::transmute::<R<1>, [u32; 8]>(x20);
								let mut t176 = [0u32; 16];
								let mut t177 = t173;
								while t177 != 0 {
									let j = t177.trailing_zeros() as usize;
									t177 &= t177 - 1;
									let t178 = idc02e0ed499a2234(l, lid0, splat(u32::MAX), ((t174[8 + j] as u64) << 32 | t174[j] as u64) as usize as *const u8, t175[j]);
									let t179: u64 = t178 as u64;
									t176[j] = t179 as u32;
									t176[8 + j] = (t179 >> 32) as u32;
								}
								t172 = core::mem::transmute::<[u32; 16], R<2>>(t176);
							} else {
								t172 = i6b87902b078cd66c(l, lid0, t163, t171, x20);
							}
							let t180 = eq64(t169, t172);
							x18 = R([vbslq_u32(t163[0], t180[0], x18[0])]);
						}
						let t181: R<1> = R([vbicq_u32(t157[0], t162[0])]);
						if any(&t181) {
							let t182 = splat(1u32);
							let t183: R<1> = R([vceqq_u32(x21[0], t182[0])]);
							let t184: R<1> = R([vandq_u32(t181[0], t183[0])]);
							if any(&t184) {
								let t185 = ix_on(t184, t88);
								let t186 = ld_u64(x0b as *const u8, t185, 88);
								let t187 = ix_on(t184, t88);
								let t188 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t187, 88);
								let t189 = splat(x19);
								let t190 = i63bb7d88164dfb91(l, lid0, t184, t186, t188, x2, x5, x17, t189);
								let t191 = ix_on(t184, t88);
								let t192 = ld_u64(x0b as *const u8, t191, 88);
								let t193 = ix_on(t184, t88);
								let t194 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t193, 88);
								let t195 = splat(x19);
								let t196 = i63bb7d88164dfb91(l, lid0, t184, t192, t194, x2, x3, x4, t195);
								let t197 = eq64(t190, t196);
								x18 = R([vbslq_u32(t184[0], t197[0], x18[0])]);
							}
						}
					}
					let t198: R<1> = R([vandq_u32(t108[0], live[0])]);
					let t199 = x19;
					x19 = x19.wrapping_add(1u32);
				}
				let t200: R<1> = R([vandq_u32(t107[0], x18[0])]);
				{
					x16 = R([vbslq_u32(t200[0], x17[0], x16[0])]);
				}
			}
			let t201: R<1> = R([vandq_u32(t102[0], live[0])]);
			let t202 = i740320eb72c95b90(l, lid0, t201, x15.as_mut_ptr() as *const u8, 0u32);
			x17 = R([vbslq_u32(t201[0], t202[0], x17[0])]);
		}
		res = R([vbslq_u32(live[0], x16[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `wave_head_count_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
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
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if984483fd4c3f8d9(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `rr_extra`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if9974456b211fede(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i65225fd7f82dc69b(l, lid0, live, x0, x1);
	let t1 = splat(2147483648u32);
	let t2: R<1> = R([vandq_u32(t0[0], t1[0])]);
	let t3 = Z1;
	res = R([vcneq_u32(t2[0], t3[0])]);
	return res;
}

/// `wv_row_hash`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if99aacb7f3facd95(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: R<1>, x8: R<1>, x9: R<1>) -> R<1> {
	let mut x11: u32 = 0;
	let mut x10 = Z1;
	let mut x12 = Z2;
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(2654435769u32);
	x10 = R([veorq_u32(t0[0], x9[0])]);
	x11 = 0u32;
	let mut t1 = live;
	loop {
		let t2: R<1>;
		let t3 = bits(&t1);
		if t3.count_ones() <= 2 {
			let t4 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
			let mut t5 = [0u32; 8];
			let mut t6 = t3;
			while t6 != 0 {
				let j = t6.trailing_zeros() as usize;
				t6 &= t6 - 1;
				let t7 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), x1, t4[j]);
				t5[j] = t7;
			}
			t2 = core::mem::transmute::<[u32; 8], R<1>>(t5);
		} else {
			let t8 = splat64(x1 as usize as u64);
			t2 = i6b371e870e33c626(l, lid0, t1, t8, x8);
		}
		let t9 = splat(x11);
		let t10: R<1> = R([vcltq_u32(t9[0], t2[0])]);
		t1 = R([vandq_u32(t1[0], t10[0])]);
		if !any(&t1) { break; }
		x12 = ic34c4b328d05a898(l, lid0, t1, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x11);
		let t11: R<1> = R([x12[0]]);
		let t12: R<1> = R([veorq_u32(x10[0], t11[0])]);
		let t13 = splat(2246822519u32);
		let t14: R<1> = R([vmulq_u32(t12[0], t13[0])]);
		x10 = R([vbslq_u32(t1[0], t14[0], x10[0])]);
		let t15 = shr64(x12, 32u64 as u32);
		let t16: R<1> = R([t15[0]]);
		let t17: R<1> = R([veorq_u32(x10[0], t16[0])]);
		let t18 = splat(3266489917u32);
		let t19: R<1> = R([vmulq_u32(t17[0], t18[0])]);
		x10 = R([vbslq_u32(t1[0], t19[0], x10[0])]);
		let t20: R<1> = R([vandq_u32(t1[0], live[0])]);
		let t21 = x11;
		x11 = x11.wrapping_add(1u32);
	}
	let t22: R<1> = R([vshlq_u32(x10[0], vnegq_s32(vdupq_n_s32((15u32 & 31) as i32)))]);
	res = R([veorq_u32(x10[0], t22[0])]);
	return res;
}

/// `refused`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if9cb0dc09e4ef856(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> bool {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	res = (a0.wrapping_add(8usize) as *const u32).read_unaligned() != 0u32;
	return res;
}

/// `pcol_whole`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if9fc53d59e91c29f(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<2> {
	let mut x2 = Z1;
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(0u64);
	x2 = lda_u32(t0, live);
	let t1 = x0 + splat64(8u64);
	x3 = i2cab3e7538638aa3(l, lid0, live, t1, x1);
	let t2 = Z1;
	let t3: R<1> = R([vceqq_u32(x2[0], t2[0])]);
	let mut t4 = Z2;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	{
		t4 = R(core::array::from_fn(|r| vbslq_u32(t5[0], x3[r], t4[r])));
	}
	if any(&t6) {
		let t7: R<1> = R([x2[0]]);
		let t8 = shlv64(x3, t7);
		let t9 = x0 + splat64(72u64);
		let t10: R<2>;
		let t11 = bits(&t6);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<2>, [u32; 16]>(t9);
			let t13 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let mut t14 = [0u32; 16];
			let mut t15 = t11;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i69b7e33750a67faf(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as u64 as usize as *const u8, t13[j]);
				let t17: u64 = t16 as u64;
				t14[j] = t17 as u32;
				t14[8 + j] = (t17 >> 32) as u32;
			}
			t10 = core::mem::transmute::<[u32; 16], R<2>>(t14);
		} else {
			t10 = i2cab3e7538638aa3(l, lid0, t6, t9, x1);
		}
		let t18 = t8 | t10;
		t4 = R(core::array::from_fn(|r| vbslq_u32(t6[0], t18[r], t4[r])));
	}
	res = t4;
	return res;
}

/// `house_adds`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifa1725fd8a7c1981(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32, x5: u32) -> R<1> {
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x15: u32 = 0;
	let [mut x7, mut x10, mut x13, mut x14] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x6 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = iota(x5);
		let t2 = splat(x6);
		let t3: R<1> = R([vcgtq_u32(t1[0], t2[0])]);
		t0 = R([vandq_u32(t0[0], t3[0])]);
		if !any(&t0) { break; }
		x7 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x8 = 0u32;
		loop {
			if !(x8 < 4u32) { break; }
			let t4: R<1> = R([vandq_u32(t0[0], x7[0])]);
			let mut t5: R<1> = x7;
			if any(&t4) {
				let t6: R<2>;
				let t7 = bits(&t4);
				if t7.count_ones() <= 2 {
					let mut t8 = [0u32; 16];
					let mut t9 = t7;
					while t9 != 0 {
						let j = t9.trailing_zeros() as usize;
						t9 &= t9 - 1;
						let t10 = i9289edb44abadcb5(l, lid0, splat(u32::MAX), x1, x6, x8);
						let t11: u64 = t10 as u64;
						t8[j] = t11 as u32;
						t8[8 + j] = (t11 >> 32) as u32;
					}
					t6 = core::mem::transmute::<[u32; 16], R<2>>(t8);
				} else {
					let t12 = i9289edb44abadcb5(l, lid0, t4, x1, x6, x8);
					t6 = splat64(t12 as u64);
				}
				let t13: R<2>;
				let t14 = bits(&t4);
				if t14.count_ones() <= 2 {
					let mut t15 = [0u32; 16];
					let mut t16 = t14;
					while t16 != 0 {
						let j = t16.trailing_zeros() as usize;
						t16 &= t16 - 1;
						let t17 = i9289edb44abadcb5(l, lid0, splat(u32::MAX), x1, x5.wrapping_add(j as u32), x8);
						let t18: u64 = t17 as u64;
						t15[j] = t18 as u32;
						t15[8 + j] = (t18 >> 32) as u32;
					}
					t13 = core::mem::transmute::<[u32; 16], R<2>>(t15);
				} else {
					t13 = i762bee3b00dd7ed0(l, lid0, t4, x1, x5, x8);
				}
				let t19 = eq64(t6, t13);
				t5 = R([vbslq_u32(t4[0], t19[0], t5[0])]);
			}
			x7 = t5;
			let t20 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t21: R<1> = R([vandq_u32(t0[0], x7[0])]);
		{
			let t22 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t21[0], t22[0], res[0])]);
			live = R([vbicq_u32(live[0], t21[0])]);
		}
		let t23: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t24 = x6;
		x6 = x6.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		x9 = 0u32;
		let mut t25 = live;
		loop {
			let t26 = splat(if x9 < x3 { u32::MAX } else { 0 });
			t25 = R([vandq_u32(t25[0], t26[0])]);
			if !any(&t25) { break; }
			let t27: R<1>;
			let t28 = bits(&t25);
			if t28.count_ones() <= 2 {
				let mut t29 = [0u32; 8];
				let mut t30 = t28;
				while t30 != 0 {
					let j = t30.trailing_zeros() as usize;
					t30 &= t30 - 1;
					let t31 = i831f1dd950df02ec(l, lid0, splat(u32::MAX), x2, x9);
					t29[j] = t31 as u32;
				}
				t27 = core::mem::transmute::<[u32; 8], R<1>>(t29);
			} else {
				let t32 = i831f1dd950df02ec(l, lid0, t25, x2, x9);
				t27 = splat(t32 as u32);
			}
			let t33 = splat(0i32 as u32);
			x10 = R([vcgtq_s32(vreinterpretq_s32_u32(t27[0]), vreinterpretq_s32_u32(t33[0]))]);
			x11 = 0u32;
			loop {
				if !(x11 < 4u32) { break; }
				let t34: R<1> = R([vandq_u32(t25[0], x10[0])]);
				let mut t35: R<1> = x10;
				if any(&t34) {
					let t36: R<2>;
					let t37 = bits(&t34);
					if t37.count_ones() <= 2 {
						let mut t38 = [0u32; 16];
						let mut t39 = t37;
						while t39 != 0 {
							let j = t39.trailing_zeros() as usize;
							t39 &= t39 - 1;
							let t40 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), x2, x9, x11);
							let t41: u64 = t40 as u64;
							t38[j] = t41 as u32;
							t38[8 + j] = (t41 >> 32) as u32;
						}
						t36 = core::mem::transmute::<[u32; 16], R<2>>(t38);
					} else {
						let t42 = i4f183bad7316eb74(l, lid0, t34, x2, x9, x11);
						t36 = splat64(t42 as u64);
					}
					let t43: R<2>;
					let t44 = bits(&t34);
					if t44.count_ones() <= 2 {
						let mut t45 = [0u32; 16];
						let mut t46 = t44;
						while t46 != 0 {
							let j = t46.trailing_zeros() as usize;
							t46 &= t46 - 1;
							let t47 = i9289edb44abadcb5(l, lid0, splat(u32::MAX), x1, x5.wrapping_add(j as u32), x11);
							let t48: u64 = t47 as u64;
							t45[j] = t48 as u32;
							t45[8 + j] = (t48 >> 32) as u32;
						}
						t43 = core::mem::transmute::<[u32; 16], R<2>>(t45);
					} else {
						t43 = i762bee3b00dd7ed0(l, lid0, t34, x1, x5, x11);
					}
					let t49 = eq64(t36, t43);
					t35 = R([vbslq_u32(t34[0], t49[0], t35[0])]);
				}
				x10 = t35;
				let t50 = x11;
				x11 = x11.wrapping_add(1u32);
			}
			let t51: R<1> = R([vandq_u32(t25[0], x10[0])]);
			{
				let t52 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t51[0], t52[0], res[0])]);
				live = R([vbicq_u32(live[0], t51[0])]);
			}
			let t53: R<1> = R([vandq_u32(t25[0], live[0])]);
			let t54 = x9;
			x9 = x9.wrapping_add(1u32);
			t25 = R([vandq_u32(t25[0], live[0])]);
		}
		if any(&live) {
			if ((x4) == (4294967295u32)) {
				let t55 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(live[0], t55[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
			if any(&live) {
				let t56: R<2>;
				let t57 = bits(&live);
				if t57.count_ones() <= 2 {
					let mut t58 = [0u32; 16];
					let mut t59 = t57;
					while t59 != 0 {
						let j = t59.trailing_zeros() as usize;
						t59 &= t59 - 1;
						let t60 = i9289edb44abadcb5(l, lid0, splat(u32::MAX), x1, x5.wrapping_add(j as u32), 0u32);
						let t61: u64 = t60 as u64;
						t58[j] = t61 as u32;
						t58[8 + j] = (t61 >> 32) as u32;
					}
					t56 = core::mem::transmute::<[u32; 16], R<2>>(t58);
				} else {
					t56 = i762bee3b00dd7ed0(l, lid0, live, x1, x5, 0u32);
				}
				let t62 = splat64(arg0 as usize as u64);
				let t63 = splat(x4);
				let t64 = i1b10311cb0d47a03(l, lid0, live, t62, t63, 0u32, t56);
				x13 = i740320eb72c95b90(l, lid0, live, t64.as_ptr() as *const u8, 0u32);
				let mut t65 = live;
				loop {
					let t66 = splat(4294967295u32);
					let t67: R<1> = R([vcneq_u32(x13[0], t66[0])]);
					t65 = R([vandq_u32(t65[0], t67[0])]);
					if !any(&t65) { break; }
					x14 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
					x15 = 1u32;
					loop {
						if !(x15 < 4u32) { break; }
						let t68: R<1> = R([vandq_u32(t65[0], x14[0])]);
						let mut t69: R<1> = x14;
						if any(&t68) {
							let t70 = splat64(arg0 as usize as u64);
							let t71 = splat(x4);
							let t72 = splat(x15);
							let t73 = i726eb9c947aab882(l, lid0, t68, t70, t71, x13, t72);
							let t74: R<2>;
							let t75 = bits(&t68);
							if t75.count_ones() <= 2 {
								let mut t76 = [0u32; 16];
								let mut t77 = t75;
								while t77 != 0 {
									let j = t77.trailing_zeros() as usize;
									t77 &= t77 - 1;
									let t78 = i9289edb44abadcb5(l, lid0, splat(u32::MAX), x1, x5.wrapping_add(j as u32), x15);
									let t79: u64 = t78 as u64;
									t76[j] = t79 as u32;
									t76[8 + j] = (t79 >> 32) as u32;
								}
								t74 = core::mem::transmute::<[u32; 16], R<2>>(t76);
							} else {
								t74 = i762bee3b00dd7ed0(l, lid0, t68, x1, x5, x15);
							}
							let t80 = eq64(t73, t74);
							t69 = R([vbslq_u32(t68[0], t80[0], t69[0])]);
						}
						x14 = t69;
						let t81 = x15;
						x15 = x15.wrapping_add(1u32);
					}
					let t82: R<1> = R([vandq_u32(t65[0], x14[0])]);
					{
						let t83 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = R([vbslq_u32(t82[0], t83[0], res[0])]);
						live = R([vbicq_u32(live[0], t82[0])]);
					}
					let t84: R<1> = R([vandq_u32(t65[0], live[0])]);
					x13 = i740320eb72c95b90(l, lid0, t84, t64.as_ptr() as *const u8, 0u32);
					t65 = R([vandq_u32(t65[0], live[0])]);
				}
				if any(&live) {
					let t85 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
					res = R([vbslq_u32(live[0], t85[0], res[0])]);
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

/// `ukl_atomic_cas`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifa235788f3a6c942(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
	let t1 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
	let t2 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
	let mut t3 = [0u32; 8];
	let t4 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t4[j] != 0 { t3[j] = AtomicU32::from_ptr((((t0[8 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32).compare_exchange(t1[j] as u32, t2[j] as u32, Relaxed, Relaxed).unwrap_or_else(|x| x) as u32; } }
	res = R([vld1q_u32(t3.as_ptr().add(0))]);
	return res;
}

/// `change_rows_header_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifa758b5c08dc570e(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `px_hash_row`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifa8853ba4c459586(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x4 = 2654435769u32 ^ (x2 | x3.wrapping_shl(8u32 as u32));
	x5 = 0u32;
	loop {
		if !(x5 < 16u32) { break; }
		if (((((x3).wrapping_shr((x5) as u32)) & (1u32))) != (0u32)) {
			let t0 = i4f183bad7316eb74(l, lid0, live, x0, x1, x5);
			x4 = i2051413a3e6cf3cc(l, lid0, live, x4, t0);
		}
		let t1 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res = x4 ^ x4.wrapping_shr(15u32 as u32);
	return res;
}

/// `src_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifad101811cae441f(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<2> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z1; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 304);
	let t3 = ne64(t2, splat64(0u64));
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t5, 304);
		let t7: R<2>;
		let t8 = bits(&t4);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<2>, [u32; 16]>(t6);
			let t10 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let t11 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t12 = [0u32; 16];
			let mut t13 = t8;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j], t11[j]);
				let t15: u64 = t14 as u64;
				t12[j] = t15 as u32;
				t12[8 + j] = (t15 >> 32) as u32;
			}
			t7 = core::mem::transmute::<[u32; 16], R<2>>(t12);
		} else {
			t7 = ida10d64194e4ab8c(l, lid0, t4, t6, x1, x2);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(t4[0], t7[r], res[r])));
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t16 = i9c48cbfc344f5def(l, lid0, live, x0b, x0i, x1, &mut x3, &mut x4);
		let mut t17 = Z2;
		let t18: R<1> = R([vandq_u32(live[0], x4[0])]);
		let t19: R<1> = R([vbicq_u32(live[0], x4[0])]);
		if any(&t18) {
			let t20 = ix_on(t18, t0);
			let t21 = ld_u64(x0b as *const u8, t20, 304);
			let t22 = ix_on(t18, t0);
			let t23 = ld_u32(x0b.wrapping_add(24u64 as usize) as *const u8, t22, 304);
			let t24 = i726eb9c947aab882(l, lid0, t18, t21, t23, x3, x2);
			t17 = R(core::array::from_fn(|r| vbslq_u32(t18[0], t24[r], t17[r])));
		}
		if any(&t19) {
			let t25 = i40203ab05b57a920(l, lid0, t19, t16.as_ptr() as *const u8, 0u32, x3, x2);
			t17 = R(core::array::from_fn(|r| vbslq_u32(t19[0], t25[r], t17[r])));
		}
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t17[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `k0_places`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifaeaa7447b81b56f(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 400u32.wrapping_add(4u32.wrapping_mul(x0.wrapping_add(1u32)));
	return res;
}

/// `wv_step`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifb6c60ab3e8634f3(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
	let mut x6: u32 = 0;
	let [mut x3, mut x4, mut x5] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = i8b008846a4031683(l, lid0, live, x0, x1);
	let t0 = splat(24u32);
	let t1: R<1> = R([vaddq_u32(x3[0], t0[0])]);
	let t2: R<1> = R([t1[0]]);
	let t3 = x0 + cat_w(t2, Z1);
	x4 = lda_u32(t3, live);
	let t4 = splat(48u32);
	x5 = R([vaddq_u32(x3[0], t4[0])]);
	x6 = 0u32;
	loop {
		let t5 = splat(x6);
		let t6: R<1> = R([vcltq_u32(t5[0], x2[0])]);
		let t7 = splat(x6);
		let t8: R<1> = R([vcltq_u32(t7[0], x4[0])]);
		let t9: R<1> = R([vandq_u32(t6[0], t8[0])]);
		let t10: R<1> = R([vandq_u32(t9[0], live[0])]);
		if !any(&t10) { break; }
		let t11 = splat(8u32);
		let t12: R<1> = R([vaddq_u32(x5[0], t11[0])]);
		let t13: R<1> = R([t12[0]]);
		let t14 = x0 + cat_w(t13, Z1);
		let t15 = lda_u32(t14, live);
		let t16 = splat(4u32);
		let t17: R<1> = R([vmulq_u32(t16[0], t15[0])]);
		let t18: R<1> = R([vaddq_u32(t11[0], t17[0])]);
		let t19: R<1> = R([vmulq_u32(t16[0], t18[0])]);
		x5 = R([vaddq_u32(x5[0], t19[0])]);
		let t20 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = x5;
	return res;
}

/// `rr_view`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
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

/// `claim`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifbf29e6a87ce9f48(l: &Launch, lid0: u32, k: R<1>, arg5: *const u8, x1: u32, x2: u32, x3: u32) -> R<1> {
	let mut x4: *const u8 = core::ptr::null();
	let [mut x5, mut x6, mut x7] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x4 = arg5.wrapping_add((60u32.wrapping_add(x1) as u64).wrapping_mul(4u64) as usize);
	x5 = splat((x4 as *const u32).read_unaligned());
	let mut t0 = live;
	loop {
		let t1 = splat(if true { u32::MAX } else { 0 });
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		let t2 = splat(x3);
		let t3: R<1> = R([vaddq_u32(x5[0], t2[0])]);
		let t4 = splat(1u32);
		let t5: R<1> = R([vsubq_u32(t3[0], t4[0])]);
		let t6 = splat(!x3.wrapping_sub(1u32));
		x6 = R([vandq_u32(t5[0], t6[0])]);
		let t7: R<1> = R([x6[0]]);
		let t8 = splat64(((x2 as u64) as usize as *const u8) as usize as u64) + cat_w(t7, Z1);
		let t9 = cat_w(lo(t8), hi(t8));
		let t10 = i33e515bd44c9eac0(l, lid0, t0, arg5, x1, t9);
		let t11: R<1> = R([vmvnq_u32(t10[0])]);
		let t12: R<1> = R([vandq_u32(t0[0], t11[0])]);
		{
			let t13 = splat(4294967295u32);
			res = R([vbslq_u32(t12[0], t13[0], res[0])]);
			live = R([vbicq_u32(live[0], t12[0])]);
		}
		let t14: R<1> = R([vandq_u32(t0[0], live[0])]);
		if any(&t14) {
			let t15 = splat(x2);
			let t16: R<1> = R([vaddq_u32(x6[0], t15[0])]);
			let t17 = splat64(x4 as usize as u64);
			x7 = ifa235788f3a6c942(l, lid0, t14, t17, x5, t16);
			let t18: R<1> = R([vceqq_u32(x7[0], x5[0])]);
			let t19: R<1> = R([vandq_u32(t14[0], t18[0])]);
			{
				res = R([vbslq_u32(t19[0], x6[0], res[0])]);
				live = R([vbicq_u32(live[0], t19[0])]);
			}
			let t20: R<1> = R([vandq_u32(t14[0], live[0])]);
			if any(&t20) {
				x5 = x7;
			}
		}
		let t21: R<1> = R([vandq_u32(t0[0], live[0])]);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	res
}

/// `sk_page_at`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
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

/// `st_col`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifc74e0efb45e3bd0(l: &Launch, lid0: u32, k: R<1>, x0: u32, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = x0.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(x1))));
	return res;
}

/// `ord_place_pass`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifcff0feaf7c64376(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: *const u8, x4: u32, x5: u32, x6: u32, x7: u32) {
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x8 = ied48224a11c59d7f(l, lid0, live, x1, x2, x4, x5);
	x9 = icbb71b0266e4bfc8(l, lid0, live, x1, x2, x4, x5);
	let t0: R<1>;
	if (4u32) == 4u32 && ((x7.wrapping_mul(4u32).wrapping_add(x8)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
		let t1 = (x3 as *const u8).add((x7.wrapping_mul(4u32).wrapping_add(x8) as usize) * 1);
		t0 = R(core::array::from_fn(|r| vld1q_u32((t1 as *const u32).add(8 * r))));
	} else {
		let mut t2 = Z1;
		if ((x7.wrapping_mul(4u32).wrapping_add(x8)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
			let t3 = (x3 as *const u8).add((x7.wrapping_mul(4u32).wrapping_add(x8) as usize) * 1);
			let t4 = (4u32 as usize) * 1;
			t2 = ldj_u32(|j| t3.add(j * t4) as *const u8);
		} else {
			let t5: R<1> = R([vmlaq_u32(vdupq_n_u32(x7.wrapping_mul(4u32).wrapping_add(x8)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
			let t6 = ix_on(live, t5);
			t2 = ld_u32(x3 as *const u8, t6, 1);
		}
		t0 = t2;
	}
	let t7 = ifd9441cdfaf2e2de(l, lid0, live, x0, x3, x8, x6, (x1.wrapping_add((x2 as u64) as usize) as *const u32).read_unaligned(), x7);
	let t8 = splat(4u32);
	let t9: R<1> = R([vmulq_u32(t8[0], t7[0])]);
	let t10 = splat(x9);
	let t11: R<1> = R([vaddq_u32(t10[0], t9[0])]);
	let t12 = words1(t11);
	stj_u32(live, t0, |j| (x3 as *mut u8).add(t12[j] as usize * 1));
}

/// `ukl_atomic_max`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifd5f964c25f260ff(l: &Launch, lid0: u32, k: R<1>, arg5_x0: *const u8, x1: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let mut t0 = [0u32; 8];
	for r in 0..1 { vst1q_u32(t0.as_mut_ptr().add(8 * r), live[r]); }
	let mut t1 = [0u32; 8];
	for j in 0..8 { if t0[j] != 0 { t1[j] = AtomicU32::from_ptr(arg5_x0 as *mut u32).fetch_max(x1, Relaxed); } }
	res = R([vld1q_u32(t1.as_ptr().add(0))]);
	return res;
}

/// `ord_place`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifd9441cdfaf2e2de(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32, x5: u32) -> R<1> {
	let mut x6: u32 = 0;
	let [mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15] = [Z1; 9];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x6 = x4.wrapping_mul(16u32);
	let t0 = iota(x5);
	let t1 = splat(x6);
	let mut t2x = [0u32; 8];
	let mut t2y = [0u32; 8];
	for r in 0..1 { vst1q_u32(t2x.as_mut_ptr().add(8 * r), t0[r]); vst1q_u32(t2y.as_mut_ptr().add(8 * r), t1[r]); }
	for j in 0..8 { t2x[j] = (t2x[j] as u32).checked_div(t2y[j] as u32).unwrap_or(0) as u32; }
	let t3: R<1> = R([vld1q_u32(t2x.as_ptr().add(0))]);
	let t4 = splat(x6);
	x7 = R([vmulq_u32(t3[0], t4[0])]);
	let t5 = splat(x4);
	let mut t6x = [0u32; 8];
	let mut t6y = [0u32; 8];
	for r in 0..1 { vst1q_u32(t6x.as_mut_ptr().add(8 * r), t0[r]); vst1q_u32(t6y.as_mut_ptr().add(8 * r), t5[r]); }
	for j in 0..8 { t6x[j] = (t6x[j] as u32).checked_div(t6y[j] as u32).unwrap_or(0) as u32; }
	let t7: R<1> = R([vld1q_u32(t6x.as_ptr().add(0))]);
	let t8 = splat(x4);
	x8 = R([vmulq_u32(t7[0], t8[0])]);
	let t9: R<1>;
	if (4u32) == 4u32 && ((x5.wrapping_mul(4u32).wrapping_add(x2)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
		let t10 = (x1 as *const u8).add((x5.wrapping_mul(4u32).wrapping_add(x2) as usize) * 1);
		t9 = R(core::array::from_fn(|r| vld1q_u32((t10 as *const u32).add(8 * r))));
	} else {
		let mut t11 = Z1;
		if ((x5.wrapping_mul(4u32).wrapping_add(x2)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
			let t12 = (x1 as *const u8).add((x5.wrapping_mul(4u32).wrapping_add(x2) as usize) * 1);
			let t13 = (4u32 as usize) * 1;
			t11 = ldj_u32(|j| t12.add(j * t13) as *const u8);
		} else {
			let t14: R<1> = R([vmlaq_u32(vdupq_n_u32(x5.wrapping_mul(4u32).wrapping_add(x2)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
			let t15 = ix_on(live, t14);
			t11 = ld_u32(x1 as *const u8, t15, 1);
		}
		t9 = t11;
	}
	x9 = t9;
	let t16: R<1> = R([vsubq_u32(t0[0], x8[0])]);
	x10 = R([vaddq_u32(x7[0], t16[0])]);
	let t17 = splat(x3);
	let t18: R<1> = R([vsubq_u32(t17[0], x7[0])]);
	let t19 = splat(x6);
	let t20: R<1> = R([vcltq_u32(t18[0], t19[0])]);
	let mut t21 = Z1;
	let t22: R<1> = R([vandq_u32(live[0], t20[0])]);
	let t23: R<1> = R([vbicq_u32(live[0], t20[0])]);
	{
		let t24 = splat(x3);
		t21 = R([vbslq_u32(t22[0], t24[0], t21[0])]);
	}
	{
		let t25 = splat(x6);
		let t26: R<1> = R([vaddq_u32(x7[0], t25[0])]);
		t21 = R([vbslq_u32(t23[0], t26[0], t21[0])]);
	}
	x11 = t21;
	x12 = x7;
	let mut t27 = live;
	loop {
		let t28: R<1> = R([vcltq_u32(x12[0], x11[0])]);
		t27 = R([vandq_u32(t27[0], t28[0])]);
		if !any(&t27) { break; }
		let mut t29 = Z1;
		let t30: R<1> = R([vceqq_u32(x12[0], x8[0])]);
		let t31: R<1> = R([vandq_u32(t27[0], t30[0])]);
		if any(&t31) {
			t29 = R([vorrq_u32(t29[0], t31[0])]);
		}
		let t32: R<1> = R([vbicq_u32(vandq_u32(t27[0], live[0]), t29[0])]);
		if any(&t32) {
			x13 = x12;
			let t33: R<1> = R([vsubq_u32(x11[0], x12[0])]);
			let t34 = splat(x4);
			let t35: R<1> = R([vcltq_u32(t33[0], t34[0])]);
			let mut t36 = Z1;
			let t37: R<1> = R([vandq_u32(t32[0], t35[0])]);
			let t38: R<1> = R([vbicq_u32(t32[0], t35[0])]);
			{
				t36 = R([vbslq_u32(t37[0], x11[0], t36[0])]);
			}
			{
				let t39 = splat(x4);
				let t40: R<1> = R([vaddq_u32(x12[0], t39[0])]);
				t36 = R([vbslq_u32(t38[0], t40[0], t36[0])]);
			}
			x14 = t36;
			let mut t41 = t32;
			loop {
				let t42: R<1> = R([vcltq_u32(x13[0], x14[0])]);
				t41 = R([vandq_u32(t41[0], t42[0])]);
				if !any(&t41) { break; }
				let t43: R<1> = R([vaddq_u32(x13[0], x14[0])]);
				x15 = R([vshlq_u32(t43[0], vdupq_n_s32(-1))]);
				let t44 = splat(4u32);
				let t45: R<1> = R([vmulq_u32(t44[0], x15[0])]);
				let t46 = splat(x2);
				let t47: R<1> = R([vaddq_u32(t46[0], t45[0])]);
				let t48 = ix_on(t41, t47);
				let t49 = ld_u32(x1 as *const u8, t48, 1);
				let t50 = i19643f5bde274112(l, lid0, t41, x0, t49, x9);
				let t51: R<1> = R([vandq_u32(t41[0], t50[0])]);
				{
					let t52 = splat(1u32);
					let t53: R<1> = R([vaddq_u32(x15[0], t52[0])]);
					x13 = R([vbslq_u32(t51[0], t53[0], x13[0])]);
				}
				let t54: R<1> = R([vbicq_u32(t41[0], t50[0])]);
				{
					x14 = R([vbslq_u32(t54[0], x15[0], x14[0])]);
				}
			}
			let t55: R<1> = R([vsubq_u32(x13[0], x12[0])]);
			let t56: R<1> = R([vaddq_u32(x10[0], t55[0])]);
			x10 = R([vbslq_u32(t32[0], t56[0], x10[0])]);
		}
		let t57: R<1> = R([vandq_u32(t27[0], live[0])]);
		let t58 = splat(x4);
		let t59: R<1> = R([vaddq_u32(x12[0], t58[0])]);
		x12 = R([vbslq_u32(t57[0], t59[0], x12[0])]);
	}
	res = x10;
	return res;
}

/// `atoms_set`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifd980862627f80c9(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32) {
	let mut live = splat(u32::MAX);
	((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(8usize) as *const u32).read_unaligned().wrapping_add(x1) as u64) as usize) as *mut u64).write_unaligned(x2 as u64);
}

/// `runs_index`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifdd0dc4f49de63e6(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) {
	let mut x9: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x10, mut x12, mut x14, mut x16, mut x18, mut x19, mut x21, mut x22, mut x24, mut x25] = [Z1; 14];
	let [mut x3, mut x4, mut x11, mut x15, mut x17, mut x20, mut x23] = [Z2; 7];
	let mut live = k;
	if !any(&live) { return; }
	x3 = i114086e47bc78d80(l, lid0, live, x0, x1);
	i072aa7279677628a(l, lid0, live);
	x4 = i57147dbb4485bbdb(l, lid0, live, x0);
	let t0 = addrs_w(x4, live);
	let t1 = x0 + splat64(632u64);
	x5 = lda_u32(t1, live);
	let t2: R<1> = R([x3[0]]);
	x6 = R([vandq_u32(t2[0], x5[0])]);
	x7 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
	let mut t3 = live;
	let mut t4 = Z1;
	loop {
		let t5 = splat(if true { u32::MAX } else { 0 });
		t3 = R([vandq_u32(vbicq_u32(t3[0], t4[0]), t5[0])]);
		if !any(&t3) { break; }
		let mut t6 = Z1;
		let t7: R<1> = R([vshlq_n_u32::<2>(x6[0])]);
		let t8: R<1> = R([vshrq_n_u32::<30>(x6[0])]);
		let t9 = cat_w(t7, t8);
		let t10 = x4 + t9;
		let t11: R<1>;
		let t12 = bits(&t3);
		if t12.count_ones() <= 2 {
			let t13 = core::mem::transmute::<R<2>, [u32; 16]>(t10);
			let mut t14 = [0u32; 8];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t13[8 + j] as u64) << 32 | t13[j] as u64) as u64 as usize as *const u8);
				t14[j] = t16;
			}
			t11 = core::mem::transmute::<[u32; 8], R<1>>(t14);
		} else {
			t11 = i37864869d0862691(l, lid0, t3, t10);
		}
		x8 = t11;
		let t17 = Z1;
		let t18: R<1> = R([vceqq_u32(x8[0], t17[0])]);
		let t19: R<1> = R([vandq_u32(t3[0], t18[0])]);
		if any(&t19) {
			let t20: R<1> = R([vshlq_n_u32::<2>(x6[0])]);
			let t21: R<1> = R([vshrq_n_u32::<30>(x6[0])]);
			let t22 = cat_w(t20, t21);
			let t23 = x4 + t22;
			let t24 = splat(1u32);
			let t25: R<1> = R([vaddq_u32(x1[0], t24[0])]);
			let t26 = ifa235788f3a6c942(l, lid0, t19, t23, t17, t25);
			x8 = R([vbslq_u32(t19[0], t26[0], x8[0])]);
			let t27: R<1> = R([vceqq_u32(x8[0], t17[0])]);
			let t28: R<1> = R([vandq_u32(t19[0], t27[0])]);
			if any(&t28) {
				let t29 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				x7 = R([vbslq_u32(t28[0], t29[0], x7[0])]);
				t4 = R([vorrq_u32(t4[0], t28[0])]);
			}
			let t30: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t19[0], live[0]), t4[0]), t6[0])]);
			if any(&t30) {
				let t31 = splat(4294967295u32);
				let t32: R<1> = R([vceqq_u32(x8[0], t31[0])]);
				let t33: R<1> = R([vandq_u32(t30[0], t32[0])]);
				if any(&t33) {
					t6 = R([vorrq_u32(t6[0], t33[0])]);
				}
			}
		}
		let t34: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t3[0], live[0]), t4[0]), t6[0])]);
		if any(&t34) {
			let t35 = bits(&t34);
			if t35.count_ones() <= 2 {
				let mut t36 = t35;
				while t36 != 0 {
					let j = t36.trailing_zeros() as usize;
					t36 &= t36 - 1;
					i072aa7279677628a(l, lid0, splat(u32::MAX));
				}
			} else {
				i072aa7279677628a(l, lid0, t34);
			}
			let t37 = splat(1u32);
			let t38: R<1> = R([vsubq_u32(x8[0], t37[0])]);
			let t39: R<1>;
			let t40 = bits(&t34);
			if t40.count_ones() <= 2 {
				let t41 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
				let t42 = core::mem::transmute::<R<1>, [u32; 8]>(t38);
				let t43 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let mut t44 = [0u32; 8];
				let mut t45 = t40;
				while t45 != 0 {
					let j = t45.trailing_zeros() as usize;
					t45 &= t45 - 1;
					let t46 = i796fff9e652aac03(l, lid0, splat(u32::MAX), ((t41[8 + j] as u64) << 32 | t41[j] as u64) as usize as *const u8, t42[j], t43[j]);
					t44[j] = if t46 { u32::MAX } else { 0 };
				}
				t39 = core::mem::transmute::<[u32; 8], R<1>>(t44);
			} else {
				t39 = i39d22d4a3cbc8516(l, lid0, t34, x0, t38, x1);
			}
			let t47: R<1> = R([vandq_u32(t34[0], t39[0])]);
			if any(&t47) {
				t4 = R([vorrq_u32(t4[0], t47[0])]);
			}
			let t48: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t34[0], live[0]), t4[0]), t6[0])]);
			if any(&t48) {
				let t49: R<1> = R([vaddq_u32(x6[0], t37[0])]);
				let t50: R<1> = R([vandq_u32(t49[0], x5[0])]);
				x6 = R([vbslq_u32(t48[0], t50[0], x6[0])]);
			}
		}
		let t51: R<1> = R([vbicq_u32(vandq_u32(t3[0], live[0]), t4[0])]);
	}
	let t52 = x0 + splat64(608u64);
	let t53 = lda_u64(t52, live);
	let t54 = splat(4u32);
	let t55: R<1> = R([vmulq_u32(t54[0], x1[0])]);
	let t56: R<1> = R([t55[0]]);
	let t57 = t53 + cat_w(t56, Z1);
	let t58 = x0 + t57;
	sta_u32(t58, live, x6);
	let t59: R<1> = R([vandq_u32(live[0], x7[0])]);
	if any(&t59) {
		x9 = 0u32;
		let t60: R<1>;
		let t61 = bits(&t59);
		if t61.count_ones() <= 2 {
			let t62 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let mut t63 = [0u32; 8];
			let mut t64 = t61;
			while t64 != 0 {
				let j = t64.trailing_zeros() as usize;
				t64 &= t64 - 1;
				let t65 = i26a8d1968575724a(l, lid0, splat(u32::MAX), ((t62[8 + j] as u64) << 32 | t62[j] as u64) as usize as *const u8);
				t63[j] = t65;
			}
			t60 = core::mem::transmute::<[u32; 8], R<1>>(t63);
		} else {
			t60 = i6cd760f636978dbc(l, lid0, t59, x0);
		}
		x10 = t60;
		let mut t66 = t59;
		loop {
			let t67 = splat(x9);
			let t68: R<1> = R([vcltq_u32(t67[0], x10[0])]);
			t66 = R([vandq_u32(t66[0], t68[0])]);
			if !any(&t66) { break; }
			let mut t69 = Z1;
			let t70 = x0 + splat64(648u32.wrapping_add(8u32.wrapping_mul(x9)) as u64);
			x11 = lda_u64(t70, t66);
			let t71 = eq64(x11, splat64(0u64));
			let t72: R<1> = R([vandq_u32(t66[0], t71[0])]);
			if any(&t72) {
				t69 = R([vorrq_u32(t69[0], t72[0])]);
			}
			let t73: R<1> = R([vbicq_u32(vandq_u32(t66[0], live[0]), t69[0])]);
			if any(&t73) {
				let t74 = x0 + x11;
				let t75: R<2>;
				let t76 = bits(&t73);
				if t76.count_ones() <= 2 {
					let t77 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
					let t78 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
					let mut t79 = [0u32; 16];
					let mut t80 = t76;
					while t80 != 0 {
						let j = t80.trailing_zeros() as usize;
						t80 &= t80 - 1;
						let t81 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t77[8 + j] as u64) << 32 | t77[j] as u64) as usize as *const u8, t78[j], x9);
						let t82: u64 = t81 as u64;
						t79[j] = t82 as u32;
						t79[8 + j] = (t82 >> 32) as u32;
					}
					t75 = core::mem::transmute::<[u32; 16], R<2>>(t79);
				} else {
					let t83 = splat(x9);
					t75 = ida10d64194e4ab8c(l, lid0, t73, x0, x1, t83);
				}
				let t84: R<1>;
				let t85 = bits(&t73);
				if t85.count_ones() <= 2 {
					let t86 = core::mem::transmute::<R<2>, [u32; 16]>(t75);
					let t87 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
					let mut t88 = [0u32; 8];
					let mut t89 = t85;
					while t89 != 0 {
						let j = t89.trailing_zeros() as usize;
						t89 &= t89 - 1;
						let t90 = i87318ad3e22927be(l, lid0, splat(u32::MAX), ((t86[8 + j] as u64) << 32 | t86[j] as u64) as i64, t87[j]);
						t88[j] = t90;
					}
					t84 = core::mem::transmute::<[u32; 8], R<1>>(t88);
				} else {
					t84 = i3e5aa0d5c66006d2(l, lid0, t73, t75, x5);
				}
				let t91: R<1> = R([vshlq_n_u32::<2>(t84[0])]);
				let t92: R<1> = R([vshrq_n_u32::<30>(t84[0])]);
				let t93 = cat_w(t91, t92);
				let t94 = t74 + t93;
				let t95 = splat(1u32);
				let t96: R<1> = R([vaddq_u32(x1[0], t95[0])]);
				x12 = ie38ad06321b9039b(l, lid0, t73, t94, t96);
				let t97: R<2>;
				let t98 = bits(&t73);
				if t98.count_ones() <= 2 {
					let t99 = core::mem::transmute::<R<2>, [u32; 16]>(x11);
					let t100 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
					let mut t101 = [0u32; 16];
					let mut t102 = t98;
					while t102 != 0 {
						let j = t102.trailing_zeros() as usize;
						t102 &= t102 - 1;
						let t103 = i76770aa9d4fe605b(l, lid0, splat(u32::MAX), (t99[8 + j] as u64) << 32 | t99[j] as u64, t100[j]);
						let t104: u64 = t103;
						t101[j] = t104 as u32;
						t101[8 + j] = (t104 >> 32) as u32;
					}
					t97 = core::mem::transmute::<[u32; 16], R<2>>(t101);
				} else {
					t97 = i37f75ddbc29308b4(l, lid0, t73, x11, x5);
				}
				let t105: R<1> = R([vmulq_u32(t54[0], x1[0])]);
				let t106: R<1> = R([t105[0]]);
				let t107 = t97 + cat_w(t106, Z1);
				let t108 = x0 + t107;
				sta_u32(t108, t73, x12);
			}
			let t109: R<1> = R([vandq_u32(t66[0], live[0])]);
			let t110 = x9;
			x9 = x9.wrapping_add(1u32);
		}
	}
	let t111 = splat(0i32 as u32);
	let t112: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(x2[0]), vreinterpretq_s32_u32(t111[0]))]);
	let t113: R<1> = R([vandq_u32(t112[0], live[0])]);
	if any(&t113) {
		x13 = 0u32;
		x14 = i6cd760f636978dbc(l, lid0, live, x0);
		let mut t114 = live;
		loop {
			let t115 = splat(x13);
			let t116: R<1> = R([vcltq_u32(t115[0], x14[0])]);
			t114 = R([vandq_u32(t114[0], t116[0])]);
			if !any(&t114) { break; }
			let t117: R<2>;
			let t118 = bits(&t114);
			if t118.count_ones() <= 2 {
				let t119 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
				let t120 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let mut t121 = [0u32; 16];
				let mut t122 = t118;
				while t122 != 0 {
					let j = t122.trailing_zeros() as usize;
					t122 &= t122 - 1;
					let t123 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t119[8 + j] as u64) << 32 | t119[j] as u64) as usize as *const u8, t120[j], x13);
					let t124: u64 = t123 as u64;
					t121[j] = t124 as u32;
					t121[8 + j] = (t124 >> 32) as u32;
				}
				t117 = core::mem::transmute::<[u32; 16], R<2>>(t121);
			} else {
				let t125 = splat(x13);
				t117 = ida10d64194e4ab8c(l, lid0, t114, x0, x1, t125);
			}
			x15 = t117;
			let t126 = x0 + splat64(376u32.wrapping_add(x13) as u64);
			let t127 = lda_u8(t126, t114);
			let t128 = splat(1u32);
			x16 = R([vceqq_u32(t127[0], t128[0])]);
			x17 = x15 ^ splat64(9223372036854775808u64);
			let mut t129 = Z1;
			let t130: R<1> = R([vandq_u32(t114[0], x16[0])]);
			let t131: R<1> = R([vbicq_u32(t114[0], x16[0])]);
			{
				let t132: R<1> = R([x17[0]]);
				t129 = R([vbslq_u32(t130[0], t132[0], t129[0])]);
			}
			{
				let t133: R<1> = R([x15[0]]);
				let t134 = splat(2147483648u32);
				let t135: R<1> = R([veorq_u32(t133[0], t134[0])]);
				t129 = R([vbslq_u32(t131[0], t135[0], t129[0])]);
			}
			x18 = t129;
			let mut t136 = Z1;
			let t137: R<1> = R([vandq_u32(t114[0], x16[0])]);
			let t138: R<1> = R([vbicq_u32(t114[0], x16[0])]);
			{
				let t139 = shr64(x17, 32u64 as u32);
				let t140: R<1> = R([t139[0]]);
				t136 = R([vbslq_u32(t137[0], t140[0], t136[0])]);
			}
			{
				let t141 = Z1;
				t136 = R([vbslq_u32(t138[0], t141[0], t136[0])]);
			}
			x19 = t136;
			let t142 = x0 + splat64(776u64);
			x20 = t142 + splat64(16u32.wrapping_mul(x13) as u64);
			let t143 = addrs_w(x20, t114);
			let t144: R<1>;
			let t145 = bits(&t114);
			if t145.count_ones() <= 2 {
				let t146 = core::mem::transmute::<R<2>, [u32; 16]>(x20);
				let mut t147 = [0u32; 8];
				let mut t148 = t145;
				while t148 != 0 {
					let j = t148.trailing_zeros() as usize;
					t148 &= t148 - 1;
					let t149 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t146[8 + j] as u64) << 32 | t146[j] as u64) as usize as *const u8);
					t147[j] = t149;
				}
				t144 = core::mem::transmute::<[u32; 8], R<1>>(t147);
			} else {
				t144 = i37864869d0862691(l, lid0, t114, x20);
			}
			let t150: R<1> = R([vcltq_u32(x18[0], t144[0])]);
			let t151: R<1> = R([vandq_u32(t114[0], t150[0])]);
			{
				let t152 = ief8cf77f0f135748(l, lid0, t151, x20, x18);
			}
			let t153 = x20 + splat64(1u64.wrapping_mul(4u64));
			let t154: [usize; 8] = core::array::from_fn(|j| t143[j].wrapping_add(1u64.wrapping_mul(4u64) as u64 as usize));
			let t155: R<1>;
			let t156 = bits(&t114);
			if t156.count_ones() <= 2 {
				let t157 = core::mem::transmute::<R<2>, [u32; 16]>(t153);
				let mut t158 = [0u32; 8];
				let mut t159 = t156;
				while t159 != 0 {
					let j = t159.trailing_zeros() as usize;
					t159 &= t159 - 1;
					let t160 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t157[8 + j] as u64) << 32 | t157[j] as u64) as u64 as usize as *const u8);
					t158[j] = t160;
				}
				t155 = core::mem::transmute::<[u32; 8], R<1>>(t158);
			} else {
				t155 = i37864869d0862691(l, lid0, t114, t153);
			}
			let t161: R<1> = R([vcgtq_u32(x18[0], t155[0])]);
			let t162: R<1> = R([vandq_u32(t114[0], t161[0])]);
			{
				let t163 = x20 + splat64(1u64.wrapping_mul(4u64));
				let t164: [usize; 8] = core::array::from_fn(|j| t143[j].wrapping_add(1u64.wrapping_mul(4u64) as u64 as usize));
				let t165 = i44b6f6fa60418a4c(l, lid0, t162, t163, x18);
			}
			let t166 = x20 + splat64(2u64.wrapping_mul(4u64));
			let t167: [usize; 8] = core::array::from_fn(|j| t143[j].wrapping_add(2u64.wrapping_mul(4u64) as u64 as usize));
			let t168: R<1>;
			let t169 = bits(&t114);
			if t169.count_ones() <= 2 {
				let t170 = core::mem::transmute::<R<2>, [u32; 16]>(t166);
				let mut t171 = [0u32; 8];
				let mut t172 = t169;
				while t172 != 0 {
					let j = t172.trailing_zeros() as usize;
					t172 &= t172 - 1;
					let t173 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t170[8 + j] as u64) << 32 | t170[j] as u64) as u64 as usize as *const u8);
					t171[j] = t173;
				}
				t168 = core::mem::transmute::<[u32; 8], R<1>>(t171);
			} else {
				t168 = i37864869d0862691(l, lid0, t114, t166);
			}
			let t174: R<1> = R([vcltq_u32(x19[0], t168[0])]);
			let t175: R<1> = R([vandq_u32(t114[0], t174[0])]);
			{
				let t176 = x20 + splat64(2u64.wrapping_mul(4u64));
				let t177: [usize; 8] = core::array::from_fn(|j| t143[j].wrapping_add(2u64.wrapping_mul(4u64) as u64 as usize));
				let t178 = ief8cf77f0f135748(l, lid0, t175, t176, x19);
			}
			let t179 = x20 + splat64(3u64.wrapping_mul(4u64));
			let t180: [usize; 8] = core::array::from_fn(|j| t143[j].wrapping_add(3u64.wrapping_mul(4u64) as u64 as usize));
			let t181: R<1>;
			let t182 = bits(&t114);
			if t182.count_ones() <= 2 {
				let t183 = core::mem::transmute::<R<2>, [u32; 16]>(t179);
				let mut t184 = [0u32; 8];
				let mut t185 = t182;
				while t185 != 0 {
					let j = t185.trailing_zeros() as usize;
					t185 &= t185 - 1;
					let t186 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t183[8 + j] as u64) << 32 | t183[j] as u64) as u64 as usize as *const u8);
					t184[j] = t186;
				}
				t181 = core::mem::transmute::<[u32; 8], R<1>>(t184);
			} else {
				t181 = i37864869d0862691(l, lid0, t114, t179);
			}
			let t187: R<1> = R([vcgtq_u32(x19[0], t181[0])]);
			let t188: R<1> = R([vandq_u32(t114[0], t187[0])]);
			{
				let t189 = x20 + splat64(3u64.wrapping_mul(4u64));
				let t190: [usize; 8] = core::array::from_fn(|j| t143[j].wrapping_add(3u64.wrapping_mul(4u64) as u64 as usize));
				let t191 = i44b6f6fa60418a4c(l, lid0, t188, t189, x19);
			}
			let t192: R<1> = R([vandq_u32(t114[0], live[0])]);
			let t193 = x13;
			x13 = x13.wrapping_add(1u32);
		}
	}
	let t194 = if3dd915c981a8c52(l, lid0, live, x0);
	let t195: R<1> = R([vshlq_n_u32::<2>(x6[0])]);
	let t196: R<1> = R([vshrq_n_u32::<30>(x6[0])]);
	let t197 = cat_w(t195, t196);
	let t198 = t194 + t197;
	x21 = i71bb1b75f391f696(l, lid0, live, t198, x2);
	let t199: R<1> = R([vceqq_u32(x21[0], t111[0])]);
	let t200: R<1> = R([vcneq_u32(x2[0], t111[0])]);
	let t201: R<1> = R([vandq_u32(t199[0], t200[0])]);
	let mut t202 = Z1;
	let t203: R<1> = R([vandq_u32(live[0], t201[0])]);
	let t204: R<1> = R([vbicq_u32(live[0], t201[0])]);
	{
		let t205 = splat(1i32 as u32);
		t202 = R([vbslq_u32(t203[0], t205[0], t202[0])]);
	}
	{
		t202 = R([vbslq_u32(t204[0], t111[0], t202[0])]);
	}
	let t206: R<1> = R([vcneq_u32(x21[0], t111[0])]);
	let t207: R<1> = R([vaddq_u32(x21[0], x2[0])]);
	let t208: R<1> = R([vceqq_u32(t207[0], t111[0])]);
	let t209: R<1> = R([vandq_u32(t206[0], t208[0])]);
	let mut t210 = Z1;
	let t211: R<1> = R([vandq_u32(live[0], t209[0])]);
	let t212: R<1> = R([vbicq_u32(live[0], t209[0])]);
	{
		let t213 = splat(1i32 as u32);
		t210 = R([vbslq_u32(t211[0], t213[0], t210[0])]);
	}
	{
		t210 = R([vbslq_u32(t212[0], t111[0], t210[0])]);
	}
	x22 = R([vsubq_u32(t202[0], t210[0])]);
	let t214: R<1> = R([vcneq_u32(x22[0], t111[0])]);
	let t215: R<1> = R([vandq_u32(live[0], t214[0])]);
	{
		let t216 = x0 + splat64(644u64);
		let t217 = i71bb1b75f391f696(l, lid0, t215, t216, x22);
	}
	let t218 = sx64(x2);
	x23 = x3 * t218;
	let t219 = x0 + splat64(636u64);
	let t220: R<1> = R([x23[0]]);
	x24 = i71bb1b75f391f696(l, lid0, live, t219, t220);
	let t221: R<1> = R([x23[0]]);
	let t222: R<1> = R([vaddq_u32(x24[0], t221[0])]);
	let t223: R<1> = R([vcltq_u32(t222[0], x24[0])]);
	let mut t224 = Z1;
	let t225: R<1> = R([vandq_u32(live[0], t223[0])]);
	let t226: R<1> = R([vbicq_u32(live[0], t223[0])]);
	{
		let t227 = splat(1u32);
		t224 = R([vbslq_u32(t225[0], t227[0], t224[0])]);
	}
	{
		let t228 = Z1;
		t224 = R([vbslq_u32(t226[0], t228[0], t224[0])]);
	}
	x25 = t224;
	let t229 = x0 + splat64(640u64);
	let t230 = shr64(x23, 32u64 as u32);
	let t231: R<1> = R([t230[0]]);
	let t232: R<1> = R([vaddq_u32(t231[0], x25[0])]);
	let t233 = i71bb1b75f391f696(l, lid0, live, t229, t232);
}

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

