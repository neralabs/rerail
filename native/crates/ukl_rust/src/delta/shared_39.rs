//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `enc_word`.
pub(super) unsafe fn ie15a818ddd20d50a(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: *const u8, x2: R<2>, x3b: *const u8, x3i: u32, x4: R<2>, x5: R<2>, x6: R<2>) -> R<4> {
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
				let t51 = i9968910a84b4550e(l, lid0, t49, x0b, x0i, x3b, x3i, x16);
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
				x22 = ibb170065219a765a(l, lid0, t103, x0b, x0i, x3b, x3i, x20);
				let t105 = ceq_r(x4, t0);
				let mut t106 = Z4;
				let t107 = t103 & t105;
				let t108 = t103 & !t105;
				if any(&t107) {
					let t109 = i9968910a84b4550e(l, lid0, t107, x0b, x0i, x3b, x3i, x22);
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
				x24 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t132, 192);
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
						let t139 = bits(&t138);
						if t139.count_ones() <= 2 {
							let mut t140 = t139;
							while t140 != 0 {
								let j = t140.trailing_zeros() as usize;
								t140 &= t140 - 1;
								let t141 = words4(x24);
								let mut x24_j: *const u8 = ((t141[8 + j] as u64) << 32 | t141[j] as u64) as usize as *const u8;
								let t142 = words4(x26);
								let mut x26_j: u64 = (t142[8 + j] as u64) << 32 | t142[j] as u64;
								let t143 = words2(x27);
								let mut x27_j: u32 = t143[j];
								let t144 = words2(x28);
								let mut x28_j: u32 = t144[j];
								let t145 = words2(x29);
								let mut x29_j: u32 = t145[j];
								loop {
									if !(x28_j.wrapping_sub(x27_j) > 1u32) { break; }
									x29_j = x27_j.wrapping_add(x28_j).checked_div(2u32).unwrap_or(0);
									if (((x24_j.wrapping_add((((((((((((x3b as *const u8).wrapping_add((((x3i).wrapping_add(j as u32)) as usize).wrapping_mul(32))) as usize as u64)) as u64)).wrapping_add(24u64) as *const u32).read_unaligned()).wrapping_add((x29_j).wrapping_mul((((((((x3b as *const u8).wrapping_add((((x3i).wrapping_add(j as u32)) as usize).wrapping_mul(32))) as usize as u64)) as u64)).wrapping_add(28u64) as *const u32).read_unaligned()))).wrapping_add(48u32)) as u64) as usize) as *const u64).read_unaligned()) <= (x26_j)) {
										x27_j = x29_j;
									} else {
										x28_j = x29_j;
									}
								}
								let mut t146 = words2(x27);
								t146[j] = x27_j as u32;
								x27 = regs2(t146);
								let mut t147 = words2(x28);
								t147[j] = x28_j as u32;
								x28 = regs2(t147);
								let mut t148 = words2(x29);
								t148[j] = x29_j as u32;
								x29 = regs2(t148);
							}
							break;
						}
						let t149 = x28 - x27;
						let t150 = cgt_r(t149, t25);
						t138 = t138 & t150;
						if !any(&t138) { break; }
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
									let t197 = i5dff316fc1db7073(l, lid0, splat(u32::MAX), (t194[8 + j] as u64) << 32 | t194[j] as u64);
									t195[j] = t197;
								}
								t192 = regs2(t195);
							} else {
								t192 = i69949aa638a9c874(l, lid0, t184, t191);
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
									let t242 = i9968910a84b4550e(l, lid0, t238, x0b, x0i, x3b, x3i, t241);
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
									let t371 = i5dff316fc1db7073(l, lid0, splat(u32::MAX), (t368[8 + j] as u64) << 32 | t368[j] as u64);
									t369[j] = t371;
								}
								t366 = regs2(t369);
							} else {
								t366 = i69949aa638a9c874(l, lid0, t350, t365);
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
					let t402 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t401, 192);
					let t403 = ix_on(t399, t400);
					let t404 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(56u64 as usize) as *const u8, t403, 192);
					let t405: R<2> = lo(t404);
					let t406 = t402 + cat_w(t405, Z2);
					let t407 = t6 * x5;
					let t408 = ix_on(t399, t400);
					let t409 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(64u64 as usize) as *const u8, t408, 192);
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
							x55 = i9968910a84b4550e(l, lid0, t470, x0b, x0i, x3b, x3i, x53);
							x56 = t0;
							x57 = x11;
							let mut t472 = t470;
							loop {
								let t473 = bits(&t472);
								if t473.count_ones() <= 2 {
									let mut t474 = t473;
									while t474 != 0 {
										let j = t474.trailing_zeros() as usize;
										t474 &= t474 - 1;
										let t475 = words4(x50);
										let mut x50_j: *const u8 = ((t475[8 + j] as u64) << 32 | t475[j] as u64) as usize as *const u8;
										let t476 = words4(x55);
										let mut x55_j: i64 = ((t476[8 + j] as u64) << 32 | t476[j] as u64) as i64;
										let t477 = words2(x56);
										let mut x56_j: u32 = t477[j];
										let t478 = words2(x57);
										let mut x57_j: u32 = t478[j];
										let t479 = words2(x58);
										let mut x58_j: u32 = t479[j];
										loop {
											if !(x56_j < x57_j) { break; }
											x58_j = x56_j.wrapping_add(x57_j).checked_div(2u32).unwrap_or(0);
											if (((x50_j.wrapping_add((((8u32).wrapping_mul(x58_j)) as u64) as usize) as *const i64).read_unaligned()) < (x55_j)) {
												x56_j = x58_j.wrapping_add(1u32);
											} else {
												x57_j = x58_j;
											}
										}
										let mut t480 = words2(x56);
										t480[j] = x56_j as u32;
										x56 = regs2(t480);
										let mut t481 = words2(x57);
										t481[j] = x57_j as u32;
										x57 = regs2(t481);
										let mut t482 = words2(x58);
										t482[j] = x58_j as u32;
										x58 = regs2(t482);
									}
									break;
								}
								let t483 = clt_r(x56, x57);
								t472 = t472 & t483;
								if !any(&t472) { break; }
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

/// `wv_step`.
pub(super) unsafe fn ie16671381d69cfbf(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<2> {
	let mut x6: u32 = 0;
	let [mut x3, mut x4, mut x5] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i3235ebf0dfd9f4aa(l, lid0, live, x0, x1);
	let t0 = splat(24u32);
	let t1 = x3 + t0;
	let t2: R<2> = lo(t1);
	let t3 = x0 + cat_w(t2, Z2);
	x4 = lda_u32(t3, live);
	let t4 = splat(48u32);
	x5 = x3 + t4;
	x6 = 0u32;
	loop {
		let t5 = splat(x6);
		let t6 = clt_r(t5, x2);
		let t7 = splat(x6);
		let t8 = clt_r(t7, x4);
		let t9 = t6 & t8;
		let t10 = t9 & live;
		if !any(&t10) { break; }
		let t11 = splat(8u32);
		let t12 = x5 + t11;
		let t13: R<2> = lo(t12);
		let t14 = x0 + cat_w(t13, Z2);
		let t15 = lda_u32(t14, live);
		let t16 = splat(4u32);
		let t17 = t16 * t15;
		let t18 = t11 + t17;
		let t19 = t16 * t18;
		x5 = x5 + t19;
		let t20 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = x5;
	return res;
}

/// `k0_relation`.
pub(super) unsafe fn ie16778ff97bc9799(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: &mut R<4>, x3: &mut R<2>) -> R<2> {
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
	let t2: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = splat64(x0b as usize as u64) + t3;
	let t5 = cat_w(lo(t4), hi(t4));
	x4 = i7f7e7f8eb739d3e6(l, lid0, live, t5, x1, 7u32);
	let t6 = splat(4294967295u32);
	let t7 = ceq_r(x4, t6);
	let t8 = live & t7;
	if any(&t8) {
		let mut t9 = t8;
		loop {
			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t9, x1, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
			let t10 = splat(3u32);
			res = bsl_r(t9, t10, res);
			live = live & !t9;
			t9 = t9 & live;
			if any(&t9) {
				let t11 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				t9 = t9 & t11;
			}
			if !any(&t9) { break; }
		}
	}
	if any(&live) {
		let t12: R<4>;
		let t13 = bits(&live);
		if t13.count_ones() <= 2 {
			let t14 = words2(x4);
			let mut t15 = [0u32; 16];
			let mut t16 = t13;
			while t16 != 0 {
				let j = t16.trailing_zeros() as usize;
				t16 &= t16 - 1;
				let t17 = i64bc8b8e42ae5ebb(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t14[j]);
				let t18: u64 = t17 as u64;
				t15[j] = t18 as u32;
				t15[8 + j] = (t18 >> 32) as u32;
			}
			t12 = regs4(t15);
		} else {
			t12 = i30b1449c4dfc3628(l, lid0, live, x0b, x0i, x4);
		}
		(*(core::ptr::addr_of_mut!(*x2) as *mut [R<4>; 1]))[0] = bsl_w(live, t12, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<4>; 1]))[0]);
		res = bsl_r(live, t6, res);
		live = live & !live;
	}
	res
}

/// `wave_semi_count_items_n`.
#[inline]
pub(super) unsafe fn ie20bbb39a8cbf658(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = ib088d4c63183690b(l, lid0, live, t0);
	return res;
}

/// `wv_find`.
pub(super) unsafe fn ie222e5d85f2e6b8b(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: *const u8, x8: R<2>, x9: R<2>, x10: R<2>, x11: u32, x12: u32) -> R<2> {
	let mut x13: u32 = 0;
	let mut x15: u32 = 0;
	let [mut x14, mut x16] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x13 = (x7.wrapping_add(320usize) as *const u32).read_unaligned().wrapping_sub(1u32);
	let t0 = i413ee7581d1f3b44(l, lid0, live, arg0, x1, x2, x3, x4, x5, x6, x8, x9, x10);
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
			let t18 = ia50ac5de61692620(l, lid0, t15, arg0, x1, x2, x3, x4, x5, x6, x8, x9, x10, t17, x11, x12);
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

/// `atom_is`.
pub(super) unsafe fn ie23573a2fb38bb3f(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: *const u8) -> R<2> {
    let a0: u32 = (x2.wrapping_add(8usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x4, mut x5, mut x6, mut x7, mut x8] = [Z2; 5];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = ib161abb0e61ee47a(l, lid0, live, x0, 88u32, 1u32);
	let t0 = Z2;
	let t1 = ceq_r(x1, t0);
	let mut t2 = Z2;
	let t3 = live & t1;
	let t4 = live & !t1;
	{
		t2 = bsl_r(t3, t0, t2);
	}
	if any(&t4) {
		let t5 = splat(1u32);
		let t6 = x1 - t5;
		let t7: R<2>;
		let t8 = bits(&t4);
		if t8.count_ones() <= 2 {
			let t9 = words2(t6);
			let mut t10 = [0u32; 8];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i8789064763663711(l, lid0, splat(u32::MAX), x0, t9[j]);
				t10[j] = t12;
			}
			t7 = regs2(t10);
		} else {
			t7 = i85189773dee835a0(l, lid0, t4, x0, t6);
		}
		t2 = bsl_r(t4, t7, t2);
	}
	x4 = t2;
	x5 = i85189773dee835a0(l, lid0, live, x0, x1);
	x6 = splat(a0);
	let mut t13 = live;
	loop {
		let t14 = i7f1a38ec8da207b9(l, lid0, t13, x2, &mut x6, &mut x7);
		x8 = bsl_r(t13, t14, x8);
		let t15 = cne_r(t14, t0);
		let t16 = splat(4294967295u32);
		let t17 = cne_r(x8, t16);
		let t18 = t15 & t17;
		t13 = t13 & t18;
		if !any(&t13) { break; }
		x9 = 0u32;
		let mut t19 = t13;
		loop {
			let t20 = splat(x9);
			let t21 = clt_r(t20, x8);
			t19 = t19 & t21;
			if !any(&t19) { break; }
			let t22 = cge_r(x4, x5);
			let t23 = splat(x3);
			let t24 = t23 + x4;
			let t25 = ix_on(t19, t24);
			let t26 = ld_u8(a1 as *const u8, t25, 1);
			let t27: R<2> = R(core::array::from_fn(|r| vshlq_u32(x7[r], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x9) & 31) as i32)))));
			let t28 = splat(255u32);
			let t29 = t27 & t28;
			let t30 = cne_r(t26, t29);
			let t31 = t22 | t30;
			let t32 = t31 & t19;
			if any(&t32) {
				let t33 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t19, t33, res);
				live = live & !t19;
			}
			let t34 = t19 & live;
			let t35 = x9;
			x9 = x9.wrapping_add(1u32);
			let t36 = x4;
			x4 = x4 - t34;
			t19 = t19 & live;
		}
		t13 = t13 & live;
	}
	if any(&live) {
		let t37 = ceq_r(x8, t0);
		let t38 = ceq_r(x4, x5);
		let t39 = t37 & t38;
		res = bsl_r(live, t39, res);
		return res;
	}
	res
}

/// `fx_rounds_own`.
pub(super) unsafe fn ie2683c70c839e9cc(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1b: *const u8, x1i: u32, x2: R<2>) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = iefb6063232ccadc4(l, lid0, live, x0, x1b, x1i, x2);
	let t0 = splat(4294967295u32);
	let t1 = cne_r(x3, t0);
	let t2 = iota(x1i);
	let t3 = ix_on(live, t2);
	let t4 = ld_u32(x1b.wrapping_add(32u64 as usize) as *const u8, t3, 88);
	let t5 = Z2;
	let t6 = cne_r(t4, t5);
	let t7 = t1 & t6;
	let t8 = live & t7;
	let mut t9: R<2> = t7;
	if any(&t8) {
		let t10 = ix_on(t8, t2);
		let t11 = ld_u32(x1b.wrapping_add(28u64 as usize) as *const u8, t10, 88);
		let t12 = splat(8u32);
		let t13 = t11 * t12;
		let t14 = t13 + x3;
		let t15: R<2>;
		let t16 = bits(&t8);
		if t16.count_ones() <= 2 {
			let t17 = words4(x0);
			let t18 = words2(t14);
			let mut t19 = [0u32; 8];
			let mut t20 = t16;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = icc4d9245d95b658a(l, lid0, splat(u32::MAX), ((t17[8 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8, t18[j]);
				t19[j] = if t21 { u32::MAX } else { 0 };
			}
			t15 = regs2(t19);
		} else {
			t15 = i8012ae76150c141c(l, lid0, t8, x0, t14);
		}
		t9 = bsl_r(t8, t15, t9);
	}
	let mut t22 = Z2;
	let t23 = live & t9;
	let t24 = live & !t9;
	{
		t22 = bsl_r(t23, x3, t22);
	}
	{
		t22 = bsl_r(t24, t0, t22);
	}
	res = t22;
	return res;
}

/// `state_serves`.
pub(super) unsafe fn ie2bdbb0afea8115c(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: u32, x2: u64, x3: u32) -> bool {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	if ((x3) == (0u32)) {
		res = 0i32 != 0;
		return res;
	}
	x4 = x1;
	't0: loop {
		if !(x4 != 4294967295u32) { break; }
		let t1 = i73e42819266dde6d(l, lid0, live, arg0, x4);
		let t2 = i6bab11052000fd37(l, lid0, live, t1.as_ptr(), x2, x3);
		if !(t2) {
			res = 0i32 != 0;
			return res;
		}
		x4 = (t1.as_ptr().wrapping_add(52usize) as *const u32).read_unaligned();
	}
	res = 1i32 != 0;
	return res;
}

/// `po_added`.
pub(super) unsafe fn ie2c832c858e9e525(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2: R<4>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = id985a16a08bfb1f8(l, lid0, live, x0b, x0i);
	let t1 = i616d0a8b86b7a04e(l, lid0, live, x2, t0);
	let t2 = i439aef31cc1a78b9(l, lid0, live, x1, t1);
	let t3 = iota(x0i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t4, 40);
	let t6 = splat64(65536u64);
	let t7 = i2854e9782280abb1(l, lid0, live, t5, t6);
	res = i439aef31cc1a78b9(l, lid0, live, t2, t7);
	return res;
}

/// `cache_index_room`.
pub(super) unsafe fn ie2d6c786589e560b(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
	let mut x1: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = if6cfa2182ee8fe25(l, lid0, live, x0);
	x1 = 2u32.wrapping_mul(t0);
	let t1 = i27e58c64bb71e7c3(l, lid0, live, x0);
	let t2: u32;
	if t1 {
		let t3: u32;
		if ((x1) > (16u32)) {
			t3 = x1;
		} else {
			t3 = 16u32;
		}
		t2 = 32u32.wrapping_add(4u32.wrapping_mul(t3));
	} else {
		t2 = 0u32;
	}
	res = t2;
	return res;
}

/// `clif_f16_first_child`.
pub(super) unsafe fn ie34c4b48ba7d2636(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i38c0e33d6ec6cb7e(l, lid0, live, x0, x1, x2);
	let t1 = splat(1u32);
	let t2 = cgt_r(t0, t1);
	let mut t3 = Z2;
	let t4 = live & t2;
	let t5 = live & !t2;
	{
		let t6 = splat(x2.wrapping_add(1u32));
		t3 = bsl_r(t4, t6, t3);
	}
	{
		let t7 = splat(4294967295u32);
		t3 = bsl_r(t5, t7, t3);
	}
	res = t3;
	return res;
}

/// `order_passes_items_n`.
pub(super) unsafe fn ie3a42947ca1a5272(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: *const u8 = core::ptr::null();
	let mut x6_108: u32 = 0;
	let mut x6_128: u32 = 0;
	let mut x6_136: bool = false;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i8ad9f81663debd9f(l, lid0, live, arg0, x1, x2);
	x6_108 = (t0.as_ptr().wrapping_add(108) as *const u32).read_unaligned();
	x6_128 = (t0.as_ptr().wrapping_add(128) as *const u32).read_unaligned();
	x6_136 = (t0.as_ptr().wrapping_add(136) as *const bool).read_unaligned();
	x7 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t1: u32;
	if x6_136 {
		t1 = 0u32;
	} else {
		t1 = i87c56e5e4d20cdae(l, lid0, live, x7, x6_128, x6_108);
	}
	res = t1;
	return res;
}

/// `enc_dict`.
pub(super) unsafe fn ie4020125c3df1afa(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> [u8; 64] {
    let a0: u32 = (x0.wrapping_add(84usize) as *const u32).read_unaligned();
    let a1: i64 = (x0 as *const i64).read_unaligned();
    let a2: bool = (x0.wrapping_add(88usize) as *const bool).read_unaligned();
    let a3: u32 = (x0.wrapping_add(160usize) as *const u32).read_unaligned();
    let a4: u64 = (x0.wrapping_add(240usize) as *const u64).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u64 = 0;
	let mut x5: u64 = 0;
	let mut x2_0: u32 = 0;
	let mut x2_4: u32 = 0;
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
	let mut x2_48: u64 = 0;
	let mut x2_56: u64 = 0;
	let mut live = k;
	let mut res: [u8; 64] = [0u8; 64];
	if !any(&live) { return res; }
	let t0 = i1c37e5db077bc1a4(l, lid0, live, a0, a1);
	x2_0 = (t0.as_ptr() as *const u32).read_unaligned();
	x2_4 = (t0.as_ptr().wrapping_add(4) as *const u32).read_unaligned();
	x2_8 = (t0.as_ptr().wrapping_add(8) as *const u32).read_unaligned();
	x2_12 = (t0.as_ptr().wrapping_add(12) as *const u32).read_unaligned();
	x2_16 = (t0.as_ptr().wrapping_add(16) as *const u32).read_unaligned();
	x2_20 = (t0.as_ptr().wrapping_add(20) as *const u32).read_unaligned();
	x2_24 = (t0.as_ptr().wrapping_add(24) as *const u32).read_unaligned();
	x2_28 = (t0.as_ptr().wrapping_add(28) as *const u32).read_unaligned();
	x2_32 = (t0.as_ptr().wrapping_add(32) as *const u32).read_unaligned();
	x2_36 = (t0.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
	x2_40 = (t0.as_ptr().wrapping_add(40) as *const u32).read_unaligned();
	x2_44 = (t0.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
	x2_48 = (t0.as_ptr().wrapping_add(48) as *const u64).read_unaligned();
	x2_56 = (t0.as_ptr().wrapping_add(56) as *const u64).read_unaligned();
	let mut t1: bool = a2;
	if !t1 {
		t1 = x1 < 2u32;
	}
	if t1 {
		let mut t2 = [0u8; 64];
		(t2.as_mut_ptr().add(0) as *mut u32).write_unaligned(x2_0);
		(t2.as_mut_ptr().add(4) as *mut u32).write_unaligned(x2_4);
		(t2.as_mut_ptr().add(8) as *mut u32).write_unaligned(x2_8);
		(t2.as_mut_ptr().add(12) as *mut u32).write_unaligned(x2_12);
		(t2.as_mut_ptr().add(16) as *mut u32).write_unaligned(x2_16);
		(t2.as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20);
		(t2.as_mut_ptr().add(24) as *mut u32).write_unaligned(x2_24);
		(t2.as_mut_ptr().add(28) as *mut u32).write_unaligned(x2_28);
		(t2.as_mut_ptr().add(32) as *mut u32).write_unaligned(x2_32);
		(t2.as_mut_ptr().add(36) as *mut u32).write_unaligned(x2_36);
		(t2.as_mut_ptr().add(40) as *mut u32).write_unaligned(x2_40);
		(t2.as_mut_ptr().add(44) as *mut u32).write_unaligned(x2_44);
		(t2.as_mut_ptr().add(48) as *mut u64).write_unaligned(x2_48);
		(t2.as_mut_ptr().add(56) as *mut u64).write_unaligned(x2_56);
		res = (t2.as_ptr() as *const [u8; 64]).read_unaligned();
		return res;
	}
	x3 = i5dff316fc1db7073(l, lid0, live, x1.wrapping_sub(1u32) as u64);
	x4 = ic5274842bcb4f6c2(l, lid0, live, a0 as u64, x3);
	x5 = ic5274842bcb4f6c2(l, lid0, live, x1 as u64, a3);
	if (((x4).wrapping_add(x5)) >= (a4)) {
		let mut t3 = [0u8; 64];
		(t3.as_mut_ptr().add(0) as *mut u32).write_unaligned(x2_0);
		(t3.as_mut_ptr().add(4) as *mut u32).write_unaligned(x2_4);
		(t3.as_mut_ptr().add(8) as *mut u32).write_unaligned(x2_8);
		(t3.as_mut_ptr().add(12) as *mut u32).write_unaligned(x2_12);
		(t3.as_mut_ptr().add(16) as *mut u32).write_unaligned(x2_16);
		(t3.as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20);
		(t3.as_mut_ptr().add(24) as *mut u32).write_unaligned(x2_24);
		(t3.as_mut_ptr().add(28) as *mut u32).write_unaligned(x2_28);
		(t3.as_mut_ptr().add(32) as *mut u32).write_unaligned(x2_32);
		(t3.as_mut_ptr().add(36) as *mut u32).write_unaligned(x2_36);
		(t3.as_mut_ptr().add(40) as *mut u32).write_unaligned(x2_40);
		(t3.as_mut_ptr().add(44) as *mut u32).write_unaligned(x2_44);
		(t3.as_mut_ptr().add(48) as *mut u64).write_unaligned(x2_48);
		(t3.as_mut_ptr().add(56) as *mut u64).write_unaligned(x2_56);
		res = (t3.as_ptr() as *const [u8; 64]).read_unaligned();
		return res;
	}
	x2_0 = 5u32;
	x2_4 = a3;
	x2_8 = x3;
	x2_12 = x1;
	x2_48 = x4;
	x2_56 = x5;
	let mut t4 = [0u8; 64];
	(t4.as_mut_ptr().add(0) as *mut u32).write_unaligned(x2_0);
	(t4.as_mut_ptr().add(4) as *mut u32).write_unaligned(x2_4);
	(t4.as_mut_ptr().add(8) as *mut u32).write_unaligned(x2_8);
	(t4.as_mut_ptr().add(12) as *mut u32).write_unaligned(x2_12);
	(t4.as_mut_ptr().add(16) as *mut u32).write_unaligned(x2_16);
	(t4.as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20);
	(t4.as_mut_ptr().add(24) as *mut u32).write_unaligned(x2_24);
	(t4.as_mut_ptr().add(28) as *mut u32).write_unaligned(x2_28);
	(t4.as_mut_ptr().add(32) as *mut u32).write_unaligned(x2_32);
	(t4.as_mut_ptr().add(36) as *mut u32).write_unaligned(x2_36);
	(t4.as_mut_ptr().add(40) as *mut u32).write_unaligned(x2_40);
	(t4.as_mut_ptr().add(44) as *mut u32).write_unaligned(x2_44);
	(t4.as_mut_ptr().add(48) as *mut u64).write_unaligned(x2_48);
	(t4.as_mut_ptr().add(56) as *mut u64).write_unaligned(x2_56);
	res = (t4.as_ptr() as *const [u8; 64]).read_unaligned();
	return res;
}

/// `probe_cmp`.
pub(super) unsafe fn ie41b81d4449c6e5e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>, x3: R<2>) -> R<2> {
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
		x5 = ic01afdb743c16e98(l, lid0, t0, x1, x2, t3);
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

/// `ix_place`.
pub(super) unsafe fn ie456531a7032b847(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2: R<2>, x3: R<2>, x4: R<2>, x5: R<2>) -> R<2> {
	let [mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15] = [Z2; 10];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(16u32);
	x6 = x4 * t0;
	let mut t1x = [0u32; 8];
	let mut t1y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t1x.as_mut_ptr().add(4 * r), x5[r]); vst1q_u32(t1y.as_mut_ptr().add(4 * r), x6[r]); }
	for j in 0..8 { t1x[j] = (t1x[j] as u32).checked_div(t1y[j] as u32).unwrap_or(0) as u32; }
	let t2: R<2> = R([vld1q_u32(t1x.as_ptr().add(0)), vld1q_u32(t1x.as_ptr().add(4))]);
	x7 = t2 * x6;
	let mut t3x = [0u32; 8];
	let mut t3y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t3x.as_mut_ptr().add(4 * r), x5[r]); vst1q_u32(t3y.as_mut_ptr().add(4 * r), x4[r]); }
	for j in 0..8 { t3x[j] = (t3x[j] as u32).checked_div(t3y[j] as u32).unwrap_or(0) as u32; }
	let t4: R<2> = R([vld1q_u32(t3x.as_ptr().add(0)), vld1q_u32(t3x.as_ptr().add(4))]);
	x8 = t4 * x4;
	let t5 = splat(4u32);
	let t6 = t5 * x5;
	let t7 = x2 + t6;
	let t8: R<2> = lo(t7);
	let t9 = x1 + cat_w(t8, Z2);
	x9 = lda_u32(t9, live);
	let t10 = x5 - x8;
	x10 = x7 + t10;
	let t11 = x3 - x7;
	let t12 = clt_r(t11, x6);
	let mut t13 = Z2;
	let t14 = live & t12;
	let t15 = live & !t12;
	{
		t13 = bsl_r(t14, x3, t13);
	}
	{
		let t16 = x7 + x6;
		t13 = bsl_r(t15, t16, t13);
	}
	x11 = t13;
	x12 = x7;
	let mut t17 = live;
	loop {
		let t18 = clt_r(x12, x11);
		t17 = t17 & t18;
		if !any(&t17) { break; }
		let mut t19 = Z2;
		let t20 = ceq_r(x12, x8);
		let t21 = t17 & t20;
		if any(&t21) {
			t19 = t19 | t21;
		}
		let t22: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t17[r], live[r]), t19[r])));
		if any(&t22) {
			x13 = x12;
			let t23 = x11 - x12;
			let t24 = clt_r(t23, x4);
			let mut t25 = Z2;
			let t26 = t22 & t24;
			let t27 = t22 & !t24;
			{
				t25 = bsl_r(t26, x11, t25);
			}
			{
				let t28 = x12 + x4;
				t25 = bsl_r(t27, t28, t25);
			}
			x14 = t25;
			let mut t29 = t22;
			loop {
				let t30 = clt_r(x13, x14);
				t29 = t29 & t30;
				if !any(&t29) { break; }
				let t31 = x13 + x14;
				x15 = R(core::array::from_fn(|r| vshlq_u32(t31[r], vdupq_n_s32(-1))));
				let t32 = t5 * x15;
				let t33 = x2 + t32;
				let t34: R<2> = lo(t33);
				let t35 = x1 + cat_w(t34, Z2);
				let t36 = lda_u32(t35, t29);
				let t37 = i631c25e0e9f17611(l, lid0, t29, x0b, x0i, t36, x9);
				let t38 = t29 & t37;
				{
					let t39 = splat(1u32);
					let t40 = x15 + t39;
					x13 = bsl_r(t38, t40, x13);
				}
				let t41 = t29 & !t37;
				{
					x14 = bsl_r(t41, x15, x14);
				}
			}
			let t42 = x13 - x12;
			let t43 = x10 + t42;
			x10 = bsl_r(t22, t43, x10);
		}
		let t44 = t17 & live;
		let t45 = x12 + x4;
		x12 = bsl_r(t44, t45, x12);
	}
	res = x10;
	return res;
}

/// `runs_nets`.
#[inline]
pub(super) unsafe fn ie4787f40faf932a0(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> *const u8 {
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	res = x0.wrapping_add((x0.wrapping_add(624usize) as *const u64).read_unaligned() as usize);
	return res;
}

/// `src_get`.
pub(super) unsafe fn ie4a0f46a45b6f16d(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<4> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z2; 2];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 48);
	let t3 = ne64(t2, splat64(0u64));
	let t4 = live & t3;
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t5, 48);
		let t7: R<4>;
		let t8 = bits(&t4);
		if t8.count_ones() <= 2 {
			let t9 = words4(t6);
			let t10 = words2(x1);
			let t11 = words2(x2);
			let mut t12 = [0u32; 16];
			let mut t13 = t8;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j], t11[j]);
				let t15: u64 = t14 as u64;
				t12[j] = t15 as u32;
				t12[8 + j] = (t15 >> 32) as u32;
			}
			t7 = regs4(t12);
		} else {
			t7 = i1c5ec8f209decd30(l, lid0, t4, t6, x1, x2);
		}
		res = bsl_w(t4, t7, res);
		live = live & !t4;
	}
	if any(&live) {
		let t16 = ic1fca8baeddcb2ef(l, lid0, live, x0b, x0i, x1, &mut x3, &mut x4);
		let mut t17 = Z4;
		let t18 = live & x4;
		let t19 = live & !x4;
		if any(&t18) {
			let t20 = ix_on(t18, t0);
			let t21 = ld_u64(x0b as *const u8, t20, 48);
			let t22 = ix_on(t18, t0);
			let t23 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t22, 48);
			let t24 = ib22974c45b223b2c(l, lid0, t18, t21, t23, x3, x2);
			t17 = bsl_w(t18, t24, t17);
		}
		if any(&t19) {
			let t25 = id32b86ce211559fa(l, lid0, t19, t16.as_ptr() as *const u8, 0u32, x3, x2);
			t17 = bsl_w(t19, t25, t17);
		}
		res = bsl_w(live, t17, res);
		live = live & !live;
	}
	res
}

/// `sk_share`.
#[inline]
pub(super) unsafe fn ie4a2ab6ed93f6271(l: &Launch, lid0: u32, k: R<2>, x0: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	let t0: u64;
	if ((x0) > (40u32)) {
		t0 = 0u64;
	} else {
		t0 = 1u64.wrapping_shl((40u32.wrapping_sub(x0) as u64) as u32);
	}
	res = t0;
	return res;
}

/// `pl_fold`.
pub(super) unsafe fn ie4c5b139830a2950(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: u32) {
	let mut x11: u32 = 0;
	let mut x16: u32 = 0;
	let mut x22: u32 = 0;
	let mut x24: u32 = 0;
	let mut x30: u32 = 0;
	let mut x36: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x12, mut x15, mut x21, mut x23, mut x25, mut x26, mut x27, mut x28, mut x29] = [Z2; 15];
	let [mut x13, mut x14, mut x17, mut x18, mut x19, mut x20, mut x31, mut x32, mut x33, mut x34, mut x35, mut x37, mut x38] = [Z4; 13];
	let mut live = k;
	if !any(&live) { return; }
	x5 = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x4.wrapping_mul(1704u32).wrapping_add(336u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(1704u32))));
	let t0: R<2>;
	if (4u32) == 4u32 && ((x4.wrapping_mul(4u32).wrapping_add((x1.wrapping_add(488usize) as *const u32).read_unaligned())) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
		let t1 = (x1 as *const u8).add((x4.wrapping_mul(4u32).wrapping_add((x1.wrapping_add(488usize) as *const u32).read_unaligned()) as usize) * 1);
		t0 = R(core::array::from_fn(|r| vld1q_u32((t1 as *const u32).add(4 * r))));
	} else {
		let mut t2 = Z2;
		if ((x4.wrapping_mul(4u32).wrapping_add((x1.wrapping_add(488usize) as *const u32).read_unaligned())) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
			let t3 = (x1 as *const u8).add((x4.wrapping_mul(4u32).wrapping_add((x1.wrapping_add(488usize) as *const u32).read_unaligned()) as usize) * 1);
			let t4 = (4u32 as usize) * 1;
			t2 = ldj_u32(|j| t3.add(j * t4) as *const u8);
		} else {
			let t5: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x4.wrapping_mul(4u32).wrapping_add((x1.wrapping_add(488usize) as *const u32).read_unaligned())), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
			let t6 = ix_on(live, t5);
			t2 = ld_u32(x1 as *const u8, t6, 1);
		}
		t0 = t2;
	}
	x6 = t0;
	let t7 = splat(416u32);
	let t8 = x5 + t7;
	let t9 = Z2;
	let t10 = words2(t8);
	stj_u32(live, t9, |j| (x3 as *mut u8).add(t10[j] as usize * 1));
	let t11 = splat(16u32);
	let t12 = x6 + t11;
	let t13 = ix_on(live, t12);
	x7 = ld_u32(x1 as *const u8, t13, 1);
	let t14 = splat(20u32);
	let t15 = x6 + t14;
	let t16 = ix_on(live, t15);
	x8 = ld_u32(x1 as *const u8, t16, 1);
	let t17 = splat(36u32);
	let t18 = x6 + t17;
	let t19 = ix_on(live, t18);
	x9 = ld_u32(x1 as *const u8, t19, 1);
	let t20 = splat(24u32);
	let t21 = x6 + t20;
	let t22 = ix_on(live, t21);
	x10 = ld_u32(x1 as *const u8, t22, 1);
	let t23 = ceq_r(x8, t9);
	let t24 = t11 * x9;
	let t25 = splat(1200u32);
	let t26 = t25 + t24;
	let t27 = splat(12u32);
	let t28 = t26 + t27;
	let t29 = ix_on(live, t28);
	let t30 = ld_u32(x1 as *const u8, t29, 1);
	let t31 = cne_r(t30, t9);
	let t32 = t23 | t31;
	let t33 = live & t32;
	{
		live = live & !t33;
	}
	if any(&live) {
		let t34 = iota(x4);
		let t35 = i49167fe66cfa7815(l, lid0, live, x0, x1, x2, x3, t34, x6);
		let t36 = i400d7b5e9d4f446f(l, lid0, live, x3, x5, 0u32);
		x12 = ne64(t36, splat64(0u64));
		x13 = i400d7b5e9d4f446f(l, lid0, live, x3, x5, 1u32);
		x14 = splat64(0u64);
		let t37 = splat(48u32);
		x15 = x6 + t37;
		x16 = 0u32;
		let mut t38 = live;
		loop {
			let t39 = splat(x16);
			let t40 = clt_r(t39, x10);
			let t41 = splat(if x16 < 64u32 { u32::MAX } else { 0 });
			let t42 = t40 & t41;
			t38 = t38 & t42;
			if !any(&t38) { break; }
			let t43: R<4>;
			let t44 = bits(&t38);
			if t44.count_ones() <= 2 {
				let t45 = words2(x5);
				let mut t46 = [0u32; 16];
				let mut t47 = t44;
				while t47 != 0 {
					let j = t47.trailing_zeros() as usize;
					t47 &= t47 - 1;
					let t48 = i2d05040db15fc7f8(l, lid0, splat(u32::MAX), x3, t45[j], x16);
					let t49: u64 = t48;
					t46[j] = t49 as u32;
					t46[8 + j] = (t49 >> 32) as u32;
				}
				t43 = regs4(t46);
			} else {
				t43 = i400d7b5e9d4f446f(l, lid0, t38, x3, x5, x16);
			}
			x17 = t43;
			let t50 = splat(680u32);
			let t51 = x5 + t50;
			let t52 = splat(4u32.wrapping_mul(x16));
			let t53 = t51 + t52;
			let t54 = ix_on(t38, t53);
			let t55 = ld_u32(x3 as *const u8, t54, 1);
			x18 = cat_w(lo(t55), Z2);
			let t56 = lt64(splat64(0u64), x17);
			let t57 = t38 & t56;
			if any(&t57) {
				let t58 = x17 + x18;
				let t59: R<4>;
				let t60 = bits(&t57);
				if t60.count_ones() <= 2 {
					let t61 = words4(x14);
					let t62 = words4(t58);
					let mut t63 = [0u32; 16];
					let mut t64 = t60;
					while t64 != 0 {
						let j = t64.trailing_zeros() as usize;
						t64 &= t64 - 1;
						let t65 = i3945503ec1602e5e(l, lid0, splat(u32::MAX), (t61[8 + j] as u64) << 32 | t61[j] as u64, (t62[8 + j] as u64) << 32 | t62[j] as u64);
						let t66: u64 = t65;
						t63[j] = t66 as u32;
						t63[8 + j] = (t66 >> 32) as u32;
					}
					t59 = regs4(t63);
				} else {
					t59 = i439aef31cc1a78b9(l, lid0, t57, x14, t58);
				}
				x14 = bsl_w(t57, t59, x14);
				let t67 = x15 + t11;
				let t68 = ix_on(t57, t67);
				let t69 = ld_u32(x1 as *const u8, t68, 1);
				x19 = sx64(t69);
				let t70 = x15 + t14;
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
					let t77 = ld_u32((t35.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t76, 56);
					let t78 = splat(x22);
					let t79 = clt_r(t78, t77);
					let t80 = ceq_r(x21, t73);
					let t81 = t79 & t80;
					t74 = t74 & t81;
					if !any(&t74) { break; }
					let t82 = ix_on(t74, t75);
					let t83 = ld_u64((t35.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t82, 56);
					let t84 = ix_on(t74, t75);
					let t85 = ld_u64((t35.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t84, 56);
					let t86 = splat(x22);
					x23 = i872f4f810860ad31(l, lid0, t74, x0, t83, t85, t86);
					let t87 = i13051206617fb895(l, lid0, t74, x0, x23);
					let t88 = eq64(t87, x19);
					let t89 = t74 & t88;
					let mut t90: R<2> = t88;
					if any(&t89) {
						let t91 = i01879d3765351561(l, lid0, t89, x0, x23);
						let t92 = eq64(t91, x20);
						t90 = bsl_r(t89, t92, t90);
					}
					let t93 = t74 & t90;
					{
						let t94 = splat(x22);
						x21 = bsl_r(t93, t94, x21);
					}
					let t95 = t74 & live;
					let t96 = x22;
					x22 = x22.wrapping_add(1u32);
				}
				let t97 = cne_r(x21, t73);
				let t98 = t57 & t97;
				if any(&t98) {
					let t99: R<4>;
					let t100 = bits(&t98);
					if t100.count_ones() <= 2 {
						let t101 = words2(x5);
						let mut t102 = [0u32; 16];
						let mut t103 = t100;
						while t103 != 0 {
							let j = t103.trailing_zeros() as usize;
							t103 &= t103 - 1;
							let t104 = i2d05040db15fc7f8(l, lid0, splat(u32::MAX), x3, t101[j], x16.wrapping_add(1u32));
							let t105: u64 = t104;
							t102[j] = t105 as u32;
							t102[8 + j] = (t105 >> 32) as u32;
						}
						t99 = regs4(t102);
					} else {
						t99 = i400d7b5e9d4f446f(l, lid0, t98, x3, x5, x16.wrapping_add(1u32));
					}
					let t106: R<4>;
					let t107 = bits(&t98);
					if t107.count_ones() <= 2 {
						let t108 = words4(t99);
						let mut t109 = [0u32; 16];
						let mut t110 = t107;
						while t110 != 0 {
							let j = t110.trailing_zeros() as usize;
							t110 &= t110 - 1;
							let t111 = ice0ab666fb82e7e9(l, lid0, splat(u32::MAX), (t108[8 + j] as u64) << 32 | t108[j] as u64, 65536u64);
							let t112: u64 = t111;
							t109[j] = t112 as u32;
							t109[8 + j] = (t112 >> 32) as u32;
						}
						t106 = regs4(t109);
					} else {
						let t113 = splat64(65536u64);
						t106 = i2854e9782280abb1(l, lid0, t98, t99, t113);
					}
					let (mut t114xl, mut t114xh, mut t114yl, mut t114yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
					vst1q_u32(t114xl.as_mut_ptr().add(0), t106[0]); vst1q_u32(t114xh.as_mut_ptr().add(0), t106[2]); vst1q_u32(t114yl.as_mut_ptr().add(0), x17[0]); vst1q_u32(t114yh.as_mut_ptr().add(0), x17[2]);
					vst1q_u32(t114xl.as_mut_ptr().add(4), t106[1]); vst1q_u32(t114xh.as_mut_ptr().add(4), t106[3]); vst1q_u32(t114yl.as_mut_ptr().add(4), x17[1]); vst1q_u32(t114yh.as_mut_ptr().add(4), x17[3]);
					for j in 0..8 { let q = (((t114xh[j] as u64) << 32 | t114xl[j] as u64) as u64).checked_div(((t114yh[j] as u64) << 32 | t114yl[j] as u64) as u64).unwrap_or(0) as u64; t114xl[j] = q as u32; t114xh[j] = (q >> 32) as u32; }
					let t115: R<2> = R([vld1q_u32(t114xl.as_ptr().add(0)), vld1q_u32(t114xl.as_ptr().add(4))]);
					let t116: R<2> = R([vld1q_u32(t114xh.as_ptr().add(0)), vld1q_u32(t114xh.as_ptr().add(4))]);
					let t117 = cat_w(t115, t116);
					let t118 = splat(936u32);
					let t119 = x5 + t118;
					let t120 = splat(8u32);
					let t121 = t120 * x21;
					let t122 = t119 + t121;
					let t123 = words2(t122);
					stj_u64(t98, t117, |j| (x3 as *mut u8).add(t123[j] as usize * 1));
					let t124 = splat(28u32);
					let t125 = x15 + t124;
					let t126 = ix_on(t98, t125);
					let t127 = ld_u32(x1 as *const u8, t126, 1);
					let t128 = splat(1448u32);
					let t129 = x5 + t128;
					let t130 = splat(4u32);
					let t131 = t130 * x21;
					let t132 = t129 + t131;
					let t133 = words2(t132);
					stj_u32(t98, t127, |j| (x3 as *mut u8).add(t133[j] as usize * 1));
				}
			}
			let t134 = splat(8u32);
			let t135 = x15 + t134;
			let t136 = ix_on(t38, t135);
			let t137 = ld_u32(x1 as *const u8, t136, 1);
			let t138 = splat(4u32);
			let t139 = t138 * t137;
			let t140 = t134 + t139;
			let t141 = t138 * t140;
			x15 = x15 + t141;
			let t142 = t38 & live;
			let t143 = x16;
			x16 = x16.wrapping_add(1u32);
		}
		x24 = 0u32;
		let mut t144 = live;
		loop {
			let t145 = splat(1u32);
			let t146 = x10 + t145;
			let t147 = splat(x24);
			let t148 = clt_r(t147, t146);
			let t149 = splat(if x24 < 64u32 { u32::MAX } else { 0 });
			let t150 = t148 & t149;
			t144 = t144 & t150;
			if !any(&t144) { break; }
			let t151 = splat(424u32);
			let t152 = x5 + t151;
			let t153 = splat(4u32.wrapping_mul(x24));
			let t154 = t152 + t153;
			let t155 = words2(t154);
			stj_u32(t144, t9, |j| (x3 as *mut u8).add(t155[j] as usize * 1));
			let t156 = splat(680u32);
			let t157 = x5 + t156;
			let t158 = splat(4u32.wrapping_mul(x24));
			let t159 = t157 + t158;
			let t160 = words2(t159);
			stj_u32(t144, t9, |j| (x3 as *mut u8).add(t160[j] as usize * 1));
			let t161 = t144 & live;
			let t162 = x24;
			x24 = x24.wrapping_add(1u32);
		}
		let t163 = live & x12;
		{
			let t164: R<2> = lo(x13);
			let t165 = splat(420u32);
			let t166 = x5 + t165;
			let t167 = words2(t166);
			stj_u32(t163, t164, |j| (x3 as *mut u8).add(t167[j] as usize * 1));
			let t168 = splat(408u32);
			let t169 = x5 + t168;
			let t170 = words2(t169);
			stj_u64(t163, x14, |j| (x3 as *mut u8).add(t170[j] as usize * 1));
		}
		let t171 = x5 + t11;
		let t172 = ix_on(live, t171);
		x25 = ld_u32(x3 as *const u8, t172, 1);
		x26 = t9;
		let t173 = ceq_r(x25, t9);
		let t174 = live & t173;
		if any(&t174) {
			x27 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			let t175 = splat(4294967295u32);
			let t176 = cne_r(x7, t175);
			let t177 = t174 & t176;
			if any(&t177) {
				let t178 = t35.as_ptr() as *const u8;
				let t179 = i87d7b8f0f0252f25(l, lid0, t177, x0, t178, 0u32, x7, &mut x28, &mut x29);
				let t180 = cne_r(t179, t175);
				let t181 = cne_r(x29, t175);
				let t182 = t180 & t181;
				let t183 = cne_r(x29, x28);
				let t184 = t182 & t183;
				x27 = bsl_r(t177, t184, x27);
			}
			let t185 = t174 & !t176;
			if any(&t185) {
				x30 = 0u32;
				let mut t186 = t185;
				loop {
					let t187 = iota(0u32);
					let t188 = ix_on(t186, t187);
					let t189 = ld_u32((t35.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t188, 56);
					let t190 = splat(x30);
					let t191 = clt_r(t190, t189);
					let t192 = !x27;
					let t193 = t191 & t192;
					t186 = t186 & t193;
					if !any(&t186) { break; }
					let t194 = splat(x30);
					let t195 = ibe32150a698959e2(l, lid0, t186, x0, t35.as_ptr() as *const u8, 0u32, t194);
					let t196 = t186 & t195;
					let mut t197: R<2> = t195;
					if any(&t196) {
						let t198 = i01b69b36cd8ef1e6(l, lid0, t196, x0, t35.as_ptr() as *const u8, 0u32, x30);
						let t199 = lt64(splat64(0u64), t198);
						t197 = bsl_r(t196, t199, t197);
					}
					x27 = bsl_r(t186, t197, x27);
					let t200 = t186 & live;
					let t201 = x30;
					x30 = x30.wrapping_add(1u32);
				}
			}
			let t202 = t174 & x27;
			{
				let t203 = splat(1u32);
				x26 = bsl_r(t202, t203, x26);
			}
		}
		let t204 = live & !t173;
		if any(&t204) {
			let t205 = splat(4u32);
			let t206 = cne_r(x25, t205);
			let t207 = t204 & t206;
			if any(&t207) {
				let t208 = splat(408u32);
				let t209 = x5 + t208;
				let t210 = ix_on(t207, t209);
				x31 = ld_u64(x3 as *const u8, t210, 1);
				let t211 = x5 + t9;
				let t212 = ix_on(t207, t211);
				x32 = ld_u64(x3 as *const u8, t212, 1);
				let t213 = splat(420u32);
				let t214 = x5 + t213;
				let t215 = ix_on(t207, t214);
				let t216 = ld_u32(x3 as *const u8, t215, 1);
				x33 = cat_w(lo(t216), Z2);
				let t217 = lt64(splat64(1u64), x33);
				let mut t218 = Z4;
				let t219 = t207 & t217;
				let t220 = t207 & !t217;
				{
					t218 = bsl_w(t219, x33, t218);
				}
				{
					let t221 = splat64(1u64);
					t218 = bsl_w(t220, t221, t218);
				}
				let t222: R<4>;
				let t223 = bits(&t207);
				if t223.count_ones() <= 2 {
					let t224 = words4(x32);
					let t225 = words4(t218);
					let mut t226 = [0u32; 16];
					let mut t227 = t223;
					while t227 != 0 {
						let j = t227.trailing_zeros() as usize;
						t227 &= t227 - 1;
						let t228 = ice0ab666fb82e7e9(l, lid0, splat(u32::MAX), (t224[8 + j] as u64) << 32 | t224[j] as u64, (t225[8 + j] as u64) << 32 | t225[j] as u64);
						let t229: u64 = t228;
						t226[j] = t229 as u32;
						t226[8 + j] = (t229 >> 32) as u32;
					}
					t222 = regs4(t226);
				} else {
					t222 = i2854e9782280abb1(l, lid0, t207, x32, t218);
				}
				x34 = t222;
				let t230 = lt64(splat64(1u64), x31);
				let mut t231 = Z4;
				let t232 = t207 & t230;
				let t233 = t207 & !t230;
				{
					t231 = bsl_w(t232, x31, t231);
				}
				{
					let t234 = splat64(1u64);
					t231 = bsl_w(t233, t234, t231);
				}
				x35 = t231;
				x36 = 0u32;
				let mut t235 = t207;
				loop {
					let t236 = iota(0u32);
					let t237 = ix_on(t235, t236);
					let t238 = ld_u32((t35.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t237, 56);
					let t239 = splat(x36);
					let t240 = clt_r(t239, t238);
					t235 = t235 & t240;
					if !any(&t235) { break; }
					let mut t241 = Z2;
					let t242 = splat(x36);
					let t243 = ibe32150a698959e2(l, lid0, t235, x0, t35.as_ptr() as *const u8, 0u32, t242);
					let t244 = !t243;
					let t245 = t235 & t244;
					if any(&t245) {
						t241 = t241 | t245;
					}
					let t246: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t235[r], live[r]), t241[r])));
					if any(&t246) {
						let t247 = splat(152u32);
						let t248 = x5 + t247;
						let t249 = splat(4u32.wrapping_mul(x36));
						let t250 = t248 + t249;
						let t251 = ix_on(t246, t250);
						let t252 = ld_u32(x3 as *const u8, t251, 1);
						x37 = cat_w(lo(t252), Z2);
						x38 = i01b69b36cd8ef1e6(l, lid0, t246, x0, t35.as_ptr() as *const u8, 0u32, x36);
						let t253 = lt64(splat64(0u64), x37);
						let t254 = lt64(x37, x38);
						let t255 = t253 & t254;
						let t256 = t246 & t255;
						{
							let t257: R<4>;
							let t258 = bits(&t256);
							if t258.count_ones() <= 2 {
								let t259 = words4(x35);
								let t260 = words4(x38);
								let mut t261 = [0u32; 16];
								let mut t262 = t258;
								while t262 != 0 {
									let j = t262.trailing_zeros() as usize;
									t262 &= t262 - 1;
									let t263 = ice0ab666fb82e7e9(l, lid0, splat(u32::MAX), (t259[8 + j] as u64) << 32 | t259[j] as u64, (t260[8 + j] as u64) << 32 | t260[j] as u64);
									let t264: u64 = t263;
									t261[j] = t264 as u32;
									t261[8 + j] = (t264 >> 32) as u32;
								}
								t257 = regs4(t261);
							} else {
								t257 = i2854e9782280abb1(l, lid0, t256, x35, x38);
							}
							let (mut t265xl, mut t265xh, mut t265yl, mut t265yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
							vst1q_u32(t265xl.as_mut_ptr().add(0), t257[0]); vst1q_u32(t265xh.as_mut_ptr().add(0), t257[2]); vst1q_u32(t265yl.as_mut_ptr().add(0), x37[0]); vst1q_u32(t265yh.as_mut_ptr().add(0), x37[2]);
							vst1q_u32(t265xl.as_mut_ptr().add(4), t257[1]); vst1q_u32(t265xh.as_mut_ptr().add(4), t257[3]); vst1q_u32(t265yl.as_mut_ptr().add(4), x37[1]); vst1q_u32(t265yh.as_mut_ptr().add(4), x37[3]);
							for j in 0..8 { let q = (((t265xh[j] as u64) << 32 | t265xl[j] as u64) as u64).checked_div(((t265yh[j] as u64) << 32 | t265yl[j] as u64) as u64).unwrap_or(0) as u64; t265xl[j] = q as u32; t265xh[j] = (q >> 32) as u32; }
							let t266: R<2> = R([vld1q_u32(t265xl.as_ptr().add(0)), vld1q_u32(t265xl.as_ptr().add(4))]);
							let t267: R<2> = R([vld1q_u32(t265xh.as_ptr().add(0)), vld1q_u32(t265xh.as_ptr().add(4))]);
							let t268 = cat_w(t266, t267);
							x35 = bsl_w(t256, t268, x35);
						}
					}
					let t269 = t235 & live;
					let t270 = x36;
					x36 = x36.wrapping_add(1u32);
				}
				let t271 = t207 & x12;
				let mut t272: R<2> = x12;
				if any(&t271) {
					let t273 = lt64(x34, splat64(250u64));
					let t274 = ge64(x31, splat64(250u64));
					let t275 = t273 & t274;
					let t276 = t271 & !t275;
					let mut t277: R<2> = t275;
					if any(&t276) {
						let t278: R<4>;
						let t279 = bits(&t276);
						if t279.count_ones() <= 2 {
							let t280 = words4(x34);
							let mut t281 = [0u32; 16];
							let mut t282 = t279;
							while t282 != 0 {
								let j = t282.trailing_zeros() as usize;
								t282 &= t282 - 1;
								let t283 = ice0ab666fb82e7e9(l, lid0, splat(u32::MAX), 8u64, (t280[8 + j] as u64) << 32 | t280[j] as u64);
								let t284: u64 = t283;
								t281[j] = t284 as u32;
								t281[8 + j] = (t284 >> 32) as u32;
							}
							t278 = regs4(t281);
						} else {
							let t285 = splat64(8u64);
							t278 = i2854e9782280abb1(l, lid0, t276, t285, x34);
						}
						let t286 = lt64(t278, x31);
						t277 = bsl_r(t276, t286, t277);
					}
					t272 = bsl_r(t271, t277, t272);
				}
				let t287 = t207 & t272;
				{
					let t288 = splat(2u32);
					x26 = bsl_r(t287, t288, x26);
				}
				let t289 = t207 & !t272;
				{
					let t290 = ge64(x35, splat64(250u64));
					let t291 = t289 & t290;
					{
						let t292 = splat(1u32);
						x26 = bsl_r(t291, t292, x26);
					}
				}
			}
		}
		let t293 = x5 + t7;
		let t294 = words2(t293);
		stj_u32(live, x26, |j| (x3 as *mut u8).add(t294[j] as usize * 1));
	}
}

/// `merge_seal_inner`.
pub(super) unsafe fn ie4f8702828b0f22a(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: *const u8 = core::ptr::null();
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
		let mut t14: bool = 0i32 != 0;
		if t14 {
			t14 = ((t11.as_ptr().wrapping_add(8usize) as *const *const u8).read_unaligned().wrapping_add(340usize) as *const u32).read_unaligned() != 0u32;
		}
		if t14 {
			i6e6ec539398cf4ef(l, lid0, live, t13.as_ptr(), 5u32);
		}
		let t15 = i736016fbe3cc6873(l, lid0, live, t13.as_ptr());
		if !(t15) {
			i54bfba3838f86ed2(l, lid0, live, t11.as_ptr(), x13);
		}
		ie694459689eb8cf9(l, lid0, live, t11.as_ptr(), t13.as_ptr(), x13, 0u64 as u64 as usize as *const u8);
		let t16 = i736016fbe3cc6873(l, lid0, live, t13.as_ptr());
		if !(t16) {
			(arg5.wrapping_add(93u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x13.wrapping_add(320usize) as *const u64).read_unaligned() as u32);
		}
		let t17 = i736016fbe3cc6873(l, lid0, live, t13.as_ptr());
		if t17 {
			(arg5.wrapping_add(90u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(2147483648u32 | ((t13.as_ptr() as *const *const u8).read_unaligned().wrapping_add(8usize) as *const u32).read_unaligned());
		}
	}
}

/// `consolidate_xpasses_items_n`.
pub(super) unsafe fn ie4f9c64b44fae902(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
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

/// `ukl_atomic_exchange`.
pub(super) unsafe fn ie4fc8ca953bb18c1(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = words4(x0);
	let t1 = words2(x1);
	let mut t2 = [0u32; 8];
	let t3 = words2(live);
	for j in 0..8 { if t3[j] != 0 { t2[j] = AtomicU32::from_ptr((((t0[8 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32).swap(t1[j] as u32, Relaxed) as u32; } }
	res = R([vld1q_u32(t2.as_ptr().add(0)), vld1q_u32(t2.as_ptr().add(4))]);
	return res;
}

/// `k0_term`.
pub(super) unsafe fn ie518b4dd7f5e11ce(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 25], x1b: *const u8, x1i: u32, x2: R<2>, x3: &mut R<2>) -> R<2> {
	let mut x4 = Z2;
	let mut x5 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = i26389103b56b3f6b(l, lid0, live, &mut (*x0), x2);
	let t0 = splat(42u32);
	let t1 = ceq_r(x4, t0);
	let t2 = live & t1;
	if any(&t2) {
		let t3 = i22cef3328d9f3b3f(l, lid0, t2, &mut (*x0), x2);
		let t4 = cat_w(lo(x2), Z2);
		let t5 = splat64(0i64 as u64);
		i571f21e067fb231a(l, lid0, t2, x1b, x1i, 3u32, (*x0)[21], t4, t3, 0i64, t5, t5);
	}
	let t6 = live & !t1;
	if any(&t6) {
		let t7 = splat(46u32);
		let t8 = ceq_r(x4, t7);
		let t9 = t6 & t8;
		if any(&t9) {
			let t10 = i6c6cbda842359405(l, lid0, t9, &mut (*x0), x2);
			let t11 = Z2;
			let t12 = ceq_r(t10, t11);
			let t13 = t9 & t12;
			if any(&t13) {
				let mut t14 = t13;
				loop {
					(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t14, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
					res = bsl_r(t14, t11, res);
					live = live & !t14;
					t14 = t14 & live;
					if any(&t14) {
						let t15 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						t14 = t14 & t15;
					}
					if !any(&t14) { break; }
				}
			}
			let t16 = t9 & live;
			if any(&t16) {
				let t17 = i6c6cbda842359405(l, lid0, t16, &mut (*x0), x2);
				let t18 = cat_w(lo(x2), Z2);
				let t19 = cat_w(lo(t17), Z2);
				let t20 = splat64(0i64 as u64);
				i571f21e067fb231a(l, lid0, t16, x1b, x1i, 4u32, (*x0)[21], t18, t19, 0i64, t20, t20);
			}
		}
		let t21 = t6 & !t8;
		if any(&t21) {
			let t22 = splat(44u32);
			let t23 = ceq_r(x4, t22);
			let t24 = t21 & t23;
			if any(&t24) {
				let t25 = ic84b9b29cf2d7e19(l, lid0, t24, &mut (*x0), x2, &mut x5);
				let t26 = !t25;
				let t27 = t24 & t26;
				if any(&t27) {
					let mut t28 = t27;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t28, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
						let t29 = splat(1u32);
						res = bsl_r(t28, t29, res);
						live = live & !t28;
						t28 = t28 & live;
						if any(&t28) {
							let t30 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t28 = t28 & t30;
						}
						if !any(&t28) { break; }
					}
				}
				let t31 = t24 & live;
				if any(&t31) {
					let t32 = cat_w(lo(x2), Z2);
					let t33 = splat64(0i64 as u64);
					i571f21e067fb231a(l, lid0, t31, x1b, x1i, 5u32, (*x0)[21], t32, x5, 0i64, t33, t33);
				}
			}
			let t34 = t21 & !t23;
			if any(&t34) {
				let t35 = splat(43u32);
				let t36 = ceq_r(x4, t35);
				let t37 = t34 & t36;
				if any(&t37) {
					let t38 = cat_w(lo(x2), Z2);
					let t39 = splat64(0i64 as u64);
					i571f21e067fb231a(l, lid0, t37, x1b, x1i, 6u32, (*x0)[21], t38, t39, 0i64, t39, t39);
				}
				let t40 = t34 & !t36;
				if any(&t40) {
					let mut t41 = t40;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t41, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
						let t42 = splat(2u32);
						res = bsl_r(t41, t42, res);
						live = live & !t41;
						t41 = t41 & live;
						if any(&t41) {
							let t43 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t41 = t41 & t43;
						}
						if !any(&t41) { break; }
					}
				}
			}
		}
	}
	if any(&live) {
		let t44 = splat(4294967295u32);
		res = bsl_r(live, t44, res);
		live = live & !live;
	}
	res
}

/// `delta_work_reset`.
#[inline]
pub(super) unsafe fn ie526d3dee86cc62b(l: &Launch, lid0: u32, arg0: *const u8) {
	let mut x1: *const u8 = core::ptr::null();
	let mut live = splat(u32::MAX);
	x1 = id5db5c6602de181a(l, lid0, splat(u32::MAX), arg0);
	if ((x1) != (((0u64) as u64 as usize as *const u8))) {
		(x1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(0u32);
		(x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(0u32);
		(x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(0u32);
	}
}

/// `rr_sym_at`.
#[inline]
pub(super) unsafe fn ie527b10443531526(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 25], x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = splat(8u32);
	let t1 = t0 * x1;
	let t2 = splat(328u32);
	let t3 = t2 + t1;
	res = cat_w(lo(t3), Z2);
	return res;
}

/// `ukl_tg_agree`.
pub(super) unsafe fn ie582e0d07ffefe09(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: u32, arg8: *const u8) -> u32 {
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = iota(x1);
	let t1 = Z2;
	let t2 = ceq_r(t0, t1);
	let t3 = live & t2;
	{
		let t4 = bits(&t3);
		if t4 != 0 {
		    let j = 31 - t4.leading_zeros() as usize;
		    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(x0)[j]);
		}
	}
	i07563fa947a53de0(l, lid0, live);
	x3 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	i07563fa947a53de0(l, lid0, live);
	res = x3;
	return res;
}

/// `wave_semi_write_inner`.
pub(super) unsafe fn ie585c8b96261d9bc(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x14: u32 = 0;
	let mut x16: u32 = 0;
	let [mut x13, mut x15, mut x17, mut x19, mut x20, mut x21, mut x22] = [Z2; 7];
	let mut x18 = Z4;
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
		x12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t11 = splat64(x12 as usize as u64);
		let t12 = splat(3u32);
		let t13 = i3440cf059c1b5924(l, lid0, live, t11, t0, t12);
		let t14 = ix_on(live, t13);
		x13 = ld_u32(x12 as *const u8, t14, 1);
		x14 = (arg2 as *const u32).read_unaligned();
		let t15: R<2> = R(core::array::from_fn(|r| vshlq_u32(x13[r], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))));
		let t16 = cne_r(t15, t12);
		let t17 = live & t16;
		{
			live = live & !t17;
		}
		if any(&live) {
			let t18 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x15 = ib23290c7d4749a89(l, lid0, live, x11, t18, x12, x10, x14, 3u32);
			let t19 = splat(4294967295u32);
			let t20 = ceq_r(x15, t19);
			let t21 = live & t20;
			{
				live = live & !t21;
			}
			if any(&live) {
				let t22 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t23 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t24 = i3155d5f1660c1e67(l, lid0, live, arg1, t22, t23, 8u32, (arg2.wrapping_add(12usize) as *const u32).read_unaligned(), (arg2.wrapping_add(8usize) as *const u32).read_unaligned());
				x17 = i2a08ea803d496044(l, lid0, live, x11, x12, x10, x14);
				let mut t25 = Z4;
				let t26 = live & x17;
				let t27 = live & !x17;
				if any(&t26) {
					let t28: R<4>;
					let t29 = bits(&t26);
					if t29.count_ones() <= 2 {
						let mut t30 = [0u32; 16];
						let mut t31 = t29;
						while t31 != 0 {
							let j = t31.trailing_zeros() as usize;
							t31 &= t31 - 1;
							let t32 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t33: u64 = t32 as usize as u64;
							t30[j] = t33 as u32;
							t30[8 + j] = (t33 >> 32) as u32;
						}
						t28 = regs4(t30);
					} else {
						let t34 = if760e5411abc21d8(l, lid0, t26, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t28 = splat64(t34 as usize as u64);
					}
					t25 = bsl_w(t26, t28, t25);
				}
				if any(&t27) {
					let t35: R<4>;
					let t36 = bits(&t27);
					if t36.count_ones() <= 2 {
						let mut t37 = [0u32; 16];
						let mut t38 = t36;
						while t38 != 0 {
							let j = t38.trailing_zeros() as usize;
							t38 &= t38 - 1;
							let t39 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t40: u64 = t39 as usize as u64;
							t37[j] = t40 as u32;
							t37[8 + j] = (t40 >> 32) as u32;
						}
						t35 = regs4(t37);
					} else {
						let t41 = if760e5411abc21d8(l, lid0, t27, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t35 = splat64(t41 as usize as u64);
					}
					t25 = bsl_w(t27, t35, t25);
				}
				x18 = t25;
				let t42 = addrs_w(x18, live);
				let t43 = splat(268435455u32);
				x19 = x13 & t43;
				let t44 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t45 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t46 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t47 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				x20 = ifd4348313673715c(l, lid0, live, arg0, x11, t44, t45, t46, t47, t24.as_ptr(), x12, x10, x15, 3u32);
				let t48 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t49 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t50 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t51 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				x21 = ib309266a27eb0a1e(l, lid0, live, arg0, x11, t48, t49, t50, t51, t24.as_ptr(), x12, x10, x15, 3u32, x18, x19);
				x22 = x19 + x21;
				let mut t52 = live;
				loop {
					let t53 = x19 + x20;
					let t54 = clt_r(x22, t53);
					t52 = t52 & t54;
					if !any(&t52) { break; }
					let t55 = bits(&t52);
					if t55.count_ones() <= 2 {
						let t56 = words4(x18);
						let t57 = words2(x22);
						let mut t58 = t55;
						while t58 != 0 {
							let j = t58.trailing_zeros() as usize;
							t58 &= t58 - 1;
							if95e4e6dd2e959f3(l, lid0, splat(u32::MAX), ((t56[8 + j] as u64) << 32 | t56[j] as u64) as usize as *const u8, t57[j]);
						}
					} else {
						i086009866102a0b9(l, lid0, t52, x18, x22);
					}
					let t59 = t52 & live;
					let t60 = splat(1u32);
					let t61 = x22 + t60;
					let t62 = x22;
					x22 = t61;
				}
				let mut t63: bool = 3u32 == 1u32;
				if !t63 {
					t63 = 3u32 == 2u32;
				}
				let t64 = !x17;
				let t65: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if t63 { u32::MAX } else { 0 }), t64[r])));
				let t66 = Z2;
				let t67 = cne_r(x21, t66);
				let t68 = t65 & t67;
				let t69 = live & t68;
				{
					let t70: R<4>;
					let t71 = bits(&t69);
					if t71.count_ones() <= 2 {
						let mut t72 = [0u32; 16];
						let mut t73 = t71;
						while t73 != 0 {
							let j = t73.trailing_zeros() as usize;
							t73 &= t73 - 1;
							let t74 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t75: u64 = t74 as usize as u64;
							t72[j] = t75 as u32;
							t72[8 + j] = (t75 >> 32) as u32;
						}
						t70 = regs4(t72);
					} else {
						let t76 = if760e5411abc21d8(l, lid0, t69, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t70 = splat64(t76 as usize as u64);
					}
					i7d58d311ce219c5e(l, lid0, t69, t70, 328u32, x21);
				}
			}
		}
	}
}

/// `layer_kills`.
pub(super) unsafe fn ie6024811b42918d3(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: R<2>) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a2: *const u8 = (x0.wrapping_add(72usize) as *const *const u8).read_unaligned();
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z2; 6];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = ib2681b627c3889d7(l, lid0, live, x0, x1);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x3, t0);
	let t2 = live & t1;
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4: R<2>;
		let t5 = bits(&live);
		if t5.count_ones() <= 2 {
			let mut t6 = [0u32; 8];
			let mut t7 = t5;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = i155e2e3d3c310fd2(l, lid0, splat(u32::MAX), a0);
				t6[j] = t8;
			}
			t4 = regs2(t6);
		} else {
			let t9 = i155e2e3d3c310fd2(l, lid0, live, a0);
			t4 = splat(t9);
		}
		let t10: R<4>;
		let t11 = bits(&live);
		if t11.count_ones() <= 2 {
			let t12 = words2(x3);
			let mut t13 = [0u32; 16];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), a1, t12[j], 5u32);
				t13[j] = vgetq_lane_u32::<0>(t15[0]);
				t13[8 + j] = vgetq_lane_u32::<0>(t15[2]);
			}
			t10 = regs4(t13);
		} else {
			let t16 = splat64(a1 as usize as u64);
			let t17 = splat(5u32);
			t10 = iafb2cfadabd7f763(l, lid0, live, t16, x3, t17);
		}
		let t18: R<2> = lo(t10);
		x4 = t4 + t18;
		let t19: R<4>;
		let t20 = bits(&live);
		if t20.count_ones() <= 2 {
			let t21 = words2(x3);
			let mut t22 = [0u32; 16];
			let mut t23 = t20;
			while t23 != 0 {
				let j = t23.trailing_zeros() as usize;
				t23 &= t23 - 1;
				let t24 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), a1, t21[j], 3u32);
				t22[j] = vgetq_lane_u32::<0>(t24[0]);
				t22[8 + j] = vgetq_lane_u32::<0>(t24[2]);
			}
			t19 = regs4(t22);
		} else {
			let t25 = splat64(a1 as usize as u64);
			let t26 = splat(3u32);
			t19 = iafb2cfadabd7f763(l, lid0, live, t25, x3, t26);
		}
		x5 = lo(t19);
		x6 = x4;
		x7 = x4 + x5;
		let mut t27 = live;
		loop {
			let t28 = clt_r(x6, x7);
			t27 = t27 & t28;
			if !any(&t27) { break; }
			let t29 = x6 + x7;
			x8 = R(core::array::from_fn(|r| vshlq_u32(t29[r], vdupq_n_s32(-1))));
			ied0335fec0661bcb(l, lid0, t27, a2, 1u32);
			let t30: R<4>;
			let t31 = bits(&t27);
			if t31.count_ones() <= 2 {
				let t32 = words2(x8);
				let mut t33 = [0u32; 16];
				let mut t34 = t31;
				while t34 != 0 {
					let j = t34.trailing_zeros() as usize;
					t34 &= t34 - 1;
					let t35 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), a0, t32[j], 1u32);
					t33[j] = vgetq_lane_u32::<0>(t35[0]);
					t33[8 + j] = vgetq_lane_u32::<0>(t35[2]);
				}
				t30 = regs4(t33);
			} else {
				let t36 = splat64(a0 as usize as u64);
				let t37 = splat(1u32);
				t30 = iafb2cfadabd7f763(l, lid0, t27, t36, x8, t37);
			}
			let t38: R<2> = lo(t30);
			let t39 = clt_r(t38, x2);
			let t40 = t27 & t39;
			{
				let t41 = splat(1u32);
				let t42 = x8 + t41;
				x6 = bsl_r(t40, t42, x6);
			}
			let t43 = t27 & !t39;
			{
				x7 = bsl_r(t43, x8, x7);
			}
		}
		let t44 = x4 + x5;
		let t45 = clt_r(x6, t44);
		let t46 = live & t45;
		let mut t47: R<2> = t45;
		if any(&t46) {
			let t48: R<4>;
			let t49 = bits(&t46);
			if t49.count_ones() <= 2 {
				let t50 = words2(x6);
				let mut t51 = [0u32; 16];
				let mut t52 = t49;
				while t52 != 0 {
					let j = t52.trailing_zeros() as usize;
					t52 &= t52 - 1;
					let t53 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), a0, t50[j], 1u32);
					t51[j] = vgetq_lane_u32::<0>(t53[0]);
					t51[8 + j] = vgetq_lane_u32::<0>(t53[2]);
				}
				t48 = regs4(t51);
			} else {
				let t54 = splat64(a0 as usize as u64);
				let t55 = splat(1u32);
				t48 = iafb2cfadabd7f763(l, lid0, t46, t54, x6, t55);
			}
			let t56: R<2> = lo(t48);
			let t57 = ceq_r(t56, x2);
			t47 = bsl_r(t46, t57, t47);
		}
		res = bsl_r(live, t47, res);
		live = live & !live;
	}
	res
}

/// `wave_join_count_inner`.
pub(super) unsafe fn ie63bd75876328af5(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x14: u32 = 0;
	let [mut x13, mut x15] = [Z2; 2];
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
		x12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t11 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = ib23290c7d4749a89(l, lid0, live, x11, t11, x12, x10, (arg2 as *const u32).read_unaligned(), 2u32);
		let t12 = splat(4294967295u32);
		let t13 = ceq_r(x13, t12);
		let t14 = live & t13;
		{
			live = live & !t14;
		}
		if any(&live) {
			let t15 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t16 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t17 = i3155d5f1660c1e67(l, lid0, live, arg1, t15, t16, 8u32, (arg2.wrapping_add(12usize) as *const u32).read_unaligned(), (arg2.wrapping_add(8usize) as *const u32).read_unaligned());
			let t18 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t19 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t20 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t21 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x15 = id54a1f1aa3f03f28(l, lid0, live, arg0, x11, t18, t19, t20, t21, t17.as_ptr(), x12, x10, x13, 2u32);
			let t22 = splat(536870912u32);
			let t23 = t22 | x15;
			let t24 = splat64(x12 as usize as u64);
			let t25 = splat(3u32);
			let t26 = i3440cf059c1b5924(l, lid0, live, t24, t0, t25);
			let t27 = words2(t26);
			stj_u32(live, t23, |j| (x12 as *mut u8).add(t27[j] as usize * 1));
		}
	}
}

/// `fx_runs`.
pub(super) unsafe fn ie66122626463e28e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1b: *const u8, x1i: u32, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 88);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x1b.wrapping_add(24u64 as usize) as *const u8, t3, 88);
	let t5 = t4 + x2;
	let t6: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t5[r])));
	let t7: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t5[r])));
	let t8 = cat_w(t6, t7);
	let t9 = t2 + t8;
	let t10 = lda_u32(t9, live);
	res = i09ae6b003498f218(l, lid0, live, x0, t10);
	return res;
}

/// `phase_seal`.
pub(super) unsafe fn ie694459689eb8cf9(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8) {
    let a0: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(40usize) as *const u32).read_unaligned();
    let a2: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a3: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x4 = (a0.wrapping_add(8usize) as *const u32).read_unaligned();
	x5 = 0u32;
	x6 = 0u32;
	if ((x4) == (0u32)) {
		let t0 = i120d37b0b793a85f(l, lid0, live, x0, x2);
		x5 = id0f7700759e2e227(l, lid0, live, t0.as_ptr());
		let t1 = ieae8c45a690e4b58(l, lid0, live, x2);
		x6 = iab27b13fd62717fc(l, lid0, live, x2, t1);
		(x2.wrapping_add(360usize) as *mut u32).write_unaligned(x5);
		(x2.wrapping_add(364usize) as *mut u32).write_unaligned(x6);
		let t2 = i9d514009506246fc(l, lid0, live, x2);
		let t3 = iab27b13fd62717fc(l, lid0, live, x2, t2);
		(x2.wrapping_add(368usize) as *mut u32).write_unaligned(t3);
		(x2.wrapping_add(376usize) as *mut u64).write_unaligned((a0.wrapping_add(40usize) as *const u64).read_unaligned());
		let t4: u64;
		if ((a1) != (4294967295u32)) {
			let t5 = if760e5411abc21d8(l, lid0, live, a2, a1);
			t4 = (t5.wrapping_add(384usize) as *const u64).read_unaligned();
		} else {
			t4 = 0u64;
		}
		(x2.wrapping_add(384usize) as *mut u64).write_unaligned((a0.wrapping_add(40usize) as *const u64).read_unaligned().wrapping_add(t4));
		(x2.wrapping_add(332usize) as *mut u32).write_unaligned(2u32);
	}
	if ((x3) == (((0u64) as u64 as usize as *const u8))) {
		return;
	}
	(x3.wrapping_add(320usize) as *mut u64).write_unaligned(56u64);
	(x3.wrapping_add(328usize) as *mut u64).write_unaligned(x4 as u64);
	let t6 = i09079509f58307b1(l, lid0, live, x1);
	(x3.wrapping_add(336usize) as *mut u64).write_unaligned(t6 as u64);
	(x3.wrapping_add(344usize) as *mut u64).write_unaligned(x5 as u64);
	(x3.wrapping_add(352usize) as *mut u64).write_unaligned(x6 as u64);
	let t7: u32;
	if ((x4) == (0u32)) {
		t7 = i068e497978ae1f36(l, lid0, live, a2, a1, x5.wrapping_add(x6));
	} else {
		t7 = 0u32;
	}
	(x3.wrapping_add(360usize) as *mut u64).write_unaligned(t7 as u64);
	let t8 = ib982d6185cf64269(l, lid0, live, a3);
	(x3.wrapping_add(368usize) as *mut u64).write_unaligned(t8 as u64);
}

/// `wave_retract_scan_items_inner`.
pub(super) unsafe fn ie69891b56793a53c(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = icafd5679984919d8(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = icafd5679984919d8(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `atoms_find`.
pub(super) unsafe fn ie69e4b38b9e0f029(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<4>) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let [mut x7, mut x8, mut x9, mut x10] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i0770a6795668aa05(l, lid0, live, x0, 0u32);
	let t0 = i0770a6795668aa05(l, lid0, live, x0, 32u32);
	x4 = x3.wrapping_add(t0);
	x5 = i0770a6795668aa05(l, lid0, live, x0, 48u32);
	x6 = ib161abb0e61ee47a(l, lid0, live, x0, 80u32, 8u32);
	let t1 = shr64(x2, 32u64 as u32);
	x7 = lo(t1);
	let t2: R<2> = lo(x2);
	let t3 = splat(x5);
	x8 = t2 & t3;
	't4: loop {
		if !true { break; }
		let t5 = splat(8u32);
		let t6 = t5 * x8;
		let t7 = splat(x6);
		let t8 = t7 + t6;
		let t9 = ix_on(live, t8);
		x9 = ld_u32(a0 as *const u8, t9, 1);
		let t10 = Z2;
		let t11 = ceq_r(x9, t10);
		let t12 = t11 & live;
		if any(&t12) {
			res = splat(4294967295u32);
			return res;
		}
		let t13 = splat(1u32);
		x10 = x9 - t13;
		let t14 = t5 * x8;
		let t15 = splat(x6);
		let t16 = t15 + t14;
		let t17 = splat(4u32);
		let t18 = t16 + t17;
		let t19 = ix_on(live, t18);
		let t20 = ld_u32(a0 as *const u8, t19, 1);
		let t21 = ceq_r(t20, x7);
		let t22 = splat(x3);
		let t23 = cge_r(x10, t22);
		let t24 = t21 & t23;
		let t25 = splat(x4);
		let t26 = clt_r(x10, t25);
		let t27 = t24 & t26;
		let t28 = live & t27;
		let mut t29: R<2> = t27;
		if any(&t28) {
			let t30 = splat(x3);
			let t31 = x10 - t30;
			let t32: R<2>;
			let t33 = bits(&t28);
			if t33.count_ones() <= 2 {
				let t34 = words2(t31);
				let mut t35 = [0u32; 8];
				let mut t36 = t33;
				while t36 != 0 {
					let j = t36.trailing_zeros() as usize;
					t36 &= t36 - 1;
					let t37 = i99e4c972ca5a8ad3(l, lid0, splat(u32::MAX), x0, t34[j], x1);
					t35[j] = vgetq_lane_u32::<0>(t37[0]);
				}
				t32 = regs2(t35);
			} else {
				t32 = ie23573a2fb38bb3f(l, lid0, t28, x0, t31, x1);
			}
			t29 = bsl_r(t28, t32, t29);
		}
		let t38 = t29 & live;
		if any(&t38) {
			res = x10;
			return res;
		}
		let t39 = x8 + t13;
		let t40 = splat(x5);
		x8 = t39 & t40;
	}
	res
}

/// `fx_n`.
pub(super) unsafe fn ie6a3b9b1f90e0f17(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 88);
	let t3 = splat(8u32);
	let t4 = t3 * x1;
	let t5 = splat(384u32);
	let t6 = t5 + t4;
	let t7 = splat(4u32);
	let t8 = t6 + t7;
	let t9: R<2> = lo(t8);
	let t10 = t2 + cat_w(t9, Z2);
	res = lda_u32(t10, live);
	return res;
}

