//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `probe_open_below`.
pub(super) unsafe fn i9b5bde469a155604(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> R<2> {
	let mut x11: u32 = 0;
	let mut x15: u32 = 0;
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x12, mut x14, mut x17, mut x18, mut x19, mut x20] = [Z2; 15];
	let [mut x13, mut x16] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(184u64 as usize) as *const u8, t1, 200);
	let t3 = splat(4294967295u32);
	let t4 = ceq_r(t2, t3);
	let t5 = live & t4;
	{
		let t6 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t5, t6, res);
		live = live & !t5;
	}
	if any(&live) {
		let t7 = ix_on(live, t0);
		x2 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t7, 200);
		let t8 = Z2;
		x3 = t8;
		let mut t9 = live;
		loop {
			let t10 = clt_r(x3, x2);
			let t11 = t9 & t10;
			let mut t12: R<2> = t10;
			if any(&t11) {
				let t13 = iota(x1i);
				let t14 = ix_on(t11, t13);
				let t15 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t14, 80);
				let t16 = clt_r(x3, t15);
				t12 = bsl_r(t11, t16, t12);
			}
			let t17 = t9 & t12;
			let mut t18: R<2> = t12;
			if any(&t17) {
				let t19 = iota(x1i);
				let t20 = ix_on(t17, t19);
				let t21 = ld_u64(x1b.wrapping_add(24u64 as usize) as *const u8, t20, 80);
				let t22: R<2> = lo(x3);
				let t23 = t21 + cat_w(t22, Z2);
				let t24 = lda_u8(t23, t17);
				let t25: R<2>;
				let t26 = bits(&t17);
				if t26.count_ones() <= 2 {
					let t27 = words2(x3);
					let mut t28 = [0u32; 8];
					let mut t29 = t26;
					while t29 != 0 {
						let j = t29.trailing_zeros() as usize;
						t29 &= t29 - 1;
						let t30 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t27[j]);
						t28[j] = t30;
					}
					t25 = regs2(t28);
				} else {
					let t31: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
					let t32: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
					let t33 = cat_w(lo(t31), lo(t32));
					let t34 = splat64(x0b as usize as u64) + t33;
					let t35 = cat_w(lo(t34), hi(t34));
					t25 = icf0024cbfeca44f8(l, lid0, t17, t35, x3);
				}
				let t36 = ceq_r(t24, t25);
				t18 = bsl_r(t17, t36, t18);
			}
			t9 = t9 & t18;
			if !any(&t9) { break; }
			let t37 = x3;
			x3 = x3 - t9;
		}
		let t38 = ceq_r(x3, x2);
		let t39 = live & t38;
		let mut t40: R<2> = t38;
		if any(&t39) {
			let t41 = iota(x1i);
			let t42 = ix_on(t39, t41);
			let t43 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t42, 80);
			let t44 = clt_r(x2, t43);
			t40 = bsl_r(t39, t44, t40);
		}
		let t45 = live & t40;
		let mut t46: R<2> = t40;
		if any(&t45) {
			let t47 = iota(x1i);
			let t48 = ix_on(t45, t47);
			let t49 = ld_u64(x1b.wrapping_add(24u64 as usize) as *const u8, t48, 80);
			let t50: R<2> = lo(x2);
			let t51 = t49 + cat_w(t50, Z2);
			let t52 = lda_u8(t51, t45);
			let t53 = ix_on(t45, t0);
			let t54 = ld_u32(x0b.wrapping_add(184u64 as usize) as *const u8, t53, 200);
			let t55 = ceq_r(t52, t54);
			t46 = bsl_r(t45, t55, t46);
		}
		let t56 = live & t46;
		if any(&t56) {
			let t57 = iota(x1i);
			let t58 = ix_on(t56, t57);
			x4 = ld_u32(x1b.wrapping_add(44u64 as usize) as *const u8, t58, 80);
			let t59 = ix_on(t56, t57);
			x5 = ld_u32(x1b.wrapping_add(48u64 as usize) as *const u8, t59, 80);
			let mut t60 = t56;
			loop {
				let t61 = clt_r(x4, x5);
				t60 = t60 & t61;
				if !any(&t60) { break; }
				let t62 = x4 + x5;
				x6 = R(core::array::from_fn(|r| vshlq_u32(t62[r], vdupq_n_s32(-1))));
				let t63: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
				let t64: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
				let t65 = cat_w(lo(t63), lo(t64));
				let t66 = splat64(x0b as usize as u64) + t65;
				let t67 = cat_w(lo(t66), hi(t66));
				let t68 = ic7cfba02c40bfdae(l, lid0, t60, t67, x1b, x1i, x6, x2);
				let t69 = splat(0i32 as u32);
				let t70: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(t68[r]), vreinterpretq_s32_u32(t69[r]))));
				let t71 = t60 & t70;
				{
					let t72 = splat(1u32);
					let t73 = x6 + t72;
					x4 = bsl_r(t71, t73, x4);
				}
				let t74 = t60 & !t70;
				{
					x5 = bsl_r(t74, x6, x5);
				}
			}
			x7 = x4;
			let t75 = ix_on(t56, t57);
			x5 = ld_u32(x1b.wrapping_add(48u64 as usize) as *const u8, t75, 80);
			let mut t76 = t56;
			loop {
				let t77 = clt_r(x4, x5);
				t76 = t76 & t77;
				if !any(&t76) { break; }
				let t78 = x4 + x5;
				x8 = R(core::array::from_fn(|r| vshlq_u32(t78[r], vdupq_n_s32(-1))));
				let t79: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
				let t80: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
				let t81 = cat_w(lo(t79), lo(t80));
				let t82 = splat64(x0b as usize as u64) + t81;
				let t83 = cat_w(lo(t82), hi(t82));
				let t84 = ic7cfba02c40bfdae(l, lid0, t76, t83, x1b, x1i, x8, x2);
				let t85 = splat(0i32 as u32);
				let t86: R<2> = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(t84[r]), vreinterpretq_s32_u32(t85[r]))));
				let t87 = t76 & t86;
				{
					let t88 = splat(1u32);
					let t89 = x8 + t88;
					x4 = bsl_r(t87, t89, x4);
				}
				let t90 = t76 & !t86;
				{
					x5 = bsl_r(t90, x8, x5);
				}
			}
			x9 = x4;
			x4 = x7;
			x5 = x9;
			let mut t91 = t56;
			loop {
				let t92 = clt_r(x4, x5);
				t91 = t91 & t92;
				if !any(&t91) { break; }
				let t93 = x4 + x5;
				x10 = R(core::array::from_fn(|r| vshlq_u32(t93[r], vdupq_n_s32(-1))));
				let t94 = ix_on(t91, t0);
				let t95 = ld_u32(x0b.wrapping_add(184u64 as usize) as *const u8, t94, 200);
				let t96 = id32b86ce211559fa(l, lid0, t91, x1b, x1i, x10, t95);
				let t97 = ix_on(t91, t0);
				let t98 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t97, 200);
				let t99 = lt64s(t96, t98);
				let t100 = t91 & t99;
				{
					let t101 = splat(1u32);
					let t102 = x10 + t101;
					x4 = bsl_r(t100, t102, x4);
				}
				let t103 = t91 & !t99;
				{
					x5 = bsl_r(t103, x10, x5);
				}
			}
			let t104 = words2(t0);
			stj_u32(t56, t8, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t104[j] as usize * 200));
			let t105 = words2(t0);
			stj_u32(t56, x2, |j| (x0b.wrapping_add(168u64 as usize) as *mut u8).add(t105[j] as usize * 200));
			let t106 = words2(t0);
			stj_u32(t56, x7, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t106[j] as usize * 200));
			let t107 = words2(t0);
			stj_u32(t56, x4, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t107[j] as usize * 200));
			let t108 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t56, t108, res);
			live = live & !t56;
		}
		if any(&live) {
			x11 = 0u32;
			let t109: R<2>;
			let t110 = bits(&live);
			if t110.count_ones() <= 2 {
				let mut t111 = [0u32; 8];
				let mut t112 = t110;
				while t112 != 0 {
					let j = t112.trailing_zeros() as usize;
					t112 &= t112 - 1;
					let t113 = i8eb4362199b4fe16(l, lid0, splat(u32::MAX), (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(80)));
					t111[j] = t113;
				}
				t109 = regs2(t111);
			} else {
				t109 = if0d8b5b59f0be40f(l, lid0, live, x1b, x1i);
			}
			x12 = t109;
			let mut t114 = live;
			loop {
				let t115 = splat(x11);
				let t116 = clt_r(t115, x12);
				t114 = t114 & t116;
				if !any(&t114) { break; }
				let mut t117 = Z2;
				let t118: R<4>;
				let t119 = bits(&t114);
				if t119.count_ones() <= 2 {
					let mut t120 = [0u32; 16];
					let mut t121 = t119;
					while t121 != 0 {
						let j = t121.trailing_zeros() as usize;
						t121 &= t121 - 1;
						let t122 = ic74a0ba20f882411(l, lid0, splat(u32::MAX), (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(80)), x11);
						let t123: u64 = t122 as usize as u64;
						t120[j] = t123 as u32;
						t120[8 + j] = (t123 >> 32) as u32;
					}
					t118 = regs4(t120);
				} else {
					t118 = ia40b53429d39a233(l, lid0, t114, x1b, x1i, x11);
				}
				x13 = t118;
				let t124 = addrs_w(x13, t114);
				let t125 = x13 + splat64(4u64);
				let t126: [usize; 8] = core::array::from_fn(|j| t124[j].wrapping_add(4u64 as u64 as usize));
				let t127 = ldj_u32(|j| (t126[j] as *const u8) as *const u8);
				let t128 = splat(2u32);
				let t129 = ceq_r(t127, t128);
				let t130 = t114 & t129;
				let mut t131: R<2> = t129;
				if any(&t130) {
					let t132 = x13 + splat64(0u64);
					let t133: [usize; 8] = core::array::from_fn(|j| t124[j].wrapping_add(0u64 as u64 as usize));
					let t134 = ldj_u32(|j| (t133[j] as *const u8) as *const u8);
					let t135 = cgt_r(t134, x2);
					t131 = bsl_r(t130, t135, t131);
				}
				let t136 = t114 & t131;
				let mut t137: R<2> = t131;
				if any(&t136) {
					let t138: R<2>;
					let t139 = bits(&t136);
					if t139.count_ones() <= 2 {
						let t140 = words4(x13);
						let t141 = words2(x2);
						let mut t142 = [0u32; 8];
						let mut t143 = t139;
						while t143 != 0 {
							let j = t143.trailing_zeros() as usize;
							t143 &= t143 - 1;
							let t144 = i5420a553dc7525b2(l, lid0, splat(u32::MAX), ((t140[8 + j] as u64) << 32 | t140[j] as u64) as usize as *const u8, t141[j]);
							t142[j] = t144;
						}
						t138 = regs2(t142);
					} else {
						t138 = ifb0d6a70d95b3f3a(l, lid0, t136, x13, x2);
					}
					let t145 = ix_on(t136, t0);
					let t146 = ld_u32(x0b.wrapping_add(184u64 as usize) as *const u8, t145, 200);
					let t147 = ceq_r(t138, t146);
					t137 = bsl_r(t136, t147, t137);
				}
				x14 = t137;
				x15 = 0u32;
				let mut t148 = t114;
				loop {
					let t149 = splat(x15);
					let t150 = clt_r(t149, x2);
					let t151 = t150 & x14;
					t148 = t148 & t151;
					if !any(&t148) { break; }
					let t152: R<2>;
					let t153 = bits(&t148);
					if t153.count_ones() <= 2 {
						let t154 = words4(x13);
						let mut t155 = [0u32; 8];
						let mut t156 = t153;
						while t156 != 0 {
							let j = t156.trailing_zeros() as usize;
							t156 &= t156 - 1;
							let t157 = i5420a553dc7525b2(l, lid0, splat(u32::MAX), ((t154[8 + j] as u64) << 32 | t154[j] as u64) as usize as *const u8, x15);
							t155[j] = t157;
						}
						t152 = regs2(t155);
					} else {
						let t158 = splat(x15);
						t152 = ifb0d6a70d95b3f3a(l, lid0, t148, x13, t158);
					}
					let t159: R<2>;
					let t160 = bits(&t148);
					if t160.count_ones() <= 2 {
						let mut t161 = [0u32; 8];
						let mut t162 = t160;
						while t162 != 0 {
							let j = t162.trailing_zeros() as usize;
							t162 &= t162 - 1;
							let t163 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), x15);
							t161[j] = t163;
						}
						t159 = regs2(t161);
					} else {
						let t164: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
						let t165: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
						let t166 = cat_w(lo(t164), lo(t165));
						let t167 = splat64(x0b as usize as u64) + t166;
						let t168 = cat_w(lo(t167), hi(t167));
						let t169 = splat(x15);
						t159 = icf0024cbfeca44f8(l, lid0, t148, t168, t169);
					}
					let t170 = ceq_r(t152, t159);
					x14 = bsl_r(t148, t170, x14);
					let t171 = t148 & live;
					let t172 = x15;
					x15 = x15.wrapping_add(1u32);
				}
				let t173 = !x14;
				let t174 = t114 & t173;
				if any(&t174) {
					t117 = t117 | t174;
				}
				let t175: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t114[r], live[r]), t117[r])));
				if any(&t175) {
					let t176 = splat(4u32);
					let t177 = words2(t0);
					stj_u32(t175, t176, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t177[j] as usize * 200));
					let t178 = cne_r(x2, t8);
					let t179 = t175 & t178;
					{
						let t180: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
						let t181: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
						let t182 = cat_w(lo(t180), lo(t181));
						let t183 = splat64(x0b as usize as u64) + t182;
						let t184 = cat_w(lo(t183), hi(t183));
						i2c1eae1c0b8c0baf(l, lid0, t179, t184, x13);
					}
					let t185 = t175 & !t178;
					if any(&t185) {
						let t186 = iota(x1i);
						let t187 = ix_on(t185, t186);
						x16 = ld_u64(x1b as *const u8, t187, 80);
						let t188 = addrs_w(x16, t185);
						let t189 = x13 - x16;
						let t190: u64 = 1i64 as u64;
						let t191 = splat(t190 as u32);
						let t192 = splat((t190 >> 32) as u32);
						let (mut t193xl, mut t193xh, mut t193yl, mut t193yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
						vst1q_u32(t193xl.as_mut_ptr().add(0), t189[0]); vst1q_u32(t193xh.as_mut_ptr().add(0), t189[2]); vst1q_u32(t193yl.as_mut_ptr().add(0), t191[0]); vst1q_u32(t193yh.as_mut_ptr().add(0), t192[0]);
						vst1q_u32(t193xl.as_mut_ptr().add(4), t189[1]); vst1q_u32(t193xh.as_mut_ptr().add(4), t189[3]); vst1q_u32(t193yl.as_mut_ptr().add(4), t191[1]); vst1q_u32(t193yh.as_mut_ptr().add(4), t192[1]);
						for j in 0..8 { let q = (((t193xh[j] as u64) << 32 | t193xl[j] as u64) as i64).checked_div(((t193yh[j] as u64) << 32 | t193yl[j] as u64) as i64).unwrap_or(0) as u64; t193xl[j] = q as u32; t193xh[j] = (q >> 32) as u32; }
						let t194: R<2> = R([vld1q_u32(t193xl.as_ptr().add(0)), vld1q_u32(t193xl.as_ptr().add(4))]);
						let t195: R<2> = R([vld1q_u32(t193xh.as_ptr().add(0)), vld1q_u32(t193xh.as_ptr().add(4))]);
						let t196 = cat_w(t194, t195);
						x17 = lo(t196);
						let t197 = splat(40u32);
						let t198 = x17 + t197;
						let t199: R<2>;
						let t200 = bits(&t185);
						if t200.count_ones() <= 2 {
							let t201 = words4(x16);
							let t202 = words2(t198);
							let mut t203 = [0u32; 8];
							let mut t204 = t200;
							while t204 != 0 {
								let j = t204.trailing_zeros() as usize;
								t204 &= t204 - 1;
								let t205 = ie0ed307f4b175115(l, lid0, splat(u32::MAX), ((t201[8 + j] as u64) << 32 | t201[j] as u64) as usize as *const u8, t202[j], 4u32);
								t203[j] = t205;
							}
							t199 = regs2(t203);
						} else {
							t199 = i1c43e472eaa43ec5(l, lid0, t185, x16, t198, 4u32);
						}
						let t206 = words2(t0);
						stj_u32(t185, t199, |j| (x0b.wrapping_add(172u64 as usize) as *mut u8).add(t206[j] as usize * 200));
						let t207 = words2(t0);
						stj_u32(t185, t8, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t207[j] as usize * 200));
						let t208 = x17 + t197;
						let t209: R<2>;
						let t210 = bits(&t185);
						if t210.count_ones() <= 2 {
							let t211 = words4(x16);
							let t212 = words2(t208);
							let mut t213 = [0u32; 8];
							let mut t214 = t210;
							while t214 != 0 {
								let j = t214.trailing_zeros() as usize;
								t214 &= t214 - 1;
								let t215 = i73dce52077d13813(l, lid0, splat(u32::MAX), ((t211[8 + j] as u64) << 32 | t211[j] as u64) as usize as *const u8, t212[j]);
								t213[j] = t215;
							}
							t209 = regs2(t213);
						} else {
							t209 = ie9d32d32f2cbad6b(l, lid0, t185, x16, t208);
						}
						let t216 = words2(t0);
						stj_u32(t185, t209, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t216[j] as usize * 200));
					}
					let t217 = ix_on(t175, t0);
					x18 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t217, 200);
					let t218 = ix_on(t175, t0);
					x19 = ld_u32(x0b.wrapping_add(164u64 as usize) as *const u8, t218, 200);
					let mut t219 = t175;
					loop {
						let t220 = clt_r(x18, x19);
						t219 = t219 & t220;
						if !any(&t219) { break; }
						let t221 = x18 + x19;
						x20 = R(core::array::from_fn(|r| vshlq_u32(t221[r], vdupq_n_s32(-1))));
						let t222: R<2>;
						let t223 = bits(&t219);
						if t223.count_ones() <= 2 {
							let t224 = words2(x20);
							let mut t225 = [0u32; 8];
							let mut t226 = t223;
							while t226 != 0 {
								let j = t226.trailing_zeros() as usize;
								t226 &= t226 - 1;
								let t227 = i7edaf2175777dc02(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t224[j]);
								t225[j] = t227;
							}
							t222 = regs2(t225);
						} else {
							let t228: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
							let t229: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
							let t230 = cat_w(lo(t228), lo(t229));
							let t231 = splat64(x0b as usize as u64) + t230;
							let t232 = cat_w(lo(t231), hi(t231));
							t222 = if3e458982472362b(l, lid0, t219, t232, x20);
						}
						let t233 = ix_on(t219, t0);
						let t234 = ld_u32(x0b.wrapping_add(184u64 as usize) as *const u8, t233, 200);
						let t235 = id32b86ce211559fa(l, lid0, t219, x1b, x1i, t222, t234);
						let t236 = ix_on(t219, t0);
						let t237 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t236, 200);
						let t238 = lt64s(t235, t237);
						let t239 = t219 & t238;
						{
							let t240 = splat(1u32);
							let t241 = x20 + t240;
							x18 = bsl_r(t239, t241, x18);
						}
						let t242 = t219 & !t238;
						{
							x19 = bsl_r(t242, x20, x19);
						}
					}
					let t243 = words2(t0);
					stj_u32(t175, x18, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t243[j] as usize * 200));
					let t244 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
					res = bsl_r(t175, t244, res);
					live = live & !t175;
				}
				let t245 = t114 & live;
				let t246 = x11;
				x11 = x11.wrapping_add(1u32);
				t114 = t114 & live;
			}
			if any(&live) {
				let t247 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(live, t247, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `rr_entry`.
pub(super) unsafe fn i9b8a89e6882b2313(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(24u64);
	let t1 = lda_u64(t0, live);
	let t2 = x0 + splat64(8u64);
	let t3 = lda_u64(t2, live);
	let t4 = x0 + splat64(40u64);
	let t5 = i6ee6f88f6e6b6aa5(l, lid0, live, t3, t4, x1);
	let t6 = splat(4u32);
	let t7 = t6 * t5;
	let t8 = splat(336u32);
	let t9 = t8 + t7;
	let t10: R<2> = lo(t9);
	let t11 = t1 + cat_w(t10, Z2);
	res = lda_u32(t11, live);
	return res;
}

/// `wave_filter_write_items_n`.
#[inline]
pub(super) unsafe fn i9bad80cd06f410d0(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = ib088d4c63183690b(l, lid0, live, t0);
	return res;
}

/// `rr_entry`.
pub(super) unsafe fn i9bda76ae1cb2a1d6(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = ia0457a273a0244b2(l, lid0, live, (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(40usize), x1);
	let t1 = splat(4u32);
	let t2 = t1 * t0;
	let t3 = splat(336u32);
	let t4 = t3 + t2;
	let t5 = ix_on(live, t4);
	res = ld_u32((x0.wrapping_add(24usize) as *const *const u8).read_unaligned() as *const u8, t5, 1);
	return res;
}

/// `wv_is_end`.
#[inline]
pub(super) unsafe fn i9bf1d2051ef4eca5(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(6u32);
	let t1 = ceq_r(x0, t0);
	let t2 = splat(8u32);
	let t3 = ceq_r(x0, t2);
	res = t1 | t3;
	return res;
}

/// `col_val`.
#[inline]
pub(super) unsafe fn i9c44fd97a340ad79(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> i64 {
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	res = (((x0.wrapping_add((x1.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned() as u64) | ((x0.wrapping_add((x1.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl(32u64 as u32)) as i64;
	return res;
}

/// `k0_walk`.
pub(super) unsafe fn i9c841b90b1dbbe2f(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 37], x1b: *const u8, x1i: u32, x2: R<2>, x3: &mut R<2>) -> R<2> {
	let mut x4: *const u8 = core::ptr::null();
	let mut x27: u32 = 0;
	let mut x31: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x25, mut x26, mut x28, mut x29, mut x30, mut x32, mut x33] = [Z2; 26];
	let mut x8 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i6f4fc0c45d7dd118(l, lid0, live, &mut (*x0), x2);
	let t1 = live & t0;
	if any(&t1) {
		let t2 = i079fff2bee6a0af7(l, lid0, t1, &mut (*x0), x1b, x1i, x2, &mut (*x3));
		res = bsl_r(t1, t2, res);
		live = live & !t1;
	}
	if any(&live) {
		let t3 = i1b7400bd36db0219(l, lid0, live, &mut (*x0), x2);
		let t4 = splat(21u32);
		let t5 = cne_r(t3, t4);
		let t6 = live & t5;
		if any(&t6) {
			let mut t7 = t6;
			loop {
				(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t7, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
				let t8 = splat(4u32);
				res = bsl_r(t7, t8, res);
				live = live & !t7;
				t7 = t7 & live;
				if any(&t7) {
					let t9 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					t7 = t7 & t9;
				}
				if !any(&t7) { break; }
			}
		}
		if any(&live) {
			let t10 = splat(4294967295u32);
			x5 = t10;
			let t11 = Z2;
			x6 = t11;
			x7 = i4619b8d23e73c712(l, lid0, live, &mut (*x0), x2);
			let mut t12 = live;
			loop {
				let t13 = cne_r(x7, t10);
				t12 = t12 & t13;
				if !any(&t12) { break; }
				let t14 = i32ffcf8f29a506d8(l, lid0, t12, &mut (*x0), x7);
				let t15 = splat(26u32);
				let t16 = ceq_r(t14, t15);
				let t17 = t12 & t16;
				{
					let t18 = ceq_r(x6, t11);
					let mut t19 = Z2;
					let t20 = t17 & t18;
					let t21 = t17 & !t18;
					{
						t19 = bsl_r(t20, x7, t19);
					}
					{
						t19 = bsl_r(t21, x5, t19);
					}
					x5 = bsl_r(t17, t19, x5);
					let t22 = x6;
					x6 = x6 - t17;
				}
				let t23 = t12 & live;
				x7 = i12ee3646c104aaa4(l, lid0, t23, &mut (*x0), x2, x7);
			}
			let t24 = splat(1u32);
			let t25 = cne_r(x6, t24);
			let t26 = live & t25;
			if any(&t26) {
				let mut t27 = t26;
				loop {
					(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t27, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
					let t28 = splat(5u32);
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
				let t30 = i778813583b779684(l, lid0, live, &mut (*x0), x5, 29u32);
				let t31 = cne_r(t30, t10);
				let t32 = live & t31;
				if any(&t32) {
					let mut t33 = t32;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t33, x5, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
						let t34 = splat(6u32);
						res = bsl_r(t33, t34, res);
						live = live & !t33;
						t33 = t33 & live;
						if any(&t33) {
							let t35 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t33 = t33 & t35;
						}
						if !any(&t33) { break; }
					}
				}
				if any(&live) {
					let t36 = i778813583b779684(l, lid0, live, &mut (*x0), x2, 28u32);
					let t37 = cne_r(t36, t10);
					let t38 = live & t37;
					if any(&t38) {
						let mut t39 = t38;
						loop {
							(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t39, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
							let t40 = splat(7u32);
							res = bsl_r(t39, t40, res);
							live = live & !t39;
							t39 = t39 & live;
							if any(&t39) {
								let t41 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								t39 = t39 & t41;
							}
							if !any(&t39) { break; }
						}
					}
					if any(&live) {
						let mut t42 = live;
						loop {
							x9 = ie2a4b90f310d0a25(l, lid0, t42, &mut (*x0), x5, &mut x8, &mut (*x3));
							let t43 = cne_r(x9, t10);
							let t44 = t42 & t43;
							{
								res = bsl_r(t44, x9, res);
								live = live & !t44;
							}
							t42 = t42 & live;
							if any(&t42) {
								let t45 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								t42 = t42 & t45;
							}
							if !any(&t42) { break; }
						}
						if any(&live) {
							let t46 = cat_w(lo(x2), Z2);
							let t47 = splat64(0i64 as u64);
							i72022d2461ad8206(l, lid0, live, x1b, x1i, 0u32, (*x0)[22], t46, x8, t47, t47, t47);
							x10 = i778813583b779684(l, lid0, live, &mut (*x0), x5, 30u32);
							let t48 = cne_r(x10, t10);
							let t49 = live & t48;
							if any(&t49) {
								let mut t50 = t49;
								loop {
									let t51 = splat((-1i32) as u32);
									x11 = i80bf55948087a440(l, lid0, t50, &mut (*x0), x1b, x1i, x2, t51, x10, &mut (*x3));
									let t52 = cne_r(x11, t10);
									let t53 = t50 & t52;
									{
										res = bsl_r(t53, x11, res);
										live = live & !t53;
									}
									t50 = t50 & live;
									if any(&t50) {
										let t54 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
										t50 = t50 & t54;
									}
									if !any(&t50) { break; }
								}
							}
							if any(&live) {
								x12 = i778813583b779684(l, lid0, live, &mut (*x0), x2, 27u32);
								let t55 = ceq_r(x12, t10);
								let t56 = live & t55;
								{
									res = bsl_r(t56, t10, res);
									live = live & !t56;
								}
								if any(&live) {
									let t57 = i1b7400bd36db0219(l, lid0, live, &mut (*x0), x12);
									let t58 = splat(23u32);
									let t59 = cne_r(t57, t58);
									let t60 = live & t59;
									if any(&t60) {
										let mut t61 = t60;
										loop {
											(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t61, x12, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
											let t62 = splat(8u32);
											res = bsl_r(t61, t62, res);
											live = live & !t61;
											t61 = t61 & live;
											if any(&t61) {
												let t63 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
												t61 = t61 & t63;
											}
											if !any(&t61) { break; }
										}
									}
									if any(&live) {
										x13 = splat(0i32 as u32);
										x14 = i4619b8d23e73c712(l, lid0, live, &mut (*x0), x12);
										let mut t64 = live;
										loop {
											let t65 = cne_r(x14, t10);
											t64 = t64 & t65;
											if !any(&t64) { break; }
											let mut t66 = Z2;
											let t67 = icf5ae1853fb32bec(l, lid0, t64, &mut (*x0), x14);
											let t68 = !t67;
											let t69 = t64 & t68;
											if any(&t69) {
												t66 = t66 | t69;
											}
											let t70: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t64[r], live[r]), t66[r])));
											if any(&t70) {
												x15 = i1b7400bd36db0219(l, lid0, t70, &mut (*x0), x14);
												let t71 = splat(25u32);
												let t72 = ceq_r(x15, t71);
												let t73 = t70 & t72;
												if any(&t73) {
													let mut t74 = t73;
													loop {
														let t75 = (*x0)[23];
														x16 = if7a31391529ea6eb(l, lid0, t74, &mut (*x0), x1b, x1i, x2, x13, t75, x14, &mut (*x3));
														let t76 = cne_r(x16, t10);
														let t77 = t74 & t76;
														{
															res = bsl_r(t77, x16, res);
															live = live & !t77;
														}
														t74 = t74 & live;
														if any(&t74) {
															let t78 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
															t74 = t74 & t78;
														}
														if !any(&t74) { break; }
													}
												}
												let t79 = t70 & !t72;
												if any(&t79) {
													let t80 = splat(26u32);
													let t81 = ceq_r(x15, t80);
													let t82 = t79 & t81;
													if any(&t82) {
														x17 = i778813583b779684(l, lid0, t82, &mut (*x0), x14, 33u32);
														let t83 = ceq_r(x17, t10);
														let t84 = t82 & t83;
														if any(&t84) {
															let mut t85 = t84;
															loop {
																(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t85, x14, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
																let t86 = splat(9u32);
																res = bsl_r(t85, t86, res);
																live = live & !t85;
																t85 = t85 & live;
																if any(&t85) {
																	let t87 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t85 = t85 & t87;
																}
																if !any(&t85) { break; }
															}
														}
														let t88: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t82[r], live[r]), t66[r])));
														if any(&t88) {
															let t89 = i1b7400bd36db0219(l, lid0, t88, &mut (*x0), x17);
															let t90 = cne_r(t89, t71);
															let t91 = t88 & t90;
															if any(&t91) {
																let mut t92 = t91;
																loop {
																	(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t92, x17, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
																	let t93 = splat(10u32);
																	res = bsl_r(t92, t93, res);
																	live = live & !t92;
																	t92 = t92 & live;
																	if any(&t92) {
																		let t94 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																		t92 = t92 & t94;
																	}
																	if !any(&t92) { break; }
																}
															}
															let t95: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t88[r], live[r]), t66[r])));
															if any(&t95) {
																let mut t96 = t95;
																loop {
																	let t97 = (*x0)[24];
																	x18 = if7a31391529ea6eb(l, lid0, t96, &mut (*x0), x1b, x1i, x2, x13, t97, x17, &mut (*x3));
																	let t98 = cne_r(x18, t10);
																	let t99 = t96 & t98;
																	{
																		res = bsl_r(t99, x18, res);
																		live = live & !t99;
																	}
																	t96 = t96 & live;
																	if any(&t96) {
																		let t100 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																		t96 = t96 & t100;
																	}
																	if !any(&t96) { break; }
																}
															}
														}
													}
													let t101 = t79 & !t81;
													if any(&t101) {
														let t102 = splat(27u32);
														let t103 = ceq_r(x15, t102);
														let t104 = t101 & t103;
														if any(&t104) {
															x19 = i778813583b779684(l, lid0, t104, &mut (*x0), x14, 35u32);
															let t105 = ceq_r(x19, t10);
															let t106 = t104 & t105;
															if any(&t106) {
																let mut t107 = t106;
																loop {
																	(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t107, x14, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
																	let t108 = splat(11u32);
																	res = bsl_r(t107, t108, res);
																	live = live & !t107;
																	t107 = t107 & live;
																	if any(&t107) {
																		let t109 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																		t107 = t107 & t109;
																	}
																	if !any(&t107) { break; }
																}
															}
															let t110: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t104[r], live[r]), t66[r])));
															if any(&t110) {
																x20 = i778813583b779684(l, lid0, t110, &mut (*x0), x14, 36u32);
																let t111 = ceq_r(x20, t10);
																let mut t112 = Z2;
																let t113 = t110 & t111;
																let t114 = t110 & !t111;
																{
																	t112 = bsl_r(t113, t11, t112);
																}
																if any(&t114) {
																	let t115 = i1b7400bd36db0219(l, lid0, t114, &mut (*x0), x20);
																	t112 = bsl_r(t114, t115, t112);
																}
																x21 = t112;
																let t116 = splat(31u32);
																let t117 = ceq_r(x21, t116);
																let t118 = splat(32u32);
																let t119 = ceq_r(x21, t118);
																let t120 = t117 | t119;
																let t121 = t110 & t120;
																let mut t122: R<2> = t120;
																if any(&t121) {
																	let t123 = i905c4c9da9f74b94(l, lid0, t121, &mut (*x0), x19);
																	let t124 = eq64(t123, (*x0)[27]);
																	t122 = bsl_r(t121, t124, t122);
																}
																let t125 = t110 & t122;
																if any(&t125) {
																	x22 = i778813583b779684(l, lid0, t125, &mut (*x0), x14, 34u32);
																	let t126 = ceq_r(x22, t10);
																	let t127 = t125 & t126;
																	if any(&t127) {
																		let mut t128 = t127;
																		loop {
																			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t128, x14, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
																			let t129 = splat(12u32);
																			res = bsl_r(t128, t129, res);
																			live = live & !t128;
																			t128 = t128 & live;
																			if any(&t128) {
																				let t130 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																				t128 = t128 & t130;
																			}
																			if !any(&t128) { break; }
																		}
																	}
																	let t131: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t125[r], live[r]), t66[r])));
																	if any(&t131) {
																		let t132 = ceq_r(x21, t116);
																		let t133 = t131 & t132;
																		if any(&t133) {
																			x23 = i778813583b779684(l, lid0, t133, &mut (*x0), x20, 39u32);
																			let t134 = ceq_r(x23, t10);
																			let t135 = t133 & t134;
																			if any(&t135) {
																				let mut t136 = t135;
																				loop {
																					(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t136, x20, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
																					let t137 = splat(16u32);
																					res = bsl_r(t136, t137, res);
																					live = live & !t136;
																					t136 = t136 & live;
																					if any(&t136) {
																						let t138 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																						t136 = t136 & t138;
																					}
																					if !any(&t136) { break; }
																				}
																			}
																			let t139: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t133[r], live[r]), t66[r])));
																			if any(&t139) {
																				let t140 = sx64(x13);
																				let t141 = i905c4c9da9f74b94(l, lid0, t139, &mut (*x0), x23);
																				let t142 = cat_w(lo(x2), Z2);
																				let t143 = splat64(((-1i32) as i64) as u64);
																				i72022d2461ad8206(l, lid0, t139, x1b, x1i, 1u32, (*x0)[22], t142, t140, t143, (*x0)[26], t141);
																				x24 = i778813583b779684(l, lid0, t139, &mut (*x0), x20, 30u32);
																				let t144 = cne_r(x24, t10);
																				let t145 = t139 & t144;
																				if any(&t145) {
																					let mut t146 = t145;
																					loop {
																						x25 = i80bf55948087a440(l, lid0, t146, &mut (*x0), x1b, x1i, x2, x13, x24, &mut (*x3));
																						let t147 = cne_r(x25, t10);
																						let t148 = t146 & t147;
																						{
																							res = bsl_r(t148, x25, res);
																							live = live & !t148;
																						}
																						t146 = t146 & live;
																						if any(&t146) {
																							let t149 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																							t146 = t146 & t149;
																						}
																						if !any(&t146) { break; }
																					}
																				}
																			}
																		}
																		let t150 = t131 & !t132;
																		if any(&t150) {
																			x26 = i778813583b779684(l, lid0, t150, &mut (*x0), x20, 35u32);
																			let t151 = ceq_r(x26, t10);
																			let t152 = t150 & t151;
																			if any(&t152) {
																				let mut t153 = t152;
																				loop {
																					(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t153, x20, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
																					let t154 = splat(17u32);
																					res = bsl_r(t153, t154, res);
																					live = live & !t153;
																					t153 = t153 & live;
																					if any(&t153) {
																						let t155 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																						t153 = t153 & t155;
																					}
																					if !any(&t153) { break; }
																				}
																			}
																			let t156: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t150[r], live[r]), t66[r])));
																			if any(&t156) {
																				let t157 = sx64(x13);
																				let t158 = i905c4c9da9f74b94(l, lid0, t156, &mut (*x0), x26);
																				let t159 = cat_w(lo(x2), Z2);
																				let t160 = splat64(((-1i32) as i64) as u64);
																				i72022d2461ad8206(l, lid0, t156, x1b, x1i, 1u32, (*x0)[22], t159, t157, t160, (*x0)[26], t158);
																				x27 = 0u32;
																				let mut t161 = t156;
																				loop {
																					let t162 = splat(if x27 < 2u32 { u32::MAX } else { 0 });
																					t161 = t161 & t162;
																					if !any(&t161) { break; }
																					let t163: u32;
																					if ((x27) == (0u32)) {
																						t163 = 34u32;
																					} else {
																						t163 = 36u32;
																					}
																					x28 = i778813583b779684(l, lid0, t161, &mut (*x0), x20, t163);
																					let t164 = ceq_r(x28, t10);
																					let t165 = t161 & t164;
																					if any(&t165) {
																						let mut t166 = t165;
																						loop {
																							(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t166, x20, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
																							let t167 = splat(18u32);
																							res = bsl_r(t166, t167, res);
																							live = live & !t166;
																							t166 = t166 & live;
																							if any(&t166) {
																								let t168 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																								t166 = t166 & t168;
																							}
																							if !any(&t166) { break; }
																						}
																					}
																					let t169 = t161 & live;
																					if any(&t169) {
																						let t170 = sx64(x13);
																						let t171 = cat_w(lo(x2), Z2);
																						let t172 = splat64(((-1i32) as i64) as u64);
																						let t173 = splat64((x27 as i64) as u64);
																						let t174 = cat_w(lo(x28), Z2);
																						i72022d2461ad8206(l, lid0, t169, x1b, x1i, 2u32, (*x0)[22], t171, t170, t172, t173, t174);
																						let mut t175 = t169;
																						loop {
																							x29 = ib233589004694a9e(l, lid0, t175, &mut (*x0), x1b, x1i, x28, &mut (*x3));
																							let t176 = cne_r(x29, t10);
																							let t177 = t175 & t176;
																							{
																								res = bsl_r(t177, x29, res);
																								live = live & !t177;
																							}
																							t175 = t175 & live;
																							if any(&t175) {
																								let t178 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																								t175 = t175 & t178;
																							}
																							if !any(&t175) { break; }
																						}
																					}
																					let t179 = t161 & live;
																					let t180 = x27;
																					x27 = x27.wrapping_add(1u32);
																					t161 = t161 & live;
																				}
																			}
																		}
																		let t181: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t131[r], live[r]), t66[r])));
																		if any(&t181) {
																			let t182 = sx64(x13);
																			let t183 = cat_w(lo(x2), Z2);
																			let t184 = splat64(((-1i32) as i64) as u64);
																			let t185 = splat64(((-1i32) as i64) as u64);
																			let t186 = cat_w(lo(x22), Z2);
																			i72022d2461ad8206(l, lid0, t181, x1b, x1i, 2u32, (*x0)[22], t183, t182, t184, t185, t186);
																			let mut t187 = t181;
																			loop {
																				x30 = ib233589004694a9e(l, lid0, t187, &mut (*x0), x1b, x1i, x22, &mut (*x3));
																				let t188 = cne_r(x30, t10);
																				let t189 = t187 & t188;
																				{
																					res = bsl_r(t189, x30, res);
																					live = live & !t189;
																				}
																				t187 = t187 & live;
																				if any(&t187) {
																					let t190 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																					t187 = t187 & t190;
																				}
																				if !any(&t187) { break; }
																			}
																			let t191: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t181[r], live[r]), t66[r])));
																			if any(&t191) {
																				let t192 = x13;
																				x13 = x13 - t191;
																				t66 = t66 | t191;
																			}
																		}
																	}
																}
																let t193: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t110[r], live[r]), t66[r])));
																if any(&t193) {
																	let t194 = sx64(x13);
																	let t195 = i905c4c9da9f74b94(l, lid0, t193, &mut (*x0), x19);
																	let t196 = cat_w(lo(x2), Z2);
																	let t197 = splat64(((-1i32) as i64) as u64);
																	i72022d2461ad8206(l, lid0, t193, x1b, x1i, 1u32, (*x0)[22], t196, t194, t197, (*x0)[25], t195);
																	x31 = 0u32;
																	let mut t198 = t193;
																	loop {
																		let t199 = splat(if x31 < 2u32 { u32::MAX } else { 0 });
																		t198 = t198 & t199;
																		if !any(&t198) { break; }
																		let t200: u32;
																		if ((x31) == (0u32)) {
																			t200 = 34u32;
																		} else {
																			t200 = 36u32;
																		}
																		x32 = i778813583b779684(l, lid0, t198, &mut (*x0), x14, t200);
																		let t201 = ceq_r(x32, t10);
																		let t202 = t198 & t201;
																		if any(&t202) {
																			let mut t203 = t202;
																			loop {
																				(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t203, x14, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
																				let t204 = splat(12u32);
																				res = bsl_r(t203, t204, res);
																				live = live & !t203;
																				t203 = t203 & live;
																				if any(&t203) {
																					let t205 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																					t203 = t203 & t205;
																				}
																				if !any(&t203) { break; }
																			}
																		}
																		let t206 = t198 & live;
																		if any(&t206) {
																			let t207 = sx64(x13);
																			let t208 = cat_w(lo(x2), Z2);
																			let t209 = splat64(((-1i32) as i64) as u64);
																			let t210 = splat64((x31 as i64) as u64);
																			let t211 = cat_w(lo(x32), Z2);
																			i72022d2461ad8206(l, lid0, t206, x1b, x1i, 2u32, (*x0)[22], t208, t207, t209, t210, t211);
																			let mut t212 = t206;
																			loop {
																				x33 = ib233589004694a9e(l, lid0, t212, &mut (*x0), x1b, x1i, x32, &mut (*x3));
																				let t213 = cne_r(x33, t10);
																				let t214 = t212 & t213;
																				{
																					res = bsl_r(t214, x33, res);
																					live = live & !t214;
																				}
																				t212 = t212 & live;
																				if any(&t212) {
																					let t215 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																					t212 = t212 & t215;
																				}
																				if !any(&t212) { break; }
																			}
																		}
																		let t216 = t198 & live;
																		let t217 = x31;
																		x31 = x31.wrapping_add(1u32);
																		t198 = t198 & live;
																	}
																}
															}
														}
														let t218 = t101 & !t103;
														if any(&t218) {
															let mut t219 = t218;
															loop {
																(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t219, x14, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
																let t220 = splat(13u32);
																res = bsl_r(t219, t220, res);
																live = live & !t219;
																t219 = t219 & live;
																if any(&t219) {
																	let t221 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t219 = t219 & t221;
																}
																if !any(&t219) { break; }
															}
														}
													}
												}
												let t222: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t70[r], live[r]), t66[r])));
												if any(&t222) {
													let t223 = x13;
													x13 = x13 - t222;
												}
											}
											let t224 = t64 & live;
											let t225 = i12ee3646c104aaa4(l, lid0, t224, &mut (*x0), x12, x14);
											x14 = bsl_r(t224, t225, x14);
											t64 = t64 & live;
										}
										if any(&live) {
											res = bsl_r(live, t10, res);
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
	}
	res
}

/// `sk_reg`.
#[inline]
pub(super) unsafe fn i9c95cad1ff42e2de(l: &Launch, lid0: u32, k: R<2>, x0: u64) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = x0.wrapping_shr(56u64 as u32) as u32;
	return res;
}

/// `enc_cost`.
pub(super) unsafe fn i9c96b105f4263a37(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: bool) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	let t0 = i7e41c95dae8e91a7(l, lid0, live, x0);
	let t1: u64;
	if x2 {
		let t2 = i7e41c95dae8e91a7(l, lid0, live, x1);
		t1 = t2.wrapping_add(128u64);
	} else {
		t1 = 0u64;
	}
	res = t0.wrapping_add(128u64).wrapping_add(t1);
	return res;
}

/// `rr_text`.
pub(super) unsafe fn i9cbb27088d567736(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> [[u8; 24]; 8] {
	let mut x2_16: bool = false;
	let mut x2_17: u8 = 0;
	let mut x2_18: u16 = 0;
	let mut x2_20: u32 = 0;
	let [mut x2_8, mut x2_12] = [Z2; 2];
	let mut x2_0 = Z4;
	let mut live = k;
	let mut res: [[u8; 24]; 8] = [[0u8; 24]; 8];
	if !any(&live) { return res; }
	x2_0 = splat64((0usize as *const u8) as usize as u64);
	let t0 = addrs_w(x2_0, live);
	let t1 = Z2;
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
	let t5: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(8u64 as u64 as usize));
	let t6 = ldj_u64(|j| (t5[j] as *const u8) as *const u8);
	let t7 = x0 + splat64(40u64);
	let t8: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(40u64 as u64 as usize));
	x2_8 = id421588afdbe737e(l, lid0, live, t6, t7, x1);
	let t9 = x0 + splat64(8u64);
	let t10: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(8u64 as u64 as usize));
	let t11 = ldj_u64(|j| (t10[j] as *const u8) as *const u8);
	let t12 = x0 + splat64(40u64);
	let t13: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(40u64 as u64 as usize));
	x2_12 = ief8c10e3a5df0f8b(l, lid0, live, t11, t12, x1);
	x2_16 = 0i32 != 0;
	let mut t14 = [[0u8; 24]; 8];
	let t15 = words4(x2_0);
	let t16 = words2(x2_8);
	let t17 = words2(x2_12);
	for j in 0..8 { (t14[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t15[8 + j] as u64) << 32 | t15[j] as u64) as usize as *const u8); (t14[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t16[j]); (t14[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t17[j]); (t14[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x2_16); (t14[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x2_17); (t14[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x2_18); (t14[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); }
	for j in 0..8 { { res[j] = (((t14.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `semi_change_semi_items_inner`.
pub(super) unsafe fn i9cc8abbf0744de73(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ifbc28ab93f782049(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ifbc28ab93f782049(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `intern_scan_inner`.
pub(super) unsafe fn i9d1628d69866fb1a(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let mut x18: *const u8 = core::ptr::null();
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x27: u32 = 0;
	let mut x28: *const u8 = core::ptr::null();
	let mut x29: *const u8 = core::ptr::null();
	let mut x30: u32 = 0;
	let mut x31: u64 = 0;
	let mut x38: u32 = 0;
	let mut x52: u32 = 0;
	let mut x53: u32 = 0;
	let mut x54: u32 = 0;
	let [mut x22, mut x23, mut x32, mut x35, mut x36, mut x37, mut x39, mut x40, mut x43, mut x44, mut x45, mut x46, mut x47, mut x48, mut x49, mut x50, mut x51, mut x55, mut x56, mut x33_0, mut x41_0, mut x42_0, mut x33_4, mut x33_8, mut x33_12, mut x33_16, mut x33_20, mut x33_24, mut x33_25, mut x33_26, mut x33_28] = [Z2; 31];
	let mut x34 = Z4;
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
	let t15 = i7f4ccdb4c2987d5b(l, lid0, splat(u32::MAX), arg0, arg1, arg2);
	let t16 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = ifcad5b58eb78c146(l, lid0, splat(u32::MAX), t16);
	x17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x19 = i5f254c85d9d175fc(l, lid0, splat(u32::MAX), (t15.as_ptr().wrapping_add(24usize) as *const *const u8).read_unaligned());
	x20 = i3564456b4c7d24f6(l, lid0, splat(u32::MAX), t15.as_ptr());
	let t18 = ib316ba7b47acd3cf(l, lid0, splat(u32::MAX), (t15.as_ptr().wrapping_add(24usize) as *const *const u8).read_unaligned(), x19.wrapping_sub(1u32));
	let t19 = i701a0479915b7a21(l, lid0, splat(u32::MAX), t18.as_ptr());
	let t20 = ib8a82b4c0c141550(l, lid0, splat(u32::MAX), t17.as_ptr(), t18.as_ptr(), t19);
	let t21 = splat(4294967295u32);
	let t22 = ceq_r(t20, t21);
	let mut t23 = Z2;
	let t24 = !t22;
	{
		let t25 = splat(x19);
		t23 = bsl_r(t22, t25, t23);
	}
	{
		let t26 = Z2;
		t23 = bsl_r(t24, t26, t23);
	}
	x22 = t23;
	let t27 = splat(2u32);
	let t28 = x22 + t27;
	let t29 = splat(2u32.wrapping_mul(x20));
	x23 = t28 + t29;
	x24 = i0770a6795668aa05(l, lid0, splat(u32::MAX), t17.as_ptr(), 0u32);
	x25 = i0770a6795668aa05(l, lid0, splat(u32::MAX), t17.as_ptr(), 16u32);
	x26 = i0770a6795668aa05(l, lid0, splat(u32::MAX), t17.as_ptr(), 24u32);
	let t30 = i0770a6795668aa05(l, lid0, splat(u32::MAX), t17.as_ptr(), 48u32);
	x27 = t30.wrapping_add(1u32).checked_div(4u32).unwrap_or(0).wrapping_mul(3u32);
	x28 = arg8_x7.wrapping_add((2u32.wrapping_mul(x10) as u64).wrapping_mul(4u64) as usize);
	x29 = arg8_x7.wrapping_add((3u32.wrapping_mul(x10) as u64).wrapping_mul(4u64) as usize);
	x30 = 0u32;
	let mut t31 = live;
	loop {
		let t32 = splat(x30);
		let t33 = clt_r(t32, x23);
		t31 = t31 & t33;
		if !any(&t31) { break; }
		x31 = i81449de98578a493(l, lid0, t31, t15.as_ptr(), x17, x22, x23, x30, x29, x9, x10, arg8);
		x30 = x31.wrapping_shr(32u64 as u32) as u32;
		let t34 = iota(x9);
		let t35 = splat(x31 as u32);
		let t36 = clt_r(t34, t35);
		let mut t37 = Z2;
		let t38 = t31 & t36;
		let t39 = t31 & !t36;
		if any(&t38) {
			let mut t40: R<2>;
			if all(&t38) {
				let t41 = (x29 as *const u32).add(x9 as usize);
				t40 = R([vld1q_u32(t41.add(0)), vld1q_u32(t41.add(4))]);
			} else {
				let t42 = ix_on(t38, t34);
				let t43 = x29 as *const u32;
				let mut t44 = Z2;
				let t45 = words2(t42);
				t44 = ldj_u32(|j| t43.add(t45[j] as usize) as *const u8);
				t40 = t44;
			}
			t37 = bsl_r(t38, t40, t37);
		}
		{
			t37 = bsl_r(t39, t21, t37);
		}
		x32 = t37;
		x33_24 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		x33_25 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		x33_28 = t21;
		let t46 = cne_r(x32, t21);
		let t47 = t31 & t46;
		if any(&t47) {
			let t48 = i02fdd1c449ab3616(l, lid0, t47, t15.as_ptr(), x17, x18, x22, x32);
			let t49 = iota(0u32);
			let t50 = ix_on(t47, t49);
			let t51 = ld_u32((t48.as_ptr() as *const u8) as *const u8, t50, 32);
			x33_0 = bsl_r(t47, t51, x33_0);
			let t52 = ix_on(t47, t49);
			let t53 = ld_u32((t48.as_ptr() as *const u8).wrapping_add(4) as *const u8, t52, 32);
			x33_4 = bsl_r(t47, t53, x33_4);
			let t54 = ix_on(t47, t49);
			let t55 = ld_u32((t48.as_ptr() as *const u8).wrapping_add(8) as *const u8, t54, 32);
			x33_8 = bsl_r(t47, t55, x33_8);
			let t56 = ix_on(t47, t49);
			let t57 = ld_u32((t48.as_ptr() as *const u8).wrapping_add(12) as *const u8, t56, 32);
			x33_12 = bsl_r(t47, t57, x33_12);
			let t58 = ix_on(t47, t49);
			let t59 = ld_u32((t48.as_ptr() as *const u8).wrapping_add(16) as *const u8, t58, 32);
			x33_16 = bsl_r(t47, t59, x33_16);
			let t60 = ix_on(t47, t49);
			let t61 = ld_u32((t48.as_ptr() as *const u8).wrapping_add(20) as *const u8, t60, 32);
			x33_20 = bsl_r(t47, t61, x33_20);
			let t62 = ix_on(t47, t49);
			let t63 = ld_u8((t48.as_ptr() as *const u8).wrapping_add(24) as *const u8, t62, 32);
			let t64 = tst_r(t63, t63);
			x33_24 = bsl_r(t47, t64, x33_24);
			let t65 = ix_on(t47, t49);
			let t66 = ld_u8((t48.as_ptr() as *const u8).wrapping_add(25) as *const u8, t65, 32);
			let t67 = tst_r(t66, t66);
			x33_25 = bsl_r(t47, t67, x33_25);
			let t68 = ix_on(t47, t49);
			let t69 = ld_u16((t48.as_ptr() as *const u8).wrapping_add(26) as *const u8, t68, 32);
			x33_26 = bsl_r(t47, t69, x33_26);
			let t70 = ix_on(t47, t49);
			let t71 = ld_u32((t48.as_ptr() as *const u8).wrapping_add(28) as *const u8, t70, 32);
			x33_28 = bsl_r(t47, t71, x33_28);
		}
		let mut t72 = Z4;
		let t73 = t31 & x33_24;
		let t74 = t31 & !x33_24;
		if any(&t73) {
			let mut t75 = [[0u8; 32]; 8];
			let t76 = words2(x33_0);
			let t77 = words2(x33_4);
			let t78 = words2(x33_8);
			let t79 = words2(x33_12);
			let t80 = words2(x33_16);
			let t81 = words2(x33_20);
			let t82 = words2(x33_24);
			let t83 = words2(x33_25);
			let t84 = words2(x33_26);
			let t85 = words2(x33_28);
			for j in 0..8 { (t75[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t76[j]); (t75[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t77[j]); (t75[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t78[j]); (t75[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t79[j]); (t75[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t80[j]); (t75[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t81[j]); (t75[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t82[j] != 0); (t75[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t83[j] != 0); (t75[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t84[j] as u16); (t75[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t85[j]); }
			let t86: R<4>;
			let t87 = bits(&t73);
			if t87.count_ones() <= 2 {
				let mut t88 = [0u32; 16];
				let mut t89 = t87;
				while t89 != 0 {
					let j = t89.trailing_zeros() as usize;
					t89 &= t89 - 1;
					let t90: *const u8 = ((t75.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
					let t91 = i701a0479915b7a21(l, lid0, splat(u32::MAX), t90);
					t88[j] = vgetq_lane_u32::<0>(t91[0]);
					t88[8 + j] = vgetq_lane_u32::<0>(t91[2]);
				}
				t86 = regs4(t88);
			} else {
				t86 = i6bedb4e248c1b2f3(l, lid0, t73, t75.as_ptr() as *const u8, 0u32);
			}
			t72 = bsl_w(t73, t86, t72);
		}
		{
			let t92 = splat64(0u64);
			t72 = bsl_w(t74, t92, t72);
		}
		x34 = t72;
		let mut t93 = Z2;
		let t94 = t31 & x33_24;
		let t95 = t31 & !x33_24;
		if any(&t94) {
			let mut t96 = [[0u8; 32]; 8];
			let t97 = words2(x33_0);
			let t98 = words2(x33_4);
			let t99 = words2(x33_8);
			let t100 = words2(x33_12);
			let t101 = words2(x33_16);
			let t102 = words2(x33_20);
			let t103 = words2(x33_24);
			let t104 = words2(x33_25);
			let t105 = words2(x33_26);
			let t106 = words2(x33_28);
			for j in 0..8 { (t96[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t97[j]); (t96[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t98[j]); (t96[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t99[j]); (t96[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t100[j]); (t96[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t101[j]); (t96[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t102[j]); (t96[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t103[j] != 0); (t96[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t104[j] != 0); (t96[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t105[j] as u16); (t96[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t106[j]); }
			let t107: R<2>;
			let t108 = bits(&t94);
			if t108.count_ones() <= 2 {
				let t109 = words4(x34);
				let mut t110 = [0u32; 8];
				let mut t111 = t108;
				while t111 != 0 {
					let j = t111.trailing_zeros() as usize;
					t111 &= t111 - 1;
					let t112: *const u8 = ((t96.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
					let t113 = if958850ad45ce17b(l, lid0, splat(u32::MAX), t17.as_ptr(), t112, (t109[8 + j] as u64) << 32 | t109[j] as u64);
					t110[j] = vgetq_lane_u32::<0>(t113[0]);
				}
				t107 = regs2(t110);
			} else {
				t107 = i108d2d5a0251ff1a(l, lid0, t94, t17.as_ptr(), t96.as_ptr() as *const u8, 0u32, x34);
			}
			t93 = bsl_r(t94, t107, t93);
		}
		{
			t93 = bsl_r(t95, t21, t93);
		}
		x35 = t93;
		let t114 = t31 & x33_24;
		let mut t115: R<2> = x33_24;
		if any(&t114) {
			t115 = bsl_r(t114, x33_25, t115);
		}
		let t116 = ceq_r(x35, t21);
		x36 = t115 & t116;
		let mut t117 = Z2;
		let t118 = t31 & x36;
		let t119 = t31 & !x36;
		{
			t117 = bsl_r(t118, x32, t117);
		}
		{
			t117 = bsl_r(t119, t21, t117);
		}
		if ((x9.wrapping_mul(2u32)) as u64) + 7 * ((2u32) as u64) <= u32::MAX as u64 {
			let t120 = (arg8_x7 as *mut u32).add(x9.wrapping_mul(2u32) as usize);
			let t121 = 2u32 as usize;
			stj_u32(t31, t117, |j| t120.add(j * t121) as *mut u8);
		} else {
			let t122: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(2u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(2u32))));
			let t123 = words2(t122);
			stj_u32(t31, t117, |j| (arg8_x7 as *mut u32).add(t123[j] as usize) as *mut u8);
		}
		let t124: R<2> = lo(x34);
		if ((x9.wrapping_mul(2u32).wrapping_add(1u32)) as u64) + 7 * ((2u32) as u64) <= u32::MAX as u64 {
			let t125 = (arg8_x7 as *mut u32).add(x9.wrapping_mul(2u32).wrapping_add(1u32) as usize);
			let t126 = 2u32 as usize;
			stj_u32(t31, t124, |j| t125.add(j * t126) as *mut u8);
		} else {
			let t127: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(2u32).wrapping_add(1u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(2u32))));
			let t128 = words2(t127);
			stj_u32(t31, t124, |j| (arg8_x7 as *mut u32).add(t128[j] as usize) as *mut u8);
		}
		i07563fa947a53de0(l, lid0, t31);
		x37 = t21;
		x38 = 0u32;
		let mut t129 = t31;
		loop {
			let t130 = splat(x38);
			let t131 = cgt_r(t34, t130);
			let t132 = x36 & t131;
			let t133 = ceq_r(x37, t21);
			let t134 = t132 & t133;
			t129 = t129 & t134;
			if !any(&t129) { break; }
			let mut t135 = splat(if (arg8_x7.wrapping_add((2u32.wrapping_mul(x38) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 4294967295u32 { u32::MAX } else { 0 });
			if ((((arg8_x7.wrapping_add(((((2u32).wrapping_mul(x38)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (4294967295u32))) {
				let t136: R<2> = lo(x34);
				let t137 = splat((arg8_x7.wrapping_add((2u32.wrapping_mul(x38).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				t135 = ceq_r(t137, t136);
			}
			let t138 = t129 & t135;
			let mut t139: R<2> = t135;
			if any(&t138) {
				let t140: u32 = (arg8_x7.wrapping_add((2u32.wrapping_mul(x38) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
				let t141 = splat(t140);
				let t142 = i02fdd1c449ab3616(l, lid0, t138, t15.as_ptr(), x17, x18, x22, t141);
				let mut t143 = [[0u8; 32]; 8];
				let t144 = words2(x33_0);
				let t145 = words2(x33_4);
				let t146 = words2(x33_8);
				let t147 = words2(x33_12);
				let t148 = words2(x33_16);
				let t149 = words2(x33_20);
				let t150 = words2(x33_24);
				let t151 = words2(x33_25);
				let t152 = words2(x33_26);
				let t153 = words2(x33_28);
				for j in 0..8 { (t143[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t144[j]); (t143[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t145[j]); (t143[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t146[j]); (t143[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t147[j]); (t143[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t148[j]); (t143[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t149[j]); (t143[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t150[j] != 0); (t143[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t151[j] != 0); (t143[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t152[j] as u16); (t143[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t153[j]); }
				let t154: R<2>;
				let t155 = bits(&t138);
				if t155.count_ones() <= 2 {
					let mut t156 = [0u32; 8];
					let mut t157 = t155;
					while t157 != 0 {
						let j = t157.trailing_zeros() as usize;
						t157 &= t157 - 1;
						let t158: *const u8 = ((t142.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
						let t159: *const u8 = ((t143.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
						let t160 = i332c01ff86261d11(l, lid0, splat(u32::MAX), t158, t159);
						t156[j] = vgetq_lane_u32::<0>(t160[0]);
					}
					t154 = regs2(t156);
				} else {
					t154 = ied22f2968e15b4a9(l, lid0, t138, t142.as_ptr() as *const u8, 0u32, t143.as_ptr() as *const u8, 0u32);
				}
				t139 = bsl_r(t138, t154, t139);
			}
			let t161 = t129 & t139;
			{
				let t162 = splat(x38);
				x37 = bsl_r(t161, t162, x37);
			}
			let t163 = t129 & live;
			let t164 = x38;
			x38 = x38.wrapping_add(1u32);
		}
		let t165 = ceq_r(x37, t21);
		x39 = x36 & t165;
		let mut t166 = Z2;
		let t167 = t31 & x39;
		let t168 = t31 & !x39;
		if any(&t167) {
			let mut t169 = [[0u8; 32]; 8];
			let t170 = words2(x33_0);
			let t171 = words2(x33_4);
			let t172 = words2(x33_8);
			let t173 = words2(x33_12);
			let t174 = words2(x33_16);
			let t175 = words2(x33_20);
			let t176 = words2(x33_24);
			let t177 = words2(x33_25);
			let t178 = words2(x33_26);
			let t179 = words2(x33_28);
			for j in 0..8 { (t169[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t170[j]); (t169[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t171[j]); (t169[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t172[j]); (t169[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t173[j]); (t169[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t174[j]); (t169[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t175[j]); (t169[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t176[j] != 0); (t169[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t177[j] != 0); (t169[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t178[j] as u16); (t169[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t179[j]); }
			let t180: R<2>;
			let t181 = bits(&t167);
			if t181.count_ones() <= 2 {
				let mut t182 = [0u32; 8];
				let mut t183 = t181;
				while t183 != 0 {
					let j = t183.trailing_zeros() as usize;
					t183 &= t183 - 1;
					let t184: *const u8 = ((t169.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
					let t185 = i4bf635fb74c9c5ec(l, lid0, splat(u32::MAX), t184);
					t182[j] = vgetq_lane_u32::<0>(t185[0]);
				}
				t180 = regs2(t182);
			} else {
				t180 = if52da5ad1e445368(l, lid0, t167, t169.as_ptr() as *const u8, 0u32);
			}
			t166 = bsl_r(t167, t180, t166);
		}
		{
			let t186 = Z2;
			t166 = bsl_r(t168, t186, t166);
		}
		x40 = t166;
		let mut t187 = Z2;
		let t188 = t31 & x39;
		let t189 = t31 & !x39;
		{
			let t190 = splat(1u32);
			t187 = bsl_r(t188, t190, t187);
		}
		{
			let t191 = Z2;
			t187 = bsl_r(t189, t191, t187);
		}
		let t192 = i0f499d605d2cc203(l, lid0, t31, t187, x9, x10, arg8);
		let t193 = iota(0u32);
		let t194 = ix_on(t31, t193);
		x41_0 = ld_u32((t192.as_ptr() as *const u8) as *const u8, t194, 8);
		let t195 = i0f499d605d2cc203(l, lid0, t31, x40, x9, x10, arg8);
		let t196 = ix_on(t31, t193);
		x42_0 = ld_u32((t195.as_ptr() as *const u8) as *const u8, t196, 8);
		let t197: R<2>;
		let t198 = bits(&t31);
		if t198.count_ones() <= 2 {
			let mut t199 = [0u32; 8];
			let mut t200 = t198;
			while t200 != 0 {
				let j = t200.trailing_zeros() as usize;
				t200 &= t200 - 1;
				let t201 = i0770a6795668aa05(l, lid0, splat(u32::MAX), t17.as_ptr(), 32u32);
				t199[j] = t201;
			}
			t197 = regs2(t199);
		} else {
			let t202 = i0770a6795668aa05(l, lid0, t31, t17.as_ptr(), 32u32);
			t197 = splat(t202);
		}
		x43 = t197;
		let t203: R<2>;
		let t204 = bits(&t31);
		if t204.count_ones() <= 2 {
			let mut t205 = [0u32; 8];
			let mut t206 = t204;
			while t206 != 0 {
				let j = t206.trailing_zeros() as usize;
				t206 &= t206 - 1;
				let t207 = i0770a6795668aa05(l, lid0, splat(u32::MAX), t17.as_ptr(), 40u32);
				t205[j] = t207;
			}
			t203 = regs2(t205);
		} else {
			let t208 = i0770a6795668aa05(l, lid0, t31, t17.as_ptr(), 40u32);
			t203 = splat(t208);
		}
		x44 = t203;
		let t209: R<2>;
		let t210 = bits(&t31);
		if t210.count_ones() <= 2 {
			let mut t211 = [0u32; 8];
			let mut t212 = t210;
			while t212 != 0 {
				let j = t212.trailing_zeros() as usize;
				t212 &= t212 - 1;
				let t213 = i0770a6795668aa05(l, lid0, splat(u32::MAX), t17.as_ptr(), 56u32);
				t211[j] = t213;
			}
			t209 = regs2(t211);
		} else {
			let t214 = i0770a6795668aa05(l, lid0, t31, t17.as_ptr(), 56u32);
			t209 = splat(t214);
		}
		x45 = t209;
		let t215 = x43 + x41_0;
		let t216 = splat(x25);
		let t217 = clt_r(t215, t216);
		let t218 = x39 & t217;
		let t219 = x44 + x42_0;
		let t220 = t219 + x40;
		let t221 = splat(x26);
		let t222 = cle_r(t220, t221);
		let t223 = t218 & t222;
		let t224 = x45 + x41_0;
		let t225 = splat(x27);
		let t226 = clt_r(t224, t225);
		x46 = t223 & t226;
		x47 = t21;
		let t227 = t31 & x46;
		if any(&t227) {
			let t228: R<2>;
			let t229 = bits(&t227);
			if t229.count_ones() <= 2 {
				let mut t230 = [0u32; 8];
				let mut t231 = t229;
				while t231 != 0 {
					let j = t231.trailing_zeros() as usize;
					t231 &= t231 - 1;
					let t232 = ib161abb0e61ee47a(l, lid0, splat(u32::MAX), t17.as_ptr(), 88u32, 1u32);
					t230[j] = t232;
				}
				t228 = regs2(t230);
			} else {
				let t233 = ib161abb0e61ee47a(l, lid0, t227, t17.as_ptr(), 88u32, 1u32);
				t228 = splat(t233);
			}
			let t234 = t228 + x44;
			x48 = t234 + x42_0;
			x49 = x33_8;
			let mut t235 = t227;
			loop {
				let mut t236 = [[0u8; 32]; 8];
				let t237 = words2(x33_0);
				let t238 = words2(x33_4);
				let t239 = words2(x33_8);
				let t240 = words2(x33_12);
				let t241 = words2(x33_16);
				let t242 = words2(x33_20);
				let t243 = words2(x33_24);
				let t244 = words2(x33_25);
				let t245 = words2(x33_26);
				let t246 = words2(x33_28);
				for j in 0..8 { (t236[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t237[j]); (t236[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t238[j]); (t236[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t239[j]); (t236[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t240[j]); (t236[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t241[j]); (t236[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t242[j]); (t236[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t243[j] != 0); (t236[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t244[j] != 0); (t236[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t245[j] as u16); (t236[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t246[j]); }
				let t247 = t236.as_ptr() as *const u8;
				let t248 = i4e80f12e2638dc1c(l, lid0, t235, t247, 0u32, &mut x49, &mut x50);
				x51 = bsl_r(t235, t248, x51);
				let t249 = Z2;
				let t250 = cne_r(t248, t249);
				let t251 = cne_r(x51, t21);
				let t252 = t250 & t251;
				t235 = t235 & t252;
				if !any(&t235) { break; }
				x52 = 0u32;
				let mut t253 = t235;
				loop {
					let t254 = splat(x52);
					let t255 = clt_r(t254, x51);
					t253 = t253 & t255;
					if !any(&t253) { break; }
					let t256: R<2> = R(core::array::from_fn(|r| vshlq_u32(x50[r], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x52) & 31) as i32)))));
					let t257: R<2> = R(core::array::from_fn(|r| vandq_u32(t256[r], vdupq_n_u32(255))));
					let t258 = x48;
					x48 = x48 - t253;
					let t259 = words2(t258);
					stj_u8(t253, t257, |j| ((t17.as_ptr() as *const *const u8).read_unaligned() as *mut u8).add(t259[j] as usize * 1));
					let t260 = t253 & live;
					let t261 = x52;
					x52 = x52.wrapping_add(1u32);
				}
			}
			let t262 = x44 + x42_0;
			let t263 = t262 + x40;
			let t264: R<2>;
			let t265 = bits(&t227);
			if t265.count_ones() <= 2 {
				let mut t266 = [0u32; 8];
				let mut t267 = t265;
				while t267 != 0 {
					let j = t267.trailing_zeros() as usize;
					t267 &= t267 - 1;
					let t268 = ib161abb0e61ee47a(l, lid0, splat(u32::MAX), t17.as_ptr(), 64u32, 8u32);
					t266[j] = t268;
				}
				t264 = regs2(t266);
			} else {
				let t269 = ib161abb0e61ee47a(l, lid0, t227, t17.as_ptr(), 64u32, 8u32);
				t264 = splat(t269);
			}
			let t270 = x43 + x41_0;
			let t271 = splat(8u32);
			let t272 = t271 * t270;
			let t273 = t264 + t272;
			let t274 = cat_w(lo(t263), Z2);
			let t275 = words2(t273);
			stj_u64(t227, t274, |j| ((t17.as_ptr() as *const *const u8).read_unaligned() as *mut u8).add(t275[j] as usize * 1));
			let t276: R<2>;
			let t277 = bits(&t227);
			if t277.count_ones() <= 2 {
				let mut t278 = [0u32; 8];
				let mut t279 = t277;
				while t279 != 0 {
					let j = t279.trailing_zeros() as usize;
					t279 &= t279 - 1;
					let t280 = ib161abb0e61ee47a(l, lid0, splat(u32::MAX), t17.as_ptr(), 72u32, 8u32);
					t278[j] = t280;
				}
				t276 = regs2(t278);
			} else {
				let t281 = ib161abb0e61ee47a(l, lid0, t227, t17.as_ptr(), 72u32, 8u32);
				t276 = splat(t281);
			}
			let t282 = x43 + x41_0;
			let t283 = t271 * t282;
			let t284 = t276 + t283;
			let t285 = words2(t284);
			stj_u64(t227, x34, |j| ((t17.as_ptr() as *const *const u8).read_unaligned() as *mut u8).add(t285[j] as usize * 1));
			let t286 = splat(x24);
			let t287 = t286 + x43;
			let t288 = t287 + x41_0;
			x47 = bsl_r(t227, t288, x47);
		}
		let t289 = (x28 as *mut u32).add(x9 as usize);
		if all(&t31) {
			vst1q_u32(t289.add(0), x47[0]);
			vst1q_u32(t289.add(4), x47[1]);
		} else {
			stj_u32(t31, x47, |j| t289.add(j) as *mut u8);
		}
		let mut t290 = Z2;
		let t291 = t31 & x46;
		let t292 = t31 & !x46;
		{
			let t293 = splat(1u32);
			t290 = bsl_r(t291, t293, t290);
		}
		{
			let t294 = Z2;
			t290 = bsl_r(t292, t294, t290);
		}
		x53 = i095ce40603a4dd25(l, lid0, t31, t290, x9, x10, arg8);
		let mut t295 = Z2;
		let t296 = t31 & x46;
		let t297 = t31 & !x46;
		{
			t295 = bsl_r(t296, x40, t295);
		}
		{
			let t298 = Z2;
			t295 = bsl_r(t297, t298, t295);
		}
		x54 = i095ce40603a4dd25(l, lid0, t31, t295, x9, x10, arg8);
		i33c4e8cd5e2c45f5(l, lid0, t31);
		let t299 = Z2;
		let t300 = ceq_r(t34, t299);
		let t301 = t31 & t300;
		{
			let t302 = bits(&t301);
			let t303 = words2(x43);
			let t304 = words2(x45);
			let t305 = words2(x44);
			let mut t306 = t302;
			while t306 != 0 {
				let j = t306.trailing_zeros() as usize;
				t306 &= t306 - 1;
				i4db7a8dd5bc3acdd(l, lid0, t17.as_ptr(), x24, t303[j], x53, t304[j], t305[j], x54);
			}
		}
		i33c4e8cd5e2c45f5(l, lid0, t31);
		let t307 = t31 & x33_24;
		let mut t308: R<2> = x33_24;
		if any(&t307) {
			let t309 = cne_r(x33_28, t21);
			t308 = bsl_r(t307, t309, t308);
		}
		let t310 = t31 & t308;
		if any(&t310) {
			x55 = x35;
			let t311 = !x33_25;
			let t312 = ceq_r(x35, t21);
			let t313 = t311 & t312;
			let t314 = t310 & t313;
			if any(&t314) {
				let mut t315 = [[0u8; 32]; 8];
				let t316 = words2(x33_0);
				let t317 = words2(x33_4);
				let t318 = words2(x33_8);
				let t319 = words2(x33_12);
				let t320 = words2(x33_16);
				let t321 = words2(x33_20);
				let t322 = words2(x33_24);
				let t323 = words2(x33_25);
				let t324 = words2(x33_26);
				let t325 = words2(x33_28);
				for j in 0..8 { (t315[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t316[j]); (t315[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t317[j]); (t315[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t318[j]); (t315[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t319[j]); (t315[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t320[j]); (t315[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t321[j]); (t315[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t322[j] != 0); (t315[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t323[j] != 0); (t315[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t324[j] as u16); (t315[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t325[j]); }
				let t326: R<2>;
				let t327 = bits(&t314);
				if t327.count_ones() <= 2 {
					let t328 = words4(x34);
					let mut t329 = [0u32; 8];
					let mut t330 = t327;
					while t330 != 0 {
						let j = t330.trailing_zeros() as usize;
						t330 &= t330 - 1;
						let t331: *const u8 = ((t315.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
						let t332 = if958850ad45ce17b(l, lid0, splat(u32::MAX), t17.as_ptr(), t331, (t328[8 + j] as u64) << 32 | t328[j] as u64);
						t329[j] = vgetq_lane_u32::<0>(t332[0]);
					}
					t326 = regs2(t329);
				} else {
					t326 = i108d2d5a0251ff1a(l, lid0, t314, t17.as_ptr(), t315.as_ptr() as *const u8, 0u32, x34);
				}
				x56 = t326;
				let t333 = cne_r(x56, t21);
				let t334 = splat(x24);
				let t335 = t334 + x43;
				let t336 = t335 + x41_0;
				let t337 = clt_r(x56, t336);
				let t338 = t333 & t337;
				let mut t339 = Z2;
				let t340 = t314 & t338;
				let t341 = t314 & !t338;
				{
					t339 = bsl_r(t340, x56, t339);
				}
				{
					t339 = bsl_r(t341, t299, t339);
				}
				x55 = bsl_r(t314, t339, x55);
			}
			let t342 = t310 & !t313;
			if any(&t342) {
				let t343 = t342 & x39;
				{
					x55 = bsl_r(t343, x47, x55);
				}
				let t344 = t342 & !x39;
				if any(&t344) {
					let t345 = t344 & x36;
					if any(&t345) {
						let t346 = ix_on(t345, x37);
						let t347 = x28 as *const u32;
						let mut t348 = Z2;
						let t349 = words2(t346);
						t348 = ldj_u32(|j| t347.add(t349[j] as usize) as *const u8);
						x55 = bsl_r(t345, t348, x55);
					}
				}
			}
			let t350 = words2(x33_28);
			stj_u32(t310, x55, |j| (x17 as *mut u8).add(t350[j] as usize * 1));
		}
		i07563fa947a53de0(l, lid0, t31);
		let t351 = t31 & live;
	}
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t352 = iota(x9);
		let t353 = Z2;
		let t354 = ceq_r(t352, t353);
		let t355 = live & t354;
		{
			if any(&t355) { (arg5.wrapping_add(95u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(8u32.wrapping_add(8u32.wrapping_mul(x20))); }
		}
	}
}

/// `text_hex`.
pub(super) unsafe fn i9d202145cd399286(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, mut x1: R<2>, x2: R<2>) -> R<2> {
	let [mut x4, mut x5] = [Z2; 2];
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = clt_r(x1, x2);
	let t1 = live & t0;
	let mut t2: R<2> = t0;
	if any(&t1) {
		let t3: R<2> = lo(x1);
		let t4 = x0 + cat_w(t3, Z2);
		let t5 = lda_u8(t4, t1);
		let t6 = splat(43i32 as u32);
		let t7 = ceq_r(t5, t6);
		t2 = bsl_r(t1, t7, t2);
	}
	let t8 = live & t2;
	{
		let t9 = x1;
		x1 = x1 - t8;
	}
	let t10 = ceq_r(x1, x2);
	let t11 = live & t10;
	{
		let t12 = splat(4294967295u32);
		res = bsl_r(t11, t12, res);
		live = live & !t11;
	}
	if any(&live) {
		x3 = splat64(0u64);
		let mut t13 = live;
		loop {
			let t14 = clt_r(x1, x2);
			t13 = t13 & t14;
			if !any(&t13) { break; }
			let t15: R<2> = lo(x1);
			let t16 = x0 + cat_w(t15, Z2);
			x4 = lda_u8(t16, t13);
			let t17 = splat(48u32);
			let t18 = x4 - t17;
			let t19 = splat(10u32);
			let t20 = clt_r(t18, t19);
			let mut t21 = Z2;
			let t22 = t13 & t20;
			let t23 = t13 & !t20;
			{
				let t24 = x4 - t17;
				t21 = bsl_r(t22, t24, t21);
			}
			{
				let t25 = splat(32u32);
				let t26 = x4 | t25;
				let t27 = splat(97u32);
				let t28 = t26 - t27;
				let t29 = splat(6u32);
				let t30 = clt_r(t28, t29);
				let mut t31 = Z2;
				let t32 = t23 & t30;
				let t33 = t23 & !t30;
				{
					let t34 = x4 | t25;
					let t35 = t34 - t27;
					let t36 = t35 + t19;
					t31 = bsl_r(t32, t36, t31);
				}
				{
					let t37 = splat(16u32);
					t31 = bsl_r(t33, t37, t31);
				}
				t21 = bsl_r(t23, t31, t21);
			}
			x5 = t21;
			let t38 = splat(16u32);
			let t39 = ceq_r(x5, t38);
			let t40 = t13 & t39;
			{
				let t41 = splat(4294967295u32);
				res = bsl_r(t40, t41, res);
				live = live & !t40;
			}
			let t42 = t13 & live;
			if any(&t42) {
				let t43 = x3 * splat64(16u64);
				let t44: R<2> = lo(x5);
				let t45 = t43 + cat_w(t44, Z2);
				x3 = bsl_w(t42, t45, x3);
				let t46 = lt64(splat64(4294967295u64), x3);
				let t47 = t42 & t46;
				{
					let t48 = splat(4294967295u32);
					res = bsl_r(t47, t48, res);
					live = live & !t47;
				}
			}
			let t49 = t13 & live;
			let t50 = splat(1u32);
			let t51 = x1 + t50;
			let t52 = x1;
			x1 = t51;
			t13 = t13 & live;
		}
		if any(&live) {
			let t53: R<2> = lo(x3);
			res = bsl_r(live, t53, res);
			live = live & !live;
		}
	}
	res
}

/// `ch_mark_groups`.
pub(super) unsafe fn i9d3cf762b0b59a8f(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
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
	let mut live = k;
	if !any(&live) { return; }
	x2 = (x0.wrapping_add((x1.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
	x3 = x1.wrapping_add(48u32);
	x4 = 0u32;
	't0: loop {
		if !(x4 < x2) { break; }
		x5 = ib9586f6cc7133904(l, lid0, live, x0, x3);
		if (((x0.wrapping_add(((x3) as u64) as usize) as *const u32).read_unaligned()) == (2u32)) {
			x6 = (x0.wrapping_add((x3.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
			x7 = (x0.wrapping_add((x3.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned();
			x8 = (x0.wrapping_add((x3.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
			x9 = 0u32;
			x10 = 0u32;
			x11 = 0u32;
			x12 = 0u32;
			loop {
				if !(x12 < x6) { break; }
				x13 = (x0.wrapping_add((x3.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(x12)))) as u64) as usize) as *const u32).read_unaligned();
				if ((x13) == (6u32)) {
					x9 = 1u32;
				}
				if ((x13) == (1u32)) {
					x10 = x10 | 1u32.wrapping_shl(x12 as u32);
				}
				let t1 = x12;
				x12 = x12.wrapping_add(1u32);
			}
			let mut t2: bool = (x7 & 255u32) == 255u32;
			if t2 {
				t2 = x9 == 0u32;
			}
			let mut t3: bool = t2;
			if t3 {
				t3 = x10 != 0u32;
			}
			let mut t4: bool = t3;
			if t4 {
				t4 = x8 != 4294967295u32;
			}
			if t4 {
				x14 = x5;
				let t5: u32;
				if ((((x2).wrapping_sub(1u32)).wrapping_sub(x4)) < (8u32)) {
					t5 = x2.wrapping_sub(1u32).wrapping_sub(x4);
				} else {
					t5 = 8u32;
				}
				x15 = t5;
				x16 = 1u32;
				't6: loop {
					if !(x16 <= x15) { break; }
					x17 = (x0.wrapping_add((x14 as u64) as usize) as *const u32).read_unaligned();
					x18 = (x0.wrapping_add((x14.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned();
					let mut t7: bool = x17 != 3u32;
					if t7 {
						t7 = x17 != 4u32;
					}
					let mut t8: bool = t7;
					if t8 {
						t8 = x17 != 5u32;
					}
					if t8 {
						break 't6;
					}
					let t9 = ic0f7c4606b1d1be4(l, lid0, live, x0, x14, x8, 1u32);
					x19 = (x0.wrapping_add((x14.wrapping_add(28u32) as u64) as usize) as *const u32).read_unaligned() & (!t9);
					let mut t10: bool = x17 == 3u32;
					if t10 {
						t10 = (x18.wrapping_shr(16u32 as u32) & 1u32) == 0u32;
					}
					let mut t11: bool = t10;
					if t11 {
						t11 = (x18 & 255u32) == 255u32;
					}
					let mut t12: bool = t11;
					if t12 {
						let t13 = i88a97e9b578f12f3(l, lid0, live, x0, x14);
						t12 = !t13;
					}
					let mut t14: bool = t12;
					if t14 {
						t14 = x19 != 0u32;
					}
					let mut t15: bool = t14;
					if t15 {
						let t16 = ic0f7c4606b1d1be4(l, lid0, live, x0, x14, x8, 0u32);
						t15 = (t16 & x10) == x10;
					}
					if t15 {
						x11 = x11 | 1u32.wrapping_shl(x16.wrapping_sub(1u32) as u32);
					}
					x14 = ib9586f6cc7133904(l, lid0, live, x0, x14);
					let t17 = x16;
					x16 = x16.wrapping_add(1u32);
				}
			}
			(x0.wrapping_add((x3.wrapping_add(12u32) as u64) as usize) as *mut u32).write_unaligned((x7 & (!33423360u32)) | x11.wrapping_shl(17u32 as u32));
		}
		x3 = x5;
		let t18 = x4;
		x4 = x4.wrapping_add(1u32);
	}
}

/// `layer_serves`.
pub(super) unsafe fn i9d3d6e130e646e21(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u64, x2: u32) -> bool {
    let a0: u32 = (x0.wrapping_add(56usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(24usize) as *const *const u8).read_unaligned();
    let a2: *const u8 = (x0.wrapping_add(32usize) as *const *const u8).read_unaligned();
    let a3: u32 = (x0.wrapping_add(40usize) as *const u32).read_unaligned();
	let mut x3: bool = false;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: *const u8 = core::ptr::null();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: bool = false;
	let mut x11: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	if ((x2) == (0u32)) {
		res = 0i32 != 0;
		return res;
	}
	x3 = x2 <= a0;
	x4 = 0u32;
	loop {
		let mut t0: bool = x4 < x2;
		if t0 {
			t0 = x3;
		}
		if !t0 { break; }
		x3 = ((a1.wrapping_add((x4 as u64) as usize) as *const u8).read_unaligned() as u32) == ((x1.wrapping_shr((4u32.wrapping_mul(x4) as u64) as u32) as u32) & 15u32);
		let t1 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	if x3 {
		res = 1i32 != 0;
		return res;
	}
	let mut t2: bool = x2 == 1u32;
	if t2 {
		t2 = a2 != (0u64 as u64 as usize as *const u8);
	}
	let mut t3: bool = t2;
	if t3 {
		t3 = a3 != 2u32;
	}
	let mut t4: bool = t3;
	if t4 {
		let t5 = i628b15295eef7236(l, lid0, live, a2, (x1 as u32) & 15u32);
		t4 = t5 != (0u64 as u64 as usize as *const u8);
	}
	if t4 {
		res = 1i32 != 0;
		return res;
	}
	x5 = 0u32;
	x6 = i8eb4362199b4fe16(l, lid0, live, x0);
	't6: loop {
		if !(x5 < x6) { break; }
		x7 = ic74a0ba20f882411(l, lid0, live, x0, x5);
		x8 = (x7.wrapping_add(0usize) as *const u32).read_unaligned();
		x9 = (x7.wrapping_add(4usize) as *const u32).read_unaligned();
		let mut t7: bool = x9 == 2u32;
		if !t7 {
			t7 = x9 == 3u32;
		}
		let t8: i32;
		if t7 {
			t8 = (x8 >= x2) as i32;
		} else {
			let mut t9: bool = x9 == 0u32;
			if t9 {
				t9 = x8 == x2;
			}
			t8 = t9 as i32;
		}
		x10 = t8 != 0;
		x11 = 0u32;
		loop {
			let mut t10: bool = x11 < x2;
			if t10 {
				t10 = x10;
			}
			if !t10 { break; }
			let t11 = i5420a553dc7525b2(l, lid0, live, x7, x11);
			x10 = t11 == ((x1.wrapping_shr((4u32.wrapping_mul(x11) as u64) as u32) as u32) & 15u32);
			let t12 = x11;
			x11 = x11.wrapping_add(1u32);
		}
		if x10 {
			res = 1i32 != 0;
			return res;
		}
		let t13 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res = 0i32 != 0;
	return res;
}

/// `parts_rel`.
#[inline]
pub(super) unsafe fn i9d514009506246fc(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(344usize) as *const u64).read_unaligned() as u32;
	return res;
}

/// `sk_sign`.
pub(super) unsafe fn i9d70ab63abee4082(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(1u32);
	let t1 = lo(x0) & t0;
	let t2 = eq64(cat_w(t1, Z2), splat64(0u64));
	let mut t3 = Z2;
	let t4 = live & t2;
	let t5 = live & !t2;
	{
		let t6 = splat(1i32 as u32);
		t3 = bsl_r(t4, t6, t3);
	}
	{
		let t7 = splat((-1i32) as u32);
		t3 = bsl_r(t5, t7, t3);
	}
	res = t3;
	return res;
}

/// `wv_fits`.
pub(super) unsafe fn i9d9c3623d2e545e8(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: i64, x3: *const u8, x4: u32, x5: u32, x6: u32) -> R<2> {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10 = Z2;
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	x7 = ifb066e14d7cc12e7(l, lid0, splat(u32::MAX), x0, x5);
	x8 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), x0, x5);
	let t0 = ic956504c591253af(l, lid0, splat(u32::MAX), x1, x7, x6);
	let t1 = !t0;
	{
		let t2 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t1, t2, res);
		live = live & !t1;
	}
	if any(&live) {
		x9 = 0u32;
		let mut t3 = live;
		loop {
			let t4 = splat(if x9 < x8 { u32::MAX } else { 0 });
			t3 = t3 & t4;
			if !any(&t3) { break; }
			let mut t5 = Z2;
			let t6: R<2>;
			let t7 = bits(&t3);
			if t7.count_ones() <= 2 {
				let mut t8 = [0u32; 8];
				let mut t9 = t7;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = i810d499c41928af9(l, lid0, splat(u32::MAX), x5, x9);
					t8[j] = t10;
				}
				t6 = regs2(t8);
			} else {
				let t11 = i810d499c41928af9(l, lid0, t3, x5, x9);
				t6 = splat(t11);
			}
			x10 = t6;
			let t12 = ix_on(t3, x10);
			let t13 = ld_u32(x0 as *const u8, t12, 1);
			let t14 = splat(3u32);
			let t15 = ceq_r(t13, t14);
			let t16 = t3 & t15;
			if any(&t16) {
				let t17: R<4>;
				let t18 = bits(&t16);
				if t18.count_ones() <= 2 {
					let mut t19 = [0u32; 16];
					let mut t20 = t18;
					while t20 != 0 {
						let j = t20.trailing_zeros() as usize;
						t20 &= t20 - 1;
						let t21 = i7ffdc8a1cb4abf97(l, lid0, splat(u32::MAX), x0, x1, x2, x7, x6, x9);
						t19[j] = vgetq_lane_u32::<0>(t21[0]);
						t19[8 + j] = vgetq_lane_u32::<0>(t21[2]);
					}
					t17 = regs4(t19);
				} else {
					t17 = i7ffdc8a1cb4abf97(l, lid0, t16, x0, x1, x2, x7, x6, x9);
				}
				let t22 = splat(4u32);
				let t23 = x10 + t22;
				let t24 = ix_on(t16, t23);
				let t25 = ld_u32(x0 as *const u8, t24, 1);
				let t26: R<2> = R(core::array::from_fn(|r| vshlq_u32(t25[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
				let t27 = splat(255u32);
				let t28 = t26 & t27;
				let t29: R<4>;
				let t30 = bits(&t16);
				if t30.count_ones() <= 2 {
					let t31 = words2(t28);
					let mut t32 = [0u32; 16];
					let mut t33 = t30;
					while t33 != 0 {
						let j = t33.trailing_zeros() as usize;
						t33 &= t33 - 1;
						let t34 = i7ffdc8a1cb4abf97(l, lid0, splat(u32::MAX), x0, x1, x2, x7, x6, t31[j]);
						t32[j] = vgetq_lane_u32::<0>(t34[0]);
						t32[8 + j] = vgetq_lane_u32::<0>(t34[2]);
					}
					t29 = regs4(t32);
				} else {
					let t35 = splat64(x1 as usize as u64);
					let t36 = splat64(x2 as u64);
					let t37 = splat(x7);
					let t38 = splat(x6);
					t29 = i1b02496bc9307979(l, lid0, t16, x0, t35, t36, t37, t38, t28);
				}
				let t39 = ne64(t17, t29);
				let t40 = t16 & t39;
				{
					let t41 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = bsl_r(t40, t41, res);
					live = live & !t40;
				}
				let t42: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t16[r], live[r]), t5[r])));
				if any(&t42) {
					t5 = t5 | t42;
				}
			}
			let t43: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t3[r], live[r]), t5[r])));
			if any(&t43) {
				let t44: R<2>;
				let t45 = bits(&t43);
				if t45.count_ones() <= 2 {
					let t46 = words2(x10);
					let mut t47 = [0u32; 8];
					let mut t48 = t45;
					while t48 != 0 {
						let j = t48.trailing_zeros() as usize;
						t48 &= t48 - 1;
						let t49 = ib45829c242896b34(l, lid0, splat(u32::MAX), x0, t46[j]);
						t47[j] = if t49 { u32::MAX } else { 0 };
					}
					t44 = regs2(t47);
				} else {
					let t50 = splat64(x0 as usize as u64);
					t44 = i6fc59f1b4ef46230(l, lid0, t43, t50, x10);
				}
				let t51 = t43 & t44;
				let mut t52: R<2> = t44;
				if any(&t51) {
					let t53: R<4>;
					let t54 = bits(&t51);
					if t54.count_ones() <= 2 {
						let mut t55 = [0u32; 16];
						let mut t56 = t54;
						while t56 != 0 {
							let j = t56.trailing_zeros() as usize;
							t56 &= t56 - 1;
							let t57 = i7ffdc8a1cb4abf97(l, lid0, splat(u32::MAX), x0, x1, x2, x7, x6, x9);
							t55[j] = vgetq_lane_u32::<0>(t57[0]);
							t55[8 + j] = vgetq_lane_u32::<0>(t57[2]);
						}
						t53 = regs4(t55);
					} else {
						t53 = i7ffdc8a1cb4abf97(l, lid0, t51, x0, x1, x2, x7, x6, x9);
					}
					let t58: R<4>;
					let t59 = bits(&t51);
					if t59.count_ones() <= 2 {
						let t60 = words2(x10);
						let mut t61 = [0u32; 16];
						let mut t62 = t59;
						while t62 != 0 {
							let j = t62.trailing_zeros() as usize;
							t62 &= t62 - 1;
							let t63 = i0c51d6f7f200e446(l, lid0, splat(u32::MAX), x0, x1, x2, x3, x4, t60[j]);
							t61[j] = vgetq_lane_u32::<0>(t63[0]);
							t61[8 + j] = vgetq_lane_u32::<0>(t63[2]);
						}
						t58 = regs4(t61);
					} else {
						let t64 = splat64(x1 as usize as u64);
						let t65 = splat64(x2 as u64);
						let t66 = splat(x4);
						t58 = iead073cef3f67566(l, lid0, t51, x0, t64, t65, x3, t66, x10);
					}
					let t67 = ne64(t53, t58);
					t52 = bsl_r(t51, t67, t52);
				}
				let t68 = t43 & t52;
				{
					let t69 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = bsl_r(t68, t69, res);
					live = live & !t68;
				}
			}
			let t70 = t3 & live;
			let t71 = x9;
			x9 = x9.wrapping_add(1u32);
			t3 = t3 & live;
		}
		if any(&live) {
			let t72 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t72, res);
			live = live & !live;
		}
	}
	res
}

/// `own_print`.
pub(super) unsafe fn i9db4fcff398bb2df(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<4>, x3: R<2>) -> R<2> {
	let mut x5: u32 = 0;
	let mut x4 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = splat64(2685821657736338717u64);
	x5 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x5);
		let t2 = clt_r(t1, x3);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = x2 + splat64((x5 as u64).wrapping_mul(4u64));
		let t4 = lda_u32(t3, t0);
		let t5 = if6a353ef6075ef4d(l, lid0, t0, x0b, x0i, x1, t4);
		let t6 = x4 ^ t5;
		let t7 = t6 * splat64(15485907386658061715u64);
		x4 = bsl_w(t0, t7, x4);
		let t8 = t0 & live;
		let t9 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	let t10 = shr64(x4, 56u64 as u32);
	res = lo(t10);
	return res;
}

/// `state_has`.
#[inline]
pub(super) unsafe fn i9e0890bf2a00ed63(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: u32, x2: u32, x3: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = id7d15ff9ae16096e(l, lid0, live, arg0, x1, x2, x3);
	let t1 = splat(4294967295u32);
	res = cne_r(t0, t1);
	return res;
}

/// `ch_fn_of`.
pub(super) unsafe fn i9e0d6c7e58436f48(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
	let mut x3: u32 = 0;
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	x3 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if x3 < 99u32 { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let t2: R<2>;
		let t3 = bits(&t0);
		if t3.count_ones() <= 2 {
			let t4 = words4(x0);
			let mut t5 = [0u32; 8];
			let mut t6 = t3;
			while t6 != 0 {
				let j = t6.trailing_zeros() as usize;
				t6 &= t6 - 1;
				let t7 = i657de812c9cb1233(l, lid0, splat(u32::MAX), ((t4[8 + j] as u64) << 32 | t4[j] as u64) as usize as *const u8, x3, 0u32);
				t5[j] = t7;
			}
			t2 = regs2(t5);
		} else {
			let t8 = splat(x3);
			let t9 = Z2;
			t2 = i0cdd3a9a31abbbbb(l, lid0, t0, x0, t8, t9);
		}
		x4 = t2;
		let t10 = Z2;
		let t11 = cne_r(x4, t10);
		let t12: R<2> = lo(x4);
		let t13 = eq64(cat_w(t12, Z2), x1);
		let t14 = t11 & t13;
		let t15 = t0 & t14;
		let mut t16: R<2> = t14;
		if any(&t15) {
			let t17: R<2>;
			let t18 = bits(&t15);
			if t18.count_ones() <= 2 {
				let t19 = words4(x0);
				let mut t20 = [0u32; 8];
				let mut t21 = t18;
				while t21 != 0 {
					let j = t21.trailing_zeros() as usize;
					t21 &= t21 - 1;
					let t22 = i657de812c9cb1233(l, lid0, splat(u32::MAX), ((t19[8 + j] as u64) << 32 | t19[j] as u64) as usize as *const u8, x3, 1u32);
					t20[j] = t22;
				}
				t17 = regs2(t20);
			} else {
				let t23 = splat(x3);
				let t24 = splat(1u32);
				t17 = i0cdd3a9a31abbbbb(l, lid0, t15, x0, t23, t24);
			}
			let t25: R<2> = R(core::array::from_fn(|r| vshlq_u32(t17[r], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))));
			let t26 = splat(255u32);
			let t27 = t25 & t26;
			let t28 = ceq_r(t27, x2);
			t16 = bsl_r(t15, t28, t16);
		}
		let t29 = t0 & t16;
		{
			let t30 = splat(x3);
			res = bsl_r(t29, t30, res);
			live = live & !t29;
		}
		let t31 = t0 & live;
		let t32 = x3;
		x3 = x3.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t33 = splat(4294967295u32);
		res = bsl_r(live, t33, res);
		live = live & !live;
	}
	res
}

/// `wave_join_scan_items_n`.
#[inline]
pub(super) unsafe fn i9e68a010a06d1685(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `k0_own`.
pub(super) unsafe fn i9e8dcb5503d33112(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> R<2> {
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x2 = i9b39d666f8901092(l, lid0, live, x0, x1);
	let t0 = splat(4294967295u32);
	let t1 = cne_r(x2, t0);
	let t2 = live & t1;
	let mut t3: R<2> = t1;
	if any(&t2) {
		let t4 = splat(24u32);
		let t5 = x2 + t4;
		let t6 = ix_on(t2, t5);
		let t7 = ld_u32(x0 as *const u8, t6, 1);
		let t8 = splat(9u32);
		let t9 = ceq_r(t7, t8);
		t3 = bsl_r(t2, t9, t3);
	}
	let mut t10 = Z2;
	let t11 = live & t3;
	let t12 = live & !t3;
	{
		t10 = bsl_r(t11, x2, t10);
	}
	{
		t10 = bsl_r(t12, t0, t10);
	}
	res = t10;
	return res;
}

/// `wv_given`.
pub(super) unsafe fn i9e906fb89f170cbf(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: *const u8, x2: R<2>) -> R<2> {
	let mut x6: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x7, mut x8] = [Z2; 5];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 120);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 120);
	let t5 = id903ea0259d66032(l, lid0, live, t4, x2);
	x3 = i1a46d011370c78c3(l, lid0, live, t2, t5);
	let t6 = splat(4294967295u32);
	let t7 = ceq_r(x3, t6);
	let t8 = live & !t7;
	let mut t9: R<2> = t7;
	if any(&t8) {
		let t10 = ix_on(t8, t0);
		let t11 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t10, 120);
		let t12 = ix_on(t8, t0);
		let t13 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t12, 120);
		let t14 = ix_on(t8, t0);
		let t15 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t14, 120);
		let t16: R<2>;
		let t17 = bits(&t8);
		if t17.count_ones() <= 2 {
			let t18 = words4(t13);
			let t19 = words2(t15);
			let mut t20 = [0u32; 8];
			let mut t21 = t17;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), ((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j], 1u32);
				t20[j] = t22;
			}
			t16 = regs2(t20);
		} else {
			let t23 = splat(1u32);
			t16 = i3440cf059c1b5924(l, lid0, t8, t13, t15, t23);
		}
		let t24: R<2> = lo(t16);
		let t25 = t11 + cat_w(t24, Z2);
		let t26 = lda_u32(t25, t8);
		let t27 = splat(8u32);
		let t28 = t27 * t26;
		let t29 = Z2;
		let t30 = t28 + t29;
		let t31 = splat(4u32);
		let t32 = t31 * t30;
		let t33 = splat(480u32);
		let t34 = t33 + t32;
		let t35 = ix_on(t8, t34);
		let t36 = ld_u32(x1 as *const u8, t35, 1);
		let t37 = cne_r(t36, x3);
		t9 = bsl_r(t8, t37, t9);
	}
	let t38 = live & !t9;
	let mut t39: R<2> = t9;
	if any(&t38) {
		let t40 = ix_on(t38, t0);
		let t41 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t40, 120);
		let t42 = ix_on(t38, t0);
		let t43 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t42, 120);
		let t44 = ix_on(t38, t0);
		let t45 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t44, 120);
		let t46: R<2>;
		let t47 = bits(&t38);
		if t47.count_ones() <= 2 {
			let t48 = words4(t43);
			let t49 = words2(t45);
			let mut t50 = [0u32; 8];
			let mut t51 = t47;
			while t51 != 0 {
				let j = t51.trailing_zeros() as usize;
				t51 &= t51 - 1;
				let t52 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), ((t48[8 + j] as u64) << 32 | t48[j] as u64) as usize as *const u8, t49[j], 1u32);
				t50[j] = t52;
			}
			t46 = regs2(t50);
		} else {
			let t53 = splat(1u32);
			t46 = i3440cf059c1b5924(l, lid0, t38, t43, t45, t53);
		}
		let t54: R<2> = lo(t46);
		let t55 = t41 + cat_w(t54, Z2);
		let t56 = lda_u32(t55, t38);
		let t57: R<2>;
		let t58 = bits(&t38);
		if t58.count_ones() <= 2 {
			let t59 = words2(t56);
			let mut t60 = [0u32; 8];
			let mut t61 = t58;
			while t61 != 0 {
				let j = t61.trailing_zeros() as usize;
				t61 &= t61 - 1;
				let t62: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
				let t63 = i2cc945b1e21eb147(l, lid0, splat(u32::MAX), t62, t59[j]);
				t60[j] = if t63 { u32::MAX } else { 0 };
			}
			t57 = regs2(t60);
		} else {
			t57 = i87979ca71af527ca(l, lid0, t38, x0b.wrapping_add(40u64 as usize), x0i, t56);
		}
		let t64 = !t57;
		t39 = bsl_r(t38, t64, t39);
	}
	let t65 = live & t39;
	{
		let t66 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t65, t66, res);
		live = live & !t65;
	}
	if any(&live) {
		let t67 = ix_on(live, t0);
		let t68 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t67, 120);
		let t69: R<2>;
		let t70 = bits(&live);
		if t70.count_ones() <= 2 {
			let t71 = words4(t68);
			let t72 = words2(x3);
			let mut t73 = [0u32; 8];
			let mut t74 = t70;
			while t74 != 0 {
				let j = t74.trailing_zeros() as usize;
				t74 &= t74 - 1;
				let t75 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t71[8 + j] as u64) << 32 | t71[j] as u64) as usize as *const u8, t72[j], 2u32);
				t73[j] = t75;
			}
			t69 = regs2(t73);
		} else {
			t69 = iac98e9ce7091c25a(l, lid0, live, t68, x3, 2u32);
		}
		x4 = t69;
		let t76 = ix_on(live, t0);
		let t77 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t76, 120);
		let t78 = ix_on(live, t0);
		let t79 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t78, 120);
		let t80 = ix_on(live, t0);
		let t81 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t80, 120);
		let t82: R<2>;
		let t83 = bits(&live);
		if t83.count_ones() <= 2 {
			let t84 = words4(t79);
			let t85 = words2(t81);
			let mut t86 = [0u32; 8];
			let mut t87 = t83;
			while t87 != 0 {
				let j = t87.trailing_zeros() as usize;
				t87 &= t87 - 1;
				let t88 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), ((t84[8 + j] as u64) << 32 | t84[j] as u64) as usize as *const u8, t85[j], 4u32);
				t86[j] = t88;
			}
			t82 = regs2(t86);
		} else {
			let t89 = splat(4u32);
			t82 = i3440cf059c1b5924(l, lid0, live, t79, t81, t89);
		}
		let t90: R<2> = lo(t82);
		let t91 = t77 + cat_w(t90, Z2);
		x5 = lda_u32(t91, live);
		let t92 = ceq_r(x4, t6);
		let t93 = live & t92;
		{
			let t94 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t93, t94, res);
			live = live & !t93;
		}
		if any(&live) {
			x6 = 0u32;
			let mut t95 = live;
			loop {
				let t96 = ix_on(t95, t0);
				let t97 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t96, 120);
				let t98: R<2>;
				let t99 = bits(&t95);
				if t99.count_ones() <= 2 {
					let t100 = words4(t97);
					let t101 = words2(x2);
					let mut t102 = [0u32; 8];
					let mut t103 = t99;
					while t103 != 0 {
						let j = t103.trailing_zeros() as usize;
						t103 &= t103 - 1;
						let t104 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), ((t100[8 + j] as u64) << 32 | t100[j] as u64) as usize as *const u8, t101[j]);
						t102[j] = t104;
					}
					t98 = regs2(t102);
				} else {
					t98 = icbe997ebadc373c4(l, lid0, t95, t97, x2);
				}
				let t105 = splat(x6);
				let t106 = clt_r(t105, t98);
				t95 = t95 & t106;
				if !any(&t95) { break; }
				let t107: R<2>;
				let t108 = bits(&t95);
				if t108.count_ones() <= 2 {
					let t109 = words2(x2);
					let mut t110 = [0u32; 8];
					let mut t111 = t108;
					while t111 != 0 {
						let j = t111.trailing_zeros() as usize;
						t111 &= t111 - 1;
						let t112 = i810d499c41928af9(l, lid0, splat(u32::MAX), t109[j], x6);
						t110[j] = t112;
					}
					t107 = regs2(t110);
				} else {
					let t113 = splat(x6);
					t107 = ia1359a0fdae0f49b(l, lid0, t95, x2, t113);
				}
				x7 = t107;
				let t114 = ix_on(t95, t0);
				let t115 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t114, 120);
				let t116: R<2> = lo(x7);
				let t117 = t115 + cat_w(t116, Z2);
				x8 = lda_u32(t117, t95);
				let t118 = splat(3u32);
				let t119 = ceq_r(x8, t118);
				let t120 = t95 & t119;
				let mut t121: R<2> = t119;
				if any(&t120) {
					let t122 = ix_on(t120, t0);
					let t123 = ld_u64(x0b as *const u8, t122, 120);
					let t124 = ix_on(t120, t0);
					let t125 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t124, 120);
					let t126 = splat(x6);
					let t127 = i4676da23e769e1d0(l, lid0, t120, t123, t125, x3, x4, x5, t126);
					let t128 = ix_on(t120, t0);
					let t129 = ld_u64(x0b as *const u8, t128, 120);
					let t130 = ix_on(t120, t0);
					let t131 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t130, 120);
					let t132 = ix_on(t120, t0);
					let t133 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t132, 120);
					let t134 = splat(4u32);
					let t135 = x7 + t134;
					let t136: R<2> = lo(t135);
					let t137 = t133 + cat_w(t136, Z2);
					let t138 = lda_u32(t137, t120);
					let t139: R<2> = R(core::array::from_fn(|r| vshlq_u32(t138[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
					let t140 = splat(255u32);
					let t141 = t139 & t140;
					let t142 = i4676da23e769e1d0(l, lid0, t120, t129, t131, x3, x4, x5, t141);
					let t143 = ne64(t127, t142);
					t121 = bsl_r(t120, t143, t121);
				}
				let t144 = t95 & t121;
				{
					let t145 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = bsl_r(t144, t145, res);
					live = live & !t144;
				}
				let t146 = t95 & live;
				if any(&t146) {
					let t147 = splat(4u32);
					let t148 = ceq_r(x8, t147);
					let t149 = splat(5u32);
					let t150 = ceq_r(x8, t149);
					let t151 = t148 | t150;
					let t152 = t146 & t151;
					let mut t153: R<2> = t151;
					if any(&t152) {
						let t154 = ix_on(t152, t0);
						let t155 = ld_u64(x0b as *const u8, t154, 120);
						let t156 = ix_on(t152, t0);
						let t157 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t156, 120);
						let t158 = splat(x6);
						let t159 = i4676da23e769e1d0(l, lid0, t152, t155, t157, x3, x4, x5, t158);
						let t160 = ix_on(t152, t0);
						let t161 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t160, 120);
						let t162: R<4>;
						let t163 = bits(&t152);
						if t163.count_ones() <= 2 {
							let t164 = words4(t161);
							let t165 = words2(x7);
							let mut t166 = [0u32; 16];
							let mut t167 = t163;
							while t167 != 0 {
								let j = t167.trailing_zeros() as usize;
								t167 &= t167 - 1;
								let t168 = i9c44fd97a340ad79(l, lid0, splat(u32::MAX), ((t164[8 + j] as u64) << 32 | t164[j] as u64) as usize as *const u8, t165[j]);
								let t169: u64 = t168 as u64;
								t166[j] = t169 as u32;
								t166[8 + j] = (t169 >> 32) as u32;
							}
							t162 = regs4(t166);
						} else {
							t162 = i4cd05dd80ba711de(l, lid0, t152, t161, x7);
						}
						let t170 = ne64(t159, t162);
						t153 = bsl_r(t152, t170, t153);
					}
					let t171 = t146 & t153;
					{
						let t172 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = bsl_r(t171, t172, res);
						live = live & !t171;
					}
				}
				let t173 = t95 & live;
				let t174 = x6;
				x6 = x6.wrapping_add(1u32);
				t95 = t95 & live;
			}
			if any(&live) {
				let t175 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(live, t175, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `k0_name`.
pub(super) unsafe fn i9ed6e7fc29cb6299(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32) -> R<2> {
	let mut x3: u32 = 0;
	let mut x4 = Z2;
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	let t0 = i5f254c85d9d175fc(l, lid0, splat(u32::MAX), x1);
	let t1 = ib316ba7b47acd3cf(l, lid0, splat(u32::MAX), x1, t0.wrapping_sub(31u32).wrapping_add(x2));
	let t2 = i701a0479915b7a21(l, lid0, splat(u32::MAX), t1.as_ptr());
	x4 = ib8a82b4c0c141550(l, lid0, splat(u32::MAX), x0, t1.as_ptr(), t2);
	let t3 = splat(4294967295u32);
	let t4 = ceq_r(x4, t3);
	let mut t5 = Z2;
	let t6 = !t4;
	{
		let t7 = Z2;
		t5 = bsl_r(t4, t7, t5);
	}
	{
		t5 = bsl_r(t6, x4, t5);
	}
	res = t5;
	return res;
}

/// `rl_n`.
#[inline]
pub(super) unsafe fn i9edaac871c6884e8(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(320u64);
	res = lda_u32(t0, live);
	return res;
}

/// `replace_rows_replace_inner`.
pub(super) unsafe fn i9f095f74b44a2752(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x15_0: u32 = 0;
	let mut x15_4: u32 = 0;
	let mut x15_8: u64 = 0;
	let mut x15_16: u32 = 0;
	let mut x15_20: u32 = 0;
	let mut x15_24: u32 = 0;
	let mut x15_28: u32 = 0;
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
	x15_0 = (arg2 as *const u32).read_unaligned();
	x15_4 = (arg2.wrapping_add(4) as *const u32).read_unaligned();
	x15_8 = (arg2.wrapping_add(8) as *const u64).read_unaligned();
	x15_16 = (arg2.wrapping_add(16) as *const u32).read_unaligned();
	x15_20 = (arg2.wrapping_add(20) as *const u32).read_unaligned();
	x15_24 = (arg2.wrapping_add(24) as *const u32).read_unaligned();
	x15_28 = (arg2.wrapping_add(28) as *const u32).read_unaligned();
	let mut t15 = [0u8; 32];
	(t15.as_mut_ptr().add(0) as *mut u32).write_unaligned(x15_0);
	(t15.as_mut_ptr().add(4) as *mut u32).write_unaligned(x15_4);
	(t15.as_mut_ptr().add(8) as *mut u64).write_unaligned(x15_8);
	(t15.as_mut_ptr().add(16) as *mut u32).write_unaligned(x15_16);
	(t15.as_mut_ptr().add(20) as *mut u32).write_unaligned(x15_20);
	(t15.as_mut_ptr().add(24) as *mut u32).write_unaligned(x15_24);
	(t15.as_mut_ptr().add(28) as *mut u32).write_unaligned(x15_28);
	let t16 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	i112909fbd6d6a272(l, lid0, arg0, t15.as_ptr(), t16.wrapping_add(x15_8 as usize), t17, x9, x10, arg8, arg8_x7);
}

