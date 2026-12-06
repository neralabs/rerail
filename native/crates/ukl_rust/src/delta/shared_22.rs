//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `probe_open`.
pub(super) unsafe fn i7226f928743f31d4(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) {
	let mut x2: u32 = 0;
	let mut x6: u32 = 0;
	let mut x9: u32 = 0;
	let mut x15: u32 = 0;
	let mut x17: u32 = 0;
	let [mut x4, mut x5, mut x10, mut x12, mut x13, mut x14, mut x19, mut x20, mut x21, mut x8_0, mut x8_4] = [Z2; 11];
	let [mut x3, mut x7, mut x11, mut x16, mut x18] = [Z4; 5];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 208);
	let t3 = ief9a5e5d927dcf60(l, lid0, live, t2, x1);
	let t4 = words2(live);
	for j in 0..8 { if t4[j] != 0 { core::ptr::copy(((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), (x0b.wrapping_add(16u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 80); } }
	let t5 = words2(t0);
	stj_u32(live, x1, |j| (x0b.wrapping_add(144u64 as usize) as *mut u8).add(t5[j] as usize * 208));
	let t6 = iota(0u32);
	let t7 = ix_on(live, t6);
	let t8 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t7, 80);
	let t9 = words2(t0);
	stj_u32(live, t8, |j| (x0b.wrapping_add(148u64 as usize) as *mut u8).add(t9[j] as usize * 208));
	let t10 = ix_on(live, t6);
	let t11 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t10, 80);
	let t12 = words2(t0);
	stj_u32(live, t11, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t12[j] as usize * 208));
	let t13 = ix_on(live, t6);
	let t14 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t13, 80);
	let t15 = words2(t0);
	stj_u32(live, t14, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t15[j] as usize * 208));
	let t16 = splat(2u32);
	let t17 = words2(t0);
	stj_u32(live, t16, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t17[j] as usize * 208));
	let t18 = ix_on(live, t6);
	let t19 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t18, 80);
	let t20 = ix_on(live, t6);
	let t21 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t20, 80);
	let t22 = ceq_r(t19, t21);
	let t23 = ix_on(live, t0);
	let t24 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t23, 208);
	let t25 = Z2;
	let t26 = ceq_r(t24, t25);
	let t27 = ix_on(live, t0);
	let t28 = ld_u32(x0b.wrapping_add(184u64 as usize) as *const u8, t27, 208);
	let t29 = splat(4294967295u32);
	let t30 = ceq_r(t28, t29);
	let t31 = t26 & t30;
	let t32 = t22 | t31;
	let t33 = live & t32;
	{
		live = live & !t33;
	}
	if any(&live) {
		let t34 = ix_on(live, t6);
		let t35 = ld_u8((t3.as_ptr() as *const u8).wrapping_add(64u64 as usize) as *const u8, t34, 80);
		let t36 = tst_r(t35, t35);
		let t37 = live & t36;
		if any(&t37) {
			let t38 = ix_on(t37, t0);
			let t39 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t38, 208);
			let t40 = ceq_r(t39, t25);
			let t41 = t37 & t40;
			{
				live = live & !t41;
			}
			let t42 = t37 & live;
			if any(&t42) {
				let t43: R<2>;
				let t44 = bits(&t42);
				if t44.count_ones() <= 2 {
					let mut t45 = [0u32; 8];
					let mut t46 = t44;
					while t46 != 0 {
						let j = t46.trailing_zeros() as usize;
						t46 &= t46 - 1;
						let t47 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), 0u32);
						t45[j] = t47;
					}
					t43 = regs2(t45);
				} else {
					let t48: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(208))));
					let t49: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(208))));
					let t50 = cat_w(lo(t48), lo(t49));
					let t51 = splat64(x0b as usize as u64) + t50;
					let t52 = cat_w(lo(t51), hi(t51));
					t43 = icf0024cbfeca44f8(l, lid0, t42, t52, t25);
				}
				let t53 = splat(16u32);
				let t54 = clt_r(t43, t53);
				let mut t55 = Z4;
				let t56 = t42 & t54;
				let t57 = t42 & !t54;
				if any(&t56) {
					let t58 = ix_on(t56, t6);
					let t59 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t58, 80);
					let t60: R<2>;
					let t61 = bits(&t56);
					if t61.count_ones() <= 2 {
						let mut t62 = [0u32; 8];
						let mut t63 = t61;
						while t63 != 0 {
							let j = t63.trailing_zeros() as usize;
							t63 &= t63 - 1;
							let t64 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), 0u32);
							t62[j] = t64;
						}
						t60 = regs2(t62);
					} else {
						let t65: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(208))));
						let t66: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(208))));
						let t67 = cat_w(lo(t65), lo(t66));
						let t68 = splat64(x0b as usize as u64) + t67;
						let t69 = cat_w(lo(t68), hi(t68));
						t60 = icf0024cbfeca44f8(l, lid0, t56, t69, t25);
					}
					let t70 = splat(8u32);
					let t71 = t70 * t60;
					let t72 = splat(648u32);
					let t73 = t72 + t71;
					let t74: R<2> = lo(t73);
					let t75 = t59 + cat_w(t74, Z2);
					let t76 = lda_u64(t75, t56);
					t55 = bsl_w(t56, t76, t55);
				}
				{
					let t77 = splat64(0u64);
					t55 = bsl_w(t57, t77, t55);
				}
				x3 = t55;
				let t78 = eq64(x3, splat64(0u64));
				let t79 = t42 & t78;
				{
					live = live & !t79;
				}
				let t80 = t42 & live;
				if any(&t80) {
					let t81 = ix_on(t80, t6);
					let t82 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t81, 80);
					let t83 = t82 + splat64(632u64);
					x4 = lda_u32(t83, t80);
					let t84 = splat(3u32);
					let t85 = words2(t0);
					stj_u32(t80, t84, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t85[j] as usize * 208));
					let t86: R<4>;
					let t87 = bits(&t80);
					if t87.count_ones() <= 2 {
						let t88 = words4(x3);
						let t89 = words2(x4);
						let mut t90 = [0u32; 16];
						let mut t91 = t87;
						while t91 != 0 {
							let j = t91.trailing_zeros() as usize;
							t91 &= t91 - 1;
							let t92 = ie86df168e04c778f(l, lid0, splat(u32::MAX), (t88[8 + j] as u64) << 32 | t88[j] as u64, t89[j]);
							let t93: u64 = t92;
							t90[j] = t93 as u32;
							t90[8 + j] = (t93 >> 32) as u32;
						}
						t86 = regs4(t90);
					} else {
						t86 = ib9319917d47ffa77(l, lid0, t80, x3, x4);
					}
					let t94 = words2(t0);
					stj_u64(t80, t86, |j| (x0b.wrapping_add(176u64 as usize) as *mut u8).add(t94[j] as usize * 208));
					let t95 = ix_on(t80, t6);
					let t96 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t95, 80);
					let t97: R<4>;
					let t98 = bits(&t80);
					if t98.count_ones() <= 2 {
						let mut t99 = [0u32; 16];
						let mut t100 = t98;
						while t100 != 0 {
							let j = t100.trailing_zeros() as usize;
							t100 &= t100 - 1;
							let t101 = ic0ae91276da04f33(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), 0u32);
							let t102: u64 = t101 as u64;
							t99[j] = t102 as u32;
							t99[8 + j] = (t102 >> 32) as u32;
						}
						t97 = regs4(t99);
					} else {
						let t103: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(208))));
						let t104: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(208))));
						let t105 = cat_w(lo(t103), lo(t104));
						let t106 = splat64(x0b as usize as u64) + t105;
						let t107 = cat_w(lo(t106), hi(t106));
						t97 = i67f0783701390ef3(l, lid0, t80, t107, 0u32);
					}
					let t108: R<2>;
					let t109 = bits(&t80);
					if t109.count_ones() <= 2 {
						let t110 = words4(t97);
						let t111 = words2(x4);
						let mut t112 = [0u32; 8];
						let mut t113 = t109;
						while t113 != 0 {
							let j = t113.trailing_zeros() as usize;
							t113 &= t113 - 1;
							let t114 = i0564154e4e0dd4d3(l, lid0, splat(u32::MAX), ((t110[8 + j] as u64) << 32 | t110[j] as u64) as i64, t111[j]);
							t112[j] = t114;
						}
						t108 = regs2(t112);
					} else {
						t108 = i6d69a71eb8b38c81(l, lid0, t80, t97, x4);
					}
					let t115 = splat(4u32);
					let t116 = t115 * t108;
					let t117: R<2> = lo(t116);
					let t118 = x3 + cat_w(t117, Z2);
					let t119 = t96 + t118;
					let t120 = lda_u32(t119, t80);
					let t121 = words2(t0);
					stj_u32(t80, t120, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t121[j] as usize * 208));
					let t122 = words2(t0);
					stj_u32(t80, t25, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t122[j] as usize * 208));
					live = live & !t80;
				}
			}
		}
		if any(&live) {
			let t123 = ix_on(live, t0);
			let t124 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t123, 208);
			let t125 = cne_r(t124, t25);
			let t126 = live & t125;
			let mut t127: R<2> = t125;
			if any(&t126) {
				let t128: R<2>;
				let t129 = bits(&t126);
				if t129.count_ones() <= 2 {
					let t130 = words2(x1);
					let mut t131 = [0u32; 8];
					let mut t132 = t129;
					while t132 != 0 {
						let j = t132.trailing_zeros() as usize;
						t132 &= t132 - 1;
						let t133 = ica391756c013cc73(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), t130[j]);
						t131[j] = if t133 { u32::MAX } else { 0 };
					}
					t128 = regs2(t131);
				} else {
					t128 = i8f440a4f0255d90c(l, lid0, t126, x0b, x0i, x1);
				}
				let t134 = !t128;
				t127 = bsl_r(t126, t134, t127);
			}
			let t135 = live & t127;
			if any(&t135) {
				let t136 = ix_on(t135, t0);
				let t137 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t136, 208);
				let t138 = words2(t0);
				stj_u32(t135, t137, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t138[j] as usize * 208));
				live = live & !t135;
			}
			if any(&live) {
				let t139 = i39accb3d71732151(l, lid0, live, x0b, x0i, t3.as_ptr() as *const u8, 0u32);
				let t140 = live & t139;
				{
					live = live & !t140;
				}
				if any(&live) {
					let t141 = ix_on(live, t0);
					let t142 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t141, 208);
					let t143 = ceq_r(t142, t25);
					let t144 = live & t143;
					{
						live = live & !t144;
					}
					if any(&live) {
						x5 = t25;
						let mut t145 = live;
						loop {
							let t146 = ix_on(t145, t0);
							let t147 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t146, 208);
							let t148 = clt_r(x5, t147);
							let t149 = ix_on(t145, t6);
							let t150 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(56u64 as usize) as *const u8, t149, 80);
							let t151 = clt_r(x5, t150);
							let t152 = t148 & t151;
							let t153 = t145 & t152;
							let mut t154: R<2> = t152;
							if any(&t153) {
								let t155 = ix_on(t153, t6);
								let t156 = ld_u64((t3.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t155, 80);
								let t157: R<2> = lo(x5);
								let t158 = t156 + cat_w(t157, Z2);
								let t159 = lda_u8(t158, t153);
								let t160: R<2>;
								let t161 = bits(&t153);
								if t161.count_ones() <= 2 {
									let t162 = words2(x5);
									let mut t163 = [0u32; 8];
									let mut t164 = t161;
									while t164 != 0 {
										let j = t164.trailing_zeros() as usize;
										t164 &= t164 - 1;
										let t165 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), t162[j]);
										t163[j] = t165;
									}
									t160 = regs2(t163);
								} else {
									let t166: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(208))));
									let t167: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(208))));
									let t168 = cat_w(lo(t166), lo(t167));
									let t169 = splat64(x0b as usize as u64) + t168;
									let t170 = cat_w(lo(t169), hi(t169));
									t160 = icf0024cbfeca44f8(l, lid0, t153, t170, x5);
								}
								let t171 = ceq_r(t159, t160);
								t154 = bsl_r(t153, t171, t154);
							}
							t145 = t145 & t154;
							if !any(&t145) { break; }
							let t172 = x5;
							x5 = x5 - t145;
						}
						x6 = 0u32;
						let mut t173 = live;
						loop {
							let mut t174 = splat(if x6 < 2u32 { u32::MAX } else { 0 });
							if (((x6) < (2u32))) {
								let t175 = ix_on(t173, t0);
								let t176 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t175, 208);
								t174 = clt_r(x5, t176);
							}
							t173 = t173 & t174;
							if !any(&t173) { break; }
							let mut t177 = Z2;
							let mut t178 = splat(if x6 == 1u32 { u32::MAX } else { 0 });
							if (((x6) == (1u32))) {
								let t179 = ix_on(t173, t0);
								let t180 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t179, 208);
								let t181 = splat(1u32);
								t178 = ceq_r(t180, t181);
							}
							let t182 = ix_on(t173, t6);
							let t183 = ld_u64((t3.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t182, 80);
							let t184 = ne64(t183, splat64(0u64));
							let t185 = t178 & t184;
							let t186 = ix_on(t173, t6);
							let t187 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t186, 80);
							let t188 = cne_r(t187, t16);
							let t189 = t185 & t188;
							let t190 = t173 & t189;
							if any(&t190) {
								let t191 = ix_on(t190, t6);
								let t192 = ld_u64((t3.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t191, 80);
								let t193: R<2>;
								let t194 = bits(&t190);
								if t194.count_ones() <= 2 {
									let mut t195 = [0u32; 8];
									let mut t196 = t194;
									while t196 != 0 {
										let j = t196.trailing_zeros() as usize;
										t196 &= t196 - 1;
										let t197 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), 0u32);
										t195[j] = t197;
									}
									t193 = regs2(t195);
								} else {
									let t198: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(208))));
									let t199: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(208))));
									let t200 = cat_w(lo(t198), lo(t199));
									let t201 = splat64(x0b as usize as u64) + t200;
									let t202 = cat_w(lo(t201), hi(t201));
									t193 = icf0024cbfeca44f8(l, lid0, t190, t202, t25);
								}
								let t203: R<4>;
								let t204 = bits(&t190);
								if t204.count_ones() <= 2 {
									let t205 = words4(t192);
									let t206 = words2(t193);
									let mut t207 = [0u32; 16];
									let mut t208 = t204;
									while t208 != 0 {
										let j = t208.trailing_zeros() as usize;
										t208 &= t208 - 1;
										let t209 = i628b15295eef7236(l, lid0, splat(u32::MAX), ((t205[8 + j] as u64) << 32 | t205[j] as u64) as usize as *const u8, t206[j]);
										let t210: u64 = t209 as usize as u64;
										t207[j] = t210 as u32;
										t207[8 + j] = (t210 >> 32) as u32;
									}
									t203 = regs4(t207);
								} else {
									t203 = i36d67f34075042e9(l, lid0, t190, t192, t193);
								}
								x7 = t203;
								let t211 = addrs_w(x7, t190);
								let t212 = ne64(x7, splat64(0u64));
								let t213 = t190 & t212;
								if any(&t213) {
									let t214: R<4>;
									let t215 = bits(&t213);
									if t215.count_ones() <= 2 {
										let mut t216 = [0u32; 16];
										let mut t217 = t215;
										while t217 != 0 {
											let j = t217.trailing_zeros() as usize;
											t217 &= t217 - 1;
											let t218 = ic0ae91276da04f33(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), 0u32);
											let t219: u64 = t218 as u64;
											t216[j] = t219 as u32;
											t216[8 + j] = (t219 >> 32) as u32;
										}
										t214 = regs4(t216);
									} else {
										let t220: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(208))));
										let t221: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(208))));
										let t222 = cat_w(lo(t220), lo(t221));
										let t223 = splat64(x0b as usize as u64) + t222;
										let t224 = cat_w(lo(t223), hi(t223));
										t214 = i67f0783701390ef3(l, lid0, t213, t224, 0u32);
									}
									let t225 = i581794477f5ef7a3(l, lid0, t213, x7, t214);
									let t226 = ix_on(t213, t6);
									let t227 = ld_u32((t225.as_ptr() as *const u8) as *const u8, t226, 8);
									x8_0 = bsl_r(t213, t227, x8_0);
									let t228 = ix_on(t213, t6);
									let t229 = ld_u32((t225.as_ptr() as *const u8).wrapping_add(4) as *const u8, t228, 8);
									x8_4 = bsl_r(t213, t229, x8_4);
									let t230 = splat(5u32);
									let t231 = words2(t0);
									stj_u32(t213, t230, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t231[j] as usize * 208));
									let t232 = x7 + splat64(136u64);
									let t233: [usize; 8] = core::array::from_fn(|j| t211[j].wrapping_add(136u64 as u64 as usize));
									let t234 = ix_on(t213, t6);
									let t235 = ld_u64((t3.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t234, 80);
									let t236 = t232 - t235;
									let t237: u64 = 1i64 as u64;
									let t238 = splat(t237 as u32);
									let t239 = splat((t237 >> 32) as u32);
									let (mut t240xl, mut t240xh, mut t240yl, mut t240yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
									vst1q_u32(t240xl.as_mut_ptr().add(0), t236[0]); vst1q_u32(t240xh.as_mut_ptr().add(0), t236[2]); vst1q_u32(t240yl.as_mut_ptr().add(0), t238[0]); vst1q_u32(t240yh.as_mut_ptr().add(0), t239[0]);
									vst1q_u32(t240xl.as_mut_ptr().add(4), t236[1]); vst1q_u32(t240xh.as_mut_ptr().add(4), t236[3]); vst1q_u32(t240yl.as_mut_ptr().add(4), t238[1]); vst1q_u32(t240yh.as_mut_ptr().add(4), t239[1]);
									for j in 0..8 { let q = (((t240xh[j] as u64) << 32 | t240xl[j] as u64) as i64).checked_div(((t240yh[j] as u64) << 32 | t240yl[j] as u64) as i64).unwrap_or(0) as u64; t240xl[j] = q as u32; t240xh[j] = (q >> 32) as u32; }
									let t241: R<2> = R([vld1q_u32(t240xl.as_ptr().add(0)), vld1q_u32(t240xl.as_ptr().add(4))]);
									let t242: R<2> = R([vld1q_u32(t240xh.as_ptr().add(0)), vld1q_u32(t240xh.as_ptr().add(4))]);
									let t243 = cat_w(t241, t242);
									let t244: R<2> = lo(t243);
									let t245 = words2(t0);
									stj_u32(t213, t244, |j| (x0b.wrapping_add(172u64 as usize) as *mut u8).add(t245[j] as usize * 208));
									let t246 = words2(t0);
									stj_u32(t213, x8_0, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t246[j] as usize * 208));
									let t247 = words2(t0);
									stj_u32(t213, x8_4, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t247[j] as usize * 208));
									live = live & !t213;
								}
							}
							let t248: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t173[r], live[r]), t177[r])));
							if any(&t248) {
								x9 = 0u32;
								let t249: R<2>;
								let t250 = bits(&t248);
								if t250.count_ones() <= 2 {
									let mut t251 = [0u32; 8];
									let mut t252 = t250;
									while t252 != 0 {
										let j = t252.trailing_zeros() as usize;
										t252 &= t252 - 1;
										let t253: *const u8 = ((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
										let t254 = i8eb4362199b4fe16(l, lid0, splat(u32::MAX), t253);
										t251[j] = t254;
									}
									t249 = regs2(t251);
								} else {
									t249 = if0d8b5b59f0be40f(l, lid0, t248, t3.as_ptr() as *const u8, 0u32);
								}
								x10 = t249;
								let mut t255 = t248;
								loop {
									let t256 = splat(x9);
									let t257 = clt_r(t256, x10);
									t255 = t255 & t257;
									if !any(&t255) { break; }
									let mut t258 = Z2;
									let t259: R<4>;
									let t260 = bits(&t255);
									if t260.count_ones() <= 2 {
										let mut t261 = [0u32; 16];
										let mut t262 = t260;
										while t262 != 0 {
											let j = t262.trailing_zeros() as usize;
											t262 &= t262 - 1;
											let t263: *const u8 = ((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
											let t264 = ic74a0ba20f882411(l, lid0, splat(u32::MAX), t263, x9);
											let t265: u64 = t264 as usize as u64;
											t261[j] = t265 as u32;
											t261[8 + j] = (t265 >> 32) as u32;
										}
										t259 = regs4(t261);
									} else {
										t259 = ia40b53429d39a233(l, lid0, t255, t3.as_ptr() as *const u8, 0u32, x9);
									}
									x11 = t259;
									let t266 = addrs_w(x11, t255);
									let t267 = x11 + splat64(0u64);
									let t268: [usize; 8] = core::array::from_fn(|j| t266[j].wrapping_add(0u64 as u64 as usize));
									x12 = ldj_u32(|j| (t268[j] as *const u8) as *const u8);
									let t269 = x11 + splat64(4u64);
									let t270: [usize; 8] = core::array::from_fn(|j| t266[j].wrapping_add(4u64 as u64 as usize));
									x13 = ldj_u32(|j| (t270[j] as *const u8) as *const u8);
									let t271: R<2>;
									if ((x6) == (0u32)) {
										let t272 = ceq_r(x13, t16);
										let t273 = ix_on(t255, t0);
										let t274 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t273, 208);
										let t275 = cge_r(x12, t274);
										let t276 = t272 & t275;
										t271 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t276[r])));
									} else {
										let t277 = ceq_r(x13, t25);
										let t278 = ix_on(t255, t0);
										let t279 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t278, 208);
										let t280 = ceq_r(x12, t279);
										let t281 = t277 & t280;
										t271 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t281[r])));
									}
									x14 = tst_r(t271, t271);
									x15 = 0u32;
									let mut t282 = t255;
									loop {
										let t283 = ix_on(t282, t0);
										let t284 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t283, 208);
										let t285 = splat(x15);
										let t286 = clt_r(t285, t284);
										let t287 = t286 & x14;
										t282 = t282 & t287;
										if !any(&t282) { break; }
										let t288: R<2>;
										let t289 = bits(&t282);
										if t289.count_ones() <= 2 {
											let t290 = words4(x11);
											let mut t291 = [0u32; 8];
											let mut t292 = t289;
											while t292 != 0 {
												let j = t292.trailing_zeros() as usize;
												t292 &= t292 - 1;
												let t293 = i5420a553dc7525b2(l, lid0, splat(u32::MAX), ((t290[8 + j] as u64) << 32 | t290[j] as u64) as usize as *const u8, x15);
												t291[j] = t293;
											}
											t288 = regs2(t291);
										} else {
											let t294 = splat(x15);
											t288 = ifb0d6a70d95b3f3a(l, lid0, t282, x11, t294);
										}
										let t295: R<2>;
										let t296 = bits(&t282);
										if t296.count_ones() <= 2 {
											let mut t297 = [0u32; 8];
											let mut t298 = t296;
											while t298 != 0 {
												let j = t298.trailing_zeros() as usize;
												t298 &= t298 - 1;
												let t299 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), x15);
												t297[j] = t299;
											}
											t295 = regs2(t297);
										} else {
											let t300: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(208))));
											let t301: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(208))));
											let t302 = cat_w(lo(t300), lo(t301));
											let t303 = splat64(x0b as usize as u64) + t302;
											let t304 = cat_w(lo(t303), hi(t303));
											let t305 = splat(x15);
											t295 = icf0024cbfeca44f8(l, lid0, t282, t304, t305);
										}
										let t306 = ceq_r(t288, t295);
										x14 = bsl_r(t282, t306, x14);
										let t307 = t282 & live;
										let t308 = x15;
										x15 = x15.wrapping_add(1u32);
									}
									let t309 = !x14;
									let t310 = t255 & t309;
									if any(&t310) {
										t258 = t258 | t310;
									}
									let t311: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t255[r], live[r]), t258[r])));
									if any(&t311) {
										if ((x6) == (0u32)) {
											let t312 = splat(4u32);
											let t313 = words2(t0);
											stj_u32(t311, t312, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t313[j] as usize * 208));
											let t314: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(208))));
											let t315: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(208))));
											let t316 = cat_w(lo(t314), lo(t315));
											let t317 = splat64(x0b as usize as u64) + t316;
											let t318 = cat_w(lo(t317), hi(t317));
											i861a343857d6449d(l, lid0, t311, t318, x11);
											live = live & !t311;
										}
										let t319: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t311[r], live[r]), t258[r])));
										if any(&t319) {
											x16 = splat64(2611923443488327891u64);
											x17 = 0u32;
											let mut t320 = t319;
											loop {
												let t321 = ix_on(t320, t0);
												let t322 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t321, 208);
												let t323 = splat(x17);
												let t324 = clt_r(t323, t322);
												t320 = t320 & t324;
												if !any(&t320) { break; }
												let t325 = ix_on(t320, t6);
												let t326 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t325, 80);
												let t327: R<4>;
												let t328 = bits(&t320);
												if t328.count_ones() <= 2 {
													let mut t329 = [0u32; 16];
													let mut t330 = t328;
													while t330 != 0 {
														let j = t330.trailing_zeros() as usize;
														t330 &= t330 - 1;
														let t331 = ic0ae91276da04f33(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), x17);
														let t332: u64 = t331 as u64;
														t329[j] = t332 as u32;
														t329[8 + j] = (t332 >> 32) as u32;
													}
													t327 = regs4(t329);
												} else {
													let t333: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(208))));
													let t334: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(208))));
													let t335 = cat_w(lo(t333), lo(t334));
													let t336 = splat64(x0b as usize as u64) + t335;
													let t337 = cat_w(lo(t336), hi(t336));
													t327 = i67f0783701390ef3(l, lid0, t320, t337, x17);
												}
												let t338: R<4>;
												let t339 = bits(&t320);
												if t339.count_ones() <= 2 {
													let t340 = words4(t326);
													let t341 = words4(x16);
													let t342 = words4(t327);
													let mut t343 = [0u32; 16];
													let mut t344 = t339;
													while t344 != 0 {
														let j = t344.trailing_zeros() as usize;
														t344 &= t344 - 1;
														let t345 = i643aab572f1ef094(l, lid0, splat(u32::MAX), ((t340[8 + j] as u64) << 32 | t340[j] as u64) as usize as *const u8, 0u32, (t341[8 + j] as u64) << 32 | t341[j] as u64, (t342[8 + j] as u64) << 32 | t342[j] as u64);
														let t346: u64 = t345;
														t343[j] = t346 as u32;
														t343[8 + j] = (t346 >> 32) as u32;
													}
													t338 = regs4(t343);
												} else {
													t338 = icc0936314fd6ce59(l, lid0, t320, t326, 0u32, x16, t327);
												}
												x16 = bsl_w(t320, t338, x16);
												let t347 = t320 & live;
												let t348 = x17;
												x17 = x17.wrapping_add(1u32);
											}
											let t349 = ix_on(t319, t6);
											let t350 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t349, 80);
											let t351: R<4>;
											let t352 = bits(&t319);
											if t352.count_ones() <= 2 {
												let t353 = words4(t350);
												let t354 = words4(x16);
												let mut t355 = [0u32; 16];
												let mut t356 = t352;
												while t356 != 0 {
													let j = t356.trailing_zeros() as usize;
													t356 &= t356 - 1;
													let t357 = i3e811829acc2f529(l, lid0, splat(u32::MAX), ((t353[8 + j] as u64) << 32 | t353[j] as u64) as usize as *const u8, 0u32, x9, (t354[8 + j] as u64) << 32 | t354[j] as u64);
													let t358: u64 = t357;
													t355[j] = t358 as u32;
													t355[8 + j] = (t358 >> 32) as u32;
												}
												t351 = regs4(t355);
											} else {
												t351 = i121ee0d20bc50bf1(l, lid0, t319, t350, 0u32, x9, x16);
											}
											x18 = t351;
											let t359 = splat(1u32);
											let t360 = words2(t0);
											stj_u32(t319, t359, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t360[j] as usize * 208));
											let t361 = splat(x9);
											let t362 = words2(t0);
											stj_u32(t319, t361, |j| (x0b.wrapping_add(156u64 as usize) as *mut u8).add(t362[j] as usize * 208));
											let t363 = shr64(x18, 32u64 as u32);
											let t364: R<2> = lo(t363);
											let t365 = words2(t0);
											stj_u32(t319, t364, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t365[j] as usize * 208));
											let t366 = ix_on(t319, t0);
											let t367 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t366, 208);
											let t368: R<2> = lo(x18);
											let t369 = t367 + t368;
											let t370 = words2(t0);
											stj_u32(t319, t369, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t370[j] as usize * 208));
											live = live & !t319;
										}
									}
									let t371 = t255 & live;
									let t372 = x9;
									x9 = x9.wrapping_add(1u32);
									t255 = t255 & live;
								}
							}
							let t373 = t173 & live;
							let t374 = x6;
							x6 = x6.wrapping_add(1u32);
							t173 = t173 & live;
						}
						if any(&live) {
							let t375 = ceq_r(x5, t25);
							let t376 = live & t375;
							{
								live = live & !t376;
							}
							if any(&live) {
								let t377 = ix_on(live, t6);
								x19 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t377, 80);
								let t378 = ix_on(live, t6);
								x20 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t378, 80);
								let mut t379 = live;
								loop {
									let t380 = clt_r(x19, x20);
									t379 = t379 & t380;
									if !any(&t379) { break; }
									let t381 = x19 + x20;
									x21 = R(core::array::from_fn(|r| vshlq_u32(t381[r], vdupq_n_s32(-1))));
									let t382: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(208))));
									let t383: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(208))));
									let t384 = cat_w(lo(t382), lo(t383));
									let t385 = splat64(x0b as usize as u64) + t384;
									let t386 = cat_w(lo(t385), hi(t385));
									let t387 = ifc126db09d5a6d0f(l, lid0, t379, t386, t3.as_ptr() as *const u8, 0u32, x21, x5);
									let t388 = splat(0i32 as u32);
									let t389: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(t387[r]), vreinterpretq_s32_u32(t388[r]))));
									let t390 = t379 & t389;
									{
										let t391 = splat(1u32);
										let t392 = x21 + t391;
										x19 = bsl_r(t390, t392, x19);
									}
									let t393 = t379 & !t389;
									{
										x20 = bsl_r(t393, x21, x20);
									}
								}
								let t394 = words2(t0);
								stj_u32(live, t25, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t394[j] as usize * 208));
								let t395 = words2(t0);
								stj_u32(live, x5, |j| (x0b.wrapping_add(168u64 as usize) as *mut u8).add(t395[j] as usize * 208));
								let t396 = words2(t0);
								stj_u32(live, x19, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t396[j] as usize * 208));
							}
						}
					}
				}
			}
		}
	}
}

/// `runs_keys`.
#[inline]
pub(super) unsafe fn i72350347cc867eff(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> *const u8 {
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	res = x0.wrapping_add((x0.wrapping_add(616usize) as *const u64).read_unaligned() as usize);
	return res;
}

/// `packed_get`.
pub(super) unsafe fn i725d74c5282a2592(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> i64 {
	let mut x3: *const u8 = core::ptr::null();
	let mut x4: i64 = 0;
	let mut x5: i64 = 0;
	let mut x6: u32 = 0;
	let mut x7: i64 = 0;
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	x3 = i709023ec907c37f3(l, lid0, live, x0, x2);
	if (((x3.wrapping_add(4usize) as *const u32).read_unaligned()) == (0u32)) {
		res = i60f50eb3de826f5d(l, lid0, live, x3, x1);
		return res;
	}
	let t0 = i709023ec907c37f3(l, lid0, live, x0, 0u32);
	x4 = i60f50eb3de826f5d(l, lid0, live, t0, x1);
	x5 = i858d8ff0e83197a8(l, lid0, live, x3.wrapping_add(8usize), x1);
	x6 = (x3.wrapping_add(0usize) as *const u32).read_unaligned();
	if ((x6) == (0u32)) {
		res = x5.wrapping_add(x4);
		return res;
	}
	let t1 = i858d8ff0e83197a8(l, lid0, live, x3.wrapping_add(72usize), x1);
	x7 = t1.wrapping_add(x4 & 1i64.wrapping_shl((x6 as i64) as u32).wrapping_sub(1i64));
	res = ((x5.wrapping_add(x4.wrapping_shr((x6 as i64) as u32)) as u64).wrapping_shl((x6 as u64) as u32) | (x7 as u64)) as i64;
	return res;
}

/// `text_len`.
pub(super) unsafe fn i7290521960c4fbd7(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let [mut x1, mut x2, mut x3, mut x4] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x1 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 32);
	let t2 = Z2;
	x4 = t2;
	let mut t3 = live;
	loop {
		let t4 = i65d3f2a85b7d1d24(l, lid0, t3, x0b, x0i, &mut x1, &mut x2);
		x3 = t4;
		let t5 = cne_r(t4, t2);
		let t6 = splat(4294967295u32);
		let t7 = cne_r(x3, t6);
		let t8 = t5 & t7;
		t3 = t3 & t8;
		if !any(&t3) { break; }
		let t9 = x4 + x3;
		x4 = bsl_r(t3, t9, x4);
	}
	res = x4;
	return res;
}

/// `delta_runs_shape_of`.
pub(super) unsafe fn i73421e08a0bddd8a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8) {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	let t0: u32;
	if (((x1.wrapping_add(328usize) as *const u32).read_unaligned()) == (810440018u32)) {
		t0 = 344u32;
	} else {
		t0 = 432u32;
	}
	x2 = t0;
	x3 = 0u32;
	loop {
		if !(x3 < 128u32.checked_div(4u32).unwrap_or(0)) { break; }
		(x0.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x3)) as u64) as usize) as *mut u32).write_unaligned((x1.wrapping_add((x2.wrapping_add(4u32.wrapping_mul(x3)) as u64) as usize) as *const u32).read_unaligned());
		let t1 = x3;
		x3 = x3.wrapping_add(1u32);
	}
}

/// `wave_retract_scan_inner`.
pub(super) unsafe fn i7356ff83ff3135dd(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
	let mut x21: bool = false;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x27: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: bool = false;
	let mut x34: bool = false;
	let [mut x28, mut x29] = [Z2; 2];
	let mut x22 = Z4;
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
		x13 = (arg2.wrapping_add(12usize) as *const u32).read_unaligned();
		x14 = (arg2.wrapping_add(8usize) as *const u32).read_unaligned();
		x15 = id97af64fc56f8a79(l, lid0, live, x12);
		if ((x14) == (4u32)) {
			let mut t11: bool = (x12.wrapping_add(352usize) as *const u32).read_unaligned() == 0u32;
			if !t11 {
				t11 = (x12.wrapping_add(356usize) as *const u32).read_unaligned() != 0u32;
			}
			if t11 {
				return;
			}
			x16 = (x12.wrapping_add(364usize) as *const u32).read_unaligned();
			x17 = (x12.wrapping_add(368usize) as *const u32).read_unaligned();
			x18 = 0u32;
			loop {
				if !(x18 < x15) { break; }
				x19 = (x12.wrapping_add((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x18).wrapping_add(5u32))) as u64) as usize) as *const u32).read_unaligned();
				x20 = (x12.wrapping_add((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x18).wrapping_add(2u32))) as u64) as usize) as *const u32).read_unaligned();
				x21 = x20 != 0u32;
				let mut t12: bool = x16 == 1u32;
				if t12 {
					t12 = x19 == 1u32;
				}
				let mut t13: bool = t12;
				if t13 {
					t13 = (x12.wrapping_add((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x18).wrapping_add(4u32))) as u64) as usize) as *const u32).read_unaligned() == x17;
				}
				if t13 {
					let t14: u32;
					if !(x21) {
						t14 = 5u32;
					} else {
						let t15: u32;
						if (((4294967295u32).wrapping_sub(x20)) <= (x17)) {
							t15 = 2u32;
						} else {
							t15 = 7u32;
						}
						t14 = t15;
					}
					(x12.wrapping_add((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x18).wrapping_add(5u32))) as u64) as usize) as *mut u32).write_unaligned(t14);
				} else {
					let mut t16: bool = x16 == 2u32;
					if t16 {
						t16 = x19 == 3u32;
					}
					let mut t17: bool = t16;
					if t17 {
						t17 = x21;
					}
					if t17 {
						(x12.wrapping_add((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x18).wrapping_add(5u32))) as u64) as usize) as *mut u32).write_unaligned(6u32);
					}
				}
				let t18 = x18;
				x18 = x18.wrapping_add(1u32);
			}
		}
		x22 = splat64(0u64);
		x23 = 0u32;
		't19: loop {
			if !(x23 < 8u32) { break; }
			't20: {
				x24 = 0u32;
				x25 = 0u32;
				x26 = 0u32;
				't21: loop {
					if !(x26 < x15) { break; }
					't22: {
						let t23 = i8cede7595aeba7d7(l, lid0, live, x11, x12, x26, x13, x14);
						if ((t23) != (x23)) {
							break 't22;
						}
						x27 = (x12.wrapping_add((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x26).wrapping_add(5u32))) as u64) as usize) as *const u32).read_unaligned();
						let t24 = i4de9470dc72e4c0a(l, lid0, live, x27);
						let t25: u32;
						if t24 {
							t25 = 1u32;
						} else {
							t25 = 0u32;
						}
						let t26 = i0592d0bdf8f5b70c(l, lid0, live, x27);
						let t27: u32;
						if t26 {
							t27 = 1u32;
						} else {
							t27 = 0u32;
						}
						x24 = x24.wrapping_add(t25.wrapping_add(t27));
						let t28 = i0592d0bdf8f5b70c(l, lid0, live, x27);
						if t28 {
							let t29 = x25;
							x25 = x25.wrapping_add(1u32);
						}
					}
					let t30 = x26;
					x26 = x26.wrapping_add(1u32);
				}
				if ((x14) == (4u32)) {
					(x12.wrapping_add((448u32.wrapping_add(4u32.wrapping_mul(x23)) as u64) as usize) as *mut u32).write_unaligned(x25);
				}
				if ((x24) == (0u32)) {
					break 't20;
				}
				let t31: u32 = (arg1.wrapping_add((2u32.wrapping_add(x23) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
				let t32 = if760e5411abc21d8(l, lid0, live, arg0, t31);
				x28 = i365322609480ee58(l, lid0, live, t32, x24);
				let t33 = splat(4294967295u32);
				let t34 = ceq_r(x28, t33);
				let mut t35 = Z2;
				let t36 = live & t34;
				let t37 = live & !t34;
				{
					let t38 = splat(268435455u32);
					t35 = bsl_r(t36, t38, t35);
				}
				{
					t35 = bsl_r(t37, x28, t35);
				}
				x29 = t35;
				x30 = 0u32;
				't39: loop {
					if !(x30 < 2u32) { break; }
					x31 = 0u32;
					't40: loop {
						if !(x31 < x15) { break; }
						't41: {
							let t42 = i8cede7595aeba7d7(l, lid0, live, x11, x12, x31, x13, x14);
							if ((t42) != (x23)) {
								break 't41;
							}
							x32 = (x12.wrapping_add((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x31).wrapping_add(5u32))) as u64) as usize) as *const u32).read_unaligned();
							x33 = i4de9470dc72e4c0a(l, lid0, live, x32);
							x34 = i0592d0bdf8f5b70c(l, lid0, live, x32);
							let t43: i32;
							if ((x30) != (0u32)) {
								t43 = (!x34) as i32;
							} else {
								t43 = (!x33) as i32;
							}
							if ((t43) != 0) {
								break 't41;
							}
							let mut t44: bool = x30 != 0u32;
							if t44 {
								t44 = x33;
							}
							if t44 {
								let t45 = bits(&live);
								if t45 != 0 {
								    let j = 31 - t45.leading_zeros() as usize;
								    (x12.wrapping_add((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x31).wrapping_add(6u32))) as u64) as usize) as *mut u32).write_unaligned(words2(x29)[j]);
								}
							} else {
								let t46 = bits(&live);
								if t46 != 0 {
								    let j = 31 - t46.leading_zeros() as usize;
								    (x12.wrapping_add((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x31).wrapping_add(3u32))) as u64) as usize) as *mut u32).write_unaligned(words2(x29)[j]);
								}
							}
							let t47 = splat(268435455u32);
							let t48 = cne_r(x29, t47);
							let t49 = live & t48;
							{
								let t50 = x29;
								x29 = x29 - t49;
								let t51 = x22 + splat64(1u64);
								let t52 = x22;
								x22 = bsl_w(t49, t51, x22);
							}
						}
						let t53 = x31;
						x31 = x31.wrapping_add(1u32);
					}
					let t54 = x30;
					x30 = x30.wrapping_add(1u32);
				}
			}
			let t55 = x23;
			x23 = x23.wrapping_add(1u32);
		}
		let t56 = splat64((x12.wrapping_add(344usize) as *const u64).read_unaligned()) + x22;
		let t57 = words4(t56);
		let t58 = bits(&live);
		if t58 != 0 { let j = 31 - t58.leading_zeros() as usize; (x12.wrapping_add(344usize) as *mut u64).write_unaligned((t57[8 + j] as u64) << 32 | t57[j] as u64); }
	}
}

/// `refused`.
#[inline]
pub(super) unsafe fn i736016fbe3cc6873(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> bool {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	res = (a0.wrapping_add(8usize) as *const u32).read_unaligned() != 0u32;
	return res;
}

/// `k0_total`.
#[inline]
pub(super) unsafe fn i73aee4535311dec9(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((428u32.wrapping_add(4u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `span_len`.
#[inline]
pub(super) unsafe fn i73dce52077d13813(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `layer_of`.
pub(super) unsafe fn i73e42819266dde6d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> [u8; 80] {
	let mut x3 = [0u8; 80];
	let mut x2: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: [u8; 80] = [0u8; 80];
	if !any(&live) { return res; }
	x2 = if760e5411abc21d8(l, lid0, live, x0, x1);
	let t0 = id5db5c6602de181a(l, lid0, live, x0);
	((x3.as_mut_ptr() as *const u8).wrapping_add(72usize) as *mut *const u8).write_unaligned(t0);
	let t1 = idd17666eae9f8eed(l, lid0, live, x2);
	if t1 {
		((x3.as_mut_ptr() as *const u8).wrapping_add(64usize) as *mut bool).write_unaligned(1i32 != 0);
		((x3.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(x2);
		((x3.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(x2);
		((x3.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut *const u8).write_unaligned(x2);
		let t2 = ia1d39e564367d042(l, lid0, live, x2);
		((x3.as_mut_ptr() as *const u8).wrapping_add(52usize) as *mut u32).write_unaligned(t2);
		let t3 = i66b3d4aeaecfe11a(l, lid0, live, x0, ((x3.as_mut_ptr() as *const u8).wrapping_add(52usize) as *const u32).read_unaligned());
		((x3.as_mut_ptr() as *const u8).wrapping_add(44usize) as *mut u32).write_unaligned(t3);
		let t4 = ib982d6185cf64269(l, lid0, live, x2);
		((x3.as_mut_ptr() as *const u8).wrapping_add(48usize) as *mut u32).write_unaligned(((x3.as_mut_ptr() as *const u8).wrapping_add(44usize) as *const u32).read_unaligned().wrapping_add(t4));
		((x3.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut u32).write_unaligned((x2.wrapping_add(344usize) as *const u32).read_unaligned());
		((x3.as_mut_ptr() as *const u8).wrapping_add(60usize) as *mut u32).write_unaligned((x2.wrapping_add(348usize) as *const u32).read_unaligned());
		((x3.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut *const u8).write_unaligned(x2.wrapping_add(344usize).wrapping_add(48usize));
		((x3.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut *const u8).write_unaligned(0u64 as u64 as usize as *const u8);
		((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u32).write_unaligned(0u32);
		res = ((x3.as_mut_ptr() as *const u8) as *const [u8; 80]).read_unaligned();
		return res;
	}
	((x3.as_mut_ptr() as *const u8).wrapping_add(64usize) as *mut bool).write_unaligned(0i32 != 0);
	((x3.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(x2.wrapping_add((x2.wrapping_add(336usize) as *const u64).read_unaligned() as usize));
	((x3.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(x2.wrapping_add((x2.wrapping_add(344usize) as *const u64).read_unaligned() as usize));
	((x3.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut *const u8).write_unaligned(x2.wrapping_add((x2.wrapping_add(352usize) as *const u64).read_unaligned() as usize));
	let t5 = i155e2e3d3c310fd2(l, lid0, live, ((x3.as_mut_ptr() as *const u8) as *const *const u8).read_unaligned());
	((x3.as_mut_ptr() as *const u8).wrapping_add(44usize) as *mut u32).write_unaligned(t5);
	((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u32).write_unaligned((x2.wrapping_add(444usize) as *const u32).read_unaligned());
	let mut t6: bool = ((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *const u32).read_unaligned() != 0u32;
	if t6 {
		t6 = (x2.wrapping_add(392usize) as *const u64).read_unaligned() != 0u64;
	}
	let t7: *const u8;
	if t6 {
		t7 = x2.wrapping_add((x2.wrapping_add(392usize) as *const u64).read_unaligned() as usize);
	} else {
		t7 = 0u64 as u64 as usize as *const u8;
	}
	((x3.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut *const u8).write_unaligned(t7);
	let t8 = i6660b36bab760404(l, lid0, live, x2);
	((x3.as_mut_ptr() as *const u8).wrapping_add(48usize) as *mut u32).write_unaligned(t8);
	let t9: u32;
	if (((((((x3.as_mut_ptr() as *const u8) as *const *const u8).read_unaligned().wrapping_add(4usize) as *const u32).read_unaligned()) & (64u32))) != (0u32)) {
		t9 = (((x3.as_mut_ptr() as *const u8) as *const *const u8).read_unaligned().wrapping_add(208usize) as *const u32).read_unaligned();
	} else {
		t9 = 4294967295u32;
	}
	((x3.as_mut_ptr() as *const u8).wrapping_add(52usize) as *mut u32).write_unaligned(t9);
	((x3.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut u32).write_unaligned((x2.wrapping_add(432usize) as *const u32).read_unaligned());
	((x3.as_mut_ptr() as *const u8).wrapping_add(60usize) as *mut u32).write_unaligned((x2.wrapping_add(436usize) as *const u32).read_unaligned());
	((x3.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut *const u8).write_unaligned(x2.wrapping_add(432usize).wrapping_add(48usize));
	res = ((x3.as_mut_ptr() as *const u8) as *const [u8; 80]).read_unaligned();
	return res;
}

/// `k0_relation`.
pub(super) unsafe fn i73fa7489af46464e(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: &mut R<4>, x3: &mut R<2>) -> R<2> {
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(288))));
	let t2: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(288))));
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = splat64(x0b as usize as u64) + t3;
	let t5 = cat_w(lo(t4), hi(t4));
	x4 = i52a52a764aff6ca5(l, lid0, live, t5, x1, 7u32);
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
				let t17 = i64bc8b8e42ae5ebb(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(288)), t14[j]);
				let t18: u64 = t17 as u64;
				t15[j] = t18 as u32;
				t15[8 + j] = (t18 >> 32) as u32;
			}
			t12 = regs4(t15);
		} else {
			let t19: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(288))));
			let t20: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(288))));
			let t21 = cat_w(lo(t19), lo(t20));
			let t22 = splat64(x0b as usize as u64) + t21;
			let t23 = cat_w(lo(t22), hi(t22));
			t12 = i1191676f798a88c6(l, lid0, live, t23, x4);
		}
		(*(core::ptr::addr_of_mut!(*x2) as *mut [R<4>; 1]))[0] = bsl_w(live, t12, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<4>; 1]))[0]);
		res = bsl_r(live, t6, res);
		live = live & !live;
	}
	res
}

/// `clif_f16_get`.
#[inline(never)]
pub(super) unsafe fn i7403ab9df5a606ff(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: u32) -> R<4> {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u64 = 0;
	let mut x7: u64 = 0;
	let mut live = k;
	let mut res = Z4;
	x4 = i05d8562f3c727123(l, lid0, live, x0, x1, x2);
	x5 = iaeda6d3dce6dac8f(l, lid0, live, x0, x1, 1u32.wrapping_add(x2), x3.wrapping_shr(10u32 as u32));
	x6 = i994290b359c24673(l, lid0, live, x4);
	let t0 = id24ad362ddeee67f(l, lid0, live, x0, x1, x5, (x3 & 1023u32).wrapping_mul(x4), 8u32);
	x7 = t0 & x6;
	let t1: R<4>;
	if ((x7) == (x6)) {
		let t2: R<4>;
		let t3 = bits(&live);
		let mut t4 = [0u32; 16];
		let mut t5 = t3;
		while t5 != 0 {
			let j = t5.trailing_zeros() as usize;
			t5 &= t5 - 1;
			let t6 = i9ffe2023ea0d1fe7(l, lid0, x0, x1, x2.wrapping_add(1u32), x3);
			let t7: u64 = t6;
			t4[j] = t7 as u32;
			t4[8 + j] = (t7 >> 32) as u32;
		}
		t2 = regs4(t4);
		t1 = t2;
	} else {
		t1 = splat64(x7);
	}
	res = t1;
	return res;
}

/// `po_new_col`.
pub(super) unsafe fn i74053ee1130fccf2(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<4>, x4: R<4>) -> R<2> {
	let mut x5: u32 = 0;
	let mut x6 = Z2;
	let mut x7 = Z4;
	let mut live = k;
	let mut res = Z2;
	let t0 = i3a87ef452a22b6be(l, lid0, live, x0, x1b, x1i, x3, x4);
	let t1 = live & t0;
	{
		let t2 = splat(4294967295u32);
		res = bsl_r(t1, t2, res);
		live = live & !t1;
	}
	if any(&live) {
		x5 = 0u32;
		x6 = i030bcf89adf327f3(l, lid0, live, x0, x1b, x1i, x2);
		let mut t3 = live;
		loop {
			let t4 = splat(x5);
			let t5 = clt_r(t4, x6);
			t3 = t3 & t5;
			if !any(&t3) { break; }
			let t6 = i3adbda81b31a639d(l, lid0, t3, x0, x1b, x1i, x2, x5, &mut x7);
			let t7 = splat(1u32);
			let t8 = ceq_r(t6, t7);
			let t9 = eq64(x7, x3);
			let t10 = t8 & t9;
			let t11 = t3 & t10;
			{
				let t12 = splat(x5);
				res = bsl_r(t11, t12, res);
				live = live & !t11;
			}
			let t13 = t3 & live;
			let t14 = x5;
			x5 = x5.wrapping_add(1u32);
			t3 = t3 & live;
		}
		if any(&live) {
			let t15 = splat(4294967295u32);
			res = bsl_r(live, t15, res);
			live = live & !live;
		}
	}
	res
}

/// `docs_of_docs_of_items_inner`.
pub(super) unsafe fn i740c5120214a7304(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = if71d5b67cf53d272(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = if71d5b67cf53d272(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `k0_is_statement`.
pub(super) unsafe fn i741d2d3e57ad0b95(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x1);
	let t1 = Z2;
	let t2 = cne_r(t0, t1);
	let t3 = live & t2;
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
				let t9 = ib8e24ae35c41914d(l, lid0, splat(u32::MAX), (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(40usize), x1.wrapping_add(j as u32));
				t7[j] = vgetq_lane_u32::<0>(t9[0]);
			}
			t5 = regs2(t7);
		} else {
			let t10 = splat64((x0.wrapping_add(8usize) as *const *const u8).read_unaligned() as usize as u64);
			let t11 = splat64(x0.wrapping_add(40usize) as usize as u64);
			t5 = i1c8cc5d5b29e0c7f(l, lid0, t3, t10, t11, t0);
		}
		let t12 = ceq_r(t5, t1);
		t4 = bsl_r(t3, t12, t4);
	}
	let t13 = live & t4;
	let mut t14: R<2> = t4;
	if any(&t13) {
		let t15: R<2>;
		let t16 = bits(&t13);
		if t16.count_ones() <= 2 {
			let mut t17 = [0u32; 8];
			let mut t18 = t16;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = ide0b91f5240ed81a(l, lid0, splat(u32::MAX), x0, x1.wrapping_add(j as u32));
				t17[j] = vgetq_lane_u32::<0>(t19[0]);
			}
			t15 = regs2(t17);
		} else {
			let t20 = splat64(x0 as usize as u64);
			t15 = i2ec516cdbf5d05e8(l, lid0, t13, t20, t0);
		}
		t14 = bsl_r(t13, t15, t14);
	}
	res = t14;
	return res;
}

/// `wv_value`.
pub(super) unsafe fn i74403984cfc85eac(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: i64, x3: *const u8, x4: u32, x5: u32) -> R<4> {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x6 = x5 & 255u32;
	x7 = x5.wrapping_shr(8u32 as u32) & 255u32;
	x8 = x5.wrapping_shr(16u32 as u32) & 255u32;
	if ((x7) == (255u32)) {
		res = splat64(x2 as u64);
		return res;
	}
	if ((x7) == (253u32)) {
		let t0 = i42df9b8a8d868343(l, lid0, live, x3, x4, 4u32.wrapping_add(x6));
		let t1 = ida16f58f53057246(l, lid0, live, (x1.wrapping_add(32usize) as *const *const u8).read_unaligned(), (x3.wrapping_add((t0 as u64) as usize) as *const u32).read_unaligned());
		res = splat64(t1 as u64);
		return res;
	}
	let mut t2: bool = x7 == 6u32;
	if !t2 {
		t2 = x6 == 255u32;
	}
	let t3: u32;
	if t2 {
		t3 = 0u32;
	} else {
		let t4 = i42df9b8a8d868343(l, lid0, live, x3, x4, 4u32.wrapping_add(x6));
		t3 = (x3.wrapping_add((t4 as u64) as usize) as *const u32).read_unaligned();
	}
	x9 = t3;
	res = i91d14f89f450aa66(l, lid0, live, x0, x1, x2, x7, x9, x8);
	return res;
}

/// `probe_outside`.
pub(super) unsafe fn i74427ceadd78a169(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1b: *const u8, x1i: u32, x2: R<2>) -> R<2> {
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(184u64);
	let t1 = lda_u32(t0, live);
	let t2 = splat(4294967295u32);
	let t3 = ceq_r(t1, t2);
	let t4 = live & t3;
	{
		let t5 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t4, t5, res);
		live = live & !t4;
	}
	if any(&live) {
		let t6 = x0 + splat64(184u64);
		let t7 = lda_u32(t6, live);
		x3 = i7a129ee4ae12ad9c(l, lid0, live, x1b, x1i, x2, t7);
		let t8 = x0 + splat64(192u64);
		let t9 = lda_u64(t8, live);
		let t10 = lt64s(x3, t9);
		let t11 = x0 + splat64(200u64);
		let t12 = lda_u64(t11, live);
		let t13 = lt64s(t12, x3);
		let t14 = t10 | t13;
		res = bsl_r(live, t14, res);
		live = live & !live;
	}
	res
}

/// `ch_chain_reads`.
pub(super) unsafe fn i74be8e1716df262a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> bool {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x3 = x1.wrapping_add(48u32);
	x4 = 0u32;
	x5 = (x0.wrapping_add((x1.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
	't0: loop {
		if !(x4 < x5) { break; }
		let mut t1: bool = (x0.wrapping_add((x3.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() == x2;
		if t1 {
			t1 = ((x0.wrapping_add((x3.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned() & 255u32) == 255u32;
		}
		if t1 {
			res = 1i32 != 0;
			return res;
		}
		x3 = x3.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul((x0.wrapping_add((x3.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned()))));
		let t2 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	res = 0i32 != 0;
	return res;
}

/// `px_at`.
#[inline]
pub(super) unsafe fn i74cc5bcae0ac2465(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(4u32);
	let t1 = t0 * x0;
	let t2 = splat(328u32);
	res = t2 + t1;
	return res;
}

/// `merge_encwords_items_n`.
pub(super) unsafe fn i74dca5b7c086c34c(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_0: *const u8 = core::ptr::null();
	let mut x9_60: u32 = 0;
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
	x9_0 = (t5.as_ptr() as *const *const u8).read_unaligned();
	x9_60 = (t5.as_ptr().wrapping_add(60) as *const u32).read_unaligned();
	x9_100 = (t5.as_ptr().wrapping_add(100) as *const u32).read_unaligned();
	let t6 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t7: u32;
	if t6 {
		t7 = 0u32;
	} else {
		let t8: u32;
		if ((x9_100) != (0u32)) {
			t8 = (x9_0.wrapping_add((x9_60.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
		} else {
			t8 = 0u32;
		}
		t7 = t8;
	}
	res = t7;
	return res;
}

/// `chains_count_inner`.
pub(super) unsafe fn i753d455ac501f6fb(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x16 = [[0u8; 208]; 8];
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: *const u8 = core::ptr::null();
	let [mut x13, mut x17] = [Z2; 2];
	let [mut x14, mut x15] = [Z4; 2];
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
		let t11: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x10.wrapping_add(1u32).wrapping_mul(24u32).wrapping_add(2560u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(24u32))));
		let t12 = cat_w(lo(t11), Z2);
		let t13 = i232d6db3e563b71e(l, lid0, live, arg5, 11u32, t12);
		let t14 = !t13;
		let t15 = live & t14;
		{
			live = live & !t15;
		}
		if any(&live) {
			let t16 = i75f67c85c0cc976a(l, lid0, live, arg0, arg2);
			x12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t17 = Z2;
			x13 = t17;
			let t18 = iec62c99b447070c7(l, lid0, live, t16.as_ptr(), t0);
			let t19 = splat(4294967295u32);
			let t20 = cne_r(t18, t19);
			let t21 = live & t20;
			if any(&t21) {
				let t22 = splat64((t16.as_ptr() as *const *const u8).read_unaligned() as usize as u64);
				let t23 = splat((t16.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned());
				x14 = ib22974c45b223b2c(l, lid0, t21, t22, t23, t0, t17);
				let t24 = splat64((t16.as_ptr() as *const *const u8).read_unaligned() as usize as u64);
				let t25 = splat((t16.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned());
				let t26 = splat(1u32);
				x15 = ib22974c45b223b2c(l, lid0, t21, t24, t25, t0, t26);
				let t27 = ic2501c0538e846b5(l, lid0, t21, t16.as_ptr(), x14, x15);
				let t28 = words2(t21);
				for j in 0..8 { if t28[j] != 0 { core::ptr::copy(((t27.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x16.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
				x17 = i57f635dfcafdb72d(l, lid0, t21, x16.as_mut_ptr() as *const u8, 0u32);
				let mut t29 = t21;
				loop {
					let t30 = cne_r(x17, t19);
					t29 = t29 & t30;
					if !any(&t29) { break; }
					let t31 = splat64(x12 as usize as u64);
					let t32 = i0384e824da11eec9(l, lid0, t29, t16.as_ptr(), t31, x17);
					let mut t33 = Z2;
					let t34 = t29 & t32;
					let t35 = t29 & !t32;
					{
						t33 = bsl_r(t34, t26, t33);
					}
					{
						t33 = bsl_r(t35, t17, t33);
					}
					let t36 = x13 + t33;
					x13 = bsl_r(t29, t36, x13);
					let t37 = t29 & live;
					x17 = i57f635dfcafdb72d(l, lid0, t37, x16.as_mut_ptr() as *const u8, 0u32);
				}
			}
			let t38: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(24u32).wrapping_add(2560u32).wrapping_add(16u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(24u32))));
			let t39 = words2(t38);
			stj_u32(live, x13, |j| (x12 as *mut u8).add(t39[j] as usize * 1));
		}
	}
}

/// `k0_lit`.
pub(super) unsafe fn i75803de1237530d7(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 36], x1b: *const u8, x1i: u32, x2: R<2>, x3: R<2>, x4: R<2>, x5: R<2>, x6: &mut R<2>, x7: &mut R<2>) -> R<2> {
	let mut x8: *const u8 = core::ptr::null();
	let mut x20: u32 = 0;
	let mut x23: u32 = 0;
	let [mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x21, mut x22, mut x24, mut x25] = [Z2; 15];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x9 = i99a4191c8c8b927e(l, lid0, live, &mut (*x0), x5);
	let t0 = splat(4294967295u32);
	(*(core::ptr::addr_of_mut!(*x6) as *mut [R<2>; 1]))[0] = bsl_r(live, t0, (*(core::ptr::addr_of_mut!(*x6) as *mut [R<2>; 1]))[0]);
	let t1 = splat(25u32);
	let t2 = ceq_r(x9, t1);
	let t3 = live & t2;
	if any(&t3) {
		let t4 = (*x0)[23];
		let t5 = i77fb611ef62ff32c(l, lid0, t3, &mut (*x0), x1b, x1i, x2, x3, x4, t4, x5, &mut (*x7));
		res = bsl_r(t3, t5, res);
		live = live & !t3;
	}
	if any(&live) {
		let t6 = splat(26u32);
		let t7 = ceq_r(x9, t6);
		let t8 = live & t7;
		if any(&t8) {
			x10 = i860bfbfeb8515542(l, lid0, t8, &mut (*x0), x5, 33u32);
			let t9 = ceq_r(x10, t0);
			let t10 = t8 & t9;
			if any(&t10) {
				let mut t11 = t10;
				loop {
					(*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0] = bsl_r(t11, x5, (*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0]);
					let t12 = splat(9u32);
					res = bsl_r(t11, t12, res);
					live = live & !t11;
					t11 = t11 & live;
					if any(&t11) {
						let t13 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						t11 = t11 & t13;
					}
					if !any(&t11) { break; }
				}
			}
			let t14 = t8 & live;
			if any(&t14) {
				let t15 = i99a4191c8c8b927e(l, lid0, t14, &mut (*x0), x10);
				let t16 = cne_r(t15, t1);
				let t17 = t14 & t16;
				if any(&t17) {
					let mut t18 = t17;
					loop {
						(*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0] = bsl_r(t18, x10, (*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0]);
						let t19 = splat(10u32);
						res = bsl_r(t18, t19, res);
						live = live & !t18;
						t18 = t18 & live;
						if any(&t18) {
							let t20 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t18 = t18 & t20;
						}
						if !any(&t18) { break; }
					}
				}
				let t21 = t14 & live;
				if any(&t21) {
					let t22 = (*x0)[24];
					let t23 = i77fb611ef62ff32c(l, lid0, t21, &mut (*x0), x1b, x1i, x2, x3, x4, t22, x10, &mut (*x7));
					res = bsl_r(t21, t23, res);
					live = live & !t21;
				}
			}
		}
		if any(&live) {
			let t24 = splat(27u32);
			let t25 = cne_r(x9, t24);
			let t26 = live & t25;
			if any(&t26) {
				let mut t27 = t26;
				loop {
					(*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0] = bsl_r(t27, x5, (*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0]);
					let t28 = splat(13u32);
					res = bsl_r(t27, t28, res);
					live = live & !t27;
					t27 = t27 & live;
					if any(&t27) {
						let t29 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						t27 = t27 & t29;
					}
					if !any(&t27) { break; }
				}
			}
			if any(&live) {
				x11 = i860bfbfeb8515542(l, lid0, live, &mut (*x0), x5, 35u32);
				let t30 = ceq_r(x11, t0);
				let t31 = live & t30;
				if any(&t31) {
					let mut t32 = t31;
					loop {
						(*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0] = bsl_r(t32, x5, (*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0]);
						let t33 = splat(11u32);
						res = bsl_r(t32, t33, res);
						live = live & !t32;
						t32 = t32 & live;
						if any(&t32) {
							let t34 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t32 = t32 & t34;
						}
						if !any(&t32) { break; }
					}
				}
				if any(&live) {
					x12 = i860bfbfeb8515542(l, lid0, live, &mut (*x0), x5, 34u32);
					x13 = i860bfbfeb8515542(l, lid0, live, &mut (*x0), x5, 36u32);
					let t35 = ceq_r(x13, t0);
					let mut t36 = Z2;
					let t37 = live & t35;
					let t38 = live & !t35;
					{
						let t39 = Z2;
						t36 = bsl_r(t37, t39, t36);
					}
					if any(&t38) {
						let t40 = i99a4191c8c8b927e(l, lid0, t38, &mut (*x0), x13);
						t36 = bsl_r(t38, t40, t36);
					}
					x14 = t36;
					let t41 = ceq_r(x12, t0);
					let mut t42 = Z2;
					let t43 = live & t41;
					let t44 = live & !t41;
					{
						let t45 = Z2;
						t42 = bsl_r(t43, t45, t42);
					}
					if any(&t44) {
						let t46 = i99a4191c8c8b927e(l, lid0, t44, &mut (*x0), x12);
						t42 = bsl_r(t44, t46, t42);
					}
					x15 = t42;
					let t47 = splat(35u32);
					let t48 = ceq_r(x14, t47);
					let t49 = ceq_r(x15, t47);
					let t50 = t48 | t49;
					let t51 = live & t50;
					if any(&t51) {
						let t52 = ide7203f96e6b3b64(l, lid0, t51, &mut (*x0), x11);
						let t53 = ne64(t52, (*x0)[27]);
						let t54 = t51 & t53;
						if any(&t54) {
							let mut t55 = t54;
							loop {
								let t56 = ceq_r(x14, t47);
								let mut t57 = Z2;
								let t58 = t55 & t56;
								let t59 = t55 & !t56;
								{
									t57 = bsl_r(t58, x13, t57);
								}
								{
									t57 = bsl_r(t59, x12, t57);
								}
								(*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0] = bsl_r(t55, t57, (*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0]);
								let t60 = splat(20u32);
								res = bsl_r(t55, t60, res);
								live = live & !t55;
								t55 = t55 & live;
								if any(&t55) {
									let t61 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
									t55 = t55 & t61;
								}
								if !any(&t55) { break; }
							}
						}
						let t62 = t51 & live;
						if any(&t62) {
							(*(core::ptr::addr_of_mut!(*x6) as *mut [R<2>; 1]))[0] = bsl_r(t62, x5, (*(core::ptr::addr_of_mut!(*x6) as *mut [R<2>; 1]))[0]);
							res = bsl_r(t62, t0, res);
							live = live & !t62;
						}
					}
					if any(&live) {
						let t63 = splat(31u32);
						let t64 = ceq_r(x14, t63);
						let t65 = splat(32u32);
						let t66 = ceq_r(x14, t65);
						let t67 = t64 | t66;
						let t68 = live & t67;
						let mut t69: R<2> = t67;
						if any(&t68) {
							let t70 = ide7203f96e6b3b64(l, lid0, t68, &mut (*x0), x11);
							let t71 = eq64(t70, (*x0)[27]);
							t69 = bsl_r(t68, t71, t69);
						}
						let t72 = live & t69;
						if any(&t72) {
							let t73 = ceq_r(x12, t0);
							let t74 = t72 & t73;
							if any(&t74) {
								let mut t75 = t74;
								loop {
									(*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0] = bsl_r(t75, x5, (*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0]);
									let t76 = splat(12u32);
									res = bsl_r(t75, t76, res);
									live = live & !t75;
									t75 = t75 & live;
									if any(&t75) {
										let t77 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
										t75 = t75 & t77;
									}
									if !any(&t75) { break; }
								}
							}
							let t78 = t72 & live;
							if any(&t78) {
								let t79 = ceq_r(x14, t63);
								let t80 = t78 & t79;
								if any(&t80) {
									x16 = i860bfbfeb8515542(l, lid0, t80, &mut (*x0), x13, 39u32);
									let t81 = ceq_r(x16, t0);
									let t82 = t80 & t81;
									if any(&t82) {
										let mut t83 = t82;
										loop {
											(*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0] = bsl_r(t83, x13, (*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0]);
											let t84 = splat(16u32);
											res = bsl_r(t83, t84, res);
											live = live & !t83;
											t83 = t83 & live;
											if any(&t83) {
												let t85 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
												t83 = t83 & t85;
											}
											if !any(&t83) { break; }
										}
									}
									let t86 = t80 & live;
									if any(&t86) {
										let t87 = sx64(x3);
										let t88 = sx64(x4);
										let t89 = ide7203f96e6b3b64(l, lid0, t86, &mut (*x0), x16);
										let t90 = cat_w(lo(x2), Z2);
										i291dc1c62342b9aa(l, lid0, t86, x1b, x1i, 1u32, (*x0)[22], t90, t87, t88, (*x0)[26], t89);
										x17 = i860bfbfeb8515542(l, lid0, t86, &mut (*x0), x13, 30u32);
										let t91 = cne_r(x17, t0);
										let t92 = t86 & t91;
										if any(&t92) {
											let mut t93 = t92;
											loop {
												x18 = i8e88928ebc58f560(l, lid0, t93, &mut (*x0), x1b, x1i, x2, x3, x4, x17, &mut (*x7));
												let t94 = cne_r(x18, t0);
												let t95 = t93 & t94;
												{
													res = bsl_r(t95, x18, res);
													live = live & !t95;
												}
												t93 = t93 & live;
												if any(&t93) {
													let t96 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
													t93 = t93 & t96;
												}
												if !any(&t93) { break; }
											}
										}
									}
								}
								let t97 = t78 & !t79;
								if any(&t97) {
									x19 = i860bfbfeb8515542(l, lid0, t97, &mut (*x0), x13, 35u32);
									let t98 = ceq_r(x19, t0);
									let t99 = t97 & t98;
									if any(&t99) {
										let mut t100 = t99;
										loop {
											(*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0] = bsl_r(t100, x13, (*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0]);
											let t101 = splat(17u32);
											res = bsl_r(t100, t101, res);
											live = live & !t100;
											t100 = t100 & live;
											if any(&t100) {
												let t102 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
												t100 = t100 & t102;
											}
											if !any(&t100) { break; }
										}
									}
									let t103 = t97 & live;
									if any(&t103) {
										let t104 = sx64(x3);
										let t105 = sx64(x4);
										let t106 = ide7203f96e6b3b64(l, lid0, t103, &mut (*x0), x19);
										let t107 = cat_w(lo(x2), Z2);
										i291dc1c62342b9aa(l, lid0, t103, x1b, x1i, 1u32, (*x0)[22], t107, t104, t105, (*x0)[26], t106);
										x20 = 0u32;
										let mut t108 = t103;
										loop {
											let t109 = splat(if x20 < 2u32 { u32::MAX } else { 0 });
											t108 = t108 & t109;
											if !any(&t108) { break; }
											let t110: u32;
											if ((x20) == (0u32)) {
												t110 = 34u32;
											} else {
												t110 = 36u32;
											}
											x21 = i860bfbfeb8515542(l, lid0, t108, &mut (*x0), x13, t110);
											let t111 = ceq_r(x21, t0);
											let t112 = t108 & t111;
											if any(&t112) {
												let mut t113 = t112;
												loop {
													(*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0] = bsl_r(t113, x13, (*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0]);
													let t114 = splat(18u32);
													res = bsl_r(t113, t114, res);
													live = live & !t113;
													t113 = t113 & live;
													if any(&t113) {
														let t115 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
														t113 = t113 & t115;
													}
													if !any(&t113) { break; }
												}
											}
											let t116 = t108 & live;
											if any(&t116) {
												let t117 = sx64(x3);
												let t118 = sx64(x4);
												let t119 = cat_w(lo(x2), Z2);
												let t120 = splat64((x20 as i64) as u64);
												let t121 = cat_w(lo(x21), Z2);
												i291dc1c62342b9aa(l, lid0, t116, x1b, x1i, 2u32, (*x0)[22], t119, t117, t118, t120, t121);
												let mut t122 = t116;
												loop {
													x22 = i31473e0e80c748a9(l, lid0, t122, &mut (*x0), x1b, x1i, x21, &mut (*x7));
													let t123 = cne_r(x22, t0);
													let t124 = t122 & t123;
													{
														res = bsl_r(t124, x22, res);
														live = live & !t124;
													}
													t122 = t122 & live;
													if any(&t122) {
														let t125 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
														t122 = t122 & t125;
													}
													if !any(&t122) { break; }
												}
											}
											let t126 = t108 & live;
											let t127 = x20;
											x20 = x20.wrapping_add(1u32);
											t108 = t108 & live;
										}
									}
								}
								let t128 = t78 & live;
								if any(&t128) {
									let t129 = sx64(x3);
									let t130 = sx64(x4);
									let t131 = cat_w(lo(x2), Z2);
									let t132 = splat64(((-1i32) as i64) as u64);
									let t133 = cat_w(lo(x12), Z2);
									i291dc1c62342b9aa(l, lid0, t128, x1b, x1i, 2u32, (*x0)[22], t131, t129, t130, t132, t133);
									let t134 = i31473e0e80c748a9(l, lid0, t128, &mut (*x0), x1b, x1i, x12, &mut (*x7));
									res = bsl_r(t128, t134, res);
									live = live & !t128;
								}
							}
						}
						if any(&live) {
							let t135 = sx64(x3);
							let t136 = sx64(x4);
							let t137 = ide7203f96e6b3b64(l, lid0, live, &mut (*x0), x11);
							let t138 = cat_w(lo(x2), Z2);
							i291dc1c62342b9aa(l, lid0, live, x1b, x1i, 1u32, (*x0)[22], t138, t135, t136, (*x0)[25], t137);
							x23 = 0u32;
							let mut t139 = live;
							loop {
								let t140 = splat(if x23 < 2u32 { u32::MAX } else { 0 });
								t139 = t139 & t140;
								if !any(&t139) { break; }
								let t141: R<2>;
								if ((x23) == (0u32)) {
									t141 = x12;
								} else {
									t141 = x13;
								}
								x24 = t141;
								let t142 = ceq_r(x24, t0);
								let t143 = t139 & t142;
								if any(&t143) {
									let mut t144 = t143;
									loop {
										(*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0] = bsl_r(t144, x5, (*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0]);
										let t145 = splat(12u32);
										res = bsl_r(t144, t145, res);
										live = live & !t144;
										t144 = t144 & live;
										if any(&t144) {
											let t146 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
											t144 = t144 & t146;
										}
										if !any(&t144) { break; }
									}
								}
								let t147 = t139 & live;
								if any(&t147) {
									let t148 = sx64(x3);
									let t149 = sx64(x4);
									let t150 = cat_w(lo(x2), Z2);
									let t151 = splat64((x23 as i64) as u64);
									let t152 = cat_w(lo(x24), Z2);
									i291dc1c62342b9aa(l, lid0, t147, x1b, x1i, 2u32, (*x0)[22], t150, t148, t149, t151, t152);
									let mut t153 = t147;
									loop {
										x25 = i31473e0e80c748a9(l, lid0, t153, &mut (*x0), x1b, x1i, x24, &mut (*x7));
										let t154 = cne_r(x25, t0);
										let t155 = t153 & t154;
										{
											res = bsl_r(t155, x25, res);
											live = live & !t155;
										}
										t153 = t153 & live;
										if any(&t153) {
											let t156 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
											t153 = t153 & t156;
										}
										if !any(&t153) { break; }
									}
								}
								let t157 = t139 & live;
								let t158 = x23;
								x23 = x23.wrapping_add(1u32);
								t139 = t139 & live;
							}
							if any(&live) {
								res = bsl_r(live, t0, res);
								live = live & !live;
							}
						}
					}
				}
			}
		}
	}
	res
}

/// `rel_end`.
#[inline]
pub(super) unsafe fn i75e0822080ef6781(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = i155e2e3d3c310fd2(l, lid0, live, x0);
	let t1 = i30fbe18febf78706(l, lid0, live, x0, 0u32);
	res = t0.wrapping_add(t1);
	return res;
}

/// `ch_kf`.
pub(super) unsafe fn i75f67c85c0cc976a(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8) -> [u8; 48] {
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
	x2_8 = i0ae0b7a31a7cd734(l, lid0, live, a0);
	x2_12 = i0ae0b7a31a7cd734(l, lid0, live, a1);
	x2_16 = i0ae0b7a31a7cd734(l, lid0, live, a2);
	x2_20 = i0ae0b7a31a7cd734(l, lid0, live, a3);
	x2_24 = i0ae0b7a31a7cd734(l, lid0, live, a4);
	x2_28 = i0ae0b7a31a7cd734(l, lid0, live, a5);
	x2_32 = i0ae0b7a31a7cd734(l, lid0, live, a6);
	x2_36 = i0ae0b7a31a7cd734(l, lid0, live, a7);
	x2_40 = i0ae0b7a31a7cd734(l, lid0, live, a8);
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

/// `consolidate_digests_inner`.
pub(super) unsafe fn i7628bb1e317619ac(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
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
	let t15 = i7761051ecbad1227(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 1i32 != 0);
	let t16 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = iota(0u32);
	let t18 = ld_u32((t15.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t17, 48);
	let t19 = ia57580007c500a69(l, lid0, splat(u32::MAX), t16, t18);
	x17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t20 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t21 = i85c279888c4e1613(l, lid0, splat(u32::MAX), t19.as_ptr() as *const u8, 0u32);
	let t22 = i31dbde9244ca8182(l, lid0, splat(u32::MAX), t20, t15.as_ptr() as *const u8, 0u32, t21);
	if42df3193fc9e619(l, lid0, t15.as_ptr() as *const u8, 0u32, t19.as_ptr() as *const u8, 0u32, t22.as_ptr() as *const u8, 0u32, x13, x9, x10, arg8_x7);
}

/// `merge_passes_items_n`.
pub(super) unsafe fn i767fbd2cdd00b70c(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x8: *const u8 = core::ptr::null();
	let mut x7_0: *const u8 = core::ptr::null();
	let mut x6_44: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = idd32b09375fe1f49(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	x6_44 = (t0.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, x6_44);
	x7_0 = (t2.as_ptr() as *const *const u8).read_unaligned();
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i87c56e5e4d20cdae(l, lid0, live, x7_0, 12u32, x6_44);
	return res;
}

/// `wave_filter_count_items_n`.
#[inline]
pub(super) unsafe fn i76832db87f7c5878(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = ib088d4c63183690b(l, lid0, live, t0);
	return res;
}

/// `merge_passes_more`.
pub(super) unsafe fn i769624db7d0884ff(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> bool {
	let mut x8: *const u8 = core::ptr::null();
	let mut x7_0: *const u8 = core::ptr::null();
	let mut x6_44: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	let t0 = idd32b09375fe1f49(l, lid0, splat(u32::MAX), arg0, x1, x2, 0i32 != 0);
	x6_44 = (t0.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
	let t1 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, splat(u32::MAX), t1, x6_44);
	x7_0 = (t2.as_ptr() as *const *const u8).read_unaligned();
	x8 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i0ae9de9c8bf4cb17(l, lid0, x7_0, 12u32, x6_44);
	return res;
}

/// `po_group_walk`.
pub(super) unsafe fn i76b7fb98c2fdba1e(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<4>, x4: R<4>) -> R<4> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x10: u32 = 0;
	let mut x15: u32 = 0;
	let [mut x5, mut x6, mut x11, mut x12, mut x13, mut x14, mut x17, mut x18, mut x19, mut x20] = [Z2; 10];
	let [mut x7, mut x8, mut x9, mut x16, mut x21, mut x22, mut x23, mut x24] = [Z4; 8];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x5 = i030bcf89adf327f3(l, lid0, live, x0, x1b, x1i, x2);
	let t0 = Z2;
	x6 = t0;
	let t1 = i6a2d7a1c979f66ad(l, lid0, live, x0, x1b, x1i, x2);
	let t2 = live & t1;
	{
		let t3 = splat64(18446744073709551615u64);
		res = bsl_w(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4: R<2> = lo(x2);
		let t5 = shlv64(splat64(1u64), t4);
		x7 = x3 | t5;
		x8 = x4;
		let t6 = splat64(0u64);
		x9 = t6;
		x10 = 0u32;
		let mut t7 = live;
		loop {
			let t8 = iota(x1i);
			let t9 = ix_on(t7, t8);
			let t10 = ld_u32(x1b.wrapping_add(52u64 as usize) as *const u8, t9, 128);
			let t11 = splat(x10);
			let t12 = clt_r(t11, t10);
			t7 = t7 & t12;
			if !any(&t7) { break; }
			let mut t13 = Z2;
			let t14 = splat(4294967295u32);
			x11 = t14;
			x12 = t14;
			x13 = t0;
			x14 = t0;
			let t15 = splat(x10);
			let t16 = ceq_r(t15, x2);
			let t17 = shr64(x3, (x10 as u64) as u32);
			let t18 = splat(1u32);
			let t19 = lo(t17) & t18;
			let t20 = ne64(cat_w(t19, Z2), splat64(0u64));
			let t21 = t16 | t20;
			let t22 = t7 & !t21;
			let mut t23: R<2> = t21;
			if any(&t22) {
				let t24 = splat(x10);
				let t25 = i60f1dc78cb417d69(l, lid0, t22, x0, x1b, x1i, t24);
				let t26 = !t25;
				t23 = bsl_r(t22, t26, t23);
			}
			let t27 = t7 & !t23;
			let mut t28: R<2> = t23;
			if any(&t27) {
				let t29 = splat(x10);
				let t30 = i6a2d7a1c979f66ad(l, lid0, t27, x0, x1b, x1i, t29);
				t28 = bsl_r(t27, t30, t28);
			}
			let t31 = t7 & !t28;
			let mut t32: R<2> = t28;
			if any(&t31) {
				let t33 = splat(x10);
				let t34 = i8f9abf0ac22623ff(l, lid0, t31, x0, x1b, x1i, t33, &mut x11, &mut x12);
				let t35 = ceq_r(t34, t14);
				t32 = bsl_r(t31, t35, t32);
			}
			let t36 = t7 & t32;
			if any(&t36) {
				t13 = t13 | t36;
			}
			let t37: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t7[r], live[r]), t13[r])));
			if any(&t37) {
				let t38 = splat(x10);
				let t39 = i369e177b609c0c2d(l, lid0, t37, x0, x1b, x1i, t38, x7, &mut x13);
				let t40 = ceq_r(x13, t0);
				let t41 = t37 & t40;
				if any(&t41) {
					t13 = t13 | t41;
				}
				let t42: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t37[r], live[r]), t13[r])));
				if any(&t42) {
					x15 = 0u32;
					let mut t43 = t42;
					loop {
						let t44 = splat(x15);
						let t45 = clt_r(t44, x5);
						t43 = t43 & t45;
						if !any(&t43) { break; }
						x16 = splat64(0i64 as u64);
						let t46 = i3adbda81b31a639d(l, lid0, t43, x0, x1b, x1i, x2, x15, &mut x16);
						let t47 = ceq_r(t46, t18);
						let t48 = t43 & t47;
						let mut t49: R<2> = t47;
						if any(&t48) {
							let t50 = i3a87ef452a22b6be(l, lid0, t48, x0, x1b, x1i, x16, x3);
							let t51 = !t50;
							t49 = bsl_r(t48, t51, t49);
						}
						let t52 = t43 & t49;
						let mut t53: R<2> = t49;
						if any(&t52) {
							let t54 = i0b8738892982afb5(l, lid0, t52, x0, x1b, x1i, x10, x16);
							let t55 = !t54;
							t53 = bsl_r(t52, t55, t53);
						}
						let t56 = t43 & t53;
						{
							x14 = bsl_r(t56, t18, x14);
						}
						let t57 = t43 & live;
						let t58 = x15;
						x15 = x15.wrapping_add(1u32);
					}
					let t59 = cne_r(x14, t0);
					let t60 = t42 & t59;
					if any(&t60) {
						t13 = t13 | t60;
					}
					let t61: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t42[r], live[r]), t13[r])));
					if any(&t61) {
						let t62 = cne_r(x12, t14);
						let mut t63 = Z2;
						let t64 = t61 & t62;
						let t65 = t61 & !t62;
						{
							t63 = bsl_r(t64, x12, t63);
						}
						{
							t63 = bsl_r(t65, x11, t63);
						}
						x17 = t63;
						let t66 = ceq_r(x17, t14);
						let t67 = t61 & t66;
						if any(&t67) {
							t13 = t13 | t67;
						}
						let t68: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t61[r], live[r]), t13[r])));
						if any(&t68) {
							let t69 = splat(x10);
							x18 = i369e177b609c0c2d(l, lid0, t68, x0, x1b, x1i, t69, x3, &mut x13);
							let t70 = ceq_r(x18, t0);
							let t71 = t68 & t70;
							if any(&t71) {
								t13 = t13 | t71;
							}
							let t72: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t68[r], live[r]), t13[r])));
							if any(&t72) {
								x19 = t0;
								x20 = t0;
								x21 = t6;
								let t73 = splat(x10);
								let t74 = i030bcf89adf327f3(l, lid0, t72, x0, x1b, x1i, t73);
								x22 = ic6fe18415dee801c(l, lid0, t72, t74, x18, &mut x19);
								x23 = ib340fd9fe66808b6(l, lid0, t72, a0, x17, x22, x19, &mut x21);
								let t75: R<4>;
								let t76 = bits(&t72);
								if t76.count_ones() <= 2 {
									let t77 = words2(x17);
									let mut t78 = [0u32; 16];
									let mut t79 = t76;
									while t79 != 0 {
										let j = t79.trailing_zeros() as usize;
										t79 &= t79 - 1;
										let t80 = id2b0f0572c80bbc6(l, lid0, splat(u32::MAX), a0, t77[j], 0u64, 0u32);
										t78[j] = vgetq_lane_u32::<0>(t80[0]);
										t78[8 + j] = vgetq_lane_u32::<0>(t80[2]);
									}
									t75 = regs4(t78);
								} else {
									t75 = i977548d325894b7d(l, lid0, t72, a0, x17, t6, t0);
								}
								let t81 = splat(x10);
								x24 = i661b5e2072c32f68(l, lid0, t72, x0, x1b, x1i, t81, x17, x18, t75, &mut x20);
								let t82 = lt64(x24, x8);
								let t83 = t72 & t82;
								{
									x8 = bsl_w(t83, x24, x8);
								}
								let t84: R<4>;
								let t85 = bits(&t72);
								if t85.count_ones() <= 2 {
									let t86 = words4(x9);
									let t87 = words4(x23);
									let mut t88 = [0u32; 16];
									let mut t89 = t85;
									while t89 != 0 {
										let j = t89.trailing_zeros() as usize;
										t89 &= t89 - 1;
										let t90 = i3945503ec1602e5e(l, lid0, splat(u32::MAX), (t86[8 + j] as u64) << 32 | t86[j] as u64, (t87[8 + j] as u64) << 32 | t87[j] as u64);
										let t91: u64 = t90;
										t88[j] = t91 as u32;
										t88[8 + j] = (t91 >> 32) as u32;
									}
									t84 = regs4(t88);
								} else {
									t84 = i439aef31cc1a78b9(l, lid0, t72, x9, x23);
								}
								x9 = bsl_w(t72, t84, x9);
								x6 = bsl_r(t72, t18, x6);
							}
						}
					}
				}
			}
			let t92 = t7 & live;
			let t93 = x10;
			x10 = x10.wrapping_add(1u32);
		}
		let t94 = cne_r(x6, t0);
		let mut t95 = Z4;
		let t96 = live & t94;
		let t97 = live & !t94;
		if any(&t96) {
			let t98: R<4>;
			let t99 = bits(&t96);
			if t99.count_ones() <= 2 {
				let t100 = words4(x9);
				let mut t101 = [0u32; 16];
				let mut t102 = t99;
				while t102 != 0 {
					let j = t102.trailing_zeros() as usize;
					t102 &= t102 - 1;
					let t103 = ie97479e23b5acb05(l, lid0, splat(u32::MAX), (t100[8 + j] as u64) << 32 | t100[j] as u64, 65536u64);
					let t104: u64 = t103;
					t101[j] = t104 as u32;
					t101[8 + j] = (t104 >> 32) as u32;
				}
				t98 = regs4(t101);
			} else {
				let t105 = splat64(65536u64);
				t98 = ifa48334e9f5ddb03(l, lid0, t96, x9, t105);
			}
			let t106: R<4>;
			let t107 = bits(&t96);
			if t107.count_ones() <= 2 {
				let t108 = words4(x8);
				let t109 = words4(t98);
				let mut t110 = [0u32; 16];
				let mut t111 = t107;
				while t111 != 0 {
					let j = t111.trailing_zeros() as usize;
					t111 &= t111 - 1;
					let t112 = i3945503ec1602e5e(l, lid0, splat(u32::MAX), (t108[8 + j] as u64) << 32 | t108[j] as u64, (t109[8 + j] as u64) << 32 | t109[j] as u64);
					let t113: u64 = t112;
					t110[j] = t113 as u32;
					t110[8 + j] = (t113 >> 32) as u32;
				}
				t106 = regs4(t110);
			} else {
				t106 = i439aef31cc1a78b9(l, lid0, t96, x8, t98);
			}
			t95 = bsl_w(t96, t106, t95);
		}
		{
			let t114 = splat64(18446744073709551615u64);
			t95 = bsl_w(t97, t114, t95);
		}
		res = bsl_w(live, t95, res);
		live = live & !live;
	}
	res
}

/// `ungiven_one`.
pub(super) unsafe fn i76ba62ef6f89f1f9(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: u32, x2: u32, x3: *const u8, x4: u32, x5: *const u8, x6: R<2>) -> R<2> {
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let mut x8 = Z2;
	let mut live = k;
	let mut res = Z2;
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat(x1);
	let t2 = iota(x2);
	let t3 = ifd16ebe0544f57d1(l, lid0, live, t0, t1, t2);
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
				let t27 = i595b1e5e251a40d0(l, lid0, t24, arg0, x1, t2, x3, t26, x4);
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
					let t35 = ia4c7ba2e38eb0621(l, lid0, live, t32, t33, t2, t34);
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

/// `ix_entry`.
#[inline]
pub(super) unsafe fn i7742afe5b101574c(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> u32 {
    let a0: u32 = (x1.wrapping_add(216usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = ie0ed307f4b175115(l, lid0, live, x0, a0.wrapping_add(112u32), 8u32);
	res = t0.wrapping_add(x2.wrapping_mul(120u32));
	return res;
}

/// `src_of`.
pub(super) unsafe fn i7761051ecbad1227(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: bool) -> [[u8; 48]; 8] {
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
	let [mut x6, mut x4_44] = [Z2; 2];
	let mut live = k;
	let mut res: [[u8; 48]; 8] = [[0u8; 48]; 8];
	if !any(&live) { return res; }
	x4_0 = arg0;
	let t0 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x4_16 = t0.wrapping_add(432usize);
	if x3 {
		x4_8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x4_24 = x4_8.wrapping_add(344usize);
		x4_40 = (x2 as *const u32).read_unaligned();
		let t1 = ib982d6185cf64269(l, lid0, live, x4_8);
		x4_44 = splat(t1);
		x4_32 = 4294967295u32;
		x4_36 = 0u32;
		let mut t2 = [[0u8; 48]; 8];
		let t3 = words2(x4_44);
		for j in 0..8 { (t2[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x4_0); (t2[j].as_mut_ptr().add(8) as *mut *const u8).write_unaligned(x4_8); (t2[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned(x4_16); (t2[j].as_mut_ptr().add(24) as *mut *const u8).write_unaligned(x4_24); (t2[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x4_32); (t2[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(x4_36); (t2[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(x4_40); (t2[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t3[j]); }
		for j in 0..8 { { res[j] = (((t2.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *const [u8; 48]).read_unaligned(); } }
		return res;
	}
	x5_0 = (x2 as *const u32).read_unaligned();
	x5_4 = (x2.wrapping_add(4) as *const u32).read_unaligned();
	x5_8 = (x2.wrapping_add(8) as *const u32).read_unaligned();
	x4_8 = 0u64 as u64 as usize as *const u8;
	x4_32 = x5_0;
	x4_36 = x5_4;
	x4_40 = x5_8;
	let t4 = if760e5411abc21d8(l, lid0, live, arg0, x5_0);
	let t5 = if760e5411abc21d8(l, lid0, live, arg0, x5_0);
	let t6 = idd17666eae9f8eed(l, lid0, live, t5);
	let t7: u32;
	if t6 {
		t7 = 344u32;
	} else {
		t7 = 432u32;
	}
	x4_24 = t4.wrapping_add((t7 as u64) as usize);
	x4_44 = Z2;
	x6 = splat(x5_0);
	x7 = 0u32;
	loop {
		if !(x7 < x5_4) { break; }
		let t8 = splat64(arg0 as usize as u64);
		let t9 = ief9a5e5d927dcf60(l, lid0, live, t8, x6);
		let t10 = iota(0u32);
		let t11 = ix_on(live, t10);
		let t12 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t11, 80);
		let t13 = ix_on(live, t10);
		let t14 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t13, 80);
		let t15 = t12 - t14;
		let t16 = i20da1b892bfed53a(l, lid0, live, t9.as_ptr() as *const u8, 0u32);
		let t17 = t15 + t16;
		x4_44 = x4_44 + t17;
		let t18 = ix_on(live, t10);
		x6 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t18, 80);
		let t19 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	let mut t20 = [[0u8; 48]; 8];
	let t21 = words2(x4_44);
	for j in 0..8 { (t20[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x4_0); (t20[j].as_mut_ptr().add(8) as *mut *const u8).write_unaligned(x4_8); (t20[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned(x4_16); (t20[j].as_mut_ptr().add(24) as *mut *const u8).write_unaligned(x4_24); (t20[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x4_32); (t20[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(x4_36); (t20[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(x4_40); (t20[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t21[j]); }
	for j in 0..8 { { res[j] = (((t20.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *const [u8; 48]).read_unaligned(); } }
	return res;
}

/// `merge_enc_items_n`.
pub(super) unsafe fn i77af2356d3756bb7(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_88: u32 = 0;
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
	x9_88 = (t5.as_ptr().wrapping_add(88) as *const u32).read_unaligned();
	x9_100 = (t5.as_ptr().wrapping_add(100) as *const u32).read_unaligned();
	let t6 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t7: u32;
	if t6 {
		t7 = 0u32;
	} else {
		t7 = x9_100.wrapping_mul(x9_88);
	}
	res = t7;
	return res;
}

/// `umax`.
#[inline]
pub(super) unsafe fn i77d0fa05e70b412e(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0: u32;
	if ((x0) > (x1)) {
		t0 = x0;
	} else {
		t0 = x1;
	}
	res = t0;
	return res;
}

/// `po_own`.
pub(super) unsafe fn i77d86b25f7fd4c21(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<2>) -> R<2> {
	let mut x8: u32 = 0;
	let [mut x3, mut x6, mut x7, mut x9] = [Z2; 4];
	let [mut x4, mut x5] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x1b.wrapping_add(60u64 as usize) as *const u8, t1, 128);
	let t3 = splat(48u32);
	x3 = t2 + t3;
	let t4 = ix_on(live, t0);
	let t5 = ld_u64(x1b as *const u8, t4, 128);
	let t6 = ix_on(live, t0);
	let t7 = ld_u64(x1b as *const u8, t6, 128);
	let t8 = i9e51a5d49d9a1b7e(l, lid0, live, x0, t7, x1b.wrapping_add(72u64 as usize), x1i, x2);
	let t9 = x1b.wrapping_add(72u64 as usize);
	i808c742637b2f003(l, lid0, live, x0, t5, t9, x1i, t8, &mut x4, &mut x5);
	x6 = lo(x4);
	x7 = lo(x5);
	x8 = 0u32;
	let t10 = ix_on(live, t0);
	let t11 = ld_u64(x1b as *const u8, t10, 128);
	let t12 = ix_on(live, t0);
	let t13 = ld_u32(x1b.wrapping_add(60u64 as usize) as *const u8, t12, 128);
	let t14 = splat(24u32);
	let t15 = t13 + t14;
	let t16: R<2> = lo(t15);
	let t17 = t11 + cat_w(t16, Z2);
	x9 = lda_u32(t17, live);
	let mut t18 = live;
	loop {
		let t19 = splat(x8);
		let t20 = clt_r(t19, x9);
		t18 = t18 & t20;
		if !any(&t18) { break; }
		let t21 = ix_on(t18, t0);
		let t22 = ld_u64(x1b as *const u8, t21, 128);
		let t23 = splat(16u32);
		let t24 = x3 + t23;
		let t25: R<2> = lo(t24);
		let t26 = t22 + cat_w(t25, Z2);
		let t27 = lda_u32(t26, t18);
		let t28 = ceq_r(t27, x6);
		let t29 = ix_on(t18, t0);
		let t30 = ld_u64(x1b as *const u8, t29, 128);
		let t31 = splat(20u32);
		let t32 = x3 + t31;
		let t33: R<2> = lo(t32);
		let t34 = t30 + cat_w(t33, Z2);
		let t35 = lda_u32(t34, t18);
		let t36 = ceq_r(t35, x7);
		let t37 = t28 & t36;
		let t38 = t18 & t37;
		if any(&t38) {
			let t39 = ix_on(t38, t0);
			let t40 = ld_u64(x1b as *const u8, t39, 128);
			let t41 = splat(12u32);
			let t42 = x3 + t41;
			let t43: R<2> = lo(t42);
			let t44 = t40 + cat_w(t43, Z2);
			let t45 = lda_u32(t44, t38);
			let t46 = splat(268435456u32);
			let t47 = t45 & t46;
			let t48 = Z2;
			let t49 = cne_r(t47, t48);
			res = bsl_r(t38, t49, res);
			live = live & !t38;
		}
		let t50 = t18 & live;
		if any(&t50) {
			let t51 = ix_on(t50, t0);
			let t52 = ld_u64(x1b as *const u8, t51, 128);
			let t53: R<2>;
			let t54 = bits(&t50);
			if t54.count_ones() <= 2 {
				let t55 = words4(t52);
				let t56 = words2(x3);
				let mut t57 = [0u32; 8];
				let mut t58 = t54;
				while t58 != 0 {
					let j = t58.trailing_zeros() as usize;
					t58 &= t58 - 1;
					let t59 = if14152933540cd73(l, lid0, splat(u32::MAX), ((t55[8 + j] as u64) << 32 | t55[j] as u64) as usize as *const u8, t56[j]);
					t57[j] = t59;
				}
				t53 = regs2(t57);
			} else {
				t53 = i7070d7e2f660838b(l, lid0, t50, t52, x3);
			}
			x3 = t53;
		}
		let t60 = t18 & live;
		let t61 = x8;
		x8 = x8.wrapping_add(1u32);
		t18 = t18 & live;
	}
	if any(&live) {
		let t62 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t62, res);
		live = live & !live;
	}
	res
}

/// `k0_atom`.
pub(super) unsafe fn i77fb611ef62ff32c(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 36], x1b: *const u8, x1i: u32, x2: R<2>, x3: R<2>, x4: R<2>, x5: R<4>, x6: R<2>, x7: &mut R<2>) -> R<2> {
	let [mut x9, mut x10] = [Z2; 2];
	let mut x8 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		x9 = i84d31ea10e7221d1(l, lid0, t0, &mut (*x0), x6, &mut x8, &mut (*x7));
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x9, t1);
		let t3 = t0 & t2;
		{
			res = bsl_r(t3, x9, res);
			live = live & !t3;
		}
		t0 = t0 & live;
		if any(&t0) {
			let t4 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			t0 = t0 & t4;
		}
		if !any(&t0) { break; }
	}
	if any(&live) {
		let t5 = sx64(x3);
		let t6 = sx64(x4);
		let t7 = cat_w(lo(x2), Z2);
		i291dc1c62342b9aa(l, lid0, live, x1b, x1i, 1u32, (*x0)[22], t7, t5, t6, x5, x8);
		x10 = i860bfbfeb8515542(l, lid0, live, &mut (*x0), x6, 30u32);
		let t8 = splat(4294967295u32);
		let t9 = ceq_r(x10, t8);
		let mut t10 = Z2;
		let t11 = live & t9;
		let t12 = live & !t9;
		{
			t10 = bsl_r(t11, t8, t10);
		}
		if any(&t12) {
			let t13 = i8e88928ebc58f560(l, lid0, t12, &mut (*x0), x1b, x1i, x2, x3, x4, x10, &mut (*x7));
			t10 = bsl_r(t12, t13, t10);
		}
		res = bsl_r(live, t10, res);
		live = live & !live;
	}
	res
}

/// `st_side`.
pub(super) unsafe fn i781c451ddbdf025e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(12u32);
	let t1 = x1 + t0;
	let t2: R<2> = lo(t1);
	let t3 = x0 + cat_w(t2, Z2);
	let t4 = lda_u32(t3, live);
	let t5: R<2> = R(core::array::from_fn(|r| vshlq_u32(t4[r], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))));
	let t6 = splat(255u32);
	res = t5 & t6;
	return res;
}

/// `atom_hash`.
pub(super) unsafe fn i783b7f0ee032e565(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> R<4> {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let [mut x3, mut x4, mut x5] = [Z2; 3];
	let [mut x1, mut x2] = [Z4; 2];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x1 = splat64(2611923443488327891u64);
	let t0 = splat64(0u64);
	x2 = t0;
	x3 = splat(a0);
	x6 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = i7f1a38ec8da207b9(l, lid0, t1, x0, &mut x3, &mut x4);
		x5 = t2;
		let t3 = Z2;
		let t4 = cne_r(t2, t3);
		let t5 = splat(4294967295u32);
		let t6 = cne_r(x5, t5);
		let t7 = t4 & t6;
		t1 = t1 & t7;
		if !any(&t1) { break; }
		x7 = 0u32;
		loop {
			let t8 = splat(x7);
			let t9 = clt_r(t8, x5);
			let t10 = t9 & t1;
			if !any(&t10) { break; }
			let t11: R<2> = R(core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x7) & 31) as i32)))));
			let t12 = splat(255u32);
			let t13 = t11 & t12;
			let t14: R<2> = lo(t13);
			let t15 = shl64(cat_w(t14, Z2), (8u32.wrapping_mul(x6.checked_rem(8u32).unwrap_or(0)) as u64) as u32);
			let t16 = x2 | t15;
			x2 = bsl_w(t1, t16, x2);
			if (((x6).checked_rem(8u32).unwrap_or(0)) == (7u32)) {
				let t17: R<4>;
				let t18 = bits(&t1);
				if t18.count_ones() <= 2 {
					let t19 = words4(x1);
					let t20 = words4(x2);
					let mut t21 = [0u32; 16];
					let mut t22 = t18;
					while t22 != 0 {
						let j = t22.trailing_zeros() as usize;
						t22 &= t22 - 1;
						let t23 = i7d91501c8582fa84(l, lid0, splat(u32::MAX), (t19[8 + j] as u64) << 32 | t19[j] as u64, (t20[8 + j] as u64) << 32 | t20[j] as u64);
						let t24: u64 = t23;
						t21[j] = t24 as u32;
						t21[8 + j] = (t24 >> 32) as u32;
					}
					t17 = regs4(t21);
				} else {
					t17 = i0a4e63736ece0b4f(l, lid0, t1, x1, x2);
				}
				x1 = bsl_w(t1, t17, x1);
				x2 = bsl_w(t1, t0, x2);
			}
			let t25 = x7;
			x7 = x7.wrapping_add(1u32);
			let t26 = x6;
			x6 = x6.wrapping_add(1u32);
		}
	}
	if (((x6).checked_rem(8u32).unwrap_or(0)) != (0u32)) {
		x1 = i0a4e63736ece0b4f(l, lid0, live, x1, x2);
	}
	let t27 = splat64(x6 as u64);
	res = i0a4e63736ece0b4f(l, lid0, live, x1, t27);
	return res;
}

