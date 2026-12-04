//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wv_xvalue`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i225125ef7f8d5760(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<2> {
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
		let t29: R<2>;
		let t30 = bits(&t6);
		if t30.count_ones() <= 2 {
			let t31 = core::mem::transmute::<R<2>, [u32; 32]>(t9);
			let t32 = core::mem::transmute::<R<1>, [u32; 16]>(t28);
			let mut t33 = [0u32; 32];
			let mut t34 = t30;
			while t34 != 0 {
				let j = t34.trailing_zeros() as usize;
				t34 &= t34 - 1;
				let t35 = i358eb926e38b5413(l, lid0, splat(u32::MAX), ((t31[16 + j] as u64) << 32 | t31[j] as u64) as usize as *const u8, t32[j]);
				let t36: u64 = t35 as u64;
				t33[j] = t36 as u32;
				t33[16 + j] = (t36 >> 32) as u32;
			}
			t29 = core::mem::transmute::<[u32; 32], R<2>>(t33);
		} else {
			t29 = i161679ae21517bdb(l, lid0, t6, t9, t28);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(t6[0], t29[r], res[r])));
		live = R([vbicq_u32(live[0], t6[0])]);
	}
	if any(&live) {
		let t37 = iota(x0i);
		let t38 = ix_on(live, t37);
		let t39 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t38, 120);
		let t40 = ix_on(live, t37);
		let t41 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t40, 120);
		let t42 = ix_on(live, t37);
		let t43 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t42, 120);
		let t44 = ix_on(live, t37);
		let t45 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t44, 120);
		let t46: R<1>;
		let t47 = bits(&live);
		if t47.count_ones() <= 2 {
			let t48 = core::mem::transmute::<R<2>, [u32; 32]>(t43);
			let t49 = core::mem::transmute::<R<1>, [u32; 16]>(t45);
			let mut t50 = [0u32; 16];
			let mut t51 = t47;
			while t51 != 0 {
				let j = t51.trailing_zeros() as usize;
				t51 &= t51 - 1;
				let t52 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t48[16 + j] as u64) << 32 | t48[j] as u64) as usize as *const u8, t49[j], 0u32);
				t50[j] = t52;
			}
			t46 = core::mem::transmute::<[u32; 16], R<1>>(t50);
		} else {
			let t53 = Z1;
			t46 = i5eb6b67aede8ef98(l, lid0, live, t43, t45, t53);
		}
		let t54: R<1> = R([t46[0]]);
		let t55 = t41 + cat_w(t54, Z1);
		let t56 = lda_u32(t55, live);
		let t57: R<1>;
		let t58 = bits(&live);
		if t58.count_ones() <= 2 {
			let t59 = core::mem::transmute::<R<2>, [u32; 32]>(t39);
			let t60 = core::mem::transmute::<R<1>, [u32; 16]>(t56);
			let t61 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t62 = [0u32; 16];
			let mut t63 = t58;
			while t63 != 0 {
				let j = t63.trailing_zeros() as usize;
				t63 &= t63 - 1;
				let t64 = i9dffd2ab33210322(l, lid0, splat(u32::MAX), ((t59[16 + j] as u64) << 32 | t59[j] as u64) as usize as *const u8, t60[j], t61[j]);
				t62[j] = t64;
			}
			t57 = core::mem::transmute::<[u32; 16], R<1>>(t62);
		} else {
			t57 = i21bfdb6cd051c4a6(l, lid0, live, t39, t56, x2);
		}
		x4 = t57;
		let t65 = ix_on(live, t37);
		let t66 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t65, 120);
		let t67 = ix_on(live, t37);
		let t68 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t67, 120);
		let t69: R<1>;
		let t70 = bits(&live);
		if t70.count_ones() <= 2 {
			let t71 = core::mem::transmute::<R<2>, [u32; 32]>(t68);
			let t72 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
			let mut t73 = [0u32; 16];
			let mut t74 = t70;
			while t74 != 0 {
				let j = t74.trailing_zeros() as usize;
				t74 &= t74 - 1;
				let t75 = i45f0b33370fd0a0b(l, lid0, splat(u32::MAX), ((t71[16 + j] as u64) << 32 | t71[j] as u64) as usize as *const u8, t72[j]);
				t73[j] = t75;
			}
			t69 = core::mem::transmute::<[u32; 16], R<1>>(t73);
		} else {
			t69 = i7c06c1558ed043dc(l, lid0, live, t68, x4);
		}
		let t76: R<1>;
		let t77 = bits(&live);
		if t77.count_ones() <= 2 {
			let t78 = core::mem::transmute::<R<2>, [u32; 32]>(t66);
			let t79 = core::mem::transmute::<R<1>, [u32; 16]>(t69);
			let mut t80 = [0u32; 16];
			let mut t81 = t77;
			while t81 != 0 {
				let j = t81.trailing_zeros() as usize;
				t81 &= t81 - 1;
				let t82 = ia84cdeba6a5c086c(l, lid0, splat(u32::MAX), ((t78[16 + j] as u64) << 32 | t78[j] as u64) as usize as *const u8, t79[j]);
				t80[j] = vgetq_lane_u32::<0>(t82[0]);
			}
			t76 = core::mem::transmute::<[u32; 16], R<1>>(t80);
		} else {
			t76 = id498eff907f92423(l, lid0, live, t66, t69);
		}
		x5 = t76;
		let t83 = ix_on(live, t37);
		let t84 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t83, 120);
		let t85: R<1>;
		let t86 = bits(&live);
		if t86.count_ones() <= 2 {
			let t87 = core::mem::transmute::<R<2>, [u32; 32]>(t84);
			let t88 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
			let mut t89 = [0u32; 16];
			let mut t90 = t86;
			while t90 != 0 {
				let j = t90.trailing_zeros() as usize;
				t90 &= t90 - 1;
				let t91 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t87[16 + j] as u64) << 32 | t87[j] as u64) as usize as *const u8, t88[j]);
				t89[j] = t91;
			}
			t85 = core::mem::transmute::<[u32; 16], R<1>>(t89);
		} else {
			t85 = i4e7f85ed6c92bde8(l, lid0, live, t84, x4);
		}
		let t92 = splat(2u32);
		let t93: R<1> = R([vceqq_u32(t85[0], t92[0])]);
		let mut t94 = Z1;
		let t95: R<1> = R([vandq_u32(live[0], t93[0])]);
		let t96: R<1> = R([vbicq_u32(live[0], t93[0])]);
		if any(&t95) {
			let t97 = ix_on(t95, t37);
			let t98 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t97, 120);
			let t99: R<1>;
			let t100 = bits(&t95);
			if t100.count_ones() <= 2 {
				let t101 = core::mem::transmute::<R<2>, [u32; 32]>(t98);
				let t102 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
				let mut t103 = [0u32; 16];
				let mut t104 = t100;
				while t104 != 0 {
					let j = t104.trailing_zeros() as usize;
					t104 &= t104 - 1;
					let t105: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
					let t106 = i9485cf7ab08bfcc9(l, lid0, splat(u32::MAX), ((t101[16 + j] as u64) << 32 | t101[j] as u64) as usize as *const u8, t105, t102[j]);
					t103[j] = t106;
				}
				t99 = core::mem::transmute::<[u32; 16], R<1>>(t103);
			} else {
				t99 = i173f440489d068de(l, lid0, t95, t98, x0b.wrapping_add(40u64 as usize), x0i, x5);
			}
			t94 = R([vbslq_u32(t95[0], t99[0], t94[0])]);
		}
		{
			let t107 = splat(4294967295u32);
			t94 = R([vbslq_u32(t96[0], t107[0], t94[0])]);
		}
		x6 = t94;
		let t108 = splat(4294967295u32);
		let t109: R<1> = R([vcneq_u32(x6[0], t108[0])]);
		let t110: R<1> = R([vandq_u32(live[0], t109[0])]);
		if any(&t110) {
			let t111 = ix_on(t110, t37);
			let t112 = ld_u64(x0b as *const u8, t111, 120);
			let t113: R<2>;
			let t114 = bits(&t110);
			if t114.count_ones() <= 2 {
				let t115 = core::mem::transmute::<R<2>, [u32; 32]>(t112);
				let t116 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
				let mut t117 = [0u32; 32];
				let mut t118 = t114;
				while t118 != 0 {
					let j = t118.trailing_zeros() as usize;
					t118 &= t118 - 1;
					let t119: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
					let t120 = ic7abe6beb690d881(l, lid0, splat(u32::MAX), ((t115[16 + j] as u64) << 32 | t115[j] as u64) as usize as *const u8, t119, t116[j]);
					let t121: u64 = t120 as usize as u64;
					t117[j] = t121 as u32;
					t117[16 + j] = (t121 >> 32) as u32;
				}
				t113 = core::mem::transmute::<[u32; 32], R<2>>(t117);
			} else {
				t113 = id493316f453e935e(l, lid0, t110, t112, x0b.wrapping_add(40u64 as usize), x0i, x6);
			}
			let t122 = ix_on(t110, t37);
			let t123 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t122, 120);
			let t124 = ix_on(t110, t37);
			let t125 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t124, 120);
			let t126 = ix_on(t110, t37);
			let t127 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t126, 120);
			let t128 = splat(4u32);
			let t129: R<1> = R([vaddq_u32(t128[0], x2[0])]);
			let t130: R<1>;
			let t131 = bits(&t110);
			if t131.count_ones() <= 2 {
				let t132 = core::mem::transmute::<R<2>, [u32; 32]>(t125);
				let t133 = core::mem::transmute::<R<1>, [u32; 16]>(t127);
				let t134 = core::mem::transmute::<R<1>, [u32; 16]>(t129);
				let mut t135 = [0u32; 16];
				let mut t136 = t131;
				while t136 != 0 {
					let j = t136.trailing_zeros() as usize;
					t136 &= t136 - 1;
					let t137 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t132[16 + j] as u64) << 32 | t132[j] as u64) as usize as *const u8, t133[j], t134[j]);
					t135[j] = t137;
				}
				t130 = core::mem::transmute::<[u32; 16], R<1>>(t135);
			} else {
				t130 = i5eb6b67aede8ef98(l, lid0, t110, t125, t127, t129);
			}
			let t138: R<1> = R([t130[0]]);
			let t139 = t123 + cat_w(t138, Z1);
			let t140 = lda_u32(t139, t110);
			let t141: R<2>;
			let t142 = bits(&t110);
			if t142.count_ones() <= 2 {
				let t143 = core::mem::transmute::<R<2>, [u32; 32]>(t113);
				let t144 = core::mem::transmute::<R<1>, [u32; 16]>(t140);
				let t145 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
				let mut t146 = [0u32; 32];
				let mut t147 = t142;
				while t147 != 0 {
					let j = t147.trailing_zeros() as usize;
					t147 &= t147 - 1;
					let t148 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t143[16 + j] as u64) << 32 | t143[j] as u64) as usize as *const u8, t144[j], t145[j]);
					let t149: u64 = t148 as u64;
					t146[j] = t149 as u32;
					t146[16 + j] = (t149 >> 32) as u32;
				}
				t141 = core::mem::transmute::<[u32; 32], R<2>>(t146);
			} else {
				t141 = ida10d64194e4ab8c(l, lid0, t110, t113, t140, x3);
			}
			res = R(core::array::from_fn(|r| vbslq_u32(t110[0], t141[r], res[r])));
			live = R([vbicq_u32(live[0], t110[0])]);
		}
		if any(&live) {
			let t150 = ix_on(live, t37);
			let t151 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t150, 120);
			let t152 = ix_on(live, t37);
			let t153 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t152, 120);
			let t154 = ix_on(live, t37);
			let t155 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t154, 120);
			let t156: R<1>;
			let t157 = bits(&live);
			if t157.count_ones() <= 2 {
				let t158 = core::mem::transmute::<R<2>, [u32; 32]>(t153);
				let t159 = core::mem::transmute::<R<1>, [u32; 16]>(t155);
				let mut t160 = [0u32; 16];
				let mut t161 = t157;
				while t161 != 0 {
					let j = t161.trailing_zeros() as usize;
					t161 &= t161 - 1;
					let t162 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t158[16 + j] as u64) << 32 | t158[j] as u64) as usize as *const u8, t159[j], 2u32);
					t160[j] = t162;
				}
				t156 = core::mem::transmute::<[u32; 16], R<1>>(t160);
			} else {
				t156 = i5eb6b67aede8ef98(l, lid0, live, t153, t155, t92);
			}
			let t163: R<1> = R([t156[0]]);
			let t164 = t151 + cat_w(t163, Z1);
			x7 = lda_u32(t164, live);
			let t165 = ix_on(live, t37);
			let t166 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t165, 120);
			let t167: R<1>;
			let t168 = bits(&live);
			if t168.count_ones() <= 2 {
				let t169 = core::mem::transmute::<R<2>, [u32; 32]>(t166);
				let t170 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
				let mut t171 = [0u32; 16];
				let mut t172 = t168;
				while t172 != 0 {
					let j = t172.trailing_zeros() as usize;
					t172 &= t172 - 1;
					let t173 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t169[16 + j] as u64) << 32 | t169[j] as u64) as usize as *const u8, t170[j]);
					t171[j] = t173;
				}
				t167 = core::mem::transmute::<[u32; 16], R<1>>(t171);
			} else {
				t167 = i4e7f85ed6c92bde8(l, lid0, live, t166, x4);
			}
			let t174: R<1> = R([vceqq_u32(t167[0], t92[0])]);
			let t175: R<1> = R([vandq_u32(live[0], t174[0])]);
			let mut t176: R<1> = t174;
			if any(&t175) {
				let t177 = ix_on(t175, t37);
				let t178 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t177, 120);
				let t179: R<1>;
				let t180 = bits(&t175);
				if t180.count_ones() <= 2 {
					let t181 = core::mem::transmute::<R<2>, [u32; 32]>(t178);
					let t182 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
					let mut t183 = [0u32; 16];
					let mut t184 = t180;
					while t184 != 0 {
						let j = t184.trailing_zeros() as usize;
						t184 &= t184 - 1;
						let t185 = ia7b8c25dc87fa410(l, lid0, splat(u32::MAX), ((t181[16 + j] as u64) << 32 | t181[j] as u64) as usize as *const u8, t182[j]);
						t183[j] = if t185 { u32::MAX } else { 0 };
					}
					t179 = core::mem::transmute::<[u32; 16], R<1>>(t183);
				} else {
					t179 = i9b718872bf565273(l, lid0, t175, t178, x4);
				}
				t176 = R([vbslq_u32(t175[0], t179[0], t176[0])]);
			}
			let t186: R<1> = R([vandq_u32(live[0], t176[0])]);
			{
				let t187: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x7[0])))]);
				x7 = R([vbslq_u32(t186[0], t187[0], x7[0])]);
			}
			let t188 = ix_on(live, t37);
			let t189 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t188, 120);
			let t190 = ix_on(live, t37);
			let t191 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t190, 120);
			let t192 = ix_on(live, t37);
			let t193 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t192, 120);
			let t194 = splat(4u32);
			let t195: R<1> = R([vaddq_u32(t194[0], x2[0])]);
			let t196: R<1>;
			let t197 = bits(&live);
			if t197.count_ones() <= 2 {
				let t198 = core::mem::transmute::<R<2>, [u32; 32]>(t191);
				let t199 = core::mem::transmute::<R<1>, [u32; 16]>(t193);
				let t200 = core::mem::transmute::<R<1>, [u32; 16]>(t195);
				let mut t201 = [0u32; 16];
				let mut t202 = t197;
				while t202 != 0 {
					let j = t202.trailing_zeros() as usize;
					t202 &= t202 - 1;
					let t203 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t198[16 + j] as u64) << 32 | t198[j] as u64) as usize as *const u8, t199[j], t200[j]);
					t201[j] = t203;
				}
				t196 = core::mem::transmute::<[u32; 16], R<1>>(t201);
			} else {
				t196 = i5eb6b67aede8ef98(l, lid0, live, t191, t193, t195);
			}
			let t204: R<1> = R([t196[0]]);
			let t205 = t189 + cat_w(t204, Z1);
			x8 = lda_u32(t205, live);
			let t206 = ix_on(live, t37);
			let t207 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t206, 120);
			let t208: R<1>;
			let t209 = bits(&live);
			if t209.count_ones() <= 2 {
				let t210 = core::mem::transmute::<R<2>, [u32; 32]>(t207);
				let t211 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
				let mut t212 = [0u32; 16];
				let mut t213 = t209;
				while t213 != 0 {
					let j = t213.trailing_zeros() as usize;
					t213 &= t213 - 1;
					let t214: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
					let t215 = i621bfe29fa52caec(l, lid0, splat(u32::MAX), ((t210[16 + j] as u64) << 32 | t210[j] as u64) as usize as *const u8, t214, t211[j]);
					t212[j] = t215;
				}
				t208 = core::mem::transmute::<[u32; 16], R<1>>(t212);
			} else {
				t208 = i5729ddc6d5959468(l, lid0, live, t207, x0b.wrapping_add(40u64 as usize), x0i, x5);
			}
			x9 = t208;
			let t216 = splat(2147483648u32);
			let t217: R<1> = R([vandq_u32(x8[0], t216[0])]);
			let t218 = Z1;
			let t219: R<1> = R([vcneq_u32(t217[0], t218[0])]);
			let t220: R<1> = R([vcneq_u32(x9[0], t108[0])]);
			let t221: R<1> = R([vandq_u32(t219[0], t220[0])]);
			let t222: R<1> = R([vandq_u32(live[0], t221[0])]);
			if any(&t222) {
				let t223 = ix_on(t222, t37);
				let t224 = ld_u64(x0b as *const u8, t223, 120);
				let t225: R<2>;
				let t226 = bits(&t222);
				if t226.count_ones() <= 2 {
					let t227 = core::mem::transmute::<R<2>, [u32; 32]>(t224);
					let t228 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
					let t229 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
					let t230 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
					let mut t231 = [0u32; 32];
					let mut t232 = t226;
					while t232 != 0 {
						let j = t232.trailing_zeros() as usize;
						t232 &= t232 - 1;
						let t233: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
						let t234 = i303338d114a2f49b(l, lid0, splat(u32::MAX), ((t227[16 + j] as u64) << 32 | t227[j] as u64) as usize as *const u8, t233, t228[j], t229[j], t230[j]);
						let t235: u64 = t234 as u64;
						t231[j] = t235 as u32;
						t231[16 + j] = (t235 >> 32) as u32;
					}
					t225 = core::mem::transmute::<[u32; 32], R<2>>(t231);
				} else {
					t225 = i8cf5a5808511f26c(l, lid0, t222, t224, x0b.wrapping_add(40u64 as usize), x0i, x9, x8, x3);
				}
				res = R(core::array::from_fn(|r| vbslq_u32(t222[0], t225[r], res[r])));
				live = R([vbicq_u32(live[0], t222[0])]);
			}
			if any(&live) {
				let t236 = ix_on(live, t37);
				let t237 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t236, 120);
				let t238: R<1>;
				let t239 = bits(&live);
				if t239.count_ones() <= 2 {
					let t240 = core::mem::transmute::<R<2>, [u32; 32]>(t237);
					let t241 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
					let mut t242 = [0u32; 16];
					let mut t243 = t239;
					while t243 != 0 {
						let j = t243.trailing_zeros() as usize;
						t243 &= t243 - 1;
						let t244 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t240[16 + j] as u64) << 32 | t240[j] as u64) as usize as *const u8, t241[j]);
						t242[j] = t244;
					}
					t238 = core::mem::transmute::<[u32; 16], R<1>>(t242);
				} else {
					t238 = i4e7f85ed6c92bde8(l, lid0, live, t237, x4);
				}
				let t245: R<1>;
				let t246 = bits(&live);
				if t246.count_ones() <= 2 {
					let t247 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
					let t248 = core::mem::transmute::<R<1>, [u32; 16]>(t238);
					let t249 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
					let mut t250 = [0u32; 16];
					let mut t251 = t246;
					while t251 != 0 {
						let j = t251.trailing_zeros() as usize;
						t251 &= t251 - 1;
						let t252 = i754bee682957cf06(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t247[j], t248[j], t249[j] as i32);
						t250[j] = t252;
					}
					t245 = core::mem::transmute::<[u32; 16], R<1>>(t250);
				} else {
					t245 = ib7942784f7b0431c(l, lid0, live, x0b, x0i, x5, t238, x7);
				}
				x10 = t245;
				let t253 = ix_on(live, t37);
				let t254 = ld_u64(x0b as *const u8, t253, 120);
				let t255 = ix_on(live, t37);
				let t256 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t255, 120);
				let t257 = i189034838530b6a4(l, lid0, live, t254, t256, x5, x10, x8, x3);
				res = R(core::array::from_fn(|r| vbslq_u32(live[0], t257[r], res[r])));
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `own_live`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i227beb6bc723ced3(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3b: *const u8, x3i: u32, x4: R<1>) -> R<1> {
	let mut x7: u32 = 0;
	let mut x6 = Z1;
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i10ec3b94461d31fe(l, lid0, live, x3b, x3i, x4);
	let t1: R<1> = R([vmvnq_u32(t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		x5 = id8932426a18c2baa(l, lid0, live, x3b, x3i, x4);
		x6 = x1;
		let mut t4 = live;
		loop {
			let t5: R<1> = R([vcneq_u32(x6[0], x2[0])]);
			t4 = R([vandq_u32(t4[0], t5[0])]);
			if !any(&t4) { break; }
			let t6 = i134db8613b1ab0de(l, lid0, t4, x0, x6);
			let t7 = idade35b8ede3e46d(l, lid0, t4, t6.as_ptr() as *const u8, 0u32, x3b, x3i, x5, x4);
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

/// `packed_perm`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i227c51ba3514b5aa(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<2> {
	let mut x3: u32 = 0;
	let mut x4 = Z1;
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(40u32);
	let t1 = i9b1c3f4b861184ea(l, lid0, live, x0, t0, 8u32);
	let t2: R<1> = R([t1[0]]);
	x2 = x0 + cat_w(t2, Z1);
	let t3 = addrs_w(x2, live);
	x3 = 0u32;
	let t4 = x0 + splat64(12u64);
	x4 = lda_u32(t4, live);
	let mut t5 = live;
	loop {
		let t6 = splat(x3);
		let t7: R<1> = R([vcltq_u32(t6[0], x4[0])]);
		t5 = R([vandq_u32(t5[0], t7[0])]);
		if !any(&t5) { break; }
		let t8 = x2 + splat64(x3.wrapping_mul(200u32) as u64);
		let t9: [usize; 16] = core::array::from_fn(|j| t3[j].wrapping_add((x3.wrapping_mul(200u32) as u64) as u64 as usize));
		let t10 = t8 + splat64(0u64);
		let t11: [usize; 16] = core::array::from_fn(|j| t9[j].wrapping_add(0u64 as u64 as usize));
		let t12 = ldj_u32(|j| (t11[j] as *const u8) as *const u8);
		let t13: R<1> = R([vceqq_u32(t12[0], x1[0])]);
		let t14: R<1> = R([vandq_u32(t5[0], t13[0])]);
		{
			let t15 = x2 + splat64(x3.wrapping_mul(200u32) as u64);
			let t16: [usize; 16] = core::array::from_fn(|j| t3[j].wrapping_add((x3.wrapping_mul(200u32) as u64) as u64 as usize));
			res = R(core::array::from_fn(|r| vbslq_u32(t14[0], t15[r], res[r])));
			live = R([vbicq_u32(live[0], t14[0])]);
		}
		let t17: R<1> = R([vandq_u32(t5[0], live[0])]);
		let t18 = x3;
		x3 = x3.wrapping_add(1u32);
		t5 = R([vandq_u32(t5[0], live[0])]);
	}
	if any(&live) {
		let t19 = splat64(0u64);
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t19[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `wave_semi_scan_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2298d1b838032b99(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		x11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = i6c8e98bfafafbb28(l, lid0, live, x12);
		x14 = 0u32;
		x15 = 0u32;
		x16 = 0u32;
		x17 = ibdb7485fa58ac7c8(l, lid0, live, x11);
		x18 = (arg2 as *const u32).read_unaligned();
		x19 = 0u32;
		't11: loop {
			if !(x19 < x13) { break; }
			't12: {
				let t13 = ida1ddee9d697f8f3(l, lid0, live, x12, x19, 3u32);
				x20 = (x12.wrapping_add((t13 as u64) as usize) as *const u32).read_unaligned();
				if (((x20).wrapping_shr((28u32) as u32)) != (3u32)) {
					break 't12;
				}
				let t14 = i72c8acca3779576b(l, lid0, live, x11, x12, x19, x18);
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
		let t21 = i13d2d51d43a9d28e(l, lid0, live, arg5, 4u32, t20);
		if !(t21) {
			return;
		}
		let t22: u64 = 384u32.wrapping_add(4u32.wrapping_mul(x17).wrapping_mul(x22.wrapping_add(x15))) as u64;
		let t23 = i13d2d51d43a9d28e(l, lid0, live, arg5, 7u32, t22);
		if !(t23) {
			return;
		}
		let t24 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(17u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		i8127d746dd807508(l, lid0, live, x11, x12, t24, x13, x18, 3u32);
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
				if (((x29).wrapping_shr((28u32) as u32)) != (3u32)) {
					break 't26;
				}
				let t28 = i72c8acca3779576b(l, lid0, live, x11, x12, x28, x18);
				if t28 {
					let t29 = ida1ddee9d697f8f3(l, lid0, live, x12, x28, 3u32);
					(x12.wrapping_add((t29 as u64) as usize) as *mut u32).write_unaligned(805306368u32 | x27);
					x27 = x27.wrapping_add(x29 & 268435455u32);
				} else {
					let t30 = ida1ddee9d697f8f3(l, lid0, live, x12, x28, 3u32);
					(x12.wrapping_add((t30 as u64) as usize) as *mut u32).write_unaligned(805306368u32 | x26);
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
		let mut t32: bool = 3u32 == 1u32;
		if !t32 {
			t32 = 3u32 == 2u32;
		}
		let mut t33: bool = t32;
		if !t33 {
			t33 = 3u32 == 3u32;
		}
		if t33 {
			(x25.wrapping_add(336usize) as *mut u64).write_unaligned((x25.wrapping_add(336usize) as *const u64).read_unaligned().wrapping_add(x16 as u64));
		}
	}
}

/// `clif_f16_width`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i22e068d52b8a7e04(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 29], x2: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i3cd5bf6e32d1a0bd(l, lid0, live, x0, &mut (*x1), 16u32);
	let t1: R<1> = R([vshlq_u32(t0[0], vnegq_s32(vdupq_n_s32((4u32.wrapping_mul(x2) & 31) as i32)))]);
	let t2 = splat(15u32);
	res = R([vandq_u32(t1[0], t2[0])]);
	return res;
}

/// `pl_kf`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i230c7944570ccdf1(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8) -> [u8; 48] {
    let a0: u64 = (x1 as *const u64).read_unaligned();
    let a1: u64 = (x1.wrapping_add(8usize) as *const u64).read_unaligned();
    let a2: u64 = (x1.wrapping_add(16usize) as *const u64).read_unaligned();
    let a3: u64 = (x1.wrapping_add(24usize) as *const u64).read_unaligned();
    let a4: u64 = (x1.wrapping_add(32usize) as *const u64).read_unaligned();
    let a5: u64 = (x1.wrapping_add(40usize) as *const u64).read_unaligned();
    let a6: u64 = (x1.wrapping_add(48usize) as *const u64).read_unaligned();
    let a7: u64 = (x1.wrapping_add(56usize) as *const u64).read_unaligned();
    let a8: u64 = (x1.wrapping_add(64usize) as *const u64).read_unaligned();
	let mut x2_0: *const u8 = core::ptr::null();
	let mut x2_8: u32 = 0;
	let mut x2_12: u32 = 0;
	let mut x2_16: u32 = 0;
	let mut x2_20: u32 = 0;
	let mut x2_24: u32 = 0;
	let mut x2_28: u32 = 0;
	let mut x2_32: u32 = 0;
	let mut x2_36: u32 = 0;
	let mut x2_40: u32 = 0;
	let mut x2_44: u32 = 0;
	let mut live = k;
	let mut res: [u8; 48] = [0u8; 48];
	if !any(&live) { return res; }
	x2_0 = arg0;
	x2_8 = if6753cef51633a2d(l, lid0, live, a0);
	x2_12 = if6753cef51633a2d(l, lid0, live, a1);
	x2_16 = if6753cef51633a2d(l, lid0, live, a2);
	x2_20 = if6753cef51633a2d(l, lid0, live, a3);
	x2_24 = if6753cef51633a2d(l, lid0, live, a4);
	x2_28 = if6753cef51633a2d(l, lid0, live, a5);
	x2_32 = if6753cef51633a2d(l, lid0, live, a6);
	x2_36 = if6753cef51633a2d(l, lid0, live, a7);
	x2_40 = if6753cef51633a2d(l, lid0, live, a8);
	let mut t0 = [0u8; 48];
	(t0.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x2_0);
	(t0.as_mut_ptr().add(8) as *mut u32).write_unaligned(x2_8);
	(t0.as_mut_ptr().add(12) as *mut u32).write_unaligned(x2_12);
	(t0.as_mut_ptr().add(16) as *mut u32).write_unaligned(x2_16);
	(t0.as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20);
	(t0.as_mut_ptr().add(24) as *mut u32).write_unaligned(x2_24);
	(t0.as_mut_ptr().add(28) as *mut u32).write_unaligned(x2_28);
	(t0.as_mut_ptr().add(32) as *mut u32).write_unaligned(x2_32);
	(t0.as_mut_ptr().add(36) as *mut u32).write_unaligned(x2_36);
	(t0.as_mut_ptr().add(40) as *mut u32).write_unaligned(x2_40);
	(t0.as_mut_ptr().add(44) as *mut u32).write_unaligned(x2_44);
	res = (t0.as_ptr() as *const [u8; 48]).read_unaligned();
	return res;
}

/// `src_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i231739c9ccc8d75f(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<2> {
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
		let t16 = i5380c7fee77a8b27(l, lid0, live, x0b, x0i, x1, &mut x3, &mut x4);
		let mut t17 = Z2;
		let t18: R<1> = R([vandq_u32(live[0], x4[0])]);
		let t19: R<1> = R([vbicq_u32(live[0], x4[0])]);
		if any(&t18) {
			let t20 = ix_on(t18, t0);
			let t21 = ld_u64(x0b as *const u8, t20, 120);
			let t22 = ix_on(t18, t0);
			let t23 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t22, 120);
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

/// `clif_f16_column`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i232915115eac4db6(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: u32) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = i8efd9c99f6e4b838(l, lid0, live, x0, x1, 40u32);
	let t1 = icf82ceb38bc2948b(l, lid0, live, x0, x1, 0u32);
	x4 = x3.wrapping_mul(t0).wrapping_add(t1);
	if ((x2) == (0u32)) {
		res = x4;
		return res;
	}
	let t2 = i8efd9c99f6e4b838(l, lid0, live, x0, x1, 4u32);
	x5 = i5a8e63d4f8652547(l, lid0, live, t2.wrapping_sub(x3.wrapping_shl(10u32 as u32)), 1024u32);
	let t3 = icf82ceb38bc2948b(l, lid0, live, x0, x1, x2);
	res = x4.wrapping_add(x5.wrapping_mul(t3));
	return res;
}

/// `sk_hash`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2359ab7ea0ed9f54(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = i524dbc1ccc23b93c(l, lid0, live, 0u64 as u64 as usize as *const u8, 0u32, x0);
	return res;
}

/// `po_cols`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i23af9ad46a4c4b3d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<1>, x3: R<2>, x4: &mut R<1>) -> R<1> {
	let mut x9: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x11, mut x12] = [Z1; 6];
	let mut x10 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = Z1;
	x5 = t0;
	x6 = t0;
	x7 = t0;
	x8 = ie735f04f972775c6(l, lid0, live, x0, x1b, x1i, x2);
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
		x11 = i65d464ce2b135ffd(l, lid0, t2, x0, x1b, x1i, x2, x9, &mut x10);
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
				let t19 = i5c105e8059eec44f(l, lid0, t17, x0, x1b, x1i, x10, x3);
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
	let t40 = i9e531cc9432afd2f(l, lid0, live, x0, x1b, x1i, x2);
	let t41 = iota(x1i);
	let t42 = ix_on(live, t41);
	let t43 = ld_u64(x1b as *const u8, t42, 64);
	let t44 = i3101405974d17494(l, lid0, live, t43, 27u32);
	let t45 = eq64(t40, t44);
	let t46: R<1> = R([vandq_u32(live[0], t45[0])]);
	if any(&t46) {
		let t47: R<1> = R([vceqq_u32(x7[0], t0[0])]);
		let t48: R<1> = R([vandq_u32(t46[0], t47[0])]);
		let mut t49: R<1> = t47;
		if any(&t48) {
			let t50 = ix_on(t48, t41);
			let t51 = ld_u64(x1b as *const u8, t50, 64);
			let t52 = i04e71a67fac9bfab(l, lid0, t48, x0, x1b, x1i, x2);
			let t53 = ie94ee8b8d91ebc2c(l, lid0, t48, t51, t52, x8, x5, x6, &mut x12);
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
	res = x5;
	return res;
}

/// `enc_field_bits`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i23cab893f6e9a37b(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<2>, x3: R<1>) -> R<2> {
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	let t0: R<1> = R([vshlq_n_u32::<6>(x3[0])]);
	let t1: R<1> = R([vshrq_n_u32::<26>(x3[0])]);
	x4 = cat_w(t0, t1);
	let t2 = x4 + splat64(64u64);
	let t3 = ge64(x0, t2);
	let t4: R<1> = R([x1[0]]);
	let t5 = x0 + cat_w(t4, Z1);
	let t6 = ge64(x4, t5);
	let t7: R<1> = R([vorrq_u32(t3[0], t6[0])]);
	let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
	{
		let t9 = splat64(0u64);
		res = R(core::array::from_fn(|r| vbslq_u32(t8[0], t9[r], res[r])));
		live = R([vbicq_u32(live[0], t8[0])]);
	}
	if any(&live) {
		let t10 = ge64(x0, x4);
		let mut t11 = Z2;
		let t12: R<1> = R([vandq_u32(live[0], t10[0])]);
		let t13: R<1> = R([vbicq_u32(live[0], t10[0])]);
		{
			let t14 = x0 - x4;
			let t15: R<1> = R([t14[0]]);
			let t16: R<1> = R([t15[0]]);
			let t17 = shlv64(x2, t16);
			t11 = R(core::array::from_fn(|r| vbslq_u32(t12[0], t17[r], t11[r])));
		}
		{
			let t18 = x4 - x0;
			let t19: R<1> = R([t18[0]]);
			let t20: R<1> = R([t19[0]]);
			let t21 = shrv64(x2, t20);
			t11 = R(core::array::from_fn(|r| vbslq_u32(t13[0], t21[r], t11[r])));
		}
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t11[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `clif_t_mask`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i23d466352d98c3fc(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	let t0: u64;
	if ((x0) >= (8u32)) {
		t0 = !0u64;
	} else {
		t0 = 1u64.wrapping_shl((x0.wrapping_mul(8u32) as u64) as u32).wrapping_sub(1u64);
	}
	res = t0;
	return res;
}

/// `blk`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i23fa898e87babca6(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> *const u8 {
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	let t0 = i063dfadfd87d1465(l, lid0, live, x0, x1);
	res = (t0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	return res;
}

/// `wv_index`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2427d80b1d72f8b1(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> R<2> {
	let mut x4 = Z1;
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	x3 = splat64(0i64 as u64);
	x4 = id95bbf101a5f5786(l, lid0, live, x0, x1);
	let mut t0 = live;
	let mut t1 = Z1;
	loop {
		let t2 = splat(4294967295u32);
		let t3: R<1> = R([vcneq_u32(x4[0], t2[0])]);
		t0 = R([vandq_u32(vbicq_u32(t0[0], t1[0]), t3[0])]);
		if !any(&t0) { break; }
		let t4 = splat(x2);
		let t5: R<1> = R([vceqq_u32(x4[0], t4[0])]);
		let t6: R<1> = R([vandq_u32(t0[0], t5[0])]);
		if any(&t6) {
			t1 = R([vorrq_u32(t1[0], t6[0])]);
		}
		let t7: R<1> = R([vbicq_u32(vandq_u32(t0[0], live[0]), t1[0])]);
		if any(&t7) {
			let t8: R<1>;
			let t9 = bits(&t7);
			if t9.count_ones() <= 2 {
				let t10 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
				let mut t11 = [0u32; 16];
				let mut t12 = t9;
				while t12 != 0 {
					let j = t12.trailing_zeros() as usize;
					t12 &= t12 - 1;
					let t13 = i37b98ec467f6fefb(l, lid0, splat(u32::MAX), x0, t10[j]);
					t11[j] = vgetq_lane_u32::<0>(t13[0]);
				}
				t8 = core::mem::transmute::<[u32; 16], R<1>>(t11);
			} else {
				let t14 = splat64(x0 as usize as u64);
				t8 = i51349644ca46459e(l, lid0, t7, t14, x4);
			}
			let t15: R<1> = R([vandq_u32(t7[0], t8[0])]);
			{
				let t16 = x3 + splat64(1i64 as u64);
				let t17 = x3;
				x3 = R(core::array::from_fn(|r| vbslq_u32(t15[0], t16[r], x3[r])));
			}
		}
		let t18: R<1> = R([vbicq_u32(vandq_u32(t0[0], live[0]), t1[0])]);
		let t19: R<1>;
		let t20 = bits(&t18);
		if t20.count_ones() <= 2 {
			let t21 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
			let mut t22 = [0u32; 16];
			let mut t23 = t20;
			while t23 != 0 {
				let j = t23.trailing_zeros() as usize;
				t23 &= t23 - 1;
				let t24 = i3f69060f908daa37(l, lid0, splat(u32::MAX), x0, x1, t21[j]);
				t22[j] = vgetq_lane_u32::<0>(t24[0]);
			}
			t19 = core::mem::transmute::<[u32; 16], R<1>>(t22);
		} else {
			let t25 = splat64(x0 as usize as u64);
			let t26 = splat(x1);
			t19 = i4cd3f952feb2586f(l, lid0, t18, t25, t26, x4);
		}
		x4 = t19;
	}
	res = x3;
	return res;
}

/// `po_line_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i24744b29fb2a8696(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: R<1>, x5: R<1>) -> [[u8; 64]; 16] {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x6_0: *const u8 = core::ptr::null();
	let mut x6_8: *const u8 = core::ptr::null();
	let mut x6_16: *const u8 = core::ptr::null();
	let mut x6_60: u32 = 0;
	let [mut x7, mut x8, mut x6_48, mut x6_52, mut x6_56] = [Z1; 5];
	let [mut x6_24, mut x6_32, mut x6_40] = [Z2; 3];
	let mut live = k;
	let mut res: [[u8; 64]; 16] = [[0u8; 64]; 16];
	if !any(&live) { return res; }
	x6_0 = x1;
	x6_8 = x2;
	x6_16 = x3;
	let t0 = ix_on(live, x5);
	let t1 = ld_u32(x1 as *const u8, t0, 1);
	x6_24 = sx64(t1);
	let t2 = splat(4u32);
	let t3: R<1> = R([vaddq_u32(x5[0], t2[0])]);
	let t4 = ix_on(live, t3);
	let t5 = ld_u32(x1 as *const u8, t4, 1);
	x6_32 = sx64(t5);
	let t6: R<1>;
	if ((a0) == (4294967295u32)) {
		t6 = splat(4294967295u32);
	} else {
		t6 = i82d9626498743a19(l, lid0, live, a1, a0, x6_24, x6_32);
	}
	x7 = t6;
	let t7 = splat(4294967295u32);
	let t8: R<1> = R([vceqq_u32(x7[0], t7[0])]);
	let mut t9 = Z2;
	let t10: R<1> = R([vandq_u32(live[0], t8[0])]);
	let t11: R<1> = R([vbicq_u32(live[0], t8[0])]);
	{
		let t12 = splat64(0i64 as u64);
		t9 = R(core::array::from_fn(|r| vbslq_u32(t10[0], t12[r], t9[r])));
	}
	if any(&t11) {
		let t13 = splat64(a1 as usize as u64);
		let t14 = splat(a0);
		let t15 = splat(2u32);
		let t16 = i35c2d45e0abb7129(l, lid0, t11, t13, t14, x7, t15);
		t9 = R(core::array::from_fn(|r| vbslq_u32(t11[0], t16[r], t9[r])));
	}
	x6_40 = t9;
	let t17 = splat(20u32);
	let t18: R<1> = R([vaddq_u32(x5[0], t17[0])]);
	let t19 = ix_on(live, t18);
	let t20 = ld_u32(x1 as *const u8, t19, 1);
	let t21 = splat(2u32);
	let t22: R<1> = R([vceqq_u32(t20[0], t21[0])]);
	let mut t23 = Z1;
	let t24: R<1> = R([vandq_u32(live[0], t22[0])]);
	let t25: R<1> = R([vbicq_u32(live[0], t22[0])]);
	{
		let t26 = splat(1u32);
		t23 = R([vbslq_u32(t24[0], t26[0], t23[0])]);
	}
	{
		let t27 = Z1;
		t23 = R([vbslq_u32(t25[0], t27[0], t23[0])]);
	}
	x6_48 = t23;
	let t28 = splat(1704u32);
	let t29: R<1> = R([vmulq_u32(t28[0], x4[0])]);
	let t30 = splat(336u32);
	x6_56 = R([vaddq_u32(t30[0], t29[0])]);
	x6_52 = Z1;
	let t31 = splat64(0i64 as u64);
	x8 = i9afba33b7673c62b(l, lid0, live, x0, x6_24, x6_32, 1i32 != 0, t31, t31);
	let mut t32 = live;
	loop {
		let t33: R<1> = R([vcneq_u32(x8[0], t7[0])]);
		t32 = R([vandq_u32(t32[0], t33[0])]);
		if !any(&t32) { break; }
		let t34 = x6_52;
		x6_52 = R([vsubq_u32(x6_52[0], t32[0])]);
		let t35: R<1> = R([vandq_u32(t32[0], live[0])]);
		if any(&t35) {
			let t36 = i7d19448374910ed6(l, lid0, t35, x0, x8);
			let t37 = i4482cd6f36c0d1a2(l, lid0, t35, x0, x8);
			x8 = i9afba33b7673c62b(l, lid0, t35, x0, x6_24, x6_32, 0i32 != 0, t36, t37);
		}
	}
	let mut t38 = [[0u8; 64]; 16];
	let t39 = core::mem::transmute::<R<2>, [u32; 32]>(x6_24);
	let t40 = core::mem::transmute::<R<2>, [u32; 32]>(x6_32);
	let t41 = core::mem::transmute::<R<2>, [u32; 32]>(x6_40);
	let t42 = core::mem::transmute::<R<1>, [u32; 16]>(x6_48);
	let t43 = core::mem::transmute::<R<1>, [u32; 16]>(x6_52);
	let t44 = core::mem::transmute::<R<1>, [u32; 16]>(x6_56);
	for j in 0..16 { (t38[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x6_0); (t38[j].as_mut_ptr().add(8) as *mut *const u8).write_unaligned(x6_8); (t38[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned(x6_16); (t38[j].as_mut_ptr().add(24) as *mut i64).write_unaligned(((t39[16 + j] as u64) << 32 | t39[j] as u64) as i64); (t38[j].as_mut_ptr().add(32) as *mut i64).write_unaligned(((t40[16 + j] as u64) << 32 | t40[j] as u64) as i64); (t38[j].as_mut_ptr().add(40) as *mut i64).write_unaligned(((t41[16 + j] as u64) << 32 | t41[j] as u64) as i64); (t38[j].as_mut_ptr().add(48) as *mut u32).write_unaligned(t42[j]); (t38[j].as_mut_ptr().add(52) as *mut u32).write_unaligned(t43[j]); (t38[j].as_mut_ptr().add(56) as *mut u32).write_unaligned(t44[j]); (t38[j].as_mut_ptr().add(60) as *mut u32).write_unaligned(x6_60); }
	for j in 0..16 { { res[j] = (((t38.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)) as *const [u8; 64]).read_unaligned(); } }
	return res;
}

/// `merge_sketch_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i24a353961dbd38e6(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i25387e31e9d877d6(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		t4 = icc6aaa53443cdadb(l, lid0, live, t0.as_ptr());
	}
	res = t4;
	return res;
}

/// `pcol_whole`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i24b587b91393e73c(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<2> {
	let mut x2 = Z1;
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(0u64);
	x2 = lda_u32(t0, live);
	let t1 = x0 + splat64(8u64);
	x3 = icfc42eae69312c46(l, lid0, live, t1, x1);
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
			let t12 = core::mem::transmute::<R<2>, [u32; 32]>(t9);
			let t13 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let mut t14 = [0u32; 32];
			let mut t15 = t11;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i69b7e33750a67faf(l, lid0, splat(u32::MAX), ((t12[16 + j] as u64) << 32 | t12[j] as u64) as u64 as usize as *const u8, t13[j]);
				let t17: u64 = t16 as u64;
				t14[j] = t17 as u32;
				t14[16 + j] = (t17 >> 32) as u32;
			}
			t10 = core::mem::transmute::<[u32; 32], R<2>>(t14);
		} else {
			t10 = icfc42eae69312c46(l, lid0, t6, t9, x1);
		}
		let t18 = t8 | t10;
		t4 = R(core::array::from_fn(|r| vbslq_u32(t6[0], t18[r], t4[r])));
	}
	res = t4;
	return res;
}

/// `blk`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i24e21c856eda1733(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i4980fabf12b12467(l, lid0, live, x0, x1);
	let t1 = t0 + splat64(16u64);
	res = lda_u64(t1, live);
	return res;
}

/// `ranged_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i24e2a540df547c1d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> i64 {
	let mut x3: *const u8 = core::ptr::null();
	let mut x4: *const u8 = core::ptr::null();
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: i64 = 0;
	let mut x8: i64 = 0;
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	let t0 = idbd574e8f70b9cd0(l, lid0, live, x0, 8u32, 4u32);
	x3 = x0.wrapping_add((t0 as u64) as usize).wrapping_add((x2.wrapping_mul(24u32) as u64) as usize);
	let t1 = idbd574e8f70b9cd0(l, lid0, live, x3, 16u32, 8u32);
	x4 = x3.wrapping_add((t1 as u64) as usize);
	x5 = x1.wrapping_shr(12u32 as u32);
	x6 = x1 & 4095u32;
	if (((x3.wrapping_add(8usize) as *const u32).read_unaligned()) == (1u32)) {
		res = i69b7e33750a67faf(l, lid0, live, x4.wrapping_add((x5.wrapping_mul(64u32) as u64) as usize), x6);
		return res;
	}
	x7 = i69b7e33750a67faf(l, lid0, live, x4.wrapping_add((2u32.wrapping_mul(x5).wrapping_mul(64u32) as u64) as usize), x6);
	let t2: *const u8 = x4.wrapping_add((2u32.wrapping_mul(x5).wrapping_add(1u32).wrapping_mul(64u32) as u64) as usize);
	x8 = i69b7e33750a67faf(l, lid0, live, t2, x6);
	res = ((x7 as u64).wrapping_shl(((x3.wrapping_add(4usize) as *const u32).read_unaligned() as u64) as u32) | (x8 as u64)) as i64;
	return res;
}

/// `probe_price`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i24e6915a2d67f2fa(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u64, x3: u32) -> R<2> {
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
		let t4 = i134db8613b1ab0de(l, lid0, t0, t3, x5);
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
				let mut t20 = [0u32; 16];
				let mut t21 = t19;
				while t21 != 0 {
					let j = t21.trailing_zeros() as usize;
					t21 &= t21 - 1;
					let t22: *const u8 = ((t4.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
					let t23 = i1b7af77037dc3ee4(l, lid0, splat(u32::MAX), t22, x2, x3);
					t20[j] = if t23 { u32::MAX } else { 0 };
				}
				t18 = core::mem::transmute::<[u32; 16], R<1>>(t20);
			} else {
				let t24 = splat64(x2);
				let t25 = splat(x3);
				t18 = ife2e909c0022efcc(l, lid0, t11, t4.as_ptr() as *const u8, 0u32, t24, t25);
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

/// `wv_map_holds`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i24f04f632faf7348(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: *const u8, x3: R<1>, x4: R<1>, x5: &mut [R<2>; 16], x6: R<1>) -> R<1> {
    let a0: *const u8 = (x2.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let mut x11: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x7, mut x8, mut x9, mut x10] = [Z1; 4];
	let mut x12 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(268435455u32);
	let t1: R<1> = R([vandq_u32(x4[0], t0[0])]);
	let t2 = splat(1u32);
	x7 = R([vsubq_u32(t1[0], t2[0])]);
	let t3 = splat(2147483648u32);
	let t4: R<1> = R([vandq_u32(x4[0], t3[0])]);
	let t5 = Z1;
	let t6: R<1> = R([vcneq_u32(t4[0], t5[0])]);
	let t7: R<1> = R([vandq_u32(live[0], t6[0])]);
	if any(&t7) {
		let t8 = splat(8u32);
		let t9: R<1> = R([vmulq_u32(t8[0], x7[0])]);
		let t10: R<1> = R([vaddq_u32(t9[0], t5[0])]);
		let t11 = splat(4u32);
		let t12: R<1> = R([vmulq_u32(t11[0], t10[0])]);
		let t13 = splat(480u32);
		let t14: R<1> = R([vaddq_u32(t13[0], t12[0])]);
		let t15 = ix_on(t7, t14);
		x8 = ld_u32(a0 as *const u8, t15, 1);
		let t16: R<1>;
		let t17 = bits(&t7);
		if t17.count_ones() <= 2 {
			let t18 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
			let t19 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
			let mut t20 = [0u32; 16];
			let mut t21 = t17;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t18[16 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j], 2u32);
				t20[j] = t22;
			}
			t16 = core::mem::transmute::<[u32; 16], R<1>>(t20);
		} else {
			t16 = i5fc9e3d704c246fd(l, lid0, t7, x1, x8, 2u32);
		}
		x9 = t16;
		let t23: R<1> = R([vmulq_u32(t8[0], x7[0])]);
		let t24: R<1> = R([vaddq_u32(t23[0], t2[0])]);
		let t25: R<1> = R([vmulq_u32(t11[0], t24[0])]);
		let t26: R<1> = R([vaddq_u32(t13[0], t25[0])]);
		let t27 = ix_on(t7, t26);
		x10 = ld_u32(a0 as *const u8, t27, 1);
		x11 = 0u32;
		let mut t28 = t7;
		loop {
			let t29 = splat(x11);
			let t30: R<1> = R([vcltq_u32(t29[0], x6[0])]);
			t28 = R([vandq_u32(t28[0], t30[0])]);
			if !any(&t28) { break; }
			let t31 = splat(x11);
			let t32 = i99fb903720552569(l, lid0, t28, x0, x1, x8, x9, x10, t31);
			let t33 = (x11 as u64).wrapping_mul(8u64) as usize / 8;
			let t34 = ne64(t32, (*x5)[t33]);
			let t35: R<1> = R([vandq_u32(t28[0], t34[0])]);
			{
				let t36 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t35[0], t36[0], res[0])]);
				live = R([vbicq_u32(live[0], t35[0])]);
			}
			let t37: R<1> = R([vandq_u32(t28[0], live[0])]);
			let t38 = x11;
			x11 = x11.wrapping_add(1u32);
			t28 = R([vandq_u32(t28[0], live[0])]);
		}
		let t39: R<1> = R([vandq_u32(t7[0], live[0])]);
		if any(&t39) {
			let t40 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t39[0], t40[0], res[0])]);
			live = R([vbicq_u32(live[0], t39[0])]);
		}
	}
	if any(&live) {
		let t41: R<2>;
		let t42 = bits(&live);
		if t42.count_ones() <= 2 {
			let t43 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let t44 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let mut t45 = [0u32; 32];
			let mut t46 = t42;
			while t46 != 0 {
				let j = t46.trailing_zeros() as usize;
				t46 &= t46 - 1;
				let t47 = ic7abe6beb690d881(l, lid0, splat(u32::MAX), ((t43[16 + j] as u64) << 32 | t43[j] as u64) as usize as *const u8, x2, t44[j]);
				let t48: u64 = t47 as usize as u64;
				t45[j] = t48 as u32;
				t45[16 + j] = (t48 >> 32) as u32;
			}
			t41 = core::mem::transmute::<[u32; 32], R<2>>(t45);
		} else {
			t41 = ia11c67cc13ec0d66(l, lid0, live, x0, x2, x3);
		}
		x12 = t41;
		let t49 = addrs_w(x12, live);
		x13 = 0u32;
		let mut t50 = live;
		loop {
			let t51 = splat(x13);
			let t52: R<1> = R([vcltq_u32(t51[0], x6[0])]);
			t50 = R([vandq_u32(t50[0], t52[0])]);
			if !any(&t50) { break; }
			let t53: R<2>;
			let t54 = bits(&t50);
			if t54.count_ones() <= 2 {
				let t55 = core::mem::transmute::<R<2>, [u32; 32]>(x12);
				let t56 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
				let mut t57 = [0u32; 32];
				let mut t58 = t54;
				while t58 != 0 {
					let j = t58.trailing_zeros() as usize;
					t58 &= t58 - 1;
					let t59 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t55[16 + j] as u64) << 32 | t55[j] as u64) as usize as *const u8, t56[j], x13);
					let t60: u64 = t59 as u64;
					t57[j] = t60 as u32;
					t57[16 + j] = (t60 >> 32) as u32;
				}
				t53 = core::mem::transmute::<[u32; 32], R<2>>(t57);
			} else {
				let t61 = splat(x13);
				t53 = ida10d64194e4ab8c(l, lid0, t50, x12, x7, t61);
			}
			let t62 = (x13 as u64).wrapping_mul(8u64) as usize / 8;
			let t63 = ne64(t53, (*x5)[t62]);
			let t64: R<1> = R([vandq_u32(t50[0], t63[0])]);
			{
				let t65 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t64[0], t65[0], res[0])]);
				live = R([vbicq_u32(live[0], t64[0])]);
			}
			let t66: R<1> = R([vandq_u32(t50[0], live[0])]);
			let t67 = x13;
			x13 = x13.wrapping_add(1u32);
			t50 = R([vandq_u32(t50[0], live[0])]);
		}
		if any(&live) {
			let t68 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t68[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `text_len`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i24f30335d3d2291d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> R<1> {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	let [mut x1, mut x2, mut x3, mut x4] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x1 = splat(a0);
	let t0 = Z1;
	x4 = t0;
	let mut t1 = live;
	loop {
		let t2 = i4cc31d54e4656c4e(l, lid0, t1, x0, &mut x1, &mut x2);
		x3 = t2;
		let t3: R<1> = R([vcneq_u32(t2[0], t0[0])]);
		let t4 = splat(4294967295u32);
		let t5: R<1> = R([vcneq_u32(x3[0], t4[0])]);
		let t6: R<1> = R([vandq_u32(t3[0], t5[0])]);
		t1 = R([vandq_u32(t1[0], t6[0])]);
		if !any(&t1) { break; }
		let t7: R<1> = R([vaddq_u32(x4[0], x3[0])]);
		x4 = R([vbslq_u32(t1[0], t7[0], x4[0])]);
	}
	res = x4;
	return res;
}

/// `clif_f16_end_stated`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2505a5f0729a1294(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i6fc9e7a31181365f(l, lid0, live, x0, x1, x2);
	let t1 = i64c15a4f7fd4d551(l, lid0, live, x0, x1, x2);
	res = R([vaddq_u32(t0[0], t1[0])]);
	return res;
}

/// `src_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i25387e31e9d877d6(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: bool) -> [u8; 48] {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x4_0: *const u8 = core::ptr::null();
	let mut x5_0: u32 = 0;
	let mut x5_4: u32 = 0;
	let mut x4_8: *const u8 = core::ptr::null();
	let mut x5_8: u32 = 0;
	let mut x4_16: *const u8 = core::ptr::null();
	let mut x4_24: *const u8 = core::ptr::null();
	let mut x4_32: u32 = 0;
	let mut x4_36: u32 = 0;
	let mut x4_40: u32 = 0;
	let mut x4_44: u32 = 0;
	let mut live = k;
	let mut res: [u8; 48] = [0u8; 48];
	if !any(&live) { return res; }
	x4_0 = arg0;
	let t0 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x4_16 = t0.wrapping_add(432usize);
	if x3 {
		x4_8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x4_24 = x4_8.wrapping_add(344usize);
		x4_40 = (x2 as *const u32).read_unaligned();
		x4_44 = idb16c44b2d552bb4(l, lid0, live, x4_8);
		x4_32 = 4294967295u32;
		x4_36 = 0u32;
		let mut t1 = [0u8; 48];
		(t1.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x4_0);
		(t1.as_mut_ptr().add(8) as *mut *const u8).write_unaligned(x4_8);
		(t1.as_mut_ptr().add(16) as *mut *const u8).write_unaligned(x4_16);
		(t1.as_mut_ptr().add(24) as *mut *const u8).write_unaligned(x4_24);
		(t1.as_mut_ptr().add(32) as *mut u32).write_unaligned(x4_32);
		(t1.as_mut_ptr().add(36) as *mut u32).write_unaligned(x4_36);
		(t1.as_mut_ptr().add(40) as *mut u32).write_unaligned(x4_40);
		(t1.as_mut_ptr().add(44) as *mut u32).write_unaligned(x4_44);
		res = (t1.as_ptr() as *const [u8; 48]).read_unaligned();
		return res;
	}
	x5_0 = (x2 as *const u32).read_unaligned();
	x5_4 = (x2.wrapping_add(4) as *const u32).read_unaligned();
	x5_8 = (x2.wrapping_add(8) as *const u32).read_unaligned();
	x4_8 = 0u64 as u64 as usize as *const u8;
	x4_32 = x5_0;
	x4_36 = x5_4;
	x4_40 = x5_8;
	let t2 = i23fa898e87babca6(l, lid0, live, arg0, x5_0);
	let t3 = i23fa898e87babca6(l, lid0, live, arg0, x5_0);
	let t4 = i9d717b69ec7f538a(l, lid0, live, t3);
	let t5: u32;
	if t4 {
		t5 = 344u32;
	} else {
		t5 = 432u32;
	}
	x4_24 = t2.wrapping_add((t5 as u64) as usize);
	x4_44 = 0u32;
	x6 = x5_0;
	x7 = 0u32;
	loop {
		if !(x7 < x5_4) { break; }
		let t6 = iccf92246b536d40a(l, lid0, live, arg0, x6);
		let t7 = iee711960cdf35c4e(l, lid0, live, t6.as_ptr());
		x4_44 = x4_44.wrapping_add((t6.as_ptr().wrapping_add(48usize) as *const u32).read_unaligned().wrapping_sub((t6.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned()).wrapping_add(t7));
		x6 = (t6.as_ptr().wrapping_add(52usize) as *const u32).read_unaligned();
		let t8 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	let mut t9 = [0u8; 48];
	(t9.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x4_0);
	(t9.as_mut_ptr().add(8) as *mut *const u8).write_unaligned(x4_8);
	(t9.as_mut_ptr().add(16) as *mut *const u8).write_unaligned(x4_16);
	(t9.as_mut_ptr().add(24) as *mut *const u8).write_unaligned(x4_24);
	(t9.as_mut_ptr().add(32) as *mut u32).write_unaligned(x4_32);
	(t9.as_mut_ptr().add(36) as *mut u32).write_unaligned(x4_36);
	(t9.as_mut_ptr().add(40) as *mut u32).write_unaligned(x4_40);
	(t9.as_mut_ptr().add(44) as *mut u32).write_unaligned(x4_44);
	res = (t9.as_ptr() as *const [u8; 48]).read_unaligned();
	return res;
}

/// `by_cols`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i253e0dd0264d720e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>) -> R<1> {
    let a0: u32 = (x0.wrapping_add(96usize) as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let [mut x4, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if x3 < a0 { u32::MAX } else { 0 });
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		let t2: u32 = (x0.wrapping_add(80usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		let t3 = splat(t2);
		x4 = i90696a57ba59257a(l, lid0, t0, x0, x1, t3);
		let t4: u32 = (x0.wrapping_add(80usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		let t5 = splat(t4);
		x5 = i90696a57ba59257a(l, lid0, t0, x0, x2, t5);
		let t6 = ne64(x4, x5);
		let t7: R<1> = R([vandq_u32(t0[0], t6[0])]);
		{
			let t8 = lt64s(x4, x5);
			res = R([vbslq_u32(t7[0], t8[0], res[0])]);
			live = R([vbicq_u32(live[0], t7[0])]);
		}
		let t9: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t10 = x3;
		x3 = x3.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t11: R<1> = R([vcltq_u32(x1[0], x2[0])]);
		res = R([vbslq_u32(live[0], t11[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `delta_unfold`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2582da0fffb99794(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32) {
	let mut live = k;
	let t0 = ne64(x0, splat64(0u64));
	let t1: R<1> = R([vandq_u32(live[0], t0[0])]);
	{
		let t2 = x0 + splat64(2u64.wrapping_mul(4u64));
		let t3 = splat(x1);
		let t4 = id4b06221d51aeabb(l, lid0, t1, t2, t3);
	}
}

/// `k0_pass_place_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i25a9ab10e06d15ef(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i1bdd30460ccf37d5(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i1bdd30460ccf37d5(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `k0_places`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i25b9200fcee4489d(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 420u32.wrapping_add(4u32.wrapping_mul(x0.wrapping_add(1u32)));
	return res;
}

/// `clif_f16_end`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i262ff3503ab42418(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = ibb63414ee8087003(l, lid0, live, x0, x1, x2);
	let t0 = i2505a5f0729a1294(l, lid0, live, x0, x1, x2);
	let t1 = i1ffe33dbef75b232(l, lid0, live, t0, x3);
	let t2 = x1 + splat64((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t3 = lda_u32(t2, live);
	res = idac1e0f63776b4cc(l, lid0, live, t1, t3);
	return res;
}

/// `runs_arity`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i26a8d1968575724a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(344usize) as *const u32).read_unaligned();
	return res;
}

/// `layer_end`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i26a900c89fcabc81(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut x2 = Z1;
	let mut x1 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(336u64);
	let t1 = lda_u64(t0, live);
	x1 = x0 + t1;
	let t2 = addrs_w(x1, live);
	let t3 = x0 + splat64(444u64);
	x2 = lda_u32(t3, live);
	let t4 = Z1;
	let t5: R<1> = R([vceqq_u32(x2[0], t4[0])]);
	let t6 = x0 + splat64(392u64);
	let t7 = lda_u64(t6, live);
	let t8 = eq64(t7, splat64(0u64));
	let t9: R<1> = R([vorrq_u32(t5[0], t8[0])]);
	let t10: R<1> = R([vandq_u32(t9[0], live[0])]);
	if any(&t10) {
		res = i4ea0ba58beddf592(l, lid0, live, x1);
		return res;
	}
	let t11 = i802454d4e888592b(l, lid0, live, x1);
	let t12 = x0 + splat64(392u64);
	let t13 = lda_u64(t12, live);
	let t14 = x0 + t13;
	let t15 = splat(2u32);
	let t16: R<1> = R([vceqq_u32(x2[0], t15[0])]);
	let mut t17 = Z1;
	let t18: R<1> = R([vandq_u32(live[0], t16[0])]);
	let t19: R<1> = R([vbicq_u32(live[0], t16[0])]);
	{
		let t20 = splat(4u32);
		t17 = R([vbslq_u32(t18[0], t20[0], t17[0])]);
	}
	{
		let t21 = splat(4u32);
		t17 = R([vbslq_u32(t19[0], t21[0], t17[0])]);
	}
	let t22: R<1> = R([t17[0]]);
	let t23 = t14 + cat_w(t22, Z1);
	let t24 = lda_u32(t23, live);
	res = R([vaddq_u32(t11[0], t24[0])]);
	return res;
}

/// `k0_total`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i26f7846fd6355819(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(4u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x1[0])]);
	let t2 = splat(420u32);
	let t3: R<1> = R([vaddq_u32(t2[0], t1[0])]);
	let t4: R<1> = R([t3[0]]);
	let t5 = x0 + cat_w(t4, Z1);
	res = lda_u32(t5, live);
	return res;
}

/// `rr_first`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i270dee02b6e87822(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(8u64);
	let t1 = lda_u64(t0, live);
	let t2 = x0 + splat64(40u64);
	res = i3f6cf31972c6f5ce(l, lid0, live, t1, t2, x1);
	return res;
}

/// `rr_text`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i276c671bf3c0fa59(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> [[u8; 24]; 16] {
	let mut x2_16: bool = false;
	let mut x2_17: u8 = 0;
	let mut x2_18: u16 = 0;
	let mut x2_20: u32 = 0;
	let [mut x2_8, mut x2_12] = [Z1; 2];
	let mut x2_0 = Z2;
	let mut live = k;
	let mut res: [[u8; 24]; 16] = [[0u8; 24]; 16];
	if !any(&live) { return res; }
	x2_0 = splat64((0usize as *const u8) as usize as u64);
	let t0 = addrs_w(x2_0, live);
	let t1 = Z1;
	x2_8 = t1;
	x2_12 = t1;
	x2_16 = false;
	x2_17 = 0u8;
	x2_18 = 0u16;
	x2_20 = 0u32;
	let t2 = addrs_w(x0, live);
	x2_0 = ldj_u64(|j| (t2[j] as *const u8) as *const u8);
	let t3 = addrs_w(x2_0, live);
	let t4 = x0 + splat64(8u64);
	let t5: [usize; 16] = core::array::from_fn(|j| t2[j].wrapping_add(8u64 as u64 as usize));
	let t6 = ldj_u64(|j| (t5[j] as *const u8) as *const u8);
	let t7 = x0 + splat64(40u64);
	let t8: [usize; 16] = core::array::from_fn(|j| t2[j].wrapping_add(40u64 as u64 as usize));
	x2_8 = ibb63414ee8087003(l, lid0, live, t6, t7, x1);
	let t9 = x0 + splat64(8u64);
	let t10: [usize; 16] = core::array::from_fn(|j| t2[j].wrapping_add(8u64 as u64 as usize));
	let t11 = ldj_u64(|j| (t10[j] as *const u8) as *const u8);
	let t12 = x0 + splat64(40u64);
	let t13: [usize; 16] = core::array::from_fn(|j| t2[j].wrapping_add(40u64 as u64 as usize));
	x2_12 = i262ff3503ab42418(l, lid0, live, t11, t12, x1);
	x2_16 = 0i32 != 0;
	let mut t14 = [[0u8; 24]; 16];
	let t15 = core::mem::transmute::<R<2>, [u32; 32]>(x2_0);
	let t16 = core::mem::transmute::<R<1>, [u32; 16]>(x2_8);
	let t17 = core::mem::transmute::<R<1>, [u32; 16]>(x2_12);
	for j in 0..16 { (t14[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t15[16 + j] as u64) << 32 | t15[j] as u64) as usize as *const u8); (t14[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t16[j]); (t14[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t17[j]); (t14[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x2_16); (t14[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x2_17); (t14[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x2_18); (t14[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); }
	for j in 0..16 { { res[j] = (((t14.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `pl_fold`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i27c506880a07593e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: u32) {
	let mut x11: u32 = 0;
	let mut x16: u32 = 0;
	let mut x22: u32 = 0;
	let mut x24: u32 = 0;
	let mut x30: u32 = 0;
	let mut x37: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x12, mut x15, mut x21, mut x23, mut x25, mut x26, mut x27, mut x28, mut x29, mut x36] = [Z1; 16];
	let [mut x13, mut x14, mut x17, mut x18, mut x19, mut x20, mut x31, mut x32, mut x33, mut x34, mut x35, mut x38, mut x39] = [Z2; 13];
	let mut live = k;
	if !any(&live) { return; }
	x5 = R([vmlaq_u32(vdupq_n_u32(x4.wrapping_mul(1704u32).wrapping_add(336u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(1704u32))]);
	let t0: R<1>;
	if (4u32) == 4u32 && ((x4.wrapping_mul(4u32).wrapping_add((x1.wrapping_add(488usize) as *const u32).read_unaligned())) as u64) + 15 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
		let t1 = (x1 as *const u8).add((x4.wrapping_mul(4u32).wrapping_add((x1.wrapping_add(488usize) as *const u32).read_unaligned()) as usize) * 1);
		t0 = R(core::array::from_fn(|r| vld1q_u32((t1 as *const u32).add(16 * r))));
	} else {
		let mut t2 = Z1;
		if ((x4.wrapping_mul(4u32).wrapping_add((x1.wrapping_add(488usize) as *const u32).read_unaligned())) as u64) + 15 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
			let t3 = (x1 as *const u8).add((x4.wrapping_mul(4u32).wrapping_add((x1.wrapping_add(488usize) as *const u32).read_unaligned()) as usize) * 1);
			let t4 = (4u32 as usize) * 1;
			t2 = ldj_u32(|j| t3.add(j * t4) as *const u8);
		} else {
			let t5: R<1> = R([vmlaq_u32(vdupq_n_u32(x4.wrapping_mul(4u32).wrapping_add((x1.wrapping_add(488usize) as *const u32).read_unaligned())), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
			let t6 = ix_on(live, t5);
			t2 = ld_u32(x1 as *const u8, t6, 1);
		}
		t0 = t2;
	}
	x6 = t0;
	let t7 = splat(416u32);
	let t8: R<1> = R([vaddq_u32(x5[0], t7[0])]);
	let t9 = Z1;
	let t10 = words1(t8);
	stj_u32(live, t9, |j| (x3 as *mut u8).add(t10[j] as usize * 1));
	let t11 = splat(16u32);
	let t12: R<1> = R([vaddq_u32(x6[0], t11[0])]);
	let t13 = ix_on(live, t12);
	x7 = ld_u32(x1 as *const u8, t13, 1);
	let t14 = splat(20u32);
	let t15: R<1> = R([vaddq_u32(x6[0], t14[0])]);
	let t16 = ix_on(live, t15);
	x8 = ld_u32(x1 as *const u8, t16, 1);
	let t17 = splat(36u32);
	let t18: R<1> = R([vaddq_u32(x6[0], t17[0])]);
	let t19 = ix_on(live, t18);
	x9 = ld_u32(x1 as *const u8, t19, 1);
	let t20 = splat(24u32);
	let t21: R<1> = R([vaddq_u32(x6[0], t20[0])]);
	let t22 = ix_on(live, t21);
	x10 = ld_u32(x1 as *const u8, t22, 1);
	let t23: R<1> = R([vceqq_u32(x8[0], t9[0])]);
	let t24: R<1> = R([vmulq_u32(t11[0], x9[0])]);
	let t25 = splat(2528u32);
	let t26: R<1> = R([vaddq_u32(t25[0], t24[0])]);
	let t27 = splat(12u32);
	let t28: R<1> = R([vaddq_u32(t26[0], t27[0])]);
	let t29 = ix_on(live, t28);
	let t30 = ld_u32(x1 as *const u8, t29, 1);
	let t31: R<1> = R([vcneq_u32(t30[0], t9[0])]);
	let t32: R<1> = R([vorrq_u32(t23[0], t31[0])]);
	let t33: R<1> = R([vandq_u32(live[0], t32[0])]);
	{
		live = R([vbicq_u32(live[0], t33[0])]);
	}
	if any(&live) {
		let t34 = iota(x4);
		let t35 = i24744b29fb2a8696(l, lid0, live, x0, x1, x2, x3, t34, x6);
		let t36 = i7891e1f8175390e0(l, lid0, live, x3, x5, 0u32);
		x12 = ne64(t36, splat64(0u64));
		x13 = i7891e1f8175390e0(l, lid0, live, x3, x5, 1u32);
		x14 = splat64(0u64);
		let t37 = splat(48u32);
		x15 = R([vaddq_u32(x6[0], t37[0])]);
		x16 = 0u32;
		let mut t38 = live;
		loop {
			let t39 = splat(x16);
			let t40: R<1> = R([vcltq_u32(t39[0], x10[0])]);
			let t41 = splat(if x16 < 64u32 { u32::MAX } else { 0 });
			let t42: R<1> = R([vandq_u32(t40[0], t41[0])]);
			t38 = R([vandq_u32(t38[0], t42[0])]);
			if !any(&t38) { break; }
			let t43: R<2>;
			let t44 = bits(&t38);
			if t44.count_ones() <= 2 {
				let t45 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
				let mut t46 = [0u32; 32];
				let mut t47 = t44;
				while t47 != 0 {
					let j = t47.trailing_zeros() as usize;
					t47 &= t47 - 1;
					let t48 = i5d2c3ac378cf3c07(l, lid0, splat(u32::MAX), x3, t45[j], x16);
					let t49: u64 = t48;
					t46[j] = t49 as u32;
					t46[16 + j] = (t49 >> 32) as u32;
				}
				t43 = core::mem::transmute::<[u32; 32], R<2>>(t46);
			} else {
				t43 = i7891e1f8175390e0(l, lid0, t38, x3, x5, x16);
			}
			x17 = t43;
			let t50 = splat(680u32);
			let t51: R<1> = R([vaddq_u32(x5[0], t50[0])]);
			let t52 = splat(4u32.wrapping_mul(x16));
			let t53: R<1> = R([vaddq_u32(t51[0], t52[0])]);
			let t54 = ix_on(t38, t53);
			let t55 = ld_u32(x3 as *const u8, t54, 1);
			x18 = cat_w(lo(t55), Z1);
			let t56 = lt64(splat64(0u64), x17);
			let t57: R<1> = R([vandq_u32(t38[0], t56[0])]);
			if any(&t57) {
				let t58 = x17 + x18;
				let t59: R<2>;
				let t60 = bits(&t57);
				if t60.count_ones() <= 2 {
					let t61 = core::mem::transmute::<R<2>, [u32; 32]>(x14);
					let t62 = core::mem::transmute::<R<2>, [u32; 32]>(t58);
					let mut t63 = [0u32; 32];
					let mut t64 = t60;
					while t64 != 0 {
						let j = t64.trailing_zeros() as usize;
						t64 &= t64 - 1;
						let t65 = ic48619a771d6bc6f(l, lid0, splat(u32::MAX), (t61[16 + j] as u64) << 32 | t61[j] as u64, (t62[16 + j] as u64) << 32 | t62[j] as u64);
						let t66: u64 = t65;
						t63[j] = t66 as u32;
						t63[16 + j] = (t66 >> 32) as u32;
					}
					t59 = core::mem::transmute::<[u32; 32], R<2>>(t63);
				} else {
					t59 = ifb0ed58d024ed8fa(l, lid0, t57, x14, t58);
				}
				x14 = R(core::array::from_fn(|r| vbslq_u32(t57[0], t59[r], x14[r])));
				let t67: R<1> = R([vaddq_u32(x15[0], t11[0])]);
				let t68 = ix_on(t57, t67);
				let t69 = ld_u32(x1 as *const u8, t68, 1);
				x19 = sx64(t69);
				let t70: R<1> = R([vaddq_u32(x15[0], t14[0])]);
				let t71 = ix_on(t57, t70);
				let t72 = ld_u32(x1 as *const u8, t71, 1);
				x20 = sx64(t72);
				let t73 = splat(4294967295u32);
				x21 = t73;
				x22 = 0u32;
				let mut t74 = t57;
				loop {
					let t75 = iota(0u32);
					let t76 = ix_on(t74, t75);
					let t77 = ld_u32((t35.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t76, 64);
					let t78 = splat(x22);
					let t79: R<1> = R([vcltq_u32(t78[0], t77[0])]);
					let t80: R<1> = R([vceqq_u32(x21[0], t73[0])]);
					let t81: R<1> = R([vandq_u32(t79[0], t80[0])]);
					t74 = R([vandq_u32(t74[0], t81[0])]);
					if !any(&t74) { break; }
					let t82 = ix_on(t74, t75);
					let t83 = ld_u64((t35.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t82, 64);
					let t84 = ix_on(t74, t75);
					let t85 = ld_u64((t35.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t84, 64);
					let t86 = splat(x22);
					x23 = ibe76e08afdb72e2d(l, lid0, t74, x0, t83, t85, t86);
					let t87 = i7d19448374910ed6(l, lid0, t74, x0, x23);
					let t88 = eq64(t87, x19);
					let t89: R<1> = R([vandq_u32(t74[0], t88[0])]);
					let mut t90: R<1> = t88;
					if any(&t89) {
						let t91 = i4482cd6f36c0d1a2(l, lid0, t89, x0, x23);
						let t92 = eq64(t91, x20);
						t90 = R([vbslq_u32(t89[0], t92[0], t90[0])]);
					}
					let t93: R<1> = R([vandq_u32(t74[0], t90[0])]);
					{
						let t94 = splat(x22);
						x21 = R([vbslq_u32(t93[0], t94[0], x21[0])]);
					}
					let t95: R<1> = R([vandq_u32(t74[0], live[0])]);
					let t96 = x22;
					x22 = x22.wrapping_add(1u32);
				}
				let t97: R<1> = R([vcneq_u32(x21[0], t73[0])]);
				let t98: R<1> = R([vandq_u32(t57[0], t97[0])]);
				if any(&t98) {
					let t99: R<2>;
					let t100 = bits(&t98);
					if t100.count_ones() <= 2 {
						let t101 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
						let mut t102 = [0u32; 32];
						let mut t103 = t100;
						while t103 != 0 {
							let j = t103.trailing_zeros() as usize;
							t103 &= t103 - 1;
							let t104 = i5d2c3ac378cf3c07(l, lid0, splat(u32::MAX), x3, t101[j], x16.wrapping_add(1u32));
							let t105: u64 = t104;
							t102[j] = t105 as u32;
							t102[16 + j] = (t105 >> 32) as u32;
						}
						t99 = core::mem::transmute::<[u32; 32], R<2>>(t102);
					} else {
						t99 = i7891e1f8175390e0(l, lid0, t98, x3, x5, x16.wrapping_add(1u32));
					}
					let t106: R<2>;
					let t107 = bits(&t98);
					if t107.count_ones() <= 2 {
						let t108 = core::mem::transmute::<R<2>, [u32; 32]>(t99);
						let mut t109 = [0u32; 32];
						let mut t110 = t107;
						while t110 != 0 {
							let j = t110.trailing_zeros() as usize;
							t110 &= t110 - 1;
							let t111 = i656208bb0ca58c3e(l, lid0, splat(u32::MAX), (t108[16 + j] as u64) << 32 | t108[j] as u64, 65536u64);
							let t112: u64 = t111;
							t109[j] = t112 as u32;
							t109[16 + j] = (t112 >> 32) as u32;
						}
						t106 = core::mem::transmute::<[u32; 32], R<2>>(t109);
					} else {
						let t113 = splat64(65536u64);
						t106 = i10d091c8a05d7d02(l, lid0, t98, t99, t113);
					}
					let (mut t114xl, mut t114xh, mut t114yl, mut t114yh) = ([0u32; 16], [0u32; 16], [0u32; 16], [0u32; 16]);
					vst1q_u32(t114xl.as_mut_ptr().add(0), t106[0]); vst1q_u32(t114xh.as_mut_ptr().add(0), t106[1]); vst1q_u32(t114yl.as_mut_ptr().add(0), x17[0]); vst1q_u32(t114yh.as_mut_ptr().add(0), x17[1]);
					for j in 0..16 { let q = (((t114xh[j] as u64) << 32 | t114xl[j] as u64) as u64).checked_div(((t114yh[j] as u64) << 32 | t114yl[j] as u64) as u64).unwrap_or(0) as u64; t114xl[j] = q as u32; t114xh[j] = (q >> 32) as u32; }
					let t115: R<1> = R([vld1q_u32(t114xl.as_ptr().add(0))]);
					let t116: R<1> = R([vld1q_u32(t114xh.as_ptr().add(0))]);
					let t117 = cat_w(t115, t116);
					let t118 = splat(936u32);
					let t119: R<1> = R([vaddq_u32(x5[0], t118[0])]);
					let t120 = splat(8u32);
					let t121: R<1> = R([vmulq_u32(t120[0], x21[0])]);
					let t122: R<1> = R([vaddq_u32(t119[0], t121[0])]);
					let t123 = words1(t122);
					stj_u64(t98, t117, |j| (x3 as *mut u8).add(t123[j] as usize * 1));
					let t124 = splat(28u32);
					let t125: R<1> = R([vaddq_u32(x15[0], t124[0])]);
					let t126 = ix_on(t98, t125);
					let t127 = ld_u32(x1 as *const u8, t126, 1);
					let t128 = splat(1448u32);
					let t129: R<1> = R([vaddq_u32(x5[0], t128[0])]);
					let t130 = splat(4u32);
					let t131: R<1> = R([vmulq_u32(t130[0], x21[0])]);
					let t132: R<1> = R([vaddq_u32(t129[0], t131[0])]);
					let t133 = words1(t132);
					stj_u32(t98, t127, |j| (x3 as *mut u8).add(t133[j] as usize * 1));
				}
			}
			let t134 = splat(8u32);
			let t135: R<1> = R([vaddq_u32(x15[0], t134[0])]);
			let t136 = ix_on(t38, t135);
			let t137 = ld_u32(x1 as *const u8, t136, 1);
			let t138 = splat(4u32);
			let t139: R<1> = R([vmulq_u32(t138[0], t137[0])]);
			let t140: R<1> = R([vaddq_u32(t134[0], t139[0])]);
			let t141: R<1> = R([vmulq_u32(t138[0], t140[0])]);
			x15 = R([vaddq_u32(x15[0], t141[0])]);
			let t142: R<1> = R([vandq_u32(t38[0], live[0])]);
			let t143 = x16;
			x16 = x16.wrapping_add(1u32);
		}
		x24 = 0u32;
		let mut t144 = live;
		loop {
			let t145 = splat(1u32);
			let t146: R<1> = R([vaddq_u32(x10[0], t145[0])]);
			let t147 = splat(x24);
			let t148: R<1> = R([vcltq_u32(t147[0], t146[0])]);
			let t149 = splat(if x24 < 64u32 { u32::MAX } else { 0 });
			let t150: R<1> = R([vandq_u32(t148[0], t149[0])]);
			t144 = R([vandq_u32(t144[0], t150[0])]);
			if !any(&t144) { break; }
			let t151 = splat(424u32);
			let t152: R<1> = R([vaddq_u32(x5[0], t151[0])]);
			let t153 = splat(4u32.wrapping_mul(x24));
			let t154: R<1> = R([vaddq_u32(t152[0], t153[0])]);
			let t155 = words1(t154);
			stj_u32(t144, t9, |j| (x3 as *mut u8).add(t155[j] as usize * 1));
			let t156 = splat(680u32);
			let t157: R<1> = R([vaddq_u32(x5[0], t156[0])]);
			let t158 = splat(4u32.wrapping_mul(x24));
			let t159: R<1> = R([vaddq_u32(t157[0], t158[0])]);
			let t160 = words1(t159);
			stj_u32(t144, t9, |j| (x3 as *mut u8).add(t160[j] as usize * 1));
			let t161: R<1> = R([vandq_u32(t144[0], live[0])]);
			let t162 = x24;
			x24 = x24.wrapping_add(1u32);
		}
		let t163: R<1> = R([vandq_u32(live[0], x12[0])]);
		{
			let t164: R<1> = R([x13[0]]);
			let t165 = splat(420u32);
			let t166: R<1> = R([vaddq_u32(x5[0], t165[0])]);
			let t167 = words1(t166);
			stj_u32(t163, t164, |j| (x3 as *mut u8).add(t167[j] as usize * 1));
			let t168 = splat(408u32);
			let t169: R<1> = R([vaddq_u32(x5[0], t168[0])]);
			let t170 = words1(t169);
			stj_u64(t163, x14, |j| (x3 as *mut u8).add(t170[j] as usize * 1));
		}
		let t171: R<1> = R([vaddq_u32(x5[0], t11[0])]);
		let t172 = ix_on(live, t171);
		x25 = ld_u32(x3 as *const u8, t172, 1);
		x26 = t9;
		let t173: R<1> = R([vceqq_u32(x25[0], t9[0])]);
		let t174: R<1> = R([vandq_u32(live[0], t173[0])]);
		if any(&t174) {
			x27 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			let t175 = splat(4294967295u32);
			let t176: R<1> = R([vcneq_u32(x7[0], t175[0])]);
			let t177: R<1> = R([vandq_u32(t174[0], t176[0])]);
			if any(&t177) {
				let t178 = t35.as_ptr() as *const u8;
				let t179 = i34620edcfb3dc41c(l, lid0, t177, x0, t178, 0u32, x7, &mut x28, &mut x29);
				let t180: R<1> = R([vcneq_u32(t179[0], t175[0])]);
				let t181: R<1> = R([vcneq_u32(x29[0], t175[0])]);
				let t182: R<1> = R([vandq_u32(t180[0], t181[0])]);
				let t183: R<1> = R([vcneq_u32(x29[0], x28[0])]);
				let t184: R<1> = R([vandq_u32(t182[0], t183[0])]);
				x27 = R([vbslq_u32(t177[0], t184[0], x27[0])]);
			}
			x30 = 0u32;
			let mut t185 = t174;
			loop {
				let t186 = iota(0u32);
				let t187 = ix_on(t185, t186);
				let t188 = ld_u32((t35.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t187, 64);
				let t189 = splat(x30);
				let t190: R<1> = R([vcltq_u32(t189[0], t188[0])]);
				let t191: R<1> = R([vmvnq_u32(x27[0])]);
				let t192: R<1> = R([vandq_u32(t190[0], t191[0])]);
				t185 = R([vandq_u32(t185[0], t192[0])]);
				if !any(&t185) { break; }
				let t193 = splat(x30);
				let t194: R<1> = R([vcneq_u32(t193[0], x7[0])]);
				let t195: R<1> = R([vandq_u32(t185[0], t194[0])]);
				let mut t196: R<1> = t194;
				if any(&t195) {
					let t197 = splat(x30);
					let t198 = i11c615cd07b2841b(l, lid0, t195, x0, t35.as_ptr() as *const u8, 0u32, t197);
					t196 = R([vbslq_u32(t195[0], t198[0], t196[0])]);
				}
				let t199: R<1> = R([vandq_u32(t185[0], t196[0])]);
				let mut t200: R<1> = t196;
				if any(&t199) {
					let t201 = i41dea5e345522a2a(l, lid0, t199, x0, t35.as_ptr() as *const u8, 0u32, x30);
					let t202 = lt64(splat64(0u64), t201);
					t200 = R([vbslq_u32(t199[0], t202[0], t200[0])]);
				}
				x27 = R([vbslq_u32(t185[0], t200[0], x27[0])]);
				let t203: R<1> = R([vandq_u32(t185[0], live[0])]);
				let t204 = x30;
				x30 = x30.wrapping_add(1u32);
			}
			let t205: R<1> = R([vandq_u32(t174[0], x27[0])]);
			{
				let t206 = splat(1u32);
				x26 = R([vbslq_u32(t205[0], t206[0], x26[0])]);
			}
		}
		let t207: R<1> = R([vbicq_u32(live[0], t173[0])]);
		if any(&t207) {
			let t208 = splat(4u32);
			let t209: R<1> = R([vcneq_u32(x25[0], t208[0])]);
			let t210: R<1> = R([vandq_u32(t207[0], t209[0])]);
			if any(&t210) {
				let t211 = splat(408u32);
				let t212: R<1> = R([vaddq_u32(x5[0], t211[0])]);
				let t213 = ix_on(t210, t212);
				x31 = ld_u64(x3 as *const u8, t213, 1);
				let t214: R<1> = R([vaddq_u32(x5[0], t9[0])]);
				let t215 = ix_on(t210, t214);
				x32 = ld_u64(x3 as *const u8, t215, 1);
				let t216 = splat(420u32);
				let t217: R<1> = R([vaddq_u32(x5[0], t216[0])]);
				let t218 = ix_on(t210, t217);
				let t219 = ld_u32(x3 as *const u8, t218, 1);
				x33 = cat_w(lo(t219), Z1);
				let t220 = lt64(splat64(1u64), x33);
				let mut t221 = Z2;
				let t222: R<1> = R([vandq_u32(t210[0], t220[0])]);
				let t223: R<1> = R([vbicq_u32(t210[0], t220[0])]);
				{
					t221 = R(core::array::from_fn(|r| vbslq_u32(t222[0], x33[r], t221[r])));
				}
				{
					let t224 = splat64(1u64);
					t221 = R(core::array::from_fn(|r| vbslq_u32(t223[0], t224[r], t221[r])));
				}
				let t225: R<2>;
				let t226 = bits(&t210);
				if t226.count_ones() <= 2 {
					let t227 = core::mem::transmute::<R<2>, [u32; 32]>(x32);
					let t228 = core::mem::transmute::<R<2>, [u32; 32]>(t221);
					let mut t229 = [0u32; 32];
					let mut t230 = t226;
					while t230 != 0 {
						let j = t230.trailing_zeros() as usize;
						t230 &= t230 - 1;
						let t231 = i656208bb0ca58c3e(l, lid0, splat(u32::MAX), (t227[16 + j] as u64) << 32 | t227[j] as u64, (t228[16 + j] as u64) << 32 | t228[j] as u64);
						let t232: u64 = t231;
						t229[j] = t232 as u32;
						t229[16 + j] = (t232 >> 32) as u32;
					}
					t225 = core::mem::transmute::<[u32; 32], R<2>>(t229);
				} else {
					t225 = i10d091c8a05d7d02(l, lid0, t210, x32, t221);
				}
				x34 = t225;
				let t233 = lt64(splat64(1u64), x31);
				let mut t234 = Z2;
				let t235: R<1> = R([vandq_u32(t210[0], t233[0])]);
				let t236: R<1> = R([vbicq_u32(t210[0], t233[0])]);
				{
					t234 = R(core::array::from_fn(|r| vbslq_u32(t235[0], x31[r], t234[r])));
				}
				{
					let t237 = splat64(1u64);
					t234 = R(core::array::from_fn(|r| vbslq_u32(t236[0], t237[r], t234[r])));
				}
				x35 = t234;
				x36 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x37 = 0u32;
				let mut t238 = t210;
				loop {
					let t239 = iota(0u32);
					let t240 = ix_on(t238, t239);
					let t241 = ld_u32((t35.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t240, 64);
					let t242 = splat(x37);
					let t243: R<1> = R([vcltq_u32(t242[0], t241[0])]);
					t238 = R([vandq_u32(t238[0], t243[0])]);
					if !any(&t238) { break; }
					let mut t244 = Z1;
					let t245 = splat(x37);
					let t246 = i11c615cd07b2841b(l, lid0, t238, x0, t35.as_ptr() as *const u8, 0u32, t245);
					let t247: R<1> = R([vmvnq_u32(t246[0])]);
					let t248: R<1> = R([vandq_u32(t238[0], t247[0])]);
					if any(&t248) {
						t244 = R([vorrq_u32(t244[0], t248[0])]);
					}
					let t249: R<1> = R([vbicq_u32(vandq_u32(t238[0], live[0]), t244[0])]);
					if any(&t249) {
						let t250 = splat(152u32);
						let t251: R<1> = R([vaddq_u32(x5[0], t250[0])]);
						let t252 = splat(4u32.wrapping_mul(x37));
						let t253: R<1> = R([vaddq_u32(t251[0], t252[0])]);
						let t254 = ix_on(t249, t253);
						let t255 = ld_u32(x3 as *const u8, t254, 1);
						x38 = cat_w(lo(t255), Z1);
						x39 = i41dea5e345522a2a(l, lid0, t249, x0, t35.as_ptr() as *const u8, 0u32, x37);
						let t256 = lt64(splat64(0u64), x38);
						let t257 = lt64(x38, x39);
						let t258: R<1> = R([vandq_u32(t256[0], t257[0])]);
						let t259: R<1> = R([vandq_u32(t249[0], t258[0])]);
						{
							let t260: R<2>;
							let t261 = bits(&t259);
							if t261.count_ones() <= 2 {
								let t262 = core::mem::transmute::<R<2>, [u32; 32]>(x35);
								let t263 = core::mem::transmute::<R<2>, [u32; 32]>(x39);
								let mut t264 = [0u32; 32];
								let mut t265 = t261;
								while t265 != 0 {
									let j = t265.trailing_zeros() as usize;
									t265 &= t265 - 1;
									let t266 = i656208bb0ca58c3e(l, lid0, splat(u32::MAX), (t262[16 + j] as u64) << 32 | t262[j] as u64, (t263[16 + j] as u64) << 32 | t263[j] as u64);
									let t267: u64 = t266;
									t264[j] = t267 as u32;
									t264[16 + j] = (t267 >> 32) as u32;
								}
								t260 = core::mem::transmute::<[u32; 32], R<2>>(t264);
							} else {
								t260 = i10d091c8a05d7d02(l, lid0, t259, x35, x39);
							}
							let (mut t268xl, mut t268xh, mut t268yl, mut t268yh) = ([0u32; 16], [0u32; 16], [0u32; 16], [0u32; 16]);
							vst1q_u32(t268xl.as_mut_ptr().add(0), t260[0]); vst1q_u32(t268xh.as_mut_ptr().add(0), t260[1]); vst1q_u32(t268yl.as_mut_ptr().add(0), x38[0]); vst1q_u32(t268yh.as_mut_ptr().add(0), x38[1]);
							for j in 0..16 { let q = (((t268xh[j] as u64) << 32 | t268xl[j] as u64) as u64).checked_div(((t268yh[j] as u64) << 32 | t268yl[j] as u64) as u64).unwrap_or(0) as u64; t268xl[j] = q as u32; t268xh[j] = (q >> 32) as u32; }
							let t269: R<1> = R([vld1q_u32(t268xl.as_ptr().add(0))]);
							let t270: R<1> = R([vld1q_u32(t268xh.as_ptr().add(0))]);
							let t271 = cat_w(t269, t270);
							x35 = R(core::array::from_fn(|r| vbslq_u32(t259[0], t271[r], x35[r])));
						}
						let t272 = eq64(x31, splat64(0u64));
						let t273 = splat(88u32);
						let t274: R<1> = R([vaddq_u32(x5[0], t273[0])]);
						let t275 = splat(x37);
						let t276: R<1> = R([vaddq_u32(t274[0], t275[0])]);
						let t277 = ix_on(t249, t276);
						let t278 = ld_u8(x3 as *const u8, t277, 1);
						let t279: R<1> = R([vcneq_u32(t278[0], t9[0])]);
						let t280: R<1> = R([vandq_u32(t272[0], t279[0])]);
						let t281 = lt64(splat64(1u64), x38);
						let mut t282 = Z2;
						let t283: R<1> = R([vandq_u32(t249[0], t281[0])]);
						let t284: R<1> = R([vbicq_u32(t249[0], t281[0])]);
						{
							t282 = R(core::array::from_fn(|r| vbslq_u32(t283[0], x38[r], t282[r])));
						}
						{
							let t285 = splat64(1u64);
							t282 = R(core::array::from_fn(|r| vbslq_u32(t284[0], t285[r], t282[r])));
						}
						let t286 = splat64(2u64) * t282;
						let t287 = ge64(x39, t286);
						let t288: R<1> = R([vandq_u32(t280[0], t287[0])]);
						let t289: R<1> = R([vandq_u32(t249[0], t288[0])]);
						{
							let t290 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
							x36 = R([vbslq_u32(t289[0], t290[0], x36[0])]);
						}
					}
					let t291: R<1> = R([vandq_u32(t238[0], live[0])]);
					let t292 = x37;
					x37 = x37.wrapping_add(1u32);
				}
				let t293: R<1> = R([vandq_u32(t210[0], x12[0])]);
				let mut t294: R<1> = x12;
				if any(&t293) {
					let t295 = lt64(x34, splat64(250u64));
					let t296 = ge64(x31, splat64(250u64));
					let t297: R<1> = R([vandq_u32(t295[0], t296[0])]);
					let t298: R<1> = R([vbicq_u32(t293[0], t297[0])]);
					let mut t299: R<1> = t297;
					if any(&t298) {
						let t300: R<2>;
						let t301 = bits(&t298);
						if t301.count_ones() <= 2 {
							let t302 = core::mem::transmute::<R<2>, [u32; 32]>(x34);
							let mut t303 = [0u32; 32];
							let mut t304 = t301;
							while t304 != 0 {
								let j = t304.trailing_zeros() as usize;
								t304 &= t304 - 1;
								let t305 = i656208bb0ca58c3e(l, lid0, splat(u32::MAX), 8u64, (t302[16 + j] as u64) << 32 | t302[j] as u64);
								let t306: u64 = t305;
								t303[j] = t306 as u32;
								t303[16 + j] = (t306 >> 32) as u32;
							}
							t300 = core::mem::transmute::<[u32; 32], R<2>>(t303);
						} else {
							let t307 = splat64(8u64);
							t300 = i10d091c8a05d7d02(l, lid0, t298, t307, x34);
						}
						let t308 = lt64(t300, x31);
						t299 = R([vbslq_u32(t298[0], t308[0], t299[0])]);
					}
					t294 = R([vbslq_u32(t293[0], t299[0], t294[0])]);
				}
				let t309: R<1> = R([vandq_u32(t210[0], t294[0])]);
				{
					let t310 = splat(2u32);
					x26 = R([vbslq_u32(t309[0], t310[0], x26[0])]);
				}
				let t311: R<1> = R([vbicq_u32(t210[0], t294[0])]);
				{
					let t312 = ge64(x35, splat64(250u64));
					let t313: R<1> = R([vorrq_u32(t312[0], x36[0])]);
					let t314: R<1> = R([vandq_u32(t311[0], t313[0])]);
					{
						let t315 = splat(1u32);
						x26 = R([vbslq_u32(t314[0], t315[0], x26[0])]);
					}
				}
			}
		}
		let t316: R<1> = R([vaddq_u32(x5[0], t7[0])]);
		let t317 = words1(t316);
		stj_u32(live, x26, |j| (x3 as *mut u8).add(t317[j] as usize * 1));
	}
}

/// `state_owner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i27d9778aa045b7dc(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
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
		let t3 = id592e9fd1849dd25(l, lid0, t0, x0, x3);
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

/// `merge_rowsout_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i27e8ff3a8375b2a5(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = i20f84c9e63179739(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t14, 48);
		let t16 = i9f1df5d194b99a0f(l, lid0, live, t12, t15);
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = ib27b4457c0149f1e(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = iafa774092d0910a3(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t21: R<1> = R([vcltq_u32(t0[0], t20[0])]);
		let t22: R<1> = R([vandq_u32(live[0], t21[0])]);
		if any(&t22) {
			i10466c425940e7a1(l, lid0, t22, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x10);
			i9cdeaafaa7465984(l, lid0, t22, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x10);
		}
		let t23 = i73380b2fb1bbd127(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t24 = ix_on(live, t13);
		let t25 = ld_u32((t23.as_ptr() as *const u8) as *const u8, t24, 216);
		let t26 = i73380b2fb1bbd127(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t27 = ix_on(live, t13);
		let t28 = ld_u32((t26.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t27, 216);
		let t29: R<1> = R([vaddq_u32(t25[0], t28[0])]);
		let t30 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t31: R<1> = R([vmulq_u32(t29[0], t30[0])]);
		let t32: R<1> = R([vcltq_u32(t0[0], t31[0])]);
		let t33: R<1> = R([vandq_u32(live[0], t32[0])]);
		if any(&t33) {
			let t34 = i99f166f8ee1450ae(l, lid0, t33, t11.as_ptr() as *const u8, 0u32, x13);
			i1335a02def11dddb(l, lid0, t33, x13, t19.as_ptr() as *const u8, 0u32, t34.as_ptr() as *const u8, 0u32, x10);
		}
		let t35 = ix_on(live, t13);
		let t36 = ld_u64((t11.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t35, 48);
		let t37 = i74984a7de449e320(l, lid0, live, t36);
		let t38 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t39 = i385733f61a2e9b05(l, lid0, live, t38);
		let t40: R<1> = R([vmulq_u32(t37[0], t39[0])]);
		let t41: R<1> = R([vcltq_u32(t0[0], t40[0])]);
		let t42: R<1> = R([vandq_u32(live[0], t41[0])]);
		if any(&t42) {
			let t43 = i99f166f8ee1450ae(l, lid0, t42, t11.as_ptr() as *const u8, 0u32, x13);
			let t44 = bits(&t42);
			if t44.count_ones() <= 2 {
				let mut t45 = t44;
				while t45 != 0 {
					let j = t45.trailing_zeros() as usize;
					t45 &= t45 - 1;
					let t46: *const u8 = ((t11.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48));
					let t47: *const u8 = ((t43.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(312));
					ib772f7f6ddff1bdd(l, lid0, t46, x13, t47, x10.wrapping_add(j as u32));
				}
			} else {
				i791a63b696bb1918(l, lid0, t42, t11.as_ptr() as *const u8, 0u32, x13, t43.as_ptr() as *const u8, 0u32, x10);
			}
		}
	}
}

/// `ch_rule_row`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2808d25ae45363b9(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<1> {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let mut t0 = splat(if a0 == 4294967295u32 { u32::MAX } else { 0 });
	if !(((a0) == (4294967295u32))) {
		let t1 = i7054678da36b5b17(l, lid0, live, a1, a0);
		let t2 = splat(t1);
		t0 = R([vcgeq_u32(x1[0], t2[0])]);
	}
	let t3: R<1> = R([vbicq_u32(live[0], t0[0])]);
	let mut t4: R<1> = t0;
	if any(&t3) {
		let t5 = splat64(a1 as usize as u64);
		let t6 = splat(a0);
		let t7 = i7bc7563cee853aa9(l, lid0, t3, t5, t6, x1);
		let t8: R<1> = R([vmvnq_u32(t7[0])]);
		t4 = R([vbslq_u32(t3[0], t8[0], t4[0])]);
	}
	let t9: R<1> = R([vandq_u32(live[0], t4[0])]);
	{
		let t10 = splat(4294967295u32);
		res = R([vbslq_u32(t9[0], t10[0], res[0])]);
		live = R([vbicq_u32(live[0], t9[0])]);
	}
	if any(&live) {
		res = R([vbslq_u32(live[0], x1[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `layer_part`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i283942dd52ea3fda(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>) -> R<1> {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let [mut x2, mut x3, mut x4, mut x5] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ie713fe6cb41d6eb5(l, lid0, live, a0);
	x2 = splat(t0);
	let t1 = i33913ec16f0e851f(l, lid0, live, a0);
	x3 = splat(t1);
	x4 = x3;
	let mut t2 = live;
	loop {
		let t3: R<1> = R([vcltq_u32(x2[0], x3[0])]);
		t2 = R([vandq_u32(t2[0], t3[0])]);
		if !any(&t2) { break; }
		let t4: R<1> = R([vaddq_u32(x2[0], x3[0])]);
		x5 = R([vshlq_u32(t4[0], vdupq_n_s32(-1))]);
		let t5: R<2>;
		let t6 = bits(&t2);
		if t6.count_ones() <= 2 {
			let t7 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
			let mut t8 = [0u32; 32];
			let mut t9 = t6;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i5b1c99225d1588e5(l, lid0, splat(u32::MAX), a0, t7[j], 0u32);
				t8[j] = vgetq_lane_u32::<0>(t10[0]);
				t8[16 + j] = vgetq_lane_u32::<0>(t10[1]);
			}
			t5 = core::mem::transmute::<[u32; 32], R<2>>(t8);
		} else {
			let t11 = splat64(a0 as usize as u64);
			let t12 = Z1;
			t5 = ifcc406ae282bdf4e(l, lid0, t2, t11, x5, t12);
		}
		let t13 = lt64s(t5, x1);
		let t14: R<1> = R([vandq_u32(t2[0], t13[0])]);
		{
			let t15 = splat(1u32);
			let t16: R<1> = R([vaddq_u32(x5[0], t15[0])]);
			x2 = R([vbslq_u32(t14[0], t16[0], x2[0])]);
		}
		let t17: R<1> = R([vbicq_u32(t2[0], t13[0])]);
		{
			x3 = R([vbslq_u32(t17[0], x5[0], x3[0])]);
		}
	}
	let t18: R<1> = R([vcltq_u32(x2[0], x4[0])]);
	let t19: R<1> = R([vandq_u32(live[0], t18[0])]);
	let mut t20: R<1> = t18;
	if any(&t19) {
		let t21: R<2>;
		let t22 = bits(&t19);
		if t22.count_ones() <= 2 {
			let t23 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t24 = [0u32; 32];
			let mut t25 = t22;
			while t25 != 0 {
				let j = t25.trailing_zeros() as usize;
				t25 &= t25 - 1;
				let t26 = i5b1c99225d1588e5(l, lid0, splat(u32::MAX), a0, t23[j], 0u32);
				t24[j] = vgetq_lane_u32::<0>(t26[0]);
				t24[16 + j] = vgetq_lane_u32::<0>(t26[1]);
			}
			t21 = core::mem::transmute::<[u32; 32], R<2>>(t24);
		} else {
			let t27 = splat64(a0 as usize as u64);
			let t28 = Z1;
			t21 = ifcc406ae282bdf4e(l, lid0, t19, t27, x2, t28);
		}
		let t29 = eq64(t21, x1);
		t20 = R([vbslq_u32(t19[0], t29[0], t20[0])]);
	}
	let mut t30 = Z1;
	let t31: R<1> = R([vandq_u32(live[0], t20[0])]);
	let t32: R<1> = R([vbicq_u32(live[0], t20[0])]);
	{
		t30 = R([vbslq_u32(t31[0], x2[0], t30[0])]);
	}
	{
		let t33 = splat(4294967295u32);
		t30 = R([vbslq_u32(t32[0], t33[0], t30[0])]);
	}
	res = t30;
	return res;
}

/// `atoms_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2854445ffed4a333(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> [u8; 16] {
	let mut x1_0: *const u8 = core::ptr::null();
	let mut x1_8: u32 = 0;
	let mut x1_12: u32 = 0;
	let mut live = k;
	let mut res: [u8; 16] = [0u8; 16];
	if !any(&live) { return res; }
	x1_0 = 0usize as *const u8;
	x1_8 = 0u32;
	x1_12 = 0u32;
	x1_0 = x0;
	x1_8 = (x0.wrapping_add(40usize) as *const u32).read_unaligned();
	let mut t0 = [0u8; 16];
	(t0.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x1_0);
	(t0.as_mut_ptr().add(8) as *mut u32).write_unaligned(x1_8);
	(t0.as_mut_ptr().add(12) as *mut u32).write_unaligned(x1_12);
	res = (t0.as_ptr() as *const [u8; 16]).read_unaligned();
	return res;
}

/// `named_blocks_named_blocks_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i285f4b44f077442f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = if984483fd4c3f8d9(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = if984483fd4c3f8d9(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

