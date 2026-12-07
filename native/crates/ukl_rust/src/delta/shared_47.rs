//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `po_walk`.
pub(super) unsafe fn idd6b095ca7019341(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, mut x2: R<4>, x3: R<2>, x4: &mut R<4>, x5: &mut R<2>, x6: *const u8, x7: bool, x8: &mut R<2>) -> R<2> {
	let mut x16: u32 = 0;
	let mut x18: u32 = 0;
	let mut x20: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x28: u32 = 0;
	let mut x33: u32 = 0;
	let [mut x9, mut x13, mut x14, mut x17, mut x19, mut x21, mut x23, mut x24, mut x27, mut x29, mut x30, mut x31, mut x32, mut x22_40, mut x22_44] = [Z2; 15];
	let [mut x10, mut x11, mut x12, mut x15, mut x22_0, mut x22_8, mut x22_16, mut x22_24, mut x22_32] = [Z4; 9];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	x9 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t1, 128);
	let t2 = splat64(0u64);
	x10 = t2;
	x11 = splat64(65536u64);
	x12 = t2;
	let t3 = Z2;
	x13 = t3;
	x14 = t3;
	let t4 = ix_on(live, t0);
	let t5 = ld_u32(x1b.wrapping_add(52u64 as usize) as *const u8, t4, 128);
	let t6 = splat(64u32);
	let t7 = ceq_r(t5, t6);
	let mut t8 = Z4;
	let t9 = live & t7;
	let t10 = live & !t7;
	{
		let t11 = splat64(18446744073709551615u64);
		t8 = bsl_w(t9, t11, t8);
	}
	if any(&t10) {
		let t12 = ix_on(t10, t0);
		let t13 = ld_u32(x1b.wrapping_add(52u64 as usize) as *const u8, t12, 128);
		let t14: R<2> = lo(t13);
		let t15 = shlv64(splat64(1u64), t14);
		let t16 = t15 - splat64(1u64);
		t8 = bsl_w(t10, t16, t8);
	}
	x15 = t8;
	if x7 {
		x16 = 0u32;
		loop {
			if !(x16 < 64u32) { break; }
			let t17 = splat(88u32);
			let t18 = x9 + t17;
			let t19 = splat(x16);
			let t20 = t18 + t19;
			let t21 = splat(0u8 as u32);
			let t22 = words2(t20);
			stj_u8(live, t21, |j| (x6 as *mut u8).add(t22[j] as usize * 1));
			let t23 = splat(152u32);
			let t24 = x9 + t23;
			let t25 = splat(4u32.wrapping_mul(x16));
			let t26 = t24 + t25;
			let t27 = words2(t26);
			stj_u32(live, t3, |j| (x6 as *mut u8).add(t27[j] as usize * 1));
			let t28 = x16;
			x16 = x16.wrapping_add(1u32);
		}
	}
	let mut t29 = live;
	loop {
		let t30 = ne64(x2, x15);
		t29 = t29 & t30;
		if !any(&t29) { break; }
		let mut t31 = Z2;
		x17 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		x18 = 0u32;
		let mut t32 = t29;
		loop {
			let t33 = ix_on(t32, t0);
			let t34 = ld_u32(x1b.wrapping_add(52u64 as usize) as *const u8, t33, 128);
			let t35 = splat(x18);
			let t36 = clt_r(t35, t34);
			t32 = t32 & t36;
			if !any(&t32) { break; }
			let mut t37 = Z2;
			let t38 = shr64(x2, (x18 as u64) as u32);
			let t39 = splat(1u32);
			let t40 = lo(t38) & t39;
			let t41 = ne64(cat_w(t40, Z2), splat64(0u64));
			let t42 = t32 & t41;
			if any(&t42) {
				t37 = t37 | t42;
			}
			let t43: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t32[r], live[r]), t37[r])));
			if any(&t43) {
				let t44 = splat(x18);
				let t45 = i40e9a731118790d4(l, lid0, t43, x0, x1b, x1i, t44, x2, &mut x19);
				let t46 = ceq_r(x19, t3);
				let t47 = t43 & !t46;
				let mut t48: R<2> = t46;
				if any(&t47) {
					let t49 = splat(x18);
					let t50 = i476d0f00a2483ac2(l, lid0, t47, x0, x1b, x1i, t49, x2);
					let t51 = !t50;
					t48 = bsl_r(t47, t51, t48);
				}
				let t52 = t43 & t48;
				if any(&t52) {
					t37 = t37 | t52;
				}
				let t53: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t43[r], live[r]), t37[r])));
				if any(&t53) {
					let t54 = splat(x18);
					let t55 = ic881dd3c277a4458(l, lid0, t53, x0, x1b, x1i, t54, x2);
					let t56 = iota(0u32);
					let t57 = ix_on(t53, t56);
					let t58 = ld_u32((t55.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t57, 48);
					let t59 = ceq_r(t58, t3);
					let t60 = t53 & t59;
					{
						let t61 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = bsl_r(t60, t61, res);
						live = live & !t60;
					}
					let t62: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t53[r], live[r]), t37[r])));
					if any(&t62) {
						let t63: R<4>;
						let t64 = bits(&t62);
						if t64.count_ones() <= 2 {
							let t65 = words4(x10);
							let t66 = words4(x11);
							let mut t67 = [0u32; 16];
							let mut t68 = t64;
							while t68 != 0 {
								let j = t68.trailing_zeros() as usize;
								t68 &= t68 - 1;
								let t69: *const u8 = ((t55.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48));
								let t70 = i43ec83f4a3e2ab28(l, lid0, splat(u32::MAX), t69, (t65[8 + j] as u64) << 32 | t65[j] as u64, (t66[8 + j] as u64) << 32 | t66[j] as u64);
								let t71: u64 = t70;
								t67[j] = t71 as u32;
								t67[8 + j] = (t71 >> 32) as u32;
							}
							t63 = regs4(t67);
						} else {
							t63 = i04604ba59332ca76(l, lid0, t62, t55.as_ptr() as *const u8, 0u32, x10, x11);
						}
						x10 = bsl_w(t62, t63, x10);
						let t72 = ix_on(t62, t56);
						let t73 = ld_u64((t55.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t72, 48);
						let t74: R<4>;
						let t75 = bits(&t62);
						if t75.count_ones() <= 2 {
							let t76 = words4(x11);
							let t77 = words4(t73);
							let mut t78 = [0u32; 16];
							let mut t79 = t75;
							while t79 != 0 {
								let j = t79.trailing_zeros() as usize;
								t79 &= t79 - 1;
								let t80 = ie070f1a2064cd147(l, lid0, splat(u32::MAX), (t76[8 + j] as u64) << 32 | t76[j] as u64, (t77[8 + j] as u64) << 32 | t77[j] as u64);
								let t81: u64 = t80;
								t78[j] = t81 as u32;
								t78[8 + j] = (t81 >> 32) as u32;
							}
							t74 = regs4(t78);
						} else {
							t74 = i6ed99ee7df14066b(l, lid0, t62, x11, t73);
						}
						x11 = bsl_w(t62, t74, x11);
						if x7 {
							let t82 = ix_on(t62, t56);
							let t83 = ld_u32((t55.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t82, 48);
							let t84: R<2> = R(core::array::from_fn(|r| vandq_u32(t83[r], vdupq_n_u32(255))));
							let t85 = splat(88u32);
							let t86 = x9 + t85;
							let t87 = splat(x18);
							let t88 = t86 + t87;
							let t89 = words2(t88);
							stj_u8(t62, t84, |j| (x6 as *mut u8).add(t89[j] as usize * 1));
							let t90 = ix_on(t62, t56);
							let t91 = ld_u64((t55.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t90, 48);
							let t92 = lt64(splat64(4294967295u64), t91);
							let mut t93 = Z2;
							let t94 = t62 & t92;
							let t95 = t62 & !t92;
							{
								let t96 = splat(4294967295u32);
								t93 = bsl_r(t94, t96, t93);
							}
							if any(&t95) {
								let t97 = ix_on(t95, t56);
								let t98 = ld_u64((t55.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t97, 48);
								let t99: R<2> = lo(t98);
								t93 = bsl_r(t95, t99, t93);
							}
							let t100 = splat(152u32);
							let t101 = x9 + t100;
							let t102 = splat(4u32.wrapping_mul(x18));
							let t103 = t101 + t102;
							let t104 = words2(t103);
							stj_u32(t62, t93, |j| (x6 as *mut u8).add(t104[j] as usize * 1));
						}
						let t105 = x2 | splat64(1u64.wrapping_shl((x18 as u64) as u32));
						x2 = bsl_w(t62, t105, x2);
						let t106 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						x17 = bsl_r(t62, t106, x17);
					}
				}
			}
			let t107 = t32 & live;
			let t108 = x18;
			x18 = x18.wrapping_add(1u32);
			t32 = t32 & live;
		}
		let t109: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t29[r], live[r]), t31[r])));
		if any(&t109) {
			let t110 = t109 & x17;
			if any(&t110) {
				t31 = t31 | t110;
			}
			let t111: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t109[r], live[r]), t31[r])));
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
					let t117 = clt_r(t116, t115);
					let t118 = !x24;
					let t119 = t117 & t118;
					t113 = t113 & t119;
					if !any(&t113) { break; }
					let t120 = shr64(x2, (x25 as u64) as u32);
					let t121 = splat(1u32);
					let t122 = lo(t120) & t121;
					let t123 = eq64(cat_w(t122, Z2), splat64(0u64));
					let t124 = t113 & t123;
					let mut t125: R<2> = t123;
					if any(&t124) {
						let t126 = splat(x25);
						let t127 = i3979a973b564007c(l, lid0, t124, x0, x1b, x1i, t126);
						t125 = bsl_r(t124, t127, t125);
					}
					let t128 = t113 & t125;
					let mut t129: R<2> = t125;
					if any(&t128) {
						let t130 = splat(x25);
						let t131 = i476d0f00a2483ac2(l, lid0, t128, x0, x1b, x1i, t130, x2);
						t129 = bsl_r(t128, t131, t129);
					}
					let t132 = t113 & t129;
					{
						let t133 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						x24 = bsl_r(t132, t133, x24);
					}
					let t134 = t113 & live;
					let t135 = x25;
					x25 = x25.wrapping_add(1u32);
				}
				x26 = 0u32;
				let mut t136 = t111;
				loop {
					let t137 = splat(if x26 < 64u32 { u32::MAX } else { 0 });
					t136 = t136 & t137;
					if !any(&t136) { break; }
					let mut t138 = Z2;
					let t139 = splat(2u32);
					let t140 = ceq_r(x3, t139);
					let mut t141 = Z2;
					let t142 = t136 & t140;
					let t143 = t136 & !t140;
					if any(&t142) {
						let t144 = ix_on(t142, t0);
						let t145 = ld_u64(x1b.wrapping_add(16u64 as usize) as *const u8, t144, 128);
						let t146 = splat(24u32);
						let t147 = x9 + t146;
						let t148 = splat(x26);
						let t149 = t147 + t148;
						let t150: R<2> = lo(t149);
						let t151 = t145 + cat_w(t150, Z2);
						let t152 = lda_u8(t151, t142);
						t141 = bsl_r(t142, t152, t141);
					}
					{
						let t153 = splat(x26);
						t141 = bsl_r(t143, t153, t141);
					}
					x27 = t141;
					let t154 = ix_on(t136, t0);
					let t155 = ld_u32(x1b.wrapping_add(52u64 as usize) as *const u8, t154, 128);
					let t156 = cge_r(x27, t155);
					let t157: R<2> = lo(x27);
					let t158 = shrv64(x2, t157);
					let t159 = splat(1u32);
					let t160 = lo(t158) & t159;
					let t161 = ne64(cat_w(t160, Z2), splat64(0u64));
					let t162 = t156 | t161;
					let t163 = t136 & !t162;
					let mut t164: R<2> = t162;
					if any(&t163) {
						let t165 = i3979a973b564007c(l, lid0, t163, x0, x1b, x1i, x27);
						let t166 = !t165;
						t164 = bsl_r(t163, t166, t164);
					}
					let t167 = t136 & t164;
					if any(&t167) {
						t138 = t138 | t167;
					}
					let t168: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t136[r], live[r]), t138[r])));
					if any(&t168) {
						let t169 = t168 & x24;
						let mut t170: R<2> = x24;
						if any(&t169) {
							let t171 = i476d0f00a2483ac2(l, lid0, t169, x0, x1b, x1i, x27, x2);
							let t172 = !t171;
							t170 = bsl_r(t169, t172, t170);
						}
						let t173 = t168 & t170;
						if any(&t173) {
							t138 = t138 | t173;
						}
						let t174: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t168[r], live[r]), t138[r])));
						if any(&t174) {
							let t175 = ic881dd3c277a4458(l, lid0, t174, x0, x1b, x1i, x27, x2);
							let t176 = iota(0u32);
							let t177 = ix_on(t174, t176);
							let t178 = ld_u32((t175.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t177, 48);
							let t179 = ceq_r(t178, t3);
							let t180 = t174 & t179;
							{
								let t181 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								res = bsl_r(t180, t181, res);
								live = live & !t180;
							}
							let t182: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t174[r], live[r]), t138[r])));
							if any(&t182) {
								let t183 = i40e9a731118790d4(l, lid0, t182, x0, x1b, x1i, x27, x2, &mut x29);
								x30 = cne_r(t183, t3);
								let t184 = ceq_r(x21, t112);
								let mut t185 = Z2;
								let t186 = t182 & t184;
								let t187 = t182 & !t184;
								{
									let t188 = splat(1i32 as u32);
									t185 = bsl_r(t186, t188, t185);
								}
								if any(&t187) {
									let t189 = cne_r(x3, t159);
									let mut t190 = Z2;
									let t191 = t187 & t189;
									let t192 = t187 & !t189;
									{
										let t193 = splat(0i32 as u32);
										t190 = bsl_r(t191, t193, t190);
									}
									if any(&t192) {
										let t194 = !x23;
										let t195 = x30 & t194;
										let t196 = t192 & !t195;
										let mut t197: R<2> = t195;
										if any(&t196) {
											let t198: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(x30[r])));
											let t199: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(x23[r])));
											let t200 = ceq_r(t198, t199);
											let t201 = t196 & t200;
											let mut t202: R<2> = t200;
											if any(&t201) {
												let t203: R<4>;
												let t204 = bits(&t201);
												if t204.count_ones() <= 2 {
													let mut t205 = [0u32; 16];
													let mut t206 = t204;
													while t206 != 0 {
														let j = t206.trailing_zeros() as usize;
														t206 &= t206 - 1;
														let t207: *const u8 = ((t175.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48));
														let t208 = if221452dd2da9702(l, lid0, splat(u32::MAX), t207);
														let t209: u64 = t208;
														t205[j] = t209 as u32;
														t205[8 + j] = (t209 >> 32) as u32;
													}
													t203 = regs4(t205);
												} else {
													t203 = ie5ca3500dbe54e61(l, lid0, t201, t175.as_ptr() as *const u8, 0u32);
												}
												let mut t210 = [[0u8; 48]; 8];
												let t211 = words4(x22_0);
												let t212 = words4(x22_8);
												let t213 = words4(x22_16);
												let t214 = words4(x22_24);
												let t215 = words4(x22_32);
												let t216 = words2(x22_40);
												let t217 = words2(x22_44);
												for j in 0..8 { (t210[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t211[8 + j] as u64) << 32 | t211[j] as u64); (t210[j].as_mut_ptr().add(8) as *mut u64).write_unaligned((t212[8 + j] as u64) << 32 | t212[j] as u64); (t210[j].as_mut_ptr().add(16) as *mut u64).write_unaligned((t213[8 + j] as u64) << 32 | t213[j] as u64); (t210[j].as_mut_ptr().add(24) as *mut u64).write_unaligned((t214[8 + j] as u64) << 32 | t214[j] as u64); (t210[j].as_mut_ptr().add(32) as *mut u64).write_unaligned((t215[8 + j] as u64) << 32 | t215[j] as u64); (t210[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t216[j]); (t210[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t217[j]); }
												let t218: R<4>;
												let t219 = bits(&t201);
												if t219.count_ones() <= 2 {
													let mut t220 = [0u32; 16];
													let mut t221 = t219;
													while t221 != 0 {
														let j = t221.trailing_zeros() as usize;
														t221 &= t221 - 1;
														let t222: *const u8 = ((t210.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48));
														let t223 = if221452dd2da9702(l, lid0, splat(u32::MAX), t222);
														let t224: u64 = t223;
														t220[j] = t224 as u32;
														t220[8 + j] = (t224 >> 32) as u32;
													}
													t218 = regs4(t220);
												} else {
													t218 = ie5ca3500dbe54e61(l, lid0, t201, t210.as_ptr() as *const u8, 0u32);
												}
												let t225 = lt64(t203, t218);
												t202 = bsl_r(t201, t225, t202);
											}
											t197 = bsl_r(t196, t202, t197);
										}
										let t226: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t197[r])));
										t190 = bsl_r(t192, t226, t190);
									}
									t185 = bsl_r(t187, t190, t185);
								}
								x31 = tst_r(t185, t185);
								let t227 = t182 & x31;
								if any(&t227) {
									x21 = bsl_r(t227, x27, x21);
									let t228 = ix_on(t227, t176);
									let t229 = ld_u64((t175.as_ptr() as *const u8) as *const u8, t228, 48);
									x22_0 = bsl_w(t227, t229, x22_0);
									let t230 = ix_on(t227, t176);
									let t231 = ld_u64((t175.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t230, 48);
									x22_8 = bsl_w(t227, t231, x22_8);
									let t232 = ix_on(t227, t176);
									let t233 = ld_u64((t175.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t232, 48);
									x22_16 = bsl_w(t227, t233, x22_16);
									let t234 = ix_on(t227, t176);
									let t235 = ld_u64((t175.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t234, 48);
									x22_24 = bsl_w(t227, t235, x22_24);
									let t236 = ix_on(t227, t176);
									let t237 = ld_u64((t175.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t236, 48);
									x22_32 = bsl_w(t227, t237, x22_32);
									let t238 = ix_on(t227, t176);
									let t239 = ld_u32((t175.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t238, 48);
									x22_40 = bsl_r(t227, t239, x22_40);
									let t240 = ix_on(t227, t176);
									let t241 = ld_u32((t175.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t240, 48);
									x22_44 = bsl_r(t227, t241, x22_44);
									x23 = bsl_r(t227, x30, x23);
								}
							}
						}
					}
					let t242 = t136 & live;
					let t243 = x26;
					x26 = x26.wrapping_add(1u32);
					t136 = t136 & live;
				}
				let t244: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t111[r], live[r]), t31[r])));
				if any(&t244) {
					let t245 = ceq_r(x21, t112);
					let t246 = t244 & t245;
					{
						let t247 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = bsl_r(t246, t247, res);
						live = live & !t246;
					}
					let t248: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t244[r], live[r]), t31[r])));
					if any(&t248) {
						let t249 = !x23;
						let t250 = t248 & t249;
						{
							let t251 = x14;
							x14 = x14 - t250;
						}
						let mut t252 = [[0u8; 48]; 8];
						let t253 = words4(x22_0);
						let t254 = words4(x22_8);
						let t255 = words4(x22_16);
						let t256 = words4(x22_24);
						let t257 = words4(x22_32);
						let t258 = words2(x22_40);
						let t259 = words2(x22_44);
						for j in 0..8 { (t252[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t253[8 + j] as u64) << 32 | t253[j] as u64); (t252[j].as_mut_ptr().add(8) as *mut u64).write_unaligned((t254[8 + j] as u64) << 32 | t254[j] as u64); (t252[j].as_mut_ptr().add(16) as *mut u64).write_unaligned((t255[8 + j] as u64) << 32 | t255[j] as u64); (t252[j].as_mut_ptr().add(24) as *mut u64).write_unaligned((t256[8 + j] as u64) << 32 | t256[j] as u64); (t252[j].as_mut_ptr().add(32) as *mut u64).write_unaligned((t257[8 + j] as u64) << 32 | t257[j] as u64); (t252[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t258[j]); (t252[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t259[j]); }
						let t260: R<4>;
						let t261 = bits(&t248);
						if t261.count_ones() <= 2 {
							let t262 = words4(x10);
							let t263 = words4(x11);
							let mut t264 = [0u32; 16];
							let mut t265 = t261;
							while t265 != 0 {
								let j = t265.trailing_zeros() as usize;
								t265 &= t265 - 1;
								let t266: *const u8 = ((t252.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48));
								let t267 = i43ec83f4a3e2ab28(l, lid0, splat(u32::MAX), t266, (t262[8 + j] as u64) << 32 | t262[j] as u64, (t263[8 + j] as u64) << 32 | t263[j] as u64);
								let t268: u64 = t267;
								t264[j] = t268 as u32;
								t264[8 + j] = (t268 >> 32) as u32;
							}
							t260 = regs4(t264);
						} else {
							t260 = i04604ba59332ca76(l, lid0, t248, t252.as_ptr() as *const u8, 0u32, x10, x11);
						}
						x10 = bsl_w(t248, t260, x10);
						let t269: R<4>;
						let t270 = bits(&t248);
						if t270.count_ones() <= 2 {
							let t271 = words4(x11);
							let t272 = words4(x22_8);
							let mut t273 = [0u32; 16];
							let mut t274 = t270;
							while t274 != 0 {
								let j = t274.trailing_zeros() as usize;
								t274 &= t274 - 1;
								let t275 = ie070f1a2064cd147(l, lid0, splat(u32::MAX), (t271[8 + j] as u64) << 32 | t271[j] as u64, (t272[8 + j] as u64) << 32 | t272[j] as u64);
								let t276: u64 = t275;
								t273[j] = t276 as u32;
								t273[8 + j] = (t276 >> 32) as u32;
							}
							t269 = regs4(t273);
						} else {
							t269 = i6ed99ee7df14066b(l, lid0, t248, x11, x22_8);
						}
						x11 = bsl_w(t248, t269, x11);
						if x7 {
							let t277: R<2> = R(core::array::from_fn(|r| vandq_u32(x22_40[r], vdupq_n_u32(255))));
							let t278 = splat(88u32);
							let t279 = x9 + t278;
							let t280 = t279 + x21;
							let t281 = words2(t280);
							stj_u8(t248, t277, |j| (x6 as *mut u8).add(t281[j] as usize * 1));
							let t282 = lt64(splat64(4294967295u64), x22_24);
							let mut t283 = Z2;
							let t284 = t248 & t282;
							let t285 = t248 & !t282;
							{
								t283 = bsl_r(t284, t112, t283);
							}
							{
								let t286: R<2> = lo(x22_24);
								t283 = bsl_r(t285, t286, t283);
							}
							let t287 = splat(152u32);
							let t288 = x9 + t287;
							let t289 = splat(4u32);
							let t290 = t289 * x21;
							let t291 = t288 + t290;
							let t292 = words2(t291);
							stj_u32(t248, t283, |j| (x6 as *mut u8).add(t292[j] as usize * 1));
							let t293: R<2> = R(core::array::from_fn(|r| vandq_u32(x21[r], vdupq_n_u32(255))));
							let t294 = splat(24u32);
							let t295 = x9 + t294;
							let t296 = t295 + x13;
							let t297 = words2(t296);
							stj_u8(t248, t293, |j| (x6 as *mut u8).add(t297[j] as usize * 1));
						}
						let t298: R<2> = lo(x21);
						let t299 = shlv64(splat64(1u64), t298);
						let t300 = x12 | t299;
						x12 = bsl_w(t248, t300, x12);
						let t301: R<2> = lo(x21);
						let t302 = shlv64(splat64(1u64), t301);
						let t303 = x2 | t302;
						x2 = bsl_w(t248, t303, x2);
						let t304 = x13;
						x13 = x13 - t248;
					}
				}
			}
		}
		t29 = t29 & live;
	}
	if any(&live) {
		if x7 {
			x32 = bsl_r(live, x13, x32);
			x33 = 0u32;
			loop {
				if !(x33 < 64u32) { break; }
				let t305 = shr64(x12, (x33 as u64) as u32);
				let t306 = splat(1u32);
				let t307 = lo(t305) & t306;
				let t308 = eq64(cat_w(t307, Z2), splat64(0u64));
				let t309 = live & t308;
				{
					let t310 = splat(24u32);
					let t311 = x9 + t310;
					let t312 = t311 + x32;
					let t313 = splat((x33 as u8) as u32);
					let t314 = words2(t312);
					stj_u8(t309, t313, |j| (x6 as *mut u8).add(t314[j] as usize * 1));
					let t315 = x32;
					x32 = x32 - t309;
				}
				let t316 = x33;
				x33 = x33.wrapping_add(1u32);
			}
			let t317 = shr64(x11, 16u64 as u32);
			let t318 = splat(1704u32);
			let t319 = x9 + t318;
			let t320 = words2(t319);
			stj_u64(live, t317, |j| (x6 as *mut u8).add(t320[j] as usize * 1));
		}
		(*(core::ptr::addr_of_mut!(*x4) as *mut [R<4>; 1]))[0] = bsl_w(live, x10, (*(core::ptr::addr_of_mut!(*x4) as *mut [R<4>; 1]))[0]);
		(*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0] = bsl_r(live, x14, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0]);
		(*(core::ptr::addr_of_mut!(*x8) as *mut [R<2>; 1]))[0] = bsl_r(live, x13, (*(core::ptr::addr_of_mut!(*x8) as *mut [R<2>; 1]))[0]);
		let t321 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t321, res);
		live = live & !live;
	}
	res
}

/// `clif_f16_width`.
#[inline]
pub(super) unsafe fn idd73c8e29e5c3775(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 31], x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = ib3dd82f6f068e20d(l, lid0, live, x0, &mut (*x1), 16u32);
	let t1: R<2> = R(core::array::from_fn(|r| vshlq_u32(t0[r], vnegq_s32(vdupq_n_s32((4u32.wrapping_mul(x2) & 31) as i32)))));
	let t2 = splat(15u32);
	res = t1 & t2;
	return res;
}

/// `wn_free`.
#[inline]
pub(super) unsafe fn idd798371944d50f1(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) {
	let mut live = k;
	let t0 = splat(8u32);
	let t1 = t0 * x1;
	let t2 = Z2;
	let t3 = t2 - t1;
	let t4 = splat64(x0.wrapping_add(384usize).wrapping_add(48usize) as usize as u64);
	let t5 = i1e5b5188ef48fa5e(l, lid0, live, t4, t3);
}

/// `ch_item_reads`.
pub(super) unsafe fn idd88fe4f4bd3f592(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> R<2> {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let [mut x7, mut x9, mut x12, mut x13] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = 2560u32.wrapping_add(24u32.wrapping_mul(x2));
	x5 = (x0.wrapping_add((x4 as u64) as usize) as *const u32).read_unaligned();
	x6 = (x0.wrapping_add((x4.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
	x8 = idcac5b314e938722(l, lid0, live, x0, x2, &mut x7);
	let t0: u32 = (x0.wrapping_add((x1.wrapping_add(4u32.wrapping_mul(x5)) as u64) as usize) as *const u32).read_unaligned();
	let t1 = i74be8e1716df262a(l, lid0, live, x0, t0, x3);
	if t1 {
		res = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	let t2 = ia7b856092e2f6708(l, lid0, live, x0, x8, x7);
	x9 = splat(x6.wrapping_sub(t2));
	x10 = 0u32;
	let mut t3 = live;
	loop {
		let t4 = splat(x10);
		let t5 = clt_r(t4, x7);
		t3 = t3 & t5;
		if !any(&t3) { break; }
		x11 = x8.wrapping_add(184u32.wrapping_mul(x10));
		let t6: R<2>;
		let t7 = bits(&t3);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 8];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), x0, x11, 32u32);
				t8[j] = t10;
			}
			t6 = regs2(t8);
		} else {
			let t11 = i9b49dc4b75345b9c(l, lid0, t3, x0, x11, 32u32);
			t6 = splat(t11);
		}
		x12 = t6;
		let t12: R<2>;
		let t13 = bits(&t3);
		if t13.count_ones() <= 2 {
			let mut t14 = [0u32; 8];
			let mut t15 = t13;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), x0, x11, 36u32);
				t14[j] = t16;
			}
			t12 = regs2(t14);
		} else {
			let t17 = i9b49dc4b75345b9c(l, lid0, t3, x0, x11, 36u32);
			t12 = splat(t17);
		}
		x13 = t12;
		let t18 = Z2;
		let t19 = cgt_r(x12, t18);
		let t20 = t3 & t19;
		let mut t21: R<2> = t19;
		if any(&t20) {
			let t22 = splat(x5);
			let t23 = t22 + x9;
			let t24 = splat(4u32);
			let t25 = t24 * t23;
			let t26 = splat(x1);
			let t27 = t26 + t25;
			let t28 = ix_on(t20, t27);
			let t29 = ld_u32(x0 as *const u8, t28, 1);
			let t30: R<2>;
			let t31 = bits(&t20);
			if t31.count_ones() <= 2 {
				let t32 = words2(t29);
				let mut t33 = [0u32; 8];
				let mut t34 = t31;
				while t34 != 0 {
					let j = t34.trailing_zeros() as usize;
					t34 &= t34 - 1;
					let t35 = i74be8e1716df262a(l, lid0, splat(u32::MAX), x0, t32[j], x3);
					t33[j] = if t35 { u32::MAX } else { 0 };
				}
				t30 = regs2(t33);
			} else {
				t30 = i54265ec15f3c96b8(l, lid0, t20, x0, t29, x3);
			}
			t21 = bsl_r(t20, t30, t21);
		}
		let t36 = t21 & t3;
		if any(&t36) {
			let t37 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t3, t37, res);
			live = live & !t3;
		}
		let t38 = t3 & live;
		if any(&t38) {
			let t39 = splat(x5);
			let t40 = t39 + x9;
			let t41 = t40 + x12;
			let t42 = splat(4u32);
			let t43 = t42 * t41;
			let t44 = splat(x1);
			let t45 = t44 + t43;
			let t46 = ix_on(t3, t45);
			let t47 = ld_u32(x0 as *const u8, t46, 1);
			let t48: R<2>;
			let t49 = bits(&t3);
			if t49.count_ones() <= 2 {
				let t50 = words2(t47);
				let mut t51 = [0u32; 8];
				let mut t52 = t49;
				while t52 != 0 {
					let j = t52.trailing_zeros() as usize;
					t52 &= t52 - 1;
					let t53 = i74be8e1716df262a(l, lid0, splat(u32::MAX), x0, t50[j], x3);
					t51[j] = if t53 { u32::MAX } else { 0 };
				}
				t48 = regs2(t51);
			} else {
				t48 = i54265ec15f3c96b8(l, lid0, t3, x0, t47, x3);
			}
			let t54 = t48 & t3;
			if any(&t54) {
				let t55 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t3, t55, res);
				live = live & !t3;
			}
			let t56 = t3 & live;
			if any(&t56) {
				let t57 = x12 + x13;
				x9 = x9 + t57;
			}
		}
		let t58 = t3 & live;
		let t59 = x10;
		x10 = x10.wrapping_add(1u32);
		t3 = t3 & live;
	}
	if any(&live) {
		let t60 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t60, res);
		return res;
	}
	res
}

/// `clif_bloom_may`.
pub(super) unsafe fn idd8e6923d9c78178(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u64) -> u32 {
	let mut x3: u32 = 0;
	let mut x4: u64 = 0;
	let mut x5: u64 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u8 = 0;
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
	let mut x22: u64 = 0;
	let mut x23: u64 = 0;
	let mut x24: u64 = 0;
	let mut x25: u8 = 0;
	let mut x26: u32 = 0;
	let mut x27: u32 = 0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = 0u32;
	x4 = 0u64;
	x5 = 0u64;
	x6 = 0u32;
	x3 = x1;
	x4 = x2;
	x7 = (x0.wrapping_add((x3.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
	x5 = x7 as u64;
	x8 = (x5 == 0u64) as u8;
	if ((((x8) as i32)) != (0i32)) {
		x9 = 1u32;
		x10 = x9;
		x6 = x10;
	} else {
		x11 = x4.wrapping_shr(32u64 as u32) as u32;
		x12 = (x5 as u32).wrapping_add(18446744073709551615u64 as u32);
		x13 = x11 & x12;
		x14 = (x0.wrapping_add((x3 as u64) as usize) as *const u32).read_unaligned();
		x15 = (x14 as i32) as u32;
		x16 = x3.wrapping_add(0u32);
		x17 = x16 & (18446744073709551608u64 as u32);
		x18 = x15.wrapping_mul(8u32);
		x19 = x17.wrapping_add(x18);
		let t0: u32;
		if ((3u32) < (32u32)) {
			t0 = x13.wrapping_shl(3u32 as u32);
		} else {
			t0 = 0u32;
		}
		x20 = t0;
		x21 = x19.wrapping_add(x20);
		x22 = (x0.wrapping_add((x21 as u64) as usize) as *const u64).read_unaligned();
		x23 = ibbfc0a44cf8a69a5(l, lid0, live, x0, x3, x4);
		x24 = x22 & x23;
		x25 = (x24 == x23) as u8;
		x26 = 1u32;
		x27 = 0u32;
		let t1: u32;
		if ((((x25) as i32)) != (0i32)) {
			t1 = x26;
		} else {
			t1 = x27;
		}
		x28 = t1;
		x29 = x28;
		x6 = x29;
	}
	res = x6;
	return res;
}

/// `clif_f16_length`.
#[inline]
pub(super) unsafe fn idda3c8c8c13610b5(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i7403ab9df5a606ff(l, lid0, live, x0, x1, 2u32, x2);
	res = lo(t0);
	return res;
}

/// `wv_adder`.
pub(super) unsafe fn idda477fe00a1b0cf(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i5360d3009e6c665d(l, lid0, live, x0, x1);
	x3 = (x0.wrapping_add((t0.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
	x4 = 0u32;
	't1: loop {
		if !(x4 <= x3) { break; }
		x5 = i8b4ab68150035ed2(l, lid0, live, x0, x1, x4);
		let t2 = ia8c1ceacce0f0c69(l, lid0, live, x0, x5);
		if ((t2) == (x2)) {
			res = x5;
			return res;
		}
		let t3 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	res = 4294967295u32;
	return res;
}

/// `wn_laid`.
#[inline]
pub(super) unsafe fn iddb77c66202fc943(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(352usize) as *const u64).read_unaligned() != 0u64;
	return res;
}

/// `rr_counted`.
pub(super) unsafe fn ide0b91f5240ed81a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i19c8965c019fef68(l, lid0, live, x0, x1);
	let t1 = !t0;
	let t2 = live & t1;
	let mut t3: R<2> = t1;
	if any(&t2) {
		let t4: R<2>;
		let t5 = bits(&t2);
		if t5.count_ones() <= 2 {
			let mut t6 = [0u32; 8];
			let mut t7 = t5;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = ie30197174507ac87(l, lid0, splat(u32::MAX), x0, x1);
				t6[j] = vgetq_lane_u32::<0>(t8[0]);
			}
			t4 = regs2(t6);
		} else {
			t4 = ie30197174507ac87(l, lid0, t2, x0, x1);
		}
		let t9 = splat(51u32);
		let t10 = clt_r(t4, t9);
		t3 = bsl_r(t2, t10, t3);
	}
	res = t3;
	return res;
}

/// `phase_sketch`.
pub(super) unsafe fn ide0d18340ee88087(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32, x5: u32, arg8: *const u8, arg8_x7: *const u8, arg5: *const u8) {
    let a0: u32 = (x0.wrapping_add(40usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: *const u8 = core::ptr::null();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x18: u32 = 0;
	let mut x17 = Z2;
	let mut live = splat(u32::MAX);
	x9 = x2.wrapping_add(((383u32 & (!63u32)) as u64) as usize).wrapping_add((x3.wrapping_mul(84352u32) as u64) as usize);
	x10 = 0u64 as u64 as usize as *const u8;
	x11 = 4294967295u32;
	x12 = 0u32;
	if ((a0) != (4294967295u32)) {
		x10 = if760e5411abc21d8(l, lid0, splat(u32::MAX), a1, a0);
		x13 = (x10.wrapping_add(336usize) as *const u64).read_unaligned() as u32;
		x14 = ie0ed307f4b175115(l, lid0, splat(u32::MAX), x10, x13.wrapping_add(216u32), 1u32);
		let t0 = i73dce52077d13813(l, lid0, splat(u32::MAX), x10, x13.wrapping_add(216u32));
		let mut t1: bool = t0 > 8u32.wrapping_mul(x3);
		if t1 {
			let t2 = i73dce52077d13813(l, lid0, splat(u32::MAX), x10, x14.wrapping_add(8u32.wrapping_mul(x3)));
			t1 = t2 > 0u32;
		}
		if t1 {
			x11 = ie0ed307f4b175115(l, lid0, splat(u32::MAX), x10, x14.wrapping_add(8u32.wrapping_mul(x3)), 1u32);
			let t3 = i73dce52077d13813(l, lid0, splat(u32::MAX), x10, x14.wrapping_add(8u32.wrapping_mul(x3)));
			x12 = x11.wrapping_add(t3);
		}
	}
	if ((x11) != (4294967295u32)) {
		i8658ba6f8ff7fb00(l, lid0, x9, x10, x11, x12, x4, x5);
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x15 = ib9507f17ac7b4be4(l, lid0, splat(u32::MAX), x1);
	x16 = ieae8c45a690e4b58(l, lid0, splat(u32::MAX), x1);
	if (((x4) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 7))) {
	} else {
		let t4 = iota(x4);
		let t5 = Z2;
		let t6 = ceq_r(t4, t5);
		let t7 = live & t6;
		{
			let t8 = bits(&t7);
			let mut t9 = t8;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				iea1a89895a6ffe6b(l, lid0, x9);
			}
			let mut t10 = splat(if x11 != 4294967295u32 { u32::MAX } else { 0 });
			if (((x11) != (4294967295u32))) {
				let t11: R<2>;
				let t12 = bits(&t7);
				let mut t13 = [0u32; 8];
				let mut t14 = t12;
				while t14 != 0 {
					let j = t14.trailing_zeros() as usize;
					t14 &= t14 - 1;
					let t15 = iab593072f32645aa(l, lid0, x9, x10, x11, x12);
					t13[j] = if t15 { u32::MAX } else { 0 };
				}
				t11 = regs2(t13);
				t10 = !t11;
			}
			let t16 = t10 & t7;
			if any(&t16) {
				let t17 = bits(&t7);
				let mut t18 = t17;
				while t18 != 0 {
					let j = t18.trailing_zeros() as usize;
					t18 &= t18 - 1;
					iea1a89895a6ffe6b(l, lid0, x9);
				}
			}
		}
	}
	i33c4e8cd5e2c45f5(l, lid0, splat(u32::MAX));
	let t19 = i120d37b0b793a85f(l, lid0, splat(u32::MAX), x0, x1);
	if44555444829f1a3(l, lid0, x9, t19.as_ptr(), x3, x4, x5, arg8);
	if2b871112ce29054(l, lid0, x9, a1, a0, x1, x16, x3, x4, x5, arg8);
	x17 = iee8fcca0b7354292(l, lid0, x9, 0u64 as u64 as usize as *const u8, 0u32, x4, x5, arg8);
	if (((x4) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 7))) {
	} else {
		let t20 = iota(x4);
		let t21 = Z2;
		let t22 = ceq_r(t20, t21);
		let t23 = live & t22;
		{
			let t24 = splat(8u32);
			let t25 = i9768c76b245be2e4(l, lid0, t23, arg5, 1u32, x17, t24);
			let t26 = bits(&t23);
			if t26 != 0 {
			    let j = 31 - t26.leading_zeros() as usize;
			    (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t25)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x18 = (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	if ((x18) == (4294967295u32)) {
		return;
	}
	let t27 = iee8fcca0b7354292(l, lid0, x9, x1, x18, x4, x5, arg8);
	if (((x4) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 7))) {
	} else {
		let t28 = iota(x4);
		let t29 = Z2;
		let t30 = ceq_r(t28, t29);
		let t31 = live & t30;
		{
			let t32: R<2>;
			let t33 = bits(&t31);
			let mut t34 = [0u32; 8];
			let mut t35 = t33;
			while t35 != 0 {
				let j = t35.trailing_zeros() as usize;
				t35 &= t35 - 1;
				let t36 = ie0ed307f4b175115(l, lid0, splat(u32::MAX), x1, x15.wrapping_add(216u32), 1u32);
				t34[j] = t36;
			}
			t32 = regs2(t34);
			let t37 = splat(8u32.wrapping_mul(x3));
			let t38 = t32 + t37;
			let t39 = bits(&t31);
			let t40 = words2(t38);
			let t41 = words2(x17);
			let mut t42 = t39;
			while t42 != 0 {
				let j = t42.trailing_zeros() as usize;
				t42 &= t42 - 1;
				i44cba45c1a449cc7(l, lid0, splat(u32::MAX), x1, t40[j], x18, t41[j], 1u32);
			}
		}
	}
}

/// `ord_place`.
pub(super) unsafe fn ide0d4114c2118a8c(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32, x5: u32) -> R<2> {
	let mut x6: u32 = 0;
	let [mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15] = [Z2; 9];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x6 = x4.wrapping_mul(16u32);
	let t0 = iota(x5);
	let t1 = splat(x6);
	let mut t2x = [0u32; 8];
	let mut t2y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t2x.as_mut_ptr().add(4 * r), t0[r]); vst1q_u32(t2y.as_mut_ptr().add(4 * r), t1[r]); }
	for j in 0..8 { t2x[j] = (t2x[j] as u32).checked_div(t2y[j] as u32).unwrap_or(0) as u32; }
	let t3: R<2> = R([vld1q_u32(t2x.as_ptr().add(0)), vld1q_u32(t2x.as_ptr().add(4))]);
	let t4 = splat(x6);
	x7 = t3 * t4;
	let t5 = splat(x4);
	let mut t6x = [0u32; 8];
	let mut t6y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t6x.as_mut_ptr().add(4 * r), t0[r]); vst1q_u32(t6y.as_mut_ptr().add(4 * r), t5[r]); }
	for j in 0..8 { t6x[j] = (t6x[j] as u32).checked_div(t6y[j] as u32).unwrap_or(0) as u32; }
	let t7: R<2> = R([vld1q_u32(t6x.as_ptr().add(0)), vld1q_u32(t6x.as_ptr().add(4))]);
	let t8 = splat(x4);
	x8 = t7 * t8;
	let t9: R<2>;
	if (4u32) == 4u32 && ((x5.wrapping_mul(4u32).wrapping_add(x2)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
		let t10 = (x1 as *const u8).add((x5.wrapping_mul(4u32).wrapping_add(x2) as usize) * 1);
		t9 = R(core::array::from_fn(|r| vld1q_u32((t10 as *const u32).add(4 * r))));
	} else {
		let mut t11 = Z2;
		if ((x5.wrapping_mul(4u32).wrapping_add(x2)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
			let t12 = (x1 as *const u8).add((x5.wrapping_mul(4u32).wrapping_add(x2) as usize) * 1);
			let t13 = (4u32 as usize) * 1;
			t11 = ldj_u32(|j| t12.add(j * t13) as *const u8);
		} else {
			let t14: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x5.wrapping_mul(4u32).wrapping_add(x2)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
			let t15 = ix_on(live, t14);
			t11 = ld_u32(x1 as *const u8, t15, 1);
		}
		t9 = t11;
	}
	x9 = t9;
	let t16 = t0 - x8;
	x10 = x7 + t16;
	let t17 = splat(x3);
	let t18 = t17 - x7;
	let t19 = splat(x6);
	let t20 = clt_r(t18, t19);
	let mut t21 = Z2;
	let t22 = live & t20;
	let t23 = live & !t20;
	{
		let t24 = splat(x3);
		t21 = bsl_r(t22, t24, t21);
	}
	{
		let t25 = splat(x6);
		let t26 = x7 + t25;
		t21 = bsl_r(t23, t26, t21);
	}
	x11 = t21;
	x12 = x7;
	let mut t27 = live;
	loop {
		let t28 = clt_r(x12, x11);
		t27 = t27 & t28;
		if !any(&t27) { break; }
		let mut t29 = Z2;
		let t30 = ceq_r(x12, x8);
		let t31 = t27 & t30;
		if any(&t31) {
			t29 = t29 | t31;
		}
		let t32: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t27[r], live[r]), t29[r])));
		if any(&t32) {
			x13 = x12;
			let t33 = x11 - x12;
			let t34 = splat(x4);
			let t35 = clt_r(t33, t34);
			let mut t36 = Z2;
			let t37 = t32 & t35;
			let t38 = t32 & !t35;
			{
				t36 = bsl_r(t37, x11, t36);
			}
			{
				let t39 = splat(x4);
				let t40 = x12 + t39;
				t36 = bsl_r(t38, t40, t36);
			}
			x14 = t36;
			let mut t41 = t32;
			loop {
				let t42 = clt_r(x13, x14);
				t41 = t41 & t42;
				if !any(&t41) { break; }
				let t43 = x13 + x14;
				x15 = R(core::array::from_fn(|r| vshlq_u32(t43[r], vdupq_n_s32(-1))));
				let t44 = splat(4u32);
				let t45 = t44 * x15;
				let t46 = splat(x2);
				let t47 = t46 + t45;
				let t48 = ix_on(t41, t47);
				let t49 = ld_u32(x1 as *const u8, t48, 1);
				let t50 = i4826cab66bce2f14(l, lid0, t41, x0, t49, x9);
				let t51 = t41 & t50;
				{
					let t52 = splat(1u32);
					let t53 = x15 + t52;
					x13 = bsl_r(t51, t53, x13);
				}
				let t54 = t41 & !t50;
				{
					x14 = bsl_r(t54, x15, x14);
				}
			}
			let t55 = x13 - x12;
			let t56 = x10 + t55;
			x10 = bsl_r(t32, t56, x10);
		}
		let t57 = t27 & live;
		let t58 = splat(x4);
		let t59 = x12 + t58;
		x12 = bsl_r(t57, t59, x12);
	}
	res = x10;
	return res;
}

/// `packed_get`.
pub(super) unsafe fn ide535b85c8040910(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<4> {
	let mut x6 = Z2;
	let [mut x3, mut x4, mut x5, mut x7] = [Z4; 4];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x3 = i22ce7e368ed25e52(l, lid0, live, x0, x2);
	let t0 = addrs_w(x3, live);
	let t1 = x3 + splat64(4u64);
	let t2: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(4u64 as u64 as usize));
	let t3 = ldj_u32(|j| (t2[j] as *const u8) as *const u8);
	let t4 = Z2;
	let t5 = ceq_r(t3, t4);
	let t6 = t5 & live;
	if any(&t6) {
		res = icf7fba870d0e9c63(l, lid0, live, x3, x1);
		return res;
	}
	let t7 = i22ce7e368ed25e52(l, lid0, live, x0, t4);
	x4 = icf7fba870d0e9c63(l, lid0, live, t7, x1);
	let t8 = x3 + splat64(8u64);
	let t9: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(8u64 as u64 as usize));
	x5 = i1f97cc149e811899(l, lid0, live, t8, x1);
	let t10 = x3 + splat64(0u64);
	let t11: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(0u64 as u64 as usize));
	x6 = ldj_u32(|j| (t11[j] as *const u8) as *const u8);
	let t12 = ceq_r(x6, t4);
	let t13 = t12 & live;
	if any(&t13) {
		res = x5 + x4;
		return res;
	}
	let t14 = x3 + splat64(72u64);
	let t15: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(72u64 as u64 as usize));
	let t16 = i1f97cc149e811899(l, lid0, live, t14, x1);
	let t17: R<2> = lo(x6);
	let t18 = shlv64(splat64(1i64 as u64), t17);
	let t19 = t18 - splat64(1i64 as u64);
	let t20 = x4 & t19;
	x7 = t16 + t20;
	let t21: R<2> = lo(x6);
	let t22 = sarv64(x4, t21);
	let t23 = x5 + t22;
	let t24: R<2> = lo(x6);
	let t25 = shlv64(t23, t24);
	res = t25 | x7;
	return res;
}

/// `k0_text`.
#[inline]
pub(super) unsafe fn ide7203f96e6b3b64(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 36], x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = i6e8d8feb772a9430(l, lid0, live, &mut (*x0), x1);
	res = cat_w(lo(t0), Z2);
	return res;
}

/// `clif_t_hop`.
pub(super) unsafe fn ide7e1b53531ad047(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 31], x2: R<2>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x2 + x3;
	let t1 = splat(1u32);
	let t2 = x2 + t1;
	let t3 = i5e81ecd502428075(l, lid0, live, t0, t2);
	let t4 = (4u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize;
	let t5 = if09668606600aa7b(l, lid0, live, t3, *((*x1)[t4 / 8].as_mut_ptr().add((t4 % 8 / 4) * 2) as *mut R<2>));
	let t6 = x2 + t1;
	res = i5e81ecd502428075(l, lid0, live, t5, t6);
	return res;
}

/// `probe_cmp`.
pub(super) unsafe fn idebf8c16cad4443a(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>, x3: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let [mut x5, mut x6] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x4);
		let t2 = clt_r(t1, x3);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3: R<2>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let t5 = words4(x0);
			let mut t6 = [0u32; 8];
			let mut t7 = t4;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), ((t5[8 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, x4);
				t6[j] = t8;
			}
			t3 = regs2(t6);
		} else {
			let t9 = splat(x4);
			t3 = icf0024cbfeca44f8(l, lid0, t0, x0, t9);
		}
		x5 = ibf8fc4f6b8ebd9bd(l, lid0, t0, x1, x2, t3);
		let t10: R<4>;
		let t11 = bits(&t0);
		if t11.count_ones() <= 2 {
			let t12 = words4(x0);
			let mut t13 = [0u32; 16];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = ic0ae91276da04f33(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, x4);
				let t16: u64 = t15 as u64;
				t13[j] = t16 as u32;
				t13[8 + j] = (t16 >> 32) as u32;
			}
			t10 = regs4(t13);
		} else {
			t10 = i67f0783701390ef3(l, lid0, t0, x0, x4);
		}
		x6 = t10;
		let t17 = ne64(x5, x6);
		let t18 = t0 & t17;
		{
			let t19 = lt64s(x5, x6);
			let mut t20 = Z2;
			let t21 = t18 & t19;
			let t22 = t18 & !t19;
			{
				let t23 = splat((-1i32) as u32);
				t20 = bsl_r(t21, t23, t20);
			}
			{
				let t24 = splat(1i32 as u32);
				t20 = bsl_r(t22, t24, t20);
			}
			res = bsl_r(t18, t20, res);
			live = live & !t18;
		}
		let t25 = t0 & live;
		let t26 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t27 = splat(0i32 as u32);
		res = bsl_r(live, t27, res);
		live = live & !live;
	}
	res
}

/// `merge_place_items_n`.
pub(super) unsafe fn idf08c8b3e2370b07(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x6_44: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = idd32b09375fe1f49(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	x6_44 = (t0.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, x6_44);
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		t4 = (t2.as_ptr().wrapping_add(12usize) as *const u32).read_unaligned();
	}
	res = t4;
	return res;
}

/// `is_delta`.
pub(super) unsafe fn idf1bf0d3e4699a50(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(328u64);
	let t1 = lda_u32(t0, live);
	let t2 = splat(810440018u32);
	res = ceq_r(t1, t2);
	return res;
}

/// `state_get`.
#[inline]
pub(super) unsafe fn idf479d7f8e343e6f(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = ifc56bd0ba8570b03(l, lid0, live, x0, x1, x2);
	let t1 = i73e42819266dde6d(l, lid0, live, x0, t0);
	res = i984a72e320e63482(l, lid0, live, t1.as_ptr(), x2, x3);
	return res;
}

/// `rr_text`.
pub(super) unsafe fn idf55733aee3d587a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> [[u8; 24]; 8] {
	let mut x2_0: *const u8 = core::ptr::null();
	let mut x2_16: bool = false;
	let mut x2_17: u8 = 0;
	let mut x2_18: u16 = 0;
	let mut x2_20: u32 = 0;
	let [mut x2_8, mut x2_12] = [Z2; 2];
	let mut live = k;
	let mut res: [[u8; 24]; 8] = [[0u8; 24]; 8];
	if !any(&live) { return res; }
	x2_0 = 0usize as *const u8;
	let t0 = Z2;
	x2_8 = t0;
	x2_12 = t0;
	x2_16 = false;
	x2_17 = 0u8;
	x2_18 = 0u16;
	x2_20 = 0u32;
	x2_0 = (x0 as *const *const u8).read_unaligned();
	x2_8 = ia509dae4e5390207(l, lid0, live, (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(40usize), x1);
	x2_12 = i311ec5eee0046483(l, lid0, live, (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(40usize), x1);
	x2_16 = 0i32 != 0;
	let mut t1 = [[0u8; 24]; 8];
	let t2 = words2(x2_8);
	let t3 = words2(x2_12);
	for j in 0..8 { (t1[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x2_0); (t1[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t2[j]); (t1[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t3[j]); (t1[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x2_16); (t1[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x2_17); (t1[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x2_18); (t1[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); }
	for j in 0..8 { { res[j] = (((t1.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `wv_gfind`.
#[inline(never)]
pub(super) unsafe fn idf6da57a1e0276b9(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: *const u8, x8: R<2>, x9: R<2>, x10: R<2>, x11: R<2>, x12: u32, x13: u32) -> R<2> {
	let mut x14: u32 = 0;
	let mut x16: u32 = 0;
	let [mut x15, mut x17] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x14 = (x7.wrapping_add(328usize) as *const u32).read_unaligned().wrapping_sub(1u32);
	let t0 = ic03df9cf62d37203(l, lid0, live, arg0, x1, x2, x3, x4, x5, x6, x8, x9, x10, x11);
	let t1 = splat(x14);
	x15 = t0 & t1;
	x16 = 0u32;
	let mut t2 = live;
	loop {
		let t3 = splat(if x16 <= x14 { u32::MAX } else { 0 });
		t2 = t2 & t3;
		if !any(&t2) { break; }
		let t4: R<2>;
		let t5 = bits(&t2);
		if t5.count_ones() <= 2 {
			let t6 = words2(x15);
			let mut t7 = [0u32; 8];
			let mut t8 = t5;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i8822c234cfc1ffca(l, lid0, splat(u32::MAX), x7, t6[j], 0u32);
				t7[j] = t9;
			}
			t4 = regs2(t7);
		} else {
			t4 = i31d303d93b7d97e8(l, lid0, t2, x7, x15, 0u32);
		}
		let t10 = ix_on(t2, t4);
		x17 = ld_u32(x7 as *const u8, t10, 1);
		let t11 = Z2;
		let t12 = ceq_r(x17, t11);
		let t13 = t2 & t12;
		{
			let t14 = splat(4294967295u32);
			res = bsl_r(t13, t14, res);
			live = live & !t13;
		}
		let t15 = t2 & live;
		if any(&t15) {
			let t16 = splat(1u32);
			let t17 = x17 - t16;
			let t18 = i3d88a71b54e70485(l, lid0, t15, arg0, x1, x2, x3, x4, x5, x6, x8, x9, x10, x11, t17, x12, x13);
			let t19 = t15 & t18;
			{
				res = bsl_r(t19, x15, res);
				live = live & !t19;
			}
			let t20 = t15 & live;
			if any(&t20) {
				let t21 = x15 + t16;
				let t22 = splat(x14);
				x15 = t21 & t22;
			}
		}
		let t23 = t2 & live;
		let t24 = x16;
		x16 = x16.wrapping_add(1u32);
		t2 = t2 & live;
	}
	if any(&live) {
		let t25 = splat(4294967295u32);
		res = bsl_r(live, t25, res);
		live = live & !live;
	}
	res
}

/// `ch_item_head`.
#[inline]
pub(super) unsafe fn idf71b49ab0a8f5b6(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(((x0.wrapping_add((x1.wrapping_add(4u32.wrapping_mul((x0.wrapping_add((2560u32.wrapping_add(24u32.wrapping_mul(x2)) as u64) as usize) as *const u32).read_unaligned())) as u64) as usize) as *const u32).read_unaligned().wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `named_blocks_named_blocks_inner`.
pub(super) unsafe fn idf7bdbdf44e09a65(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x24 = [[0u8; 12]; 8];
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x31: u32 = 0;
	let mut x15_0: u64 = 0;
	let mut x15_8: u32 = 0;
	let mut x15_12: u32 = 0;
	let mut x15_16: u32 = 0;
	let mut x15_20: u32 = 0;
	let mut x15_24: u32 = 0;
	let mut x15_28: u32 = 0;
	let mut x15_32: u32 = 0;
	let mut x15_36: u32 = 0;
	let [mut x19, mut x20, mut x25, mut x26, mut x27, mut x28, mut x32, mut x29_0, mut x30_0, mut x29_4, mut x30_4] = [Z2; 11];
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
		let t1 = Z2;
		let t2 = ceq_r(t0, t1);
		let t3 = live & t2;
		{
			let mut t4 = splat(if x13 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x13) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t5: R<2>;
				let t6 = bits(&t3);
				let mut t7 = [0u32; 8];
				let mut t8 = t6;
				while t8 != 0 {
					let j = t8.trailing_zeros() as usize;
					t8 &= t8 - 1;
					let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
					t7[j] = if t9 { u32::MAX } else { 0 };
				}
				t5 = regs2(t7);
				t4 = t5;
			}
			let mut t10 = Z2;
			let t11 = t3 & t4;
			let t12 = t3 & !t4;
			{
				let t13 = splat(1u32);
				t10 = bsl_r(t11, t13, t10);
			}
			{
				t10 = bsl_r(t12, t1, t10);
			}
			let t14 = bits(&t3);
			if t14 != 0 {
			    let j = 31 - t14.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t10)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	x15_0 = (arg2 as *const u64).read_unaligned();
	x15_8 = (arg2.wrapping_add(8) as *const u32).read_unaligned();
	x15_12 = (arg2.wrapping_add(12) as *const u32).read_unaligned();
	x15_16 = (arg2.wrapping_add(16) as *const u32).read_unaligned();
	x15_20 = (arg2.wrapping_add(20) as *const u32).read_unaligned();
	x15_24 = (arg2.wrapping_add(24) as *const u32).read_unaligned();
	x15_28 = (arg2.wrapping_add(28) as *const u32).read_unaligned();
	x15_32 = (arg2.wrapping_add(32) as *const u32).read_unaligned();
	x15_36 = (arg2.wrapping_add(36) as *const u32).read_unaligned();
	x16 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = x15_0 as u32;
	let t15 = Z2;
	x19 = t15;
	x20 = t15;
	x21 = 0u32;
	x22 = ic456bd3858f50895(l, lid0, splat(u32::MAX), arg0, x18);
	loop {
		if !(x21 < x22) { break; }
		x23 = x9.wrapping_add(x21);
		for j in 0..8 { { core::ptr::write_bytes(((x24.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(12)) as *mut u8, 0, 12); } }
		let t16 = iota(0u32);
		let t17 = words2(t16);
		stjf_u32(t15, |j| ((x24.as_mut_ptr() as *const u8) as *mut u8).add(t17[j] as usize * 12));
		let t18 = words2(t16);
		stjf_u32(t15, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u8).add(t18[j] as usize * 12));
		let t19 = words2(t16);
		stjf_u32(t15, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t19[j] as usize * 12));
		x25 = t15;
		let t20 = iota(x23);
		let t21 = splat(x22);
		let t22 = clt_r(t20, t21);
		let mut t23: R<2> = t22;
		if any(&t22) {
			let t24 = splat64(arg0 as usize as u64);
			let t25 = splat(x18);
			let t26 = ifb4fe82a4a368ba3(l, lid0, t22, t24, t25, t20);
			t23 = bsl_r(t22, t26, t23);
		}
		x26 = t23;
		if any(&x26) {
			let mut t27 = [0u8; 40];
			(t27.as_mut_ptr().add(0) as *mut u64).write_unaligned(x15_0);
			(t27.as_mut_ptr().add(8) as *mut u32).write_unaligned(x15_8);
			(t27.as_mut_ptr().add(12) as *mut u32).write_unaligned(x15_12);
			(t27.as_mut_ptr().add(16) as *mut u32).write_unaligned(x15_16);
			(t27.as_mut_ptr().add(20) as *mut u32).write_unaligned(x15_20);
			(t27.as_mut_ptr().add(24) as *mut u32).write_unaligned(x15_24);
			(t27.as_mut_ptr().add(28) as *mut u32).write_unaligned(x15_28);
			(t27.as_mut_ptr().add(32) as *mut u32).write_unaligned(x15_32);
			(t27.as_mut_ptr().add(36) as *mut u32).write_unaligned(x15_36);
			let t28 = i87d009964d13ed11(l, lid0, x26, arg0, t27.as_ptr(), t20, x24.as_mut_ptr() as *const u8, 0u32);
			x25 = bsl_r(x26, t28, x25);
		}
		let t29 = splat(1u32);
		let t30 = x25 & t29;
		let t31: R<2> = R(core::array::from_fn(|r| vshlq_u32(x25[r], vnegq_s32(vdupq_n_s32((1u32 & 31) as i32)))));
		let t32 = t31 & t29;
		let t33 = t30 + t32;
		let t34: R<2> = R(core::array::from_fn(|r| vshlq_u32(x25[r], vnegq_s32(vdupq_n_s32((2u32 & 31) as i32)))));
		let t35 = t34 & t29;
		x27 = t33 + t35;
		let t36 = splat(3u32);
		let t37 = x25 & t36;
		let t38 = cne_r(t37, t36);
		x28 = x26 & t38;
		let t39 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), x27, x9, x10, arg8);
		x29_0 = ld_u32((t39.as_ptr() as *const u8) as *const u8, t16, 8);
		x29_4 = ld_u32((t39.as_ptr() as *const u8).wrapping_add(4) as *const u8, t16, 8);
		let mut t40 = Z2;
		let t41 = !x28;
		{
			t40 = bsl_r(x28, t29, t40);
		}
		{
			t40 = bsl_r(t41, t15, t40);
		}
		let t42 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), t40, x9, x10, arg8);
		x30_0 = ld_u32((t42.as_ptr() as *const u8) as *const u8, t16, 8);
		x30_4 = ld_u32((t42.as_ptr() as *const u8).wrapping_add(4) as *const u8, t16, 8);
		x31 = 0u32;
		x32 = t15;
		loop {
			if !(x31 < 3u32) { break; }
			let t43: R<2> = R(core::array::from_fn(|r| vshlq_u32(x25[r], vnegq_s32(vdupq_n_s32((x31 & 31) as i32)))));
			let t44 = t43 & t29;
			let t45 = cne_r(t44, t15);
			if any(&t45) {
				let t46 = x19 + x29_0;
				let t47 = x32;
				x32 = x32 - t45;
				let t48 = t46 + t47;
				let t49 = ix_on(t45, t16);
				let t50 = ld_u32((x24.as_mut_ptr() as *const u8).wrapping_add((x31 as u64).wrapping_mul(4u64) as usize) as *const u8, t49, 12);
				let t51 = bits(&t45);
				if t51.count_ones() <= 2 {
					let t52 = words2(t48);
					let t53 = words2(t50);
					let mut t54 = t51;
					while t54 != 0 {
						let j = t54.trailing_zeros() as usize;
						t54 &= t54 - 1;
						i48e67b186993ebd1(l, lid0, splat(u32::MAX), x16, t52[j], ((t53[j] as usize).wrapping_mul(1) as u64) as i64);
					}
				} else {
					let t55 = cat_w(lo(t50), Z2);
					i4ffaa5eee5fc2c74(l, lid0, t45, x16, t48, t55);
				}
			}
			let t56 = x31;
			x31 = x31.wrapping_add(1u32);
		}
		if any(&x28) {
			let t57 = x20 + x30_0;
			let t58 = splat64(arg0 as usize as u64);
			let t59 = splat(x18);
			let t60 = splat(x15_20);
			let t61 = ib22974c45b223b2c(l, lid0, x28, t58, t59, t20, t60);
			let t62 = bits(&x28);
			if t62.count_ones() <= 2 {
				let t63 = words2(t57);
				let t64 = words4(t61);
				let mut t65 = t62;
				while t65 != 0 {
					let j = t65.trailing_zeros() as usize;
					t65 &= t65 - 1;
					i48e67b186993ebd1(l, lid0, splat(u32::MAX), x17, t63[j], ((t64[8 + j] as u64) << 32 | t64[j] as u64) as i64);
				}
			} else {
				i4ffaa5eee5fc2c74(l, lid0, x28, x17, t57, t61);
			}
		}
		x19 = x19 + x29_4;
		x20 = x20 + x30_4;
		x21 = x21.wrapping_add(x10);
	}
	i33c4e8cd5e2c45f5(l, lid0, splat(u32::MAX));
	let t66 = i907c2facb54ef97c(l, lid0, x16, x19, x9, x10, arg8);
	let t67 = i907c2facb54ef97c(l, lid0, x17, x20, x9, x10, arg8);
}

/// `desc_row`.
pub(super) unsafe fn idfa1a83c27d7ed48(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> *const u8 {
	let mut x2: u32 = 0;
	let mut x3: *const u8 = core::ptr::null();
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	x2 = (x0 as *const u32).read_unaligned();
	x3 = x0.wrapping_add(8usize);
	x4 = 0u32;
	x5 = x2;
	loop {
		if !(x4 < x5) { break; }
		x6 = x4.wrapping_add(x5).checked_div(2u32).unwrap_or(0);
		if (((x3.wrapping_add((((x6) as u64)).wrapping_mul(32u64) as usize) as *const u32).read_unaligned()) < (x1)) {
			x4 = x6.wrapping_add(1u32);
		} else {
			x5 = x6;
		}
	}
	let mut t0: bool = x4 < x2;
	if t0 {
		t0 = (x3.wrapping_add((x4 as u64).wrapping_mul(32u64) as usize) as *const u32).read_unaligned() == x1;
	}
	let t1: *const u8;
	if t0 {
		t1 = x3.wrapping_add((x4 as u64).wrapping_mul(32u64) as usize);
	} else {
		t1 = 0u64 as u64 as usize as *const u8;
	}
	res = t1;
	return res;
}

/// `merge_header_items_n`.
#[inline]
pub(super) unsafe fn idfc176ee4725f05b(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `order_seal_items_n`.
pub(super) unsafe fn idfc1a3d9a1232958(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: *const u8 = core::ptr::null();
	let mut x6_136: bool = false;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i8ad9f81663debd9f(l, lid0, live, arg0, x1, x2);
	x6_136 = (t0.as_ptr().wrapping_add(136) as *const bool).read_unaligned();
	x7 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t1: u32;
	if x6_136 {
		t1 = 0u32;
	} else {
		t1 = 1u32;
	}
	res = t1;
	return res;
}

/// `text_next`.
pub(super) unsafe fn idfd99ab8a85b85a5(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: &mut R<2>, x2: &mut R<2>) -> R<2> {
    let a0: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a2: bool = (x0.wrapping_add(16usize) as *const bool).read_unaligned();
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(a0);
	let t1 = cge_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t0);
	let t2 = live & t1;
	{
		let t3 = Z2;
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
		let t5 = splat(1u32);
		let t6 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] + t5;
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, t6, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
		let t7 = ix_on(live, t4);
		x3 = ld_u8(a1 as *const u8, t7, 1);
		let t8 = splat(92u32);
		let t9 = cne_r(x3, t8);
		let t10: R<2> = R(core::array::from_fn(|r| vorrq_u32(vdupq_n_u32(if !a2 { u32::MAX } else { 0 }), t9[r])));
		let t11 = live & t10;
		if any(&t11) {
			let t12 = splat(128u32);
			let t13 = clt_r(x3, t12);
			let mut t14 = Z2;
			let t15 = t11 & t13;
			let t16 = t11 & !t13;
			{
				t14 = bsl_r(t15, t5, t14);
			}
			{
				let t17 = splat(224u32);
				let t18 = clt_r(x3, t17);
				let mut t19 = Z2;
				let t20 = t16 & t18;
				let t21 = t16 & !t18;
				{
					let t22 = splat(2u32);
					t19 = bsl_r(t20, t22, t19);
				}
				{
					let t23 = splat(240u32);
					let t24 = clt_r(x3, t23);
					let mut t25 = Z2;
					let t26 = t21 & t24;
					let t27 = t21 & !t24;
					{
						let t28 = splat(3u32);
						t25 = bsl_r(t26, t28, t25);
					}
					{
						let t29 = splat(4u32);
						t25 = bsl_r(t27, t29, t25);
					}
					t19 = bsl_r(t21, t25, t19);
				}
				t14 = bsl_r(t16, t19, t14);
			}
			x4 = t14;
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(t11, x3, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
			x5 = 1u32;
			let mut t30 = t11;
			loop {
				let t31 = splat(x5);
				let t32 = clt_r(t31, x4);
				let t33 = clt_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t0);
				let t34 = t32 & t33;
				t30 = t30 & t34;
				if !any(&t30) { break; }
				let t35 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
				let t36 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] + t5;
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t30, t36, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
				let t37 = ix_on(t30, t35);
				let t38 = ld_u8(a1 as *const u8, t37, 1);
				let t39: R<2> = R(core::array::from_fn(|r| vshlq_u32(t38[r], vdupq_n_s32((8u32.wrapping_mul(x5) & 31) as i32))));
				let t40 = (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] | t39;
				(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(t30, t40, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
				let t41 = t30 & live;
				let t42 = x5;
				x5 = x5.wrapping_add(1u32);
			}
			res = bsl_r(t11, x4, res);
			live = live & !t11;
		}
		if any(&live) {
			let t43 = cge_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t0);
			let t44 = live & t43;
			if any(&t44) {
				let t45 = iccbc0c3bac0a0114(l, lid0, t44, t8, &mut (*x2));
				res = bsl_r(t44, t45, res);
				live = live & !t44;
			}
			if any(&live) {
				let t46 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
				let t47 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] + t5;
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, t47, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
				let t48 = ix_on(live, t46);
				x6 = ld_u8(a1 as *const u8, t48, 1);
				let t49 = R([vdupq_n_u32(6), vdupq_n_u32(6)]);
				let t50: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(117u32)), vdupq_n_u32(5), t49[r])));
				let t51: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(114u32)), vdupq_n_u32(4), t50[r])));
				let t52: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(116u32)), vdupq_n_u32(3), t51[r])));
				let t53: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(110u32)), vdupq_n_u32(2), t52[r])));
				let t54: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(92u32)), vdupq_n_u32(1), t53[r])));
				let t55: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(34u32)), Z, t54[r])));
				let t56 = t55;
				't57: {
					let t58: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t56[r], Z))));
					if any(&t58) {
						let t59 = splat(34u32);
						let t60 = iccbc0c3bac0a0114(l, lid0, t58, t59, &mut (*x2));
						res = bsl_r(t58, t60, res);
						live = live & !t58;
					}
					let t61: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t56[r], vdupq_n_u32(1)))));
					if any(&t61) {
						let t62 = iccbc0c3bac0a0114(l, lid0, t61, t8, &mut (*x2));
						res = bsl_r(t61, t62, res);
						live = live & !t61;
					}
					let t63: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t56[r], vdupq_n_u32(2)))));
					if any(&t63) {
						let t64 = splat(10u32);
						let t65 = iccbc0c3bac0a0114(l, lid0, t63, t64, &mut (*x2));
						res = bsl_r(t63, t65, res);
						live = live & !t63;
					}
					let t66: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t56[r], vdupq_n_u32(3)))));
					if any(&t66) {
						let t67 = splat(9u32);
						let t68 = iccbc0c3bac0a0114(l, lid0, t66, t67, &mut (*x2));
						res = bsl_r(t66, t68, res);
						live = live & !t66;
					}
					let t69: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t56[r], vdupq_n_u32(4)))));
					if any(&t69) {
						let t70 = splat(13u32);
						let t71 = iccbc0c3bac0a0114(l, lid0, t69, t70, &mut (*x2));
						res = bsl_r(t69, t71, res);
						live = live & !t69;
					}
					let t72: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t56[r], vdupq_n_u32(5)))));
					if any(&t72) {
						let t73 = id4ed996bcf8583a1(l, lid0, t72, x0, &mut (*x1));
						x7 = bsl_r(t72, t73, x7);
						let t74 = splat(4294967295u32);
						let t75 = ceq_r(x7, t74);
						let mut t76 = Z2;
						let t77 = t72 & t75;
						let t78 = t72 & !t75;
						{
							t76 = bsl_r(t77, t74, t76);
						}
						if any(&t78) {
							let t79 = iccbc0c3bac0a0114(l, lid0, t78, x7, &mut (*x2));
							t76 = bsl_r(t78, t79, t76);
						}
						res = bsl_r(t72, t76, res);
						live = live & !t72;
					}
					let t80: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t56[r], vdupq_n_u32(6)))));
					if any(&t80) {
						let t81 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
						let t82 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] - t5;
						(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t80, t82, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
						let t83 = iccbc0c3bac0a0114(l, lid0, t80, t8, &mut (*x2));
						res = bsl_r(t80, t83, res);
						live = live & !t80;
					}
				}
			}
		}
	}
	res
}

/// `own_live`.
pub(super) unsafe fn idff13c028d62abc8(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3b: *const u8, x3i: u32, x4: R<2>) -> R<2> {
	let mut x7: u32 = 0;
	let mut x6 = Z2;
	let mut x5 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i97aba4e36655b56f(l, lid0, live, x3b, x3i, x4);
	let t1 = !t0;
	let t2 = live & t1;
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		x5 = i3ce62223eb65716c(l, lid0, live, x3b, x3i, x4);
		x6 = x1;
		let mut t4 = live;
		loop {
			let t5 = cne_r(x6, x2);
			t4 = t4 & t5;
			if !any(&t4) { break; }
			let t6 = ib9ad02f920ed03d6(l, lid0, t4, x0, x6);
			let t7 = ib725cf0252bc0c4d(l, lid0, t4, t6.as_ptr(), x3b, x3i, x5, x4);
			let t8 = t4 & t7;
			{
				let t9 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t8, t9, res);
				live = live & !t8;
			}
			let t10 = t4 & live;
			if any(&t10) {
				x6 = splat((t6.as_ptr().wrapping_add(52usize) as *const u32).read_unaligned());
			}
			let t11 = t4 & live;
			t4 = t4 & live;
		}
		if any(&live) {
			let t12 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t12, res);
			live = live & !live;
		}
	}
	res
}

/// `hp_up_far`.
pub(super) unsafe fn idff8e64316dfccf5(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, mut x2: R<2>) {
	let mut x3 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	let mut t0 = live;
	let mut t1 = Z2;
	loop {
		let t2: R<2> = R(core::array::from_fn(|r| vshlq_u32(x2[r], vdupq_n_s32(-1))));
		let t3 = Z2;
		let t4 = cgt_r(t2, t3);
		t0 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t0[r], t1[r]), t4[r])));
		if !any(&t0) { break; }
		let t5: R<2> = R(core::array::from_fn(|r| vshlq_u32(x2[r], vdupq_n_s32(-1))));
		let t6 = splat(1u32);
		let t7 = t5 - t6;
		let t8: R<2> = R(core::array::from_fn(|r| vshlq_u32(t7[r], vdupq_n_s32(-1))));
		let t9 = splat(2u32);
		let t10 = t9 * t8;
		x3 = t10 + t6;
		let t11 = iota(x1i);
		let t12 = ix_on(t0, t11);
		let t13 = ld_u32(x1b.wrapping_add(4u64 as usize) as *const u8, t12, 8);
		let t14 = ix_on(t0, t11);
		let t15 = ld_u32(x1b as *const u8, t14, 8);
		let t16 = splat(8u32);
		let t17 = t16 * x3;
		let t18 = t15 + t17;
		let t19 = ix_on(t0, t18);
		let t20 = ld_u64(x0 as *const u8, t19, 1);
		let t21 = ix_on(t0, t11);
		let t22 = ld_u32(x1b as *const u8, t21, 8);
		let t23 = t16 * x2;
		let t24 = t22 + t23;
		let t25 = ix_on(t0, t24);
		let t26 = ld_u64(x0 as *const u8, t25, 1);
		let t27: R<2>;
		let t28 = bits(&t0);
		if t28.count_ones() <= 2 {
			let t29 = words2(t13);
			let t30 = words4(t20);
			let t31 = words4(t26);
			let mut t32 = [0u32; 8];
			let mut t33 = t28;
			while t33 != 0 {
				let j = t33.trailing_zeros() as usize;
				t33 &= t33 - 1;
				let t34 = i088676441a878bd2(l, lid0, splat(u32::MAX), t29[j], ((t30[8 + j] as u64) << 32 | t30[j] as u64) as i64, ((t31[8 + j] as u64) << 32 | t31[j] as u64) as i64);
				t32[j] = if t34 { u32::MAX } else { 0 };
			}
			t27 = regs2(t32);
		} else {
			t27 = i1a17f54535bbaa2f(l, lid0, t0, t13, t20, t26);
		}
		let t35 = !t27;
		let t36 = t0 & t35;
		if any(&t36) {
			t1 = t1 | t36;
		}
		let t37: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t1[r])));
		if any(&t37) {
			let t38 = bits(&t37);
			if t38.count_ones() <= 2 {
				let t39 = words2(x2);
				let t40 = words2(x3);
				let mut t41 = t38;
				while t41 != 0 {
					let j = t41.trailing_zeros() as usize;
					t41 &= t41 - 1;
					ifdceafa231460336(l, lid0, splat(u32::MAX), x0, (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(8)), t39[j], t40[j]);
				}
			} else {
				i27f3d0f591f912af(l, lid0, t37, x0, x1b, x1i, x2, x3);
			}
			x2 = x3;
		}
	}
}

/// `rel_get`.
#[inline]
pub(super) unsafe fn idffe825b81b7c7dd(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	res = ifb775c7899067a58(l, lid0, live, x0, 0u32, x1, x2, 0u64);
	return res;
}

/// `consolidate_ranges_items_n`.
pub(super) unsafe fn ie002853f2fa487ed(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = idd32b09375fe1f49(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i20fd5c7dce12d036(l, lid0, live, t0.as_ptr());
		let t6 = i506ec0c0a150216d(l, lid0, live, t0.as_ptr());
		let t7 = i506ec0c0a150216d(l, lid0, live, t0.as_ptr());
		let t8 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
		let t9: u32 = (t6.as_ptr() as *const u32).read_unaligned().wrapping_add((t7.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned()).wrapping_mul(t8);
		t4 = i77d0fa05e70b412e(l, lid0, live, t5.wrapping_add(8u32), t9);
	}
	res = t4;
	return res;
}

/// `probe_of`.
pub(super) unsafe fn ie009681555b11072(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: u32, x3: R<4>) -> [[u8; 208]; 8] {
	let mut x4 = [[0u8; 208]; 8];
	let mut live = k;
	let mut res: [[u8; 208]; 8] = [[0u8; 208]; 8];
	if !any(&live) { return res; }
	let t0 = i4adc73ec7020fc0b(l, lid0, live, x0, x1);
	let t1 = words2(live);
	for j in 0..8 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
	let t2 = splat(1u32);
	let t3 = iota(0u32);
	let t4 = words2(t3);
	stj_u32(live, t2, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(136u64 as usize) as *mut u8).add(t4[j] as usize * 208));
	let t5 = splat64(x2 as u64);
	let t6 = words2(t3);
	stj_u64(live, t5, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *mut u8).add(t6[j] as usize * 208));
	let t7 = words2(t3);
	stj_u64(live, x3, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *mut u8).add(t7[j] as usize * 208));
	for j in 0..8 { { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *const [u8; 208]).read_unaligned(); } }
	return res;
}

/// `clif_f16_slot`.
#[inline]
pub(super) unsafe fn ie00bdf17a9f084ef(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	res = ib08d0af99551e023(l, lid0, live, x0, x1, 0u32, x2);
	return res;
}

/// `wv_gcand`.
#[inline]
pub(super) unsafe fn ie0112162f73f8e47(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32, x3: u32) -> R<2> {
	let [mut x4, mut x5, mut x6] = [Z2; 3];
	let [mut x7, mut x8] = [Z4; 2];
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	let t0 = splat(x1);
	let t1 = splat(x2);
	let t2 = splat(u32::MAX);
	let t3 = iae392f945d2abb10(l, lid0, t2, x0, t0, t1, x3, &mut x4, &mut x7, &mut x5, &mut x8, &mut x6);
	res = x6;
	return res;
}

/// `clif_f16_columns`.
#[inline]
pub(super) unsafe fn ie019d050ed49093b(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 31], x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = 20u32.wrapping_add(4u32.wrapping_mul(x2));
	res = ib3dd82f6f068e20d(l, lid0, live, x0, &mut (*x1), t0);
	return res;
}

/// `wv_run_bucket`.
pub(super) unsafe fn ie0234c006bc670c0(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: &mut R<2>) -> R<2> {
	let mut x8: u32 = 0;
	let mut x11: u32 = 0;
	let [mut x4, mut x6, mut x7, mut x9, mut x10] = [Z2; 5];
	let mut x5 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(8u64 as usize) as *const u8, t1, 144);
	let t3 = t2 + splat64(360u64);
	x4 = lda_u32(t3, live);
	let t4 = Z2;
	let t5 = ceq_r(x4, t4);
	let t6 = live & t5;
	{
		let t7 = splat(4294967295u32);
		res = bsl_r(t6, t7, res);
		live = live & !t6;
	}
	if any(&live) {
		let t8 = ix_on(live, t0);
		x5 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(16u64 as usize) as *const u8, t8, 144);
		let t9 = addrs_w(x5, live);
		let t10 = ix_on(live, t0);
		let t11 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t10, 144);
		let t12: R<2>;
		let t13 = bits(&live);
		if t13.count_ones() <= 2 {
			let t14 = words4(t11);
			let t15 = words2(x1);
			let mut t16 = [0u32; 8];
			let mut t17 = t13;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = i5c98f649f3f9f57b(l, lid0, splat(u32::MAX), ((t14[8 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j]);
				t16[j] = vgetq_lane_u32::<0>(t18[0]);
			}
			t12 = regs2(t16);
		} else {
			t12 = ife986f66a3317ca9(l, lid0, live, t11, x1);
		}
		x6 = t12;
		let t19 = splat(4294967295u32);
		x7 = t19;
		x8 = 0u32;
		let t20: R<2>;
		let t21 = bits(&live);
		if t21.count_ones() <= 2 {
			let t22 = words2(x4);
			let mut t23 = [0u32; 8];
			let mut t24 = t21;
			while t24 != 0 {
				let j = t24.trailing_zeros() as usize;
				t24 &= t24 - 1;
				let t25 = ifecf60dd9925c101(l, lid0, splat(u32::MAX), t22[j]);
				t23[j] = t25;
			}
			t20 = regs2(t23);
		} else {
			t20 = i74cc5bcae0ac2465(l, lid0, live, x4);
		}
		let t26: R<2> = lo(t20);
		let t27 = x5 + cat_w(t26, Z2);
		x9 = lda_u32(t27, live);
		let mut t28 = live;
		loop {
			let t29 = splat(x8);
			let t30 = clt_r(t29, x9);
			let t31 = ceq_r(x7, t19);
			let t32 = t30 & t31;
			t28 = t28 & t32;
			if !any(&t28) { break; }
			let t33: R<2>;
			let t34 = bits(&t28);
			if t34.count_ones() <= 2 {
				let t35 = words4(x5);
				let t36 = words2(x4);
				let mut t37 = [0u32; 8];
				let mut t38 = t34;
				while t38 != 0 {
					let j = t38.trailing_zeros() as usize;
					t38 &= t38 - 1;
					let t39 = i69957f11a11cb526(l, lid0, splat(u32::MAX), ((t35[8 + j] as u64) << 32 | t35[j] as u64) as usize as *const u8, t36[j], x8, 0u32);
					t37[j] = t39;
				}
				t33 = regs2(t37);
			} else {
				let t40 = splat(x8);
				t33 = i67c4fd54a45ab1bb(l, lid0, t28, x5, x4, t40, 0u32);
			}
			let t41 = ceq_r(t33, x2);
			let t42 = t28 & t41;
			let mut t43: R<2> = t41;
			if any(&t42) {
				let t44: R<2>;
				let t45 = bits(&t42);
				if t45.count_ones() <= 2 {
					let t46 = words4(x5);
					let t47 = words2(x4);
					let mut t48 = [0u32; 8];
					let mut t49 = t45;
					while t49 != 0 {
						let j = t49.trailing_zeros() as usize;
						t49 &= t49 - 1;
						let t50 = i69957f11a11cb526(l, lid0, splat(u32::MAX), ((t46[8 + j] as u64) << 32 | t46[j] as u64) as usize as *const u8, t47[j], x8, 1u32);
						t48[j] = t50;
					}
					t44 = regs2(t48);
				} else {
					let t51 = splat(x8);
					t44 = i67c4fd54a45ab1bb(l, lid0, t42, x5, x4, t51, 1u32);
				}
				let t52 = ceq_r(t44, x6);
				t43 = bsl_r(t42, t52, t43);
			}
			let t53 = t28 & t43;
			{
				let t54 = splat(x8);
				x7 = bsl_r(t53, t54, x7);
			}
			let t55 = t28 & live;
			let t56 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t57 = ceq_r(x7, t19);
		let t58 = live & t57;
		{
			res = bsl_r(t58, t19, res);
			live = live & !t58;
		}
		if any(&live) {
			let t59: R<2> = R(core::array::from_fn(|r| vshlq_u32(x6[r], vdupq_n_s32((8u32 & 31) as i32))));
			let t60 = x2 | t59;
			let t61 = splat(2654435769u32);
			x10 = t61 ^ t60;
			x11 = 0u32;
			let mut t62 = live;
			loop {
				let t63 = ix_on(t62, t0);
				let t64 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t63, 144);
				let t65: R<2>;
				let t66 = bits(&t62);
				if t66.count_ones() <= 2 {
					let t67 = words4(t64);
					let t68 = words2(x1);
					let mut t69 = [0u32; 8];
					let mut t70 = t66;
					while t70 != 0 {
						let j = t70.trailing_zeros() as usize;
						t70 &= t70 - 1;
						let t71 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), ((t67[8 + j] as u64) << 32 | t67[j] as u64) as usize as *const u8, t68[j]);
						t69[j] = t71;
					}
					t65 = regs2(t69);
				} else {
					t65 = icbe997ebadc373c4(l, lid0, t62, t64, x1);
				}
				let t72 = splat(x11);
				let t73 = clt_r(t72, t65);
				t62 = t62 & t73;
				if !any(&t62) { break; }
				let t74: R<2> = R(core::array::from_fn(|r| vshlq_u32(x6[r], vnegq_s32(vdupq_n_s32((x11 & 31) as i32)))));
				let t75 = splat(1u32);
				let t76 = t74 & t75;
				let t77 = cne_r(t76, t4);
				let t78 = t62 & t77;
				if any(&t78) {
					let t79: R<2>;
					let t80 = bits(&t78);
					if t80.count_ones() <= 2 {
						let t81 = words2(x1);
						let mut t82 = [0u32; 8];
						let mut t83 = t80;
						while t83 != 0 {
							let j = t83.trailing_zeros() as usize;
							t83 &= t83 - 1;
							let t84 = i810d499c41928af9(l, lid0, splat(u32::MAX), t81[j], x11);
							t82[j] = t84;
						}
						t79 = regs2(t82);
					} else {
						let t85 = splat(x11);
						t79 = ia1359a0fdae0f49b(l, lid0, t78, x1, t85);
					}
					let t86 = i71642875a6c5ea05(l, lid0, t78, x0b, x0i, t79);
					let t87: R<2>;
					let t88 = bits(&t78);
					if t88.count_ones() <= 2 {
						let t89 = words2(x10);
						let t90 = words4(t86);
						let mut t91 = [0u32; 8];
						let mut t92 = t88;
						while t92 != 0 {
							let j = t92.trailing_zeros() as usize;
							t92 &= t92 - 1;
							let t93 = if3e6ac3194b83575(l, lid0, splat(u32::MAX), t89[j], ((t90[8 + j] as u64) << 32 | t90[j] as u64) as i64);
							t91[j] = t93;
						}
						t87 = regs2(t91);
					} else {
						t87 = i025fb9e8d7c8f80d(l, lid0, t78, x10, t86);
					}
					x10 = bsl_r(t78, t87, x10);
				}
				let t94 = t62 & live;
				let t95 = x11;
				x11 = x11.wrapping_add(1u32);
			}
			let t96: R<2> = R(core::array::from_fn(|r| vshlq_u32(x10[r], vnegq_s32(vdupq_n_s32((15u32 & 31) as i32)))));
			x10 = x10 ^ t96;
			let t97: R<2>;
			let t98 = bits(&live);
			if t98.count_ones() <= 2 {
				let t99 = words4(x5);
				let t100 = words2(x4);
				let t101 = words2(x7);
				let mut t102 = [0u32; 8];
				let mut t103 = t98;
				while t103 != 0 {
					let j = t103.trailing_zeros() as usize;
					t103 &= t103 - 1;
					let t104 = i69957f11a11cb526(l, lid0, splat(u32::MAX), ((t99[8 + j] as u64) << 32 | t99[j] as u64) as usize as *const u8, t100[j], t101[j], 4u32);
					t102[j] = t104;
				}
				t97 = regs2(t102);
			} else {
				t97 = i67c4fd54a45ab1bb(l, lid0, live, x5, x4, x7, 4u32);
			}
			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(live, t97, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
			let t105: R<2>;
			let t106 = bits(&live);
			if t106.count_ones() <= 2 {
				let t107 = words4(x5);
				let t108 = words2(x4);
				let t109 = words2(x7);
				let mut t110 = [0u32; 8];
				let mut t111 = t106;
				while t111 != 0 {
					let j = t111.trailing_zeros() as usize;
					t111 &= t111 - 1;
					let t112 = i69957f11a11cb526(l, lid0, splat(u32::MAX), ((t107[8 + j] as u64) << 32 | t107[j] as u64) as usize as *const u8, t108[j], t109[j], 3u32);
					t110[j] = t112;
				}
				t105 = regs2(t110);
			} else {
				t105 = i67c4fd54a45ab1bb(l, lid0, live, x5, x4, x7, 3u32);
			}
			let t113: R<2>;
			let t114 = bits(&live);
			if t114.count_ones() <= 2 {
				let t115 = words4(x5);
				let t116 = words2(x4);
				let t117 = words2(x7);
				let mut t118 = [0u32; 8];
				let mut t119 = t114;
				while t119 != 0 {
					let j = t119.trailing_zeros() as usize;
					t119 &= t119 - 1;
					let t120 = i69957f11a11cb526(l, lid0, splat(u32::MAX), ((t115[8 + j] as u64) << 32 | t115[j] as u64) as usize as *const u8, t116[j], t117[j], 2u32);
					t118[j] = t120;
				}
				t113 = regs2(t118);
			} else {
				t113 = i67c4fd54a45ab1bb(l, lid0, live, x5, x4, x7, 2u32);
			}
			let t121 = splat(1u32);
			let t122 = t113 - t121;
			let t123 = x10 & t122;
			let t124 = splat(4u32);
			let t125 = t124 * t123;
			let t126 = t105 + t125;
			res = bsl_r(live, t126, res);
			live = live & !live;
		}
	}
	res
}

/// `own_get`.
pub(super) unsafe fn ie030ed7a0b3a59ac(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>) -> R<4> {
    let a0: bool = (x0.wrapping_add(24usize) as *const bool).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a2: u32 = (x0.wrapping_add(20usize) as *const u32).read_unaligned();
    let a3: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a4: u32 = (x0.wrapping_add(16usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0: R<4>;
	if a0 {
		let t1 = splat(4u32);
		let t2 = t1 * x1;
		let t3 = splat(a2);
		let t4 = t3 + t2;
		let t5 = ix_on(live, t4);
		let t6 = ld_u32(a1 as *const u8, t5, 1);
		t0 = i123aeb6c76f0102b(l, lid0, live, x0.wrapping_add(32usize), t6, x2);
	} else {
		let t7 = splat64(a3 as usize as u64);
		let t8 = splat(a4);
		t0 = i947fcedc5fa78b41(l, lid0, live, t7, t8, x1, x2);
	}
	res = t0;
	return res;
}

/// `layer_get`.
pub(super) unsafe fn ie0560e2764323d37(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>) -> R<4> {
    let a0: *const u8 = (x0.wrapping_add(72usize) as *const *const u8).read_unaligned();
    let a1: bool = (x0.wrapping_add(64usize) as *const bool).read_unaligned();
    let a2: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a3: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a4: *const u8 = (x0.wrapping_add(32usize) as *const *const u8).read_unaligned();
    let a5: u32 = (x0.wrapping_add(40usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	i2dbb1acd05ccc691(l, lid0, live, a0, 1u32);
	if a1 {
		let t0 = splat(a3);
		let t1 = x1 - t0;
		let t2 = splat64(a2 as usize as u64);
		res = i1c5ec8f209decd30(l, lid0, live, t2, t1, x2);
		return res;
	}
	if ((a4) == (((0u64) as u64 as usize as *const u8))) {
		let t3 = splat64(a2 as usize as u64);
		res = iafb2cfadabd7f763(l, lid0, live, t3, x1, x2);
		return res;
	}
	let t4: R<4>;
	if ((a5) == (2u32)) {
		let t5 = splat(a3);
		let t6 = x1 - t5;
		let t7 = splat64(a4 as usize as u64);
		t4 = i80d994ca27dbd6c7(l, lid0, live, t7, t6, x2);
	} else {
		let t8 = splat(a3);
		let t9 = x1 - t8;
		let t10 = splat64(a4 as usize as u64);
		t4 = i65892bd76409583f(l, lid0, live, t10, t9, x2);
	}
	res = t4;
	return res;
}

/// `po_qmul`.
pub(super) unsafe fn ie070f1a2064cd147(l: &Launch, lid0: u32, k: R<2>, x0: u64, x1: u64) -> u64 {
	let mut x2: u64 = 0;
	let mut x3: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	let mut t0: bool = x0 <= 4294967295u64;
	if t0 {
		t0 = x1 <= 4294967295u64;
	}
	if t0 {
		res = x0.wrapping_mul(x1).wrapping_shr(16u64 as u32);
		return res;
	}
	let t1: u64;
	if ((x0) >= (x1)) {
		t1 = x0;
	} else {
		t1 = x1;
	}
	x2 = t1;
	let t2: u64;
	if ((x0) >= (x1)) {
		t2 = x1;
	} else {
		t2 = x0;
	}
	x3 = t2;
	res = ie97479e23b5acb05(l, lid0, live, x2.wrapping_shr(16u64 as u32), x3);
	return res;
}

/// `wave_filter_write_items_inner`.
pub(super) unsafe fn ie07aa4a105676755(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z2;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z2;
		let t2 = cne_r(t0, t1);
		let t3 = live & t2;
		{
			live = live & !t3;
		}
		if any(&live) {
			if (((x3 as *const u32).read_unaligned()) == (0u32)) {
				let t4 = bits(&live);
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					ie526d3dee86cc62b(l, lid0, arg0);
				}
			}
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t7: R<2>;
					let t8 = bits(&live);
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = regs2(t9);
					t6 = !t7;
				}
				x10 = t6;
				let t12 = x10 & live;
				if any(&t12) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t13 = Z2;
				let t14 = live & x10;
				let t15 = live & !x10;
				if any(&t14) {
					let t16: R<2>;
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
							let t24 = i9bad80cd06f410d0(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i9bad80cd06f410d0(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = bsl_r(t14, t16, t13);
				}
				{
					t13 = bsl_r(t15, t1, t13);
				}
				let t30 = bits(&live);
				let t31 = words2(t13);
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

/// `k0_start`.
pub(super) unsafe fn ie09770aa80847215(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: R<2>, x4: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(x2);
	let t1 = ceq_r(x3, t0);
	let mut t2 = Z2;
	let t3 = live & t1;
	let t4 = live & !t1;
	{
		let t5 = splat((x0.wrapping_add((352u32.wrapping_add(4u32.wrapping_mul(x4)) as u64) as usize) as *const u32).read_unaligned());
		t2 = bsl_r(t3, t5, t2);
	}
	if any(&t4) {
		let t6: R<2>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 8];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i447ab9bd3e9051b0(l, lid0, splat(u32::MAX), x1);
				t8[j] = t10;
			}
			t6 = regs2(t8);
		} else {
			let t11 = i447ab9bd3e9051b0(l, lid0, t4, x1);
			t6 = splat(t11);
		}
		let t12 = splat(9u32);
		let t13 = t12 * x3;
		let t14 = splat(x4);
		let t15 = t13 + t14;
		let t16 = splat(4u32);
		let t17 = t16 * t15;
		let t18 = t6 + t17;
		let t19 = ix_on(t4, t18);
		let t20 = ld_u32(x0 as *const u8, t19, 1);
		t2 = bsl_r(t4, t20, t2);
	}
	res = t2;
	return res;
}

/// `side_b`.
pub(super) unsafe fn ie0aca342e0e9e438(l: &Launch, lid0: u32, k: R<2>, arg2: *const u8) -> [u8; 8] {
	let mut x1_0: u32 = 0;
	let mut x1_4: u32 = 0;
	let mut live = k;
	let mut res: [u8; 8] = [0u8; 8];
	if !any(&live) { return res; }
	x1_0 = 0u32;
	x1_4 = 0u32;
	x1_0 = (arg2.wrapping_add(16usize) as *const u64).read_unaligned() as u32;
	x1_4 = (arg2.wrapping_add(24usize) as *const u64).read_unaligned() as u32;
	let mut t0 = [0u8; 8];
	(t0.as_mut_ptr().add(0) as *mut u32).write_unaligned(x1_0);
	(t0.as_mut_ptr().add(4) as *mut u32).write_unaligned(x1_4);
	res = (t0.as_ptr() as *const [u8; 8]).read_unaligned();
	return res;
}

/// `docs_seal`.
#[inline]
pub(super) unsafe fn ie0bf86c1849e04e2(l: &Launch, lid0: u32, x0: *const u8, x1: u32) {
	let mut live = splat(u32::MAX);
	(x0.wrapping_add(320usize) as *mut u64).write_unaligned(32u32.wrapping_add(64u32.wrapping_mul(x1)) as u64);
	(x0.wrapping_add(328usize) as *mut u64).write_unaligned(x1 as u64);
}

/// `ch_pv_of`.
#[inline(never)]
pub(super) unsafe fn ie0c7dd437ebb547e(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<2>, mut x3: R<2>, x4: R<4>) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	let mut x16 = [[0u8; 208]; 8];
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x10, mut x11, mut x12, mut x13, mut x14, mut x17] = [Z2; 9];
	let mut x15 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iec62c99b447070c7(l, lid0, live, x0, x2);
	let t1 = splat(4294967295u32);
	let t2 = ceq_r(t0, t1);
	let t3 = live & t2;
	{
		let t4 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t3, t4, res);
		live = live & !t3;
	}
	if any(&live) {
		let t5 = splat(24u32);
		let t6 = t5 * x2;
		let t7 = splat(2560u32);
		x5 = t7 + t6;
		let t8 = splat64(a0 as usize as u64);
		let t9 = splat(a1);
		let t10 = Z2;
		let t11 = ib22974c45b223b2c(l, lid0, live, t8, t9, x2, t10);
		sta_u64(x4, live, t11);
		let t12 = splat(1u32);
		let t13 = ib22974c45b223b2c(l, lid0, live, t8, t9, x2, t12);
		let t14 = x4 + splat64(8u64);
		sta_u64(t14, live, t13);
		let t15 = splat(2u32);
		let t16 = ib22974c45b223b2c(l, lid0, live, t8, t9, x2, t15);
		let t17 = x4 + splat64(16u64);
		sta_u64(t17, live, t16);
		let t18 = x4 + splat64(24u64);
		sta_u32(t18, live, x2);
		let t19 = splat(16u32);
		let t20 = x5 + t19;
		let t21 = ix_on(live, t20);
		let t22 = ld_u32(x1 as *const u8, t21, 1);
		let t23 = x4 + splat64(40u64);
		sta_u32(t23, live, t22);
		let t24 = splat(20u32);
		let t25 = x5 + t24;
		let t26 = ix_on(live, t25);
		let t27 = ld_u32(x1 as *const u8, t26, 1);
		let t28 = splat(184u32);
		let t29 = t28 * t27;
		let t30 = splat((x1.wrapping_add(584usize) as *const u32).read_unaligned());
		let t31 = t30 + t29;
		let t32 = x4 + splat64(36u64);
		sta_u32(t32, live, t31);
		let t33 = x4 + splat64(28u64);
		sta_u32(t33, live, t10);
		let t34 = x4 + splat64(32u64);
		sta_u32(t34, live, t10);
		let t35 = splat(4u32);
		let t36 = x5 + t35;
		let t37 = ix_on(live, t36);
		x6 = ld_u32(x1 as *const u8, t37, 1);
		x7 = t10;
		x8 = 0u32;
		let mut t38 = live;
		loop {
			let t39 = x4 + splat64(40u64);
			let t40 = lda_u32(t39, t38);
			let t41 = splat(x8);
			let t42 = clt_r(t41, t40);
			t38 = t38 & t42;
			if !any(&t38) { break; }
			let t43 = x4 + splat64(36u64);
			let t44 = lda_u32(t43, t38);
			let t45 = splat(184u32.wrapping_mul(x8));
			let t46 = t44 + t45;
			let t47: R<2>;
			let t48 = bits(&t38);
			if t48.count_ones() <= 2 {
				let t49 = words2(t46);
				let mut t50 = [0u32; 8];
				let mut t51 = t48;
				while t51 != 0 {
					let j = t51.trailing_zeros() as usize;
					t51 &= t51 - 1;
					let t52 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), x1, t49[j], 32u32);
					t50[j] = t52;
				}
				t47 = regs2(t50);
			} else {
				let t53 = splat64(x1 as usize as u64);
				t47 = i1d6107b802806e0e(l, lid0, t38, t53, t46, 32u32);
			}
			let t54 = x4 + splat64(36u64);
			let t55 = lda_u32(t54, t38);
			let t56 = splat(184u32.wrapping_mul(x8));
			let t57 = t55 + t56;
			let t58: R<2>;
			let t59 = bits(&t38);
			if t59.count_ones() <= 2 {
				let t60 = words2(t57);
				let mut t61 = [0u32; 8];
				let mut t62 = t59;
				while t62 != 0 {
					let j = t62.trailing_zeros() as usize;
					t62 &= t62 - 1;
					let t63 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), x1, t60[j], 36u32);
					t61[j] = t63;
				}
				t58 = regs2(t61);
			} else {
				let t64 = splat64(x1 as usize as u64);
				t58 = i1d6107b802806e0e(l, lid0, t38, t64, t57, 36u32);
			}
			let t65 = t47 + t58;
			let t66 = x7 + t65;
			x7 = bsl_r(t38, t66, x7);
			let t67 = t38 & live;
			let t68 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t69 = x6 - x7;
		let t70 = cge_r(x3, t69);
		let t71 = live & t70;
		if any(&t71) {
			let t72 = x6 - x7;
			let t73 = x3 - t72;
			x3 = bsl_r(t71, t73, x3);
			x9 = 0u32;
			let mut t74 = t71;
			let mut t75 = Z2;
			loop {
				let t76 = x4 + splat64(40u64);
				let t77 = lda_u32(t76, t74);
				let t78 = splat(x9);
				let t79 = clt_r(t78, t77);
				t74 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t74[r], t75[r]), t79[r])));
				if !any(&t74) { break; }
				let t80 = x4 + splat64(36u64);
				let t81 = lda_u32(t80, t74);
				let t82 = splat(184u32.wrapping_mul(x9));
				x10 = t81 + t82;
				let t83: R<2>;
				let t84 = bits(&t74);
				if t84.count_ones() <= 2 {
					let t85 = words2(x10);
					let mut t86 = [0u32; 8];
					let mut t87 = t84;
					while t87 != 0 {
						let j = t87.trailing_zeros() as usize;
						t87 &= t87 - 1;
						let t88 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), x1, t85[j], 32u32);
						t86[j] = t88;
					}
					t83 = regs2(t86);
				} else {
					let t89 = splat64(x1 as usize as u64);
					t83 = i1d6107b802806e0e(l, lid0, t74, t89, x10, 32u32);
				}
				x11 = t83;
				let t90: R<2>;
				let t91 = bits(&t74);
				if t91.count_ones() <= 2 {
					let t92 = words2(x10);
					let mut t93 = [0u32; 8];
					let mut t94 = t91;
					while t94 != 0 {
						let j = t94.trailing_zeros() as usize;
						t94 &= t94 - 1;
						let t95 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), x1, t92[j], 36u32);
						t93[j] = t95;
					}
					t90 = regs2(t93);
				} else {
					let t96 = splat64(x1 as usize as u64);
					t90 = i1d6107b802806e0e(l, lid0, t74, t96, x10, 36u32);
				}
				x12 = t90;
				let t97 = clt_r(x3, x11);
				let t98 = t74 & t97;
				if any(&t98) {
					let t99 = x4 + splat64(28u64);
					sta_u32(t99, t98, t12);
					let t100 = x4 + splat64(32u64);
					sta_u32(t100, t98, x10);
					t75 = t75 | t98;
				}
				let t101: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t74[r], live[r]), t75[r])));
				if any(&t101) {
					let t102 = x11 + x12;
					let t103 = clt_r(x3, t102);
					let t104 = t101 & t103;
					if any(&t104) {
						let t105 = x4 + splat64(28u64);
						sta_u32(t105, t104, t15);
						let t106 = x4 + splat64(32u64);
						sta_u32(t106, t104, x10);
						let t107 = x3 - x11;
						x3 = bsl_r(t104, t107, x3);
						t75 = t75 | t104;
					}
					let t108: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t101[r], live[r]), t75[r])));
					if any(&t108) {
						let t109 = x11 + x12;
						let t110 = x3 - t109;
						x3 = bsl_r(t108, t110, x3);
					}
				}
				let t111: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t74[r], live[r]), t75[r])));
				let t112 = x9;
				x9 = x9.wrapping_add(1u32);
			}
		}
		let t113 = x4 + splat64(44u64);
		sta_u32(t113, live, x3);
		let t114 = x4 + splat64(28u64);
		let t115 = lda_u32(t114, live);
		let t116 = ceq_r(t115, t15);
		let mut t117 = Z2;
		let t118 = live & t116;
		let t119 = live & !t116;
		if any(&t118) {
			let t120 = x4 + splat64(32u64);
			let t121 = lda_u32(t120, t118);
			let t122: R<2>;
			let t123 = bits(&t118);
			if t123.count_ones() <= 2 {
				let t124 = words2(t121);
				let mut t125 = [0u32; 8];
				let mut t126 = t123;
				while t126 != 0 {
					let j = t126.trailing_zeros() as usize;
					t126 &= t126 - 1;
					let t127 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), x1, t124[j], 44u32);
					t125[j] = t127;
				}
				t122 = regs2(t125);
			} else {
				let t128 = splat64(x1 as usize as u64);
				t122 = i1d6107b802806e0e(l, lid0, t118, t128, t121, 44u32);
			}
			t117 = bsl_r(t118, t122, t117);
		}
		{
			t117 = bsl_r(t119, t10, t117);
		}
		x13 = t117;
		let t129 = x4 + splat64(28u64);
		let t130 = lda_u32(t129, live);
		let t131 = ceq_r(t130, t15);
		let mut t132 = Z2;
		let t133 = live & t131;
		let t134 = live & !t131;
		if any(&t133) {
			let t135 = x4 + splat64(32u64);
			let t136 = lda_u32(t135, t133);
			let t137: R<2>;
			let t138 = bits(&t133);
			if t138.count_ones() <= 2 {
				let t139 = words2(t136);
				let mut t140 = [0u32; 8];
				let mut t141 = t138;
				while t141 != 0 {
					let j = t141.trailing_zeros() as usize;
					t141 &= t141 - 1;
					let t142 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), x1, t139[j], 36u32);
					t140[j] = t142;
				}
				t137 = regs2(t140);
			} else {
				let t143 = splat64(x1 as usize as u64);
				t137 = i1d6107b802806e0e(l, lid0, t133, t143, t136, 36u32);
			}
			t132 = bsl_r(t133, t137, t132);
		}
		{
			t132 = bsl_r(t134, t10, t132);
		}
		x14 = t132;
		let t144 = splat(7u32);
		let t145 = x13 & t144;
		let t146 = ceq_r(t145, t10);
		let mut t147 = Z2;
		let t148 = live & t146;
		let t149 = live & !t146;
		{
			t147 = bsl_r(t148, t10, t147);
		}
		{
			let t150 = x3 + t15;
			let t151 = ceq_r(t150, x14);
			let mut t152 = Z2;
			let t153 = t149 & t151;
			let t154 = t149 & !t151;
			{
				t152 = bsl_r(t153, t12, t152);
			}
			{
				let t155 = x3 + t12;
				let t156 = ceq_r(t155, x14);
				let mut t157 = Z2;
				let t158 = t154 & t156;
				let t159 = t154 & !t156;
				{
					t157 = bsl_r(t158, t15, t157);
				}
				{
					t157 = bsl_r(t159, t10, t157);
				}
				t152 = bsl_r(t154, t157, t152);
			}
			t147 = bsl_r(t149, t152, t147);
		}
		let t160 = x4 + splat64(52u64);
		sta_u32(t160, live, t147);
		let t161 = x4 + splat64(28u64);
		let t162 = lda_u32(t161, live);
		let t163 = ceq_r(t162, t15);
		let t164 = live & t163;
		let mut t165: R<2> = t163;
		if any(&t164) {
			let t166 = x4 + splat64(32u64);
			let t167 = lda_u32(t166, t164);
			let t168: R<2>;
			let t169 = bits(&t164);
			if t169.count_ones() <= 2 {
				let t170 = words2(t167);
				let mut t171 = [0u32; 8];
				let mut t172 = t169;
				while t172 != 0 {
					let j = t172.trailing_zeros() as usize;
					t172 &= t172 - 1;
					let t173 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), x1, t170[j], 20u32);
					t171[j] = t173;
				}
				t168 = regs2(t171);
			} else {
				let t174 = splat64(x1 as usize as u64);
				t168 = i1d6107b802806e0e(l, lid0, t164, t174, t167, 20u32);
			}
			let t175 = cne_r(t168, t10);
			t165 = bsl_r(t164, t175, t165);
		}
		let t176 = x4 + splat64(52u64);
		let t177 = lda_u32(t176, live);
		let t178 = cne_r(t177, t12);
		let t179 = t165 & t178;
		let mut t180 = Z2;
		let t181 = live & t179;
		let t182 = live & !t179;
		{
			t180 = bsl_r(t181, t12, t180);
		}
		{
			t180 = bsl_r(t182, t10, t180);
		}
		let t183 = x4 + splat64(48u64);
		sta_u32(t183, live, t180);
		let t184 = x4 + splat64(52u64);
		let t185 = lda_u32(t184, live);
		let t186 = ceq_r(t185, t15);
		let t187 = live & t186;
		{
			let t188 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t187, t188, res);
			live = live & !t187;
		}
		if any(&live) {
			let t189 = splat(1008u32);
			let t190 = x13 & t189;
			let t191: R<2> = R(core::array::from_fn(|r| vshlq_u32(t190[r], vnegq_s32(vdupq_n_s32((4u32 & 31) as i32)))));
			x15 = cat_w(lo(t191), Z2);
			let t192 = addrs_w(x4, live);
			let t193 = ldj_u64(|j| (t192[j] as *const u8) as *const u8);
			let t194 = x4 + splat64(8u64);
			let t195: [usize; 8] = core::array::from_fn(|j| t192[j].wrapping_add(8u64 as u64 as usize));
			let t196 = ldj_u64(|j| (t195[j] as *const u8) as *const u8);
			let t197 = ic2501c0538e846b5(l, lid0, live, x0, t193, t196);
			let t198 = words2(live);
			for j in 0..8 { if t198[j] != 0 { core::ptr::copy(((t197.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x16.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
			x17 = i57f635dfcafdb72d(l, lid0, live, x16.as_mut_ptr() as *const u8, 0u32);
			let mut t199 = live;
			loop {
				let t200 = cne_r(x17, t1);
				t199 = t199 & t200;
				if !any(&t199) { break; }
				let t201 = x4 + splat64(28u64);
				let t202: [usize; 8] = core::array::from_fn(|j| t192[j].wrapping_add(28u64 as u64 as usize));
				let t203 = ldj_u32(|j| (t202[j] as *const u8) as *const u8);
				let t204 = x4 + splat64(32u64);
				let t205: [usize; 8] = core::array::from_fn(|j| t192[j].wrapping_add(32u64 as u64 as usize));
				let t206 = ldj_u32(|j| (t205[j] as *const u8) as *const u8);
				let t207 = splat64(x1 as usize as u64);
				let t208 = icf626096bdf400eb(l, lid0, t199, x0, t207, t203, t206, x17);
				let t209 = x4 + splat64(48u64);
				let t210: [usize; 8] = core::array::from_fn(|j| t192[j].wrapping_add(48u64 as u64 as usize));
				let t211 = ldj_u32(|j| (t210[j] as *const u8) as *const u8);
				let t212 = splat(64u32);
				let t213 = clt_r(t211, t212);
				let t214 = t208 & t213;
				let t215 = t199 & t214;
				let mut t216: R<2> = t214;
				if any(&t215) {
					let t217 = x4 + splat64(52u64);
					let t218: [usize; 8] = core::array::from_fn(|j| t192[j].wrapping_add(52u64 as u64 as usize));
					let t219 = ldj_u32(|j| (t218[j] as *const u8) as *const u8);
					let t220 = ceq_r(t219, t12);
					let t221 = t215 & t220;
					let mut t222: R<2> = t220;
					if any(&t221) {
						let t223 = i01879d3765351561(l, lid0, t221, x0, x17);
						let t224 = eq64(t223, x15);
						t222 = bsl_r(t221, t224, t222);
					}
					let t225 = !t222;
					t216 = bsl_r(t215, t225, t216);
				}
				let t226 = t199 & t216;
				{
					let t227 = x4 + splat64(48u64);
					let t228: [usize; 8] = core::array::from_fn(|j| t192[j].wrapping_add(48u64 as u64 as usize));
					let t229 = ldj_u32(|j| (t228[j] as *const u8) as *const u8);
					let t230 = t229;
					let t231 = t229 + t12;
					sta_u32(t227, t226, t231);
				}
				let t232 = t199 & live;
				x17 = i57f635dfcafdb72d(l, lid0, t232, x16.as_mut_ptr() as *const u8, 0u32);
			}
			let t233 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t233, res);
			live = live & !live;
		}
	}
	res
}

/// `ranged_get`.
pub(super) unsafe fn ie0e2c73980546bd8(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<4> {
	let [mut x5, mut x6] = [Z2; 2];
	let [mut x3, mut x4, mut x7, mut x8] = [Z4; 4];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = i1c43e472eaa43ec5(l, lid0, live, x0, t0, 4u32);
	let t2: R<2> = lo(t1);
	let t3 = x0 + cat_w(t2, Z2);
	let t4 = splat(24u32);
	let t5 = x2 * t4;
	let t6: R<2> = lo(t5);
	x3 = t3 + cat_w(t6, Z2);
	let t7 = addrs_w(x3, live);
	let t8 = splat(16u32);
	let t9 = i1c43e472eaa43ec5(l, lid0, live, x3, t8, 8u32);
	let t10: R<2> = lo(t9);
	x4 = x3 + cat_w(t10, Z2);
	let t11 = addrs_w(x4, live);
	x5 = R(core::array::from_fn(|r| vshlq_u32(x1[r], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))));
	let t12 = splat(4095u32);
	x6 = x1 & t12;
	let t13 = x3 + splat64(8u64);
	let t14: [usize; 8] = core::array::from_fn(|j| t7[j].wrapping_add(8u64 as u64 as usize));
	let t15 = ldj_u32(|j| (t14[j] as *const u8) as *const u8);
	let t16 = splat(1u32);
	let t17 = ceq_r(t15, t16);
	let t18 = t17 & live;
	if any(&t18) {
		let t19 = splat(64u32);
		let t20 = x5 * t19;
		let t21: R<2> = lo(t20);
		let t22 = x4 + cat_w(t21, Z2);
		res = i1f97cc149e811899(l, lid0, live, t22, x6);
		return res;
	}
	let t23 = splat(2u32);
	let t24 = t23 * x5;
	let t25 = splat(64u32);
	let t26 = t24 * t25;
	let t27: R<2> = lo(t26);
	let t28 = x4 + cat_w(t27, Z2);
	x7 = i1f97cc149e811899(l, lid0, live, t28, x6);
	let t29 = t23 * x5;
	let t30 = t29 + t16;
	let t31 = t30 * t25;
	let t32: R<2> = lo(t31);
	let t33 = x4 + cat_w(t32, Z2);
	x8 = i1f97cc149e811899(l, lid0, live, t33, x6);
	let t34 = x3 + splat64(4u64);
	let t35: [usize; 8] = core::array::from_fn(|j| t7[j].wrapping_add(4u64 as u64 as usize));
	let t36 = ldj_u32(|j| (t35[j] as *const u8) as *const u8);
	let t37: R<2> = lo(t36);
	let t38 = shlv64(x7, t37);
	res = t38 | x8;
	return res;
}

/// `span_at`.
#[inline]
pub(super) unsafe fn ie0ed307f4b175115(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = ((x1 & (!x2.wrapping_sub(1u32))) as i64).wrapping_add(((x0.wrapping_add((x1 as u64) as usize) as *const i32).read_unaligned() as i64).wrapping_mul(x2 as i64)) as u32;
	return res;
}

/// `wv_refuse`.
#[inline]
pub(super) unsafe fn ie156a8186161e7b1(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, arg5: *const u8, x2: u32) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = i407ac983444e93e1(l, lid0, live, x0.wrapping_add(324usize), 0u32, x2);
	(arg5.wrapping_add(90u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(2147483648u32 | x2);
}

