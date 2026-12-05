//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `probe_bound`.
pub(super) unsafe fn iba87f5cd3b20f51b(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let mut x3: u32 = 0;
	let mut x17: u32 = 0;
	let mut x21: u32 = 0;
	let mut x24: u32 = 0;
	let mut x28: u32 = 0;
	let mut x30: u32 = 0;
	let [mut x1, mut x2, mut x4, mut x5, mut x7, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x18, mut x20, mut x25, mut x27, mut x23_0, mut x23_4] = [Z2; 19];
	let [mut x6, mut x8, mut x19, mut x22, mut x26, mut x29] = [Z4; 6];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = Z2;
	x1 = t0;
	let t1 = iota(x0i);
	let t2 = ix_on(live, t1);
	x2 = ld_u32(x0b.wrapping_add(140u64 as usize) as *const u8, t2, 200);
	let mut t3 = live;
	loop {
		let t4 = splat(4294967295u32);
		let t5 = cne_r(x2, t4);
		t3 = t3 & t5;
		if !any(&t3) { break; }
		let mut t6 = Z2;
		let t7 = ix_on(t3, t1);
		let t8 = ld_u64(x0b as *const u8, t7, 200);
		let t9 = ic82fd22c545d7b01(l, lid0, t3, t8, x2);
		x4 = x2;
		let t10 = iota(0u32);
		let t11 = ix_on(t3, t10);
		let t12 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t11, 80);
		let t13 = ix_on(t3, t10);
		let t14 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t13, 80);
		x5 = t12 - t14;
		let t15 = ix_on(t3, t10);
		let t16 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t15, 80);
		x2 = bsl_r(t3, t16, x2);
		let t17 = words2(t3);
		for j in 0..8 { if t17[j] != 0 { core::ptr::copy(((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), (x0b.wrapping_add(16u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 80); } }
		let t18 = ceq_r(x5, t0);
		let t19 = t3 & t18;
		if any(&t19) {
			t6 = t6 | t19;
		}
		let t20: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t3[r], live[r]), t6[r])));
		if any(&t20) {
			let t21 = ix_on(t20, t10);
			let t22 = ld_u8((t9.as_ptr() as *const u8).wrapping_add(64u64 as usize) as *const u8, t21, 80);
			let t23 = tst_r(t22, t22);
			let t24 = t20 & t23;
			if any(&t24) {
				let t25 = ix_on(t24, t1);
				let t26 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t25, 200);
				let t27 = cne_r(t26, t0);
				let mut t28 = Z4;
				let t29 = t24 & t27;
				let t30 = t24 & !t27;
				if any(&t29) {
					let t31 = ix_on(t29, t10);
					let t32 = ld_u64((t9.as_ptr() as *const u8) as *const u8, t31, 80);
					let t33: R<2>;
					let t34 = bits(&t29);
					if t34.count_ones() <= 2 {
						let mut t35 = [0u32; 8];
						let mut t36 = t34;
						while t36 != 0 {
							let j = t36.trailing_zeros() as usize;
							t36 &= t36 - 1;
							let t37 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
							t35[j] = t37;
						}
						t33 = regs2(t35);
					} else {
						let t38: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(200))));
						let t39: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(200))));
						let t40 = cat_w(lo(t38), lo(t39));
						let t41 = splat64(x0b as usize as u64) + t40;
						let t42 = cat_w(lo(t41), hi(t41));
						t33 = icf0024cbfeca44f8(l, lid0, t29, t42, t0);
					}
					let t43 = splat(8u32);
					let t44 = t43 * t33;
					let t45 = splat(648u32);
					let t46 = t45 + t44;
					let t47: R<2> = lo(t46);
					let t48 = t32 + cat_w(t47, Z2);
					let t49 = lda_u64(t48, t29);
					t28 = bsl_w(t29, t49, t28);
				}
				{
					let t50 = splat64(0u64);
					t28 = bsl_w(t30, t50, t28);
				}
				x6 = t28;
				let t51 = eq64(x6, splat64(0u64));
				let t52 = t24 & t51;
				if any(&t52) {
					let t53 = x1 + x5;
					x1 = bsl_r(t52, t53, x1);
					t6 = t6 | t52;
				}
				let t54: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t24[r], live[r]), t6[r])));
				if any(&t54) {
					let t55 = ix_on(t54, t10);
					let t56 = ld_u64((t9.as_ptr() as *const u8) as *const u8, t55, 80);
					let t57 = t56 + splat64(632u64);
					x7 = lda_u32(t57, t54);
					let t58: R<4>;
					let t59 = bits(&t54);
					if t59.count_ones() <= 2 {
						let t60 = words4(x6);
						let t61 = words2(x7);
						let mut t62 = [0u32; 16];
						let mut t63 = t59;
						while t63 != 0 {
							let j = t63.trailing_zeros() as usize;
							t63 &= t63 - 1;
							let t64 = ie86df168e04c778f(l, lid0, splat(u32::MAX), (t60[8 + j] as u64) << 32 | t60[j] as u64, t61[j]);
							let t65: u64 = t64;
							t62[j] = t65 as u32;
							t62[8 + j] = (t65 >> 32) as u32;
						}
						t58 = regs4(t62);
					} else {
						t58 = ib9319917d47ffa77(l, lid0, t54, x6, x7);
					}
					x8 = t58;
					let t66 = ix_on(t54, t10);
					let t67 = ld_u64((t9.as_ptr() as *const u8) as *const u8, t66, 80);
					let t68: R<4>;
					let t69 = bits(&t54);
					if t69.count_ones() <= 2 {
						let mut t70 = [0u32; 16];
						let mut t71 = t69;
						while t71 != 0 {
							let j = t71.trailing_zeros() as usize;
							t71 &= t71 - 1;
							let t72 = ic0ae91276da04f33(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
							let t73: u64 = t72 as u64;
							t70[j] = t73 as u32;
							t70[8 + j] = (t73 >> 32) as u32;
						}
						t68 = regs4(t70);
					} else {
						let t74: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(200))));
						let t75: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(200))));
						let t76 = cat_w(lo(t74), lo(t75));
						let t77 = splat64(x0b as usize as u64) + t76;
						let t78 = cat_w(lo(t77), hi(t77));
						t68 = i67f0783701390ef3(l, lid0, t54, t78, 0u32);
					}
					let t79: R<2>;
					let t80 = bits(&t54);
					if t80.count_ones() <= 2 {
						let t81 = words4(t68);
						let t82 = words2(x7);
						let mut t83 = [0u32; 8];
						let mut t84 = t80;
						while t84 != 0 {
							let j = t84.trailing_zeros() as usize;
							t84 &= t84 - 1;
							let t85 = i0564154e4e0dd4d3(l, lid0, splat(u32::MAX), ((t81[8 + j] as u64) << 32 | t81[j] as u64) as i64, t82[j]);
							t83[j] = t85;
						}
						t79 = regs2(t83);
					} else {
						t79 = i6d69a71eb8b38c81(l, lid0, t54, t68, x7);
					}
					let t86 = splat(4u32);
					let t87 = t86 * t79;
					let t88: R<2> = lo(t87);
					let t89 = x6 + cat_w(t88, Z2);
					let t90 = t67 + t89;
					x9 = lda_u32(t90, t54);
					let mut t91 = t54;
					loop {
						let t92 = cne_r(x9, t0);
						t91 = t91 & t92;
						if !any(&t91) { break; }
						let t93 = ix_on(t91, t10);
						let t94 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t93, 80);
						let t95 = t94 + x9;
						let t96 = splat(1u32);
						let t97 = t95 - t96;
						let t98 = ix_on(t91, t1);
						let t99 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t98, 200);
						let t100: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(200))));
						let t101: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(200))));
						let t102 = cat_w(lo(t100), lo(t101));
						let t103 = splat64(x0b as usize as u64) + t102;
						let t104 = cat_w(lo(t103), hi(t103));
						let t105 = ic7cfba02c40bfdae(l, lid0, t91, t104, t9.as_ptr() as *const u8, 0u32, t97, t99);
						let t106 = splat(0i32 as u32);
						let t107 = ceq_r(t105, t106);
						let t108 = t91 & t107;
						let mut t109: R<2> = t107;
						if any(&t108) {
							let t110 = ix_on(t108, t10);
							let t111 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t110, 80);
							let t112 = t111 + x9;
							let t113 = t112 - t96;
							let t114: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(200))));
							let t115: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(200))));
							let t116 = cat_w(lo(t114), lo(t115));
							let t117 = splat64(x0b as usize as u64) + t116;
							let t118 = cat_w(lo(t117), hi(t117));
							let t119 = ib8865a29cc6e953e(l, lid0, t108, t118, t9.as_ptr() as *const u8, 0u32, t113);
							let t120 = !t119;
							t109 = bsl_r(t108, t120, t109);
						}
						let t121 = t91 & t109;
						{
							let t122 = x1;
							x1 = x1 - t121;
						}
						let t123 = t91 & live;
						if any(&t123) {
							let t124 = ix_on(t123, t10);
							let t125 = ld_u64((t9.as_ptr() as *const u8) as *const u8, t124, 80);
							let t126 = x9 - t96;
							let t127 = t86 * t126;
							let t128: R<2> = lo(t127);
							let t129 = x8 + cat_w(t128, Z2);
							let t130 = t125 + t129;
							let t131 = lda_u32(t130, t123);
							x9 = bsl_r(t123, t131, x9);
						}
					}
					t6 = t6 | t54;
				}
			}
			let t132: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t20[r], live[r]), t6[r])));
			if any(&t132) {
				let t133 = ix_on(t132, t1);
				let t134 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t133, 200);
				let t135 = cne_r(t134, t0);
				let t136 = t132 & t135;
				let mut t137: R<2> = t135;
				if any(&t136) {
					let t138: R<2>;
					let t139 = bits(&t136);
					if t139.count_ones() <= 2 {
						let t140 = words2(x4);
						let mut t141 = [0u32; 8];
						let mut t142 = t139;
						while t142 != 0 {
							let j = t142.trailing_zeros() as usize;
							t142 &= t142 - 1;
							let t143 = ica391756c013cc73(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t140[j]);
							t141[j] = if t143 { u32::MAX } else { 0 };
						}
						t138 = regs2(t141);
					} else {
						t138 = ia78294e5de7c4f9e(l, lid0, t136, x0b, x0i, x4);
					}
					let t144 = !t138;
					t137 = bsl_r(t136, t144, t137);
				}
				let t145 = t132 & t137;
				if any(&t145) {
					t6 = t6 | t145;
				}
				let t146: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t132[r], live[r]), t6[r])));
				if any(&t146) {
					let t147 = i9b5bde469a155604(l, lid0, t146, x0b, x0i, t9.as_ptr() as *const u8, 0u32);
					let t148 = t146 & t147;
					if any(&t148) {
						let t149 = ix_on(t148, t1);
						let t150 = ld_u32(x0b.wrapping_add(164u64 as usize) as *const u8, t149, 200);
						let t151 = ix_on(t148, t1);
						let t152 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t151, 200);
						let t153 = t150 - t152;
						let t154 = x1 + t153;
						x1 = bsl_r(t148, t154, x1);
						t6 = t6 | t148;
					}
					let t155: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t146[r], live[r]), t6[r])));
					if any(&t155) {
						let t156 = ix_on(t155, t1);
						let t157 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t156, 200);
						let t158 = ceq_r(t157, t0);
						let t159 = t155 & t158;
						if any(&t159) {
							let t160 = x1 + x5;
							x1 = bsl_r(t159, t160, x1);
							t6 = t6 | t159;
						}
						let t161: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t155[r], live[r]), t6[r])));
						if any(&t161) {
							x10 = t0;
							let mut t162 = t161;
							loop {
								let t163 = ix_on(t162, t1);
								let t164 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t163, 200);
								let t165 = clt_r(x10, t164);
								let t166 = t162 & t165;
								let mut t167: R<2> = t165;
								if any(&t166) {
									let t168 = ix_on(t166, t10);
									let t169 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(56u64 as usize) as *const u8, t168, 80);
									let t170 = clt_r(x10, t169);
									t167 = bsl_r(t166, t170, t167);
								}
								let t171 = t162 & t167;
								let mut t172: R<2> = t167;
								if any(&t171) {
									let t173 = ix_on(t171, t10);
									let t174 = ld_u64((t9.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t173, 80);
									let t175: R<2> = lo(x10);
									let t176 = t174 + cat_w(t175, Z2);
									let t177 = lda_u8(t176, t171);
									let t178: R<2>;
									let t179 = bits(&t171);
									if t179.count_ones() <= 2 {
										let t180 = words2(x10);
										let mut t181 = [0u32; 8];
										let mut t182 = t179;
										while t182 != 0 {
											let j = t182.trailing_zeros() as usize;
											t182 &= t182 - 1;
											let t183 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t180[j]);
											t181[j] = t183;
										}
										t178 = regs2(t181);
									} else {
										let t184: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(200))));
										let t185: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(200))));
										let t186 = cat_w(lo(t184), lo(t185));
										let t187 = splat64(x0b as usize as u64) + t186;
										let t188 = cat_w(lo(t187), hi(t187));
										t178 = icf0024cbfeca44f8(l, lid0, t171, t188, x10);
									}
									let t189 = ceq_r(t177, t178);
									t172 = bsl_r(t171, t189, t172);
								}
								t162 = t162 & t172;
								if !any(&t162) { break; }
								let t190 = x10;
								x10 = x10 - t162;
							}
							let t191 = ix_on(t161, t1);
							let t192 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t191, 200);
							let t193 = ceq_r(x10, t192);
							let t194 = t161 & t193;
							if any(&t194) {
								let t195 = ix_on(t194, t10);
								x11 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t195, 80);
								let t196 = ix_on(t194, t10);
								x12 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t196, 80);
								let mut t197 = t194;
								loop {
									let t198 = clt_r(x11, x12);
									t197 = t197 & t198;
									if !any(&t197) { break; }
									let t199 = x11 + x12;
									x13 = R(core::array::from_fn(|r| vshlq_u32(t199[r], vdupq_n_s32(-1))));
									let t200: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(200))));
									let t201: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(200))));
									let t202 = cat_w(lo(t200), lo(t201));
									let t203 = splat64(x0b as usize as u64) + t202;
									let t204 = cat_w(lo(t203), hi(t203));
									let t205 = ic7cfba02c40bfdae(l, lid0, t197, t204, t9.as_ptr() as *const u8, 0u32, x13, x10);
									let t206 = splat(0i32 as u32);
									let t207: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(t205[r]), vreinterpretq_s32_u32(t206[r]))));
									let t208 = t197 & t207;
									{
										let t209 = splat(1u32);
										let t210 = x13 + t209;
										x11 = bsl_r(t208, t210, x11);
									}
									let t211 = t197 & !t207;
									{
										x12 = bsl_r(t211, x13, x12);
									}
								}
								x14 = x11;
								let t212 = ix_on(t194, t10);
								x12 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t212, 80);
								let mut t213 = t194;
								loop {
									let t214 = clt_r(x11, x12);
									t213 = t213 & t214;
									if !any(&t213) { break; }
									let t215 = x11 + x12;
									x15 = R(core::array::from_fn(|r| vshlq_u32(t215[r], vdupq_n_s32(-1))));
									let t216: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(200))));
									let t217: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(200))));
									let t218 = cat_w(lo(t216), lo(t217));
									let t219 = splat64(x0b as usize as u64) + t218;
									let t220 = cat_w(lo(t219), hi(t219));
									let t221 = ic7cfba02c40bfdae(l, lid0, t213, t220, t9.as_ptr() as *const u8, 0u32, x15, x10);
									let t222 = splat(0i32 as u32);
									let t223: R<2> = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(t221[r]), vreinterpretq_s32_u32(t222[r]))));
									let t224 = t213 & t223;
									{
										let t225 = splat(1u32);
										let t226 = x15 + t225;
										x11 = bsl_r(t224, t226, x11);
									}
									let t227 = t213 & !t223;
									{
										x12 = bsl_r(t227, x15, x12);
									}
								}
								let t228 = x11 - x14;
								let t229 = x1 + t228;
								x1 = bsl_r(t194, t229, x1);
								t6 = t6 | t194;
							}
							let t230: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t161[r], live[r]), t6[r])));
							if any(&t230) {
								x16 = t4;
								x17 = 0u32;
								let t231: R<2>;
								let t232 = bits(&t230);
								if t232.count_ones() <= 2 {
									let mut t233 = [0u32; 8];
									let mut t234 = t232;
									while t234 != 0 {
										let j = t234.trailing_zeros() as usize;
										t234 &= t234 - 1;
										let t235: *const u8 = ((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
										let t236 = i8eb4362199b4fe16(l, lid0, splat(u32::MAX), t235);
										t233[j] = t236;
									}
									t231 = regs2(t233);
								} else {
									t231 = if0d8b5b59f0be40f(l, lid0, t230, t9.as_ptr() as *const u8, 0u32);
								}
								x18 = t231;
								let mut t237 = t230;
								loop {
									let t238 = splat(x17);
									let t239 = clt_r(t238, x18);
									let t240 = ceq_r(x16, t4);
									let t241 = t239 & t240;
									t237 = t237 & t241;
									if !any(&t237) { break; }
									let mut t242 = Z2;
									let t243: R<4>;
									let t244 = bits(&t237);
									if t244.count_ones() <= 2 {
										let mut t245 = [0u32; 16];
										let mut t246 = t244;
										while t246 != 0 {
											let j = t246.trailing_zeros() as usize;
											t246 &= t246 - 1;
											let t247: *const u8 = ((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
											let t248 = ic74a0ba20f882411(l, lid0, splat(u32::MAX), t247, x17);
											let t249: u64 = t248 as usize as u64;
											t245[j] = t249 as u32;
											t245[8 + j] = (t249 >> 32) as u32;
										}
										t243 = regs4(t245);
									} else {
										t243 = ia40b53429d39a233(l, lid0, t237, t9.as_ptr() as *const u8, 0u32, x17);
									}
									x19 = t243;
									let t250 = addrs_w(x19, t237);
									let t251 = x19 + splat64(4u64);
									let t252: [usize; 8] = core::array::from_fn(|j| t250[j].wrapping_add(4u64 as u64 as usize));
									let t253 = ldj_u32(|j| (t252[j] as *const u8) as *const u8);
									let t254 = splat(2u32);
									let t255 = ceq_r(t253, t254);
									let t256 = t237 & t255;
									let mut t257: R<2> = t255;
									if any(&t256) {
										let t258 = x19 + splat64(0u64);
										let t259: [usize; 8] = core::array::from_fn(|j| t250[j].wrapping_add(0u64 as u64 as usize));
										let t260 = ldj_u32(|j| (t259[j] as *const u8) as *const u8);
										let t261 = ix_on(t256, t1);
										let t262 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t261, 200);
										let t263 = cge_r(t260, t262);
										t257 = bsl_r(t256, t263, t257);
									}
									x20 = t257;
									x21 = 0u32;
									let mut t264 = t237;
									loop {
										let t265 = ix_on(t264, t1);
										let t266 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t265, 200);
										let t267 = splat(x21);
										let t268 = clt_r(t267, t266);
										let t269 = t268 & x20;
										t264 = t264 & t269;
										if !any(&t264) { break; }
										let t270: R<2>;
										let t271 = bits(&t264);
										if t271.count_ones() <= 2 {
											let t272 = words4(x19);
											let mut t273 = [0u32; 8];
											let mut t274 = t271;
											while t274 != 0 {
												let j = t274.trailing_zeros() as usize;
												t274 &= t274 - 1;
												let t275 = i5420a553dc7525b2(l, lid0, splat(u32::MAX), ((t272[8 + j] as u64) << 32 | t272[j] as u64) as usize as *const u8, x21);
												t273[j] = t275;
											}
											t270 = regs2(t273);
										} else {
											let t276 = splat(x21);
											t270 = ifb0d6a70d95b3f3a(l, lid0, t264, x19, t276);
										}
										let t277: R<2>;
										let t278 = bits(&t264);
										if t278.count_ones() <= 2 {
											let mut t279 = [0u32; 8];
											let mut t280 = t278;
											while t280 != 0 {
												let j = t280.trailing_zeros() as usize;
												t280 &= t280 - 1;
												let t281 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), x21);
												t279[j] = t281;
											}
											t277 = regs2(t279);
										} else {
											let t282: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(200))));
											let t283: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(200))));
											let t284 = cat_w(lo(t282), lo(t283));
											let t285 = splat64(x0b as usize as u64) + t284;
											let t286 = cat_w(lo(t285), hi(t285));
											let t287 = splat(x21);
											t277 = icf0024cbfeca44f8(l, lid0, t264, t286, t287);
										}
										let t288 = ceq_r(t270, t277);
										x20 = bsl_r(t264, t288, x20);
										let t289 = t264 & live;
										let t290 = x21;
										x21 = x21.wrapping_add(1u32);
									}
									let t291 = !x20;
									let t292 = t237 & t291;
									if any(&t292) {
										t242 = t242 | t292;
									}
									let t293: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t237[r], live[r]), t242[r])));
									if any(&t293) {
										let t294: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(200))));
										let t295: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(200))));
										let t296 = cat_w(lo(t294), lo(t295));
										let t297 = splat64(x0b as usize as u64) + t296;
										let t298 = cat_w(lo(t297), hi(t297));
										i2c1eae1c0b8c0baf(l, lid0, t293, t298, x19);
										let t299 = ix_on(t293, t1);
										let t300 = ld_u32(x0b.wrapping_add(164u64 as usize) as *const u8, t299, 200);
										let t301 = ix_on(t293, t1);
										let t302 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t301, 200);
										let t303 = t300 - t302;
										x16 = bsl_r(t293, t303, x16);
									}
									let t304 = t237 & live;
									let t305 = x17;
									x17 = x17.wrapping_add(1u32);
								}
								let t306 = ceq_r(x16, t4);
								let t307 = t230 & t306;
								let mut t308: R<2> = t306;
								if any(&t307) {
									let t309 = ix_on(t307, t1);
									let t310 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t309, 200);
									let t311 = splat(1u32);
									let t312 = ceq_r(t310, t311);
									t308 = bsl_r(t307, t312, t308);
								}
								let t313 = t230 & t308;
								let mut t314: R<2> = t308;
								if any(&t313) {
									let t315 = ix_on(t313, t10);
									let t316 = ld_u64((t9.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t315, 80);
									let t317 = ne64(t316, splat64(0u64));
									t314 = bsl_r(t313, t317, t314);
								}
								let t318 = t230 & t314;
								let mut t319: R<2> = t314;
								if any(&t318) {
									let t320 = ix_on(t318, t10);
									let t321 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t320, 80);
									let t322 = splat(2u32);
									let t323 = cne_r(t321, t322);
									t319 = bsl_r(t318, t323, t319);
								}
								let t324 = t230 & t319;
								if any(&t324) {
									let t325 = ix_on(t324, t10);
									let t326 = ld_u64((t9.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t325, 80);
									let t327: R<2>;
									let t328 = bits(&t324);
									if t328.count_ones() <= 2 {
										let mut t329 = [0u32; 8];
										let mut t330 = t328;
										while t330 != 0 {
											let j = t330.trailing_zeros() as usize;
											t330 &= t330 - 1;
											let t331 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
											t329[j] = t331;
										}
										t327 = regs2(t329);
									} else {
										let t332: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(200))));
										let t333: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(200))));
										let t334 = cat_w(lo(t332), lo(t333));
										let t335 = splat64(x0b as usize as u64) + t334;
										let t336 = cat_w(lo(t335), hi(t335));
										t327 = icf0024cbfeca44f8(l, lid0, t324, t336, t0);
									}
									let t337: R<4>;
									let t338 = bits(&t324);
									if t338.count_ones() <= 2 {
										let t339 = words4(t326);
										let t340 = words2(t327);
										let mut t341 = [0u32; 16];
										let mut t342 = t338;
										while t342 != 0 {
											let j = t342.trailing_zeros() as usize;
											t342 &= t342 - 1;
											let t343 = i628b15295eef7236(l, lid0, splat(u32::MAX), ((t339[8 + j] as u64) << 32 | t339[j] as u64) as usize as *const u8, t340[j]);
											let t344: u64 = t343 as usize as u64;
											t341[j] = t344 as u32;
											t341[8 + j] = (t344 >> 32) as u32;
										}
										t337 = regs4(t341);
									} else {
										t337 = i36d67f34075042e9(l, lid0, t324, t326, t327);
									}
									x22 = t337;
									let t345 = addrs_w(x22, t324);
									let t346 = ne64(x22, splat64(0u64));
									let t347 = t324 & t346;
									if any(&t347) {
										let t348: R<4>;
										let t349 = bits(&t347);
										if t349.count_ones() <= 2 {
											let mut t350 = [0u32; 16];
											let mut t351 = t349;
											while t351 != 0 {
												let j = t351.trailing_zeros() as usize;
												t351 &= t351 - 1;
												let t352 = ic0ae91276da04f33(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
												let t353: u64 = t352 as u64;
												t350[j] = t353 as u32;
												t350[8 + j] = (t353 >> 32) as u32;
											}
											t348 = regs4(t350);
										} else {
											let t354: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(200))));
											let t355: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(200))));
											let t356 = cat_w(lo(t354), lo(t355));
											let t357 = splat64(x0b as usize as u64) + t356;
											let t358 = cat_w(lo(t357), hi(t357));
											t348 = i67f0783701390ef3(l, lid0, t347, t358, 0u32);
										}
										let t359 = i581794477f5ef7a3(l, lid0, t347, x22, t348);
										let t360 = ix_on(t347, t10);
										let t361 = ld_u32((t359.as_ptr() as *const u8) as *const u8, t360, 8);
										x23_0 = bsl_r(t347, t361, x23_0);
										let t362 = ix_on(t347, t10);
										let t363 = ld_u32((t359.as_ptr() as *const u8).wrapping_add(4) as *const u8, t362, 8);
										x23_4 = bsl_r(t347, t363, x23_4);
										let t364 = x23_4 - x23_0;
										x16 = bsl_r(t347, t364, x16);
									}
								}
								x24 = 0u32;
								let t365: R<2>;
								let t366 = bits(&t230);
								if t366.count_ones() <= 2 {
									let mut t367 = [0u32; 8];
									let mut t368 = t366;
									while t368 != 0 {
										let j = t368.trailing_zeros() as usize;
										t368 &= t368 - 1;
										let t369: *const u8 = ((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
										let t370 = i8eb4362199b4fe16(l, lid0, splat(u32::MAX), t369);
										t367[j] = t370;
									}
									t365 = regs2(t367);
								} else {
									t365 = if0d8b5b59f0be40f(l, lid0, t230, t9.as_ptr() as *const u8, 0u32);
								}
								x25 = t365;
								let mut t371 = t230;
								loop {
									let t372 = splat(x24);
									let t373 = clt_r(t372, x25);
									let t374 = ceq_r(x16, t4);
									let t375 = t373 & t374;
									t371 = t371 & t375;
									if !any(&t371) { break; }
									let mut t376 = Z2;
									let t377: R<4>;
									let t378 = bits(&t371);
									if t378.count_ones() <= 2 {
										let mut t379 = [0u32; 16];
										let mut t380 = t378;
										while t380 != 0 {
											let j = t380.trailing_zeros() as usize;
											t380 &= t380 - 1;
											let t381: *const u8 = ((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
											let t382 = ic74a0ba20f882411(l, lid0, splat(u32::MAX), t381, x24);
											let t383: u64 = t382 as usize as u64;
											t379[j] = t383 as u32;
											t379[8 + j] = (t383 >> 32) as u32;
										}
										t377 = regs4(t379);
									} else {
										t377 = ia40b53429d39a233(l, lid0, t371, t9.as_ptr() as *const u8, 0u32, x24);
									}
									x26 = t377;
									let t384 = addrs_w(x26, t371);
									let t385 = x26 + splat64(4u64);
									let t386: [usize; 8] = core::array::from_fn(|j| t384[j].wrapping_add(4u64 as u64 as usize));
									let t387 = ldj_u32(|j| (t386[j] as *const u8) as *const u8);
									let t388 = ceq_r(t387, t0);
									let t389 = t371 & t388;
									let mut t390: R<2> = t388;
									if any(&t389) {
										let t391 = x26 + splat64(0u64);
										let t392: [usize; 8] = core::array::from_fn(|j| t384[j].wrapping_add(0u64 as u64 as usize));
										let t393 = ldj_u32(|j| (t392[j] as *const u8) as *const u8);
										let t394 = ix_on(t389, t1);
										let t395 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t394, 200);
										let t396 = ceq_r(t393, t395);
										t390 = bsl_r(t389, t396, t390);
									}
									x27 = t390;
									x28 = 0u32;
									let mut t397 = t371;
									loop {
										let t398 = ix_on(t397, t1);
										let t399 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t398, 200);
										let t400 = splat(x28);
										let t401 = clt_r(t400, t399);
										let t402 = t401 & x27;
										t397 = t397 & t402;
										if !any(&t397) { break; }
										let t403: R<2>;
										let t404 = bits(&t397);
										if t404.count_ones() <= 2 {
											let t405 = words4(x26);
											let mut t406 = [0u32; 8];
											let mut t407 = t404;
											while t407 != 0 {
												let j = t407.trailing_zeros() as usize;
												t407 &= t407 - 1;
												let t408 = i5420a553dc7525b2(l, lid0, splat(u32::MAX), ((t405[8 + j] as u64) << 32 | t405[j] as u64) as usize as *const u8, x28);
												t406[j] = t408;
											}
											t403 = regs2(t406);
										} else {
											let t409 = splat(x28);
											t403 = ifb0d6a70d95b3f3a(l, lid0, t397, x26, t409);
										}
										let t410: R<2>;
										let t411 = bits(&t397);
										if t411.count_ones() <= 2 {
											let mut t412 = [0u32; 8];
											let mut t413 = t411;
											while t413 != 0 {
												let j = t413.trailing_zeros() as usize;
												t413 &= t413 - 1;
												let t414 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), x28);
												t412[j] = t414;
											}
											t410 = regs2(t412);
										} else {
											let t415: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(200))));
											let t416: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(200))));
											let t417 = cat_w(lo(t415), lo(t416));
											let t418 = splat64(x0b as usize as u64) + t417;
											let t419 = cat_w(lo(t418), hi(t418));
											let t420 = splat(x28);
											t410 = icf0024cbfeca44f8(l, lid0, t397, t419, t420);
										}
										let t421 = ceq_r(t403, t410);
										x27 = bsl_r(t397, t421, x27);
										let t422 = t397 & live;
										let t423 = x28;
										x28 = x28.wrapping_add(1u32);
									}
									let t424 = !x27;
									let t425 = t371 & t424;
									if any(&t425) {
										t376 = t376 | t425;
									}
									let t426: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t371[r], live[r]), t376[r])));
									if any(&t426) {
										x29 = splat64(2611923443488327891u64);
										x30 = 0u32;
										let mut t427 = t426;
										loop {
											let t428 = ix_on(t427, t1);
											let t429 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t428, 200);
											let t430 = splat(x30);
											let t431 = clt_r(t430, t429);
											t427 = t427 & t431;
											if !any(&t427) { break; }
											let t432 = ix_on(t427, t10);
											let t433 = ld_u64((t9.as_ptr() as *const u8) as *const u8, t432, 80);
											let t434: R<4>;
											let t435 = bits(&t427);
											if t435.count_ones() <= 2 {
												let mut t436 = [0u32; 16];
												let mut t437 = t435;
												while t437 != 0 {
													let j = t437.trailing_zeros() as usize;
													t437 &= t437 - 1;
													let t438 = ic0ae91276da04f33(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), x30);
													let t439: u64 = t438 as u64;
													t436[j] = t439 as u32;
													t436[8 + j] = (t439 >> 32) as u32;
												}
												t434 = regs4(t436);
											} else {
												let t440: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(200))));
												let t441: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(200))));
												let t442 = cat_w(lo(t440), lo(t441));
												let t443 = splat64(x0b as usize as u64) + t442;
												let t444 = cat_w(lo(t443), hi(t443));
												t434 = i67f0783701390ef3(l, lid0, t427, t444, x30);
											}
											let t445: R<4>;
											let t446 = bits(&t427);
											if t446.count_ones() <= 2 {
												let t447 = words4(t433);
												let t448 = words4(x29);
												let t449 = words4(t434);
												let mut t450 = [0u32; 16];
												let mut t451 = t446;
												while t451 != 0 {
													let j = t451.trailing_zeros() as usize;
													t451 &= t451 - 1;
													let t452 = i643aab572f1ef094(l, lid0, splat(u32::MAX), ((t447[8 + j] as u64) << 32 | t447[j] as u64) as usize as *const u8, 0u32, (t448[8 + j] as u64) << 32 | t448[j] as u64, (t449[8 + j] as u64) << 32 | t449[j] as u64);
													let t453: u64 = t452;
													t450[j] = t453 as u32;
													t450[8 + j] = (t453 >> 32) as u32;
												}
												t445 = regs4(t450);
											} else {
												t445 = icc0936314fd6ce59(l, lid0, t427, t433, 0u32, x29, t434);
											}
											x29 = bsl_w(t427, t445, x29);
											let t454 = t427 & live;
											let t455 = x30;
											x30 = x30.wrapping_add(1u32);
										}
										let t456 = ix_on(t426, t10);
										let t457 = ld_u64((t9.as_ptr() as *const u8) as *const u8, t456, 80);
										let t458: R<4>;
										let t459 = bits(&t426);
										if t459.count_ones() <= 2 {
											let t460 = words4(t457);
											let t461 = words4(x29);
											let mut t462 = [0u32; 16];
											let mut t463 = t459;
											while t463 != 0 {
												let j = t463.trailing_zeros() as usize;
												t463 &= t463 - 1;
												let t464 = i3e811829acc2f529(l, lid0, splat(u32::MAX), ((t460[8 + j] as u64) << 32 | t460[j] as u64) as usize as *const u8, 0u32, x24, (t461[8 + j] as u64) << 32 | t461[j] as u64);
												let t465: u64 = t464;
												t462[j] = t465 as u32;
												t462[8 + j] = (t465 >> 32) as u32;
											}
											t458 = regs4(t462);
										} else {
											t458 = i121ee0d20bc50bf1(l, lid0, t426, t457, 0u32, x24, x29);
										}
										let t466: R<2> = lo(t458);
										x16 = bsl_r(t426, t466, x16);
									}
									let t467 = t371 & live;
									let t468 = x24;
									x24 = x24.wrapping_add(1u32);
								}
								let t469 = ceq_r(x16, t4);
								let mut t470 = Z2;
								let t471 = t230 & t469;
								let t472 = t230 & !t469;
								{
									t470 = bsl_r(t471, x5, t470);
								}
								{
									t470 = bsl_r(t472, x16, t470);
								}
								let t473 = x1 + t470;
								x1 = bsl_r(t230, t473, x1);
							}
						}
					}
				}
			}
		}
		let t474 = t3 & live;
	}
	res = x1;
	return res;
}

/// `merge_encplan_inner`.
pub(super) unsafe fn ibaa4ef5f2bef82bd(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = idd32b09375fe1f49(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = i8011cc25480912c7(l, lid0, live, t12, (t11.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t15 = i5530df9743aa1ba0(l, lid0, live, t13.as_ptr());
		let t16 = i7f6576c8cc8f6078(l, lid0, live, t14, t11.as_ptr(), t15);
		let t17 = i58ebfb7a7ad898be(l, lid0, live, t11.as_ptr(), t13.as_ptr(), x13, t16.as_ptr());
		i203bd4499500b46a(l, lid0, live, t17.as_ptr(), x13, arg5);
	}
}

/// `k0_relation`.
pub(super) unsafe fn ibab39278e060a853(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 34], x1: R<2>, x2: &mut R<4>, x3: &mut R<2>) -> R<2> {
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = id7b7b92daa0cd349(l, lid0, live, &mut (*x0), x1, 7u32);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x4, t0);
	let t2 = live & t1;
	if any(&t2) {
		let mut t3 = t2;
		loop {
			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t3, x1, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
			let t4 = splat(3u32);
			res = bsl_r(t3, t4, res);
			live = live & !t3;
			t3 = t3 & live;
			if any(&t3) {
				let t5 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				t3 = t3 & t5;
			}
			if !any(&t3) { break; }
		}
	}
	if any(&live) {
		let t6 = i36c35a82d8785338(l, lid0, live, &mut (*x0), x4);
		(*(core::ptr::addr_of_mut!(*x2) as *mut [R<4>; 1]))[0] = bsl_w(live, t6, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<4>; 1]))[0]);
		res = bsl_r(live, t0, res);
		live = live & !live;
	}
	res
}

/// `runs_len`.
pub(super) unsafe fn ibac6f3f262721009(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let [mut x1, mut x2] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(336u64);
	x1 = lda_u32(t0, live);
	let t1 = x0 + splat64(332u64);
	x2 = lda_u32(t1, live);
	let t2 = clt_r(x1, x2);
	let mut t3 = Z2;
	let t4 = live & t2;
	let t5 = live & !t2;
	{
		t3 = bsl_r(t4, x1, t3);
	}
	{
		t3 = bsl_r(t5, x2, t3);
	}
	res = t3;
	return res;
}

/// `merge_encsum_items_n`.
pub(super) unsafe fn ibac807e69163c8c2(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_96: u32 = 0;
	let mut x9_100: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = idd32b09375fe1f49(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
	let t5 = i7f6576c8cc8f6078(l, lid0, live, t3, t0.as_ptr(), t4);
	x9_96 = (t5.as_ptr().wrapping_add(96) as *const u32).read_unaligned();
	x9_100 = (t5.as_ptr().wrapping_add(100) as *const u32).read_unaligned();
	let t6 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t7: u32;
	if t6 {
		t7 = 0u32;
	} else {
		t7 = x9_100.wrapping_mul(x9_96).wrapping_mul(6u32);
	}
	res = t7;
	return res;
}

/// `delta_unfold`.
#[inline]
pub(super) unsafe fn ibb0a623198241905(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) {
	let mut live = k;
	if ((x0) != (((0u64) as u64 as usize as *const u8))) {
		let t0 = i10f8f4ce6b9f29da(l, lid0, live, x0.wrapping_add(2u64.wrapping_mul(4u64) as usize), x1);
	}
}

/// `ch_item_live`.
#[inline]
pub(super) unsafe fn ibb36ca2b3072e100(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let mut t0: bool = (x0.wrapping_add((2576u32.wrapping_add(16u32.wrapping_mul(x1)).wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned() == 0u32;
	if t0 {
		t0 = (x0.wrapping_add((2576u32.wrapping_add(16u32.wrapping_mul(x1)).wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() > 0u32;
	}
	res = t0;
	return res;
}

/// `wv_px_first`.
pub(super) unsafe fn ibb38890e5d72d4af(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32, x5: u32) -> R<2> {
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x7 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x6 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if x6 <= x3 { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let t2: R<2>;
		let t3 = bits(&t0);
		if t3.count_ones() <= 2 {
			let mut t4 = [0u32; 8];
			let mut t5 = t3;
			while t5 != 0 {
				let j = t5.trailing_zeros() as usize;
				t5 &= t5 - 1;
				let t6 = ifc2dc792248371e5(l, lid0, splat(u32::MAX), x0, x6);
				t4[j] = t6;
			}
			t2 = regs2(t4);
		} else {
			let t7 = ifc2dc792248371e5(l, lid0, t0, x0, x6);
			t2 = splat(t7);
		}
		let t8: R<2>;
		let t9 = bits(&t0);
		if t9.count_ones() <= 2 {
			let t10 = words2(t2);
			let mut t11 = [0u32; 8];
			let mut t12 = t9;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = i62155d9512bf46fa(l, lid0, splat(u32::MAX), x0, t10[j]);
				t11[j] = t13;
			}
			t8 = regs2(t11);
		} else {
			let t14 = splat64(x0 as usize as u64);
			t8 = i3235ebf0dfd9f4aa(l, lid0, t0, t14, t2);
		}
		let t15 = splat(24u32);
		let t16 = t8 + t15;
		let t17 = ix_on(t0, t16);
		x7 = ld_u32(x0 as *const u8, t17, 1);
		x8 = 1u32;
		let mut t18 = t0;
		loop {
			let t19 = splat(x8);
			let t20 = clt_r(t19, x7);
			let mut t21: bool = x6 < x3;
			if !t21 {
				t21 = x8 < x4;
			}
			let t22 = splat(if t21 { u32::MAX } else { 0 });
			let t23 = t20 & t22;
			t18 = t18 & t23;
			if !any(&t18) { break; }
			let t24: R<2>;
			let t25 = bits(&t18);
			if t25.count_ones() <= 2 {
				let mut t26 = [0u32; 8];
				let mut t27 = t25;
				while t27 != 0 {
					let j = t27.trailing_zeros() as usize;
					t27 &= t27 - 1;
					let t28 = iee72b981b358870e(l, lid0, splat(u32::MAX), x0, x1, x2, x6, x8);
					t26[j] = vgetq_lane_u32::<0>(t28[0]);
				}
				t24 = regs2(t26);
			} else {
				t24 = iee72b981b358870e(l, lid0, t18, x0, x1, x2, x6, x8);
			}
			let t29 = splat(x5);
			let t30 = ceq_r(t24, t29);
			let t31 = t18 & t30;
			{
				let t32 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t31, t32, res);
				live = live & !t31;
			}
			let t33 = t18 & live;
			let t34 = x8;
			x8 = x8.wrapping_add(1u32);
			t18 = t18 & live;
		}
		let t35 = t0 & live;
		let t36 = x6;
		x6 = x6.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t37 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t37, res);
		live = live & !live;
	}
	res
}

/// `runs_diff`.
pub(super) unsafe fn ibb48788fdacf9211(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = x0 + splat64(600u64);
	let t1 = lda_u64(t0, live);
	let t2 = splat(4u32);
	let t3 = t2 * x1;
	let t4: R<2> = lo(t3);
	let t5 = t1 + cat_w(t4, Z2);
	let t6 = x0 + t5;
	sta_u32(t6, live, x2);
	i7f36615dcdab47b1(l, lid0, live, x0, x1, x2);
}

/// `layer_serves`.
pub(super) unsafe fn ibb6b8d7dbcfa596c(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x11: u32 = 0;
	let [mut x3, mut x6, mut x8, mut x9, mut x10] = [Z2; 5];
	let mut x7 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = Z2;
	let t1 = ceq_r(x2, t0);
	let t2 = t1 & live;
	if any(&t2) {
		res = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	let t3 = iota(x0i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u32(x0b.wrapping_add(56u64 as usize) as *const u8, t4, 80);
	x3 = cle_r(x2, t5);
	x4 = 0u32;
	let mut t6 = live;
	loop {
		let t7 = bits(&t6);
		if t7.count_ones() <= 2 {
			let mut t8 = t7;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = words4(x1);
				let mut x1_j: u64 = (t9[8 + j] as u64) << 32 | t9[j] as u64;
				let t10 = words2(x2);
				let mut x2_j: u32 = t10[j];
				let t11 = words2(x3);
				let mut x3_j: bool = t11[j] != 0;
				let mut x4_j: u32 = x4;
				loop {
					let mut t12: bool = x4_j < x2_j;
					if t12 {
						t12 = x3_j;
					}
					if !t12 { break; }
					x3_j = ((((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(80)) as usize as u64) as u64).wrapping_add(24u64) as *const *const u8).read_unaligned().wrapping_add((x4_j as u64) as usize) as *const u8).read_unaligned() as u32) == ((x1_j.wrapping_shr((4u32.wrapping_mul(x4_j) as u64) as u32) as u32) & 15u32);
					let t13 = x4_j;
					x4_j = x4_j.wrapping_add(1u32);
				}
				let mut t14 = words2(x3);
				t14[j] = if x3_j { u32::MAX } else { 0 };
				x3 = regs2(t14);
			}
			break;
		}
		let t15 = splat(x4);
		let t16 = clt_r(t15, x2);
		let t17 = t16 & x3;
		t6 = t6 & t17;
		if !any(&t6) { break; }
		let t18 = ix_on(t6, t3);
		let t19 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t18, 80);
		let t20 = t19 + splat64(x4 as u64);
		let t21 = lda_u8(t20, t6);
		let t22 = shr64(x1, (4u32.wrapping_mul(x4) as u64) as u32);
		let t23: R<2> = lo(t22);
		let t24 = splat(15u32);
		let t25 = t23 & t24;
		let t26 = ceq_r(t21, t25);
		x3 = bsl_r(t6, t26, x3);
		let t27 = t6 & live;
		let t28 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t29 = live & x3;
	{
		let t30 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t29, t30, res);
		live = live & !t29;
	}
	if any(&live) {
		let t31 = splat(1u32);
		let t32 = ceq_r(x2, t31);
		let t33 = live & t32;
		let mut t34: R<2> = t32;
		if any(&t33) {
			let t35 = ix_on(t33, t3);
			let t36 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t35, 80);
			let t37 = ne64(t36, splat64(0u64));
			t34 = bsl_r(t33, t37, t34);
		}
		let t38 = live & t34;
		let mut t39: R<2> = t34;
		if any(&t38) {
			let t40 = ix_on(t38, t3);
			let t41 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t40, 80);
			let t42 = splat(2u32);
			let t43 = cne_r(t41, t42);
			t39 = bsl_r(t38, t43, t39);
		}
		let t44 = live & t39;
		let mut t45: R<2> = t39;
		if any(&t44) {
			let t46 = ix_on(t44, t3);
			let t47 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t46, 80);
			let t48: R<2> = lo(x1);
			let t49 = splat(15u32);
			let t50 = t48 & t49;
			let t51: R<4>;
			let t52 = bits(&t44);
			if t52.count_ones() <= 2 {
				let t53 = words4(t47);
				let t54 = words2(t50);
				let mut t55 = [0u32; 16];
				let mut t56 = t52;
				while t56 != 0 {
					let j = t56.trailing_zeros() as usize;
					t56 &= t56 - 1;
					let t57 = i628b15295eef7236(l, lid0, splat(u32::MAX), ((t53[8 + j] as u64) << 32 | t53[j] as u64) as usize as *const u8, t54[j]);
					let t58: u64 = t57 as usize as u64;
					t55[j] = t58 as u32;
					t55[8 + j] = (t58 >> 32) as u32;
				}
				t51 = regs4(t55);
			} else {
				t51 = i36d67f34075042e9(l, lid0, t44, t47, t50);
			}
			let t59 = ne64(t51, splat64(0u64));
			t45 = bsl_r(t44, t59, t45);
		}
		let t60 = live & t45;
		{
			let t61 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t60, t61, res);
			live = live & !t60;
		}
		if any(&live) {
			x5 = 0u32;
			let t62: R<2>;
			let t63 = bits(&live);
			if t63.count_ones() <= 2 {
				let mut t64 = [0u32; 8];
				let mut t65 = t63;
				while t65 != 0 {
					let j = t65.trailing_zeros() as usize;
					t65 &= t65 - 1;
					let t66 = i8eb4362199b4fe16(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(80)));
					t64[j] = t66;
				}
				t62 = regs2(t64);
			} else {
				t62 = if0d8b5b59f0be40f(l, lid0, live, x0b, x0i);
			}
			x6 = t62;
			let mut t67 = live;
			loop {
				let t68 = splat(x5);
				let t69 = clt_r(t68, x6);
				t67 = t67 & t69;
				if !any(&t67) { break; }
				let t70: R<4>;
				let t71 = bits(&t67);
				if t71.count_ones() <= 2 {
					let mut t72 = [0u32; 16];
					let mut t73 = t71;
					while t73 != 0 {
						let j = t73.trailing_zeros() as usize;
						t73 &= t73 - 1;
						let t74 = ic74a0ba20f882411(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(80)), x5);
						let t75: u64 = t74 as usize as u64;
						t72[j] = t75 as u32;
						t72[8 + j] = (t75 >> 32) as u32;
					}
					t70 = regs4(t72);
				} else {
					t70 = ia40b53429d39a233(l, lid0, t67, x0b, x0i, x5);
				}
				x7 = t70;
				let t76 = addrs_w(x7, t67);
				let t77 = x7 + splat64(0u64);
				let t78: [usize; 8] = core::array::from_fn(|j| t76[j].wrapping_add(0u64 as u64 as usize));
				x8 = ldj_u32(|j| (t78[j] as *const u8) as *const u8);
				let t79 = x7 + splat64(4u64);
				let t80: [usize; 8] = core::array::from_fn(|j| t76[j].wrapping_add(4u64 as u64 as usize));
				x9 = ldj_u32(|j| (t80[j] as *const u8) as *const u8);
				let t81 = splat(2u32);
				let t82 = ceq_r(x9, t81);
				let t83 = splat(3u32);
				let t84 = ceq_r(x9, t83);
				let t85 = t82 | t84;
				let mut t86 = Z2;
				let t87 = t67 & t85;
				let t88 = t67 & !t85;
				{
					let t89 = cge_r(x8, x2);
					let t90: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t89[r])));
					t86 = bsl_r(t87, t90, t86);
				}
				{
					let t91 = ceq_r(x9, t0);
					let t92 = ceq_r(x8, x2);
					let t93 = t91 & t92;
					let t94: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t93[r])));
					t86 = bsl_r(t88, t94, t86);
				}
				x10 = tst_r(t86, t86);
				x11 = 0u32;
				let mut t95 = t67;
				loop {
					let t96 = splat(x11);
					let t97 = clt_r(t96, x2);
					let t98 = t97 & x10;
					t95 = t95 & t98;
					if !any(&t95) { break; }
					let t99: R<2>;
					let t100 = bits(&t95);
					if t100.count_ones() <= 2 {
						let t101 = words4(x7);
						let mut t102 = [0u32; 8];
						let mut t103 = t100;
						while t103 != 0 {
							let j = t103.trailing_zeros() as usize;
							t103 &= t103 - 1;
							let t104 = i5420a553dc7525b2(l, lid0, splat(u32::MAX), ((t101[8 + j] as u64) << 32 | t101[j] as u64) as usize as *const u8, x11);
							t102[j] = t104;
						}
						t99 = regs2(t102);
					} else {
						let t105 = splat(x11);
						t99 = ifb0d6a70d95b3f3a(l, lid0, t95, x7, t105);
					}
					let t106 = shr64(x1, (4u32.wrapping_mul(x11) as u64) as u32);
					let t107: R<2> = lo(t106);
					let t108 = splat(15u32);
					let t109 = t107 & t108;
					let t110 = ceq_r(t99, t109);
					x10 = bsl_r(t95, t110, x10);
					let t111 = t95 & live;
					let t112 = x11;
					x11 = x11.wrapping_add(1u32);
				}
				let t113 = t67 & x10;
				{
					let t114 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
					res = bsl_r(t113, t114, res);
					live = live & !t113;
				}
				let t115 = t67 & live;
				let t116 = x5;
				x5 = x5.wrapping_add(1u32);
				t67 = t67 & live;
			}
			if any(&live) {
				let t117 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(live, t117, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `wv_xemit`.
pub(super) unsafe fn ibb76d9f04fa9ab38(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: i32, x4: *const u8, x5: u32, x6: u32) -> u32 {
    let a0: *const u8 = (x0.wrapping_add(24usize) as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(32usize) as *const u32).read_unaligned();
    let a2: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	if ((x4) != (((0u64) as u64 as usize as *const u8))) {
		let t0 = ia8c1ceacce0f0c69(l, lid0, live, a2, x1);
		i801f0b8e448c8dac(l, lid0, live, a0, a1, x4, x5.wrapping_add(x6), x3, t0, x2);
	}
	res = x6.wrapping_add(1u32);
	return res;
}

/// `wv_value`.
pub(super) unsafe fn ibb840c86d7797151(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: R<4>, x3: *const u8, x4: R<2>, x5: R<2>) -> R<4> {
	let [mut x6, mut x7, mut x8, mut x9] = [Z2; 4];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat(255u32);
	x6 = x5 & t0;
	let t1: R<2> = R(core::array::from_fn(|r| vshlq_u32(x5[r], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))));
	x7 = t1 & t0;
	let t2: R<2> = R(core::array::from_fn(|r| vshlq_u32(x5[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
	x8 = t2 & t0;
	let t3 = ceq_r(x7, t0);
	let t4 = live & t3;
	{
		res = bsl_w(t4, x2, res);
		live = live & !t4;
	}
	if any(&live) {
		let t5 = splat(253u32);
		let t6 = ceq_r(x7, t5);
		let t7 = live & t6;
		if any(&t7) {
			let t8 = x1 + splat64(32u64);
			let t9 = lda_u64(t8, t7);
			let t10 = splat(4u32);
			let t11 = t10 + x6;
			let t12: R<2>;
			let t13 = bits(&t7);
			if t13.count_ones() <= 2 {
				let t14 = words2(x4);
				let t15 = words2(t11);
				let mut t16 = [0u32; 8];
				let mut t17 = t13;
				while t17 != 0 {
					let j = t17.trailing_zeros() as usize;
					t17 &= t17 - 1;
					let t18 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x3, t14[j], t15[j]);
					t16[j] = t18;
				}
				t12 = regs2(t16);
			} else {
				let t19 = splat64(x3 as usize as u64);
				t12 = i3440cf059c1b5924(l, lid0, t7, t19, x4, t11);
			}
			let t20 = ix_on(t7, t12);
			let t21 = ld_u32(x3 as *const u8, t20, 1);
			let t22: R<4>;
			let t23 = bits(&t7);
			if t23.count_ones() <= 2 {
				let t24 = words4(t9);
				let t25 = words2(t21);
				let mut t26 = [0u32; 16];
				let mut t27 = t23;
				while t27 != 0 {
					let j = t27.trailing_zeros() as usize;
					t27 &= t27 - 1;
					let t28 = ida16f58f53057246(l, lid0, splat(u32::MAX), ((t24[8 + j] as u64) << 32 | t24[j] as u64) as usize as *const u8, t25[j]);
					let t29: u64 = t28 as u64;
					t26[j] = t29 as u32;
					t26[8 + j] = (t29 >> 32) as u32;
				}
				t22 = regs4(t26);
			} else {
				t22 = i57c85fee6628e56a(l, lid0, t7, t9, t21);
			}
			res = bsl_w(t7, t22, res);
			live = live & !t7;
		}
		if any(&live) {
			let t30 = splat(6u32);
			let t31 = ceq_r(x7, t30);
			let t32 = ceq_r(x6, t0);
			let t33 = t31 | t32;
			let mut t34 = Z2;
			let t35 = live & t33;
			let t36 = live & !t33;
			{
				let t37 = Z2;
				t34 = bsl_r(t35, t37, t34);
			}
			if any(&t36) {
				let t38 = splat(4u32);
				let t39 = t38 + x6;
				let t40: R<2>;
				let t41 = bits(&t36);
				if t41.count_ones() <= 2 {
					let t42 = words2(x4);
					let t43 = words2(t39);
					let mut t44 = [0u32; 8];
					let mut t45 = t41;
					while t45 != 0 {
						let j = t45.trailing_zeros() as usize;
						t45 &= t45 - 1;
						let t46 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x3, t42[j], t43[j]);
						t44[j] = t46;
					}
					t40 = regs2(t44);
				} else {
					let t47 = splat64(x3 as usize as u64);
					t40 = i3440cf059c1b5924(l, lid0, t36, t47, x4, t39);
				}
				let t48 = ix_on(t36, t40);
				let t49 = ld_u32(x3 as *const u8, t48, 1);
				t34 = bsl_r(t36, t49, t34);
			}
			x9 = t34;
			let t50: R<4>;
			let t51 = bits(&live);
			if t51.count_ones() <= 2 {
				let t52 = words4(x1);
				let t53 = words4(x2);
				let t54 = words2(x7);
				let t55 = words2(x9);
				let t56 = words2(x8);
				let mut t57 = [0u32; 16];
				let mut t58 = t51;
				while t58 != 0 {
					let j = t58.trailing_zeros() as usize;
					t58 &= t58 - 1;
					let t59 = i7ffdc8a1cb4abf97(l, lid0, splat(u32::MAX), x0, ((t52[8 + j] as u64) << 32 | t52[j] as u64) as usize as *const u8, ((t53[8 + j] as u64) << 32 | t53[j] as u64) as i64, t54[j], t55[j], t56[j]);
					t57[j] = vgetq_lane_u32::<0>(t59[0]);
					t57[8 + j] = vgetq_lane_u32::<0>(t59[2]);
				}
				t50 = regs4(t57);
			} else {
				t50 = i1b02496bc9307979(l, lid0, live, x0, x1, x2, x7, x9, x8);
			}
			res = bsl_w(live, t50, res);
			live = live & !live;
		}
	}
	res
}

/// `rl_head`.
pub(super) unsafe fn ibb919bbb73ddef64(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = Z2;
	let t1 = ceq_r(x2, t0);
	let t2 = splat(4u32);
	let t3 = ceq_r(x2, t2);
	let t4 = t1 | t3;
	let t5 = live & t4;
	if any(&t5) {
		let t6: R<2>;
		let t7 = bits(&t5);
		if t7.count_ones() <= 2 {
			let t8 = words4(x0);
			let t9 = words2(x1);
			let mut t10 = [0u32; 8];
			let mut t11 = t7;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, t9[j], 3u32);
				t10[j] = t12;
			}
			t6 = regs2(t10);
		} else {
			t6 = iac98e9ce7091c25a(l, lid0, t5, x0, x1, 3u32);
		}
		res = bsl_r(t5, t6, res);
		live = live & !t5;
	}
	if any(&live) {
		let t13 = splat(1u32);
		let t14 = ceq_r(x2, t13);
		let t15 = live & t14;
		if any(&t15) {
			let t16: R<2>;
			let t17 = bits(&t15);
			if t17.count_ones() <= 2 {
				let t18 = words4(x0);
				let t19 = words2(x1);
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
				t16 = iac98e9ce7091c25a(l, lid0, t15, x0, x1, 2u32);
			}
			res = bsl_r(t15, t16, res);
			live = live & !t15;
		}
		if any(&live) {
			let t23 = splat(0i32 as u32);
			let t24: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x3[r]), vreinterpretq_s32_u32(t23[r]))));
			let mut t25 = Z2;
			let t26 = live & t24;
			let t27 = live & !t24;
			if any(&t26) {
				let t28: R<2>;
				let t29 = bits(&t26);
				if t29.count_ones() <= 2 {
					let t30 = words4(x0);
					let t31 = words2(x1);
					let mut t32 = [0u32; 8];
					let mut t33 = t29;
					while t33 != 0 {
						let j = t33.trailing_zeros() as usize;
						t33 &= t33 - 1;
						let t34 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t30[8 + j] as u64) << 32 | t30[j] as u64) as usize as *const u8, t31[j], 3u32);
						t32[j] = t34;
					}
					t28 = regs2(t32);
				} else {
					t28 = iac98e9ce7091c25a(l, lid0, t26, x0, x1, 3u32);
				}
				t25 = bsl_r(t26, t28, t25);
			}
			if any(&t27) {
				let t35: R<2>;
				let t36 = bits(&t27);
				if t36.count_ones() <= 2 {
					let t37 = words4(x0);
					let t38 = words2(x1);
					let mut t39 = [0u32; 8];
					let mut t40 = t36;
					while t40 != 0 {
						let j = t40.trailing_zeros() as usize;
						t40 &= t40 - 1;
						let t41 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t37[8 + j] as u64) << 32 | t37[j] as u64) as usize as *const u8, t38[j], 2u32);
						t39[j] = t41;
					}
					t35 = regs2(t39);
				} else {
					t35 = iac98e9ce7091c25a(l, lid0, t27, x0, x1, 2u32);
				}
				t25 = bsl_r(t27, t35, t25);
			}
			res = bsl_r(live, t25, res);
			live = live & !live;
		}
	}
	res
}

/// `phase_kill`.
pub(super) unsafe fn ibbb9f81ebbcbfb3c(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: u32) {
	let [mut x3, mut x4, mut x5] = [Z2; 3];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 64);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t3, 64);
	let t5: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
	let t6 = t4 + t5;
	let t7: R<2> = lo(t6);
	let t8 = t2 + cat_w(t7, Z2);
	x3 = lda_u32(t8, live);
	let t9 = iota(x0i);
	let t10 = ix_on(live, t9);
	let t11 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t10, 48);
	x4 = ib77d80e9dcf26d34(l, lid0, live, x0b, x0i, t11, x3);
	let t12 = ix_on(live, t0);
	let t13 = ld_u64(x1b as *const u8, t12, 64);
	let t14 = ix_on(live, t0);
	let t15 = ld_u32(x1b.wrapping_add(40u64 as usize) as *const u8, t14, 64);
	let t16: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
	let t17 = t15 + t16;
	let t18: R<2> = lo(t17);
	let t19 = t13 + cat_w(t18, Z2);
	let t20 = lda_u32(t19, live);
	let t21 = splat(1u32);
	x5 = cne_r(t20, t21);
	let t22 = splat(4294967295u32);
	let t23 = ceq_r(x4, t22);
	let t24 = x5 & t23;
	let t25 = live & t24;
	if any(&t25) {
		i146bee5e3689b34e(l, lid0, t25, x1b, x1i, 2u32);
	}
	let t26 = !x5;
	let t27 = cne_r(x4, t22);
	let t28 = t26 & t27;
	let t29 = live & t28;
	if any(&t29) {
		i146bee5e3689b34e(l, lid0, t29, x1b, x1i, 3u32);
	}
	let t30 = !x5;
	let t31 = live & t30;
	let mut t32: R<2> = t30;
	if any(&t31) {
		let t33 = ix_on(t31, t9);
		let t34 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t33, 48);
		let t35 = ne64(t34, splat64(0u64));
		t32 = bsl_r(t31, t35, t32);
	}
	let t36 = live & t32;
	let mut t37: R<2> = t32;
	if any(&t36) {
		let t38 = ix_on(t36, t9);
		let t39 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t38, 48);
		let t40 = t39 + splat64(8u64);
		let t41 = lda_u32(t40, t36);
		let t42 = Z2;
		let t43 = cne_r(t41, t42);
		t37 = bsl_r(t36, t43, t37);
	}
	let t44 = live & t37;
	let mut t45: R<2> = t37;
	if any(&t44) {
		let t46 = ifb2e1012eac5fd6e(l, lid0, t44, x0b, x0i, x1b, x1i, x2);
		let t47 = !t46;
		t45 = bsl_r(t44, t47, t45);
	}
	let t48 = live & t45;
	if any(&t48) {
		i146bee5e3689b34e(l, lid0, t48, x1b, x1i, 4u32);
	}
	let mut t49 = Z2;
	let t50 = live & x5;
	let t51 = live & !x5;
	{
		t49 = bsl_r(t50, x4, t49);
	}
	{
		t49 = bsl_r(t51, t22, t49);
	}
	let t52 = ix_on(live, t0);
	let t53 = ld_u64(x1b as *const u8, t52, 64);
	let t54 = ix_on(live, t0);
	let t55 = ld_u32(x1b.wrapping_add(44u64 as usize) as *const u8, t54, 64);
	let t56: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
	let t57 = t55 + t56;
	let t58: R<2> = lo(t57);
	let t59 = t53 + cat_w(t58, Z2);
	sta_u32(t59, live, t49);
}

/// `sk_rank_put`.
#[inline]
pub(super) unsafe fn ibbc77d3b7a0c1334(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: i64, x2: u64) {
	let mut x3: u64 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x3 = i82d5e9f9a24ae36f(l, lid0, live, x1);
	let t0 = i9c95cad1ff42e2de(l, lid0, live, x3);
	let t1 = i57e3d928ef3cb995(l, lid0, live, x3);
	let t2 = i1e17bc04b79df553(l, lid0, live, t0, t1);
	(x0.wrapping_add(51536usize).wrapping_add((t2 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x0.wrapping_add(51536usize).wrapping_add((t2 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(x2 as u32));
}

/// `clif_bloom_mask`.
pub(super) unsafe fn ibbfc0a44cf8a69a5(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u64) -> u64 {
	let mut x3: u32 = 0;
	let mut x4: u64 = 0;
	let mut x5: u64 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u64 = 0;
	let mut x9: u64 = 0;
	let mut x10: u64 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u64 = 0;
	let mut x14: u64 = 0;
	let mut x15: u64 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: u64 = 0;
	let mut x19: u64 = 0;
	let mut x20: u64 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u64 = 0;
	let mut x24: u64 = 0;
	let mut x25: u64 = 0;
	let mut x26: u32 = 0;
	let mut x27: u32 = 0;
	let mut x28: u64 = 0;
	let mut x29: u64 = 0;
	let mut x30: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	x3 = 0u32;
	x4 = 0u64;
	x3 = x1;
	x4 = x2;
	x5 = 0u64;
	x6 = x4.wrapping_shr(0u64 as u32) as u32;
	x7 = x6 & 63u32;
	x8 = 1u64;
	x9 = x8.wrapping_shl(((x7 & 63u32) as u64) as u32);
	x10 = x5 | x9;
	x11 = x4.wrapping_shr(6u64 as u32) as u32;
	x12 = x11 & 63u32;
	x13 = 1u64;
	x14 = x13.wrapping_shl(((x12 & 63u32) as u64) as u32);
	x15 = x10 | x14;
	x16 = x4.wrapping_shr(12u64 as u32) as u32;
	x17 = x16 & 63u32;
	x18 = 1u64;
	x19 = x18.wrapping_shl(((x17 & 63u32) as u64) as u32);
	x20 = x15 | x19;
	x21 = x4.wrapping_shr(18u64 as u32) as u32;
	x22 = x21 & 63u32;
	x23 = 1u64;
	x24 = x23.wrapping_shl(((x22 & 63u32) as u64) as u32);
	x25 = x20 | x24;
	x26 = x4.wrapping_shr(24u64 as u32) as u32;
	x27 = x26 & 63u32;
	x28 = 1u64;
	x29 = x28.wrapping_shl(((x27 & 63u32) as u64) as u32);
	x30 = x25 | x29;
	res = x30;
	return res;
}

/// `phase_encwords`.
pub(super) unsafe fn ibc783f912f926350(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: *const u8, x2: u32) {
	let mut x14 = [[0u8; 32]; 8];
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x15] = [Z2; 12];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = Z2;
	x3 = t0;
	let t1 = iota(x0i);
	let t2 = ix_on(live, t1);
	let t3 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t2, 192);
	let t4 = ix_on(live, t1);
	let t5 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(60u64 as usize) as *const u8, t4, 192);
	let t6: R<2> = lo(t5);
	let t7 = t3 + cat_w(t6, Z2);
	x4 = lda_u32(t7, live);
	let mut t8 = live;
	loop {
		let t9 = bits(&t8);
		if t9.count_ones() <= 2 {
			let mut t10 = t9;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = words2(x3);
				let mut x3_j: u32 = t11[j];
				let t12 = words2(x4);
				let mut x4_j: u32 = t12[j];
				let t13 = words2(x5);
				let mut x5_j: u32 = t13[j];
				loop {
					if !(x4_j.wrapping_sub(x3_j) > 1u32) { break; }
					x5_j = x3_j.wrapping_add(x4_j).checked_div(2u32).unwrap_or(0);
					if ((((((((((x0b as *const u8).wrapping_add((((x0i).wrapping_add(j as u32)) as usize).wrapping_mul(192))) as usize as u64)) as u64)).wrapping_add(80u64) as *const *const u8).read_unaligned().wrapping_add((((((((((((((x0b as *const u8).wrapping_add((((x0i).wrapping_add(j as u32)) as usize).wrapping_mul(192))) as usize as u64)) as u64)).wrapping_add(80u64)).wrapping_add(60u64) as *const u32).read_unaligned()).wrapping_add(64u32)).wrapping_add((x5_j).wrapping_mul(32u32))).wrapping_add(8u32)) as u64) as usize) as *const u32).read_unaligned()) <= ((x2).wrapping_add(j as u32))) {
						x3_j = x5_j;
					} else {
						x4_j = x5_j;
					}
				}
				let mut t14 = words2(x3);
				t14[j] = x3_j as u32;
				x3 = regs2(t14);
				let mut t15 = words2(x4);
				t15[j] = x4_j as u32;
				x4 = regs2(t15);
				let mut t16 = words2(x5);
				t16[j] = x5_j as u32;
				x5 = regs2(t16);
			}
			break;
		}
		let t17 = x4 - x3;
		let t18 = splat(1u32);
		let t19 = cgt_r(t17, t18);
		t8 = t8 & t19;
		if !any(&t8) { break; }
		let t20 = x3 + x4;
		x5 = R(core::array::from_fn(|r| vshlq_u32(t20[r], vdupq_n_s32(-1))));
		let t21 = ix_on(t8, t1);
		let t22 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t21, 192);
		let t23 = ix_on(t8, t1);
		let t24 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(60u64 as usize) as *const u8, t23, 192);
		let t25 = splat(64u32);
		let t26 = t24 + t25;
		let t27 = splat(32u32);
		let t28 = x5 * t27;
		let t29 = t26 + t28;
		let t30 = splat(8u32);
		let t31 = t29 + t30;
		let t32: R<2> = lo(t31);
		let t33 = t22 + cat_w(t32, Z2);
		let t34 = lda_u32(t33, t8);
		let t35 = iota(x2);
		let t36 = cle_r(t34, t35);
		let t37 = t8 & t36;
		{
			x3 = bsl_r(t37, x5, x3);
		}
		let t38 = t8 & !t36;
		{
			x4 = bsl_r(t38, x5, x4);
		}
	}
	let t39 = ix_on(live, t1);
	let t40 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(60u64 as usize) as *const u8, t39, 192);
	let t41 = splat(64u32);
	let t42 = t40 + t41;
	let t43 = splat(32u32);
	let t44 = x3 * t43;
	x6 = t42 + t44;
	let t45 = ix_on(live, t1);
	let t46 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t45, 192);
	let t47: R<2> = lo(x6);
	let t48 = t46 + cat_w(t47, Z2);
	x7 = lda_u32(t48, live);
	let t49 = ix_on(live, t1);
	let t50 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t49, 192);
	let t51 = splat(12u32);
	let t52 = x6 + t51;
	let t53: R<2> = lo(t52);
	let t54 = t50 + cat_w(t53, Z2);
	x8 = lda_u32(t54, live);
	let t55 = ix_on(live, t1);
	let t56 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t55, 192);
	let t57 = splat(16u32);
	let t58 = x6 + t57;
	let t59: R<2> = lo(t58);
	let t60 = t56 + cat_w(t59, Z2);
	x9 = lda_u32(t60, live);
	let t61 = ix_on(live, t1);
	let t62 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t61, 192);
	let t63 = splat(20u32);
	let t64 = x6 + t63;
	let t65: R<2> = lo(t64);
	let t66 = t62 + cat_w(t65, Z2);
	x10 = lda_u32(t66, live);
	let t67 = ix_on(live, t1);
	let t68 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t67, 192);
	let t69 = splat(24u32);
	let t70 = x6 + t69;
	let t71: R<2> = lo(t70);
	let t72 = t68 + cat_w(t71, Z2);
	x11 = lda_u32(t72, live);
	let t73 = ix_on(live, t1);
	let t74 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t73, 192);
	let t75 = splat(28u32);
	let t76 = x6 + t75;
	let t77: R<2> = lo(t76);
	let t78 = t74 + cat_w(t77, Z2);
	x12 = lda_u32(t78, live);
	let t79 = ix_on(live, t1);
	let t80 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t79, 192);
	let t81 = splat(8u32);
	let t82 = x6 + t81;
	let t83: R<2> = lo(t82);
	let t84 = t80 + cat_w(t83, Z2);
	let t85 = lda_u32(t84, live);
	let t86 = iota(x2);
	x13 = t86 - t85;
	let t87 = splat(1u32);
	let t88 = ceq_r(x9, t87);
	let mut t89 = Z2;
	let t90 = live & t88;
	let t91 = live & !t88;
	{
		t89 = bsl_r(t90, t0, t89);
	}
	{
		t89 = bsl_r(t91, x10, t89);
	}
	let t92 = splat(2u32);
	let t93 = ceq_r(x9, t92);
	let mut t94 = Z2;
	let t95 = live & t93;
	let t96 = live & !t93;
	{
		t94 = bsl_r(t95, t0, t94);
	}
	{
		t94 = bsl_r(t96, x11, t94);
	}
	let t97 = if0f246f94cd13376(l, lid0, live, x0b.wrapping_add(80u64 as usize), x0i, t89, t94, x12);
	let t98 = words2(live);
	for j in 0..8 { if t98[j] != 0 { core::ptr::copy(((t97.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)), ((x14.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *mut u8, 32); } }
	let t99 = ceq_r(x9, t87);
	let t100 = live & t99;
	if any(&t100) {
		let t101 = i6fba4a318daf0acb(l, lid0, t100, x0b.wrapping_add(80u64 as usize), x0i, x10, x11);
		let t102 = words2(t100);
		for j in 0..8 { if t102[j] != 0 { core::ptr::copy(((t101.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)), ((x14.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *mut u8, 32); } }
	}
	let t103 = ceq_r(x8, t0);
	let mut t104 = Z2;
	let t105 = live & t103;
	let t106 = live & !t103;
	{
		let t107 = splat(48u32);
		t104 = bsl_r(t105, t107, t104);
	}
	{
		let t108 = splat(56u32);
		t104 = bsl_r(t106, t108, t104);
	}
	let t109 = x7 + t104;
	let t110 = splat64(x1 as usize as u64);
	x15 = i1c43e472eaa43ec5(l, lid0, live, t110, t109, 8u32);
	let t111 = ceq_r(x9, t92);
	let mut t112 = Z2;
	let t113 = live & t111;
	let t114 = live & !t111;
	{
		t112 = bsl_r(t113, x11, t112);
	}
	{
		t112 = bsl_r(t114, t0, t112);
	}
	let t115 = i7218781539e55c3b(l, lid0, live, x0b, x0i, x1, x7, x14.as_mut_ptr() as *const u8, 0u32, x8, t112, x13);
	let t116 = t81 * x13;
	let t117 = x15 + t116;
	let t118 = words2(t117);
	stj_u64(live, t115, |j| (x1 as *mut u8).add(t118[j] as usize * 1));
}

/// `r64`.
#[inline]
pub(super) unsafe fn ibcacd1d7ecc3da61(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(63u32);
	let t1 = x0 + t0;
	let t2 = splat(!63u32);
	res = t1 & t2;
	return res;
}

/// `enc_slope`.
pub(super) unsafe fn ibd7d757c3beef502(l: &Launch, lid0: u32, k: R<2>, x0: i64, x1: i64, x2: u32) -> i64 {
	let mut x4: bool = false;
	let mut x5: u64 = 0;
	let mut x6: u64 = 0;
	let mut x7: u64 = 0;
	let mut x8: u64 = 0;
	let mut x9: u64 = 0;
	let mut x10: u64 = 0;
	let mut x11: u64 = 0;
	let mut x3_0: u64 = 0;
	let mut x3_8: i64 = 0;
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	if ((x2) < (2u32)) {
		res = 0i64;
		return res;
	}
	let t0 = ic5cb638050d1e405(l, lid0, live, x1);
	let t1 = ic5cb638050d1e405(l, lid0, live, x0);
	let t2 = i15aca34bda10e412(l, lid0, live, t0.as_ptr(), t1.as_ptr());
	x3_0 = (t2.as_ptr() as *const u64).read_unaligned();
	x3_8 = (t2.as_ptr().wrapping_add(8) as *const i64).read_unaligned();
	x4 = x3_8 < 0i64;
	let t3 = ic5cb638050d1e405(l, lid0, live, 0i64);
	let mut t4 = [0u8; 16];
	(t4.as_mut_ptr().add(0) as *mut u64).write_unaligned(x3_0);
	(t4.as_mut_ptr().add(8) as *mut i64).write_unaligned(x3_8);
	let t5 = i15aca34bda10e412(l, lid0, live, t3.as_ptr(), t4.as_ptr());
	let mut t6 = [0u8; 16];
	(t6.as_mut_ptr().add(0) as *mut u64).write_unaligned(x3_0);
	(t6.as_mut_ptr().add(8) as *mut i64).write_unaligned(x3_8);
	let t7 = i20c3674eb50ee109(l, lid0, live, x4, t5.as_ptr(), t6.as_ptr());
	x3_0 = (t7.as_ptr() as *const u64).read_unaligned();
	x3_8 = (t7.as_ptr().wrapping_add(8) as *const i64).read_unaligned();
	x5 = x2.wrapping_sub(1u32) as u64;
	x6 = x3_0.wrapping_shl(16u64 as u32);
	x7 = x3_0.wrapping_shr(48u64 as u32);
	x8 = x7.checked_rem(x5).unwrap_or(0);
	x9 = x8.wrapping_shl(32u64 as u32) | x6.wrapping_shr(32u64 as u32);
	x10 = x9.checked_div(x5).unwrap_or(0);
	x8 = x9.checked_rem(x5).unwrap_or(0);
	x9 = x8.wrapping_shl(32u64 as u32) | (x6 & 4294967295u64);
	x11 = x10.wrapping_shl(32u64 as u32) | x9.checked_div(x5).unwrap_or(0);
	let t8: i64;
	if x4 {
		t8 = 0u64.wrapping_sub(x11) as i64;
	} else {
		t8 = x11 as i64;
	}
	res = t8;
	return res;
}

/// `fx_of`.
pub(super) unsafe fn ibd9704073a446717(l: &Launch, lid0: u32, k: R<2>, arg1: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32, x5: u32, x6: *const u8) -> [u8; 56] {
	let mut x7_0: *const u8 = core::ptr::null();
	let mut x7_8: *const u8 = core::ptr::null();
	let mut x7_16: *const u8 = core::ptr::null();
	let mut x7_24: *const u8 = core::ptr::null();
	let mut x7_32: u32 = 0;
	let mut x7_36: u32 = 0;
	let mut x7_40: u32 = 0;
	let mut x7_44: u32 = 0;
	let mut x7_48: u32 = 0;
	let mut x7_52: u32 = 0;
	let mut live = k;
	let mut res: [u8; 56] = [0u8; 56];
	if !any(&live) { return res; }
	x7_0 = arg1;
	x7_8 = x1;
	x7_16 = x2;
	x7_24 = x6;
	x7_32 = x3;
	x7_36 = x4;
	x7_40 = (x1.wrapping_add(352usize) as *const u32).read_unaligned();
	x7_44 = (x1.wrapping_add(364usize) as *const u32).read_unaligned();
	x7_48 = (x1.wrapping_add(368usize) as *const u32).read_unaligned();
	x7_52 = x5;
	let mut t0 = [0u8; 56];
	(t0.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x7_0);
	(t0.as_mut_ptr().add(8) as *mut *const u8).write_unaligned(x7_8);
	(t0.as_mut_ptr().add(16) as *mut *const u8).write_unaligned(x7_16);
	(t0.as_mut_ptr().add(24) as *mut *const u8).write_unaligned(x7_24);
	(t0.as_mut_ptr().add(32) as *mut u32).write_unaligned(x7_32);
	(t0.as_mut_ptr().add(36) as *mut u32).write_unaligned(x7_36);
	(t0.as_mut_ptr().add(40) as *mut u32).write_unaligned(x7_40);
	(t0.as_mut_ptr().add(44) as *mut u32).write_unaligned(x7_44);
	(t0.as_mut_ptr().add(48) as *mut u32).write_unaligned(x7_48);
	(t0.as_mut_ptr().add(52) as *mut u32).write_unaligned(x7_52);
	res = (t0.as_ptr() as *const [u8; 56]).read_unaligned();
	return res;
}

/// `ungiven_one`.
pub(super) unsafe fn ibdd215d9a4fac9d9(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: u32, x2: u32, x3: *const u8, x4: u32, x5: *const u8, x6: R<2>) -> R<2> {
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let mut x8 = Z2;
	let mut live = k;
	let mut res = Z2;
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat(x1);
	let t2 = iota(x2);
	let t3 = i0f379aecdfbc43ea(l, lid0, live, t0, t1, t2);
	let t4 = !t3;
	let t5 = live & t4;
	{
		let t6 = Z2;
		res = bsl_r(t5, t6, res);
		live = live & !t5;
	}
	if any(&live) {
		x7 = 0u32;
		let t7: R<2>;
		let t8 = bits(&live);
		if t8.count_ones() <= 2 {
			let mut t9 = [0u32; 8];
			let mut t10 = t8;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = ib982d6185cf64269(l, lid0, splat(u32::MAX), x3);
				t9[j] = t11;
			}
			t7 = regs2(t9);
		} else {
			let t12 = ib982d6185cf64269(l, lid0, live, x3);
			t7 = splat(t12);
		}
		x8 = t7;
		let mut t13 = live;
		loop {
			let t14 = splat(x7);
			let t15 = clt_r(t14, x8);
			t13 = t13 & t15;
			if !any(&t13) { break; }
			let t16: R<2>;
			let t17 = bits(&t13);
			if t17.count_ones() <= 2 {
				let mut t18 = [0u32; 8];
				let mut t19 = t17;
				while t19 != 0 {
					let j = t19.trailing_zeros() as usize;
					t19 &= t19 - 1;
					let t20 = i529b6981f76f2f69(l, lid0, splat(u32::MAX), x3, x7);
					t18[j] = t20 as u32;
				}
				t16 = regs2(t18);
			} else {
				let t21 = i529b6981f76f2f69(l, lid0, t13, x3, x7);
				t16 = splat(t21 as u32);
			}
			let t22 = splat(0i32 as u32);
			let t23: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(t16[r]), vreinterpretq_s32_u32(t22[r]))));
			let t24 = t13 & t23;
			let mut t25: R<2> = t23;
			if any(&t24) {
				let t26 = splat(x7);
				let t27 = ia7ebee7026bf952a(l, lid0, t24, arg0, x1, t2, x3, t26, x4);
				t25 = bsl_r(t24, t27, t25);
			}
			let t28 = t13 & t25;
			{
				let t29 = Z2;
				res = bsl_r(t28, t29, res);
				live = live & !t28;
			}
			let t30 = t13 & live;
			let t31 = x7;
			x7 = x7.wrapping_add(1u32);
			t13 = t13 & live;
		}
		if any(&live) {
			if ((x5) != (((0u64) as u64 as usize as *const u8))) {
				x9 = 0u32;
				loop {
					if !(x9 < x4) { break; }
					let t32 = splat64(arg0 as usize as u64);
					let t33 = splat(x1);
					let t34 = splat(x9);
					let t35 = i78e6e122052598cd(l, lid0, live, t32, t33, t2, t34);
					let t36 = bits(&live);
					if t36.count_ones() <= 2 {
						let t37 = words2(x6);
						let t38 = words4(t35);
						let mut t39 = t36;
						while t39 != 0 {
							let j = t39.trailing_zeros() as usize;
							t39 &= t39 - 1;
							ia8276a87e970ddf6(l, lid0, splat(u32::MAX), x5, t37[j], x9, ((t38[8 + j] as u64) << 32 | t38[j] as u64) as i64);
						}
					} else {
						let t40 = splat64(x5 as usize as u64);
						let t41 = splat(x9);
						i7c9459bd73b0d288(l, lid0, live, t40, x6, t41, t35);
					}
					let t42 = x9;
					x9 = x9.wrapping_add(1u32);
				}
				let t43 = splat64(x5 as usize as u64);
				let t44 = splat((-1i32) as u32);
				ifdb3816370b19eb4(l, lid0, live, t43, x6, t44);
			}
			let t45 = splat(1u32);
			res = bsl_r(live, t45, res);
			live = live & !live;
		}
	}
	res
}

/// `clif_rel_get`.
pub(super) unsafe fn ibddd6bdb488dd3d3(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32, x2: R<2>, x3: R<2>, x4: u64) -> R<4> {
	let mut x5: u32 = 0;
	let mut x8: u32 = 0;
	let mut x16: u32 = 0;
	let mut x41: u32 = 0;
	let [mut x6, mut x7, mut x10, mut x11, mut x12, mut x15, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x26, mut x27, mut x28, mut x29, mut x30, mut x31, mut x32, mut x33, mut x34, mut x35, mut x36, mut x39, mut x40] = [Z2; 27];
	let [mut x9, mut x13, mut x14, mut x25, mut x37, mut x38, mut x42, mut x43] = [Z4; 8];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x5 = 0u32;
	let t0 = Z2;
	x6 = t0;
	x7 = t0;
	x8 = 0u32;
	let t1 = splat64(0u64);
	x9 = t1;
	x10 = t0;
	x11 = t0;
	x12 = t0;
	x13 = t1;
	x5 = x1;
	x6 = x2;
	x7 = x3;
	x8 = x4 as u32;
	let t2 = x0 + splat64(x5.wrapping_add(144u32) as u64);
	x14 = lda_u64(t2, live);
	let t3 = ne64(x14, splat64(0u64));
	x15 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t3[r])));
	let t4 = splat(0i32 as u32);
	let t5 = cne_r(x15, t4);
	let t6 = t5 & live;
	if any(&t6) {
		x16 = x5;
		x10 = splat(x16);
		't7: loop {
			if !(1i32 != 0) { break; }
			't8: {
				let t9 = splat(8u32);
				let t10 = x10 + t9;
				let t11: R<2> = lo(t10);
				let t12 = x0 + cat_w(t11, Z2);
				x17 = lda_u32(t12, live);
				let t13 = splat(144u32);
				let t14 = x10 + t13;
				let t15: R<2> = lo(t14);
				let t16 = x0 + cat_w(t15, Z2);
				x13 = lda_u64(t16, live);
				let t17 = clt_r(x6, x17);
				x18 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t17[r])));
				let t18 = ne64(x13, splat64(0u64));
				x19 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t18[r])));
				let t19 = x18 & x19;
				x20 = R(core::array::from_fn(|r| vandq_u32(t19[r], vdupq_n_u32(255))));
				let t20 = cne_r(x20, t4);
				let t21 = t20 & live;
				if any(&t21) {
					let t22 = splat(4u32);
					let t23 = x10 + t22;
					let t24: R<2> = lo(t23);
					let t25 = x0 + cat_w(t24, Z2);
					x21 = lda_u32(t25, live);
					let t26 = splat(64u32);
					x22 = x21 & t26;
					let t27 = cne_r(x22, t0);
					let mut t28 = Z2;
					let t29 = live & t27;
					let t30 = live & !t27;
					{
						let t31 = splat(x8);
						t28 = bsl_r(t29, t31, t28);
					}
					{
						t28 = bsl_r(t30, x10, t28);
					}
					x23 = t28;
					let t32: R<2> = lo(x13);
					x24 = x23 + t32;
					let t33 = splat(152u32);
					let t34 = x10 + t33;
					let t35: R<2> = lo(t34);
					let t36 = x0 + cat_w(t35, Z2);
					x25 = lda_u64(t36, live);
					let t37 = splat(160u32);
					let t38 = x10 + t37;
					let t39: R<2> = lo(t38);
					let t40 = x0 + cat_w(t39, Z2);
					x26 = lda_u32(t40, live);
					let t41 = ne64(x25, splat64(0u64));
					x27 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t41[r])));
					let t42 = clt_r(x6, x26);
					x28 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t42[r])));
					let t43 = x27 & x28;
					x29 = R(core::array::from_fn(|r| vandq_u32(t43[r], vdupq_n_u32(255))));
					let t44: R<2> = lo(x25);
					x30 = x10 + t44;
					let t45 = cne_r(x29, t4);
					let mut t46 = Z2;
					let t47 = live & t45;
					let t48 = live & !t45;
					{
						t46 = bsl_r(t47, x30, t46);
					}
					{
						t46 = bsl_r(t48, x24, t46);
					}
					x31 = t46;
					x32 = x31;
					x10 = x32;
					break 't8;
				} else {
					x33 = x10;
					x34 = x17;
					x11 = x33;
					x12 = x34;
					break 't7;
				}
			}
		}
		x35 = x6 - x12;
		let t49 = splat(40u32);
		x36 = x11 + t49;
		x37 = id99151583d553e8f(l, lid0, live, x0, x36, x35, x7);
		x38 = x37;
		x9 = x38;
	} else {
		let t50 = x0 + splat64(x5.wrapping_add(8u32) as u64);
		x39 = lda_u32(t50, live);
		x40 = x6 - x39;
		x41 = x5.wrapping_add(40u32);
		let t51 = splat(x41);
		x42 = id99151583d553e8f(l, lid0, live, x0, t51, x40, x7);
		x43 = x42;
		x9 = x43;
	}
	res = x9;
	return res;
}

/// `rr_next`.
pub(super) unsafe fn ibde5ee060acccb09(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i9996e38d7b608f9f(l, lid0, live, (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(40usize), x2);
	let t0 = i9996e38d7b608f9f(l, lid0, live, (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(40usize), x1);
	let t1 = clt_r(x3, t0);
	let mut t2 = Z2;
	let t3 = live & t1;
	let t4 = live & !t1;
	{
		t2 = bsl_r(t3, x3, t2);
	}
	{
		let t5 = splat(4294967295u32);
		t2 = bsl_r(t4, t5, t2);
	}
	res = t2;
	return res;
}

/// `text_unicode`.
pub(super) unsafe fn ibe77d7236265a11a(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: &mut R<2>) -> R<2> {
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z2; 7];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x2 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 32);
	let t3 = clt_r(x2, t2);
	let t4 = live & t3;
	let mut t5: R<2> = t3;
	if any(&t4) {
		let t6 = ix_on(t4, t0);
		let t7 = ld_u64(x0b as *const u8, t6, 32);
		let t8: R<2> = lo(x2);
		let t9 = t7 + cat_w(t8, Z2);
		let t10 = lda_u8(t9, t4);
		let t11 = splat(123i32 as u32);
		let t12 = ceq_r(t10, t11);
		t5 = bsl_r(t4, t12, t5);
	}
	let t13 = live & t5;
	if any(&t13) {
		let t14 = splat(1u32);
		let t15 = x2 + t14;
		x3 = bsl_r(t13, t15, x3);
		x4 = bsl_r(t13, x3, x4);
		let mut t16 = t13;
		loop {
			let t17 = bits(&t16);
			if t17.count_ones() <= 2 {
				let mut t18 = t17;
				while t18 != 0 {
					let j = t18.trailing_zeros() as usize;
					t18 &= t18 - 1;
					let t19 = words2(x4);
					let mut x4_j: u32 = t19[j];
					loop {
						let mut t20: bool = x4_j < ((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(32)) as usize as u64) as u64).wrapping_add(12u64) as *const u32).read_unaligned();
						if t20 {
							t20 = (((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(32)) as usize as u64) as *const *const u8).read_unaligned().wrapping_add((x4_j as u64) as usize) as *const u8).read_unaligned() as i32) != 125i32;
						}
						if !t20 { break; }
						let t21 = x4_j;
						x4_j = x4_j.wrapping_add(1u32);
					}
					let mut t22 = words2(x4);
					t22[j] = x4_j as u32;
					x4 = regs2(t22);
				}
				break;
			}
			let t23 = ix_on(t16, t0);
			let t24 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t23, 32);
			let t25 = clt_r(x4, t24);
			let t26 = t16 & t25;
			let mut t27: R<2> = t25;
			if any(&t26) {
				let t28 = ix_on(t26, t0);
				let t29 = ld_u64(x0b as *const u8, t28, 32);
				let t30: R<2> = lo(x4);
				let t31 = t29 + cat_w(t30, Z2);
				let t32 = lda_u8(t31, t26);
				let t33 = splat(125i32 as u32);
				let t34 = cne_r(t32, t33);
				t27 = bsl_r(t26, t34, t27);
			}
			t16 = t16 & t27;
			if !any(&t16) { break; }
			let t35 = t16 & live;
			let t36 = x4;
			x4 = x4 - t35;
		}
		let t37 = ix_on(t13, t0);
		let t38 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t37, 32);
		let t39 = clt_r(x4, t38);
		let mut t40 = Z2;
		let t41 = t13 & t39;
		let t42 = t13 & !t39;
		{
			let t43 = x4 + t14;
			t40 = bsl_r(t41, t43, t40);
		}
		{
			t40 = bsl_r(t42, x4, t40);
		}
		x5 = bsl_r(t13, t40, x5);
	}
	let t44 = live & !t5;
	if any(&t44) {
		x3 = bsl_r(t44, x2, x3);
		let t45 = ix_on(t44, t0);
		let t46 = ld_u64(x0b as *const u8, t45, 32);
		let t47 = ix_on(t44, t0);
		let t48 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t47, 32);
		let t49: R<2>;
		let t50 = bits(&t44);
		if t50.count_ones() <= 2 {
			let t51 = words4(t46);
			let t52 = words2(x2);
			let t53 = words2(t48);
			let mut t54 = [0u32; 8];
			let mut t55 = t50;
			while t55 != 0 {
				let j = t55.trailing_zeros() as usize;
				t55 &= t55 - 1;
				let t56 = i4d6d972c4caa7c28(l, lid0, splat(u32::MAX), ((t51[8 + j] as u64) << 32 | t51[j] as u64) as usize as *const u8, t52[j], t53[j], 4u32);
				t54[j] = t56;
			}
			t49 = regs2(t54);
		} else {
			t49 = ia06205cb649db67e(l, lid0, t44, t46, x2, t48, 4u32);
		}
		x5 = bsl_r(t44, t49, x5);
		x4 = bsl_r(t44, t49, x4);
		let t57 = splat(4294967295u32);
		let t58 = ceq_r(x4, t57);
		let t59 = t44 & t58;
		{
			res = bsl_r(t59, t57, res);
			live = live & !t59;
		}
	}
	if any(&live) {
		let t60 = ix_on(live, t0);
		let t61 = ld_u64(x0b as *const u8, t60, 32);
		let t62: R<2>;
		let t63 = bits(&live);
		if t63.count_ones() <= 2 {
			let t64 = words4(t61);
			let t65 = words2(x3);
			let t66 = words2(x4);
			let mut t67 = [0u32; 8];
			let mut t68 = t63;
			while t68 != 0 {
				let j = t68.trailing_zeros() as usize;
				t68 &= t68 - 1;
				let t69 = i9a2495a57453add1(l, lid0, splat(u32::MAX), ((t64[8 + j] as u64) << 32 | t64[j] as u64) as usize as *const u8, t65[j], t66[j]);
				t67[j] = t69;
			}
			t62 = regs2(t67);
		} else {
			t62 = i9d202145cd399286(l, lid0, live, t61, x3, x4);
		}
		x6 = t62;
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, x5, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
		let t70 = splat(4294967295u32);
		let t71 = ceq_r(x6, t70);
		let t72 = live & t71;
		{
			res = bsl_r(t72, t70, res);
			live = live & !t72;
		}
		if any(&live) {
			let t73 = splat(55296u32);
			let t74 = cge_r(x6, t73);
			let t75 = splat(56320u32);
			let t76 = clt_r(x6, t75);
			let t77 = t74 & t76;
			let t78 = live & t77;
			let mut t79: R<2> = t77;
			if any(&t78) {
				let t80 = splat(1u32);
				let t81 = x5 + t80;
				let t82 = ix_on(t78, t0);
				let t83 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t82, 32);
				let t84 = clt_r(t81, t83);
				t79 = bsl_r(t78, t84, t79);
			}
			let t85 = live & t79;
			let mut t86: R<2> = t79;
			if any(&t85) {
				let t87 = ix_on(t85, t0);
				let t88 = ld_u64(x0b as *const u8, t87, 32);
				let t89: R<2> = lo(x5);
				let t90 = t88 + cat_w(t89, Z2);
				let t91 = lda_u8(t90, t85);
				let t92 = splat(92i32 as u32);
				let t93 = ceq_r(t91, t92);
				t86 = bsl_r(t85, t93, t86);
			}
			let t94 = live & t86;
			let mut t95: R<2> = t86;
			if any(&t94) {
				let t96 = ix_on(t94, t0);
				let t97 = ld_u64(x0b as *const u8, t96, 32);
				let t98 = splat(1u32);
				let t99 = x5 + t98;
				let t100: R<2> = lo(t99);
				let t101 = t97 + cat_w(t100, Z2);
				let t102 = lda_u8(t101, t94);
				let t103 = splat(117i32 as u32);
				let t104 = ceq_r(t102, t103);
				t95 = bsl_r(t94, t104, t95);
			}
			let t105 = live & t95;
			if any(&t105) {
				let t106 = ix_on(t105, t0);
				let t107 = ld_u64(x0b as *const u8, t106, 32);
				let t108 = splat(2u32);
				let t109 = x5 + t108;
				let t110 = ix_on(t105, t0);
				let t111 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t110, 32);
				let t112: R<2>;
				let t113 = bits(&t105);
				if t113.count_ones() <= 2 {
					let t114 = words4(t107);
					let t115 = words2(t109);
					let t116 = words2(t111);
					let mut t117 = [0u32; 8];
					let mut t118 = t113;
					while t118 != 0 {
						let j = t118.trailing_zeros() as usize;
						t118 &= t118 - 1;
						let t119 = i4d6d972c4caa7c28(l, lid0, splat(u32::MAX), ((t114[8 + j] as u64) << 32 | t114[j] as u64) as usize as *const u8, t115[j], t116[j], 4u32);
						t117[j] = t119;
					}
					t112 = regs2(t117);
				} else {
					t112 = ia06205cb649db67e(l, lid0, t105, t107, t109, t111, 4u32);
				}
				x7 = t112;
				let t120 = ceq_r(x7, t70);
				let mut t121 = Z2;
				let t122 = t105 & t120;
				let t123 = t105 & !t120;
				{
					t121 = bsl_r(t122, t70, t121);
				}
				if any(&t123) {
					let t124 = ix_on(t123, t0);
					let t125 = ld_u64(x0b as *const u8, t124, 32);
					let t126 = x5 + t108;
					let t127: R<2>;
					let t128 = bits(&t123);
					if t128.count_ones() <= 2 {
						let t129 = words4(t125);
						let t130 = words2(t126);
						let t131 = words2(x7);
						let mut t132 = [0u32; 8];
						let mut t133 = t128;
						while t133 != 0 {
							let j = t133.trailing_zeros() as usize;
							t133 &= t133 - 1;
							let t134 = i9a2495a57453add1(l, lid0, splat(u32::MAX), ((t129[8 + j] as u64) << 32 | t129[j] as u64) as usize as *const u8, t130[j], t131[j]);
							t132[j] = t134;
						}
						t127 = regs2(t132);
					} else {
						t127 = i9d202145cd399286(l, lid0, t123, t125, t126, x7);
					}
					t121 = bsl_r(t123, t127, t121);
				}
				x8 = t121;
				let t135 = cge_r(x8, t75);
				let t136 = splat(57344u32);
				let t137 = clt_r(x8, t136);
				let t138 = t135 & t137;
				let t139 = t105 & t138;
				if any(&t139) {
					(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t139, x7, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
					let t140 = x6 - t73;
					let t141: R<2> = R(core::array::from_fn(|r| vshlq_u32(t140[r], vdupq_n_s32((10u32 & 31) as i32))));
					let t142 = splat(65536u32);
					let t143 = t142 + t141;
					let t144 = x8 - t75;
					let t145 = t143 + t144;
					res = bsl_r(t139, t145, res);
					live = live & !t139;
				}
			}
			if any(&live) {
				let t146: R<2>;
				let t147 = bits(&live);
				if t147.count_ones() <= 2 {
					let t148 = words2(x6);
					let mut t149 = [0u32; 8];
					let mut t150 = t147;
					while t150 != 0 {
						let j = t150.trailing_zeros() as usize;
						t150 &= t150 - 1;
						let t151 = i7a843731b7f7d17b(l, lid0, splat(u32::MAX), t148[j]);
						t149[j] = if t151 { u32::MAX } else { 0 };
					}
					t146 = regs2(t149);
				} else {
					t146 = i39de85c81bc55f60(l, lid0, live, x6);
				}
				let mut t152 = Z2;
				let t153 = live & t146;
				let t154 = live & !t146;
				{
					t152 = bsl_r(t153, x6, t152);
				}
				{
					t152 = bsl_r(t154, t70, t152);
				}
				res = bsl_r(live, t152, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `clif_f16_view`.
#[inline]
pub(super) unsafe fn ibe852b655bbfc2dc(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 29], x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = (x2.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize;
	res = *((*x1)[t0 / 8].as_mut_ptr().add((t0 % 8 / 4) * 2) as *mut R<2>);
	return res;
}

/// `rec_b`.
pub(super) unsafe fn ibea17162546cb275(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t1, 192);
	let t3 = splat(2u32);
	let t4 = t3 * x1;
	let t5 = t4 + x2;
	let t6 = ix_on(live, t0);
	let t7 = ld_u32(x0b.wrapping_add(92u64 as usize) as *const u8, t6, 192);
	let t8 = t5 * t7;
	let t9 = t8 + x3;
	let t10 = splat(64u32);
	let t11 = t9 * t10;
	res = t2 + t11;
	return res;
}

/// `phase_ixplace`.
pub(super) unsafe fn ibf05fa951f3c5007(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: R<2>, x4: u32) {
	let [mut x5, mut x6, mut x7, mut x8, mut x9] = [Z2; 5];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t1, 312);
	let t3 = iota(x4);
	let mut t4x = [0u32; 8];
	let mut t4y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t4x.as_mut_ptr().add(4 * r), t3[r]); vst1q_u32(t4y.as_mut_ptr().add(4 * r), t2[r]); }
	for j in 0..8 { t4x[j] = (t4x[j] as u32).checked_div(t4y[j] as u32).unwrap_or(0) as u32; }
	x5 = R([vld1q_u32(t4x.as_ptr().add(0)), vld1q_u32(t4x.as_ptr().add(4))]);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t5, 312);
	let mut t7x = [0u32; 8];
	let mut t7y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t7x.as_mut_ptr().add(4 * r), t3[r]); vst1q_u32(t7y.as_mut_ptr().add(4 * r), t6[r]); }
	for j in 0..8 { t7x[j] = (t7x[j] as u32).checked_rem(t7y[j] as u32).unwrap_or(0) as u32; }
	x6 = R([vld1q_u32(t7x.as_ptr().add(0)), vld1q_u32(t7x.as_ptr().add(4))]);
	let t8 = ix_on(live, t0);
	let t9 = ld_u32(x2b as *const u8, t8, 312);
	let t10 = cge_r(x5, t9);
	let t11 = live & t10;
	{
		live = live & !t11;
	}
	if any(&live) {
		x7 = i2363d4b5ee35b12f(l, lid0, live, x0, x2b, x2i, x5);
		let t12 = iota(x1i);
		let t13 = ix_on(live, t12);
		let t14 = ld_u64(x1b as *const u8, t13, 104);
		let t15: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x4.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
		let t16 = x3 + t15;
		let t17: R<2> = lo(t16);
		let t18 = t14 + cat_w(t17, Z2);
		x8 = lda_u32(t18, live);
		let t19 = ix_on(live, t0);
		let t20 = ld_u32(x2b.wrapping_add(4u64 as usize) as *const u8, t19, 312);
		let t21 = cge_r(x5, t20);
		let t22 = live & t21;
		if any(&t22) {
			let t23 = ix_on(t22, t0);
			let t24 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t23, 312);
			let mut t25x = [0u32; 8];
			let mut t25y = [0u32; 8];
			for r in 0..2 { vst1q_u32(t25x.as_mut_ptr().add(4 * r), x8[r]); vst1q_u32(t25y.as_mut_ptr().add(4 * r), t24[r]); }
			for j in 0..8 { t25x[j] = (t25x[j] as u32).checked_rem(t25y[j] as u32).unwrap_or(0) as u32; }
			x9 = R([vld1q_u32(t25x.as_ptr().add(0)), vld1q_u32(t25x.as_ptr().add(4))]);
			let t26 = ix_on(t22, t0);
			let t27 = ld_u32(x2b.wrapping_add(224u64 as usize) as *const u8, t26, 312);
			let t28 = t27 + x9;
			let t29 = splat(40u32);
			let t30 = x7 + t29;
			let t31: R<2>;
			let t32 = bits(&t22);
			if t32.count_ones() <= 2 {
				let t33 = words2(t30);
				let mut t34 = [0u32; 8];
				let mut t35 = t32;
				while t35 != 0 {
					let j = t35.trailing_zeros() as usize;
					t35 &= t35 - 1;
					let t36 = ie0ed307f4b175115(l, lid0, splat(u32::MAX), x0, t33[j], 4u32);
					t34[j] = t36;
				}
				t31 = regs2(t34);
			} else {
				let t37 = splat64(x0 as usize as u64);
				t31 = i1c43e472eaa43ec5(l, lid0, t22, t37, t30, 4u32);
			}
			let t38 = splat(4u32);
			let t39 = t38 * x6;
			let t40 = t31 + t39;
			let t41 = words2(t40);
			stj_u32(t22, t28, |j| (x0 as *mut u8).add(t41[j] as usize * 1));
			let t42 = splat(72u32);
			let t43 = x7 + t42;
			let t44: R<2>;
			let t45 = bits(&t22);
			if t45.count_ones() <= 2 {
				let t46 = words2(t43);
				let mut t47 = [0u32; 8];
				let mut t48 = t45;
				while t48 != 0 {
					let j = t48.trailing_zeros() as usize;
					t48 &= t48 - 1;
					let t49 = i73dce52077d13813(l, lid0, splat(u32::MAX), x0, t46[j]);
					t47[j] = t49;
				}
				t44 = regs2(t47);
			} else {
				let t50 = splat64(x0 as usize as u64);
				t44 = ie9d32d32f2cbad6b(l, lid0, t22, t50, t43);
			}
			let t51 = Z2;
			let t52 = cne_r(t44, t51);
			let t53 = t22 & t52;
			if any(&t53) {
				let t54: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(312))));
				let t55: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(312))));
				let t56 = cat_w(lo(t54), lo(t55));
				let t57 = splat64(x2b.wrapping_add(56u64 as usize) as usize as u64) + t56;
				let t58 = cat_w(lo(t57), hi(t57));
				let t59: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(x5[r])));
				let t60: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(x5[r])));
				let t61 = cat_w(t59, t60);
				let t62 = t58 + t61;
				let t63: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(312))));
				let t64: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(312))));
				let t65 = cat_w(lo(t63), lo(t64));
				let t66 = splat64(x2b.wrapping_add(16u64 as usize) as usize as u64) + t65;
				let t67 = cat_w(lo(t66), hi(t66));
				let t68: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x5[r])));
				let t69: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x5[r])));
				let t70 = cat_w(t68, t69);
				let t71 = t67 + t70;
				let t72 = lda_u32(t71, t53);
				let t73 = i9db4fcff398bb2df(l, lid0, t53, x2b.wrapping_add(232u64 as usize), x2i, x9, t62, t72);
				let t74: R<2> = R(core::array::from_fn(|r| vandq_u32(t73[r], vdupq_n_u32(255))));
				let t75 = x7 + t42;
				let t76: R<2>;
				let t77 = bits(&t53);
				if t77.count_ones() <= 2 {
					let t78 = words2(t75);
					let mut t79 = [0u32; 8];
					let mut t80 = t77;
					while t80 != 0 {
						let j = t80.trailing_zeros() as usize;
						t80 &= t80 - 1;
						let t81 = ie0ed307f4b175115(l, lid0, splat(u32::MAX), x0, t78[j], 1u32);
						t79[j] = t81;
					}
					t76 = regs2(t79);
				} else {
					let t82 = splat64(x0 as usize as u64);
					t76 = i1c43e472eaa43ec5(l, lid0, t53, t82, t75, 1u32);
				}
				let t83: R<2> = lo(t76);
				let t84 = splat64(x0 as usize as u64) + cat_w(t83, Z2);
				let t85 = cat_w(lo(t84), hi(t84));
				let t86: R<2> = lo(x6);
				let t87 = t85 + cat_w(t86, Z2);
				sta_u8(t87, t53, t74);
			}
			let t88 = splat(56u32);
			let t89 = x7 + t88;
			let t90: R<2>;
			let t91 = bits(&t22);
			if t91.count_ones() <= 2 {
				let t92 = words2(t89);
				let mut t93 = [0u32; 8];
				let mut t94 = t91;
				while t94 != 0 {
					let j = t94.trailing_zeros() as usize;
					t94 &= t94 - 1;
					let t95 = i73dce52077d13813(l, lid0, splat(u32::MAX), x0, t92[j]);
					t93[j] = t95;
				}
				t90 = regs2(t93);
			} else {
				let t96 = splat64(x0 as usize as u64);
				t90 = ie9d32d32f2cbad6b(l, lid0, t22, t96, t89);
			}
			let t97 = cne_r(t90, t51);
			let t98: R<2> = R(core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(63u32))));
			let t99 = ceq_r(t98, t51);
			let t100 = t97 & t99;
			let t101 = t22 & t100;
			if any(&t101) {
				let t102: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(312))));
				let t103: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(312))));
				let t104 = cat_w(lo(t102), lo(t103));
				let t105 = splat64(x2b.wrapping_add(56u64 as usize) as usize as u64) + t104;
				let t106 = cat_w(lo(t105), hi(t105));
				let t107: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(x5[r])));
				let t108: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(x5[r])));
				let t109 = cat_w(t107, t108);
				let t110 = t106 + t109;
				let t111 = t110 + splat64(0u64.wrapping_mul(4u64));
				let t112 = lda_u32(t111, t101);
				let t113 = if6a353ef6075ef4d(l, lid0, t101, x2b.wrapping_add(232u64 as usize), x2i, x9, t112);
				let t114 = x7 + t88;
				let t115: R<2>;
				let t116 = bits(&t101);
				if t116.count_ones() <= 2 {
					let t117 = words2(t114);
					let mut t118 = [0u32; 8];
					let mut t119 = t116;
					while t119 != 0 {
						let j = t119.trailing_zeros() as usize;
						t119 &= t119 - 1;
						let t120 = ie0ed307f4b175115(l, lid0, splat(u32::MAX), x0, t117[j], 8u32);
						t118[j] = t120;
					}
					t115 = regs2(t118);
				} else {
					let t121 = splat64(x0 as usize as u64);
					t115 = i1c43e472eaa43ec5(l, lid0, t101, t121, t114, 8u32);
				}
				let t122: R<2> = R(core::array::from_fn(|r| vshlq_u32(x6[r], vdupq_n_s32(-6))));
				let t123 = splat(8u32);
				let t124 = t123 * t122;
				let t125 = t115 + t124;
				let t126 = words2(t125);
				stj_u64(t101, t113, |j| (x0 as *mut u8).add(t126[j] as usize * 1));
			}
			live = live & !t22;
		}
		if any(&live) {
			let t127 = i102e6ccedea24673(l, lid0, live, x0, x2b, x2i, x5);
			let t128 = live & t127;
			{
				live = live & !t128;
			}
			if any(&live) {
				let t129 = ix_on(live, t0);
				let t130 = ld_u32(x2b.wrapping_add(224u64 as usize) as *const u8, t129, 312);
				let t131 = ix_on(live, t0);
				let t132 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t131, 312);
				let mut t133x = [0u32; 8];
				let mut t133y = [0u32; 8];
				for r in 0..2 { vst1q_u32(t133x.as_mut_ptr().add(4 * r), x8[r]); vst1q_u32(t133y.as_mut_ptr().add(4 * r), t132[r]); }
				for j in 0..8 { t133x[j] = (t133x[j] as u32).checked_rem(t133y[j] as u32).unwrap_or(0) as u32; }
				let t134: R<2> = R([vld1q_u32(t133x.as_ptr().add(0)), vld1q_u32(t133x.as_ptr().add(4))]);
				let t135 = t130 + t134;
				let t136 = splat(40u32);
				let t137 = x7 + t136;
				let t138 = splat64(x0 as usize as u64);
				let t139 = i1c43e472eaa43ec5(l, lid0, live, t138, t137, 4u32);
				let t140 = splat(4u32);
				let t141 = t140 * x6;
				let t142 = t139 + t141;
				let t143 = words2(t142);
				stj_u32(live, t135, |j| (x0 as *mut u8).add(t143[j] as usize * 1));
				let t144 = ix_on(live, t12);
				let t145 = ld_u64(x1b as *const u8, t144, 104);
				let t146 = ix_on(live, t12);
				let t147 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t146, 104);
				let t148 = splat(8u32);
				let t149 = t148 * x8;
				let t150 = t147 + t149;
				let t151: R<2> = lo(t150);
				let t152 = t145 + cat_w(t151, Z2);
				let t153 = lda_u64(t152, live);
				let t154 = shr64(t153, 32u64 as u32);
				let t155: R<2> = lo(t154);
				let t156 = splat(!1u32);
				let t157 = t155 & t156;
				let t158 = splat(48u32);
				let t159 = x7 + t158;
				let t160 = splat64(x0 as usize as u64);
				let t161 = i1c43e472eaa43ec5(l, lid0, live, t160, t159, 4u32);
				let t162 = t140 * x6;
				let t163 = t161 + t162;
				let t164 = words2(t163);
				stj_u32(live, t157, |j| (x0 as *mut u8).add(t164[j] as usize * 1));
			}
		}
	}
}

/// `clif_f16_width`.
#[inline]
pub(super) unsafe fn ibf12e0dfc47d0513(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = iac9fa283c5a82b22(l, lid0, live, x0, x1, 16u32);
	let t1: R<2> = R(core::array::from_fn(|r| vshlq_u32(t0[r], vnegq_s32(vdupq_n_s32((4u32.wrapping_mul(x2) & 31) as i32)))));
	let t2 = splat(15u32);
	res = t1 & t2;
	return res;
}

/// `layer_get`.
pub(super) unsafe fn ibf8fc4f6b8ebd9bd(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(72u64);
	let t1 = lda_u64(t0, live);
	i44c231b308580042(l, lid0, live, t1, 1u32);
	let t2 = x0 + splat64(64u64);
	let t3 = lda_u8(t2, live);
	let t4 = tst_r(t3, t3);
	let t5 = live & t4;
	if any(&t5) {
		let t6 = addrs_w(x0, t5);
		let t7 = ldj_u64(|j| (t6[j] as *const u8) as *const u8);
		let t8 = x0 + splat64(44u64);
		let t9: [usize; 8] = core::array::from_fn(|j| t6[j].wrapping_add(44u64 as u64 as usize));
		let t10 = ldj_u32(|j| (t9[j] as *const u8) as *const u8);
		let t11 = x1 - t10;
		let t12: R<4>;
		let t13 = bits(&t5);
		if t13.count_ones() <= 2 {
			let t14 = words4(t7);
			let t15 = words2(t11);
			let t16 = words2(x2);
			let mut t17 = [0u32; 16];
			let mut t18 = t13;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t14[8 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j], t16[j]);
				let t20: u64 = t19 as u64;
				t17[j] = t20 as u32;
				t17[8 + j] = (t20 >> 32) as u32;
			}
			t12 = regs4(t17);
		} else {
			t12 = i1c5ec8f209decd30(l, lid0, t5, t7, t11, x2);
		}
		res = bsl_w(t5, t12, res);
		live = live & !t5;
	}
	if any(&live) {
		let t21 = x0 + splat64(32u64);
		let t22 = lda_u64(t21, live);
		let t23 = eq64(t22, splat64(0u64));
		let t24 = live & t23;
		if any(&t24) {
			let t25 = lda_u64(x0, t24);
			let t26: R<4>;
			let t27 = bits(&t24);
			if t27.count_ones() <= 2 {
				let t28 = words4(t25);
				let t29 = words2(x1);
				let t30 = words2(x2);
				let mut t31 = [0u32; 16];
				let mut t32 = t27;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					let t33 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), ((t28[8 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8, t29[j], t30[j]);
					t31[j] = vgetq_lane_u32::<0>(t33[0]);
					t31[8 + j] = vgetq_lane_u32::<0>(t33[2]);
				}
				t26 = regs4(t31);
			} else {
				t26 = iafb2cfadabd7f763(l, lid0, t24, t25, x1, x2);
			}
			res = bsl_w(t24, t26, res);
			live = live & !t24;
		}
		if any(&live) {
			let t34 = x0 + splat64(40u64);
			let t35 = lda_u32(t34, live);
			let t36 = splat(2u32);
			let t37 = ceq_r(t35, t36);
			let mut t38 = Z4;
			let t39 = live & t37;
			let t40 = live & !t37;
			if any(&t39) {
				let t41 = x0 + splat64(32u64);
				let t42 = lda_u64(t41, t39);
				let t43 = x0 + splat64(44u64);
				let t44 = lda_u32(t43, t39);
				let t45 = x1 - t44;
				let t46: R<4>;
				let t47 = bits(&t39);
				if t47.count_ones() <= 2 {
					let t48 = words4(t42);
					let t49 = words2(t45);
					let t50 = words2(x2);
					let mut t51 = [0u32; 16];
					let mut t52 = t47;
					while t52 != 0 {
						let j = t52.trailing_zeros() as usize;
						t52 &= t52 - 1;
						let t53 = ifd4caa56b51b686f(l, lid0, splat(u32::MAX), ((t48[8 + j] as u64) << 32 | t48[j] as u64) as usize as *const u8, t49[j], t50[j]);
						let t54: u64 = t53 as u64;
						t51[j] = t54 as u32;
						t51[8 + j] = (t54 >> 32) as u32;
					}
					t46 = regs4(t51);
				} else {
					t46 = i80d994ca27dbd6c7(l, lid0, t39, t42, t45, x2);
				}
				t38 = bsl_w(t39, t46, t38);
			}
			if any(&t40) {
				let t55 = x0 + splat64(32u64);
				let t56 = lda_u64(t55, t40);
				let t57 = x0 + splat64(44u64);
				let t58 = lda_u32(t57, t40);
				let t59 = x1 - t58;
				let t60: R<4>;
				let t61 = bits(&t40);
				if t61.count_ones() <= 2 {
					let t62 = words4(t56);
					let t63 = words2(t59);
					let t64 = words2(x2);
					let mut t65 = [0u32; 16];
					let mut t66 = t61;
					while t66 != 0 {
						let j = t66.trailing_zeros() as usize;
						t66 &= t66 - 1;
						let t67 = i725d74c5282a2592(l, lid0, splat(u32::MAX), ((t62[8 + j] as u64) << 32 | t62[j] as u64) as usize as *const u8, t63[j], t64[j]);
						let t68: u64 = t67 as u64;
						t65[j] = t68 as u32;
						t65[8 + j] = (t68 >> 32) as u32;
					}
					t60 = regs4(t65);
				} else {
					t60 = i65892bd76409583f(l, lid0, t40, t56, t59, x2);
				}
				t38 = bsl_w(t40, t60, t38);
			}
			res = bsl_w(live, t38, res);
			live = live & !live;
		}
	}
	res
}

/// `uglycl_op`.
pub(super) unsafe fn ibfa86a326b842668(l: &Launch, lid0: u32, x0: u32, x1: u32, x2: u32) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	let t0: u32 = match x0 { 4u32 => 0u32, 5u32 => 1u32, 6u32 => 2u32, 7u32 => 3u32, 8u32 => 4u32, 9u32 => 5u32, 10u32 => 6u32, 11u32 => 7u32, 12u32 => 8u32, 13u32 => 9u32, 14u32 => 10u32, 15u32 => 11u32, 16u32 => 12u32, 17u32 => 13u32, 18u32 => 14u32, _ => 15u32 };
	't1: {
		if t0 <= 0u32 {
			res = x1.wrapping_add(x2);
			return res;
		}
		if t0 <= 1u32 {
			res = x1.wrapping_sub(x2);
			return res;
		}
		if t0 <= 2u32 {
			res = x1.wrapping_mul(x2);
			return res;
		}
		if t0 <= 3u32 {
			let t2: u32;
			if ((x2) == (0u32)) {
				t2 = 0u32;
			} else {
				t2 = x1.checked_div(x2).unwrap_or(0);
			}
			res = t2;
			return res;
		}
		if t0 <= 4u32 {
			let t3: u32;
			if ((x2) == (0u32)) {
				t3 = 0u32;
			} else {
				let t4: u32;
				if (((x1).checked_rem(x2).unwrap_or(0)) != (0u32)) {
					t4 = 1u32;
				} else {
					t4 = 0u32;
				}
				t3 = x1.checked_div(x2).unwrap_or(0).wrapping_add(t4);
			}
			res = t3;
			return res;
		}
		if t0 <= 5u32 {
			let t5: u32;
			if ((x1) < (x2)) {
				t5 = x1;
			} else {
				t5 = x2;
			}
			res = t5;
			return res;
		}
		if t0 <= 6u32 {
			let t6: u32;
			if ((x1) > (x2)) {
				t6 = x1;
			} else {
				t6 = x2;
			}
			res = t6;
			return res;
		}
		if t0 <= 7u32 {
			let t7: u32;
			if ((x1) < (x2)) {
				t7 = 1u32;
			} else {
				t7 = 0u32;
			}
			res = t7;
			return res;
		}
		if t0 <= 8u32 {
			let t8: u32;
			if ((x1) <= (x2)) {
				t8 = 1u32;
			} else {
				t8 = 0u32;
			}
			res = t8;
			return res;
		}
		if t0 <= 9u32 {
			let t9: u32;
			if ((x1) == (x2)) {
				t9 = 1u32;
			} else {
				t9 = 0u32;
			}
			res = t9;
			return res;
		}
		if t0 <= 10u32 {
			let t10: u32;
			if ((x1) != (x2)) {
				t10 = 1u32;
			} else {
				t10 = 0u32;
			}
			res = t10;
			return res;
		}
		if t0 <= 11u32 {
			let t11: u32;
			if ((x1) > (x2)) {
				t11 = 1u32;
			} else {
				t11 = 0u32;
			}
			res = t11;
			return res;
		}
		if t0 <= 12u32 {
			let t12: u32;
			if ((x1) >= (x2)) {
				t12 = 1u32;
			} else {
				t12 = 0u32;
			}
			res = t12;
			return res;
		}
		if t0 <= 13u32 {
			let mut t13: bool = x1 != 0u32;
			if t13 {
				t13 = x2 != 0u32;
			}
			let t14: u32;
			if t13 {
				t14 = 1u32;
			} else {
				t14 = 0u32;
			}
			res = t14;
			return res;
		}
		if t0 <= 14u32 {
			let mut t15: bool = x1 != 0u32;
			if !t15 {
				t15 = x2 != 0u32;
			}
			let t16: u32;
			if t15 {
				t16 = 1u32;
			} else {
				t16 = 0u32;
			}
			res = t16;
			return res;
		}
		if t0 <= 15u32 {
			res = 0u32;
			return res;
		}
	}
	res
}

/// `sk_group_add_own`.
pub(super) unsafe fn ibfe7217759d6705a(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32, arg8: *const u8) {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x12: bool = false;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x11 = Z2;
	let [mut x10, mut x13] = [Z4; 2];
	let mut live = splat(u32::MAX);
	x6 = id0f7700759e2e227(l, lid0, splat(u32::MAX), x1);
	x7 = 0u32;
	loop {
		if !(x7 < x6) { break; }
		x8 = x3.wrapping_add(x7);
		x9 = (x0.wrapping_add(8usize) as *const u64).read_unaligned() as u32;
		let t0 = iota(x8);
		let t1 = splat(x6);
		let t2 = clt_r(t0, t1);
		let mut t3 = Z4;
		let t4 = !t2;
		if any(&t2) {
			let t5 = splat(x2);
			let t6 = i3cc4c8807993b0c1(l, lid0, t2, x1, t0, t5);
			t3 = bsl_w(t2, t6, t3);
		}
		{
			let t7 = splat64(0i64 as u64);
			t3 = bsl_w(t4, t7, t3);
		}
		x10 = t3;
		let mut t8 = splat(if x9 == 3u32 { u32::MAX } else { 0 });
		if !(((x9) == (3u32))) {
			let mut t9 = splat(if x9 == 1u32 { u32::MAX } else { 0 });
			if (((x9) == (1u32))) {
				let t10 = splat(x6);
				let t11 = cge_r(t0, t10);
				let t12 = !t11;
				let mut t13: R<2> = t11;
				if any(&t12) {
					let t14: R<2>;
					let t15 = bits(&t12);
					if t15.count_ones() <= 2 {
						let t16 = words4(x10);
						let mut t17 = [0u32; 8];
						let mut t18 = t15;
						while t18 != 0 {
							let j = t18.trailing_zeros() as usize;
							t18 &= t18 - 1;
							let t19 = i5bb967b4933df6de(l, lid0, splat(u32::MAX), x0, ((t16[8 + j] as u64) << 32 | t16[j] as u64) as i64);
							t17[j] = t19;
						}
						t14 = regs2(t17);
					} else {
						t14 = i68763132ef77cfc5(l, lid0, t12, x0, x10);
					}
					let t20 = splat(4294967295u32);
					let t21 = cne_r(t14, t20);
					t13 = bsl_r(t12, t21, t13);
				}
				t9 = t13;
			}
			t8 = t9;
		}
		x11 = t8;
		let mut t22 = Z2;
		let t23 = !x11;
		{
			let t24 = splat(1u32);
			t22 = bsl_r(x11, t24, t22);
		}
		{
			let t25 = Z2;
			t22 = bsl_r(t23, t25, t22);
		}
		let t26 = i2e0b654f51d69200(l, lid0, splat(u32::MAX), t22, x3, x4, arg8);
		let t27 = splat(t26);
		let t28 = ie582e0d07ffefe09(l, lid0, splat(u32::MAX), t27, x3, arg8);
		x12 = t28 != 0u32;
		if x12 {
			let t29 = splat(x6);
			let t30 = clt_r(t0, t29);
			let mut t31 = Z4;
			let t32 = !t30;
			if any(&t30) {
				let t33 = i6fecfff11814710f(l, lid0, t30, x0, x10);
				t31 = bsl_w(t30, t33, t31);
			}
			{
				let t34 = splat64(0u64);
				t31 = bsl_w(t32, t34, t31);
			}
			x13 = t31;
			let t35 = splat(65535u32);
			let t36 = lo(x13) & t35;
			x14 = i095ce40603a4dd25(l, lid0, splat(u32::MAX), t36, x3, x4, arg8);
			let t37 = shr64(x13, 16u64 as u32);
			let t38: R<2> = lo(t37);
			x15 = i095ce40603a4dd25(l, lid0, splat(u32::MAX), t38, x3, x4, arg8);
			let t39 = eq64(x13, splat64(1u64));
			let mut t40 = Z2;
			let t41 = !t39;
			{
				let t42 = splat(1u32);
				t40 = bsl_r(t39, t42, t40);
			}
			{
				let t43 = Z2;
				t40 = bsl_r(t41, t43, t40);
			}
			x16 = i095ce40603a4dd25(l, lid0, splat(u32::MAX), t40, x3, x4, arg8);
			if (((x3) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x3) as u64) || ((0u32) as u64) > ((x3) as u64 + 7))) {
			} else {
				let t44 = iota(x3);
				let t45 = Z2;
				let t46 = ceq_r(t44, t45);
				let t47 = live & t46;
				{
					let t48: u32;
					if (((x6).wrapping_sub(x7)) < (x4)) {
						t48 = x6.wrapping_sub(x7);
					} else {
						t48 = x4;
					}
					if any(&t47) { (x0 as *mut u64).write_unaligned((x0 as *const u64).read_unaligned().wrapping_add(t48 as u64)); }
					if ((x9) == (1u32)) {
						if any(&t47) { (x0.wrapping_add(40usize) as *mut u64).write_unaligned((x0.wrapping_add(40usize) as *const u64).read_unaligned().wrapping_add((x14 as u64).wrapping_add((x15 as u64).wrapping_shl(16u64 as u32)))); }
						if any(&t47) { (x0.wrapping_add(32usize) as *mut u64).write_unaligned((x0.wrapping_add(32usize) as *const u64).read_unaligned().wrapping_add(x16 as u64)); }
					}
				}
			}
		} else {
			let t49 = iota(x3);
			let t50 = Z2;
			let t51 = ceq_r(t49, t50);
			if any(&t51) {
				let t52: u32;
				if (((x6).wrapping_sub(x7)) < (x4)) {
					t52 = x6;
				} else {
					t52 = x7.wrapping_add(x4);
				}
				i0a9494967eef8b11(l, lid0, t51, x0, x1, x2, x7, t52);
			}
		}
		i33c4e8cd5e2c45f5(l, lid0, splat(u32::MAX));
		x7 = x7.wrapping_add(x4);
	}
}

