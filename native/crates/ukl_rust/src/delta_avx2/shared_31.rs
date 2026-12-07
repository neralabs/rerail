//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wv_xtrace`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7ddd69856f0a74f5(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<2> {
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10] = [Z1; 9];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(255u32);
	x2 = R([vandq_u32(x1[0], t0[0])]);
	let t1: R<1> = R([vshlq_u32(x1[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
	x3 = R([vandq_u32(t1[0], t0[0])]);
	let t2: R<1> = R([vshlq_u32(x1[0], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))]);
	let t3: R<1> = R([vandq_u32(t2[0], t0[0])]);
	let t4 = splat(253u32);
	let t5: R<1> = R([vceqq_u32(t3[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
	if any(&t6) {
		let t7 = iota(x0i);
		let t8 = ix_on(t6, t7);
		let t9 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(24u64 as usize) as *const u8, t8, 144);
		let t10 = ix_on(t6, t7);
		let t11 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t10, 144);
		let t12 = ix_on(t6, t7);
		let t13 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t12, 144);
		let t14 = ix_on(t6, t7);
		let t15 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t14, 144);
		let t16 = splat(4u32);
		let t17: R<1> = R([vaddq_u32(t16[0], x2[0])]);
		let t18: R<1>;
		let t19 = bits(&t6);
		if t19.count_ones() <= 2 {
			let t20 = core::mem::transmute::<R<2>, [u32; 16]>(t13);
			let t21 = core::mem::transmute::<R<1>, [u32; 8]>(t15);
			let t22 = core::mem::transmute::<R<1>, [u32; 8]>(t17);
			let mut t23 = [0u32; 8];
			let mut t24 = t19;
			while t24 != 0 {
				let j = t24.trailing_zeros() as usize;
				t24 &= t24 - 1;
				let t25 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t20[8 + j] as u64) << 32 | t20[j] as u64) as usize as *const u8, t21[j], t22[j]);
				t23[j] = t25;
			}
			t18 = core::mem::transmute::<[u32; 8], R<1>>(t23);
		} else {
			t18 = i5eb6b67aede8ef98(l, lid0, t6, t13, t15, t17);
		}
		let t26: R<1> = R([t18[0]]);
		let t27 = t11 + cat_w(t26, Z1);
		let t28 = lda_u32(t27, t6);
		let t29: R<2>;
		let t30 = bits(&t6);
		if t30.count_ones() <= 2 {
			let t31 = core::mem::transmute::<R<2>, [u32; 16]>(t9);
			let t32 = core::mem::transmute::<R<1>, [u32; 8]>(t28);
			let mut t33 = [0u32; 16];
			let mut t34 = t30;
			while t34 != 0 {
				let j = t34.trailing_zeros() as usize;
				t34 &= t34 - 1;
				let t35 = i358eb926e38b5413(l, lid0, splat(u32::MAX), ((t31[8 + j] as u64) << 32 | t31[j] as u64) as usize as *const u8, t32[j]);
				let t36: u64 = t35 as u64;
				t33[j] = t36 as u32;
				t33[8 + j] = (t36 >> 32) as u32;
			}
			t29 = core::mem::transmute::<[u32; 16], R<2>>(t33);
		} else {
			t29 = i161679ae21517bdb(l, lid0, t6, t9, t28);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(t6[0], t29[r], res[r])));
		live = R([vbicq_u32(live[0], t6[0])]);
	}
	if any(&live) {
		let t37: R<1> = R([vshlq_u32(x1[0], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))]);
		let t38: R<1> = R([vandq_u32(t37[0], t0[0])]);
		let t39 = splat(252u32);
		let t40: R<1> = R([vceqq_u32(t38[0], t39[0])]);
		let t41: R<1> = R([vandq_u32(live[0], t40[0])]);
		if any(&t41) {
			let t42 = iota(x0i);
			let t43 = ix_on(t41, t42);
			let t44 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t43, 144);
			let t45 = ix_on(t41, t42);
			let t46 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t45, 144);
			let t47 = ix_on(t41, t42);
			let t48 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t47, 144);
			let t49 = splat(4u32);
			let t50: R<1> = R([vaddq_u32(t49[0], x2[0])]);
			let t51: R<1>;
			let t52 = bits(&t41);
			if t52.count_ones() <= 2 {
				let t53 = core::mem::transmute::<R<2>, [u32; 16]>(t46);
				let t54 = core::mem::transmute::<R<1>, [u32; 8]>(t48);
				let t55 = core::mem::transmute::<R<1>, [u32; 8]>(t50);
				let mut t56 = [0u32; 8];
				let mut t57 = t52;
				while t57 != 0 {
					let j = t57.trailing_zeros() as usize;
					t57 &= t57 - 1;
					let t58 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t53[8 + j] as u64) << 32 | t53[j] as u64) as usize as *const u8, t54[j], t55[j]);
					t56[j] = t58;
				}
				t51 = core::mem::transmute::<[u32; 8], R<1>>(t56);
			} else {
				t51 = i5eb6b67aede8ef98(l, lid0, t41, t46, t48, t50);
			}
			let t59: R<1> = R([t51[0]]);
			let t60 = t44 + cat_w(t59, Z1);
			let t61 = lda_u32(t60, t41);
			let t62 = cat_w(lo(t61), Z1);
			res = R(core::array::from_fn(|r| vbslq_u32(t41[0], t62[r], res[r])));
			live = R([vbicq_u32(live[0], t41[0])]);
		}
		if any(&live) {
			let t63 = iota(x0i);
			let t64 = ix_on(live, t63);
			let t65 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t64, 144);
			let t66 = ix_on(live, t63);
			let t67 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t66, 144);
			let t68 = ix_on(live, t63);
			let t69 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t68, 144);
			let t70 = ix_on(live, t63);
			let t71 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t70, 144);
			let t72: R<1>;
			let t73 = bits(&live);
			if t73.count_ones() <= 2 {
				let t74 = core::mem::transmute::<R<2>, [u32; 16]>(t69);
				let t75 = core::mem::transmute::<R<1>, [u32; 8]>(t71);
				let mut t76 = [0u32; 8];
				let mut t77 = t73;
				while t77 != 0 {
					let j = t77.trailing_zeros() as usize;
					t77 &= t77 - 1;
					let t78 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t74[8 + j] as u64) << 32 | t74[j] as u64) as usize as *const u8, t75[j], 0u32);
					t76[j] = t78;
				}
				t72 = core::mem::transmute::<[u32; 8], R<1>>(t76);
			} else {
				let t79 = Z1;
				t72 = i5eb6b67aede8ef98(l, lid0, live, t69, t71, t79);
			}
			let t80: R<1> = R([t72[0]]);
			let t81 = t67 + cat_w(t80, Z1);
			let t82 = lda_u32(t81, live);
			let t83: R<1>;
			let t84 = bits(&live);
			if t84.count_ones() <= 2 {
				let t85 = core::mem::transmute::<R<2>, [u32; 16]>(t65);
				let t86 = core::mem::transmute::<R<1>, [u32; 8]>(t82);
				let t87 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut t88 = [0u32; 8];
				let mut t89 = t84;
				while t89 != 0 {
					let j = t89.trailing_zeros() as usize;
					t89 &= t89 - 1;
					let t90 = ia06e5af14cd1ace5(l, lid0, splat(u32::MAX), ((t85[8 + j] as u64) << 32 | t85[j] as u64) as usize as *const u8, t86[j], t87[j]);
					t88[j] = t90;
				}
				t83 = core::mem::transmute::<[u32; 8], R<1>>(t88);
			} else {
				t83 = i2719a3e073455259(l, lid0, live, t65, t82, x2);
			}
			x4 = t83;
			let t91 = ix_on(live, t63);
			let t92 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t91, 144);
			let t93 = ix_on(live, t63);
			let t94 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t93, 144);
			let t95: R<1>;
			let t96 = bits(&live);
			if t96.count_ones() <= 2 {
				let t97 = core::mem::transmute::<R<2>, [u32; 16]>(t94);
				let t98 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
				let mut t99 = [0u32; 8];
				let mut t100 = t96;
				while t100 != 0 {
					let j = t100.trailing_zeros() as usize;
					t100 &= t100 - 1;
					let t101 = i45f0b33370fd0a0b(l, lid0, splat(u32::MAX), ((t97[8 + j] as u64) << 32 | t97[j] as u64) as usize as *const u8, t98[j]);
					t99[j] = t101;
				}
				t95 = core::mem::transmute::<[u32; 8], R<1>>(t99);
			} else {
				t95 = i7c06c1558ed043dc(l, lid0, live, t94, x4);
			}
			let t102: R<1>;
			let t103 = bits(&live);
			if t103.count_ones() <= 2 {
				let t104 = core::mem::transmute::<R<2>, [u32; 16]>(t92);
				let t105 = core::mem::transmute::<R<1>, [u32; 8]>(t95);
				let mut t106 = [0u32; 8];
				let mut t107 = t103;
				while t107 != 0 {
					let j = t107.trailing_zeros() as usize;
					t107 &= t107 - 1;
					let t108 = i0eef5517b0747716(l, lid0, splat(u32::MAX), ((t104[8 + j] as u64) << 32 | t104[j] as u64) as usize as *const u8, t105[j]);
					t106[j] = vgetq_lane_u32::<0>(t108[0]);
				}
				t102 = core::mem::transmute::<[u32; 8], R<1>>(t106);
			} else {
				t102 = id5731f759ce68c43(l, lid0, live, t92, t95);
			}
			x5 = t102;
			let t109 = ix_on(live, t63);
			let t110 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t109, 144);
			let t111: R<1>;
			let t112 = bits(&live);
			if t112.count_ones() <= 2 {
				let t113 = core::mem::transmute::<R<2>, [u32; 16]>(t110);
				let t114 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
				let mut t115 = [0u32; 8];
				let mut t116 = t112;
				while t116 != 0 {
					let j = t116.trailing_zeros() as usize;
					t116 &= t116 - 1;
					let t117 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t113[8 + j] as u64) << 32 | t113[j] as u64) as usize as *const u8, t114[j]);
					t115[j] = t117;
				}
				t111 = core::mem::transmute::<[u32; 8], R<1>>(t115);
			} else {
				t111 = i4e7f85ed6c92bde8(l, lid0, live, t110, x4);
			}
			let t118 = splat(2u32);
			let t119: R<1> = R([vceqq_u32(t111[0], t118[0])]);
			let mut t120 = Z1;
			let t121: R<1> = R([vandq_u32(live[0], t119[0])]);
			let t122: R<1> = R([vbicq_u32(live[0], t119[0])]);
			if any(&t121) {
				let t123 = ix_on(t121, t63);
				let t124 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t123, 144);
				let t125: R<1>;
				let t126 = bits(&t121);
				if t126.count_ones() <= 2 {
					let t127 = core::mem::transmute::<R<2>, [u32; 16]>(t124);
					let t128 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
					let mut t129 = [0u32; 8];
					let mut t130 = t126;
					while t130 != 0 {
						let j = t130.trailing_zeros() as usize;
						t130 &= t130 - 1;
						let t131: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144));
						let t132 = i9485cf7ab08bfcc9(l, lid0, splat(u32::MAX), ((t127[8 + j] as u64) << 32 | t127[j] as u64) as usize as *const u8, t131, t128[j]);
						t129[j] = t132;
					}
					t125 = core::mem::transmute::<[u32; 8], R<1>>(t129);
				} else {
					t125 = i9de3ebb6eb66c3a8(l, lid0, t121, t124, x0b.wrapping_add(40u64 as usize), x0i, x5);
				}
				t120 = R([vbslq_u32(t121[0], t125[0], t120[0])]);
			}
			{
				let t133 = splat(4294967295u32);
				t120 = R([vbslq_u32(t122[0], t133[0], t120[0])]);
			}
			x6 = t120;
			let t134 = splat(4294967295u32);
			let t135: R<1> = R([vcneq_u32(x6[0], t134[0])]);
			let t136: R<1> = R([vandq_u32(live[0], t135[0])]);
			if any(&t136) {
				let t137 = ix_on(t136, t63);
				let t138 = ld_u64(x0b as *const u8, t137, 144);
				let t139: R<2>;
				let t140 = bits(&t136);
				if t140.count_ones() <= 2 {
					let t141 = core::mem::transmute::<R<2>, [u32; 16]>(t138);
					let t142 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
					let mut t143 = [0u32; 16];
					let mut t144 = t140;
					while t144 != 0 {
						let j = t144.trailing_zeros() as usize;
						t144 &= t144 - 1;
						let t145: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144));
						let t146 = ic7abe6beb690d881(l, lid0, splat(u32::MAX), ((t141[8 + j] as u64) << 32 | t141[j] as u64) as usize as *const u8, t145, t142[j]);
						let t147: u64 = t146 as usize as u64;
						t143[j] = t147 as u32;
						t143[8 + j] = (t147 >> 32) as u32;
					}
					t139 = core::mem::transmute::<[u32; 16], R<2>>(t143);
				} else {
					t139 = i3cbf10c85d045b71(l, lid0, t136, t138, x0b.wrapping_add(40u64 as usize), x0i, x6);
				}
				let t148 = ix_on(t136, t63);
				let t149 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t148, 144);
				let t150 = ix_on(t136, t63);
				let t151 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t150, 144);
				let t152 = ix_on(t136, t63);
				let t153 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t152, 144);
				let t154 = splat(4u32);
				let t155: R<1> = R([vaddq_u32(t154[0], x2[0])]);
				let t156: R<1>;
				let t157 = bits(&t136);
				if t157.count_ones() <= 2 {
					let t158 = core::mem::transmute::<R<2>, [u32; 16]>(t151);
					let t159 = core::mem::transmute::<R<1>, [u32; 8]>(t153);
					let t160 = core::mem::transmute::<R<1>, [u32; 8]>(t155);
					let mut t161 = [0u32; 8];
					let mut t162 = t157;
					while t162 != 0 {
						let j = t162.trailing_zeros() as usize;
						t162 &= t162 - 1;
						let t163 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t158[8 + j] as u64) << 32 | t158[j] as u64) as usize as *const u8, t159[j], t160[j]);
						t161[j] = t163;
					}
					t156 = core::mem::transmute::<[u32; 8], R<1>>(t161);
				} else {
					t156 = i5eb6b67aede8ef98(l, lid0, t136, t151, t153, t155);
				}
				let t164: R<1> = R([t156[0]]);
				let t165 = t149 + cat_w(t164, Z1);
				let t166 = lda_u32(t165, t136);
				let t167: R<2>;
				let t168 = bits(&t136);
				if t168.count_ones() <= 2 {
					let t169 = core::mem::transmute::<R<2>, [u32; 16]>(t139);
					let t170 = core::mem::transmute::<R<1>, [u32; 8]>(t166);
					let t171 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
					let mut t172 = [0u32; 16];
					let mut t173 = t168;
					while t173 != 0 {
						let j = t173.trailing_zeros() as usize;
						t173 &= t173 - 1;
						let t174 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t169[8 + j] as u64) << 32 | t169[j] as u64) as usize as *const u8, t170[j], t171[j]);
						let t175: u64 = t174 as u64;
						t172[j] = t175 as u32;
						t172[8 + j] = (t175 >> 32) as u32;
					}
					t167 = core::mem::transmute::<[u32; 16], R<2>>(t172);
				} else {
					t167 = ida10d64194e4ab8c(l, lid0, t136, t139, t166, x3);
				}
				res = R(core::array::from_fn(|r| vbslq_u32(t136[0], t167[r], res[r])));
				live = R([vbicq_u32(live[0], t136[0])]);
			}
			if any(&live) {
				let t176 = ix_on(live, t63);
				let t177 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t176, 144);
				let t178 = ix_on(live, t63);
				let t179 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t178, 144);
				let t180 = ix_on(live, t63);
				let t181 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t180, 144);
				let t182: R<1>;
				let t183 = bits(&live);
				if t183.count_ones() <= 2 {
					let t184 = core::mem::transmute::<R<2>, [u32; 16]>(t179);
					let t185 = core::mem::transmute::<R<1>, [u32; 8]>(t181);
					let mut t186 = [0u32; 8];
					let mut t187 = t183;
					while t187 != 0 {
						let j = t187.trailing_zeros() as usize;
						t187 &= t187 - 1;
						let t188 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t184[8 + j] as u64) << 32 | t184[j] as u64) as usize as *const u8, t185[j], 2u32);
						t186[j] = t188;
					}
					t182 = core::mem::transmute::<[u32; 8], R<1>>(t186);
				} else {
					t182 = i5eb6b67aede8ef98(l, lid0, live, t179, t181, t118);
				}
				let t189: R<1> = R([t182[0]]);
				let t190 = t177 + cat_w(t189, Z1);
				x7 = lda_u32(t190, live);
				let t191 = ix_on(live, t63);
				let t192 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t191, 144);
				let t193: R<1>;
				let t194 = bits(&live);
				if t194.count_ones() <= 2 {
					let t195 = core::mem::transmute::<R<2>, [u32; 16]>(t192);
					let t196 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
					let mut t197 = [0u32; 8];
					let mut t198 = t194;
					while t198 != 0 {
						let j = t198.trailing_zeros() as usize;
						t198 &= t198 - 1;
						let t199 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t195[8 + j] as u64) << 32 | t195[j] as u64) as usize as *const u8, t196[j]);
						t197[j] = t199;
					}
					t193 = core::mem::transmute::<[u32; 8], R<1>>(t197);
				} else {
					t193 = i4e7f85ed6c92bde8(l, lid0, live, t192, x4);
				}
				let t200: R<1> = R([vceqq_u32(t193[0], t118[0])]);
				let t201: R<1> = R([vandq_u32(live[0], t200[0])]);
				let mut t202: R<1> = t200;
				if any(&t201) {
					let t203 = ix_on(t201, t63);
					let t204 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t203, 144);
					let t205: R<1>;
					let t206 = bits(&t201);
					if t206.count_ones() <= 2 {
						let t207 = core::mem::transmute::<R<2>, [u32; 16]>(t204);
						let t208 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
						let mut t209 = [0u32; 8];
						let mut t210 = t206;
						while t210 != 0 {
							let j = t210.trailing_zeros() as usize;
							t210 &= t210 - 1;
							let t211 = ia7b8c25dc87fa410(l, lid0, splat(u32::MAX), ((t207[8 + j] as u64) << 32 | t207[j] as u64) as usize as *const u8, t208[j]);
							t209[j] = if t211 { u32::MAX } else { 0 };
						}
						t205 = core::mem::transmute::<[u32; 8], R<1>>(t209);
					} else {
						t205 = i9b718872bf565273(l, lid0, t201, t204, x4);
					}
					t202 = R([vbslq_u32(t201[0], t205[0], t202[0])]);
				}
				let t212: R<1> = R([vandq_u32(live[0], t202[0])]);
				{
					let t213: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x7[0])))]);
					x7 = R([vbslq_u32(t212[0], t213[0], x7[0])]);
				}
				let t214 = ix_on(live, t63);
				let t215 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t214, 144);
				let t216 = ix_on(live, t63);
				let t217 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t216, 144);
				let t218 = ix_on(live, t63);
				let t219 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t218, 144);
				let t220 = splat(4u32);
				let t221: R<1> = R([vaddq_u32(t220[0], x2[0])]);
				let t222: R<1>;
				let t223 = bits(&live);
				if t223.count_ones() <= 2 {
					let t224 = core::mem::transmute::<R<2>, [u32; 16]>(t217);
					let t225 = core::mem::transmute::<R<1>, [u32; 8]>(t219);
					let t226 = core::mem::transmute::<R<1>, [u32; 8]>(t221);
					let mut t227 = [0u32; 8];
					let mut t228 = t223;
					while t228 != 0 {
						let j = t228.trailing_zeros() as usize;
						t228 &= t228 - 1;
						let t229 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t224[8 + j] as u64) << 32 | t224[j] as u64) as usize as *const u8, t225[j], t226[j]);
						t227[j] = t229;
					}
					t222 = core::mem::transmute::<[u32; 8], R<1>>(t227);
				} else {
					t222 = i5eb6b67aede8ef98(l, lid0, live, t217, t219, t221);
				}
				let t230: R<1> = R([t222[0]]);
				let t231 = t215 + cat_w(t230, Z1);
				x8 = lda_u32(t231, live);
				let t232 = ix_on(live, t63);
				let t233 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t232, 144);
				let t234: R<1>;
				let t235 = bits(&live);
				if t235.count_ones() <= 2 {
					let t236 = core::mem::transmute::<R<2>, [u32; 16]>(t233);
					let t237 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
					let mut t238 = [0u32; 8];
					let mut t239 = t235;
					while t239 != 0 {
						let j = t239.trailing_zeros() as usize;
						t239 &= t239 - 1;
						let t240: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144));
						let t241 = i621bfe29fa52caec(l, lid0, splat(u32::MAX), ((t236[8 + j] as u64) << 32 | t236[j] as u64) as usize as *const u8, t240, t237[j]);
						t238[j] = t241;
					}
					t234 = core::mem::transmute::<[u32; 8], R<1>>(t238);
				} else {
					t234 = i3f87a0e7ca9dd3a7(l, lid0, live, t233, x0b.wrapping_add(40u64 as usize), x0i, x5);
				}
				x9 = t234;
				let t242 = splat(2147483648u32);
				let t243: R<1> = R([vandq_u32(x8[0], t242[0])]);
				let t244 = Z1;
				let t245: R<1> = R([vcneq_u32(t243[0], t244[0])]);
				let t246: R<1> = R([vcneq_u32(x9[0], t134[0])]);
				let t247: R<1> = R([vandq_u32(t245[0], t246[0])]);
				let t248: R<1> = R([vandq_u32(live[0], t247[0])]);
				if any(&t248) {
					let t249 = ix_on(t248, t63);
					let t250 = ld_u64(x0b as *const u8, t249, 144);
					let t251: R<2>;
					let t252 = bits(&t248);
					if t252.count_ones() <= 2 {
						let t253 = core::mem::transmute::<R<2>, [u32; 16]>(t250);
						let t254 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
						let t255 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
						let t256 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
						let mut t257 = [0u32; 16];
						let mut t258 = t252;
						while t258 != 0 {
							let j = t258.trailing_zeros() as usize;
							t258 &= t258 - 1;
							let t259: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144));
							let t260 = i303338d114a2f49b(l, lid0, splat(u32::MAX), ((t253[8 + j] as u64) << 32 | t253[j] as u64) as usize as *const u8, t259, t254[j], t255[j], t256[j]);
							let t261: u64 = t260 as u64;
							t257[j] = t261 as u32;
							t257[8 + j] = (t261 >> 32) as u32;
						}
						t251 = core::mem::transmute::<[u32; 16], R<2>>(t257);
					} else {
						t251 = i388b7b8c3e5012ff(l, lid0, t248, t250, x0b.wrapping_add(40u64 as usize), x0i, x9, x8, x3);
					}
					res = R(core::array::from_fn(|r| vbslq_u32(t248[0], t251[r], res[r])));
					live = R([vbicq_u32(live[0], t248[0])]);
				}
				if any(&live) {
					let t262 = ix_on(live, t63);
					let t263 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t262, 144);
					let t264 = splat(12u32);
					let t265: R<1> = R([vaddq_u32(x4[0], t264[0])]);
					let t266: R<1> = R([t265[0]]);
					let t267 = t263 + cat_w(t266, Z1);
					let t268 = lda_u32(t267, live);
					let t269 = splat(536870912u32);
					let t270: R<1> = R([vandq_u32(t268[0], t269[0])]);
					let t271: R<1> = R([vcneq_u32(t270[0], t244[0])]);
					let t272 = splat(1073741824u32);
					let t273: R<1> = R([vandq_u32(x8[0], t272[0])]);
					let t274: R<1> = R([vcneq_u32(t273[0], t244[0])]);
					let t275: R<1> = R([vandq_u32(t271[0], t274[0])]);
					let t276: R<1> = R([vandq_u32(live[0], t275[0])]);
					if any(&t276) {
						let t277 = ix_on(t276, t63);
						let t278 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t277, 144);
						let t279: R<1>;
						let t280 = bits(&t276);
						if t280.count_ones() <= 2 {
							let t281 = core::mem::transmute::<R<2>, [u32; 16]>(t278);
							let t282 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
							let mut t283 = [0u32; 8];
							let mut t284 = t280;
							while t284 != 0 {
								let j = t284.trailing_zeros() as usize;
								t284 &= t284 - 1;
								let t285 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), ((t281[8 + j] as u64) << 32 | t281[j] as u64) as usize as *const u8, t282[j]);
								t283[j] = t285;
							}
							t279 = core::mem::transmute::<[u32; 8], R<1>>(t283);
						} else {
							t279 = i6b371e870e33c626(l, lid0, t276, t278, x4);
						}
						let t286 = splat(1u32);
						let t287: R<1> = R([vsubq_u32(t279[0], t286[0])]);
						let t288: R<1> = R([vceqq_u32(x3[0], t287[0])]);
						let t289 = splat(2147483647u32);
						let t290: R<1> = R([vceqq_u32(x8[0], t289[0])]);
						let t291: R<1> = R([vorrq_u32(t288[0], t290[0])]);
						let t292: R<1> = R([vandq_u32(t276[0], t291[0])]);
						{
							let t293 = splat64(0i64 as u64);
							res = R(core::array::from_fn(|r| vbslq_u32(t292[0], t293[r], res[r])));
							live = R([vbicq_u32(live[0], t292[0])]);
						}
						let t294: R<1> = R([vandq_u32(t276[0], live[0])]);
						if any(&t294) {
							let t295: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x7[0])))]);
							x7 = R([vbslq_u32(t294[0], t295[0], x7[0])]);
							let t296 = splat(1073741823u32);
							let t297: R<1> = R([vandq_u32(x8[0], t296[0])]);
							x8 = R([vbslq_u32(t294[0], t297[0], x8[0])]);
						}
					}
					if any(&live) {
						let t298 = ix_on(live, t63);
						let t299 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t298, 144);
						let t300: R<1>;
						let t301 = bits(&live);
						if t301.count_ones() <= 2 {
							let t302 = core::mem::transmute::<R<2>, [u32; 16]>(t299);
							let t303 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
							let mut t304 = [0u32; 8];
							let mut t305 = t301;
							while t305 != 0 {
								let j = t305.trailing_zeros() as usize;
								t305 &= t305 - 1;
								let t306 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t302[8 + j] as u64) << 32 | t302[j] as u64) as usize as *const u8, t303[j]);
								t304[j] = t306;
							}
							t300 = core::mem::transmute::<[u32; 8], R<1>>(t304);
						} else {
							t300 = i4e7f85ed6c92bde8(l, lid0, live, t299, x4);
						}
						let t307: R<1>;
						let t308 = bits(&live);
						if t308.count_ones() <= 2 {
							let t309 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
							let t310 = core::mem::transmute::<R<1>, [u32; 8]>(t300);
							let t311 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
							let mut t312 = [0u32; 8];
							let mut t313 = t308;
							while t313 != 0 {
								let j = t313.trailing_zeros() as usize;
								t313 &= t313 - 1;
								let t314 = i754bee682957cf06(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144)), t309[j], t310[j], t311[j] as i32);
								t312[j] = t314;
							}
							t307 = core::mem::transmute::<[u32; 8], R<1>>(t312);
						} else {
							t307 = if887195a38fa21e0(l, lid0, live, x0b, x0i, x5, t300, x7);
						}
						x10 = t307;
						let t315 = ix_on(live, t63);
						let t316 = ld_u64(x0b as *const u8, t315, 144);
						let t317 = ix_on(live, t63);
						let t318 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t317, 144);
						let t319 = ica9710b0a36b9977(l, lid0, live, t316, t318, x5, x10, x8, x3);
						res = R(core::array::from_fn(|r| vbslq_u32(live[0], t319[r], res[r])));
						live = R([vbicq_u32(live[0], live[0])]);
					}
				}
			}
		}
	}
	res
}

/// `keys_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e18a80d14e51ea7(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> [u8; 216] {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut x1 = [0u8; 216];
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: bool = false;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: bool = false;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut live = k;
	let mut res: [u8; 216] = [0u8; 216];
	if !any(&live) { return res; }
	((x1.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(0u32);
	x2 = icc6aaa53443cdadb(l, lid0, live, x0);
	x3 = (a0.wrapping_add(24usize) as *const u32).read_unaligned();
	x4 = 0i32 != 0;
	x5 = 0u32;
	't0: loop {
		if !(x5 < x3) { break; }
		't1: {
			let t2 = i369924d78e255c9f(l, lid0, live, a0, x5);
			if ((t2) != (8u32)) {
				break 't1;
			}
			let t3: *const u8 = (x1.as_mut_ptr() as *const u8).wrapping_add(56usize).wrapping_add((((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned() as u64).wrapping_mul(32u64) as usize);
			x6 = i3b4fe6801cb6dab9(l, lid0, live, a0, x5, t3);
			x7 = x6 == x2;
			x8 = 0u32;
			loop {
				let mut t4: bool = x8 < x6;
				if t4 {
					t4 = x7;
				}
				if !t4 { break; }
				x7 = ((x1.as_mut_ptr() as *const u8).wrapping_add(56usize).wrapping_add((((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned() as u64).wrapping_mul(32u64) as usize).wrapping_add((x8 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() == x8;
				let t5 = x8;
				x8 = x8.wrapping_add(1u32);
			}
			let mut t6: bool = x4;
			if !t6 {
				t6 = x7;
			}
			x4 = t6;
			((x1.as_mut_ptr() as *const u8).wrapping_add(36usize).wrapping_add((((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned() as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(8u32);
			let t7 = ((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned();
			((x1.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned().wrapping_add(1u32));
			((x1.as_mut_ptr() as *const u8).wrapping_add(16usize).wrapping_add((t7 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x6);
		}
		let t8 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	let mut t9: bool = x2 <= 8u32;
	if t9 {
		t9 = !x4;
	}
	if t9 {
		x9 = 0u32;
		loop {
			if !(x9 < x2) { break; }
			((x1.as_mut_ptr() as *const u8).wrapping_add(56usize).wrapping_add((((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned() as u64).wrapping_mul(32u64) as usize).wrapping_add((x9 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x9);
			let t10 = x9;
			x9 = x9.wrapping_add(1u32);
		}
		((x1.as_mut_ptr() as *const u8).wrapping_add(36usize).wrapping_add((((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned() as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(8u32);
		let t11 = ((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned();
		((x1.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned().wrapping_add(1u32));
		((x1.as_mut_ptr() as *const u8).wrapping_add(16usize).wrapping_add((t11 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x2);
	}
	((x1.as_mut_ptr() as *const u8).wrapping_add(4usize) as *mut u32).write_unaligned(((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned());
	x10 = 0u32;
	't12: loop {
		if !(x10 < x3) { break; }
		't13: {
			x11 = i369924d78e255c9f(l, lid0, live, a0, x10);
			if ((((x11) & (1u32))) == (0u32)) {
				break 't13;
			}
			((x1.as_mut_ptr() as *const u8).wrapping_add(36usize).wrapping_add((((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned() as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x11);
			let t14: *const u8 = (x1.as_mut_ptr() as *const u8).wrapping_add(56usize).wrapping_add((((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned() as u64).wrapping_mul(32u64) as usize);
			let t15 = i3b4fe6801cb6dab9(l, lid0, live, a0, x10, t14);
			((x1.as_mut_ptr() as *const u8).wrapping_add(16usize).wrapping_add((((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned() as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t15);
			let t16 = ((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned();
			((x1.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned().wrapping_add(1u32));
		}
		let t17 = x10;
		x10 = x10.wrapping_add(1u32);
	}
	((x1.as_mut_ptr() as *const u8).wrapping_add(12usize) as *mut u32).write_unaligned(0u32);
	x12 = 0u32;
	loop {
		if !(x12 < x3) { break; }
		let mut t18: bool = (a0.wrapping_add(12usize) as *const u32).read_unaligned() != 0u32;
		if t18 {
			let t19 = i369924d78e255c9f(l, lid0, live, a0, x12);
			t18 = t19 == 32u32;
		}
		let t20: u32;
		if t18 {
			t20 = 1u32;
		} else {
			t20 = 0u32;
		}
		((x1.as_mut_ptr() as *const u8).wrapping_add(12usize) as *mut u32).write_unaligned(((x1.as_mut_ptr() as *const u8).wrapping_add(12usize) as *const u32).read_unaligned().wrapping_add(t20));
		let t21 = x12;
		x12 = x12.wrapping_add(1u32);
	}
	let t22: u32;
	if (((a0.wrapping_add(12usize) as *const u32).read_unaligned()) == (3u32)) {
		t22 = x2;
	} else {
		t22 = 0u32;
	}
	((x1.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut u32).write_unaligned(((x1.as_mut_ptr() as *const u8).wrapping_add(12usize) as *const u32).read_unaligned().wrapping_add(t22));
	res = ((x1.as_mut_ptr() as *const u8) as *const [u8; 216]).read_unaligned();
	return res;
}

/// `bi_kept`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e300b3693a53b33(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: R<1>) -> R<1> {
    let a0: u32 = (x1 as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat(a0);
	let t2 = iaa6bad32afffe77b(l, lid0, live, t0, t1, x2);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5 = splat64(arg0 as usize as u64);
		let t6 = splat(a1);
		let t7 = iaa6bad32afffe77b(l, lid0, t3, t5, t6, x2);
		t4 = R([vbslq_u32(t3[0], t7[0], t4[0])]);
	}
	res = t4;
	return res;
}

/// `fx_rounds_own`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e355091b6acf7f2(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: *const u8, x2: R<1>) -> R<1> {
    let a0: u32 = (x1.wrapping_add(40usize) as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(36usize) as *const u32).read_unaligned();
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = i0634ea037a392563(l, lid0, live, x0, x1, x2);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vcneq_u32(x3[0], t0[0])]);
	let t2 = splat(if a0 != 0u32 { u32::MAX } else { 0 });
	let t3: R<1> = R([vandq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	let mut t5: R<1> = t3;
	if any(&t4) {
		let t6 = splat(a1.wrapping_mul(8u32));
		let t7: R<1> = R([vaddq_u32(t6[0], x3[0])]);
		let t8: R<1>;
		let t9 = bits(&t4);
		if t9.count_ones() <= 2 {
			let t10 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t11 = core::mem::transmute::<R<1>, [u32; 8]>(t7);
			let mut t12 = [0u32; 8];
			let mut t13 = t9;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i793a484afe7d18bd(l, lid0, splat(u32::MAX), ((t10[8 + j] as u64) << 32 | t10[j] as u64) as usize as *const u8, t11[j]);
				t12[j] = if t14 { u32::MAX } else { 0 };
			}
			t8 = core::mem::transmute::<[u32; 8], R<1>>(t12);
		} else {
			t8 = i34384edc517d1117(l, lid0, t4, x0, t7);
		}
		t5 = R([vbslq_u32(t4[0], t8[0], t5[0])]);
	}
	let mut t15 = Z1;
	let t16: R<1> = R([vandq_u32(live[0], t5[0])]);
	let t17: R<1> = R([vbicq_u32(live[0], t5[0])]);
	{
		t15 = R([vbslq_u32(t16[0], x3[0], t15[0])]);
	}
	{
		t15 = R([vbslq_u32(t17[0], t0[0], t15[0])]);
	}
	res = t15;
	return res;
}

/// `ch_loc_fcol`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e6f951f51af87ab(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = x0 & 255u32;
	return res;
}

/// `text_unicode`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e8ff1caf6def2b8(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8) -> u32 {
    let a0: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	x2 = (x1 as *const u32).read_unaligned();
	let mut t0: bool = x2 < a0;
	if t0 {
		t0 = ((a1.wrapping_add((x2 as u64) as usize) as *const u8).read_unaligned() as i32) == 123i32;
	}
	if t0 {
		x3 = x2.wrapping_add(1u32);
		x4 = x3;
		loop {
			let mut t1: bool = x4 < a0;
			if t1 {
				t1 = ((a1.wrapping_add((x4 as u64) as usize) as *const u8).read_unaligned() as i32) != 125i32;
			}
			if !t1 { break; }
			let t2 = x4;
			x4 = x4.wrapping_add(1u32);
		}
		let t3: u32;
		if ((x4) < (a0)) {
			t3 = x4.wrapping_add(1u32);
		} else {
			t3 = x4;
		}
		x5 = t3;
	} else {
		x3 = x2;
		let t4 = i9ff7f83863c5fd9d(l, lid0, splat(u32::MAX), a1, x2, a0, 4u32);
		x5 = t4;
		x4 = t4;
		if ((x4) == (4294967295u32)) {
			res = 4294967295u32;
			return res;
		}
	}
	x6 = ie82998d9b2da8f8a(l, lid0, splat(u32::MAX), a1, x3, x4);
	(x1 as *mut u32).write_unaligned(x5);
	if ((x6) == (4294967295u32)) {
		res = 4294967295u32;
		return res;
	}
	let mut t5: bool = x6 >= 55296u32;
	if t5 {
		t5 = x6 < 56320u32;
	}
	let mut t6: bool = t5;
	if t6 {
		t6 = x5.wrapping_add(1u32) < a0;
	}
	let mut t7: bool = t6;
	if t7 {
		t7 = ((a1.wrapping_add((x5 as u64) as usize) as *const u8).read_unaligned() as i32) == 92i32;
	}
	let mut t8: bool = t7;
	if t8 {
		t8 = ((a1.wrapping_add((x5.wrapping_add(1u32) as u64) as usize) as *const u8).read_unaligned() as i32) == 117i32;
	}
	if t8 {
		x7 = i9ff7f83863c5fd9d(l, lid0, splat(u32::MAX), a1, x5.wrapping_add(2u32), a0, 4u32);
		let t9: u32;
		if ((x7) == (4294967295u32)) {
			t9 = 4294967295u32;
		} else {
			t9 = ie82998d9b2da8f8a(l, lid0, splat(u32::MAX), a1, x5.wrapping_add(2u32), x7);
		}
		x8 = t9;
		let mut t10: bool = x8 >= 56320u32;
		if t10 {
			t10 = x8 < 57344u32;
		}
		if t10 {
			(x1 as *mut u32).write_unaligned(x7);
			res = 65536u32.wrapping_add(x6.wrapping_sub(55296u32).wrapping_shl(10u32 as u32)).wrapping_add(x8.wrapping_sub(56320u32));
			return res;
		}
	}
	let t11 = i79dee5d0bcb56b80(l, lid0, splat(u32::MAX), x6);
	let t12: u32;
	if t11 {
		t12 = x6;
	} else {
		t12 = 4294967295u32;
	}
	res = t12;
	return res;
}

/// `px_word`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7eaadaf05cc83777(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i6014be497089977a(l, lid0, live, x1);
	let t1 = splat(4u32);
	let t2: R<1> = R([vaddq_u32(t0[0], t1[0])]);
	let t3 = splat(5u32);
	let t4: R<1> = R([vmulq_u32(t3[0], x2[0])]);
	let t5 = splat(x3);
	let t6: R<1> = R([vaddq_u32(t4[0], t5[0])]);
	let t7: R<1> = R([vmulq_u32(t1[0], t6[0])]);
	let t8: R<1> = R([vaddq_u32(t2[0], t7[0])]);
	let t9: R<1> = R([t8[0]]);
	let t10 = x0 + cat_w(t9, Z1);
	res = lda_u32(t10, live);
	return res;
}

/// `k0_is_statement`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7eaf2568c14935ad(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x1);
	let t1 = Z1;
	let t2: R<1> = R([vcneq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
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
				let t9 = id8b8bfbcf8188c29(l, lid0, splat(u32::MAX), (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(40usize), x1.wrapping_add(j as u32));
				t7[j] = vgetq_lane_u32::<0>(t9[0]);
			}
			t5 = core::mem::transmute::<[u32; 8], R<1>>(t7);
		} else {
			let t10 = splat64((x0.wrapping_add(8usize) as *const *const u8).read_unaligned() as usize as u64);
			let t11 = splat64(x0.wrapping_add(40usize) as usize as u64);
			t5 = i73081624b45a9101(l, lid0, t3, t10, t11, t0);
		}
		let t12: R<1> = R([vceqq_u32(t5[0], t1[0])]);
		t4 = R([vbslq_u32(t3[0], t12[0], t4[0])]);
	}
	let t13: R<1> = R([vandq_u32(live[0], t4[0])]);
	let mut t14: R<1> = t4;
	if any(&t13) {
		let t15: R<1>;
		let t16 = bits(&t13);
		if t16.count_ones() <= 2 {
			let mut t17 = [0u32; 8];
			let mut t18 = t16;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = ie2a2cba7e0a1fbb0(l, lid0, splat(u32::MAX), x0, x1.wrapping_add(j as u32));
				t17[j] = vgetq_lane_u32::<0>(t19[0]);
			}
			t15 = core::mem::transmute::<[u32; 8], R<1>>(t17);
		} else {
			let t20 = splat64(x0 as usize as u64);
			t15 = ic4129425cb16892e(l, lid0, t13, t20, t0);
		}
		t14 = R([vbslq_u32(t13[0], t15[0], t14[0])]);
	}
	res = t14;
	return res;
}

/// `wv_srow`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7ee4321b4c756180(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>, x3: R<2>, x4: R<1>, x5: R<1>) -> R<2> {
	let [mut x6, mut x7, mut x8, mut x9, mut x10] = [Z1; 5];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(255u32);
	x6 = R([vandq_u32(x5[0], t0[0])]);
	let t1: R<1> = R([vshlq_u32(x5[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
	x7 = R([vandq_u32(t1[0], t0[0])]);
	let t2 = Z1;
	let t3 = i5eb6b67aede8ef98(l, lid0, live, x3, x4, t2);
	let t4: R<1> = R([t3[0]]);
	let t5 = x3 + cat_w(t4, Z1);
	let t6 = lda_u32(t5, live);
	x8 = i2719a3e073455259(l, lid0, live, x1, t6, x6);
	let t7 = i7c06c1558ed043dc(l, lid0, live, x1, x8);
	x9 = id5731f759ce68c43(l, lid0, live, x2, t7);
	let t8 = splat(4u32);
	let t9: R<1> = R([vaddq_u32(t8[0], x6[0])]);
	let t10 = i5eb6b67aede8ef98(l, lid0, live, x3, x4, t9);
	let t11: R<1> = R([t10[0]]);
	let t12 = x3 + cat_w(t11, Z1);
	x10 = lda_u32(t12, live);
	let t13 = splat(12u32);
	let t14: R<1> = R([vaddq_u32(x8[0], t13[0])]);
	let t15: R<1> = R([t14[0]]);
	let t16 = x1 + cat_w(t15, Z1);
	let t17 = lda_u32(t16, live);
	let t18 = splat(536870912u32);
	let t19: R<1> = R([vandq_u32(t17[0], t18[0])]);
	let t20: R<1> = R([vcneq_u32(t19[0], t2[0])]);
	let t21 = splat(1073741824u32);
	let t22: R<1> = R([vandq_u32(x10[0], t21[0])]);
	let t23: R<1> = R([vcneq_u32(t22[0], t2[0])]);
	let t24: R<1> = R([vandq_u32(t20[0], t23[0])]);
	let t25: R<1> = R([vandq_u32(live[0], t24[0])]);
	if any(&t25) {
		let t26: R<1>;
		let t27 = bits(&t25);
		if t27.count_ones() <= 2 {
			let t28 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
			let t29 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
			let mut t30 = [0u32; 8];
			let mut t31 = t27;
			while t31 != 0 {
				let j = t31.trailing_zeros() as usize;
				t31 &= t31 - 1;
				let t32 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), ((t28[8 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8, t29[j]);
				t30[j] = t32;
			}
			t26 = core::mem::transmute::<[u32; 8], R<1>>(t30);
		} else {
			t26 = i6b371e870e33c626(l, lid0, t25, x1, x8);
		}
		let t33 = splat(1u32);
		let t34: R<1> = R([vsubq_u32(t26[0], t33[0])]);
		let t35: R<1> = R([vceqq_u32(x7[0], t34[0])]);
		let t36 = splat(2147483647u32);
		let t37: R<1> = R([vceqq_u32(x10[0], t36[0])]);
		let t38: R<1> = R([vorrq_u32(t35[0], t37[0])]);
		let t39: R<1> = R([vandq_u32(t25[0], t38[0])]);
		{
			let t40 = splat64(0i64 as u64);
			res = R(core::array::from_fn(|r| vbslq_u32(t39[0], t40[r], res[r])));
			live = R([vbicq_u32(live[0], t39[0])]);
		}
		let t41: R<1> = R([vandq_u32(t25[0], live[0])]);
		if any(&t41) {
			let t42 = splat(1073741823u32);
			let t43: R<1> = R([vandq_u32(x10[0], t42[0])]);
			x10 = R([vbslq_u32(t41[0], t43[0], x10[0])]);
		}
	}
	if any(&live) {
		let t44: R<1>;
		let t45 = bits(&live);
		if t45.count_ones() <= 2 {
			let t46 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
			let t47 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
			let mut t48 = [0u32; 8];
			let mut t49 = t45;
			while t49 != 0 {
				let j = t49.trailing_zeros() as usize;
				t49 &= t49 - 1;
				let t50 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t46[8 + j] as u64) << 32 | t46[j] as u64) as usize as *const u8, t47[j], 3u32);
				t48[j] = t50;
			}
			t44 = core::mem::transmute::<[u32; 8], R<1>>(t48);
		} else {
			t44 = i5fc9e3d704c246fd(l, lid0, live, x2, x9, 3u32);
		}
		let t51 = ica9710b0a36b9977(l, lid0, live, x0, x2, x9, t44, x10, x7);
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t51[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `drop_parts_header_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f08118bd779644b(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
			let t11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg2.wrapping_add(0usize) as *const u64).read_unaligned() as u32);
			i8173ce7b6f0c2fdd(l, lid0, live, t11, t12);
			let t13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t14 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t13, (t14.wrapping_add(24usize) as *const u64).read_unaligned());
		}
	}
}

/// `state_owner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f11222f6092c9ac(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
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
		let t6: R<1> = R([vandq_u32(t5[0], t0[0])]);
		if any(&t6) {
			let t7 = splat(x4_48);
			let t8: R<1> = R([vcltq_u32(x2[0], t7[0])]);
			let mut t9 = Z1;
			let t10: R<1> = R([vandq_u32(t0[0], t8[0])]);
			let t11: R<1> = R([vbicq_u32(t0[0], t8[0])]);
			{
				t9 = R([vbslq_u32(t10[0], x3[0], t9[0])]);
			}
			{
				t9 = R([vbslq_u32(t11[0], t1[0], t9[0])]);
			}
			res = R([vbslq_u32(t0[0], t9[0], res[0])]);
			live = R([vbicq_u32(live[0], t0[0])]);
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
		return res;
	}
	res
}

/// `wave_head_settle_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f4a136e325143d7(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i6c8e98bfafafbb28(l, lid0, live, t0);
	return res;
}

/// `consolidate_digests_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f51195f2d5f0254(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x6_44: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i25387e31e9d877d6(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	x6_44 = (t0.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, x6_44);
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i31094903b6b44f74(l, lid0, live, t2.as_ptr());
		t4 = t5.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
	}
	res = t4;
	return res;
}

/// `own_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f67053ae8df059c(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: *const u8) -> [[u8; 80]; 8] {
	let mut x2 = [[0u8; 80]; 8];
	let mut live = k;
	let mut res: [[u8; 80]; 8] = [[0u8; 80]; 8];
	if !any(&live) { return res; }
	let t0 = splat64(x1 as usize as u64);
	let t1 = iota(0u32);
	let t2 = words1(t1);
	stj_u64(live, t0, |j| ((x2.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 80));
	let t3 = i90a502af94061c4f(l, lid0, live, 560u32);
	let t4 = splat64(x1.wrapping_add((t3 as u64) as usize) as usize as u64);
	let t5 = words1(t1);
	stj_u64(live, t4, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t5[j] as usize * 80));
	let t6 = splat((x1.wrapping_add(336usize) as *const u64).read_unaligned() as u32);
	let t7 = words1(t1);
	stj_u32(live, t6, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t7[j] as usize * 80));
	let t8 = iota(x0i);
	let t9 = ix_on(live, t8);
	let t10 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t9, 48);
	let t11 = ia88c326129157283(l, lid0, live, x1, t10);
	let t12 = ix_on(live, t1);
	let t13 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(60u64 as usize) as *const u8, t12, 64);
	let t14 = words1(t1);
	stj_u32(live, t13, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(20u64 as usize) as *mut u8).add(t14[j] as usize * 80));
	let t15 = ix_on(live, t8);
	let t16 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t15, 48);
	let t17 = t16 + splat64(12u64);
	let t18 = lda_u32(t17, live);
	let t19 = Z1;
	let t20: R<1> = R([vcneq_u32(t18[0], t19[0])]);
	let t21: R<1> = R([vshrq_n_u32::<31>(t20[0])]);
	let t22 = words1(t1);
	stj_u8(live, t21, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t22[j] as usize * 80));
	let t23 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t23[j] != 0 { core::ptr::copy((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(48)), ((x2.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 48); } }
	for j in 0..8 { { res[j] = (((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
	return res;
}

/// `probe_price`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f8d55becd14de51(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u64, x3: u32) -> R<2> {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let [mut x5, mut x8] = [Z1; 2];
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = splat64(0u64);
	x5 = splat(x1);
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2: R<1> = R([vcneq_u32(x5[0], t1[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3 = splat64(x0 as usize as u64);
		let t4 = i8606449c724b172b(l, lid0, t0, t3, x5);
		x7 = (x2 as u32) & 15u32;
		let t5 = iota(0u32);
		let t6 = ix_on(t0, t5);
		let t7 = ld_u8((t4.as_ptr() as *const u8).wrapping_add(64u64 as usize) as *const u8, t6, 80);
		let t8: R<1> = R([vtstq_u32(t7[0], t7[0])]);
		let mut t9 = Z1;
		let t10: R<1> = R([vandq_u32(t0[0], t8[0])]);
		let t11: R<1> = R([vbicq_u32(t0[0], t8[0])]);
		if any(&t10) {
			let mut t12 = splat(if x3 > 0u32 { u32::MAX } else { 0 });
			if (((x3) > (0u32))) {
				let t13 = ix_on(t10, t5);
				let t14 = ld_u64((t4.as_ptr() as *const u8) as *const u8, t13, 80);
				let t15 = t14 + splat64(648u32.wrapping_add(8u32.wrapping_mul(x7)) as u64);
				let t16 = lda_u64(t15, t10);
				t12 = ne64(t16, splat64(0u64));
			}
			let t17: R<1> = R([vshrq_n_u32::<31>(t12[0])]);
			t9 = R([vbslq_u32(t10[0], t17[0], t9[0])]);
		}
		if any(&t11) {
			let t18: R<1>;
			let t19 = bits(&t11);
			if t19.count_ones() <= 2 {
				let mut t20 = [0u32; 8];
				let mut t21 = t19;
				while t21 != 0 {
					let j = t21.trailing_zeros() as usize;
					t21 &= t21 - 1;
					let t22: *const u8 = ((t4.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
					let t23 = i1b7af77037dc3ee4(l, lid0, splat(u32::MAX), t22, x2, x3);
					t20[j] = if t23 { u32::MAX } else { 0 };
				}
				t18 = core::mem::transmute::<[u32; 8], R<1>>(t20);
			} else {
				let t24 = splat64(x2);
				let t25 = splat(x3);
				t18 = iacd36fc02d8f000c(l, lid0, t11, t4.as_ptr() as *const u8, 0u32, t24, t25);
			}
			let t26: R<1> = R([vshrq_n_u32::<31>(t18[0])]);
			t9 = R([vbslq_u32(t11[0], t26[0], t9[0])]);
		}
		x8 = R([vtstq_u32(t9[0], t9[0])]);
		let mut t27 = Z2;
		let t28: R<1> = R([vandq_u32(t0[0], x8[0])]);
		let t29: R<1> = R([vbicq_u32(t0[0], x8[0])]);
		{
			let t30 = splat64(1u64);
			t27 = R(core::array::from_fn(|r| vbslq_u32(t28[0], t30[r], t27[r])));
		}
		if any(&t29) {
			let t31 = ix_on(t29, t5);
			let t32 = ld_u32((t4.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t31, 80);
			let t33 = ix_on(t29, t5);
			let t34 = ld_u32((t4.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t33, 80);
			let t35: R<1> = R([vsubq_u32(t32[0], t34[0])]);
			let t36 = cat_w(lo(t35), Z1);
			t27 = R(core::array::from_fn(|r| vbslq_u32(t29[0], t36[r], t27[r])));
		}
		let t37 = x4 + t27;
		x4 = R(core::array::from_fn(|r| vbslq_u32(t0[0], t37[r], x4[r])));
		let t38 = ix_on(t0, t5);
		x5 = ld_u32((t4.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t38, 80);
		let t39: R<1> = R([vandq_u32(t0[0], live[0])]);
	}
	res = x4;
	return res;
}

/// `wv_map_entry`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f8eee26d521f874(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2b: *const u8, x2i: u32, x3: R<1>, x4: &mut [R<2>; 16], x5: R<1>) -> R<1> {
	let mut x9: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x10] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x2b.wrapping_add(8u64 as usize) as *const u8, t1, 144);
	let t3 = t2 + splat64(360u64);
	x6 = lda_u32(t3, live);
	let t4 = Z1;
	let t5: R<1> = R([vceqq_u32(x6[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
	{
		res = R([vbslq_u32(t6[0], t4[0], res[0])]);
		live = R([vbicq_u32(live[0], t6[0])]);
	}
	if any(&live) {
		let t7 = splat(1u32);
		x7 = R([vsubq_u32(x6[0], t7[0])]);
		let t8 = i799ee5f73faa8141(l, lid0, live, x3, &mut (*x4), x5);
		x8 = R([vandq_u32(t8[0], x7[0])]);
		x9 = 0u32;
		let mut t9 = live;
		loop {
			let t10 = splat(x9);
			let t11: R<1> = R([vcleq_u32(t10[0], x7[0])]);
			t9 = R([vandq_u32(t9[0], t11[0])]);
			if !any(&t9) { break; }
			let t12 = ix_on(t9, t0);
			let t13 = ld_u64(x2b.wrapping_add(16u64 as usize) as *const u8, t12, 144);
			let t14 = splat(4u32);
			let t15: R<1> = R([vmulq_u32(t14[0], x8[0])]);
			let t16 = splat(328u32);
			let t17: R<1> = R([vaddq_u32(t16[0], t15[0])]);
			let t18: R<1> = R([t17[0]]);
			let t19 = t13 + cat_w(t18, Z1);
			x10 = lda_u32(t19, t9);
			let t20: R<1> = R([vceqq_u32(x10[0], t4[0])]);
			let t21: R<1> = R([vandq_u32(t9[0], t20[0])]);
			{
				res = R([vbslq_u32(t21[0], t4[0], res[0])]);
				live = R([vbicq_u32(live[0], t21[0])]);
			}
			let t22: R<1> = R([vandq_u32(t9[0], live[0])]);
			if any(&t22) {
				let t23: R<1> = R([vshlq_u32(x10[0], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))]);
				let t24 = splat(7u32);
				let t25: R<1> = R([vandq_u32(t23[0], t24[0])]);
				let t26: R<1> = R([vceqq_u32(t25[0], x3[0])]);
				let t27: R<1> = R([vandq_u32(t22[0], t26[0])]);
				let mut t28: R<1> = t26;
				if any(&t27) {
					let t29 = ib1ab81dd00a9cb9e(l, lid0, t27, x0, x1, x2b, x2i, x3, x10, &mut (*x4), x5);
					t28 = R([vbslq_u32(t27[0], t29[0], t28[0])]);
				}
				let t30: R<1> = R([vandq_u32(t22[0], t28[0])]);
				{
					res = R([vbslq_u32(t30[0], x10[0], res[0])]);
					live = R([vbicq_u32(live[0], t30[0])]);
				}
				let t31: R<1> = R([vandq_u32(t22[0], live[0])]);
				if any(&t31) {
					let t32: R<1> = R([vaddq_u32(x8[0], t7[0])]);
					x8 = R([vandq_u32(t32[0], x7[0])]);
				}
			}
			let t33: R<1> = R([vandq_u32(t9[0], live[0])]);
			let t34 = x9;
			x9 = x9.wrapping_add(1u32);
			t9 = R([vandq_u32(t9[0], live[0])]);
		}
		if any(&live) {
			res = R([vbslq_u32(live[0], t4[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `merge_xpasses_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7fa76a8dc3d20996(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = ia9208c479d1500b2(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t14, 48);
		let t16 = ia88c326129157283(l, lid0, live, t12, t15);
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = i437c2f88c596cfdc(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = ix_on(live, t13);
		let t21 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t20, 64);
		let t22 = iafa774092d0910a3(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		x15 = i6531413071c4047c(l, lid0, live, t21, 24u32, t22);
		let t23: R<1> = R([vcltq_u32(t0[0], x15[0])]);
		let t24: R<1> = R([vandq_u32(live[0], t23[0])]);
		if any(&t24) {
			let t25 = i86bfd904adce98a5(l, lid0, t24, t16.as_ptr() as *const u8, 0u32);
			let t26 = ix_on(t24, t13);
			let t27 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t26, 64);
			let t28 = ix_on(t24, t13);
			let t29 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t28, 64);
			let t30 = ix_on(t24, t13);
			let t31 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t30, 64);
			let t32 = ix_on(t24, t13);
			let t33 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t32, 64);
			let t34: R<1>;
			let t35 = bits(&t24);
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
				t34 = iafa774092d0910a3(l, lid0, t24, t16.as_ptr() as *const u8, 0u32);
			}
			let t40 = bits(&t24);
			if t40.count_ones() <= 2 {
				let t41 = core::mem::transmute::<R<2>, [u32; 16]>(t27);
				let t42 = core::mem::transmute::<R<2>, [u32; 16]>(t29);
				let t43 = core::mem::transmute::<R<1>, [u32; 8]>(t31);
				let t44 = core::mem::transmute::<R<1>, [u32; 8]>(t33);
				let t45 = core::mem::transmute::<R<1>, [u32; 8]>(t34);
				let mut t46 = t40;
				while t46 != 0 {
					let j = t46.trailing_zeros() as usize;
					t46 &= t46 - 1;
					let t47: *const u8 = ((t25.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16));
					ic391731326a70e7b(l, lid0, t47, ((t41[8 + j] as u64) << 32 | t41[j] as u64) as usize as *const u8, 24u32, ((t42[8 + j] as u64) << 32 | t42[j] as u64) as usize as *const u8, t43[j], t44[j], t45[j], x10.wrapping_add(j as u32));
				}
			} else {
				i6d2ac677a6df5281(l, lid0, t24, t25.as_ptr() as *const u8, 0u32, t27, 24u32, t29, t31, t33, t34, x10);
			}
		}
		let t48: R<1> = R([vbicq_u32(live[0], t23[0])]);
		if any(&t48) {
			let t49 = id5ea74a56baa53b1(l, lid0, t48, t11.as_ptr() as *const u8, 0u32, x13);
			let t50 = idbc23eb20085591f(l, lid0, t48, t19.as_ptr() as *const u8, 0u32, t49.as_ptr() as *const u8, 0u32, x13);
			let t51 = ix_on(t48, t13);
			let t52 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t51, 64);
			let t53 = ix_on(t48, t13);
			let t54 = ld_u64((t19.as_ptr() as *const u8) as *const u8, t53, 104);
			let t55 = ix_on(t48, t13);
			let t56 = ld_u32((t19.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t55, 104);
			let t57 = ix_on(t48, t13);
			let t58 = ld_u32((t19.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t57, 104);
			let t59 = i0dde794b64ee3e35(l, lid0, t48, t11.as_ptr() as *const u8, 0u32);
			let t60 = ix_on(t48, t13);
			let t61 = ld_u32((t59.as_ptr() as *const u8) as *const u8, t60, 216);
			let t62 = i0dde794b64ee3e35(l, lid0, t48, t11.as_ptr() as *const u8, 0u32);
			let t63 = ix_on(t48, t13);
			let t64 = ld_u32((t62.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t63, 216);
			let t65: R<1> = R([vaddq_u32(t61[0], t64[0])]);
			let t66: R<1>;
			let t67 = bits(&t48);
			if t67.count_ones() <= 2 {
				let mut t68 = [0u32; 8];
				let mut t69 = t67;
				while t69 != 0 {
					let j = t69.trailing_zeros() as usize;
					t69 &= t69 - 1;
					let t70: *const u8 = ((t16.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
					let t71 = ibb398414e703c345(l, lid0, splat(u32::MAX), t70);
					t68[j] = t71;
				}
				t66 = core::mem::transmute::<[u32; 8], R<1>>(t68);
			} else {
				t66 = iea67eccbc5506dda(l, lid0, t48, t16.as_ptr() as *const u8, 0u32);
			}
			let t72: R<1> = R([vmulq_u32(t65[0], t66[0])]);
			let t73: R<1> = R([vsubq_u32(t0[0], x15[0])]);
			i28b4b36f2b7215b3(l, lid0, t48, t50.as_ptr() as *const u8, 0u32, t52, 32u32, t54, t56, t58, t72, t73);
		}
	}
}

/// `k0_item`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7fc074cc8704feb5(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: R<1>, x4: &mut [R<2>; 36], x5: &mut R<1>) -> R<1> {
	let mut x6: *const u8 = core::ptr::null();
	let mut x7: *const u8 = core::ptr::null();
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x6 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = i57debe07090db760(l, lid0, live, arg0, arg2);
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x9 = iedeb8262966b3b5c(l, lid0, live, x7);
	let t0 = iabd999a9a86e77a5(l, lid0, live, x9);
	let t1 = i6fb247a44eee1e74(l, lid0, live, x6, x9);
	let t2 = splat(2u32);
	let t3: R<1> = R([vmulq_u32(t2[0], x3[0])]);
	let t4 = Z1;
	let t5: R<1> = R([vaddq_u32(t3[0], t4[0])]);
	let t6 = splat(4u32);
	let t7: R<1> = R([vmulq_u32(t6[0], t5[0])]);
	let t8 = splat(t0.wrapping_add(36u32.wrapping_mul(t1)));
	let t9: R<1> = R([vaddq_u32(t8[0], t7[0])]);
	let t10 = ix_on(live, t9);
	let t11 = ld_u32(x6 as *const u8, t10, 1);
	(*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t11[0], (*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0].0[0])]);
	let t12 = i9ff15f087d4f79ec(l, lid0, live, arg0, x7, x8, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0]);
	let t13 = iota(0u32);
	let t14 = ix_on(live, t13);
	let t15 = ld_u64((t12.as_ptr() as *const u8) as *const u8, t14, 176);
	(*x4)[0] = R(core::array::from_fn(|r| vbslq_u32(live[0], t15[r], (*x4)[0][r])));
	let t16 = ix_on(live, t13);
	let t17 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(8) as *const u8, t16, 176);
	(*x4)[1] = R(core::array::from_fn(|r| vbslq_u32(live[0], t17[r], (*x4)[1][r])));
	let t18 = ix_on(live, t13);
	let t19 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(16) as *const u8, t18, 176);
	(*x4)[2] = R(core::array::from_fn(|r| vbslq_u32(live[0], t19[r], (*x4)[2][r])));
	let t20 = ix_on(live, t13);
	let t21 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(24) as *const u8, t20, 176);
	(*x4)[3] = R(core::array::from_fn(|r| vbslq_u32(live[0], t21[r], (*x4)[3][r])));
	let t22 = ix_on(live, t13);
	let t23 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(32) as *const u8, t22, 176);
	(*x4)[4] = R(core::array::from_fn(|r| vbslq_u32(live[0], t23[r], (*x4)[4][r])));
	let t24 = ix_on(live, t13);
	let t25 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(40) as *const u8, t24, 176);
	(*x4)[5] = R(core::array::from_fn(|r| vbslq_u32(live[0], t25[r], (*x4)[5][r])));
	let t26 = ix_on(live, t13);
	let t27 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(48) as *const u8, t26, 176);
	(*x4)[6] = R(core::array::from_fn(|r| vbslq_u32(live[0], t27[r], (*x4)[6][r])));
	let t28 = ix_on(live, t13);
	let t29 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(56) as *const u8, t28, 176);
	(*x4)[7] = R(core::array::from_fn(|r| vbslq_u32(live[0], t29[r], (*x4)[7][r])));
	let t30 = ix_on(live, t13);
	let t31 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(64) as *const u8, t30, 176);
	(*x4)[8] = R(core::array::from_fn(|r| vbslq_u32(live[0], t31[r], (*x4)[8][r])));
	let t32 = ix_on(live, t13);
	let t33 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(72) as *const u8, t32, 176);
	(*x4)[9] = R(core::array::from_fn(|r| vbslq_u32(live[0], t33[r], (*x4)[9][r])));
	let t34 = ix_on(live, t13);
	let t35 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(80) as *const u8, t34, 176);
	(*x4)[10] = R(core::array::from_fn(|r| vbslq_u32(live[0], t35[r], (*x4)[10][r])));
	let t36 = ix_on(live, t13);
	let t37 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(88) as *const u8, t36, 176);
	(*x4)[11] = R(core::array::from_fn(|r| vbslq_u32(live[0], t37[r], (*x4)[11][r])));
	let t38 = ix_on(live, t13);
	let t39 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(96) as *const u8, t38, 176);
	(*x4)[12] = R(core::array::from_fn(|r| vbslq_u32(live[0], t39[r], (*x4)[12][r])));
	let t40 = ix_on(live, t13);
	let t41 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(104) as *const u8, t40, 176);
	(*x4)[13] = R(core::array::from_fn(|r| vbslq_u32(live[0], t41[r], (*x4)[13][r])));
	let t42 = ix_on(live, t13);
	let t43 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(112) as *const u8, t42, 176);
	(*x4)[14] = R(core::array::from_fn(|r| vbslq_u32(live[0], t43[r], (*x4)[14][r])));
	let t44 = ix_on(live, t13);
	let t45 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(120) as *const u8, t44, 176);
	(*x4)[15] = R(core::array::from_fn(|r| vbslq_u32(live[0], t45[r], (*x4)[15][r])));
	let t46 = ix_on(live, t13);
	let t47 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(128) as *const u8, t46, 176);
	(*x4)[16] = R(core::array::from_fn(|r| vbslq_u32(live[0], t47[r], (*x4)[16][r])));
	let t48 = ix_on(live, t13);
	let t49 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(136) as *const u8, t48, 176);
	(*x4)[17] = R(core::array::from_fn(|r| vbslq_u32(live[0], t49[r], (*x4)[17][r])));
	let t50 = ix_on(live, t13);
	let t51 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(144) as *const u8, t50, 176);
	(*x4)[18] = R(core::array::from_fn(|r| vbslq_u32(live[0], t51[r], (*x4)[18][r])));
	let t52 = ix_on(live, t13);
	let t53 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(152) as *const u8, t52, 176);
	(*x4)[19] = R(core::array::from_fn(|r| vbslq_u32(live[0], t53[r], (*x4)[19][r])));
	let t54 = ix_on(live, t13);
	let t55 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(160) as *const u8, t54, 176);
	(*x4)[20] = R(core::array::from_fn(|r| vbslq_u32(live[0], t55[r], (*x4)[20][r])));
	let t56 = ix_on(live, t13);
	let t57 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(168) as *const u8, t56, 176);
	(*x4)[21] = R(core::array::from_fn(|r| vbslq_u32(live[0], t57[r], (*x4)[21][r])));
	let t58 = splat64(x7 as usize as u64);
	let t59 = i075147a08bfd61a8(l, lid0, live, t58, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0]);
	(*x4)[22] = R(core::array::from_fn(|r| vbslq_u32(live[0], t59[r], (*x4)[22][r])));
	let t60 = splat64(((x6.wrapping_add(388usize) as *const u32).read_unaligned() as i64) as u64);
	(*x4)[23] = R(core::array::from_fn(|r| vbslq_u32(live[0], t60[r], (*x4)[23][r])));
	let t61 = splat64(((x6.wrapping_add(392usize) as *const u32).read_unaligned() as i64) as u64);
	(*x4)[24] = R(core::array::from_fn(|r| vbslq_u32(live[0], t61[r], (*x4)[24][r])));
	let t62 = splat64(((x6.wrapping_add(396usize) as *const u32).read_unaligned() as i64) as u64);
	(*x4)[25] = R(core::array::from_fn(|r| vbslq_u32(live[0], t62[r], (*x4)[25][r])));
	let t63 = splat64(((x6.wrapping_add(412usize) as *const u32).read_unaligned() as i64) as u64);
	(*x4)[26] = R(core::array::from_fn(|r| vbslq_u32(live[0], t63[r], (*x4)[26][r])));
	let t64 = splat64(((x6.wrapping_add(416usize) as *const u32).read_unaligned() as i64) as u64);
	(*x4)[27] = R(core::array::from_fn(|r| vbslq_u32(live[0], t64[r], (*x4)[27][r])));
	let t65 = splat64(((x6.wrapping_add(400usize) as *const u32).read_unaligned() as i64) as u64);
	(*x4)[28] = R(core::array::from_fn(|r| vbslq_u32(live[0], t65[r], (*x4)[28][r])));
	let t66 = splat64(((x6.wrapping_add(404usize) as *const u32).read_unaligned() as i64) as u64);
	(*x4)[29] = R(core::array::from_fn(|r| vbslq_u32(live[0], t66[r], (*x4)[29][r])));
	let t67 = splat64(((x6.wrapping_add(408usize) as *const u32).read_unaligned() as i64) as u64);
	(*x4)[30] = R(core::array::from_fn(|r| vbslq_u32(live[0], t67[r], (*x4)[30][r])));
	let t68 = splat64(((x6.wrapping_add(420usize) as *const u32).read_unaligned() as i64) as u64);
	(*x4)[31] = R(core::array::from_fn(|r| vbslq_u32(live[0], t68[r], (*x4)[31][r])));
	let t69 = splat64(((x6.wrapping_add(424usize) as *const u32).read_unaligned() as i64) as u64);
	(*x4)[32] = R(core::array::from_fn(|r| vbslq_u32(live[0], t69[r], (*x4)[32][r])));
	let t70 = splat64(x6 as usize as u64);
	(*x4)[33] = R(core::array::from_fn(|r| vbslq_u32(live[0], t70[r], (*x4)[33][r])));
	let t71 = splat(x9);
	(*((*x4)[34].as_mut_ptr().add(0 * 1) as *mut R<1>)) = R([vbslq_u32(live[0], t71[0], (*((*x4)[34].as_mut_ptr().add(0 * 1) as *mut R<1>)).0[0])]);
	(*((*x4)[34].as_mut_ptr().add(1 * 1) as *mut R<1>)) = R([vbslq_u32(live[0], x3[0], (*((*x4)[34].as_mut_ptr().add(1 * 1) as *mut R<1>)).0[0])]);
	(*((*x4)[35].as_mut_ptr().add(0 * 1) as *mut R<1>)) = R([vbslq_u32(live[0], (*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0].0[0], (*((*x4)[35].as_mut_ptr().add(0 * 1) as *mut R<1>)).0[0])]);
	let t72 = iabd999a9a86e77a5(l, lid0, live, x9);
	let t73 = i6fb247a44eee1e74(l, lid0, live, x6, x9);
	let t74: R<1> = R([vmulq_u32(t2[0], x3[0])]);
	let t75 = splat(1u32);
	let t76: R<1> = R([vaddq_u32(t74[0], t75[0])]);
	let t77: R<1> = R([vmulq_u32(t6[0], t76[0])]);
	let t78 = splat(t72.wrapping_add(36u32.wrapping_mul(t73)));
	let t79: R<1> = R([vaddq_u32(t78[0], t77[0])]);
	let t80 = ix_on(live, t79);
	res = ld_u32(x6 as *const u8, t80, 1);
	return res;
}

/// `ch_reaches`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7fc969ddc5544bc4(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: u32) -> bool {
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
							let t16 = ib0a7c6ae4100817f(l, lid0, live, x0, x2, x9, x8);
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

/// `merge_open_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7ff8bccc1190d607(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let t15 = i25387e31e9d877d6(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 0i32 != 0);
	let t16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = i69f60da5feb217b2(l, lid0, splat(u32::MAX), t16, (t15.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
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
		let t30 = i9275b3101f096f32(l, lid0, live, (t15.as_ptr().wrapping_add(24usize) as *const *const u8).read_unaligned(), t29, (arg2.wrapping_add(16usize) as *const u32).read_unaligned(), x17.wrapping_add(432usize));
		if !(t30) {
			i8d932a5564efb227(l, lid0, live, t17.as_ptr(), 6u32);
			return;
		}
		let t31 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t32 = ibb398414e703c345(l, lid0, live, t17.as_ptr());
		let t33 = ice8caa1ae42aa2e5(l, lid0, live, t31, t15.as_ptr(), t32);
		ib7f17c693b772c4b(l, lid0, live, t15.as_ptr(), t17.as_ptr(), x17, t33.as_ptr(), 2u32, arg5);
		let t34 = i43961c6d73e6846f(l, lid0, live, arg5);
		if !(t34) {
			let t35 = i224b40db9777a11f(l, lid0, live, t15.as_ptr(), x17);
			ib37bb9af0327c48c(l, lid0, live, x17, t35.as_ptr(), arg5);
		}
		let t36 = i43961c6d73e6846f(l, lid0, live, arg5);
		if !(t36) {
			let t37 = i224b40db9777a11f(l, lid0, live, t15.as_ptr(), x17);
			i8112210e92a1cc94(l, lid0, live, t15.as_ptr(), x17, t37.as_ptr(), arg5);
		}
	}
}

/// `ic_bits`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i800022d4b7c7e079(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>) -> R<2> {
	let [mut x3, mut x4] = [Z1; 2];
	let [mut x5, mut x6] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = shr64(x1, 6u64 as u32);
	x3 = R([t0[0]]);
	let t1 = splat(63u32);
	x4 = R([vandq_u32(x1[0], t1[0])]);
	let t2 = splat(8u32);
	let t3: R<1> = R([vmulq_u32(t2[0], x3[0])]);
	let t4: R<1> = R([t3[0]]);
	let t5 = x0 + cat_w(t4, Z1);
	x5 = lda_u64(t5, live);
	let t6: R<1> = R([vmulq_u32(t2[0], x3[0])]);
	let t7: R<1> = R([vaddq_u32(t6[0], t2[0])]);
	let t8: R<1> = R([t7[0]]);
	let t9 = x0 + cat_w(t8, Z1);
	x6 = lda_u64(t9, live);
	let t10: R<1> = R([x4[0]]);
	let t11 = shrv64(x5, t10);
	let t12 = shl64(x6, 1u64 as u32);
	let t13: R<1> = R([vsubq_u32(t1[0], x4[0])]);
	let t14: R<1> = R([t13[0]]);
	let t15 = shlv64(t12, t14);
	let t16 = t11 | t15;
	res = t16 & x2;
	return res;
}

/// `rel_start`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i802454d4e888592b(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(8u64);
	res = lda_u32(t0, live);
	return res;
}

/// `wn_vbytes`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i805cc8f6f1776887(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 8u32.wrapping_add(8u32.wrapping_mul(x0.wrapping_add(1u32))).wrapping_add(8u32);
	return res;
}

/// `layer_kills`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i80bbb10da8387740(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<1>) -> R<1> {
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z1; 6];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = i8febe6eb7063e3f2(l, lid0, live, x0b, x0i, x1);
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
			let t9 = core::mem::transmute::<R<2>, [u32; 16]>(t6);
			let mut t10 = [0u32; 8];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = ie713fe6cb41d6eb5(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8);
				t10[j] = t12;
			}
			t7 = core::mem::transmute::<[u32; 8], R<1>>(t10);
		} else {
			t7 = i802454d4e888592b(l, lid0, live, t6);
		}
		let t13 = ix_on(live, t4);
		let t14 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t13, 80);
		let t15: R<2>;
		let t16 = bits(&live);
		if t16.count_ones() <= 2 {
			let t17 = core::mem::transmute::<R<2>, [u32; 16]>(t14);
			let t18 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let mut t19 = [0u32; 16];
			let mut t20 = t16;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = i3a417d984f1399d3(l, lid0, splat(u32::MAX), ((t17[8 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8, t18[j], 5u32);
				t19[j] = vgetq_lane_u32::<0>(t21[0]);
				t19[8 + j] = vgetq_lane_u32::<0>(t21[1]);
			}
			t15 = core::mem::transmute::<[u32; 16], R<2>>(t19);
		} else {
			let t22 = splat(5u32);
			t15 = i8662c43f4e55a1aa(l, lid0, live, t14, x3, t22);
		}
		let t23: R<1> = R([t15[0]]);
		x4 = R([vaddq_u32(t7[0], t23[0])]);
		let t24 = ix_on(live, t4);
		let t25 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t24, 80);
		let t26: R<2>;
		let t27 = bits(&live);
		if t27.count_ones() <= 2 {
			let t28 = core::mem::transmute::<R<2>, [u32; 16]>(t25);
			let t29 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let mut t30 = [0u32; 16];
			let mut t31 = t27;
			while t31 != 0 {
				let j = t31.trailing_zeros() as usize;
				t31 &= t31 - 1;
				let t32 = i3a417d984f1399d3(l, lid0, splat(u32::MAX), ((t28[8 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8, t29[j], 3u32);
				t30[j] = vgetq_lane_u32::<0>(t32[0]);
				t30[8 + j] = vgetq_lane_u32::<0>(t32[1]);
			}
			t26 = core::mem::transmute::<[u32; 16], R<2>>(t30);
		} else {
			let t33 = splat(3u32);
			t26 = i8662c43f4e55a1aa(l, lid0, live, t25, x3, t33);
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
			if7e9bece56f26c96(l, lid0, t34, t38, 1u32);
			let t39 = ix_on(t34, t4);
			let t40 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t39, 80);
			let t41: R<2>;
			let t42 = bits(&t34);
			if t42.count_ones() <= 2 {
				let t43 = core::mem::transmute::<R<2>, [u32; 16]>(t40);
				let t44 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
				let mut t45 = [0u32; 16];
				let mut t46 = t42;
				while t46 != 0 {
					let j = t46.trailing_zeros() as usize;
					t46 &= t46 - 1;
					let t47 = i3a417d984f1399d3(l, lid0, splat(u32::MAX), ((t43[8 + j] as u64) << 32 | t43[j] as u64) as usize as *const u8, t44[j], 1u32);
					t45[j] = vgetq_lane_u32::<0>(t47[0]);
					t45[8 + j] = vgetq_lane_u32::<0>(t47[1]);
				}
				t41 = core::mem::transmute::<[u32; 16], R<2>>(t45);
			} else {
				let t48 = splat(1u32);
				t41 = i8662c43f4e55a1aa(l, lid0, t34, t40, x8, t48);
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
				let t63 = core::mem::transmute::<R<2>, [u32; 16]>(t60);
				let t64 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
				let mut t65 = [0u32; 16];
				let mut t66 = t62;
				while t66 != 0 {
					let j = t66.trailing_zeros() as usize;
					t66 &= t66 - 1;
					let t67 = i3a417d984f1399d3(l, lid0, splat(u32::MAX), ((t63[8 + j] as u64) << 32 | t63[j] as u64) as usize as *const u8, t64[j], 1u32);
					t65[j] = vgetq_lane_u32::<0>(t67[0]);
					t65[8 + j] = vgetq_lane_u32::<0>(t67[1]);
				}
				t61 = core::mem::transmute::<[u32; 16], R<2>>(t65);
			} else {
				let t68 = splat(1u32);
				t61 = i8662c43f4e55a1aa(l, lid0, t57, t60, x6, t68);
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

/// `wv_bound`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i80c28ae0c4be5a04(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: *const u8, x8: u32, x9: R<1>, x10: u32) -> R<1> {
    let a0: *const u8 = (x6.wrapping_add(24usize) as *const *const u8).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: u32 = 0;
	let [mut x11, mut x13, mut x15, mut x16] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(x1 as usize as u64);
	x11 = ie3f59bb709e17b41(l, lid0, live, t0, x9);
	let t1 = i432ee795c44c84ee(l, lid0, live, x11);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	if any(&t2) {
		let t3 = splat64(0u64);
		let t4 = Z1;
		let t5 = i070fe46b8ae13ed8(l, lid0, t2, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x9, x10, t3, t4);
		res = R([vbslq_u32(t2[0], t5[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t6 = splat64(x2 as usize as u64);
		let t7 = splat64(x3 as usize as u64);
		let t8 = splat64(x4 as usize as u64);
		let t9 = iota(x8);
		let t10 = id85e75270821c834(l, lid0, live, arg0, x1, t6, t7, t8, x6, x7, t9);
		let t11: R<1>;
		let t12 = bits(&live);
		if t12.count_ones() <= 2 {
			let t13 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
			let mut t14 = [0u32; 8];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i3676fc6df2705439(l, lid0, x1, x7, x8.wrapping_add(j as u32), t13[j]);
				t14[j] = if t16 { u32::MAX } else { 0 };
			}
			t11 = core::mem::transmute::<[u32; 8], R<1>>(t14);
		} else {
			t11 = i3219960a3ffaeac8(l, lid0, live, x1, x7, x8, x9);
		}
		let t17: R<1> = R([vandq_u32(live[0], t11[0])]);
		if any(&t17) {
			let t18 = splat(3u32);
			let t19: R<1> = R([vceqq_u32(x11[0], t18[0])]);
			let t20 = splat(4u32);
			let t21: R<1> = R([vceqq_u32(x11[0], t20[0])]);
			let t22: R<1> = R([vorrq_u32(t19[0], t21[0])]);
			let t23: R<1> = R([vandq_u32(t17[0], t22[0])]);
			{
				let t24 = splat(1u32);
				res = R([vbslq_u32(t23[0], t24[0], res[0])]);
				live = R([vbicq_u32(live[0], t23[0])]);
			}
			let t25: R<1> = R([vandq_u32(t17[0], live[0])]);
			if any(&t25) {
				let t26 = splat(1u32);
				let t27: R<1> = R([vcneq_u32(x11[0], t26[0])]);
				let t28 = splat(2u32);
				let t29: R<1> = R([vcneq_u32(x11[0], t28[0])]);
				let t30: R<1> = R([vandq_u32(t27[0], t29[0])]);
				let t31: R<1> = R([vandq_u32(t25[0], t30[0])]);
				if any(&t31) {
					let t32 = splat64(0u64);
					let t33 = Z1;
					let t34 = i070fe46b8ae13ed8(l, lid0, t31, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x9, x10, t32, t33);
					res = R([vbslq_u32(t31[0], t34[0], res[0])]);
					live = R([vbicq_u32(live[0], t31[0])]);
				}
				let t35: R<1> = R([vandq_u32(t25[0], live[0])]);
				if any(&t35) {
					let t36: R<1>;
					let t37 = bits(&t35);
					if t37.count_ones() <= 2 {
						let mut t38 = [0u32; 8];
						let mut t39 = t37;
						while t39 != 0 {
							let j = t39.trailing_zeros() as usize;
							t39 &= t39 - 1;
							let t40 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), 1u32);
							t38[j] = t40;
						}
						t36 = core::mem::transmute::<[u32; 8], R<1>>(t38);
					} else {
						let t41 = splat64(x7 as usize as u64);
						t36 = i5eb6b67aede8ef98(l, lid0, t35, t41, t9, t26);
					}
					let t42 = ix_on(t35, t36);
					x13 = ld_u32(x7 as *const u8, t42, 1);
					let t43 = splat64(arg0 as usize as u64);
					let t44 = splat64(x2 as usize as u64);
					let t45 = splat64(x3 as usize as u64);
					let t46 = splat64(a0 as usize as u64);
					let t47 = i3a93a59dfc129fa1(l, lid0, t35, t43, t44, x13, t45, t46);
					let t48: R<2>;
					let t49 = bits(&t35);
					if t49.count_ones() <= 2 {
						let t50 = core::mem::transmute::<R<1>, [u32; 8]>(x13);
						let mut t51 = [0u32; 16];
						let mut t52 = t49;
						while t52 != 0 {
							let j = t52.trailing_zeros() as usize;
							t52 &= t52 - 1;
							let t53 = ia972730bb9d6a055(l, lid0, splat(u32::MAX), x2, t50[j]);
							let t54: u64 = t53 as u64;
							t51[j] = t54 as u32;
							t51[8 + j] = (t54 >> 32) as u32;
						}
						t48 = core::mem::transmute::<[u32; 16], R<2>>(t51);
					} else {
						let t55 = splat64(x2 as usize as u64);
						t48 = i075147a08bfd61a8(l, lid0, t35, t55, x13);
					}
					let t56 = iota(0u32);
					let t57: R<1> = R([vmulq_u32(t56[0], vdupq_n_u32(176))]);
					let t58: R<1> = R([vmulhiq_u32(t56[0], vdupq_n_u32(176))]);
					let t59 = cat_w(lo(t57), lo(t58));
					let t60 = splat64((t47.as_ptr() as *const u8) as usize as u64) + t59;
					let t61 = cat_w(lo(t60), hi(t60));
					let t62 = icbb389b614d801d3(l, lid0, t35, t10.as_ptr() as *const u8, 0u32, t61, t48, x9);
					res = R([vbslq_u32(t35[0], t62[0], res[0])]);
					live = R([vbicq_u32(live[0], t35[0])]);
				}
			}
		}
		if any(&live) {
			let t63 = splat(1u32);
			let t64: R<1> = R([vceqq_u32(x11[0], t63[0])]);
			let t65: R<1> = R([vandq_u32(live[0], t64[0])]);
			if any(&t65) {
				let t66 = i3a9db474bdacd568(l, lid0, t65, t10.as_ptr() as *const u8, 0u32, x9);
				res = R([vbslq_u32(t65[0], t66[0], res[0])]);
				live = R([vbicq_u32(live[0], t65[0])]);
			}
			if any(&live) {
				let t67 = splat(2u32);
				let t68: R<1> = R([vceqq_u32(x11[0], t67[0])]);
				let t69: R<1> = R([vandq_u32(live[0], t68[0])]);
				if any(&t69) {
					let t70 = Z1;
					x15 = t70;
					x16 = t70;
					let t71 = t10.as_ptr() as *const u8;
					let t72 = i728dbc0f2bb15a9a(l, lid0, t69, t71, 0u32, x9, &mut x15, &mut x16);
					res = R([vbslq_u32(t69[0], x15[0], res[0])]);
					live = R([vbicq_u32(live[0], t69[0])]);
				}
				if any(&live) {
					let t73 = splat(3u32);
					let t74: R<1> = R([vceqq_u32(x11[0], t73[0])]);
					let t75 = splat(4u32);
					let t76: R<1> = R([vceqq_u32(x11[0], t75[0])]);
					let t77: R<1> = R([vorrq_u32(t74[0], t76[0])]);
					let t78 = splat(10u32);
					let t79: R<1> = R([vceqq_u32(x11[0], t78[0])]);
					let t80: R<1> = R([vorrq_u32(t77[0], t79[0])]);
					let t81: R<1> = R([vandq_u32(live[0], t80[0])]);
					{
						res = R([vbslq_u32(t81[0], t63[0], res[0])]);
						live = R([vbicq_u32(live[0], t81[0])]);
					}
					if any(&live) {
						let t82 = splat64(0u64);
						let t83 = Z1;
						let t84 = i070fe46b8ae13ed8(l, lid0, live, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x9, x10, t82, t83);
						res = R([vbslq_u32(live[0], t84[0], res[0])]);
						live = R([vbicq_u32(live[0], live[0])]);
					}
				}
			}
		}
	}
	res
}

/// `i128_bottom`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i80c55c8148687ae7(l: &Launch, lid0: u32, k: R<1>) -> [u8; 16] {
	let mut x0_0: u64 = 0;
	let mut x0_8: i64 = 0;
	let mut live = k;
	let mut res: [u8; 16] = [0u8; 16];
	if !any(&live) { return res; }
	x0_0 = 0u64;
	x0_8 = (-9223372036854775807i64).wrapping_sub(1i64);
	let mut t0 = [0u8; 16];
	(t0.as_mut_ptr().add(0) as *mut u64).write_unaligned(x0_0);
	(t0.as_mut_ptr().add(8) as *mut i64).write_unaligned(x0_8);
	res = (t0.as_ptr() as *const [u8; 16]).read_unaligned();
	return res;
}

/// `cache_hash`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i80d297bd6c8e7a1c(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: u32, x2: &mut [R<1>; 4]) -> R<1> {
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = splat64(0u64);
	x4 = 0u32;
	loop {
		if !(x4 < x1) { break; }
		let t0 = (x4 as u64).wrapping_mul(4u64) as usize / 4;
		let t1: R<1> = R([(*x2)[t0][0]]);
		let t2 = shl64(cat_w(t1, Z1), (16u32.wrapping_mul(x4) as u64) as u32);
		x3 = x3 | t2;
		let t3 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t4: u64 = (x1 as u64).wrapping_shl(40u64 as u32);
	let t5 = splat(t4 as u32);
	let t6 = splat((t4 >> 32) as u32);
	let t7: R<1> = R([veorq_u32(x0[0], t5[0])]);
	let t8 = cat_w(t7, lo(t6));
	x5 = t8 * splat64(11400714819323198485u64);
	let t9 = x3 * splat64(14029467366897019727u64);
	x5 = x5 ^ t9;
	let t10 = shr64(x5, 29u64 as u32);
	x5 = x5 ^ t10;
	let t11 = shr64(x5, 32u64 as u32);
	res = R([t11[0]]);
	return res;
}

/// `parts_put`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i80ebbc824f838156(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: i64) {
	let mut live = k;
	if !any(&live) { return; }
	(x0.wrapping_add((336u32.wrapping_add(8u32.wrapping_mul(x1)) as u64) as usize) as *mut i64).write_unaligned(x2);
}

/// `wave_filter_scan_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i810a95d5a0b040c0(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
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
	let mut x23: *const u8 = core::ptr::null();
	let mut x24: *const u8 = core::ptr::null();
	let mut x25: *const u8 = core::ptr::null();
	let mut x26: u32 = 0;
	let mut x27: u32 = 0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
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
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = i6c8e98bfafafbb28(l, lid0, live, x12);
		x14 = 0u32;
		x15 = 0u32;
		x16 = 0u32;
		x17 = i0062eac0917f9572(l, lid0, live, x11);
		x18 = (arg2 as *const u32).read_unaligned();
		x19 = 0u32;
		't11: loop {
			if !(x19 < x13) { break; }
			't12: {
				let t13 = ida1ddee9d697f8f3(l, lid0, live, x12, x19, 3u32);
				x20 = (x12.wrapping_add((t13 as u64) as usize) as *const u32).read_unaligned();
				if (((x20).wrapping_shr((28u32) as u32)) != (5u32)) {
					break 't12;
				}
				let t14 = i6f91336f2336839a(l, lid0, live, x11, x12, x19, x18);
				if t14 {
					x15 = x15.wrapping_add(x20 & 268435455u32);
				} else {
					x14 = x14.wrapping_add(x20 & 268435455u32);
					let t15 = x16;
					x16 = x16.wrapping_add(1u32);
				}
			}
			let t16 = x19;
			x19 = x19.wrapping_add(1u32);
		}
		let t17: u32;
		if (((arg2.wrapping_add(4usize) as *const u32).read_unaligned()) != (0u32)) {
			t17 = 0u32;
		} else {
			let t18 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			t17 = i6c8e98bfafafbb28(l, lid0, live, t18);
		}
		x21 = t17;
		let t19 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x22 = i6c8e98bfafafbb28(l, lid0, live, t19);
		let t20: u64 = 384u32.wrapping_add(4u32.wrapping_mul(x17).wrapping_mul(x21.wrapping_add(x14))) as u64;
		let t21 = ia847df80af381a4b(l, lid0, live, arg5, 4u32, t20);
		if !(t21) {
			return;
		}
		let t22: u64 = 384u32.wrapping_add(4u32.wrapping_mul(x17).wrapping_mul(x22.wrapping_add(x15))) as u64;
		let t23 = ia847df80af381a4b(l, lid0, live, arg5, 7u32, t22);
		if !(t23) {
			return;
		}
		let t24 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(17u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		i0a3059b8b2135902(l, lid0, live, x11, x12, t24, x13, x18, 5u32);
		x23 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x24 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x25 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x26 = x21;
		x27 = x22;
		x28 = 0u32;
		't25: loop {
			if !(x28 < x13) { break; }
			't26: {
				let t27 = ida1ddee9d697f8f3(l, lid0, live, x12, x28, 3u32);
				x29 = (x12.wrapping_add((t27 as u64) as usize) as *const u32).read_unaligned();
				if (((x29).wrapping_shr((28u32) as u32)) != (5u32)) {
					break 't26;
				}
				let t28 = i6f91336f2336839a(l, lid0, live, x11, x12, x28, x18);
				if t28 {
					let t29 = ida1ddee9d697f8f3(l, lid0, live, x12, x28, 3u32);
					(x12.wrapping_add((t29 as u64) as usize) as *mut u32).write_unaligned(1342177280u32 | x27);
					x27 = x27.wrapping_add(x29 & 268435455u32);
				} else {
					let t30 = ida1ddee9d697f8f3(l, lid0, live, x12, x28, 3u32);
					(x12.wrapping_add((t30 as u64) as usize) as *mut u32).write_unaligned(1342177280u32 | x26);
					x26 = x26.wrapping_add(x29 & 268435455u32);
				}
			}
			let t31 = x28;
			x28 = x28.wrapping_add(1u32);
		}
		(x23.wrapping_add(320usize) as *mut u32).write_unaligned(x26);
		(x23.wrapping_add(324usize) as *mut u32).write_unaligned(x17);
		(x24.wrapping_add(320usize) as *mut u32).write_unaligned(x27);
		(x24.wrapping_add(324usize) as *mut u32).write_unaligned(x17);
		let mut t32: bool = 5u32 == 1u32;
		if !t32 {
			t32 = 5u32 == 2u32;
		}
		let mut t33: bool = t32;
		if !t33 {
			t33 = 5u32 == 3u32;
		}
		if t33 {
			(x25.wrapping_add(336usize) as *mut u64).write_unaligned((x25.wrapping_add(336usize) as *const u64).read_unaligned().wrapping_add(x16 as u64));
		}
	}
}

/// `ukl_popcount64`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i810d938260f55650(l: &Launch, lid0: u32, k: R<1>, x0: u64) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = ((x0 as u64).count_ones() as u64) as u32;
	return res;
}

/// `phase_bloom_open`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8112210e92a1cc94(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, arg5: *const u8) {
    let a0: u32 = (x2.wrapping_add(220usize) as *const u32).read_unaligned();
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let [mut x6, mut x7, mut x8] = [Z1; 3];
	let mut live = k;
	if !any(&live) { return; }
	x4 = 0u32;
	x5 = ic2fb3db72f4cba9e(l, lid0, live, (x0.wrapping_add(16usize) as *const *const u8).read_unaligned());
	let mut t0 = live;
	loop {
		let t1 = splat(if x4 < x5 { u32::MAX } else { 0 });
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		let t2: R<1>;
		let t3 = bits(&t0);
		if t3.count_ones() <= 2 {
			let mut t4 = [0u32; 8];
			let mut t5 = t3;
			while t5 != 0 {
				let j = t5.trailing_zeros() as usize;
				t5 &= t5 - 1;
				let t6 = i05d2dbd38ed457a9(l, lid0, splat(u32::MAX), a0);
				t4[j] = t6;
			}
			t2 = core::mem::transmute::<[u32; 8], R<1>>(t4);
		} else {
			let t7 = i05d2dbd38ed457a9(l, lid0, t0, a0);
			t2 = splat(t7);
		}
		x6 = t2;
		x7 = ifbf29e6a87ce9f48(l, lid0, t0, arg5, 1u32, 64u32, 64u32);
		let t8 = splat(8u32);
		let t9: R<1> = R([vmulq_u32(t8[0], x6[0])]);
		let t10 = splat(64u32);
		x8 = i54fb8c1b97ac96db(l, lid0, t0, arg5, 1u32, t9, t10);
		let t11 = splat(4294967295u32);
		let t12: R<1> = R([vceqq_u32(x7[0], t11[0])]);
		let t13: R<1> = R([vceqq_u32(x8[0], t11[0])]);
		let t14: R<1> = R([vorrq_u32(t12[0], t13[0])]);
		let t15: R<1> = R([vandq_u32(t0[0], t14[0])]);
		{
			live = R([vbicq_u32(live[0], t15[0])]);
		}
		let t16: R<1> = R([vandq_u32(t0[0], live[0])]);
		if any(&t16) {
			let t17 = bits(&t16);
			if t17.count_ones() <= 2 {
				let t18 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
				let t19 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
				let t20 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
				let mut t21 = t17;
				while t21 != 0 {
					let j = t21.trailing_zeros() as usize;
					t21 &= t21 - 1;
					i0dbf0ffad259971c(l, lid0, splat(u32::MAX), x1, t18[j], t19[j], t20[j], 8u32);
				}
			} else {
				i2fda202160dbcb07(l, lid0, t16, x1, x7, x8, x6, 8u32);
			}
			let t22: R<1>;
			let t23 = bits(&t16);
			if t23.count_ones() <= 2 {
				let mut t24 = [0u32; 8];
				let mut t25 = t23;
				while t25 != 0 {
					let j = t25.trailing_zeros() as usize;
					t25 &= t25 - 1;
					let t26 = i9868e50c257ca2a9(l, lid0, splat(u32::MAX), (x0.wrapping_add(16usize) as *const *const u8).read_unaligned(), x4);
					t24[j] = t26;
				}
				t22 = core::mem::transmute::<[u32; 8], R<1>>(t24);
			} else {
				let t27 = i9868e50c257ca2a9(l, lid0, t16, (x0.wrapping_add(16usize) as *const *const u8).read_unaligned(), x4);
				t22 = splat(t27);
			}
			let t28: R<1> = R([vmulq_u32(t8[0], t22[0])]);
			let t29 = splat(400u32);
			let t30: R<1> = R([vaddq_u32(t29[0], t28[0])]);
			let t31 = cat_w(lo(x7), Z1);
			let t32 = words1(t30);
			stj_u64(t16, t31, |j| (x1 as *mut u8).add(t32[j] as usize * 1));
		}
		let t33: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t34 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
}

/// `cache_is_key`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i811c2976aac694ba(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: *const u8) -> bool {
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let mut t0: bool = (x0.wrapping_add((x1 as u64) as usize) as *const u32).read_unaligned() != x2;
	if !t0 {
		t0 = (x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() != x3;
	}
	if t0 {
		res = 0i32 != 0;
		return res;
	}
	x5 = 0u32;
	't1: loop {
		if !(x5 < x3) { break; }
		let t2 = iedeb92724043aa38(l, lid0, live, x0, x1, x5);
		if ((t2) != ((x4.wrapping_add((((x5) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned())) {
			res = 0i32 != 0;
			return res;
		}
		let t3 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res = 1i32 != 0;
	return res;
}

/// `merge_header_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8121c0e569c48492(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i6399917cc34b4fba(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i6399917cc34b4fba(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `entry_col`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i812924939c0dbe85(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(8usize).wrapping_add((2u32.wrapping_mul(x1) as u64) as usize) as *const u16).read_unaligned() as u32;
	return res;
}

/// `wv_port`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8143e26f8c8c466a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32, x5: u32) -> R<1> {
	let mut x7: u32 = 0;
	let [mut x6, mut x8] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x6 = ia8d095ab2a57843c(l, lid0, live, x0, x1, x2, x3, x4, x5);
	let t0 = ida1ddee9d697f8f3(l, lid0, live, x2, x3, 0u32);
	x7 = i6c26bb9a131a7cc4(l, lid0, live, x0, (x2.wrapping_add((t0 as u64) as usize) as *const u32).read_unaligned(), x4);
	let t1 = ida1ddee9d697f8f3(l, lid0, live, x2, x3, 2u32);
	let mut t2 = splat(if ((x2.wrapping_add((t1 as u64) as usize) as *const u32).read_unaligned() as i32) < 0i32 { u32::MAX } else { 0 });
	if ((((((x2.wrapping_add(((t1) as u64) as usize) as *const u32).read_unaligned()) as i32)) < (0i32))) {
		let t3 = iead023011fedc7ff(l, lid0, live, x0, x1, x2, x3, x4);
		let t4 = splat(4294967295u32);
		t2 = R([vceqq_u32(t3[0], t4[0])]);
	}
	let t5: R<1> = R([vandq_u32(live[0], t2[0])]);
	let mut t6: R<1> = t2;
	if any(&t5) {
		let t7: R<1>;
		let t8 = bits(&t5);
		if t8.count_ones() <= 2 {
			let mut t9 = [0u32; 8];
			let mut t10 = t8;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = i5b157b12ed25e48f(l, lid0, splat(u32::MAX), x0, x7);
				t9[j] = if t11 { u32::MAX } else { 0 };
			}
			t7 = core::mem::transmute::<[u32; 8], R<1>>(t9);
		} else {
			let t12 = i5b157b12ed25e48f(l, lid0, t5, x0, x7);
			t7 = splat(if t12 { u32::MAX } else { 0 });
		}
		let t13: R<1> = R([vmvnq_u32(t7[0])]);
		t6 = R([vbslq_u32(t5[0], t13[0], t6[0])]);
	}
	let t14: R<1> = R([vandq_u32(live[0], t6[0])]);
	let mut t15: R<1> = t6;
	if any(&t14) {
		let t16: R<1>;
		let t17 = bits(&t14);
		if t17.count_ones() <= 2 {
			let mut t18 = [0u32; 8];
			let mut t19 = t17;
			while t19 != 0 {
				let j = t19.trailing_zeros() as usize;
				t19 &= t19 - 1;
				let t20 = ibd14fec1350702d3(l, lid0, splat(u32::MAX), x0, x7);
				t18[j] = if t20 { u32::MAX } else { 0 };
			}
			t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
		} else {
			let t21 = ibd14fec1350702d3(l, lid0, t14, x0, x7);
			t16 = splat(if t21 { u32::MAX } else { 0 });
		}
		let t22: R<1> = R([vmvnq_u32(t16[0])]);
		t15 = R([vbslq_u32(t14[0], t22[0], t15[0])]);
	}
	x8 = t15;
	let mut t23 = Z1;
	let t24: R<1> = R([vandq_u32(live[0], x8[0])]);
	let t25: R<1> = R([vbicq_u32(live[0], x8[0])]);
	{
		let t26 = splat(2147483648u32);
		t23 = R([vbslq_u32(t24[0], t26[0], t23[0])]);
	}
	{
		let t27 = Z1;
		t23 = R([vbslq_u32(t25[0], t27[0], t23[0])]);
	}
	res = R([vorrq_u32(x6[0], t23[0])]);
	return res;
}

/// `ukl_ld_window`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i814a10425bec4c3e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u64, x2: u32) -> u64 {
	let mut x3: *const u8 = core::ptr::null();
	let mut x4: u32 = 0;
	let mut x5: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	if !any(&live) { return res; }
	if ((x2) == (8u32)) {
		res = (x0.wrapping_add(x1 as usize) as *const u64).read_unaligned();
		return res;
	}
	if ((x2) == (4u32)) {
		res = (x0.wrapping_add(x1 as usize) as *const u32).read_unaligned() as u64;
		return res;
	}
	if ((x2) == (2u32)) {
		res = (x0.wrapping_add(x1 as usize) as *const u16).read_unaligned() as u64;
		return res;
	}
	if ((x2) == (1u32)) {
		res = (x0.wrapping_add(x1 as usize) as *const u8).read_unaligned() as u64;
		return res;
	}
	x3 = (x0.wrapping_add(x1 as usize) as usize).wrapping_sub((((((x0 as usize as u64).wrapping_add(x1) & 7u64) as u32) as u64) as u64 as usize as *const u8) as usize) as *const u8;
	x4 = (((x0 as usize as u64).wrapping_add(x1) & 7u64) as u32).wrapping_mul(8u32);
	x5 = (x3 as *const u64).read_unaligned().wrapping_shr((x4 as u64) as u32);
	let mut t0: bool = x4 != 0u32;
	if t0 {
		t0 = x4.wrapping_add(x2.wrapping_mul(8u32)) > 64u32;
	}
	let t1: u64;
	if t0 {
		t1 = x5 | (x3.wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u64).read_unaligned().wrapping_shl((64u32.wrapping_sub(x4) as u64) as u32);
	} else {
		t1 = x5;
	}
	res = t1;
	return res;
}

