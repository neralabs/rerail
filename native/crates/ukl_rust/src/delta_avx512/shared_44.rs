//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wv_xvalue`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id0b125a15ff3a8d7(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<2> {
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
		let t9 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(24u64 as usize) as *const u8, t8, 120);
		let t10 = ix_on(t6, t7);
		let t11 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t10, 120);
		let t12 = ix_on(t6, t7);
		let t13 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t12, 120);
		let t14 = ix_on(t6, t7);
		let t15 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t14, 120);
		let t16 = splat(4u32);
		let t17: R<1> = R([vaddq_u32(t16[0], x2[0])]);
		let t18: R<1>;
		let t19 = bits(&t6);
		if t19.count_ones() <= 2 {
			let t20 = core::mem::transmute::<R<2>, [u32; 32]>(t13);
			let t21 = core::mem::transmute::<R<1>, [u32; 16]>(t15);
			let t22 = core::mem::transmute::<R<1>, [u32; 16]>(t17);
			let mut t23 = [0u32; 16];
			let mut t24 = t19;
			while t24 != 0 {
				let j = t24.trailing_zeros() as usize;
				t24 &= t24 - 1;
				let t25 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t20[16 + j] as u64) << 32 | t20[j] as u64) as usize as *const u8, t21[j], t22[j]);
				t23[j] = t25;
			}
			t18 = core::mem::transmute::<[u32; 16], R<1>>(t23);
		} else {
			t18 = i5eb6b67aede8ef98(l, lid0, t6, t13, t15, t17);
		}
		let t26: R<1> = R([t18[0]]);
		let t27 = t11 + cat_w(t26, Z1);
		let t28 = lda_u32(t27, t6);
		let t29: R<1> = R([vaddq_u32(t28[0], x3[0])]);
		let t30: R<2>;
		let t31 = bits(&t6);
		if t31.count_ones() <= 2 {
			let t32 = core::mem::transmute::<R<2>, [u32; 32]>(t9);
			let t33 = core::mem::transmute::<R<1>, [u32; 16]>(t29);
			let mut t34 = [0u32; 32];
			let mut t35 = t31;
			while t35 != 0 {
				let j = t35.trailing_zeros() as usize;
				t35 &= t35 - 1;
				let t36 = i358eb926e38b5413(l, lid0, splat(u32::MAX), ((t32[16 + j] as u64) << 32 | t32[j] as u64) as usize as *const u8, t33[j]);
				let t37: u64 = t36 as u64;
				t34[j] = t37 as u32;
				t34[16 + j] = (t37 >> 32) as u32;
			}
			t30 = core::mem::transmute::<[u32; 32], R<2>>(t34);
		} else {
			t30 = i161679ae21517bdb(l, lid0, t6, t9, t29);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(t6[0], t30[r], res[r])));
		live = R([vbicq_u32(live[0], t6[0])]);
	}
	if any(&live) {
		let t38 = iota(x0i);
		let t39 = ix_on(live, t38);
		let t40 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t39, 120);
		let t41 = ix_on(live, t38);
		let t42 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t41, 120);
		let t43 = ix_on(live, t38);
		let t44 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t43, 120);
		let t45 = ix_on(live, t38);
		let t46 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t45, 120);
		let t47: R<1>;
		let t48 = bits(&live);
		if t48.count_ones() <= 2 {
			let t49 = core::mem::transmute::<R<2>, [u32; 32]>(t44);
			let t50 = core::mem::transmute::<R<1>, [u32; 16]>(t46);
			let mut t51 = [0u32; 16];
			let mut t52 = t48;
			while t52 != 0 {
				let j = t52.trailing_zeros() as usize;
				t52 &= t52 - 1;
				let t53 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t49[16 + j] as u64) << 32 | t49[j] as u64) as usize as *const u8, t50[j], 0u32);
				t51[j] = t53;
			}
			t47 = core::mem::transmute::<[u32; 16], R<1>>(t51);
		} else {
			let t54 = Z1;
			t47 = i5eb6b67aede8ef98(l, lid0, live, t44, t46, t54);
		}
		let t55: R<1> = R([t47[0]]);
		let t56 = t42 + cat_w(t55, Z1);
		let t57 = lda_u32(t56, live);
		let t58: R<1>;
		let t59 = bits(&live);
		if t59.count_ones() <= 2 {
			let t60 = core::mem::transmute::<R<2>, [u32; 32]>(t40);
			let t61 = core::mem::transmute::<R<1>, [u32; 16]>(t57);
			let t62 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t63 = [0u32; 16];
			let mut t64 = t59;
			while t64 != 0 {
				let j = t64.trailing_zeros() as usize;
				t64 &= t64 - 1;
				let t65 = i9dffd2ab33210322(l, lid0, splat(u32::MAX), ((t60[16 + j] as u64) << 32 | t60[j] as u64) as usize as *const u8, t61[j], t62[j]);
				t63[j] = t65;
			}
			t58 = core::mem::transmute::<[u32; 16], R<1>>(t63);
		} else {
			t58 = i21bfdb6cd051c4a6(l, lid0, live, t40, t57, x2);
		}
		x4 = t58;
		let t66 = ix_on(live, t38);
		let t67 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t66, 120);
		let t68 = ix_on(live, t38);
		let t69 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t68, 120);
		let t70: R<1>;
		let t71 = bits(&live);
		if t71.count_ones() <= 2 {
			let t72 = core::mem::transmute::<R<2>, [u32; 32]>(t69);
			let t73 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
			let mut t74 = [0u32; 16];
			let mut t75 = t71;
			while t75 != 0 {
				let j = t75.trailing_zeros() as usize;
				t75 &= t75 - 1;
				let t76 = i45f0b33370fd0a0b(l, lid0, splat(u32::MAX), ((t72[16 + j] as u64) << 32 | t72[j] as u64) as usize as *const u8, t73[j]);
				t74[j] = t76;
			}
			t70 = core::mem::transmute::<[u32; 16], R<1>>(t74);
		} else {
			t70 = i7c06c1558ed043dc(l, lid0, live, t69, x4);
		}
		let t77: R<1>;
		let t78 = bits(&live);
		if t78.count_ones() <= 2 {
			let t79 = core::mem::transmute::<R<2>, [u32; 32]>(t67);
			let t80 = core::mem::transmute::<R<1>, [u32; 16]>(t70);
			let mut t81 = [0u32; 16];
			let mut t82 = t78;
			while t82 != 0 {
				let j = t82.trailing_zeros() as usize;
				t82 &= t82 - 1;
				let t83 = ia84cdeba6a5c086c(l, lid0, splat(u32::MAX), ((t79[16 + j] as u64) << 32 | t79[j] as u64) as usize as *const u8, t80[j]);
				t81[j] = vgetq_lane_u32::<0>(t83[0]);
			}
			t77 = core::mem::transmute::<[u32; 16], R<1>>(t81);
		} else {
			t77 = id498eff907f92423(l, lid0, live, t67, t70);
		}
		x5 = t77;
		let t84 = ix_on(live, t38);
		let t85 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t84, 120);
		let t86: R<1>;
		let t87 = bits(&live);
		if t87.count_ones() <= 2 {
			let t88 = core::mem::transmute::<R<2>, [u32; 32]>(t85);
			let t89 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
			let mut t90 = [0u32; 16];
			let mut t91 = t87;
			while t91 != 0 {
				let j = t91.trailing_zeros() as usize;
				t91 &= t91 - 1;
				let t92 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t88[16 + j] as u64) << 32 | t88[j] as u64) as usize as *const u8, t89[j]);
				t90[j] = t92;
			}
			t86 = core::mem::transmute::<[u32; 16], R<1>>(t90);
		} else {
			t86 = i4e7f85ed6c92bde8(l, lid0, live, t85, x4);
		}
		let t93 = splat(2u32);
		let t94: R<1> = R([vceqq_u32(t86[0], t93[0])]);
		let mut t95 = Z1;
		let t96: R<1> = R([vandq_u32(live[0], t94[0])]);
		let t97: R<1> = R([vbicq_u32(live[0], t94[0])]);
		if any(&t96) {
			let t98 = ix_on(t96, t38);
			let t99 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t98, 120);
			let t100: R<1>;
			let t101 = bits(&t96);
			if t101.count_ones() <= 2 {
				let t102 = core::mem::transmute::<R<2>, [u32; 32]>(t99);
				let t103 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
				let mut t104 = [0u32; 16];
				let mut t105 = t101;
				while t105 != 0 {
					let j = t105.trailing_zeros() as usize;
					t105 &= t105 - 1;
					let t106: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
					let t107 = i9485cf7ab08bfcc9(l, lid0, splat(u32::MAX), ((t102[16 + j] as u64) << 32 | t102[j] as u64) as usize as *const u8, t106, t103[j]);
					t104[j] = t107;
				}
				t100 = core::mem::transmute::<[u32; 16], R<1>>(t104);
			} else {
				t100 = ia4ee76a0e62a3888(l, lid0, t96, t99, x0b.wrapping_add(40u64 as usize), x0i, x5);
			}
			t95 = R([vbslq_u32(t96[0], t100[0], t95[0])]);
		}
		{
			let t108 = splat(4294967295u32);
			t95 = R([vbslq_u32(t97[0], t108[0], t95[0])]);
		}
		x6 = t95;
		let t109 = splat(4294967295u32);
		let t110: R<1> = R([vcneq_u32(x6[0], t109[0])]);
		let t111: R<1> = R([vandq_u32(live[0], t110[0])]);
		if any(&t111) {
			let t112 = ix_on(t111, t38);
			let t113 = ld_u64(x0b as *const u8, t112, 120);
			let t114: R<2>;
			let t115 = bits(&t111);
			if t115.count_ones() <= 2 {
				let t116 = core::mem::transmute::<R<2>, [u32; 32]>(t113);
				let t117 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
				let mut t118 = [0u32; 32];
				let mut t119 = t115;
				while t119 != 0 {
					let j = t119.trailing_zeros() as usize;
					t119 &= t119 - 1;
					let t120: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
					let t121 = ic7abe6beb690d881(l, lid0, splat(u32::MAX), ((t116[16 + j] as u64) << 32 | t116[j] as u64) as usize as *const u8, t120, t117[j]);
					let t122: u64 = t121 as usize as u64;
					t118[j] = t122 as u32;
					t118[16 + j] = (t122 >> 32) as u32;
				}
				t114 = core::mem::transmute::<[u32; 32], R<2>>(t118);
			} else {
				t114 = ib9ff796d2a6b1dca(l, lid0, t111, t113, x0b.wrapping_add(40u64 as usize), x0i, x6);
			}
			let t123 = ix_on(t111, t38);
			let t124 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t123, 120);
			let t125 = ix_on(t111, t38);
			let t126 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t125, 120);
			let t127 = ix_on(t111, t38);
			let t128 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t127, 120);
			let t129 = splat(4u32);
			let t130: R<1> = R([vaddq_u32(t129[0], x2[0])]);
			let t131: R<1>;
			let t132 = bits(&t111);
			if t132.count_ones() <= 2 {
				let t133 = core::mem::transmute::<R<2>, [u32; 32]>(t126);
				let t134 = core::mem::transmute::<R<1>, [u32; 16]>(t128);
				let t135 = core::mem::transmute::<R<1>, [u32; 16]>(t130);
				let mut t136 = [0u32; 16];
				let mut t137 = t132;
				while t137 != 0 {
					let j = t137.trailing_zeros() as usize;
					t137 &= t137 - 1;
					let t138 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t133[16 + j] as u64) << 32 | t133[j] as u64) as usize as *const u8, t134[j], t135[j]);
					t136[j] = t138;
				}
				t131 = core::mem::transmute::<[u32; 16], R<1>>(t136);
			} else {
				t131 = i5eb6b67aede8ef98(l, lid0, t111, t126, t128, t130);
			}
			let t139: R<1> = R([t131[0]]);
			let t140 = t124 + cat_w(t139, Z1);
			let t141 = lda_u32(t140, t111);
			let t142: R<2>;
			let t143 = bits(&t111);
			if t143.count_ones() <= 2 {
				let t144 = core::mem::transmute::<R<2>, [u32; 32]>(t114);
				let t145 = core::mem::transmute::<R<1>, [u32; 16]>(t141);
				let t146 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
				let mut t147 = [0u32; 32];
				let mut t148 = t143;
				while t148 != 0 {
					let j = t148.trailing_zeros() as usize;
					t148 &= t148 - 1;
					let t149 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t144[16 + j] as u64) << 32 | t144[j] as u64) as usize as *const u8, t145[j], t146[j]);
					let t150: u64 = t149 as u64;
					t147[j] = t150 as u32;
					t147[16 + j] = (t150 >> 32) as u32;
				}
				t142 = core::mem::transmute::<[u32; 32], R<2>>(t147);
			} else {
				t142 = ida10d64194e4ab8c(l, lid0, t111, t114, t141, x3);
			}
			res = R(core::array::from_fn(|r| vbslq_u32(t111[0], t142[r], res[r])));
			live = R([vbicq_u32(live[0], t111[0])]);
		}
		if any(&live) {
			let t151 = ix_on(live, t38);
			let t152 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t151, 120);
			let t153 = ix_on(live, t38);
			let t154 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t153, 120);
			let t155 = ix_on(live, t38);
			let t156 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t155, 120);
			let t157: R<1>;
			let t158 = bits(&live);
			if t158.count_ones() <= 2 {
				let t159 = core::mem::transmute::<R<2>, [u32; 32]>(t154);
				let t160 = core::mem::transmute::<R<1>, [u32; 16]>(t156);
				let mut t161 = [0u32; 16];
				let mut t162 = t158;
				while t162 != 0 {
					let j = t162.trailing_zeros() as usize;
					t162 &= t162 - 1;
					let t163 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t159[16 + j] as u64) << 32 | t159[j] as u64) as usize as *const u8, t160[j], 2u32);
					t161[j] = t163;
				}
				t157 = core::mem::transmute::<[u32; 16], R<1>>(t161);
			} else {
				t157 = i5eb6b67aede8ef98(l, lid0, live, t154, t156, t93);
			}
			let t164: R<1> = R([t157[0]]);
			let t165 = t152 + cat_w(t164, Z1);
			x7 = lda_u32(t165, live);
			let t166 = ix_on(live, t38);
			let t167 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t166, 120);
			let t168: R<1>;
			let t169 = bits(&live);
			if t169.count_ones() <= 2 {
				let t170 = core::mem::transmute::<R<2>, [u32; 32]>(t167);
				let t171 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
				let mut t172 = [0u32; 16];
				let mut t173 = t169;
				while t173 != 0 {
					let j = t173.trailing_zeros() as usize;
					t173 &= t173 - 1;
					let t174 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t170[16 + j] as u64) << 32 | t170[j] as u64) as usize as *const u8, t171[j]);
					t172[j] = t174;
				}
				t168 = core::mem::transmute::<[u32; 16], R<1>>(t172);
			} else {
				t168 = i4e7f85ed6c92bde8(l, lid0, live, t167, x4);
			}
			let t175: R<1> = R([vceqq_u32(t168[0], t93[0])]);
			let t176: R<1> = R([vandq_u32(live[0], t175[0])]);
			let mut t177: R<1> = t175;
			if any(&t176) {
				let t178 = ix_on(t176, t38);
				let t179 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t178, 120);
				let t180: R<1>;
				let t181 = bits(&t176);
				if t181.count_ones() <= 2 {
					let t182 = core::mem::transmute::<R<2>, [u32; 32]>(t179);
					let t183 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
					let mut t184 = [0u32; 16];
					let mut t185 = t181;
					while t185 != 0 {
						let j = t185.trailing_zeros() as usize;
						t185 &= t185 - 1;
						let t186 = ia7b8c25dc87fa410(l, lid0, splat(u32::MAX), ((t182[16 + j] as u64) << 32 | t182[j] as u64) as usize as *const u8, t183[j]);
						t184[j] = if t186 { u32::MAX } else { 0 };
					}
					t180 = core::mem::transmute::<[u32; 16], R<1>>(t184);
				} else {
					t180 = i9b718872bf565273(l, lid0, t176, t179, x4);
				}
				t177 = R([vbslq_u32(t176[0], t180[0], t177[0])]);
			}
			let t187: R<1> = R([vandq_u32(live[0], t177[0])]);
			{
				let t188: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x7[0])))]);
				x7 = R([vbslq_u32(t187[0], t188[0], x7[0])]);
			}
			let t189 = ix_on(live, t38);
			let t190 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t189, 120);
			let t191 = ix_on(live, t38);
			let t192 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t191, 120);
			let t193 = ix_on(live, t38);
			let t194 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t193, 120);
			let t195 = splat(4u32);
			let t196: R<1> = R([vaddq_u32(t195[0], x2[0])]);
			let t197: R<1>;
			let t198 = bits(&live);
			if t198.count_ones() <= 2 {
				let t199 = core::mem::transmute::<R<2>, [u32; 32]>(t192);
				let t200 = core::mem::transmute::<R<1>, [u32; 16]>(t194);
				let t201 = core::mem::transmute::<R<1>, [u32; 16]>(t196);
				let mut t202 = [0u32; 16];
				let mut t203 = t198;
				while t203 != 0 {
					let j = t203.trailing_zeros() as usize;
					t203 &= t203 - 1;
					let t204 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t199[16 + j] as u64) << 32 | t199[j] as u64) as usize as *const u8, t200[j], t201[j]);
					t202[j] = t204;
				}
				t197 = core::mem::transmute::<[u32; 16], R<1>>(t202);
			} else {
				t197 = i5eb6b67aede8ef98(l, lid0, live, t192, t194, t196);
			}
			let t205: R<1> = R([t197[0]]);
			let t206 = t190 + cat_w(t205, Z1);
			x8 = lda_u32(t206, live);
			let t207 = ix_on(live, t38);
			let t208 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t207, 120);
			let t209: R<1>;
			let t210 = bits(&live);
			if t210.count_ones() <= 2 {
				let t211 = core::mem::transmute::<R<2>, [u32; 32]>(t208);
				let t212 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
				let mut t213 = [0u32; 16];
				let mut t214 = t210;
				while t214 != 0 {
					let j = t214.trailing_zeros() as usize;
					t214 &= t214 - 1;
					let t215: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
					let t216 = i621bfe29fa52caec(l, lid0, splat(u32::MAX), ((t211[16 + j] as u64) << 32 | t211[j] as u64) as usize as *const u8, t215, t212[j]);
					t213[j] = t216;
				}
				t209 = core::mem::transmute::<[u32; 16], R<1>>(t213);
			} else {
				t209 = i67450eabfa9fb49f(l, lid0, live, t208, x0b.wrapping_add(40u64 as usize), x0i, x5);
			}
			x9 = t209;
			let t217 = splat(2147483648u32);
			let t218: R<1> = R([vandq_u32(x8[0], t217[0])]);
			let t219 = Z1;
			let t220: R<1> = R([vcneq_u32(t218[0], t219[0])]);
			let t221: R<1> = R([vcneq_u32(x9[0], t109[0])]);
			let t222: R<1> = R([vandq_u32(t220[0], t221[0])]);
			let t223: R<1> = R([vandq_u32(live[0], t222[0])]);
			if any(&t223) {
				let t224 = ix_on(t223, t38);
				let t225 = ld_u64(x0b as *const u8, t224, 120);
				let t226: R<2>;
				let t227 = bits(&t223);
				if t227.count_ones() <= 2 {
					let t228 = core::mem::transmute::<R<2>, [u32; 32]>(t225);
					let t229 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
					let t230 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
					let t231 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
					let mut t232 = [0u32; 32];
					let mut t233 = t227;
					while t233 != 0 {
						let j = t233.trailing_zeros() as usize;
						t233 &= t233 - 1;
						let t234: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
						let t235 = i303338d114a2f49b(l, lid0, splat(u32::MAX), ((t228[16 + j] as u64) << 32 | t228[j] as u64) as usize as *const u8, t234, t229[j], t230[j], t231[j]);
						let t236: u64 = t235 as u64;
						t232[j] = t236 as u32;
						t232[16 + j] = (t236 >> 32) as u32;
					}
					t226 = core::mem::transmute::<[u32; 32], R<2>>(t232);
				} else {
					t226 = if796bf8a4b5ebf82(l, lid0, t223, t225, x0b.wrapping_add(40u64 as usize), x0i, x9, x8, x3);
				}
				res = R(core::array::from_fn(|r| vbslq_u32(t223[0], t226[r], res[r])));
				live = R([vbicq_u32(live[0], t223[0])]);
			}
			if any(&live) {
				let t237 = ix_on(live, t38);
				let t238 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t237, 120);
				let t239: R<1>;
				let t240 = bits(&live);
				if t240.count_ones() <= 2 {
					let t241 = core::mem::transmute::<R<2>, [u32; 32]>(t238);
					let t242 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
					let mut t243 = [0u32; 16];
					let mut t244 = t240;
					while t244 != 0 {
						let j = t244.trailing_zeros() as usize;
						t244 &= t244 - 1;
						let t245 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t241[16 + j] as u64) << 32 | t241[j] as u64) as usize as *const u8, t242[j]);
						t243[j] = t245;
					}
					t239 = core::mem::transmute::<[u32; 16], R<1>>(t243);
				} else {
					t239 = i4e7f85ed6c92bde8(l, lid0, live, t238, x4);
				}
				let t246: R<1>;
				let t247 = bits(&live);
				if t247.count_ones() <= 2 {
					let t248 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
					let t249 = core::mem::transmute::<R<1>, [u32; 16]>(t239);
					let t250 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
					let mut t251 = [0u32; 16];
					let mut t252 = t247;
					while t252 != 0 {
						let j = t252.trailing_zeros() as usize;
						t252 &= t252 - 1;
						let t253 = i754bee682957cf06(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t248[j], t249[j], t250[j] as i32);
						t251[j] = t253;
					}
					t246 = core::mem::transmute::<[u32; 16], R<1>>(t251);
				} else {
					t246 = i8a70d4d3166e613b(l, lid0, live, x0b, x0i, x5, t239, x7);
				}
				x10 = t246;
				let t254 = ix_on(live, t38);
				let t255 = ld_u64(x0b as *const u8, t254, 120);
				let t256 = ix_on(live, t38);
				let t257 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t256, 120);
				let t258 = i2e3505a29f6b1e0a(l, lid0, live, t255, t257, x5, x10, x8, x3);
				res = R(core::array::from_fn(|r| vbslq_u32(live[0], t258[r], res[r])));
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `wv_below`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id0e1e64fd7711eec(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32) {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(40usize).wrapping_add(48usize) as *const u32).read_unaligned();
	let mut live = splat(u32::MAX);
	let mut t0: bool = x3 != 4294967295u32;
	if t0 {
		t0 = i007c3db79376a3eb(l, lid0, splat(u32::MAX), x0.wrapping_add(40usize));
	}
	if t0 {
		let t1 = i096e30986a79374c(l, lid0, splat(u32::MAX), a0, x2, 1u32);
		i3ceeef90e12ee1bb(l, lid0, x1, t1.wrapping_sub(1u32), (a1 as i64).wrapping_add(1i64));
	}
}

/// `delta_net_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id11e8c81a2e6e6b9(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: *const u8, x2: R<1>) -> R<1> {
    let a0: u32 = (x1.wrapping_add(56usize) as *const u32).read_unaligned();
	let mut x4: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x9] = [Z1; 4];
	let [mut x3, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = splat64(2611923443488327891u64);
	x4 = 0u32;
	loop {
		if !(x4 < a0) { break; }
		let t0 = splat(x4);
		let t1 = i3a009b85300785f3(l, lid0, live, x1, x2, t0);
		let t2 = splat64(0u64);
		x3 = i9746db4fcee249a6(l, lid0, live, t2, 0u32, x3, t1);
		let t3 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t4 = splat64(0u64);
	let t5 = splat64(24301u64);
	x3 = i9746db4fcee249a6(l, lid0, live, t4, 0u32, x3, t5);
	let t6 = iota(x0i);
	let t7 = ix_on(live, t6);
	let t8 = ld_u64(x0b as *const u8, t7, 80);
	x5 = i57147dbb4485bbdb(l, lid0, live, t8);
	let t9 = addrs_w(x5, live);
	let t10 = ix_on(live, t6);
	let t11 = ld_u64(x0b as *const u8, t10, 80);
	let t12 = t11 + splat64(632u64);
	x6 = lda_u32(t12, live);
	let t13: R<1> = R([x3[0]]);
	x7 = R([vandq_u32(t13[0], x6[0])]);
	let mut t14 = live;
	loop {
		let t15 = splat(if true { u32::MAX } else { 0 });
		t14 = R([vandq_u32(t14[0], t15[0])]);
		if !any(&t14) { break; }
		let t16: R<1> = R([vshlq_n_u32::<2>(x7[0])]);
		let t17: R<1> = R([vshrq_n_u32::<30>(x7[0])]);
		let t18 = cat_w(t16, t17);
		let t19 = x5 + t18;
		let t20: R<1>;
		let t21 = bits(&t14);
		if t21.count_ones() <= 2 {
			let t22 = core::mem::transmute::<R<2>, [u32; 32]>(t19);
			let mut t23 = [0u32; 16];
			let mut t24 = t21;
			while t24 != 0 {
				let j = t24.trailing_zeros() as usize;
				t24 &= t24 - 1;
				let t25 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t22[16 + j] as u64) << 32 | t22[j] as u64) as u64 as usize as *const u8);
				t23[j] = t25;
			}
			t20 = core::mem::transmute::<[u32; 16], R<1>>(t23);
		} else {
			t20 = i37864869d0862691(l, lid0, t14, t19);
		}
		x8 = t20;
		let t26 = Z1;
		let t27: R<1> = R([vceqq_u32(x8[0], t26[0])]);
		let t28: R<1> = R([vandq_u32(t14[0], t27[0])]);
		{
			let t29 = splat(0i32 as u32);
			res = R([vbslq_u32(t28[0], t29[0], res[0])]);
			live = R([vbicq_u32(live[0], t28[0])]);
		}
		let t30: R<1> = R([vandq_u32(t14[0], live[0])]);
		if any(&t30) {
			x9 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			x10 = 0u32;
			let mut t31 = t30;
			loop {
				let t32: R<1> = R([vandq_u32(vdupq_n_u32(if x10 < a0 { u32::MAX } else { 0 }), x9[0])]);
				t31 = R([vandq_u32(t31[0], t32[0])]);
				if !any(&t31) { break; }
				let t33 = ix_on(t31, t6);
				let t34 = ld_u64(x0b as *const u8, t33, 80);
				let t35 = splat(1u32);
				let t36: R<1> = R([vsubq_u32(x8[0], t35[0])]);
				let t37: R<2>;
				let t38 = bits(&t31);
				if t38.count_ones() <= 2 {
					let t39 = core::mem::transmute::<R<2>, [u32; 32]>(t34);
					let t40 = core::mem::transmute::<R<1>, [u32; 16]>(t36);
					let mut t41 = [0u32; 32];
					let mut t42 = t38;
					while t42 != 0 {
						let j = t42.trailing_zeros() as usize;
						t42 &= t42 - 1;
						let t43 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t39[16 + j] as u64) << 32 | t39[j] as u64) as usize as *const u8, t40[j], x10);
						let t44: u64 = t43 as u64;
						t41[j] = t44 as u32;
						t41[16 + j] = (t44 >> 32) as u32;
					}
					t37 = core::mem::transmute::<[u32; 32], R<2>>(t41);
				} else {
					let t45 = splat(x10);
					t37 = ida10d64194e4ab8c(l, lid0, t31, t34, t36, t45);
				}
				let t46 = splat(x10);
				let t47 = i3a009b85300785f3(l, lid0, t31, x1, x2, t46);
				let t48 = eq64(t37, t47);
				x9 = R([vbslq_u32(t31[0], t48[0], x9[0])]);
				let t49: R<1> = R([vandq_u32(t31[0], live[0])]);
				let t50 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			let t51: R<1> = R([vandq_u32(t30[0], x9[0])]);
			if any(&t51) {
				let t52 = ix_on(t51, t6);
				let t53 = ld_u64(x0b as *const u8, t52, 80);
				let t54: R<1>;
				let t55 = bits(&t51);
				if t55.count_ones() <= 2 {
					let t56 = core::mem::transmute::<R<2>, [u32; 32]>(t53);
					let t57 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
					let mut t58 = [0u32; 16];
					let mut t59 = t55;
					while t59 != 0 {
						let j = t59.trailing_zeros() as usize;
						t59 &= t59 - 1;
						let t60 = i97e47de068cd17ae(l, lid0, splat(u32::MAX), ((t56[16 + j] as u64) << 32 | t56[j] as u64) as usize as *const u8, t57[j]);
						t58[j] = t60 as u32;
					}
					t54 = core::mem::transmute::<[u32; 16], R<1>>(t58);
				} else {
					t54 = icf1759c879d72208(l, lid0, t51, t53, x7);
				}
				res = R([vbslq_u32(t51[0], t54[0], res[0])]);
				live = R([vbicq_u32(live[0], t51[0])]);
			}
		}
		let t61: R<1> = R([vandq_u32(t14[0], live[0])]);
		let t62 = splat(1u32);
		let t63: R<1> = R([vaddq_u32(x7[0], t62[0])]);
		x7 = R([vandq_u32(t63[0], x6[0])]);
		t14 = R([vandq_u32(t14[0], live[0])]);
	}
	res
}

/// `po_rows_free`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id1292c4e56443e07(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<1>, x3: R<2>) -> R<1> {
	let mut x4: u32 = 0;
	let mut x5 = Z1;
	let mut x6 = Z2;
	let mut live = k;
	let mut res = Z1;
	x4 = 2u32;
	x5 = ifbbc87708bebc75e(l, lid0, live, x0, x1b, x1i, x2);
	let mut t0 = live;
	loop {
		let t1 = splat(x4);
		let t2: R<1> = R([vcltq_u32(t1[0], x5[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		x6 = splat64(0i64 as u64);
		let t3 = i537ac7fdc85f3e5d(l, lid0, t0, x0, x1b, x1i, x2, x4, &mut x6);
		let t4 = splat(1u32);
		let t5: R<1> = R([vceqq_u32(t3[0], t4[0])]);
		let t6: R<1> = R([vandq_u32(t0[0], t5[0])]);
		let mut t7: R<1> = t5;
		if any(&t6) {
			let t8 = i37daf5c3e6c4e7ed(l, lid0, t6, x0, x1b, x1i, x6, x3);
			let t9: R<1> = R([vmvnq_u32(t8[0])]);
			t7 = R([vbslq_u32(t6[0], t9[0], t7[0])]);
		}
		let t10: R<1> = R([vandq_u32(t0[0], t7[0])]);
		{
			let t11 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t10[0], t11[0], res[0])]);
			live = R([vbicq_u32(live[0], t10[0])]);
		}
		let t12: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t13 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t14 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t14[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `wv_row_hash`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id138762ac0f1694b(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: R<1>, x8: R<1>, x9: R<1>) -> R<1> {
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
			let t4 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
			let mut t5 = [0u32; 16];
			let mut t6 = t3;
			while t6 != 0 {
				let j = t6.trailing_zeros() as usize;
				t6 &= t6 - 1;
				let t7 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), x1, t4[j]);
				t5[j] = t7;
			}
			t2 = core::mem::transmute::<[u32; 16], R<1>>(t5);
		} else {
			let t8 = splat64(x1 as usize as u64);
			t2 = i6b371e870e33c626(l, lid0, t1, t8, x8);
		}
		let t9 = splat(x11);
		let t10: R<1> = R([vcltq_u32(t9[0], t2[0])]);
		t1 = R([vandq_u32(t1[0], t10[0])]);
		if !any(&t1) { break; }
		x12 = ic5a9280e3097c76d(l, lid0, t1, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x11);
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

/// `fx_hi`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id13d1be244013cc4(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i2c74bbbd1347262e(l, lid0, live, x0b, x0i, x1);
	let t1 = ie4f68b8f1cf223b4(l, lid0, live, x0b, x0i);
	let mut t2 = Z1;
	let t3: R<1> = R([vandq_u32(live[0], t1[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], t1[0])]);
	if any(&t3) {
		let t5 = iota(x0i);
		let t6 = ix_on(t3, t5);
		let t7 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t6, 120);
		let t8 = splat(4u32);
		let t9: R<1> = R([vmulq_u32(t8[0], x1[0])]);
		let t10 = splat(448u32);
		let t11: R<1> = R([vaddq_u32(t10[0], t9[0])]);
		let t12: R<1> = R([t11[0]]);
		let t13 = t7 + cat_w(t12, Z1);
		let t14 = lda_u32(t13, t3);
		t2 = R([vbslq_u32(t3[0], t14[0], t2[0])]);
	}
	{
		let t15 = Z1;
		t2 = R([vbslq_u32(t4[0], t15[0], t2[0])]);
	}
	res = R([vsubq_u32(t0[0], t2[0])]);
	return res;
}

/// `one_level`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id1bf4dfdd956fc85(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: u32) -> R<1> {
	let mut x9 = [[0u8; 200]; 16];
	let [mut x3, mut x4, mut x5, mut x6, mut x8, mut x10, mut x12, mut x13] = [Z1; 8];
	let [mut x7, mut x11] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i54ce8d1602b191d5(l, lid0, live, x0b, x0i);
	let t1 = splat(1u32);
	x3 = R([vsubq_u32(t0[0], t1[0])]);
	let t2 = iota(x1i);
	let t3 = ix_on(live, t2);
	let t4 = ld_u64(x1b as *const u8, t3, 64);
	let t5 = ix_on(live, t2);
	let t6 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t5, 64);
	let t7: R<1> = R([vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
	let t8: R<1> = R([vaddq_u32(t6[0], t7[0])]);
	let t9: R<1> = R([t8[0]]);
	let t10 = t4 + cat_w(t9, Z1);
	x4 = lda_u32(t10, live);
	let t11 = iota(x2);
	x5 = t11;
	x6 = iota(x2.wrapping_add(1u32));
	let t12 = iota(x0i);
	let t13 = ix_on(live, t12);
	let t14 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t13, 48);
	x7 = i051c5544fdb829b0(l, lid0, live, t14, x3);
	let mut t15 = live;
	loop {
		let t16 = Z1;
		let t17: R<1> = R([vcgtq_u32(x5[0], t16[0])]);
		let t18: R<1> = R([vandq_u32(t15[0], t17[0])]);
		let mut t19: R<1> = t17;
		if any(&t18) {
			let t20 = ix_on(t18, t2);
			let t21 = ld_u64(x1b as *const u8, t20, 64);
			let t22 = ix_on(t18, t2);
			let t23 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t22, 64);
			let t24: R<1> = R([vsubq_u32(x5[0], t1[0])]);
			let t25 = splat(4u32);
			let t26: R<1> = R([vmulq_u32(t25[0], t24[0])]);
			let t27: R<1> = R([vaddq_u32(t23[0], t26[0])]);
			let t28: R<1> = R([t27[0]]);
			let t29 = t21 + cat_w(t28, Z1);
			let t30 = lda_u32(t29, t18);
			let t31 = i094c124070c1aa32(l, lid0, t18, x0b, x0i, x7, x3, t30, x4);
			t19 = R([vbslq_u32(t18[0], t31[0], t19[0])]);
		}
		t15 = R([vandq_u32(t15[0], t19[0])]);
		if !any(&t15) { break; }
		let t32 = x5;
		x5 = R([vaddq_u32(x5[0], t15[0])]);
	}
	let mut t33 = live;
	loop {
		let t34: R<1>;
		let t35 = bits(&t33);
		if t35.count_ones() <= 2 {
			let mut t36 = [0u32; 16];
			let mut t37 = t35;
			while t37 != 0 {
				let j = t37.trailing_zeros() as usize;
				t37 &= t37 - 1;
				let t38 = i31094903b6b44f74(l, lid0, splat(u32::MAX), (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(64)));
				t36[j] = t38;
			}
			t34 = core::mem::transmute::<[u32; 16], R<1>>(t36);
		} else {
			t34 = iafa774092d0910a3(l, lid0, t33, x1b, x1i);
		}
		let t39: R<1> = R([vcltq_u32(x6[0], t34[0])]);
		let t40: R<1> = R([vandq_u32(t33[0], t39[0])]);
		let mut t41: R<1> = t39;
		if any(&t40) {
			let t42 = ix_on(t40, t2);
			let t43 = ld_u64(x1b as *const u8, t42, 64);
			let t44 = ix_on(t40, t2);
			let t45 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t44, 64);
			let t46 = splat(4u32);
			let t47: R<1> = R([vmulq_u32(t46[0], x6[0])]);
			let t48: R<1> = R([vaddq_u32(t45[0], t47[0])]);
			let t49: R<1> = R([t48[0]]);
			let t50 = t43 + cat_w(t49, Z1);
			let t51 = lda_u32(t50, t40);
			let t52 = i094c124070c1aa32(l, lid0, t40, x0b, x0i, x7, x3, t51, x4);
			t41 = R([vbslq_u32(t40[0], t52[0], t41[0])]);
		}
		t33 = R([vandq_u32(t33[0], t41[0])]);
		if !any(&t33) { break; }
		let t53 = x6;
		x6 = R([vsubq_u32(x6[0], t33[0])]);
	}
	x8 = x5;
	let mut t54 = live;
	loop {
		let t55: R<1> = R([vcltq_u32(x8[0], x6[0])]);
		t54 = R([vandq_u32(t54[0], t55[0])]);
		if !any(&t54) { break; }
		let t56: R<1> = R([vcneq_u32(x8[0], t11[0])]);
		let t57: R<1> = R([vandq_u32(t54[0], t56[0])]);
		let mut t58: R<1> = t56;
		if any(&t57) {
			let t59 = ix_on(t57, t2);
			let t60 = ld_u64(x1b as *const u8, t59, 64);
			let t61 = ix_on(t57, t2);
			let t62 = ld_u32(x1b.wrapping_add(40u64 as usize) as *const u8, t61, 64);
			let t63 = splat(4u32);
			let t64: R<1> = R([vmulq_u32(t63[0], x8[0])]);
			let t65: R<1> = R([vaddq_u32(t62[0], t64[0])]);
			let t66: R<1> = R([t65[0]]);
			let t67 = t60 + cat_w(t66, Z1);
			let t68 = lda_u32(t67, t57);
			let t69: R<1> = R([vceqq_u32(t68[0], t1[0])]);
			t58 = R([vbslq_u32(t57[0], t69[0], t58[0])]);
		}
		let t70: R<1> = R([vandq_u32(t54[0], t58[0])]);
		{
			let t71 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t70[0], t71[0], res[0])]);
			live = R([vbicq_u32(live[0], t70[0])]);
		}
		let t72: R<1> = R([vandq_u32(t54[0], live[0])]);
		let t73: R<1> = R([vaddq_u32(x8[0], t1[0])]);
		let t74 = x8;
		x8 = t73;
		t54 = R([vandq_u32(t54[0], live[0])]);
	}
	if any(&live) {
		let t75 = ix_on(live, t12);
		let t76 = ld_u64(x0b as *const u8, t75, 48);
		let t77 = ix_on(live, t12);
		let t78 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t77, 48);
		let t79 = ix_on(live, t12);
		let t80 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t79, 48);
		let t81 = i84208fb5f5e744b5(l, lid0, live, t76, t78, t80, x4, x7, x3);
		let t82 = core::mem::transmute::<R<1>, [u32; 16]>(live);
		for j in 0..16 { if t82[j] != 0 { core::ptr::copy(((t81.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)), ((x9.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 200); } }
		x10 = i22b83cefbc4407b8(l, lid0, live, x9.as_mut_ptr() as *const u8, 0u32);
		let mut t83 = live;
		loop {
			let t84 = splat(4294967295u32);
			let t85: R<1> = R([vcneq_u32(x10[0], t84[0])]);
			t83 = R([vandq_u32(t83[0], t85[0])]);
			if !any(&t83) { break; }
			let t86 = ix_on(t83, t12);
			let t87 = ld_u64(x0b as *const u8, t86, 48);
			let t88 = ix_on(t83, t12);
			let t89 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t88, 48);
			x11 = ida951a5a039503cf(l, lid0, t83, t87, t89, x10, x3);
			x12 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			x13 = x5;
			let mut t90 = t83;
			loop {
				let t91: R<1> = R([vcltq_u32(x13[0], x6[0])]);
				let t92: R<1> = R([vmvnq_u32(x12[0])]);
				let t93: R<1> = R([vandq_u32(t91[0], t92[0])]);
				t90 = R([vandq_u32(t90[0], t93[0])]);
				if !any(&t90) { break; }
				let t94 = ix_on(t90, t2);
				let t95 = ld_u64(x1b as *const u8, t94, 64);
				let t96 = ix_on(t90, t2);
				let t97 = ld_u32(x1b.wrapping_add(40u64 as usize) as *const u8, t96, 64);
				let t98 = splat(4u32);
				let t99: R<1> = R([vmulq_u32(t98[0], x13[0])]);
				let t100: R<1> = R([vaddq_u32(t97[0], t99[0])]);
				let t101: R<1> = R([t100[0]]);
				let t102 = t95 + cat_w(t101, Z1);
				let t103 = lda_u32(t102, t90);
				let t104: R<1> = R([vcneq_u32(t103[0], t1[0])]);
				let t105: R<1> = R([vandq_u32(t90[0], t104[0])]);
				let mut t106: R<1> = t104;
				if any(&t105) {
					let t107 = ix_on(t105, t2);
					let t108 = ld_u64(x1b as *const u8, t107, 64);
					let t109 = ix_on(t105, t2);
					let t110 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t109, 64);
					let t111: R<1> = R([vmulq_u32(t98[0], x13[0])]);
					let t112: R<1> = R([vaddq_u32(t110[0], t111[0])]);
					let t113: R<1> = R([t112[0]]);
					let t114 = t108 + cat_w(t113, Z1);
					let t115 = lda_u32(t114, t105);
					let t116 = i6573ee1fbea3ba0b(l, lid0, t105, x0b, x0i, t115, x3);
					let t117 = eq64(t116, x11);
					t106 = R([vbslq_u32(t105[0], t117[0], t106[0])]);
				}
				x12 = R([vbslq_u32(t90[0], t106[0], x12[0])]);
				let t118: R<1> = R([vandq_u32(t90[0], live[0])]);
				let t119 = x13;
				x13 = R([vsubq_u32(x13[0], t118[0])]);
			}
			let t120: R<1> = R([vmvnq_u32(x12[0])]);
			let t121: R<1> = R([vandq_u32(t83[0], t120[0])]);
			{
				let t122 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t121[0], t122[0], res[0])]);
				live = R([vbicq_u32(live[0], t121[0])]);
			}
			let t123: R<1> = R([vandq_u32(t83[0], live[0])]);
			x10 = i22b83cefbc4407b8(l, lid0, t123, x9.as_mut_ptr() as *const u8, 0u32);
			t83 = R([vandq_u32(t83[0], live[0])]);
		}
		if any(&live) {
			let t124 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t124[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `layer_part_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id1e6d6f514178b21(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(60u64 as usize) as *const u8, t1, 80);
	let t3 = splat(4294967295u32);
	let t4: R<1> = R([vceqq_u32(t2[0], t3[0])]);
	let mut t5 = Z2;
	let t6: R<1> = R([vandq_u32(live[0], t4[0])]);
	let t7: R<1> = R([vbicq_u32(live[0], t4[0])]);
	{
		let t8 = splat64(0i64 as u64);
		t5 = R(core::array::from_fn(|r| vbslq_u32(t6[0], t8[r], t5[r])));
	}
	if any(&t7) {
		let t9 = ix_on(t7, t0);
		let t10 = ld_u32(x0b.wrapping_add(60u64 as usize) as *const u8, t9, 80);
		let t11 = i034dcc8d62770ea2(l, lid0, t7, x0b, x0i, x1, t10);
		t5 = R(core::array::from_fn(|r| vbslq_u32(t7[0], t11[r], t5[r])));
	}
	res = t5;
	return res;
}

/// `wave_head_settle_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id1f1e07e68b9b42a(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i7f4a136e325143d7(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i7f4a136e325143d7(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `clif_f16_end_of`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id22ba007aeb83b19(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i5f0fe974c520be0a(l, lid0, live, x0, x1, x2);
	res = iee3a3e14b9716773(l, lid0, live, x0, x1, x2, t0);
	return res;
}

/// `probe_price`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id23c44b6fea2fad5(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<2>, x3: R<1>) -> R<2> {
	let mut x6: u32 = 0;
	let [mut x5, mut x7, mut x8] = [Z1; 3];
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = splat64(0u64);
	x5 = x1;
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2: R<1> = R([vcneq_u32(x5[0], t1[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3 = splat64(x0 as usize as u64);
		let t4 = ibec9f87b41358bac(l, lid0, t0, t3, x5);
		let t5: R<1> = R([x2[0]]);
		let t6 = splat(15u32);
		x7 = R([vandq_u32(t5[0], t6[0])]);
		let t7 = iota(0u32);
		let t8 = ix_on(t0, t7);
		let t9 = ld_u8((t4.as_ptr() as *const u8).wrapping_add(64u64 as usize) as *const u8, t8, 80);
		let t10: R<1> = R([vtstq_u32(t9[0], t9[0])]);
		let mut t11 = Z1;
		let t12: R<1> = R([vandq_u32(t0[0], t10[0])]);
		let t13: R<1> = R([vbicq_u32(t0[0], t10[0])]);
		if any(&t12) {
			let t14 = Z1;
			let t15: R<1> = R([vcgtq_u32(x3[0], t14[0])]);
			let t16: R<1> = R([vandq_u32(t12[0], t15[0])]);
			let mut t17: R<1> = t15;
			if any(&t16) {
				let t18 = ix_on(t16, t7);
				let t19 = ld_u64((t4.as_ptr() as *const u8) as *const u8, t18, 80);
				let t20 = splat(8u32);
				let t21: R<1> = R([vmulq_u32(t20[0], x7[0])]);
				let t22 = splat(648u32);
				let t23: R<1> = R([vaddq_u32(t22[0], t21[0])]);
				let t24: R<1> = R([t23[0]]);
				let t25 = t19 + cat_w(t24, Z1);
				let t26 = lda_u64(t25, t16);
				let t27 = ne64(t26, splat64(0u64));
				t17 = R([vbslq_u32(t16[0], t27[0], t17[0])]);
			}
			let t28: R<1> = R([vshrq_n_u32::<31>(t17[0])]);
			t11 = R([vbslq_u32(t12[0], t28[0], t11[0])]);
		}
		if any(&t13) {
			let t29: R<1>;
			let t30 = bits(&t13);
			if t30.count_ones() <= 2 {
				let t31 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
				let t32 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
				let mut t33 = [0u32; 16];
				let mut t34 = t30;
				while t34 != 0 {
					let j = t34.trailing_zeros() as usize;
					t34 &= t34 - 1;
					let t35: *const u8 = ((t4.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
					let t36 = i1b7af77037dc3ee4(l, lid0, splat(u32::MAX), t35, (t31[16 + j] as u64) << 32 | t31[j] as u64, t32[j]);
					t33[j] = if t36 { u32::MAX } else { 0 };
				}
				t29 = core::mem::transmute::<[u32; 16], R<1>>(t33);
			} else {
				t29 = i8f9ca5d1aa56eb24(l, lid0, t13, t4.as_ptr() as *const u8, 0u32, x2, x3);
			}
			let t37: R<1> = R([vshrq_n_u32::<31>(t29[0])]);
			t11 = R([vbslq_u32(t13[0], t37[0], t11[0])]);
		}
		x8 = R([vtstq_u32(t11[0], t11[0])]);
		let mut t38 = Z2;
		let t39: R<1> = R([vandq_u32(t0[0], x8[0])]);
		let t40: R<1> = R([vbicq_u32(t0[0], x8[0])]);
		{
			let t41 = splat64(1u64);
			t38 = R(core::array::from_fn(|r| vbslq_u32(t39[0], t41[r], t38[r])));
		}
		if any(&t40) {
			let t42 = ix_on(t40, t7);
			let t43 = ld_u32((t4.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t42, 80);
			let t44 = ix_on(t40, t7);
			let t45 = ld_u32((t4.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t44, 80);
			let t46: R<1> = R([vsubq_u32(t43[0], t45[0])]);
			let t47 = cat_w(lo(t46), Z1);
			t38 = R(core::array::from_fn(|r| vbslq_u32(t40[0], t47[r], t38[r])));
		}
		let t48 = x4 + t38;
		x4 = R(core::array::from_fn(|r| vbslq_u32(t0[0], t48[r], x4[r])));
		let t49 = ix_on(t0, t7);
		x5 = ld_u32((t4.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t49, 80);
		let t50: R<1> = R([vandq_u32(t0[0], live[0])]);
	}
	res = x4;
	return res;
}

/// `src_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id248d60ece36998b(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<2> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z1; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 192);
	let t3 = ne64(t2, splat64(0u64));
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t5, 192);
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
		let t16 = i5b5d48af5ea03a6f(l, lid0, live, x0b, x0i, x1, &mut x3, &mut x4);
		let mut t17 = Z2;
		let t18: R<1> = R([vandq_u32(live[0], x4[0])]);
		let t19: R<1> = R([vbicq_u32(live[0], x4[0])]);
		if any(&t18) {
			let t20 = ix_on(t18, t0);
			let t21 = ld_u64(x0b as *const u8, t20, 192);
			let t22 = ix_on(t18, t0);
			let t23 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t22, 192);
			let t24 = ida951a5a039503cf(l, lid0, t18, t21, t23, x3, x2);
			t17 = R(core::array::from_fn(|r| vbslq_u32(t18[0], t24[r], t17[r])));
		}
		if any(&t19) {
			let t25 = i034dcc8d62770ea2(l, lid0, t19, t16.as_ptr() as *const u8, 0u32, x3, x2);
			t17 = R(core::array::from_fn(|r| vbslq_u32(t19[0], t25[r], t17[r])));
		}
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t17[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `wv_map_entry`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id24e9f19b959033f(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: *const u8, x3: R<1>, x4b: *const u8, x4i: u32, x5: R<1>) -> R<1> {
    let a0: *const u8 = (x2.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a1: *const u8 = (x2.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x8, mut x10] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x6 = (a0.wrapping_add(360usize) as *const u32).read_unaligned();
	if ((x6) == (0u32)) {
		res = Z1;
		return res;
	}
	x7 = x6.wrapping_sub(1u32);
	let t0 = i1834a27b3dbcfa12(l, lid0, live, x3, x4b, x4i, x5);
	let t1 = splat(x7);
	x8 = R([vandq_u32(t0[0], t1[0])]);
	x9 = 0u32;
	let mut t2 = live;
	loop {
		let t3 = splat(if x9 <= x7 { u32::MAX } else { 0 });
		t2 = R([vandq_u32(t2[0], t3[0])]);
		if !any(&t2) { break; }
		let t4 = splat(4u32);
		let t5: R<1> = R([vmulq_u32(t4[0], x8[0])]);
		let t6 = splat(328u32);
		let t7: R<1> = R([vaddq_u32(t6[0], t5[0])]);
		let t8 = ix_on(t2, t7);
		x10 = ld_u32(a1 as *const u8, t8, 1);
		let t9 = Z1;
		let t10: R<1> = R([vceqq_u32(x10[0], t9[0])]);
		let t11: R<1> = R([vandq_u32(t2[0], t10[0])]);
		{
			res = R([vbslq_u32(t11[0], t9[0], res[0])]);
			live = R([vbicq_u32(live[0], t11[0])]);
		}
		let t12: R<1> = R([vandq_u32(t2[0], live[0])]);
		if any(&t12) {
			let t13: R<1> = R([vshlq_u32(x10[0], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))]);
			let t14 = splat(7u32);
			let t15: R<1> = R([vandq_u32(t13[0], t14[0])]);
			let t16: R<1> = R([vceqq_u32(t15[0], x3[0])]);
			let t17: R<1> = R([vandq_u32(t12[0], t16[0])]);
			let mut t18: R<1> = t16;
			if any(&t17) {
				let t19 = i41c3e272fed9b21b(l, lid0, t17, x0, x1, x2, x3, x10, x4b, x4i, x5);
				t18 = R([vbslq_u32(t17[0], t19[0], t18[0])]);
			}
			let t20: R<1> = R([vandq_u32(t12[0], t18[0])]);
			{
				res = R([vbslq_u32(t20[0], x10[0], res[0])]);
				live = R([vbicq_u32(live[0], t20[0])]);
			}
			let t21: R<1> = R([vandq_u32(t12[0], live[0])]);
			if any(&t21) {
				let t22 = splat(1u32);
				let t23: R<1> = R([vaddq_u32(x8[0], t22[0])]);
				let t24 = splat(x7);
				x8 = R([vandq_u32(t23[0], t24[0])]);
			}
		}
		let t25: R<1> = R([vandq_u32(t2[0], live[0])]);
		let t26 = x9;
		x9 = x9.wrapping_add(1u32);
		t2 = R([vandq_u32(t2[0], live[0])]);
	}
	if any(&live) {
		let t27 = Z1;
		res = R([vbslq_u32(live[0], t27[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `wave_source_scan_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id2583d5c0bed7509(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = iaa87880ec7c1763d(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = iaa87880ec7c1763d(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `semi_change_semi_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id2ecb3c4445ceaac(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `probe_open`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id331e91b2b17f5db(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) {
	let mut x2: u32 = 0;
	let mut x3: u64 = 0;
	let mut x4: u32 = 0;
	let mut x6: u32 = 0;
	let mut x9: u32 = 0;
	let mut x15: u32 = 0;
	let mut x17: u32 = 0;
	let [mut x5, mut x10, mut x12, mut x13, mut x14, mut x19, mut x20, mut x21, mut x8_0, mut x8_4] = [Z1; 10];
	let [mut x7, mut x11, mut x16, mut x18] = [Z2; 4];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iccf92246b536d40a(l, lid0, live, (x0 as *const *const u8).read_unaligned(), x1);
	if any(&live) { core::ptr::copy(t0.as_ptr(), x0.wrapping_add(16usize) as *mut u8, 80); }
	(x0.wrapping_add(144usize) as *mut u32).write_unaligned(x1);
	(x0.wrapping_add(148usize) as *mut u32).write_unaligned((t0.as_ptr().wrapping_add(52usize) as *const u32).read_unaligned());
	(x0.wrapping_add(160usize) as *mut u32).write_unaligned((t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	(x0.wrapping_add(164usize) as *mut u32).write_unaligned((t0.as_ptr().wrapping_add(48usize) as *const u32).read_unaligned());
	(x0.wrapping_add(152usize) as *mut u32).write_unaligned(2u32);
	let mut t1: bool = (t0.as_ptr().wrapping_add(48usize) as *const u32).read_unaligned() == (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned();
	if !t1 {
		let mut t2: bool = (x0.wrapping_add(136usize) as *const u32).read_unaligned() == 0u32;
		if t2 {
			t2 = (x0.wrapping_add(184usize) as *const u32).read_unaligned() == 4294967295u32;
		}
		t1 = t2;
	}
	if t1 {
		return;
	}
	if (t0.as_ptr().wrapping_add(64usize) as *const bool).read_unaligned() {
		if (((x0.wrapping_add(136usize) as *const u32).read_unaligned()) == (0u32)) {
			return;
		}
		let t3 = ia5c16cbc3ac1a6ed(l, lid0, live, x0, 0u32);
		let t4: u64;
		if ((t3) < (16u32)) {
			let t5 = ia5c16cbc3ac1a6ed(l, lid0, live, x0, 0u32);
			t4 = ((t0.as_ptr() as *const *const u8).read_unaligned().wrapping_add((648u32.wrapping_add(8u32.wrapping_mul(t5)) as u64) as usize) as *const u64).read_unaligned();
		} else {
			t4 = 0u64;
		}
		x3 = t4;
		if ((x3) == (0u64)) {
			return;
		}
		x4 = ((t0.as_ptr() as *const *const u8).read_unaligned().wrapping_add(632usize) as *const u32).read_unaligned();
		(x0.wrapping_add(152usize) as *mut u32).write_unaligned(3u32);
		let t6 = i76770aa9d4fe605b(l, lid0, live, x3, x4);
		(x0.wrapping_add(176usize) as *mut u64).write_unaligned(t6);
		let t7 = ibbf8b7bab701af3c(l, lid0, live, x0, 0u32);
		let t8 = i87318ad3e22927be(l, lid0, live, t7, x4);
		(x0.wrapping_add(160usize) as *mut u32).write_unaligned(((t0.as_ptr() as *const *const u8).read_unaligned().wrapping_add(x3.wrapping_add(4u32.wrapping_mul(t8) as u64) as usize) as *const u32).read_unaligned());
		(x0.wrapping_add(164usize) as *mut u32).write_unaligned(0u32);
		return;
	}
	let mut t9: bool = (x0.wrapping_add(136usize) as *const u32).read_unaligned() != 0u32;
	if t9 {
		let t10 = i97abe7a30354f859(l, lid0, live, x0, x1);
		t9 = !t10;
	}
	if t9 {
		(x0.wrapping_add(164usize) as *mut u32).write_unaligned((x0.wrapping_add(160usize) as *const u32).read_unaligned());
		return;
	}
	let t11 = i9d79b1cbc2106e1b(l, lid0, live, x0, t0.as_ptr());
	let t12: R<1> = R([vandq_u32(live[0], t11[0])]);
	{
		live = R([vbicq_u32(live[0], t12[0])]);
	}
	if any(&live) {
		if (((x0.wrapping_add(136usize) as *const u32).read_unaligned()) == (0u32)) {
			return;
		}
		let t13 = Z1;
		x5 = t13;
		let mut t14 = live;
		loop {
			let t15 = splat((x0.wrapping_add(136usize) as *const u32).read_unaligned());
			let t16: R<1> = R([vcltq_u32(x5[0], t15[0])]);
			let t17: R<1> = R([vandq_u32(t14[0], t16[0])]);
			let mut t18: R<1> = t16;
			if any(&t17) {
				let t19 = splat((t0.as_ptr().wrapping_add(56usize) as *const u32).read_unaligned());
				let t20: R<1> = R([vcltq_u32(x5[0], t19[0])]);
				t18 = R([vbslq_u32(t17[0], t20[0], t18[0])]);
			}
			let t21: R<1> = R([vandq_u32(t14[0], t18[0])]);
			let mut t22: R<1> = t18;
			if any(&t21) {
				let t23 = ix_on(t21, x5);
				let t24 = ld_u8((t0.as_ptr().wrapping_add(24usize) as *const *const u8).read_unaligned() as *const u8, t23, 1);
				let t25: R<1>;
				let t26 = bits(&t21);
				if t26.count_ones() <= 2 {
					let t27 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
					let mut t28 = [0u32; 16];
					let mut t29 = t26;
					while t29 != 0 {
						let j = t29.trailing_zeros() as usize;
						t29 &= t29 - 1;
						let t30 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), x0, t27[j]);
						t28[j] = t30;
					}
					t25 = core::mem::transmute::<[u32; 16], R<1>>(t28);
				} else {
					let t31 = splat64(x0 as usize as u64);
					t25 = i046cb95311d890c8(l, lid0, t21, t31, x5);
				}
				let t32: R<1> = R([vceqq_u32(t24[0], t25[0])]);
				t22 = R([vbslq_u32(t21[0], t32[0], t22[0])]);
			}
			t14 = R([vandq_u32(t14[0], t22[0])]);
			if !any(&t14) { break; }
			let t33 = x5;
			x5 = R([vsubq_u32(x5[0], t14[0])]);
		}
		x6 = 0u32;
		let mut t34 = live;
		loop {
			let mut t35 = splat(if x6 < 2u32 { u32::MAX } else { 0 });
			if (((x6) < (2u32))) {
				let t36 = splat((x0.wrapping_add(136usize) as *const u32).read_unaligned());
				t35 = R([vcltq_u32(x5[0], t36[0])]);
			}
			t34 = R([vandq_u32(t34[0], t35[0])]);
			if !any(&t34) { break; }
			let mut t37 = Z1;
			let mut t38: bool = x6 == 1u32;
			if t38 {
				t38 = (x0.wrapping_add(136usize) as *const u32).read_unaligned() == 1u32;
			}
			let mut t39: bool = t38;
			if t39 {
				t39 = (t0.as_ptr().wrapping_add(32usize) as *const *const u8).read_unaligned() != (0u64 as u64 as usize as *const u8);
			}
			let mut t40: bool = t39;
			if t40 {
				t40 = (t0.as_ptr().wrapping_add(40usize) as *const u32).read_unaligned() != 2u32;
			}
			if t40 {
				let t41: R<1>;
				let t42 = bits(&t34);
				if t42.count_ones() <= 2 {
					let mut t43 = [0u32; 16];
					let mut t44 = t42;
					while t44 != 0 {
						let j = t44.trailing_zeros() as usize;
						t44 &= t44 - 1;
						let t45 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), x0, 0u32);
						t43[j] = t45;
					}
					t41 = core::mem::transmute::<[u32; 16], R<1>>(t43);
				} else {
					let t46 = ia5c16cbc3ac1a6ed(l, lid0, t34, x0, 0u32);
					t41 = splat(t46);
				}
				let t47: R<2>;
				let t48 = bits(&t34);
				if t48.count_ones() <= 2 {
					let t49 = core::mem::transmute::<R<1>, [u32; 16]>(t41);
					let mut t50 = [0u32; 32];
					let mut t51 = t48;
					while t51 != 0 {
						let j = t51.trailing_zeros() as usize;
						t51 &= t51 - 1;
						let t52 = i82c196956b6d4d35(l, lid0, splat(u32::MAX), (t0.as_ptr().wrapping_add(32usize) as *const *const u8).read_unaligned(), t49[j]);
						let t53: u64 = t52 as usize as u64;
						t50[j] = t53 as u32;
						t50[16 + j] = (t53 >> 32) as u32;
					}
					t47 = core::mem::transmute::<[u32; 32], R<2>>(t50);
				} else {
					let t54 = splat64((t0.as_ptr().wrapping_add(32usize) as *const *const u8).read_unaligned() as usize as u64);
					t47 = i227c51ba3514b5aa(l, lid0, t34, t54, t41);
				}
				x7 = t47;
				let t55 = addrs_w(x7, t34);
				let t56 = ne64(x7, splat64(0u64));
				let t57: R<1> = R([vandq_u32(t34[0], t56[0])]);
				if any(&t57) {
					let t58: R<2>;
					let t59 = bits(&t57);
					if t59.count_ones() <= 2 {
						let mut t60 = [0u32; 32];
						let mut t61 = t59;
						while t61 != 0 {
							let j = t61.trailing_zeros() as usize;
							t61 &= t61 - 1;
							let t62 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), x0, 0u32);
							let t63: u64 = t62 as u64;
							t60[j] = t63 as u32;
							t60[16 + j] = (t63 >> 32) as u32;
						}
						t58 = core::mem::transmute::<[u32; 32], R<2>>(t60);
					} else {
						let t64 = ibbf8b7bab701af3c(l, lid0, t57, x0, 0u32);
						t58 = splat64(t64 as u64);
					}
					let t65 = icba029c2629288b7(l, lid0, t57, x7, t58);
					let t66 = iota(0u32);
					let t67 = ix_on(t57, t66);
					let t68 = ld_u32((t65.as_ptr() as *const u8) as *const u8, t67, 8);
					x8_0 = R([vbslq_u32(t57[0], t68[0], x8_0[0])]);
					let t69 = ix_on(t57, t66);
					let t70 = ld_u32((t65.as_ptr() as *const u8).wrapping_add(4) as *const u8, t69, 8);
					x8_4 = R([vbslq_u32(t57[0], t70[0], x8_4[0])]);
					if any(&t57) { (x0.wrapping_add(152usize) as *mut u32).write_unaligned(5u32); }
					let t71 = x7 + splat64(136u64);
					let t72: [usize; 16] = core::array::from_fn(|j| t55[j].wrapping_add(136u64 as u64 as usize));
					let t73 = t71 - splat64(((t0.as_ptr().wrapping_add(32usize) as *const *const u8).read_unaligned() as usize as i64) as u64);
					let t74: u64 = 1i64 as u64;
					let t75 = splat(t74 as u32);
					let t76 = splat((t74 >> 32) as u32);
					let (mut t77xl, mut t77xh, mut t77yl, mut t77yh) = ([0u32; 16], [0u32; 16], [0u32; 16], [0u32; 16]);
					vst1q_u32(t77xl.as_mut_ptr().add(0), t73[0]); vst1q_u32(t77xh.as_mut_ptr().add(0), t73[1]); vst1q_u32(t77yl.as_mut_ptr().add(0), t75[0]); vst1q_u32(t77yh.as_mut_ptr().add(0), t76[0]);
					for j in 0..16 { let q = (((t77xh[j] as u64) << 32 | t77xl[j] as u64) as i64).checked_div(((t77yh[j] as u64) << 32 | t77yl[j] as u64) as i64).unwrap_or(0) as u64; t77xl[j] = q as u32; t77xh[j] = (q >> 32) as u32; }
					let t78: R<1> = R([vld1q_u32(t77xl.as_ptr().add(0))]);
					let t79: R<1> = R([vld1q_u32(t77xh.as_ptr().add(0))]);
					let t80 = cat_w(t78, t79);
					let t81: R<1> = R([t80[0]]);
					let t82 = bits(&t57);
					if t82 != 0 {
					    let j = 31 - t82.leading_zeros() as usize;
					    (x0.wrapping_add(172usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t81)[j]);
					}
					let t83 = bits(&t57);
					if t83 != 0 {
					    let j = 31 - t83.leading_zeros() as usize;
					    (x0.wrapping_add(160usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x8_0)[j]);
					}
					let t84 = bits(&t57);
					if t84 != 0 {
					    let j = 31 - t84.leading_zeros() as usize;
					    (x0.wrapping_add(164usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x8_4)[j]);
					}
					live = R([vbicq_u32(live[0], t57[0])]);
				}
			}
			let t85: R<1> = R([vbicq_u32(vandq_u32(t34[0], live[0]), t37[0])]);
			if any(&t85) {
				x9 = 0u32;
				let t86: R<1>;
				let t87 = bits(&t85);
				if t87.count_ones() <= 2 {
					let mut t88 = [0u32; 16];
					let mut t89 = t87;
					while t89 != 0 {
						let j = t89.trailing_zeros() as usize;
						t89 &= t89 - 1;
						let t90 = id58af15ebada9a13(l, lid0, splat(u32::MAX), t0.as_ptr());
						t88[j] = t90;
					}
					t86 = core::mem::transmute::<[u32; 16], R<1>>(t88);
				} else {
					let t91 = id58af15ebada9a13(l, lid0, t85, t0.as_ptr());
					t86 = splat(t91);
				}
				x10 = t86;
				let mut t92 = t85;
				loop {
					let t93 = splat(x9);
					let t94: R<1> = R([vcltq_u32(t93[0], x10[0])]);
					t92 = R([vandq_u32(t92[0], t94[0])]);
					if !any(&t92) { break; }
					let mut t95 = Z1;
					let t96: R<2>;
					let t97 = bits(&t92);
					if t97.count_ones() <= 2 {
						let mut t98 = [0u32; 32];
						let mut t99 = t97;
						while t99 != 0 {
							let j = t99.trailing_zeros() as usize;
							t99 &= t99 - 1;
							let t100 = i2c591d154bbbacce(l, lid0, splat(u32::MAX), t0.as_ptr(), x9);
							let t101: u64 = t100 as usize as u64;
							t98[j] = t101 as u32;
							t98[16 + j] = (t101 >> 32) as u32;
						}
						t96 = core::mem::transmute::<[u32; 32], R<2>>(t98);
					} else {
						let t102 = i2c591d154bbbacce(l, lid0, t92, t0.as_ptr(), x9);
						t96 = splat64(t102 as usize as u64);
					}
					x11 = t96;
					let t103 = addrs_w(x11, t92);
					let t104 = x11 + splat64(0u64);
					let t105: [usize; 16] = core::array::from_fn(|j| t103[j].wrapping_add(0u64 as u64 as usize));
					x12 = ldj_u32(|j| (t105[j] as *const u8) as *const u8);
					let t106 = x11 + splat64(4u64);
					let t107: [usize; 16] = core::array::from_fn(|j| t103[j].wrapping_add(4u64 as u64 as usize));
					x13 = ldj_u32(|j| (t107[j] as *const u8) as *const u8);
					let t108: R<1>;
					if ((x6) == (0u32)) {
						let t109 = splat(2u32);
						let t110: R<1> = R([vceqq_u32(x13[0], t109[0])]);
						let t111: R<1> = R([vandq_u32(t92[0], t110[0])]);
						let mut t112: R<1> = t110;
						if any(&t111) {
							let t113 = splat((x0.wrapping_add(136usize) as *const u32).read_unaligned());
							let t114: R<1> = R([vcgeq_u32(x12[0], t113[0])]);
							t112 = R([vbslq_u32(t111[0], t114[0], t112[0])]);
						}
						t108 = R([vshrq_n_u32::<31>(t112[0])]);
					} else {
						let t115: R<1> = R([vceqq_u32(x13[0], t13[0])]);
						let t116: R<1> = R([vandq_u32(t92[0], t115[0])]);
						let mut t117: R<1> = t115;
						if any(&t116) {
							let t118 = splat((x0.wrapping_add(136usize) as *const u32).read_unaligned());
							let t119: R<1> = R([vceqq_u32(x12[0], t118[0])]);
							t117 = R([vbslq_u32(t116[0], t119[0], t117[0])]);
						}
						t108 = R([vshrq_n_u32::<31>(t117[0])]);
					}
					x14 = R([vtstq_u32(t108[0], t108[0])]);
					x15 = 0u32;
					let mut t120 = t92;
					loop {
						let t121: R<1> = R([vandq_u32(vdupq_n_u32(if x15 < (x0.wrapping_add(136usize) as *const u32).read_unaligned() { u32::MAX } else { 0 }), x14[0])]);
						t120 = R([vandq_u32(t120[0], t121[0])]);
						if !any(&t120) { break; }
						let t122: R<1>;
						let t123 = bits(&t120);
						if t123.count_ones() <= 2 {
							let t124 = core::mem::transmute::<R<2>, [u32; 32]>(x11);
							let mut t125 = [0u32; 16];
							let mut t126 = t123;
							while t126 != 0 {
								let j = t126.trailing_zeros() as usize;
								t126 &= t126 - 1;
								let t127 = i812924939c0dbe85(l, lid0, splat(u32::MAX), ((t124[16 + j] as u64) << 32 | t124[j] as u64) as usize as *const u8, x15);
								t125[j] = t127;
							}
							t122 = core::mem::transmute::<[u32; 16], R<1>>(t125);
						} else {
							let t128 = splat(x15);
							t122 = i71630803d8011a34(l, lid0, t120, x11, t128);
						}
						let t129: R<1>;
						let t130 = bits(&t120);
						if t130.count_ones() <= 2 {
							let mut t131 = [0u32; 16];
							let mut t132 = t130;
							while t132 != 0 {
								let j = t132.trailing_zeros() as usize;
								t132 &= t132 - 1;
								let t133 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), x0, x15);
								t131[j] = t133;
							}
							t129 = core::mem::transmute::<[u32; 16], R<1>>(t131);
						} else {
							let t134 = ia5c16cbc3ac1a6ed(l, lid0, t120, x0, x15);
							t129 = splat(t134);
						}
						let t135: R<1> = R([vceqq_u32(t122[0], t129[0])]);
						x14 = R([vbslq_u32(t120[0], t135[0], x14[0])]);
						let t136: R<1> = R([vandq_u32(t120[0], live[0])]);
						let t137 = x15;
						x15 = x15.wrapping_add(1u32);
					}
					let t138: R<1> = R([vmvnq_u32(x14[0])]);
					let t139: R<1> = R([vandq_u32(t92[0], t138[0])]);
					if any(&t139) {
						t95 = R([vorrq_u32(t95[0], t139[0])]);
					}
					let t140: R<1> = R([vbicq_u32(vandq_u32(t92[0], live[0]), t95[0])]);
					if any(&t140) {
						if ((x6) == (0u32)) {
							if any(&t140) { (x0.wrapping_add(152usize) as *mut u32).write_unaligned(4u32); }
							let t141 = splat64(x0 as usize as u64);
							i41a301ed77b7a40d(l, lid0, t140, t141, x11);
							live = R([vbicq_u32(live[0], t140[0])]);
						}
						let t142: R<1> = R([vbicq_u32(vandq_u32(t140[0], live[0]), t95[0])]);
						if any(&t142) {
							x16 = splat64(2611923443488327891u64);
							x17 = 0u32;
							loop {
								if !(x17 < (x0.wrapping_add(136usize) as *const u32).read_unaligned()) { break; }
								let t143: R<2>;
								let t144 = bits(&t142);
								if t144.count_ones() <= 2 {
									let mut t145 = [0u32; 32];
									let mut t146 = t144;
									while t146 != 0 {
										let j = t146.trailing_zeros() as usize;
										t146 &= t146 - 1;
										let t147 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), x0, x17);
										let t148: u64 = t147 as u64;
										t145[j] = t148 as u32;
										t145[16 + j] = (t148 >> 32) as u32;
									}
									t143 = core::mem::transmute::<[u32; 32], R<2>>(t145);
								} else {
									let t149 = ibbf8b7bab701af3c(l, lid0, t142, x0, x17);
									t143 = splat64(t149 as u64);
								}
								let t150: R<2>;
								let t151 = bits(&t142);
								if t151.count_ones() <= 2 {
									let t152 = core::mem::transmute::<R<2>, [u32; 32]>(x16);
									let t153 = core::mem::transmute::<R<2>, [u32; 32]>(t143);
									let mut t154 = [0u32; 32];
									let mut t155 = t151;
									while t155 != 0 {
										let j = t155.trailing_zeros() as usize;
										t155 &= t155 - 1;
										let t156 = iaf83e601bf64e9f9(l, lid0, splat(u32::MAX), (t0.as_ptr() as *const *const u8).read_unaligned(), 0u32, (t152[16 + j] as u64) << 32 | t152[j] as u64, (t153[16 + j] as u64) << 32 | t153[j] as u64);
										let t157: u64 = t156;
										t154[j] = t157 as u32;
										t154[16 + j] = (t157 >> 32) as u32;
									}
									t150 = core::mem::transmute::<[u32; 32], R<2>>(t154);
								} else {
									let t158 = splat64((t0.as_ptr() as *const *const u8).read_unaligned() as usize as u64);
									t150 = i9746db4fcee249a6(l, lid0, t142, t158, 0u32, x16, t143);
								}
								x16 = t150;
								let t159 = x17;
								x17 = x17.wrapping_add(1u32);
							}
							let t160: R<2>;
							let t161 = bits(&t142);
							if t161.count_ones() <= 2 {
								let t162 = core::mem::transmute::<R<2>, [u32; 32]>(x16);
								let mut t163 = [0u32; 32];
								let mut t164 = t161;
								while t164 != 0 {
									let j = t164.trailing_zeros() as usize;
									t164 &= t164 - 1;
									let t165 = i3d892b08e7df27b8(l, lid0, splat(u32::MAX), (t0.as_ptr() as *const *const u8).read_unaligned(), 0u32, x9, (t162[16 + j] as u64) << 32 | t162[j] as u64);
									let t166: u64 = t165;
									t163[j] = t166 as u32;
									t163[16 + j] = (t166 >> 32) as u32;
								}
								t160 = core::mem::transmute::<[u32; 32], R<2>>(t163);
							} else {
								let t167 = splat64((t0.as_ptr() as *const *const u8).read_unaligned() as usize as u64);
								t160 = ic27d7adb93d375ca(l, lid0, t142, t167, 0u32, x9, x16);
							}
							x18 = t160;
							if any(&t142) { (x0.wrapping_add(152usize) as *mut u32).write_unaligned(1u32); }
							if any(&t142) { (x0.wrapping_add(156usize) as *mut u32).write_unaligned(x9); }
							let t168 = shr64(x18, 32u64 as u32);
							let t169: R<1> = R([t168[0]]);
							let t170 = bits(&t142);
							if t170 != 0 {
							    let j = 31 - t170.leading_zeros() as usize;
							    (x0.wrapping_add(160usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t169)[j]);
							}
							let t171: R<1> = R([x18[0]]);
							let t172 = splat((x0.wrapping_add(160usize) as *const u32).read_unaligned());
							let t173: R<1> = R([vaddq_u32(t172[0], t171[0])]);
							let t174 = bits(&t142);
							if t174 != 0 {
							    let j = 31 - t174.leading_zeros() as usize;
							    (x0.wrapping_add(164usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t173)[j]);
							}
							live = R([vbicq_u32(live[0], t142[0])]);
						}
					}
					let t175: R<1> = R([vandq_u32(t92[0], live[0])]);
					let t176 = x9;
					x9 = x9.wrapping_add(1u32);
					t92 = R([vandq_u32(t92[0], live[0])]);
				}
			}
			let t177: R<1> = R([vandq_u32(t34[0], live[0])]);
			let t178 = x6;
			x6 = x6.wrapping_add(1u32);
			t34 = R([vandq_u32(t34[0], live[0])]);
		}
		if any(&live) {
			let t179: R<1> = R([vceqq_u32(x5[0], t13[0])]);
			let t180: R<1> = R([vandq_u32(live[0], t179[0])]);
			{
				live = R([vbicq_u32(live[0], t180[0])]);
			}
			if any(&live) {
				x19 = splat((t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
				x20 = splat((t0.as_ptr().wrapping_add(48usize) as *const u32).read_unaligned());
				let mut t181 = live;
				loop {
					let t182: R<1> = R([vcltq_u32(x19[0], x20[0])]);
					t181 = R([vandq_u32(t181[0], t182[0])]);
					if !any(&t181) { break; }
					let t183: R<1> = R([vaddq_u32(x19[0], x20[0])]);
					x21 = R([vshlq_u32(t183[0], vdupq_n_s32(-1))]);
					let t184 = splat64(x0 as usize as u64);
					let t185 = i72b07e6ed00a2552(l, lid0, t181, t184, t0.as_ptr(), x21, x5);
					let t186 = splat(0i32 as u32);
					let t187: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t185[0]), vreinterpretq_s32_u32(t186[0]))]);
					let t188: R<1> = R([vandq_u32(t181[0], t187[0])]);
					{
						let t189 = splat(1u32);
						let t190: R<1> = R([vaddq_u32(x21[0], t189[0])]);
						x19 = R([vbslq_u32(t188[0], t190[0], x19[0])]);
					}
					let t191: R<1> = R([vbicq_u32(t181[0], t187[0])]);
					{
						x20 = R([vbslq_u32(t191[0], x21[0], x20[0])]);
					}
				}
				(x0.wrapping_add(152usize) as *mut u32).write_unaligned(0u32);
				let t192 = bits(&live);
				if t192 != 0 {
				    let j = 31 - t192.leading_zeros() as usize;
				    (x0.wrapping_add(168usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x5)[j]);
				}
				let t193 = bits(&live);
				if t193 != 0 {
				    let j = 31 - t193.leading_zeros() as usize;
				    (x0.wrapping_add(160usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x19)[j]);
				}
			}
		}
	}
}

/// `rr_field`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id3356ca40e6b92b5(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 37], x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = id341317d6ff6cacf(l, lid0, live, &mut (*x0), x1);
	let t1 = splat(!2147483648u32);
	let t2: R<1> = R([vandq_u32(t0[0], t1[0])]);
	res = R([vshlq_u32(t2[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
	return res;
}

/// `rr_entry`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id341317d6ff6cacf(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 37], x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = (*x0)[1];
	let t1 = i50628c4a32b39d15(l, lid0, live, t0, &mut (*((*x0)[5..].as_mut_ptr() as *mut [R<2>; 32])), x1);
	let t2 = splat(4u32);
	let t3: R<1> = R([vmulq_u32(t2[0], t1[0])]);
	let t4 = splat(336u32);
	let t5: R<1> = R([vaddq_u32(t4[0], t3[0])]);
	let t6: R<1> = R([t5[0]]);
	let t7 = (*x0)[3] + cat_w(t6, Z1);
	res = lda_u32(t7, live);
	return res;
}

/// `probe_cmp`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id34d0f5b86bfe8ee(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>, x3: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let [mut x5, mut x6] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x4);
		let t2: R<1> = R([vcltq_u32(t1[0], x3[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3: R<1>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let t5 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let mut t6 = [0u32; 16];
			let mut t7 = t4;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), ((t5[16 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, x4);
				t6[j] = t8;
			}
			t3 = core::mem::transmute::<[u32; 16], R<1>>(t6);
		} else {
			let t9 = splat(x4);
			t3 = i046cb95311d890c8(l, lid0, t0, x0, t9);
		}
		x5 = ic34a0ae1053db426(l, lid0, t0, x1, x2, t3);
		let t10: R<2>;
		let t11 = bits(&t0);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let mut t13 = [0u32; 32];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), ((t12[16 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, x4);
				let t16: u64 = t15 as u64;
				t13[j] = t16 as u32;
				t13[16 + j] = (t16 >> 32) as u32;
			}
			t10 = core::mem::transmute::<[u32; 32], R<2>>(t13);
		} else {
			t10 = ib7ea59d01a9d09cb(l, lid0, t0, x0, x4);
		}
		x6 = t10;
		let t17 = ne64(x5, x6);
		let t18: R<1> = R([vandq_u32(t0[0], t17[0])]);
		{
			let t19 = lt64s(x5, x6);
			let mut t20 = Z1;
			let t21: R<1> = R([vandq_u32(t18[0], t19[0])]);
			let t22: R<1> = R([vbicq_u32(t18[0], t19[0])]);
			{
				let t23 = splat((-1i32) as u32);
				t20 = R([vbslq_u32(t21[0], t23[0], t20[0])]);
			}
			{
				let t24 = splat(1i32 as u32);
				t20 = R([vbslq_u32(t22[0], t24[0], t20[0])]);
			}
			res = R([vbslq_u32(t18[0], t20[0], res[0])]);
			live = R([vbicq_u32(live[0], t18[0])]);
		}
		let t25: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t26 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t27 = splat(0i32 as u32);
		res = R([vbslq_u32(live[0], t27[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `own_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id34f124ad583797d(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(24u64 as usize) as *const u8, t1, 192);
	let t3: R<1> = R([vtstq_u32(t2[0], t2[0])]);
	let mut t4 = Z2;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	if any(&t5) {
		let t7 = ix_on(t5, t0);
		let t8 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t7, 192);
		let t9 = ix_on(t5, t0);
		let t10 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t9, 192);
		let t11 = splat(4u32);
		let t12: R<1> = R([vmulq_u32(t11[0], x1[0])]);
		let t13: R<1> = R([vaddq_u32(t10[0], t12[0])]);
		let t14: R<1> = R([t13[0]]);
		let t15 = t8 + cat_w(t14, Z1);
		let t16 = lda_u32(t15, t5);
		let t17 = id248d60ece36998b(l, lid0, t5, x0b.wrapping_add(32u64 as usize), x0i, t16, x2);
		t4 = R(core::array::from_fn(|r| vbslq_u32(t5[0], t17[r], t4[r])));
	}
	if any(&t6) {
		let t18 = ix_on(t6, t0);
		let t19 = ld_u64(x0b as *const u8, t18, 192);
		let t20 = ix_on(t6, t0);
		let t21 = ld_u32(x0b.wrapping_add(16u64 as usize) as *const u8, t20, 192);
		let t22: R<2>;
		let t23 = bits(&t6);
		if t23.count_ones() <= 2 {
			let t24 = core::mem::transmute::<R<2>, [u32; 32]>(t19);
			let t25 = core::mem::transmute::<R<1>, [u32; 16]>(t21);
			let t26 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let t27 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t28 = [0u32; 32];
			let mut t29 = t23;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = i7e5ffe48d8d65498(l, lid0, splat(u32::MAX), ((t24[16 + j] as u64) << 32 | t24[j] as u64) as usize as *const u8, t25[j], t26[j], t27[j]);
				t28[j] = vgetq_lane_u32::<0>(t30[0]);
				t28[16 + j] = vgetq_lane_u32::<0>(t30[1]);
			}
			t22 = core::mem::transmute::<[u32; 32], R<2>>(t28);
		} else {
			t22 = ic3bf9e2590c16834(l, lid0, t6, t19, t21, x1, x2);
		}
		t4 = R(core::array::from_fn(|r| vbslq_u32(t6[0], t22[r], t4[r])));
	}
	res = t4;
	return res;
}

/// `src_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id36e5d02160d4ab6(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<2> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z1; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 120);
	let t3 = ne64(t2, splat64(0u64));
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t5, 120);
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
		let t16 = id800e09c39d44451(l, lid0, live, x0b, x0i, x1, &mut x3, &mut x4);
		let mut t17 = Z2;
		let t18: R<1> = R([vandq_u32(live[0], x4[0])]);
		let t19: R<1> = R([vbicq_u32(live[0], x4[0])]);
		if any(&t18) {
			let t20 = ix_on(t18, t0);
			let t21 = ld_u64(x0b as *const u8, t20, 120);
			let t22 = ix_on(t18, t0);
			let t23 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t22, 120);
			let t24 = ida951a5a039503cf(l, lid0, t18, t21, t23, x3, x2);
			t17 = R(core::array::from_fn(|r| vbslq_u32(t18[0], t24[r], t17[r])));
		}
		if any(&t19) {
			let t25 = i034dcc8d62770ea2(l, lid0, t19, t16.as_ptr() as *const u8, 0u32, x3, x2);
			t17 = R(core::array::from_fn(|r| vbslq_u32(t19[0], t25[r], t17[r])));
		}
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t17[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `clif_f16_slot`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id3957cb2441e3f89(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = i05d971dbe78ad06f(l, lid0, live, x0, x1, 0u32, x2);
	return res;
}

/// `wv_rows_binds`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id406644f9d6f6fcc(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = 0u32;
	x3 = 2u32;
	x4 = iab2b78b9b400bc01(l, lid0, live, x0, x1);
	loop {
		if !(x3 < x4) { break; }
		let t0 = ifc74e0efb45e3bd0(l, lid0, live, x1, x3);
		let t1: u32;
		if (((x0.wrapping_add(((t0) as u64) as usize) as *const u32).read_unaligned()) == (1u32)) {
			t1 = 1u32;
		} else {
			t1 = 0u32;
		}
		x2 = x2.wrapping_add(t1);
		let t2 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	res = x2;
	return res;
}

/// `po_holds`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id419e6b28f7bc278(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: u32, x3: R<2>) -> R<1> {
	let mut x4: u32 = 0;
	let mut x5 = Z1;
	let mut x6 = Z2;
	let mut live = k;
	let mut res = Z1;
	x4 = 0u32;
	let t0 = splat(x2);
	x5 = ifbbc87708bebc75e(l, lid0, live, x0, x1b, x1i, t0);
	let mut t1 = live;
	loop {
		let t2 = splat(x4);
		let t3: R<1> = R([vcltq_u32(t2[0], x5[0])]);
		t1 = R([vandq_u32(t1[0], t3[0])]);
		if !any(&t1) { break; }
		x6 = splat64(0i64 as u64);
		let t4 = splat(x2);
		let t5 = i537ac7fdc85f3e5d(l, lid0, t1, x0, x1b, x1i, t4, x4, &mut x6);
		let t6 = splat(1u32);
		let t7: R<1> = R([vceqq_u32(t5[0], t6[0])]);
		let t8 = eq64(x6, x3);
		let t9: R<1> = R([vandq_u32(t7[0], t8[0])]);
		let t10: R<1> = R([vandq_u32(t1[0], t9[0])]);
		{
			let t11 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t10[0], t11[0], res[0])]);
			live = R([vbicq_u32(live[0], t10[0])]);
		}
		let t12: R<1> = R([vandq_u32(t1[0], live[0])]);
		let t13 = x4;
		x4 = x4.wrapping_add(1u32);
		t1 = R([vandq_u32(t1[0], live[0])]);
	}
	if any(&live) {
		let t14 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t14[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `wv_xvalue`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id41f4a188e54e889(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<2> {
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
		let t9 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(24u64 as usize) as *const u8, t8, 120);
		let t10 = ix_on(t6, t7);
		let t11 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t10, 120);
		let t12 = ix_on(t6, t7);
		let t13 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t12, 120);
		let t14 = ix_on(t6, t7);
		let t15 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t14, 120);
		let t16 = splat(4u32);
		let t17: R<1> = R([vaddq_u32(t16[0], x2[0])]);
		let t18: R<1>;
		let t19 = bits(&t6);
		if t19.count_ones() <= 2 {
			let t20 = core::mem::transmute::<R<2>, [u32; 32]>(t13);
			let t21 = core::mem::transmute::<R<1>, [u32; 16]>(t15);
			let t22 = core::mem::transmute::<R<1>, [u32; 16]>(t17);
			let mut t23 = [0u32; 16];
			let mut t24 = t19;
			while t24 != 0 {
				let j = t24.trailing_zeros() as usize;
				t24 &= t24 - 1;
				let t25 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t20[16 + j] as u64) << 32 | t20[j] as u64) as usize as *const u8, t21[j], t22[j]);
				t23[j] = t25;
			}
			t18 = core::mem::transmute::<[u32; 16], R<1>>(t23);
		} else {
			t18 = i5eb6b67aede8ef98(l, lid0, t6, t13, t15, t17);
		}
		let t26: R<1> = R([t18[0]]);
		let t27 = t11 + cat_w(t26, Z1);
		let t28 = lda_u32(t27, t6);
		let t29: R<1> = R([vaddq_u32(t28[0], x3[0])]);
		let t30: R<2>;
		let t31 = bits(&t6);
		if t31.count_ones() <= 2 {
			let t32 = core::mem::transmute::<R<2>, [u32; 32]>(t9);
			let t33 = core::mem::transmute::<R<1>, [u32; 16]>(t29);
			let mut t34 = [0u32; 32];
			let mut t35 = t31;
			while t35 != 0 {
				let j = t35.trailing_zeros() as usize;
				t35 &= t35 - 1;
				let t36 = i358eb926e38b5413(l, lid0, splat(u32::MAX), ((t32[16 + j] as u64) << 32 | t32[j] as u64) as usize as *const u8, t33[j]);
				let t37: u64 = t36 as u64;
				t34[j] = t37 as u32;
				t34[16 + j] = (t37 >> 32) as u32;
			}
			t30 = core::mem::transmute::<[u32; 32], R<2>>(t34);
		} else {
			t30 = i161679ae21517bdb(l, lid0, t6, t9, t29);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(t6[0], t30[r], res[r])));
		live = R([vbicq_u32(live[0], t6[0])]);
	}
	if any(&live) {
		let t38 = iota(x0i);
		let t39 = ix_on(live, t38);
		let t40 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t39, 120);
		let t41 = ix_on(live, t38);
		let t42 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t41, 120);
		let t43 = ix_on(live, t38);
		let t44 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t43, 120);
		let t45 = ix_on(live, t38);
		let t46 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t45, 120);
		let t47: R<1>;
		let t48 = bits(&live);
		if t48.count_ones() <= 2 {
			let t49 = core::mem::transmute::<R<2>, [u32; 32]>(t44);
			let t50 = core::mem::transmute::<R<1>, [u32; 16]>(t46);
			let mut t51 = [0u32; 16];
			let mut t52 = t48;
			while t52 != 0 {
				let j = t52.trailing_zeros() as usize;
				t52 &= t52 - 1;
				let t53 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t49[16 + j] as u64) << 32 | t49[j] as u64) as usize as *const u8, t50[j], 0u32);
				t51[j] = t53;
			}
			t47 = core::mem::transmute::<[u32; 16], R<1>>(t51);
		} else {
			let t54 = Z1;
			t47 = i5eb6b67aede8ef98(l, lid0, live, t44, t46, t54);
		}
		let t55: R<1> = R([t47[0]]);
		let t56 = t42 + cat_w(t55, Z1);
		let t57 = lda_u32(t56, live);
		let t58: R<1>;
		let t59 = bits(&live);
		if t59.count_ones() <= 2 {
			let t60 = core::mem::transmute::<R<2>, [u32; 32]>(t40);
			let t61 = core::mem::transmute::<R<1>, [u32; 16]>(t57);
			let t62 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t63 = [0u32; 16];
			let mut t64 = t59;
			while t64 != 0 {
				let j = t64.trailing_zeros() as usize;
				t64 &= t64 - 1;
				let t65 = i9dffd2ab33210322(l, lid0, splat(u32::MAX), ((t60[16 + j] as u64) << 32 | t60[j] as u64) as usize as *const u8, t61[j], t62[j]);
				t63[j] = t65;
			}
			t58 = core::mem::transmute::<[u32; 16], R<1>>(t63);
		} else {
			t58 = i21bfdb6cd051c4a6(l, lid0, live, t40, t57, x2);
		}
		x4 = t58;
		let t66 = ix_on(live, t38);
		let t67 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t66, 120);
		let t68 = ix_on(live, t38);
		let t69 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t68, 120);
		let t70: R<1>;
		let t71 = bits(&live);
		if t71.count_ones() <= 2 {
			let t72 = core::mem::transmute::<R<2>, [u32; 32]>(t69);
			let t73 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
			let mut t74 = [0u32; 16];
			let mut t75 = t71;
			while t75 != 0 {
				let j = t75.trailing_zeros() as usize;
				t75 &= t75 - 1;
				let t76 = i45f0b33370fd0a0b(l, lid0, splat(u32::MAX), ((t72[16 + j] as u64) << 32 | t72[j] as u64) as usize as *const u8, t73[j]);
				t74[j] = t76;
			}
			t70 = core::mem::transmute::<[u32; 16], R<1>>(t74);
		} else {
			t70 = i7c06c1558ed043dc(l, lid0, live, t69, x4);
		}
		let t77: R<1>;
		let t78 = bits(&live);
		if t78.count_ones() <= 2 {
			let t79 = core::mem::transmute::<R<2>, [u32; 32]>(t67);
			let t80 = core::mem::transmute::<R<1>, [u32; 16]>(t70);
			let mut t81 = [0u32; 16];
			let mut t82 = t78;
			while t82 != 0 {
				let j = t82.trailing_zeros() as usize;
				t82 &= t82 - 1;
				let t83 = ia84cdeba6a5c086c(l, lid0, splat(u32::MAX), ((t79[16 + j] as u64) << 32 | t79[j] as u64) as usize as *const u8, t80[j]);
				t81[j] = vgetq_lane_u32::<0>(t83[0]);
			}
			t77 = core::mem::transmute::<[u32; 16], R<1>>(t81);
		} else {
			t77 = id498eff907f92423(l, lid0, live, t67, t70);
		}
		x5 = t77;
		let t84 = ix_on(live, t38);
		let t85 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t84, 120);
		let t86: R<1>;
		let t87 = bits(&live);
		if t87.count_ones() <= 2 {
			let t88 = core::mem::transmute::<R<2>, [u32; 32]>(t85);
			let t89 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
			let mut t90 = [0u32; 16];
			let mut t91 = t87;
			while t91 != 0 {
				let j = t91.trailing_zeros() as usize;
				t91 &= t91 - 1;
				let t92 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t88[16 + j] as u64) << 32 | t88[j] as u64) as usize as *const u8, t89[j]);
				t90[j] = t92;
			}
			t86 = core::mem::transmute::<[u32; 16], R<1>>(t90);
		} else {
			t86 = i4e7f85ed6c92bde8(l, lid0, live, t85, x4);
		}
		let t93 = splat(2u32);
		let t94: R<1> = R([vceqq_u32(t86[0], t93[0])]);
		let mut t95 = Z1;
		let t96: R<1> = R([vandq_u32(live[0], t94[0])]);
		let t97: R<1> = R([vbicq_u32(live[0], t94[0])]);
		if any(&t96) {
			let t98 = ix_on(t96, t38);
			let t99 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t98, 120);
			let t100: R<1>;
			let t101 = bits(&t96);
			if t101.count_ones() <= 2 {
				let t102 = core::mem::transmute::<R<2>, [u32; 32]>(t99);
				let t103 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
				let mut t104 = [0u32; 16];
				let mut t105 = t101;
				while t105 != 0 {
					let j = t105.trailing_zeros() as usize;
					t105 &= t105 - 1;
					let t106: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
					let t107 = i9485cf7ab08bfcc9(l, lid0, splat(u32::MAX), ((t102[16 + j] as u64) << 32 | t102[j] as u64) as usize as *const u8, t106, t103[j]);
					t104[j] = t107;
				}
				t100 = core::mem::transmute::<[u32; 16], R<1>>(t104);
			} else {
				t100 = ia4ee76a0e62a3888(l, lid0, t96, t99, x0b.wrapping_add(40u64 as usize), x0i, x5);
			}
			t95 = R([vbslq_u32(t96[0], t100[0], t95[0])]);
		}
		{
			let t108 = splat(4294967295u32);
			t95 = R([vbslq_u32(t97[0], t108[0], t95[0])]);
		}
		x6 = t95;
		let t109 = splat(4294967295u32);
		let t110: R<1> = R([vcneq_u32(x6[0], t109[0])]);
		let t111: R<1> = R([vandq_u32(live[0], t110[0])]);
		if any(&t111) {
			let t112 = ix_on(t111, t38);
			let t113 = ld_u64(x0b as *const u8, t112, 120);
			let t114: R<2>;
			let t115 = bits(&t111);
			if t115.count_ones() <= 2 {
				let t116 = core::mem::transmute::<R<2>, [u32; 32]>(t113);
				let t117 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
				let mut t118 = [0u32; 32];
				let mut t119 = t115;
				while t119 != 0 {
					let j = t119.trailing_zeros() as usize;
					t119 &= t119 - 1;
					let t120: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
					let t121 = ic7abe6beb690d881(l, lid0, splat(u32::MAX), ((t116[16 + j] as u64) << 32 | t116[j] as u64) as usize as *const u8, t120, t117[j]);
					let t122: u64 = t121 as usize as u64;
					t118[j] = t122 as u32;
					t118[16 + j] = (t122 >> 32) as u32;
				}
				t114 = core::mem::transmute::<[u32; 32], R<2>>(t118);
			} else {
				t114 = ib9ff796d2a6b1dca(l, lid0, t111, t113, x0b.wrapping_add(40u64 as usize), x0i, x6);
			}
			let t123 = ix_on(t111, t38);
			let t124 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t123, 120);
			let t125 = ix_on(t111, t38);
			let t126 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t125, 120);
			let t127 = ix_on(t111, t38);
			let t128 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t127, 120);
			let t129 = splat(4u32);
			let t130: R<1> = R([vaddq_u32(t129[0], x2[0])]);
			let t131: R<1>;
			let t132 = bits(&t111);
			if t132.count_ones() <= 2 {
				let t133 = core::mem::transmute::<R<2>, [u32; 32]>(t126);
				let t134 = core::mem::transmute::<R<1>, [u32; 16]>(t128);
				let t135 = core::mem::transmute::<R<1>, [u32; 16]>(t130);
				let mut t136 = [0u32; 16];
				let mut t137 = t132;
				while t137 != 0 {
					let j = t137.trailing_zeros() as usize;
					t137 &= t137 - 1;
					let t138 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t133[16 + j] as u64) << 32 | t133[j] as u64) as usize as *const u8, t134[j], t135[j]);
					t136[j] = t138;
				}
				t131 = core::mem::transmute::<[u32; 16], R<1>>(t136);
			} else {
				t131 = i5eb6b67aede8ef98(l, lid0, t111, t126, t128, t130);
			}
			let t139: R<1> = R([t131[0]]);
			let t140 = t124 + cat_w(t139, Z1);
			let t141 = lda_u32(t140, t111);
			let t142: R<2>;
			let t143 = bits(&t111);
			if t143.count_ones() <= 2 {
				let t144 = core::mem::transmute::<R<2>, [u32; 32]>(t114);
				let t145 = core::mem::transmute::<R<1>, [u32; 16]>(t141);
				let t146 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
				let mut t147 = [0u32; 32];
				let mut t148 = t143;
				while t148 != 0 {
					let j = t148.trailing_zeros() as usize;
					t148 &= t148 - 1;
					let t149 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t144[16 + j] as u64) << 32 | t144[j] as u64) as usize as *const u8, t145[j], t146[j]);
					let t150: u64 = t149 as u64;
					t147[j] = t150 as u32;
					t147[16 + j] = (t150 >> 32) as u32;
				}
				t142 = core::mem::transmute::<[u32; 32], R<2>>(t147);
			} else {
				t142 = ida10d64194e4ab8c(l, lid0, t111, t114, t141, x3);
			}
			res = R(core::array::from_fn(|r| vbslq_u32(t111[0], t142[r], res[r])));
			live = R([vbicq_u32(live[0], t111[0])]);
		}
		if any(&live) {
			let t151 = ix_on(live, t38);
			let t152 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t151, 120);
			let t153 = ix_on(live, t38);
			let t154 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t153, 120);
			let t155 = ix_on(live, t38);
			let t156 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t155, 120);
			let t157: R<1>;
			let t158 = bits(&live);
			if t158.count_ones() <= 2 {
				let t159 = core::mem::transmute::<R<2>, [u32; 32]>(t154);
				let t160 = core::mem::transmute::<R<1>, [u32; 16]>(t156);
				let mut t161 = [0u32; 16];
				let mut t162 = t158;
				while t162 != 0 {
					let j = t162.trailing_zeros() as usize;
					t162 &= t162 - 1;
					let t163 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t159[16 + j] as u64) << 32 | t159[j] as u64) as usize as *const u8, t160[j], 2u32);
					t161[j] = t163;
				}
				t157 = core::mem::transmute::<[u32; 16], R<1>>(t161);
			} else {
				t157 = i5eb6b67aede8ef98(l, lid0, live, t154, t156, t93);
			}
			let t164: R<1> = R([t157[0]]);
			let t165 = t152 + cat_w(t164, Z1);
			x7 = lda_u32(t165, live);
			let t166 = ix_on(live, t38);
			let t167 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t166, 120);
			let t168: R<1>;
			let t169 = bits(&live);
			if t169.count_ones() <= 2 {
				let t170 = core::mem::transmute::<R<2>, [u32; 32]>(t167);
				let t171 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
				let mut t172 = [0u32; 16];
				let mut t173 = t169;
				while t173 != 0 {
					let j = t173.trailing_zeros() as usize;
					t173 &= t173 - 1;
					let t174 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t170[16 + j] as u64) << 32 | t170[j] as u64) as usize as *const u8, t171[j]);
					t172[j] = t174;
				}
				t168 = core::mem::transmute::<[u32; 16], R<1>>(t172);
			} else {
				t168 = i4e7f85ed6c92bde8(l, lid0, live, t167, x4);
			}
			let t175: R<1> = R([vceqq_u32(t168[0], t93[0])]);
			let t176: R<1> = R([vandq_u32(live[0], t175[0])]);
			let mut t177: R<1> = t175;
			if any(&t176) {
				let t178 = ix_on(t176, t38);
				let t179 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t178, 120);
				let t180: R<1>;
				let t181 = bits(&t176);
				if t181.count_ones() <= 2 {
					let t182 = core::mem::transmute::<R<2>, [u32; 32]>(t179);
					let t183 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
					let mut t184 = [0u32; 16];
					let mut t185 = t181;
					while t185 != 0 {
						let j = t185.trailing_zeros() as usize;
						t185 &= t185 - 1;
						let t186 = ia7b8c25dc87fa410(l, lid0, splat(u32::MAX), ((t182[16 + j] as u64) << 32 | t182[j] as u64) as usize as *const u8, t183[j]);
						t184[j] = if t186 { u32::MAX } else { 0 };
					}
					t180 = core::mem::transmute::<[u32; 16], R<1>>(t184);
				} else {
					t180 = i9b718872bf565273(l, lid0, t176, t179, x4);
				}
				t177 = R([vbslq_u32(t176[0], t180[0], t177[0])]);
			}
			let t187: R<1> = R([vandq_u32(live[0], t177[0])]);
			{
				let t188: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x7[0])))]);
				x7 = R([vbslq_u32(t187[0], t188[0], x7[0])]);
			}
			let t189 = ix_on(live, t38);
			let t190 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t189, 120);
			let t191 = ix_on(live, t38);
			let t192 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t191, 120);
			let t193 = ix_on(live, t38);
			let t194 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t193, 120);
			let t195 = splat(4u32);
			let t196: R<1> = R([vaddq_u32(t195[0], x2[0])]);
			let t197: R<1>;
			let t198 = bits(&live);
			if t198.count_ones() <= 2 {
				let t199 = core::mem::transmute::<R<2>, [u32; 32]>(t192);
				let t200 = core::mem::transmute::<R<1>, [u32; 16]>(t194);
				let t201 = core::mem::transmute::<R<1>, [u32; 16]>(t196);
				let mut t202 = [0u32; 16];
				let mut t203 = t198;
				while t203 != 0 {
					let j = t203.trailing_zeros() as usize;
					t203 &= t203 - 1;
					let t204 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t199[16 + j] as u64) << 32 | t199[j] as u64) as usize as *const u8, t200[j], t201[j]);
					t202[j] = t204;
				}
				t197 = core::mem::transmute::<[u32; 16], R<1>>(t202);
			} else {
				t197 = i5eb6b67aede8ef98(l, lid0, live, t192, t194, t196);
			}
			let t205: R<1> = R([t197[0]]);
			let t206 = t190 + cat_w(t205, Z1);
			x8 = lda_u32(t206, live);
			let t207 = ix_on(live, t38);
			let t208 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t207, 120);
			let t209: R<1>;
			let t210 = bits(&live);
			if t210.count_ones() <= 2 {
				let t211 = core::mem::transmute::<R<2>, [u32; 32]>(t208);
				let t212 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
				let mut t213 = [0u32; 16];
				let mut t214 = t210;
				while t214 != 0 {
					let j = t214.trailing_zeros() as usize;
					t214 &= t214 - 1;
					let t215: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
					let t216 = i621bfe29fa52caec(l, lid0, splat(u32::MAX), ((t211[16 + j] as u64) << 32 | t211[j] as u64) as usize as *const u8, t215, t212[j]);
					t213[j] = t216;
				}
				t209 = core::mem::transmute::<[u32; 16], R<1>>(t213);
			} else {
				t209 = i67450eabfa9fb49f(l, lid0, live, t208, x0b.wrapping_add(40u64 as usize), x0i, x5);
			}
			x9 = t209;
			let t217 = splat(2147483648u32);
			let t218: R<1> = R([vandq_u32(x8[0], t217[0])]);
			let t219 = Z1;
			let t220: R<1> = R([vcneq_u32(t218[0], t219[0])]);
			let t221: R<1> = R([vcneq_u32(x9[0], t109[0])]);
			let t222: R<1> = R([vandq_u32(t220[0], t221[0])]);
			let t223: R<1> = R([vandq_u32(live[0], t222[0])]);
			if any(&t223) {
				let t224 = ix_on(t223, t38);
				let t225 = ld_u64(x0b as *const u8, t224, 120);
				let t226: R<2>;
				let t227 = bits(&t223);
				if t227.count_ones() <= 2 {
					let t228 = core::mem::transmute::<R<2>, [u32; 32]>(t225);
					let t229 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
					let t230 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
					let t231 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
					let mut t232 = [0u32; 32];
					let mut t233 = t227;
					while t233 != 0 {
						let j = t233.trailing_zeros() as usize;
						t233 &= t233 - 1;
						let t234: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
						let t235 = i303338d114a2f49b(l, lid0, splat(u32::MAX), ((t228[16 + j] as u64) << 32 | t228[j] as u64) as usize as *const u8, t234, t229[j], t230[j], t231[j]);
						let t236: u64 = t235 as u64;
						t232[j] = t236 as u32;
						t232[16 + j] = (t236 >> 32) as u32;
					}
					t226 = core::mem::transmute::<[u32; 32], R<2>>(t232);
				} else {
					t226 = if796bf8a4b5ebf82(l, lid0, t223, t225, x0b.wrapping_add(40u64 as usize), x0i, x9, x8, x3);
				}
				res = R(core::array::from_fn(|r| vbslq_u32(t223[0], t226[r], res[r])));
				live = R([vbicq_u32(live[0], t223[0])]);
			}
			if any(&live) {
				let t237 = ix_on(live, t38);
				let t238 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t237, 120);
				let t239: R<1>;
				let t240 = bits(&live);
				if t240.count_ones() <= 2 {
					let t241 = core::mem::transmute::<R<2>, [u32; 32]>(t238);
					let t242 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
					let mut t243 = [0u32; 16];
					let mut t244 = t240;
					while t244 != 0 {
						let j = t244.trailing_zeros() as usize;
						t244 &= t244 - 1;
						let t245 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t241[16 + j] as u64) << 32 | t241[j] as u64) as usize as *const u8, t242[j]);
						t243[j] = t245;
					}
					t239 = core::mem::transmute::<[u32; 16], R<1>>(t243);
				} else {
					t239 = i4e7f85ed6c92bde8(l, lid0, live, t238, x4);
				}
				let t246: R<1>;
				let t247 = bits(&live);
				if t247.count_ones() <= 2 {
					let t248 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
					let t249 = core::mem::transmute::<R<1>, [u32; 16]>(t239);
					let t250 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
					let mut t251 = [0u32; 16];
					let mut t252 = t247;
					while t252 != 0 {
						let j = t252.trailing_zeros() as usize;
						t252 &= t252 - 1;
						let t253 = i754bee682957cf06(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t248[j], t249[j], t250[j] as i32);
						t251[j] = t253;
					}
					t246 = core::mem::transmute::<[u32; 16], R<1>>(t251);
				} else {
					t246 = i8a70d4d3166e613b(l, lid0, live, x0b, x0i, x5, t239, x7);
				}
				x10 = t246;
				let t254 = ix_on(live, t38);
				let t255 = ld_u64(x0b as *const u8, t254, 120);
				let t256 = ix_on(live, t38);
				let t257 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t256, 120);
				let t258 = id041e61e9b17bce2(l, lid0, live, t255, t257, x5, x10, x8, x3);
				res = R(core::array::from_fn(|r| vbslq_u32(live[0], t258[r], res[r])));
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `enc_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id47e4bae4f3c2c62(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: *const u8, x3b: *const u8, x3i: u32) -> [[u8; 192]; 16] {
	let mut x4 = [[0u8; 192]; 16];
	let mut live = k;
	let mut res: [[u8; 192]; 16] = [[0u8; 192]; 16];
	if !any(&live) { return res; }
	let t0 = ie3ca8e513f38f25e(l, lid0, live, x0b, x0i, x2);
	let t1 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(192)) as *mut u8, 80); } }
	let t2 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t2[j] != 0 { core::ptr::copy((x3b as *const u8).wrapping_add((x3i.wrapping_add(j as u32) as usize).wrapping_mul(104)), ((x4.as_mut_ptr() as *const u8).wrapping_add(80u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(192)) as *mut u8, 104); } }
	let t3 = iota(x1i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u64(x1b as *const u8, t4, 64);
	let t6 = iota(x3i);
	let t7 = ix_on(live, t6);
	let t8 = ld_u32(x3b.wrapping_add(24u64 as usize) as *const u8, t7, 104);
	let t9 = ix_on(live, t6);
	let t10 = ld_u32(x3b.wrapping_add(28u64 as usize) as *const u8, t9, 104);
	let t11 = i869658fcd4733343(l, lid0, live, t5, 32u32, t8, t10);
	let t12 = iota(0u32);
	let t13 = words1(t12);
	stj_u32(live, t11, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(184u64 as usize) as *mut u8).add(t13[j] as usize * 192));
	for j in 0..16 { { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(192)) as *const [u8; 192]).read_unaligned(); } }
	return res;
}

/// `rl_find`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id498eff907f92423(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	let t0 = Z1;
	let t1: R<1> = R([vceqq_u32(x1[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat(4294967295u32);
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		x2 = 0u32;
		let mut t4 = live;
		loop {
			let t5: R<1>;
			let t6 = bits(&t4);
			if t6.count_ones() <= 2 {
				let t7 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
				let mut t8 = [0u32; 16];
				let mut t9 = t6;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = i0b93bd43c346be7b(l, lid0, splat(u32::MAX), ((t7[16 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8);
					t8[j] = t10;
				}
				t5 = core::mem::transmute::<[u32; 16], R<1>>(t8);
			} else {
				t5 = i7565f67111ae4a23(l, lid0, t4, x0);
			}
			let t11 = splat(x2);
			let t12: R<1> = R([vcltq_u32(t11[0], t5[0])]);
			t4 = R([vandq_u32(t4[0], t12[0])]);
			if !any(&t4) { break; }
			let t13: R<1>;
			let t14 = bits(&t4);
			if t14.count_ones() <= 2 {
				let t15 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
				let mut t16 = [0u32; 16];
				let mut t17 = t14;
				while t17 != 0 {
					let j = t17.trailing_zeros() as usize;
					t17 &= t17 - 1;
					let t18 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t15[16 + j] as u64) << 32 | t15[j] as u64) as usize as *const u8, x2, 0u32);
					t16[j] = t18;
				}
				t13 = core::mem::transmute::<[u32; 16], R<1>>(t16);
			} else {
				let t19 = splat(x2);
				t13 = i5fc9e3d704c246fd(l, lid0, t4, x0, t19, 0u32);
			}
			let t20: R<1> = R([vceqq_u32(t13[0], x1[0])]);
			let t21: R<1> = R([vandq_u32(t4[0], t20[0])]);
			{
				let t22 = splat(x2);
				res = R([vbslq_u32(t21[0], t22[0], res[0])]);
				live = R([vbicq_u32(live[0], t21[0])]);
			}
			let t23: R<1> = R([vandq_u32(t4[0], live[0])]);
			let t24 = x2;
			x2 = x2.wrapping_add(1u32);
			t4 = R([vandq_u32(t4[0], live[0])]);
		}
		if any(&live) {
			let t25 = splat(4294967295u32);
			res = R([vbslq_u32(live[0], t25[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `ukl_atomic_add`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id4b06221d51aeabb(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
	let t1 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
	let mut t2 = [0u32; 16];
	let t3 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t3[j] != 0 { t2[j] = AtomicU32::from_ptr((((t0[16 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32).fetch_add(t1[j] as u32, Relaxed) as u32; } }
	return res;
}

/// `sk_label_add`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id4f92de0a7d7b1fd(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: i64, x2: u64) -> bool {
	let mut x3: u32 = 0;
	let mut x4: u64 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let t0 = i0811a12302195364(l, lid0, live, x1);
	if !(t0) {
		res = 0i32 != 0;
		return res;
	}
	let mut t1: bool = (x0.wrapping_add(56usize) as *const u64).read_unaligned() >= 1024u64;
	if t1 {
		let t2 = if83b8e17a12650f2(l, lid0, live, x0, x1);
		t1 = (x0.wrapping_add(18768usize).wrapping_add((t2 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() == (-1i64);
	}
	if t1 {
		res = 0i32 != 0;
		return res;
	}
	ia24cedc4624d8b5a(l, lid0, live, x0);
	x3 = if83b8e17a12650f2(l, lid0, live, x0, x1);
	if (((x0.wrapping_add(18768usize).wrapping_add((((x3) as u64)).wrapping_mul(16u64) as usize).wrapping_add((0u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()) == (-1i64)) {
		(x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(x1);
		(x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(0i64);
		let t3 = (x0.wrapping_add(56usize) as *const u64).read_unaligned();
		(x0.wrapping_add(56usize) as *mut u64).write_unaligned((x0.wrapping_add(56usize) as *const u64).read_unaligned().wrapping_add(1u64));
	} else {
		if (((x0.wrapping_add(18768usize).wrapping_add((((x3) as u64)).wrapping_mul(16u64) as usize).wrapping_add((1u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()) == (0i64)) {
			let t4 = (x0.wrapping_add(72usize) as *const u64).read_unaligned();
			(x0.wrapping_add(72usize) as *mut u64).write_unaligned((x0.wrapping_add(72usize) as *const u64).read_unaligned().wrapping_sub(1u64));
		}
	}
	x4 = (x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
	(x0.wrapping_add(64usize) as *mut u64).write_unaligned((x0.wrapping_add(64usize) as *const u64).read_unaligned().wrapping_add(2u64.wrapping_mul(x4).wrapping_mul(x2).wrapping_add(x2.wrapping_mul(x2))));
	(x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned((x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned().wrapping_add(x2 as i64));
	res = 1i32 != 0;
	return res;
}

/// `own_live`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id5019798cab85063(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3b: *const u8, x3i: u32, x4: R<1>) -> R<1> {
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
		x5 = id1e6d6f514178b21(l, lid0, live, x3b, x3i, x4);
		x6 = x1;
		let mut t4 = live;
		loop {
			let t5: R<1> = R([vcneq_u32(x6[0], x2[0])]);
			t4 = R([vandq_u32(t4[0], t5[0])]);
			if !any(&t4) { break; }
			let t6 = i9e24036e895ce2cd(l, lid0, t4, x0, x6);
			let t7 = i0cb6125acced8fae(l, lid0, t4, t6.as_ptr(), x3b, x3i, x5, x4);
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

