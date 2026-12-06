//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `po_walk`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i86f3e5a4c16a1561(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, mut x2: R<2>, x3: R<1>, x4: &mut R<2>, x5: &mut R<1>, x6: *const u8, x7: bool, x8: &mut R<1>) -> R<1> {
	let mut x16: u32 = 0;
	let mut x18: u32 = 0;
	let mut x20: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x28: u32 = 0;
	let mut x33: u32 = 0;
	let [mut x9, mut x13, mut x14, mut x17, mut x19, mut x21, mut x23, mut x24, mut x27, mut x29, mut x30, mut x31, mut x32, mut x22_40, mut x22_44] = [Z1; 15];
	let [mut x10, mut x11, mut x12, mut x15, mut x22_0, mut x22_8, mut x22_16, mut x22_24, mut x22_32] = [Z2; 9];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	x9 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t1, 128);
	let t2 = splat64(0u64);
	x10 = t2;
	x11 = splat64(65536u64);
	x12 = t2;
	let t3 = Z1;
	x13 = t3;
	x14 = t3;
	let t4 = ix_on(live, t0);
	let t5 = ld_u32(x1b.wrapping_add(52u64 as usize) as *const u8, t4, 128);
	let t6 = splat(64u32);
	let t7: R<1> = R([vceqq_u32(t5[0], t6[0])]);
	let mut t8 = Z2;
	let t9: R<1> = R([vandq_u32(live[0], t7[0])]);
	let t10: R<1> = R([vbicq_u32(live[0], t7[0])]);
	{
		let t11 = splat64(18446744073709551615u64);
		t8 = R(core::array::from_fn(|r| vbslq_u32(t9[0], t11[r], t8[r])));
	}
	if any(&t10) {
		let t12 = ix_on(t10, t0);
		let t13 = ld_u32(x1b.wrapping_add(52u64 as usize) as *const u8, t12, 128);
		let t14: R<1> = R([t13[0]]);
		let t15 = shlv64(splat64(1u64), t14);
		let t16 = t15 - splat64(1u64);
		t8 = R(core::array::from_fn(|r| vbslq_u32(t10[0], t16[r], t8[r])));
	}
	x15 = t8;
	if x7 {
		x16 = 0u32;
		loop {
			if !(x16 < 64u32) { break; }
			let t17 = splat(88u32);
			let t18: R<1> = R([vaddq_u32(x9[0], t17[0])]);
			let t19 = splat(x16);
			let t20: R<1> = R([vaddq_u32(t18[0], t19[0])]);
			let t21 = splat(0u8 as u32);
			let t22 = words1(t20);
			stj_u8(live, t21, |j| (x6 as *mut u8).add(t22[j] as usize * 1));
			let t23 = splat(152u32);
			let t24: R<1> = R([vaddq_u32(x9[0], t23[0])]);
			let t25 = splat(4u32.wrapping_mul(x16));
			let t26: R<1> = R([vaddq_u32(t24[0], t25[0])]);
			let t27 = words1(t26);
			stj_u32(live, t3, |j| (x6 as *mut u8).add(t27[j] as usize * 1));
			let t28 = x16;
			x16 = x16.wrapping_add(1u32);
		}
	}
	let mut t29 = live;
	loop {
		let t30 = ne64(x2, x15);
		t29 = R([vandq_u32(t29[0], t30[0])]);
		if !any(&t29) { break; }
		let mut t31 = Z1;
		x17 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		x18 = 0u32;
		let mut t32 = t29;
		loop {
			let t33 = ix_on(t32, t0);
			let t34 = ld_u32(x1b.wrapping_add(52u64 as usize) as *const u8, t33, 128);
			let t35 = splat(x18);
			let t36: R<1> = R([vcltq_u32(t35[0], t34[0])]);
			t32 = R([vandq_u32(t32[0], t36[0])]);
			if !any(&t32) { break; }
			let mut t37 = Z1;
			let t38 = shr64(x2, (x18 as u64) as u32);
			let t39 = splat(1u32);
			let t40: R<1> = R([vandq_u32(t38[0], t39[0])]);
			let t41 = ne64(cat_w(t40, Z1), splat64(0u64));
			let t42: R<1> = R([vandq_u32(t32[0], t41[0])]);
			if any(&t42) {
				t37 = R([vorrq_u32(t37[0], t42[0])]);
			}
			let t43: R<1> = R([vbicq_u32(vandq_u32(t32[0], live[0]), t37[0])]);
			if any(&t43) {
				let t44 = splat(x18);
				let t45 = i0ae8aee3cfde9845(l, lid0, t43, x0, x1b, x1i, t44, x2, &mut x19);
				let t46: R<1> = R([vceqq_u32(x19[0], t3[0])]);
				let t47: R<1> = R([vbicq_u32(t43[0], t46[0])]);
				let mut t48: R<1> = t46;
				if any(&t47) {
					let t49 = splat(x18);
					let t50 = i39fd2c565156b5d0(l, lid0, t47, x0, x1b, x1i, t49, x2);
					let t51: R<1> = R([vmvnq_u32(t50[0])]);
					t48 = R([vbslq_u32(t47[0], t51[0], t48[0])]);
				}
				let t52: R<1> = R([vandq_u32(t43[0], t48[0])]);
				if any(&t52) {
					t37 = R([vorrq_u32(t37[0], t52[0])]);
				}
				let t53: R<1> = R([vbicq_u32(vandq_u32(t43[0], live[0]), t37[0])]);
				if any(&t53) {
					let t54 = splat(x18);
					let t55 = i44bb338af9a41039(l, lid0, t53, x0, x1b, x1i, t54, x2);
					let t56 = iota(0u32);
					let t57 = ix_on(t53, t56);
					let t58 = ld_u32((t55.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t57, 48);
					let t59: R<1> = R([vceqq_u32(t58[0], t3[0])]);
					let t60: R<1> = R([vandq_u32(t53[0], t59[0])]);
					{
						let t61 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = R([vbslq_u32(t60[0], t61[0], res[0])]);
						live = R([vbicq_u32(live[0], t60[0])]);
					}
					let t62: R<1> = R([vbicq_u32(vandq_u32(t53[0], live[0]), t37[0])]);
					if any(&t62) {
						let t63: R<2>;
						let t64 = bits(&t62);
						if t64.count_ones() <= 2 {
							let t65 = core::mem::transmute::<R<2>, [u32; 16]>(x10);
							let t66 = core::mem::transmute::<R<2>, [u32; 16]>(x11);
							let mut t67 = [0u32; 16];
							let mut t68 = t64;
							while t68 != 0 {
								let j = t68.trailing_zeros() as usize;
								t68 &= t68 - 1;
								let t69: *const u8 = ((t55.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48));
								let t70 = if970ca69a8884664(l, lid0, splat(u32::MAX), t69, (t65[8 + j] as u64) << 32 | t65[j] as u64, (t66[8 + j] as u64) << 32 | t66[j] as u64);
								let t71: u64 = t70;
								t67[j] = t71 as u32;
								t67[8 + j] = (t71 >> 32) as u32;
							}
							t63 = core::mem::transmute::<[u32; 16], R<2>>(t67);
						} else {
							t63 = i85081aa5721dca26(l, lid0, t62, t55.as_ptr() as *const u8, 0u32, x10, x11);
						}
						x10 = R(core::array::from_fn(|r| vbslq_u32(t62[0], t63[r], x10[r])));
						let t72 = ix_on(t62, t56);
						let t73 = ld_u64((t55.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t72, 48);
						let t74: R<2>;
						let t75 = bits(&t62);
						if t75.count_ones() <= 2 {
							let t76 = core::mem::transmute::<R<2>, [u32; 16]>(x11);
							let t77 = core::mem::transmute::<R<2>, [u32; 16]>(t73);
							let mut t78 = [0u32; 16];
							let mut t79 = t75;
							while t79 != 0 {
								let j = t79.trailing_zeros() as usize;
								t79 &= t79 - 1;
								let t80 = ib808d7228f9513aa(l, lid0, splat(u32::MAX), (t76[8 + j] as u64) << 32 | t76[j] as u64, (t77[8 + j] as u64) << 32 | t77[j] as u64);
								let t81: u64 = t80;
								t78[j] = t81 as u32;
								t78[8 + j] = (t81 >> 32) as u32;
							}
							t74 = core::mem::transmute::<[u32; 16], R<2>>(t78);
						} else {
							t74 = i20b42e3bc53d17de(l, lid0, t62, x11, t73);
						}
						x11 = R(core::array::from_fn(|r| vbslq_u32(t62[0], t74[r], x11[r])));
						if x7 {
							let t82 = ix_on(t62, t56);
							let t83 = ld_u32((t55.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t82, 48);
							let t84: R<1> = R([vandq_u32(t83[0], vdupq_n_u32(255))]);
							let t85 = splat(88u32);
							let t86: R<1> = R([vaddq_u32(x9[0], t85[0])]);
							let t87 = splat(x18);
							let t88: R<1> = R([vaddq_u32(t86[0], t87[0])]);
							let t89 = words1(t88);
							stj_u8(t62, t84, |j| (x6 as *mut u8).add(t89[j] as usize * 1));
							let t90 = ix_on(t62, t56);
							let t91 = ld_u64((t55.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t90, 48);
							let t92 = lt64(splat64(4294967295u64), t91);
							let mut t93 = Z1;
							let t94: R<1> = R([vandq_u32(t62[0], t92[0])]);
							let t95: R<1> = R([vbicq_u32(t62[0], t92[0])]);
							{
								let t96 = splat(4294967295u32);
								t93 = R([vbslq_u32(t94[0], t96[0], t93[0])]);
							}
							if any(&t95) {
								let t97 = ix_on(t95, t56);
								let t98 = ld_u64((t55.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t97, 48);
								let t99: R<1> = R([t98[0]]);
								t93 = R([vbslq_u32(t95[0], t99[0], t93[0])]);
							}
							let t100 = splat(152u32);
							let t101: R<1> = R([vaddq_u32(x9[0], t100[0])]);
							let t102 = splat(4u32.wrapping_mul(x18));
							let t103: R<1> = R([vaddq_u32(t101[0], t102[0])]);
							let t104 = words1(t103);
							stj_u32(t62, t93, |j| (x6 as *mut u8).add(t104[j] as usize * 1));
						}
						let t105 = x2 | splat64(1u64.wrapping_shl((x18 as u64) as u32));
						x2 = R(core::array::from_fn(|r| vbslq_u32(t62[0], t105[r], x2[r])));
						let t106 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						x17 = R([vbslq_u32(t62[0], t106[0], x17[0])]);
					}
				}
			}
			let t107: R<1> = R([vandq_u32(t32[0], live[0])]);
			let t108 = x18;
			x18 = x18.wrapping_add(1u32);
			t32 = R([vandq_u32(t32[0], live[0])]);
		}
		let t109: R<1> = R([vbicq_u32(vandq_u32(t29[0], live[0]), t31[0])]);
		if any(&t109) {
			let t110: R<1> = R([vandq_u32(t109[0], x17[0])]);
			if any(&t110) {
				t31 = R([vorrq_u32(t31[0], t110[0])]);
			}
			let t111: R<1> = R([vbicq_u32(vandq_u32(t109[0], live[0]), t31[0])]);
			if any(&t111) {
				let t112 = splat(4294967295u32);
				x21 = t112;
				x22_0 = t2;
				x22_8 = t2;
				x22_16 = t2;
				x22_24 = t2;
				x22_32 = t2;
				x22_40 = t3;
				x22_44 = t3;
				x23 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x24 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x25 = 0u32;
				let mut t113 = t111;
				loop {
					let t114 = ix_on(t113, t0);
					let t115 = ld_u32(x1b.wrapping_add(52u64 as usize) as *const u8, t114, 128);
					let t116 = splat(x25);
					let t117: R<1> = R([vcltq_u32(t116[0], t115[0])]);
					let t118: R<1> = R([vmvnq_u32(x24[0])]);
					let t119: R<1> = R([vandq_u32(t117[0], t118[0])]);
					t113 = R([vandq_u32(t113[0], t119[0])]);
					if !any(&t113) { break; }
					let t120 = shr64(x2, (x25 as u64) as u32);
					let t121 = splat(1u32);
					let t122: R<1> = R([vandq_u32(t120[0], t121[0])]);
					let t123 = eq64(cat_w(t122, Z1), splat64(0u64));
					let t124: R<1> = R([vandq_u32(t113[0], t123[0])]);
					let mut t125: R<1> = t123;
					if any(&t124) {
						let t126 = splat(x25);
						let t127 = ia25ace247d6cfb46(l, lid0, t124, x0, x1b, x1i, t126);
						t125 = R([vbslq_u32(t124[0], t127[0], t125[0])]);
					}
					let t128: R<1> = R([vandq_u32(t113[0], t125[0])]);
					let mut t129: R<1> = t125;
					if any(&t128) {
						let t130 = splat(x25);
						let t131 = i39fd2c565156b5d0(l, lid0, t128, x0, x1b, x1i, t130, x2);
						t129 = R([vbslq_u32(t128[0], t131[0], t129[0])]);
					}
					let t132: R<1> = R([vandq_u32(t113[0], t129[0])]);
					{
						let t133 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						x24 = R([vbslq_u32(t132[0], t133[0], x24[0])]);
					}
					let t134: R<1> = R([vandq_u32(t113[0], live[0])]);
					let t135 = x25;
					x25 = x25.wrapping_add(1u32);
				}
				x26 = 0u32;
				let mut t136 = t111;
				loop {
					let t137 = splat(if x26 < 64u32 { u32::MAX } else { 0 });
					t136 = R([vandq_u32(t136[0], t137[0])]);
					if !any(&t136) { break; }
					let mut t138 = Z1;
					let t139 = splat(2u32);
					let t140: R<1> = R([vceqq_u32(x3[0], t139[0])]);
					let mut t141 = Z1;
					let t142: R<1> = R([vandq_u32(t136[0], t140[0])]);
					let t143: R<1> = R([vbicq_u32(t136[0], t140[0])]);
					if any(&t142) {
						let t144 = ix_on(t142, t0);
						let t145 = ld_u64(x1b.wrapping_add(16u64 as usize) as *const u8, t144, 128);
						let t146 = splat(24u32);
						let t147: R<1> = R([vaddq_u32(x9[0], t146[0])]);
						let t148 = splat(x26);
						let t149: R<1> = R([vaddq_u32(t147[0], t148[0])]);
						let t150: R<1> = R([t149[0]]);
						let t151 = t145 + cat_w(t150, Z1);
						let t152 = lda_u8(t151, t142);
						t141 = R([vbslq_u32(t142[0], t152[0], t141[0])]);
					}
					{
						let t153 = splat(x26);
						t141 = R([vbslq_u32(t143[0], t153[0], t141[0])]);
					}
					x27 = t141;
					let t154 = ix_on(t136, t0);
					let t155 = ld_u32(x1b.wrapping_add(52u64 as usize) as *const u8, t154, 128);
					let t156: R<1> = R([vcgeq_u32(x27[0], t155[0])]);
					let t157: R<1> = R([x27[0]]);
					let t158 = shrv64(x2, t157);
					let t159 = splat(1u32);
					let t160: R<1> = R([vandq_u32(t158[0], t159[0])]);
					let t161 = ne64(cat_w(t160, Z1), splat64(0u64));
					let t162: R<1> = R([vorrq_u32(t156[0], t161[0])]);
					let t163: R<1> = R([vbicq_u32(t136[0], t162[0])]);
					let mut t164: R<1> = t162;
					if any(&t163) {
						let t165 = ia25ace247d6cfb46(l, lid0, t163, x0, x1b, x1i, x27);
						let t166: R<1> = R([vmvnq_u32(t165[0])]);
						t164 = R([vbslq_u32(t163[0], t166[0], t164[0])]);
					}
					let t167: R<1> = R([vandq_u32(t136[0], t164[0])]);
					if any(&t167) {
						t138 = R([vorrq_u32(t138[0], t167[0])]);
					}
					let t168: R<1> = R([vbicq_u32(vandq_u32(t136[0], live[0]), t138[0])]);
					if any(&t168) {
						let t169: R<1> = R([vandq_u32(t168[0], x24[0])]);
						let mut t170: R<1> = x24;
						if any(&t169) {
							let t171 = i39fd2c565156b5d0(l, lid0, t169, x0, x1b, x1i, x27, x2);
							let t172: R<1> = R([vmvnq_u32(t171[0])]);
							t170 = R([vbslq_u32(t169[0], t172[0], t170[0])]);
						}
						let t173: R<1> = R([vandq_u32(t168[0], t170[0])]);
						if any(&t173) {
							t138 = R([vorrq_u32(t138[0], t173[0])]);
						}
						let t174: R<1> = R([vbicq_u32(vandq_u32(t168[0], live[0]), t138[0])]);
						if any(&t174) {
							let t175 = i44bb338af9a41039(l, lid0, t174, x0, x1b, x1i, x27, x2);
							let t176 = iota(0u32);
							let t177 = ix_on(t174, t176);
							let t178 = ld_u32((t175.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t177, 48);
							let t179: R<1> = R([vceqq_u32(t178[0], t3[0])]);
							let t180: R<1> = R([vandq_u32(t174[0], t179[0])]);
							{
								let t181 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								res = R([vbslq_u32(t180[0], t181[0], res[0])]);
								live = R([vbicq_u32(live[0], t180[0])]);
							}
							let t182: R<1> = R([vbicq_u32(vandq_u32(t174[0], live[0]), t138[0])]);
							if any(&t182) {
								let t183 = i0ae8aee3cfde9845(l, lid0, t182, x0, x1b, x1i, x27, x2, &mut x29);
								x30 = R([vcneq_u32(t183[0], t3[0])]);
								let t184: R<1> = R([vceqq_u32(x21[0], t112[0])]);
								let mut t185 = Z1;
								let t186: R<1> = R([vandq_u32(t182[0], t184[0])]);
								let t187: R<1> = R([vbicq_u32(t182[0], t184[0])]);
								{
									let t188 = splat(1i32 as u32);
									t185 = R([vbslq_u32(t186[0], t188[0], t185[0])]);
								}
								if any(&t187) {
									let t189: R<1> = R([vcneq_u32(x3[0], t159[0])]);
									let mut t190 = Z1;
									let t191: R<1> = R([vandq_u32(t187[0], t189[0])]);
									let t192: R<1> = R([vbicq_u32(t187[0], t189[0])]);
									{
										let t193 = splat(0i32 as u32);
										t190 = R([vbslq_u32(t191[0], t193[0], t190[0])]);
									}
									if any(&t192) {
										let t194: R<1> = R([vmvnq_u32(x23[0])]);
										let t195: R<1> = R([vandq_u32(x30[0], t194[0])]);
										let t196: R<1> = R([vbicq_u32(t192[0], t195[0])]);
										let mut t197: R<1> = t195;
										if any(&t196) {
											let t198: R<1> = R([vshrq_n_u32::<31>(x30[0])]);
											let t199: R<1> = R([vshrq_n_u32::<31>(x23[0])]);
											let t200: R<1> = R([vceqq_u32(t198[0], t199[0])]);
											let t201: R<1> = R([vandq_u32(t196[0], t200[0])]);
											let mut t202: R<1> = t200;
											if any(&t201) {
												let t203: R<2>;
												let t204 = bits(&t201);
												if t204.count_ones() <= 2 {
													let mut t205 = [0u32; 16];
													let mut t206 = t204;
													while t206 != 0 {
														let j = t206.trailing_zeros() as usize;
														t206 &= t206 - 1;
														let t207: *const u8 = ((t175.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48));
														let t208 = icdd56873006fd63e(l, lid0, splat(u32::MAX), t207);
														let t209: u64 = t208;
														t205[j] = t209 as u32;
														t205[8 + j] = (t209 >> 32) as u32;
													}
													t203 = core::mem::transmute::<[u32; 16], R<2>>(t205);
												} else {
													t203 = i8514cd365766357c(l, lid0, t201, t175.as_ptr() as *const u8, 0u32);
												}
												let mut t210 = [[0u8; 48]; 8];
												let t211 = core::mem::transmute::<R<2>, [u32; 16]>(x22_0);
												let t212 = core::mem::transmute::<R<2>, [u32; 16]>(x22_8);
												let t213 = core::mem::transmute::<R<2>, [u32; 16]>(x22_16);
												let t214 = core::mem::transmute::<R<2>, [u32; 16]>(x22_24);
												let t215 = core::mem::transmute::<R<2>, [u32; 16]>(x22_32);
												let t216 = core::mem::transmute::<R<1>, [u32; 8]>(x22_40);
												let t217 = core::mem::transmute::<R<1>, [u32; 8]>(x22_44);
												for j in 0..8 { (t210[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t211[8 + j] as u64) << 32 | t211[j] as u64); (t210[j].as_mut_ptr().add(8) as *mut u64).write_unaligned((t212[8 + j] as u64) << 32 | t212[j] as u64); (t210[j].as_mut_ptr().add(16) as *mut u64).write_unaligned((t213[8 + j] as u64) << 32 | t213[j] as u64); (t210[j].as_mut_ptr().add(24) as *mut u64).write_unaligned((t214[8 + j] as u64) << 32 | t214[j] as u64); (t210[j].as_mut_ptr().add(32) as *mut u64).write_unaligned((t215[8 + j] as u64) << 32 | t215[j] as u64); (t210[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t216[j]); (t210[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t217[j]); }
												let t218: R<2>;
												let t219 = bits(&t201);
												if t219.count_ones() <= 2 {
													let mut t220 = [0u32; 16];
													let mut t221 = t219;
													while t221 != 0 {
														let j = t221.trailing_zeros() as usize;
														t221 &= t221 - 1;
														let t222: *const u8 = ((t210.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48));
														let t223 = icdd56873006fd63e(l, lid0, splat(u32::MAX), t222);
														let t224: u64 = t223;
														t220[j] = t224 as u32;
														t220[8 + j] = (t224 >> 32) as u32;
													}
													t218 = core::mem::transmute::<[u32; 16], R<2>>(t220);
												} else {
													t218 = i8514cd365766357c(l, lid0, t201, t210.as_ptr() as *const u8, 0u32);
												}
												let t225 = lt64(t203, t218);
												t202 = R([vbslq_u32(t201[0], t225[0], t202[0])]);
											}
											t197 = R([vbslq_u32(t196[0], t202[0], t197[0])]);
										}
										let t226: R<1> = R([vshrq_n_u32::<31>(t197[0])]);
										t190 = R([vbslq_u32(t192[0], t226[0], t190[0])]);
									}
									t185 = R([vbslq_u32(t187[0], t190[0], t185[0])]);
								}
								x31 = R([vtstq_u32(t185[0], t185[0])]);
								let t227: R<1> = R([vandq_u32(t182[0], x31[0])]);
								if any(&t227) {
									x21 = R([vbslq_u32(t227[0], x27[0], x21[0])]);
									let t228 = ix_on(t227, t176);
									let t229 = ld_u64((t175.as_ptr() as *const u8) as *const u8, t228, 48);
									x22_0 = R(core::array::from_fn(|r| vbslq_u32(t227[0], t229[r], x22_0[r])));
									let t230 = ix_on(t227, t176);
									let t231 = ld_u64((t175.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t230, 48);
									x22_8 = R(core::array::from_fn(|r| vbslq_u32(t227[0], t231[r], x22_8[r])));
									let t232 = ix_on(t227, t176);
									let t233 = ld_u64((t175.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t232, 48);
									x22_16 = R(core::array::from_fn(|r| vbslq_u32(t227[0], t233[r], x22_16[r])));
									let t234 = ix_on(t227, t176);
									let t235 = ld_u64((t175.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t234, 48);
									x22_24 = R(core::array::from_fn(|r| vbslq_u32(t227[0], t235[r], x22_24[r])));
									let t236 = ix_on(t227, t176);
									let t237 = ld_u64((t175.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t236, 48);
									x22_32 = R(core::array::from_fn(|r| vbslq_u32(t227[0], t237[r], x22_32[r])));
									let t238 = ix_on(t227, t176);
									let t239 = ld_u32((t175.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t238, 48);
									x22_40 = R([vbslq_u32(t227[0], t239[0], x22_40[0])]);
									let t240 = ix_on(t227, t176);
									let t241 = ld_u32((t175.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t240, 48);
									x22_44 = R([vbslq_u32(t227[0], t241[0], x22_44[0])]);
									x23 = R([vbslq_u32(t227[0], x30[0], x23[0])]);
								}
							}
						}
					}
					let t242: R<1> = R([vandq_u32(t136[0], live[0])]);
					let t243 = x26;
					x26 = x26.wrapping_add(1u32);
					t136 = R([vandq_u32(t136[0], live[0])]);
				}
				let t244: R<1> = R([vbicq_u32(vandq_u32(t111[0], live[0]), t31[0])]);
				if any(&t244) {
					let t245: R<1> = R([vceqq_u32(x21[0], t112[0])]);
					let t246: R<1> = R([vandq_u32(t244[0], t245[0])]);
					{
						let t247 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = R([vbslq_u32(t246[0], t247[0], res[0])]);
						live = R([vbicq_u32(live[0], t246[0])]);
					}
					let t248: R<1> = R([vbicq_u32(vandq_u32(t244[0], live[0]), t31[0])]);
					if any(&t248) {
						let t249: R<1> = R([vmvnq_u32(x23[0])]);
						let t250: R<1> = R([vandq_u32(t248[0], t249[0])]);
						{
							let t251 = x14;
							x14 = R([vsubq_u32(x14[0], t250[0])]);
						}
						let mut t252 = [[0u8; 48]; 8];
						let t253 = core::mem::transmute::<R<2>, [u32; 16]>(x22_0);
						let t254 = core::mem::transmute::<R<2>, [u32; 16]>(x22_8);
						let t255 = core::mem::transmute::<R<2>, [u32; 16]>(x22_16);
						let t256 = core::mem::transmute::<R<2>, [u32; 16]>(x22_24);
						let t257 = core::mem::transmute::<R<2>, [u32; 16]>(x22_32);
						let t258 = core::mem::transmute::<R<1>, [u32; 8]>(x22_40);
						let t259 = core::mem::transmute::<R<1>, [u32; 8]>(x22_44);
						for j in 0..8 { (t252[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t253[8 + j] as u64) << 32 | t253[j] as u64); (t252[j].as_mut_ptr().add(8) as *mut u64).write_unaligned((t254[8 + j] as u64) << 32 | t254[j] as u64); (t252[j].as_mut_ptr().add(16) as *mut u64).write_unaligned((t255[8 + j] as u64) << 32 | t255[j] as u64); (t252[j].as_mut_ptr().add(24) as *mut u64).write_unaligned((t256[8 + j] as u64) << 32 | t256[j] as u64); (t252[j].as_mut_ptr().add(32) as *mut u64).write_unaligned((t257[8 + j] as u64) << 32 | t257[j] as u64); (t252[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t258[j]); (t252[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t259[j]); }
						let t260: R<2>;
						let t261 = bits(&t248);
						if t261.count_ones() <= 2 {
							let t262 = core::mem::transmute::<R<2>, [u32; 16]>(x10);
							let t263 = core::mem::transmute::<R<2>, [u32; 16]>(x11);
							let mut t264 = [0u32; 16];
							let mut t265 = t261;
							while t265 != 0 {
								let j = t265.trailing_zeros() as usize;
								t265 &= t265 - 1;
								let t266: *const u8 = ((t252.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48));
								let t267 = if970ca69a8884664(l, lid0, splat(u32::MAX), t266, (t262[8 + j] as u64) << 32 | t262[j] as u64, (t263[8 + j] as u64) << 32 | t263[j] as u64);
								let t268: u64 = t267;
								t264[j] = t268 as u32;
								t264[8 + j] = (t268 >> 32) as u32;
							}
							t260 = core::mem::transmute::<[u32; 16], R<2>>(t264);
						} else {
							t260 = i85081aa5721dca26(l, lid0, t248, t252.as_ptr() as *const u8, 0u32, x10, x11);
						}
						x10 = R(core::array::from_fn(|r| vbslq_u32(t248[0], t260[r], x10[r])));
						let t269: R<2>;
						let t270 = bits(&t248);
						if t270.count_ones() <= 2 {
							let t271 = core::mem::transmute::<R<2>, [u32; 16]>(x11);
							let t272 = core::mem::transmute::<R<2>, [u32; 16]>(x22_8);
							let mut t273 = [0u32; 16];
							let mut t274 = t270;
							while t274 != 0 {
								let j = t274.trailing_zeros() as usize;
								t274 &= t274 - 1;
								let t275 = ib808d7228f9513aa(l, lid0, splat(u32::MAX), (t271[8 + j] as u64) << 32 | t271[j] as u64, (t272[8 + j] as u64) << 32 | t272[j] as u64);
								let t276: u64 = t275;
								t273[j] = t276 as u32;
								t273[8 + j] = (t276 >> 32) as u32;
							}
							t269 = core::mem::transmute::<[u32; 16], R<2>>(t273);
						} else {
							t269 = i20b42e3bc53d17de(l, lid0, t248, x11, x22_8);
						}
						x11 = R(core::array::from_fn(|r| vbslq_u32(t248[0], t269[r], x11[r])));
						if x7 {
							let t277: R<1> = R([vandq_u32(x22_40[0], vdupq_n_u32(255))]);
							let t278 = splat(88u32);
							let t279: R<1> = R([vaddq_u32(x9[0], t278[0])]);
							let t280: R<1> = R([vaddq_u32(t279[0], x21[0])]);
							let t281 = words1(t280);
							stj_u8(t248, t277, |j| (x6 as *mut u8).add(t281[j] as usize * 1));
							let t282 = lt64(splat64(4294967295u64), x22_24);
							let mut t283 = Z1;
							let t284: R<1> = R([vandq_u32(t248[0], t282[0])]);
							let t285: R<1> = R([vbicq_u32(t248[0], t282[0])]);
							{
								t283 = R([vbslq_u32(t284[0], t112[0], t283[0])]);
							}
							{
								let t286: R<1> = R([x22_24[0]]);
								t283 = R([vbslq_u32(t285[0], t286[0], t283[0])]);
							}
							let t287 = splat(152u32);
							let t288: R<1> = R([vaddq_u32(x9[0], t287[0])]);
							let t289 = splat(4u32);
							let t290: R<1> = R([vmulq_u32(t289[0], x21[0])]);
							let t291: R<1> = R([vaddq_u32(t288[0], t290[0])]);
							let t292 = words1(t291);
							stj_u32(t248, t283, |j| (x6 as *mut u8).add(t292[j] as usize * 1));
							let t293: R<1> = R([vandq_u32(x21[0], vdupq_n_u32(255))]);
							let t294 = splat(24u32);
							let t295: R<1> = R([vaddq_u32(x9[0], t294[0])]);
							let t296: R<1> = R([vaddq_u32(t295[0], x13[0])]);
							let t297 = words1(t296);
							stj_u8(t248, t293, |j| (x6 as *mut u8).add(t297[j] as usize * 1));
						}
						let t298: R<1> = R([x21[0]]);
						let t299 = shlv64(splat64(1u64), t298);
						let t300 = x12 | t299;
						x12 = R(core::array::from_fn(|r| vbslq_u32(t248[0], t300[r], x12[r])));
						let t301: R<1> = R([x21[0]]);
						let t302 = shlv64(splat64(1u64), t301);
						let t303 = x2 | t302;
						x2 = R(core::array::from_fn(|r| vbslq_u32(t248[0], t303[r], x2[r])));
						let t304 = x13;
						x13 = R([vsubq_u32(x13[0], t248[0])]);
					}
				}
			}
		}
		t29 = R([vandq_u32(t29[0], live[0])]);
	}
	if any(&live) {
		if x7 {
			x32 = R([vbslq_u32(live[0], x13[0], x32[0])]);
			x33 = 0u32;
			loop {
				if !(x33 < 64u32) { break; }
				let t305 = shr64(x12, (x33 as u64) as u32);
				let t306 = splat(1u32);
				let t307: R<1> = R([vandq_u32(t305[0], t306[0])]);
				let t308 = eq64(cat_w(t307, Z1), splat64(0u64));
				let t309: R<1> = R([vandq_u32(live[0], t308[0])]);
				{
					let t310 = splat(24u32);
					let t311: R<1> = R([vaddq_u32(x9[0], t310[0])]);
					let t312: R<1> = R([vaddq_u32(t311[0], x32[0])]);
					let t313 = splat((x33 as u8) as u32);
					let t314 = words1(t312);
					stj_u8(t309, t313, |j| (x6 as *mut u8).add(t314[j] as usize * 1));
					let t315 = x32;
					x32 = R([vsubq_u32(x32[0], t309[0])]);
				}
				let t316 = x33;
				x33 = x33.wrapping_add(1u32);
			}
		}
		(*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0] = R(core::array::from_fn(|r| vbslq_u32(live[0], x10[r], (*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0].0[r])));
		(*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], x14[0], (*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0].0[0])]);
		(*(core::ptr::addr_of_mut!(*x8) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], x13[0], (*(core::ptr::addr_of_mut!(*x8) as *mut [R<1>; 1]))[0].0[0])]);
		let t317 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t317[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `px_hash_row`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i86ffbeee3bdf5b02(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3: R<1>) -> R<1> {
	let mut x5: u32 = 0;
	let mut x4 = Z1;
	let mut live = k;
	let mut res = Z1;
	let t0: R<1> = R([vshlq_u32(x3[0], vdupq_n_s32((8u32 & 31) as i32))]);
	let t1: R<1> = R([vorrq_u32(x2[0], t0[0])]);
	let t2 = splat(2654435769u32);
	x4 = R([veorq_u32(t2[0], t1[0])]);
	x5 = 0u32;
	loop {
		if !(x5 < 16u32) { break; }
		let t3: R<1> = R([vshlq_u32(x3[0], vnegq_s32(vdupq_n_s32((x5 & 31) as i32)))]);
		let t4 = splat(1u32);
		let t5: R<1> = R([vandq_u32(t3[0], t4[0])]);
		let t6 = Z1;
		let t7: R<1> = R([vcneq_u32(t5[0], t6[0])]);
		let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
		{
			let t9: R<2>;
			let t10 = bits(&t8);
			if t10.count_ones() <= 2 {
				let t11 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
				let t12 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let mut t13 = [0u32; 16];
				let mut t14 = t10;
				while t14 != 0 {
					let j = t14.trailing_zeros() as usize;
					t14 &= t14 - 1;
					let t15 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t11[8 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8, t12[j], x5);
					let t16: u64 = t15 as u64;
					t13[j] = t16 as u32;
					t13[8 + j] = (t16 >> 32) as u32;
				}
				t9 = core::mem::transmute::<[u32; 16], R<2>>(t13);
			} else {
				let t17 = splat(x5);
				t9 = ida10d64194e4ab8c(l, lid0, t8, x0, x1, t17);
			}
			let t18: R<1>;
			let t19 = bits(&t8);
			if t19.count_ones() <= 2 {
				let t20 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
				let t21 = core::mem::transmute::<R<2>, [u32; 16]>(t9);
				let mut t22 = [0u32; 8];
				let mut t23 = t19;
				while t23 != 0 {
					let j = t23.trailing_zeros() as usize;
					t23 &= t23 - 1;
					let t24 = i2051413a3e6cf3cc(l, lid0, splat(u32::MAX), t20[j], ((t21[8 + j] as u64) << 32 | t21[j] as u64) as i64);
					t22[j] = t24;
				}
				t18 = core::mem::transmute::<[u32; 8], R<1>>(t22);
			} else {
				t18 = i6a7b18f3f38f0fb7(l, lid0, t8, x4, t9);
			}
			x4 = R([vbslq_u32(t8[0], t18[0], x4[0])]);
		}
		let t25 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	let t26: R<1> = R([vshlq_u32(x4[0], vnegq_s32(vdupq_n_s32((15u32 & 31) as i32)))]);
	res = R([veorq_u32(x4[0], t26[0])]);
	return res;
}

/// `fx_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i871c39e838db4d29(l: &Launch, lid0: u32, k: R<1>, arg1: *const u8, x1: *const u8, x2: R<2>, x3: u32, x4: u32, x5: u32, x6: R<2>) -> [[u8; 56]; 8] {
	let mut x7_0: *const u8 = core::ptr::null();
	let mut x7_8: *const u8 = core::ptr::null();
	let mut x7_32: u32 = 0;
	let mut x7_36: u32 = 0;
	let mut x7_40: u32 = 0;
	let mut x7_44: u32 = 0;
	let mut x7_48: u32 = 0;
	let mut x7_52: u32 = 0;
	let [mut x7_16, mut x7_24] = [Z2; 2];
	let mut live = k;
	let mut res: [[u8; 56]; 8] = [[0u8; 56]; 8];
	if !any(&live) { return res; }
	x7_0 = arg1;
	x7_8 = x1;
	x7_16 = x2;
	let t0 = addrs_w(x7_16, live);
	x7_24 = x6;
	let t1 = addrs_w(x7_24, live);
	x7_32 = x3;
	x7_36 = x4;
	x7_40 = (x1.wrapping_add(352usize) as *const u32).read_unaligned();
	x7_44 = (x1.wrapping_add(364usize) as *const u32).read_unaligned();
	x7_48 = (x1.wrapping_add(368usize) as *const u32).read_unaligned();
	x7_52 = x5;
	let mut t2 = [[0u8; 56]; 8];
	let t3 = core::mem::transmute::<R<2>, [u32; 16]>(x7_16);
	let t4 = core::mem::transmute::<R<2>, [u32; 16]>(x7_24);
	for j in 0..8 { (t2[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x7_0); (t2[j].as_mut_ptr().add(8) as *mut *const u8).write_unaligned(x7_8); (t2[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned(((t3[8 + j] as u64) << 32 | t3[j] as u64) as usize as *const u8); (t2[j].as_mut_ptr().add(24) as *mut *const u8).write_unaligned(((t4[8 + j] as u64) << 32 | t4[j] as u64) as usize as *const u8); (t2[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x7_32); (t2[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(x7_36); (t2[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(x7_40); (t2[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(x7_44); (t2[j].as_mut_ptr().add(48) as *mut u32).write_unaligned(x7_48); (t2[j].as_mut_ptr().add(52) as *mut u32).write_unaligned(x7_52); }
	for j in 0..8 { { res[j] = (((t2.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56)) as *const [u8; 56]).read_unaligned(); } }
	return res;
}

/// `wave_seed_open_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i872e6529bf9ad6fc(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: *const u8 = core::ptr::null();
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: *const u8 = core::ptr::null();
	let mut x19: *const u8 = core::ptr::null();
	let mut x20: *const u8 = core::ptr::null();
	let mut x21: *const u8 = core::ptr::null();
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
		x11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		if (((arg2.wrapping_add(4usize) as *const u32).read_unaligned()) != (0u32)) {
			(x11.wrapping_add(320usize) as *mut u32).write_unaligned(0u32);
			(x11.wrapping_add(324usize) as *mut u32).write_unaligned(0u32);
			(x11.wrapping_add(328usize) as *mut u64).write_unaligned(0u64);
			(x11.wrapping_add(336usize) as *mut u64).write_unaligned(0u64);
			(x11.wrapping_add(344usize) as *mut u64).write_unaligned(0u64);
			(x11.wrapping_add(376usize) as *mut u64).write_unaligned(0u64);
			let t11: u32;
			if (((arg2.wrapping_add(12usize) as *const u32).read_unaligned()) != (0u32)) {
				t11 = 1u32;
			} else {
				t11 = 0u32;
			}
			(x11.wrapping_add(352usize) as *mut u32).write_unaligned(t11);
			(x11.wrapping_add(356usize) as *mut u32).write_unaligned(0u32);
			(x11.wrapping_add(360usize) as *mut u32).write_unaligned(0u32);
			let t12: u32;
			if (((arg2.wrapping_add(8usize) as *const u32).read_unaligned()) == (1u32)) {
				t12 = 0u32;
			} else {
				t12 = 1u32;
			}
			(x11.wrapping_add(364usize) as *mut u32).write_unaligned(t12);
			(x11.wrapping_add(368usize) as *mut u32).write_unaligned(0u32);
			(x11.wrapping_add(372usize) as *mut u32).write_unaligned(0u32);
			x12 = 0u32;
			loop {
				if !(x12 < 16u32) { break; }
				(x11.wrapping_add((384u32.wrapping_add(4u32.wrapping_mul(x12)) as u64) as usize) as *mut u32).write_unaligned(0u32);
				let t13 = x12;
				x12 = x12.wrapping_add(1u32);
			}
			x13 = 0u32;
			loop {
				if !(x13 < 8u32) { break; }
				(x11.wrapping_add((448u32.wrapping_add(4u32.wrapping_mul(x13)) as u64) as usize) as *mut u32).write_unaligned(0u32);
				let t14 = x13;
				x13 = x13.wrapping_add(1u32);
			}
		}
		x14 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x15 = (arg2.wrapping_add(8usize) as *const u32).read_unaligned();
		let t15 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t16 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x16 = i26ce0aa16b32fc2b(l, lid0, live, x14, t15, x11, t16, x15);
		x17 = i0062eac0917f9572(l, lid0, live, x14);
		let t17 = ia847df80af381a4b(l, lid0, live, arg5, 2u32, 384u32.wrapping_add(4u32.wrapping_mul(x17).wrapping_mul(x16)) as u64);
		if !(t17) {
			return;
		}
		let t18 = ia847df80af381a4b(l, lid0, live, arg5, 4u32, 384u64);
		if !(t18) {
			return;
		}
		let t19 = ia847df80af381a4b(l, lid0, live, arg5, 6u32, 384u64);
		if !(t19) {
			return;
		}
		let t20 = ia847df80af381a4b(l, lid0, live, arg5, 7u32, 328u64);
		if !(t20) {
			return;
		}
		x18 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x19 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x20 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x21 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		(x18.wrapping_add(320usize) as *mut u32).write_unaligned(x16);
		(x18.wrapping_add(324usize) as *mut u32).write_unaligned(x17);
		(x19.wrapping_add(320usize) as *mut u32).write_unaligned(0u32);
		(x19.wrapping_add(324usize) as *mut u32).write_unaligned(x17);
		(x20.wrapping_add(320usize) as *mut u32).write_unaligned(0u32);
		(x20.wrapping_add(324usize) as *mut u32).write_unaligned(0u32);
		(x21.wrapping_add(320usize) as *mut u32).write_unaligned(0u32);
	}
}

/// `delta_key_slot`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i87318ad3e22927be(l: &Launch, lid0: u32, k: R<1>, x0: i64, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = ((x0 as u64).wrapping_mul(11400714819323198485u64).wrapping_shr(32u64 as u32) as u32) & x1;
	return res;
}

/// `pl_fold`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8734cbd220066dec(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: u32) {
	let mut x11: u32 = 0;
	let mut x16: u32 = 0;
	let mut x22: u32 = 0;
	let mut x25: u32 = 0;
	let mut x31: u32 = 0;
	let mut x38: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x12, mut x15, mut x21, mut x26, mut x27, mut x28, mut x29, mut x30, mut x37] = [Z1; 15];
	let [mut x13, mut x14, mut x17, mut x18, mut x19, mut x20, mut x23, mut x24, mut x32, mut x33, mut x34, mut x35, mut x36, mut x39, mut x40] = [Z2; 15];
	let mut live = k;
	if !any(&live) { return; }
	x5 = R([vmlaq_u32(vdupq_n_u32(x4.wrapping_mul(1704u32).wrapping_add(336u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(1704u32))]);
	let t0: R<1>;
	if (4u32) == 4u32 && ((x4.wrapping_mul(4u32).wrapping_add((x1.wrapping_add(520usize) as *const u32).read_unaligned())) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
		let t1 = (x1 as *const u8).add((x4.wrapping_mul(4u32).wrapping_add((x1.wrapping_add(520usize) as *const u32).read_unaligned()) as usize) * 1);
		t0 = R(core::array::from_fn(|r| vld1q_u32((t1 as *const u32).add(8 * r))));
	} else {
		let mut t2 = Z1;
		if ((x4.wrapping_mul(4u32).wrapping_add((x1.wrapping_add(520usize) as *const u32).read_unaligned())) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
			let t3 = (x1 as *const u8).add((x4.wrapping_mul(4u32).wrapping_add((x1.wrapping_add(520usize) as *const u32).read_unaligned()) as usize) * 1);
			let t4 = (4u32 as usize) * 1;
			t2 = ldj_u32(|j| t3.add(j * t4) as *const u8);
		} else {
			let t5: R<1> = R([vmlaq_u32(vdupq_n_u32(x4.wrapping_mul(4u32).wrapping_add((x1.wrapping_add(520usize) as *const u32).read_unaligned())), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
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
	let t24 = splat(5u32);
	let t25: R<1> = R([vceqq_u32(x8[0], t24[0])]);
	let t26: R<1> = R([vorrq_u32(t23[0], t25[0])]);
	let t27 = splat(6u32);
	let t28: R<1> = R([vceqq_u32(x8[0], t27[0])]);
	let t29: R<1> = R([vorrq_u32(t26[0], t28[0])]);
	let t30: R<1> = R([vmulq_u32(t20[0], x9[0])]);
	let t31 = splat(2560u32);
	let t32: R<1> = R([vaddq_u32(t31[0], t30[0])]);
	let t33 = splat(12u32);
	let t34: R<1> = R([vaddq_u32(t32[0], t33[0])]);
	let t35 = ix_on(live, t34);
	let t36 = ld_u32(x1 as *const u8, t35, 1);
	let t37: R<1> = R([vcneq_u32(t36[0], t9[0])]);
	let t38: R<1> = R([vorrq_u32(t29[0], t37[0])]);
	let t39: R<1> = R([vandq_u32(live[0], t38[0])]);
	{
		live = R([vbicq_u32(live[0], t39[0])]);
	}
	if any(&live) {
		let t40 = iota(x4);
		let t41 = i195ec7baa50cfc0b(l, lid0, live, x0, x1, x2, x3, t40, x6);
		let t42 = iota(0u32);
		let t43 = ix_on(live, t42);
		let t44 = ld_u32((t41.as_ptr() as *const u8).wrapping_add(64u64 as usize) as *const u8, t43, 128);
		let t45: R<1> = R([vceqq_u32(t44[0], t9[0])]);
		let t46: R<1> = R([vandq_u32(live[0], t45[0])]);
		{
			live = R([vbicq_u32(live[0], t46[0])]);
		}
		if any(&live) {
			let t47 = i7891e1f8175390e0(l, lid0, live, x3, x5, 0u32);
			x12 = ne64(t47, splat64(0u64));
			x13 = i7891e1f8175390e0(l, lid0, live, x3, x5, 1u32);
			x14 = splat64(0u64);
			let t48 = splat(48u32);
			x15 = R([vaddq_u32(x6[0], t48[0])]);
			x16 = 0u32;
			let mut t49 = live;
			loop {
				let t50 = splat(x16);
				let t51: R<1> = R([vcltq_u32(t50[0], x10[0])]);
				let t52 = splat(if x16 < 64u32 { u32::MAX } else { 0 });
				let t53: R<1> = R([vandq_u32(t51[0], t52[0])]);
				t49 = R([vandq_u32(t49[0], t53[0])]);
				if !any(&t49) { break; }
				let t54: R<2>;
				let t55 = bits(&t49);
				if t55.count_ones() <= 2 {
					let t56 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
					let mut t57 = [0u32; 16];
					let mut t58 = t55;
					while t58 != 0 {
						let j = t58.trailing_zeros() as usize;
						t58 &= t58 - 1;
						let t59 = i5d2c3ac378cf3c07(l, lid0, splat(u32::MAX), x3, t56[j], x16);
						let t60: u64 = t59;
						t57[j] = t60 as u32;
						t57[8 + j] = (t60 >> 32) as u32;
					}
					t54 = core::mem::transmute::<[u32; 16], R<2>>(t57);
				} else {
					t54 = i7891e1f8175390e0(l, lid0, t49, x3, x5, x16);
				}
				x17 = t54;
				let t61 = splat(680u32);
				let t62: R<1> = R([vaddq_u32(x5[0], t61[0])]);
				let t63 = splat(4u32.wrapping_mul(x16));
				let t64: R<1> = R([vaddq_u32(t62[0], t63[0])]);
				let t65 = ix_on(t49, t64);
				let t66 = ld_u32(x3 as *const u8, t65, 1);
				x18 = cat_w(lo(t66), Z1);
				let t67 = lt64(splat64(0u64), x17);
				let t68: R<1> = R([vandq_u32(t49[0], t67[0])]);
				if any(&t68) {
					let t69 = x17 + x18;
					let t70: R<2>;
					let t71 = bits(&t68);
					if t71.count_ones() <= 2 {
						let t72 = core::mem::transmute::<R<2>, [u32; 16]>(x14);
						let t73 = core::mem::transmute::<R<2>, [u32; 16]>(t69);
						let mut t74 = [0u32; 16];
						let mut t75 = t71;
						while t75 != 0 {
							let j = t75.trailing_zeros() as usize;
							t75 &= t75 - 1;
							let t76 = ic48619a771d6bc6f(l, lid0, splat(u32::MAX), (t72[8 + j] as u64) << 32 | t72[j] as u64, (t73[8 + j] as u64) << 32 | t73[j] as u64);
							let t77: u64 = t76;
							t74[j] = t77 as u32;
							t74[8 + j] = (t77 >> 32) as u32;
						}
						t70 = core::mem::transmute::<[u32; 16], R<2>>(t74);
					} else {
						t70 = ifb0ed58d024ed8fa(l, lid0, t68, x14, t69);
					}
					x14 = R(core::array::from_fn(|r| vbslq_u32(t68[0], t70[r], x14[r])));
					let t78: R<1> = R([vaddq_u32(x15[0], t11[0])]);
					let t79 = ix_on(t68, t78);
					let t80 = ld_u32(x1 as *const u8, t79, 1);
					x19 = sx64(t80);
					let t81: R<1> = R([vaddq_u32(x15[0], t14[0])]);
					let t82 = ix_on(t68, t81);
					let t83 = ld_u32(x1 as *const u8, t82, 1);
					x20 = sx64(t83);
					let t84 = splat(4294967295u32);
					x21 = t84;
					x22 = 0u32;
					let mut t85 = t68;
					loop {
						let t86 = ix_on(t85, t42);
						let t87 = ld_u32((t41.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t86, 128);
						let t88 = splat(x22);
						let t89: R<1> = R([vcltq_u32(t88[0], t87[0])]);
						let t90: R<1> = R([vceqq_u32(x21[0], t84[0])]);
						let t91: R<1> = R([vandq_u32(t89[0], t90[0])]);
						t85 = R([vandq_u32(t85[0], t91[0])]);
						if !any(&t85) { break; }
						let t92 = splat64(x1 as usize as u64);
						let t93 = splat(x22);
						let t94 = ie2370b7c81bef6e8(l, lid0, t85, x0, t92, (t41.as_ptr() as *const u8).wrapping_add(72u64 as usize), 0u32, t93);
						let t95 = splat64(x1 as usize as u64);
						let t96 = (t41.as_ptr() as *const u8).wrapping_add(72u64 as usize);
						iac3cce3a38bdc323(l, lid0, t85, x0, t95, t96, 0u32, t94, &mut x23, &mut x24);
						let t97 = eq64(x23, x19);
						let t98 = eq64(x24, x20);
						let t99: R<1> = R([vandq_u32(t97[0], t98[0])]);
						let t100: R<1> = R([vandq_u32(t85[0], t99[0])]);
						{
							let t101 = splat(x22);
							x21 = R([vbslq_u32(t100[0], t101[0], x21[0])]);
						}
						let t102: R<1> = R([vandq_u32(t85[0], live[0])]);
						let t103 = x22;
						x22 = x22.wrapping_add(1u32);
					}
					let t104: R<1> = R([vcneq_u32(x21[0], t84[0])]);
					let t105: R<1> = R([vandq_u32(t68[0], t104[0])]);
					if any(&t105) {
						let t106: R<2>;
						let t107 = bits(&t105);
						if t107.count_ones() <= 2 {
							let t108 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
							let mut t109 = [0u32; 16];
							let mut t110 = t107;
							while t110 != 0 {
								let j = t110.trailing_zeros() as usize;
								t110 &= t110 - 1;
								let t111 = i5d2c3ac378cf3c07(l, lid0, splat(u32::MAX), x3, t108[j], x16.wrapping_add(1u32));
								let t112: u64 = t111;
								t109[j] = t112 as u32;
								t109[8 + j] = (t112 >> 32) as u32;
							}
							t106 = core::mem::transmute::<[u32; 16], R<2>>(t109);
						} else {
							t106 = i7891e1f8175390e0(l, lid0, t105, x3, x5, x16.wrapping_add(1u32));
						}
						let t113: R<2>;
						let t114 = bits(&t105);
						if t114.count_ones() <= 2 {
							let t115 = core::mem::transmute::<R<2>, [u32; 16]>(t106);
							let mut t116 = [0u32; 16];
							let mut t117 = t114;
							while t117 != 0 {
								let j = t117.trailing_zeros() as usize;
								t117 &= t117 - 1;
								let t118 = i656208bb0ca58c3e(l, lid0, splat(u32::MAX), (t115[8 + j] as u64) << 32 | t115[j] as u64, 65536u64);
								let t119: u64 = t118;
								t116[j] = t119 as u32;
								t116[8 + j] = (t119 >> 32) as u32;
							}
							t113 = core::mem::transmute::<[u32; 16], R<2>>(t116);
						} else {
							let t120 = splat64(65536u64);
							t113 = i10d091c8a05d7d02(l, lid0, t105, t106, t120);
						}
						let (mut t121xl, mut t121xh, mut t121yl, mut t121yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
						vst1q_u32(t121xl.as_mut_ptr().add(0), t113[0]); vst1q_u32(t121xh.as_mut_ptr().add(0), t113[1]); vst1q_u32(t121yl.as_mut_ptr().add(0), x17[0]); vst1q_u32(t121yh.as_mut_ptr().add(0), x17[1]);
						for j in 0..8 { let q = (((t121xh[j] as u64) << 32 | t121xl[j] as u64) as u64).checked_div(((t121yh[j] as u64) << 32 | t121yl[j] as u64) as u64).unwrap_or(0) as u64; t121xl[j] = q as u32; t121xh[j] = (q >> 32) as u32; }
						let t122: R<1> = R([vld1q_u32(t121xl.as_ptr().add(0))]);
						let t123: R<1> = R([vld1q_u32(t121xh.as_ptr().add(0))]);
						let t124 = cat_w(t122, t123);
						let t125 = splat(936u32);
						let t126: R<1> = R([vaddq_u32(x5[0], t125[0])]);
						let t127 = splat(8u32);
						let t128: R<1> = R([vmulq_u32(t127[0], x21[0])]);
						let t129: R<1> = R([vaddq_u32(t126[0], t128[0])]);
						let t130 = words1(t129);
						stj_u64(t105, t124, |j| (x3 as *mut u8).add(t130[j] as usize * 1));
						let t131 = splat(28u32);
						let t132: R<1> = R([vaddq_u32(x15[0], t131[0])]);
						let t133 = ix_on(t105, t132);
						let t134 = ld_u32(x1 as *const u8, t133, 1);
						let t135: R<1> = R([vaddq_u32(x15[0], t33[0])]);
						let t136 = ix_on(t105, t135);
						let t137 = ld_u32(x1 as *const u8, t136, 1);
						let t138 = splat(234881024u32);
						let t139: R<1> = R([vandq_u32(t137[0], t138[0])]);
						let t140: R<1> = R([vcneq_u32(t139[0], t9[0])]);
						let mut t141 = Z1;
						let t142: R<1> = R([vandq_u32(t105[0], t140[0])]);
						let t143: R<1> = R([vbicq_u32(t105[0], t140[0])]);
						{
							let t144 = splat(2147483648u32);
							t141 = R([vbslq_u32(t142[0], t144[0], t141[0])]);
						}
						{
							t141 = R([vbslq_u32(t143[0], t9[0], t141[0])]);
						}
						let t145: R<1> = R([vorrq_u32(t134[0], t141[0])]);
						let t146 = splat(1448u32);
						let t147: R<1> = R([vaddq_u32(x5[0], t146[0])]);
						let t148 = splat(4u32);
						let t149: R<1> = R([vmulq_u32(t148[0], x21[0])]);
						let t150: R<1> = R([vaddq_u32(t147[0], t149[0])]);
						let t151 = words1(t150);
						stj_u32(t105, t145, |j| (x3 as *mut u8).add(t151[j] as usize * 1));
					}
				}
				let t152 = splat(8u32);
				let t153: R<1> = R([vaddq_u32(x15[0], t152[0])]);
				let t154 = ix_on(t49, t153);
				let t155 = ld_u32(x1 as *const u8, t154, 1);
				let t156 = splat(4u32);
				let t157: R<1> = R([vmulq_u32(t156[0], t155[0])]);
				let t158: R<1> = R([vaddq_u32(t152[0], t157[0])]);
				let t159: R<1> = R([vmulq_u32(t156[0], t158[0])]);
				x15 = R([vaddq_u32(x15[0], t159[0])]);
				let t160: R<1> = R([vandq_u32(t49[0], live[0])]);
				let t161 = x16;
				x16 = x16.wrapping_add(1u32);
			}
			x25 = 0u32;
			let mut t162 = live;
			loop {
				let t163 = splat(1u32);
				let t164: R<1> = R([vaddq_u32(x10[0], t163[0])]);
				let t165 = splat(x25);
				let t166: R<1> = R([vcltq_u32(t165[0], t164[0])]);
				let t167 = splat(if x25 < 64u32 { u32::MAX } else { 0 });
				let t168: R<1> = R([vandq_u32(t166[0], t167[0])]);
				t162 = R([vandq_u32(t162[0], t168[0])]);
				if !any(&t162) { break; }
				let t169 = splat(424u32);
				let t170: R<1> = R([vaddq_u32(x5[0], t169[0])]);
				let t171 = splat(4u32.wrapping_mul(x25));
				let t172: R<1> = R([vaddq_u32(t170[0], t171[0])]);
				let t173 = words1(t172);
				stj_u32(t162, t9, |j| (x3 as *mut u8).add(t173[j] as usize * 1));
				let t174 = splat(680u32);
				let t175: R<1> = R([vaddq_u32(x5[0], t174[0])]);
				let t176 = splat(4u32.wrapping_mul(x25));
				let t177: R<1> = R([vaddq_u32(t175[0], t176[0])]);
				let t178 = words1(t177);
				stj_u32(t162, t9, |j| (x3 as *mut u8).add(t178[j] as usize * 1));
				let t179: R<1> = R([vandq_u32(t162[0], live[0])]);
				let t180 = x25;
				x25 = x25.wrapping_add(1u32);
			}
			let t181: R<1> = R([vandq_u32(live[0], x12[0])]);
			{
				let t182: R<1> = R([x13[0]]);
				let t183 = splat(420u32);
				let t184: R<1> = R([vaddq_u32(x5[0], t183[0])]);
				let t185 = words1(t184);
				stj_u32(t181, t182, |j| (x3 as *mut u8).add(t185[j] as usize * 1));
				let t186 = splat(408u32);
				let t187: R<1> = R([vaddq_u32(x5[0], t186[0])]);
				let t188 = words1(t187);
				stj_u64(t181, x14, |j| (x3 as *mut u8).add(t188[j] as usize * 1));
			}
			let t189: R<1> = R([vaddq_u32(x5[0], t11[0])]);
			let t190 = ix_on(live, t189);
			x26 = ld_u32(x3 as *const u8, t190, 1);
			x27 = t9;
			let t191: R<1> = R([vceqq_u32(x26[0], t9[0])]);
			let t192: R<1> = R([vandq_u32(live[0], t191[0])]);
			if any(&t192) {
				x28 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				let t193 = splat(4294967295u32);
				let t194: R<1> = R([vcneq_u32(x7[0], t193[0])]);
				let t195: R<1> = R([vandq_u32(t192[0], t194[0])]);
				if any(&t195) {
					let t196 = t41.as_ptr() as *const u8;
					let t197 = i669916374f142267(l, lid0, t195, x0, t196, 0u32, x7, &mut x29, &mut x30);
					let t198: R<1> = R([vcneq_u32(t197[0], t193[0])]);
					let t199: R<1> = R([vcneq_u32(x30[0], t193[0])]);
					let t200: R<1> = R([vandq_u32(t198[0], t199[0])]);
					let t201: R<1> = R([vcneq_u32(x30[0], x29[0])]);
					let t202: R<1> = R([vandq_u32(t200[0], t201[0])]);
					x28 = R([vbslq_u32(t195[0], t202[0], x28[0])]);
				}
				x31 = 0u32;
				let mut t203 = t192;
				loop {
					let t204 = ix_on(t203, t42);
					let t205 = ld_u32((t41.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t204, 128);
					let t206 = splat(x31);
					let t207: R<1> = R([vcltq_u32(t206[0], t205[0])]);
					let t208: R<1> = R([vmvnq_u32(x28[0])]);
					let t209: R<1> = R([vandq_u32(t207[0], t208[0])]);
					t203 = R([vandq_u32(t203[0], t209[0])]);
					if !any(&t203) { break; }
					let t210 = splat(x31);
					let t211: R<1> = R([vcneq_u32(t210[0], x7[0])]);
					let t212: R<1> = R([vandq_u32(t203[0], t211[0])]);
					let mut t213: R<1> = t211;
					if any(&t212) {
						let t214 = splat(x31);
						let t215 = ia25ace247d6cfb46(l, lid0, t212, x0, t41.as_ptr() as *const u8, 0u32, t214);
						t213 = R([vbslq_u32(t212[0], t215[0], t213[0])]);
					}
					let t216: R<1> = R([vandq_u32(t203[0], t213[0])]);
					let mut t217: R<1> = t213;
					if any(&t216) {
						let t218 = ie54d01bc245c1393(l, lid0, t216, x0, t41.as_ptr() as *const u8, 0u32, x31);
						let t219 = lt64(splat64(0u64), t218);
						t217 = R([vbslq_u32(t216[0], t219[0], t217[0])]);
					}
					x28 = R([vbslq_u32(t203[0], t217[0], x28[0])]);
					let t220: R<1> = R([vandq_u32(t203[0], live[0])]);
					let t221 = x31;
					x31 = x31.wrapping_add(1u32);
				}
				let t222: R<1> = R([vandq_u32(t192[0], x28[0])]);
				{
					let t223 = splat(1u32);
					x27 = R([vbslq_u32(t222[0], t223[0], x27[0])]);
				}
			}
			let t224: R<1> = R([vbicq_u32(live[0], t191[0])]);
			if any(&t224) {
				let t225 = splat(4u32);
				let t226: R<1> = R([vcneq_u32(x26[0], t225[0])]);
				let t227: R<1> = R([vandq_u32(t224[0], t226[0])]);
				if any(&t227) {
					let t228 = splat(408u32);
					let t229: R<1> = R([vaddq_u32(x5[0], t228[0])]);
					let t230 = ix_on(t227, t229);
					x32 = ld_u64(x3 as *const u8, t230, 1);
					let t231: R<1> = R([vaddq_u32(x5[0], t9[0])]);
					let t232 = ix_on(t227, t231);
					x33 = ld_u64(x3 as *const u8, t232, 1);
					let t233 = splat(420u32);
					let t234: R<1> = R([vaddq_u32(x5[0], t233[0])]);
					let t235 = ix_on(t227, t234);
					let t236 = ld_u32(x3 as *const u8, t235, 1);
					x34 = cat_w(lo(t236), Z1);
					let t237 = lt64(splat64(1u64), x34);
					let mut t238 = Z2;
					let t239: R<1> = R([vandq_u32(t227[0], t237[0])]);
					let t240: R<1> = R([vbicq_u32(t227[0], t237[0])]);
					{
						t238 = R(core::array::from_fn(|r| vbslq_u32(t239[0], x34[r], t238[r])));
					}
					{
						let t241 = splat64(1u64);
						t238 = R(core::array::from_fn(|r| vbslq_u32(t240[0], t241[r], t238[r])));
					}
					let t242: R<2>;
					let t243 = bits(&t227);
					if t243.count_ones() <= 2 {
						let t244 = core::mem::transmute::<R<2>, [u32; 16]>(x33);
						let t245 = core::mem::transmute::<R<2>, [u32; 16]>(t238);
						let mut t246 = [0u32; 16];
						let mut t247 = t243;
						while t247 != 0 {
							let j = t247.trailing_zeros() as usize;
							t247 &= t247 - 1;
							let t248 = i656208bb0ca58c3e(l, lid0, splat(u32::MAX), (t244[8 + j] as u64) << 32 | t244[j] as u64, (t245[8 + j] as u64) << 32 | t245[j] as u64);
							let t249: u64 = t248;
							t246[j] = t249 as u32;
							t246[8 + j] = (t249 >> 32) as u32;
						}
						t242 = core::mem::transmute::<[u32; 16], R<2>>(t246);
					} else {
						t242 = i10d091c8a05d7d02(l, lid0, t227, x33, t238);
					}
					x35 = t242;
					let t250 = lt64(splat64(1u64), x32);
					let mut t251 = Z2;
					let t252: R<1> = R([vandq_u32(t227[0], t250[0])]);
					let t253: R<1> = R([vbicq_u32(t227[0], t250[0])]);
					{
						t251 = R(core::array::from_fn(|r| vbslq_u32(t252[0], x32[r], t251[r])));
					}
					{
						let t254 = splat64(1u64);
						t251 = R(core::array::from_fn(|r| vbslq_u32(t253[0], t254[r], t251[r])));
					}
					x36 = t251;
					x37 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					x38 = 0u32;
					let mut t255 = t227;
					loop {
						let t256 = ix_on(t255, t42);
						let t257 = ld_u32((t41.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t256, 128);
						let t258 = splat(x38);
						let t259: R<1> = R([vcltq_u32(t258[0], t257[0])]);
						t255 = R([vandq_u32(t255[0], t259[0])]);
						if !any(&t255) { break; }
						let mut t260 = Z1;
						let t261 = splat(x38);
						let t262 = ia25ace247d6cfb46(l, lid0, t255, x0, t41.as_ptr() as *const u8, 0u32, t261);
						let t263: R<1> = R([vmvnq_u32(t262[0])]);
						let t264: R<1> = R([vandq_u32(t255[0], t263[0])]);
						if any(&t264) {
							t260 = R([vorrq_u32(t260[0], t264[0])]);
						}
						let t265: R<1> = R([vbicq_u32(vandq_u32(t255[0], live[0]), t260[0])]);
						if any(&t265) {
							let t266 = splat(152u32);
							let t267: R<1> = R([vaddq_u32(x5[0], t266[0])]);
							let t268 = splat(4u32.wrapping_mul(x38));
							let t269: R<1> = R([vaddq_u32(t267[0], t268[0])]);
							let t270 = ix_on(t265, t269);
							let t271 = ld_u32(x3 as *const u8, t270, 1);
							x39 = cat_w(lo(t271), Z1);
							x40 = ie54d01bc245c1393(l, lid0, t265, x0, t41.as_ptr() as *const u8, 0u32, x38);
							let t272 = lt64(splat64(0u64), x39);
							let t273 = lt64(x39, x40);
							let t274: R<1> = R([vandq_u32(t272[0], t273[0])]);
							let t275: R<1> = R([vandq_u32(t265[0], t274[0])]);
							{
								let t276: R<2>;
								let t277 = bits(&t275);
								if t277.count_ones() <= 2 {
									let t278 = core::mem::transmute::<R<2>, [u32; 16]>(x36);
									let t279 = core::mem::transmute::<R<2>, [u32; 16]>(x40);
									let mut t280 = [0u32; 16];
									let mut t281 = t277;
									while t281 != 0 {
										let j = t281.trailing_zeros() as usize;
										t281 &= t281 - 1;
										let t282 = i656208bb0ca58c3e(l, lid0, splat(u32::MAX), (t278[8 + j] as u64) << 32 | t278[j] as u64, (t279[8 + j] as u64) << 32 | t279[j] as u64);
										let t283: u64 = t282;
										t280[j] = t283 as u32;
										t280[8 + j] = (t283 >> 32) as u32;
									}
									t276 = core::mem::transmute::<[u32; 16], R<2>>(t280);
								} else {
									t276 = i10d091c8a05d7d02(l, lid0, t275, x36, x40);
								}
								let (mut t284xl, mut t284xh, mut t284yl, mut t284yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
								vst1q_u32(t284xl.as_mut_ptr().add(0), t276[0]); vst1q_u32(t284xh.as_mut_ptr().add(0), t276[1]); vst1q_u32(t284yl.as_mut_ptr().add(0), x39[0]); vst1q_u32(t284yh.as_mut_ptr().add(0), x39[1]);
								for j in 0..8 { let q = (((t284xh[j] as u64) << 32 | t284xl[j] as u64) as u64).checked_div(((t284yh[j] as u64) << 32 | t284yl[j] as u64) as u64).unwrap_or(0) as u64; t284xl[j] = q as u32; t284xh[j] = (q >> 32) as u32; }
								let t285: R<1> = R([vld1q_u32(t284xl.as_ptr().add(0))]);
								let t286: R<1> = R([vld1q_u32(t284xh.as_ptr().add(0))]);
								let t287 = cat_w(t285, t286);
								x36 = R(core::array::from_fn(|r| vbslq_u32(t275[0], t287[r], x36[r])));
							}
							let t288 = eq64(x32, splat64(0u64));
							let t289 = splat(88u32);
							let t290: R<1> = R([vaddq_u32(x5[0], t289[0])]);
							let t291 = splat(x38);
							let t292: R<1> = R([vaddq_u32(t290[0], t291[0])]);
							let t293 = ix_on(t265, t292);
							let t294 = ld_u8(x3 as *const u8, t293, 1);
							let t295: R<1> = R([vcneq_u32(t294[0], t9[0])]);
							let t296: R<1> = R([vandq_u32(t288[0], t295[0])]);
							let t297 = lt64(splat64(1u64), x39);
							let mut t298 = Z2;
							let t299: R<1> = R([vandq_u32(t265[0], t297[0])]);
							let t300: R<1> = R([vbicq_u32(t265[0], t297[0])]);
							{
								t298 = R(core::array::from_fn(|r| vbslq_u32(t299[0], x39[r], t298[r])));
							}
							{
								let t301 = splat64(1u64);
								t298 = R(core::array::from_fn(|r| vbslq_u32(t300[0], t301[r], t298[r])));
							}
							let t302 = splat64(2u64) * t298;
							let t303 = ge64(x40, t302);
							let t304: R<1> = R([vandq_u32(t296[0], t303[0])]);
							let t305: R<1> = R([vandq_u32(t265[0], t304[0])]);
							{
								let t306 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
								x37 = R([vbslq_u32(t305[0], t306[0], x37[0])]);
							}
						}
						let t307: R<1> = R([vandq_u32(t255[0], live[0])]);
						let t308 = x38;
						x38 = x38.wrapping_add(1u32);
					}
					let t309: R<1> = R([vandq_u32(t227[0], x12[0])]);
					let mut t310: R<1> = x12;
					if any(&t309) {
						let t311 = lt64(x35, splat64(250u64));
						let t312 = ge64(x32, splat64(250u64));
						let t313: R<1> = R([vandq_u32(t311[0], t312[0])]);
						let t314: R<1> = R([vbicq_u32(t309[0], t313[0])]);
						let mut t315: R<1> = t313;
						if any(&t314) {
							let t316: R<2>;
							let t317 = bits(&t314);
							if t317.count_ones() <= 2 {
								let t318 = core::mem::transmute::<R<2>, [u32; 16]>(x35);
								let mut t319 = [0u32; 16];
								let mut t320 = t317;
								while t320 != 0 {
									let j = t320.trailing_zeros() as usize;
									t320 &= t320 - 1;
									let t321 = i656208bb0ca58c3e(l, lid0, splat(u32::MAX), 8u64, (t318[8 + j] as u64) << 32 | t318[j] as u64);
									let t322: u64 = t321;
									t319[j] = t322 as u32;
									t319[8 + j] = (t322 >> 32) as u32;
								}
								t316 = core::mem::transmute::<[u32; 16], R<2>>(t319);
							} else {
								let t323 = splat64(8u64);
								t316 = i10d091c8a05d7d02(l, lid0, t314, t323, x35);
							}
							let t324 = lt64(t316, x32);
							t315 = R([vbslq_u32(t314[0], t324[0], t315[0])]);
						}
						t310 = R([vbslq_u32(t309[0], t315[0], t310[0])]);
					}
					let t325: R<1> = R([vandq_u32(t227[0], t310[0])]);
					{
						let t326 = splat(2u32);
						x27 = R([vbslq_u32(t325[0], t326[0], x27[0])]);
					}
					let t327: R<1> = R([vbicq_u32(t227[0], t310[0])]);
					{
						let t328 = ge64(x36, splat64(250u64));
						let t329: R<1> = R([vorrq_u32(t328[0], x37[0])]);
						let t330: R<1> = R([vandq_u32(t327[0], t329[0])]);
						{
							let t331 = splat(1u32);
							x27 = R([vbslq_u32(t330[0], t331[0], x27[0])]);
						}
					}
				}
			}
			let t332: R<1> = R([vaddq_u32(x5[0], t7[0])]);
			let t333 = words1(t332);
			stj_u32(live, x27, |j| (x3 as *mut u8).add(t333[j] as usize * 1));
		}
	}
}

/// `row_is`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i87362c40f01ecb75(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>, x3: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let mut x5 = Z1;
	let mut live = k;
	let mut res = Z1;
	x4 = 0u32;
	x5 = i54ce8d1602b191d5(l, lid0, live, x0b, x0i);
	let mut t0 = live;
	loop {
		let t1 = splat(x4);
		let t2: R<1> = R([vcltq_u32(t1[0], x5[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3 = splat(x4);
		let t4 = ie6dfbb56dc12d7be(l, lid0, t0, x1b, x1i, x2, t3);
		let t5 = splat(x4);
		let t6 = ie9973d9df5f86198(l, lid0, t0, x0b, x0i, x3, t5);
		let t7 = ne64(t4, t6);
		let t8: R<1> = R([vandq_u32(t0[0], t7[0])]);
		{
			let t9 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t8[0], t9[0], res[0])]);
			live = R([vbicq_u32(live[0], t8[0])]);
		}
		let t10: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t11 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t12 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t12[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `sk_log2_q30`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i873b1ba40a39209f(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: R<1>) -> R<2> {
	let mut x4: u32 = 0;
	let [mut x1, mut x2, mut x3] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	let t0: R<1> = R([x0i[0]]);
	let t1 = splat64(x0b as usize as u64) + cat_w(t0, Z1);
	let t2 = cat_w(lo(t1), hi(t1));
	let t3 = i61797481f6227663(l, lid0, live, t2);
	let t4: R<1> = R([t3[0]]);
	x1 = splat64(63u64) - cat_w(t4, Z1);
	let t5: R<1> = R([x0i[0]]);
	let t6 = splat64(x0b as usize as u64) + cat_w(t5, Z1);
	let t7 = cat_w(lo(t6), hi(t6));
	let t8 = shl64(t7, 30u64 as u32);
	let t9: R<1> = R([x1[0]]);
	x2 = shrv64(t8, t9);
	x3 = splat64(0u64);
	x4 = 0u32;
	loop {
		if !(x4 < 30u32) { break; }
		let t10 = x2 * x2;
		x2 = shr64(t10, 30u64 as u32);
		x3 = shl64(x3, 1u64 as u32);
		let t11 = ge64(x2, splat64(1u64.wrapping_shl(31u64 as u32)));
		let t12: R<1> = R([vandq_u32(live[0], t11[0])]);
		{
			let t13 = shr64(x2, 1u64 as u32);
			x2 = R(core::array::from_fn(|r| vbslq_u32(t12[0], t13[r], x2[r])));
			let t14 = x3 | splat64(1u64);
			x3 = R(core::array::from_fn(|r| vbslq_u32(t12[0], t14[r], x3[r])));
		}
		let t15 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t16 = shl64(x1, 30u64 as u32);
	res = t16 | x3;
	return res;
}

/// `merge_places_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i87929c38e73e6f4c(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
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
		let t5 = i31094903b6b44f74(l, lid0, live, t2.as_ptr());
		let t6 = i7e18a80d14e51ea7(l, lid0, live, t0.as_ptr());
		let t7 = i7e18a80d14e51ea7(l, lid0, live, t0.as_ptr());
		let t8 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
		let t9: u32 = (t6.as_ptr() as *const u32).read_unaligned().wrapping_add((t7.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned()).wrapping_mul(t8);
		let t10 = i3587e9efd9ca59e9(l, lid0, live, t5, t9);
		let t11 = i7e18a80d14e51ea7(l, lid0, live, t0.as_ptr());
		let t12 = i224b40db9777a11f(l, lid0, live, t0.as_ptr(), x8);
		let t13: u32 = (t11.as_ptr() as *const u32).read_unaligned().wrapping_mul((t12.as_ptr().wrapping_add(228usize) as *const u32).read_unaligned().wrapping_add(1u32));
		let t14 = i3587e9efd9ca59e9(l, lid0, live, t10, t13);
		let t15 = ic2fb3db72f4cba9e(l, lid0, live, (t0.as_ptr().wrapping_add(16usize) as *const *const u8).read_unaligned());
		let t16 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
		t4 = i3587e9efd9ca59e9(l, lid0, live, t14, t15.wrapping_mul(t16));
	}
	res = t4;
	return res;
}

/// `drop_parts_drop_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i87962c87e222d5c7(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x18 = [0u8; 5200];
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x15_0: u64 = 0;
	let mut x15_8: i64 = 0;
	let [mut x21, mut x24, mut x27, mut x28_0, mut x28_4] = [Z1; 5];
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
	x15_0 = (arg2 as *const u64).read_unaligned();
	x15_8 = (arg2.wrapping_add(8) as *const i64).read_unaligned();
	x16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x19 = i1a47a14b5a70c5b7(l, lid0, arg0, x15_0 as u32, x18.as_mut_ptr() as *const u8);
	x20 = i2f8ba3661375c634(l, lid0, x16);
	let t15 = Z1;
	x21 = t15;
	x22 = x9;
	loop {
		let t16 = iota(x22);
		let t17 = splat(x20);
		let t18: R<1> = R([vcltq_u32(t16[0], t17[0])]);
		if !all(&t18) { break; }
		let t19 = id58c46b49e6c4cec(l, lid0, splat(u32::MAX), x16, x22);
		let t20 = i9c961fb505c8f61e(l, lid0, splat(u32::MAX), x18.as_mut_ptr() as *const u8, x19, t19, 0u64 as u64 as usize as *const u8, t15, 0i32);
		x21 = R([vaddq_u32(x21[0], t20[0])]);
		x22 = x22.wrapping_add(x10);
	}
	let mut t21 = live;
	loop {
		let t22 = iota(x22);
		let t23 = splat(x20);
		let t24: R<1> = R([vcltq_u32(t22[0], t23[0])]);
		t21 = R([vandq_u32(t21[0], t24[0])]);
		if !any(&t21) { break; }
		let t25: R<2>;
		let t26 = bits(&t21);
		if t26.count_ones() <= 2 {
			let mut t27 = [0u32; 16];
			let mut t28 = t26;
			while t28 != 0 {
				let j = t28.trailing_zeros() as usize;
				t28 &= t28 - 1;
				let t29 = ic7474d6b40a5db1b(l, lid0, x16, x22.wrapping_add(j as u32));
				let t30: u64 = t29 as u64;
				t27[j] = t30 as u32;
				t27[8 + j] = (t30 >> 32) as u32;
			}
			t25 = core::mem::transmute::<[u32; 16], R<2>>(t27);
		} else {
			t25 = id58c46b49e6c4cec(l, lid0, t21, x16, x22);
		}
		let t31 = i9c961fb505c8f61e(l, lid0, t21, x18.as_mut_ptr() as *const u8, x19, t25, 0u64 as u64 as usize as *const u8, t15, 0i32);
		let t32: R<1> = R([vaddq_u32(x21[0], t31[0])]);
		x21 = R([vbslq_u32(t21[0], t32[0], x21[0])]);
		let t33: R<1> = R([vandq_u32(t21[0], live[0])]);
		x22 = x22.wrapping_add(x10);
	}
	let t34 = i6223205258cc3a4b(l, lid0, splat(u32::MAX), x21, x9, x10, arg8);
	x21 = splat(t34);
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t35 = iota(x9);
		let t36: R<1> = R([vceqq_u32(t35[0], t15[0])]);
		let t37: R<1> = R([vandq_u32(live[0], t36[0])]);
		{
			let t38 = splat64(x17 as usize as u64);
			let t39 = i5e3ec8b09dba24e5(l, lid0, t37, t38, x21);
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
	if ((x23) == (4294967295u32)) {
		return;
	}
	x25 = 0u32;
	loop {
		if !(x25 < x20) { break; }
		x26 = x9.wrapping_add(x25);
		let t41 = iota(x26);
		let t42 = splat(x20);
		let t43: R<1> = R([vcltq_u32(t41[0], t42[0])]);
		let mut t44 = Z1;
		let t45: R<1> = R([vmvnq_u32(t43[0])]);
		if any(&t43) {
			let t46: R<2>;
			let t47 = bits(&t43);
			if t47.count_ones() <= 2 {
				let mut t48 = [0u32; 16];
				let mut t49 = t47;
				while t49 != 0 {
					let j = t49.trailing_zeros() as usize;
					t49 &= t49 - 1;
					let t50 = ic7474d6b40a5db1b(l, lid0, x16, x26.wrapping_add(j as u32));
					let t51: u64 = t50 as u64;
					t48[j] = t51 as u32;
					t48[8 + j] = (t51 >> 32) as u32;
				}
				t46 = core::mem::transmute::<[u32; 16], R<2>>(t48);
			} else {
				t46 = id58c46b49e6c4cec(l, lid0, t43, x16, x26);
			}
			let t52 = i9c961fb505c8f61e(l, lid0, t43, x18.as_mut_ptr() as *const u8, x19, t46, 0u64 as u64 as usize as *const u8, t15, 0i32);
			t44 = R([vbslq_u32(t43[0], t52[0], t44[0])]);
		}
		{
			t44 = R([vbslq_u32(t45[0], t15[0], t44[0])]);
		}
		x27 = t44;
		let t53 = ib959f363e7329cc2(l, lid0, splat(u32::MAX), x27, x9, x10, arg8);
		let t54 = iota(0u32);
		x28_0 = ld_u32((t53.as_ptr() as *const u8) as *const u8, t54, 8);
		x28_4 = ld_u32((t53.as_ptr() as *const u8).wrapping_add(4) as *const u8, t54, 8);
		let t55: R<1> = R([vcneq_u32(x27[0], t15[0])]);
		if any(&t55) {
			let t56: R<2>;
			let t57 = bits(&t55);
			if t57.count_ones() <= 2 {
				let mut t58 = [0u32; 16];
				let mut t59 = t57;
				while t59 != 0 {
					let j = t59.trailing_zeros() as usize;
					t59 &= t59 - 1;
					let t60 = ic7474d6b40a5db1b(l, lid0, x16, x26.wrapping_add(j as u32));
					let t61: u64 = t60 as u64;
					t58[j] = t61 as u32;
					t58[8 + j] = (t61 >> 32) as u32;
				}
				t56 = core::mem::transmute::<[u32; 16], R<2>>(t58);
			} else {
				t56 = id58c46b49e6c4cec(l, lid0, t55, x16, x26);
			}
			let t62 = splat(x23);
			let t63: R<1> = R([vaddq_u32(t62[0], x24[0])]);
			let t64: R<1> = R([vaddq_u32(t63[0], x28_0[0])]);
			let t65 = i9c961fb505c8f61e(l, lid0, t55, x18.as_mut_ptr() as *const u8, x19, t56, x17, t64, x15_8 as i32);
		}
		x24 = R([vaddq_u32(x24[0], x28_4[0])]);
		x25 = x25.wrapping_add(x10);
	}
}

/// `src_rank`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i87a72dc36b8ae511(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: u32) -> R<1> {
	let [mut x3, mut x4, mut x5, mut x6] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	let t0 = iota(x2);
	let t1 = splat(!63u32);
	x3 = R([vandq_u32(t0[0], t1[0])]);
	let t2 = splat(64u32);
	let t3: R<1> = R([vaddq_u32(x3[0], t2[0])]);
	let t4: R<1> = R([vcltq_u32(t3[0], x1[0])]);
	let mut t5 = Z1;
	let t6: R<1> = R([vandq_u32(live[0], t4[0])]);
	let t7: R<1> = R([vbicq_u32(live[0], t4[0])]);
	{
		let t8: R<1> = R([vaddq_u32(x3[0], t2[0])]);
		t5 = R([vbslq_u32(t6[0], t8[0], t5[0])]);
	}
	{
		t5 = R([vbslq_u32(t7[0], x1[0], t5[0])]);
	}
	x4 = t5;
	x5 = x3;
	x6 = x3;
	let mut t9 = live;
	loop {
		let t10: R<1> = R([vcltq_u32(x6[0], x4[0])]);
		t9 = R([vandq_u32(t9[0], t10[0])]);
		if !any(&t9) { break; }
		let t11: R<1> = R([vcneq_u32(x6[0], t0[0])]);
		let t12: R<1> = R([vandq_u32(t9[0], t11[0])]);
		let mut t13: R<1> = t11;
		if any(&t12) {
			let t14 = i004a643bb23d612e(l, lid0, t12, x0b, x0i, x6, t0);
			t13 = R([vbslq_u32(t12[0], t14[0], t13[0])]);
		}
		let mut t15 = Z1;
		let t16: R<1> = R([vandq_u32(t9[0], t13[0])]);
		let t17: R<1> = R([vbicq_u32(t9[0], t13[0])]);
		{
			let t18 = splat(1u32);
			t15 = R([vbslq_u32(t16[0], t18[0], t15[0])]);
		}
		{
			let t19 = Z1;
			t15 = R([vbslq_u32(t17[0], t19[0], t15[0])]);
		}
		let t20: R<1> = R([vaddq_u32(x5[0], t15[0])]);
		x5 = R([vbslq_u32(t9[0], t20[0], x5[0])]);
		let t21: R<1> = R([vandq_u32(t9[0], live[0])]);
		let t22 = splat(1u32);
		let t23: R<1> = R([vaddq_u32(x6[0], t22[0])]);
		let t24 = x6;
		x6 = t23;
	}
	res = x5;
	return res;
}

/// `wv_given`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i87c7cf4360a0e6d5(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: *const u8, x2: R<1>) -> R<1> {
	let mut x6: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x7, mut x8] = [Z1; 5];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 120);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 120);
	let t5 = i7c06c1558ed043dc(l, lid0, live, t4, x2);
	x3 = id5731f759ce68c43(l, lid0, live, t2, t5);
	let t6 = splat(4294967295u32);
	let t7: R<1> = R([vceqq_u32(x3[0], t6[0])]);
	let t8: R<1> = R([vbicq_u32(live[0], t7[0])]);
	let mut t9: R<1> = t7;
	if any(&t8) {
		let t10 = ix_on(t8, t0);
		let t11 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t10, 120);
		let t12 = ix_on(t8, t0);
		let t13 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t12, 120);
		let t14 = ix_on(t8, t0);
		let t15 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t14, 120);
		let t16: R<1>;
		let t17 = bits(&t8);
		if t17.count_ones() <= 2 {
			let t18 = core::mem::transmute::<R<2>, [u32; 16]>(t13);
			let t19 = core::mem::transmute::<R<1>, [u32; 8]>(t15);
			let mut t20 = [0u32; 8];
			let mut t21 = t17;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j], 1u32);
				t20[j] = t22;
			}
			t16 = core::mem::transmute::<[u32; 8], R<1>>(t20);
		} else {
			let t23 = splat(1u32);
			t16 = i5eb6b67aede8ef98(l, lid0, t8, t13, t15, t23);
		}
		let t24: R<1> = R([t16[0]]);
		let t25 = t11 + cat_w(t24, Z1);
		let t26 = lda_u32(t25, t8);
		let t27 = splat(8u32);
		let t28: R<1> = R([vmulq_u32(t27[0], t26[0])]);
		let t29 = Z1;
		let t30: R<1> = R([vaddq_u32(t28[0], t29[0])]);
		let t31 = splat(4u32);
		let t32: R<1> = R([vmulq_u32(t31[0], t30[0])]);
		let t33 = splat(480u32);
		let t34: R<1> = R([vaddq_u32(t33[0], t32[0])]);
		let t35 = ix_on(t8, t34);
		let t36 = ld_u32(x1 as *const u8, t35, 1);
		let t37: R<1> = R([vcneq_u32(t36[0], x3[0])]);
		t9 = R([vbslq_u32(t8[0], t37[0], t9[0])]);
	}
	let t38: R<1> = R([vbicq_u32(live[0], t9[0])]);
	let mut t39: R<1> = t9;
	if any(&t38) {
		let t40 = ix_on(t38, t0);
		let t41 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t40, 120);
		let t42 = ix_on(t38, t0);
		let t43 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t42, 120);
		let t44 = ix_on(t38, t0);
		let t45 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t44, 120);
		let t46: R<1>;
		let t47 = bits(&t38);
		if t47.count_ones() <= 2 {
			let t48 = core::mem::transmute::<R<2>, [u32; 16]>(t43);
			let t49 = core::mem::transmute::<R<1>, [u32; 8]>(t45);
			let mut t50 = [0u32; 8];
			let mut t51 = t47;
			while t51 != 0 {
				let j = t51.trailing_zeros() as usize;
				t51 &= t51 - 1;
				let t52 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t48[8 + j] as u64) << 32 | t48[j] as u64) as usize as *const u8, t49[j], 1u32);
				t50[j] = t52;
			}
			t46 = core::mem::transmute::<[u32; 8], R<1>>(t50);
		} else {
			let t53 = splat(1u32);
			t46 = i5eb6b67aede8ef98(l, lid0, t38, t43, t45, t53);
		}
		let t54: R<1> = R([t46[0]]);
		let t55 = t41 + cat_w(t54, Z1);
		let t56 = lda_u32(t55, t38);
		let t57: R<1>;
		let t58 = bits(&t38);
		if t58.count_ones() <= 2 {
			let t59 = core::mem::transmute::<R<1>, [u32; 8]>(t56);
			let mut t60 = [0u32; 8];
			let mut t61 = t58;
			while t61 != 0 {
				let j = t61.trailing_zeros() as usize;
				t61 &= t61 - 1;
				let t62: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
				let t63 = i4c9f68d4e8f2f1b4(l, lid0, splat(u32::MAX), t62, t59[j]);
				t60[j] = if t63 { u32::MAX } else { 0 };
			}
			t57 = core::mem::transmute::<[u32; 8], R<1>>(t60);
		} else {
			t57 = i60acfd07f4a47df5(l, lid0, t38, x0b.wrapping_add(40u64 as usize), x0i, t56);
		}
		let t64: R<1> = R([vmvnq_u32(t57[0])]);
		t39 = R([vbslq_u32(t38[0], t64[0], t39[0])]);
	}
	let t65: R<1> = R([vandq_u32(live[0], t39[0])]);
	{
		let t66 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t65[0], t66[0], res[0])]);
		live = R([vbicq_u32(live[0], t65[0])]);
	}
	if any(&live) {
		let t67 = ix_on(live, t0);
		let t68 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t67, 120);
		let t69: R<1>;
		let t70 = bits(&live);
		if t70.count_ones() <= 2 {
			let t71 = core::mem::transmute::<R<2>, [u32; 16]>(t68);
			let t72 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let mut t73 = [0u32; 8];
			let mut t74 = t70;
			while t74 != 0 {
				let j = t74.trailing_zeros() as usize;
				t74 &= t74 - 1;
				let t75 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t71[8 + j] as u64) << 32 | t71[j] as u64) as usize as *const u8, t72[j], 2u32);
				t73[j] = t75;
			}
			t69 = core::mem::transmute::<[u32; 8], R<1>>(t73);
		} else {
			t69 = i5fc9e3d704c246fd(l, lid0, live, t68, x3, 2u32);
		}
		x4 = t69;
		let t76 = ix_on(live, t0);
		let t77 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t76, 120);
		let t78 = ix_on(live, t0);
		let t79 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t78, 120);
		let t80 = ix_on(live, t0);
		let t81 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t80, 120);
		let t82: R<1>;
		let t83 = bits(&live);
		if t83.count_ones() <= 2 {
			let t84 = core::mem::transmute::<R<2>, [u32; 16]>(t79);
			let t85 = core::mem::transmute::<R<1>, [u32; 8]>(t81);
			let mut t86 = [0u32; 8];
			let mut t87 = t83;
			while t87 != 0 {
				let j = t87.trailing_zeros() as usize;
				t87 &= t87 - 1;
				let t88 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t84[8 + j] as u64) << 32 | t84[j] as u64) as usize as *const u8, t85[j], 4u32);
				t86[j] = t88;
			}
			t82 = core::mem::transmute::<[u32; 8], R<1>>(t86);
		} else {
			let t89 = splat(4u32);
			t82 = i5eb6b67aede8ef98(l, lid0, live, t79, t81, t89);
		}
		let t90: R<1> = R([t82[0]]);
		let t91 = t77 + cat_w(t90, Z1);
		x5 = lda_u32(t91, live);
		let t92: R<1> = R([vceqq_u32(x4[0], t6[0])]);
		let t93: R<1> = R([vandq_u32(live[0], t92[0])]);
		{
			let t94 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t93[0], t94[0], res[0])]);
			live = R([vbicq_u32(live[0], t93[0])]);
		}
		if any(&live) {
			x6 = 0u32;
			let mut t95 = live;
			loop {
				let t96 = ix_on(t95, t0);
				let t97 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t96, 120);
				let t98: R<1>;
				let t99 = bits(&t95);
				if t99.count_ones() <= 2 {
					let t100 = core::mem::transmute::<R<2>, [u32; 16]>(t97);
					let t101 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
					let mut t102 = [0u32; 8];
					let mut t103 = t99;
					while t103 != 0 {
						let j = t103.trailing_zeros() as usize;
						t103 &= t103 - 1;
						let t104 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), ((t100[8 + j] as u64) << 32 | t100[j] as u64) as usize as *const u8, t101[j]);
						t102[j] = t104;
					}
					t98 = core::mem::transmute::<[u32; 8], R<1>>(t102);
				} else {
					t98 = i6b371e870e33c626(l, lid0, t95, t97, x2);
				}
				let t105 = splat(x6);
				let t106: R<1> = R([vcltq_u32(t105[0], t98[0])]);
				t95 = R([vandq_u32(t95[0], t106[0])]);
				if !any(&t95) { break; }
				let t107: R<1>;
				let t108 = bits(&t95);
				if t108.count_ones() <= 2 {
					let t109 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
					let mut t110 = [0u32; 8];
					let mut t111 = t108;
					while t111 != 0 {
						let j = t111.trailing_zeros() as usize;
						t111 &= t111 - 1;
						let t112 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t109[j], x6);
						t110[j] = t112;
					}
					t107 = core::mem::transmute::<[u32; 8], R<1>>(t110);
				} else {
					let t113 = splat(x6);
					t107 = i76407ef7fb0397e1(l, lid0, t95, x2, t113);
				}
				x7 = t107;
				let t114 = ix_on(t95, t0);
				let t115 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t114, 120);
				let t116: R<1> = R([x7[0]]);
				let t117 = t115 + cat_w(t116, Z1);
				x8 = lda_u32(t117, t95);
				let t118 = splat(3u32);
				let t119: R<1> = R([vceqq_u32(x8[0], t118[0])]);
				let t120: R<1> = R([vandq_u32(t95[0], t119[0])]);
				let mut t121: R<1> = t119;
				if any(&t120) {
					let t122 = ix_on(t120, t0);
					let t123 = ld_u64(x0b as *const u8, t122, 120);
					let t124 = ix_on(t120, t0);
					let t125 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t124, 120);
					let t126 = splat(x6);
					let t127 = i196a5e0c77c40832(l, lid0, t120, t123, t125, x3, x4, x5, t126);
					let t128 = ix_on(t120, t0);
					let t129 = ld_u64(x0b as *const u8, t128, 120);
					let t130 = ix_on(t120, t0);
					let t131 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t130, 120);
					let t132 = ix_on(t120, t0);
					let t133 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t132, 120);
					let t134 = splat(4u32);
					let t135: R<1> = R([vaddq_u32(x7[0], t134[0])]);
					let t136: R<1> = R([t135[0]]);
					let t137 = t133 + cat_w(t136, Z1);
					let t138 = lda_u32(t137, t120);
					let t139: R<1> = R([vshlq_u32(t138[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
					let t140 = splat(255u32);
					let t141: R<1> = R([vandq_u32(t139[0], t140[0])]);
					let t142 = i196a5e0c77c40832(l, lid0, t120, t129, t131, x3, x4, x5, t141);
					let t143 = ne64(t127, t142);
					t121 = R([vbslq_u32(t120[0], t143[0], t121[0])]);
				}
				let t144: R<1> = R([vandq_u32(t95[0], t121[0])]);
				{
					let t145 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = R([vbslq_u32(t144[0], t145[0], res[0])]);
					live = R([vbicq_u32(live[0], t144[0])]);
				}
				let t146: R<1> = R([vandq_u32(t95[0], live[0])]);
				if any(&t146) {
					let t147 = splat(4u32);
					let t148: R<1> = R([vceqq_u32(x8[0], t147[0])]);
					let t149 = splat(5u32);
					let t150: R<1> = R([vceqq_u32(x8[0], t149[0])]);
					let t151: R<1> = R([vorrq_u32(t148[0], t150[0])]);
					let t152: R<1> = R([vandq_u32(t146[0], t151[0])]);
					let mut t153: R<1> = t151;
					if any(&t152) {
						let t154 = ix_on(t152, t0);
						let t155 = ld_u64(x0b as *const u8, t154, 120);
						let t156 = ix_on(t152, t0);
						let t157 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t156, 120);
						let t158 = splat(x6);
						let t159 = i196a5e0c77c40832(l, lid0, t152, t155, t157, x3, x4, x5, t158);
						let t160 = ix_on(t152, t0);
						let t161 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t160, 120);
						let t162: R<2>;
						let t163 = bits(&t152);
						if t163.count_ones() <= 2 {
							let t164 = core::mem::transmute::<R<2>, [u32; 16]>(t161);
							let t165 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
							let mut t166 = [0u32; 16];
							let mut t167 = t163;
							while t167 != 0 {
								let j = t167.trailing_zeros() as usize;
								t167 &= t167 - 1;
								let t168 = idc02e0ed499a2234(l, lid0, splat(u32::MAX), ((t164[8 + j] as u64) << 32 | t164[j] as u64) as usize as *const u8, t165[j]);
								let t169: u64 = t168 as u64;
								t166[j] = t169 as u32;
								t166[8 + j] = (t169 >> 32) as u32;
							}
							t162 = core::mem::transmute::<[u32; 16], R<2>>(t166);
						} else {
							t162 = i6b87902b078cd66c(l, lid0, t152, t161, x7);
						}
						let t170 = ne64(t159, t162);
						t153 = R([vbslq_u32(t152[0], t170[0], t153[0])]);
					}
					let t171: R<1> = R([vandq_u32(t146[0], t153[0])]);
					{
						let t172 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = R([vbslq_u32(t171[0], t172[0], res[0])]);
						live = R([vbicq_u32(live[0], t171[0])]);
					}
				}
				let t173: R<1> = R([vandq_u32(t95[0], live[0])]);
				let t174 = x6;
				x6 = x6.wrapping_add(1u32);
				t95 = R([vandq_u32(t95[0], live[0])]);
			}
			if any(&live) {
				let t175 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(live[0], t175[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `phase_encsum`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i87ce024d2df104bb(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: u32) {
	let [mut x2, mut x3, mut x4] = [Z1; 3];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x1);
	let t1 = splat(6u32);
	let mut t2x = [0u32; 8];
	let mut t2y = [0u32; 8];
	for r in 0..1 { vst1q_u32(t2x.as_mut_ptr().add(8 * r), t0[r]); vst1q_u32(t2y.as_mut_ptr().add(8 * r), t1[r]); }
	for j in 0..8 { t2x[j] = (t2x[j] as u32).checked_rem(t2y[j] as u32).unwrap_or(0) as u32; }
	x2 = R([vld1q_u32(t2x.as_ptr().add(0))]);
	let mut t3x = [0u32; 8];
	let mut t3y = [0u32; 8];
	for r in 0..1 { vst1q_u32(t3x.as_mut_ptr().add(8 * r), t0[r]); vst1q_u32(t3y.as_mut_ptr().add(8 * r), t1[r]); }
	for j in 0..8 { t3x[j] = (t3x[j] as u32).checked_div(t3y[j] as u32).unwrap_or(0) as u32; }
	let t4: R<1> = R([vld1q_u32(t3x.as_ptr().add(0))]);
	let t5 = iota(x0i);
	let t6 = ix_on(live, t5);
	let t7 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(96u64 as usize) as *const u8, t6, 192);
	let mut t8x = [0u32; 8];
	let mut t8y = [0u32; 8];
	for r in 0..1 { vst1q_u32(t8x.as_mut_ptr().add(8 * r), t4[r]); vst1q_u32(t8y.as_mut_ptr().add(8 * r), t7[r]); }
	for j in 0..8 { t8x[j] = (t8x[j] as u32).checked_rem(t8y[j] as u32).unwrap_or(0) as u32; }
	x3 = R([vld1q_u32(t8x.as_ptr().add(0))]);
	let mut t9x = [0u32; 8];
	let mut t9y = [0u32; 8];
	for r in 0..1 { vst1q_u32(t9x.as_mut_ptr().add(8 * r), t0[r]); vst1q_u32(t9y.as_mut_ptr().add(8 * r), t1[r]); }
	for j in 0..8 { t9x[j] = (t9x[j] as u32).checked_div(t9y[j] as u32).unwrap_or(0) as u32; }
	let t10: R<1> = R([vld1q_u32(t9x.as_ptr().add(0))]);
	let t11 = ix_on(live, t5);
	let t12 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(96u64 as usize) as *const u8, t11, 192);
	let mut t13x = [0u32; 8];
	let mut t13y = [0u32; 8];
	for r in 0..1 { vst1q_u32(t13x.as_mut_ptr().add(8 * r), t10[r]); vst1q_u32(t13y.as_mut_ptr().add(8 * r), t12[r]); }
	for j in 0..8 { t13x[j] = (t13x[j] as u32).checked_div(t13y[j] as u32).unwrap_or(0) as u32; }
	x4 = R([vld1q_u32(t13x.as_ptr().add(0))]);
	let t14 = ix_on(live, t5);
	let t15 = ld_u64(x0b.wrapping_add(32u64 as usize).wrapping_add(16u64 as usize) as *const u8, t14, 192);
	let t16 = i0663a20dba79e2e6(l, lid0, live, x0b.wrapping_add(80u64 as usize), x0i, t15, x4);
	let t17: R<1> = R([vcgeq_u32(x2[0], t16[0])]);
	let t18: R<1> = R([vandq_u32(live[0], t17[0])]);
	{
		live = R([vbicq_u32(live[0], t18[0])]);
	}
	if any(&live) {
		let t19 = if80fce03cd422c47(l, lid0, live, x0b.wrapping_add(80u64 as usize), x0i, x4, x2, x3);
		let t20 = ibfccb36ed2b0fad9(l, lid0, live, x0b.wrapping_add(80u64 as usize), x0i, x4, x3, x2);
		idac5cff89be93cdf(l, lid0, live, x0b, x0i, t19.as_ptr() as *const u8, 0u32, t20);
	}
}

/// `wv_xvalue`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i87d8b38a5bfd4694(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<2> {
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
			let t48 = core::mem::transmute::<R<2>, [u32; 16]>(t43);
			let t49 = core::mem::transmute::<R<1>, [u32; 8]>(t45);
			let mut t50 = [0u32; 8];
			let mut t51 = t47;
			while t51 != 0 {
				let j = t51.trailing_zeros() as usize;
				t51 &= t51 - 1;
				let t52 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t48[8 + j] as u64) << 32 | t48[j] as u64) as usize as *const u8, t49[j], 0u32);
				t50[j] = t52;
			}
			t46 = core::mem::transmute::<[u32; 8], R<1>>(t50);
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
			let t59 = core::mem::transmute::<R<2>, [u32; 16]>(t39);
			let t60 = core::mem::transmute::<R<1>, [u32; 8]>(t56);
			let t61 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t62 = [0u32; 8];
			let mut t63 = t58;
			while t63 != 0 {
				let j = t63.trailing_zeros() as usize;
				t63 &= t63 - 1;
				let t64 = ia06e5af14cd1ace5(l, lid0, splat(u32::MAX), ((t59[8 + j] as u64) << 32 | t59[j] as u64) as usize as *const u8, t60[j], t61[j]);
				t62[j] = t64;
			}
			t57 = core::mem::transmute::<[u32; 8], R<1>>(t62);
		} else {
			t57 = i2719a3e073455259(l, lid0, live, t39, t56, x2);
		}
		x4 = t57;
		let t65 = ix_on(live, t37);
		let t66 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t65, 120);
		let t67 = ix_on(live, t37);
		let t68 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t67, 120);
		let t69: R<1>;
		let t70 = bits(&live);
		if t70.count_ones() <= 2 {
			let t71 = core::mem::transmute::<R<2>, [u32; 16]>(t68);
			let t72 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
			let mut t73 = [0u32; 8];
			let mut t74 = t70;
			while t74 != 0 {
				let j = t74.trailing_zeros() as usize;
				t74 &= t74 - 1;
				let t75 = i45f0b33370fd0a0b(l, lid0, splat(u32::MAX), ((t71[8 + j] as u64) << 32 | t71[j] as u64) as usize as *const u8, t72[j]);
				t73[j] = t75;
			}
			t69 = core::mem::transmute::<[u32; 8], R<1>>(t73);
		} else {
			t69 = i7c06c1558ed043dc(l, lid0, live, t68, x4);
		}
		let t76: R<1>;
		let t77 = bits(&live);
		if t77.count_ones() <= 2 {
			let t78 = core::mem::transmute::<R<2>, [u32; 16]>(t66);
			let t79 = core::mem::transmute::<R<1>, [u32; 8]>(t69);
			let mut t80 = [0u32; 8];
			let mut t81 = t77;
			while t81 != 0 {
				let j = t81.trailing_zeros() as usize;
				t81 &= t81 - 1;
				let t82 = i0eef5517b0747716(l, lid0, splat(u32::MAX), ((t78[8 + j] as u64) << 32 | t78[j] as u64) as usize as *const u8, t79[j]);
				t80[j] = vgetq_lane_u32::<0>(t82[0]);
			}
			t76 = core::mem::transmute::<[u32; 8], R<1>>(t80);
		} else {
			t76 = id5731f759ce68c43(l, lid0, live, t66, t69);
		}
		x5 = t76;
		let t83 = ix_on(live, t37);
		let t84 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t83, 120);
		let t85: R<1>;
		let t86 = bits(&live);
		if t86.count_ones() <= 2 {
			let t87 = core::mem::transmute::<R<2>, [u32; 16]>(t84);
			let t88 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
			let mut t89 = [0u32; 8];
			let mut t90 = t86;
			while t90 != 0 {
				let j = t90.trailing_zeros() as usize;
				t90 &= t90 - 1;
				let t91 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t87[8 + j] as u64) << 32 | t87[j] as u64) as usize as *const u8, t88[j]);
				t89[j] = t91;
			}
			t85 = core::mem::transmute::<[u32; 8], R<1>>(t89);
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
				let t101 = core::mem::transmute::<R<2>, [u32; 16]>(t98);
				let t102 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
				let mut t103 = [0u32; 8];
				let mut t104 = t100;
				while t104 != 0 {
					let j = t104.trailing_zeros() as usize;
					t104 &= t104 - 1;
					let t105: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
					let t106 = i9485cf7ab08bfcc9(l, lid0, splat(u32::MAX), ((t101[8 + j] as u64) << 32 | t101[j] as u64) as usize as *const u8, t105, t102[j]);
					t103[j] = t106;
				}
				t99 = core::mem::transmute::<[u32; 8], R<1>>(t103);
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
				let t115 = core::mem::transmute::<R<2>, [u32; 16]>(t112);
				let t116 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
				let mut t117 = [0u32; 16];
				let mut t118 = t114;
				while t118 != 0 {
					let j = t118.trailing_zeros() as usize;
					t118 &= t118 - 1;
					let t119: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
					let t120 = ic7abe6beb690d881(l, lid0, splat(u32::MAX), ((t115[8 + j] as u64) << 32 | t115[j] as u64) as usize as *const u8, t119, t116[j]);
					let t121: u64 = t120 as usize as u64;
					t117[j] = t121 as u32;
					t117[8 + j] = (t121 >> 32) as u32;
				}
				t113 = core::mem::transmute::<[u32; 16], R<2>>(t117);
			} else {
				t113 = i47e8eb63fcaf4db5(l, lid0, t110, t112, x0b.wrapping_add(40u64 as usize), x0i, x6);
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
				let t132 = core::mem::transmute::<R<2>, [u32; 16]>(t125);
				let t133 = core::mem::transmute::<R<1>, [u32; 8]>(t127);
				let t134 = core::mem::transmute::<R<1>, [u32; 8]>(t129);
				let mut t135 = [0u32; 8];
				let mut t136 = t131;
				while t136 != 0 {
					let j = t136.trailing_zeros() as usize;
					t136 &= t136 - 1;
					let t137 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t132[8 + j] as u64) << 32 | t132[j] as u64) as usize as *const u8, t133[j], t134[j]);
					t135[j] = t137;
				}
				t130 = core::mem::transmute::<[u32; 8], R<1>>(t135);
			} else {
				t130 = i5eb6b67aede8ef98(l, lid0, t110, t125, t127, t129);
			}
			let t138: R<1> = R([t130[0]]);
			let t139 = t123 + cat_w(t138, Z1);
			let t140 = lda_u32(t139, t110);
			let t141: R<2>;
			let t142 = bits(&t110);
			if t142.count_ones() <= 2 {
				let t143 = core::mem::transmute::<R<2>, [u32; 16]>(t113);
				let t144 = core::mem::transmute::<R<1>, [u32; 8]>(t140);
				let t145 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
				let mut t146 = [0u32; 16];
				let mut t147 = t142;
				while t147 != 0 {
					let j = t147.trailing_zeros() as usize;
					t147 &= t147 - 1;
					let t148 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t143[8 + j] as u64) << 32 | t143[j] as u64) as usize as *const u8, t144[j], t145[j]);
					let t149: u64 = t148 as u64;
					t146[j] = t149 as u32;
					t146[8 + j] = (t149 >> 32) as u32;
				}
				t141 = core::mem::transmute::<[u32; 16], R<2>>(t146);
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
				let t158 = core::mem::transmute::<R<2>, [u32; 16]>(t153);
				let t159 = core::mem::transmute::<R<1>, [u32; 8]>(t155);
				let mut t160 = [0u32; 8];
				let mut t161 = t157;
				while t161 != 0 {
					let j = t161.trailing_zeros() as usize;
					t161 &= t161 - 1;
					let t162 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t158[8 + j] as u64) << 32 | t158[j] as u64) as usize as *const u8, t159[j], 2u32);
					t160[j] = t162;
				}
				t156 = core::mem::transmute::<[u32; 8], R<1>>(t160);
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
				let t169 = core::mem::transmute::<R<2>, [u32; 16]>(t166);
				let t170 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
				let mut t171 = [0u32; 8];
				let mut t172 = t168;
				while t172 != 0 {
					let j = t172.trailing_zeros() as usize;
					t172 &= t172 - 1;
					let t173 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t169[8 + j] as u64) << 32 | t169[j] as u64) as usize as *const u8, t170[j]);
					t171[j] = t173;
				}
				t167 = core::mem::transmute::<[u32; 8], R<1>>(t171);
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
					let t181 = core::mem::transmute::<R<2>, [u32; 16]>(t178);
					let t182 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
					let mut t183 = [0u32; 8];
					let mut t184 = t180;
					while t184 != 0 {
						let j = t184.trailing_zeros() as usize;
						t184 &= t184 - 1;
						let t185 = ia7b8c25dc87fa410(l, lid0, splat(u32::MAX), ((t181[8 + j] as u64) << 32 | t181[j] as u64) as usize as *const u8, t182[j]);
						t183[j] = if t185 { u32::MAX } else { 0 };
					}
					t179 = core::mem::transmute::<[u32; 8], R<1>>(t183);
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
				let t198 = core::mem::transmute::<R<2>, [u32; 16]>(t191);
				let t199 = core::mem::transmute::<R<1>, [u32; 8]>(t193);
				let t200 = core::mem::transmute::<R<1>, [u32; 8]>(t195);
				let mut t201 = [0u32; 8];
				let mut t202 = t197;
				while t202 != 0 {
					let j = t202.trailing_zeros() as usize;
					t202 &= t202 - 1;
					let t203 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t198[8 + j] as u64) << 32 | t198[j] as u64) as usize as *const u8, t199[j], t200[j]);
					t201[j] = t203;
				}
				t196 = core::mem::transmute::<[u32; 8], R<1>>(t201);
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
				let t210 = core::mem::transmute::<R<2>, [u32; 16]>(t207);
				let t211 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
				let mut t212 = [0u32; 8];
				let mut t213 = t209;
				while t213 != 0 {
					let j = t213.trailing_zeros() as usize;
					t213 &= t213 - 1;
					let t214: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
					let t215 = i621bfe29fa52caec(l, lid0, splat(u32::MAX), ((t210[8 + j] as u64) << 32 | t210[j] as u64) as usize as *const u8, t214, t211[j]);
					t212[j] = t215;
				}
				t208 = core::mem::transmute::<[u32; 8], R<1>>(t212);
			} else {
				t208 = i072e3a104ad87eb0(l, lid0, live, t207, x0b.wrapping_add(40u64 as usize), x0i, x5);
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
					let t227 = core::mem::transmute::<R<2>, [u32; 16]>(t224);
					let t228 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
					let t229 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
					let t230 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
					let mut t231 = [0u32; 16];
					let mut t232 = t226;
					while t232 != 0 {
						let j = t232.trailing_zeros() as usize;
						t232 &= t232 - 1;
						let t233: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
						let t234 = i303338d114a2f49b(l, lid0, splat(u32::MAX), ((t227[8 + j] as u64) << 32 | t227[j] as u64) as usize as *const u8, t233, t228[j], t229[j], t230[j]);
						let t235: u64 = t234 as u64;
						t231[j] = t235 as u32;
						t231[8 + j] = (t235 >> 32) as u32;
					}
					t225 = core::mem::transmute::<[u32; 16], R<2>>(t231);
				} else {
					t225 = ief62f7af39599230(l, lid0, t222, t224, x0b.wrapping_add(40u64 as usize), x0i, x9, x8, x3);
				}
				res = R(core::array::from_fn(|r| vbslq_u32(t222[0], t225[r], res[r])));
				live = R([vbicq_u32(live[0], t222[0])]);
			}
			if any(&live) {
				let t236 = ix_on(live, t37);
				let t237 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t236, 120);
				let t238 = splat(12u32);
				let t239: R<1> = R([vaddq_u32(x4[0], t238[0])]);
				let t240: R<1> = R([t239[0]]);
				let t241 = t237 + cat_w(t240, Z1);
				let t242 = lda_u32(t241, live);
				let t243 = splat(536870912u32);
				let t244: R<1> = R([vandq_u32(t242[0], t243[0])]);
				let t245: R<1> = R([vcneq_u32(t244[0], t218[0])]);
				let t246 = splat(1073741824u32);
				let t247: R<1> = R([vandq_u32(x8[0], t246[0])]);
				let t248: R<1> = R([vcneq_u32(t247[0], t218[0])]);
				let t249: R<1> = R([vandq_u32(t245[0], t248[0])]);
				let t250: R<1> = R([vandq_u32(live[0], t249[0])]);
				if any(&t250) {
					let t251 = ix_on(t250, t37);
					let t252 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t251, 120);
					let t253: R<1>;
					let t254 = bits(&t250);
					if t254.count_ones() <= 2 {
						let t255 = core::mem::transmute::<R<2>, [u32; 16]>(t252);
						let t256 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
						let mut t257 = [0u32; 8];
						let mut t258 = t254;
						while t258 != 0 {
							let j = t258.trailing_zeros() as usize;
							t258 &= t258 - 1;
							let t259 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), ((t255[8 + j] as u64) << 32 | t255[j] as u64) as usize as *const u8, t256[j]);
							t257[j] = t259;
						}
						t253 = core::mem::transmute::<[u32; 8], R<1>>(t257);
					} else {
						t253 = i6b371e870e33c626(l, lid0, t250, t252, x4);
					}
					let t260 = splat(1u32);
					let t261: R<1> = R([vsubq_u32(t253[0], t260[0])]);
					let t262: R<1> = R([vceqq_u32(x3[0], t261[0])]);
					let t263 = splat(2147483647u32);
					let t264: R<1> = R([vceqq_u32(x8[0], t263[0])]);
					let t265: R<1> = R([vorrq_u32(t262[0], t264[0])]);
					let t266: R<1> = R([vandq_u32(t250[0], t265[0])]);
					{
						let t267 = splat64(0i64 as u64);
						res = R(core::array::from_fn(|r| vbslq_u32(t266[0], t267[r], res[r])));
						live = R([vbicq_u32(live[0], t266[0])]);
					}
					let t268: R<1> = R([vandq_u32(t250[0], live[0])]);
					if any(&t268) {
						let t269: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x7[0])))]);
						x7 = R([vbslq_u32(t268[0], t269[0], x7[0])]);
						let t270 = splat(1073741823u32);
						let t271: R<1> = R([vandq_u32(x8[0], t270[0])]);
						x8 = R([vbslq_u32(t268[0], t271[0], x8[0])]);
					}
				}
				if any(&live) {
					let t272 = ix_on(live, t37);
					let t273 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t272, 120);
					let t274: R<1>;
					let t275 = bits(&live);
					if t275.count_ones() <= 2 {
						let t276 = core::mem::transmute::<R<2>, [u32; 16]>(t273);
						let t277 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
						let mut t278 = [0u32; 8];
						let mut t279 = t275;
						while t279 != 0 {
							let j = t279.trailing_zeros() as usize;
							t279 &= t279 - 1;
							let t280 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t276[8 + j] as u64) << 32 | t276[j] as u64) as usize as *const u8, t277[j]);
							t278[j] = t280;
						}
						t274 = core::mem::transmute::<[u32; 8], R<1>>(t278);
					} else {
						t274 = i4e7f85ed6c92bde8(l, lid0, live, t273, x4);
					}
					let t281: R<1>;
					let t282 = bits(&live);
					if t282.count_ones() <= 2 {
						let t283 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
						let t284 = core::mem::transmute::<R<1>, [u32; 8]>(t274);
						let t285 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
						let mut t286 = [0u32; 8];
						let mut t287 = t282;
						while t287 != 0 {
							let j = t287.trailing_zeros() as usize;
							t287 &= t287 - 1;
							let t288 = i754bee682957cf06(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t283[j], t284[j], t285[j] as i32);
							t286[j] = t288;
						}
						t281 = core::mem::transmute::<[u32; 8], R<1>>(t286);
					} else {
						t281 = i4761ca19c80b7dfd(l, lid0, live, x0b, x0i, x5, t274, x7);
					}
					x10 = t281;
					let t289 = ix_on(live, t37);
					let t290 = ld_u64(x0b as *const u8, t289, 120);
					let t291 = ix_on(live, t37);
					let t292 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t291, 120);
					let t293 = ica9710b0a36b9977(l, lid0, live, t290, t292, x5, x10, x8, x3);
					res = R(core::array::from_fn(|r| vbslq_u32(live[0], t293[r], res[r])));
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

