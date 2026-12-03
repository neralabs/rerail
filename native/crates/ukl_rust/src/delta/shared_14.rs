//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `enc_word`.
pub(super) unsafe fn i46f477d2e264a312(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: *const u8, x2: R<2>, x3b: *const u8, x3i: u32, x4: R<2>, x5: R<2>, x6: R<2>) -> R<4> {
	let [mut x7, mut x8, mut x9, mut x10, mut x11, mut x16, mut x17, mut x19, mut x20, mut x21, mut x22, mut x25, mut x27, mut x28, mut x29, mut x30, mut x31, mut x34, mut x35, mut x36, mut x37, mut x38, mut x40, mut x41, mut x44, mut x45, mut x46, mut x47, mut x48, mut x51, mut x52, mut x53, mut x54, mut x56, mut x57, mut x58] = [Z2; 36];
	let [mut x12, mut x13, mut x14, mut x15, mut x18, mut x23, mut x24, mut x26, mut x32, mut x33, mut x39, mut x42, mut x43, mut x49, mut x50, mut x55] = [Z4; 16];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = Z2;
	let t1 = x2 + t0;
	let t2 = ix_on(live, t1);
	x7 = ld_u32(x1 as *const u8, t2, 1);
	let t3 = splat(4u32);
	let t4 = x2 + t3;
	let t5 = ix_on(live, t4);
	x8 = ld_u32(x1 as *const u8, t5, 1);
	let t6 = splat(8u32);
	let t7 = x2 + t6;
	let t8 = ix_on(live, t7);
	x9 = ld_u32(x1 as *const u8, t8, 1);
	let t9 = splat(12u32);
	let t10 = x2 + t9;
	let t11 = ix_on(live, t10);
	x10 = ld_u32(x1 as *const u8, t11, 1);
	let t12 = splat(16u32);
	let t13 = x2 + t12;
	let t14 = ix_on(live, t13);
	x11 = ld_u32(x1 as *const u8, t14, 1);
	let t15 = splat(24u32);
	let t16 = x2 + t15;
	let t17 = ix_on(live, t16);
	x12 = ld_u64(x1 as *const u8, t17, 1);
	let t18 = splat(32u32);
	let t19 = x2 + t18;
	let t20 = ix_on(live, t19);
	x13 = ld_u64(x1 as *const u8, t20, 1);
	let t21 = splat(40u32);
	let t22 = x2 + t21;
	let t23 = ix_on(live, t22);
	x14 = ld_u64(x1 as *const u8, t23, 1);
	let t24 = splat64(0u64);
	x15 = t24;
	let t25 = splat(1u32);
	let t26 = ceq_r(x7, t25);
	let t27 = splat(3u32);
	let t28 = ceq_r(x7, t27);
	let t29 = t26 | t28;
	let t30 = live & t29;
	if any(&t30) {
		let t31 = ceq_r(x8, t0);
		let t32 = t30 & t31;
		{
			res = bsl_w(t32, t24, res);
			live = live & !t32;
		}
		let t33 = t30 & live;
		if any(&t33) {
			let t34: R<2>;
			let t35 = bits(&t33);
			if t35.count_ones() <= 2 {
				let t36 = words2(x6);
				let t37 = words2(x8);
				let mut t38 = [0u32; 8];
				let mut t39 = t35;
				while t39 != 0 {
					let j = t39.trailing_zeros() as usize;
					t39 &= t39 - 1;
					let t40 = i84708bc6268f454b(l, lid0, splat(u32::MAX), t36[j], t37[j]);
					t38[j] = t40;
				}
				t34 = regs2(t38);
			} else {
				t34 = i22bee5024296f742(l, lid0, t33, x6, x8);
			}
			x16 = t34;
			let t41: R<2>;
			let t42 = bits(&t33);
			if t42.count_ones() <= 2 {
				let t43 = words2(x6);
				let t44 = words2(x8);
				let t45 = words2(x9);
				let mut t46 = [0u32; 8];
				let mut t47 = t42;
				while t47 != 0 {
					let j = t47.trailing_zeros() as usize;
					t47 &= t47 - 1;
					let t48 = i2bdf7f99cbf00074(l, lid0, splat(u32::MAX), t43[j], t44[j], t45[j]);
					t46[j] = t48;
				}
				t41 = regs2(t46);
			} else {
				t41 = i4bc1bbeb77100948(l, lid0, t33, x6, x8, x9);
			}
			x17 = t41;
			let mut t49 = t33;
			loop {
				let t50 = clt_r(x16, x17);
				t49 = t49 & t50;
				if !any(&t49) { break; }
				let t51 = i8b57ac6c2873228c(l, lid0, t49, x0b, x0i, x3b, x3i, x16);
				x18 = t51 - x12;
				let t52 = ceq_r(x7, t27);
				let t53 = t49 & t52;
				{
					let t54: R<4>;
					let t55 = bits(&t53);
					if t55.count_ones() <= 2 {
						let t56 = words2(x16);
						let t57 = words4(x13);
						let mut t58 = [0u32; 16];
						let mut t59 = t55;
						while t59 != 0 {
							let j = t59.trailing_zeros() as usize;
							t59 &= t59 - 1;
							let t60 = i65def697ce86e620(l, lid0, splat(u32::MAX), t56[j], ((t57[8 + j] as u64) << 32 | t57[j] as u64) as i64);
							let t61: u64 = t60 as u64;
							t58[j] = t61 as u32;
							t58[8 + j] = (t61 >> 32) as u32;
						}
						t54 = regs4(t58);
					} else {
						t54 = i3a0e1f38775a9b72(l, lid0, t53, x16, x13);
					}
					let t62 = x18 - t54;
					let t63 = t62 - x14;
					x18 = bsl_w(t53, t63, x18);
				}
				let t64: R<2> = lo(x16);
				let t65: R<2> = lo(x8);
				let t66 = cat_w(t64, Z2) * cat_w(t65, Z2);
				let t67: R<4>;
				let t68 = bits(&t49);
				if t68.count_ones() <= 2 {
					let t69 = words4(t66);
					let t70 = words2(x8);
					let t71 = words4(x18);
					let t72 = words2(x6);
					let mut t73 = [0u32; 16];
					let mut t74 = t68;
					while t74 != 0 {
						let j = t74.trailing_zeros() as usize;
						t74 &= t74 - 1;
						let t75 = i07bd4dba42bff4f4(l, lid0, splat(u32::MAX), (t69[8 + j] as u64) << 32 | t69[j] as u64, t70[j], (t71[8 + j] as u64) << 32 | t71[j] as u64, t72[j]);
						let t76: u64 = t75;
						t73[j] = t76 as u32;
						t73[8 + j] = (t76 >> 32) as u32;
					}
					t67 = regs4(t73);
				} else {
					t67 = ib55ed740cc84e7d3(l, lid0, t49, t66, x8, x18, x6);
				}
				let t77 = x15 | t67;
				x15 = bsl_w(t49, t77, x15);
				let t78 = t49 & live;
				let t79 = x16 + t25;
				let t80 = x16;
				x16 = t79;
			}
			res = bsl_w(t33, x15, res);
			live = live & !t33;
		}
	}
	if any(&live) {
		let t81 = splat(2u32);
		let t82 = ceq_r(x7, t81);
		let t83 = live & t82;
		if any(&t83) {
			let t84 = ceq_r(x4, t0);
			let mut t85 = Z2;
			let t86 = t83 & t84;
			let t87 = t83 & !t84;
			{
				t85 = bsl_r(t86, x8, t85);
			}
			{
				t85 = bsl_r(t87, x10, t85);
			}
			x19 = t85;
			let t88: R<2>;
			let t89 = bits(&t83);
			if t89.count_ones() <= 2 {
				let t90 = words2(x6);
				let t91 = words2(x19);
				let mut t92 = [0u32; 8];
				let mut t93 = t89;
				while t93 != 0 {
					let j = t93.trailing_zeros() as usize;
					t93 &= t93 - 1;
					let t94 = i84708bc6268f454b(l, lid0, splat(u32::MAX), t90[j], t91[j]);
					t92[j] = t94;
				}
				t88 = regs2(t92);
			} else {
				t88 = i22bee5024296f742(l, lid0, t83, x6, x19);
			}
			x20 = t88;
			let t95: R<2>;
			let t96 = bits(&t83);
			if t96.count_ones() <= 2 {
				let t97 = words2(x6);
				let t98 = words2(x19);
				let t99 = words2(x11);
				let mut t100 = [0u32; 8];
				let mut t101 = t96;
				while t101 != 0 {
					let j = t101.trailing_zeros() as usize;
					t101 &= t101 - 1;
					let t102 = i2bdf7f99cbf00074(l, lid0, splat(u32::MAX), t97[j], t98[j], t99[j]);
					t100[j] = t102;
				}
				t95 = regs2(t100);
			} else {
				t95 = i4bc1bbeb77100948(l, lid0, t83, x6, x19, x11);
			}
			x21 = t95;
			let mut t103 = t83;
			loop {
				let t104 = clt_r(x20, x21);
				t103 = t103 & t104;
				if !any(&t103) { break; }
				x22 = i8aac86bad967d321(l, lid0, t103, x0b, x0i, x3b, x3i, x20);
				let t105 = ceq_r(x4, t0);
				let mut t106 = Z4;
				let t107 = t103 & t105;
				let t108 = t103 & !t105;
				if any(&t107) {
					let t109 = i8b57ac6c2873228c(l, lid0, t107, x0b, x0i, x3b, x3i, x22);
					let t110 = t109 - x12;
					t106 = bsl_w(t107, t110, t106);
				}
				{
					let t111 = cat_w(lo(x22), Z2);
					t106 = bsl_w(t108, t111, t106);
				}
				x23 = t106;
				let t112: R<2> = lo(x20);
				let t113: R<2> = lo(x19);
				let t114 = cat_w(t112, Z2) * cat_w(t113, Z2);
				let t115: R<4>;
				let t116 = bits(&t103);
				if t116.count_ones() <= 2 {
					let t117 = words4(t114);
					let t118 = words2(x19);
					let t119 = words4(x23);
					let t120 = words2(x6);
					let mut t121 = [0u32; 16];
					let mut t122 = t116;
					while t122 != 0 {
						let j = t122.trailing_zeros() as usize;
						t122 &= t122 - 1;
						let t123 = i07bd4dba42bff4f4(l, lid0, splat(u32::MAX), (t117[8 + j] as u64) << 32 | t117[j] as u64, t118[j], (t119[8 + j] as u64) << 32 | t119[j] as u64, t120[j]);
						let t124: u64 = t123;
						t121[j] = t124 as u32;
						t121[8 + j] = (t124 >> 32) as u32;
					}
					t115 = regs4(t121);
				} else {
					t115 = ib55ed740cc84e7d3(l, lid0, t103, t114, x19, x23, x6);
				}
				let t125 = x15 | t115;
				x15 = bsl_w(t103, t125, x15);
				let t126 = t103 & live;
				let t127 = x20 + t25;
				let t128 = x20;
				x20 = t127;
			}
			res = bsl_w(t83, x15, res);
			live = live & !t83;
		}
		if any(&live) {
			let t129 = ceq_r(x7, t3);
			let t130 = live & t129;
			if any(&t130) {
				let t131 = iota(x0i);
				let t132 = ix_on(t130, t131);
				x24 = ld_u64(x0b.wrapping_add(240u64 as usize) as *const u8, t132, 352);
				let t133 = addrs_w(x24, t130);
				x25 = x11;
				let t134 = ceq_r(x4, t0);
				let t135 = t130 & t134;
				if any(&t135) {
					let t136: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<6>(x6[r])));
					let t137: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<26>(x6[r])));
					x26 = cat_w(t136, t137);
					x27 = t0;
					x28 = x25;
					let mut t138 = t135;
					loop {
						let t139 = x28 - x27;
						let t140 = cgt_r(t139, t25);
						t138 = t138 & t140;
						if !any(&t138) { break; }
						let t141 = bits(&t138);
						if t141.count_ones() <= 2 {
							let mut t142 = t141;
							while t142 != 0 {
								let j = t142.trailing_zeros() as usize;
								t142 &= t142 - 1;
								let t143 = words4(x24);
								let mut x24_j: *const u8 = ((t143[8 + j] as u64) << 32 | t143[j] as u64) as usize as *const u8;
								let t144 = words4(x26);
								let mut x26_j: u64 = (t144[8 + j] as u64) << 32 | t144[j] as u64;
								let t145 = words2(x27);
								let mut x27_j: u32 = t145[j];
								let t146 = words2(x28);
								let mut x28_j: u32 = t146[j];
								let t147 = words2(x29);
								let mut x29_j: u32 = t147[j];
								loop {
									if !(x28_j.wrapping_sub(x27_j) > 1u32) { break; }
									x29_j = x27_j.wrapping_add(x28_j).checked_div(2u32).unwrap_or(0);
									if (((x24_j.wrapping_add((((((((((((x3b as *const u8).wrapping_add((((x3i).wrapping_add(j as u32)) as usize).wrapping_mul(32))) as usize as u64)) as u64)).wrapping_add(24u64) as *const u32).read_unaligned()).wrapping_add((x29_j).wrapping_mul((((((((x3b as *const u8).wrapping_add((((x3i).wrapping_add(j as u32)) as usize).wrapping_mul(32))) as usize as u64)) as u64)).wrapping_add(28u64) as *const u32).read_unaligned()))).wrapping_add(48u32)) as u64) as usize) as *const u64).read_unaligned()) <= (x26_j)) {
										x27_j = x29_j;
									} else {
										x28_j = x29_j;
									}
								}
								let mut t148 = words2(x27);
								t148[j] = x27_j as u32;
								x27 = regs2(t148);
								let mut t149 = words2(x28);
								t149[j] = x28_j as u32;
								x28 = regs2(t149);
								let mut t150 = words2(x29);
								t150[j] = x29_j as u32;
								x29 = regs2(t150);
							}
							break;
						}
						let t151 = x27 + x28;
						x29 = R(core::array::from_fn(|r| vshlq_u32(t151[r], vdupq_n_s32(-1))));
						let t152 = iota(x3i);
						let t153 = ix_on(t138, t152);
						let t154 = ld_u32(x3b.wrapping_add(24u64 as usize) as *const u8, t153, 32);
						let t155 = ix_on(t138, t152);
						let t156 = ld_u32(x3b.wrapping_add(28u64 as usize) as *const u8, t155, 32);
						let t157 = x29 * t156;
						let t158 = t154 + t157;
						let t159 = splat(48u32);
						let t160 = t158 + t159;
						let t161: R<2> = lo(t160);
						let t162 = x24 + cat_w(t161, Z2);
						let t163 = lda_u64(t162, t138);
						let t164 = ge64(x26, t163);
						let t165 = t138 & t164;
						{
							x27 = bsl_r(t165, x29, x27);
						}
						let t166 = t138 & !t164;
						{
							x28 = bsl_r(t166, x29, x28);
						}
					}
					x30 = x27;
					let mut t167 = t135;
					let mut t168 = Z2;
					loop {
						let t169 = clt_r(x30, x25);
						t167 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t167[r], t168[r]), t169[r])));
						if !any(&t167) { break; }
						let mut t170 = Z2;
						let t171 = iota(x3i);
						let t172 = ix_on(t167, t171);
						let t173 = ld_u32(x3b.wrapping_add(24u64 as usize) as *const u8, t172, 32);
						let t174 = ix_on(t167, t171);
						let t175 = ld_u32(x3b.wrapping_add(28u64 as usize) as *const u8, t174, 32);
						let t176 = x30 * t175;
						x31 = t173 + t176;
						let t177 = splat(48u32);
						let t178 = x31 + t177;
						let t179: R<2> = lo(t178);
						let t180 = x24 + cat_w(t179, Z2);
						x32 = lda_u64(t180, t167);
						let t181 = x26 + splat64(64u64);
						let t182 = ge64(x32, t181);
						let t183 = t167 & t182;
						if any(&t183) {
							t168 = t168 | t183;
						}
						let t184: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t167[r], live[r]), t168[r]), t170[r])));
						if any(&t184) {
							let t185: R<2> = lo(x31);
							let t186 = x24 + cat_w(t185, Z2);
							x33 = lda_u64(t186, t184);
							let t187 = x31 + t6;
							let t188: R<2> = lo(t187);
							let t189 = x24 + cat_w(t188, Z2);
							let t190 = lda_u64(t189, t184);
							let t191 = t190 - x33;
							let t192: R<2>;
							let t193 = bits(&t184);
							if t193.count_ones() <= 2 {
								let t194 = words4(t191);
								let mut t195 = [0u32; 8];
								let mut t196 = t193;
								while t196 != 0 {
									let j = t196.trailing_zeros() as usize;
									t196 &= t196 - 1;
									let t197 = if225c84a66c80da6(l, lid0, splat(u32::MAX), (t194[8 + j] as u64) << 32 | t194[j] as u64);
									t195[j] = t197;
								}
								t192 = regs2(t195);
							} else {
								t192 = i2ffb29e2befef728(l, lid0, t184, t191);
							}
							x34 = t192;
							let t198 = splat(128u32);
							let t199 = x30 * t198;
							let t200 = x9 - t199;
							let t201: R<2>;
							let t202 = bits(&t184);
							if t202.count_ones() <= 2 {
								let t203 = words2(t200);
								let mut t204 = [0u32; 8];
								let mut t205 = t202;
								while t205 != 0 {
									let j = t205.trailing_zeros() as usize;
									t205 &= t205 - 1;
									let t206 = i5448c2ef59dd0f74(l, lid0, splat(u32::MAX), 128u32, t203[j]);
									t204[j] = t206;
								}
								t201 = regs2(t204);
							} else {
								t201 = i3fbb7c903d16894b(l, lid0, t184, t198, t200);
							}
							x35 = t201;
							let t207 = ceq_r(x34, t0);
							let t208 = t184 & t207;
							if any(&t208) {
								t170 = t170 | t208;
							}
							let t209: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t184[r], live[r]), t168[r]), t170[r])));
							if any(&t209) {
								let t210 = ge64(x32, x26);
								let mut t211 = Z2;
								let t212 = t209 & t210;
								let t213 = t209 & !t210;
								{
									t211 = bsl_r(t212, t0, t211);
								}
								{
									let t214 = x26 - x32;
									let (mut t215xl, mut t215xh, mut t215yl, mut t215yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
									vst1q_u32(t215xl.as_mut_ptr().add(0), t214[0]); vst1q_u32(t215xh.as_mut_ptr().add(0), t214[2]); vst1q_u32(t215yl.as_mut_ptr().add(0), x34[0]); vst1q_u32(t215yh.as_mut_ptr().add(0), Z);
									vst1q_u32(t215xl.as_mut_ptr().add(4), t214[1]); vst1q_u32(t215xh.as_mut_ptr().add(4), t214[3]); vst1q_u32(t215yl.as_mut_ptr().add(4), x34[1]); vst1q_u32(t215yh.as_mut_ptr().add(4), Z);
									for j in 0..8 { let q = (((t215xh[j] as u64) << 32 | t215xl[j] as u64) as u64).checked_div(((t215yh[j] as u64) << 32 | t215yl[j] as u64) as u64).unwrap_or(0) as u64; t215xl[j] = q as u32; t215xh[j] = (q >> 32) as u32; }
									let t216: R<2> = R([vld1q_u32(t215xl.as_ptr().add(0)), vld1q_u32(t215xl.as_ptr().add(4))]);
									let t217: R<2> = R([vld1q_u32(t215xh.as_ptr().add(0)), vld1q_u32(t215xh.as_ptr().add(4))]);
									let t218 = cat_w(t216, t217);
									let t219: R<2> = lo(t218);
									t211 = bsl_r(t213, t219, t211);
								}
								x36 = t211;
								let t220 = x26 + splat64(63u64);
								let t221 = t220 - x32;
								let (mut t222xl, mut t222xh, mut t222yl, mut t222yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
								vst1q_u32(t222xl.as_mut_ptr().add(0), t221[0]); vst1q_u32(t222xh.as_mut_ptr().add(0), t221[2]); vst1q_u32(t222yl.as_mut_ptr().add(0), x34[0]); vst1q_u32(t222yh.as_mut_ptr().add(0), Z);
								vst1q_u32(t222xl.as_mut_ptr().add(4), t221[1]); vst1q_u32(t222xh.as_mut_ptr().add(4), t221[3]); vst1q_u32(t222yl.as_mut_ptr().add(4), x34[1]); vst1q_u32(t222yh.as_mut_ptr().add(4), Z);
								for j in 0..8 { let q = (((t222xh[j] as u64) << 32 | t222xl[j] as u64) as u64).checked_div(((t222yh[j] as u64) << 32 | t222yl[j] as u64) as u64).unwrap_or(0) as u64; t222xl[j] = q as u32; t222xh[j] = (q >> 32) as u32; }
								let t223: R<2> = R([vld1q_u32(t222xl.as_ptr().add(0)), vld1q_u32(t222xl.as_ptr().add(4))]);
								let t224: R<2> = R([vld1q_u32(t222xh.as_ptr().add(0)), vld1q_u32(t222xh.as_ptr().add(4))]);
								let t225 = cat_w(t223, t224);
								let t226: R<2> = lo(t225);
								let t227 = t226 + t25;
								let t228: R<2>;
								let t229 = bits(&t209);
								if t229.count_ones() <= 2 {
									let t230 = words2(x35);
									let t231 = words2(t227);
									let mut t232 = [0u32; 8];
									let mut t233 = t229;
									while t233 != 0 {
										let j = t233.trailing_zeros() as usize;
										t233 &= t233 - 1;
										let t234 = i5448c2ef59dd0f74(l, lid0, splat(u32::MAX), t230[j], t231[j]);
										t232[j] = t234;
									}
									t228 = regs2(t232);
								} else {
									t228 = i3fbb7c903d16894b(l, lid0, t209, x35, t227);
								}
								x37 = t228;
								let t235 = x26 + splat64(63u64);
								let t236 = lt64(t235, x32);
								let t237 = t209 & t236;
								{
									x37 = bsl_r(t237, t0, x37);
								}
								x38 = x36;
								let mut t238 = t209;
								loop {
									let t239 = clt_r(x38, x37);
									t238 = t238 & t239;
									if !any(&t238) { break; }
									let t240 = x30 * t198;
									let t241 = t240 + x38;
									let t242 = i8b57ac6c2873228c(l, lid0, t238, x0b, x0i, x3b, x3i, t241);
									x39 = t242 - x33;
									let t243: R<2> = lo(x38);
									let t244: R<2> = lo(x34);
									let t245 = cat_w(t243, Z2) * cat_w(t244, Z2);
									let t246 = x32 + t245;
									let t247: R<4>;
									let t248 = bits(&t238);
									if t248.count_ones() <= 2 {
										let t249 = words4(t246);
										let t250 = words2(x34);
										let t251 = words4(x39);
										let t252 = words2(x6);
										let mut t253 = [0u32; 16];
										let mut t254 = t248;
										while t254 != 0 {
											let j = t254.trailing_zeros() as usize;
											t254 &= t254 - 1;
											let t255 = i07bd4dba42bff4f4(l, lid0, splat(u32::MAX), (t249[8 + j] as u64) << 32 | t249[j] as u64, t250[j], (t251[8 + j] as u64) << 32 | t251[j] as u64, t252[j]);
											let t256: u64 = t255;
											t253[j] = t256 as u32;
											t253[8 + j] = (t256 >> 32) as u32;
										}
										t247 = regs4(t253);
									} else {
										t247 = ib55ed740cc84e7d3(l, lid0, t238, t246, x34, x39, x6);
									}
									let t257 = x15 | t247;
									x15 = bsl_w(t238, t257, x15);
									let t258 = t238 & live;
									let t259 = x38;
									x38 = x38 - t258;
								}
							}
						}
						let t260: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t167[r], live[r]), t168[r])));
						let t261 = x30;
						x30 = x30 - t260;
					}
					res = bsl_w(t135, x15, res);
					live = live & !t135;
				}
				let t262 = t130 & live;
				if any(&t262) {
					let t263 = cgt_r(x8, t0);
					let t264 = t262 & t263;
					if any(&t264) {
						let t265: R<2>;
						let t266 = bits(&t264);
						if t266.count_ones() <= 2 {
							let t267 = words2(x6);
							let t268 = words2(x8);
							let mut t269 = [0u32; 8];
							let mut t270 = t266;
							while t270 != 0 {
								let j = t270.trailing_zeros() as usize;
								t270 &= t270 - 1;
								let t271 = i84708bc6268f454b(l, lid0, splat(u32::MAX), t267[j], t268[j]);
								t269[j] = t271;
							}
							t265 = regs2(t269);
						} else {
							t265 = i22bee5024296f742(l, lid0, t264, x6, x8);
						}
						x40 = t265;
						let t272: R<2>;
						let t273 = bits(&t264);
						if t273.count_ones() <= 2 {
							let t274 = words2(x6);
							let t275 = words2(x8);
							let t276 = words2(x25);
							let mut t277 = [0u32; 8];
							let mut t278 = t273;
							while t278 != 0 {
								let j = t278.trailing_zeros() as usize;
								t278 &= t278 - 1;
								let t279 = i2bdf7f99cbf00074(l, lid0, splat(u32::MAX), t274[j], t275[j], t276[j]);
								t277[j] = t279;
							}
							t272 = regs2(t277);
						} else {
							t272 = i4bc1bbeb77100948(l, lid0, t264, x6, x8, x25);
						}
						x41 = t272;
						let mut t280 = t264;
						loop {
							let t281 = clt_r(x40, x41);
							t280 = t280 & t281;
							if !any(&t280) { break; }
							let t282: R<2> = lo(x40);
							let t283: R<2> = lo(x8);
							let t284 = cat_w(t282, Z2) * cat_w(t283, Z2);
							let t285 = iota(x3i);
							let t286 = ix_on(t280, t285);
							let t287 = ld_u32(x3b.wrapping_add(24u64 as usize) as *const u8, t286, 32);
							let t288 = ix_on(t280, t285);
							let t289 = ld_u32(x3b.wrapping_add(28u64 as usize) as *const u8, t288, 32);
							let t290 = x40 * t289;
							let t291 = t287 + t290;
							let t292: R<2> = lo(t291);
							let t293 = x24 + cat_w(t292, Z2);
							let t294 = lda_u64(t293, t280);
							let t295 = t294 - x12;
							let t296: R<4>;
							let t297 = bits(&t280);
							if t297.count_ones() <= 2 {
								let t298 = words4(t284);
								let t299 = words2(x8);
								let t300 = words4(t295);
								let t301 = words2(x6);
								let mut t302 = [0u32; 16];
								let mut t303 = t297;
								while t303 != 0 {
									let j = t303.trailing_zeros() as usize;
									t303 &= t303 - 1;
									let t304 = i07bd4dba42bff4f4(l, lid0, splat(u32::MAX), (t298[8 + j] as u64) << 32 | t298[j] as u64, t299[j], (t300[8 + j] as u64) << 32 | t300[j] as u64, t301[j]);
									let t305: u64 = t304;
									t302[j] = t305 as u32;
									t302[8 + j] = (t305 >> 32) as u32;
								}
								t296 = regs4(t302);
							} else {
								t296 = ib55ed740cc84e7d3(l, lid0, t280, t284, x8, t295, x6);
							}
							let t306 = x15 | t296;
							x15 = bsl_w(t280, t306, x15);
							let t307 = t280 & live;
							let t308 = x40 + t25;
							let t309 = x40;
							x40 = t308;
						}
					}
					let t310: R<4>;
					let t311 = bits(&t262);
					if t311.count_ones() <= 2 {
						let t312 = words2(x25);
						let t313 = words2(x8);
						let mut t314 = [0u32; 16];
						let mut t315 = t311;
						while t315 != 0 {
							let j = t315.trailing_zeros() as usize;
							t315 &= t315 - 1;
							let t316 = ic5274842bcb4f6c2(l, lid0, splat(u32::MAX), (t312[j] as usize).wrapping_mul(1) as u64, t313[j]);
							let t317: u64 = t316;
							t314[j] = t317 as u32;
							t314[8 + j] = (t317 >> 32) as u32;
						}
						t310 = regs4(t314);
					} else {
						let t318 = cat_w(lo(x25), Z2);
						t310 = i7a07396f215cbf07(l, lid0, t262, t318, x8);
					}
					x42 = t310 * splat64(64u64);
					let t319: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<6>(x6[r])));
					let t320: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<26>(x6[r])));
					x43 = cat_w(t319, t320);
					let t321 = x43 + splat64(64u64);
					let t322 = ge64(x42, t321);
					let t323 = t262 & t322;
					{
						res = bsl_w(t323, x15, res);
						live = live & !t323;
					}
					let t324 = t262 & live;
					if any(&t324) {
						let t325 = lt64(x42, x43);
						let mut t326 = Z2;
						let t327 = t324 & t325;
						let t328 = t324 & !t325;
						{
							let t329 = x43 - x42;
							let (mut t330xl, mut t330xh, mut t330yl, mut t330yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
							vst1q_u32(t330xl.as_mut_ptr().add(0), t329[0]); vst1q_u32(t330xh.as_mut_ptr().add(0), t329[2]); vst1q_u32(t330yl.as_mut_ptr().add(0), x10[0]); vst1q_u32(t330yh.as_mut_ptr().add(0), Z);
							vst1q_u32(t330xl.as_mut_ptr().add(4), t329[1]); vst1q_u32(t330xh.as_mut_ptr().add(4), t329[3]); vst1q_u32(t330yl.as_mut_ptr().add(4), x10[1]); vst1q_u32(t330yh.as_mut_ptr().add(4), Z);
							for j in 0..8 { let q = (((t330xh[j] as u64) << 32 | t330xl[j] as u64) as u64).checked_div(((t330yh[j] as u64) << 32 | t330yl[j] as u64) as u64).unwrap_or(0) as u64; t330xl[j] = q as u32; t330xh[j] = (q >> 32) as u32; }
							let t331: R<2> = R([vld1q_u32(t330xl.as_ptr().add(0)), vld1q_u32(t330xl.as_ptr().add(4))]);
							let t332: R<2> = R([vld1q_u32(t330xh.as_ptr().add(0)), vld1q_u32(t330xh.as_ptr().add(4))]);
							let t333 = cat_w(t331, t332);
							let t334: R<2> = lo(t333);
							t326 = bsl_r(t327, t334, t326);
						}
						{
							t326 = bsl_r(t328, t0, t326);
						}
						x44 = t326;
						let t335 = x43 + splat64(63u64);
						let t336 = t335 - x42;
						let (mut t337xl, mut t337xh, mut t337yl, mut t337yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
						vst1q_u32(t337xl.as_mut_ptr().add(0), t336[0]); vst1q_u32(t337xh.as_mut_ptr().add(0), t336[2]); vst1q_u32(t337yl.as_mut_ptr().add(0), x10[0]); vst1q_u32(t337yh.as_mut_ptr().add(0), Z);
						vst1q_u32(t337xl.as_mut_ptr().add(4), t336[1]); vst1q_u32(t337xh.as_mut_ptr().add(4), t336[3]); vst1q_u32(t337yl.as_mut_ptr().add(4), x10[1]); vst1q_u32(t337yh.as_mut_ptr().add(4), Z);
						for j in 0..8 { let q = (((t337xh[j] as u64) << 32 | t337xl[j] as u64) as u64).checked_div(((t337yh[j] as u64) << 32 | t337yl[j] as u64) as u64).unwrap_or(0) as u64; t337xl[j] = q as u32; t337xh[j] = (q >> 32) as u32; }
						let t338: R<2> = R([vld1q_u32(t337xl.as_ptr().add(0)), vld1q_u32(t337xl.as_ptr().add(4))]);
						let t339: R<2> = R([vld1q_u32(t337xh.as_ptr().add(0)), vld1q_u32(t337xh.as_ptr().add(4))]);
						let t340 = cat_w(t338, t339);
						let t341: R<2> = lo(t340);
						let t342 = t341 + t25;
						let t343: R<2>;
						let t344 = bits(&t324);
						if t344.count_ones() <= 2 {
							let t345 = words2(x25);
							let t346 = words2(t342);
							let mut t347 = [0u32; 8];
							let mut t348 = t344;
							while t348 != 0 {
								let j = t348.trailing_zeros() as usize;
								t348 &= t348 - 1;
								let t349 = i5448c2ef59dd0f74(l, lid0, splat(u32::MAX), t345[j], t346[j]);
								t347[j] = t349;
							}
							t343 = regs2(t347);
						} else {
							t343 = i3fbb7c903d16894b(l, lid0, t324, x25, t342);
						}
						x45 = t343;
						x46 = x44;
						let mut t350 = t324;
						loop {
							let t351 = clt_r(x46, x45);
							t350 = t350 & t351;
							if !any(&t350) { break; }
							let t352 = iota(x3i);
							let t353 = ix_on(t350, t352);
							let t354 = ld_u32(x3b.wrapping_add(24u64 as usize) as *const u8, t353, 32);
							let t355 = ix_on(t350, t352);
							let t356 = ld_u32(x3b.wrapping_add(28u64 as usize) as *const u8, t355, 32);
							let t357 = x46 * t356;
							x47 = t354 + t357;
							let t358 = x47 + t6;
							let t359: R<2> = lo(t358);
							let t360 = x24 + cat_w(t359, Z2);
							let t361 = lda_u64(t360, t350);
							let t362: R<2> = lo(x47);
							let t363 = x24 + cat_w(t362, Z2);
							let t364 = lda_u64(t363, t350);
							let t365 = t361 - t364;
							let t366: R<2>;
							let t367 = bits(&t350);
							if t367.count_ones() <= 2 {
								let t368 = words4(t365);
								let mut t369 = [0u32; 8];
								let mut t370 = t367;
								while t370 != 0 {
									let j = t370.trailing_zeros() as usize;
									t370 &= t370 - 1;
									let t371 = if225c84a66c80da6(l, lid0, splat(u32::MAX), (t368[8 + j] as u64) << 32 | t368[j] as u64);
									t369[j] = t371;
								}
								t366 = regs2(t369);
							} else {
								t366 = i2ffb29e2befef728(l, lid0, t350, t365);
							}
							x48 = t366;
							let t372 = splat(48u32);
							let t373 = x47 + t372;
							let t374: R<2> = lo(t373);
							let t375 = x24 + cat_w(t374, Z2);
							let t376 = lda_u64(t375, t350);
							let t377 = shl64(t376, 7u64 as u32);
							let t378: R<2> = lo(x48);
							x49 = t377 | cat_w(t378, Z2);
							let t379: R<2> = lo(x46);
							let t380: R<2> = lo(x10);
							let t381 = cat_w(t379, Z2) * cat_w(t380, Z2);
							let t382 = x42 + t381;
							let t383: R<4>;
							let t384 = bits(&t350);
							if t384.count_ones() <= 2 {
								let t385 = words4(t382);
								let t386 = words2(x10);
								let t387 = words4(x49);
								let t388 = words2(x6);
								let mut t389 = [0u32; 16];
								let mut t390 = t384;
								while t390 != 0 {
									let j = t390.trailing_zeros() as usize;
									t390 &= t390 - 1;
									let t391 = i07bd4dba42bff4f4(l, lid0, splat(u32::MAX), (t385[8 + j] as u64) << 32 | t385[j] as u64, t386[j], (t387[8 + j] as u64) << 32 | t387[j] as u64, t388[j]);
									let t392: u64 = t391;
									t389[j] = t392 as u32;
									t389[8 + j] = (t392 >> 32) as u32;
								}
								t383 = regs4(t389);
							} else {
								t383 = ib55ed740cc84e7d3(l, lid0, t350, t382, x10, x49, x6);
							}
							let t393 = x15 | t383;
							x15 = bsl_w(t350, t393, x15);
							let t394 = t350 & live;
							let t395 = x46 + t25;
							let t396 = x46;
							x46 = t395;
						}
						res = bsl_w(t324, x15, res);
						live = live & !t324;
					}
				}
			}
			if any(&live) {
				let t397 = splat(5u32);
				let t398 = ceq_r(x7, t397);
				let t399 = live & t398;
				if any(&t399) {
					let t400 = iota(x0i);
					let t401 = ix_on(t399, t400);
					let t402 = ld_u64(x0b.wrapping_add(240u64 as usize) as *const u8, t401, 352);
					let t403 = ix_on(t399, t400);
					let t404 = ld_u32(x0b.wrapping_add(240u64 as usize).wrapping_add(56u64 as usize) as *const u8, t403, 352);
					let t405: R<2> = lo(t404);
					let t406 = t402 + cat_w(t405, Z2);
					let t407 = t6 * x5;
					let t408 = ix_on(t399, t400);
					let t409 = ld_u32(x0b.wrapping_add(240u64 as usize).wrapping_add(64u64 as usize) as *const u8, t408, 352);
					let t410 = t407 * t409;
					let t411: R<2> = lo(t410);
					x50 = t406 + cat_w(t411, Z2);
					let t412 = addrs_w(x50, t399);
					let t413 = ceq_r(x4, t25);
					let t414 = t399 & t413;
					if any(&t414) {
						let t415: R<2>;
						let t416 = bits(&t414);
						if t416.count_ones() <= 2 {
							let t417 = words2(x6);
							let t418 = words2(x8);
							let mut t419 = [0u32; 8];
							let mut t420 = t416;
							while t420 != 0 {
								let j = t420.trailing_zeros() as usize;
								t420 &= t420 - 1;
								let t421 = i84708bc6268f454b(l, lid0, splat(u32::MAX), t417[j], t418[j]);
								t419[j] = t421;
							}
							t415 = regs2(t419);
						} else {
							t415 = i22bee5024296f742(l, lid0, t414, x6, x8);
						}
						x51 = t415;
						let t422: R<2>;
						let t423 = bits(&t414);
						if t423.count_ones() <= 2 {
							let t424 = words2(x6);
							let t425 = words2(x8);
							let t426 = words2(x11);
							let mut t427 = [0u32; 8];
							let mut t428 = t423;
							while t428 != 0 {
								let j = t428.trailing_zeros() as usize;
								t428 &= t428 - 1;
								let t429 = i2bdf7f99cbf00074(l, lid0, splat(u32::MAX), t424[j], t425[j], t426[j]);
								t427[j] = t429;
							}
							t422 = regs2(t427);
						} else {
							t422 = i4bc1bbeb77100948(l, lid0, t414, x6, x8, x11);
						}
						x52 = t422;
						let mut t430 = t414;
						loop {
							let t431 = clt_r(x51, x52);
							t430 = t430 & t431;
							if !any(&t430) { break; }
							let t432: R<2> = lo(x51);
							let t433: R<2> = lo(x8);
							let t434 = cat_w(t432, Z2) * cat_w(t433, Z2);
							let t435 = t6 * x51;
							let t436: R<2> = lo(t435);
							let t437 = x50 + cat_w(t436, Z2);
							let t438 = lda_u64(t437, t430);
							let t439 = t438 - x12;
							let t440: R<4>;
							let t441 = bits(&t430);
							if t441.count_ones() <= 2 {
								let t442 = words4(t434);
								let t443 = words2(x8);
								let t444 = words4(t439);
								let t445 = words2(x6);
								let mut t446 = [0u32; 16];
								let mut t447 = t441;
								while t447 != 0 {
									let j = t447.trailing_zeros() as usize;
									t447 &= t447 - 1;
									let t448 = i07bd4dba42bff4f4(l, lid0, splat(u32::MAX), (t442[8 + j] as u64) << 32 | t442[j] as u64, t443[j], (t444[8 + j] as u64) << 32 | t444[j] as u64, t445[j]);
									let t449: u64 = t448;
									t446[j] = t449 as u32;
									t446[8 + j] = (t449 >> 32) as u32;
								}
								t440 = regs4(t446);
							} else {
								t440 = ib55ed740cc84e7d3(l, lid0, t430, t434, x8, t439, x6);
							}
							let t450 = x15 | t440;
							x15 = bsl_w(t430, t450, x15);
							let t451 = t430 & live;
							let t452 = x51 + t25;
							let t453 = x51;
							x51 = t452;
						}
						res = bsl_w(t414, x15, res);
						live = live & !t414;
					}
					let t454 = t399 & live;
					if any(&t454) {
						let t455: R<2>;
						let t456 = bits(&t454);
						if t456.count_ones() <= 2 {
							let t457 = words2(x6);
							let t458 = words2(x10);
							let mut t459 = [0u32; 8];
							let mut t460 = t456;
							while t460 != 0 {
								let j = t460.trailing_zeros() as usize;
								t460 &= t460 - 1;
								let t461 = i84708bc6268f454b(l, lid0, splat(u32::MAX), t457[j], t458[j]);
								t459[j] = t461;
							}
							t455 = regs2(t459);
						} else {
							t455 = i22bee5024296f742(l, lid0, t454, x6, x10);
						}
						x53 = t455;
						let t462: R<2>;
						let t463 = bits(&t454);
						if t463.count_ones() <= 2 {
							let t464 = words2(x6);
							let t465 = words2(x10);
							let t466 = words2(x9);
							let mut t467 = [0u32; 8];
							let mut t468 = t463;
							while t468 != 0 {
								let j = t468.trailing_zeros() as usize;
								t468 &= t468 - 1;
								let t469 = i2bdf7f99cbf00074(l, lid0, splat(u32::MAX), t464[j], t465[j], t466[j]);
								t467[j] = t469;
							}
							t462 = regs2(t467);
						} else {
							t462 = i4bc1bbeb77100948(l, lid0, t454, x6, x10, x9);
						}
						x54 = t462;
						let mut t470 = t454;
						loop {
							let t471 = clt_r(x53, x54);
							t470 = t470 & t471;
							if !any(&t470) { break; }
							x55 = i8b57ac6c2873228c(l, lid0, t470, x0b, x0i, x3b, x3i, x53);
							x56 = t0;
							x57 = x11;
							let mut t472 = t470;
							loop {
								let t473 = clt_r(x56, x57);
								t472 = t472 & t473;
								if !any(&t472) { break; }
								let t474 = bits(&t472);
								if t474.count_ones() <= 2 {
									let mut t475 = t474;
									while t475 != 0 {
										let j = t475.trailing_zeros() as usize;
										t475 &= t475 - 1;
										let t476 = words4(x50);
										let mut x50_j: *const u8 = ((t476[8 + j] as u64) << 32 | t476[j] as u64) as usize as *const u8;
										let t477 = words4(x55);
										let mut x55_j: i64 = ((t477[8 + j] as u64) << 32 | t477[j] as u64) as i64;
										let t478 = words2(x56);
										let mut x56_j: u32 = t478[j];
										let t479 = words2(x57);
										let mut x57_j: u32 = t479[j];
										let t480 = words2(x58);
										let mut x58_j: u32 = t480[j];
										loop {
											if !(x56_j < x57_j) { break; }
											x58_j = x56_j.wrapping_add(x57_j).checked_div(2u32).unwrap_or(0);
											if (((x50_j.wrapping_add((((8u32).wrapping_mul(x58_j)) as u64) as usize) as *const i64).read_unaligned()) < (x55_j)) {
												x56_j = x58_j.wrapping_add(1u32);
											} else {
												x57_j = x58_j;
											}
										}
										let mut t481 = words2(x56);
										t481[j] = x56_j as u32;
										x56 = regs2(t481);
										let mut t482 = words2(x57);
										t482[j] = x57_j as u32;
										x57 = regs2(t482);
										let mut t483 = words2(x58);
										t483[j] = x58_j as u32;
										x58 = regs2(t483);
									}
									break;
								}
								let t484 = x56 + x57;
								x58 = R(core::array::from_fn(|r| vshlq_u32(t484[r], vdupq_n_s32(-1))));
								let t485 = t6 * x58;
								let t486: R<2> = lo(t485);
								let t487 = x50 + cat_w(t486, Z2);
								let t488 = lda_u64(t487, t472);
								let t489 = lt64s(t488, x55);
								let t490 = t472 & t489;
								{
									let t491 = x58 + t25;
									x56 = bsl_r(t490, t491, x56);
								}
								let t492 = t472 & !t489;
								{
									x57 = bsl_r(t492, x58, x57);
								}
							}
							let t493: R<2> = lo(x53);
							let t494: R<2> = lo(x10);
							let t495 = cat_w(t493, Z2) * cat_w(t494, Z2);
							let t496: R<4>;
							let t497 = bits(&t470);
							if t497.count_ones() <= 2 {
								let t498 = words4(t495);
								let t499 = words2(x10);
								let t500 = words2(x56);
								let t501 = words2(x6);
								let mut t502 = [0u32; 16];
								let mut t503 = t497;
								while t503 != 0 {
									let j = t503.trailing_zeros() as usize;
									t503 &= t503 - 1;
									let t504 = i07bd4dba42bff4f4(l, lid0, splat(u32::MAX), (t498[8 + j] as u64) << 32 | t498[j] as u64, t499[j], (t500[j] as usize).wrapping_mul(1) as u64, t501[j]);
									let t505: u64 = t504;
									t502[j] = t505 as u32;
									t502[8 + j] = (t505 >> 32) as u32;
								}
								t496 = regs4(t502);
							} else {
								let t506 = cat_w(lo(x56), Z2);
								t496 = ib55ed740cc84e7d3(l, lid0, t470, t495, x10, t506, x6);
							}
							let t507 = x15 | t496;
							x15 = bsl_w(t470, t507, x15);
							let t508 = t470 & live;
							let t509 = x53 + t25;
							let t510 = x53;
							x53 = t509;
						}
						res = bsl_w(t454, x15, res);
						live = live & !t454;
					}
				}
				if any(&live) {
					res = bsl_w(live, t24, res);
					live = live & !live;
				}
			}
		}
	}
	res
}

/// `clif_tape_number`.
pub(super) unsafe fn i471cda8025804560(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<4>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x1 + splat64((12u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t1 = lda_u32(t0, live);
	let t2 = splat(17u32);
	let t3 = ceq_r(t1, t2);
	let t4 = live & t3;
	if any(&t4) {
		let t5: R<2>;
		let t6 = bits(&t4);
		if t6.count_ones() <= 2 {
			let t7 = words4(x0);
			let t8 = words4(x1);
			let t9 = words4(x2);
			let t10 = words2(x3);
			let mut t11 = [0u32; 8];
			let mut t12 = t6;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = i5ec284a1ebd865dc(l, lid0, splat(u32::MAX), ((t7[8 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, ((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j]);
				t11[j] = vgetq_lane_u32::<0>(t13[0]);
			}
			t5 = regs2(t11);
		} else {
			t5 = i70639f1bb63d1633(l, lid0, t4, x0, x1, x2, x3);
		}
		res = bsl_r(t4, t5, res);
		live = live & !t4;
	}
	if any(&live) {
		let t14: R<2>;
		let t15 = bits(&live);
		if t15.count_ones() <= 2 {
			let t16 = words4(x0);
			let t17 = words4(x1);
			let t18 = words4(x2);
			let t19 = words2(x3);
			let mut t20 = [0u32; 8];
			let mut t21 = t15;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = i8d7d4e3c6545f774(l, lid0, splat(u32::MAX), ((t16[8 + j] as u64) << 32 | t16[j] as u64) as usize as *const u8, ((t17[8 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8, ((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j]);
				t20[j] = t22;
			}
			t14 = regs2(t20);
		} else {
			t14 = i3eaf9d207b7899e4(l, lid0, live, x0, x1, x2, x3);
		}
		res = bsl_r(live, t14, res);
		live = live & !live;
	}
	res
}

/// `rr_view`.
pub(super) unsafe fn i471ef6581ffa5f87(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u64, x2: *const u8) {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x3 = 0u32;
	loop {
		if !(x3 < 34u32) { break; }
		(x2.wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(0u32);
		let t0 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	let t1 = i020a41f1fc91f3cf(l, lid0, live, x0, 24u64);
	(x2.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t1);
	(x2.wrapping_add(19u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(255u32);
	(x2.wrapping_add(20u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(14641u32);
	let t2 = i020a41f1fc91f3cf(l, lid0, live, x0, 16u64);
	(x2.wrapping_add(23u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t2);
	let t3 = i020a41f1fc91f3cf(l, lid0, live, x0, 12u64);
	(x2.wrapping_add(25u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t3.wrapping_add(1u32));
	let t4 = i020a41f1fc91f3cf(l, lid0, live, x0, 0u64);
	let mut t5: bool = t4 == 1414548820u32;
	if t5 {
		let t6 = i020a41f1fc91f3cf(l, lid0, live, x0, 4u64);
		t5 = t6 == 927092801u32;
	}
	if t5 {
		let t7 = i020a41f1fc91f3cf(l, lid0, live, x0, 60u64);
		x5 = (t7 == 1u32) as u32;
		(x2.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(17u32);
		let t8 = i020a41f1fc91f3cf(l, lid0, live, x0, 32u64);
		(x2.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t8);
		let t9 = i020a41f1fc91f3cf(l, lid0, live, x0, 36u64);
		(x2.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t9);
		let t10 = i020a41f1fc91f3cf(l, lid0, live, x0, 56u64);
		(x2.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t10);
		let t11 = i020a41f1fc91f3cf(l, lid0, live, x0, 60u64);
		(x2.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t11);
		let t12 = i020a41f1fc91f3cf(l, lid0, live, x0, 64u64);
		(x2.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t12);
		let t13: u32;
		if ((x5) != 0) {
			t13 = 12u32;
		} else {
			t13 = 15u32;
		}
		(x2.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t13);
		let t14: u32;
		if ((x5) != 0) {
			t14 = 2863311531u32;
		} else {
			t14 = 2290649225u32;
		}
		(x2.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t14);
		let t15 = i020a41f1fc91f3cf(l, lid0, live, x0, 40u64);
		(x2.wrapping_add(24u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t15);
		x4 = i020a41f1fc91f3cf(l, lid0, live, x0, 48u64);
	} else {
		x6 = (x0.wrapping_add(36usize) as *const u8).read_unaligned() as u32;
		x7 = (x0.wrapping_add(37usize) as *const u8).read_unaligned() as u32;
		x8 = (x0.wrapping_add(38usize) as *const u8).read_unaligned() as u32;
		x9 = ((x6 | x7.wrapping_shl(4u32 as u32)) | x8.wrapping_shl(8u32 as u32)) | ((x0.wrapping_add(10usize) as *const u8).read_unaligned() as u32).wrapping_shl(12u32 as u32);
		x10 = 0u32;
		loop {
			if !(x10 < 4u32) { break; }
			x9 = x9 | ((x0.wrapping_add((32u32.wrapping_add(x10) as u64) as usize) as *const u8).read_unaligned() as u32).wrapping_shl(16u32.wrapping_add(4u32.wrapping_mul(x10)) as u32);
			let t16 = x10;
			x10 = x10.wrapping_add(1u32);
		}
		(x2.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(16u32);
		(x2.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x9);
		let t17 = i020a41f1fc91f3cf(l, lid0, live, x0, 44u64);
		(x2.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t17);
		(x2.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
		(x2.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32.wrapping_add(x6));
		(x2.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32.wrapping_add(x6).wrapping_add(x7));
		(x2.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32.wrapping_add(x6).wrapping_add(x7).wrapping_add(x8));
		let t18 = i020a41f1fc91f3cf(l, lid0, live, x0, 40u64);
		(x2.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t18);
		x11 = 0u32;
		loop {
			if !(x11 < 8u32) { break; }
			let t19 = i020a41f1fc91f3cf(l, lid0, live, x0, 48u32.wrapping_add(4u32.wrapping_mul(x11)) as u64);
			(x2.wrapping_add((11u32.wrapping_add(x11) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t19);
			let t20 = x11;
			x11 = x11.wrapping_add(1u32);
		}
		let t21 = i020a41f1fc91f3cf(l, lid0, live, x0, 80u64);
		(x2.wrapping_add(24u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t21);
		x4 = i020a41f1fc91f3cf(l, lid0, live, x0, 84u64);
	}
	let t22: u32;
	if ((x1) > (((x4) as u64))) {
		t22 = x4.wrapping_add(7u32).checked_div(8u32).unwrap_or(0).wrapping_mul(8u32);
	} else {
		t22 = 0u32;
	}
	(x2.wrapping_add(30u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t22);
}

/// `src_diff`.
pub(super) unsafe fn i474c8a11cdb3328b(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(176usize) as *const *const u8).read_unaligned();
	let [mut x2, mut x3, mut x4_44, mut x4_64] = [Z2; 4];
	let mut x4_0 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	if ((a0) != (((0u64) as u64 as usize as *const u8))) {
		let t0 = i529b6981f76f2f69(l, lid0, live, a0, x1);
		res = splat(t0 as u32);
		return res;
	}
	let t1 = splat(x1);
	let t2 = i4f71afdfb0b6ac8c(l, lid0, live, x0, t1, &mut x2, &mut x3);
	let t3 = iota(0u32);
	let t4 = ix_on(live, t3);
	x4_0 = ld_u64((t2.as_ptr() as *const u8) as *const u8, t4, 80);
	let t5 = addrs_w(x4_0, live);
	let t6 = ix_on(live, t3);
	x4_44 = ld_u32((t2.as_ptr() as *const u8).wrapping_add(44) as *const u8, t6, 80);
	let t7 = ix_on(live, t3);
	let t8 = ld_u8((t2.as_ptr() as *const u8).wrapping_add(64) as *const u8, t7, 80);
	x4_64 = tst_r(t8, t8);
	let mut t9 = Z2;
	let t10 = live & x3;
	let t11 = live & !x3;
	{
		let t12 = splat((-1i32) as u32);
		t9 = bsl_r(t10, t12, t9);
	}
	if any(&t11) {
		let mut t13 = Z2;
		let t14 = t11 & x4_64;
		let t15 = t11 & !x4_64;
		if any(&t14) {
			let t16 = x2 - x4_44;
			let t17: R<2>;
			let t18 = bits(&t14);
			if t18.count_ones() <= 2 {
				let t19 = words4(x4_0);
				let t20 = words2(t16);
				let mut t21 = [0u32; 8];
				let mut t22 = t18;
				while t22 != 0 {
					let j = t22.trailing_zeros() as usize;
					t22 &= t22 - 1;
					let t23 = i529b6981f76f2f69(l, lid0, splat(u32::MAX), ((t19[8 + j] as u64) << 32 | t19[j] as u64) as usize as *const u8, t20[j]);
					t21[j] = t23 as u32;
				}
				t17 = regs2(t21);
			} else {
				t17 = i3a9a1e2bf6fa96be(l, lid0, t14, x4_0, t16);
			}
			t13 = bsl_r(t14, t17, t13);
		}
		{
			let t24 = splat(1i32 as u32);
			t13 = bsl_r(t15, t24, t13);
		}
		t9 = bsl_r(t11, t13, t9);
	}
	res = t9;
	return res;
}

/// `layer_part_of`.
pub(super) unsafe fn i474ec8bca84a22d1(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(60u64 as usize) as *const u8, t1, 80);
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
		let t10 = ld_u32(x0b.wrapping_add(60u64 as usize) as *const u8, t9, 80);
		let t11 = ib124984319f09d93(l, lid0, t7, x0b, x0i, x1, t10);
		t5 = bsl_w(t7, t11, t5);
	}
	res = t5;
	return res;
}

/// `ic_lower_bound`.
pub(super) unsafe fn i47ada9de22539ade(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>) -> R<2> {
	let [mut x2, mut x3, mut x4] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	x2 = Z2;
	x3 = ia91eaf7b013fae08(l, lid0, live, x0);
	let mut t0 = live;
	loop {
		let t1 = clt_r(x2, x3);
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let t2 = x2 + x3;
		x4 = R(core::array::from_fn(|r| vshlq_u32(t2[r], vdupq_n_s32(-1))));
		let t3: R<4>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let t5 = words4(x0);
			let t6 = words2(x4);
			let mut t7 = [0u32; 16];
			let mut t8 = t4;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i858d8ff0e83197a8(l, lid0, splat(u32::MAX), ((t5[8 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, t6[j]);
				let t10: u64 = t9 as u64;
				t7[j] = t10 as u32;
				t7[8 + j] = (t10 >> 32) as u32;
			}
			t3 = regs4(t7);
		} else {
			t3 = i9429ea1a8ac414d9(l, lid0, t0, x0, x4);
		}
		let t11 = lt64s(t3, x1);
		let t12 = t0 & t11;
		{
			let t13 = splat(1u32);
			let t14 = x4 + t13;
			x2 = bsl_r(t12, t14, x2);
		}
		let t15 = t0 & !t11;
		{
			x3 = bsl_r(t15, x4, x3);
		}
	}
	res = x2;
	return res;
}

/// `layer_part_of`.
pub(super) unsafe fn i47d2db660b15c875(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(60u64 as usize) as *const u8, t1, 352);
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
		let t10 = ld_u32(x0b.wrapping_add(60u64 as usize) as *const u8, t9, 352);
		let t11 = ie8e3c64f64f3d5a7(l, lid0, t7, x0b, x0i, x1, t10);
		t5 = bsl_w(t7, t11, t5);
	}
	res = t5;
	return res;
}

/// `ix_ordered`.
#[inline]
pub(super) unsafe fn i484e05a42db164fa(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let t0 = i7742afe5b101574c(l, lid0, live, x0, x1, x2);
	res = (x0.wrapping_add((t0.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() != 0u32;
	return res;
}

/// `clif_f16_columns`.
#[inline]
pub(super) unsafe fn i487a613be041c5cf(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = i58194cdf5b930c13(l, lid0, live, x0, x1, x2, 20u32.wrapping_add(4u32.wrapping_mul(x3)));
	return res;
}

/// `merge_passes_more`.
pub(super) unsafe fn i48d26dccfdf0cdd6(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> bool {
	let mut x8: *const u8 = core::ptr::null();
	let mut x7_0: *const u8 = core::ptr::null();
	let mut x6_204: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	let t0 = ie27c81ffc5e4013b(l, lid0, splat(u32::MAX), x0, x1, x2, 0i32 != 0);
	x6_204 = (t0.as_ptr().wrapping_add(204) as *const u32).read_unaligned();
	let t1 = if229e26828adcf7e(l, lid0, splat(u32::MAX), x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, splat(u32::MAX), t1, x6_204);
	x7_0 = (t2.as_ptr() as *const *const u8).read_unaligned();
	x8 = if229e26828adcf7e(l, lid0, splat(u32::MAX), x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i0ae9de9c8bf4cb17(l, lid0, x7_0, 12u32, x6_204);
	return res;
}

/// `parts_put`.
#[inline]
pub(super) unsafe fn i48e67b186993ebd1(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: i64) {
	let mut live = k;
	if !any(&live) { return; }
	(x0.wrapping_add((336u32.wrapping_add(8u32.wrapping_mul(x1)) as u64) as usize) as *mut i64).write_unaligned(x2);
}

/// `i128_bottom`.
pub(super) unsafe fn i49603c8a2b0ca8f2(l: &Launch, lid0: u32, k: R<2>) -> [u8; 16] {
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

/// `drop_parts_drop_items_n`.
#[inline]
pub(super) unsafe fn i49c70e310a844c8d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `seq_line`.
pub(super) unsafe fn i49fcddcd193505a4(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: R<2>) -> [[u8; 32]; 8] {
	let mut x4_28: u32 = 0;
	let [mut x4_0, mut x4_4, mut x4_8, mut x4_12, mut x4_16, mut x4_20, mut x4_24] = [Z2; 7];
	let mut live = k;
	let mut res: [[u8; 32]; 8] = [[0u8; 32]; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(68u64 as usize) as *const u8, t1, 352);
	let t3 = clt_r(x1, t2);
	let mut t4 = Z2;
	let t5 = live & t3;
	let t6 = live & !t3;
	{
		let t7 = Z2;
		t4 = bsl_r(t5, t7, t4);
	}
	if any(&t6) {
		let t8 = ix_on(t6, t0);
		let t9 = ld_u32(x0b.wrapping_add(68u64 as usize) as *const u8, t8, 352);
		let t10 = ix_on(t6, t0);
		let t11 = ld_u32(x0b.wrapping_add(80u64 as usize) as *const u8, t10, 352);
		let t12 = t9 + t11;
		let t13 = clt_r(x1, t12);
		let mut t14 = Z2;
		let t15 = t6 & t13;
		let t16 = t6 & !t13;
		{
			let t17 = splat(1u32);
			t14 = bsl_r(t15, t17, t14);
		}
		{
			let t18 = splat(2u32);
			t14 = bsl_r(t16, t18, t14);
		}
		t4 = bsl_r(t6, t14, t4);
	}
	x4_0 = t4;
	x4_4 = x1;
	x4_8 = x2;
	let t19 = ix_on(live, t0);
	let t20 = ld_u32(x0b.wrapping_add(68u64 as usize) as *const u8, t19, 352);
	let t21 = clt_r(x1, t20);
	let mut t22 = Z2;
	let t23 = live & t21;
	let t24 = live & !t21;
	{
		let t25 = Z2;
		t22 = bsl_r(t23, t25, t22);
	}
	if any(&t24) {
		let t26 = ix_on(t24, t0);
		let t27 = ld_u32(x0b.wrapping_add(68u64 as usize) as *const u8, t26, 352);
		let t28 = ix_on(t24, t0);
		let t29 = ld_u32(x0b.wrapping_add(80u64 as usize) as *const u8, t28, 352);
		let t30 = t27 + t29;
		let t31 = clt_r(x1, t30);
		let mut t32 = Z2;
		let t33 = t24 & t31;
		let t34 = t24 & !t31;
		if any(&t33) {
			let t35 = ix_on(t33, t0);
			let t36 = ld_u32(x0b.wrapping_add(68u64 as usize) as *const u8, t35, 352);
			let t37 = x1 - t36;
			t32 = bsl_r(t33, t37, t32);
		}
		if any(&t34) {
			let t38 = ix_on(t34, t0);
			let t39 = ld_u32(x0b.wrapping_add(68u64 as usize) as *const u8, t38, 352);
			let t40 = x1 - t39;
			let t41 = ix_on(t34, t0);
			let t42 = ld_u32(x0b.wrapping_add(80u64 as usize) as *const u8, t41, 352);
			let t43 = t40 - t42;
			t32 = bsl_r(t34, t43, t32);
		}
		t22 = bsl_r(t24, t32, t22);
	}
	x4_12 = t22;
	let t44 = ix_on(live, t0);
	let t45 = ld_u32(x0b.wrapping_add(72u64 as usize) as *const u8, t44, 352);
	let t46 = splat(2u32);
	let t47 = ceq_r(t45, t46);
	let mut t48 = Z2;
	let t49 = live & t47;
	let t50 = live & !t47;
	{
		let t51: R<2> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vdupq_n_s32((12u32 & 31) as i32))));
		t48 = bsl_r(t49, t51, t48);
	}
	{
		let t52 = Z2;
		t48 = bsl_r(t50, t52, t48);
	}
	x4_16 = t48;
	let t53 = ix_on(live, t0);
	let t54 = ld_u32(x0b.wrapping_add(72u64 as usize) as *const u8, t53, 352);
	let t55 = ceq_r(t54, t46);
	let mut t56 = Z2;
	let t57 = live & t55;
	let t58 = live & !t55;
	if any(&t57) {
		let t59 = ix_on(t57, t0);
		let t60 = ld_u32(x0b.wrapping_add(64u64 as usize) as *const u8, t59, 352);
		let t61 = t60 - x4_16;
		let t62: R<2>;
		let t63 = bits(&t57);
		if t63.count_ones() <= 2 {
			let t64 = words2(t61);
			let mut t65 = [0u32; 8];
			let mut t66 = t63;
			while t66 != 0 {
				let j = t66.trailing_zeros() as usize;
				t66 &= t66 - 1;
				let t67 = i5448c2ef59dd0f74(l, lid0, splat(u32::MAX), 4096u32, t64[j]);
				t65[j] = t67;
			}
			t62 = regs2(t65);
		} else {
			let t68 = splat(4096u32);
			t62 = i3fbb7c903d16894b(l, lid0, t57, t68, t61);
		}
		t56 = bsl_r(t57, t62, t56);
	}
	if any(&t58) {
		let t69 = ix_on(t58, t0);
		let t70 = ld_u32(x0b.wrapping_add(64u64 as usize) as *const u8, t69, 352);
		t56 = bsl_r(t58, t70, t56);
	}
	x4_20 = t56;
	let t71: R<2> = R(core::array::from_fn(|r| vshlq_u32(x4_16[r], vdupq_n_s32(-7))));
	x4_24 = if46a8fb1a4aa21ee(l, lid0, live, x0b, x0i, x1, t71, x2);
	x4_28 = 384u32;
	let mut t72 = [[0u8; 32]; 8];
	let t73 = words2(x4_0);
	let t74 = words2(x4_4);
	let t75 = words2(x4_8);
	let t76 = words2(x4_12);
	let t77 = words2(x4_16);
	let t78 = words2(x4_20);
	let t79 = words2(x4_24);
	for j in 0..8 { (t72[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t73[j]); (t72[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t74[j]); (t72[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t75[j]); (t72[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t76[j]); (t72[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t77[j]); (t72[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t78[j]); (t72[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t79[j]); (t72[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x4_28); }
	for j in 0..8 { { res[j] = (((t72.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
	return res;
}

/// `wv_xwalk`.
pub(super) unsafe fn i4a2f137ce944ef74(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: bool, x3: R<4>, x4: R<2>) -> R<2> {
	let mut x14: u32 = 0;
	let mut x28: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x37: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x15, mut x16, mut x17, mut x18, mut x20, mut x21, mut x22, mut x23, mut x24, mut x25, mut x26, mut x27, mut x29, mut x30, mut x31, mut x32, mut x35, mut x36] = [Z2; 27];
	let mut x19 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t1, 256);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t3, 256);
	let t5 = id903ea0259d66032(l, lid0, live, t4, x1);
	x5 = i1a46d011370c78c3(l, lid0, live, t2, t5);
	let t6 = Z2;
	x6 = t6;
	let t7 = splat(4294967295u32);
	let t8 = ceq_r(x5, t7);
	let t9 = live & t8;
	{
		res = bsl_r(t9, t6, res);
		live = live & !t9;
	}
	if any(&live) {
		let t10 = ix_on(live, t0);
		let t11 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t10, 256);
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
				let t18 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), ((t14[8 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j]);
				t16[j] = t18;
			}
			t12 = regs2(t16);
		} else {
			t12 = i781c451ddbdf025e(l, lid0, live, t11, x1);
		}
		let t19 = splat(2u32);
		let t20 = cne_r(t12, t19);
		let t21 = live & t20;
		if any(&t21) {
			let t22 = ix_on(t21, t0);
			let t23 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t22, 256);
			let t24: R<2>;
			let t25 = bits(&t21);
			if t25.count_ones() <= 2 {
				let t26 = words4(t23);
				let t27 = words2(x1);
				let mut t28 = [0u32; 8];
				let mut t29 = t25;
				while t29 != 0 {
					let j = t29.trailing_zeros() as usize;
					t29 &= t29 - 1;
					let t30 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), ((t26[8 + j] as u64) << 32 | t26[j] as u64) as usize as *const u8, t27[j]);
					t28[j] = t30;
				}
				t24 = regs2(t28);
			} else {
				t24 = i781c451ddbdf025e(l, lid0, t21, t23, x1);
			}
			let t31 = ix_on(t21, t0);
			let t32 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t31, 256);
			let t33 = ix_on(t21, t0);
			let t34 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t33, 256);
			let t35 = ix_on(t21, t0);
			let t36 = ld_u32(x0b.wrapping_add(200u64 as usize) as *const u8, t35, 256);
			let t37: R<2>;
			let t38 = bits(&t21);
			if t38.count_ones() <= 2 {
				let t39 = words4(t34);
				let t40 = words2(t36);
				let mut t41 = [0u32; 8];
				let mut t42 = t38;
				while t42 != 0 {
					let j = t42.trailing_zeros() as usize;
					t42 &= t42 - 1;
					let t43 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), ((t39[8 + j] as u64) << 32 | t39[j] as u64) as usize as *const u8, t40[j], 2u32);
					t41[j] = t43;
				}
				t37 = regs2(t41);
			} else {
				t37 = i3440cf059c1b5924(l, lid0, t21, t34, t36, t19);
			}
			let t44: R<2> = lo(t37);
			let t45 = t32 + cat_w(t44, Z2);
			let t46 = lda_u32(t45, t21);
			let t47: R<2>;
			let t48 = bits(&t21);
			if t48.count_ones() <= 2 {
				let t49 = words2(x5);
				let t50 = words2(t24);
				let t51 = words2(t46);
				let mut t52 = [0u32; 8];
				let mut t53 = t48;
				while t53 != 0 {
					let j = t53.trailing_zeros() as usize;
					t53 &= t53 - 1;
					let t54 = i683b2cbf1e3ae082(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t49[j], t50[j], t51[j] as i32);
					t52[j] = t54;
				}
				t47 = regs2(t52);
			} else {
				t47 = i60fd7db60c238969(l, lid0, t21, x0b, x0i, x5, t24, t46);
			}
			x7 = t47;
			let t55 = ix_on(t21, t0);
			let t56 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t55, 256);
			let t57: R<2>;
			let t58 = bits(&t21);
			if t58.count_ones() <= 2 {
				let t59 = words4(t56);
				let t60 = words2(x5);
				let mut t61 = [0u32; 8];
				let mut t62 = t58;
				while t62 != 0 {
					let j = t62.trailing_zeros() as usize;
					t62 &= t62 - 1;
					let t63: *const u8 = (x0b.wrapping_add(208u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256));
					let t64 = i2a5caffcd67de917(l, lid0, splat(u32::MAX), ((t59[8 + j] as u64) << 32 | t59[j] as u64) as usize as *const u8, t63, t60[j]);
					t61[j] = t64;
				}
				t57 = regs2(t61);
			} else {
				t57 = ic60f8ba94bde5405(l, lid0, t21, t56, x0b.wrapping_add(208u64 as usize), x0i, x5);
			}
			x8 = t57;
			let t65 = ceq_r(x7, t7);
			let t66 = t21 & t65;
			if any(&t66) {
				let t67 = cne_r(x8, t7);
				let mut t68 = Z2;
				let t69 = t66 & t67;
				let t70 = t66 & !t67;
				if any(&t69) {
					let t71 = i051ac368436600e5(l, lid0, t69, x0b, x0i, x1, x8, x2, x3, x4, t6);
					t68 = bsl_r(t69, t71, t68);
				}
				{
					t68 = bsl_r(t70, t6, t68);
				}
				res = bsl_r(t66, t68, res);
				live = live & !t66;
			}
			let t72 = t21 & live;
			if any(&t72) {
				let t73 = ix_on(t72, t0);
				let t74 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t73, 256);
				let t75: R<2>;
				let t76 = bits(&t72);
				if t76.count_ones() <= 2 {
					let t77 = words4(t74);
					let t78 = words2(x1);
					let mut t79 = [0u32; 8];
					let mut t80 = t76;
					while t80 != 0 {
						let j = t80.trailing_zeros() as usize;
						t80 &= t80 - 1;
						let t81 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), ((t77[8 + j] as u64) << 32 | t77[j] as u64) as usize as *const u8, t78[j]);
						t79[j] = t81;
					}
					t75 = regs2(t79);
				} else {
					t75 = i781c451ddbdf025e(l, lid0, t72, t74, x1);
				}
				let t82 = splat(4u32);
				x9 = ceq_r(t75, t82);
				let t83 = ix_on(t72, t0);
				let t84 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t83, 256);
				let t85: R<2>;
				let t86 = bits(&t72);
				if t86.count_ones() <= 2 {
					let t87 = words4(t84);
					let t88 = words2(x5);
					let mut t89 = [0u32; 8];
					let mut t90 = t86;
					while t90 != 0 {
						let j = t90.trailing_zeros() as usize;
						t90 &= t90 - 1;
						let t91 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t87[8 + j] as u64) << 32 | t87[j] as u64) as usize as *const u8, t88[j], 2u32);
						t89[j] = t91;
					}
					t85 = regs2(t89);
				} else {
					t85 = iac98e9ce7091c25a(l, lid0, t72, t84, x5, 2u32);
				}
				x10 = t85;
				let t92 = ceq_r(x10, t7);
				let t93 = x9 & t92;
				let t94 = t72 & t93;
				{
					res = bsl_r(t94, t6, res);
					live = live & !t94;
				}
				let t95 = t72 & live;
				if any(&t95) {
					let mut t96 = Z2;
					let t97 = t95 & x9;
					let t98 = t95 & !x9;
					if any(&t97) {
						let t99: R<2>;
						let t100 = bits(&t97);
						if t100.count_ones() <= 2 {
							let t101 = words2(x10);
							let mut t102 = [0u32; 8];
							let mut t103 = t100;
							while t103 != 0 {
								let j = t103.trailing_zeros() as usize;
								t103 &= t103 - 1;
								let t104 = if02330611c498a8d(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t101[j]);
								t102[j] = vgetq_lane_u32::<0>(t104[0]);
							}
							t99 = regs2(t102);
						} else {
							t99 = i2c8c435b98d56294(l, lid0, t97, x0b, x0i, x10);
						}
						t96 = bsl_r(t97, t99, t96);
					}
					{
						t96 = bsl_r(t98, t6, t96);
					}
					x11 = t96;
					let t105 = ix_on(t95, t0);
					let t106 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t105, 256);
					let t107: R<2>;
					let t108 = bits(&t95);
					if t108.count_ones() <= 2 {
						let t109 = words4(t106);
						let t110 = words2(x5);
						let mut t111 = [0u32; 8];
						let mut t112 = t108;
						while t112 != 0 {
							let j = t112.trailing_zeros() as usize;
							t112 &= t112 - 1;
							let t113: *const u8 = (x0b.wrapping_add(208u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256));
							let t114 = i2a5caffcd67de917(l, lid0, splat(u32::MAX), ((t109[8 + j] as u64) << 32 | t109[j] as u64) as usize as *const u8, t113, t110[j]);
							t111[j] = t114;
						}
						t107 = regs2(t111);
					} else {
						t107 = ic60f8ba94bde5405(l, lid0, t95, t106, x0b.wrapping_add(208u64 as usize), x0i, x5);
					}
					x12 = t107;
					let t115 = ix_on(t95, t0);
					let t116 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t115, 256);
					let t117: R<2>;
					let t118 = bits(&t95);
					if t118.count_ones() <= 2 {
						let t119 = words4(t116);
						let t120 = words2(x1);
						let mut t121 = [0u32; 8];
						let mut t122 = t118;
						while t122 != 0 {
							let j = t122.trailing_zeros() as usize;
							t122 &= t122 - 1;
							let t123 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), ((t119[8 + j] as u64) << 32 | t119[j] as u64) as usize as *const u8, t120[j]);
							t121[j] = t123;
						}
						t117 = regs2(t121);
					} else {
						t117 = i781c451ddbdf025e(l, lid0, t95, t116, x1);
					}
					let t124 = splat(3u32);
					let t125 = ceq_r(t117, t124);
					let t126 = t95 & t125;
					let mut t127: R<2> = t125;
					if any(&t126) {
						let t128 = ix_on(t126, t0);
						let t129 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t128, 256);
						let t130 = ix_on(t126, t0);
						let t131 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t130, 256);
						let t132 = ix_on(t126, t0);
						let t133 = ld_u32(x0b.wrapping_add(200u64 as usize) as *const u8, t132, 256);
						let t134: R<2>;
						let t135 = bits(&t126);
						if t135.count_ones() <= 2 {
							let t136 = words4(t131);
							let t137 = words2(t133);
							let mut t138 = [0u32; 8];
							let mut t139 = t135;
							while t139 != 0 {
								let j = t139.trailing_zeros() as usize;
								t139 &= t139 - 1;
								let t140 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), ((t136[8 + j] as u64) << 32 | t136[j] as u64) as usize as *const u8, t137[j], 2u32);
								t138[j] = t140;
							}
							t134 = regs2(t138);
						} else {
							t134 = i3440cf059c1b5924(l, lid0, t126, t131, t133, t19);
						}
						let t141: R<2> = lo(t134);
						let t142 = t129 + cat_w(t141, Z2);
						let t143 = lda_u32(t142, t126);
						let t144 = splat(0i32 as u32);
						let t145: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(t143[r]), vreinterpretq_s32_u32(t144[r]))));
						t127 = bsl_r(t126, t145, t127);
					}
					x13 = t127;
					let t146 = icc47befa2b9f8aaf(l, lid0, t95, x0b, x0i, x1, x5, x7);
					x15 = i19f7e5894b078bf6(l, lid0, t95, t146.as_ptr() as *const u8, 0u32);
					let mut t147 = t95;
					loop {
						let t148 = cne_r(x15, t7);
						t147 = t147 & t148;
						if !any(&t147) { break; }
						let mut t149 = Z2;
						let t150 = t147 & x9;
						let mut t151: R<2> = x9;
						if any(&t150) {
							let t152 = cge_r(x15, x11);
							let t153 = t150 & !t152;
							let mut t154: R<2> = t152;
							if any(&t153) {
								let t155 = ie1225b3ff7435cca(l, lid0, t153, x0b, x0i, x10, x15);
								let t156 = !t155;
								t154 = bsl_r(t153, t156, t154);
							}
							t151 = bsl_r(t150, t154, t151);
						}
						let t157 = t147 & t151;
						if any(&t157) {
							t149 = t149 | t157;
						}
						let t158: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t147[r], live[r]), t149[r])));
						if any(&t158) {
							let t159 = id33e022a001d7be1(l, lid0, t158, x0b, x0i, x1, x5, x7, x15);
							let t160 = !t159;
							let t161 = t158 & t160;
							if any(&t161) {
								t149 = t149 | t161;
							}
							let t162: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t158[r], live[r]), t149[r])));
							if any(&t162) {
								let t163 = cne_r(x12, t7);
								let t164 = t162 & t163;
								let mut t165: R<2> = t163;
								if any(&t164) {
									let t166 = ix_on(t164, t0);
									let t167 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t166, 256);
									let t168 = i8b988316f66b19f6(l, lid0, t164, x0b, x0i, t167, x0b.wrapping_add(208u64 as usize), x0i, x5, x12, x7, x15, x13);
									let t169 = !t168;
									t165 = bsl_r(t164, t169, t165);
								}
								let t170 = t162 & t165;
								if any(&t170) {
									t149 = t149 | t170;
								}
								let t171: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t162[r], live[r]), t149[r])));
								if any(&t171) {
									let t172: R<2>;
									let t173 = bits(&t171);
									if t173.count_ones() <= 2 {
										let t174 = words2(x1);
										let t175 = words2(x15);
										let t176 = words4(x3);
										let t177 = words2(x4);
										let t178 = words2(x6);
										let mut t179 = [0u32; 8];
										let mut t180 = t173;
										while t180 != 0 {
											let j = t180.trailing_zeros() as usize;
											t180 &= t180 - 1;
											let t181 = i38699e63da90d485(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t174[j], t175[j], 1i32, ((t176[8 + j] as u64) << 32 | t176[j] as u64) as usize as *const u8, t177[j], t178[j]);
											t179[j] = t181;
										}
										t172 = regs2(t179);
									} else {
										let t182 = splat(1i32 as u32);
										t172 = ifcb6576a7d492083(l, lid0, t171, x0b, x0i, x1, x15, t182, x3, x4, x6);
									}
									x6 = bsl_r(t171, t172, x6);
									if x2 {
										res = bsl_r(t171, x6, res);
										live = live & !t171;
									}
								}
							}
						}
						let t183 = t147 & live;
						let t184 = i19f7e5894b078bf6(l, lid0, t183, t146.as_ptr() as *const u8, 0u32);
						x15 = bsl_r(t183, t184, x15);
						t147 = t147 & live;
					}
					let t185 = t95 & live;
					if any(&t185) {
						let t186 = cne_r(x12, t7);
						let mut t187 = Z2;
						let t188 = t185 & t186;
						let t189 = t185 & !t186;
						if any(&t188) {
							let t190 = i051ac368436600e5(l, lid0, t188, x0b, x0i, x1, x12, x2, x3, x4, x6);
							t187 = bsl_r(t188, t190, t187);
						}
						{
							t187 = bsl_r(t189, x6, t187);
						}
						res = bsl_r(t185, t187, res);
						live = live & !t185;
					}
				}
			}
		}
		if any(&live) {
			let t191 = ix_on(live, t0);
			let t192 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t191, 256);
			let t193: R<2>;
			let t194 = bits(&live);
			if t194.count_ones() <= 2 {
				let t195 = words4(t192);
				let t196 = words2(x5);
				let mut t197 = [0u32; 8];
				let mut t198 = t194;
				while t198 != 0 {
					let j = t198.trailing_zeros() as usize;
					t198 &= t198 - 1;
					let t199: *const u8 = (x0b.wrapping_add(208u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256));
					let t200 = i7c39b2c8a27be3d3(l, lid0, splat(u32::MAX), ((t195[8 + j] as u64) << 32 | t195[j] as u64) as usize as *const u8, t199, t196[j]);
					t197[j] = t200;
				}
				t193 = regs2(t197);
			} else {
				t193 = i2b2ca66abf4c9f9f(l, lid0, live, t192, x0b.wrapping_add(208u64 as usize), x0i, x5);
			}
			x16 = t193;
			let t201 = cne_r(x16, t7);
			let t202 = live & t201;
			if any(&t202) {
				let t203: R<2>;
				let t204 = bits(&t202);
				if t204.count_ones() <= 2 {
					let t205 = words2(x16);
					let mut t206 = [0u32; 8];
					let mut t207 = t204;
					while t207 != 0 {
						let j = t207.trailing_zeros() as usize;
						t207 &= t207 - 1;
						let t208: *const u8 = (x0b.wrapping_add(208u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256));
						let t209 = i96e579cacd6ed857(l, lid0, splat(u32::MAX), t208, t205[j]);
						t206[j] = t209;
					}
					t203 = regs2(t206);
				} else {
					t203 = ia6eb24c959ec6fb3(l, lid0, t202, x0b.wrapping_add(208u64 as usize), x0i, x16);
				}
				x17 = t203;
				let t210: R<2>;
				let t211 = bits(&t202);
				if t211.count_ones() <= 2 {
					let t212 = words2(x16);
					let mut t213 = [0u32; 8];
					let mut t214 = t211;
					while t214 != 0 {
						let j = t214.trailing_zeros() as usize;
						t214 &= t214 - 1;
						let t215: *const u8 = (x0b.wrapping_add(208u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256));
						let t216 = i88757a78aa575d89(l, lid0, splat(u32::MAX), t215, t212[j]);
						t213[j] = t216;
					}
					t210 = regs2(t213);
				} else {
					t210 = iff6431d6b59bd218(l, lid0, t202, x0b.wrapping_add(208u64 as usize), x0i, x16);
				}
				x18 = t210;
				let t217 = cge_r(x17, x18);
				let t218 = t202 & t217;
				{
					res = bsl_r(t218, t6, res);
					live = live & !t218;
				}
				let t219 = t202 & live;
				if any(&t219) {
					let t220: R<4>;
					let t221 = bits(&t219);
					if t221.count_ones() <= 2 {
						let t222 = words2(x16);
						let mut t223 = [0u32; 16];
						let mut t224 = t221;
						while t224 != 0 {
							let j = t224.trailing_zeros() as usize;
							t224 &= t224 - 1;
							let t225: *const u8 = (x0b.wrapping_add(208u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256));
							let t226 = ice4b29b35e9a9851(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t225, t222[j]);
							let t227: u64 = t226 as usize as u64;
							t223[j] = t227 as u32;
							t223[8 + j] = (t227 >> 32) as u32;
						}
						t220 = regs4(t223);
					} else {
						t220 = i81cebc37b9e827ea(l, lid0, t219, x0b, x0i, x0b.wrapping_add(208u64 as usize), x0i, x16);
					}
					x19 = t220;
					let t228 = addrs_w(x19, t219);
					x20 = x17;
					let mut t229 = t219;
					loop {
						let t230 = clt_r(x20, x18);
						t229 = t229 & t230;
						if !any(&t229) { break; }
						let mut t231 = Z2;
						let t232 = id4d5c15fffc92359(l, lid0, t229, x0b, x0i, x1, x19, x20);
						let t233 = !t232;
						let t234 = t229 & t233;
						if any(&t234) {
							t231 = t231 | t234;
						}
						let t235: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t229[r], live[r]), t231[r])));
						if any(&t235) {
							let t236: R<2>;
							let t237 = bits(&t235);
							if t237.count_ones() <= 2 {
								let t238 = words4(x19);
								let t239 = words2(x20);
								let mut t240 = [0u32; 8];
								let mut t241 = t237;
								while t241 != 0 {
									let j = t241.trailing_zeros() as usize;
									t241 &= t241 - 1;
									let t242 = i529b6981f76f2f69(l, lid0, splat(u32::MAX), ((t238[8 + j] as u64) << 32 | t238[j] as u64) as usize as *const u8, t239[j]);
									t240[j] = t242 as u32;
								}
								t236 = regs2(t240);
							} else {
								t236 = i3a9a1e2bf6fa96be(l, lid0, t235, x19, x20);
							}
							let t243: R<2>;
							let t244 = bits(&t235);
							if t244.count_ones() <= 2 {
								let t245 = words2(x1);
								let t246 = words2(x20);
								let t247 = words2(t236);
								let t248 = words4(x3);
								let t249 = words2(x4);
								let t250 = words2(x6);
								let mut t251 = [0u32; 8];
								let mut t252 = t244;
								while t252 != 0 {
									let j = t252.trailing_zeros() as usize;
									t252 &= t252 - 1;
									let t253 = i38699e63da90d485(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t245[j], t246[j], t247[j] as i32, ((t248[8 + j] as u64) << 32 | t248[j] as u64) as usize as *const u8, t249[j], t250[j]);
									t251[j] = t253;
								}
								t243 = regs2(t251);
							} else {
								t243 = ifcb6576a7d492083(l, lid0, t235, x0b, x0i, x1, x20, t236, x3, x4, x6);
							}
							x6 = bsl_r(t235, t243, x6);
							if x2 {
								res = bsl_r(t235, x6, res);
								live = live & !t235;
							}
						}
						let t254 = t229 & live;
						let t255 = x20;
						x20 = x20 - t254;
						t229 = t229 & live;
					}
					let t256 = t219 & live;
					if any(&t256) {
						res = bsl_r(t256, x6, res);
						live = live & !t256;
					}
				}
			}
			if any(&live) {
				let t257: R<2>;
				let t258 = bits(&live);
				if t258.count_ones() <= 2 {
					let mut t259 = [0u32; 8];
					let mut t260 = t258;
					while t260 != 0 {
						let j = t260.trailing_zeros() as usize;
						t260 &= t260 - 1;
						let t261: *const u8 = (x0b.wrapping_add(208u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256));
						let t262 = i42e73497ad22bcfd(l, lid0, splat(u32::MAX), t261);
						t259[j] = if t262 { u32::MAX } else { 0 };
					}
					t257 = regs2(t259);
				} else {
					t257 = i5c0ae0ceb5735082(l, lid0, live, x0b.wrapping_add(208u64 as usize), x0i);
				}
				let t263 = !t257;
				let t264 = live & t263;
				{
					res = bsl_r(t264, t6, res);
					live = live & !t264;
				}
				if any(&live) {
					let t265 = ix_on(live, t0);
					let t266 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t265, 256);
					let t267: R<2>;
					let t268 = bits(&live);
					if t268.count_ones() <= 2 {
						let t269 = words4(t266);
						let t270 = words2(x5);
						let mut t271 = [0u32; 8];
						let mut t272 = t268;
						while t272 != 0 {
							let j = t272.trailing_zeros() as usize;
							t272 &= t272 - 1;
							let t273 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t269[8 + j] as u64) << 32 | t269[j] as u64) as usize as *const u8, t270[j], 2u32);
							t271[j] = t273;
						}
						t267 = regs2(t271);
					} else {
						t267 = iac98e9ce7091c25a(l, lid0, live, t266, x5, 2u32);
					}
					x21 = bsl_r(live, t267, x21);
					let t274 = ix_on(live, t0);
					let t275 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t274, 256);
					let t276: R<2>;
					let t277 = bits(&live);
					if t277.count_ones() <= 2 {
						let t278 = words4(t275);
						let t279 = words2(x5);
						let mut t280 = [0u32; 8];
						let mut t281 = t277;
						while t281 != 0 {
							let j = t281.trailing_zeros() as usize;
							t281 &= t281 - 1;
							let t282 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t278[8 + j] as u64) << 32 | t278[j] as u64) as usize as *const u8, t279[j], 3u32);
							t280[j] = t282;
						}
						t276 = regs2(t280);
					} else {
						t276 = iac98e9ce7091c25a(l, lid0, live, t275, x5, 3u32);
					}
					x22 = t276;
					let t283: R<2>;
					let t284 = bits(&live);
					if t284.count_ones() <= 2 {
						let t285 = words2(x21);
						let mut t286 = [0u32; 8];
						let mut t287 = t284;
						while t287 != 0 {
							let j = t287.trailing_zeros() as usize;
							t287 &= t287 - 1;
							let t288 = if02330611c498a8d(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t285[j]);
							t286[j] = vgetq_lane_u32::<0>(t288[0]);
						}
						t283 = regs2(t286);
					} else {
						t283 = i2c8c435b98d56294(l, lid0, live, x0b, x0i, x21);
					}
					x23 = t283;
					let t289 = ix_on(live, t0);
					let t290 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t289, 256);
					let t291: R<2>;
					let t292 = bits(&live);
					if t292.count_ones() <= 2 {
						let t293 = words4(t290);
						let t294 = words2(x1);
						let mut t295 = [0u32; 8];
						let mut t296 = t292;
						while t296 != 0 {
							let j = t296.trailing_zeros() as usize;
							t296 &= t296 - 1;
							let t297 = ia5d73a627542e81d(l, lid0, splat(u32::MAX), ((t293[8 + j] as u64) << 32 | t293[j] as u64) as usize as *const u8, t294[j]);
							t295[j] = if t297 { u32::MAX } else { 0 };
						}
						t291 = regs2(t295);
					} else {
						t291 = i263e13c2604cb973(l, lid0, live, t290, x1);
					}
					let mut t298 = Z2;
					let t299 = live & t291;
					let t300 = live & !t291;
					{
						let t301 = splat((-1i32) as u32);
						t298 = bsl_r(t299, t301, t298);
					}
					{
						let t302 = splat(1i32 as u32);
						t298 = bsl_r(t300, t302, t298);
					}
					x24 = t298;
					let t303: R<2>;
					let t304 = bits(&live);
					if t304.count_ones() <= 2 {
						let mut t305 = [0u32; 8];
						let mut t306 = t304;
						while t306 != 0 {
							let j = t306.trailing_zeros() as usize;
							t306 &= t306 - 1;
							let t307 = idbde7206d442c25b(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)));
							t305[j] = vgetq_lane_u32::<0>(t307[0]);
						}
						t303 = regs2(t305);
					} else {
						t303 = idda97b4c84ffd154(l, lid0, live, x0b, x0i);
					}
					x25 = bsl_r(live, t303, x25);
					let t308: R<2>;
					let t309 = bits(&live);
					if t309.count_ones() <= 2 {
						let t310 = words2(x24);
						let t311 = words2(x25);
						let mut t312 = [0u32; 8];
						let mut t313 = t309;
						while t313 != 0 {
							let j = t313.trailing_zeros() as usize;
							t313 &= t313 - 1;
							let t314: *const u8 = (x0b.wrapping_add(208u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256));
							let t315 = i3bf1a4d00f9b7fff(l, lid0, splat(u32::MAX), t314, t310[j] as i32, t311[j] != 0);
							t312[j] = if t315 { u32::MAX } else { 0 };
						}
						t308 = regs2(t312);
					} else {
						t308 = i77bf2ce460d4341b(l, lid0, live, x0b.wrapping_add(208u64 as usize), x0i, x24, x25);
					}
					x26 = t308;
					let t316: R<2> = R(core::array::from_fn(|r| vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[r])))));
					let t317: R<2>;
					let t318 = bits(&live);
					if t318.count_ones() <= 2 {
						let t319 = words2(t316);
						let t320 = words2(x25);
						let mut t321 = [0u32; 8];
						let mut t322 = t318;
						while t322 != 0 {
							let j = t322.trailing_zeros() as usize;
							t322 &= t322 - 1;
							let t323: *const u8 = (x0b.wrapping_add(208u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256));
							let t324 = i3bf1a4d00f9b7fff(l, lid0, splat(u32::MAX), t323, t319[j] as i32, t320[j] != 0);
							t321[j] = if t324 { u32::MAX } else { 0 };
						}
						t317 = regs2(t321);
					} else {
						t317 = i77bf2ce460d4341b(l, lid0, live, x0b.wrapping_add(208u64 as usize), x0i, t316, x25);
					}
					x27 = t317;
					let t325 = ceq_r(x22, t7);
					let t326 = live & t325;
					if any(&t326) {
						let t327 = ceq_r(x21, t7);
						let t328 = !x27;
						let t329 = t327 | t328;
						let t330 = t326 & t329;
						{
							res = bsl_r(t330, t6, res);
							live = live & !t330;
						}
						let t331 = t326 & live;
						if any(&t331) {
							let t332 = ie75c1d7bbd14542e(l, lid0, t331, x0b, x0i, x21);
							x29 = i19f7e5894b078bf6(l, lid0, t331, t332.as_ptr() as *const u8, 0u32);
							let mut t333 = t331;
							loop {
								let t334 = cne_r(x29, t7);
								t333 = t333 & t334;
								if !any(&t333) { break; }
								let mut t335 = Z2;
								let t336 = id33e022a001d7be1(l, lid0, t333, x0b, x0i, x1, x5, x21, x29);
								let t337 = !t336;
								let t338 = t333 & !t337;
								let mut t339: R<2> = t337;
								if any(&t338) {
									let t340 = i53fcc476828fdf65(l, lid0, t338, x0b, x0i, x1, x5, x29, -1i32);
									let t341 = !t340;
									t339 = bsl_r(t338, t341, t339);
								}
								let t342 = t333 & t339;
								if any(&t342) {
									t335 = t335 | t342;
								}
								let t343: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t333[r], live[r]), t335[r])));
								if any(&t343) {
									let t344: R<2> = R(core::array::from_fn(|r| vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[r])))));
									let t345: R<2>;
									let t346 = bits(&t343);
									if t346.count_ones() <= 2 {
										let t347 = words2(x1);
										let t348 = words2(x29);
										let t349 = words2(t344);
										let t350 = words4(x3);
										let t351 = words2(x4);
										let t352 = words2(x6);
										let mut t353 = [0u32; 8];
										let mut t354 = t346;
										while t354 != 0 {
											let j = t354.trailing_zeros() as usize;
											t354 &= t354 - 1;
											let t355 = i38699e63da90d485(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t347[j], t348[j], t349[j] as i32, ((t350[8 + j] as u64) << 32 | t350[j] as u64) as usize as *const u8, t351[j], t352[j]);
											t353[j] = t355;
										}
										t345 = regs2(t353);
									} else {
										t345 = ifcb6576a7d492083(l, lid0, t343, x0b, x0i, x1, x29, t344, x3, x4, x6);
									}
									x6 = bsl_r(t343, t345, x6);
									if x2 {
										res = bsl_r(t343, x6, res);
										live = live & !t343;
									}
								}
								let t356 = t333 & live;
								let t357 = i19f7e5894b078bf6(l, lid0, t356, t332.as_ptr() as *const u8, 0u32);
								x29 = bsl_r(t356, t357, x29);
								t333 = t333 & live;
							}
							let t358 = t331 & live;
							if any(&t358) {
								res = bsl_r(t358, x6, res);
								live = live & !t358;
							}
						}
					}
					if any(&live) {
						x30 = bsl_r(live, x23, x30);
						let mut t359 = Z2;
						let t360 = live & x26;
						let t361 = live & !x26;
						if any(&t360) {
							let t362: R<2>;
							let t363 = bits(&t360);
							if t363.count_ones() <= 2 {
								let t364 = words2(x22);
								let mut t365 = [0u32; 8];
								let mut t366 = t363;
								while t366 != 0 {
									let j = t366.trailing_zeros() as usize;
									t366 &= t366 - 1;
									let t367 = if02330611c498a8d(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t364[j]);
									t365[j] = vgetq_lane_u32::<0>(t367[0]);
								}
								t362 = regs2(t365);
							} else {
								t362 = i2c8c435b98d56294(l, lid0, t360, x0b, x0i, x22);
							}
							t359 = bsl_r(t360, t362, t359);
						}
						{
							t359 = bsl_r(t361, x23, t359);
						}
						x31 = bsl_r(live, t359, x31);
						let mut t368 = live;
						loop {
							let t369 = clt_r(x30, x31);
							t368 = t368 & t369;
							if !any(&t368) { break; }
							let mut t370 = Z2;
							let t371 = ie1225b3ff7435cca(l, lid0, t368, x0b, x0i, x22, x30);
							let t372 = !t371;
							let t373 = t368 & !t372;
							let mut t374: R<2> = t372;
							if any(&t373) {
								let t375 = id33e022a001d7be1(l, lid0, t373, x0b, x0i, x1, x5, x22, x30);
								let t376 = !t375;
								t374 = bsl_r(t373, t376, t374);
							}
							let t377 = t368 & !t374;
							let mut t378: R<2> = t374;
							if any(&t377) {
								let t379 = i53fcc476828fdf65(l, lid0, t377, x0b, x0i, x1, x5, x30, 1i32);
								let t380 = !t379;
								t378 = bsl_r(t377, t380, t378);
							}
							let t381 = t368 & t378;
							if any(&t381) {
								t370 = t370 | t381;
							}
							let t382: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t368[r], live[r]), t370[r])));
							if any(&t382) {
								let t383: R<2>;
								let t384 = bits(&t382);
								if t384.count_ones() <= 2 {
									let t385 = words2(x1);
									let t386 = words2(x30);
									let t387 = words2(x24);
									let t388 = words4(x3);
									let t389 = words2(x4);
									let t390 = words2(x6);
									let mut t391 = [0u32; 8];
									let mut t392 = t384;
									while t392 != 0 {
										let j = t392.trailing_zeros() as usize;
										t392 &= t392 - 1;
										let t393 = i38699e63da90d485(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t385[j], t386[j], t387[j] as i32, ((t388[8 + j] as u64) << 32 | t388[j] as u64) as usize as *const u8, t389[j], t390[j]);
										t391[j] = t393;
									}
									t383 = regs2(t391);
								} else {
									t383 = ifcb6576a7d492083(l, lid0, t382, x0b, x0i, x1, x30, x24, x3, x4, x6);
								}
								x6 = bsl_r(t382, t383, x6);
								if x2 {
									res = bsl_r(t382, x6, res);
									live = live & !t382;
								}
							}
							let t394 = t368 & live;
							let t395 = x30;
							x30 = x30 - t394;
							t368 = t368 & live;
						}
						if any(&live) {
							let t396 = ceq_r(x21, t7);
							let t397 = !x27;
							let t398 = t396 | t397;
							let t399 = live & t398;
							{
								res = bsl_r(t399, x6, res);
								live = live & !t399;
							}
							if any(&live) {
								x32 = bsl_r(live, x22, x32);
								let mut t400 = live;
								loop {
									let t401 = cne_r(x32, t7);
									let t402 = cne_r(x32, x21);
									let t403 = t401 & t402;
									t400 = t400 & t403;
									if !any(&t400) { break; }
									let t404 = i31f277cb8ee6b3ec(l, lid0, t400, x0b, x0i, x32);
									let t405 = iota(0u32);
									let t406 = ix_on(t400, t405);
									let t407 = ld_u32((t404.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t406, 80);
									x32 = bsl_r(t400, t407, x32);
								}
								let t408 = ceq_r(x32, x21);
								let t409 = live & t408;
								if any(&t409) {
									x32 = x22;
									let mut t410 = t409;
									loop {
										let t411 = cne_r(x32, x21);
										t410 = t410 & t411;
										if !any(&t410) { break; }
										let mut t412 = Z2;
										let t413 = i31f277cb8ee6b3ec(l, lid0, t410, x0b, x0i, x32);
										x34 = 0u32;
										let t414: R<2>;
										let t415 = bits(&t410);
										if t415.count_ones() <= 2 {
											let mut t416 = [0u32; 8];
											let mut t417 = t415;
											while t417 != 0 {
												let j = t417.trailing_zeros() as usize;
												t417 &= t417 - 1;
												let t418: *const u8 = ((t413.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
												let t419 = i65a23afd6e0d9404(l, lid0, splat(u32::MAX), t418);
												t416[j] = t419;
											}
											t414 = regs2(t416);
										} else {
											t414 = id46eb43c2b8c2f19(l, lid0, t410, t413.as_ptr() as *const u8, 0u32);
										}
										x35 = t414;
										let mut t420 = t410;
										loop {
											let t421 = splat(x34);
											let t422 = clt_r(t421, x35);
											t420 = t420 & t422;
											if !any(&t420) { break; }
											let mut t423 = Z2;
											let t424 = splat(x34);
											x36 = ib49e9ef1403aabd7(l, lid0, t420, x0b, x0i, t413.as_ptr() as *const u8, 0u32, t424);
											let t425 = ceq_r(x36, t7);
											let t426 = cge_r(x36, x23);
											let t427 = t425 | t426;
											let t428 = t420 & !t427;
											let mut t429: R<2> = t427;
											if any(&t428) {
												let t430 = iota(0u32);
												let t431 = ix_on(t428, t430);
												let t432 = ld_u32((t413.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t431, 80);
												let t433 = ie1225b3ff7435cca(l, lid0, t428, x0b, x0i, t432, x36);
												let t434 = !t433;
												t429 = bsl_r(t428, t434, t429);
											}
											let t435 = t420 & !t429;
											let mut t436: R<2> = t429;
											if any(&t435) {
												let t437 = id33e022a001d7be1(l, lid0, t435, x0b, x0i, x1, x5, x21, x36);
												let t438 = !t437;
												t436 = bsl_r(t435, t438, t436);
											}
											let t439 = t420 & !t436;
											let mut t440: R<2> = t436;
											if any(&t439) {
												let t441 = i53fcc476828fdf65(l, lid0, t439, x0b, x0i, x1, x5, x36, -1i32);
												let t442 = !t441;
												t440 = bsl_r(t439, t442, t440);
											}
											let t443 = t420 & t440;
											if any(&t443) {
												t423 = t423 | t443;
											}
											let t444: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t420[r], live[r]), t423[r])));
											if any(&t444) {
												let t445: R<2> = R(core::array::from_fn(|r| vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[r])))));
												let t446: R<2>;
												let t447 = bits(&t444);
												if t447.count_ones() <= 2 {
													let t448 = words2(x1);
													let t449 = words2(x36);
													let t450 = words2(t445);
													let t451 = words4(x3);
													let t452 = words2(x4);
													let t453 = words2(x6);
													let mut t454 = [0u32; 8];
													let mut t455 = t447;
													while t455 != 0 {
														let j = t455.trailing_zeros() as usize;
														t455 &= t455 - 1;
														let t456 = i38699e63da90d485(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t448[j], t449[j], t450[j] as i32, ((t451[8 + j] as u64) << 32 | t451[j] as u64) as usize as *const u8, t452[j], t453[j]);
														t454[j] = t456;
													}
													t446 = regs2(t454);
												} else {
													t446 = ifcb6576a7d492083(l, lid0, t444, x0b, x0i, x1, x36, t445, x3, x4, x6);
												}
												x6 = bsl_r(t444, t446, x6);
												if x2 {
													res = bsl_r(t444, x6, res);
													live = live & !t444;
												}
											}
											let t457 = t420 & live;
											let t458 = x34;
											x34 = x34.wrapping_add(1u32);
											t420 = t420 & live;
										}
										let t459: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t410[r], live[r]), t412[r])));
										if any(&t459) {
											let t460 = iota(0u32);
											let t461 = ix_on(t459, t460);
											let t462 = ld_u32((t413.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t461, 80);
											x32 = bsl_r(t459, t462, x32);
										}
										let t463 = t410 & live;
										t410 = t410 & live;
									}
									let t464 = t409 & live;
									if any(&t464) {
										res = bsl_r(t464, x6, res);
										live = live & !t464;
									}
								}
								if any(&live) {
									x37 = 0u32;
									let mut t465 = live;
									loop {
										let t466 = splat(x37);
										let t467 = clt_r(t466, x23);
										t465 = t465 & t467;
										if !any(&t465) { break; }
										let mut t468 = Z2;
										let t469 = splat(x37);
										let t470 = ie1225b3ff7435cca(l, lid0, t465, x0b, x0i, x21, t469);
										let t471 = !t470;
										let t472 = t465 & !t471;
										let mut t473: R<2> = t471;
										if any(&t472) {
											let t474 = splat(x37);
											let t475 = ie1225b3ff7435cca(l, lid0, t472, x0b, x0i, x22, t474);
											t473 = bsl_r(t472, t475, t473);
										}
										let t476 = t465 & !t473;
										let mut t477: R<2> = t473;
										if any(&t476) {
											let t478 = splat(x37);
											let t479 = id33e022a001d7be1(l, lid0, t476, x0b, x0i, x1, x5, x21, t478);
											let t480 = !t479;
											t477 = bsl_r(t476, t480, t477);
										}
										let t481 = t465 & !t477;
										let mut t482: R<2> = t477;
										if any(&t481) {
											let t483 = splat(x37);
											let t484 = i53fcc476828fdf65(l, lid0, t481, x0b, x0i, x1, x5, t483, -1i32);
											let t485 = !t484;
											t482 = bsl_r(t481, t485, t482);
										}
										let t486 = t465 & t482;
										if any(&t486) {
											t468 = t468 | t486;
										}
										let t487: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t465[r], live[r]), t468[r])));
										if any(&t487) {
											let t488: R<2> = R(core::array::from_fn(|r| vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[r])))));
											let t489: R<2>;
											let t490 = bits(&t487);
											if t490.count_ones() <= 2 {
												let t491 = words2(x1);
												let t492 = words2(t488);
												let t493 = words4(x3);
												let t494 = words2(x4);
												let t495 = words2(x6);
												let mut t496 = [0u32; 8];
												let mut t497 = t490;
												while t497 != 0 {
													let j = t497.trailing_zeros() as usize;
													t497 &= t497 - 1;
													let t498 = i38699e63da90d485(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t491[j], x37, t492[j] as i32, ((t493[8 + j] as u64) << 32 | t493[j] as u64) as usize as *const u8, t494[j], t495[j]);
													t496[j] = t498;
												}
												t489 = regs2(t496);
											} else {
												let t499 = splat(x37);
												t489 = ifcb6576a7d492083(l, lid0, t487, x0b, x0i, x1, t499, t488, x3, x4, x6);
											}
											x6 = bsl_r(t487, t489, x6);
											if x2 {
												res = bsl_r(t487, x6, res);
												live = live & !t487;
											}
										}
										let t500 = t465 & live;
										let t501 = x37;
										x37 = x37.wrapping_add(1u32);
										t465 = t465 & live;
									}
									if any(&live) {
										res = bsl_r(live, x6, res);
										live = live & !live;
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

/// `i128_lt`.
pub(super) unsafe fn i4a8d0c90f1d71eb9(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 16);
	let t3 = iota(x1i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u64(x1b.wrapping_add(8u64 as usize) as *const u8, t4, 16);
	let t6 = lt64s(t2, t5);
	let t7 = ix_on(live, t0);
	let t8 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t7, 16);
	let t9 = ix_on(live, t3);
	let t10 = ld_u64(x1b.wrapping_add(8u64 as usize) as *const u8, t9, 16);
	let t11 = eq64(t8, t10);
	let t12 = ix_on(live, t0);
	let t13 = ld_u64(x0b as *const u8, t12, 16);
	let t14 = ix_on(live, t3);
	let t15 = ld_u64(x1b as *const u8, t14, 16);
	let t16 = lt64(t13, t15);
	let t17 = t11 & t16;
	res = t6 | t17;
	return res;
}

/// `wv_xoutputs`.
pub(super) unsafe fn i4a957ee9568b5990(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: *const u8, x2: R<2>, x3: R<4>, x4: R<2>) -> R<2> {
	let [mut x5, mut x6] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t1, 256);
	x5 = i57573a10148c7564(l, lid0, live, t2, x2);
	let t3 = splat(1u32);
	let t4 = ceq_r(x5, t3);
	let t5 = splat(2u32);
	let t6 = ceq_r(x5, t5);
	let t7 = t4 | t6;
	let t8 = live & t7;
	if any(&t8) {
		let t9 = i4a2f137ce944ef74(l, lid0, t8, x0b, x0i, x2, 0i32 != 0, x3, x4);
		res = bsl_r(t8, t9, res);
		live = live & !t8;
	}
	if any(&live) {
		let t10 = splat(7u32);
		let t11 = ceq_r(x5, t10);
		let t12 = live & t11;
		if any(&t12) {
			let t13 = i4325e1e25eb75546(l, lid0, t12, x0b, x0i, x1, x2);
			let mut t14 = Z2;
			let t15 = t12 & t13;
			let t16 = t12 & !t13;
			{
				t14 = bsl_r(t15, t3, t14);
			}
			{
				let t17 = Z2;
				t14 = bsl_r(t16, t17, t14);
			}
			x6 = bsl_r(t12, t14, x6);
		}
		let t18 = live & !t11;
		if any(&t18) {
			let t19 = splat(4u32);
			let t20 = ceq_r(x5, t19);
			let t21 = t18 & t20;
			let mut t22: R<2> = t20;
			if any(&t21) {
				let t23 = ix_on(t21, t0);
				let t24 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t23, 256);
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
						let t31 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), ((t27[8 + j] as u64) << 32 | t27[j] as u64) as usize as *const u8, t28[j]);
						t29[j] = t31;
					}
					t25 = regs2(t29);
				} else {
					t25 = i781c451ddbdf025e(l, lid0, t21, t24, x2);
				}
				let t32 = ceq_r(t25, t19);
				t22 = bsl_r(t21, t32, t22);
			}
			let t33 = t18 & t22;
			if any(&t33) {
				let t34 = i2d8aa74777ea45ad(l, lid0, t33, x0b, x0i, x2, 0u32);
				let t35 = !t34;
				let t36 = t33 & t35;
				let mut t37: R<2> = t35;
				if any(&t36) {
					let t38 = i2d8aa74777ea45ad(l, lid0, t36, x0b, x0i, x2, 1u32);
					let t39 = !t38;
					t37 = bsl_r(t36, t39, t37);
				}
				let mut t40 = Z2;
				let t41 = t33 & t37;
				let t42 = t33 & !t37;
				{
					t40 = bsl_r(t41, t3, t40);
				}
				{
					let t43 = Z2;
					t40 = bsl_r(t42, t43, t40);
				}
				x6 = bsl_r(t33, t40, x6);
			}
			let t44 = t18 & !t22;
			if any(&t44) {
				let t45 = splat(3u32);
				let t46 = ceq_r(x5, t45);
				let t47 = ceq_r(x5, t19);
				let t48 = t46 | t47;
				let t49 = t44 & t48;
				if any(&t49) {
					let t50 = splat64(0u64);
					let t51 = Z2;
					let t52 = i4a2f137ce944ef74(l, lid0, t49, x0b, x0i, x2, 1i32 != 0, t50, t51);
					let t53 = cgt_r(t52, t51);
					let t54 = ix_on(t49, t0);
					let t55 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t54, 256);
					let t56: R<2>;
					let t57 = bits(&t49);
					if t57.count_ones() <= 2 {
						let t58 = words4(t55);
						let t59 = words2(x2);
						let mut t60 = [0u32; 8];
						let mut t61 = t57;
						while t61 != 0 {
							let j = t61.trailing_zeros() as usize;
							t61 &= t61 - 1;
							let t62 = ia5d73a627542e81d(l, lid0, splat(u32::MAX), ((t58[8 + j] as u64) << 32 | t58[j] as u64) as usize as *const u8, t59[j]);
							t60[j] = if t62 { u32::MAX } else { 0 };
						}
						t56 = regs2(t60);
					} else {
						t56 = i263e13c2604cb973(l, lid0, t49, t55, x2);
					}
					let t63: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t53[r])));
					let t64: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t56[r])));
					let t65 = cne_r(t63, t64);
					let mut t66 = Z2;
					let t67 = t49 & t65;
					let t68 = t49 & !t65;
					{
						t66 = bsl_r(t67, t3, t66);
					}
					{
						t66 = bsl_r(t68, t51, t66);
					}
					x6 = bsl_r(t49, t66, x6);
				}
				let t69 = t44 & !t48;
				if any(&t69) {
					let t70 = ix_on(t69, t0);
					let t71 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t70, 256);
					let t72: R<2>;
					let t73 = bits(&t69);
					if t73.count_ones() <= 2 {
						let t74 = words4(t71);
						let t75 = words2(x2);
						let mut t76 = [0u32; 8];
						let mut t77 = t73;
						while t77 != 0 {
							let j = t77.trailing_zeros() as usize;
							t77 &= t77 - 1;
							let t78 = ifb066e14d7cc12e7(l, lid0, splat(u32::MAX), ((t74[8 + j] as u64) << 32 | t74[j] as u64) as usize as *const u8, t75[j]);
							t76[j] = t78;
						}
						t72 = regs2(t76);
					} else {
						t72 = i64766a7a4af7cd88(l, lid0, t69, t71, x2);
					}
					let t79: R<2>;
					let t80 = bits(&t69);
					if t80.count_ones() <= 2 {
						let t81 = words2(x2);
						let mut t82 = [0u32; 8];
						let mut t83 = t80;
						while t83 != 0 {
							let j = t83.trailing_zeros() as usize;
							t83 &= t83 - 1;
							let t84 = i810d499c41928af9(l, lid0, splat(u32::MAX), t81[j], 0u32);
							t82[j] = t84;
						}
						t79 = regs2(t82);
					} else {
						let t85 = Z2;
						t79 = ia1359a0fdae0f49b(l, lid0, t69, x2, t85);
					}
					let t86 = ie52f37ce569ac964(l, lid0, t69, x0b, x0i, t79);
					let t87: R<2>;
					let t88 = bits(&t69);
					if t88.count_ones() <= 2 {
						let t89 = words2(x2);
						let mut t90 = [0u32; 8];
						let mut t91 = t88;
						while t91 != 0 {
							let j = t91.trailing_zeros() as usize;
							t91 &= t91 - 1;
							let t92 = i810d499c41928af9(l, lid0, splat(u32::MAX), t89[j], 1u32);
							t90[j] = t92;
						}
						t87 = regs2(t90);
					} else {
						t87 = ia1359a0fdae0f49b(l, lid0, t69, x2, t3);
					}
					let t93 = ie52f37ce569ac964(l, lid0, t69, x0b, x0i, t87);
					let t94: R<2>;
					let t95 = bits(&t69);
					if t95.count_ones() <= 2 {
						let t96 = words2(t72);
						let t97 = words4(t86);
						let t98 = words4(t93);
						let mut t99 = [0u32; 8];
						let mut t100 = t95;
						while t100 != 0 {
							let j = t100.trailing_zeros() as usize;
							t100 &= t100 - 1;
							let t101 = i0cb4574049686a9f(l, lid0, splat(u32::MAX), t96[j], ((t97[8 + j] as u64) << 32 | t97[j] as u64) as i64, ((t98[8 + j] as u64) << 32 | t98[j] as u64) as i64);
							t99[j] = if t101 { u32::MAX } else { 0 };
						}
						t94 = regs2(t99);
					} else {
						t94 = i3c463b17d7d43b4e(l, lid0, t69, t72, t86, t93);
					}
					let mut t102 = Z2;
					let t103 = t69 & t94;
					let t104 = t69 & !t94;
					{
						t102 = bsl_r(t103, t3, t102);
					}
					{
						let t105 = Z2;
						t102 = bsl_r(t104, t105, t102);
					}
					x6 = bsl_r(t69, t102, x6);
				}
			}
		}
		let t106 = ceq_r(x6, t3);
		let t107 = ne64(x3, splat64(0u64));
		let t108 = t106 & t107;
		let t109 = live & t108;
		if any(&t109) {
			let t110 = ix_on(t109, t0);
			let t111 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t110, 256);
			let t112 = ix_on(t109, t0);
			let t113 = ld_u32(x0b.wrapping_add(200u64 as usize) as *const u8, t112, 256);
			let t114 = bits(&t109);
			if t114.count_ones() <= 2 {
				let t115 = words4(t111);
				let t116 = words2(t113);
				let t117 = words4(x3);
				let t118 = words2(x4);
				let mut t119 = t114;
				while t119 != 0 {
					let j = t119.trailing_zeros() as usize;
					t119 &= t119 - 1;
					i801f0b8e448c8dac(l, lid0, splat(u32::MAX), ((t115[8 + j] as u64) << 32 | t115[j] as u64) as usize as *const u8, t116[j], ((t117[8 + j] as u64) << 32 | t117[j] as u64) as usize as *const u8, t118[j], 1i32, 4294967295u32, 0u32);
				}
			} else {
				let t120 = splat(1i32 as u32);
				let t121 = splat(4294967295u32);
				let t122 = Z2;
				i3256699002eb6545(l, lid0, t109, t111, t113, x3, x4, t120, t121, t122);
			}
		}
		res = bsl_r(live, x6, res);
		live = live & !live;
	}
	res
}

/// `cache_find`.
pub(super) unsafe fn i4aeee474343c4bce(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: u32, x3: *const u8) -> R<2> {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let [mut x6, mut x7] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = if6cfa2182ee8fe25(l, lid0, live, x0);
	if ((x4) == (0u32)) {
		res = splat(4294967295u32);
		return res;
	}
	x5 = ia472937c579aa773(l, lid0, live, x0);
	let t0 = id5f3bfe3600ac355(l, lid0, live, x1, x2, x3);
	let t1 = splat(x4.wrapping_sub(1u32));
	x6 = t0 & t1;
	let mut t2 = live;
	loop {
		let t3 = splat(if true { u32::MAX } else { 0 });
		t2 = t2 & t3;
		if !any(&t2) { break; }
		let t4 = splat(4u32);
		let t5 = t4 * x6;
		let t6 = splat(x5);
		let t7 = t6 + t5;
		let t8 = ix_on(t2, t7);
		x7 = ld_u32(x0 as *const u8, t8, 1);
		let t9 = Z2;
		let t10 = ceq_r(x7, t9);
		let t11 = t2 & t10;
		{
			let t12 = splat(4294967295u32);
			res = bsl_r(t11, t12, res);
			live = live & !t11;
		}
		let t13 = t2 & live;
		if any(&t13) {
			let t14: R<2>;
			let t15 = bits(&t13);
			if t15.count_ones() <= 2 {
				let t16 = words2(x7);
				let t17 = words2(x1);
				let mut t18 = [0u32; 8];
				let mut t19 = t15;
				while t19 != 0 {
					let j = t19.trailing_zeros() as usize;
					t19 &= t19 - 1;
					let t20 = ib7152969f18dc84c(l, lid0, splat(u32::MAX), x0, t16[j], t17[j], x2, x3);
					t18[j] = if t20 { u32::MAX } else { 0 };
				}
				t14 = regs2(t18);
			} else {
				t14 = i3a66735e65fecdee(l, lid0, t13, x0, x7, x1, x2, x3);
			}
			let t21 = t13 & t14;
			{
				res = bsl_r(t21, x7, res);
				live = live & !t21;
			}
		}
		let t22 = t2 & live;
		let t23 = splat(1u32);
		let t24 = x6 + t23;
		let t25 = splat(x4.wrapping_sub(1u32));
		x6 = t24 & t25;
		t2 = t2 & live;
	}
	res
}

/// `kctx`.
pub(super) unsafe fn i4b04de308366e025(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> [[u8; 16]; 8] {
	let [mut x1_8, mut x1_12] = [Z2; 2];
	let mut x1_0 = Z4;
	let mut live = k;
	let mut res: [[u8; 16]; 8] = [[0u8; 16]; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x1_0 = ld_u64(x0b as *const u8, t1, 64);
	let t2 = addrs_w(x1_0, live);
	let t3 = ix_on(live, t0);
	x1_8 = ld_u32(x0b.wrapping_add(24u64 as usize) as *const u8, t3, 64);
	let t4 = ix_on(live, t0);
	x1_12 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t4, 64);
	let mut t5 = [[0u8; 16]; 8];
	let t6 = words4(x1_0);
	let t7 = words2(x1_8);
	let t8 = words2(x1_12);
	for j in 0..8 { (t5[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t6[8 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8); (t5[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t7[j]); (t5[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t8[j]); }
	for j in 0..8 { { res[j] = (((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `parts_seal`.
pub(super) unsafe fn i4b53f68289ef5c42(l: &Launch, lid0: u32, x0: *const u8, mut x1: R<2>, x2: u32, x3: u32, shared: *const u8) -> R<2> {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let [mut x5, mut x8, mut x9, mut x10, mut x11, mut x12, mut x15, mut x19, mut x20_0, mut x20_4] = [Z2; 10];
	let [mut x13, mut x14, mut x18] = [Z4; 3];
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	let t0 = iec1da483fafafada(l, lid0, splat(u32::MAX), x1, x2, shared);
	x1 = splat(t0);
	let t1 = splat(1u32);
	x5 = t1;
	let mut t2 = live;
	loop {
		let t3 = clt_r(x5, x1);
		t2 = t2 & t3;
		if !any(&t2) { break; }
		let t4 = bits(&t2);
		if t4.count_ones() <= 2 {
			let mut t5 = t4;
			while t5 != 0 {
				let j = t5.trailing_zeros() as usize;
				t5 &= t5 - 1;
				let t6 = words2(x1);
				let mut x1_j: u32 = t6[j];
				let t7 = words2(x5);
				let mut x5_j: u32 = t7[j];
				loop {
					if !(x5_j < x1_j) { break; }
					x5_j = x5_j.wrapping_shl(1u32 as u32);
				}
				let mut t8 = words2(x5);
				t8[j] = x5_j as u32;
				x5 = regs2(t8);
			}
			break;
		}
		let t9: R<2> = R(core::array::from_fn(|r| vshlq_u32(x5[r], vdupq_n_s32((1u32 & 31) as i32))));
		x5 = bsl_r(t2, t9, x5);
	}
	x6 = 2u32;
	let mut t10 = live;
	loop {
		let t11 = splat(x6);
		let t12 = cle_r(t11, x5);
		t10 = t10 & t12;
		if !any(&t10) { break; }
		let mut t13 = Z2;
		x7 = x6.wrapping_shr(1u32 as u32);
		't14: loop {
			if !(x7 > 0u32) { break; }
			let t15 = iota(x2);
			x8 = bsl_r(t10, t15, x8);
			let mut t16 = t10;
			loop {
				let t17: R<2> = R(core::array::from_fn(|r| vshlq_u32(x5[r], vdupq_n_s32(-1))));
				let t18 = clt_r(x8, t17);
				t16 = t16 & t18;
				if !any(&t16) { break; }
				let mut t19 = Z2;
				let t20 = splat(x7);
				let mut t21x = [0u32; 8];
				let mut t21y = [0u32; 8];
				for r in 0..2 { vst1q_u32(t21x.as_mut_ptr().add(4 * r), x8[r]); vst1q_u32(t21y.as_mut_ptr().add(4 * r), t20[r]); }
				for j in 0..8 { t21x[j] = (t21x[j] as u32).checked_div(t21y[j] as u32).unwrap_or(0) as u32; }
				x9 = R([vld1q_u32(t21x.as_ptr().add(0)), vld1q_u32(t21x.as_ptr().add(4))]);
				let t22 = splat(x7);
				let mut t23x = [0u32; 8];
				let mut t23y = [0u32; 8];
				for r in 0..2 { vst1q_u32(t23x.as_mut_ptr().add(4 * r), x8[r]); vst1q_u32(t23y.as_mut_ptr().add(4 * r), t22[r]); }
				for j in 0..8 { t23x[j] = (t23x[j] as u32).checked_rem(t23y[j] as u32).unwrap_or(0) as u32; }
				x10 = R([vld1q_u32(t23x.as_ptr().add(0)), vld1q_u32(t23x.as_ptr().add(4))]);
				let t24: R<2>;
				if ((x7) == ((x6).wrapping_shr((1u32) as u32))) {
					let t25 = splat(x6);
					let t26 = x9 * t25;
					t24 = t26 + x10;
				} else {
					let t27 = splat(2u32);
					let t28 = x9 * t27;
					let t29 = splat(x7);
					let t30 = t28 * t29;
					t24 = t30 + x10;
				}
				x11 = t24;
				let t31: R<2>;
				if ((x7) == ((x6).wrapping_shr((1u32) as u32))) {
					let t32 = splat(x6);
					let t33 = x9 * t32;
					let t34 = splat(x6);
					let t35 = t33 + t34;
					let t36 = t35 - t1;
					t31 = t36 - x10;
				} else {
					let t37 = splat(x7);
					t31 = x11 + t37;
				}
				x12 = t31;
				let t38 = cge_r(x12, x1);
				let t39 = t16 & t38;
				if any(&t39) {
					t19 = t19 | t39;
				}
				let t40: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t16[r], live[r]), t19[r])));
				if any(&t40) {
					let t41 = splat(8u32);
					let t42 = t41 * x11;
					let t43 = splat(336u32);
					let t44 = t43 + t42;
					let t45 = ix_on(t40, t44);
					x13 = ld_u64(x0 as *const u8, t45, 1);
					let t46 = t41 * x12;
					let t47 = t43 + t46;
					let t48 = ix_on(t40, t47);
					x14 = ld_u64(x0 as *const u8, t48, 1);
					let t49 = lt64s(x14, x13);
					let t50 = t40 & t49;
					{
						let t51 = t41 * x11;
						let t52 = t43 + t51;
						let t53 = words2(t52);
						stj_u64(t50, x14, |j| (x0 as *mut u8).add(t53[j] as usize * 1));
						let t54 = t41 * x12;
						let t55 = t43 + t54;
						let t56 = words2(t55);
						stj_u64(t50, x13, |j| (x0 as *mut u8).add(t56[j] as usize * 1));
					}
				}
				let t57 = t16 & live;
				let t58 = splat(x3);
				let t59 = x8 + t58;
				x8 = bsl_r(t57, t59, x8);
			}
			i33c4e8cd5e2c45f5(l, lid0, t10);
			x7 = x7.wrapping_shr(1u32 as u32);
		}
		let t60 = t10 & live;
		x6 = x6.wrapping_shl(1u32 as u32);
	}
	let t61 = Z2;
	x15 = t61;
	x16 = 0u32;
	let mut t62 = live;
	loop {
		let t63 = splat(x16);
		let t64 = clt_r(t63, x1);
		t62 = t62 & t64;
		if !any(&t62) { break; }
		x17 = x2.wrapping_add(x16);
		let t65 = iota(x17);
		let t66 = clt_r(t65, x1);
		let mut t67 = Z4;
		let t68 = t62 & t66;
		let t69 = t62 & !t66;
		if any(&t68) {
			let t70: R<4>;
			if (8u32) == 8u32 && ((x17.wrapping_mul(8u32).wrapping_add(336u32)) as u64) + 7 * ((8u32) as u64) <= u32::MAX as u64 && all(&t68) {
				let t71 = (x0 as *const u8).add((x17.wrapping_mul(8u32).wrapping_add(336u32) as usize) * 1);
				let t72 = vld2q_u32((t71 as *const u32).add(0));
				let t73 = vld2q_u32((t71 as *const u32).add(8));
				t70 = R([t72.0, t73.0, t72.1, t73.1]);
			} else {
				let mut t74 = Z4;
				if ((x17.wrapping_mul(8u32).wrapping_add(336u32)) as u64) + 7 * ((8u32) as u64) <= u32::MAX as u64 && all(&t68) {
					let t75 = (x0 as *const u8).add((x17.wrapping_mul(8u32).wrapping_add(336u32) as usize) * 1);
					let t76 = (8u32 as usize) * 1;
					t74 = ldj_u64(|j| t75.add(j * t76) as *const u8);
				} else {
					let t77: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x17.wrapping_mul(8u32).wrapping_add(336u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32))));
					let t78 = ix_on(t68, t77);
					t74 = ld_u64(x0 as *const u8, t78, 1);
				}
				t70 = t74;
			}
			t67 = bsl_w(t68, t70, t67);
		}
		{
			let t79 = splat64(0i64 as u64);
			t67 = bsl_w(t69, t79, t67);
		}
		x18 = t67;
		let t80 = clt_r(t65, x1);
		let t81: R<4>;
		if (8u32) == 8u32 && ((x17.wrapping_sub(1u32).wrapping_mul(8u32).wrapping_add(336u32)) as u64) + 7 * ((8u32) as u64) <= u32::MAX as u64 && all(&t62) {
			let t82 = (x0 as *const u8).add((x17.wrapping_sub(1u32).wrapping_mul(8u32).wrapping_add(336u32) as usize) * 1);
			let t83 = vld2q_u32((t82 as *const u32).add(0));
			let t84 = vld2q_u32((t82 as *const u32).add(8));
			t81 = R([t83.0, t84.0, t83.1, t84.1]);
		} else {
			let mut t85 = Z4;
			if ((x17.wrapping_sub(1u32).wrapping_mul(8u32).wrapping_add(336u32)) as u64) + 7 * ((8u32) as u64) <= u32::MAX as u64 && all(&t62) {
				let t86 = (x0 as *const u8).add((x17.wrapping_sub(1u32).wrapping_mul(8u32).wrapping_add(336u32) as usize) * 1);
				let t87 = (8u32 as usize) * 1;
				t85 = ldj_u64(|j| t86.add(j * t87) as *const u8);
			} else {
				let t88: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x17.wrapping_sub(1u32).wrapping_mul(8u32).wrapping_add(336u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32))));
				let t89 = ix_on(t62, t88);
				t85 = ld_u64(x0 as *const u8, t89, 1);
			}
			t81 = t85;
		}
		let t90 = ne64(t81, x18);
		let t91 = ceq_r(t65, t61);
		let t92 = t91 | t90;
		x19 = t80 & t92;
		let mut t93 = Z2;
		let t94 = t62 & x19;
		let t95 = t62 & !x19;
		{
			t93 = bsl_r(t94, t1, t93);
		}
		{
			t93 = bsl_r(t95, t61, t93);
		}
		let t96 = idb5e05d71bba5f16(l, lid0, t62, t93, x2, x3, shared);
		let t97 = iota(0u32);
		let t98 = ix_on(t62, t97);
		x20_0 = ld_u32((t96.as_ptr() as *const u8) as *const u8, t98, 8);
		let t99 = ix_on(t62, t97);
		x20_4 = ld_u32((t96.as_ptr() as *const u8).wrapping_add(4) as *const u8, t99, 8);
		i33c4e8cd5e2c45f5(l, lid0, t62);
		let t100 = t62 & x19;
		{
			let t101 = x15 + x20_0;
			let t102 = splat(8u32);
			let t103 = t102 * t101;
			let t104 = splat(336u32);
			let t105 = t104 + t103;
			let t106 = words2(t105);
			stj_u64(t100, x18, |j| (x0 as *mut u8).add(t106[j] as usize * 1));
		}
		let t107 = x15 + x20_4;
		x15 = bsl_r(t62, t107, x15);
		i33c4e8cd5e2c45f5(l, lid0, t62);
		let t108 = t62 & live;
		x16 = x16.wrapping_add(x3);
	}
	if (((x2) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x2) as u64) || ((0u32) as u64) > ((x2) as u64 + 7))) {
	} else {
		let t109 = iota(x2);
		let t110 = ceq_r(t109, t61);
		let t111 = live & t110;
		{
			let t112 = splat(8u32);
			let t113 = t112 * x15;
			let t114 = splat(16u32);
			let t115 = t114 + t113;
			let t116 = words2(t115);
			let t117 = bits(&t111);
			if t117 != 0 { let j = 31 - t117.leading_zeros() as usize; (x0.wrapping_add(320usize) as *mut u64).write_unaligned((t116[j] as usize).wrapping_mul(1) as u64); }
			let t118 = words2(x15);
			let t119 = bits(&t111);
			if t119 != 0 { let j = 31 - t119.leading_zeros() as usize; (x0.wrapping_add(328usize) as *mut u64).write_unaligned((t118[j] as usize).wrapping_mul(1) as u64); }
		}
	}
	res = x15;
	return res;
}

/// `clif_f16_number`.
pub(super) unsafe fn i4b7522251c5bba93(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: R<4>, x3: R<2>) -> R<2> {
	let [mut x4, mut x5, mut x6] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	let t0: R<2> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
	let t1 = ia3ea3b873bcc775e(l, lid0, live, x0, &mut (*x1), x2, 0u32, t0);
	let t2 = splat(1023u32);
	let t3 = x3 & t2;
	let t4 = ie14263f264ff1a77(l, lid0, live, x0, &mut (*x1), x2, t1, t3, 1u32);
	x4 = lo(t4);
	x5 = iba3b7b59e036cf74(l, lid0, live, x0, &mut (*x1), x2, 76u32);
	let t5 = clt_r(x4, x5);
	let t6 = live & t5;
	{
		res = bsl_r(t6, x4, res);
		live = live & !t6;
	}
	if any(&live) {
		let t7 = ia2dbc661e811cffd(l, lid0, live, x0, &mut (*x1), x2, 0u32, x3);
		x6 = lo(t7);
		let t8 = x4 - x5;
		let t9 = iba3b7b59e036cf74(l, lid0, live, x0, &mut (*x1), x2, 80u32);
		let t10 = t8 * t9;
		let t11 = x5 + t10;
		let t12 = t11 + x6;
		res = bsl_r(live, t12, res);
		live = live & !live;
	}
	res
}

