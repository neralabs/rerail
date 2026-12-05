//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `pl_fold`.
pub(super) unsafe fn i2ad5eeafb05dde87(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: u32) {
	let mut x11: u32 = 0;
	let mut x16: u32 = 0;
	let mut x22: u32 = 0;
	let mut x24: u32 = 0;
	let mut x30: u32 = 0;
	let mut x37: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x12, mut x15, mut x21, mut x23, mut x25, mut x26, mut x27, mut x28, mut x29, mut x36] = [Z2; 16];
	let [mut x13, mut x14, mut x17, mut x18, mut x19, mut x20, mut x31, mut x32, mut x33, mut x34, mut x35, mut x38, mut x39] = [Z4; 13];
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
	let t24 = live & !t23;
	let mut t25: R<2> = t23;
	if any(&t24) {
		let t26 = t11 * x9;
		let t27 = splat(2656u32);
		let t28 = t27 + t26;
		let t29 = splat(12u32);
		let t30 = t28 + t29;
		let t31 = ix_on(t24, t30);
		let t32 = ld_u32(x1 as *const u8, t31, 1);
		let t33 = cne_r(t32, t9);
		t25 = bsl_r(t24, t33, t25);
	}
	let t34 = live & t25;
	{
		live = live & !t34;
	}
	if any(&live) {
		let t35 = iota(x4);
		let t36 = i10a66d6e9c5b2552(l, lid0, live, x0, x1, x2, x3, t35, x6);
		let t37 = i400d7b5e9d4f446f(l, lid0, live, x3, x5, 0u32);
		x12 = ne64(t37, splat64(0u64));
		x13 = i400d7b5e9d4f446f(l, lid0, live, x3, x5, 1u32);
		x14 = splat64(0u64);
		let t38 = splat(48u32);
		x15 = x6 + t38;
		x16 = 0u32;
		let mut t39 = live;
		loop {
			let t40 = splat(x16);
			let t41 = clt_r(t40, x10);
			let t42 = splat(if x16 < 64u32 { u32::MAX } else { 0 });
			let t43 = t41 & t42;
			t39 = t39 & t43;
			if !any(&t39) { break; }
			let t44: R<4>;
			let t45 = bits(&t39);
			if t45.count_ones() <= 2 {
				let t46 = words2(x5);
				let mut t47 = [0u32; 16];
				let mut t48 = t45;
				while t48 != 0 {
					let j = t48.trailing_zeros() as usize;
					t48 &= t48 - 1;
					let t49 = i2d05040db15fc7f8(l, lid0, splat(u32::MAX), x3, t46[j], x16);
					let t50: u64 = t49;
					t47[j] = t50 as u32;
					t47[8 + j] = (t50 >> 32) as u32;
				}
				t44 = regs4(t47);
			} else {
				t44 = i400d7b5e9d4f446f(l, lid0, t39, x3, x5, x16);
			}
			x17 = t44;
			let t51 = splat(680u32);
			let t52 = x5 + t51;
			let t53 = splat(4u32.wrapping_mul(x16));
			let t54 = t52 + t53;
			let t55 = ix_on(t39, t54);
			let t56 = ld_u32(x3 as *const u8, t55, 1);
			x18 = cat_w(lo(t56), Z2);
			let t57 = lt64(splat64(0u64), x17);
			let t58 = t39 & t57;
			if any(&t58) {
				let t59 = x17 + x18;
				let t60: R<4>;
				let t61 = bits(&t58);
				if t61.count_ones() <= 2 {
					let t62 = words4(x14);
					let t63 = words4(t59);
					let mut t64 = [0u32; 16];
					let mut t65 = t61;
					while t65 != 0 {
						let j = t65.trailing_zeros() as usize;
						t65 &= t65 - 1;
						let t66 = i3945503ec1602e5e(l, lid0, splat(u32::MAX), (t62[8 + j] as u64) << 32 | t62[j] as u64, (t63[8 + j] as u64) << 32 | t63[j] as u64);
						let t67: u64 = t66;
						t64[j] = t67 as u32;
						t64[8 + j] = (t67 >> 32) as u32;
					}
					t60 = regs4(t64);
				} else {
					t60 = i439aef31cc1a78b9(l, lid0, t58, x14, t59);
				}
				x14 = bsl_w(t58, t60, x14);
				let t68 = x15 + t11;
				let t69 = ix_on(t58, t68);
				let t70 = ld_u32(x1 as *const u8, t69, 1);
				x19 = sx64(t70);
				let t71 = x15 + t14;
				let t72 = ix_on(t58, t71);
				let t73 = ld_u32(x1 as *const u8, t72, 1);
				x20 = sx64(t73);
				let t74 = splat(4294967295u32);
				x21 = t74;
				x22 = 0u32;
				let mut t75 = t58;
				loop {
					let t76 = iota(0u32);
					let t77 = ix_on(t75, t76);
					let t78 = ld_u32((t36.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t77, 64);
					let t79 = splat(x22);
					let t80 = clt_r(t79, t78);
					let t81 = ceq_r(x21, t74);
					let t82 = t80 & t81;
					t75 = t75 & t82;
					if !any(&t75) { break; }
					let t83 = ix_on(t75, t76);
					let t84 = ld_u64((t36.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t83, 64);
					let t85 = ix_on(t75, t76);
					let t86 = ld_u64((t36.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t85, 64);
					let t87 = splat(x22);
					x23 = if325b24a298b10d1(l, lid0, t75, x0, t84, t86, t87);
					let t88 = i1402d12c24b15e5d(l, lid0, t75, x0, x23);
					let t89 = eq64(t88, x19);
					let t90 = t75 & t89;
					let mut t91: R<2> = t89;
					if any(&t90) {
						let t92 = ic73746ec1e691f71(l, lid0, t90, x0, x23);
						let t93 = eq64(t92, x20);
						t91 = bsl_r(t90, t93, t91);
					}
					let t94 = t75 & t91;
					{
						let t95 = splat(x22);
						x21 = bsl_r(t94, t95, x21);
					}
					let t96 = t75 & live;
					let t97 = x22;
					x22 = x22.wrapping_add(1u32);
				}
				let t98 = cne_r(x21, t74);
				let t99 = t58 & t98;
				if any(&t99) {
					let t100: R<4>;
					let t101 = bits(&t99);
					if t101.count_ones() <= 2 {
						let t102 = words2(x5);
						let mut t103 = [0u32; 16];
						let mut t104 = t101;
						while t104 != 0 {
							let j = t104.trailing_zeros() as usize;
							t104 &= t104 - 1;
							let t105 = i2d05040db15fc7f8(l, lid0, splat(u32::MAX), x3, t102[j], x16.wrapping_add(1u32));
							let t106: u64 = t105;
							t103[j] = t106 as u32;
							t103[8 + j] = (t106 >> 32) as u32;
						}
						t100 = regs4(t103);
					} else {
						t100 = i400d7b5e9d4f446f(l, lid0, t99, x3, x5, x16.wrapping_add(1u32));
					}
					let t107: R<4>;
					let t108 = bits(&t99);
					if t108.count_ones() <= 2 {
						let t109 = words4(t100);
						let mut t110 = [0u32; 16];
						let mut t111 = t108;
						while t111 != 0 {
							let j = t111.trailing_zeros() as usize;
							t111 &= t111 - 1;
							let t112 = ie97479e23b5acb05(l, lid0, splat(u32::MAX), (t109[8 + j] as u64) << 32 | t109[j] as u64, 65536u64);
							let t113: u64 = t112;
							t110[j] = t113 as u32;
							t110[8 + j] = (t113 >> 32) as u32;
						}
						t107 = regs4(t110);
					} else {
						let t114 = splat64(65536u64);
						t107 = ifa48334e9f5ddb03(l, lid0, t99, t100, t114);
					}
					let (mut t115xl, mut t115xh, mut t115yl, mut t115yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
					vst1q_u32(t115xl.as_mut_ptr().add(0), t107[0]); vst1q_u32(t115xh.as_mut_ptr().add(0), t107[2]); vst1q_u32(t115yl.as_mut_ptr().add(0), x17[0]); vst1q_u32(t115yh.as_mut_ptr().add(0), x17[2]);
					vst1q_u32(t115xl.as_mut_ptr().add(4), t107[1]); vst1q_u32(t115xh.as_mut_ptr().add(4), t107[3]); vst1q_u32(t115yl.as_mut_ptr().add(4), x17[1]); vst1q_u32(t115yh.as_mut_ptr().add(4), x17[3]);
					for j in 0..8 { let q = (((t115xh[j] as u64) << 32 | t115xl[j] as u64) as u64).checked_div(((t115yh[j] as u64) << 32 | t115yl[j] as u64) as u64).unwrap_or(0) as u64; t115xl[j] = q as u32; t115xh[j] = (q >> 32) as u32; }
					let t116: R<2> = R([vld1q_u32(t115xl.as_ptr().add(0)), vld1q_u32(t115xl.as_ptr().add(4))]);
					let t117: R<2> = R([vld1q_u32(t115xh.as_ptr().add(0)), vld1q_u32(t115xh.as_ptr().add(4))]);
					let t118 = cat_w(t116, t117);
					let t119 = splat(936u32);
					let t120 = x5 + t119;
					let t121 = splat(8u32);
					let t122 = t121 * x21;
					let t123 = t120 + t122;
					let t124 = words2(t123);
					stj_u64(t99, t118, |j| (x3 as *mut u8).add(t124[j] as usize * 1));
					let t125 = splat(28u32);
					let t126 = x15 + t125;
					let t127 = ix_on(t99, t126);
					let t128 = ld_u32(x1 as *const u8, t127, 1);
					let t129 = splat(1448u32);
					let t130 = x5 + t129;
					let t131 = splat(4u32);
					let t132 = t131 * x21;
					let t133 = t130 + t132;
					let t134 = words2(t133);
					stj_u32(t99, t128, |j| (x3 as *mut u8).add(t134[j] as usize * 1));
				}
			}
			let t135 = splat(8u32);
			let t136 = x15 + t135;
			let t137 = ix_on(t39, t136);
			let t138 = ld_u32(x1 as *const u8, t137, 1);
			let t139 = splat(4u32);
			let t140 = t139 * t138;
			let t141 = t135 + t140;
			let t142 = t139 * t141;
			x15 = x15 + t142;
			let t143 = t39 & live;
			let t144 = x16;
			x16 = x16.wrapping_add(1u32);
		}
		x24 = 0u32;
		let mut t145 = live;
		loop {
			let t146 = splat(1u32);
			let t147 = x10 + t146;
			let t148 = splat(x24);
			let t149 = clt_r(t148, t147);
			let t150 = splat(if x24 < 64u32 { u32::MAX } else { 0 });
			let t151 = t149 & t150;
			t145 = t145 & t151;
			if !any(&t145) { break; }
			let t152 = splat(424u32);
			let t153 = x5 + t152;
			let t154 = splat(4u32.wrapping_mul(x24));
			let t155 = t153 + t154;
			let t156 = words2(t155);
			stj_u32(t145, t9, |j| (x3 as *mut u8).add(t156[j] as usize * 1));
			let t157 = splat(680u32);
			let t158 = x5 + t157;
			let t159 = splat(4u32.wrapping_mul(x24));
			let t160 = t158 + t159;
			let t161 = words2(t160);
			stj_u32(t145, t9, |j| (x3 as *mut u8).add(t161[j] as usize * 1));
			let t162 = t145 & live;
			let t163 = x24;
			x24 = x24.wrapping_add(1u32);
		}
		let t164 = live & x12;
		{
			let t165: R<2> = lo(x13);
			let t166 = splat(420u32);
			let t167 = x5 + t166;
			let t168 = words2(t167);
			stj_u32(t164, t165, |j| (x3 as *mut u8).add(t168[j] as usize * 1));
			let t169 = splat(408u32);
			let t170 = x5 + t169;
			let t171 = words2(t170);
			stj_u64(t164, x14, |j| (x3 as *mut u8).add(t171[j] as usize * 1));
		}
		let t172 = x5 + t11;
		let t173 = ix_on(live, t172);
		x25 = ld_u32(x3 as *const u8, t173, 1);
		x26 = t9;
		let t174 = ceq_r(x25, t9);
		let t175 = live & t174;
		if any(&t175) {
			x27 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			let t176 = splat(4294967295u32);
			let t177 = cne_r(x7, t176);
			let t178 = t175 & t177;
			if any(&t178) {
				let t179 = t36.as_ptr() as *const u8;
				let t180 = i3cdf81c9aecb5cb3(l, lid0, t178, x0, t179, 0u32, x7, &mut x28, &mut x29);
				let t181 = cne_r(t180, t176);
				let t182 = cne_r(x29, t176);
				let t183 = t181 & t182;
				let t184 = cne_r(x29, x28);
				let t185 = t183 & t184;
				x27 = bsl_r(t178, t185, x27);
			}
			x30 = 0u32;
			let mut t186 = t175;
			loop {
				let t187 = iota(0u32);
				let t188 = ix_on(t186, t187);
				let t189 = ld_u32((t36.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t188, 64);
				let t190 = splat(x30);
				let t191 = clt_r(t190, t189);
				let t192 = !x27;
				let t193 = t191 & t192;
				t186 = t186 & t193;
				if !any(&t186) { break; }
				let t194 = splat(x30);
				let t195 = cne_r(t194, x7);
				let t196 = t186 & t195;
				let mut t197: R<2> = t195;
				if any(&t196) {
					let t198 = splat(x30);
					let t199 = ibd539d20589d16cd(l, lid0, t196, x0, t36.as_ptr() as *const u8, 0u32, t198);
					t197 = bsl_r(t196, t199, t197);
				}
				let t200 = t186 & t197;
				let mut t201: R<2> = t197;
				if any(&t200) {
					let t202 = ica0140d5e2ba4ab7(l, lid0, t200, x0, t36.as_ptr() as *const u8, 0u32, x30);
					let t203 = lt64(splat64(0u64), t202);
					t201 = bsl_r(t200, t203, t201);
				}
				x27 = bsl_r(t186, t201, x27);
				let t204 = t186 & live;
				let t205 = x30;
				x30 = x30.wrapping_add(1u32);
			}
			let t206 = t175 & x27;
			{
				let t207 = splat(1u32);
				x26 = bsl_r(t206, t207, x26);
			}
		}
		let t208 = live & !t174;
		if any(&t208) {
			let t209 = splat(4u32);
			let t210 = cne_r(x25, t209);
			let t211 = t208 & t210;
			if any(&t211) {
				let t212 = splat(408u32);
				let t213 = x5 + t212;
				let t214 = ix_on(t211, t213);
				x31 = ld_u64(x3 as *const u8, t214, 1);
				let t215 = x5 + t9;
				let t216 = ix_on(t211, t215);
				x32 = ld_u64(x3 as *const u8, t216, 1);
				let t217 = splat(420u32);
				let t218 = x5 + t217;
				let t219 = ix_on(t211, t218);
				let t220 = ld_u32(x3 as *const u8, t219, 1);
				x33 = cat_w(lo(t220), Z2);
				let t221 = lt64(splat64(1u64), x33);
				let mut t222 = Z4;
				let t223 = t211 & t221;
				let t224 = t211 & !t221;
				{
					t222 = bsl_w(t223, x33, t222);
				}
				{
					let t225 = splat64(1u64);
					t222 = bsl_w(t224, t225, t222);
				}
				let t226: R<4>;
				let t227 = bits(&t211);
				if t227.count_ones() <= 2 {
					let t228 = words4(x32);
					let t229 = words4(t222);
					let mut t230 = [0u32; 16];
					let mut t231 = t227;
					while t231 != 0 {
						let j = t231.trailing_zeros() as usize;
						t231 &= t231 - 1;
						let t232 = ie97479e23b5acb05(l, lid0, splat(u32::MAX), (t228[8 + j] as u64) << 32 | t228[j] as u64, (t229[8 + j] as u64) << 32 | t229[j] as u64);
						let t233: u64 = t232;
						t230[j] = t233 as u32;
						t230[8 + j] = (t233 >> 32) as u32;
					}
					t226 = regs4(t230);
				} else {
					t226 = ifa48334e9f5ddb03(l, lid0, t211, x32, t222);
				}
				x34 = t226;
				let t234 = lt64(splat64(1u64), x31);
				let mut t235 = Z4;
				let t236 = t211 & t234;
				let t237 = t211 & !t234;
				{
					t235 = bsl_w(t236, x31, t235);
				}
				{
					let t238 = splat64(1u64);
					t235 = bsl_w(t237, t238, t235);
				}
				x35 = t235;
				x36 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x37 = 0u32;
				let mut t239 = t211;
				loop {
					let t240 = iota(0u32);
					let t241 = ix_on(t239, t240);
					let t242 = ld_u32((t36.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t241, 64);
					let t243 = splat(x37);
					let t244 = clt_r(t243, t242);
					t239 = t239 & t244;
					if !any(&t239) { break; }
					let mut t245 = Z2;
					let t246 = splat(x37);
					let t247 = ibd539d20589d16cd(l, lid0, t239, x0, t36.as_ptr() as *const u8, 0u32, t246);
					let t248 = !t247;
					let t249 = t239 & t248;
					if any(&t249) {
						t245 = t245 | t249;
					}
					let t250: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t239[r], live[r]), t245[r])));
					if any(&t250) {
						let t251 = splat(152u32);
						let t252 = x5 + t251;
						let t253 = splat(4u32.wrapping_mul(x37));
						let t254 = t252 + t253;
						let t255 = ix_on(t250, t254);
						let t256 = ld_u32(x3 as *const u8, t255, 1);
						x38 = cat_w(lo(t256), Z2);
						x39 = ica0140d5e2ba4ab7(l, lid0, t250, x0, t36.as_ptr() as *const u8, 0u32, x37);
						let t257 = lt64(splat64(0u64), x38);
						let t258 = lt64(x38, x39);
						let t259 = t257 & t258;
						let t260 = t250 & t259;
						{
							let t261: R<4>;
							let t262 = bits(&t260);
							if t262.count_ones() <= 2 {
								let t263 = words4(x35);
								let t264 = words4(x39);
								let mut t265 = [0u32; 16];
								let mut t266 = t262;
								while t266 != 0 {
									let j = t266.trailing_zeros() as usize;
									t266 &= t266 - 1;
									let t267 = ie97479e23b5acb05(l, lid0, splat(u32::MAX), (t263[8 + j] as u64) << 32 | t263[j] as u64, (t264[8 + j] as u64) << 32 | t264[j] as u64);
									let t268: u64 = t267;
									t265[j] = t268 as u32;
									t265[8 + j] = (t268 >> 32) as u32;
								}
								t261 = regs4(t265);
							} else {
								t261 = ifa48334e9f5ddb03(l, lid0, t260, x35, x39);
							}
							let (mut t269xl, mut t269xh, mut t269yl, mut t269yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
							vst1q_u32(t269xl.as_mut_ptr().add(0), t261[0]); vst1q_u32(t269xh.as_mut_ptr().add(0), t261[2]); vst1q_u32(t269yl.as_mut_ptr().add(0), x38[0]); vst1q_u32(t269yh.as_mut_ptr().add(0), x38[2]);
							vst1q_u32(t269xl.as_mut_ptr().add(4), t261[1]); vst1q_u32(t269xh.as_mut_ptr().add(4), t261[3]); vst1q_u32(t269yl.as_mut_ptr().add(4), x38[1]); vst1q_u32(t269yh.as_mut_ptr().add(4), x38[3]);
							for j in 0..8 { let q = (((t269xh[j] as u64) << 32 | t269xl[j] as u64) as u64).checked_div(((t269yh[j] as u64) << 32 | t269yl[j] as u64) as u64).unwrap_or(0) as u64; t269xl[j] = q as u32; t269xh[j] = (q >> 32) as u32; }
							let t270: R<2> = R([vld1q_u32(t269xl.as_ptr().add(0)), vld1q_u32(t269xl.as_ptr().add(4))]);
							let t271: R<2> = R([vld1q_u32(t269xh.as_ptr().add(0)), vld1q_u32(t269xh.as_ptr().add(4))]);
							let t272 = cat_w(t270, t271);
							x35 = bsl_w(t260, t272, x35);
						}
						let t273 = eq64(x31, splat64(0u64));
						let t274 = t250 & t273;
						let mut t275: R<2> = t273;
						if any(&t274) {
							let t276 = splat(88u32);
							let t277 = x5 + t276;
							let t278 = splat(x37);
							let t279 = t277 + t278;
							let t280 = ix_on(t274, t279);
							let t281 = ld_u8(x3 as *const u8, t280, 1);
							let t282 = cne_r(t281, t9);
							t275 = bsl_r(t274, t282, t275);
						}
						let t283 = lt64(splat64(1u64), x38);
						let mut t284 = Z4;
						let t285 = t250 & t283;
						let t286 = t250 & !t283;
						{
							t284 = bsl_w(t285, x38, t284);
						}
						{
							let t287 = splat64(1u64);
							t284 = bsl_w(t286, t287, t284);
						}
						let t288 = splat64(2u64) * t284;
						let t289 = ge64(x39, t288);
						let t290 = t275 & t289;
						let t291 = t250 & t290;
						{
							let t292 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
							x36 = bsl_r(t291, t292, x36);
						}
					}
					let t293 = t239 & live;
					let t294 = x37;
					x37 = x37.wrapping_add(1u32);
				}
				let t295 = t211 & x12;
				let mut t296: R<2> = x12;
				if any(&t295) {
					let t297 = lt64(x34, splat64(250u64));
					let t298 = ge64(x31, splat64(250u64));
					let t299 = t297 & t298;
					let t300 = t295 & !t299;
					let mut t301: R<2> = t299;
					if any(&t300) {
						let t302: R<4>;
						let t303 = bits(&t300);
						if t303.count_ones() <= 2 {
							let t304 = words4(x34);
							let mut t305 = [0u32; 16];
							let mut t306 = t303;
							while t306 != 0 {
								let j = t306.trailing_zeros() as usize;
								t306 &= t306 - 1;
								let t307 = ie97479e23b5acb05(l, lid0, splat(u32::MAX), 8u64, (t304[8 + j] as u64) << 32 | t304[j] as u64);
								let t308: u64 = t307;
								t305[j] = t308 as u32;
								t305[8 + j] = (t308 >> 32) as u32;
							}
							t302 = regs4(t305);
						} else {
							let t309 = splat64(8u64);
							t302 = ifa48334e9f5ddb03(l, lid0, t300, t309, x34);
						}
						let t310 = lt64(t302, x31);
						t301 = bsl_r(t300, t310, t301);
					}
					t296 = bsl_r(t295, t301, t296);
				}
				let t311 = t211 & t296;
				{
					let t312 = splat(2u32);
					x26 = bsl_r(t311, t312, x26);
				}
				let t313 = t211 & !t296;
				{
					let t314 = ge64(x35, splat64(250u64));
					let t315 = t314 | x36;
					let t316 = t313 & t315;
					{
						let t317 = splat(1u32);
						x26 = bsl_r(t316, t317, x26);
					}
				}
			}
		}
		let t318 = x5 + t7;
		let t319 = words2(t318);
		stj_u32(live, x26, |j| (x3 as *mut u8).add(t319[j] as usize * 1));
	}
}

/// `rx_feed`.
pub(super) unsafe fn i2ad7501503f92ea6(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: *const u8) {
	let mut x3: u32 = 0;
	let mut live = splat(u32::MAX);
	x3 = (x0.wrapping_add(40usize) as *const u32).read_unaligned();
	if ((x3) == (0u32)) {
		i6a0881c79fbede19(l, lid0, x0, x1);
	} else {
		if ((x3) == (1u32)) {
			(x0.wrapping_add(40usize) as *mut u32).write_unaligned(0u32);
		} else {
			let mut t0: bool = x3 == 2u32;
			if t0 {
				t0 = x1 == 63u32;
			}
			if t0 {
				(x0.wrapping_add(40usize) as *mut u32).write_unaligned(3u32);
			} else {
				let mut t1: bool = x3 == 3u32;
				if t1 {
					t1 = x1 == 80u32;
				}
				if t1 {
					(x0.wrapping_add(40usize) as *mut u32).write_unaligned(4u32);
				} else {
					let mut t2: bool = x3 == 3u32;
					if !t2 {
						t2 = x3 == 4u32;
					}
					let mut t3: bool = t2;
					if t3 {
						t3 = x1 == 60u32;
					}
					if t3 {
						(x0.wrapping_add(40usize) as *mut u32).write_unaligned(5u32);
					} else {
						let mut t4: bool = x3 == 2u32;
						if !t4 {
							t4 = x3 == 3u32;
						}
						let mut t5: bool = t4;
						if !t5 {
							t5 = x3 == 4u32;
						}
						if t5 {
							i6a0881c79fbede19(l, lid0, x0, x1);
						} else {
							let mut t6: bool = x3 == 5u32;
							if t6 {
								let mut t7: bool = x1 == 61u32;
								if !t7 {
									t7 = x1 == 33u32;
								}
								let mut t8: bool = t7;
								if !t8 {
									t8 = x1 == 62u32;
								}
								t6 = t8;
							}
							if t6 {
								(x0.wrapping_add(40usize) as *mut u32).write_unaligned(0u32);
							} else {
								if ((x3) == (5u32)) {
									(x0.wrapping_add(40usize) as *mut u32).write_unaligned(6u32);
									let t9 = i1f71eeb1ac36348e(l, lid0, splat(u32::MAX), x2);
									if true { core::ptr::copy(t9.as_ptr(), x0 as *mut u8, 40); }
									(x0.wrapping_add(56usize) as *mut bool).write_unaligned(1i32 != 0);
									i4bf41a754585f185(l, lid0, x0, x1);
								} else {
									let mut t10: bool = x3 == 6u32;
									if t10 {
										t10 = x1 == 62u32;
									}
									if t10 {
										let mut t11: bool = (x0.wrapping_add(56usize) as *const bool).read_unaligned();
										if t11 {
											let t12 = i3f8c6069bb6b026a(l, lid0, x0);
											t11 = t12 == (-1i32);
										}
										let mut t13: bool = t11;
										if t13 {
											t13 = (x0.wrapping_add(52usize) as *const u32).read_unaligned() == 4294967295u32;
										}
										if t13 {
											(x0.wrapping_add(52usize) as *mut u32).write_unaligned((x0.wrapping_add(48usize) as *const u32).read_unaligned());
										}
										let t14 = (x0.wrapping_add(48usize) as *const u32).read_unaligned();
										(x0.wrapping_add(48usize) as *mut u32).write_unaligned((x0.wrapping_add(48usize) as *const u32).read_unaligned().wrapping_add(1u32));
										(x0.wrapping_add(40usize) as *mut u32).write_unaligned(0u32);
									} else {
										if ((x3) == (6u32)) {
											i4bf41a754585f185(l, lid0, x0, x1);
										} else {
											let mut t15: bool = x3 == 7u32;
											if t15 {
												t15 = x1 == 94u32;
											}
											if t15 {
												(x0.wrapping_add(40usize) as *mut u32).write_unaligned(8u32);
											} else {
												let mut t16: bool = x3 == 7u32;
												if !t16 {
													t16 = x3 == 8u32;
												}
												let mut t17: bool = t16;
												if t17 {
													t17 = x1 == 93u32;
												}
												if t17 {
													(x0.wrapping_add(40usize) as *mut u32).write_unaligned(9u32);
												} else {
													if ((x3) == (10u32)) {
														(x0.wrapping_add(40usize) as *mut u32).write_unaligned(9u32);
													} else {
														i2b3e70f01b67af6f(l, lid0, x0, x1);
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
			}
		}
	}
}

/// `wv_map_entry`.
pub(super) unsafe fn i2b1a20cf33bd7f27(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2b: *const u8, x2i: u32, x3: R<2>, x4: &mut [R<4>; 16], x5: R<2>) -> R<2> {
	let mut x9: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x10] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x2b.wrapping_add(8u64 as usize) as *const u8, t1, 120);
	let t3 = t2 + splat64(360u64);
	x6 = lda_u32(t3, live);
	let t4 = Z2;
	let t5 = ceq_r(x6, t4);
	let t6 = live & t5;
	{
		res = bsl_r(t6, t4, res);
		live = live & !t6;
	}
	if any(&live) {
		let t7 = splat(1u32);
		x7 = x6 - t7;
		let t8 = i564e14d94ddf54b0(l, lid0, live, x3, &mut (*x4), x5);
		x8 = t8 & x7;
		x9 = 0u32;
		let mut t9 = live;
		loop {
			let t10 = splat(x9);
			let t11 = cle_r(t10, x7);
			t9 = t9 & t11;
			if !any(&t9) { break; }
			let t12 = ix_on(t9, t0);
			let t13 = ld_u64(x2b.wrapping_add(16u64 as usize) as *const u8, t12, 120);
			let t14 = splat(4u32);
			let t15 = t14 * x8;
			let t16 = splat(328u32);
			let t17 = t16 + t15;
			let t18: R<2> = lo(t17);
			let t19 = t13 + cat_w(t18, Z2);
			x10 = lda_u32(t19, t9);
			let t20 = ceq_r(x10, t4);
			let t21 = t9 & t20;
			{
				res = bsl_r(t21, t4, res);
				live = live & !t21;
			}
			let t22 = t9 & live;
			if any(&t22) {
				let t23: R<2> = R(core::array::from_fn(|r| vshlq_u32(x10[r], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))));
				let t24 = splat(7u32);
				let t25 = t23 & t24;
				let t26 = ceq_r(t25, x3);
				let t27 = t22 & t26;
				let mut t28: R<2> = t26;
				if any(&t27) {
					let t29 = i66effe41d0e14d5b(l, lid0, t27, x0, x1, x2b, x2i, x3, x10, &mut (*x4), x5);
					t28 = bsl_r(t27, t29, t28);
				}
				let t30 = t22 & t28;
				{
					res = bsl_r(t30, x10, res);
					live = live & !t30;
				}
				let t31 = t22 & live;
				if any(&t31) {
					let t32 = x8 + t7;
					x8 = t32 & x7;
				}
			}
			let t33 = t9 & live;
			let t34 = x9;
			x9 = x9.wrapping_add(1u32);
			t9 = t9 & live;
		}
		if any(&live) {
			res = bsl_r(live, t4, res);
			live = live & !live;
		}
	}
	res
}

/// `merge_segments_items_inner`.
pub(super) unsafe fn i2b1d45c1c303abac(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i9926024b50c65ad2(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i9926024b50c65ad2(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `shape_ix_n`.
pub(super) unsafe fn i2b3d2f33c87cdced(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(16u32);
	let t1 = x1 * t0;
	let t2 = splat(64u32);
	let t3 = t2 + t1;
	let t4 = splat(4u32);
	let t5 = t3 + t4;
	let t6: R<2> = lo(t5);
	let t7 = x0 + cat_w(t6, Z2);
	res = lda_u32(t7, live);
	return res;
}

/// `rx_class`.
pub(super) unsafe fn i2b3e70f01b67af6f(l: &Launch, lid0: u32, x0: *const u8, x1: u32) {
	let mut live = splat(u32::MAX);
	if ((x1) == (92u32)) {
		(x0.wrapping_add(40usize) as *mut u32).write_unaligned(10u32);
	} else {
		if ((x1) == (91u32)) {
			let t0 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
			(x0.wrapping_add(44usize) as *mut u32).write_unaligned((x0.wrapping_add(44usize) as *const u32).read_unaligned().wrapping_add(1u32));
			(x0.wrapping_add(40usize) as *mut u32).write_unaligned(7u32);
		} else {
			if ((x1) == (93u32)) {
				let t1 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
				(x0.wrapping_add(44usize) as *mut u32).write_unaligned((x0.wrapping_add(44usize) as *const u32).read_unaligned().wrapping_sub(1u32));
				let t2: u32;
				if (((x0.wrapping_add(44usize) as *const u32).read_unaligned()) == (0u32)) {
					t2 = 0u32;
				} else {
					t2 = 9u32;
				}
				(x0.wrapping_add(40usize) as *mut u32).write_unaligned(t2);
			} else {
				(x0.wrapping_add(40usize) as *mut u32).write_unaligned(9u32);
			}
		}
	}
}

/// `ch_round_chain`.
pub(super) unsafe fn i2b3ed8e9dfef4b3d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> bool {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x4 = (x0.wrapping_add((x3.wrapping_add(48u32).wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
	x5 = (x0.wrapping_add((x3.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
	let mut t0: bool = x4 == x5;
	if !t0 {
		t0 = ia549bbf2f0fab0a0(l, lid0, live, x0, x1, x2, x4, x5);
	}
	res = t0;
	return res;
}

/// `wave_semi_scan_items_inner`.
pub(super) unsafe fn i2b4432602ca52f2b(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i96726926152eab0b(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i96726926152eab0b(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `merge_xpasses_inner`.
pub(super) unsafe fn i2b65d0639b466da1(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = i57a1c2a52ee79454(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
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
			i832fdd1f772c19af(l, lid0, t48, t50.as_ptr() as *const u8, 0u32, t52, 32u32, t54, t56, t58, t72, t73);
		}
	}
}

/// `wv_xval`.
pub(super) unsafe fn i2b68f9dc0741a3a9(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 120);
	let t3: R<2> = lo(x1);
	let t4 = t2 + cat_w(t3, Z2);
	let t5 = lda_u32(t4, live);
	let t6 = splat(2u32);
	let t7 = ceq_r(t5, t6);
	let mut t8 = Z4;
	let t9 = live & t7;
	let t10 = live & !t7;
	if any(&t9) {
		let t11 = ix_on(t9, t0);
		let t12 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t11, 120);
		let t13 = splat(4u32);
		let t14 = x1 + t13;
		let t15: R<2> = lo(t14);
		let t16 = t12 + cat_w(t15, Z2);
		let t17 = lda_u32(t16, t9);
		let t18 = i31271f9e75847e68(l, lid0, t9, x0b, x0i, t17);
		t8 = bsl_w(t9, t18, t8);
	}
	if any(&t10) {
		let t19 = ix_on(t10, t0);
		let t20 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t19, 120);
		let t21: R<4>;
		let t22 = bits(&t10);
		if t22.count_ones() <= 2 {
			let t23 = words4(t20);
			let t24 = words2(x1);
			let mut t25 = [0u32; 16];
			let mut t26 = t22;
			while t26 != 0 {
				let j = t26.trailing_zeros() as usize;
				t26 &= t26 - 1;
				let t27 = i9c44fd97a340ad79(l, lid0, splat(u32::MAX), ((t23[8 + j] as u64) << 32 | t23[j] as u64) as usize as *const u8, t24[j]);
				let t28: u64 = t27 as u64;
				t25[j] = t28 as u32;
				t25[8 + j] = (t28 >> 32) as u32;
			}
			t21 = regs4(t25);
		} else {
			t21 = i4cd05dd80ba711de(l, lid0, t10, t20, x1);
		}
		t8 = bsl_w(t10, t21, t8);
	}
	res = t8;
	return res;
}

/// `rl_find`.
pub(super) unsafe fn i2b9699e1792e407b(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> R<2> {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	if ((x1) == (0u32)) {
		res = splat(4294967295u32);
		return res;
	}
	x2 = 0u32;
	let mut t0 = live;
	loop {
		let t1: R<2>;
		let t2 = bits(&t0);
		if t2.count_ones() <= 2 {
			let mut t3 = [0u32; 8];
			let mut t4 = t2;
			while t4 != 0 {
				let j = t4.trailing_zeros() as usize;
				t4 &= t4 - 1;
				let t5 = i5970ec8cf571d498(l, lid0, splat(u32::MAX), x0);
				t3[j] = t5;
			}
			t1 = regs2(t3);
		} else {
			let t6 = i5970ec8cf571d498(l, lid0, t0, x0);
			t1 = splat(t6);
		}
		let t7 = splat(x2);
		let t8 = clt_r(t7, t1);
		t0 = t0 & t8;
		if !any(&t0) { break; }
		let t9: R<2>;
		let t10 = bits(&t0);
		if t10.count_ones() <= 2 {
			let mut t11 = [0u32; 8];
			let mut t12 = t10;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x0, x2, 0u32);
				t11[j] = t13;
			}
			t9 = regs2(t11);
		} else {
			let t14 = i4e5e03d51a50f3d7(l, lid0, t0, x0, x2, 0u32);
			t9 = splat(t14);
		}
		let t15 = splat(x1);
		let t16 = ceq_r(t9, t15);
		let t17 = t0 & t16;
		{
			let t18 = splat(x2);
			res = bsl_r(t17, t18, res);
			live = live & !t17;
		}
		let t19 = t0 & live;
		let t20 = x2;
		x2 = x2.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t21 = splat(4294967295u32);
		res = bsl_r(live, t21, res);
		live = live & !live;
	}
	res
}

/// `wave_retract_header_inner`.
pub(super) unsafe fn i2bceb49692244436(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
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
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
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
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((0u32) as u32)) & (1u32))) != 0) {
			let t11 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x11 = (t11.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul((arg2.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_mul(8u32).wrapping_add(0u32)));
			x12 = 0u32;
			loop {
				if !(x12 < 32u32) { break; }
				let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				(t13.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x12)) as u64) as usize) as *mut u32).write_unaligned((t12.wrapping_add((x11.wrapping_add(4u32.wrapping_mul(x12)) as u64) as usize) as *const u32).read_unaligned());
				let t14 = x12;
				x12 = x12.wrapping_add(1u32);
			}
			let t15 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t16 = idfa1a83c27d7ed48(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i5c7cd7c2f9ad3af6(l, lid0, live, t15, (t16.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((1u32) as u32)) & (1u32))) != 0) {
			let t17 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x13 = (t17.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul((arg2.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_mul(8u32).wrapping_add(1u32)));
			x14 = 0u32;
			loop {
				if !(x14 < 32u32) { break; }
				let t18 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t19 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				(t19.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x14)) as u64) as usize) as *mut u32).write_unaligned((t18.wrapping_add((x13.wrapping_add(4u32.wrapping_mul(x14)) as u64) as usize) as *const u32).read_unaligned());
				let t20 = x14;
				x14 = x14.wrapping_add(1u32);
			}
			let t21 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t22 = idfa1a83c27d7ed48(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i5c7cd7c2f9ad3af6(l, lid0, live, t21, (t22.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((2u32) as u32)) & (1u32))) != 0) {
			let t23 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x15 = (t23.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul((arg2.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_mul(8u32).wrapping_add(2u32)));
			x16 = 0u32;
			loop {
				if !(x16 < 32u32) { break; }
				let t24 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t25 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				(t25.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x16)) as u64) as usize) as *mut u32).write_unaligned((t24.wrapping_add((x15.wrapping_add(4u32.wrapping_mul(x16)) as u64) as usize) as *const u32).read_unaligned());
				let t26 = x16;
				x16 = x16.wrapping_add(1u32);
			}
			let t27 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t28 = idfa1a83c27d7ed48(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i5c7cd7c2f9ad3af6(l, lid0, live, t27, (t28.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((3u32) as u32)) & (1u32))) != 0) {
			let t29 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x17 = (t29.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul((arg2.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_mul(8u32).wrapping_add(3u32)));
			x18 = 0u32;
			loop {
				if !(x18 < 32u32) { break; }
				let t30 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t31 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				(t31.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x18)) as u64) as usize) as *mut u32).write_unaligned((t30.wrapping_add((x17.wrapping_add(4u32.wrapping_mul(x18)) as u64) as usize) as *const u32).read_unaligned());
				let t32 = x18;
				x18 = x18.wrapping_add(1u32);
			}
			let t33 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t34 = idfa1a83c27d7ed48(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i5c7cd7c2f9ad3af6(l, lid0, live, t33, (t34.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((4u32) as u32)) & (1u32))) != 0) {
			let t35 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x19 = (t35.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul((arg2.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_mul(8u32).wrapping_add(4u32)));
			x20 = 0u32;
			loop {
				if !(x20 < 32u32) { break; }
				let t36 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t37 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				(t37.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x20)) as u64) as usize) as *mut u32).write_unaligned((t36.wrapping_add((x19.wrapping_add(4u32.wrapping_mul(x20)) as u64) as usize) as *const u32).read_unaligned());
				let t38 = x20;
				x20 = x20.wrapping_add(1u32);
			}
			let t39 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t40 = idfa1a83c27d7ed48(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i5c7cd7c2f9ad3af6(l, lid0, live, t39, (t40.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((5u32) as u32)) & (1u32))) != 0) {
			let t41 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x21 = (t41.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul((arg2.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_mul(8u32).wrapping_add(5u32)));
			x22 = 0u32;
			loop {
				if !(x22 < 32u32) { break; }
				let t42 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t43 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				(t43.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x22)) as u64) as usize) as *mut u32).write_unaligned((t42.wrapping_add((x21.wrapping_add(4u32.wrapping_mul(x22)) as u64) as usize) as *const u32).read_unaligned());
				let t44 = x22;
				x22 = x22.wrapping_add(1u32);
			}
			let t45 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t46 = idfa1a83c27d7ed48(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i5c7cd7c2f9ad3af6(l, lid0, live, t45, (t46.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((6u32) as u32)) & (1u32))) != 0) {
			let t47 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x23 = (t47.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul((arg2.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_mul(8u32).wrapping_add(6u32)));
			x24 = 0u32;
			loop {
				if !(x24 < 32u32) { break; }
				let t48 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t49 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				(t49.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x24)) as u64) as usize) as *mut u32).write_unaligned((t48.wrapping_add((x23.wrapping_add(4u32.wrapping_mul(x24)) as u64) as usize) as *const u32).read_unaligned());
				let t50 = x24;
				x24 = x24.wrapping_add(1u32);
			}
			let t51 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t52 = idfa1a83c27d7ed48(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i5c7cd7c2f9ad3af6(l, lid0, live, t51, (t52.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((7u32) as u32)) & (1u32))) != 0) {
			let t53 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x25 = (t53.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul((arg2.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_mul(8u32).wrapping_add(7u32)));
			x26 = 0u32;
			loop {
				if !(x26 < 32u32) { break; }
				let t54 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t55 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				(t55.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x26)) as u64) as usize) as *mut u32).write_unaligned((t54.wrapping_add((x25.wrapping_add(4u32.wrapping_mul(x26)) as u64) as usize) as *const u32).read_unaligned());
				let t56 = x26;
				x26 = x26.wrapping_add(1u32);
			}
			let t57 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t58 = idfa1a83c27d7ed48(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i5c7cd7c2f9ad3af6(l, lid0, live, t57, (t58.wrapping_add(24usize) as *const u64).read_unaligned());
		}
	}
}

/// `enc_end_field`.
pub(super) unsafe fn i2bdf7f99cbf00074(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: u32, x2: u32) -> u32 {
	let mut x3: u64 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x3 = (x0 as u64).wrapping_mul(64u64).wrapping_add(63u64).checked_div(x1 as u64).unwrap_or(0).wrapping_add(1u64);
	let t0: u32;
	if ((x3) < (((x2) as u64))) {
		t0 = x3 as u32;
	} else {
		t0 = x2;
	}
	res = t0;
	return res;
}

/// `src_diff`.
pub(super) unsafe fn i2c1ae13c2ee3ab13(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<2> {
	let [mut x2, mut x3, mut x4_44, mut x4_64] = [Z2; 4];
	let mut x4_0 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 48);
	let t3 = ne64(t2, splat64(0u64));
	let t4 = live & t3;
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t5, 48);
		let t7: R<2>;
		let t8 = bits(&t4);
		if t8.count_ones() <= 2 {
			let t9 = words4(t6);
			let t10 = words2(x1);
			let mut t11 = [0u32; 8];
			let mut t12 = t8;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = i529b6981f76f2f69(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j]);
				t11[j] = t13 as u32;
			}
			t7 = regs2(t11);
		} else {
			t7 = i3a9a1e2bf6fa96be(l, lid0, t4, t6, x1);
		}
		res = bsl_r(t4, t7, res);
		live = live & !t4;
	}
	if any(&live) {
		let t14 = i95a32f2c034f0aac(l, lid0, live, x0b, x0i, x1, &mut x2, &mut x3);
		let t15 = iota(0u32);
		let t16 = ix_on(live, t15);
		x4_0 = ld_u64((t14.as_ptr() as *const u8) as *const u8, t16, 80);
		let t17 = addrs_w(x4_0, live);
		let t18 = ix_on(live, t15);
		x4_44 = ld_u32((t14.as_ptr() as *const u8).wrapping_add(44) as *const u8, t18, 80);
		let t19 = ix_on(live, t15);
		let t20 = ld_u8((t14.as_ptr() as *const u8).wrapping_add(64) as *const u8, t19, 80);
		x4_64 = tst_r(t20, t20);
		let mut t21 = Z2;
		let t22 = live & x3;
		let t23 = live & !x3;
		{
			let t24 = splat((-1i32) as u32);
			t21 = bsl_r(t22, t24, t21);
		}
		if any(&t23) {
			let mut t25 = Z2;
			let t26 = t23 & x4_64;
			let t27 = t23 & !x4_64;
			if any(&t26) {
				let t28 = x2 - x4_44;
				let t29: R<2>;
				let t30 = bits(&t26);
				if t30.count_ones() <= 2 {
					let t31 = words4(x4_0);
					let t32 = words2(t28);
					let mut t33 = [0u32; 8];
					let mut t34 = t30;
					while t34 != 0 {
						let j = t34.trailing_zeros() as usize;
						t34 &= t34 - 1;
						let t35 = i529b6981f76f2f69(l, lid0, splat(u32::MAX), ((t31[8 + j] as u64) << 32 | t31[j] as u64) as usize as *const u8, t32[j]);
						t33[j] = t35 as u32;
					}
					t29 = regs2(t33);
				} else {
					t29 = i3a9a1e2bf6fa96be(l, lid0, t26, x4_0, t28);
				}
				t25 = bsl_r(t26, t29, t25);
			}
			{
				let t36 = splat(1i32 as u32);
				t25 = bsl_r(t27, t36, t25);
			}
			t21 = bsl_r(t23, t25, t21);
		}
		res = bsl_r(live, t21, res);
		live = live & !live;
	}
	res
}

/// `probe_order`.
pub(super) unsafe fn i2c1eae1c0b8c0baf(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>) {
	let mut x14: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x21] = [Z2; 17];
	let [mut x2, mut x13] = [Z4; 2];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = x0 + splat64(16u64);
	x2 = lda_u64(t0, live);
	let t1 = addrs_w(x2, live);
	let t2 = x1 - x2;
	let t3: u64 = 1i64 as u64;
	let t4 = splat(t3 as u32);
	let t5 = splat((t3 >> 32) as u32);
	let (mut t6xl, mut t6xh, mut t6yl, mut t6yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
	vst1q_u32(t6xl.as_mut_ptr().add(0), t2[0]); vst1q_u32(t6xh.as_mut_ptr().add(0), t2[2]); vst1q_u32(t6yl.as_mut_ptr().add(0), t4[0]); vst1q_u32(t6yh.as_mut_ptr().add(0), t5[0]);
	vst1q_u32(t6xl.as_mut_ptr().add(4), t2[1]); vst1q_u32(t6xh.as_mut_ptr().add(4), t2[3]); vst1q_u32(t6yl.as_mut_ptr().add(4), t4[1]); vst1q_u32(t6yh.as_mut_ptr().add(4), t5[1]);
	for j in 0..8 { let q = (((t6xh[j] as u64) << 32 | t6xl[j] as u64) as i64).checked_div(((t6yh[j] as u64) << 32 | t6yl[j] as u64) as i64).unwrap_or(0) as u64; t6xl[j] = q as u32; t6xh[j] = (q >> 32) as u32; }
	let t7: R<2> = R([vld1q_u32(t6xl.as_ptr().add(0)), vld1q_u32(t6xl.as_ptr().add(4))]);
	let t8: R<2> = R([vld1q_u32(t6xh.as_ptr().add(0)), vld1q_u32(t6xh.as_ptr().add(4))]);
	let t9 = cat_w(t7, t8);
	x3 = lo(t9);
	let t10 = splat(40u32);
	let t11 = x3 + t10;
	x4 = ie9d32d32f2cbad6b(l, lid0, live, x2, t11);
	let t12 = splat(56u32);
	let t13 = x3 + t12;
	x5 = ie9d32d32f2cbad6b(l, lid0, live, x2, t13);
	let t14 = x3 + t10;
	let t15 = i1c43e472eaa43ec5(l, lid0, live, x2, t14, 4u32);
	let t16 = x0 + splat64(172u64);
	sta_u32(t16, live, t15);
	let t17 = Z2;
	x6 = t17;
	x7 = x4;
	let t18 = cne_r(x5, t17);
	let t19 = live & t18;
	{
		let t20 = x3 + t12;
		let t21: R<2>;
		let t22 = bits(&t19);
		if t22.count_ones() <= 2 {
			let t23 = words4(x2);
			let t24 = words2(t20);
			let mut t25 = [0u32; 8];
			let mut t26 = t22;
			while t26 != 0 {
				let j = t26.trailing_zeros() as usize;
				t26 &= t26 - 1;
				let t27 = ie0ed307f4b175115(l, lid0, splat(u32::MAX), ((t23[8 + j] as u64) << 32 | t23[j] as u64) as usize as *const u8, t24[j], 8u32);
				t25[j] = t27;
			}
			t21 = regs2(t25);
		} else {
			t21 = i1c43e472eaa43ec5(l, lid0, t19, x2, t20, 8u32);
		}
		x8 = t21;
		x9 = t17;
		let mut t28 = t19;
		loop {
			let t29 = clt_r(x9, x5);
			let t30 = t28 & t29;
			let mut t31: R<2> = t29;
			if any(&t30) {
				let t32 = splat(8u32);
				let t33 = t32 * x9;
				let t34 = x8 + t33;
				let t35: R<2> = lo(t34);
				let t36 = x2 + cat_w(t35, Z2);
				let t37 = lda_u64(t36, t30);
				let t38: R<4>;
				let t39 = bits(&t30);
				if t39.count_ones() <= 2 {
					let t40 = words4(x0);
					let mut t41 = [0u32; 16];
					let mut t42 = t39;
					while t42 != 0 {
						let j = t42.trailing_zeros() as usize;
						t42 &= t42 - 1;
						let t43 = ic0ae91276da04f33(l, lid0, splat(u32::MAX), ((t40[8 + j] as u64) << 32 | t40[j] as u64) as usize as *const u8, 0u32);
						let t44: u64 = t43 as u64;
						t41[j] = t44 as u32;
						t41[8 + j] = (t44 >> 32) as u32;
					}
					t38 = regs4(t41);
				} else {
					t38 = i67f0783701390ef3(l, lid0, t30, x0, 0u32);
				}
				let t45 = lt64s(t37, t38);
				t31 = bsl_r(t30, t45, t31);
			}
			t28 = t28 & t31;
			if !any(&t28) { break; }
			let t46 = x9;
			x9 = x9 - t28;
		}
		x10 = x9;
		let mut t47 = t19;
		loop {
			let t48 = clt_r(x10, x5);
			let t49 = t47 & t48;
			let mut t50: R<2> = t48;
			if any(&t49) {
				let t51 = splat(8u32);
				let t52 = t51 * x10;
				let t53 = x8 + t52;
				let t54: R<2> = lo(t53);
				let t55 = x2 + cat_w(t54, Z2);
				let t56 = lda_u64(t55, t49);
				let t57: R<4>;
				let t58 = bits(&t49);
				if t58.count_ones() <= 2 {
					let t59 = words4(x0);
					let mut t60 = [0u32; 16];
					let mut t61 = t58;
					while t61 != 0 {
						let j = t61.trailing_zeros() as usize;
						t61 &= t61 - 1;
						let t62 = ic0ae91276da04f33(l, lid0, splat(u32::MAX), ((t59[8 + j] as u64) << 32 | t59[j] as u64) as usize as *const u8, 0u32);
						let t63: u64 = t62 as u64;
						t60[j] = t63 as u32;
						t60[8 + j] = (t63 >> 32) as u32;
					}
					t57 = regs4(t60);
				} else {
					t57 = i67f0783701390ef3(l, lid0, t49, x0, 0u32);
				}
				let t64 = eq64(t56, t57);
				t50 = bsl_r(t49, t64, t50);
			}
			t47 = t47 & t50;
			if !any(&t47) { break; }
			let t65 = x10;
			x10 = x10 - t47;
		}
		let t66 = cgt_r(x9, t17);
		let mut t67 = Z2;
		let t68 = t19 & t66;
		let t69 = t19 & !t66;
		{
			let t70 = splat(1u32);
			let t71 = x9 - t70;
			t67 = bsl_r(t68, t71, t67);
		}
		{
			t67 = bsl_r(t69, t17, t67);
		}
		let t72 = splat(64u32);
		let t73 = t67 * t72;
		x6 = bsl_r(t19, t73, x6);
		let t74 = x10 * t72;
		let t75 = clt_r(t74, x4);
		let mut t76 = Z2;
		let t77 = t19 & t75;
		let t78 = t19 & !t75;
		{
			let t79 = x10 * t72;
			t76 = bsl_r(t77, t79, t76);
		}
		{
			t76 = bsl_r(t78, x4, t76);
		}
		x7 = bsl_r(t19, t76, x7);
	}
	let t80 = x1 + splat64(0u64);
	x11 = lda_u32(t80, live);
	let t81 = splat(72u32);
	let t82 = x3 + t81;
	x12 = ie9d32d32f2cbad6b(l, lid0, live, x2, t82);
	let t83 = cne_r(x12, t17);
	let t84 = live & t83;
	let mut t85: R<2> = t83;
	if any(&t84) {
		let t86 = x0 + splat64(136u64);
		let t87 = lda_u32(t86, t84);
		let t88 = cge_r(t87, x11);
		t85 = bsl_r(t84, t88, t85);
	}
	let t89 = live & t85;
	if any(&t89) {
		x13 = splat64(2685821657736338717u64);
		x14 = 0u32;
		let mut t90 = t89;
		loop {
			let t91 = splat(x14);
			let t92 = clt_r(t91, x11);
			t90 = t90 & t92;
			if !any(&t90) { break; }
			let t93: R<4>;
			let t94 = bits(&t90);
			if t94.count_ones() <= 2 {
				let t95 = words4(x0);
				let mut t96 = [0u32; 16];
				let mut t97 = t94;
				while t97 != 0 {
					let j = t97.trailing_zeros() as usize;
					t97 &= t97 - 1;
					let t98 = ic0ae91276da04f33(l, lid0, splat(u32::MAX), ((t95[8 + j] as u64) << 32 | t95[j] as u64) as usize as *const u8, x14);
					let t99: u64 = t98 as u64;
					t96[j] = t99 as u32;
					t96[8 + j] = (t99 >> 32) as u32;
				}
				t93 = regs4(t96);
			} else {
				t93 = i67f0783701390ef3(l, lid0, t90, x0, x14);
			}
			let t100 = x13 ^ t93;
			let t101 = t100 * splat64(15485907386658061715u64);
			x13 = bsl_w(t90, t101, x13);
			let t102 = t90 & live;
			let t103 = x14;
			x14 = x14.wrapping_add(1u32);
		}
		let t104 = x3 + t81;
		let t105: R<2>;
		let t106 = bits(&t89);
		if t106.count_ones() <= 2 {
			let t107 = words4(x2);
			let t108 = words2(t104);
			let mut t109 = [0u32; 8];
			let mut t110 = t106;
			while t110 != 0 {
				let j = t110.trailing_zeros() as usize;
				t110 &= t110 - 1;
				let t111 = ie0ed307f4b175115(l, lid0, splat(u32::MAX), ((t107[8 + j] as u64) << 32 | t107[j] as u64) as usize as *const u8, t108[j], 1u32);
				t109[j] = t111;
			}
			t105 = regs2(t109);
		} else {
			t105 = i1c43e472eaa43ec5(l, lid0, t89, x2, t104, 1u32);
		}
		x15 = t105;
		let t112 = shr64(x13, 56u64 as u32);
		x16 = lo(t112);
		x17 = x7;
		x18 = x6;
		let mut t113 = t89;
		let mut t114 = Z2;
		loop {
			let t115 = clt_r(x18, x7);
			t113 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t113[r], t114[r]), t115[r])));
			if !any(&t113) { break; }
			let t116 = x15 + x18;
			let t117: R<2> = lo(t116);
			let t118 = x2 + cat_w(t117, Z2);
			let t119 = lda_u8(t118, t113);
			let t120 = ceq_r(t119, x16);
			let t121 = t113 & t120;
			let mut t122: R<2> = t120;
			if any(&t121) {
				let t123 = ib8193e403f19066f(l, lid0, t121, x0, x18, x11);
				let t124 = splat(0i32 as u32);
				let t125 = ceq_r(t123, t124);
				t122 = bsl_r(t121, t125, t122);
			}
			let t126 = t113 & t122;
			if any(&t126) {
				x17 = bsl_r(t126, x18, x17);
				t114 = t114 | t126;
			}
			let t127: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t113[r], live[r]), t114[r])));
			let t128 = splat(1u32);
			let t129 = x18 + t128;
			let t130 = x18;
			x18 = t129;
		}
		x19 = x17;
		let t131 = clt_r(x17, x7);
		let t132 = t89 & t131;
		{
			let t133 = splat(1u32);
			let t134 = x17 + t133;
			x19 = bsl_r(t132, t134, x19);
			let mut t135 = t132;
			loop {
				let t136 = bits(&t135);
				if t136.count_ones() <= 2 {
					let mut t137 = t136;
					while t137 != 0 {
						let j = t137.trailing_zeros() as usize;
						t137 &= t137 - 1;
						let t138 = words4(x2);
						let mut x2_j: *const u8 = ((t138[8 + j] as u64) << 32 | t138[j] as u64) as usize as *const u8;
						let t139 = words2(x7);
						let mut x7_j: u32 = t139[j];
						let t140 = words2(x15);
						let mut x15_j: u32 = t140[j];
						let t141 = words2(x16);
						let mut x16_j: u32 = t141[j];
						let t142 = words2(x19);
						let mut x19_j: u32 = t142[j];
						loop {
							let mut t143: bool = x19_j < x7_j;
							if t143 {
								t143 = ((x2_j.wrapping_add((x15_j.wrapping_add(x19_j) as u64) as usize) as *const u8).read_unaligned() as u32) == x16_j;
							}
							if !t143 { break; }
							let t144 = x19_j;
							x19_j = x19_j.wrapping_add(1u32);
						}
						let mut t145 = words2(x19);
						t145[j] = x19_j as u32;
						x19 = regs2(t145);
					}
					break;
				}
				let t146 = clt_r(x19, x7);
				let t147 = t135 & t146;
				let mut t148: R<2> = t146;
				if any(&t147) {
					let t149 = x15 + x19;
					let t150: R<2> = lo(t149);
					let t151 = x2 + cat_w(t150, Z2);
					let t152 = lda_u8(t151, t147);
					let t153 = ceq_r(t152, x16);
					t148 = bsl_r(t147, t153, t148);
				}
				t135 = t135 & t148;
				if !any(&t135) { break; }
				let t154 = x19;
				x19 = x19 - t135;
			}
			let mut t155 = t132;
			loop {
				let t156 = x17 + t133;
				let t157 = cgt_r(x19, t156);
				let t158 = t155 & t157;
				let mut t159: R<2> = t157;
				if any(&t158) {
					let t160 = x19 - t133;
					let t161 = ib8193e403f19066f(l, lid0, t158, x0, t160, x11);
					let t162 = splat(0i32 as u32);
					let t163 = cne_r(t161, t162);
					t159 = bsl_r(t158, t163, t159);
				}
				t155 = t155 & t159;
				if !any(&t155) { break; }
				let t164 = x19;
				x19 = x19 + t155;
			}
		}
		let t165 = x0 + splat64(160u64);
		sta_u32(t165, t89, x17);
		let t166 = x0 + splat64(164u64);
		sta_u32(t166, t89, x19);
		live = live & !t89;
	}
	if any(&live) {
		let mut t167 = live;
		loop {
			let t168 = clt_r(x6, x7);
			t167 = t167 & t168;
			if !any(&t167) { break; }
			let t169 = x6 + x7;
			x20 = R(core::array::from_fn(|r| vshlq_u32(t169[r], vdupq_n_s32(-1))));
			let t170 = x0 + splat64(136u64);
			let t171 = lda_u32(t170, t167);
			let t172 = ib8193e403f19066f(l, lid0, t167, x0, x20, t171);
			let t173 = splat(0i32 as u32);
			let t174: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(t172[r]), vreinterpretq_s32_u32(t173[r]))));
			let t175 = t167 & t174;
			{
				let t176 = splat(1u32);
				let t177 = x20 + t176;
				x6 = bsl_r(t175, t177, x6);
			}
			let t178 = t167 & !t174;
			{
				x7 = bsl_r(t178, x20, x7);
			}
		}
		x21 = x6;
		let mut t179 = live;
		loop {
			let t180 = clt_r(x21, x4);
			let t181 = t179 & t180;
			let mut t182: R<2> = t180;
			if any(&t181) {
				let t183 = x0 + splat64(136u64);
				let t184 = lda_u32(t183, t181);
				let t185 = ib8193e403f19066f(l, lid0, t181, x0, x21, t184);
				let t186 = splat(0i32 as u32);
				let t187 = ceq_r(t185, t186);
				t182 = bsl_r(t181, t187, t182);
			}
			t179 = t179 & t182;
			if !any(&t179) { break; }
			let t188 = x21;
			x21 = x21 - t179;
		}
		let t189 = x0 + splat64(160u64);
		sta_u32(t189, live, x6);
		let t190 = x0 + splat64(164u64);
		sta_u32(t190, live, x21);
	}
}

/// `bi_kept`.
pub(super) unsafe fn i2c88893302ea3fb6(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: R<2>) -> R<2> {
    let a0: u32 = (x1 as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat(a0);
	let t2 = i6af65481bd71222e(l, lid0, live, t0, t1, x2);
	let t3 = live & t2;
	let mut t4: R<2> = t2;
	if any(&t3) {
		let t5 = splat64(arg0 as usize as u64);
		let t6 = splat(a1);
		let t7 = i6af65481bd71222e(l, lid0, t3, t5, t6, x2);
		t4 = bsl_r(t3, t7, t4);
	}
	res = t4;
	return res;
}

/// `fx_checked_here`.
pub(super) unsafe fn i2cc945b1e21eb147(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> bool {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(52usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a3: u32 = (x0.wrapping_add(48usize) as *const u32).read_unaligned();
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x2 = (a0.wrapping_add((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x1).wrapping_add(5u32))) as u64) as usize) as *const u32).read_unaligned();
	let mut t0: bool = a1 == 4u32;
	if t0 {
		t0 = a2 == 1u32;
	}
	if t0 {
		let mut t1: bool = x2 == 1u32;
		if t1 {
			t1 = (a0.wrapping_add((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x1).wrapping_add(4u32))) as u64) as usize) as *const u32).read_unaligned() == a3;
		}
		res = t1;
		return res;
	}
	if ((a1) == (4u32)) {
		res = x2 == 3u32;
		return res;
	}
	res = x2 == 0u32;
	return res;
}

/// `i128_top`.
pub(super) unsafe fn i2cd832293d347ab1(l: &Launch, lid0: u32, k: R<2>) -> [u8; 16] {
	let mut x0_0: u64 = 0;
	let mut x0_8: i64 = 0;
	let mut live = k;
	let mut res: [u8; 16] = [0u8; 16];
	if !any(&live) { return res; }
	x0_0 = !0u64;
	x0_8 = 9223372036854775807i64;
	let mut t0 = [0u8; 16];
	(t0.as_mut_ptr().add(0) as *mut u64).write_unaligned(x0_0);
	(t0.as_mut_ptr().add(8) as *mut i64).write_unaligned(x0_8);
	res = (t0.as_ptr() as *const [u8; 16]).read_unaligned();
	return res;
}

/// `pl_seen`.
pub(super) unsafe fn i2d05040db15fc7f8(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	if !any(&live) { return res; }
	let t0: u64;
	if ((x2) < (64u32)) {
		t0 = (x0.wrapping_add((x1.wrapping_add(424u32).wrapping_add(4u32.wrapping_mul(x2)) as u64) as usize) as *const u32).read_unaligned() as u64;
	} else {
		t0 = 0u64;
	}
	res = t0;
	return res;
}

/// `src_arity`.
pub(super) unsafe fn i2d0516deba327b22(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 48);
	let t3 = t2 + splat64(0u64);
	res = lda_u32(t3, live);
	return res;
}

/// `wv_held_before`.
#[inline]
pub(super) unsafe fn i2d31bd0718b44fda(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: R<2>, x4: R<2>, x5: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat64(x1 as usize as u64);
	let t1 = iac98e9ce7091c25a(l, lid0, live, t0, x5, 2u32);
	res = ic07e8cda5745deae(l, lid0, live, arg0, x2, x3, x4, t1);
	return res;
}

/// `delta_walk`.
#[inline]
pub(super) unsafe fn i2d4adda9c378ce6a(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32) {
	let mut live = k;
	let t0 = ne64(x0, splat64(0u64));
	let t1 = live & t0;
	{
		let t2 = x0 + splat64(1u64.wrapping_mul(4u64));
		let t3 = splat(x1);
		let t4 = i1e5b5188ef48fa5e(l, lid0, t1, t2, t3);
	}
}

/// `fx_own`.
pub(super) unsafe fn i2d64cac5f5fe05c4(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: *const u8, x2: R<2>) -> R<2> {
    let a0: u32 = (x1.wrapping_add(36usize) as *const u32).read_unaligned();
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = iac98e9ce7091c25a(l, lid0, live, x0, x2, 4u32);
	let t0 = splat(4294967295u32);
	let t1 = cne_r(x3, t0);
	let t2 = live & t1;
	let mut t3: R<2> = t1;
	if any(&t2) {
		let t4: R<2> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vdupq_n_s32(-3))));
		let t5 = splat(a0);
		let t6 = ceq_r(t4, t5);
		t3 = bsl_r(t2, t6, t3);
	}
	let mut t7 = Z2;
	let t8 = live & t3;
	let t9 = live & !t3;
	{
		let t10: R<2> = R(core::array::from_fn(|r| vandq_u32(x3[r], vdupq_n_u32(7u32))));
		t7 = bsl_r(t8, t10, t7);
	}
	{
		t7 = bsl_r(t9, t0, t7);
	}
	res = t7;
	return res;
}

/// `wv_xprobe`.
pub(super) unsafe fn i2d6f94f86a3f1393(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: R<2>) -> [[u8; 200]; 8] {
	let mut x11 = [[0u8; 200]; 8];
	let mut x9: u32 = 0;
	let [mut x4, mut x5, mut x6, mut x10] = [Z2; 4];
	let [mut x7, mut x8] = [Z4; 2];
	let mut live = k;
	let mut res: [[u8; 200]; 8] = [[0u8; 200]; 8];
	if !any(&live) { return res; }
	let t0 = Z2;
	x4 = t0;
	x5 = t0;
	x6 = t0;
	let t1 = splat64(0i64 as u64);
	x7 = t1;
	x8 = t1;
	x9 = 0u32;
	let mut t2 = live;
	loop {
		let t3 = iota(x0i);
		let t4 = ix_on(t2, t3);
		let t5 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t4, 120);
		let t6: R<2>;
		let t7 = bits(&t2);
		if t7.count_ones() <= 2 {
			let t8 = words4(t5);
			let t9 = words2(x1);
			let mut t10 = [0u32; 8];
			let mut t11 = t7;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), ((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, t9[j]);
				t10[j] = t12;
			}
			t6 = regs2(t10);
		} else {
			t6 = icbe997ebadc373c4(l, lid0, t2, t5, x1);
		}
		let t13 = splat(x9);
		let t14 = clt_r(t13, t6);
		let t15 = splat(2u32);
		let t16 = clt_r(x4, t15);
		let t17 = t14 & t16;
		t2 = t2 & t17;
		if !any(&t2) { break; }
		let mut t18 = Z2;
		let t19 = ix_on(t2, t3);
		let t20 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t19, 120);
		let t21: R<2>;
		let t22 = bits(&t2);
		if t22.count_ones() <= 2 {
			let t23 = words4(t20);
			let t24 = words2(x2);
			let mut t25 = [0u32; 8];
			let mut t26 = t22;
			while t26 != 0 {
				let j = t26.trailing_zeros() as usize;
				t26 &= t26 - 1;
				let t27 = ia512dc333bf3c837(l, lid0, splat(u32::MAX), ((t23[8 + j] as u64) << 32 | t23[j] as u64) as usize as *const u8, t24[j], x9);
				t25[j] = t27;
			}
			t21 = regs2(t25);
		} else {
			let t28 = splat(x9);
			t21 = i193d88961943e24a(l, lid0, t2, t20, x2, t28);
		}
		x10 = t21;
		let t29 = splat(4294967295u32);
		let t30 = ceq_r(x10, t29);
		let t31 = t2 & !t30;
		let mut t32: R<2> = t30;
		if any(&t31) {
			let t33: R<2>;
			let t34 = bits(&t31);
			if t34.count_ones() <= 2 {
				let t35 = words2(x1);
				let mut t36 = [0u32; 8];
				let mut t37 = t34;
				while t37 != 0 {
					let j = t37.trailing_zeros() as usize;
					t37 &= t37 - 1;
					let t38 = ia7f6d04cbf454a50(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t35[j], x9);
					t36[j] = vgetq_lane_u32::<0>(t38[0]);
				}
				t33 = regs2(t36);
			} else {
				t33 = if969683c1ea54330(l, lid0, t31, x0b, x0i, x1, x9);
			}
			let t39 = !t33;
			t32 = bsl_r(t31, t39, t32);
		}
		let t40 = t2 & t32;
		if any(&t40) {
			t18 = t18 | t40;
		}
		let t41: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t2[r], live[r]), t18[r])));
		if any(&t41) {
			let t42 = ceq_r(x4, t0);
			let t43 = t41 & t42;
			if any(&t43) {
				x5 = bsl_r(t43, x10, x5);
				let t44 = if1ddc77d0b8daa84(l, lid0, t43, x0b, x0i, x1, x9);
				x7 = bsl_w(t43, t44, x7);
			}
			let t45 = t41 & !t42;
			if any(&t45) {
				x6 = bsl_r(t45, x10, x6);
				let t46 = if1ddc77d0b8daa84(l, lid0, t45, x0b, x0i, x1, x9);
				x8 = bsl_w(t45, t46, x8);
			}
			let t47 = x4;
			x4 = x4 - t41;
		}
		let t48 = t2 & live;
		let t49 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	let t50 = iota(x0i);
	let t51 = ix_on(live, t50);
	let t52 = ld_u64(x0b as *const u8, t51, 120);
	let t53 = i861fa077bfc2d100(l, lid0, live, t52, x3);
	let t54 = words2(live);
	for j in 0..8 { if t54[j] != 0 { core::ptr::copy(((t53.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)), ((x11.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 200); } }
	let t55 = iota(0u32);
	let t56 = words2(t55);
	stj_u32(live, x4, |j| ((x11.as_mut_ptr() as *const u8).wrapping_add(136u64 as usize) as *mut u8).add(t56[j] as usize * 200));
	let t57: R<2> = lo(x6);
	let t58 = shl64(cat_w(t57, Z2), 4u64 as u32);
	let t59: R<2> = lo(x5);
	let t60 = cat_w(t59, Z2) | t58;
	let t61 = words2(t55);
	stj_u64(live, t60, |j| ((x11.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *mut u8).add(t61[j] as usize * 200));
	let t62 = words2(t55);
	stj_u64(live, x7, |j| ((x11.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *mut u8).add(t62[j] as usize * 200));
	let t63 = words2(t55);
	stj_u64(live, x8, |j| ((x11.as_mut_ptr() as *const u8).wrapping_add(104u64 as usize) as *mut u8).add(t63[j] as usize * 200));
	for j in 0..8 { { res[j] = (((x11.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *const [u8; 200]).read_unaligned(); } }
	return res;
}

/// `ch_name`.
#[inline]
pub(super) unsafe fn i2d811dd0d40d6ed8(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> i64 {
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((320u32.wrapping_add(4u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned() as i64;
	return res;
}

/// `delta_touch`.
#[inline]
pub(super) unsafe fn i2dbb1acd05ccc691(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) {
	let mut live = k;
	if ((x0) != (((0u64) as u64 as usize as *const u8))) {
		let t0 = ib3a2423e48301918(l, lid0, live, x0, x1);
	}
}

/// `own_get`.
pub(super) unsafe fn i2dd063f8cb427f51(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(24u64 as usize) as *const u8, t1, 312);
	let t3 = tst_r(t2, t2);
	let mut t4 = Z4;
	let t5 = live & t3;
	let t6 = live & !t3;
	if any(&t5) {
		let t7 = ix_on(t5, t0);
		let t8 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t7, 312);
		let t9 = ix_on(t5, t0);
		let t10 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t9, 312);
		let t11 = splat(4u32);
		let t12 = t11 * x1;
		let t13 = t10 + t12;
		let t14: R<2> = lo(t13);
		let t15 = t8 + cat_w(t14, Z2);
		let t16 = lda_u32(t15, t5);
		let t17 = i6ed362df2dc76de8(l, lid0, t5, x0b.wrapping_add(32u64 as usize), x0i, t16, x2);
		t4 = bsl_w(t5, t17, t4);
	}
	if any(&t6) {
		let t18 = ix_on(t6, t0);
		let t19 = ld_u64(x0b as *const u8, t18, 312);
		let t20 = ix_on(t6, t0);
		let t21 = ld_u32(x0b.wrapping_add(16u64 as usize) as *const u8, t20, 312);
		let t22: R<4>;
		let t23 = bits(&t6);
		if t23.count_ones() <= 2 {
			let t24 = words4(t19);
			let t25 = words2(t21);
			let t26 = words2(x1);
			let t27 = words2(x2);
			let mut t28 = [0u32; 16];
			let mut t29 = t23;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = i2a7d88ba22bba310(l, lid0, splat(u32::MAX), ((t24[8 + j] as u64) << 32 | t24[j] as u64) as usize as *const u8, t25[j], t26[j], t27[j]);
				t28[j] = vgetq_lane_u32::<0>(t30[0]);
				t28[8 + j] = vgetq_lane_u32::<0>(t30[2]);
			}
			t22 = regs4(t28);
		} else {
			t22 = i947fcedc5fa78b41(l, lid0, t6, t19, t21, x1, x2);
		}
		t4 = bsl_w(t6, t22, t4);
	}
	res = t4;
	return res;
}

/// `wave_map_scan_inner`.
pub(super) unsafe fn i2dd511cdf673054a(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x27: u32 = 0;
	let mut x28: *const u8 = core::ptr::null();
	let mut x29: *const u8 = core::ptr::null();
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: u32 = 0;
	let mut x37: u32 = 0;
	let mut x38: u32 = 0;
	let mut x39: u32 = 0;
	let [mut x19, mut x20, mut x21, mut x33] = [Z2; 4];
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
		x13 = ib088d4c63183690b(l, lid0, live, x12);
		x14 = 0u32;
		x15 = 0u32;
		x16 = i6c8d9ff3a92adc0d(l, lid0, live, x11);
		x17 = (arg2 as *const u32).read_unaligned();
		x18 = 0u32;
		let t11 = Z2;
		x19 = t11;
		x20 = t11;
		x21 = t11;
		x22 = 0u32;
		't12: loop {
			if !(x22 < x13) { break; }
			't13: {
				let t14 = i42df9b8a8d868343(l, lid0, live, x12, x22, 3u32);
				x23 = (x12.wrapping_add((t14 as u64) as usize) as *const u32).read_unaligned();
				if (((x23).wrapping_shr((28u32) as u32)) != (9u32)) {
					break 't13;
				}
				let t15 = i9568d7140582a59f(l, lid0, live, x11, x12, x22, x17);
				if t15 {
					x15 = x15.wrapping_add(x23 & 268435455u32);
				} else {
					x14 = x14.wrapping_add(x23 & 268435455u32);
				}
				let t16 = i658754f944624619(l, lid0, live, x11, x12, x22, x17, &mut x20, &mut x21);
				if t16 {
					let t17 = x18;
					x18 = x18.wrapping_add(1u32);
					let t18 = splat(4294967295u32);
					let t19 = ceq_r(x21, t18);
					let mut t20 = Z2;
					let t21 = live & t19;
					let t22 = live & !t19;
					{
						t20 = bsl_r(t21, t11, t20);
					}
					{
						t20 = bsl_r(t22, x21, t20);
					}
					x19 = x19 + t20;
				}
			}
			let t23 = x22;
			x22 = x22.wrapping_add(1u32);
		}
		let t24: u32;
		if (((arg2.wrapping_add(4usize) as *const u32).read_unaligned()) != (0u32)) {
			t24 = 0u32;
		} else {
			let t25 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			t24 = ib088d4c63183690b(l, lid0, live, t25);
		}
		x24 = t24;
		let t26 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x25 = ib088d4c63183690b(l, lid0, live, t26);
		let t27: u64 = 384u32.wrapping_add(4u32.wrapping_mul(x16).wrapping_mul(x24.wrapping_add(x14))) as u64;
		let t28 = i8e0c80718530827d(l, lid0, live, arg5, 4u32, t27);
		if !(t28) {
			return;
		}
		let t29: u64 = 384u32.wrapping_add(4u32.wrapping_mul(x16).wrapping_mul(x25.wrapping_add(x15))) as u64;
		let t30 = i8e0c80718530827d(l, lid0, live, arg5, 7u32, t29);
		if !(t30) {
			return;
		}
		let t31 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(18u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x26 = (t31.wrapping_add(320usize) as *const u32).read_unaligned();
		let t32 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(19u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x27 = (t32.wrapping_add(320usize) as *const u32).read_unaligned();
		let t33 = i8e0c80718530827d(l, lid0, live, arg5, 18u32, 384u32.wrapping_add(16u32.wrapping_mul(x26.wrapping_add(x18))) as u64);
		if !(t33) {
			return;
		}
		let t34 = splat(328u32.wrapping_add(x27));
		let t35 = t34 + x19;
		let t36 = cat_w(lo(t35), Z2);
		let t37 = ic39b5577d2f0ba3d(l, lid0, live, arg5, 19u32, t36);
		if !(t37) {
			return;
		}
		let t38 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(17u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		i6d204e5f9f891431(l, lid0, live, x11, x12, t38, x13, x17, 9u32);
		x28 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(18u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x29 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(19u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x30 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x31 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x32 = x26;
		x33 = splat(x27);
		x34 = 0u32;
		't39: loop {
			if !(x34 < x13) { break; }
			't40: {
				let t41 = i658754f944624619(l, lid0, live, x11, x12, x34, x17, &mut x20, &mut x21);
				if !(t41) {
					break 't40;
				}
				x35 = 384u32.wrapping_add(16u32.wrapping_mul(x32));
				let t42 = splat(4294967295u32);
				let t43 = ceq_r(x21, t42);
				let mut t44 = Z2;
				let t45 = live & t43;
				let t46 = live & !t43;
				{
					t44 = bsl_r(t45, t42, t44);
				}
				{
					t44 = bsl_r(t46, x33, t44);
				}
				let t47 = bits(&live);
				if t47 != 0 {
				    let j = 31 - t47.leading_zeros() as usize;
				    (x28.wrapping_add((x35.wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(words2(t44)[j]);
				}
				let t48 = ceq_r(x21, t42);
				let mut t49 = Z2;
				let t50 = live & t48;
				let t51 = live & !t48;
				{
					t49 = bsl_r(t50, t11, t49);
				}
				{
					t49 = bsl_r(t51, x21, t49);
				}
				let t52 = bits(&live);
				if t52 != 0 {
				    let j = 31 - t52.leading_zeros() as usize;
				    (x28.wrapping_add((x35.wrapping_add(12u32) as u64) as usize) as *mut u32).write_unaligned(words2(t49)[j]);
				}
				let t53 = splat(4u32);
				let t54 = t53 + x20;
				let t55 = splat64(x12 as usize as u64);
				let t56 = splat(x34);
				let t57 = i3440cf059c1b5924(l, lid0, live, t55, t56, t54);
				let t58 = splat(x32);
				let t59 = words2(t57);
				stj_u32(live, t58, |j| (x12 as *mut u8).add(t59[j] as usize * 1));
				let t60 = x32;
				x32 = x32.wrapping_add(1u32);
				let t61 = ceq_r(x21, t42);
				let mut t62 = Z2;
				let t63 = live & t61;
				let t64 = live & !t61;
				{
					t62 = bsl_r(t63, t11, t62);
				}
				{
					t62 = bsl_r(t64, x21, t62);
				}
				x33 = x33 + t62;
			}
			let t65 = x34;
			x34 = x34.wrapping_add(1u32);
		}
		(x28.wrapping_add(320usize) as *mut u32).write_unaligned(x32);
		let t66 = bits(&live);
		if t66 != 0 {
		    let j = 31 - t66.leading_zeros() as usize;
		    (x29.wrapping_add(320usize) as *mut u32).write_unaligned(words2(x33)[j]);
		}
		x36 = x24;
		x37 = x25;
		x38 = 0u32;
		't67: loop {
			if !(x38 < x13) { break; }
			't68: {
				let t69 = i42df9b8a8d868343(l, lid0, live, x12, x38, 3u32);
				x39 = (x12.wrapping_add((t69 as u64) as usize) as *const u32).read_unaligned();
				if (((x39).wrapping_shr((28u32) as u32)) != (9u32)) {
					break 't68;
				}
				let t70 = i9568d7140582a59f(l, lid0, live, x11, x12, x38, x17);
				if t70 {
					let t71 = i42df9b8a8d868343(l, lid0, live, x12, x38, 3u32);
					(x12.wrapping_add((t71 as u64) as usize) as *mut u32).write_unaligned(2415919104u32 | x37);
					x37 = x37.wrapping_add(x39 & 268435455u32);
				} else {
					let t72 = i42df9b8a8d868343(l, lid0, live, x12, x38, 3u32);
					(x12.wrapping_add((t72 as u64) as usize) as *mut u32).write_unaligned(2415919104u32 | x36);
					x36 = x36.wrapping_add(x39 & 268435455u32);
				}
			}
			let t73 = x38;
			x38 = x38.wrapping_add(1u32);
		}
		(x30.wrapping_add(320usize) as *mut u32).write_unaligned(x36);
		(x30.wrapping_add(324usize) as *mut u32).write_unaligned(x16);
		(x31.wrapping_add(320usize) as *mut u32).write_unaligned(x37);
		(x31.wrapping_add(324usize) as *mut u32).write_unaligned(x16);
	}
}

/// `ukl_tg_min`.
pub(super) unsafe fn i2e0b654f51d69200(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: u32, x2: u32, arg8: *const u8) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x8 = Z2;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = x1 & 7u32;
	x5 = x1 >> 3;
	x6 = x2.checked_div(8u32).unwrap_or(0);
	if ((x6) <= (1u32)) {
		res = i4a382eaf33a9c0b3(l, lid0, live, x0);
		return res;
	}
	x7 = i4a382eaf33a9c0b3(l, lid0, live, x0);
	let t0 = iota(x4);
	let t1 = Z2;
	let t2 = ceq_r(t0, t1);
	let t3 = live & t2;
	{
		if any(&t3) { (arg8.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x7); }
	}
	i07563fa947a53de0(l, lid0, live);
	x8 = splat(4294967295u32);
	x9 = x4;
	let mut t4 = live;
	loop {
		let t5 = bits(&t4);
		if t5.count_ones() <= 2 {
			let mut t6 = t5;
			while t6 != 0 {
				let j = t6.trailing_zeros() as usize;
				t6 &= t6 - 1;
				let t7 = words2(x8);
				let mut x8_j: u32 = t7[j];
				let mut x9_j: u32 = x9.wrapping_add(j as u32);
				loop {
					if !(x9_j < x6) { break; }
					let t8: u32;
					if (((arg8.wrapping_add((((x9_j) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) < (x8_j)) {
						t8 = (arg8.wrapping_add((x9_j as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
					} else {
						t8 = x8_j;
					}
					x8_j = t8;
					x9_j = x9_j.wrapping_add(8u32);
				}
				let mut t9 = words2(x8);
				t9[j] = x8_j as u32;
				x8 = regs2(t9);
			}
			break;
		}
		let t10 = iota(x9);
		let t11 = splat(x6);
		let t12 = clt_r(t10, t11);
		t4 = t4 & t12;
		if !any(&t4) { break; }
		let mut t13: R<2>;
		if all(&t4) {
			let t14 = (arg8 as *const u32).add(x9 as usize);
			t13 = R([vld1q_u32(t14.add(0)), vld1q_u32(t14.add(4))]);
		} else {
			let t15 = ix_on(t4, t10);
			let t16 = arg8 as *const u32;
			let mut t17 = Z2;
			let t18 = words2(t15);
			t17 = ldj_u32(|j| t16.add(t18[j] as usize) as *const u8);
			t13 = t17;
		}
		let t19 = clt_r(t13, x8);
		let mut t20 = Z2;
		let t21 = t4 & t19;
		let t22 = t4 & !t19;
		if any(&t21) {
			let mut t23: R<2>;
			if all(&t21) {
				let t24 = (arg8 as *const u32).add(x9 as usize);
				t23 = R([vld1q_u32(t24.add(0)), vld1q_u32(t24.add(4))]);
			} else {
				let t25 = ix_on(t21, t10);
				let t26 = arg8 as *const u32;
				let mut t27 = Z2;
				let t28 = words2(t25);
				t27 = ldj_u32(|j| t26.add(t28[j] as usize) as *const u8);
				t23 = t27;
			}
			t20 = bsl_r(t21, t23, t20);
		}
		{
			t20 = bsl_r(t22, x8, t20);
		}
		x8 = bsl_r(t4, t20, x8);
		let t29 = t4 & live;
		x9 = x9.wrapping_add(8u32);
	}
	x10 = i4a382eaf33a9c0b3(l, lid0, live, x8);
	i07563fa947a53de0(l, lid0, live);
	res = x10;
	return res;
}

/// `rr_lang_name`.
pub(super) unsafe fn i2e3e7e94b9cf091a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> [[u8; 24]; 8] {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6_0: *const u8 = core::ptr::null();
	let mut x6_16: bool = false;
	let mut x6_17: u8 = 0;
	let mut x6_18: u16 = 0;
	let mut x6_20: u32 = 0;
	let [mut x6_8, mut x6_12] = [Z2; 2];
	let mut live = k;
	let mut res: [[u8; 24]; 8] = [[0u8; 24]; 8];
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add(328usize) as *const u32).read_unaligned();
	x3 = (x0.wrapping_add(332usize) as *const u32).read_unaligned();
	x4 = 336u32.wrapping_add(4u32.wrapping_mul(x2));
	x5 = x4.wrapping_add(4u32.wrapping_mul(x3));
	x6_0 = 0usize as *const u8;
	let t0 = Z2;
	x6_8 = t0;
	x6_12 = t0;
	x6_16 = false;
	x6_17 = 0u8;
	x6_18 = 0u16;
	x6_20 = 0u32;
	x6_0 = x0;
	let t1 = cgt_r(x1, t0);
	let mut t2 = Z2;
	let t3 = live & t1;
	let t4 = live & !t1;
	if any(&t3) {
		let t5 = splat(1u32);
		let t6 = x1 - t5;
		let t7 = splat(4u32);
		let t8 = t7 * t6;
		let t9 = splat(x4);
		let t10 = t9 + t8;
		let t11 = ix_on(t3, t10);
		let t12 = ld_u32(x0 as *const u8, t11, 1);
		t2 = bsl_r(t3, t12, t2);
	}
	{
		t2 = bsl_r(t4, t0, t2);
	}
	let t13 = splat(x5);
	x6_8 = t13 + t2;
	let t14 = splat(4u32);
	let t15 = t14 * x1;
	let t16 = splat(x4);
	let t17 = t16 + t15;
	let t18 = ix_on(live, t17);
	let t19 = ld_u32(x0 as *const u8, t18, 1);
	let t20 = splat(x5);
	x6_12 = t20 + t19;
	x6_16 = 0i32 != 0;
	let mut t21 = [[0u8; 24]; 8];
	let t22 = words2(x6_8);
	let t23 = words2(x6_12);
	for j in 0..8 { (t21[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x6_0); (t21[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t22[j]); (t21[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t23[j]); (t21[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x6_16); (t21[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x6_17); (t21[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x6_18); (t21[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x6_20); }
	for j in 0..8 { { res[j] = (((t21.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `desc_row`.
pub(super) unsafe fn i2e6c982fc331b2c9(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
	let [mut x2, mut x4, mut x5, mut x6] = [Z2; 4];
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = addrs_w(x0, live);
	x2 = ldj_u32(|j| (t0[j] as *const u8) as *const u8);
	let t1 = x0 + splat64(8u64);
	let t2: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(8u64 as u64 as usize));
	x3 = t1;
	let t3 = addrs_w(x3, live);
	x4 = Z2;
	x5 = x2;
	loop {
		let t4 = clt_r(x4, x5);
		let t5 = t4 & live;
		if !any(&t5) { break; }
		let t6 = x4 + x5;
		x6 = R(core::array::from_fn(|r| vshlq_u32(t6[r], vdupq_n_s32(-1))));
		let t7: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(x6[r])));
		let t8: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(x6[r])));
		let t9 = cat_w(t7, t8);
		let t10 = x3 + t9;
		let t11 = lda_u32(t10, live);
		let t12 = clt_r(t11, x1);
		let t13 = t12 & live;
		if any(&t13) {
			let t14 = splat(1u32);
			x4 = x6 + t14;
		} else {
			x5 = x6;
		}
	}
	let t15 = clt_r(x4, x2);
	let t16 = live & t15;
	let mut t17: R<2> = t15;
	if any(&t16) {
		let t18: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(x4[r])));
		let t19: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(x4[r])));
		let t20 = cat_w(t18, t19);
		let t21 = x3 + t20;
		let t22 = lda_u32(t21, t16);
		let t23 = ceq_r(t22, x1);
		t17 = bsl_r(t16, t23, t17);
	}
	let mut t24 = Z4;
	let t25 = live & t17;
	let t26 = live & !t17;
	{
		let t27: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(x4[r])));
		let t28: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(x4[r])));
		let t29 = cat_w(t27, t28);
		let t30 = x3 + t29;
		t24 = bsl_w(t25, t30, t24);
	}
	{
		let t31 = splat64(0u64);
		t24 = bsl_w(t26, t31, t24);
	}
	res = t24;
	return res;
}

/// `wv_xval`.
pub(super) unsafe fn i2e86c363873781c3(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> R<4> {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = ix_on(live, x1);
	let t1 = ld_u32(a0 as *const u8, t0, 1);
	let t2 = splat(2u32);
	let t3 = ceq_r(t1, t2);
	let mut t4 = Z4;
	let t5 = live & t3;
	let t6 = live & !t3;
	if any(&t5) {
		let t7 = splat(4u32);
		let t8 = x1 + t7;
		let t9 = ix_on(t5, t8);
		let t10 = ld_u32(a0 as *const u8, t9, 1);
		let t11 = i21475244a1ecb7b2(l, lid0, t5, x0, t10);
		t4 = bsl_w(t5, t11, t4);
	}
	if any(&t6) {
		let t12: R<4>;
		let t13 = bits(&t6);
		if t13.count_ones() <= 2 {
			let t14 = words2(x1);
			let mut t15 = [0u32; 16];
			let mut t16 = t13;
			while t16 != 0 {
				let j = t16.trailing_zeros() as usize;
				t16 &= t16 - 1;
				let t17 = i9c44fd97a340ad79(l, lid0, splat(u32::MAX), a0, t14[j]);
				let t18: u64 = t17 as u64;
				t15[j] = t18 as u32;
				t15[8 + j] = (t18 >> 32) as u32;
			}
			t12 = regs4(t15);
		} else {
			let t19 = splat64(a0 as usize as u64);
			t12 = i4cd05dd80ba711de(l, lid0, t6, t19, x1);
		}
		t4 = bsl_w(t6, t12, t4);
	}
	res = t4;
	return res;
}

/// `rr_counted`.
pub(super) unsafe fn i2ec516cdbf5d05e8(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i44bcac3094328b84(l, lid0, live, x0, x1);
	let t1 = !t0;
	let t2 = live & t1;
	let mut t3: R<2> = t1;
	if any(&t2) {
		let t4: R<2>;
		let t5 = bits(&t2);
		if t5.count_ones() <= 2 {
			let t6 = words4(x0);
			let t7 = words2(x1);
			let mut t8 = [0u32; 8];
			let mut t9 = t5;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = ie30197174507ac87(l, lid0, splat(u32::MAX), ((t6[8 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8, t7[j]);
				t8[j] = vgetq_lane_u32::<0>(t10[0]);
			}
			t4 = regs2(t8);
		} else {
			t4 = icd83627117990083(l, lid0, t2, x0, x1);
		}
		let t11 = splat(51u32);
		let t12 = clt_r(t4, t11);
		t3 = bsl_r(t2, t12, t3);
	}
	res = t3;
	return res;
}

/// `rr_next`.
pub(super) unsafe fn i2ee9ccd76df894b7(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(8u64);
	let t1 = lda_u64(t0, live);
	let t2 = x0 + splat64(40u64);
	x3 = if01c0561c98fa0d0(l, lid0, live, t1, t2, x2);
	let t3 = x0 + splat64(8u64);
	let t4 = lda_u64(t3, live);
	let t5 = x0 + splat64(40u64);
	let t6 = if01c0561c98fa0d0(l, lid0, live, t4, t5, x1);
	let t7 = clt_r(x3, t6);
	let mut t8 = Z2;
	let t9 = live & t7;
	let t10 = live & !t7;
	{
		t8 = bsl_r(t9, x3, t8);
	}
	{
		let t11 = splat(4294967295u32);
		t8 = bsl_r(t10, t11, t8);
	}
	res = t8;
	return res;
}

/// `clif_f16_end_stated`.
#[inline]
pub(super) unsafe fn i2ef7c4dd2d25830d(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i8761ef5d4acfda15(l, lid0, live, x0, x1, x2);
	let t1 = i3450803694a4acbb(l, lid0, live, x0, x1, x2);
	res = t0 + t1;
	return res;
}

/// `parts_len`.
#[inline]
pub(super) unsafe fn i2f8ba3661375c634(l: &Launch, lid0: u32, x0: *const u8) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	res = (x0.wrapping_add(328usize) as *const u64).read_unaligned() as u32;
	return res;
}

/// `named_blocks_named_blocks_items_inner`.
pub(super) unsafe fn i2fdfcd1e381c5022(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = iea504be7be73463c(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = iea504be7be73463c(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `consolidate_encruns_items_n`.
pub(super) unsafe fn i2ffaef4e2a9a988d(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_80: u32 = 0;
	let mut x9_88: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = idd32b09375fe1f49(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
	let t5 = i7f6576c8cc8f6078(l, lid0, live, t3, t0.as_ptr(), t4);
	x9_80 = (t5.as_ptr().wrapping_add(80) as *const u32).read_unaligned();
	x9_88 = (t5.as_ptr().wrapping_add(88) as *const u32).read_unaligned();
	let t6 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t7: u32;
	if t6 {
		t7 = 0u32;
	} else {
		let t8: u32;
		if ((x9_88) > (1u32)) {
			t8 = x9_88;
		} else {
			t8 = 1u32;
		}
		t7 = x9_80.wrapping_mul(t8);
	}
	res = t7;
	return res;
}

/// `layer_end`.
pub(super) unsafe fn i3052b91f93df1acd(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut x2 = Z2;
	let mut x1 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(336u64);
	let t1 = lda_u64(t0, live);
	x1 = x0 + t1;
	let t2 = addrs_w(x1, live);
	let t3 = x0 + splat64(444u64);
	x2 = lda_u32(t3, live);
	let t4 = Z2;
	let t5 = ceq_r(x2, t4);
	let t6 = live & !t5;
	let mut t7: R<2> = t5;
	if any(&t6) {
		let t8 = x0 + splat64(392u64);
		let t9 = lda_u64(t8, t6);
		let t10 = eq64(t9, splat64(0u64));
		t7 = bsl_r(t6, t10, t7);
	}
	let t11 = t7 & live;
	if any(&t11) {
		res = iab637e69ae2fad5d(l, lid0, live, x1);
		return res;
	}
	let t12 = ied1a1717c6a5b3c8(l, lid0, live, x1);
	let t13 = x0 + splat64(392u64);
	let t14 = lda_u64(t13, live);
	let t15 = x0 + t14;
	let t16 = splat(2u32);
	let t17 = ceq_r(x2, t16);
	let mut t18 = Z2;
	let t19 = live & t17;
	let t20 = live & !t17;
	{
		let t21 = splat(4u32);
		t18 = bsl_r(t19, t21, t18);
	}
	{
		let t22 = splat(4u32);
		t18 = bsl_r(t20, t22, t18);
	}
	let t23: R<2> = lo(t18);
	let t24 = t15 + cat_w(t23, Z2);
	let t25 = lda_u32(t24, live);
	res = t12 + t25;
	return res;
}

/// `member_kills`.
pub(super) unsafe fn i306aa01d6508df8e(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<4>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(64u64 as usize) as *const u8, t1, 80);
	let t3 = tst_r(t2, t2);
	let mut t4 = Z2;
	let t5 = live & t3;
	let t6 = live & !t3;
	if any(&t5) {
		let t7 = i3146a318632fbd1d(l, lid0, t5, x0b, x0i, x1b, x1i, x3);
		let t8 = splat(0i32 as u32);
		let t9: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(t7[r]), vreinterpretq_s32_u32(t8[r]))));
		let t10: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t9[r])));
		t4 = bsl_r(t5, t10, t4);
	}
	if any(&t6) {
		let t11 = ia03d76c79544e6d7(l, lid0, t6, x0b, x0i, x2, x3);
		let t12: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t11[r])));
		t4 = bsl_r(t6, t12, t4);
	}
	res = tst_r(t4, t4);
	return res;
}

/// `ukl_atomic_min`.
#[inline]
pub(super) unsafe fn i30f3bc89144e4eaa(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = words4(x0);
	let t1 = words2(x1);
	let mut t2 = [0u32; 8];
	let t3 = words2(live);
	for j in 0..8 { if t3[j] != 0 { t2[j] = AtomicU32::from_ptr((((t0[8 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32).fetch_min(t1[j] as u32, Relaxed) as u32; } }
	return res;
}

/// `clif_rel_len`.
pub(super) unsafe fn i30fbe18febf78706(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x2 = 0u32;
	x2 = x1;
	x3 = x2.wrapping_add(40u32);
	x4 = i5cd2345e57cc6f38(l, lid0, live, x0, x3);
	res = x4;
	return res;
}

