//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `po_walk`.
pub(super) unsafe fn i6092f84d06cfd6c3(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, mut x2: R<4>, x3: R<2>, x4: &mut R<4>, x5: &mut R<2>, x6: *const u8, x7: bool, x8: &mut R<2>) -> R<2> {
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
	x9 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t1, 64);
	let t2 = splat64(0u64);
	x10 = t2;
	x11 = splat64(65536u64);
	x12 = t2;
	let t3 = Z2;
	x13 = t3;
	x14 = t3;
	let t4 = ix_on(live, t0);
	let t5 = ld_u32(x1b.wrapping_add(52u64 as usize) as *const u8, t4, 64);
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
		let t13 = ld_u32(x1b.wrapping_add(52u64 as usize) as *const u8, t12, 64);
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
			let t34 = ld_u32(x1b.wrapping_add(52u64 as usize) as *const u8, t33, 64);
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
				let t45 = i943c3624b2cc9650(l, lid0, t43, x0, x1b, x1i, t44, x2, &mut x19);
				let t46 = ceq_r(x19, t3);
				let t47 = t43 & !t46;
				let mut t48: R<2> = t46;
				if any(&t47) {
					let t49 = splat(x18);
					let t50 = i9a36878ac4e8adda(l, lid0, t47, x0, x1b, x1i, t49, x2);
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
					let t55 = i64b7feb26114cceb(l, lid0, t53, x0, x1b, x1i, t54, x2);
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
					let t115 = ld_u32(x1b.wrapping_add(52u64 as usize) as *const u8, t114, 64);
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
						let t127 = ibd539d20589d16cd(l, lid0, t124, x0, x1b, x1i, t126);
						t125 = bsl_r(t124, t127, t125);
					}
					let t128 = t113 & t125;
					let mut t129: R<2> = t125;
					if any(&t128) {
						let t130 = splat(x25);
						let t131 = i7f83912a680b0a75(l, lid0, t128, x0, x1b, x1i, t130, x2);
						t129 = bsl_r(t128, t131, t129);
					}
					let t132 = t113 & t129;
					let mut t133: R<2> = t129;
					if any(&t132) {
						let t134 = splat(x25);
						let t135 = i9a36878ac4e8adda(l, lid0, t132, x0, x1b, x1i, t134, x2);
						t133 = bsl_r(t132, t135, t133);
					}
					let t136 = t113 & t133;
					{
						let t137 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						x24 = bsl_r(t136, t137, x24);
					}
					let t138 = t113 & live;
					let t139 = x25;
					x25 = x25.wrapping_add(1u32);
				}
				x26 = 0u32;
				let mut t140 = t111;
				loop {
					let t141 = splat(if x26 < 64u32 { u32::MAX } else { 0 });
					t140 = t140 & t141;
					if !any(&t140) { break; }
					let mut t142 = Z2;
					let t143 = splat(2u32);
					let t144 = ceq_r(x3, t143);
					let mut t145 = Z2;
					let t146 = t140 & t144;
					let t147 = t140 & !t144;
					if any(&t146) {
						let t148 = ix_on(t146, t0);
						let t149 = ld_u64(x1b.wrapping_add(16u64 as usize) as *const u8, t148, 64);
						let t150 = splat(24u32);
						let t151 = x9 + t150;
						let t152 = splat(x26);
						let t153 = t151 + t152;
						let t154: R<2> = lo(t153);
						let t155 = t149 + cat_w(t154, Z2);
						let t156 = lda_u8(t155, t146);
						t145 = bsl_r(t146, t156, t145);
					}
					{
						let t157 = splat(x26);
						t145 = bsl_r(t147, t157, t145);
					}
					x27 = t145;
					let t158 = ix_on(t140, t0);
					let t159 = ld_u32(x1b.wrapping_add(52u64 as usize) as *const u8, t158, 64);
					let t160 = cge_r(x27, t159);
					let t161: R<2> = lo(x27);
					let t162 = shrv64(x2, t161);
					let t163 = splat(1u32);
					let t164 = lo(t162) & t163;
					let t165 = ne64(cat_w(t164, Z2), splat64(0u64));
					let t166 = t160 | t165;
					let t167 = t140 & !t166;
					let mut t168: R<2> = t166;
					if any(&t167) {
						let t169 = ibd539d20589d16cd(l, lid0, t167, x0, x1b, x1i, x27);
						let t170 = !t169;
						t168 = bsl_r(t167, t170, t168);
					}
					let t171 = t140 & !t168;
					let mut t172: R<2> = t168;
					if any(&t171) {
						let t173 = i7f83912a680b0a75(l, lid0, t171, x0, x1b, x1i, x27, x2);
						let t174 = !t173;
						t172 = bsl_r(t171, t174, t172);
					}
					let t175 = t140 & t172;
					if any(&t175) {
						t142 = t142 | t175;
					}
					let t176: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t140[r], live[r]), t142[r])));
					if any(&t176) {
						let t177 = t176 & x24;
						let mut t178: R<2> = x24;
						if any(&t177) {
							let t179 = i9a36878ac4e8adda(l, lid0, t177, x0, x1b, x1i, x27, x2);
							let t180 = !t179;
							t178 = bsl_r(t177, t180, t178);
						}
						let t181 = t176 & t178;
						if any(&t181) {
							t142 = t142 | t181;
						}
						let t182: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t176[r], live[r]), t142[r])));
						if any(&t182) {
							let t183 = i64b7feb26114cceb(l, lid0, t182, x0, x1b, x1i, x27, x2);
							let t184 = iota(0u32);
							let t185 = ix_on(t182, t184);
							let t186 = ld_u32((t183.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t185, 48);
							let t187 = ceq_r(t186, t3);
							let t188 = t182 & t187;
							{
								let t189 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								res = bsl_r(t188, t189, res);
								live = live & !t188;
							}
							let t190: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t182[r], live[r]), t142[r])));
							if any(&t190) {
								let t191 = i943c3624b2cc9650(l, lid0, t190, x0, x1b, x1i, x27, x2, &mut x29);
								x30 = cne_r(t191, t3);
								let t192 = ceq_r(x21, t112);
								let mut t193 = Z2;
								let t194 = t190 & t192;
								let t195 = t190 & !t192;
								{
									let t196 = splat(1i32 as u32);
									t193 = bsl_r(t194, t196, t193);
								}
								if any(&t195) {
									let t197 = cne_r(x3, t163);
									let mut t198 = Z2;
									let t199 = t195 & t197;
									let t200 = t195 & !t197;
									{
										let t201 = splat(0i32 as u32);
										t198 = bsl_r(t199, t201, t198);
									}
									if any(&t200) {
										let t202 = !x23;
										let t203 = x30 & t202;
										let t204 = t200 & !t203;
										let mut t205: R<2> = t203;
										if any(&t204) {
											let t206: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(x30[r])));
											let t207: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(x23[r])));
											let t208 = ceq_r(t206, t207);
											let t209 = t204 & t208;
											let mut t210: R<2> = t208;
											if any(&t209) {
												let t211: R<4>;
												let t212 = bits(&t209);
												if t212.count_ones() <= 2 {
													let mut t213 = [0u32; 16];
													let mut t214 = t212;
													while t214 != 0 {
														let j = t214.trailing_zeros() as usize;
														t214 &= t214 - 1;
														let t215: *const u8 = ((t183.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48));
														let t216 = if221452dd2da9702(l, lid0, splat(u32::MAX), t215);
														let t217: u64 = t216;
														t213[j] = t217 as u32;
														t213[8 + j] = (t217 >> 32) as u32;
													}
													t211 = regs4(t213);
												} else {
													t211 = ie5ca3500dbe54e61(l, lid0, t209, t183.as_ptr() as *const u8, 0u32);
												}
												let mut t218 = [[0u8; 48]; 8];
												let t219 = words4(x22_0);
												let t220 = words4(x22_8);
												let t221 = words4(x22_16);
												let t222 = words4(x22_24);
												let t223 = words4(x22_32);
												let t224 = words2(x22_40);
												let t225 = words2(x22_44);
												for j in 0..8 { (t218[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t219[8 + j] as u64) << 32 | t219[j] as u64); (t218[j].as_mut_ptr().add(8) as *mut u64).write_unaligned((t220[8 + j] as u64) << 32 | t220[j] as u64); (t218[j].as_mut_ptr().add(16) as *mut u64).write_unaligned((t221[8 + j] as u64) << 32 | t221[j] as u64); (t218[j].as_mut_ptr().add(24) as *mut u64).write_unaligned((t222[8 + j] as u64) << 32 | t222[j] as u64); (t218[j].as_mut_ptr().add(32) as *mut u64).write_unaligned((t223[8 + j] as u64) << 32 | t223[j] as u64); (t218[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t224[j]); (t218[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t225[j]); }
												let t226: R<4>;
												let t227 = bits(&t209);
												if t227.count_ones() <= 2 {
													let mut t228 = [0u32; 16];
													let mut t229 = t227;
													while t229 != 0 {
														let j = t229.trailing_zeros() as usize;
														t229 &= t229 - 1;
														let t230: *const u8 = ((t218.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48));
														let t231 = if221452dd2da9702(l, lid0, splat(u32::MAX), t230);
														let t232: u64 = t231;
														t228[j] = t232 as u32;
														t228[8 + j] = (t232 >> 32) as u32;
													}
													t226 = regs4(t228);
												} else {
													t226 = ie5ca3500dbe54e61(l, lid0, t209, t218.as_ptr() as *const u8, 0u32);
												}
												let t233 = lt64(t211, t226);
												t210 = bsl_r(t209, t233, t210);
											}
											t205 = bsl_r(t204, t210, t205);
										}
										let t234: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t205[r])));
										t198 = bsl_r(t200, t234, t198);
									}
									t193 = bsl_r(t195, t198, t193);
								}
								x31 = tst_r(t193, t193);
								let t235 = t190 & x31;
								if any(&t235) {
									x21 = bsl_r(t235, x27, x21);
									let t236 = ix_on(t235, t184);
									let t237 = ld_u64((t183.as_ptr() as *const u8) as *const u8, t236, 48);
									x22_0 = bsl_w(t235, t237, x22_0);
									let t238 = ix_on(t235, t184);
									let t239 = ld_u64((t183.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t238, 48);
									x22_8 = bsl_w(t235, t239, x22_8);
									let t240 = ix_on(t235, t184);
									let t241 = ld_u64((t183.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t240, 48);
									x22_16 = bsl_w(t235, t241, x22_16);
									let t242 = ix_on(t235, t184);
									let t243 = ld_u64((t183.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t242, 48);
									x22_24 = bsl_w(t235, t243, x22_24);
									let t244 = ix_on(t235, t184);
									let t245 = ld_u64((t183.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t244, 48);
									x22_32 = bsl_w(t235, t245, x22_32);
									let t246 = ix_on(t235, t184);
									let t247 = ld_u32((t183.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t246, 48);
									x22_40 = bsl_r(t235, t247, x22_40);
									let t248 = ix_on(t235, t184);
									let t249 = ld_u32((t183.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t248, 48);
									x22_44 = bsl_r(t235, t249, x22_44);
									x23 = bsl_r(t235, x30, x23);
								}
							}
						}
					}
					let t250 = t140 & live;
					let t251 = x26;
					x26 = x26.wrapping_add(1u32);
					t140 = t140 & live;
				}
				let t252: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t111[r], live[r]), t31[r])));
				if any(&t252) {
					let t253 = ceq_r(x21, t112);
					let t254 = t252 & t253;
					{
						let t255 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = bsl_r(t254, t255, res);
						live = live & !t254;
					}
					let t256: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t252[r], live[r]), t31[r])));
					if any(&t256) {
						let t257 = !x23;
						let t258 = t256 & t257;
						{
							let t259 = x14;
							x14 = x14 - t258;
						}
						let mut t260 = [[0u8; 48]; 8];
						let t261 = words4(x22_0);
						let t262 = words4(x22_8);
						let t263 = words4(x22_16);
						let t264 = words4(x22_24);
						let t265 = words4(x22_32);
						let t266 = words2(x22_40);
						let t267 = words2(x22_44);
						for j in 0..8 { (t260[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t261[8 + j] as u64) << 32 | t261[j] as u64); (t260[j].as_mut_ptr().add(8) as *mut u64).write_unaligned((t262[8 + j] as u64) << 32 | t262[j] as u64); (t260[j].as_mut_ptr().add(16) as *mut u64).write_unaligned((t263[8 + j] as u64) << 32 | t263[j] as u64); (t260[j].as_mut_ptr().add(24) as *mut u64).write_unaligned((t264[8 + j] as u64) << 32 | t264[j] as u64); (t260[j].as_mut_ptr().add(32) as *mut u64).write_unaligned((t265[8 + j] as u64) << 32 | t265[j] as u64); (t260[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t266[j]); (t260[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t267[j]); }
						let t268: R<4>;
						let t269 = bits(&t256);
						if t269.count_ones() <= 2 {
							let t270 = words4(x10);
							let t271 = words4(x11);
							let mut t272 = [0u32; 16];
							let mut t273 = t269;
							while t273 != 0 {
								let j = t273.trailing_zeros() as usize;
								t273 &= t273 - 1;
								let t274: *const u8 = ((t260.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48));
								let t275 = i43ec83f4a3e2ab28(l, lid0, splat(u32::MAX), t274, (t270[8 + j] as u64) << 32 | t270[j] as u64, (t271[8 + j] as u64) << 32 | t271[j] as u64);
								let t276: u64 = t275;
								t272[j] = t276 as u32;
								t272[8 + j] = (t276 >> 32) as u32;
							}
							t268 = regs4(t272);
						} else {
							t268 = i04604ba59332ca76(l, lid0, t256, t260.as_ptr() as *const u8, 0u32, x10, x11);
						}
						x10 = bsl_w(t256, t268, x10);
						let t277: R<4>;
						let t278 = bits(&t256);
						if t278.count_ones() <= 2 {
							let t279 = words4(x11);
							let t280 = words4(x22_8);
							let mut t281 = [0u32; 16];
							let mut t282 = t278;
							while t282 != 0 {
								let j = t282.trailing_zeros() as usize;
								t282 &= t282 - 1;
								let t283 = ie070f1a2064cd147(l, lid0, splat(u32::MAX), (t279[8 + j] as u64) << 32 | t279[j] as u64, (t280[8 + j] as u64) << 32 | t280[j] as u64);
								let t284: u64 = t283;
								t281[j] = t284 as u32;
								t281[8 + j] = (t284 >> 32) as u32;
							}
							t277 = regs4(t281);
						} else {
							t277 = i6ed99ee7df14066b(l, lid0, t256, x11, x22_8);
						}
						x11 = bsl_w(t256, t277, x11);
						if x7 {
							let t285: R<2> = R(core::array::from_fn(|r| vandq_u32(x22_40[r], vdupq_n_u32(255))));
							let t286 = splat(88u32);
							let t287 = x9 + t286;
							let t288 = t287 + x21;
							let t289 = words2(t288);
							stj_u8(t256, t285, |j| (x6 as *mut u8).add(t289[j] as usize * 1));
							let t290 = lt64(splat64(4294967295u64), x22_24);
							let mut t291 = Z2;
							let t292 = t256 & t290;
							let t293 = t256 & !t290;
							{
								t291 = bsl_r(t292, t112, t291);
							}
							{
								let t294: R<2> = lo(x22_24);
								t291 = bsl_r(t293, t294, t291);
							}
							let t295 = splat(152u32);
							let t296 = x9 + t295;
							let t297 = splat(4u32);
							let t298 = t297 * x21;
							let t299 = t296 + t298;
							let t300 = words2(t299);
							stj_u32(t256, t291, |j| (x6 as *mut u8).add(t300[j] as usize * 1));
							let t301: R<2> = R(core::array::from_fn(|r| vandq_u32(x21[r], vdupq_n_u32(255))));
							let t302 = splat(24u32);
							let t303 = x9 + t302;
							let t304 = t303 + x13;
							let t305 = words2(t304);
							stj_u8(t256, t301, |j| (x6 as *mut u8).add(t305[j] as usize * 1));
						}
						let t306: R<2> = lo(x21);
						let t307 = shlv64(splat64(1u64), t306);
						let t308 = x12 | t307;
						x12 = bsl_w(t256, t308, x12);
						let t309: R<2> = lo(x21);
						let t310 = shlv64(splat64(1u64), t309);
						let t311 = x2 | t310;
						x2 = bsl_w(t256, t311, x2);
						let t312 = x13;
						x13 = x13 - t256;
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
				let t313 = shr64(x12, (x33 as u64) as u32);
				let t314 = splat(1u32);
				let t315 = lo(t313) & t314;
				let t316 = eq64(cat_w(t315, Z2), splat64(0u64));
				let t317 = live & t316;
				{
					let t318 = splat(24u32);
					let t319 = x9 + t318;
					let t320 = t319 + x32;
					let t321 = splat((x33 as u8) as u32);
					let t322 = words2(t320);
					stj_u8(t317, t321, |j| (x6 as *mut u8).add(t322[j] as usize * 1));
					let t323 = x32;
					x32 = x32 - t317;
				}
				let t324 = x33;
				x33 = x33.wrapping_add(1u32);
			}
		}
		(*(core::ptr::addr_of_mut!(*x4) as *mut [R<4>; 1]))[0] = bsl_w(live, x10, (*(core::ptr::addr_of_mut!(*x4) as *mut [R<4>; 1]))[0]);
		(*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0] = bsl_r(live, x14, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0]);
		(*(core::ptr::addr_of_mut!(*x8) as *mut [R<2>; 1]))[0] = bsl_r(live, x13, (*(core::ptr::addr_of_mut!(*x8) as *mut [R<2>; 1]))[0]);
		let t325 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t325, res);
		live = live & !live;
	}
	res
}

/// `delta_guard_inner`.
pub(super) unsafe fn i609859dd303f75a6(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8, arg2: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x1 as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x1.wrapping_add(20usize) as *const u32).read_unaligned();
    let a3: u32 = (x1.wrapping_add(24usize) as *const u32).read_unaligned();
    let a4: u32 = (x1.wrapping_add(28usize) as *const u32).read_unaligned();
    let a5: u32 = (x1.wrapping_add(32usize) as *const u32).read_unaligned();
    let a6: u32 = (x1.wrapping_add(36usize) as *const u32).read_unaligned();
    let a7: u32 = (x1.wrapping_add(40usize) as *const u32).read_unaligned();
    let a8: u32 = (x1.wrapping_add(44usize) as *const u32).read_unaligned();
    let a9: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
    let a10: u32 = (x1.wrapping_add(8usize) as *const u32).read_unaligned();
    let a11: u32 = (x1.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x5 = [0u8; 32];
	let mut x6: bool = false;
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x8 = Z2;
	let mut x4 = Z4;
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
			let t4: R<4>;
			let t5 = bits(&live);
			let mut t6 = [0u32; 16];
			let mut t7 = t5;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, a0);
				let t9: u64 = t8 as usize as u64;
				t6[j] = t9 as u32;
				t6[8 + j] = (t9 >> 32) as u32;
			}
			t4 = regs4(t6);
			x4 = t4;
			let t10 = addrs_w(x4, live);
			if any(&live) { core::ptr::write_bytes((x5.as_mut_ptr() as *const u8) as *mut u8, 0, 32); }
			((x5.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(a1);
			((x5.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u32).write_unaligned(a2);
			((x5.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u32).write_unaligned(a3);
			((x5.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u32).write_unaligned(a4);
			((x5.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u32).write_unaligned(a5);
			((x5.as_mut_ptr() as *const u8).wrapping_add(20) as *mut u32).write_unaligned(a6);
			((x5.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u32).write_unaligned(a7);
			((x5.as_mut_ptr() as *const u8).wrapping_add(28) as *mut u32).write_unaligned(a8);
			x6 = 1i32 != 0;
			x7 = 0u32;
			loop {
				let mut t11: bool = x7 < a9;
				if t11 {
					t11 = x7 < 8u32;
				}
				if !t11 { break; }
				let t12 = x4 + splat64(320u64);
				let t13: [usize; 8] = core::array::from_fn(|j| t10[j].wrapping_add(320u64 as u64 as usize));
				let t14 = t12 + splat64(4u32.wrapping_mul(((x5.as_mut_ptr() as *const u8).wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as u64);
				let t15: [usize; 8] = core::array::from_fn(|j| t13[j].wrapping_add((4u32.wrapping_mul(((x5.as_mut_ptr() as *const u8).wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as u64) as u64 as usize));
				let t16 = ldj_u32(|j| (t15[j] as *const u8) as *const u8);
				x8 = cne_r(t16, t1);
				let t17: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(x8[r])));
				let t18 = splat(if (a10.wrapping_shr(x7 as u32) & 1u32) != 0u32 { 1 } else { 0 });
				let t19 = ceq_r(t17, t18);
				let t20 = t19 & live;
				if any(&t20) {
					x6 = 0i32 != 0;
				}
				let t21 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			if x6 {
				return;
			}
			x9 = 0u32;
			loop {
				if !(x9 < a11) { break; }
				x10 = 0u32;
				loop {
					if !(x10 < 32u32) { break; }
					(arg2.wrapping_add((x9.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)).wrapping_add(32u32).wrapping_add(x10) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(0u32);
					let t22 = x10;
					x10 = x10.wrapping_add(1u32);
				}
				let t23 = x9;
				x9 = x9.wrapping_add(1u32);
			}
		}
	}
}

/// `pcol_whole`.
pub(super) unsafe fn i60f50eb3de826f5d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> i64 {
	let mut x2: u32 = 0;
	let mut x3: i64 = 0;
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add(0usize) as *const u32).read_unaligned();
	x3 = i858d8ff0e83197a8(l, lid0, live, x0.wrapping_add(8usize), x1);
	let t0: i64;
	if ((x2) == (0u32)) {
		t0 = x3;
	} else {
		let t1 = i858d8ff0e83197a8(l, lid0, live, x0.wrapping_add(72usize), x1);
		t0 = ((x3 as u64).wrapping_shl((x2 as u64) as u32) | (t1 as u64)) as i64;
	}
	res = t0;
	return res;
}

/// `runs_arity`.
#[inline]
pub(super) unsafe fn i61236e0dd72aa90f(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(344u64);
	res = lda_u32(t0, live);
	return res;
}

/// `wv_proposed`.
pub(super) unsafe fn i61264d5f00f49882(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: R<4>, x4: R<2>) -> R<2> {
	let mut x13 = [[0u8; 200]; 8];
	let mut x8: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x9, mut x10, mut x11, mut x12, mut x14] = [Z2; 8];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 120);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 120);
	let t5 = id903ea0259d66032(l, lid0, live, t4, x2);
	x5 = i1a46d011370c78c3(l, lid0, live, t2, t5);
	let t6 = ix_on(live, t0);
	let t7 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t6, 120);
	x6 = i781c451ddbdf025e(l, lid0, live, t7, x2);
	let t8 = Z2;
	x7 = t8;
	let t9 = ix_on(live, t0);
	let t10 = ld_u64(x0b as *const u8, t9, 120);
	let t11 = ix_on(live, t0);
	let t12 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t11, 120);
	let t13 = ix_on(live, t0);
	let t14 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t13, 120);
	let t15 = ix_on(live, t0);
	let t16 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t15, 120);
	let t17 = ix_on(live, t0);
	let t18 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t17, 120);
	let t19 = ix_on(live, t0);
	let t20 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t19, 120);
	let t21 = ic0feac778f5355a9(l, lid0, live, t20, x1);
	let t22 = splat(4294967295u32);
	let t23 = i926b6ac31b2c1475(l, lid0, live, t10, t12, t14, t16, t18, x0b.wrapping_add(40u64 as usize), x0i, t21, t22, t8, t8, t8, t22);
	let t24 = ix_on(live, t0);
	let t25 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t24, 120);
	let t26 = ix_on(live, t0);
	let t27 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t26, 120);
	let t28 = ix_on(live, t0);
	let t29 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t28, 120);
	let t30 = splat(2u32);
	let t31 = i3440cf059c1b5924(l, lid0, live, t27, t29, t30);
	let t32: R<2> = lo(t31);
	let t33 = t25 + cat_w(t32, Z2);
	let t34 = lda_u32(t33, live);
	x9 = i48d43dbb69230dc9(l, lid0, live, t23.as_ptr() as *const u8, 0u32, x5, x6, t34);
	let t35 = ceq_r(x9, t22);
	let t36 = live & t35;
	{
		res = bsl_r(t36, t8, res);
		live = live & !t36;
	}
	if any(&live) {
		let t37 = splat(4u32);
		x10 = ceq_r(x6, t37);
		let t38 = ix_on(live, t0);
		let t39 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t38, 120);
		let t40: R<2>;
		let t41 = bits(&live);
		if t41.count_ones() <= 2 {
			let t42 = words4(t39);
			let t43 = words2(x5);
			let mut t44 = [0u32; 8];
			let mut t45 = t41;
			while t45 != 0 {
				let j = t45.trailing_zeros() as usize;
				t45 &= t45 - 1;
				let t46 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t42[8 + j] as u64) << 32 | t42[j] as u64) as usize as *const u8, t43[j], 2u32);
				t44[j] = t46;
			}
			t40 = regs2(t44);
		} else {
			t40 = iac98e9ce7091c25a(l, lid0, live, t39, x5, 2u32);
		}
		x11 = t40;
		let t47 = ceq_r(x11, t22);
		let t48 = x10 & t47;
		let t49 = live & t48;
		{
			res = bsl_r(t49, t8, res);
			live = live & !t49;
		}
		if any(&live) {
			let mut t50 = Z2;
			let t51 = live & x10;
			let t52 = live & !x10;
			if any(&t51) {
				let t53 = ix_on(t51, t0);
				let t54 = ld_u64(x0b as *const u8, t53, 120);
				let t55: R<2>;
				let t56 = bits(&t51);
				if t56.count_ones() <= 2 {
					let t57 = words4(t54);
					let t58 = words2(x11);
					let mut t59 = [0u32; 8];
					let mut t60 = t56;
					while t60 != 0 {
						let j = t60.trailing_zeros() as usize;
						t60 &= t60 - 1;
						let t61 = ie0e8bdcf9f4bc5c1(l, lid0, splat(u32::MAX), ((t57[8 + j] as u64) << 32 | t57[j] as u64) as usize as *const u8, t58[j]);
						t59[j] = vgetq_lane_u32::<0>(t61[0]);
					}
					t55 = regs2(t59);
				} else {
					t55 = iea812f8f4555f470(l, lid0, t51, t54, x11);
				}
				t50 = bsl_r(t51, t55, t50);
			}
			{
				t50 = bsl_r(t52, t8, t50);
			}
			x12 = t50;
			let t62 = ia68afeac8403017d(l, lid0, live, t23.as_ptr() as *const u8, 0u32, x2, x5, x9);
			let t63 = words2(live);
			for j in 0..8 { if t63[j] != 0 { core::ptr::copy(((t62.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)), ((x13.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 200); } }
			x14 = ia1e5bde1aff41bb7(l, lid0, live, x13.as_mut_ptr() as *const u8, 0u32);
			let mut t64 = live;
			loop {
				let t65 = cne_r(x14, t22);
				t64 = t64 & t65;
				if !any(&t64) { break; }
				let mut t66 = Z2;
				let t67 = t64 & x10;
				let mut t68: R<2> = x10;
				if any(&t67) {
					let t69 = cge_r(x14, x12);
					let t70 = t67 & !t69;
					let mut t71: R<2> = t69;
					if any(&t70) {
						let t72 = ix_on(t70, t0);
						let t73 = ld_u64(x0b as *const u8, t72, 120);
						let t74 = idccc724c4e36fe89(l, lid0, t70, t73, x11, x14);
						let t75 = !t74;
						t71 = bsl_r(t70, t75, t71);
					}
					t68 = bsl_r(t67, t71, t68);
				}
				let t76 = t64 & t68;
				if any(&t76) {
					t66 = t66 | t76;
				}
				let t77: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t64[r], live[r]), t66[r])));
				if any(&t77) {
					let t78 = i598527a20d7b3ad6(l, lid0, t77, t23.as_ptr() as *const u8, 0u32, x2, x5, x9, x14);
					let t79 = !t78;
					let t80 = t77 & t79;
					if any(&t80) {
						t66 = t66 | t80;
					}
					let t81: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t77[r], live[r]), t66[r])));
					if any(&t81) {
						let t82 = ix_on(t81, t0);
						let t83 = ld_u64(x0b as *const u8, t82, 120);
						let t84 = ix_on(t81, t0);
						let t85 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t84, 120);
						let t86 = ix_on(t81, t0);
						let t87 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t86, 120);
						let t88 = ix_on(t81, t0);
						let t89 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t88, 120);
						let t90 = ix_on(t81, t0);
						let t91 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t90, 120);
						let t92 = ix_on(t81, t0);
						let t93 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t92, 120);
						let t94: R<2>;
						let t95 = bits(&t81);
						if t95.count_ones() <= 2 {
							let t96 = words4(t93);
							let t97 = words2(x1);
							let mut t98 = [0u32; 8];
							let mut t99 = t95;
							while t99 != 0 {
								let j = t99.trailing_zeros() as usize;
								t99 &= t99 - 1;
								let t100 = ia8c1ceacce0f0c69(l, lid0, splat(u32::MAX), ((t96[8 + j] as u64) << 32 | t96[j] as u64) as usize as *const u8, t97[j]);
								t98[j] = t100;
							}
							t94 = regs2(t98);
						} else {
							t94 = ic0feac778f5355a9(l, lid0, t81, t93, x1);
						}
						let t101 = i926b6ac31b2c1475(l, lid0, t81, t83, t85, t87, t89, t91, x0b.wrapping_add(40u64 as usize), x0i, t22, x2, x5, x9, x14, t94);
						let t102 = x4 + x7;
						let t103 = ia94917ba778ca83b(l, lid0, t81, t101.as_ptr() as *const u8, 0u32, x1, 0i32 != 0, x3, t102);
						let t104 = x7 + t103;
						x7 = bsl_r(t81, t104, x7);
					}
				}
				let t105 = t64 & live;
				let t106 = ia1e5bde1aff41bb7(l, lid0, t105, x13.as_mut_ptr() as *const u8, 0u32);
				x14 = bsl_r(t105, t106, x14);
			}
			res = bsl_r(live, x7, res);
			live = live & !live;
		}
	}
	res
}

/// `kill_place_pass`.
#[inline]
pub(super) unsafe fn i61293251d7a0c423(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: *const u8, x4: u32, x5: u32, x6: u32, x7: u32) {
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut live = splat(u32::MAX);
	x8 = ice860f928a9372d0(l, lid0, splat(u32::MAX), x1, x2, x4, x5);
	x9 = ic69443f126937187(l, lid0, splat(u32::MAX), x1, x2, x4, x5);
	let t0 = ifea1c13c539d0861(l, lid0, x0, x3, x8, x6, (x1.wrapping_add((x2 as u64) as usize) as *const u32).read_unaligned(), x7);
	(x3.wrapping_add((x9.wrapping_add(4u32.wrapping_mul(t0)) as u64) as usize) as *mut u32).write_unaligned((x3.wrapping_add((x8.wrapping_add(4u32.wrapping_mul(x7)) as u64) as usize) as *const u32).read_unaligned());
}

/// `plan_order_order_items_n`.
pub(super) unsafe fn i61477036abe6e15c(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	if (((x2.wrapping_add(80usize) as *const u64).read_unaligned()) != (0u64)) {
		let t0 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		res = (t0.wrapping_add(320usize) as *const u32).read_unaligned();
		return res;
	}
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = (t1.wrapping_add(452usize) as *const u32).read_unaligned();
	return res;
}

/// `rr_sym_at`.
#[inline]
pub(super) unsafe fn i615bbdcd81715c06(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	res = 328u32.wrapping_add(8u32.wrapping_mul(x1)) as u64;
	return res;
}

/// `atoms_of`.
pub(super) unsafe fn i617288eb7810a06e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> [[u8; 16]; 8] {
	let mut x1_12: u32 = 0;
	let mut x1_8 = Z2;
	let mut x1_0 = Z4;
	let mut live = k;
	let mut res: [[u8; 16]; 8] = [[0u8; 16]; 8];
	if !any(&live) { return res; }
	x1_0 = splat64((0usize as *const u8) as usize as u64);
	let t0 = addrs_w(x1_0, live);
	x1_8 = Z2;
	x1_12 = 0u32;
	x1_0 = x0;
	let t1 = addrs_w(x1_0, live);
	let t2 = x0 + splat64(40u64);
	x1_8 = lda_u32(t2, live);
	let mut t3 = [[0u8; 16]; 8];
	let t4 = words4(x1_0);
	let t5 = words2(x1_8);
	for j in 0..8 { (t3[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t4[8 + j] as u64) << 32 | t4[j] as u64) as usize as *const u8); (t3[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t5[j]); (t3[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(x1_12); }
	for j in 0..8 { { res[j] = (((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `anti_rows_anti_items_n`.
#[inline]
pub(super) unsafe fn i6174a72d52e355fc(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `phase_bloom_set`.
pub(super) unsafe fn i61832cb40e1ea3a8(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: *const u8, x2b: *const u8, x2i: u32, x3: u32) {
	let [mut x4, mut x5, mut x6, mut x9] = [Z2; 4];
	let [mut x7, mut x8] = [Z4; 2];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t1, 312);
	let t3 = iota(x3);
	let mut t4x = [0u32; 8];
	let mut t4y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t4x.as_mut_ptr().add(4 * r), t3[r]); vst1q_u32(t4y.as_mut_ptr().add(4 * r), t2[r]); }
	for j in 0..8 { t4x[j] = (t4x[j] as u32).checked_div(t4y[j] as u32).unwrap_or(0) as u32; }
	x4 = R([vld1q_u32(t4x.as_ptr().add(0)), vld1q_u32(t4x.as_ptr().add(4))]);
	let t5 = iota(x0i);
	let t6 = ix_on(live, t5);
	let t7 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t6, 48);
	x5 = i5845be1e213cca04(l, lid0, live, t7, x4);
	let t8 = ix_on(live, t0);
	let t9 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t8, 312);
	x6 = id6a5a87afdb46d2f(l, lid0, live, t9);
	let t10 = ix_on(live, t5);
	let t11 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t10, 48);
	let t12 = ix_on(live, t0);
	let t13 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t12, 312);
	let mut t14x = [0u32; 8];
	let mut t14y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t14x.as_mut_ptr().add(4 * r), t3[r]); vst1q_u32(t14y.as_mut_ptr().add(4 * r), t13[r]); }
	for j in 0..8 { t14x[j] = (t14x[j] as u32).checked_rem(t14y[j] as u32).unwrap_or(0) as u32; }
	let t15: R<2> = R([vld1q_u32(t14x.as_ptr().add(0)), vld1q_u32(t14x.as_ptr().add(4))]);
	x7 = i91cc4bcc9ce1ac29(l, lid0, live, x2b.wrapping_add(232u64 as usize), x2i, t11, x5, t15);
	let t16 = splat64(0u64);
	let t17 = Z2;
	x8 = ic8a967ae038bc584(l, lid0, live, t16, t17, x7);
	let t18 = ix_on(live, t5);
	let t19 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t18, 48);
	let t20 = x4 * x6;
	let t21 = shr64(x7, 32u64 as u32);
	let t22: R<2> = lo(t21);
	let t23 = splat(1u32);
	let t24 = x6 - t23;
	let t25 = t22 & t24;
	let t26 = t20 + t25;
	x9 = i90030c83b6b4079c(l, lid0, live, x1, t19, x6, t26);
	let t27: R<2> = lo(x8);
	let t28 = icec81c4cac42541e(l, lid0, live, x1, x9, t27);
	let t29 = shr64(x8, 32u64 as u32);
	let t30: R<2> = lo(t29);
	let t31 = cne_r(t30, t17);
	let t32 = live & t31;
	{
		let t33 = shr64(x8, 32u64 as u32);
		let t34: R<2> = lo(t33);
		let t35 = icec81c4cac42541e(l, lid0, t32, x1.wrapping_add(4u64 as usize), x9, t34);
	}
}

/// `consolidate_ranks_items_inner`.
pub(super) unsafe fn i61b7c7779f9ce11a(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i7cd00b3c5731a7a7(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i7cd00b3c5731a7a7(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `wave_semi_write_items_n`.
#[inline]
pub(super) unsafe fn i61be20f1050b4d30(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = ib088d4c63183690b(l, lid0, live, t0);
	return res;
}

/// `wv_key_hash`.
pub(super) unsafe fn i61f6438d28732ad7(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1b: *const u8, x1i: u32, x2: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let mut x3 = Z2;
	let mut x5 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(2654435769u32);
	x3 = t0 ^ x0;
	x4 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = bits(&t1);
		if t2.count_ones() <= 2 {
			let mut t3 = t2;
			while t3 != 0 {
				let j = t3.trailing_zeros() as usize;
				t3 &= t3 - 1;
				let t4 = words2(x2);
				let mut x2_j: u32 = t4[j];
				let t5 = words2(x3);
				let mut x3_j: u32 = t5[j];
				let mut x4_j: u32 = x4;
				let t6 = words4(x5);
				let mut x5_j: u64 = (t6[8 + j] as u64) << 32 | t6[j] as u64;
				loop {
					if !(x4_j < x2_j) { break; }
					x5_j = ((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(128)).wrapping_add((x4_j as u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
					x3_j = (x3_j ^ (x5_j as u32)).wrapping_mul(2246822519u32);
					x3_j = (x3_j ^ (x5_j.wrapping_shr(32u64 as u32) as u32)).wrapping_mul(3266489917u32);
					let t7 = x4_j;
					x4_j = x4_j.wrapping_add(1u32);
				}
				let mut t8 = words2(x3);
				t8[j] = x3_j as u32;
				x3 = regs2(t8);
				let mut t9 = words4(x5);
				t9[j] = x5_j as u32;
				t9[8 + j] = (x5_j as u64 >> 32) as u32;
				x5 = regs4(t9);
			}
			break;
		}
		let t10 = splat(x4);
		let t11 = clt_r(t10, x2);
		t1 = t1 & t11;
		if !any(&t1) { break; }
		let t12 = iota(x1i);
		let t13 = ix_on(t1, t12);
		x5 = ld_u64(x1b.wrapping_add((x4 as u64).wrapping_mul(8u64) as usize) as *const u8, t13, 128);
		let t14: R<2> = lo(x5);
		let t15 = x3 ^ t14;
		let t16 = splat(2246822519u32);
		let t17 = t15 * t16;
		x3 = bsl_r(t1, t17, x3);
		let t18 = shr64(x5, 32u64 as u32);
		let t19: R<2> = lo(t18);
		let t20 = x3 ^ t19;
		let t21 = splat(3266489917u32);
		let t22 = t20 * t21;
		x3 = bsl_r(t1, t22, x3);
		let t23 = t1 & live;
		let t24 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t25: R<2> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32((15u32 & 31) as i32)))));
	res = x3 ^ t25;
	return res;
}

/// `wv_chain_at`.
#[inline]
pub(super) unsafe fn i62155d9512bf46fa(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(((x0.wrapping_add(488usize) as *const u32).read_unaligned().wrapping_add(4u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `merge_passes_inner`.
pub(super) unsafe fn i62282dfb1bc751a8(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: *const u8 = core::ptr::null();
	let [mut x12_16, mut x12_20] = [Z2; 2];
	let mut x12_0 = Z4;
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
	let t2 = cge_r(t0, t1);
	let t3 = !t2;
	let mut t4: R<2> = t2;
	if any(&t3) {
		let t5: R<2>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 8];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = regs2(t7);
		} else {
			let t10 = ia64281cdbdba3f28(l, lid0, t3, arg5);
			t5 = splat(if t10 { u32::MAX } else { 0 });
		}
		t4 = bsl_r(t3, t5, t4);
	}
	{
		live = live & !t4;
	}
	if any(&live) {
		let t11 = i57a1c2a52ee79454(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t14, 48);
		let t16 = ia57580007c500a69(l, lid0, live, t12, t15);
		let t17 = ix_on(live, t13);
		x12_0 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t17, 64);
		let t18 = addrs_w(x12_0, live);
		let t19 = ix_on(live, t13);
		x12_16 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(16) as *const u8, t19, 64);
		let t20 = ix_on(live, t13);
		x12_20 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(20) as *const u8, t20, 64);
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t21 = ix_on(live, t13);
		let t22 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t21, 48);
		i2405b50cb6f6e99c(l, lid0, live, t11.as_ptr() as *const u8, 0u32, x12_0, 12u32, x12_0, x12_16, x12_20, t22, x10);
	}
}

/// `merge_digests_items_inner`.
pub(super) unsafe fn i6272a1201e6ffce3(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i9689f57f3c68710f(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i9689f57f3c68710f(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `packed_perm`.
pub(super) unsafe fn i628b15295eef7236(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> *const u8 {
	let mut x2: *const u8 = core::ptr::null();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	let t0 = ie0ed307f4b175115(l, lid0, live, x0, 40u32, 8u32);
	x2 = x0.wrapping_add((t0 as u64) as usize);
	x3 = 0u32;
	x4 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	't1: loop {
		if !(x3 < x4) { break; }
		if (((x2.wrapping_add((((x3).wrapping_mul(200u32)) as u64) as usize).wrapping_add(0usize) as *const u32).read_unaligned()) == (x1)) {
			res = x2.wrapping_add((x3.wrapping_mul(200u32) as u64) as usize);
			return res;
		}
		let t2 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	res = 0u64 as u64 as usize as *const u8;
	return res;
}

