//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `po_search`.
pub(super) unsafe fn i3e5d79e70eeac1fe(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<4>, x3: *const u8, x4: R<2>, x5: *const u8) -> R<2> {
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let mut x21: u32 = 0;
	let mut x23: u32 = 0;
	let mut x26: u32 = 0;
	let mut x29: u32 = 0;
	let mut x43: u32 = 0;
	let [mut x6, mut x8, mut x13, mut x14, mut x15, mut x19, mut x20, mut x22, mut x24, mut x25, mut x27, mut x28, mut x33, mut x34, mut x35, mut x36, mut x37, mut x39, mut x40, mut x41, mut x42] = [Z2; 21];
	let [mut x10, mut x11, mut x12, mut x16, mut x17, mut x18, mut x30, mut x31, mut x32, mut x38] = [Z4; 10];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = Z2;
	x6 = t0;
	x7 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = iota(x1i);
		let t3 = ix_on(t1, t2);
		let t4 = ld_u32(x1b.wrapping_add(52u64 as usize) as *const u8, t3, 64);
		let t5 = splat(x7);
		let t6 = clt_r(t5, t4);
		t1 = t1 & t6;
		if !any(&t1) { break; }
		let mut t7 = Z2;
		let t8 = shr64(x2, (x7 as u64) as u32);
		let t9 = splat(1u32);
		let t10 = lo(t8) & t9;
		let t11 = ne64(cat_w(t10, Z2), splat64(0u64));
		let t12 = t1 & !t11;
		let mut t13: R<2> = t11;
		if any(&t12) {
			let t14 = splat(x7);
			let t15 = i236591244c9e4f27(l, lid0, t12, x0, x1b, x1i, t14);
			let t16 = !t15;
			t13 = bsl_r(t12, t16, t13);
		}
		let t17 = t1 & t13;
		if any(&t17) {
			t7 = t7 | t17;
		}
		let t18: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t1[r], live[r]), t7[r])));
		if any(&t18) {
			let t19 = splat(12u32);
			let t20 = ceq_r(x6, t19);
			let t21 = t18 & t20;
			{
				let t22 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t21, t22, res);
				live = live & !t21;
			}
			let t23: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t18[r], live[r]), t7[r])));
			if any(&t23) {
				let t24 = splat(114688u32);
				let t25 = x4 + t24;
				let t26 = t25 + x6;
				let t27 = splat((x7 as u8) as u32);
				let t28 = words2(t26);
				stj_u8(t23, t27, |j| (x3 as *mut u8).add(t28[j] as usize * 1));
				let t29 = x6;
				x6 = x6 - t23;
			}
		}
		let t30 = t1 & live;
		let t31 = x7;
		x7 = x7.wrapping_add(1u32);
		t1 = t1 & live;
	}
	if any(&live) {
		let t32 = splat(2u32);
		let t33 = clt_r(x6, t32);
		let t34 = live & t33;
		{
			let t35 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t34, t35, res);
			live = live & !t34;
		}
		if any(&live) {
			let t36 = splat(1u32);
			x8 = R(core::array::from_fn(|r| vshlq_u32(t36[r], vreinterpretq_s32_u32(vandq_u32(x6[r], vdupq_n_u32(31))))));
			x9 = 0u32;
			let mut t37 = live;
			loop {
				let t38 = splat(x9);
				let t39 = clt_r(t38, x8);
				t37 = t37 & t39;
				if !any(&t37) { break; }
				let t40 = splat(24u32.wrapping_mul(x9));
				let t41 = x4 + t40;
				let t42 = splat64(18446744073709551615u64);
				let t43 = words2(t41);
				stj_u64(t37, t42, |j| (x3 as *mut u8).add(t43[j] as usize * 1));
				let t44 = t37 & live;
				let t45 = x9;
				x9 = x9.wrapping_add(1u32);
			}
			x10 = x2;
			let t46 = splat64(0u64);
			x11 = t46;
			x12 = splat64(65536u64);
			let t47 = ia62201b3a56f06f6(l, lid0, live, x0, x1b, x1i, &mut x10, &mut x11, &mut x12);
			let t48 = !t47;
			let t49 = live & t48;
			{
				let t50 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t49, t50, res);
				live = live & !t49;
			}
			if any(&live) {
				let t51: R<2>;
				let t52 = bits(&live);
				if t52.count_ones() <= 2 {
					let t53 = words2(x4);
					let t54 = words2(x6);
					let t55 = words4(x10);
					let mut t56 = [0u32; 8];
					let mut t57 = t52;
					while t57 != 0 {
						let j = t57.trailing_zeros() as usize;
						t57 &= t57 - 1;
						let t58 = if1cf36945f8fbd4c(l, lid0, splat(u32::MAX), x3, t53[j], t54[j], (t55[8 + j] as u64) << 32 | t55[j] as u64);
						t56[j] = t58;
					}
					t51 = regs2(t56);
				} else {
					t51 = i33edcec6add2c627(l, lid0, live, x3, x4, x6, x10);
				}
				x13 = t51;
				let t59 = splat(24u32);
				let t60 = t59 * x13;
				let t61 = x4 + t60;
				let t62 = words2(t61);
				stj_u64(live, x11, |j| (x3 as *mut u8).add(t62[j] as usize * 1));
				let t63 = t59 * x13;
				let t64 = x4 + t63;
				let t65 = splat(8u32);
				let t66 = t64 + t65;
				let t67 = words2(t66);
				stj_u64(live, x12, |j| (x3 as *mut u8).add(t67[j] as usize * 1));
				let t68 = t59 * x13;
				let t69 = x4 + t68;
				let t70 = splat(16u32);
				let t71 = t69 + t70;
				let t72 = words2(t71);
				stj_u64(live, x10, |j| (x3 as *mut u8).add(t72[j] as usize * 1));
				let t73 = splat(98304u32);
				let t74 = x4 + t73;
				let t75 = splat(4u32);
				let t76 = t75 * x13;
				let t77 = t74 + t76;
				let t78 = splat(4294967295u32);
				let t79 = words2(t77);
				stj_u32(live, t78, |j| (x3 as *mut u8).add(t79[j] as usize * 1));
				x14 = bsl_r(live, x13, x14);
				let mut t80 = live;
				loop {
					let t81 = clt_r(x14, x8);
					t80 = t80 & t81;
					if !any(&t80) { break; }
					let mut t82 = Z2;
					let t83 = t59 * x14;
					x15 = x4 + t83;
					let t84 = ix_on(t80, x15);
					x16 = ld_u64(x3 as *const u8, t84, 1);
					let t85 = eq64(x16, splat64(18446744073709551615u64));
					let t86 = t80 & t85;
					if any(&t86) {
						t82 = t82 | t86;
					}
					let t87: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t80[r], live[r]), t82[r])));
					if any(&t87) {
						let t88 = x15 + t65;
						let t89 = ix_on(t87, t88);
						x17 = ld_u64(x3 as *const u8, t89, 1);
						let t90 = x15 + t70;
						let t91 = ix_on(t87, t90);
						x18 = ld_u64(x3 as *const u8, t91, 1);
						x19 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						x20 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						x21 = 0u32;
						let mut t92 = t87;
						loop {
							let t93 = splat(x21);
							let t94 = clt_r(t93, x6);
							t92 = t92 & t94;
							if !any(&t92) { break; }
							let t95 = splat(114688u32);
							let t96 = x4 + t95;
							let t97 = splat(x21);
							let t98 = t96 + t97;
							let t99 = ix_on(t92, t98);
							x22 = ld_u8(x3 as *const u8, t99, 1);
							let t100: R<2> = R(core::array::from_fn(|r| vshlq_u32(x14[r], vnegq_s32(vdupq_n_s32((x21 & 31) as i32)))));
							let t101 = t100 & t36;
							let t102 = ceq_r(t101, t0);
							let t103: R<2> = lo(x22);
							let t104 = shrv64(x18, t103);
							let t105 = lo(t104) & t36;
							let t106 = eq64(cat_w(t105, Z2), splat64(0u64));
							let t107 = t102 & t106;
							let t108 = t92 & t107;
							let mut t109: R<2> = t107;
							if any(&t108) {
								let t110 = ic56a7e4ae5eb5592(l, lid0, t108, x0, x1b, x1i, x22, x18);
								t109 = bsl_r(t108, t110, t109);
							}
							let t111 = t92 & t109;
							{
								let t112 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
								x19 = bsl_r(t111, t112, x19);
							}
							let t113 = t92 & live;
							let t114 = x21;
							x21 = x21.wrapping_add(1u32);
						}
						x23 = 0u32;
						let mut t115 = t87;
						loop {
							let t116 = splat(x23);
							let t117 = clt_r(t116, x6);
							t115 = t115 & t117;
							if !any(&t115) { break; }
							let mut t118 = Z2;
							let t119 = splat(114688u32);
							let t120 = x4 + t119;
							let t121 = splat(x23);
							let t122 = t120 + t121;
							let t123 = ix_on(t115, t122);
							x24 = ld_u8(x3 as *const u8, t123, 1);
							let t124: R<2> = R(core::array::from_fn(|r| vshlq_u32(x14[r], vnegq_s32(vdupq_n_s32((x23 & 31) as i32)))));
							let t125 = t124 & t36;
							let t126 = cne_r(t125, t0);
							let t127: R<2> = lo(x24);
							let t128 = shrv64(x18, t127);
							let t129 = lo(t128) & t36;
							let t130 = ne64(cat_w(t129, Z2), splat64(0u64));
							let t131 = t126 | t130;
							let t132 = t115 & t131;
							if any(&t132) {
								t118 = t118 | t132;
							}
							let t133: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t115[r], live[r]), t118[r])));
							if any(&t133) {
								let t134 = t133 & x19;
								let mut t135: R<2> = x19;
								if any(&t134) {
									let t136 = ic56a7e4ae5eb5592(l, lid0, t134, x0, x1b, x1i, x24, x18);
									let t137 = !t136;
									t135 = bsl_r(t134, t137, t135);
								}
								let t138 = t133 & t135;
								if any(&t138) {
									t118 = t118 | t138;
								}
								let t139: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t133[r], live[r]), t118[r])));
								if any(&t139) {
									let t140 = i2eee3238b314fffd(l, lid0, t139, x0, x1b, x1i, x24, x18, &mut x25);
									let t141 = cne_r(t140, t0);
									let t142 = t139 & t141;
									{
										let t143 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
										x20 = bsl_r(t142, t143, x20);
									}
								}
							}
							let t144 = t115 & live;
							let t145 = x23;
							x23 = x23.wrapping_add(1u32);
						}
						x26 = 0u32;
						let mut t146 = t87;
						loop {
							let t147 = splat(x26);
							let t148 = clt_r(t147, x6);
							t146 = t146 & t148;
							if !any(&t146) { break; }
							let mut t149 = Z2;
							let t150 = splat(114688u32);
							let t151 = x4 + t150;
							let t152 = splat(x26);
							let t153 = t151 + t152;
							let t154 = ix_on(t146, t153);
							x27 = ld_u8(x3 as *const u8, t154, 1);
							let t155: R<2> = R(core::array::from_fn(|r| vshlq_u32(x14[r], vnegq_s32(vdupq_n_s32((x26 & 31) as i32)))));
							let t156 = t155 & t36;
							let t157 = cne_r(t156, t0);
							let t158: R<2> = lo(x27);
							let t159 = shrv64(x18, t158);
							let t160 = lo(t159) & t36;
							let t161 = ne64(cat_w(t160, Z2), splat64(0u64));
							let t162 = t157 | t161;
							let t163 = t146 & t162;
							if any(&t163) {
								t149 = t149 | t163;
							}
							let t164: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t146[r], live[r]), t149[r])));
							if any(&t164) {
								let t165 = t164 & x19;
								let mut t166: R<2> = x19;
								if any(&t165) {
									let t167 = ic56a7e4ae5eb5592(l, lid0, t165, x0, x1b, x1i, x27, x18);
									let t168 = !t167;
									t166 = bsl_r(t165, t168, t166);
								}
								let t169 = t164 & t166;
								if any(&t169) {
									t149 = t149 | t169;
								}
								let t170: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t164[r], live[r]), t149[r])));
								if any(&t170) {
									let t171 = t170 & x20;
									let mut t172: R<2> = x20;
									if any(&t171) {
										let t173 = i2eee3238b314fffd(l, lid0, t171, x0, x1b, x1i, x27, x18, &mut x28);
										let t174 = ceq_r(t173, t0);
										t172 = bsl_r(t171, t174, t172);
									}
									let t175 = t170 & t172;
									if any(&t175) {
										t149 = t149 | t175;
									}
									let t176: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t170[r], live[r]), t149[r])));
									if any(&t176) {
										let t177 = if8c06f87c11ea759(l, lid0, t176, x0, x1b, x1i, x27, x18);
										let t178 = iota(0u32);
										let t179 = ix_on(t176, t178);
										let t180 = ld_u32((t177.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t179, 48);
										let t181 = ceq_r(t180, t0);
										let t182 = t176 & t181;
										{
											let t183 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
											res = bsl_r(t182, t183, res);
											live = live & !t182;
										}
										let t184: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t176[r], live[r]), t149[r])));
										if any(&t184) {
											let t185: R<4>;
											let t186 = bits(&t184);
											if t186.count_ones() <= 2 {
												let t187 = words4(x16);
												let t188 = words4(x17);
												let mut t189 = [0u32; 16];
												let mut t190 = t186;
												while t190 != 0 {
													let j = t190.trailing_zeros() as usize;
													t190 &= t190 - 1;
													let t191: *const u8 = ((t177.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48));
													let t192 = i43ec83f4a3e2ab28(l, lid0, splat(u32::MAX), t191, (t187[8 + j] as u64) << 32 | t187[j] as u64, (t188[8 + j] as u64) << 32 | t188[j] as u64);
													let t193: u64 = t192;
													t189[j] = t193 as u32;
													t189[8 + j] = (t193 >> 32) as u32;
												}
												t185 = regs4(t189);
											} else {
												t185 = i04604ba59332ca76(l, lid0, t184, t177.as_ptr() as *const u8, 0u32, x16, x17);
											}
											x30 = t185;
											let t194 = ix_on(t184, t178);
											let t195 = ld_u64((t177.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t194, 48);
											let t196: R<4>;
											let t197 = bits(&t184);
											if t197.count_ones() <= 2 {
												let t198 = words4(x17);
												let t199 = words4(t195);
												let mut t200 = [0u32; 16];
												let mut t201 = t197;
												while t201 != 0 {
													let j = t201.trailing_zeros() as usize;
													t201 &= t201 - 1;
													let t202 = ie070f1a2064cd147(l, lid0, splat(u32::MAX), (t198[8 + j] as u64) << 32 | t198[j] as u64, (t199[8 + j] as u64) << 32 | t199[j] as u64);
													let t203: u64 = t202;
													t200[j] = t203 as u32;
													t200[8 + j] = (t203 >> 32) as u32;
												}
												t196 = regs4(t200);
											} else {
												t196 = i6ed99ee7df14066b(l, lid0, t184, x17, t195);
											}
											x31 = t196;
											let t204: R<2> = lo(x27);
											let t205 = shlv64(splat64(1u64), t204);
											x32 = x18 | t205;
											let t206 = ia62201b3a56f06f6(l, lid0, t184, x0, x1b, x1i, &mut x32, &mut x30, &mut x31);
											let t207 = !t206;
											let t208 = t184 & t207;
											{
												let t209 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
												res = bsl_r(t208, t209, res);
												live = live & !t208;
											}
											let t210: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t184[r], live[r]), t149[r])));
											if any(&t210) {
												let t211: R<2>;
												let t212 = bits(&t210);
												if t212.count_ones() <= 2 {
													let t213 = words2(x4);
													let t214 = words2(x6);
													let t215 = words4(x32);
													let mut t216 = [0u32; 8];
													let mut t217 = t212;
													while t217 != 0 {
														let j = t217.trailing_zeros() as usize;
														t217 &= t217 - 1;
														let t218 = if1cf36945f8fbd4c(l, lid0, splat(u32::MAX), x3, t213[j], t214[j], (t215[8 + j] as u64) << 32 | t215[j] as u64);
														t216[j] = t218;
													}
													t211 = regs2(t216);
												} else {
													t211 = i33edcec6add2c627(l, lid0, t210, x3, x4, x6, x32);
												}
												x33 = t211;
												let t219 = t59 * x33;
												x34 = x4 + t219;
												let t220 = ix_on(t210, x34);
												let t221 = ld_u64(x3 as *const u8, t220, 1);
												let t222 = lt64(x30, t221);
												let t223 = t210 & t222;
												{
													let t224 = words2(x34);
													stj_u64(t223, x30, |j| (x3 as *mut u8).add(t224[j] as usize * 1));
													let t225 = x34 + t65;
													let t226 = words2(t225);
													stj_u64(t223, x31, |j| (x3 as *mut u8).add(t226[j] as usize * 1));
													let t227 = x34 + t70;
													let t228 = words2(t227);
													stj_u64(t223, x32, |j| (x3 as *mut u8).add(t228[j] as usize * 1));
													let t229 = splat(x26.wrapping_shl(16u32 as u32));
													let t230 = x14 | t229;
													let t231 = x4 + t73;
													let t232 = t75 * x33;
													let t233 = t231 + t232;
													let t234 = words2(t233);
													stj_u32(t223, t230, |j| (x3 as *mut u8).add(t234[j] as usize * 1));
												}
											}
										}
									}
								}
							}
							let t235 = t146 & live;
							let t236 = x26;
							x26 = x26.wrapping_add(1u32);
							t146 = t146 & live;
						}
					}
					let t237 = t80 & live;
					let t238 = x14;
					x14 = x14 - t237;
					t80 = t80 & live;
				}
				if any(&live) {
					x35 = x8 - t36;
					let t239 = t59 * x35;
					let t240 = x4 + t239;
					let t241 = ix_on(live, t240);
					let t242 = ld_u64(x3 as *const u8, t241, 1);
					let t243 = eq64(t242, splat64(18446744073709551615u64));
					let t244 = live & t243;
					{
						let t245 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = bsl_r(t244, t245, res);
						live = live & !t244;
					}
					if any(&live) {
						x36 = bsl_r(live, t0, x36);
						x37 = bsl_r(live, x35, x37);
						let mut t246 = live;
						loop {
							let t247 = bits(&t246);
							if t247.count_ones() <= 2 {
								let mut t248 = t247;
								while t248 != 0 {
									let j = t248.trailing_zeros() as usize;
									t248 &= t248 - 1;
									let t249 = words2(x4);
									let mut x4_j: u32 = t249[j];
									let t250 = words2(x36);
									let mut x36_j: u32 = t250[j];
									let t251 = words2(x37);
									let mut x37_j: u32 = t251[j];
									loop {
										if !((x3.wrapping_add((x4_j.wrapping_add(98304u32).wrapping_add(4u32.wrapping_mul(x37_j)) as u64) as usize) as *const u32).read_unaligned() != 4294967295u32) { break; }
										let t252 = x36_j;
										x36_j = x36_j.wrapping_add(1u32);
										x37_j = (x3.wrapping_add((x4_j.wrapping_add(98304u32).wrapping_add(4u32.wrapping_mul(x37_j)) as u64) as usize) as *const u32).read_unaligned() & 65535u32;
									}
									let mut t253 = words2(x36);
									t253[j] = x36_j as u32;
									x36 = regs2(t253);
									let mut t254 = words2(x37);
									t254[j] = x37_j as u32;
									x37 = regs2(t254);
								}
								break;
							}
							let t255 = x4 + t73;
							let t256 = t75 * x37;
							let t257 = t255 + t256;
							let t258 = ix_on(t246, t257);
							let t259 = ld_u32(x3 as *const u8, t258, 1);
							let t260 = cne_r(t259, t78);
							t246 = t246 & t260;
							if !any(&t246) { break; }
							let t261 = x36;
							x36 = x36 - t246;
							let t262 = t246 & live;
							if any(&t262) {
								let t263 = x4 + t73;
								let t264 = t75 * x37;
								let t265 = t263 + t264;
								let t266 = ix_on(t262, t265);
								let t267 = ld_u32(x3 as *const u8, t266, 1);
								let t268 = splat(65535u32);
								x37 = t267 & t268;
							}
						}
						x38 = bsl_w(live, t46, x38);
						x39 = bsl_r(live, x36, x39);
						x40 = bsl_r(live, x35, x40);
						let mut t269 = live;
						loop {
							let t270 = x4 + t73;
							let t271 = t75 * x40;
							let t272 = t270 + t271;
							let t273 = ix_on(t269, t272);
							let t274 = ld_u32(x3 as *const u8, t273, 1);
							let t275 = cne_r(t274, t78);
							t269 = t269 & t275;
							if !any(&t269) { break; }
							let t276 = splat(114688u32);
							let t277 = x4 + t276;
							let t278 = x4 + t73;
							let t279 = t75 * x40;
							let t280 = t278 + t279;
							let t281 = ix_on(t269, t280);
							let t282 = ld_u32(x3 as *const u8, t281, 1);
							let t283: R<2> = R(core::array::from_fn(|r| vshlq_u32(t282[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
							let t284 = t277 + t283;
							let t285 = ix_on(t269, t284);
							x41 = ld_u8(x3 as *const u8, t285, 1);
							let t286 = x39 - t36;
							let t287 = x39;
							x39 = t286;
							let t288: R<2> = R(core::array::from_fn(|r| vandq_u32(x41[r], vdupq_n_u32(255))));
							let t289 = iota(x1i);
							let t290 = ix_on(t269, t289);
							let t291 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t290, 64);
							let t292 = t291 + t59;
							let t293 = t292 + x39;
							let t294 = words2(t293);
							stj_u8(t269, t288, |j| (x5 as *mut u8).add(t294[j] as usize * 1));
							let t295: R<2> = lo(x41);
							let t296 = shlv64(splat64(1u64), t295);
							let t297 = x38 | t296;
							x38 = bsl_w(t269, t297, x38);
							let t298 = t269 & live;
							if any(&t298) {
								let t299 = x4 + t73;
								let t300 = t75 * x40;
								let t301 = t299 + t300;
								let t302 = ix_on(t298, t301);
								let t303 = ld_u32(x3 as *const u8, t302, 1);
								let t304 = splat(65535u32);
								x40 = t303 & t304;
							}
						}
						x42 = bsl_r(live, x36, x42);
						x43 = 0u32;
						loop {
							if !(x43 < 64u32) { break; }
							let t305 = shr64(x38, (x43 as u64) as u32);
							let t306 = lo(t305) & t36;
							let t307 = eq64(cat_w(t306, Z2), splat64(0u64));
							let t308 = live & t307;
							if any(&t308) {
								let t309 = iota(x1i);
								let t310 = ix_on(t308, t309);
								let t311 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t310, 64);
								let t312 = t311 + t59;
								let t313 = t312 + x42;
								let t314 = splat((x43 as u8) as u32);
								let t315 = words2(t313);
								stj_u8(t308, t314, |j| (x5 as *mut u8).add(t315[j] as usize * 1));
								let t316 = x42;
								x42 = x42 - t308;
							}
							let t317 = x43;
							x43 = x43.wrapping_add(1u32);
						}
						let t318 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						res = bsl_r(live, t318, res);
						live = live & !live;
					}
				}
			}
		}
	}
	res
}

/// `clif_rel_group`.
pub(super) unsafe fn i3e811829acc2f529(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u64) -> u64 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u64 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: u64 = 0;
	let mut x19: u8 = 0;
	let mut x20: u64 = 0;
	let mut x21: u64 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x27: u32 = 0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u64 = 0;
	let mut x36: u64 = 0;
	let mut x37: u64 = 0;
	let mut x38: u64 = 0;
	let mut x39: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	if !any(&live) { return res; }
	x4 = 0u32;
	x5 = 0u32;
	x6 = 0u32;
	x7 = 0u32;
	x8 = 0u64;
	x4 = x1;
	x5 = x2;
	x6 = x3 as u32;
	x9 = (x0.wrapping_add((x4.wrapping_add(112u32) as u64) as usize) as *const u32).read_unaligned();
	x10 = (x9 as i32) as u32;
	x11 = x4.wrapping_add(112u32);
	x12 = x11 & (18446744073709551608u64 as u32);
	x13 = x10.wrapping_mul(8u32);
	x14 = x12.wrapping_add(x13);
	x15 = x5;
	x16 = x15.wrapping_mul(120u32);
	x7 = x14.wrapping_add(x16);
	x17 = (x0.wrapping_add((x7.wrapping_add(36u32) as u64) as usize) as *const u32).read_unaligned();
	x18 = x17 as u64;
	x19 = (x18 == 0u64) as u8;
	if ((((x19) as i32)) != (0i32)) {
		x20 = 0u64;
		x21 = x20;
		x8 = x21;
	} else {
		x22 = (x0.wrapping_add((x7.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
		x23 = x6 & x22;
		x24 = (x0.wrapping_add((x7.wrapping_add(32u32) as u64) as usize) as *const u32).read_unaligned();
		x25 = (x24 as i32) as u32;
		x26 = x7.wrapping_add(32u32);
		x27 = x26 & (18446744073709551612u64 as u32);
		x28 = x25.wrapping_mul(4u32);
		x29 = x27.wrapping_add(x28);
		let t0: u32;
		if ((2u32) < (32u32)) {
			t0 = x23.wrapping_shl(2u32 as u32);
		} else {
			t0 = 0u32;
		}
		x30 = t0;
		x31 = x29.wrapping_add(x30);
		x32 = (x0.wrapping_add((x31 as u64) as usize) as *const u32).read_unaligned();
		x33 = (x0.wrapping_add((x31.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
		x34 = x33.wrapping_sub(x32);
		x35 = x32 as u64;
		x36 = x35.wrapping_shl(32u64 as u32);
		x37 = x34 as u64;
		x38 = x36 | x37;
		x39 = x38;
		x8 = x39;
	}
	res = x8;
	return res;
}

/// `ch_w64`.
#[inline]
pub(super) unsafe fn i3f142ec200f4a070(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> i64 {
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	res = (((x0.wrapping_add((x1.wrapping_add(4u32.wrapping_mul(x2)) as u64) as usize) as *const u32).read_unaligned() as u64) | ((x0.wrapping_add((x1.wrapping_add(4u32.wrapping_mul(x2)).wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl(32u64 as u32)) as i64;
	return res;
}

/// `ic_len`.
#[inline]
pub(super) unsafe fn i3f7528a7f65c4592(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	return res;
}

/// `text_byte`.
pub(super) unsafe fn i3f8c6069bb6b026a(l: &Launch, lid0: u32, x0: *const u8) -> i32 {
	let mut live = splat(u32::MAX);
	let mut res: i32 = 0;
	if (((x0.wrapping_add(36usize) as *const u32).read_unaligned()) == ((x0.wrapping_add(32usize) as *const u32).read_unaligned())) {
		let t0 = i274cd0016b877be9(l, lid0, x0, x0.wrapping_add(24usize), x0.wrapping_add(28usize));
		(x0.wrapping_add(32usize) as *mut u32).write_unaligned(t0);
		(x0.wrapping_add(36usize) as *mut u32).write_unaligned(0u32);
		if (((x0.wrapping_add(32usize) as *const u32).read_unaligned()) == (0u32)) {
			res = -1i32;
			return res;
		}
		if (((x0.wrapping_add(32usize) as *const u32).read_unaligned()) == (4294967295u32)) {
			res = -2i32;
			return res;
		}
	}
	let t1 = (x0.wrapping_add(36usize) as *const u32).read_unaligned();
	(x0.wrapping_add(36usize) as *mut u32).write_unaligned((x0.wrapping_add(36usize) as *const u32).read_unaligned().wrapping_add(1u32));
	res = ((x0.wrapping_add(28usize) as *const u32).read_unaligned().wrapping_shr(8u32.wrapping_mul(t1) as u32) & 255u32) as i32;
	return res;
}

/// `docs_module`.
#[inline]
pub(super) unsafe fn i3fb2d955a343f832(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> i64 {
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x1).wrapping_add(0u32))) as u64) as usize) as *const u64).read_unaligned() as i64;
	return res;
}

/// `enc_min`.
pub(super) unsafe fn i3fbb7c903d16894b(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = clt_r(x0, x1);
	let mut t1 = Z2;
	let t2 = live & t0;
	let t3 = live & !t0;
	{
		t1 = bsl_r(t2, x0, t1);
	}
	{
		t1 = bsl_r(t3, x1, t1);
	}
	res = t1;
	return res;
}

/// `wv_find`.
pub(super) unsafe fn i3fc51686d22a7d5c(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: *const u8, x8: R<2>, x9: R<2>, x10: R<2>, x11: u32, x12: u32) -> R<2> {
	let mut x13: u32 = 0;
	let mut x15: u32 = 0;
	let [mut x14, mut x16] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x13 = (x7.wrapping_add(320usize) as *const u32).read_unaligned().wrapping_sub(1u32);
	let t0 = ia5d15ca940f0f0a4(l, lid0, live, arg0, x1, x2, x3, x4, x5, x6, x8, x9, x10);
	let t1 = splat(x13);
	x14 = t0 & t1;
	x15 = 0u32;
	let mut t2 = live;
	loop {
		let t3 = splat(if x15 <= x13 { u32::MAX } else { 0 });
		t2 = t2 & t3;
		if !any(&t2) { break; }
		let t4 = splat(4u32);
		let t5 = t4 * x14;
		let t6 = Z2;
		let t7 = t5 + t6;
		let t8 = t4 * t7;
		let t9 = splat(384u32);
		let t10 = t9 + t8;
		let t11 = ix_on(t2, t10);
		x16 = ld_u32(x7 as *const u8, t11, 1);
		let t12 = ceq_r(x16, t6);
		let t13 = t2 & t12;
		{
			let t14 = splat(4294967295u32);
			res = bsl_r(t13, t14, res);
			live = live & !t13;
		}
		let t15 = t2 & live;
		if any(&t15) {
			let t16 = splat(1u32);
			let t17 = x16 - t16;
			let t18 = i340016424fcc6590(l, lid0, t15, arg0, x1, x2, x3, x4, x5, x6, x8, x9, x10, t17, x11, x12);
			let t19 = t15 & t18;
			{
				res = bsl_r(t19, x14, res);
				live = live & !t19;
			}
			let t20 = t15 & live;
			if any(&t20) {
				let t21 = x14 + t16;
				let t22 = splat(x13);
				x14 = t21 & t22;
			}
		}
		let t23 = t2 & live;
		let t24 = x15;
		x15 = x15.wrapping_add(1u32);
		t2 = t2 & live;
	}
	if any(&live) {
		let t25 = splat(4294967295u32);
		res = bsl_r(live, t25, res);
		live = live & !live;
	}
	res
}

/// `enc_dict`.
pub(super) unsafe fn i3fc7d3a6ccc7683d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> [[u8; 64]; 8] {
    let a0: u32 = (x0.wrapping_add(84usize) as *const u32).read_unaligned();
    let a1: i64 = (x0 as *const i64).read_unaligned();
    let a2: bool = (x0.wrapping_add(88usize) as *const bool).read_unaligned();
    let a3: u32 = (x0.wrapping_add(160usize) as *const u32).read_unaligned();
    let a4: u64 = (x0.wrapping_add(240usize) as *const u64).read_unaligned();
	let mut x2_0: u32 = 0;
	let mut x2_4: u32 = 0;
	let mut x2_16: u32 = 0;
	let mut x2_20: u32 = 0;
	let mut x2_24: u32 = 0;
	let mut x2_28: u32 = 0;
	let mut x2_32: u32 = 0;
	let mut x2_36: u32 = 0;
	let mut x2_40: u32 = 0;
	let mut x2_44: u32 = 0;
	let [mut x3, mut x2_8, mut x2_12] = [Z2; 3];
	let [mut x4, mut x5, mut x2_48, mut x2_56] = [Z4; 4];
	let mut live = k;
	let mut res: [[u8; 64]; 8] = [[0u8; 64]; 8];
	if !any(&live) { return res; }
	let t0 = i1c37e5db077bc1a4(l, lid0, live, a0, a1);
	x2_0 = (t0.as_ptr() as *const u32).read_unaligned();
	x2_4 = (t0.as_ptr().wrapping_add(4) as *const u32).read_unaligned();
	x2_8 = splat((t0.as_ptr().wrapping_add(8) as *const u32).read_unaligned());
	x2_12 = splat((t0.as_ptr().wrapping_add(12) as *const u32).read_unaligned());
	x2_16 = (t0.as_ptr().wrapping_add(16) as *const u32).read_unaligned();
	x2_20 = (t0.as_ptr().wrapping_add(20) as *const u32).read_unaligned();
	x2_24 = (t0.as_ptr().wrapping_add(24) as *const u32).read_unaligned();
	x2_28 = (t0.as_ptr().wrapping_add(28) as *const u32).read_unaligned();
	x2_32 = (t0.as_ptr().wrapping_add(32) as *const u32).read_unaligned();
	x2_36 = (t0.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
	x2_40 = (t0.as_ptr().wrapping_add(40) as *const u32).read_unaligned();
	x2_44 = (t0.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
	x2_48 = splat64((t0.as_ptr().wrapping_add(48) as *const u64).read_unaligned());
	x2_56 = splat64((t0.as_ptr().wrapping_add(56) as *const u64).read_unaligned());
	let t1 = splat(2u32);
	let t2 = clt_r(x1, t1);
	let t3: R<2> = R(core::array::from_fn(|r| vorrq_u32(vdupq_n_u32(if a2 { u32::MAX } else { 0 }), t2[r])));
	let t4 = t3 & live;
	if any(&t4) {
		let mut t5 = [[0u8; 64]; 8];
		let t6 = words2(x2_8);
		let t7 = words2(x2_12);
		let t8 = words4(x2_48);
		let t9 = words4(x2_56);
		for j in 0..8 { (t5[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(x2_0); (t5[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(x2_4); (t5[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t6[j]); (t5[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t7[j]); (t5[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(x2_16); (t5[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); (t5[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(x2_24); (t5[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x2_28); (t5[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x2_32); (t5[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(x2_36); (t5[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(x2_40); (t5[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(x2_44); (t5[j].as_mut_ptr().add(48) as *mut u64).write_unaligned((t8[8 + j] as u64) << 32 | t8[j] as u64); (t5[j].as_mut_ptr().add(56) as *mut u64).write_unaligned((t9[8 + j] as u64) << 32 | t9[j] as u64); }
		for j in 0..8 { { res[j] = (((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)) as *const [u8; 64]).read_unaligned(); } }
		return res;
	}
	let t10 = splat(1u32);
	let t11 = x1 - t10;
	let t12 = cat_w(lo(t11), Z2);
	x3 = i69949aa638a9c874(l, lid0, live, t12);
	let t13 = splat64(a0 as u64);
	x4 = i7a07396f215cbf07(l, lid0, live, t13, x3);
	let t14 = cat_w(lo(x1), Z2);
	let t15 = splat(a3);
	x5 = i7a07396f215cbf07(l, lid0, live, t14, t15);
	let t16 = x4 + x5;
	let t17 = ge64(t16, splat64(a4));
	let t18 = t17 & live;
	if any(&t18) {
		let mut t19 = [[0u8; 64]; 8];
		let t20 = words2(x2_8);
		let t21 = words2(x2_12);
		let t22 = words4(x2_48);
		let t23 = words4(x2_56);
		for j in 0..8 { (t19[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(x2_0); (t19[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(x2_4); (t19[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t20[j]); (t19[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t21[j]); (t19[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(x2_16); (t19[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); (t19[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(x2_24); (t19[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x2_28); (t19[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x2_32); (t19[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(x2_36); (t19[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(x2_40); (t19[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(x2_44); (t19[j].as_mut_ptr().add(48) as *mut u64).write_unaligned((t22[8 + j] as u64) << 32 | t22[j] as u64); (t19[j].as_mut_ptr().add(56) as *mut u64).write_unaligned((t23[8 + j] as u64) << 32 | t23[j] as u64); }
		for j in 0..8 { { res[j] = (((t19.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)) as *const [u8; 64]).read_unaligned(); } }
		return res;
	}
	x2_0 = 5u32;
	x2_4 = a3;
	x2_8 = x3;
	x2_12 = x1;
	x2_48 = x4;
	x2_56 = x5;
	let mut t24 = [[0u8; 64]; 8];
	let t25 = words2(x2_8);
	let t26 = words2(x2_12);
	let t27 = words4(x2_48);
	let t28 = words4(x2_56);
	for j in 0..8 { (t24[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(x2_0); (t24[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(x2_4); (t24[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t25[j]); (t24[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t26[j]); (t24[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(x2_16); (t24[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); (t24[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(x2_24); (t24[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x2_28); (t24[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x2_32); (t24[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(x2_36); (t24[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(x2_40); (t24[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(x2_44); (t24[j].as_mut_ptr().add(48) as *mut u64).write_unaligned((t27[8 + j] as u64) << 32 | t27[j] as u64); (t24[j].as_mut_ptr().add(56) as *mut u64).write_unaligned((t28[8 + j] as u64) << 32 | t28[j] as u64); }
	for j in 0..8 { { res[j] = (((t24.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)) as *const [u8; 64]).read_unaligned(); } }
	return res;
}

/// `text_in`.
pub(super) unsafe fn i3fe142b93d45fd0e(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> [u8; 24] {
	let mut x3_0: *const u8 = core::ptr::null();
	let mut x3_8: u32 = 0;
	let mut x3_12: u32 = 0;
	let mut x3_16: bool = false;
	let mut x3_17: u8 = 0;
	let mut x3_18: u16 = 0;
	let mut x3_20: u32 = 0;
	let mut live = k;
	let mut res: [u8; 24] = [0u8; 24];
	x3_0 = 0usize as *const u8;
	x3_8 = 0u32;
	x3_12 = 0u32;
	x3_16 = false;
	x3_17 = 0u8;
	x3_18 = 0u16;
	x3_20 = 0u32;
	x3_0 = x0;
	x3_8 = x1;
	x3_12 = x2;
	x3_16 = 0i32 != 0;
	let mut t0 = [0u8; 24];
	(t0.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x3_0);
	(t0.as_mut_ptr().add(8) as *mut u32).write_unaligned(x3_8);
	(t0.as_mut_ptr().add(12) as *mut u32).write_unaligned(x3_12);
	(t0.as_mut_ptr().add(16) as *mut bool).write_unaligned(x3_16);
	(t0.as_mut_ptr().add(17) as *mut u8).write_unaligned(x3_17);
	(t0.as_mut_ptr().add(18) as *mut u16).write_unaligned(x3_18);
	(t0.as_mut_ptr().add(20) as *mut u32).write_unaligned(x3_20);
	res = (t0.as_ptr() as *const [u8; 24]).read_unaligned();
	return res;
}

/// `pl_seen`.
pub(super) unsafe fn i400d7b5e9d4f446f(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: u32) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0: R<4>;
	if ((x2) < (64u32)) {
		let t1 = splat(424u32);
		let t2 = x1 + t1;
		let t3 = splat(4u32.wrapping_mul(x2));
		let t4 = t2 + t3;
		let t5 = ix_on(live, t4);
		let t6 = ld_u32(x0 as *const u8, t5, 1);
		t0 = cat_w(lo(t6), Z2);
	} else {
		t0 = splat64(0u64);
	}
	res = t0;
	return res;
}

/// `layer_part_of`.
pub(super) unsafe fn i40192711ddedcab6(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(60u64 as usize) as *const u8, t1, 200);
	let t3 = splat(4294967295u32);
	let t4 = ceq_r(t2, t3);
	let mut t5 = Z4;
	let t6 = live & t4;
	let t7 = live & !t4;
	{
		let t8 = splat64(0i64 as u64);
		t5 = bsl_w(t6, t8, t5);
	}
	if any(&t7) {
		let t9 = ix_on(t7, t0);
		let t10 = ld_u32(x0b.wrapping_add(60u64 as usize) as *const u8, t9, 200);
		let t11 = i12dd8b8c50acfd93(l, lid0, t7, x0b, x0i, x1, t10);
		t5 = bsl_w(t7, t11, t5);
	}
	res = t5;
	return res;
}

/// `ukl_atomic_cas`.
#[inline]
pub(super) unsafe fn i407ac983444e93e1(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let mut t0 = [0u32; 8];
	let t1 = words2(live);
	for j in 0..8 { if t1[j] != 0 { t0[j] = AtomicU32::from_ptr(x0 as *mut u32).compare_exchange(x1 as u32, x2 as u32, Relaxed, Relaxed).unwrap_or_else(|x| x) as u32; } }
	return res;
}

/// `stat_max`.
#[inline]
pub(super) unsafe fn i407b4bff98b9e255(l: &Launch, lid0: u32, k: R<2>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 24u32.wrapping_mul(x0.checked_div(1024u32).unwrap_or(0).wrapping_add(1u32));
	return res;
}

/// `rr_sym_value`.
pub(super) unsafe fn i407c215275aceecd(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(16u64);
	let t1 = lda_u64(t0, live);
	let t2 = icfb064eb423a1332(l, lid0, live, x0, x1);
	let t3 = t2 + splat64(4u64);
	let t4 = t1 + t3;
	res = lda_u32(t4, live);
	return res;
}

/// `ukl_stc_u32`.
pub(super) unsafe fn i4080d8288ba4dbeb(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2b: *const u8, x2i: R<2>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat64(x0 as usize as u64) + x1;
	let t1 = splat(7u32);
	let t2 = lo(t0) & t1;
	let t3 = splat(3u32);
	let t4 = t2 & t3;
	let t5 = Z2;
	let t6 = ceq_r(t4, t5);
	let t7: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if 1i32 != 0 { u32::MAX } else { 0 }), t6[r])));
	let t8 = live & t7;
	{
		let t9: R<2> = lo(x2i);
		let t10 = splat64(x2b as usize as u64) + cat_w(t9, Z2);
		let t11: R<2> = lo(t10);
		let t12 = cat_w(t8, t8);
		let t13 = x1 & t12;
		let t14 = splat64(x0 as usize as u64) + t13;
		sta_u32(t14, t8, t11);
	}
	let t15 = live & !t7;
	{
		let t16 = bits(&t15);
		if t16.count_ones() <= 2 {
			let t17 = words4(x1);
			let t18 = words2(x2i);
			let mut t19 = t16;
			while t19 != 0 {
				let j = t19.trailing_zeros() as usize;
				t19 &= t19 - 1;
				i4eeba803173490f2(l, lid0, splat(u32::MAX), x0, (t17[8 + j] as u64) << 32 | t17[j] as u64, (x2b as *const u8).wrapping_add((t18[j] as usize).wrapping_mul(1)) as usize as u64, 32u32);
			}
		} else {
			let t20: R<2> = lo(x2i);
			let t21 = splat64(x2b as usize as u64) + cat_w(t20, Z2);
			let t22 = cat_w(lo(t21), hi(t21));
			ia6dfdb76760e17b9(l, lid0, t15, x0, x1, t22, 32u32);
		}
	}
}

/// `merge_xpasses_items_n`.
pub(super) unsafe fn i4099ef71abfaffa2(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = idd32b09375fe1f49(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i09079509f58307b1(l, lid0, live, t2.as_ptr());
		let t6 = i87c56e5e4d20cdae(l, lid0, live, (t2.as_ptr() as *const *const u8).read_unaligned(), 24u32, t5);
		let t7 = i506ec0c0a150216d(l, lid0, live, t0.as_ptr());
		let t8 = i506ec0c0a150216d(l, lid0, live, t0.as_ptr());
		let t9 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
		let t10: u32 = (t7.as_ptr() as *const u32).read_unaligned().wrapping_add((t8.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned()).wrapping_mul(t9);
		let t11 = i87c56e5e4d20cdae(l, lid0, live, (t2.as_ptr() as *const *const u8).read_unaligned(), 32u32, t10);
		t4 = t6.wrapping_add(t11);
	}
	res = t4;
	return res;
}

/// `ukl_ld_window`.
pub(super) unsafe fn i40f0a2e2ea178c11(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u64, x2: u32) -> u64 {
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

/// `consolidate_rowsout_items_n`.
pub(super) unsafe fn i41020981979d7b81(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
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
		let t5 = i09079509f58307b1(l, lid0, live, t2.as_ptr());
		let t6 = i506ec0c0a150216d(l, lid0, live, t0.as_ptr());
		let t7 = i506ec0c0a150216d(l, lid0, live, t0.as_ptr());
		let t8 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
		let t9: u32 = (t6.as_ptr() as *const u32).read_unaligned().wrapping_add((t7.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned()).wrapping_mul(t8);
		let t10 = i77d0fa05e70b412e(l, lid0, live, t5, t9);
		let t11 = ie887d30dd9d84611(l, lid0, live, (t0.as_ptr().wrapping_add(16usize) as *const *const u8).read_unaligned());
		let t12 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
		let t13 = i86be5c68b4e5ff9a(l, lid0, live, t12);
		t4 = i77d0fa05e70b412e(l, lid0, live, t10, t11.wrapping_mul(t13));
	}
	res = t4;
	return res;
}

/// `wv_row_hash`.
pub(super) unsafe fn i41225dcc7d5b3bd1(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: R<2>, x8: R<2>, x9: R<2>) -> R<2> {
	let mut x11: u32 = 0;
	let mut x10 = Z2;
	let mut x12 = Z4;
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(2654435769u32);
	x10 = t0 ^ x9;
	x11 = 0u32;
	let mut t1 = live;
	loop {
		let t2: R<2>;
		let t3 = bits(&t1);
		if t3.count_ones() <= 2 {
			let t4 = words2(x8);
			let mut t5 = [0u32; 8];
			let mut t6 = t3;
			while t6 != 0 {
				let j = t6.trailing_zeros() as usize;
				t6 &= t6 - 1;
				let t7 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), x1, t4[j]);
				t5[j] = t7;
			}
			t2 = regs2(t5);
		} else {
			let t8 = splat64(x1 as usize as u64);
			t2 = icbe997ebadc373c4(l, lid0, t1, t8, x8);
		}
		let t9 = splat(x11);
		let t10 = clt_r(t9, t2);
		t1 = t1 & t10;
		if !any(&t1) { break; }
		x12 = id558be5000e29873(l, lid0, t1, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x11);
		let t11: R<2> = lo(x12);
		let t12 = x10 ^ t11;
		let t13 = splat(2246822519u32);
		let t14 = t12 * t13;
		x10 = bsl_r(t1, t14, x10);
		let t15 = shr64(x12, 32u64 as u32);
		let t16: R<2> = lo(t15);
		let t17 = x10 ^ t16;
		let t18 = splat(3266489917u32);
		let t19 = t17 * t18;
		x10 = bsl_r(t1, t19, x10);
		let t20 = t1 & live;
		let t21 = x11;
		x11 = x11.wrapping_add(1u32);
	}
	let t22: R<2> = R(core::array::from_fn(|r| vshlq_u32(x10[r], vnegq_s32(vdupq_n_s32((15u32 & 31) as i32)))));
	res = x10 ^ t22;
	return res;
}

/// `tr_pop`.
pub(super) unsafe fn i412ecdb9784371a8(l: &Launch, lid0: u32, k: R<2>, x0: u32) -> u32 {
	let mut x1: u32 = 0;
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x1 = 0u32;
	x2 = 0u32;
	loop {
		if !(x2 < 32u32) { break; }
		x1 = x1.wrapping_add(x0.wrapping_shr(x2 as u32) & 1u32);
		let t0 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	res = x1;
	return res;
}

/// `cache_commit_commit_items_inner`.
pub(super) unsafe fn i418c164e68e65273(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i66b001245f125e5d(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i66b001245f125e5d(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `runs_arity`.
#[inline]
pub(super) unsafe fn i41f7a573c6422e95(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(344usize) as *const u32).read_unaligned();
	return res;
}

/// `merge_rowsout_items_n`.
pub(super) unsafe fn i41fc45fed15a0d11(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = idd32b09375fe1f49(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i09079509f58307b1(l, lid0, live, t2.as_ptr());
		let t6 = i506ec0c0a150216d(l, lid0, live, t0.as_ptr());
		let t7 = i506ec0c0a150216d(l, lid0, live, t0.as_ptr());
		let t8 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
		let t9: u32 = (t6.as_ptr() as *const u32).read_unaligned().wrapping_add((t7.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned()).wrapping_mul(t8);
		let t10 = i77d0fa05e70b412e(l, lid0, live, t5, t9);
		let t11 = ie887d30dd9d84611(l, lid0, live, (t0.as_ptr().wrapping_add(16usize) as *const *const u8).read_unaligned());
		let t12 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
		let t13 = i86be5c68b4e5ff9a(l, lid0, live, t12);
		t4 = i77d0fa05e70b412e(l, lid0, live, t10, t11.wrapping_mul(t13));
	}
	res = t4;
	return res;
}

/// `sk_zigzag`.
#[inline]
pub(super) unsafe fn i421b93e78ad0d1d4(l: &Launch, lid0: u32, x0: i64) -> u64 {
	let mut live = splat(u32::MAX);
	let mut res: u64 = 0;
	res = (x0.wrapping_shl(1i64 as u32) ^ x0.wrapping_shr(63i64 as u32)) as u64;
	return res;
}

/// `one_chunk`.
pub(super) unsafe fn i423a09ceaa830246(l: &Launch, lid0: u32, k: R<2>, x0: u32) -> u32 {
	let mut x1: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x1 = 0u32;
	loop {
		let t0: u32;
		if ((x0) > (1u32)) {
			t0 = x0;
		} else {
			t0 = 1u32;
		}
		if !(1u32.wrapping_shl(x1 as u32) < t0) { break; }
		let t1 = x1;
		x1 = x1.wrapping_add(1u32);
	}
	let t2: u32;
	if (((x1).wrapping_add(2u32)) > (4u32)) {
		t2 = x1.wrapping_add(2u32);
	} else {
		t2 = 4u32;
	}
	res = t2;
	return res;
}

/// `chains_scan_items_inner`.
pub(super) unsafe fn i42598bd0625d71f7(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i4842ca45fcc05a3d(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i4842ca45fcc05a3d(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `wv_match_bound`.
pub(super) unsafe fn i42649d862f188465(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: i64, x3: *const u8, x4: u32, x5: u32) -> R<2> {
	let [mut x7, mut x8, mut x9, mut x10] = [Z2; 4];
	let mut x6 = Z4;
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	x6 = i0bcd6ded079b3acf(l, lid0, x0, x1, x2, x3, x4, x5);
	x7 = lo(x6);
	let t0 = shr64(x6, 32u64 as u32);
	x8 = lo(t0);
	x9 = Z2;
	let t1 = splat(1u32);
	let t2 = ceq_r(x8, t1);
	{
		res = bsl_r(t2, t1, res);
		live = live & !t2;
	}
	if any(&live) {
		let t3 = splat(3u32);
		let t4 = ceq_r(x8, t3);
		let t5 = live & t4;
		if any(&t5) {
			let t6: R<2>;
			let t7 = bits(&t5);
			if t7.count_ones() <= 2 {
				let mut t8 = [0u32; 8];
				let mut t9 = t7;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = i3564456b4c7d24f6(l, lid0, splat(u32::MAX), x1);
					t8[j] = t10;
				}
				t6 = regs2(t8);
			} else {
				let t11 = i3564456b4c7d24f6(l, lid0, t5, x1);
				t6 = splat(t11);
			}
			res = bsl_r(t5, t6, res);
			live = live & !t5;
		}
		if any(&live) {
			let t12 = splat(2u32);
			let t13 = ceq_r(x8, t12);
			let t14 = live & t13;
			{
				let t15: R<2>;
				let t16 = bits(&t14);
				if t16.count_ones() <= 2 {
					let t17 = words2(x7);
					let mut t18 = [0u32; 8];
					let mut t19 = t16;
					while t19 != 0 {
						let j = t19.trailing_zeros() as usize;
						t19 &= t19 - 1;
						let t20 = i8c3dee87bf7742df(l, lid0, splat(u32::MAX), x1, t17[j]);
						t18[j] = vgetq_lane_u32::<0>(t20[0]);
					}
					t15 = regs2(t18);
				} else {
					let t21 = splat64(x1 as usize as u64);
					t15 = iea4eee967b6b08c6(l, lid0, t14, t21, x7);
				}
				x10 = t15;
				let mut t22 = t14;
				loop {
					let t23 = splat(4294967295u32);
					let t24 = cne_r(x10, t23);
					t22 = t22 & t24;
					if !any(&t22) { break; }
					let t25 = x9;
					x9 = x9 - t22;
					let t26 = t22 & live;
					let t27: R<2>;
					let t28 = bits(&t26);
					if t28.count_ones() <= 2 {
						let t29 = words2(x7);
						let t30 = words2(x10);
						let mut t31 = [0u32; 8];
						let mut t32 = t28;
						while t32 != 0 {
							let j = t32.trailing_zeros() as usize;
							t32 &= t32 - 1;
							let t33 = ibde5ee060acccb09(l, lid0, splat(u32::MAX), x1, t29[j], t30[j]);
							t31[j] = vgetq_lane_u32::<0>(t33[0]);
						}
						t27 = regs2(t31);
					} else {
						let t34 = splat64(x1 as usize as u64);
						t27 = i2ee9ccd76df894b7(l, lid0, t26, t34, x7, x10);
					}
					x10 = t27;
				}
			}
			res = bsl_r(live, x9, res);
			live = live & !live;
		}
	}
	res
}

/// `consolidate_passes_again_inner`.
pub(super) unsafe fn i4274c44b9f1f600d(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
			x7 = 0u32;
			't4: loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				't5: {
					x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() == 0u32 { u32::MAX } else { 0 });
					if !((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32))) {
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
						t6 = t7;
					}
					let t12 = t6 & live;
					if any(&t12) {
						let t13 = bits(&live);
						let mut t14 = t13;
						while t14 != 0 {
							let j = t14.trailing_zeros() as usize;
							t14 &= t14 - 1;
							if86a1b14a932516f(l, lid0, x8, x3, 0u32);
						}
						break 't5;
					}
					let t15: R<2>;
					let t16 = bits(&live);
					let mut t17 = [0u32; 8];
					let mut t18 = t16;
					while t18 != 0 {
						let j = t18.trailing_zeros() as usize;
						t18 &= t18 - 1;
						let t19: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t20: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t21: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t22: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t23 = ia9b765aa992d1b55(l, lid0, arg0, t19, t20, x3, t21, t22);
						t17[j] = if t23 { u32::MAX } else { 0 };
					}
					t15 = regs2(t17);
					x10 = t15;
					let mut t24 = Z2;
					let t25 = live & x10;
					let t26 = live & !x10;
					{
						let t27 = splat(1u32);
						t24 = bsl_r(t25, t27, t24);
					}
					{
						t24 = bsl_r(t26, t1, t24);
					}
					let t28 = bits(&live);
					if t28 != 0 {
					    let j = 31 - t28.leading_zeros() as usize;
					    (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t24)[j]);
					}
					let t29 = x10 & live;
					if any(&t29) {
						(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
					}
					let mut t30 = Z2;
					let t31 = live & x10;
					let t32 = live & !x10;
					if any(&t31) {
						let t33: R<2>;
						let t34 = bits(&t31);
						if t34.count_ones() <= 2 {
							let mut t35 = [0u32; 8];
							let mut t36 = t34;
							while t36 != 0 {
								let j = t36.trailing_zeros() as usize;
								t36 &= t36 - 1;
								let t37: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
								let t38: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
								let t39: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t40: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t41 = ief1e61236c7f4f8c(l, lid0, splat(u32::MAX), arg0, t37, t38, x3, t39, t40);
								t35[j] = t41;
							}
							t33 = regs2(t35);
						} else {
							let t42: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t43: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t44: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t45: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t46 = ief1e61236c7f4f8c(l, lid0, t31, arg0, t42, t43, x3, t44, t45);
							t33 = splat(t46);
						}
						t30 = bsl_r(t31, t33, t30);
					}
					{
						t30 = bsl_r(t32, t1, t30);
					}
					let t47 = bits(&live);
					let t48 = words2(t30);
					let mut t49 = t47;
					while t49 != 0 {
						let j = t49.trailing_zeros() as usize;
						t49 &= t49 - 1;
						if86a1b14a932516f(l, lid0, x8, x3, t48[j]);
					}
				}
				let t50 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			let t51 = bits(&live);
			let mut t52 = t51;
			while t52 != 0 {
				let j = t52.trailing_zeros() as usize;
				t52 &= t52 - 1;
				i8a5db54fa690bdfb(l, lid0, arg5, x3);
			}
		}
	}
}

/// `wv_xown`.
pub(super) unsafe fn i42d258598f05ffcf(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<2> {
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 120);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 120);
	let t5 = id903ea0259d66032(l, lid0, live, t4, x1);
	x2 = i1a46d011370c78c3(l, lid0, live, t2, t5);
	let t6 = splat(4294967295u32);
	let t7 = ceq_r(x2, t6);
	let t8 = live & !t7;
	let mut t9: R<2> = t7;
	if any(&t8) {
		let t10 = ix_on(t8, t0);
		let t11 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t10, 120);
		let t12: R<2>;
		let t13 = bits(&t8);
		if t13.count_ones() <= 2 {
			let t14 = words4(t11);
			let t15 = words2(x1);
			let mut t16 = [0u32; 8];
			let mut t17 = t13;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), ((t14[8 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j]);
				t16[j] = t18;
			}
			t12 = regs2(t16);
		} else {
			t12 = i781c451ddbdf025e(l, lid0, t8, t11, x1);
		}
		let t19 = splat(2u32);
		let t20 = ceq_r(t12, t19);
		t9 = bsl_r(t8, t20, t9);
	}
	let t21 = live & !t9;
	let mut t22: R<2> = t9;
	if any(&t21) {
		let t23 = ix_on(t21, t0);
		let t24 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t23, 120);
		let t25: R<2>;
		let t26 = bits(&t21);
		if t26.count_ones() <= 2 {
			let t27 = words4(t24);
			let t28 = words2(x2);
			let mut t29 = [0u32; 8];
			let mut t30 = t26;
			while t30 != 0 {
				let j = t30.trailing_zeros() as usize;
				t30 &= t30 - 1;
				let t31: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
				let t32 = i32782b651db07a7e(l, lid0, splat(u32::MAX), ((t27[8 + j] as u64) << 32 | t27[j] as u64) as usize as *const u8, t31, t28[j]);
				t29[j] = t32;
			}
			t25 = regs2(t29);
		} else {
			t25 = i9dc78484e9b0ed48(l, lid0, t21, t24, x0b.wrapping_add(40u64 as usize), x0i, x2);
		}
		let t33 = cne_r(t25, t6);
		t22 = bsl_r(t21, t33, t22);
	}
	res = t22;
	return res;
}

/// `ft_at`.
#[inline]
pub(super) unsafe fn i42df9b8a8d868343(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = if736152a29a6eb13(l, lid0, live, x0);
	res = 384u32.wrapping_add(4u32.wrapping_mul(t0.wrapping_mul(x1).wrapping_add(x2)));
	return res;
}

/// `merge_pscan_items_inner`.
pub(super) unsafe fn i42f397fb796f1a13(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ib63be0e191b3096d(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ib63be0e191b3096d(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `plan_order_patterns_items_n`.
#[inline]
pub(super) unsafe fn i42f8329500eb5c0d(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `merge_sort_items_n`.
pub(super) unsafe fn i433cfc3027aea9ec(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = idd32b09375fe1f49(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x9 = ib0eeb4d2eb0ebbbe(l, lid0, live, t0.as_ptr(), t2.as_ptr(), x5);
	let t3 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = i328d74c65302bc47(l, lid0, live, (t0.as_ptr().wrapping_add(24usize) as *const *const u8).read_unaligned(), t3, (x2.wrapping_add(16usize) as *const u32).read_unaligned(), x8.wrapping_add(432usize));
	res = x9;
	return res;
}

/// `rr_string`.
pub(super) unsafe fn i435ff72453c4d9d9(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: *const u8) -> R<2> {
	let mut x4_16: bool = false;
	let mut x4_17: u8 = 0;
	let mut x4_18: u16 = 0;
	let mut x4_20: u32 = 0;
	let [mut x3_8, mut x4_8, mut x3_12, mut x4_12] = [Z2; 4];
	let [mut x3_0, mut x4_0] = [Z4; 2];
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	let t0 = idf55733aee3d587a(l, lid0, splat(u32::MAX), x0, x1);
	let t1 = iota(0u32);
	x3_0 = ld_u64((t0.as_ptr() as *const u8) as *const u8, t1, 24);
	let t2 = addrs_w(x3_0, splat(u32::MAX));
	x3_8 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(8) as *const u8, t1, 24);
	x3_12 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(12) as *const u8, t1, 24);
	let t3 = ie30197174507ac87(l, lid0, splat(u32::MAX), x0, x1);
	let t4 = splat(46u32);
	let t5 = cne_r(t3, t4);
	let t6 = x3_12 - x3_8;
	let t7 = splat(2u32);
	let t8 = clt_r(t6, t7);
	let t9 = t5 | t8;
	let t10: R<2> = lo(x3_8);
	let t11 = x3_0 + cat_w(t10, Z2);
	let t12 = lda_u8(t11, splat(u32::MAX));
	let t13 = splat(34i32 as u32);
	let t14 = cne_r(t12, t13);
	let t15 = t9 | t14;
	let t16 = splat(1u32);
	let t17 = x3_12 - t16;
	let t18: R<2> = lo(t17);
	let t19 = x3_0 + cat_w(t18, Z2);
	let t20 = lda_u8(t19, splat(u32::MAX));
	let t21 = cne_r(t20, t13);
	let t22 = t15 | t21;
	{
		let t23 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t22, t23, res);
		live = live & !t22;
	}
	if any(&live) {
		x4_0 = splat64((0usize as *const u8) as usize as u64);
		let t24 = addrs_w(x4_0, live);
		let t25 = Z2;
		x4_8 = t25;
		x4_12 = t25;
		x4_16 = false;
		x4_17 = 0u8;
		x4_18 = 0u16;
		x4_20 = 0u32;
		x4_0 = x3_0;
		let t26 = addrs_w(x4_0, live);
		x4_8 = x3_8 + t16;
		x4_12 = x3_12 - t16;
		x4_16 = 1i32 != 0;
		let t27 = words4(x4_0);
		let t28 = bits(&live);
		if t28 != 0 { let j = 31 - t28.leading_zeros() as usize; (x2 as *mut *const u8).write_unaligned(((t27[8 + j] as u64) << 32 | t27[j] as u64) as usize as *const u8); }
		let t29 = bits(&live);
		if t29 != 0 {
		    let j = 31 - t29.leading_zeros() as usize;
		    (x2.wrapping_add(8) as *mut u32).write_unaligned(words2(x4_8)[j]);
		}
		let t30 = bits(&live);
		if t30 != 0 {
		    let j = 31 - t30.leading_zeros() as usize;
		    (x2.wrapping_add(12) as *mut u32).write_unaligned(words2(x4_12)[j]);
		}
		if any(&live) { (x2.wrapping_add(16) as *mut bool).write_unaligned(x4_16); }
		if any(&live) { (x2.wrapping_add(17) as *mut u8).write_unaligned(x4_17); }
		if any(&live) { (x2.wrapping_add(18) as *mut u16).write_unaligned(x4_18); }
		if any(&live) { (x2.wrapping_add(20) as *mut u32).write_unaligned(x4_20); }
		let mut t31 = [[0u8; 24]; 8];
		let t32 = words4(x4_0);
		let t33 = words2(x4_8);
		let t34 = words2(x4_12);
		for j in 0..8 { (t31[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t32[8 + j] as u64) << 32 | t32[j] as u64) as usize as *const u8); (t31[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t33[j]); (t31[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t34[j]); (t31[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x4_16); (t31[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x4_17); (t31[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x4_18); (t31[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x4_20); }
		let t35: R<2>;
		let t36 = bits(&live);
		if t36.count_ones() <= 2 {
			let mut t37 = [0u32; 8];
			let mut t38 = t36;
			while t38 != 0 {
				let j = t38.trailing_zeros() as usize;
				t38 &= t38 - 1;
				let t39: *const u8 = ((t31.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
				let t40 = i3e3c10c3adce7187(l, lid0, splat(u32::MAX), t39);
				t37[j] = vgetq_lane_u32::<0>(t40[0]);
			}
			t35 = regs2(t37);
		} else {
			t35 = i51fcfb813d3d8df5(l, lid0, live, t31.as_ptr() as *const u8, 0u32);
		}
		res = bsl_r(live, t35, res);
		live = live & !live;
	}
	res
}

/// `ix_of`.
pub(super) unsafe fn i4367f4c19bc20b8b(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: *const u8) -> [[u8; 312]; 8] {
	let mut x2 = [[0u8; 312]; 8];
	let mut live = k;
	let mut res: [[u8; 312]; 8] = [[0u8; 312]; 8];
	if !any(&live) { return res; }
	let t0 = if71359aadf1d9fd1(l, lid0, live, x0b, x0i);
	let t1 = words2(live);
	for j in 0..8 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(216)), ((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(312)) as *mut u8, 216); } }
	let t2 = ib9507f17ac7b4be4(l, lid0, live, x1);
	let t3 = splat(t2);
	let t4 = iota(0u32);
	let t5 = words2(t4);
	stj_u32(live, t3, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(216u64 as usize) as *mut u8).add(t5[j] as usize * 312));
	let t6 = ia03c8e1ff5d46667(l, lid0, live, x0b, x0i, x1);
	let t7 = words2(live);
	for j in 0..8 { if t7[j] != 0 { core::ptr::copy(((t6.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x2.as_mut_ptr() as *const u8).wrapping_add(232u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(312)) as *mut u8, 80); } }
	let t8 = ia2646bef3643259a(l, lid0, live, (x2.as_mut_ptr() as *const u8).wrapping_add(232u64 as usize), 0u32);
	let t9 = words2(t4);
	stj_u32(live, t8, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(220u64 as usize) as *mut u8).add(t9[j] as usize * 312));
	let t10 = ix_on(live, t4);
	let t11 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add(216u64 as usize) as *const u8, t10, 312);
	let t12 = splat(8u32);
	let t13 = t11 + t12;
	let t14 = ix_on(live, t13);
	let t15 = ld_u32(x1 as *const u8, t14, 1);
	let t16 = words2(t4);
	stj_u32(live, t15, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(224u64 as usize) as *mut u8).add(t16[j] as usize * 312));
	let t17 = splat(1u32);
	let t18 = words2(t4);
	stj_u32(live, t17, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(228u64 as usize) as *mut u8).add(t18[j] as usize * 312));
	let mut t19 = live;
	loop {
		let t20 = ix_on(t19, t4);
		let t21 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add(228u64 as usize) as *const u8, t20, 312);
		let t22 = ix_on(t19, t4);
		let t23 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add(220u64 as usize) as *const u8, t22, 312);
		let t24 = clt_r(t21, t23);
		t19 = t19 & t24;
		if !any(&t19) { break; }
		let t25 = ix_on(t19, t4);
		let t26 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add(228u64 as usize) as *const u8, t25, 312);
		let t27 = splat(2u32);
		let t28 = t26 * t27;
		let t29 = words2(t4);
		stj_u32(t19, t28, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(228u64 as usize) as *mut u8).add(t29[j] as usize * 312));
	}
	for j in 0..8 { { res[j] = (((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(312)) as *const [u8; 312]).read_unaligned(); } }
	return res;
}

/// `wave_head_claim_items_n`.
#[inline]
pub(super) unsafe fn i437ec60fb4d00375(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = ib088d4c63183690b(l, lid0, live, t0);
	return res;
}

/// `shape_ix_col`.
#[inline]
pub(super) unsafe fn i439450e6d7138323(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((64u32.wrapping_add(x1.wrapping_mul(16u32)).wrapping_add(8u32).wrapping_add(x2) as u64) as usize) as *const u8).read_unaligned() as u32;
	return res;
}

/// `sk_sat_add`.
pub(super) unsafe fn i439aef31cc1a78b9(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = x0 + x1;
	let t1 = lt64(t0, x0);
	let mut t2 = Z4;
	let t3 = live & t1;
	let t4 = live & !t1;
	{
		let t5 = splat64(18446744073709551615u64);
		t2 = bsl_w(t3, t5, t2);
	}
	{
		let t6 = x0 + x1;
		t2 = bsl_w(t4, t6, t2);
	}
	res = t2;
	return res;
}

/// `wv_map_holds`.
pub(super) unsafe fn i43a292a2dbda4031(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: *const u8, x3: R<2>, x4: R<2>, x5b: *const u8, x5i: u32, x6: R<2>) -> R<2> {
    let a0: *const u8 = (x2.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let mut x11: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x7, mut x8, mut x9, mut x10] = [Z2; 4];
	let mut x12 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(268435455u32);
	let t1 = x4 & t0;
	let t2 = splat(1u32);
	x7 = t1 - t2;
	let t3 = splat(2147483648u32);
	let t4 = x4 & t3;
	let t5 = Z2;
	let t6 = cne_r(t4, t5);
	let t7 = live & t6;
	if any(&t7) {
		let t8 = splat(8u32);
		let t9 = t8 * x7;
		let t10 = t9 + t5;
		let t11 = splat(4u32);
		let t12 = t11 * t10;
		let t13 = splat(480u32);
		let t14 = t13 + t12;
		let t15 = ix_on(t7, t14);
		x8 = ld_u32(a0 as *const u8, t15, 1);
		let t16: R<2>;
		let t17 = bits(&t7);
		if t17.count_ones() <= 2 {
			let t18 = words4(x1);
			let t19 = words2(x8);
			let mut t20 = [0u32; 8];
			let mut t21 = t17;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j], 2u32);
				t20[j] = t22;
			}
			t16 = regs2(t20);
		} else {
			t16 = iac98e9ce7091c25a(l, lid0, t7, x1, x8, 2u32);
		}
		x9 = t16;
		let t23 = t8 * x7;
		let t24 = t23 + t2;
		let t25 = t11 * t24;
		let t26 = t13 + t25;
		let t27 = ix_on(t7, t26);
		x10 = ld_u32(a0 as *const u8, t27, 1);
		x11 = 0u32;
		let mut t28 = t7;
		loop {
			let t29 = splat(x11);
			let t30 = clt_r(t29, x6);
			t28 = t28 & t30;
			if !any(&t28) { break; }
			let t31 = splat(x11);
			let t32 = i95cd6686e9ce86b8(l, lid0, t28, x0, x1, x8, x9, x10, t31);
			let t33 = iota(x5i);
			let t34 = ix_on(t28, t33);
			let t35 = ld_u64(x5b.wrapping_add((x11 as u64).wrapping_mul(8u64) as usize) as *const u8, t34, 128);
			let t36 = ne64(t32, t35);
			let t37 = t28 & t36;
			{
				let t38 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t37, t38, res);
				live = live & !t37;
			}
			let t39 = t28 & live;
			let t40 = x11;
			x11 = x11.wrapping_add(1u32);
			t28 = t28 & live;
		}
		let t41 = t7 & live;
		if any(&t41) {
			let t42 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t41, t42, res);
			live = live & !t41;
		}
	}
	if any(&live) {
		let t43: R<4>;
		let t44 = bits(&live);
		if t44.count_ones() <= 2 {
			let t45 = words4(x0);
			let t46 = words2(x3);
			let mut t47 = [0u32; 16];
			let mut t48 = t44;
			while t48 != 0 {
				let j = t48.trailing_zeros() as usize;
				t48 &= t48 - 1;
				let t49 = iec06a9e3618a3b3a(l, lid0, splat(u32::MAX), ((t45[8 + j] as u64) << 32 | t45[j] as u64) as usize as *const u8, x2, t46[j]);
				let t50: u64 = t49 as usize as u64;
				t47[j] = t50 as u32;
				t47[8 + j] = (t50 >> 32) as u32;
			}
			t43 = regs4(t47);
		} else {
			t43 = iff24b5ab0e9fa887(l, lid0, live, x0, x2, x3);
		}
		x12 = t43;
		let t51 = addrs_w(x12, live);
		x13 = 0u32;
		let mut t52 = live;
		loop {
			let t53 = splat(x13);
			let t54 = clt_r(t53, x6);
			t52 = t52 & t54;
			if !any(&t52) { break; }
			let t55: R<4>;
			let t56 = bits(&t52);
			if t56.count_ones() <= 2 {
				let t57 = words4(x12);
				let t58 = words2(x7);
				let mut t59 = [0u32; 16];
				let mut t60 = t56;
				while t60 != 0 {
					let j = t60.trailing_zeros() as usize;
					t60 &= t60 - 1;
					let t61 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t57[8 + j] as u64) << 32 | t57[j] as u64) as usize as *const u8, t58[j], x13);
					let t62: u64 = t61 as u64;
					t59[j] = t62 as u32;
					t59[8 + j] = (t62 >> 32) as u32;
				}
				t55 = regs4(t59);
			} else {
				let t63 = splat(x13);
				t55 = i1c5ec8f209decd30(l, lid0, t52, x12, x7, t63);
			}
			let t64 = iota(x5i);
			let t65 = ix_on(t52, t64);
			let t66 = ld_u64(x5b.wrapping_add((x13 as u64).wrapping_mul(8u64) as usize) as *const u8, t65, 128);
			let t67 = ne64(t55, t66);
			let t68 = t52 & t67;
			{
				let t69 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t68, t69, res);
				live = live & !t68;
			}
			let t70 = t52 & live;
			let t71 = x13;
			x13 = x13.wrapping_add(1u32);
			t52 = t52 & live;
		}
		if any(&live) {
			let t72 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t72, res);
			live = live & !live;
		}
	}
	res
}

/// `sk_rho`.
pub(super) unsafe fn i43d0fbee369d1fce(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut x2 = Z2;
	let mut x1 = Z4;
	let mut live = k;
	let mut res = Z2;
	let t0 = shl64(x0, 8u64 as u32);
	x1 = t0 | splat64(128u64);
	x2 = Z2;
	let mut t1 = live;
	loop {
		let t2 = bits(&t1);
		if t2.count_ones() <= 2 {
			let mut t3 = t2;
			while t3 != 0 {
				let j = t3.trailing_zeros() as usize;
				t3 &= t3 - 1;
				let t4 = words4(x1);
				let mut x1_j: u64 = (t4[8 + j] as u64) << 32 | t4[j] as u64;
				let t5 = words2(x2);
				let mut x2_j: u32 = t5[j];
				loop {
					if !((x1_j & 9223372036854775808u64) == 0u64) { break; }
					x1_j = x1_j.wrapping_shl(1u64 as u32);
					let t6 = x2_j;
					x2_j = x2_j.wrapping_add(1u32);
				}
				let mut t7 = words4(x1);
				t7[j] = x1_j as u32;
				t7[8 + j] = (x1_j as u64 >> 32) as u32;
				x1 = regs4(t7);
				let mut t8 = words2(x2);
				t8[j] = x2_j as u32;
				x2 = regs2(t8);
			}
			break;
		}
		let t9 = x1 & splat64(9223372036854775808u64);
		let t10 = eq64(t9, splat64(0u64));
		t1 = t1 & t10;
		if !any(&t1) { break; }
		x1 = shl64(x1, 1u64 as u32);
		let t11 = x2;
		x2 = x2 - t1;
	}
	let t12 = splat(1u32);
	res = x2 + t12;
	return res;
}

/// `po_added`.
pub(super) unsafe fn i43ec83f4a3e2ab28(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u64, x2: u64) -> u64 {
    let a0: u64 = (x0 as *const u64).read_unaligned();
    let a1: u64 = (x0.wrapping_add(16usize) as *const u64).read_unaligned();
    let a2: u64 = (x0.wrapping_add(32usize) as *const u64).read_unaligned();
	let mut live = k;
	let mut res: u64 = 0;
	if !any(&live) { return res; }
	let t0 = ie97479e23b5acb05(l, lid0, live, a0, 65536u64);
	let t1 = i3945503ec1602e5e(l, lid0, live, t0, a1);
	let t2 = ie070f1a2064cd147(l, lid0, live, x2, t1);
	let t3 = i3945503ec1602e5e(l, lid0, live, x1, t2);
	let t4 = ie97479e23b5acb05(l, lid0, live, a2, 65536u64);
	res = i3945503ec1602e5e(l, lid0, live, t3, t4);
	return res;
}

/// `state_layers`.
pub(super) unsafe fn i442181224e1dc581(l: &Launch, lid0: u32, arg0: *const u8, x1: u32, x2: *const u8) -> u32 {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	x3 = 0u32;
	x4 = x1;
	loop {
		let mut t0: bool = x4 != 4294967295u32;
		if t0 {
			t0 = x3 < 65u32;
		}
		if !t0 { break; }
		let t1 = x3;
		x3 = x3.wrapping_add(1u32);
		let t2 = i73e42819266dde6d(l, lid0, splat(u32::MAX), arg0, x4);
		if true { core::ptr::copy(t2.as_ptr(), x2.wrapping_add((t1 as u64).wrapping_mul(80u64) as usize) as *mut u8, 80); }
		x4 = (x2.wrapping_add((x3.wrapping_sub(1u32) as u64).wrapping_mul(80u64) as usize).wrapping_add(52usize) as *const u32).read_unaligned();
	}
	res = x3;
	return res;
}

/// `enc_form`.
pub(super) unsafe fn i442736a7501b38d7(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<4>, x2: R<4>) -> R<4> {
	let mut x3: i64 = 0;
	let mut live = k;
	let mut res = Z4;
	x3 = 1i64.wrapping_shl(18i64 as u32).wrapping_sub(1i64);
	let t0 = Z2;
	let t1 = ceq_r(x0, t0);
	let t2 = t1 & live;
	if any(&t2) {
		res = x1;
		return res;
	}
	let t3 = splat(1u32);
	let t4 = ceq_r(x0, t3);
	let t5 = t4 & live;
	if any(&t5) {
		res = sar64(x1, 18i64 as u32);
		return res;
	}
	let t6 = splat(2u32);
	let t7 = ceq_r(x0, t6);
	let t8 = t7 & live;
	if any(&t8) {
		res = x1 & splat64(x3 as u64);
		return res;
	}
	let t9 = splat(3u32);
	let t10 = ceq_r(x0, t9);
	let t11 = t10 & live;
	if any(&t11) {
		res = x1 - x2;
		return res;
	}
	let t12 = splat(4u32);
	let t13 = ceq_r(x0, t12);
	let t14 = t13 & live;
	if any(&t14) {
		let t15 = sar64(x1, 18i64 as u32);
		let t16 = sar64(x2, 18i64 as u32);
		res = t15 - t16;
		return res;
	}
	let t17 = x1 & splat64(x3 as u64);
	let t18 = x2 & splat64(x3 as u64);
	res = t17 - t18;
	return res;
}

/// `anti_rows_anti_items_inner`.
pub(super) unsafe fn i4427d85e1eaca71e(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i6174a72d52e355fc(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i6174a72d52e355fc(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `ch_insert_patterns`.
pub(super) unsafe fn i446ca9c9dddddd3c(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: bool = false;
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
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x27: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add(484usize) as *const u32).read_unaligned();
	x3 = (x0.wrapping_add(480usize) as *const u32).read_unaligned();
	x4 = (x0.wrapping_add(488usize) as *const u32).read_unaligned();
	x5 = 0u32;
	x6 = 0u32;
	't0: loop {
		if !(x6 < x1) { break; }
		't1: {
			x7 = 2528u32.wrapping_add(16u32.wrapping_mul(x6));
			x8 = (x0.wrapping_add((x7 as u64) as usize) as *const u32).read_unaligned();
			x9 = (x0.wrapping_add((x7.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
			if (((x0.wrapping_add((((x7).wrapping_add(12u32)) as u64) as usize) as *const u32).read_unaligned()) != (0u32)) {
				break 't1;
			}
			x10 = i58b991bcb9a2d80c(l, lid0, live, x0, x1, x4, x6);
			x11 = 0u32;
			't2: loop {
				if !(x11 < x9) { break; }
				't3: {
					x12 = (x0.wrapping_add((x4.wrapping_add(4u32.wrapping_mul(x8.wrapping_add(x11))) as u64) as usize) as *const u32).read_unaligned();
					x13 = (x0.wrapping_add((x12.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
					x14 = x12.wrapping_add(48u32);
					let mut t4: bool = x10;
					if t4 {
						let t5 = i991df96d0f74333b(l, lid0, live, x0, x12);
						t4 = t5 == 3u32;
					}
					if t4 {
						break 't3;
					}
					i9d3cf762b0b59a8f(l, lid0, live, x0, x12);
					x15 = 0u32;
					't6: loop {
						if !(x15 < x13) { break; }
						x16 = (x0.wrapping_add((x14 as u64) as usize) as *const u32).read_unaligned();
						x17 = (x0.wrapping_add((x14.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
						x18 = (x0.wrapping_add((x14.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
						x19 = (x0.wrapping_add((x14.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned();
						x20 = (x0.wrapping_add((x14.wrapping_add(28u32) as u64) as usize) as *const u32).read_unaligned();
						let mut t7: bool = x16 == 2u32;
						if t7 {
							t7 = (x19 & 33423360u32) != 0u32;
						}
						if t7 {
							x21 = (x0.wrapping_add((x14.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
							x22 = ib9586f6cc7133904(l, lid0, live, x0, x14);
							x23 = 0u32;
							't8: loop {
								if !(x23 < 8u32) { break; }
								if (((((x19).wrapping_shr(((17u32).wrapping_add(x23)) as u32)) & (1u32))) != (0u32)) {
									let t9 = ic0f7c4606b1d1be4(l, lid0, live, x0, x22, x21, 1u32);
									x24 = (x0.wrapping_add((x22.wrapping_add(28u32) as u64) as usize) as *const u32).read_unaligned() & (!t9);
									let mut t10: bool = x24 != 0u32;
									if t10 {
										let t11: u32 = (x0.wrapping_add((x22.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned() | x24.wrapping_shl(16u32 as u32);
										t10 = ia5b9de273040220f(l, lid0, live, x0, x2, x3, (x0.wrapping_add((x22.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned(), t11);
									}
									if t10 {
										let t12 = x5;
										x5 = x5.wrapping_add(1u32);
									}
								}
								if (((x19).wrapping_shr((((17u32).wrapping_add(x23)).wrapping_add(1u32)) as u32)) == (0u32)) {
									break 't8;
								}
								x22 = ib9586f6cc7133904(l, lid0, live, x0, x22);
								let t13 = x23;
								x23 = x23.wrapping_add(1u32);
							}
						}
						let mut t14: bool = x16 != 5u32;
						if t14 {
							t14 = x16 != 7u32;
						}
						let mut t15: bool = t14;
						if t15 {
							t15 = x16 != 9u32;
						}
						let mut t16: bool = t15;
						if t16 {
							t16 = (x19 & 255u32) == 255u32;
						}
						let mut t17: bool = t16;
						if t17 {
							t17 = x20 != 0u32;
						}
						let mut t18: bool = t17;
						if t18 {
							t18 = ia5b9de273040220f(l, lid0, live, x0, x2, x3, x17, x18 | x20.wrapping_shl(16u32 as u32));
						}
						if t18 {
							let t19 = x5;
							x5 = x5.wrapping_add(1u32);
						}
						x25 = 0u32;
						x26 = 0u32;
						loop {
							if !(x26 < x18) { break; }
							x27 = (x0.wrapping_add((x14.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(x26)))) as u64) as usize) as *const u32).read_unaligned();
							let mut t20: bool = x27 == 1u32;
							if !t20 {
								t20 = x27 == 4u32;
							}
							let mut t21: bool = t20;
							if !t21 {
								t21 = x27 == 5u32;
							}
							if t21 {
								x25 = x25 | 1u32.wrapping_shl(x26 as u32);
							}
							let t22 = x26;
							x26 = x26.wrapping_add(1u32);
						}
						let mut t23: bool = x16 == 1u32;
						if t23 {
							t23 = (x19.wrapping_shr(16u32 as u32) & 1u32) != 0u32;
						}
						let mut t24: bool = t23;
						if t24 {
							t24 = (x19 & 255u32) == 255u32;
						}
						let mut t25: bool = t24;
						if t25 {
							t25 = x25 != 0u32;
						}
						let mut t26: bool = t25;
						if t26 {
							t26 = ia5b9de273040220f(l, lid0, live, x0, x2, x3, x17, x18 | x25.wrapping_shl(16u32 as u32));
						}
						if t26 {
							let t27 = x5;
							x5 = x5.wrapping_add(1u32);
						}
						x14 = x14.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(x18))));
						let t28 = x15;
						x15 = x15.wrapping_add(1u32);
					}
				}
				let t29 = x11;
				x11 = x11.wrapping_add(1u32);
			}
		}
		let t30 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = x5;
	return res;
}

