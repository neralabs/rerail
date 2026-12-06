//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `runs_index`.
pub(super) unsafe fn iae650d0a29f9a758(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) {
	let mut x9: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x10, mut x12, mut x14, mut x16, mut x18, mut x19, mut x21, mut x22, mut x24, mut x25] = [Z2; 14];
	let [mut x3, mut x4, mut x11, mut x15, mut x17, mut x20, mut x23] = [Z4; 7];
	let mut live = k;
	if !any(&live) { return; }
	x3 = i58ce394256808edd(l, lid0, live, x0, x1);
	idcd9b65822c55cf7(l, lid0, live);
	x4 = i225409e879c226f2(l, lid0, live, x0);
	let t0 = addrs_w(x4, live);
	let t1 = x0 + splat64(632u64);
	x5 = lda_u32(t1, live);
	let t2: R<2> = lo(x3);
	x6 = t2 & x5;
	x7 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
	let mut t3 = live;
	let mut t4 = Z2;
	loop {
		let t5 = splat(if true { u32::MAX } else { 0 });
		t3 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t3[r], t4[r]), t5[r])));
		if !any(&t3) { break; }
		let mut t6 = Z2;
		let t7: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x6[r])));
		let t8: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x6[r])));
		let t9 = cat_w(t7, t8);
		let t10 = x4 + t9;
		let t11: R<2>;
		let t12 = bits(&t3);
		if t12.count_ones() <= 2 {
			let t13 = words4(t10);
			let mut t14 = [0u32; 8];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = icb00ca30815f117c(l, lid0, splat(u32::MAX), ((t13[8 + j] as u64) << 32 | t13[j] as u64) as u64 as usize as *const u8);
				t14[j] = t16;
			}
			t11 = regs2(t14);
		} else {
			t11 = ib6e985dd9d3ad122(l, lid0, t3, t10);
		}
		x8 = t11;
		let t17 = Z2;
		let t18 = ceq_r(x8, t17);
		let t19 = t3 & t18;
		if any(&t19) {
			let t20: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x6[r])));
			let t21: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x6[r])));
			let t22 = cat_w(t20, t21);
			let t23 = x4 + t22;
			let t24 = splat(1u32);
			let t25 = x1 + t24;
			let t26 = ife9d57c6dc79fc4e(l, lid0, t19, t23, t17, t25);
			x8 = bsl_r(t19, t26, x8);
			let t27 = ceq_r(x8, t17);
			let t28 = t19 & t27;
			if any(&t28) {
				let t29 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				x7 = bsl_r(t28, t29, x7);
				t4 = t4 | t28;
			}
			let t30: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t19[r], live[r]), t4[r]), t6[r])));
			if any(&t30) {
				let t31 = splat(4294967295u32);
				let t32 = ceq_r(x8, t31);
				let t33 = t30 & t32;
				if any(&t33) {
					t6 = t6 | t33;
				}
			}
		}
		let t34: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t3[r], live[r]), t4[r]), t6[r])));
		if any(&t34) {
			let t35 = bits(&t34);
			if t35.count_ones() <= 2 {
				let mut t36 = t35;
				while t36 != 0 {
					let j = t36.trailing_zeros() as usize;
					t36 &= t36 - 1;
					idcd9b65822c55cf7(l, lid0, splat(u32::MAX));
				}
			} else {
				idcd9b65822c55cf7(l, lid0, t34);
			}
			let t37 = splat(1u32);
			let t38 = x8 - t37;
			let t39: R<2>;
			let t40 = bits(&t34);
			if t40.count_ones() <= 2 {
				let t41 = words4(x0);
				let t42 = words2(t38);
				let t43 = words2(x1);
				let mut t44 = [0u32; 8];
				let mut t45 = t40;
				while t45 != 0 {
					let j = t45.trailing_zeros() as usize;
					t45 &= t45 - 1;
					let t46 = i5eb7d00ccccb48d8(l, lid0, splat(u32::MAX), ((t41[8 + j] as u64) << 32 | t41[j] as u64) as usize as *const u8, t42[j], t43[j]);
					t44[j] = if t46 { u32::MAX } else { 0 };
				}
				t39 = regs2(t44);
			} else {
				t39 = ib31cdc434f95ab52(l, lid0, t34, x0, t38, x1);
			}
			let t47 = t34 & t39;
			if any(&t47) {
				t4 = t4 | t47;
			}
			let t48: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t34[r], live[r]), t4[r]), t6[r])));
			if any(&t48) {
				let t49 = x6 + t37;
				let t50 = t49 & x5;
				x6 = bsl_r(t48, t50, x6);
			}
		}
		let t51: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t3[r], live[r]), t4[r])));
	}
	let t52 = x0 + splat64(608u64);
	let t53 = lda_u64(t52, live);
	let t54 = splat(4u32);
	let t55 = t54 * x1;
	let t56: R<2> = lo(t55);
	let t57 = t53 + cat_w(t56, Z2);
	let t58 = x0 + t57;
	sta_u32(t58, live, x6);
	let t59 = live & x7;
	if any(&t59) {
		x9 = 0u32;
		let t60: R<2>;
		let t61 = bits(&t59);
		if t61.count_ones() <= 2 {
			let t62 = words4(x0);
			let mut t63 = [0u32; 8];
			let mut t64 = t61;
			while t64 != 0 {
				let j = t64.trailing_zeros() as usize;
				t64 &= t64 - 1;
				let t65 = i41f7a573c6422e95(l, lid0, splat(u32::MAX), ((t62[8 + j] as u64) << 32 | t62[j] as u64) as usize as *const u8);
				t63[j] = t65;
			}
			t60 = regs2(t63);
		} else {
			t60 = i61236e0dd72aa90f(l, lid0, t59, x0);
		}
		x10 = t60;
		loop {
			let t66 = splat(x9);
			let t67 = clt_r(t66, x10);
			let t68 = t67 & t59;
			if !any(&t68) { break; }
			let mut t69 = Z2;
			let t70 = x0 + splat64(648u32.wrapping_add(8u32.wrapping_mul(x9)) as u64);
			x11 = lda_u64(t70, t59);
			let t71 = eq64(x11, splat64(0u64));
			let t72 = t71 & t59;
			if any(&t72) {
				t69 = t69 | t59;
			}
			let t73: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t59[r], live[r]), t69[r])));
			if any(&t73) {
				let t74 = x0 + x11;
				let t75: R<4>;
				let t76 = bits(&t73);
				if t76.count_ones() <= 2 {
					let t77 = words4(x0);
					let t78 = words2(x1);
					let mut t79 = [0u32; 16];
					let mut t80 = t76;
					while t80 != 0 {
						let j = t80.trailing_zeros() as usize;
						t80 &= t80 - 1;
						let t81 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t77[8 + j] as u64) << 32 | t77[j] as u64) as usize as *const u8, t78[j], x9);
						let t82: u64 = t81 as u64;
						t79[j] = t82 as u32;
						t79[8 + j] = (t82 >> 32) as u32;
					}
					t75 = regs4(t79);
				} else {
					let t83 = splat(x9);
					t75 = i1c5ec8f209decd30(l, lid0, t73, x0, x1, t83);
				}
				let t84: R<2>;
				let t85 = bits(&t73);
				if t85.count_ones() <= 2 {
					let t86 = words4(t75);
					let t87 = words2(x5);
					let mut t88 = [0u32; 8];
					let mut t89 = t85;
					while t89 != 0 {
						let j = t89.trailing_zeros() as usize;
						t89 &= t89 - 1;
						let t90 = i0564154e4e0dd4d3(l, lid0, splat(u32::MAX), ((t86[8 + j] as u64) << 32 | t86[j] as u64) as i64, t87[j]);
						t88[j] = t90;
					}
					t84 = regs2(t88);
				} else {
					t84 = i6d69a71eb8b38c81(l, lid0, t73, t75, x5);
				}
				let t91: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t84[r])));
				let t92: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t84[r])));
				let t93 = cat_w(t91, t92);
				let t94 = t74 + t93;
				let t95 = splat(1u32);
				let t96 = x1 + t95;
				x12 = ie4fc8ca953bb18c1(l, lid0, t73, t94, t96);
				let t97: R<4>;
				let t98 = bits(&t73);
				if t98.count_ones() <= 2 {
					let t99 = words4(x11);
					let t100 = words2(x5);
					let mut t101 = [0u32; 16];
					let mut t102 = t98;
					while t102 != 0 {
						let j = t102.trailing_zeros() as usize;
						t102 &= t102 - 1;
						let t103 = ie86df168e04c778f(l, lid0, splat(u32::MAX), (t99[8 + j] as u64) << 32 | t99[j] as u64, t100[j]);
						let t104: u64 = t103;
						t101[j] = t104 as u32;
						t101[8 + j] = (t104 >> 32) as u32;
					}
					t97 = regs4(t101);
				} else {
					t97 = ib9319917d47ffa77(l, lid0, t73, x11, x5);
				}
				let t105 = t54 * x1;
				let t106: R<2> = lo(t105);
				let t107 = t97 + cat_w(t106, Z2);
				let t108 = x0 + t107;
				sta_u32(t108, t73, x12);
			}
			let t109 = x9;
			x9 = x9.wrapping_add(1u32);
		}
	}
	let t110 = splat(0i32 as u32);
	let t111: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x2[r]), vreinterpretq_s32_u32(t110[r]))));
	let t112 = live & t111;
	{
		x13 = 0u32;
		let t113: R<2>;
		let t114 = bits(&t112);
		if t114.count_ones() <= 2 {
			let t115 = words4(x0);
			let mut t116 = [0u32; 8];
			let mut t117 = t114;
			while t117 != 0 {
				let j = t117.trailing_zeros() as usize;
				t117 &= t117 - 1;
				let t118 = i41f7a573c6422e95(l, lid0, splat(u32::MAX), ((t115[8 + j] as u64) << 32 | t115[j] as u64) as usize as *const u8);
				t116[j] = t118;
			}
			t113 = regs2(t116);
		} else {
			t113 = i61236e0dd72aa90f(l, lid0, t112, x0);
		}
		x14 = t113;
		loop {
			let t119 = splat(x13);
			let t120 = clt_r(t119, x14);
			let t121 = t120 & t112;
			if !any(&t121) { break; }
			let t122: R<4>;
			let t123 = bits(&t112);
			if t123.count_ones() <= 2 {
				let t124 = words4(x0);
				let t125 = words2(x1);
				let mut t126 = [0u32; 16];
				let mut t127 = t123;
				while t127 != 0 {
					let j = t127.trailing_zeros() as usize;
					t127 &= t127 - 1;
					let t128 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t124[8 + j] as u64) << 32 | t124[j] as u64) as usize as *const u8, t125[j], x13);
					let t129: u64 = t128 as u64;
					t126[j] = t129 as u32;
					t126[8 + j] = (t129 >> 32) as u32;
				}
				t122 = regs4(t126);
			} else {
				let t130 = splat(x13);
				t122 = i1c5ec8f209decd30(l, lid0, t112, x0, x1, t130);
			}
			x15 = t122;
			let t131 = x0 + splat64(376u32.wrapping_add(x13) as u64);
			let t132 = lda_u8(t131, t112);
			let t133 = splat(1u32);
			x16 = ceq_r(t132, t133);
			x17 = x15 ^ splat64(9223372036854775808u64);
			let mut t134 = Z2;
			let t135 = t112 & x16;
			let t136 = t112 & !x16;
			{
				let t137: R<2> = lo(x17);
				t134 = bsl_r(t135, t137, t134);
			}
			{
				let t138: R<2> = lo(x15);
				let t139 = splat(2147483648u32);
				let t140 = t138 ^ t139;
				t134 = bsl_r(t136, t140, t134);
			}
			x18 = t134;
			let mut t141 = Z2;
			let t142 = t112 & x16;
			let t143 = t112 & !x16;
			{
				let t144 = shr64(x17, 32u64 as u32);
				let t145: R<2> = lo(t144);
				t141 = bsl_r(t142, t145, t141);
			}
			{
				let t146 = Z2;
				t141 = bsl_r(t143, t146, t141);
			}
			x19 = t141;
			let t147 = x0 + splat64(776u64);
			x20 = t147 + splat64(16u32.wrapping_mul(x13) as u64);
			let t148 = addrs_w(x20, t112);
			let t149: R<2>;
			let t150 = bits(&t112);
			if t150.count_ones() <= 2 {
				let t151 = words4(x20);
				let mut t152 = [0u32; 8];
				let mut t153 = t150;
				while t153 != 0 {
					let j = t153.trailing_zeros() as usize;
					t153 &= t153 - 1;
					let t154 = icb00ca30815f117c(l, lid0, splat(u32::MAX), ((t151[8 + j] as u64) << 32 | t151[j] as u64) as usize as *const u8);
					t152[j] = t154;
				}
				t149 = regs2(t152);
			} else {
				t149 = ib6e985dd9d3ad122(l, lid0, t112, x20);
			}
			let t155 = clt_r(x18, t149);
			let t156 = t112 & t155;
			{
				let t157 = i30f3bc89144e4eaa(l, lid0, t156, x20, x18);
			}
			let t158 = x20 + splat64(1u64.wrapping_mul(4u64));
			let t159: [usize; 8] = core::array::from_fn(|j| t148[j].wrapping_add(1u64.wrapping_mul(4u64) as u64 as usize));
			let t160: R<2>;
			let t161 = bits(&t112);
			if t161.count_ones() <= 2 {
				let t162 = words4(t158);
				let mut t163 = [0u32; 8];
				let mut t164 = t161;
				while t164 != 0 {
					let j = t164.trailing_zeros() as usize;
					t164 &= t164 - 1;
					let t165 = icb00ca30815f117c(l, lid0, splat(u32::MAX), ((t162[8 + j] as u64) << 32 | t162[j] as u64) as u64 as usize as *const u8);
					t163[j] = t165;
				}
				t160 = regs2(t163);
			} else {
				t160 = ib6e985dd9d3ad122(l, lid0, t112, t158);
			}
			let t166 = cgt_r(x18, t160);
			let t167 = t112 & t166;
			{
				let t168 = x20 + splat64(1u64.wrapping_mul(4u64));
				let t169: [usize; 8] = core::array::from_fn(|j| t148[j].wrapping_add(1u64.wrapping_mul(4u64) as u64 as usize));
				let t170 = i574d8ee121029aee(l, lid0, t167, t168, x18);
			}
			let t171 = x20 + splat64(2u64.wrapping_mul(4u64));
			let t172: [usize; 8] = core::array::from_fn(|j| t148[j].wrapping_add(2u64.wrapping_mul(4u64) as u64 as usize));
			let t173: R<2>;
			let t174 = bits(&t112);
			if t174.count_ones() <= 2 {
				let t175 = words4(t171);
				let mut t176 = [0u32; 8];
				let mut t177 = t174;
				while t177 != 0 {
					let j = t177.trailing_zeros() as usize;
					t177 &= t177 - 1;
					let t178 = icb00ca30815f117c(l, lid0, splat(u32::MAX), ((t175[8 + j] as u64) << 32 | t175[j] as u64) as u64 as usize as *const u8);
					t176[j] = t178;
				}
				t173 = regs2(t176);
			} else {
				t173 = ib6e985dd9d3ad122(l, lid0, t112, t171);
			}
			let t179 = clt_r(x19, t173);
			let t180 = t112 & t179;
			{
				let t181 = x20 + splat64(2u64.wrapping_mul(4u64));
				let t182: [usize; 8] = core::array::from_fn(|j| t148[j].wrapping_add(2u64.wrapping_mul(4u64) as u64 as usize));
				let t183 = i30f3bc89144e4eaa(l, lid0, t180, t181, x19);
			}
			let t184 = x20 + splat64(3u64.wrapping_mul(4u64));
			let t185: [usize; 8] = core::array::from_fn(|j| t148[j].wrapping_add(3u64.wrapping_mul(4u64) as u64 as usize));
			let t186: R<2>;
			let t187 = bits(&t112);
			if t187.count_ones() <= 2 {
				let t188 = words4(t184);
				let mut t189 = [0u32; 8];
				let mut t190 = t187;
				while t190 != 0 {
					let j = t190.trailing_zeros() as usize;
					t190 &= t190 - 1;
					let t191 = icb00ca30815f117c(l, lid0, splat(u32::MAX), ((t188[8 + j] as u64) << 32 | t188[j] as u64) as u64 as usize as *const u8);
					t189[j] = t191;
				}
				t186 = regs2(t189);
			} else {
				t186 = ib6e985dd9d3ad122(l, lid0, t112, t184);
			}
			let t192 = cgt_r(x19, t186);
			let t193 = t112 & t192;
			{
				let t194 = x20 + splat64(3u64.wrapping_mul(4u64));
				let t195: [usize; 8] = core::array::from_fn(|j| t148[j].wrapping_add(3u64.wrapping_mul(4u64) as u64 as usize));
				let t196 = i574d8ee121029aee(l, lid0, t193, t194, x19);
			}
			let t197 = x13;
			x13 = x13.wrapping_add(1u32);
		}
	}
	let t198 = i5ec5b396dcd46c47(l, lid0, live, x0);
	let t199: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x6[r])));
	let t200: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x6[r])));
	let t201 = cat_w(t199, t200);
	let t202 = t198 + t201;
	x21 = i1e5b5188ef48fa5e(l, lid0, live, t202, x2);
	let t203 = ceq_r(x21, t110);
	let t204 = cne_r(x2, t110);
	let t205 = t203 & t204;
	let mut t206 = Z2;
	let t207 = live & t205;
	let t208 = live & !t205;
	{
		let t209 = splat(1i32 as u32);
		t206 = bsl_r(t207, t209, t206);
	}
	{
		t206 = bsl_r(t208, t110, t206);
	}
	let t210 = cne_r(x21, t110);
	let t211 = x21 + x2;
	let t212 = ceq_r(t211, t110);
	let t213 = t210 & t212;
	let mut t214 = Z2;
	let t215 = live & t213;
	let t216 = live & !t213;
	{
		let t217 = splat(1i32 as u32);
		t214 = bsl_r(t215, t217, t214);
	}
	{
		t214 = bsl_r(t216, t110, t214);
	}
	x22 = t206 - t214;
	let t218 = cne_r(x22, t110);
	let t219 = live & t218;
	{
		let t220 = x0 + splat64(644u64);
		let t221 = i1e5b5188ef48fa5e(l, lid0, t219, t220, x22);
	}
	let t222 = sx64(x2);
	x23 = x3 * t222;
	let t223 = x0 + splat64(636u64);
	let t224: R<2> = lo(x23);
	x24 = i1e5b5188ef48fa5e(l, lid0, live, t223, t224);
	let t225: R<2> = lo(x23);
	let t226 = x24 + t225;
	let t227 = clt_r(t226, x24);
	let mut t228 = Z2;
	let t229 = live & t227;
	let t230 = live & !t227;
	{
		let t231 = splat(1u32);
		t228 = bsl_r(t229, t231, t228);
	}
	{
		let t232 = Z2;
		t228 = bsl_r(t230, t232, t228);
	}
	x25 = t228;
	let t233 = x0 + splat64(640u64);
	let t234 = shr64(x23, 32u64 as u32);
	let t235: R<2> = lo(t234);
	let t236 = t235 + x25;
	let t237 = i1e5b5188ef48fa5e(l, lid0, live, t233, t236);
}

/// `wave_join_count_items_n`.
#[inline]
pub(super) unsafe fn iae8215d675dc0086(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = ib088d4c63183690b(l, lid0, live, t0);
	return res;
}

/// `wave_gate_lowest_items_n`.
pub(super) unsafe fn iae8bbbbdcee838e6(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: *const u8 = core::ptr::null();
	let mut x7: bool = false;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x6 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let mut t0: bool = (x6.wrapping_add(352usize) as *const u32).read_unaligned() != 0u32;
	if t0 {
		t0 = (x6.wrapping_add(356usize) as *const u32).read_unaligned() == 0u32;
	}
	let mut t1: bool = t0;
	if t1 {
		t1 = (x6.wrapping_add(364usize) as *const u32).read_unaligned() == 1u32;
	}
	x7 = t1;
	let mut t2: bool = (x2 as *const u32).read_unaligned() == 4u32;
	if t2 {
		t2 = x7;
	}
	let t3: u32;
	if t2 {
		t3 = id97af64fc56f8a79(l, lid0, live, x6);
	} else {
		t3 = 0u32;
	}
	res = t3;
	return res;
}

/// `clif_f16_column`.
pub(super) unsafe fn iaeda6d3dce6dac8f(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: u32) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = ie952ef4b7529861b(l, lid0, live, x0, x1, 40u32);
	let t1 = ib57f0828891081c7(l, lid0, live, x0, x1, 0u32);
	x4 = x3.wrapping_mul(t0).wrapping_add(t1);
	if ((x2) == (0u32)) {
		res = x4;
		return res;
	}
	let t2 = ie952ef4b7529861b(l, lid0, live, x0, x1, 4u32);
	x5 = i27dadecff22edf84(l, lid0, live, t2.wrapping_sub(x3.wrapping_shl(10u32 as u32)), 1024u32);
	let t3 = ib57f0828891081c7(l, lid0, live, x0, x1, x2);
	res = x4.wrapping_add(x5.wrapping_mul(t3));
	return res;
}

/// `wv_parent`.
pub(super) unsafe fn iaf0770190a521fdb(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(8u64);
	let t1 = lda_u64(t0, live);
	let t2 = x0 + splat64(40u64);
	x2 = i1c8cc5d5b29e0c7f(l, lid0, live, t1, t2, x1);
	let t3 = splat(4294967295u32);
	let t4 = ceq_r(x2, t3);
	let mut t5 = Z2;
	let t6 = live & t4;
	let t7 = live & !t4;
	{
		t5 = bsl_r(t6, t3, t5);
	}
	{
		t5 = bsl_r(t7, x2, t5);
	}
	res = t5;
	return res;
}

/// `rel_get`.
#[inline]
pub(super) unsafe fn iafb2cfadabd7f763(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	res = i86f245fc0d0797d7(l, lid0, live, x0, 0u32, x1, x2, 0u64);
	return res;
}

/// `layer_get`.
pub(super) unsafe fn iafd14c18336caf38(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>) -> R<4> {
    let a0: *const u8 = (x0.wrapping_add(72usize) as *const *const u8).read_unaligned();
    let a1: bool = (x0.wrapping_add(64usize) as *const bool).read_unaligned();
    let a2: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a3: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a4: *const u8 = (x0.wrapping_add(32usize) as *const *const u8).read_unaligned();
    let a5: u32 = (x0.wrapping_add(40usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	ied0335fec0661bcb(l, lid0, live, a0, 1u32);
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

/// `sk_atomic_less`.
pub(super) unsafe fn iaff159e42d515186(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: R<2>) {
	let [mut x2, mut x3] = [Z2; 2];
	let mut x1 = Z4;
	let mut live = k;
	if !any(&live) { return; }
	let t0: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x0i[r])));
	let t1: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x0i[r])));
	let t2 = cat_w(t0, t1);
	let t3 = splat64(x0b as usize as u64) + t2;
	x1 = cat_w(lo(t3), hi(t3));
	x2 = lda_u32(x1, live);
	let mut t4 = live;
	loop {
		let t5 = Z2;
		let t6 = cne_r(x2, t5);
		t4 = t4 & t6;
		if !any(&t4) { break; }
		let t7 = splat(1u32);
		let t8 = x2 - t7;
		x3 = ife9d57c6dc79fc4e(l, lid0, t4, x1, x2, t8);
		let t9 = ceq_r(x3, x2);
		let t10 = t4 & t9;
		{
			live = live & !t10;
		}
		let t11 = t4 & live;
		if any(&t11) {
			x2 = x3;
		}
		let t12 = t4 & live;
		t4 = t4 & live;
	}
}

/// `k0_pass_keep_inner`.
pub(super) unsafe fn ib029339da05b2148(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x15: *const u8 = core::ptr::null();
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: *const u8 = core::ptr::null();
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x27: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: bool = false;
	let mut x34: u32 = 0;
	let mut x37: u32 = 0;
	let mut x38: u32 = 0;
	let mut x46: u32 = 0;
	let mut x47: u32 = 0;
	let mut x51: u32 = 0;
	let mut x52: u32 = 0;
	let [mut x19, mut x28, mut x29, mut x35, mut x36, mut x39, mut x40, mut x41, mut x42, mut x45, mut x48, mut x49, mut x50, mut x43_0, mut x44_0, mut x43_4, mut x44_4] = [Z2; 17];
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
	x15 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	if (((x15.wrapping_add(320usize) as *const u64).read_unaligned()) != (18446744073709551615u64)) {
		return;
	}
	x16 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
		i33c4e8cd5e2c45f5(l, lid0, splat(u32::MAX));
		x20 = 0u32;
		't15: loop {
			if !(x20 < 9u32) { break; }
			if (((x15.wrapping_add((((352u32).wrapping_add((4u32).wrapping_mul(x20))) as u64) as usize) as *const u32).read_unaligned()) == (4294967295u32)) {
				return;
			}
			let t16 = x20;
			x20 = x20.wrapping_add(1u32);
		}
		x21 = ib13af61765e5a2b3(l, lid0, splat(u32::MAX), arg0, arg2);
		x22 = i6416d751ff0676a5(l, lid0, splat(u32::MAX), x21);
		x23 = i73aee4535311dec9(l, lid0, splat(u32::MAX), x15, x22);
		x24 = 32u32.wrapping_add(43u32 & (!7u32));
		x25 = 0u32;
		x26 = 0u32;
		loop {
			if !(x26 < x22) { break; }
			x27 = x9.wrapping_add(x26);
			let t17 = iota(x27);
			let t18 = splat(x22);
			let t19 = clt_r(t17, t18);
			let mut t20: R<2> = t19;
			if any(&t19) {
				let t21: R<4>;
				let t22 = bits(&t19);
				if t22.count_ones() <= 2 {
					let mut t23 = [0u32; 16];
					let mut t24 = t22;
					while t24 != 0 {
						let j = t24.trailing_zeros() as usize;
						t24 &= t24 - 1;
						let t25 = i3fb2d955a343f832(l, lid0, splat(u32::MAX), x21, x27.wrapping_add(j as u32));
						let t26: u64 = t25 as u64;
						t23[j] = t26 as u32;
						t23[8 + j] = (t26 >> 32) as u32;
					}
					t21 = regs4(t23);
				} else {
					t21 = i0f38248479890c42(l, lid0, t19, x21, t17);
				}
				let t27: R<2> = lo(t21);
				let t28: R<2>;
				let t29 = bits(&t19);
				if t29.count_ones() <= 2 {
					let t30 = words2(t27);
					let mut t31 = [0u32; 8];
					let mut t32 = t29;
					while t32 != 0 {
						let j = t32.trailing_zeros() as usize;
						t32 &= t32 - 1;
						let t33 = ie1e7791e88d68590(l, lid0, splat(u32::MAX), x16, t30[j]);
						t31[j] = t33;
					}
					t28 = regs2(t31);
				} else {
					t28 = i05850a8de96eae8d(l, lid0, t19, x16, t27);
				}
				let t34 = splat(4294967295u32);
				let t35 = ceq_r(t28, t34);
				t20 = bsl_r(t19, t35, t20);
			}
			x28 = t20;
			let mut t36 = Z2;
			let t37 = !x28;
			{
				let t38 = splat(1u32);
				t36 = bsl_r(x28, t38, t36);
			}
			{
				let t39 = Z2;
				t36 = bsl_r(t37, t39, t36);
			}
			let t40 = i095ce40603a4dd25(l, lid0, splat(u32::MAX), t36, x9, x10, arg8);
			x25 = x25.wrapping_add(t40);
			x26 = x26.wrapping_add(x10);
		}
		let t41 = splat(x25);
		x25 = ie582e0d07ffefe09(l, lid0, splat(u32::MAX), t41, x9, arg8);
		let t42 = Z2;
		x29 = t42;
		if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
		} else {
			let t43 = iota(x9);
			let t44 = ceq_r(t43, t42);
			let t45 = live & t44;
			{
				let t46: R<2>;
				let t47 = bits(&t45);
				let mut t48 = [0u32; 8];
				let mut t49 = t47;
				while t49 != 0 {
					let j = t49.trailing_zeros() as usize;
					t49 &= t49 - 1;
					let t50 = i1423e850b4f1c39f(l, lid0, x16, x25);
					t48[j] = t50;
				}
				t46 = regs2(t48);
				x29 = bsl_r(t45, t46, x29);
			}
		}
		x30 = ie582e0d07ffefe09(l, lid0, splat(u32::MAX), x29, x9, arg8);
		x31 = ie8c4148a3aa998d1(l, lid0, splat(u32::MAX), x16, x25);
		let t51 = if6cfa2182ee8fe25(l, lid0, splat(u32::MAX), x16);
		let t52: u32;
		if ((x31) != (t51)) {
			t52 = 32u32.wrapping_add(4u32.wrapping_mul(x31));
		} else {
			t52 = 0u32;
		}
		x32 = t52;
		let t53: u64 = 384u64.wrapping_add((x16.wrapping_add(352usize) as *const u64).read_unaligned()).wrapping_add(x32 as u64).wrapping_add((x25.wrapping_sub(x30) as u64).wrapping_mul(x24 as u64));
		x33 = i8e0c80718530827d(l, lid0, splat(u32::MAX), arg5, 13u32, t53);
		let t54: u32;
		if x33 {
			t54 = 1u32;
		} else {
			t54 = 0u32;
		}
		let t55 = splat(t54);
		let t56 = i2e0b654f51d69200(l, lid0, splat(u32::MAX), t55, x9, x10, arg8);
		let t57 = splat(t56);
		let t58 = ie582e0d07ffefe09(l, lid0, splat(u32::MAX), t57, x9, arg8);
		if ((t58) == (0u32)) {
			return;
		}
		if ((x32) != (0u32)) {
			i2aab61c1047d938d(l, lid0, splat(u32::MAX), x16, x31, x9, x10);
		}
		x34 = 384u32.wrapping_add((x16.wrapping_add(352usize) as *const u64).read_unaligned() as u32);
		x35 = t42;
		x36 = t42;
		x37 = 0u32;
		loop {
			if !(x37 < x22) { break; }
			x38 = x9.wrapping_add(x37);
			x39 = t42;
			let t59 = splat(4294967295u32);
			x40 = t59;
			x41 = t42;
			if (((x38) as u64 + 7) <= u32::MAX as u64 && ((x38) as u64) >= ((x22) as u64)) {
			} else if ((x38) as u64 + 7) < ((x22) as u64) {
				let t60 = iota(x38);
				let t61 = i0f38248479890c42(l, lid0, splat(u32::MAX), x21, t60);
				x39 = lo(t61);
				x40 = i05850a8de96eae8d(l, lid0, splat(u32::MAX), x16, x39);
				let t62: R<2>;
				if (4u32) == 4u32 && ((x38.wrapping_mul(4u32).wrapping_add(428u32)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 {
					let t63 = (x15 as *const u8).add((x38.wrapping_mul(4u32).wrapping_add(428u32) as usize) * 1);
					t62 = R(core::array::from_fn(|r| vld1q_u32((t63 as *const u32).add(4 * r))));
				} else {
					let mut t64 = Z2;
					if ((x38.wrapping_mul(4u32).wrapping_add(428u32)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 {
						let t65 = (x15 as *const u8).add((x38.wrapping_mul(4u32).wrapping_add(428u32) as usize) * 1);
						let t66 = (4u32 as usize) * 1;
						t64 = ldj_u32(|j| t65.add(j * t66) as *const u8);
					} else {
						let t67: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x38.wrapping_mul(4u32).wrapping_add(428u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
						t64 = ld_u32(x15 as *const u8, t67, 1);
					}
					t62 = t64;
				}
				x41 = t62;
			} else {
				let t68 = iota(x38);
				let t69 = splat(x22);
				let t70 = clt_r(t68, t69);
				let t71 = live & t70;
				if any(&t71) {
					let t72: R<4>;
					let t73 = bits(&t71);
					if t73.count_ones() <= 2 {
						let mut t74 = [0u32; 16];
						let mut t75 = t73;
						while t75 != 0 {
							let j = t75.trailing_zeros() as usize;
							t75 &= t75 - 1;
							let t76 = i3fb2d955a343f832(l, lid0, splat(u32::MAX), x21, x38.wrapping_add(j as u32));
							let t77: u64 = t76 as u64;
							t74[j] = t77 as u32;
							t74[8 + j] = (t77 >> 32) as u32;
						}
						t72 = regs4(t74);
					} else {
						t72 = i0f38248479890c42(l, lid0, t71, x21, t68);
					}
					let t78: R<2> = lo(t72);
					x39 = bsl_r(t71, t78, x39);
					let t79: R<2>;
					let t80 = bits(&t71);
					if t80.count_ones() <= 2 {
						let t81 = words2(x39);
						let mut t82 = [0u32; 8];
						let mut t83 = t80;
						while t83 != 0 {
							let j = t83.trailing_zeros() as usize;
							t83 &= t83 - 1;
							let t84 = ie1e7791e88d68590(l, lid0, splat(u32::MAX), x16, t81[j]);
							t82[j] = t84;
						}
						t79 = regs2(t82);
					} else {
						t79 = i05850a8de96eae8d(l, lid0, t71, x16, x39);
					}
					x40 = bsl_r(t71, t79, x40);
					let t85: R<2>;
					if (4u32) == 4u32 && ((x38.wrapping_mul(4u32).wrapping_add(428u32)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t71) {
						let t86 = (x15 as *const u8).add((x38.wrapping_mul(4u32).wrapping_add(428u32) as usize) * 1);
						t85 = R(core::array::from_fn(|r| vld1q_u32((t86 as *const u32).add(4 * r))));
					} else {
						let mut t87 = Z2;
						if ((x38.wrapping_mul(4u32).wrapping_add(428u32)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t71) {
							let t88 = (x15 as *const u8).add((x38.wrapping_mul(4u32).wrapping_add(428u32) as usize) * 1);
							let t89 = (4u32 as usize) * 1;
							t87 = ldj_u32(|j| t88.add(j * t89) as *const u8);
						} else {
							let t90: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x38.wrapping_mul(4u32).wrapping_add(428u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
							let t91 = ix_on(t71, t90);
							t87 = ld_u32(x15 as *const u8, t91, 1);
						}
						t85 = t87;
					}
					x41 = bsl_r(t71, t85, x41);
				}
			}
			let t92 = ceq_r(x40, t59);
			let t93 = iota(x38);
			let t94 = splat(x22);
			let t95 = clt_r(t93, t94);
			x42 = t95 & t92;
			let mut t96 = Z2;
			let t97 = !x42;
			{
				let t98 = splat(1u32);
				t96 = bsl_r(x42, t98, t96);
			}
			{
				t96 = bsl_r(t97, t42, t96);
			}
			let t99 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), t96, x9, x10, arg8);
			let t100 = iota(0u32);
			x43_0 = ld_u32((t99.as_ptr() as *const u8) as *const u8, t100, 8);
			x43_4 = ld_u32((t99.as_ptr() as *const u8).wrapping_add(4) as *const u8, t100, 8);
			let t101 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), x41, x9, x10, arg8);
			x44_0 = ld_u32((t101.as_ptr() as *const u8) as *const u8, t100, 8);
			x44_4 = ld_u32((t101.as_ptr() as *const u8).wrapping_add(4) as *const u8, t100, 8);
			let t102 = splat(x30);
			let t103 = clt_r(x36, t102);
			let mut t104 = Z2;
			let t105 = !t103;
			{
				let t106 = splat(x30);
				let t107 = t106 - x36;
				let t108 = clt_r(t107, x43_4);
				let mut t109 = Z2;
				let t110 = t103 & t108;
				let t111 = t103 & !t108;
				{
					let t112 = splat(x30);
					let t113 = t112 - x36;
					t109 = bsl_r(t110, t113, t109);
				}
				{
					t109 = bsl_r(t111, x43_4, t109);
				}
				t104 = bsl_r(t103, t109, t104);
			}
			{
				t104 = bsl_r(t105, t42, t104);
			}
			x45 = t104;
			if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
			} else {
				let t114 = iota(x9);
				let t115 = ceq_r(t114, t42);
				let t116 = live & t115;
				{
					x46 = 0u32;
					let mut t117 = t116;
					loop {
						let t118 = splat(x46);
						let t119 = clt_r(t118, x45);
						t117 = t117 & t119;
						if !any(&t117) { break; }
						x47 = (x16.wrapping_add(376usize) as *const u64).read_unaligned() as u32;
						if any(&t117) { (arg8_x7.wrapping_add((1u32.wrapping_add(x46) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x47); }
						if any(&t117) { (x16.wrapping_add(376usize) as *mut u64).write_unaligned((x16.wrapping_add((x47.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned() as u64); }
						let t120 = t117 & live;
						let t121 = x46;
						x46 = x46.wrapping_add(1u32);
					}
				}
			}
			i33c4e8cd5e2c45f5(l, lid0, splat(u32::MAX));
			if (((x38) as u64 + 7) <= u32::MAX as u64 && ((x38) as u64) >= ((x22) as u64)) {
			} else if ((x38) as u64 + 7) < ((x22) as u64) {
				x48 = x36 + x43_0;
				let t122 = cne_r(x40, t59);
				let mut t123 = Z2;
				let t124 = !t122;
				{
					t123 = bsl_r(t122, x40, t123);
				}
				if any(&t124) {
					let t125 = splat(x30);
					let t126 = clt_r(x48, t125);
					let mut t127 = Z2;
					let t128 = t124 & t126;
					let t129 = t124 & !t126;
					if any(&t128) {
						let t130 = splat(1u32);
						let t131 = t130 + x43_0;
						let t132 = ix_on(t128, t131);
						let t133 = arg8_x7 as *const u32;
						let mut t134 = Z2;
						let t135 = words2(t132);
						t134 = ldj_u32(|j| t133.add(t135[j] as usize) as *const u8);
						t127 = bsl_r(t128, t134, t127);
					}
					{
						let t136 = splat(x30);
						let t137 = x48 - t136;
						let t138 = splat(x24);
						let t139 = t137 * t138;
						let t140 = splat(x34);
						let t141 = t140 + t139;
						t127 = bsl_r(t129, t141, t127);
					}
					t123 = bsl_r(t124, t127, t123);
				}
				x49 = t123;
				x50 = x35 + x44_0;
				let t142 = splat(4u32);
				let t143 = x49 + t142;
				let t144 = words2(t143);
				stjf_u32(t42, |j| (x16 as *mut u8).add(t144[j] as usize * 1));
				x51 = 0u32;
				loop {
					if !(x51 < 4u32) { break; }
					let t145 = splat(0u16 as u32);
					let t146 = words2(x49);
					stjf_u16(t145, |j| (x16.wrapping_add(8u64 as usize).wrapping_add((2u32.wrapping_mul(x51) as u64) as usize) as *mut u8).add(t146[j] as usize * 1));
					let t147 = x51;
					x51 = x51.wrapping_add(1u32);
				}
				let t148 = splat(24u32);
				let t149 = x49 + t148;
				let t150 = splat(9u32);
				let t151 = words2(t149);
				stjf_u32(t150, |j| (x16 as *mut u8).add(t151[j] as usize * 1));
				let t152 = splat(28u32);
				let t153 = x49 + t152;
				let t154 = words2(t153);
				stjf_u32(t42, |j| (x16 as *mut u8).add(t154[j] as usize * 1));
				x52 = 0u32;
				loop {
					if !(x52 < 9u32) { break; }
					let t155 = x50 + x41;
					let t156 = ie09770aa80847215(l, lid0, splat(u32::MAX), x15, x22, x23, t155, x52);
					let t157 = ie09770aa80847215(l, lid0, splat(u32::MAX), x15, x22, x23, x50, x52);
					let t158 = t156 - t157;
					let t159 = splat(32u32);
					let t160 = x49 + t159;
					let t161 = splat(4u32.wrapping_mul(x52));
					let t162 = t160 + t161;
					let t163 = words2(t162);
					stjf_u32(t158, |j| (x16 as *mut u8).add(t163[j] as usize * 1));
					let t164 = x52;
					x52 = x52.wrapping_add(1u32);
				}
				let t165 = words2(x49);
				stjf_u32(x39, |j| (x16 as *mut u8).add(t165[j] as usize * 1));
				if any(&x42) {
					i721977ba6ac56a3d(l, lid0, x42, x16, x49);
				}
			} else {
				let t166 = splat(x22);
				let t167 = clt_r(t93, t166);
				let t168 = live & t167;
				if any(&t168) {
					x48 = x36 + x43_0;
					let t169 = cne_r(x40, t59);
					let mut t170 = Z2;
					let t171 = t168 & t169;
					let t172 = t168 & !t169;
					{
						t170 = bsl_r(t171, x40, t170);
					}
					if any(&t172) {
						let t173 = splat(x30);
						let t174 = clt_r(x48, t173);
						let mut t175 = Z2;
						let t176 = t172 & t174;
						let t177 = t172 & !t174;
						if any(&t176) {
							let t178 = splat(1u32);
							let t179 = t178 + x43_0;
							let t180 = ix_on(t176, t179);
							let t181 = arg8_x7 as *const u32;
							let mut t182 = Z2;
							let t183 = words2(t180);
							t182 = ldj_u32(|j| t181.add(t183[j] as usize) as *const u8);
							t175 = bsl_r(t176, t182, t175);
						}
						{
							let t184 = splat(x30);
							let t185 = x48 - t184;
							let t186 = splat(x24);
							let t187 = t185 * t186;
							let t188 = splat(x34);
							let t189 = t188 + t187;
							t175 = bsl_r(t177, t189, t175);
						}
						t170 = bsl_r(t172, t175, t170);
					}
					x49 = t170;
					x50 = x35 + x44_0;
					let t190 = splat(4u32);
					let t191 = x49 + t190;
					let t192 = words2(t191);
					stj_u32(t168, t42, |j| (x16 as *mut u8).add(t192[j] as usize * 1));
					x51 = 0u32;
					loop {
						if !(x51 < 4u32) { break; }
						let t193 = splat(0u16 as u32);
						let t194 = words2(x49);
						stj_u16(t168, t193, |j| (x16.wrapping_add(8u64 as usize).wrapping_add((2u32.wrapping_mul(x51) as u64) as usize) as *mut u8).add(t194[j] as usize * 1));
						let t195 = x51;
						x51 = x51.wrapping_add(1u32);
					}
					let t196 = splat(24u32);
					let t197 = x49 + t196;
					let t198 = splat(9u32);
					let t199 = words2(t197);
					stj_u32(t168, t198, |j| (x16 as *mut u8).add(t199[j] as usize * 1));
					let t200 = splat(28u32);
					let t201 = x49 + t200;
					let t202 = words2(t201);
					stj_u32(t168, t42, |j| (x16 as *mut u8).add(t202[j] as usize * 1));
					x52 = 0u32;
					loop {
						if !(x52 < 9u32) { break; }
						let t203 = x50 + x41;
						let t204: R<2>;
						let t205 = bits(&t168);
						if t205.count_ones() <= 2 {
							let t206 = words2(t203);
							let mut t207 = [0u32; 8];
							let mut t208 = t205;
							while t208 != 0 {
								let j = t208.trailing_zeros() as usize;
								t208 &= t208 - 1;
								let t209 = i199232165f3975d4(l, lid0, splat(u32::MAX), x15, x22, x23, t206[j], x52);
								t207[j] = t209;
							}
							t204 = regs2(t207);
						} else {
							t204 = ie09770aa80847215(l, lid0, t168, x15, x22, x23, t203, x52);
						}
						let t210: R<2>;
						let t211 = bits(&t168);
						if t211.count_ones() <= 2 {
							let t212 = words2(x50);
							let mut t213 = [0u32; 8];
							let mut t214 = t211;
							while t214 != 0 {
								let j = t214.trailing_zeros() as usize;
								t214 &= t214 - 1;
								let t215 = i199232165f3975d4(l, lid0, splat(u32::MAX), x15, x22, x23, t212[j], x52);
								t213[j] = t215;
							}
							t210 = regs2(t213);
						} else {
							t210 = ie09770aa80847215(l, lid0, t168, x15, x22, x23, x50, x52);
						}
						let t216 = t204 - t210;
						let t217 = splat(32u32);
						let t218 = x49 + t217;
						let t219 = splat(4u32.wrapping_mul(x52));
						let t220 = t218 + t219;
						let t221 = words2(t220);
						stj_u32(t168, t216, |j| (x16 as *mut u8).add(t221[j] as usize * 1));
						let t222 = x52;
						x52 = x52.wrapping_add(1u32);
					}
					let t223 = words2(x49);
					stj_u32(t168, x39, |j| (x16 as *mut u8).add(t223[j] as usize * 1));
					let t224 = t168 & x42;
					if any(&t224) {
						i721977ba6ac56a3d(l, lid0, t224, x16, x49);
					}
				}
			}
			x36 = x36 + x43_4;
			x35 = x35 + x44_4;
			i33c4e8cd5e2c45f5(l, lid0, splat(u32::MAX));
			x37 = x37.wrapping_add(x10);
		}
		if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
		} else {
			let t225 = iota(x9);
			let t226 = ceq_r(t225, t42);
			let t227 = live & t226;
			{
				if any(&t227) { (x16.wrapping_add(368usize) as *mut u64).write_unaligned((x16.wrapping_add(368usize) as *const u64).read_unaligned().wrapping_add(x25 as u64)); }
				if ((x25) > (x30)) {
					if any(&t227) { (x16.wrapping_add(352usize) as *mut u64).write_unaligned(x34.wrapping_add(x25.wrapping_sub(x30).wrapping_mul(x24)).wrapping_sub(384u32) as u64); }
				}
			}
		}
	} else {
		let t228 = iota(x9);
		let t229 = Z2;
		let t230 = ceq_r(t228, t229);
		let t231 = live & t230;
		if any(&t231) {
			x18 = 0u32;
			let mut t232 = t231;
			loop {
				let t233: R<2>;
				let t234 = bits(&t232);
				let mut t235 = [0u32; 8];
				let mut t236 = t234;
				while t236 != 0 {
					let j = t236.trailing_zeros() as usize;
					t236 &= t236 - 1;
					let t237 = i2f8ba3661375c634(l, lid0, x17);
					t235[j] = t237;
				}
				t233 = regs2(t235);
				let t238 = splat(x18);
				let t239 = clt_r(t238, t233);
				t232 = t232 & t239;
				if !any(&t232) { break; }
				let mut t240 = Z2;
				let t241: R<4>;
				let t242 = bits(&t232);
				let mut t243 = [0u32; 16];
				let mut t244 = t242;
				while t244 != 0 {
					let j = t244.trailing_zeros() as usize;
					t244 &= t244 - 1;
					let t245 = ic7474d6b40a5db1b(l, lid0, x17, x18);
					let t246: u64 = t245 as u64;
					t243[j] = t246 as u32;
					t243[8 + j] = (t246 >> 32) as u32;
				}
				t241 = regs4(t243);
				let t247: R<2> = lo(t241);
				let t248: R<2>;
				let t249 = bits(&t232);
				let t250 = words2(t247);
				let mut t251 = [0u32; 8];
				let mut t252 = t249;
				while t252 != 0 {
					let j = t252.trailing_zeros() as usize;
					t252 &= t252 - 1;
					let t253 = i69825a8425b8a772(l, lid0, splat(u32::MAX), x16, t250[j]);
					t251[j] = t253;
				}
				t248 = regs2(t251);
				x19 = t248;
				let t254 = splat(4294967295u32);
				let t255 = ceq_r(x19, t254);
				let t256 = t232 & t255;
				if any(&t256) {
					t240 = t240 | t256;
				}
				let t257: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t232[r], live[r]), t240[r])));
				if any(&t257) {
					let t258 = words2(x19);
					stj_u32(t257, t254, |j| (x16 as *mut u8).add(t258[j] as usize * 1));
					let t259 = splat(8u32);
					let t260 = x19 + t259;
					let t261 = splat((x16.wrapping_add(376usize) as *const u64).read_unaligned() as u32);
					let t262 = words2(t260);
					stj_u32(t257, t261, |j| (x16 as *mut u8).add(t262[j] as usize * 1));
					let t263 = words2(x19);
					let t264 = bits(&t257);
					if t264 != 0 { let j = 31 - t264.leading_zeros() as usize; (x16.wrapping_add(376usize) as *mut u64).write_unaligned((t263[j] as usize).wrapping_mul(1) as u64); }
				}
				let t265 = t232 & live;
				let t266 = x18;
				x18 = x18.wrapping_add(1u32);
			}
		}
		i33c4e8cd5e2c45f5(l, lid0, live);
		x20 = 0u32;
		't267: loop {
			if !(x20 < 9u32) { break; }
			if (((x15.wrapping_add((((352u32).wrapping_add((4u32).wrapping_mul(x20))) as u64) as usize) as *const u32).read_unaligned()) == (4294967295u32)) {
				return;
			}
			let t268 = x20;
			x20 = x20.wrapping_add(1u32);
		}
		x21 = ib13af61765e5a2b3(l, lid0, live, arg0, arg2);
		x22 = i6416d751ff0676a5(l, lid0, live, x21);
		x23 = i73aee4535311dec9(l, lid0, live, x15, x22);
		x24 = 32u32.wrapping_add(43u32 & (!7u32));
		x25 = 0u32;
		x26 = 0u32;
		loop {
			if !(x26 < x22) { break; }
			x27 = x9.wrapping_add(x26);
			let t269 = iota(x27);
			let t270 = splat(x22);
			let t271 = clt_r(t269, t270);
			let t272 = live & t271;
			let mut t273: R<2> = t271;
			if any(&t272) {
				let t274: R<4>;
				let t275 = bits(&t272);
				if t275.count_ones() <= 2 {
					let mut t276 = [0u32; 16];
					let mut t277 = t275;
					while t277 != 0 {
						let j = t277.trailing_zeros() as usize;
						t277 &= t277 - 1;
						let t278 = i3fb2d955a343f832(l, lid0, splat(u32::MAX), x21, x27.wrapping_add(j as u32));
						let t279: u64 = t278 as u64;
						t276[j] = t279 as u32;
						t276[8 + j] = (t279 >> 32) as u32;
					}
					t274 = regs4(t276);
				} else {
					t274 = i0f38248479890c42(l, lid0, t272, x21, t269);
				}
				let t280: R<2> = lo(t274);
				let t281: R<2>;
				let t282 = bits(&t272);
				if t282.count_ones() <= 2 {
					let t283 = words2(t280);
					let mut t284 = [0u32; 8];
					let mut t285 = t282;
					while t285 != 0 {
						let j = t285.trailing_zeros() as usize;
						t285 &= t285 - 1;
						let t286 = ie1e7791e88d68590(l, lid0, splat(u32::MAX), x16, t283[j]);
						t284[j] = t286;
					}
					t281 = regs2(t284);
				} else {
					t281 = i05850a8de96eae8d(l, lid0, t272, x16, t280);
				}
				let t287 = splat(4294967295u32);
				let t288 = ceq_r(t281, t287);
				t273 = bsl_r(t272, t288, t273);
			}
			x28 = t273;
			let mut t289 = Z2;
			let t290 = live & x28;
			let t291 = live & !x28;
			{
				let t292 = splat(1u32);
				t289 = bsl_r(t290, t292, t289);
			}
			{
				t289 = bsl_r(t291, t229, t289);
			}
			let t293 = i095ce40603a4dd25(l, lid0, live, t289, x9, x10, arg8);
			x25 = x25.wrapping_add(t293);
			x26 = x26.wrapping_add(x10);
		}
		let t294 = splat(x25);
		x25 = ie582e0d07ffefe09(l, lid0, live, t294, x9, arg8);
		x29 = t229;
		let t295 = ceq_r(t228, t229);
		let t296 = live & t295;
		{
			let t297: R<2>;
			let t298 = bits(&t296);
			let mut t299 = [0u32; 8];
			let mut t300 = t298;
			while t300 != 0 {
				let j = t300.trailing_zeros() as usize;
				t300 &= t300 - 1;
				let t301 = i1423e850b4f1c39f(l, lid0, x16, x25);
				t299[j] = t301;
			}
			t297 = regs2(t299);
			x29 = bsl_r(t296, t297, x29);
		}
		x30 = ie582e0d07ffefe09(l, lid0, live, x29, x9, arg8);
		x31 = ie8c4148a3aa998d1(l, lid0, live, x16, x25);
		let t302 = if6cfa2182ee8fe25(l, lid0, live, x16);
		let t303: u32;
		if ((x31) != (t302)) {
			t303 = 32u32.wrapping_add(4u32.wrapping_mul(x31));
		} else {
			t303 = 0u32;
		}
		x32 = t303;
		let t304: u64 = 384u64.wrapping_add((x16.wrapping_add(352usize) as *const u64).read_unaligned()).wrapping_add(x32 as u64).wrapping_add((x25.wrapping_sub(x30) as u64).wrapping_mul(x24 as u64));
		x33 = i8e0c80718530827d(l, lid0, live, arg5, 13u32, t304);
		let t305: u32;
		if x33 {
			t305 = 1u32;
		} else {
			t305 = 0u32;
		}
		let t306 = splat(t305);
		let t307 = i2e0b654f51d69200(l, lid0, live, t306, x9, x10, arg8);
		let t308 = splat(t307);
		let t309 = ie582e0d07ffefe09(l, lid0, live, t308, x9, arg8);
		if ((t309) == (0u32)) {
			return;
		}
		if ((x32) != (0u32)) {
			i2aab61c1047d938d(l, lid0, live, x16, x31, x9, x10);
		}
		x34 = 384u32.wrapping_add((x16.wrapping_add(352usize) as *const u64).read_unaligned() as u32);
		x35 = t229;
		x36 = t229;
		x37 = 0u32;
		loop {
			if !(x37 < x22) { break; }
			x38 = x9.wrapping_add(x37);
			x39 = t229;
			let t310 = splat(4294967295u32);
			x40 = t310;
			x41 = t229;
			let t311 = iota(x38);
			let t312 = splat(x22);
			let t313 = clt_r(t311, t312);
			let t314 = live & t313;
			if any(&t314) {
				let t315: R<4>;
				let t316 = bits(&t314);
				if t316.count_ones() <= 2 {
					let mut t317 = [0u32; 16];
					let mut t318 = t316;
					while t318 != 0 {
						let j = t318.trailing_zeros() as usize;
						t318 &= t318 - 1;
						let t319 = i3fb2d955a343f832(l, lid0, splat(u32::MAX), x21, x38.wrapping_add(j as u32));
						let t320: u64 = t319 as u64;
						t317[j] = t320 as u32;
						t317[8 + j] = (t320 >> 32) as u32;
					}
					t315 = regs4(t317);
				} else {
					t315 = i0f38248479890c42(l, lid0, t314, x21, t311);
				}
				let t321: R<2> = lo(t315);
				x39 = bsl_r(t314, t321, x39);
				let t322: R<2>;
				let t323 = bits(&t314);
				if t323.count_ones() <= 2 {
					let t324 = words2(x39);
					let mut t325 = [0u32; 8];
					let mut t326 = t323;
					while t326 != 0 {
						let j = t326.trailing_zeros() as usize;
						t326 &= t326 - 1;
						let t327 = ie1e7791e88d68590(l, lid0, splat(u32::MAX), x16, t324[j]);
						t325[j] = t327;
					}
					t322 = regs2(t325);
				} else {
					t322 = i05850a8de96eae8d(l, lid0, t314, x16, x39);
				}
				x40 = bsl_r(t314, t322, x40);
				let t328: R<2>;
				if (4u32) == 4u32 && ((x38.wrapping_mul(4u32).wrapping_add(428u32)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t314) {
					let t329 = (x15 as *const u8).add((x38.wrapping_mul(4u32).wrapping_add(428u32) as usize) * 1);
					t328 = R(core::array::from_fn(|r| vld1q_u32((t329 as *const u32).add(4 * r))));
				} else {
					let mut t330 = Z2;
					if ((x38.wrapping_mul(4u32).wrapping_add(428u32)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t314) {
						let t331 = (x15 as *const u8).add((x38.wrapping_mul(4u32).wrapping_add(428u32) as usize) * 1);
						let t332 = (4u32 as usize) * 1;
						t330 = ldj_u32(|j| t331.add(j * t332) as *const u8);
					} else {
						let t333: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x38.wrapping_mul(4u32).wrapping_add(428u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
						let t334 = ix_on(t314, t333);
						t330 = ld_u32(x15 as *const u8, t334, 1);
					}
					t328 = t330;
				}
				x41 = bsl_r(t314, t328, x41);
			}
			let t335 = ceq_r(x40, t310);
			let t336 = splat(x22);
			let t337 = clt_r(t311, t336);
			x42 = t337 & t335;
			let mut t338 = Z2;
			let t339 = live & x42;
			let t340 = live & !x42;
			{
				let t341 = splat(1u32);
				t338 = bsl_r(t339, t341, t338);
			}
			{
				t338 = bsl_r(t340, t229, t338);
			}
			let t342 = i0f499d605d2cc203(l, lid0, live, t338, x9, x10, arg8);
			let t343 = iota(0u32);
			let t344 = ix_on(live, t343);
			x43_0 = ld_u32((t342.as_ptr() as *const u8) as *const u8, t344, 8);
			let t345 = ix_on(live, t343);
			x43_4 = ld_u32((t342.as_ptr() as *const u8).wrapping_add(4) as *const u8, t345, 8);
			let t346 = i0f499d605d2cc203(l, lid0, live, x41, x9, x10, arg8);
			let t347 = ix_on(live, t343);
			x44_0 = ld_u32((t346.as_ptr() as *const u8) as *const u8, t347, 8);
			let t348 = ix_on(live, t343);
			x44_4 = ld_u32((t346.as_ptr() as *const u8).wrapping_add(4) as *const u8, t348, 8);
			let t349 = splat(x30);
			let t350 = clt_r(x36, t349);
			let mut t351 = Z2;
			let t352 = live & t350;
			let t353 = live & !t350;
			{
				let t354 = splat(x30);
				let t355 = t354 - x36;
				let t356 = clt_r(t355, x43_4);
				let mut t357 = Z2;
				let t358 = t352 & t356;
				let t359 = t352 & !t356;
				{
					let t360 = splat(x30);
					let t361 = t360 - x36;
					t357 = bsl_r(t358, t361, t357);
				}
				{
					t357 = bsl_r(t359, x43_4, t357);
				}
				t351 = bsl_r(t352, t357, t351);
			}
			{
				t351 = bsl_r(t353, t229, t351);
			}
			x45 = t351;
			let t362 = ceq_r(t228, t229);
			let t363 = live & t362;
			{
				x46 = 0u32;
				let mut t364 = t363;
				loop {
					let t365 = splat(x46);
					let t366 = clt_r(t365, x45);
					t364 = t364 & t366;
					if !any(&t364) { break; }
					x47 = (x16.wrapping_add(376usize) as *const u64).read_unaligned() as u32;
					if any(&t364) { (arg8_x7.wrapping_add((1u32.wrapping_add(x46) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x47); }
					if any(&t364) { (x16.wrapping_add(376usize) as *mut u64).write_unaligned((x16.wrapping_add((x47.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned() as u64); }
					let t367 = t364 & live;
					let t368 = x46;
					x46 = x46.wrapping_add(1u32);
				}
			}
			i33c4e8cd5e2c45f5(l, lid0, live);
			let t369 = splat(x22);
			let t370 = clt_r(t311, t369);
			let t371 = live & t370;
			if any(&t371) {
				x48 = x36 + x43_0;
				let t372 = cne_r(x40, t310);
				let mut t373 = Z2;
				let t374 = t371 & t372;
				let t375 = t371 & !t372;
				{
					t373 = bsl_r(t374, x40, t373);
				}
				if any(&t375) {
					let t376 = splat(x30);
					let t377 = clt_r(x48, t376);
					let mut t378 = Z2;
					let t379 = t375 & t377;
					let t380 = t375 & !t377;
					if any(&t379) {
						let t381 = splat(1u32);
						let t382 = t381 + x43_0;
						let t383 = ix_on(t379, t382);
						let t384 = arg8_x7 as *const u32;
						let mut t385 = Z2;
						let t386 = words2(t383);
						t385 = ldj_u32(|j| t384.add(t386[j] as usize) as *const u8);
						t378 = bsl_r(t379, t385, t378);
					}
					{
						let t387 = splat(x30);
						let t388 = x48 - t387;
						let t389 = splat(x24);
						let t390 = t388 * t389;
						let t391 = splat(x34);
						let t392 = t391 + t390;
						t378 = bsl_r(t380, t392, t378);
					}
					t373 = bsl_r(t375, t378, t373);
				}
				x49 = t373;
				x50 = x35 + x44_0;
				let t393 = splat(4u32);
				let t394 = x49 + t393;
				let t395 = words2(t394);
				stj_u32(t371, t229, |j| (x16 as *mut u8).add(t395[j] as usize * 1));
				x51 = 0u32;
				loop {
					if !(x51 < 4u32) { break; }
					let t396 = splat(0u16 as u32);
					let t397 = words2(x49);
					stj_u16(t371, t396, |j| (x16.wrapping_add(8u64 as usize).wrapping_add((2u32.wrapping_mul(x51) as u64) as usize) as *mut u8).add(t397[j] as usize * 1));
					let t398 = x51;
					x51 = x51.wrapping_add(1u32);
				}
				let t399 = splat(24u32);
				let t400 = x49 + t399;
				let t401 = splat(9u32);
				let t402 = words2(t400);
				stj_u32(t371, t401, |j| (x16 as *mut u8).add(t402[j] as usize * 1));
				let t403 = splat(28u32);
				let t404 = x49 + t403;
				let t405 = words2(t404);
				stj_u32(t371, t229, |j| (x16 as *mut u8).add(t405[j] as usize * 1));
				x52 = 0u32;
				loop {
					if !(x52 < 9u32) { break; }
					let t406 = x50 + x41;
					let t407: R<2>;
					let t408 = bits(&t371);
					if t408.count_ones() <= 2 {
						let t409 = words2(t406);
						let mut t410 = [0u32; 8];
						let mut t411 = t408;
						while t411 != 0 {
							let j = t411.trailing_zeros() as usize;
							t411 &= t411 - 1;
							let t412 = i199232165f3975d4(l, lid0, splat(u32::MAX), x15, x22, x23, t409[j], x52);
							t410[j] = t412;
						}
						t407 = regs2(t410);
					} else {
						t407 = ie09770aa80847215(l, lid0, t371, x15, x22, x23, t406, x52);
					}
					let t413: R<2>;
					let t414 = bits(&t371);
					if t414.count_ones() <= 2 {
						let t415 = words2(x50);
						let mut t416 = [0u32; 8];
						let mut t417 = t414;
						while t417 != 0 {
							let j = t417.trailing_zeros() as usize;
							t417 &= t417 - 1;
							let t418 = i199232165f3975d4(l, lid0, splat(u32::MAX), x15, x22, x23, t415[j], x52);
							t416[j] = t418;
						}
						t413 = regs2(t416);
					} else {
						t413 = ie09770aa80847215(l, lid0, t371, x15, x22, x23, x50, x52);
					}
					let t419 = t407 - t413;
					let t420 = splat(32u32);
					let t421 = x49 + t420;
					let t422 = splat(4u32.wrapping_mul(x52));
					let t423 = t421 + t422;
					let t424 = words2(t423);
					stj_u32(t371, t419, |j| (x16 as *mut u8).add(t424[j] as usize * 1));
					let t425 = x52;
					x52 = x52.wrapping_add(1u32);
				}
				let t426 = words2(x49);
				stj_u32(t371, x39, |j| (x16 as *mut u8).add(t426[j] as usize * 1));
				let t427 = t371 & x42;
				if any(&t427) {
					i721977ba6ac56a3d(l, lid0, t427, x16, x49);
				}
			}
			x36 = x36 + x43_4;
			x35 = x35 + x44_4;
			i33c4e8cd5e2c45f5(l, lid0, live);
			x37 = x37.wrapping_add(x10);
		}
		let t428 = ceq_r(t228, t229);
		let t429 = live & t428;
		{
			if any(&t429) { (x16.wrapping_add(368usize) as *mut u64).write_unaligned((x16.wrapping_add(368usize) as *const u64).read_unaligned().wrapping_add(x25 as u64)); }
			if ((x25) > (x30)) {
				if any(&t429) { (x16.wrapping_add(352usize) as *mut u64).write_unaligned(x34.wrapping_add(x25.wrapping_sub(x30).wrapping_mul(x24)).wrapping_sub(384u32) as u64); }
			}
		}
	}
}

/// `fx_lo`.
pub(super) unsafe fn ib02e2bdb232ec22f(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 120);
	let t3 = splat(8u32);
	let t4 = t3 * x1;
	let t5 = splat(384u32);
	let t6 = t5 + t4;
	let t7: R<2> = lo(t6);
	let t8 = t2 + cat_w(t7, Z2);
	res = lda_u32(t8, live);
	return res;
}

/// `wave_seed_open_items_inner`.
pub(super) unsafe fn ib05f64599413e2b9(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i7a6ea09ec350b933(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i7a6ea09ec350b933(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `ix_of`.
pub(super) unsafe fn ib06c396f4e9470e4(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8) -> [u8; 312] {
	let mut x2 = [0u8; 312];
	let mut live = k;
	let mut res: [u8; 312] = [0u8; 312];
	if !any(&live) { return res; }
	let t0 = i506ec0c0a150216d(l, lid0, live, x0);
	if any(&live) { core::ptr::copy(t0.as_ptr(), (x2.as_mut_ptr() as *const u8) as *mut u8, 216); }
	let t1 = ib9507f17ac7b4be4(l, lid0, live, x1);
	((x2.as_mut_ptr() as *const u8).wrapping_add(216usize) as *mut u32).write_unaligned(t1);
	let t2 = i120d37b0b793a85f(l, lid0, live, x0, x1);
	if any(&live) { core::ptr::copy(t2.as_ptr(), (x2.as_mut_ptr() as *const u8).wrapping_add(232usize) as *mut u8, 80); }
	let t3 = id0f7700759e2e227(l, lid0, live, (x2.as_mut_ptr() as *const u8).wrapping_add(232usize));
	((x2.as_mut_ptr() as *const u8).wrapping_add(220usize) as *mut u32).write_unaligned(t3);
	((x2.as_mut_ptr() as *const u8).wrapping_add(224usize) as *mut u32).write_unaligned((x1.wrapping_add((((x2.as_mut_ptr() as *const u8).wrapping_add(216usize) as *const u32).read_unaligned().wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(228usize) as *mut u32).write_unaligned(1u32);
	loop {
		if !(((x2.as_mut_ptr() as *const u8).wrapping_add(228usize) as *const u32).read_unaligned() < ((x2.as_mut_ptr() as *const u8).wrapping_add(220usize) as *const u32).read_unaligned()) { break; }
		((x2.as_mut_ptr() as *const u8).wrapping_add(228usize) as *mut u32).write_unaligned(((x2.as_mut_ptr() as *const u8).wrapping_add(228usize) as *const u32).read_unaligned().wrapping_mul(2u32));
	}
	res = ((x2.as_mut_ptr() as *const u8) as *const [u8; 312]).read_unaligned();
	return res;
}

/// `sk_cell`.
pub(super) unsafe fn ib0878767ac240d2f(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(32u32);
	let t1 = x0 * t0;
	let t2 = clt_r(x1, t0);
	let mut t3 = Z2;
	let t4 = live & t2;
	let t5 = live & !t2;
	{
		t3 = bsl_r(t4, x1, t3);
	}
	{
		t3 = bsl_r(t5, t0, t3);
	}
	let t6 = t1 + t3;
	let t7 = splat(1u32);
	res = t6 - t7;
	return res;
}

/// `fr_len`.
#[inline]
pub(super) unsafe fn ib088d4c63183690b(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(320usize) as *const u32).read_unaligned();
	return res;
}

/// `clif_f16_get`.
#[inline(never)]
pub(super) unsafe fn ib08d0af99551e023(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: u32, x3: R<2>) -> R<4> {
	let [mut x4, mut x5] = [Z2; 2];
	let [mut x6, mut x7] = [Z4; 2];
	let mut live = k;
	let mut res = Z4;
	x4 = ibf12e0dfc47d0513(l, lid0, live, x0, x1, x2);
	let t0: R<2> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
	x5 = i8c4b0bf47ab15e17(l, lid0, live, x0, x1, 1u32.wrapping_add(x2), t0);
	x6 = icaf6156530ff21ea(l, lid0, live, x4);
	let t1 = splat(1023u32);
	let t2 = x3 & t1;
	let t3 = t2 * x4;
	let t4 = ic65a01c882b55ec6(l, lid0, live, x0, x1, x5, t3, 8u32);
	x7 = t4 & x6;
	let t5 = eq64(x7, x6);
	let mut t6 = Z4;
	let t7 = live & t5;
	let t8 = live & !t5;
	if any(&t7) {
		let t9: R<4>;
		let t10 = bits(&t7);
		if t10.count_ones() <= 2 {
			let t11 = words4(x0);
			let t12 = words4(x1);
			let t13 = words2(x3);
			let mut t14 = [0u32; 16];
			let mut t15 = t10;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i9ffe2023ea0d1fe7(l, lid0, ((t11[8 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8, ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, x2.wrapping_add(1u32), t13[j]);
				let t17: u64 = t16;
				t14[j] = t17 as u32;
				t14[8 + j] = (t17 >> 32) as u32;
			}
			t9 = regs4(t14);
		} else {
			t9 = if4624b6b32bf87eb(l, lid0, t7, x0, x1, x2.wrapping_add(1u32), x3);
		}
		t6 = bsl_w(t7, t9, t6);
	}
	{
		t6 = bsl_w(t8, x7, t6);
	}
	res = t6;
	return res;
}

/// `wave_head_write_items_n`.
#[inline]
pub(super) unsafe fn ib0b661c789cd88e0(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = ib088d4c63183690b(l, lid0, live, t0);
	return res;
}

/// `sort_items`.
pub(super) unsafe fn ib0eeb4d2eb0ebbbe(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8) -> u32 {
    let a0: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = ifa83f7d732412d41(l, lid0, live, x0);
	if !(t0) {
		(x2.wrapping_add(90u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
		res = 0u32;
		return res;
	}
	((x1 as *const *const u8).read_unaligned().wrapping_add(8usize) as *mut u32).write_unaligned(0u32);
	i3493ef7f7b80f384(l, lid0, live, (x1 as *const *const u8).read_unaligned(), 12u32);
	i3493ef7f7b80f384(l, lid0, live, (x1 as *const *const u8).read_unaligned(), 24u32);
	i3493ef7f7b80f384(l, lid0, live, (x1 as *const *const u8).read_unaligned(), 32u32);
	res = a0;
	return res;
}

/// `k0_docs`.
#[inline]
pub(super) unsafe fn ib13af61765e5a2b3(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8) -> *const u8 {
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	res = if760e5411abc21d8(l, lid0, live, arg0, (x1 as *const u64).read_unaligned() as u32);
	return res;
}

/// `order_rank_items_n`.
pub(super) unsafe fn ib15f82c0e62f7ec6(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: *const u8 = core::ptr::null();
	let mut x6_108: u32 = 0;
	let mut x6_136: bool = false;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i8ad9f81663debd9f(l, lid0, live, arg0, x1, x2);
	x6_108 = (t0.as_ptr().wrapping_add(108) as *const u32).read_unaligned();
	x6_136 = (t0.as_ptr().wrapping_add(136) as *const bool).read_unaligned();
	x7 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t1: u32;
	if x6_136 {
		t1 = 0u32;
	} else {
		t1 = x6_108;
	}
	res = t1;
	return res;
}

/// `atoms_span`.
#[inline]
pub(super) unsafe fn ib161abb0e61ee47a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> u32 {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = a0.wrapping_add(x1);
	res = ((x3 & (!x2.wrapping_sub(1u32))) as i32).wrapping_add((a1.wrapping_add((x3 as u64) as usize) as *const i32).read_unaligned().wrapping_mul(x2 as i32)) as u32;
	return res;
}

/// `state_owner`.
pub(super) unsafe fn ib18d3d1961d02e55(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<2> {
	let mut x4_44: u32 = 0;
	let mut x4_48: u32 = 0;
	let mut x4_52: u32 = 0;
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = x1;
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x3, t1);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = ib9ad02f920ed03d6(l, lid0, t0, x0, x3);
		x4_44 = (t3.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
		x4_48 = (t3.as_ptr().wrapping_add(48) as *const u32).read_unaligned();
		x4_52 = (t3.as_ptr().wrapping_add(52) as *const u32).read_unaligned();
		let t4 = splat(x4_44);
		let t5 = cge_r(x2, t4);
		let t6 = t0 & t5;
		{
			let t7 = splat(x4_48);
			let t8 = clt_r(x2, t7);
			let mut t9 = Z2;
			let t10 = t6 & t8;
			let t11 = t6 & !t8;
			{
				t9 = bsl_r(t10, x3, t9);
			}
			{
				t9 = bsl_r(t11, t1, t9);
			}
			res = bsl_r(t6, t9, res);
			live = live & !t6;
		}
		let t12 = t0 & live;
		if any(&t12) {
			x3 = splat(x4_52);
		}
		let t13 = t0 & live;
		t0 = t0 & live;
	}
	if any(&live) {
		let t14 = splat(4294967295u32);
		res = bsl_r(live, t14, res);
		live = live & !live;
	}
	res
}

/// `rows_init`.
pub(super) unsafe fn ib1aa4692930c7f40(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: *const u8, x4: u32, x5: u32) {
	let mut x6: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x6 = 0u32;
	loop {
		if !(x6 < x4) { break; }
		(x0.wrapping_add((x2.wrapping_add(x6.wrapping_mul(776u32)).wrapping_add(0u32) as u64) as usize) as *mut u32).write_unaligned((x3.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() & 255u32);
		let t0: i32;
		if (((x3.wrapping_add((((x6) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (65540u32)) {
			t0 = -2147483648i32;
		} else {
			t0 = 0i32;
		}
		(x0.wrapping_add((x2.wrapping_add(x6.wrapping_mul(776u32)).wrapping_add(4u32) as u64) as usize) as *mut i32).write_unaligned(t0);
		let t1 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	(x0.wrapping_add((x1.wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(x5);
	(x0.wrapping_add((x1.wrapping_add(20u32) as u64) as usize) as *mut u32).write_unaligned(x4);
	i44cba45c1a449cc7(l, lid0, live, x0, x1.wrapping_add(24u32), x2, x4, 8u32);
}

/// `layer_part_of`.
pub(super) unsafe fn ib1e2701c2bff8491(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<4> {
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
		let t11 = i28cd41d04e698da9(l, lid0, t7, x0b, x0i, x1, t10);
		t5 = bsl_w(t7, t11, t5);
	}
	res = t5;
	return res;
}

/// `st_counted`.
pub(super) unsafe fn ib20786128e90e4c4(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(12u32);
	let t1 = x1 + t0;
	let t2: R<2> = lo(t1);
	let t3 = x0 + cat_w(t2, Z2);
	let t4 = lda_u32(t3, live);
	let t5 = splat(16777216u32);
	let t6 = t4 & t5;
	let t7 = Z2;
	res = cne_r(t6, t7);
	return res;
}

/// `own_print`.
pub(super) unsafe fn ib216f3d1cd42f9b3(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<4>, x3: R<2>) -> R<2> {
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
		let t5 = ieea177f13d5cd47c(l, lid0, t0, x0b, x0i, x1, t4);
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

/// `state_get`.
#[inline]
pub(super) unsafe fn ib22974c45b223b2c(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = i38679ee84258c964(l, lid0, live, x0, x1, x2);
	let t1 = ief9a5e5d927dcf60(l, lid0, live, x0, t0);
	res = id32b86ce211559fa(l, lid0, live, t1.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
}

/// `drop_parts_header_items_inner`.
pub(super) unsafe fn ib22f56fa725050eb(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i8e80a719c2a1b05b(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i8e80a719c2a1b05b(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `wv_ours`.
pub(super) unsafe fn ib23290c7d4749a89(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32, x5: u32) -> R<2> {
	let mut x6 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(x2 as usize as u64);
	let t1 = iota(x3);
	let t2 = Z2;
	let t3 = i3440cf059c1b5924(l, lid0, live, t0, t1, t2);
	let t4 = ix_on(live, t3);
	let t5 = ld_u32(x2 as *const u8, t4, 1);
	let t6 = splat(4294967295u32);
	let t7 = ceq_r(t5, t6);
	let t8 = live & t7;
	{
		res = bsl_r(t8, t6, res);
		live = live & !t8;
	}
	if any(&live) {
		let t9: R<2>;
		let t10 = bits(&live);
		if t10.count_ones() <= 2 {
			let mut t11 = [0u32; 8];
			let mut t12 = t10;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x2, x3.wrapping_add(j as u32), 0u32);
				t11[j] = t13;
			}
			t9 = regs2(t11);
		} else {
			let t14 = splat64(x2 as usize as u64);
			t9 = i3440cf059c1b5924(l, lid0, live, t14, t1, t2);
		}
		let t15 = ix_on(live, t9);
		let t16 = ld_u32(x2 as *const u8, t15, 1);
		let t17: R<2>;
		let t18 = bits(&live);
		if t18.count_ones() <= 2 {
			let t19 = words2(t16);
			let mut t20 = [0u32; 8];
			let mut t21 = t18;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = ice037572c33bfb1c(l, lid0, splat(u32::MAX), x0, t19[j], x4);
				t20[j] = t22;
			}
			t17 = regs2(t20);
		} else {
			let t23 = splat64(x0 as usize as u64);
			let t24 = splat(x4);
			t17 = i72803df6c5acb82f(l, lid0, live, t23, t16, t24);
		}
		x6 = t17;
		let mut t25 = splat(if x5 == 6u32 { u32::MAX } else { 0 });
		if !(((x5) == (6u32))) {
			let t26: R<2>;
			let t27 = bits(&live);
			if t27.count_ones() <= 2 {
				let t28 = words2(x6);
				let mut t29 = [0u32; 8];
				let mut t30 = t27;
				while t30 != 0 {
					let j = t30.trailing_zeros() as usize;
					t30 &= t30 - 1;
					let t31 = i8651d39cc92f5b48(l, lid0, splat(u32::MAX), x0, t28[j]);
					t29[j] = t31;
				}
				t26 = regs2(t29);
			} else {
				t26 = i17e9c53fa921bb74(l, lid0, live, x0, x6);
			}
			let t32 = splat(x5);
			t25 = cne_r(t26, t32);
		}
		let t33 = live & !t25;
		let mut t34: R<2> = t25;
		if any(&t33) {
			let t35: R<2>;
			let t36 = bits(&t33);
			if t36.count_ones() <= 2 {
				let mut t37 = [0u32; 8];
				let mut t38 = t36;
				while t38 != 0 {
					let j = t38.trailing_zeros() as usize;
					t38 &= t38 - 1;
					let t39 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x2, x3.wrapping_add(j as u32), 0u32);
					t37[j] = t39;
				}
				t35 = regs2(t37);
			} else {
				let t40 = splat64(x2 as usize as u64);
				t35 = i3440cf059c1b5924(l, lid0, t33, t40, t1, t2);
			}
			let t41 = ix_on(t33, t35);
			let t42 = ld_u32(x2 as *const u8, t41, 1);
			let t43: R<2>;
			let t44 = bits(&t33);
			if t44.count_ones() <= 2 {
				let t45 = words2(t42);
				let mut t46 = [0u32; 8];
				let mut t47 = t44;
				while t47 != 0 {
					let j = t47.trailing_zeros() as usize;
					t47 &= t47 - 1;
					let t48 = if025995964fe273d(l, lid0, splat(u32::MAX), x0, x1, t45[j]);
					t46[j] = if t48 { u32::MAX } else { 0 };
				}
				t43 = regs2(t46);
			} else {
				t43 = iedf2c6513a059b9b(l, lid0, t33, x0, x1, t42);
			}
			let t49 = !t43;
			t34 = bsl_r(t33, t49, t34);
		}
		let t50 = live & t34;
		{
			res = bsl_r(t50, t6, res);
			live = live & !t50;
		}
		if any(&live) {
			res = bsl_r(live, x6, res);
			live = live & !live;
		}
	}
	res
}

/// `layer_part`.
pub(super) unsafe fn ib2681b627c3889d7(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let [mut x2, mut x3, mut x4, mut x5] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i155e2e3d3c310fd2(l, lid0, live, a0);
	x2 = splat(t0);
	let t1 = i75e0822080ef6781(l, lid0, live, a0);
	x3 = splat(t1);
	x4 = x3;
	let mut t2 = live;
	loop {
		let t3 = clt_r(x2, x3);
		t2 = t2 & t3;
		if !any(&t2) { break; }
		let t4 = x2 + x3;
		x5 = R(core::array::from_fn(|r| vshlq_u32(t4[r], vdupq_n_s32(-1))));
		let t5: R<4>;
		let t6 = bits(&t2);
		if t6.count_ones() <= 2 {
			let t7 = words2(x5);
			let mut t8 = [0u32; 16];
			let mut t9 = t6;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), a0, t7[j], 0u32);
				t8[j] = vgetq_lane_u32::<0>(t10[0]);
				t8[8 + j] = vgetq_lane_u32::<0>(t10[2]);
			}
			t5 = regs4(t8);
		} else {
			let t11 = splat64(a0 as usize as u64);
			let t12 = Z2;
			t5 = iafb2cfadabd7f763(l, lid0, t2, t11, x5, t12);
		}
		let t13 = lt64s(t5, x1);
		let t14 = t2 & t13;
		{
			let t15 = splat(1u32);
			let t16 = x5 + t15;
			x2 = bsl_r(t14, t16, x2);
		}
		let t17 = t2 & !t13;
		{
			x3 = bsl_r(t17, x5, x3);
		}
	}
	let t18 = clt_r(x2, x4);
	let t19 = live & t18;
	let mut t20: R<2> = t18;
	if any(&t19) {
		let t21: R<4>;
		let t22 = bits(&t19);
		if t22.count_ones() <= 2 {
			let t23 = words2(x2);
			let mut t24 = [0u32; 16];
			let mut t25 = t22;
			while t25 != 0 {
				let j = t25.trailing_zeros() as usize;
				t25 &= t25 - 1;
				let t26 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), a0, t23[j], 0u32);
				t24[j] = vgetq_lane_u32::<0>(t26[0]);
				t24[8 + j] = vgetq_lane_u32::<0>(t26[2]);
			}
			t21 = regs4(t24);
		} else {
			let t27 = splat64(a0 as usize as u64);
			let t28 = Z2;
			t21 = iafb2cfadabd7f763(l, lid0, t19, t27, x2, t28);
		}
		let t29 = eq64(t21, x1);
		t20 = bsl_r(t19, t29, t20);
	}
	let mut t30 = Z2;
	let t31 = live & t20;
	let t32 = live & !t20;
	{
		t30 = bsl_r(t31, x2, t30);
	}
	{
		let t33 = splat(4294967295u32);
		t30 = bsl_r(t32, t33, t30);
	}
	res = t30;
	return res;
}

/// `k0_doc`.
pub(super) unsafe fn ib28306d6ee9446db(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> [u8; 176] {
	let mut live = splat(u32::MAX);
	let mut res: [u8; 176] = [0u8; 176];
	let t0: u32 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x3).wrapping_add(1u32))) as u64) as usize) as *const u64).read_unaligned() as u32;
	let t1 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, t0);
	let t2: u32 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x3).wrapping_add(2u32))) as u64) as usize) as *const u64).read_unaligned() as u32;
	let t3 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, t2);
	let t4: u32 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x3).wrapping_add(3u32))) as u64) as usize) as *const u64).read_unaligned() as u32;
	let t5 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, t4);
	let t6: u64 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x3).wrapping_add(4u32))) as u64) as usize) as *const u64).read_unaligned();
	let t7: u64 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x3).wrapping_add(6u32))) as u64) as usize) as *const u64).read_unaligned();
	let t8: u64 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x3).wrapping_add(7u32))) as u64) as usize) as *const u64).read_unaligned();
	let t9 = i36f569fabe94e15a(l, lid0, splat(u32::MAX), t1, t6, t3, t7, t8, t5, x2);
	res = (t9.as_ptr() as *const [u8; 176]).read_unaligned();
	return res;
}

/// `clif_f16_first_child`.
pub(super) unsafe fn ib28a0df4955f9cdd(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i35bc10ea8643afa1(l, lid0, live, x0, x1, x2);
	let t1 = splat(1u32);
	let t2 = cgt_r(t0, t1);
	let mut t3 = Z2;
	let t4 = live & t2;
	let t5 = live & !t2;
	{
		let t6 = x2 + t1;
		t3 = bsl_r(t4, t6, t3);
	}
	{
		let t7 = splat(4294967295u32);
		t3 = bsl_r(t5, t7, t3);
	}
	res = t3;
	return res;
}

/// `probe_price`.
pub(super) unsafe fn ib2d5cb9a8be0cedc(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<4>, x3: R<2>) -> R<4> {
	let mut x6: u32 = 0;
	let [mut x5, mut x7, mut x8] = [Z2; 3];
	let mut x4 = Z4;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x4 = splat64(0u64);
	x5 = x1;
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x5, t1);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = splat64(x0 as usize as u64);
		let t4 = ief9a5e5d927dcf60(l, lid0, t0, t3, x5);
		let t5: R<2> = lo(x2);
		let t6 = splat(15u32);
		x7 = t5 & t6;
		let t7 = iota(0u32);
		let t8 = ix_on(t0, t7);
		let t9 = ld_u8((t4.as_ptr() as *const u8).wrapping_add(64u64 as usize) as *const u8, t8, 80);
		let t10 = tst_r(t9, t9);
		let mut t11 = Z2;
		let t12 = t0 & t10;
		let t13 = t0 & !t10;
		if any(&t12) {
			let t14 = Z2;
			let t15 = cgt_r(x3, t14);
			let t16 = ix_on(t12, t7);
			let t17 = ld_u64((t4.as_ptr() as *const u8) as *const u8, t16, 80);
			let t18 = splat(8u32);
			let t19 = t18 * x7;
			let t20 = splat(648u32);
			let t21 = t20 + t19;
			let t22: R<2> = lo(t21);
			let t23 = t17 + cat_w(t22, Z2);
			let t24 = lda_u64(t23, t12);
			let t25 = ne64(t24, splat64(0u64));
			let t26 = t15 & t25;
			let t27: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t26[r])));
			t11 = bsl_r(t12, t27, t11);
		}
		if any(&t13) {
			let t28: R<2>;
			let t29 = bits(&t13);
			if t29.count_ones() <= 2 {
				let t30 = words4(x2);
				let t31 = words2(x3);
				let mut t32 = [0u32; 8];
				let mut t33 = t29;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					let t34: *const u8 = ((t4.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
					let t35 = i9d3d6e130e646e21(l, lid0, splat(u32::MAX), t34, (t30[8 + j] as u64) << 32 | t30[j] as u64, t31[j]);
					t32[j] = if t35 { u32::MAX } else { 0 };
				}
				t28 = regs2(t32);
			} else {
				t28 = i716590d17d40a01a(l, lid0, t13, t4.as_ptr() as *const u8, 0u32, x2, x3);
			}
			let t36: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t28[r])));
			t11 = bsl_r(t13, t36, t11);
		}
		x8 = tst_r(t11, t11);
		let mut t37 = Z4;
		let t38 = t0 & x8;
		let t39 = t0 & !x8;
		{
			let t40 = splat64(1u64);
			t37 = bsl_w(t38, t40, t37);
		}
		if any(&t39) {
			let t41 = ix_on(t39, t7);
			let t42 = ld_u32((t4.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t41, 80);
			let t43 = ix_on(t39, t7);
			let t44 = ld_u32((t4.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t43, 80);
			let t45 = t42 - t44;
			let t46 = cat_w(lo(t45), Z2);
			t37 = bsl_w(t39, t46, t37);
		}
		let t47 = x4 + t37;
		x4 = bsl_w(t0, t47, x4);
		let t48 = ix_on(t0, t7);
		x5 = ld_u32((t4.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t48, 80);
		let t49 = t0 & live;
	}
	res = x4;
	return res;
}

/// `probe_open_within`.
pub(super) unsafe fn ib2dcaace3064fe0c(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> R<2> {
	let mut x13: u32 = 0;
	let mut x17: u32 = 0;
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x14, mut x16, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24] = [Z2; 19];
	let [mut x15, mut x18] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(184u64 as usize) as *const u8, t1, 208);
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
		x2 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t7, 208);
		let t8 = Z2;
		x3 = t8;
		let mut t9 = live;
		loop {
			let t10 = clt_r(x3, x2);
			let t11 = iota(x1i);
			let t12 = ix_on(t9, t11);
			let t13 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t12, 80);
			let t14 = clt_r(x3, t13);
			let t15 = t10 & t14;
			let t16 = t9 & t15;
			let mut t17: R<2> = t15;
			if any(&t16) {
				let t18 = ix_on(t16, t11);
				let t19 = ld_u64(x1b.wrapping_add(24u64 as usize) as *const u8, t18, 80);
				let t20: R<2> = lo(x3);
				let t21 = t19 + cat_w(t20, Z2);
				let t22 = lda_u8(t21, t16);
				let t23: R<2>;
				let t24 = bits(&t16);
				if t24.count_ones() <= 2 {
					let t25 = words2(x3);
					let mut t26 = [0u32; 8];
					let mut t27 = t24;
					while t27 != 0 {
						let j = t27.trailing_zeros() as usize;
						t27 &= t27 - 1;
						let t28 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), t25[j]);
						t26[j] = t28;
					}
					t23 = regs2(t26);
				} else {
					let t29: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(208))));
					let t30: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(208))));
					let t31 = cat_w(lo(t29), lo(t30));
					let t32 = splat64(x0b as usize as u64) + t31;
					let t33 = cat_w(lo(t32), hi(t32));
					t23 = icf0024cbfeca44f8(l, lid0, t16, t33, x3);
				}
				let t34 = ceq_r(t22, t23);
				t17 = bsl_r(t16, t34, t17);
			}
			t9 = t9 & t17;
			if !any(&t9) { break; }
			let t35 = x3;
			x3 = x3 - t9;
		}
		let t36 = ceq_r(x3, x2);
		let t37 = iota(x1i);
		let t38 = ix_on(live, t37);
		let t39 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t38, 80);
		let t40 = clt_r(x2, t39);
		let t41 = t36 & t40;
		let t42 = ix_on(live, t37);
		let t43 = ld_u64(x1b.wrapping_add(24u64 as usize) as *const u8, t42, 80);
		let t44: R<2> = lo(x2);
		let t45 = t43 + cat_w(t44, Z2);
		let t46 = lda_u8(t45, live);
		let t47 = ix_on(live, t0);
		let t48 = ld_u32(x0b.wrapping_add(184u64 as usize) as *const u8, t47, 208);
		let t49 = ceq_r(t46, t48);
		let t50 = t41 & t49;
		let t51 = live & t50;
		if any(&t51) {
			let t52 = ix_on(t51, t37);
			x4 = ld_u32(x1b.wrapping_add(44u64 as usize) as *const u8, t52, 80);
			let t53 = ix_on(t51, t37);
			x5 = ld_u32(x1b.wrapping_add(48u64 as usize) as *const u8, t53, 80);
			let mut t54 = t51;
			loop {
				let t55 = clt_r(x4, x5);
				t54 = t54 & t55;
				if !any(&t54) { break; }
				let t56 = x4 + x5;
				x6 = R(core::array::from_fn(|r| vshlq_u32(t56[r], vdupq_n_s32(-1))));
				let t57: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(208))));
				let t58: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(208))));
				let t59 = cat_w(lo(t57), lo(t58));
				let t60 = splat64(x0b as usize as u64) + t59;
				let t61 = cat_w(lo(t60), hi(t60));
				let t62 = ic7cfba02c40bfdae(l, lid0, t54, t61, x1b, x1i, x6, x2);
				let t63 = splat(0i32 as u32);
				let t64: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(t62[r]), vreinterpretq_s32_u32(t63[r]))));
				let t65 = t54 & t64;
				{
					let t66 = splat(1u32);
					let t67 = x6 + t66;
					x4 = bsl_r(t65, t67, x4);
				}
				let t68 = t54 & !t64;
				{
					x5 = bsl_r(t68, x6, x5);
				}
			}
			x7 = x4;
			let t69 = ix_on(t51, t37);
			x5 = ld_u32(x1b.wrapping_add(48u64 as usize) as *const u8, t69, 80);
			let mut t70 = t51;
			loop {
				let t71 = clt_r(x4, x5);
				t70 = t70 & t71;
				if !any(&t70) { break; }
				let t72 = x4 + x5;
				x8 = R(core::array::from_fn(|r| vshlq_u32(t72[r], vdupq_n_s32(-1))));
				let t73: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(208))));
				let t74: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(208))));
				let t75 = cat_w(lo(t73), lo(t74));
				let t76 = splat64(x0b as usize as u64) + t75;
				let t77 = cat_w(lo(t76), hi(t76));
				let t78 = ic7cfba02c40bfdae(l, lid0, t70, t77, x1b, x1i, x8, x2);
				let t79 = splat(0i32 as u32);
				let t80: R<2> = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(t78[r]), vreinterpretq_s32_u32(t79[r]))));
				let t81 = t70 & t80;
				{
					let t82 = splat(1u32);
					let t83 = x8 + t82;
					x4 = bsl_r(t81, t83, x4);
				}
				let t84 = t70 & !t80;
				{
					x5 = bsl_r(t84, x8, x5);
				}
			}
			x9 = x4;
			x4 = x7;
			x5 = x9;
			let mut t85 = t51;
			loop {
				let t86 = clt_r(x4, x5);
				t85 = t85 & t86;
				if !any(&t85) { break; }
				let t87 = x4 + x5;
				x10 = R(core::array::from_fn(|r| vshlq_u32(t87[r], vdupq_n_s32(-1))));
				let t88 = ix_on(t85, t0);
				let t89 = ld_u32(x0b.wrapping_add(184u64 as usize) as *const u8, t88, 208);
				let t90 = id32b86ce211559fa(l, lid0, t85, x1b, x1i, x10, t89);
				let t91 = ix_on(t85, t0);
				let t92 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t91, 208);
				let t93 = lt64s(t90, t92);
				let t94 = t85 & t93;
				{
					let t95 = splat(1u32);
					let t96 = x10 + t95;
					x4 = bsl_r(t94, t96, x4);
				}
				let t97 = t85 & !t93;
				{
					x5 = bsl_r(t97, x10, x5);
				}
			}
			x11 = x4;
			x5 = x9;
			let mut t98 = t51;
			loop {
				let t99 = clt_r(x4, x5);
				t98 = t98 & t99;
				if !any(&t98) { break; }
				let t100 = x4 + x5;
				x12 = R(core::array::from_fn(|r| vshlq_u32(t100[r], vdupq_n_s32(-1))));
				let t101 = ix_on(t98, t0);
				let t102 = ld_u32(x0b.wrapping_add(184u64 as usize) as *const u8, t101, 208);
				let t103 = id32b86ce211559fa(l, lid0, t98, x1b, x1i, x12, t102);
				let t104 = ix_on(t98, t0);
				let t105 = ld_u64(x0b.wrapping_add(200u64 as usize) as *const u8, t104, 208);
				let t106 = ge64s(t105, t103);
				let t107 = t98 & t106;
				{
					let t108 = splat(1u32);
					let t109 = x12 + t108;
					x4 = bsl_r(t107, t109, x4);
				}
				let t110 = t98 & !t106;
				{
					x5 = bsl_r(t110, x12, x5);
				}
			}
			let t111 = words2(t0);
			stj_u32(t51, t8, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t111[j] as usize * 208));
			let t112 = words2(t0);
			stj_u32(t51, x2, |j| (x0b.wrapping_add(168u64 as usize) as *mut u8).add(t112[j] as usize * 208));
			let t113 = words2(t0);
			stj_u32(t51, x11, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t113[j] as usize * 208));
			let t114 = words2(t0);
			stj_u32(t51, x4, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t114[j] as usize * 208));
			let t115 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t51, t115, res);
			live = live & !t51;
		}
		if any(&live) {
			x13 = 0u32;
			let t116: R<2>;
			let t117 = bits(&live);
			if t117.count_ones() <= 2 {
				let mut t118 = [0u32; 8];
				let mut t119 = t117;
				while t119 != 0 {
					let j = t119.trailing_zeros() as usize;
					t119 &= t119 - 1;
					let t120 = i8eb4362199b4fe16(l, lid0, splat(u32::MAX), (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(80)));
					t118[j] = t120;
				}
				t116 = regs2(t118);
			} else {
				t116 = if0d8b5b59f0be40f(l, lid0, live, x1b, x1i);
			}
			x14 = t116;
			let mut t121 = live;
			loop {
				let t122 = splat(x13);
				let t123 = clt_r(t122, x14);
				t121 = t121 & t123;
				if !any(&t121) { break; }
				let mut t124 = Z2;
				let t125: R<4>;
				let t126 = bits(&t121);
				if t126.count_ones() <= 2 {
					let mut t127 = [0u32; 16];
					let mut t128 = t126;
					while t128 != 0 {
						let j = t128.trailing_zeros() as usize;
						t128 &= t128 - 1;
						let t129 = ic74a0ba20f882411(l, lid0, splat(u32::MAX), (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(80)), x13);
						let t130: u64 = t129 as usize as u64;
						t127[j] = t130 as u32;
						t127[8 + j] = (t130 >> 32) as u32;
					}
					t125 = regs4(t127);
				} else {
					t125 = ia40b53429d39a233(l, lid0, t121, x1b, x1i, x13);
				}
				x15 = t125;
				let t131 = addrs_w(x15, t121);
				let t132 = x15 + splat64(4u64);
				let t133: [usize; 8] = core::array::from_fn(|j| t131[j].wrapping_add(4u64 as u64 as usize));
				let t134 = ldj_u32(|j| (t133[j] as *const u8) as *const u8);
				let t135 = splat(2u32);
				let t136 = ceq_r(t134, t135);
				let t137 = x15 + splat64(0u64);
				let t138: [usize; 8] = core::array::from_fn(|j| t131[j].wrapping_add(0u64 as u64 as usize));
				let t139 = ldj_u32(|j| (t138[j] as *const u8) as *const u8);
				let t140 = cgt_r(t139, x2);
				let t141 = t136 & t140;
				let t142 = t121 & t141;
				let mut t143: R<2> = t141;
				if any(&t142) {
					let t144: R<2>;
					let t145 = bits(&t142);
					if t145.count_ones() <= 2 {
						let t146 = words4(x15);
						let t147 = words2(x2);
						let mut t148 = [0u32; 8];
						let mut t149 = t145;
						while t149 != 0 {
							let j = t149.trailing_zeros() as usize;
							t149 &= t149 - 1;
							let t150 = i5420a553dc7525b2(l, lid0, splat(u32::MAX), ((t146[8 + j] as u64) << 32 | t146[j] as u64) as usize as *const u8, t147[j]);
							t148[j] = t150;
						}
						t144 = regs2(t148);
					} else {
						t144 = ifb0d6a70d95b3f3a(l, lid0, t142, x15, x2);
					}
					let t151 = ix_on(t142, t0);
					let t152 = ld_u32(x0b.wrapping_add(184u64 as usize) as *const u8, t151, 208);
					let t153 = ceq_r(t144, t152);
					t143 = bsl_r(t142, t153, t143);
				}
				x16 = t143;
				x17 = 0u32;
				let mut t154 = t121;
				loop {
					let t155 = splat(x17);
					let t156 = clt_r(t155, x2);
					let t157 = t156 & x16;
					t154 = t154 & t157;
					if !any(&t154) { break; }
					let t158: R<2>;
					let t159 = bits(&t154);
					if t159.count_ones() <= 2 {
						let t160 = words4(x15);
						let mut t161 = [0u32; 8];
						let mut t162 = t159;
						while t162 != 0 {
							let j = t162.trailing_zeros() as usize;
							t162 &= t162 - 1;
							let t163 = i5420a553dc7525b2(l, lid0, splat(u32::MAX), ((t160[8 + j] as u64) << 32 | t160[j] as u64) as usize as *const u8, x17);
							t161[j] = t163;
						}
						t158 = regs2(t161);
					} else {
						let t164 = splat(x17);
						t158 = ifb0d6a70d95b3f3a(l, lid0, t154, x15, t164);
					}
					let t165: R<2>;
					let t166 = bits(&t154);
					if t166.count_ones() <= 2 {
						let mut t167 = [0u32; 8];
						let mut t168 = t166;
						while t168 != 0 {
							let j = t168.trailing_zeros() as usize;
							t168 &= t168 - 1;
							let t169 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), x17);
							t167[j] = t169;
						}
						t165 = regs2(t167);
					} else {
						let t170: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(208))));
						let t171: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(208))));
						let t172 = cat_w(lo(t170), lo(t171));
						let t173 = splat64(x0b as usize as u64) + t172;
						let t174 = cat_w(lo(t173), hi(t173));
						let t175 = splat(x17);
						t165 = icf0024cbfeca44f8(l, lid0, t154, t174, t175);
					}
					let t176 = ceq_r(t158, t165);
					x16 = bsl_r(t154, t176, x16);
					let t177 = t154 & live;
					let t178 = x17;
					x17 = x17.wrapping_add(1u32);
				}
				let t179 = !x16;
				let t180 = t121 & t179;
				if any(&t180) {
					t124 = t124 | t180;
				}
				let t181: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t121[r], live[r]), t124[r])));
				if any(&t181) {
					let t182 = splat(4u32);
					let t183 = words2(t0);
					stj_u32(t181, t182, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t183[j] as usize * 208));
					let t184 = cne_r(x2, t8);
					let t185 = t181 & t184;
					{
						let t186: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(208))));
						let t187: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(208))));
						let t188 = cat_w(lo(t186), lo(t187));
						let t189 = splat64(x0b as usize as u64) + t188;
						let t190 = cat_w(lo(t189), hi(t189));
						i99c1e613c9cca619(l, lid0, t185, t190, x15);
					}
					let t191 = t181 & !t184;
					if any(&t191) {
						let t192 = ix_on(t191, t37);
						x18 = ld_u64(x1b as *const u8, t192, 80);
						let t193 = addrs_w(x18, t191);
						let t194 = x15 - x18;
						let t195: u64 = 1i64 as u64;
						let t196 = splat(t195 as u32);
						let t197 = splat((t195 >> 32) as u32);
						let (mut t198xl, mut t198xh, mut t198yl, mut t198yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
						vst1q_u32(t198xl.as_mut_ptr().add(0), t194[0]); vst1q_u32(t198xh.as_mut_ptr().add(0), t194[2]); vst1q_u32(t198yl.as_mut_ptr().add(0), t196[0]); vst1q_u32(t198yh.as_mut_ptr().add(0), t197[0]);
						vst1q_u32(t198xl.as_mut_ptr().add(4), t194[1]); vst1q_u32(t198xh.as_mut_ptr().add(4), t194[3]); vst1q_u32(t198yl.as_mut_ptr().add(4), t196[1]); vst1q_u32(t198yh.as_mut_ptr().add(4), t197[1]);
						for j in 0..8 { let q = (((t198xh[j] as u64) << 32 | t198xl[j] as u64) as i64).checked_div(((t198yh[j] as u64) << 32 | t198yl[j] as u64) as i64).unwrap_or(0) as u64; t198xl[j] = q as u32; t198xh[j] = (q >> 32) as u32; }
						let t199: R<2> = R([vld1q_u32(t198xl.as_ptr().add(0)), vld1q_u32(t198xl.as_ptr().add(4))]);
						let t200: R<2> = R([vld1q_u32(t198xh.as_ptr().add(0)), vld1q_u32(t198xh.as_ptr().add(4))]);
						let t201 = cat_w(t199, t200);
						x19 = lo(t201);
						let t202 = splat(40u32);
						let t203 = x19 + t202;
						let t204: R<2>;
						let t205 = bits(&t191);
						if t205.count_ones() <= 2 {
							let t206 = words4(x18);
							let t207 = words2(t203);
							let mut t208 = [0u32; 8];
							let mut t209 = t205;
							while t209 != 0 {
								let j = t209.trailing_zeros() as usize;
								t209 &= t209 - 1;
								let t210 = ie0ed307f4b175115(l, lid0, splat(u32::MAX), ((t206[8 + j] as u64) << 32 | t206[j] as u64) as usize as *const u8, t207[j], 4u32);
								t208[j] = t210;
							}
							t204 = regs2(t208);
						} else {
							t204 = i1c43e472eaa43ec5(l, lid0, t191, x18, t203, 4u32);
						}
						let t211 = words2(t0);
						stj_u32(t191, t204, |j| (x0b.wrapping_add(172u64 as usize) as *mut u8).add(t211[j] as usize * 208));
						let t212 = words2(t0);
						stj_u32(t191, t8, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t212[j] as usize * 208));
						let t213 = x19 + t202;
						let t214: R<2>;
						let t215 = bits(&t191);
						if t215.count_ones() <= 2 {
							let t216 = words4(x18);
							let t217 = words2(t213);
							let mut t218 = [0u32; 8];
							let mut t219 = t215;
							while t219 != 0 {
								let j = t219.trailing_zeros() as usize;
								t219 &= t219 - 1;
								let t220 = i73dce52077d13813(l, lid0, splat(u32::MAX), ((t216[8 + j] as u64) << 32 | t216[j] as u64) as usize as *const u8, t217[j]);
								t218[j] = t220;
							}
							t214 = regs2(t218);
						} else {
							t214 = ie9d32d32f2cbad6b(l, lid0, t191, x18, t213);
						}
						let t221 = words2(t0);
						stj_u32(t191, t214, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t221[j] as usize * 208));
					}
					let t222 = ix_on(t181, t0);
					x20 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t222, 208);
					let t223 = ix_on(t181, t0);
					x21 = ld_u32(x0b.wrapping_add(164u64 as usize) as *const u8, t223, 208);
					let t224 = ix_on(t181, t0);
					x22 = ld_u32(x0b.wrapping_add(164u64 as usize) as *const u8, t224, 208);
					let mut t225 = t181;
					loop {
						let t226 = clt_r(x20, x21);
						t225 = t225 & t226;
						if !any(&t225) { break; }
						let t227 = x20 + x21;
						x23 = R(core::array::from_fn(|r| vshlq_u32(t227[r], vdupq_n_s32(-1))));
						let t228: R<2>;
						let t229 = bits(&t225);
						if t229.count_ones() <= 2 {
							let t230 = words2(x23);
							let mut t231 = [0u32; 8];
							let mut t232 = t229;
							while t232 != 0 {
								let j = t232.trailing_zeros() as usize;
								t232 &= t232 - 1;
								let t233 = i7edaf2175777dc02(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), t230[j]);
								t231[j] = t233;
							}
							t228 = regs2(t231);
						} else {
							let t234: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(208))));
							let t235: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(208))));
							let t236 = cat_w(lo(t234), lo(t235));
							let t237 = splat64(x0b as usize as u64) + t236;
							let t238 = cat_w(lo(t237), hi(t237));
							t228 = if3e458982472362b(l, lid0, t225, t238, x23);
						}
						let t239 = ix_on(t225, t0);
						let t240 = ld_u32(x0b.wrapping_add(184u64 as usize) as *const u8, t239, 208);
						let t241 = id32b86ce211559fa(l, lid0, t225, x1b, x1i, t228, t240);
						let t242 = ix_on(t225, t0);
						let t243 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t242, 208);
						let t244 = lt64s(t241, t243);
						let t245 = t225 & t244;
						{
							let t246 = splat(1u32);
							let t247 = x23 + t246;
							x20 = bsl_r(t245, t247, x20);
						}
						let t248 = t225 & !t244;
						{
							x21 = bsl_r(t248, x23, x21);
						}
					}
					let t249 = words2(t0);
					stj_u32(t181, x20, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t249[j] as usize * 208));
					x21 = x22;
					let mut t250 = t181;
					loop {
						let t251 = clt_r(x20, x21);
						t250 = t250 & t251;
						if !any(&t250) { break; }
						let t252 = x20 + x21;
						x24 = R(core::array::from_fn(|r| vshlq_u32(t252[r], vdupq_n_s32(-1))));
						let t253: R<2>;
						let t254 = bits(&t250);
						if t254.count_ones() <= 2 {
							let t255 = words2(x24);
							let mut t256 = [0u32; 8];
							let mut t257 = t254;
							while t257 != 0 {
								let j = t257.trailing_zeros() as usize;
								t257 &= t257 - 1;
								let t258 = i7edaf2175777dc02(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), t255[j]);
								t256[j] = t258;
							}
							t253 = regs2(t256);
						} else {
							let t259: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(208))));
							let t260: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(208))));
							let t261 = cat_w(lo(t259), lo(t260));
							let t262 = splat64(x0b as usize as u64) + t261;
							let t263 = cat_w(lo(t262), hi(t262));
							t253 = if3e458982472362b(l, lid0, t250, t263, x24);
						}
						let t264 = ix_on(t250, t0);
						let t265 = ld_u32(x0b.wrapping_add(184u64 as usize) as *const u8, t264, 208);
						let t266 = id32b86ce211559fa(l, lid0, t250, x1b, x1i, t253, t265);
						let t267 = ix_on(t250, t0);
						let t268 = ld_u64(x0b.wrapping_add(200u64 as usize) as *const u8, t267, 208);
						let t269 = ge64s(t268, t266);
						let t270 = t250 & t269;
						{
							let t271 = splat(1u32);
							let t272 = x24 + t271;
							x20 = bsl_r(t270, t272, x20);
						}
						let t273 = t250 & !t269;
						{
							x21 = bsl_r(t273, x24, x21);
						}
					}
					let t274 = words2(t0);
					stj_u32(t181, x20, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t274[j] as usize * 208));
					let t275 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
					res = bsl_r(t181, t275, res);
					live = live & !t181;
				}
				let t276 = t121 & live;
				let t277 = x13;
				x13 = x13.wrapping_add(1u32);
				t121 = t121 & live;
			}
			if any(&live) {
				let t278 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(live, t278, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `sk_atomic_register`.
pub(super) unsafe fn ib2ebf4934e4a0fa4(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>) {
	let [mut x4, mut x5, mut x6] = [Z2; 3];
	let mut x3 = Z4;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(!3u32);
	let t1 = x1 & t0;
	let t2: R<2> = lo(t1);
	let t3 = splat64(x0.wrapping_add(80usize) as usize as u64) + cat_w(t2, Z2);
	x3 = cat_w(lo(t3), hi(t3));
	let t4 = addrs_w(x3, live);
	let t5 = splat(3u32);
	let t6 = x1 & t5;
	let t7 = splat(8u32);
	x4 = t7 * t6;
	x5 = ldj_u32(|j| (t4[j] as *const u8) as *const u8);
	let mut t8 = live;
	loop {
		let t9 = splat(if true { u32::MAX } else { 0 });
		t8 = t8 & t9;
		if !any(&t8) { break; }
		let t10: R<2> = R(core::array::from_fn(|r| vshlq_u32(x5[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(x4[r], vdupq_n_u32(31)))))));
		let t11 = splat(255u32);
		let t12 = t10 & t11;
		let t13 = cge_r(t12, x2);
		let t14 = t8 & t13;
		{
			live = live & !t14;
		}
		let t15 = t8 & live;
		if any(&t15) {
			let t16: R<2> = R(core::array::from_fn(|r| vshlq_u32(t11[r], vreinterpretq_s32_u32(vandq_u32(x4[r], vdupq_n_u32(31))))));
			let t17 = !t16;
			let t18 = x5 & t17;
			let t19: R<2> = R(core::array::from_fn(|r| vshlq_u32(x2[r], vreinterpretq_s32_u32(vandq_u32(x4[r], vdupq_n_u32(31))))));
			let t20 = t18 | t19;
			x6 = ife9d57c6dc79fc4e(l, lid0, t15, x3, x5, t20);
			let t21 = ceq_r(x6, x5);
			let t22 = t15 & t21;
			{
				live = live & !t22;
			}
			let t23 = t15 & live;
			if any(&t23) {
				x5 = x6;
			}
		}
		let t24 = t8 & live;
		t8 = t8 & live;
	}
}

/// `ic_get`.
pub(super) unsafe fn ib2eedb7de6deb8a6(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
	let [mut x2, mut x3, mut x4, mut x6, mut x7, mut x8, mut x11, mut x15] = [Z2; 8];
	let [mut x5, mut x9, mut x10, mut x12, mut x13, mut x14, mut x16, mut x17] = [Z4; 8];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(0u64);
	x2 = lda_u32(t0, live);
	let t1 = x0 + splat64(4u64);
	x3 = lda_u32(t1, live);
	let t2 = x0 + splat64(12u64);
	x4 = lda_u32(t2, live);
	let t3 = x0 + splat64(24u64);
	x5 = lda_u64(t3, live);
	let t4 = Z2;
	let t5 = ceq_r(x2, t4);
	let t6 = t5 & live;
	if any(&t6) {
		res = x5;
		return res;
	}
	let t7 = splat(1u32);
	let t8 = ceq_r(x2, t7);
	let t9 = t8 & live;
	if any(&t9) {
		let t10 = i6a77f5b9a2577c76(l, lid0, live, x0);
		let t11: R<2> = lo(x1);
		let t12: R<2> = lo(x3);
		let t13 = cat_w(t11, Z2) * cat_w(t12, Z2);
		let t14 = i8f3062660cf2841b(l, lid0, live, x3);
		let t15 = if686c342a652ee2a(l, lid0, live, t10, t13, t14);
		res = x5 + t15;
		return res;
	}
	let t16 = splat(2u32);
	let t17 = ceq_r(x2, t16);
	let t18 = t17 & live;
	if any(&t18) {
		x6 = t4;
		let t19 = x0 + splat64(16u64);
		x7 = lda_u32(t19, live);
		let mut t20 = live;
		loop {
			let t21 = x7 - x6;
			let t22 = cgt_r(t21, t7);
			t20 = t20 & t22;
			if !any(&t20) { break; }
			let t23 = x6 + x7;
			x8 = R(core::array::from_fn(|r| vshlq_u32(t23[r], vdupq_n_s32(-1))));
			let t24: R<2>;
			let t25 = bits(&t20);
			if t25.count_ones() <= 2 {
				let t26 = words4(x0);
				let t27 = words2(x8);
				let mut t28 = [0u32; 8];
				let mut t29 = t25;
				while t29 != 0 {
					let j = t29.trailing_zeros() as usize;
					t29 &= t29 - 1;
					let t30 = ia8b423c11546ccb5(l, lid0, splat(u32::MAX), ((t26[8 + j] as u64) << 32 | t26[j] as u64) as usize as *const u8, t27[j]);
					t28[j] = t30;
				}
				t24 = regs2(t28);
			} else {
				t24 = id3dcf45f96c227e1(l, lid0, t20, x0, x8);
			}
			let t31 = cle_r(t24, x1);
			let t32 = t20 & t31;
			{
				x6 = bsl_r(t32, x8, x6);
			}
			let t33 = t20 & !t31;
			{
				x7 = bsl_r(t33, x8, x7);
			}
		}
		let t34 = i6a77f5b9a2577c76(l, lid0, live, x0);
		let t35: R<2> = lo(x6);
		let t36: R<2> = lo(x3);
		let t37 = cat_w(t35, Z2) * cat_w(t36, Z2);
		let t38 = i8f3062660cf2841b(l, lid0, live, x3);
		let t39 = if686c342a652ee2a(l, lid0, live, t34, t37, t38);
		res = x5 + t39;
		return res;
	}
	let t40 = splat(3u32);
	let t41 = ceq_r(x2, t40);
	let t42 = t41 & live;
	if any(&t42) {
		let t43 = ceq_r(x3, t4);
		let mut t44 = Z4;
		let t45 = live & t43;
		let t46 = live & !t43;
		{
			let t47 = splat64(0u64);
			t44 = bsl_w(t45, t47, t44);
		}
		if any(&t46) {
			let t48: R<4>;
			let t49 = bits(&t46);
			if t49.count_ones() <= 2 {
				let t50 = words4(x0);
				let mut t51 = [0u32; 16];
				let mut t52 = t49;
				while t52 != 0 {
					let j = t52.trailing_zeros() as usize;
					t52 &= t52 - 1;
					let t53 = i4d701c88fb99c125(l, lid0, splat(u32::MAX), ((t50[8 + j] as u64) << 32 | t50[j] as u64) as usize as *const u8);
					let t54: u64 = t53 as usize as u64;
					t51[j] = t54 as u32;
					t51[8 + j] = (t54 >> 32) as u32;
				}
				t48 = regs4(t51);
			} else {
				t48 = i6a77f5b9a2577c76(l, lid0, t46, x0);
			}
			let t55: R<2> = lo(x1);
			let t56: R<2> = lo(x3);
			let t57 = cat_w(t55, Z2) * cat_w(t56, Z2);
			let t58: R<4>;
			let t59 = bits(&t46);
			if t59.count_ones() <= 2 {
				let t60 = words2(x3);
				let mut t61 = [0u32; 16];
				let mut t62 = t59;
				while t62 != 0 {
					let j = t62.trailing_zeros() as usize;
					t62 &= t62 - 1;
					let t63 = i7f6e73bf88b6e7ad(l, lid0, splat(u32::MAX), t60[j]);
					let t64: u64 = t63;
					t61[j] = t64 as u32;
					t61[8 + j] = (t64 >> 32) as u32;
				}
				t58 = regs4(t61);
			} else {
				t58 = i8f3062660cf2841b(l, lid0, t46, x3);
			}
			let t65: R<4>;
			let t66 = bits(&t46);
			if t66.count_ones() <= 2 {
				let t67 = words4(t48);
				let t68 = words4(t57);
				let t69 = words4(t58);
				let mut t70 = [0u32; 16];
				let mut t71 = t66;
				while t71 != 0 {
					let j = t71.trailing_zeros() as usize;
					t71 &= t71 - 1;
					let t72 = i2227fffacd1c5c72(l, lid0, splat(u32::MAX), ((t67[8 + j] as u64) << 32 | t67[j] as u64) as usize as *const u8, (t68[8 + j] as u64) << 32 | t68[j] as u64, (t69[8 + j] as u64) << 32 | t69[j] as u64);
					let t73: u64 = t72;
					t70[j] = t73 as u32;
					t70[8 + j] = (t73 >> 32) as u32;
				}
				t65 = regs4(t70);
			} else {
				t65 = if686c342a652ee2a(l, lid0, t46, t48, t57, t58);
			}
			t44 = bsl_w(t46, t65, t44);
		}
		x9 = t44;
		let t74 = x0 + splat64(32u64);
		let t75 = lda_u64(t74, live);
		let t76 = i3a0e1f38775a9b72(l, lid0, live, x1, t75);
		let t77 = x5 + t76;
		let t78 = x0 + splat64(40u64);
		let t79 = lda_u64(t78, live);
		let t80 = t77 + t79;
		res = t80 + x9;
		return res;
	}
	let t81 = splat(4u32);
	let t82 = ceq_r(x2, t81);
	let t83 = t82 & live;
	if any(&t83) {
		x10 = i33587c85458ef7c7(l, lid0, live, x0);
		let t84 = addrs_w(x10, live);
		x11 = R(core::array::from_fn(|r| vshlq_u32(x1[r], vnegq_s32(vdupq_n_s32((7u32 & 31) as i32)))));
		let t85 = x0 + splat64(16u64);
		let t86 = lda_u32(t85, live);
		let t87 = cat_w(lo(t86), Z2);
		let t88 = i7a07396f215cbf07(l, lid0, live, t87, x3);
		x12 = t88 * splat64(64u64);
		let t89: R<2> = lo(x11);
		let t90: R<2> = lo(x3);
		let t91 = cat_w(t89, Z2) * cat_w(t90, Z2);
		let t92 = i8f3062660cf2841b(l, lid0, live, x3);
		x13 = if686c342a652ee2a(l, lid0, live, x10, t91, t92);
		let t93: R<2> = lo(x11);
		let t94: R<2> = lo(x4);
		let t95 = cat_w(t93, Z2) * cat_w(t94, Z2);
		let t96 = x12 + t95;
		let t97 = i8f3062660cf2841b(l, lid0, live, x4);
		x14 = if686c342a652ee2a(l, lid0, live, x10, t96, t97);
		let t98 = splat(127u32);
		x15 = lo(x14) & t98;
		let t99 = i6a77f5b9a2577c76(l, lid0, live, x0);
		let t100 = shr64(x14, 7u64 as u32);
		let t101 = x1 & t98;
		let t102: R<2> = lo(t101);
		let t103: R<2> = lo(x15);
		let t104 = cat_w(t102, Z2) * cat_w(t103, Z2);
		let t105 = t100 + t104;
		let t106 = i8f3062660cf2841b(l, lid0, live, x15);
		x16 = if686c342a652ee2a(l, lid0, live, t99, t105, t106);
		let t107 = x5 + x13;
		res = t107 + x16;
		return res;
	}
	let t108 = i6a77f5b9a2577c76(l, lid0, live, x0);
	let t109: R<2> = lo(x1);
	let t110: R<2> = lo(x4);
	let t111 = cat_w(t109, Z2) * cat_w(t110, Z2);
	let t112 = i8f3062660cf2841b(l, lid0, live, x4);
	x17 = if686c342a652ee2a(l, lid0, live, t108, t111, t112);
	let t113 = i33587c85458ef7c7(l, lid0, live, x0);
	let t114: R<2> = lo(x3);
	let t115 = x17 * cat_w(t114, Z2);
	let t116 = i8f3062660cf2841b(l, lid0, live, x3);
	let t117 = if686c342a652ee2a(l, lid0, live, t113, t115, t116);
	res = x5 + t117;
	return res;
}

/// `k0_is_shape`.
pub(super) unsafe fn ib2f6d02c137666d5(l: &Launch, lid0: u32, x0: *const u8, x1: u32) -> R<2> {
	let mut x2 = Z2;
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	let mut t0 = splat(if (x0.wrapping_add(224usize) as *const i64).read_unaligned() == 0i64 { u32::MAX } else { 0 });
	if !((((x0.wrapping_add(224usize) as *const i64).read_unaligned()) == (0i64))) {
		let t1 = ie30197174507ac87(l, lid0, splat(u32::MAX), x0, x1);
		let t2 = splat(18u32);
		t0 = cne_r(t1, t2);
	}
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t0, t3, res);
		live = live & !t0;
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
				let t8 = i0b010f8b7f2bb112(l, lid0, splat(u32::MAX), x0, x1, 2u32);
				t6[j] = vgetq_lane_u32::<0>(t8[0]);
			}
			t4 = regs2(t6);
		} else {
			t4 = i0b010f8b7f2bb112(l, lid0, live, x0, x1, 2u32);
		}
		x2 = t4;
		let t9 = splat(4294967295u32);
		let t10 = cne_r(x2, t9);
		let t11 = live & t10;
		let mut t12: R<2> = t10;
		if any(&t11) {
			let t13: R<4>;
			let t14 = bits(&t11);
			if t14.count_ones() <= 2 {
				let t15 = words2(x2);
				let mut t16 = [0u32; 16];
				let mut t17 = t14;
				while t17 != 0 {
					let j = t17.trailing_zeros() as usize;
					t17 &= t17 - 1;
					let t18 = i64bc8b8e42ae5ebb(l, lid0, x0, t15[j]);
					let t19: u64 = t18 as u64;
					t16[j] = t19 as u32;
					t16[8 + j] = (t19 >> 32) as u32;
				}
				t13 = regs4(t16);
			} else {
				let t20 = splat64(x0 as usize as u64);
				t13 = i1191676f798a88c6(l, lid0, t11, t20, x2);
			}
			let t21 = eq64(t13, splat64((x0.wrapping_add(224usize) as *const i64).read_unaligned() as u64));
			t12 = bsl_r(t11, t21, t12);
		}
		res = bsl_r(live, t12, res);
		live = live & !live;
	}
	res
}

