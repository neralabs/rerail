//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `po_walk`.
pub(super) unsafe fn i947b40542ea825d8(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, mut x2: R<4>, x3: R<2>, x4: &mut R<4>, x5: &mut R<2>, x6: *const u8, x7: bool, x8: &mut R<2>) -> R<2> {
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
				let t45 = i3ad5e87615cef571(l, lid0, t43, x0, x1b, x1i, t44, x2, &mut x19);
				let t46 = ceq_r(x19, t3);
				let t47 = t43 & !t46;
				let mut t48: R<2> = t46;
				if any(&t47) {
					let t49 = splat(x18);
					let t50 = i7908f16e65b14710(l, lid0, t47, x0, x1b, x1i, t49, x2);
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
					let t55 = i4bc5964da5a5b8b4(l, lid0, t53, x0, x1b, x1i, t54, x2);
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
						let t127 = i60f1dc78cb417d69(l, lid0, t124, x0, x1b, x1i, t126);
						t125 = bsl_r(t124, t127, t125);
					}
					let t128 = t113 & t125;
					let mut t129: R<2> = t125;
					if any(&t128) {
						let t130 = splat(x25);
						let t131 = i7908f16e65b14710(l, lid0, t128, x0, x1b, x1i, t130, x2);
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
						let t165 = i60f1dc78cb417d69(l, lid0, t163, x0, x1b, x1i, x27);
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
							let t171 = i7908f16e65b14710(l, lid0, t169, x0, x1b, x1i, x27, x2);
							let t172 = !t171;
							t170 = bsl_r(t169, t172, t170);
						}
						let t173 = t168 & t170;
						if any(&t173) {
							t138 = t138 | t173;
						}
						let t174: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t168[r], live[r]), t138[r])));
						if any(&t174) {
							let t175 = i4bc5964da5a5b8b4(l, lid0, t174, x0, x1b, x1i, x27, x2);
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
								let t183 = i3ad5e87615cef571(l, lid0, t182, x0, x1b, x1i, x27, x2, &mut x29);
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
		}
		(*(core::ptr::addr_of_mut!(*x4) as *mut [R<4>; 1]))[0] = bsl_w(live, x10, (*(core::ptr::addr_of_mut!(*x4) as *mut [R<4>; 1]))[0]);
		(*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0] = bsl_r(live, x14, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0]);
		(*(core::ptr::addr_of_mut!(*x8) as *mut [R<2>; 1]))[0] = bsl_r(live, x13, (*(core::ptr::addr_of_mut!(*x8) as *mut [R<2>; 1]))[0]);
		let t317 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t317, res);
		live = live & !live;
	}
	res
}

/// `rel_own`.
#[inline]
pub(super) unsafe fn i947fcedc5fa78b41(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = splat(40u32);
	let t1 = x1 + t0;
	res = id99151583d553e8f(l, lid0, live, x0, t1, x2, x3);
	return res;
}

/// `delta_walk`.
#[inline]
pub(super) unsafe fn i9495b31cd8f4dbb3(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32) {
	let mut live = k;
	let t0 = ne64(x0, splat64(0u64));
	let t1 = live & t0;
	{
		let t2 = x0 + splat64(1u64.wrapping_mul(4u64));
		let t3 = splat(x1);
		let t4 = i53c6808f93654530(l, lid0, t1, t2, t3);
	}
}

/// `cache_col`.
#[inline]
pub(super) unsafe fn i94d9672ba2518313(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x1 as u64) as usize).wrapping_add(8usize).wrapping_add((2u32.wrapping_mul(x2) as u64) as usize) as *const u16).read_unaligned() as u32;
	return res;
}

/// `wave_head_scan_inner`.
pub(super) unsafe fn i94df9900b2ea0f04(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x25: [R<2>; 6] = [Z2; 6];
	let mut x69: [R<2>; 6] = [Z2; 6];
	let mut x74: [R<2>; 6] = [Z2; 6];
	let mut x79: [R<2>; 6] = [Z2; 6];
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: *const u8 = core::ptr::null();
	let mut x14: *const u8 = core::ptr::null();
	let mut x15: *const u8 = core::ptr::null();
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: u32 = 0;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x22: u32 = 0;
	let mut x24: u32 = 0;
	let mut x28: *const u8 = core::ptr::null();
	let mut x31: u32 = 0;
	let mut x33: u32 = 0;
	let mut x39: u32 = 0;
	let mut x41: u32 = 0;
	let mut x47: u32 = 0;
	let mut x50: u32 = 0;
	let mut x52: u32 = 0;
	let mut x59: u32 = 0;
	let mut x60: u32 = 0;
	let mut x62: u32 = 0;
	let mut x66: u32 = 0;
	let mut x68: u32 = 0;
	let mut x71: u32 = 0;
	let mut x73: u32 = 0;
	let mut x78: u32 = 0;
	let [mut x21, mut x26, mut x27, mut x29, mut x30, mut x34, mut x35, mut x36, mut x37, mut x38, mut x40, mut x42, mut x44, mut x45, mut x48, mut x49, mut x51, mut x53, mut x54, mut x55, mut x57, mut x58, mut x61, mut x63, mut x64, mut x65, mut x67, mut x70, mut x72, mut x75, mut x76, mut x77, mut x80, mut x81, mut x82] = [Z2; 35];
	let [mut x23, mut x32, mut x43, mut x46, mut x56] = [Z4; 5];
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
		x11 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x14 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x15 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x16 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x17 = (arg2 as *const u32).read_unaligned();
		x18 = (arg2.wrapping_add(12usize) as *const u32).read_unaligned();
		x19 = (arg2.wrapping_add(8usize) as *const u32).read_unaligned();
		x20 = ib088d4c63183690b(l, lid0, live, x15);
		let t11 = Z2;
		x21 = t11;
		let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t15 = ibd9704073a446717(l, lid0, live, arg1, t12, t13, 5u32, x18, 2u32, t14);
		x23 = splat64(0u64);
		x24 = 0u32;
		loop {
			if !(x24 < x20) { break; }
			let t16 = i9ba69ee2abfd940c(l, lid0, live, x11, x14, x15, x24, x17, x18);
			let t17 = splat(4294967295u32);
			let t18 = cne_r(t16, t17);
			let t19 = live & t18;
			let mut t20: R<2> = t18;
			if any(&t19) {
				let t21: R<2>;
				let t22 = bits(&t19);
				if t22.count_ones() <= 2 {
					let mut t23 = [0u32; 8];
					let mut t24 = t22;
					while t24 != 0 {
						let j = t24.trailing_zeros() as usize;
						t24 &= t24 - 1;
						let t25 = id887d226177c4365(l, lid0, splat(u32::MAX), x11, x14, x15, x24, x17);
						t23[j] = vgetq_lane_u32::<0>(t25[0]);
					}
					t21 = regs2(t23);
				} else {
					t21 = id887d226177c4365(l, lid0, t19, x11, x14, x15, x24, x17);
				}
				t20 = bsl_r(t19, t21, t20);
			}
			let t26 = live & t20;
			{
				let t27 = x21;
				x21 = x21 - t26;
			}
			let t28 = splat(x24);
			let t29 = t15.as_ptr();
			x26 = i5fa897ab89608919(l, lid0, live, arg0, x11, x12, x13, x14, t29, x15, x16, t28, x17, x18, &mut x25);
			let t30 = cne_r(x26, t17);
			let t31 = live & t30;
			let mut t32: R<2> = t30;
			if any(&t31) {
				let t33: R<2>;
				let t34 = bits(&t31);
				if t34.count_ones() <= 2 {
					let t35 = words2(x26);
					let t36 = words2(x25[1]);
					let mut t37 = [0u32; 8];
					let mut t38 = t34;
					while t38 != 0 {
						let j = t38.trailing_zeros() as usize;
						t38 &= t38 - 1;
						let t39 = ie0112162f73f8e47(l, lid0, x16, t35[j], t36[j], x19);
						t37[j] = vgetq_lane_u32::<0>(t39[0]);
					}
					t33 = regs2(t37);
				} else {
					t33 = i488a5356ac379b52(l, lid0, t31, x16, x26, x25[1], x19);
				}
				t32 = bsl_r(t31, t33, t32);
			}
			let t40 = live & t32;
			{
				let t41 = x21;
				x21 = x21 - t40;
			}
			let t42 = x24;
			x24 = x24.wrapping_add(1u32);
		}
		let t43 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t44 = id97af64fc56f8a79(l, lid0, live, t43);
		x27 = splat(t44);
		let t45 = cgt_r(x21, t11);
		let t46 = live & t45;
		let mut t47: R<2> = t45;
		if any(&t46) {
			let t48 = x27 + x21;
			let t49 = splat(32u32);
			let t50 = t49 * t48;
			let t51 = splat(480u32);
			let t52 = t51 + t50;
			let t53 = cat_w(lo(t52), Z2);
			let t54 = i232d6db3e563b71e(l, lid0, t46, arg5, 14u32, t53);
			let t55 = !t54;
			t47 = bsl_r(t46, t55, t47);
		}
		let t56 = live & t47;
		{
			live = live & !t56;
		}
		if any(&live) {
			x28 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let mut t57: bool = (x28.wrapping_add(352usize) as *const u32).read_unaligned() != 0u32;
			if t57 {
				t57 = (x28.wrapping_add(360usize) as *const u32).read_unaligned() == 0u32;
			}
			if t57 {
				x29 = t11;
				x30 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x31 = 0u32;
				loop {
					if !(x31 < 8u32) { break; }
					let mut t58 = Z2;
					let t59 = icc4d9245d95b658a(l, lid0, live, x14, x18.wrapping_mul(8u32).wrapping_add(x31));
					if !(t59) {
						t58 = t58 | live;
					}
					let t60: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(live[r], live[r]), t58[r])));
					if any(&t60) {
						let t61 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						x30 = bsl_r(t60, t61, x30);
						let t62: R<4>;
						let t63 = bits(&t60);
						if t63.count_ones() <= 2 {
							let mut t64 = [0u32; 16];
							let mut t65 = t63;
							while t65 != 0 {
								let j = t65.trailing_zeros() as usize;
								t65 &= t65 - 1;
								let t66: u32 = (arg1.wrapping_add((5u32.wrapping_add(x31) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
								let t67 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, t66);
								let t68: u64 = t67 as usize as u64;
								t64[j] = t68 as u32;
								t64[8 + j] = (t68 >> 32) as u32;
							}
							t62 = regs4(t64);
						} else {
							let t69: u32 = (arg1.wrapping_add((5u32.wrapping_add(x31) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
							let t70 = if760e5411abc21d8(l, lid0, t60, arg0, t69);
							t62 = splat64(t70 as usize as u64);
						}
						x32 = t62;
						let t71 = addrs_w(x32, t60);
						let t72: R<2>;
						let t73 = bits(&t60);
						if t73.count_ones() <= 2 {
							let t74 = words4(x32);
							let mut t75 = [0u32; 8];
							let mut t76 = t73;
							while t76 != 0 {
								let j = t76.trailing_zeros() as usize;
								t76 &= t76 - 1;
								let t77 = idd17666eae9f8eed(l, lid0, splat(u32::MAX), ((t74[8 + j] as u64) << 32 | t74[j] as u64) as usize as *const u8);
								t75[j] = if t77 { u32::MAX } else { 0 };
							}
							t72 = regs2(t75);
						} else {
							t72 = idf1bf0d3e4699a50(l, lid0, t60, x32);
						}
						let t78 = t60 & t72;
						{
							let t79 = x32 + splat64(332u64);
							let t80: [usize; 8] = core::array::from_fn(|j| t71[j].wrapping_add(332u64 as u64 as usize));
							let t81 = ldj_u32(|j| (t80[j] as *const u8) as *const u8);
							let t82 = x29 + t81;
							x29 = bsl_r(t78, t82, x29);
						}
					}
					let t83 = x31;
					x31 = x31.wrapping_add(1u32);
				}
				x33 = 0u32;
				let mut t84 = live;
				loop {
					let t85: R<2>;
					let t86 = bits(&t84);
					if t86.count_ones() <= 2 {
						let mut t87 = [0u32; 8];
						let mut t88 = t86;
						while t88 != 0 {
							let j = t88.trailing_zeros() as usize;
							t88 &= t88 - 1;
							let t89 = i5970ec8cf571d498(l, lid0, splat(u32::MAX), x14);
							t87[j] = t89;
						}
						t85 = regs2(t87);
					} else {
						let t90 = i5970ec8cf571d498(l, lid0, t84, x14);
						t85 = splat(t90);
					}
					let t91 = splat(x33);
					let t92 = clt_r(t91, t85);
					t84 = t84 & t92;
					if !any(&t84) { break; }
					let t93: R<2>;
					let t94 = bits(&t84);
					if t94.count_ones() <= 2 {
						let mut t95 = [0u32; 8];
						let mut t96 = t94;
						while t96 != 0 {
							let j = t96.trailing_zeros() as usize;
							t96 &= t96 - 1;
							let t97 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x14, x33, 4u32);
							t95[j] = t97;
						}
						t93 = regs2(t95);
					} else {
						let t98 = i4e5e03d51a50f3d7(l, lid0, t84, x14, x33, 4u32);
						t93 = splat(t98);
					}
					x34 = t93;
					let t99 = splat(4294967295u32);
					let t100 = cne_r(x34, t99);
					let t101: R<2> = R(core::array::from_fn(|r| vshlq_u32(x34[r], vdupq_n_s32(-3))));
					let t102 = splat(x18);
					let t103 = ceq_r(t101, t102);
					let t104 = t100 & t103;
					let t105 = t84 & t104;
					let mut t106: R<2> = t104;
					if any(&t105) {
						let t107: R<2>;
						let t108 = bits(&t105);
						if t108.count_ones() <= 2 {
							let t109 = words2(x34);
							let mut t110 = [0u32; 8];
							let mut t111 = t108;
							while t111 != 0 {
								let j = t111.trailing_zeros() as usize;
								t111 &= t111 - 1;
								let t112 = icc4d9245d95b658a(l, lid0, splat(u32::MAX), x14, t109[j]);
								t110[j] = if t112 { u32::MAX } else { 0 };
							}
							t107 = regs2(t110);
						} else {
							let t113 = splat64(x14 as usize as u64);
							t107 = i8012ae76150c141c(l, lid0, t105, t113, x34);
						}
						t106 = bsl_r(t105, t107, t106);
					}
					let t114 = t84 & t106;
					if any(&t114) {
						let t115: R<2>;
						let t116 = bits(&t114);
						if t116.count_ones() <= 2 {
							let mut t117 = [0u32; 8];
							let mut t118 = t116;
							while t118 != 0 {
								let j = t118.trailing_zeros() as usize;
								t118 &= t118 - 1;
								let t119 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x14, x33, 2u32);
								t117[j] = t119;
							}
							t115 = regs2(t117);
						} else {
							let t120 = i4e5e03d51a50f3d7(l, lid0, t114, x14, x33, 2u32);
							t115 = splat(t120);
						}
						let t121: R<2>;
						let t122 = bits(&t114);
						if t122.count_ones() <= 2 {
							let t123 = words2(t115);
							let mut t124 = [0u32; 8];
							let mut t125 = t122;
							while t125 != 0 {
								let j = t125.trailing_zeros() as usize;
								t125 &= t125 - 1;
								let t126 = ifdbc22b1ff5e4746(l, lid0, splat(u32::MAX), arg0, t123[j]);
								t124[j] = t126;
							}
							t121 = regs2(t124);
						} else {
							let t127 = splat64(arg0 as usize as u64);
							t121 = if026991bc18d4f25(l, lid0, t114, t127, t115);
						}
						let t128 = x29 + t121;
						x29 = bsl_r(t114, t128, x29);
					}
					let t129 = t84 & live;
					let t130 = x33;
					x33 = x33.wrapping_add(1u32);
				}
				let t131 = live & x30;
				if any(&t131) {
					let t132 = splat(16u32);
					x35 = t132;
					let mut t133 = t131;
					loop {
						let t134 = bits(&t133);
						if t134.count_ones() <= 2 {
							let mut t135 = t134;
							while t135 != 0 {
								let j = t135.trailing_zeros() as usize;
								t135 &= t135 - 1;
								let t136 = words2(x29);
								let mut x29_j: u32 = t136[j];
								let t137 = words2(x35);
								let mut x35_j: u32 = t137[j];
								loop {
									if !(x35_j < 2u32.wrapping_mul(x29_j)) { break; }
									x35_j = x35_j.wrapping_mul(2u32);
								}
								let mut t138 = words2(x35);
								t138[j] = x35_j as u32;
								x35 = regs2(t138);
							}
							break;
						}
						let t139 = splat(2u32);
						let t140 = t139 * x29;
						let t141 = clt_r(x35, t140);
						t133 = t133 & t141;
						if !any(&t133) { break; }
						let t142 = x35 * t139;
						x35 = bsl_r(t133, t142, x35);
					}
					x36 = t11;
					let t143: R<2>;
					let t144 = bits(&t131);
					if t144.count_ones() <= 2 {
						let t145 = words2(x35);
						let mut t146 = [0u32; 8];
						let mut t147 = t144;
						while t147 != 0 {
							let j = t147.trailing_zeros() as usize;
							t147 &= t147 - 1;
							let t148 = ifecf60dd9925c101(l, lid0, splat(u32::MAX), t145[j]);
							t146[j] = t148;
						}
						t143 = regs2(t146);
					} else {
						t143 = i74cc5bcae0ac2465(l, lid0, t131, x35);
					}
					let t149 = splat(4u32);
					let t150 = t143 + t149;
					let t151 = splat(160u32);
					x37 = t150 + t151;
					let t152: R<2>;
					let t153 = bits(&t131);
					if t153.count_ones() <= 2 {
						let mut t154 = [0u32; 8];
						let mut t155 = t153;
						while t155 != 0 {
							let j = t155.trailing_zeros() as usize;
							t155 &= t155 - 1;
							let t156 = ib846f7897e457be9(l, lid0, splat(u32::MAX), x11);
							t154[j] = t156;
						}
						t152 = regs2(t154);
					} else {
						let t157 = ib846f7897e457be9(l, lid0, t131, x11);
						t152 = splat(t157);
					}
					x38 = t152;
					x39 = 0u32;
					let mut t158 = t131;
					loop {
						let t159 = splat(x39);
						let t160 = clt_r(t159, x38);
						t158 = t158 & t160;
						if !any(&t158) { break; }
						let mut t161 = Z2;
						let t162: R<2>;
						let t163 = bits(&t158);
						if t163.count_ones() <= 2 {
							let mut t164 = [0u32; 8];
							let mut t165 = t163;
							while t165 != 0 {
								let j = t165.trailing_zeros() as usize;
								t165 &= t165 - 1;
								let t166 = i41c38be3e37bfd23(l, lid0, splat(u32::MAX), x11, x39);
								t164[j] = t166;
							}
							t162 = regs2(t164);
						} else {
							let t167 = i41c38be3e37bfd23(l, lid0, t158, x11, x39);
							t162 = splat(t167);
						}
						let t168: R<2>;
						let t169 = bits(&t158);
						if t169.count_ones() <= 2 {
							let t170 = words2(t162);
							let mut t171 = [0u32; 8];
							let mut t172 = t169;
							while t172 != 0 {
								let j = t172.trailing_zeros() as usize;
								t172 &= t172 - 1;
								let t173 = i5360d3009e6c665d(l, lid0, splat(u32::MAX), x11, t170[j]);
								t171[j] = t173;
							}
							t168 = regs2(t171);
						} else {
							let t174 = splat64(x11 as usize as u64);
							t168 = ic4722b9aa74024dd(l, lid0, t158, t174, t162);
						}
						let t175 = splat(24u32);
						let t176 = t168 + t175;
						let t177 = ix_on(t158, t176);
						x40 = ld_u32(x11 as *const u8, t177, 1);
						x41 = 1u32;
						let mut t178 = t158;
						loop {
							let t179 = splat(x41);
							let t180 = clt_r(t179, x40);
							t178 = t178 & t180;
							if !any(&t178) { break; }
							let mut t181 = Z2;
							let t182: R<2>;
							let t183 = bits(&t178);
							if t183.count_ones() <= 2 {
								let mut t184 = [0u32; 8];
								let mut t185 = t183;
								while t185 != 0 {
									let j = t185.trailing_zeros() as usize;
									t185 &= t185 - 1;
									let t186 = i4fbac0142d7a0b01(l, lid0, splat(u32::MAX), x11, x14, x18, x39, x41);
									t184[j] = vgetq_lane_u32::<0>(t186[0]);
								}
								t182 = regs2(t184);
							} else {
								t182 = i4fbac0142d7a0b01(l, lid0, t178, x11, x14, x18, x39, x41);
							}
							x42 = t182;
							let t187 = ceq_r(x42, t11);
							let t188 = t178 & !t187;
							let mut t189: R<2> = t187;
							if any(&t188) {
								let t190: R<2>;
								let t191 = bits(&t188);
								if t191.count_ones() <= 2 {
									let t192 = words2(x42);
									let mut t193 = [0u32; 8];
									let mut t194 = t191;
									while t194 != 0 {
										let j = t194.trailing_zeros() as usize;
										t194 &= t194 - 1;
										let t195 = i82fab63c310d2a14(l, lid0, splat(u32::MAX), x11, x14, x18, x39, x41, t192[j]);
										t193[j] = vgetq_lane_u32::<0>(t195[0]);
									}
									t190 = regs2(t193);
								} else {
									t190 = i0b855fea1ad32faa(l, lid0, t188, x11, x14, x18, x39, x41, x42);
								}
								let t196 = !t190;
								t189 = bsl_r(t188, t196, t189);
							}
							let t197 = t178 & t189;
							if any(&t197) {
								t181 = t181 | t197;
							}
							let t198: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t178[r], live[r]), t181[r])));
							if any(&t198) {
								let t199 = splat(1u32);
								let t200 = x42 - t199;
								let t201 = splat(255u32);
								let t202 = t200 & t201;
								let t203 = splat(5u32);
								let t204 = t203 + t202;
								let t205 = ix_on(t198, t204);
								let t206 = arg1 as *const u32;
								let mut t207 = Z2;
								let t208 = words2(t205);
								t207 = ldj_u32(|j| t206.add(t208[j] as usize) as *const u8);
								let t209: R<4>;
								let t210 = bits(&t198);
								if t210.count_ones() <= 2 {
									let t211 = words2(t207);
									let mut t212 = [0u32; 16];
									let mut t213 = t210;
									while t213 != 0 {
										let j = t213.trailing_zeros() as usize;
										t213 &= t213 - 1;
										let t214 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, t211[j]);
										let t215: u64 = t214 as usize as u64;
										t212[j] = t215 as u32;
										t212[8 + j] = (t215 >> 32) as u32;
									}
									t209 = regs4(t212);
								} else {
									let t216 = splat64(arg0 as usize as u64);
									t209 = i09ae6b003498f218(l, lid0, t198, t216, t207);
								}
								x43 = t209;
								let t217 = addrs_w(x43, t198);
								let t218: R<2>;
								let t219 = bits(&t198);
								if t219.count_ones() <= 2 {
									let t220 = words4(x43);
									let mut t221 = [0u32; 8];
									let mut t222 = t219;
									while t222 != 0 {
										let j = t222.trailing_zeros() as usize;
										t222 &= t222 - 1;
										let t223 = idd17666eae9f8eed(l, lid0, splat(u32::MAX), ((t220[8 + j] as u64) << 32 | t220[j] as u64) as usize as *const u8);
										t221[j] = if t223 { u32::MAX } else { 0 };
									}
									t218 = regs2(t221);
								} else {
									t218 = idf1bf0d3e4699a50(l, lid0, t198, x43);
								}
								let mut t224 = Z2;
								let t225 = t198 & t218;
								let t226 = t198 & !t218;
								{
									let t227 = x43 + splat64(332u64);
									let t228: [usize; 8] = core::array::from_fn(|j| t217[j].wrapping_add(332u64 as u64 as usize));
									let t229 = ldj_u32(|j| (t228[j] as *const u8) as *const u8);
									t224 = bsl_r(t225, t229, t224);
								}
								{
									t224 = bsl_r(t226, t11, t224);
								}
								x44 = t224;
								x45 = t132;
								let mut t230 = t198;
								loop {
									let t231 = bits(&t230);
									if t231.count_ones() <= 2 {
										let mut t232 = t231;
										while t232 != 0 {
											let j = t232.trailing_zeros() as usize;
											t232 &= t232 - 1;
											let t233 = words2(x44);
											let mut x44_j: u32 = t233[j];
											let t234 = words2(x45);
											let mut x45_j: u32 = t234[j];
											loop {
												if !(x45_j < 2u32.wrapping_mul(x44_j)) { break; }
												x45_j = x45_j.wrapping_mul(2u32);
											}
											let mut t235 = words2(x45);
											t235[j] = x45_j as u32;
											x45 = regs2(t235);
										}
										break;
									}
									let t236 = splat(2u32);
									let t237 = t236 * x44;
									let t238 = clt_r(x45, t237);
									t230 = t230 & t238;
									if !any(&t230) { break; }
									let t239 = x45 * t236;
									x45 = bsl_r(t230, t239, x45);
								}
								let t240 = x36;
								x36 = x36 - t198;
								let t241 = x45 + x44;
								let t242 = t149 * t241;
								let t243 = x37 + t242;
								x37 = bsl_r(t198, t243, x37);
							}
							let t244 = t178 & live;
							let t245 = x41;
							x41 = x41.wrapping_add(1u32);
						}
						let t246 = t158 & live;
						let t247 = x39;
						x39 = x39.wrapping_add(1u32);
					}
					let t248 = splat(8u32);
					let t249 = cgt_r(x36, t248);
					let t250 = t131 & t249;
					if any(&t250) {
						ie156a8186161e7b1(l, lid0, t250, x28, arg5, 5u32);
						live = live & !t250;
					}
					let t251 = t131 & live;
					if any(&t251) {
						let t252 = cat_w(lo(x37), Z2);
						let t253 = i232d6db3e563b71e(l, lid0, t251, arg5, 15u32, t252);
						let t254 = !t253;
						let t255 = t251 & t254;
						{
							live = live & !t255;
						}
						let t256 = t251 & live;
						if any(&t256) {
							let t257: R<4>;
							let t258 = bits(&t256);
							if t258.count_ones() <= 2 {
								let mut t259 = [0u32; 16];
								let mut t260 = t258;
								while t260 != 0 {
									let j = t260.trailing_zeros() as usize;
									t260 &= t260 - 1;
									let t261 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
									let t262: u64 = t261 as usize as u64;
									t259[j] = t262 as u32;
									t259[8 + j] = (t262 >> 32) as u32;
								}
								t257 = regs4(t259);
							} else {
								let t263 = if760e5411abc21d8(l, lid0, t256, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
								t257 = splat64(t263 as usize as u64);
							}
							x46 = t257;
							let t264 = addrs_w(x46, t256);
							x47 = 0u32;
							let mut t265 = t256;
							loop {
								let t266 = splat(x47);
								let t267 = clt_r(t266, x35);
								t265 = t265 & t267;
								if !any(&t265) { break; }
								let t268 = x46 + splat64(328u32.wrapping_add(4u32.wrapping_mul(x47)) as u64);
								let t269: [usize; 8] = core::array::from_fn(|j| t264[j].wrapping_add((328u32.wrapping_add(4u32.wrapping_mul(x47)) as u64) as u64 as usize));
								sta_u32(t268, t265, t11);
								let t270 = t265 & live;
								let t271 = x47;
								x47 = x47.wrapping_add(1u32);
							}
							let t272 = x46 + splat64(320u64);
							let t273: [usize; 8] = core::array::from_fn(|j| t264[j].wrapping_add(320u64 as u64 as usize));
							sta_u32(t272, t256, x35);
							let t274: R<2>;
							let t275 = bits(&t256);
							if t275.count_ones() <= 2 {
								let t276 = words2(x35);
								let mut t277 = [0u32; 8];
								let mut t278 = t275;
								while t278 != 0 {
									let j = t278.trailing_zeros() as usize;
									t278 &= t278 - 1;
									let t279 = ifecf60dd9925c101(l, lid0, splat(u32::MAX), t276[j]);
									t277[j] = t279;
								}
								t274 = regs2(t277);
							} else {
								t274 = i74cc5bcae0ac2465(l, lid0, t256, x35);
							}
							let t280: R<2> = lo(t274);
							let t281 = x46 + cat_w(t280, Z2);
							sta_u32(t281, t256, x36);
							x48 = t11;
							let t282: R<2>;
							let t283 = bits(&t256);
							if t283.count_ones() <= 2 {
								let t284 = words2(x35);
								let mut t285 = [0u32; 8];
								let mut t286 = t283;
								while t286 != 0 {
									let j = t286.trailing_zeros() as usize;
									t286 &= t286 - 1;
									let t287 = ifecf60dd9925c101(l, lid0, splat(u32::MAX), t284[j]);
									t285[j] = t287;
								}
								t282 = regs2(t285);
							} else {
								t282 = i74cc5bcae0ac2465(l, lid0, t256, x35);
							}
							let t288 = t282 + t149;
							x49 = t288 + t151;
							x50 = 0u32;
							let mut t289 = t256;
							loop {
								let t290 = splat(x50);
								let t291 = clt_r(t290, x38);
								t289 = t289 & t291;
								if !any(&t289) { break; }
								let mut t292 = Z2;
								let t293: R<2>;
								let t294 = bits(&t289);
								if t294.count_ones() <= 2 {
									let mut t295 = [0u32; 8];
									let mut t296 = t294;
									while t296 != 0 {
										let j = t296.trailing_zeros() as usize;
										t296 &= t296 - 1;
										let t297 = i41c38be3e37bfd23(l, lid0, splat(u32::MAX), x11, x50);
										t295[j] = t297;
									}
									t293 = regs2(t295);
								} else {
									let t298 = i41c38be3e37bfd23(l, lid0, t289, x11, x50);
									t293 = splat(t298);
								}
								let t299: R<2>;
								let t300 = bits(&t289);
								if t300.count_ones() <= 2 {
									let t301 = words2(t293);
									let mut t302 = [0u32; 8];
									let mut t303 = t300;
									while t303 != 0 {
										let j = t303.trailing_zeros() as usize;
										t303 &= t303 - 1;
										let t304 = i5360d3009e6c665d(l, lid0, splat(u32::MAX), x11, t301[j]);
										t302[j] = t304;
									}
									t299 = regs2(t302);
								} else {
									let t305 = splat64(x11 as usize as u64);
									t299 = ic4722b9aa74024dd(l, lid0, t289, t305, t293);
								}
								let t306 = splat(24u32);
								let t307 = t299 + t306;
								let t308 = ix_on(t289, t307);
								x51 = ld_u32(x11 as *const u8, t308, 1);
								x52 = 1u32;
								let mut t309 = t289;
								loop {
									let t310 = splat(x52);
									let t311 = clt_r(t310, x51);
									t309 = t309 & t311;
									if !any(&t309) { break; }
									let mut t312 = Z2;
									let t313: R<2>;
									let t314 = bits(&t309);
									if t314.count_ones() <= 2 {
										let mut t315 = [0u32; 8];
										let mut t316 = t314;
										while t316 != 0 {
											let j = t316.trailing_zeros() as usize;
											t316 &= t316 - 1;
											let t317 = i4fbac0142d7a0b01(l, lid0, splat(u32::MAX), x11, x14, x18, x50, x52);
											t315[j] = vgetq_lane_u32::<0>(t317[0]);
										}
										t313 = regs2(t315);
									} else {
										t313 = i4fbac0142d7a0b01(l, lid0, t309, x11, x14, x18, x50, x52);
									}
									x53 = t313;
									let t318 = ceq_r(x53, t11);
									let t319 = t309 & !t318;
									let mut t320: R<2> = t318;
									if any(&t319) {
										let t321: R<2>;
										let t322 = bits(&t319);
										if t322.count_ones() <= 2 {
											let t323 = words2(x53);
											let mut t324 = [0u32; 8];
											let mut t325 = t322;
											while t325 != 0 {
												let j = t325.trailing_zeros() as usize;
												t325 &= t325 - 1;
												let t326 = i82fab63c310d2a14(l, lid0, splat(u32::MAX), x11, x14, x18, x50, x52, t323[j]);
												t324[j] = vgetq_lane_u32::<0>(t326[0]);
											}
											t321 = regs2(t324);
										} else {
											t321 = i0b855fea1ad32faa(l, lid0, t319, x11, x14, x18, x50, x52, x53);
										}
										let t327 = !t321;
										t320 = bsl_r(t319, t327, t320);
									}
									let t328 = t309 & t320;
									if any(&t328) {
										t312 = t312 | t328;
									}
									let t329: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t309[r], live[r]), t312[r])));
									if any(&t329) {
										let t330 = splat(1u32);
										let t331 = x53 - t330;
										let t332 = splat(255u32);
										x54 = t331 & t332;
										let t333: R<2>;
										let t334 = bits(&t329);
										if t334.count_ones() <= 2 {
											let t335 = words2(x35);
											let mut t336 = [0u32; 8];
											let mut t337 = t334;
											while t337 != 0 {
												let j = t337.trailing_zeros() as usize;
												t337 &= t337 - 1;
												let t338 = ifecf60dd9925c101(l, lid0, splat(u32::MAX), t335[j]);
												t336[j] = t338;
											}
											t333 = regs2(t336);
										} else {
											t333 = i74cc5bcae0ac2465(l, lid0, t329, x35);
										}
										let t339 = t333 + t149;
										let t340 = splat(20u32);
										let t341 = t340 * x48;
										x55 = t339 + t341;
										let t342 = splat(5u32);
										let t343 = t342 + x54;
										let t344 = ix_on(t329, t343);
										let t345 = arg1 as *const u32;
										let mut t346 = Z2;
										let t347 = words2(t344);
										t346 = ldj_u32(|j| t345.add(t347[j] as usize) as *const u8);
										let t348: R<4>;
										let t349 = bits(&t329);
										if t349.count_ones() <= 2 {
											let t350 = words2(t346);
											let mut t351 = [0u32; 16];
											let mut t352 = t349;
											while t352 != 0 {
												let j = t352.trailing_zeros() as usize;
												t352 &= t352 - 1;
												let t353 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, t350[j]);
												let t354: u64 = t353 as usize as u64;
												t351[j] = t354 as u32;
												t351[8 + j] = (t354 >> 32) as u32;
											}
											t348 = regs4(t351);
										} else {
											let t355 = splat64(arg0 as usize as u64);
											t348 = i09ae6b003498f218(l, lid0, t329, t355, t346);
										}
										x56 = t348;
										let t356 = addrs_w(x56, t329);
										let t357: R<2>;
										let t358 = bits(&t329);
										if t358.count_ones() <= 2 {
											let t359 = words4(x56);
											let mut t360 = [0u32; 8];
											let mut t361 = t358;
											while t361 != 0 {
												let j = t361.trailing_zeros() as usize;
												t361 &= t361 - 1;
												let t362 = idd17666eae9f8eed(l, lid0, splat(u32::MAX), ((t359[8 + j] as u64) << 32 | t359[j] as u64) as usize as *const u8);
												t360[j] = if t362 { u32::MAX } else { 0 };
											}
											t357 = regs2(t360);
										} else {
											t357 = idf1bf0d3e4699a50(l, lid0, t329, x56);
										}
										let mut t363 = Z2;
										let t364 = t329 & t357;
										let t365 = t329 & !t357;
										{
											let t366 = x56 + splat64(332u64);
											let t367: [usize; 8] = core::array::from_fn(|j| t356[j].wrapping_add(332u64 as u64 as usize));
											let t368 = ldj_u32(|j| (t367[j] as *const u8) as *const u8);
											t363 = bsl_r(t364, t368, t363);
										}
										{
											t363 = bsl_r(t365, t11, t363);
										}
										x57 = t363;
										x58 = t132;
										let mut t369 = t329;
										loop {
											let t370 = bits(&t369);
											if t370.count_ones() <= 2 {
												let mut t371 = t370;
												while t371 != 0 {
													let j = t371.trailing_zeros() as usize;
													t371 &= t371 - 1;
													let t372 = words2(x57);
													let mut x57_j: u32 = t372[j];
													let t373 = words2(x58);
													let mut x58_j: u32 = t373[j];
													loop {
														if !(x58_j < 2u32.wrapping_mul(x57_j)) { break; }
														x58_j = x58_j.wrapping_mul(2u32);
													}
													let mut t374 = words2(x58);
													t374[j] = x58_j as u32;
													x58 = regs2(t374);
												}
												break;
											}
											let t375 = splat(2u32);
											let t376 = t375 * x57;
											let t377 = clt_r(x58, t376);
											t369 = t369 & t377;
											if !any(&t369) { break; }
											let t378 = x58 * t375;
											x58 = bsl_r(t369, t378, x58);
										}
										let t379 = x55 + t11;
										let t380: R<2> = lo(t379);
										let t381 = x46 + cat_w(t380, Z2);
										sta_u32(t381, t329, x54);
										let t382 = x53 - t330;
										let t383: R<2> = R(core::array::from_fn(|r| vshlq_u32(t382[r], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))));
										let t384 = x55 + t149;
										let t385: R<2> = lo(t384);
										let t386 = x46 + cat_w(t385, Z2);
										sta_u32(t386, t329, t383);
										let t387 = x55 + t248;
										let t388: R<2> = lo(t387);
										let t389 = x46 + cat_w(t388, Z2);
										sta_u32(t389, t329, x58);
										let t390 = splat(12u32);
										let t391 = x55 + t390;
										let t392: R<2> = lo(t391);
										let t393 = x46 + cat_w(t392, Z2);
										sta_u32(t393, t329, x49);
										let t394 = t149 * x58;
										let t395 = x49 + t394;
										let t396 = x55 + t132;
										let t397: R<2> = lo(t396);
										let t398 = x46 + cat_w(t397, Z2);
										sta_u32(t398, t329, t395);
										x59 = 0u32;
										let mut t399 = t329;
										loop {
											let t400 = splat(x59);
											let t401 = clt_r(t400, x58);
											t399 = t399 & t401;
											if !any(&t399) { break; }
											let t402 = splat(4u32.wrapping_mul(x59));
											let t403 = x49 + t402;
											let t404: R<2> = lo(t403);
											let t405 = x46 + cat_w(t404, Z2);
											sta_u32(t405, t399, t11);
											let t406 = t399 & live;
											let t407 = x59;
											x59 = x59.wrapping_add(1u32);
										}
										let t408 = x58 + x57;
										let t409 = t149 * t408;
										let t410 = x49 + t409;
										x49 = bsl_r(t329, t410, x49);
										let t411 = x48;
										x48 = x48 - t329;
									}
									let t412 = t309 & live;
									let t413 = x52;
									x52 = x52.wrapping_add(1u32);
								}
								let t414 = t289 & live;
								let t415 = x50;
								x50 = x50.wrapping_add(1u32);
							}
							let t416 = bits(&t256);
							if t416 != 0 {
							    let j = 31 - t416.leading_zeros() as usize;
							    (x28.wrapping_add(360usize) as *mut u32).write_unaligned(words2(x35)[j]);
							}
						}
					}
				}
			}
			if any(&live) {
				x60 = 0u32;
				let mut t417 = live;
				loop {
					let t418 = splat(if x60 < 8u32 { u32::MAX } else { 0 });
					t417 = t417 & t418;
					if !any(&t417) { break; }
					let mut t419 = Z2;
					x61 = t11;
					x62 = 0u32;
					loop {
						if !(x62 < x20) { break; }
						x63 = iac88ab641069b113(l, lid0, t417, arg0, x11, x12, x13, x14, t15.as_ptr(), x15, x16, x62, x17, x18);
						let t420 = splat(4294967295u32);
						let t421 = cne_r(x63, t420);
						let t422 = t417 & t421;
						let mut t423: R<2> = t421;
						if any(&t422) {
							let t424: R<2>;
							let t425 = bits(&t422);
							if t425.count_ones() <= 2 {
								let mut t426 = [0u32; 8];
								let mut t427 = t425;
								while t427 != 0 {
									let j = t427.trailing_zeros() as usize;
									t427 &= t427 - 1;
									let t428 = i7c1f975cbe39cc75(l, lid0, splat(u32::MAX), x11, x14, x15, x62, x17);
									t426[j] = vgetq_lane_u32::<0>(t428[0]);
								}
								t424 = regs2(t426);
							} else {
								t424 = i7c1f975cbe39cc75(l, lid0, t422, x11, x14, x15, x62, x17);
							}
							let t429 = splat(x60);
							let t430 = ceq_r(t424, t429);
							t423 = bsl_r(t422, t430, t423);
						}
						let t431 = t417 & t423;
						if any(&t431) {
							let t432: R<2>;
							let t433 = bits(&t431);
							if t433.count_ones() <= 2 {
								let t434 = words2(x63);
								let mut t435 = [0u32; 8];
								let mut t436 = t433;
								while t436 != 0 {
									let j = t436.trailing_zeros() as usize;
									t436 &= t436 - 1;
									let t437 = i6549bc509e090438(l, lid0, splat(u32::MAX), x16, t434[j]);
									t435[j] = t437;
								}
								t432 = regs2(t435);
							} else {
								t432 = i0fa3f854973ec0ad(l, lid0, t431, x16, x63);
							}
							let t438 = x61 + t432;
							x61 = bsl_r(t431, t438, x61);
						}
						let t439 = x62;
						x62 = x62.wrapping_add(1u32);
					}
					let t440 = ceq_r(x61, t11);
					let t441 = t417 & t440;
					if any(&t441) {
						t419 = t419 | t441;
					}
					let t442: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t417[r], live[r]), t419[r])));
					if any(&t442) {
						let t443: R<4>;
						let t444 = bits(&t442);
						if t444.count_ones() <= 2 {
							let mut t445 = [0u32; 16];
							let mut t446 = t444;
							while t446 != 0 {
								let j = t446.trailing_zeros() as usize;
								t446 &= t446 - 1;
								let t447: u32 = (arg1.wrapping_add((5u32.wrapping_add(x60) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
								let t448 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, t447);
								let t449: u64 = t448 as usize as u64;
								t445[j] = t449 as u32;
								t445[8 + j] = (t449 >> 32) as u32;
							}
							t443 = regs4(t445);
						} else {
							let t450: u32 = (arg1.wrapping_add((5u32.wrapping_add(x60) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
							let t451 = if760e5411abc21d8(l, lid0, t442, arg0, t450);
							t443 = splat64(t451 as usize as u64);
						}
						x64 = ifdd8b38b53c3bef1(l, lid0, t442, t443, x61);
						let t452 = splat(4294967295u32);
						let t453 = ceq_r(x64, t452);
						let mut t454 = Z2;
						let t455 = t442 & t453;
						let t456 = t442 & !t453;
						{
							let t457 = splat(268435455u32);
							t454 = bsl_r(t455, t457, t454);
						}
						{
							t454 = bsl_r(t456, x64, t454);
						}
						x65 = t454;
						x66 = 0u32;
						let mut t458 = t442;
						loop {
							let t459 = splat(if x66 < x20 { u32::MAX } else { 0 });
							t458 = t458 & t459;
							if !any(&t458) { break; }
							let mut t460 = Z2;
							x67 = iac88ab641069b113(l, lid0, t458, arg0, x11, x12, x13, x14, t15.as_ptr(), x15, x16, x66, x17, x18);
							let t461 = ceq_r(x67, t452);
							let t462 = t458 & !t461;
							let mut t463: R<2> = t461;
							if any(&t462) {
								let t464: R<2>;
								let t465 = bits(&t462);
								if t465.count_ones() <= 2 {
									let mut t466 = [0u32; 8];
									let mut t467 = t465;
									while t467 != 0 {
										let j = t467.trailing_zeros() as usize;
										t467 &= t467 - 1;
										let t468 = i7c1f975cbe39cc75(l, lid0, splat(u32::MAX), x11, x14, x15, x66, x17);
										t466[j] = vgetq_lane_u32::<0>(t468[0]);
									}
									t464 = regs2(t466);
								} else {
									t464 = i7c1f975cbe39cc75(l, lid0, t462, x11, x14, x15, x66, x17);
								}
								let t469 = splat(x60);
								let t470 = cne_r(t464, t469);
								t463 = bsl_r(t462, t470, t463);
							}
							let t471 = t458 & !t463;
							let mut t472: R<2> = t463;
							if any(&t471) {
								let t473: R<2>;
								let t474 = bits(&t471);
								if t474.count_ones() <= 2 {
									let t475 = words2(x67);
									let mut t476 = [0u32; 8];
									let mut t477 = t474;
									while t477 != 0 {
										let j = t477.trailing_zeros() as usize;
										t477 &= t477 - 1;
										let t478 = i6549bc509e090438(l, lid0, splat(u32::MAX), x16, t475[j]);
										t476[j] = t478;
									}
									t473 = regs2(t476);
								} else {
									t473 = i0fa3f854973ec0ad(l, lid0, t471, x16, x67);
								}
								let t479 = ceq_r(t473, t11);
								t472 = bsl_r(t471, t479, t472);
							}
							let t480 = t458 & t472;
							if any(&t480) {
								t460 = t460 | t480;
							}
							let t481: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t458[r], live[r]), t460[r])));
							if any(&t481) {
								let t482 = splat(4u32);
								let t483 = t482 * x67;
								let t484 = splat(3u32);
								let t485 = t483 + t484;
								let t486 = t482 * t485;
								let t487 = splat(384u32);
								let t488 = t487 + t486;
								let t489 = words2(t488);
								stj_u32(t481, x65, |j| (x16 as *mut u8).add(t489[j] as usize * 1));
								let t490 = splat(268435455u32);
								let t491 = cne_r(x65, t490);
								let t492 = t481 & t491;
								if any(&t492) {
									let t493: R<2>;
									let t494 = bits(&t492);
									if t494.count_ones() <= 2 {
										let t495 = words2(x67);
										let mut t496 = [0u32; 8];
										let mut t497 = t494;
										while t497 != 0 {
											let j = t497.trailing_zeros() as usize;
											t497 &= t497 - 1;
											let t498 = i6549bc509e090438(l, lid0, splat(u32::MAX), x16, t495[j]);
											t496[j] = t498;
										}
										t493 = regs2(t496);
									} else {
										t493 = i0fa3f854973ec0ad(l, lid0, t492, x16, x67);
									}
									let t499 = x65 + t493;
									x65 = bsl_r(t492, t499, x65);
									let t500: R<2>;
									let t501 = bits(&t492);
									if t501.count_ones() <= 2 {
										let t502 = words2(x67);
										let mut t503 = [0u32; 8];
										let mut t504 = t501;
										while t504 != 0 {
											let j = t504.trailing_zeros() as usize;
											t504 &= t504 - 1;
											let t505 = i6549bc509e090438(l, lid0, splat(u32::MAX), x16, t502[j]);
											t503[j] = t505;
										}
										t500 = regs2(t503);
									} else {
										t500 = i0fa3f854973ec0ad(l, lid0, t492, x16, x67);
									}
									let t506: R<2> = lo(t500);
									let t507 = x23 + cat_w(t506, Z2);
									x23 = bsl_w(t492, t507, x23);
								}
							}
							let t508 = t458 & live;
							let t509 = x66;
							x66 = x66.wrapping_add(1u32);
						}
					}
					let t510 = t417 & live;
					let t511 = x60;
					x60 = x60.wrapping_add(1u32);
				}
				x68 = 0u32;
				let mut t512 = live;
				loop {
					let t513 = splat(if x68 < x20 { u32::MAX } else { 0 });
					t512 = t512 & t513;
					if !any(&t512) { break; }
					let mut t514 = Z2;
					let t515: R<2>;
					let t516 = bits(&t512);
					if t516.count_ones() <= 2 {
						let mut t517 = [0u32; 8];
						let mut t518 = t516;
						while t518 != 0 {
							let j = t518.trailing_zeros() as usize;
							t518 &= t518 - 1;
							let t519 = i9ba69ee2abfd940c(l, lid0, splat(u32::MAX), x11, x14, x15, x68, x17, x18);
							t517[j] = vgetq_lane_u32::<0>(t519[0]);
						}
						t515 = regs2(t517);
					} else {
						t515 = i9ba69ee2abfd940c(l, lid0, t512, x11, x14, x15, x68, x17, x18);
					}
					let t520 = splat(4294967295u32);
					let t521 = cne_r(t515, t520);
					let t522 = t512 & t521;
					let mut t523: R<2> = t521;
					if any(&t522) {
						let t524: R<2>;
						let t525 = bits(&t522);
						if t525.count_ones() <= 2 {
							let mut t526 = [0u32; 8];
							let mut t527 = t525;
							while t527 != 0 {
								let j = t527.trailing_zeros() as usize;
								t527 &= t527 - 1;
								let t528 = id887d226177c4365(l, lid0, splat(u32::MAX), x11, x14, x15, x68, x17);
								t526[j] = vgetq_lane_u32::<0>(t528[0]);
							}
							t524 = regs2(t526);
						} else {
							t524 = id887d226177c4365(l, lid0, t522, x11, x14, x15, x68, x17);
						}
						t523 = bsl_r(t522, t524, t523);
					}
					let t529 = t512 & t523;
					{
						let t530 = splat(1610612736u32);
						let t531 = t530 | x27;
						let t532: R<2>;
						let t533 = bits(&t529);
						if t533.count_ones() <= 2 {
							let mut t534 = [0u32; 8];
							let mut t535 = t533;
							while t535 != 0 {
								let j = t535.trailing_zeros() as usize;
								t535 &= t535 - 1;
								let t536 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x15, x68, 3u32);
								t534[j] = t536;
							}
							t532 = regs2(t534);
						} else {
							let t537 = i42df9b8a8d868343(l, lid0, t529, x15, x68, 3u32);
							t532 = splat(t537);
						}
						let t538 = words2(t532);
						stj_u32(t529, t531, |j| (x15 as *mut u8).add(t538[j] as usize * 1));
						let t539 = x27;
						x27 = x27 - t529;
					}
					let t540 = splat(x68);
					let t541 = t15.as_ptr();
					x70 = i5fa897ab89608919(l, lid0, t512, arg0, x11, x12, x13, x14, t541, x15, x16, t540, x17, x18, &mut x69);
					let t542 = ceq_r(x70, t520);
					let t543 = t512 & t542;
					if any(&t543) {
						t514 = t514 | t543;
					}
					let t544: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t512[r], live[r]), t514[r])));
					if any(&t544) {
						let t545: R<2>;
						let t546 = bits(&t544);
						if t546.count_ones() <= 2 {
							let t547 = words2(x70);
							let mut t548 = [0u32; 8];
							let mut t549 = t546;
							while t549 != 0 {
								let j = t549.trailing_zeros() as usize;
								t549 &= t549 - 1;
								let t550 = i6691f9f0efe81a7f(l, lid0, splat(u32::MAX), x16, t547[j]);
								t548[j] = t550;
							}
							t545 = regs2(t548);
						} else {
							t545 = i5b5f1786a106057f(l, lid0, t544, x16, x70);
						}
						let t551 = splat(9u32);
						let t552 = x69[1] + t551;
						let t553 = splat(8u32);
						let t554 = t553 * t552;
						let t555 = t545 + t554;
						let t556 = splat64(268435455i64 as u64);
						let t557 = words2(t555);
						stj_u64(t544, t556, |j| (x16 as *mut u8).add(t557[j] as usize * 1));
						let t558: R<2>;
						let t559 = bits(&t544);
						if t559.count_ones() <= 2 {
							let t560 = words2(x70);
							let mut t561 = [0u32; 8];
							let mut t562 = t559;
							while t562 != 0 {
								let j = t562.trailing_zeros() as usize;
								t562 &= t562 - 1;
								let t563 = i6691f9f0efe81a7f(l, lid0, splat(u32::MAX), x16, t560[j]);
								t561[j] = t563;
							}
							t558 = regs2(t561);
						} else {
							t558 = i5b5f1786a106057f(l, lid0, t544, x16, x70);
						}
						let t564 = splat(10u32);
						let t565 = x69[1] + t564;
						let t566 = t553 * t565;
						let t567 = t558 + t566;
						let t568 = words2(t567);
						stj_u64(t544, t556, |j| (x16 as *mut u8).add(t568[j] as usize * 1));
						let t569: R<2>;
						let t570 = bits(&t544);
						if t570.count_ones() <= 2 {
							let t571 = words2(x70);
							let t572 = words2(x69[1]);
							let mut t573 = [0u32; 8];
							let mut t574 = t570;
							while t574 != 0 {
								let j = t574.trailing_zeros() as usize;
								t574 &= t574 - 1;
								let t575 = ie0112162f73f8e47(l, lid0, x16, t571[j], t572[j], x19);
								t573[j] = vgetq_lane_u32::<0>(t575[0]);
							}
							t569 = regs2(t573);
						} else {
							t569 = i488a5356ac379b52(l, lid0, t544, x16, x70, x69[1], x19);
						}
						let t576 = t544 & t569;
						{
							let t577: R<2>;
							let t578 = bits(&t576);
							if t578.count_ones() <= 2 {
								let t579 = words2(x70);
								let mut t580 = [0u32; 8];
								let mut t581 = t578;
								while t581 != 0 {
									let j = t581.trailing_zeros() as usize;
									t581 &= t581 - 1;
									let t582 = i6691f9f0efe81a7f(l, lid0, splat(u32::MAX), x16, t579[j]);
									t580[j] = t582;
								}
								t577 = regs2(t580);
							} else {
								t577 = i5b5f1786a106057f(l, lid0, t576, x16, x70);
							}
							let t583 = x69[1] + t564;
							let t584 = t553 * t583;
							let t585 = t577 + t584;
							let t586 = cat_w(lo(x27), Z2);
							let t587 = words2(t585);
							stj_u64(t576, t586, |j| (x16 as *mut u8).add(t587[j] as usize * 1));
							let t588 = x27;
							x27 = x27 - t576;
						}
					}
					let t589 = t512 & live;
					let t590 = x68;
					x68 = x68.wrapping_add(1u32);
				}
				let t591 = bits(&live);
				if t591 != 0 {
				    let j = 31 - t591.leading_zeros() as usize;
				    (x28.wrapping_add(320usize) as *mut u32).write_unaligned(words2(x27)[j]);
				}
				x71 = 0u32;
				let mut t592 = live;
				loop {
					let t593 = splat(if x71 < 8u32 { u32::MAX } else { 0 });
					t592 = t592 & t593;
					if !any(&t592) { break; }
					let mut t594 = Z2;
					x72 = t11;
					x73 = 0u32;
					loop {
						if !(x73 < x20) { break; }
						let t595 = splat(x73);
						let t596 = t15.as_ptr();
						x75 = i5fa897ab89608919(l, lid0, t592, arg0, x11, x12, x13, x14, t596, x15, x16, t595, x17, x18, &mut x74);
						let t597 = splat(4294967295u32);
						let t598 = cne_r(x75, t597);
						let t599 = splat(x71);
						let t600 = ceq_r(x74[4], t599);
						let t601 = t598 & t600;
						let t602 = t592 & t601;
						if any(&t602) {
							let t603: R<2>;
							let t604 = bits(&t602);
							if t604.count_ones() <= 2 {
								let t605 = words2(x75);
								let t606 = words2(x74[1]);
								let mut t607 = [0u32; 8];
								let mut t608 = t604;
								while t608 != 0 {
									let j = t608.trailing_zeros() as usize;
									t608 &= t608 - 1;
									let t609 = i34b49ad040341e56(l, lid0, x16, t605[j], t606[j], x19);
									t607[j] = vgetq_lane_u32::<0>(t609[0]);
								}
								t603 = regs2(t607);
							} else {
								t603 = i56c1a16f25921126(l, lid0, t602, x16, x75, x74[1], x19);
							}
							let t610 = x72 + t603;
							x72 = bsl_r(t602, t610, x72);
						}
						let t611: R<2>;
						let t612 = bits(&t592);
						if t612.count_ones() <= 2 {
							let mut t613 = [0u32; 8];
							let mut t614 = t612;
							while t614 != 0 {
								let j = t614.trailing_zeros() as usize;
								t614 &= t614 - 1;
								let t615 = i9ba69ee2abfd940c(l, lid0, splat(u32::MAX), x11, x14, x15, x73, x17, x18);
								t613[j] = vgetq_lane_u32::<0>(t615[0]);
							}
							t611 = regs2(t613);
						} else {
							t611 = i9ba69ee2abfd940c(l, lid0, t592, x11, x14, x15, x73, x17, x18);
						}
						let t616 = splat(x71);
						let t617 = ceq_r(t611, t616);
						let t618 = t592 & t617;
						let mut t619: R<2> = t617;
						if any(&t618) {
							let t620: R<2>;
							let t621 = bits(&t618);
							if t621.count_ones() <= 2 {
								let mut t622 = [0u32; 8];
								let mut t623 = t621;
								while t623 != 0 {
									let j = t623.trailing_zeros() as usize;
									t623 &= t623 - 1;
									let t624 = id887d226177c4365(l, lid0, splat(u32::MAX), x11, x14, x15, x73, x17);
									t622[j] = vgetq_lane_u32::<0>(t624[0]);
								}
								t620 = regs2(t622);
							} else {
								t620 = id887d226177c4365(l, lid0, t618, x11, x14, x15, x73, x17);
							}
							let t625 = !t620;
							t619 = bsl_r(t618, t625, t619);
						}
						let t626 = t592 & t619;
						{
							let t627 = x72;
							x72 = x72 - t626;
						}
						let t628 = t592 & !t619;
						if any(&t628) {
							let t629: R<2>;
							let t630 = bits(&t628);
							if t630.count_ones() <= 2 {
								let mut t631 = [0u32; 8];
								let mut t632 = t630;
								while t632 != 0 {
									let j = t632.trailing_zeros() as usize;
									t632 &= t632 - 1;
									let t633 = ia84b3d8eda17d4ce(l, lid0, splat(u32::MAX), x11, x14, x15, x73, x17, x18);
									t631[j] = vgetq_lane_u32::<0>(t633[0]);
								}
								t629 = regs2(t631);
							} else {
								t629 = ia84b3d8eda17d4ce(l, lid0, t628, x11, x14, x15, x73, x17, x18);
							}
							let t634 = splat(x71);
							let t635 = ceq_r(t629, t634);
							let t636 = t628 & t635;
							if any(&t636) {
								let t637 = ia1b33c5f322cb0a7(l, lid0, t636, arg0, x11, x12, x13, x14, t15.as_ptr(), x15, x16, x73, x17, x18);
								let t638: R<2>;
								let t639 = bits(&t636);
								if t639.count_ones() <= 2 {
									let mut t640 = [0u32; 8];
									let mut t641 = t639;
									while t641 != 0 {
										let j = t641.trailing_zeros() as usize;
										t641 &= t641 - 1;
										let t642 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x15, x73, 0u32);
										t640[j] = t642;
									}
									t638 = regs2(t640);
								} else {
									let t643 = i42df9b8a8d868343(l, lid0, t636, x15, x73, 0u32);
									t638 = splat(t643);
								}
								let t644 = ix_on(t636, t638);
								let t645 = ld_u32(x15 as *const u8, t644, 1);
								let t646: R<2>;
								let t647 = bits(&t636);
								if t647.count_ones() <= 2 {
									let t648 = words2(t645);
									let mut t649 = [0u32; 8];
									let mut t650 = t647;
									while t650 != 0 {
										let j = t650.trailing_zeros() as usize;
										t650 &= t650 - 1;
										let t651 = i8b4ab68150035ed2(l, lid0, splat(u32::MAX), x11, t648[j], x17);
										t649[j] = t651;
									}
									t646 = regs2(t649);
								} else {
									let t652 = splat64(x11 as usize as u64);
									let t653 = splat(x17);
									t646 = iff65a2ae1240dfca(l, lid0, t636, t652, t645, t653);
								}
								let t654: R<2>;
								let t655 = bits(&t636);
								if t655.count_ones() <= 2 {
									let t656 = words2(t646);
									let mut t657 = [0u32; 8];
									let mut t658 = t655;
									while t658 != 0 {
										let j = t658.trailing_zeros() as usize;
										t658 &= t658 - 1;
										let t659 = i77d7cf80b0d45d07(l, lid0, splat(u32::MAX), x11, t656[j]);
										t657[j] = t659;
									}
									t654 = regs2(t657);
								} else {
									t654 = i6ef72e7722b16952(l, lid0, t636, x11, t646);
								}
								let t660: R<2>;
								let t661 = bits(&t636);
								if t661.count_ones() <= 2 {
									let t662 = words2(t637);
									let t663 = words2(t654);
									let mut t664 = [0u32; 8];
									let mut t665 = t661;
									while t665 != 0 {
										let j = t665.trailing_zeros() as usize;
										t665 &= t665 - 1;
										let t666 = i8a21d8c924a8c7ea(l, lid0, splat(u32::MAX), x16, x15, x73, t662[j], t663[j]);
										t664[j] = t666;
									}
									t660 = regs2(t664);
								} else {
									t660 = i40733bf6d3066234(l, lid0, t636, x16, x15, x73, t637, t654);
								}
								let t667 = x72 + t660;
								x72 = bsl_r(t636, t667, x72);
							}
						}
						let t668 = x73;
						x73 = x73.wrapping_add(1u32);
					}
					let t669 = ceq_r(x72, t11);
					let t670 = t592 & t669;
					if any(&t670) {
						t594 = t594 | t670;
					}
					let t671: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t592[r], live[r]), t594[r])));
					if any(&t671) {
						let t672: R<4>;
						let t673 = bits(&t671);
						if t673.count_ones() <= 2 {
							let mut t674 = [0u32; 16];
							let mut t675 = t673;
							while t675 != 0 {
								let j = t675.trailing_zeros() as usize;
								t675 &= t675 - 1;
								let t676: u32 = (arg1.wrapping_add((5u32.wrapping_add(x71) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
								let t677 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, t676);
								let t678: u64 = t677 as usize as u64;
								t674[j] = t678 as u32;
								t674[8 + j] = (t678 >> 32) as u32;
							}
							t672 = regs4(t674);
						} else {
							let t679: u32 = (arg1.wrapping_add((5u32.wrapping_add(x71) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
							let t680 = if760e5411abc21d8(l, lid0, t671, arg0, t679);
							t672 = splat64(t680 as usize as u64);
						}
						x76 = ifdd8b38b53c3bef1(l, lid0, t671, t672, x72);
						let t681 = splat(4294967295u32);
						let t682 = ceq_r(x76, t681);
						let mut t683 = Z2;
						let t684 = t671 & t682;
						let t685 = t671 & !t682;
						{
							let t686 = splat(268435455u32);
							t683 = bsl_r(t684, t686, t683);
						}
						{
							t683 = bsl_r(t685, x76, t683);
						}
						x77 = t683;
						x78 = 0u32;
						let mut t687 = t671;
						loop {
							let t688 = splat(if x78 < x20 { u32::MAX } else { 0 });
							t687 = t687 & t688;
							if !any(&t687) { break; }
							let mut t689 = Z2;
							let t690 = splat(x78);
							let t691 = t15.as_ptr();
							x80 = i5fa897ab89608919(l, lid0, t687, arg0, x11, x12, x13, x14, t691, x15, x16, t690, x17, x18, &mut x79);
							let t692 = cne_r(x80, t681);
							let t693 = t687 & t692;
							if any(&t693) {
								let t694 = splat(x71);
								let t695 = ceq_r(x79[4], t694);
								let mut t696 = Z2;
								let t697 = t693 & t695;
								let t698 = t693 & !t695;
								if any(&t697) {
									let t699: R<2>;
									let t700 = bits(&t697);
									if t700.count_ones() <= 2 {
										let t701 = words2(x80);
										let t702 = words2(x79[1]);
										let mut t703 = [0u32; 8];
										let mut t704 = t700;
										while t704 != 0 {
											let j = t704.trailing_zeros() as usize;
											t704 &= t704 - 1;
											let t705 = i34b49ad040341e56(l, lid0, x16, t701[j], t702[j], x19);
											t703[j] = vgetq_lane_u32::<0>(t705[0]);
										}
										t699 = regs2(t703);
									} else {
										t699 = i56c1a16f25921126(l, lid0, t697, x16, x80, x79[1], x19);
									}
									t696 = bsl_r(t697, t699, t696);
								}
								{
									t696 = bsl_r(t698, t11, t696);
								}
								x81 = t696;
								let t706 = cgt_r(x81, t11);
								let t707 = t693 & t706;
								{
									let t708: R<2>;
									let t709 = bits(&t707);
									if t709.count_ones() <= 2 {
										let t710 = words2(x80);
										let mut t711 = [0u32; 8];
										let mut t712 = t709;
										while t712 != 0 {
											let j = t712.trailing_zeros() as usize;
											t712 &= t712 - 1;
											let t713 = i6691f9f0efe81a7f(l, lid0, splat(u32::MAX), x16, t710[j]);
											t711[j] = t713;
										}
										t708 = regs2(t711);
									} else {
										t708 = i5b5f1786a106057f(l, lid0, t707, x16, x80);
									}
									let t714 = splat(9u32);
									let t715 = x79[1] + t714;
									let t716 = splat(8u32);
									let t717 = t716 * t715;
									let t718 = t708 + t717;
									let t719 = cat_w(lo(x77), Z2);
									let t720 = words2(t718);
									stj_u64(t707, t719, |j| (x16 as *mut u8).add(t720[j] as usize * 1));
									let t721 = splat(268435455u32);
									let t722 = cne_r(x77, t721);
									let t723 = t707 & t722;
									{
										let t724 = x77 + x81;
										x77 = bsl_r(t723, t724, x77);
										let t725: R<2> = lo(x81);
										let t726 = x23 + cat_w(t725, Z2);
										x23 = bsl_w(t723, t726, x23);
									}
								}
								t689 = t689 | t693;
							}
							let t727: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t687[r], live[r]), t689[r])));
							if any(&t727) {
								let t728: R<2>;
								let t729 = bits(&t727);
								if t729.count_ones() <= 2 {
									let mut t730 = [0u32; 8];
									let mut t731 = t729;
									while t731 != 0 {
										let j = t731.trailing_zeros() as usize;
										t731 &= t731 - 1;
										let t732 = ia84b3d8eda17d4ce(l, lid0, splat(u32::MAX), x11, x14, x15, x78, x17, x18);
										t730[j] = vgetq_lane_u32::<0>(t732[0]);
									}
									t728 = regs2(t730);
								} else {
									t728 = ia84b3d8eda17d4ce(l, lid0, t727, x11, x14, x15, x78, x17, x18);
								}
								let t733 = splat(x71);
								let t734 = ceq_r(t728, t733);
								let mut t735 = Z2;
								let t736 = t727 & t734;
								let t737 = t727 & !t734;
								if any(&t736) {
									let t738 = ia1b33c5f322cb0a7(l, lid0, t736, arg0, x11, x12, x13, x14, t15.as_ptr(), x15, x16, x78, x17, x18);
									let t739: R<2>;
									let t740 = bits(&t736);
									if t740.count_ones() <= 2 {
										let mut t741 = [0u32; 8];
										let mut t742 = t740;
										while t742 != 0 {
											let j = t742.trailing_zeros() as usize;
											t742 &= t742 - 1;
											let t743 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x15, x78, 0u32);
											t741[j] = t743;
										}
										t739 = regs2(t741);
									} else {
										let t744 = i42df9b8a8d868343(l, lid0, t736, x15, x78, 0u32);
										t739 = splat(t744);
									}
									let t745 = ix_on(t736, t739);
									let t746 = ld_u32(x15 as *const u8, t745, 1);
									let t747: R<2>;
									let t748 = bits(&t736);
									if t748.count_ones() <= 2 {
										let t749 = words2(t746);
										let mut t750 = [0u32; 8];
										let mut t751 = t748;
										while t751 != 0 {
											let j = t751.trailing_zeros() as usize;
											t751 &= t751 - 1;
											let t752 = i8b4ab68150035ed2(l, lid0, splat(u32::MAX), x11, t749[j], x17);
											t750[j] = t752;
										}
										t747 = regs2(t750);
									} else {
										let t753 = splat64(x11 as usize as u64);
										let t754 = splat(x17);
										t747 = iff65a2ae1240dfca(l, lid0, t736, t753, t746, t754);
									}
									let t755: R<2>;
									let t756 = bits(&t736);
									if t756.count_ones() <= 2 {
										let t757 = words2(t747);
										let mut t758 = [0u32; 8];
										let mut t759 = t756;
										while t759 != 0 {
											let j = t759.trailing_zeros() as usize;
											t759 &= t759 - 1;
											let t760 = i77d7cf80b0d45d07(l, lid0, splat(u32::MAX), x11, t757[j]);
											t758[j] = t760;
										}
										t755 = regs2(t758);
									} else {
										t755 = i6ef72e7722b16952(l, lid0, t736, x11, t747);
									}
									let t761: R<2>;
									let t762 = bits(&t736);
									if t762.count_ones() <= 2 {
										let t763 = words2(t738);
										let t764 = words2(t755);
										let mut t765 = [0u32; 8];
										let mut t766 = t762;
										while t766 != 0 {
											let j = t766.trailing_zeros() as usize;
											t766 &= t766 - 1;
											let t767 = i8a21d8c924a8c7ea(l, lid0, splat(u32::MAX), x16, x15, x78, t763[j], t764[j]);
											t765[j] = t767;
										}
										t761 = regs2(t765);
									} else {
										t761 = i40733bf6d3066234(l, lid0, t736, x16, x15, x78, t738, t755);
									}
									t735 = bsl_r(t736, t761, t735);
								}
								{
									t735 = bsl_r(t737, t11, t735);
								}
								x82 = t735;
								let t768 = cgt_r(x82, t11);
								let t769 = t727 & t768;
								if any(&t769) {
									let t770 = splat(1610612736u32);
									let t771 = t770 | x77;
									let t772: R<2>;
									let t773 = bits(&t769);
									if t773.count_ones() <= 2 {
										let mut t774 = [0u32; 8];
										let mut t775 = t773;
										while t775 != 0 {
											let j = t775.trailing_zeros() as usize;
											t775 &= t775 - 1;
											let t776 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x15, x78, 3u32);
											t774[j] = t776;
										}
										t772 = regs2(t774);
									} else {
										let t777 = i42df9b8a8d868343(l, lid0, t769, x15, x78, 3u32);
										t772 = splat(t777);
									}
									let t778 = words2(t772);
									stj_u32(t769, t771, |j| (x15 as *mut u8).add(t778[j] as usize * 1));
									let t779 = splat(268435455u32);
									let t780 = cne_r(x77, t779);
									let t781 = t769 & t780;
									{
										let t782 = x77 + x82;
										x77 = bsl_r(t781, t782, x77);
										let t783: R<2> = lo(x82);
										let t784 = x23 + cat_w(t783, Z2);
										x23 = bsl_w(t781, t784, x23);
									}
									t689 = t689 | t769;
								}
								let t785: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t727[r], live[r]), t689[r])));
								if any(&t785) {
									let t786: R<2>;
									let t787 = bits(&t785);
									if t787.count_ones() <= 2 {
										let mut t788 = [0u32; 8];
										let mut t789 = t787;
										while t789 != 0 {
											let j = t789.trailing_zeros() as usize;
											t789 &= t789 - 1;
											let t790 = i9ba69ee2abfd940c(l, lid0, splat(u32::MAX), x11, x14, x15, x78, x17, x18);
											t788[j] = vgetq_lane_u32::<0>(t790[0]);
										}
										t786 = regs2(t788);
									} else {
										t786 = i9ba69ee2abfd940c(l, lid0, t785, x11, x14, x15, x78, x17, x18);
									}
									let t791 = splat(x71);
									let t792 = cne_r(t786, t791);
									let t793 = t785 & !t792;
									let mut t794: R<2> = t792;
									if any(&t793) {
										let t795: R<2>;
										let t796 = bits(&t793);
										if t796.count_ones() <= 2 {
											let mut t797 = [0u32; 8];
											let mut t798 = t796;
											while t798 != 0 {
												let j = t798.trailing_zeros() as usize;
												t798 &= t798 - 1;
												let t799 = id887d226177c4365(l, lid0, splat(u32::MAX), x11, x14, x15, x78, x17);
												t797[j] = vgetq_lane_u32::<0>(t799[0]);
											}
											t795 = regs2(t797);
										} else {
											t795 = id887d226177c4365(l, lid0, t793, x11, x14, x15, x78, x17);
										}
										t794 = bsl_r(t793, t795, t794);
									}
									let t800 = t785 & t794;
									if any(&t800) {
										t689 = t689 | t800;
									}
									let t801: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t785[r], live[r]), t689[r])));
									if any(&t801) {
										let t802 = splat(1610612736u32);
										let t803 = t802 | x77;
										let t804: R<2>;
										let t805 = bits(&t801);
										if t805.count_ones() <= 2 {
											let mut t806 = [0u32; 8];
											let mut t807 = t805;
											while t807 != 0 {
												let j = t807.trailing_zeros() as usize;
												t807 &= t807 - 1;
												let t808 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x15, x78, 3u32);
												t806[j] = t808;
											}
											t804 = regs2(t806);
										} else {
											let t809 = i42df9b8a8d868343(l, lid0, t801, x15, x78, 3u32);
											t804 = splat(t809);
										}
										let t810 = words2(t804);
										stj_u32(t801, t803, |j| (x15 as *mut u8).add(t810[j] as usize * 1));
										let t811 = splat(268435455u32);
										let t812 = cne_r(x77, t811);
										let t813 = t801 & t812;
										{
											let t814 = x77;
											x77 = x77 - t813;
											let t815 = x23 + splat64(1u64);
											let t816 = x23;
											x23 = bsl_w(t813, t815, x23);
										}
									}
								}
							}
							let t817 = t687 & live;
							let t818 = x78;
							x78 = x78.wrapping_add(1u32);
						}
					}
					let t819 = t592 & live;
					let t820 = x71;
					x71 = x71.wrapping_add(1u32);
				}
				let t821 = splat64((x28.wrapping_add(344usize) as *const u64).read_unaligned()) + x23;
				let t822 = words4(t821);
				let t823 = bits(&live);
				if t823 != 0 { let j = 31 - t823.leading_zeros() as usize; (x28.wrapping_add(344usize) as *mut u64).write_unaligned((t822[8 + j] as u64) << 32 | t822[j] as u64); }
			}
		}
	}
}

/// `ch_pv_arity`.
pub(super) unsafe fn i950787615695e612(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2b: *const u8, x2i: u32, x3: R<2>) -> R<2> {
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(4294967294u32);
	let t1 = ceq_r(x3, t0);
	let t2 = live & t1;
	if any(&t2) {
		let t3 = iota(x2i);
		let t4 = ix_on(t2, t3);
		let t5 = ld_u32(x2b.wrapping_add(32u64 as usize) as *const u8, t4, 128);
		let t6: R<2>;
		let t7 = bits(&t2);
		if t7.count_ones() <= 2 {
			let t8 = words4(x1);
			let t9 = words2(t5);
			let mut t10 = [0u32; 8];
			let mut t11 = t7;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), ((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, t9[j], 16u32);
				t10[j] = t12;
			}
			t6 = regs2(t10);
		} else {
			t6 = i1d6107b802806e0e(l, lid0, t2, x1, t5, 16u32);
		}
		let t13: R<2>;
		let t14 = bits(&t2);
		if t14.count_ones() <= 2 {
			let t15 = words2(t6);
			let mut t16 = [0u32; 8];
			let mut t17 = t14;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = iad66f4e48ed3ecd0(l, lid0, splat(u32::MAX), t15[j]);
				t16[j] = t18;
			}
			t13 = regs2(t16);
		} else {
			t13 = i61ffaba85f7e2bd3(l, lid0, t2, t6);
		}
		res = bsl_r(t2, t13, res);
		live = live & !t2;
	}
	if any(&live) {
		x4 = ib7524483d4d3c9fb(l, lid0, live, x0, x1, x2b, x2i, x3);
		let t19 = splat(4294967295u32);
		let t20 = cne_r(x4, t19);
		let t21 = live & t20;
		if any(&t21) {
			let t22: R<2>;
			let t23 = bits(&t21);
			if t23.count_ones() <= 2 {
				let t24 = words4(x1);
				let t25 = words2(x4);
				let mut t26 = [0u32; 8];
				let mut t27 = t23;
				while t27 != 0 {
					let j = t27.trailing_zeros() as usize;
					t27 &= t27 - 1;
					let t28 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), ((t24[8 + j] as u64) << 32 | t24[j] as u64) as usize as *const u8, t25[j], 12u32);
					t26[j] = t28;
				}
				t22 = regs2(t26);
			} else {
				t22 = i1d6107b802806e0e(l, lid0, t21, x1, x4, 12u32);
			}
			let t29 = splat(1u32);
			let t30 = t22 + t29;
			res = bsl_r(t21, t30, res);
			live = live & !t21;
		}
		if any(&live) {
			let t31 = iota(x2i);
			let t32 = ix_on(live, t31);
			let t33 = ld_u64(x2b as *const u8, t32, 128);
			let t34 = ix_on(live, t31);
			let t35 = ld_u64(x2b.wrapping_add(8u64 as usize) as *const u8, t34, 128);
			let t36 = i13051206617fb895(l, lid0, live, x0, x3);
			let t37 = i01879d3765351561(l, lid0, live, x0, x3);
			let t38 = icfb3d2082cf714c9(l, lid0, live, x0, t33, t35, t36, t37);
			res = bsl_r(live, t38, res);
			live = live & !live;
		}
	}
	res
}

/// `merge_xpasses_inner`.
pub(super) unsafe fn i9519cb7b2d2604f5(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
	let mut x15 = Z2;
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
		let t11 = i7761051ecbad1227(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t14, 48);
		let t16 = ia57580007c500a69(l, lid0, live, t12, t15);
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = i85c279888c4e1613(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = i31dbde9244ca8182(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = ix_on(live, t13);
		let t21 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t20, 64);
		let t22 = i64061235876550ca(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		x15 = ib3fd310d2b406559(l, lid0, live, t21, 24u32, t22);
		let t23 = clt_r(t0, x15);
		let t24 = live & t23;
		if any(&t24) {
			let t25 = i4b04de308366e025(l, lid0, t24, t16.as_ptr() as *const u8, 0u32);
			let t26 = ix_on(t24, t13);
			let t27 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t26, 64);
			let t28 = ix_on(t24, t13);
			let t29 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t28, 64);
			let t30 = ix_on(t24, t13);
			let t31 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t30, 64);
			let t32 = ix_on(t24, t13);
			let t33 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t32, 64);
			let t34: R<2>;
			let t35 = bits(&t24);
			if t35.count_ones() <= 2 {
				let mut t36 = [0u32; 8];
				let mut t37 = t35;
				while t37 != 0 {
					let j = t37.trailing_zeros() as usize;
					t37 &= t37 - 1;
					let t38: *const u8 = ((t16.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
					let t39 = i09079509f58307b1(l, lid0, splat(u32::MAX), t38);
					t36[j] = t39;
				}
				t34 = regs2(t36);
			} else {
				t34 = i64061235876550ca(l, lid0, t24, t16.as_ptr() as *const u8, 0u32);
			}
			let t40 = bits(&t24);
			if t40.count_ones() <= 2 {
				let t41 = words4(t27);
				let t42 = words4(t29);
				let t43 = words2(t31);
				let t44 = words2(t33);
				let t45 = words2(t34);
				let mut t46 = t40;
				while t46 != 0 {
					let j = t46.trailing_zeros() as usize;
					t46 &= t46 - 1;
					let t47: *const u8 = ((t25.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16));
					i61293251d7a0c423(l, lid0, t47, ((t41[8 + j] as u64) << 32 | t41[j] as u64) as usize as *const u8, 24u32, ((t42[8 + j] as u64) << 32 | t42[j] as u64) as usize as *const u8, t43[j], t44[j], t45[j], x10.wrapping_add(j as u32));
				}
			} else {
				i19ab2297ca75ab39(l, lid0, t24, t25.as_ptr() as *const u8, 0u32, t27, 24u32, t29, t31, t33, t34, x10);
			}
		}
		let t48 = live & !t23;
		if any(&t48) {
			let t49 = i4367f4c19bc20b8b(l, lid0, t48, t11.as_ptr() as *const u8, 0u32, x13);
			let t50 = if794bd387916a327(l, lid0, t48, t19.as_ptr() as *const u8, 0u32, t49.as_ptr() as *const u8, 0u32, x13);
			let t51 = ix_on(t48, t13);
			let t52 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t51, 64);
			let t53 = ix_on(t48, t13);
			let t54 = ld_u64((t19.as_ptr() as *const u8) as *const u8, t53, 104);
			let t55 = ix_on(t48, t13);
			let t56 = ld_u32((t19.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t55, 104);
			let t57 = ix_on(t48, t13);
			let t58 = ld_u32((t19.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t57, 104);
			let t59 = if71359aadf1d9fd1(l, lid0, t48, t11.as_ptr() as *const u8, 0u32);
			let t60 = ix_on(t48, t13);
			let t61 = ld_u32((t59.as_ptr() as *const u8) as *const u8, t60, 216);
			let t62 = if71359aadf1d9fd1(l, lid0, t48, t11.as_ptr() as *const u8, 0u32);
			let t63 = ix_on(t48, t13);
			let t64 = ld_u32((t62.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t63, 216);
			let t65 = t61 + t64;
			let t66: R<2>;
			let t67 = bits(&t48);
			if t67.count_ones() <= 2 {
				let mut t68 = [0u32; 8];
				let mut t69 = t67;
				while t69 != 0 {
					let j = t69.trailing_zeros() as usize;
					t69 &= t69 - 1;
					let t70: *const u8 = ((t16.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
					let t71 = i5530df9743aa1ba0(l, lid0, splat(u32::MAX), t70);
					t68[j] = t71;
				}
				t66 = regs2(t68);
			} else {
				t66 = i85c279888c4e1613(l, lid0, t48, t16.as_ptr() as *const u8, 0u32);
			}
			let t72 = t65 * t66;
			let t73 = t0 - x15;
			i7bc03571971f6f14(l, lid0, t48, t50.as_ptr() as *const u8, 0u32, t52, 32u32, t54, t56, t58, t72, t73);
		}
	}
}

