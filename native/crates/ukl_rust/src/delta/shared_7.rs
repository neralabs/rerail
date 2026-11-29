//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `sk_group_emit`.
#[inline(never)]
pub(super) unsafe fn i785da03a82cb4a9a(l: &Launch, lid0: u32, x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: u32, x3: u32, x4: u32, arg8: *const u8) -> [uint32x4_t; 8] {
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x17: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x29: u32 = 0;
	let [mut x6, mut x7, mut x13, mut x16, mut x18, mut x19, mut x23, mut x25, mut x27, mut x28, mut x30, mut x12_0, mut x24_0, mut x12_4, mut x24_4] = [[Z; 8]; 15];
	let [mut x11, mut x26] = [[Z; 16]; 2];
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
	let t0 = add64(x0, splat64(8u64));
	let t1 = lda_u64(t0, splat(u32::MAX));
	x6 = lo(t1);
	let t2 = addrs_w(x0, splat(u32::MAX));
	let t3 = ldj_u64(|j| (t2[j] as *const u8) as *const u8);
	let t4 = ia41c074faecf0fb3(l, lid0, splat(u32::MAX), t3);
	x7 = splat((2u32).wrapping_add(t4));
	let t5 = ne64(x1, splat64(0u64));
	let t6 = iota(x3);
	let t7 = [Z; 8];
	let t8 = ceq_r(t6, t7);
	let t9 = and_r(t5, t8);
	{
		let t10 = add64(x1, splat64(((x2) as u64)));
		let t11 = splat(((1u8) as u32));
		sta_u8(t10, t9, t11);
		let t12: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(255)));
		let t13 = add64(x1, splat64((((x2).wrapping_add(1u32)) as u64)));
		sta_u8(t13, t9, t12);
		let t14 = ldj_u64(|j| (t2[j] as *const u8) as *const u8);
		let t15 = splat((x2).wrapping_add(2u32));
		let t16 = i429dce74af194ebf(l, lid0, t9, x1, t15, t14);
	}
	let t17 = ne64(x1, splat64(0u64));
	if any(&t17) {
		x8 = x3;
		loop {
			// Full rounds: every lane goes on.
			let t18 = iota(x8);
			let t19 = splat(256u32);
			let t20 = clt_r(t18, t19);
			if !all(&t20) { break; }
			let t21 = add64(x0, splat64(80u64));
			let t22: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((80u64) as u64 as usize));
			let t23: [uint32x4_t; 8] = lo(t18);
			let t24 = add64(t21, cat_w(t23, [Z; 8]));
			let t25 = lda_u8(t24, splat(u32::MAX));
			let t26 = splat(x2);
			let t27 = add_r(t26, x7);
			let t28 = add_r(t27, t18);
			let t29: [uint32x4_t; 8] = lo(t28);
			let t30 = add64(x1, cat_w(t29, [Z; 8]));
			staf_u8(t30, t25);
			x8 = x8.wrapping_add(x4);
		}
		let mut t31 = live;
		loop {
			// Lanes part: each its own rounds.
			let t32 = iota(x8);
			let t33 = splat(256u32);
			let t34 = clt_r(t32, t33);
			t31 = and_r(t31, t34);
			if !(any(&t31)) { break; }
			let t35 = add64(x0, splat64(80u64));
			let t36: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((80u64) as u64 as usize));
			let t37: [uint32x4_t; 8] = lo(t32);
			let t38 = add64(t35, cat_w(t37, [Z; 8]));
			let t39 = lda_u8(t38, t31);
			let t40 = splat(x2);
			let t41 = add_r(t40, x7);
			let t42 = add_r(t41, t32);
			let t43: [uint32x4_t; 8] = lo(t42);
			let t44 = add64(x1, cat_w(t43, [Z; 8]));
			sta_u8(t44, t31, t39);
			let t45 = and_r(t31, live);
			x8 = x8.wrapping_add(x4);
		}
	}
	let t46 = splat(256u32);
	x7 = add_r(x7, t46);
	x9 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x9) < (256u32))) { break; }
		x10 = x3.wrapping_add(x9);
		let t47 = iota(x10);
		let t48 = clt_r(t47, t46);
		let mut t49 = [Z; 16];
		let t50 = mvn_r(t48);
		if any(&t48) {
			let t51 = add64(x0, splat64(336u64));
			let t52: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((336u64) as u64 as usize));
			let t53: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t47[r]));
			let t54: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t47[r]));
			let t55 = cat_w(t53, t54);
			let t56 = add64(t51, t55);
			let t57 = lda_u32(t56, t48);
			let t58 = sx64(t57);
			let t59: [uint32x4_t; 16];
			let t60 = bits(&t48);
			if t60.count_ones() <= 2 {
				let t61 = words16(t58);
				let mut t62 = [0u32; 64];
				let mut t63 = t60;
				while t63 != 0 {
					let j = t63.trailing_zeros() as usize;
					t63 &= t63 - 1;
					let t64 = splat64((((((t61[32 + j] as u64) << 32 | t61[j] as u64) as i64)) as u64));
					let t65 = if57ece7d7605de02(l, lid0, splat(u32::MAX), t64);
					t62[j] = vgetq_lane_u32::<0>(t65[0]);
					t62[32 + j] = vgetq_lane_u32::<0>(t65[8]);
				}
				t59 = regs16(t62);
			} else {
				t59 = if57ece7d7605de02(l, lid0, t48, t58);
			}
			t49 = bsl_w(t48, t59, t49);
		}
		{
			let t66 = splat64(0u64);
			t49 = bsl_w(t50, t66, t49);
		}
		x11 = t49;
		let t67 = clt_r(t47, t46);
		let mut t68 = [Z; 8];
		let t69 = mvn_r(t67);
		if any(&t67) {
			let t70: [uint32x4_t; 8];
			let t71 = bits(&t67);
			if t71.count_ones() <= 2 {
				let t72 = words16(x11);
				let mut t73 = [0u32; 32];
				let mut t74 = t71;
				while t74 != 0 {
					let j = t74.trailing_zeros() as usize;
					t74 &= t74 - 1;
					let t75 = splat64(((t72[32 + j] as u64) << 32 | t72[j] as u64));
					let t76 = ief83681099059989(l, lid0, splat(u32::MAX), t75);
					t73[j] = vgetq_lane_u32::<0>(t76[0]);
				}
				t70 = regs8(t73);
			} else {
				t70 = ief83681099059989(l, lid0, t67, x11);
			}
			t68 = bsl_r(t67, t70, t68);
		}
		{
			t68 = bsl_r(t69, t7, t68);
		}
		let t77 = i43b6a1ad53b56a4d(l, lid0, splat(u32::MAX), t68, x3, x4, arg8);
		let t78 = iota(0u32);
		x12_0 = ld_u32((t77.as_ptr() as *const u8) as *const u8, t78, 8);
		x12_4 = ld_u32((t77.as_ptr() as *const u8).wrapping_add(4) as *const u8, t78, 8);
		let t79 = ne64(x1, splat64(0u64));
		let t80 = clt_r(t47, t46);
		let t81 = and_r(t79, t80);
		{
			let t82 = splat(x2);
			let t83 = add_r(t82, x7);
			let t84 = add_r(t83, x12_0);
			let t85 = i6db058e1c7ba1d1b(l, lid0, t81, x1, t84, x11);
		}
		x7 = add_r(x7, x12_4);
		x9 = (x9).wrapping_add(x4);
	}
	let t86 = ceq_r(x6, t7);
	if any(&t86) {
		let t87 = add64(x0, splat64(16u64));
		let t88: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((16u64) as u64 as usize));
		let t89 = ldj_u64(|j| (t88[j] as *const u8) as *const u8);
		x13 = lo(t89);
		let t90 = cat_w(lo(x13), [Z; 8]);
		x14 = ia41c074faecf0fb3(l, lid0, splat(u32::MAX), t90);
		x15 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			let t91 = splat(x15);
			let t92 = clt_r(t91, x13);
			if !(any(&t92)) { break; }
			let t93 = add64(x0, splat64(1360u64));
			let t94: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((1360u64) as u64 as usize));
			let t95 = add64(t93, splat64((((x15) as u64)).wrapping_mul(16u64)));
			let t96: [usize; 32] = core::array::from_fn(|j| t94[j].wrapping_add(((((x15) as u64)).wrapping_mul(16u64)) as u64 as usize));
			let t97 = add64(t95, splat64((0u64).wrapping_mul(8u64)));
			let t98: [usize; 32] = core::array::from_fn(|j| t96[j].wrapping_add(((0u64).wrapping_mul(8u64)) as u64 as usize));
			let t99 = ldj_u64(|j| (t98[j] as *const u8) as *const u8);
			let t100 = if57ece7d7605de02(l, lid0, splat(u32::MAX), t99);
			let t101 = ia41c074faecf0fb3(l, lid0, splat(u32::MAX), t100);
			let t102 = add64(x0, splat64(1360u64));
			let t103: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((1360u64) as u64 as usize));
			let t104 = add64(t102, splat64((((x15) as u64)).wrapping_mul(16u64)));
			let t105: [usize; 32] = core::array::from_fn(|j| t103[j].wrapping_add(((((x15) as u64)).wrapping_mul(16u64)) as u64 as usize));
			let t106 = add64(t104, splat64((1u64).wrapping_mul(8u64)));
			let t107: [usize; 32] = core::array::from_fn(|j| t105[j].wrapping_add(((1u64).wrapping_mul(8u64)) as u64 as usize));
			let t108 = ldj_u64(|j| (t107[j] as *const u8) as *const u8);
			let t109 = ia41c074faecf0fb3(l, lid0, splat(u32::MAX), t108);
			x14 = (x14).wrapping_add((t101).wrapping_add(t109));
			let t110 = x15;
			x15 = (x15).wrapping_add(1u32);
		}
		let t111 = ne64(x1, splat64(0u64));
		let t112 = ceq_r(t6, t7);
		let t113 = and_r(t111, t112);
		{
			let t114 = splat(x2);
			let t115 = add_r(t114, x7);
			let t116 = cat_w(lo(x13), [Z; 8]);
			x16 = i429dce74af194ebf(l, lid0, t113, x1, t115, t116);
			x17 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				let t117 = splat(x17);
				let t118 = clt_r(t117, x13);
				let t119 = and_r(t118, t113);
				if !(any(&t119)) { break; }
				let t120 = add64(x0, splat64(1360u64));
				let t121: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((1360u64) as u64 as usize));
				let t122 = add64(t120, splat64((((x17) as u64)).wrapping_mul(16u64)));
				let t123: [usize; 32] = core::array::from_fn(|j| t121[j].wrapping_add(((((x17) as u64)).wrapping_mul(16u64)) as u64 as usize));
				let t124 = add64(t122, splat64((0u64).wrapping_mul(8u64)));
				let t125: [usize; 32] = core::array::from_fn(|j| t123[j].wrapping_add(((0u64).wrapping_mul(8u64)) as u64 as usize));
				let t126 = ldj_u64(|j| (t125[j] as *const u8) as *const u8);
				let t127 = if57ece7d7605de02(l, lid0, t113, t126);
				let t128 = i429dce74af194ebf(l, lid0, t113, x1, x16, t127);
				let t129 = add64(x0, splat64(1360u64));
				let t130: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((1360u64) as u64 as usize));
				let t131 = add64(t129, splat64((((x17) as u64)).wrapping_mul(16u64)));
				let t132: [usize; 32] = core::array::from_fn(|j| t130[j].wrapping_add(((((x17) as u64)).wrapping_mul(16u64)) as u64 as usize));
				let t133 = add64(t131, splat64((1u64).wrapping_mul(8u64)));
				let t134: [usize; 32] = core::array::from_fn(|j| t132[j].wrapping_add(((1u64).wrapping_mul(8u64)) as u64 as usize));
				let t135 = ldj_u64(|j| (t134[j] as *const u8) as *const u8);
				x16 = i429dce74af194ebf(l, lid0, t113, x1, t128, t135);
				let t136 = x17;
				x17 = (x17).wrapping_add(1u32);
			}
		}
		let t137 = splat(x14);
		res = add_r(x7, t137);
		return res;
	}
	let t138 = splat(2u32);
	let t139 = ceq_r(x6, t138);
	if any(&t139) {
		let t140 = add64(x0, splat64(48u64));
		let t141: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((48u64) as u64 as usize));
		let t142 = ldj_u64(|j| (t141[j] as *const u8) as *const u8);
		x18 = lo(t142);
		x19 = t7;
		x20 = x3;
		let mut t143 = live;
		loop {
			let t144 = bits(&t143);
			if t144.count_ones() <= 2 {
				let mut t145 = t144;
				while t145 != 0 {
					let j = t145.trailing_zeros() as usize;
					t145 &= t145 - 1;
					let t146 = words16(x0);
					let mut x0_j: *const u8 = (((t146[32 + j] as u64) << 32 | t146[j] as u64) as usize as *const u8);
					let t147 = words8(x18);
					let mut x18_j: u32 = t147[j];
					let t148 = words8(x19);
					let mut x19_j: u32 = t148[j];
					let mut x20_j: u32 = (x20).wrapping_add(j as u32);
					loop {
						if !(((x20_j) < (x18_j))) { break; }
						let mut t149: bool = (((x0_j.wrapping_add(18768u64 as usize).wrapping_add((((x20_j) as u64)).wrapping_mul(16u64) as usize).wrapping_add((0u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()) != (-1i64));
						if t149 {
							t149 = (((x0_j.wrapping_add(18768u64 as usize).wrapping_add((((x20_j) as u64)).wrapping_mul(16u64) as usize).wrapping_add((1u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()) > (0i64));
						}
						let t150: u32;
						if t149 {
							t150 = 1u32;
						} else {
							t150 = 0u32;
						}
						x19_j = (x19_j).wrapping_add(t150);
						x20_j = (x20_j).wrapping_add(x4);
					}
					let mut t151 = words8(x19);
					t151[j] = x19_j as u32;
					x19 = regs8(t151);
				}
				break;
			}
			// Lanes part: each its own rounds.
			let t152 = iota(x20);
			let t153 = clt_r(t152, x18);
			t143 = and_r(t143, t153);
			if !(any(&t143)) { break; }
			let t154 = add64(x0, splat64(18768u64));
			let t155: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((18768u64) as u64 as usize));
			let t156: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(t152[r]));
			let t157: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(t152[r]));
			let t158 = cat_w(t156, t157);
			let t159 = add64(t154, t158);
			let t160 = add64(t159, splat64((0u64).wrapping_mul(8u64)));
			let t161 = lda_u64(t160, t143);
			let t162 = ne64(t161, splat64(((-1i64) as u64)));
			let t163 = add64(x0, splat64(18768u64));
			let t164: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((18768u64) as u64 as usize));
			let t165: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(t152[r]));
			let t166: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(t152[r]));
			let t167 = cat_w(t165, t166);
			let t168 = add64(t163, t167);
			let t169 = add64(t168, splat64((1u64).wrapping_mul(8u64)));
			let t170 = lda_u64(t169, t143);
			let t171 = lt64s(splat64(((0i64) as u64)), t170);
			let t172 = and_r(t162, t171);
			let mut t173 = [Z; 8];
			let t174 = and_r(t143, t172);
			let t175 = bic_r(t143, t172);
			{
				let t176 = splat(1u32);
				t173 = bsl_r(t174, t176, t173);
			}
			{
				t173 = bsl_r(t175, t7, t173);
			}
			let t177 = add_r(x19, t173);
			x19 = bsl_r(t143, t177, x19);
			let t178 = and_r(t143, live);
			x20 = x20.wrapping_add(x4);
		}
		let t179 = i7f7a5196cb109211(l, lid0, splat(u32::MAX), x19, x3, x4, arg8);
		x19 = splat(t179);
		let t180 = ne64(x1, splat64(0u64));
		let t181 = ceq_r(t6, t7);
		let t182 = and_r(t180, t181);
		{
			let t183 = splat(x2);
			let t184 = add_r(t183, x7);
			let t185 = cat_w(lo(x19), [Z; 8]);
			let t186 = i6db058e1c7ba1d1b(l, lid0, t182, x1, t184, t185);
		}
		let t187 = cat_w(lo(x19), [Z; 8]);
		let t188 = ief83681099059989(l, lid0, splat(u32::MAX), t187);
		x7 = add_r(x7, t188);
		x21 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			let t189 = splat(x21);
			let t190 = clt_r(t189, x18);
			if !(any(&t190)) { break; }
			x22 = x3.wrapping_add(x21);
			let t191 = iota(x22);
			let t192 = clt_r(t191, x18);
			let t193 = add64(x0, splat64(18768u64));
			let t194: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((18768u64) as u64 as usize));
			let t195: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(t191[r]));
			let t196: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(t191[r]));
			let t197 = cat_w(t195, t196);
			let t198 = add64(t193, t197);
			let t199 = add64(t198, splat64((0u64).wrapping_mul(8u64)));
			let t200 = lda_u64(t199, splat(u32::MAX));
			let t201 = ne64(t200, splat64(((-1i64) as u64)));
			let t202 = and_r(t192, t201);
			let t203 = add64(x0, splat64(18768u64));
			let t204: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((18768u64) as u64 as usize));
			let t205: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(t191[r]));
			let t206: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(t191[r]));
			let t207 = cat_w(t205, t206);
			let t208 = add64(t203, t207);
			let t209 = add64(t208, splat64((1u64).wrapping_mul(8u64)));
			let t210 = lda_u64(t209, splat(u32::MAX));
			let t211 = lt64s(splat64(((0i64) as u64)), t210);
			x23 = and_r(t202, t211);
			let mut t212 = [Z; 8];
			let t213 = mvn_r(x23);
			if any(&x23) {
				let t214 = add64(x0, splat64(18768u64));
				let t215: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((18768u64) as u64 as usize));
				let t216: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(t191[r]));
				let t217: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(t191[r]));
				let t218 = cat_w(t216, t217);
				let t219 = add64(t214, t218);
				let t220 = add64(t219, splat64((0u64).wrapping_mul(8u64)));
				let t221 = lda_u64(t220, x23);
				let t222 = ief83681099059989(l, lid0, x23, t221);
				let t223 = add64(x0, splat64(18768u64));
				let t224: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((18768u64) as u64 as usize));
				let t225: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(t191[r]));
				let t226: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(t191[r]));
				let t227 = cat_w(t225, t226);
				let t228 = add64(t223, t227);
				let t229 = add64(t228, splat64((1u64).wrapping_mul(8u64)));
				let t230 = lda_u64(t229, x23);
				let t231 = ief83681099059989(l, lid0, x23, t230);
				let t232 = add_r(t222, t231);
				t212 = bsl_r(x23, t232, t212);
			}
			{
				t212 = bsl_r(t213, t7, t212);
			}
			let t233 = i43b6a1ad53b56a4d(l, lid0, splat(u32::MAX), t212, x3, x4, arg8);
			let t234 = iota(0u32);
			x24_0 = ld_u32((t233.as_ptr() as *const u8) as *const u8, t234, 8);
			x24_4 = ld_u32((t233.as_ptr() as *const u8).wrapping_add(4) as *const u8, t234, 8);
			let t235 = ne64(x1, splat64(0u64));
			let t236 = and_r(t235, x23);
			{
				let t237 = splat(x2);
				let t238 = add_r(t237, x7);
				let t239 = add_r(t238, x24_0);
				let t240 = add64(x0, splat64(18768u64));
				let t241: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((18768u64) as u64 as usize));
				let t242: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(t191[r]));
				let t243: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(t191[r]));
				let t244 = cat_w(t242, t243);
				let t245 = add64(t240, t244);
				let t246 = add64(t245, splat64((0u64).wrapping_mul(8u64)));
				let t247 = lda_u64(t246, t236);
				let t248 = i6db058e1c7ba1d1b(l, lid0, t236, x1, t239, t247);
				let t249 = add64(x0, splat64(18768u64));
				let t250: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((18768u64) as u64 as usize));
				let t251: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(t191[r]));
				let t252: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(t191[r]));
				let t253 = cat_w(t251, t252);
				let t254 = add64(t249, t253);
				let t255 = add64(t254, splat64((1u64).wrapping_mul(8u64)));
				let t256 = lda_u64(t255, t236);
				let t257 = i6db058e1c7ba1d1b(l, lid0, t236, x1, t248, t256);
			}
			x7 = add_r(x7, x24_4);
			x21 = (x21).wrapping_add(x4);
		}
		res = x7;
		return res;
	}
	let t258 = splat(1u32);
	x25 = ceq_r(x6, t258);
	let mut t259 = [Z; 16];
	let t260 = mvn_r(x25);
	{
		let t261 = add64(x0, splat64(2384u64));
		let t262: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((2384u64) as u64 as usize));
		t259 = bsl_w(x25, t261, t259);
	}
	{
		let t263 = add64(x0, splat64(51536u64));
		let t264: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((51536u64) as u64 as usize));
		t259 = bsl_w(t260, t263, t259);
	}
	x26 = t259;
	let t265 = addrs_w(x26, splat(u32::MAX));
	let mut t266 = [Z; 8];
	let t267 = mvn_r(x25);
	{
		let t268 = splat(4096u32);
		t266 = bsl_r(x25, t268, t266);
	}
	{
		let t269 = splat(8192u32);
		t266 = bsl_r(t267, t269, t266);
	}
	x27 = t266;
	x28 = t7;
	x29 = x3;
	let mut t270 = live;
	loop {
		let t271 = bits(&t270);
		if t271.count_ones() <= 2 {
			let mut t272 = t271;
			while t272 != 0 {
				let j = t272.trailing_zeros() as usize;
				t272 &= t272 - 1;
				let t273 = words16(x26);
				let mut x26_j: *const u8 = (((t273[32 + j] as u64) << 32 | t273[j] as u64) as usize as *const u8);
				let t274 = words8(x27);
				let mut x27_j: u32 = t274[j];
				let t275 = words8(x28);
				let mut x28_j: u32 = t275[j];
				let mut x29_j: u32 = (x29).wrapping_add(j as u32);
				loop {
					if !(((x29_j) < (x27_j))) { break; }
					let t276: u32;
					if (((x26_j.wrapping_add((((x29_j) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) {
						t276 = 1u32;
					} else {
						t276 = 0u32;
					}
					x28_j = (x28_j).wrapping_add(t276);
					x29_j = (x29_j).wrapping_add(x4);
				}
				let mut t277 = words8(x28);
				t277[j] = x28_j as u32;
				x28 = regs8(t277);
			}
			break;
		}
		// Lanes part: each its own rounds.
		let t278 = iota(x29);
		let t279 = clt_r(t278, x27);
		t270 = and_r(t270, t279);
		if !(any(&t270)) { break; }
		let t280: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t278[r]));
		let t281: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t278[r]));
		let t282 = cat_w(t280, t281);
		let t283 = add64(x26, t282);
		let t284 = lda_u32(t283, t270);
		let t285 = cne_r(t284, t7);
		let mut t286 = [Z; 8];
		let t287 = and_r(t270, t285);
		let t288 = bic_r(t270, t285);
		{
			t286 = bsl_r(t287, t258, t286);
		}
		{
			t286 = bsl_r(t288, t7, t286);
		}
		let t289 = add_r(x28, t286);
		x28 = bsl_r(t270, t289, x28);
		let t290 = and_r(t270, live);
		x29 = x29.wrapping_add(x4);
	}
	let t291 = i7f7a5196cb109211(l, lid0, splat(u32::MAX), x28, x3, x4, arg8);
	x28 = splat(t291);
	let t292 = ne64(x1, splat64(0u64));
	let t293 = ceq_r(t6, t7);
	let t294 = and_r(t292, t293);
	{
		let t295 = splat(x2);
		let t296 = add_r(t295, x7);
		let t297 = cat_w(lo(x28), [Z; 8]);
		x30 = i6db058e1c7ba1d1b(l, lid0, t294, x1, t296, t297);
		let t298 = and_r(x25, t294);
		if any(&t298) {
			let t299 = add64(x0, splat64(24u64));
			let t300: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((24u64) as u64 as usize));
			let t301 = ldj_u64(|j| (t300[j] as *const u8) as *const u8);
			let t302 = if57ece7d7605de02(l, lid0, t294, t301);
			let t303 = i429dce74af194ebf(l, lid0, t294, x1, x30, t302);
		}
	}
	let t304 = cat_w(lo(x28), [Z; 8]);
	let t305 = ief83681099059989(l, lid0, splat(u32::MAX), t304);
	let mut t306 = [Z; 8];
	let t307 = mvn_r(x25);
	if any(&x25) {
		let t308 = add64(x0, splat64(24u64));
		let t309: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((24u64) as u64 as usize));
		let t310 = ldj_u64(|j| (t309[j] as *const u8) as *const u8);
		let t311 = if57ece7d7605de02(l, lid0, x25, t310);
		let t312: [uint32x4_t; 8];
		let t313 = bits(&x25);
		if t313.count_ones() <= 2 {
			let t314 = words16(t311);
			let mut t315 = [0u32; 32];
			let mut t316 = t313;
			while t316 != 0 {
				let j = t316.trailing_zeros() as usize;
				t316 &= t316 - 1;
				let t317 = splat64(((t314[32 + j] as u64) << 32 | t314[j] as u64));
				let t318 = ia41c074faecf0fb3(l, lid0, splat(u32::MAX), t317);
				t315[j] = t318;
			}
			t312 = regs8(t315);
		} else {
			let t319 = ia41c074faecf0fb3(l, lid0, x25, t311);
			t312 = splat(t319);
		}
		t306 = bsl_r(x25, t312, t306);
	}
	{
		t306 = bsl_r(t307, t7, t306);
	}
	let t320 = add_r(t305, t306);
	x7 = add_r(x7, t320);
	res = i680200230c354f2a(l, lid0, x26, x27, x1, x2, x7, x3, x4, arg8);
	return res;
}

/// `consolidate_segments_inner`.
#[inline(never)]
pub(super) unsafe fn i7966ea3eda5189d2(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let [mut x7, mut x9] = [[Z; 8]; 2];
	let mut x12 = [Z; 16];
	let mut live = splat(u32::MAX);
	x7 = [Z; 8];
	let t0 = (gid0 >> 5);
	x8 = iee8b7f1c84c1c788(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = (arg1).wrapping_add((((((((x8).wrapping_mul(a0)) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg2 = (arg2).wrapping_add(((((((x8).wrapping_mul(a1)) as u64)) as u64 as usize as *const u8)) as usize);
	arg4 = (arg4).wrapping_add((((((((x8).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg5 = (arg5).wrapping_add((((((((x8).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	let t1 = splat(32u32);
	let t2 = mul_r(x7, t1);
	let t3 = iota(gid0);
	x9 = sub_r(t3, t2);
	let t4 = splat((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = mvn_r(t5);
	let mut t7: [uint32x4_t; 8] = t5;
	if any(&t6) {
		let t8 = i1cf5822ae9a62d6d(l, lid0, t6, arg5);
		let t9 = splat(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = bic_r(live, t7);
	}
	if any(&live) {
		let t10 = ia2aa659e5846d98b(l, lid0, live, arg0, arg1, arg2, ((1i32) != 0));
		let t11 = splat64(((arg0) as usize as u64));
		let t12 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = if7427150a26a82ee(l, lid0, live, t11, t12);
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32(((t10.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t15, 40);
		let t17 = i07cae3d296f5f096(l, lid0, live, t13, t16);
		let t18 = splat64(((arg0) as usize as u64));
		let t19 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = if7427150a26a82ee(l, lid0, live, t18, t19);
		let t20 = addrs_w(x12, live);
		ibb1177a3b3299f4a(l, lid0, live, (t10.as_ptr() as *const u8), 0u32, (t17.as_ptr() as *const u8), 0u32, x9);
	}
}

/// `intern_hash_inner`.
#[inline(never)]
pub(super) unsafe fn i796963cf479e9767(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let [mut x7, mut x9, mut x13, mut x14] = [[Z; 8]; 4];
	let [mut x15, mut x16] = [[Z; 16]; 2];
	let mut live = splat(u32::MAX);
	let t0 = [Z; 8];
	x7 = t0;
	let t1 = (gid0 >> 5);
	x8 = iee8b7f1c84c1c788(l, lid0, arg5, x3, t1, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = (arg1).wrapping_add((((((((x8).wrapping_mul(a0)) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg2 = (arg2).wrapping_add(((((((x8).wrapping_mul(a1)) as u64)) as u64 as usize as *const u8)) as usize);
	arg4 = (arg4).wrapping_add((((((((x8).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg5 = (arg5).wrapping_add((((((((x8).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	let t2 = splat(32u32);
	let t3 = mul_r(x7, t2);
	let t4 = iota(gid0);
	x9 = sub_r(t4, t3);
	let t5 = splat((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t6 = cge_r(x9, t5);
	let t7 = mvn_r(t6);
	let mut t8: [uint32x4_t; 8] = t6;
	if any(&t7) {
		let t9 = i1cf5822ae9a62d6d(l, lid0, t7, arg5);
		let t10 = splat(if t9 { u32::MAX } else { 0 });
		t8 = bsl_r(t7, t10, t8);
	}
	{
		live = bic_r(live, t8);
	}
	if any(&live) {
		let t11 = i3c8649032e68d658(l, lid0, live, arg0, arg1, arg2);
		let t12 = splat64(((arg0) as usize as u64));
		let t13 = splat((arg1.wrapping_add((2u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = if7427150a26a82ee(l, lid0, live, t12, t13);
		let t15 = ia2e021fc18694ff3(l, lid0, live, t14);
		let t16 = iota(0u32);
		let t17: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t16[r], vdupq_n_u32(168)));
		let t18: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t16[r], vdupq_n_u32(168)));
		let t19 = cat_w(lo(t17), lo(t18));
		let t20 = add64(splat64((((t11.as_ptr() as *const u8)) as usize as u64)), t19);
		let t21 = cat_w(lo(t20), hi(t20));
		let t22 = ide70a49d076b9e43(l, lid0, live, t21, x9);
		x13 = t0;
		x14 = t0;
		let t23 = ix_on(live, t16);
		let t24 = ld_u8(((t22.as_ptr() as *const u8)).wrapping_add((48u64) as usize) as *const u8, t23, 56);
		let t25 = tst_r(t24, t24);
		let t26 = and_r(live, t25);
		if any(&t26) {
			let t27 = i7cb00418a8788a6d(l, lid0, t26, (t22.as_ptr() as *const u8), 0u32);
			let t28 = iae7982b2505b1af1(l, lid0, t26, (t15.as_ptr() as *const u8), 0u32, (t22.as_ptr() as *const u8), 0u32, t27);
			x13 = bsl_r(t26, t28, x13);
			let t29 = splat(4294967295u32);
			let t30 = ceq_r(x13, t29);
			let t31 = and_r(t26, t30);
			if any(&t31) {
				let t32 = ix_on(t31, t16);
				let t33 = ld_u8(((t22.as_ptr() as *const u8)).wrapping_add((49u64) as usize) as *const u8, t32, 56);
				let t34 = tst_r(t33, t33);
				let mut t35 = [Z; 8];
				let t36 = and_r(t31, t34);
				let t37 = bic_r(t31, t34);
				{
					t35 = bsl_r(t36, t29, t35);
				}
				{
					let t38 = splat(4294967294u32);
					t35 = bsl_r(t37, t38, t35);
				}
				x13 = bsl_r(t31, t35, x13);
			}
		}
		let t39 = ix_on(live, t16);
		let t40 = ld_u8(((t22.as_ptr() as *const u8)).wrapping_add((50u64) as usize) as *const u8, t39, 56);
		let t41 = tst_r(t40, t40);
		let t42 = and_r(live, t41);
		if any(&t42) {
			let t43 = i7cb00418a8788a6d(l, lid0, t42, ((t22.as_ptr() as *const u8)).wrapping_add((24u64) as usize), 0u32);
			let t44 = iae7982b2505b1af1(l, lid0, t42, (t15.as_ptr() as *const u8), 0u32, ((t22.as_ptr() as *const u8)).wrapping_add((24u64) as usize), 0u32, t43);
			x14 = bsl_r(t42, t44, x14);
			let t45 = splat(4294967295u32);
			let t46 = ceq_r(x14, t45);
			let t47 = and_r(t42, t46);
			{
				x14 = bsl_r(t47, t45, x14);
			}
		}
		let t48 = splat64(((arg0) as usize as u64));
		let t49 = splat((arg1.wrapping_add((3u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x15 = if7427150a26a82ee(l, lid0, live, t48, t49);
		let t50 = addrs_w(x15, live);
		let t51: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t16[r], vdupq_n_u32(168)));
		let t52: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t16[r], vdupq_n_u32(168)));
		let t53 = cat_w(lo(t51), lo(t52));
		let t54 = add64(splat64((((t11.as_ptr() as *const u8)) as usize as u64)), t53);
		let t55 = cat_w(lo(t54), hi(t54));
		x16 = ibf22aa903e7bac76(l, lid0, live, t55, x9);
		let t56 = add64(x15, x16);
		sta_u32(t56, live, x13);
		let t57 = add64(x16, splat64(4u64));
		let t58 = add64(x15, t57);
		sta_u32(t58, live, x14);
	}
}

/// `ukl_sg_inclusive_sum_ref`.
#[inline(never)]
pub(super) unsafe fn i7a473c1352933413(l: &Launch, lid0: u32, k: [uint32x4_t; 8], mut x0: [uint32x4_t; 8], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x2: u32 = 0;
	let mut x3 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	x2 = 1u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x2) < (32u32))) { break; }
		x3 = ie1c7fb03cd3b9ffd(l, lid0, live, x0, x2);
		let t0 = splat(x2);
		let t1 = cge_r(x1, t0);
		let t2 = and_r(live, t1);
		{
			let t3 = add_r(x0, x3);
			x0 = bsl_r(t2, t3, x0);
		}
		x2 = (x2).wrapping_shl((1u32) as u32);
	}
	res = x0;
	return res;
}

/// `ukl_stc_u32`.
#[inline(never)]
pub(super) unsafe fn i7aa9f0eb2019a485(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 16]) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = add64(x0, x1);
	let t1 = splat(7u32);
	let t2 = and_r(lo(t0), t1);
	let t3 = splat(3u32);
	let t4 = and_r(t2, t3);
	let t5 = [Z; 8];
	let t6 = ceq_r(t4, t5);
	let t7: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if ((1i32) != 0) { u32::MAX } else { 0 }), t6[r]));
	let t8 = and_r(live, t7);
	{
		let t9: [uint32x4_t; 8] = lo(x2);
		let t10 = add64(x0, x1);
		sta_u32(t10, t8, t9);
	}
	let t11 = bic_r(live, t7);
	{
		i7ef8f07abe801c6f(l, lid0, t11, x0, x1, x2, 32u32);
	}
}

/// `consolidate_xpasses_inner`.
#[inline(never)]
pub(super) unsafe fn i7b081f87e3a43849(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x7, mut x9, mut x14] = [[Z; 8]; 3];
	let mut x12 = [Z; 16];
	let mut live = splat(u32::MAX);
	x7 = [Z; 8];
	let t0 = (gid0 >> 5);
	x8 = iee8b7f1c84c1c788(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = (arg1).wrapping_add((((((((x8).wrapping_mul(a0)) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg2 = (arg2).wrapping_add(((((((x8).wrapping_mul(a1)) as u64)) as u64 as usize as *const u8)) as usize);
	arg4 = (arg4).wrapping_add((((((((x8).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg5 = (arg5).wrapping_add((((((((x8).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	let t1 = splat(32u32);
	let t2 = mul_r(x7, t1);
	let t3 = iota(gid0);
	x9 = sub_r(t3, t2);
	let t4 = splat((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = mvn_r(t5);
	let mut t7: [uint32x4_t; 8] = t5;
	if any(&t6) {
		let t8 = i1cf5822ae9a62d6d(l, lid0, t6, arg5);
		let t9 = splat(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = bic_r(live, t7);
	}
	if any(&live) {
		let t10 = ia2aa659e5846d98b(l, lid0, live, arg0, arg1, arg2, ((1i32) != 0));
		let t11 = splat64(((arg0) as usize as u64));
		let t12 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = if7427150a26a82ee(l, lid0, live, t11, t12);
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32(((t10.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t15, 40);
		let t17 = i07cae3d296f5f096(l, lid0, live, t13, t16);
		let t18 = splat64(((arg0) as usize as u64));
		let t19 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = if7427150a26a82ee(l, lid0, live, t18, t19);
		let t20 = addrs_w(x12, live);
		let t21 = splat64(((arg0) as usize as u64));
		let t22 = splat((arg1.wrapping_add((3u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t23 = if7427150a26a82ee(l, lid0, live, t21, t22);
		let t24 = ix_on(live, t14);
		let t25 = ld_u32(((t10.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t24, 40);
		let t26 = i59cad0beffe4ce0c(l, lid0, live, (t10.as_ptr() as *const u8), 0u32);
		let t27 = ix_on(live, t14);
		let t28 = ld_u32((t26.as_ptr() as *const u8) as *const u8, t27, 184);
		let t29 = i700a268a2eaa4296(l, lid0, live, (t17.as_ptr() as *const u8), 0u32);
		let t30 = mul_r(t28, t29);
		let t31 = i543239df0bdaf391(l, lid0, live, t23, t25, t30);
		let t32 = ix_on(live, t14);
		let t33 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t32, 64);
		let t34 = i8f5c2dc3a8947b95(l, lid0, live, (t17.as_ptr() as *const u8), 0u32);
		let t35 = splat(24u32);
		x14 = ief2a7f47b6ddd250(l, lid0, live, t33, t35, t34);
		let t36 = clt_r(x9, x14);
		let t37 = and_r(live, t36);
		if any(&t37) {
			let t38 = ieea71350138890cb(l, lid0, t37, (t17.as_ptr() as *const u8), 0u32);
			let t39 = ix_on(t37, t14);
			let t40 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t39, 64);
			let t41 = ix_on(t37, t14);
			let t42 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t41, 64);
			let t43 = ix_on(t37, t14);
			let t44 = ld_u32(((t17.as_ptr() as *const u8)).wrapping_add((16u64) as usize) as *const u8, t43, 64);
			let t45 = ix_on(t37, t14);
			let t46 = ld_u32(((t17.as_ptr() as *const u8)).wrapping_add((20u64) as usize) as *const u8, t45, 64);
			let t47 = i8f5c2dc3a8947b95(l, lid0, t37, (t17.as_ptr() as *const u8), 0u32);
			i5409ea1fad2bcd55(l, lid0, t37, (t38.as_ptr() as *const u8), 0u32, t40, 24u32, t42, t44, t46, t47, x9);
		}
		let t48 = bic_r(live, t36);
		if any(&t48) {
			let t49 = i1f937ad230ade49f(l, lid0, t48, (t10.as_ptr() as *const u8), 0u32, x12);
			let t50 = i0e149bdfb55197f2(l, lid0, t48, (t31.as_ptr() as *const u8), 0u32, (t49.as_ptr() as *const u8), 0u32);
			let t51 = ix_on(t48, t14);
			let t52 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t51, 64);
			let t53 = ix_on(t48, t14);
			let t54 = ld_u64((t31.as_ptr() as *const u8) as *const u8, t53, 40);
			let t55 = ix_on(t48, t14);
			let t56 = ld_u32(((t31.as_ptr() as *const u8)).wrapping_add((24u64) as usize) as *const u8, t55, 40);
			let t57 = ix_on(t48, t14);
			let t58 = ld_u32(((t31.as_ptr() as *const u8)).wrapping_add((28u64) as usize) as *const u8, t57, 40);
			let t59 = i59cad0beffe4ce0c(l, lid0, t48, (t10.as_ptr() as *const u8), 0u32);
			let t60 = ix_on(t48, t14);
			let t61 = ld_u32((t59.as_ptr() as *const u8) as *const u8, t60, 184);
			let t62 = i700a268a2eaa4296(l, lid0, t48, (t17.as_ptr() as *const u8), 0u32);
			let t63 = mul_r(t61, t62);
			let t64 = sub_r(x9, x14);
			i3ecb84f9659182c1(l, lid0, t48, (t50.as_ptr() as *const u8), 0u32, t52, 32u32, t54, t56, t58, t63, t64);
		}
	}
}

/// `ukl_reduce64`.
#[inline(never)]
pub(super) unsafe fn i7b7c85acc02c2f8d(l: &Launch, lid0: u32, x0: u32, x1: [uint32x4_t; 16], x2: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	let mut x3 = [Z; 8];
	let mut live = splat(u32::MAX);
	let mut res = [Z; 16];
	if ((x0) == (0u32)) {
		res = add64(x1, x2);
		return res;
	}
	x3 = lt64s(x1, x2);
	let t0: u64;
	if ((x0) == (1u32)) {
		let mut t1 = [Z; 16];
		let t2 = mvn_r(x3);
		{
			t1 = bsl_w(x3, x1, t1);
		}
		{
			t1 = bsl_w(t2, x2, t1);
		}
		let t3 = words16(t1);
		t0 = { let j = 0usize; ((t3[32 + j] as u64) << 32 | t3[j] as u64) };
	} else {
		let mut t4 = [Z; 16];
		let t5 = mvn_r(x3);
		{
			t4 = bsl_w(x3, x2, t4);
		}
		{
			t4 = bsl_w(t5, x1, t4);
		}
		let t6 = words16(t4);
		t0 = { let j = 0usize; ((t6[32 + j] as u64) << 32 | t6[j] as u64) };
	}
	res = splat64(t0);
	return res;
}

/// `layer_kills`.
#[inline(never)]
pub(super) unsafe fn i7c69af41fb5e0fff(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [[Z; 8]; 6];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = i3056c6ef8c8113d6(l, lid0, live, x0b, x0i, x1);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x3, t0);
	let t2 = and_r(live, t1);
	{
		let t3 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = bic_r(live, t2);
	}
	if any(&live) {
		let t4 = iota(x0i);
		let t5 = ix_on(live, t4);
		let t6 = ld_u64((x0b).wrapping_add((16u64) as usize) as *const u8, t5, 64);
		let t7 = i37fe9192d745a96a(l, lid0, live, t6);
		let t8 = ix_on(live, t4);
		let t9 = ld_u64((x0b).wrapping_add((8u64) as usize) as *const u8, t8, 64);
		let t10 = splat(5u32);
		let t11 = i4eb437be4f5090a7(l, lid0, live, t9, x3, t10);
		let t12: [uint32x4_t; 8] = lo(t11);
		x4 = add_r(t7, t12);
		let t13 = ix_on(live, t4);
		let t14 = ld_u64((x0b).wrapping_add((8u64) as usize) as *const u8, t13, 64);
		let t15 = splat(3u32);
		let t16 = i4eb437be4f5090a7(l, lid0, live, t14, x3, t15);
		x5 = lo(t16);
		x6 = x4;
		x7 = add_r(x4, x5);
		let mut t17 = live;
		loop {
			// Lanes part: each its own rounds.
			let t18 = clt_r(x6, x7);
			t17 = and_r(t17, t18);
			if !(any(&t17)) { break; }
			let t19 = add_r(x6, x7);
			x8 = core::array::from_fn(|r| vshlq_u32(t19[r], vdupq_n_s32(-1)));
			let t20 = ix_on(t17, t4);
			let t21 = ld_u64((x0b).wrapping_add((56u64) as usize) as *const u8, t20, 64);
			if06e3cdc13152cc3(l, lid0, t17, t21, 1u32);
			let t22 = ix_on(t17, t4);
			let t23 = ld_u64((x0b).wrapping_add((16u64) as usize) as *const u8, t22, 64);
			let t24 = splat(1u32);
			let t25 = i4eb437be4f5090a7(l, lid0, t17, t23, x8, t24);
			let t26: [uint32x4_t; 8] = lo(t25);
			let t27 = clt_r(t26, x2);
			let t28 = and_r(t17, t27);
			{
				let t29 = add_r(x8, t24);
				x6 = bsl_r(t28, t29, x6);
			}
			let t30 = bic_r(t17, t27);
			{
				x7 = bsl_r(t30, x8, x7);
			}
		}
		let t31 = add_r(x4, x5);
		let t32 = clt_r(x6, t31);
		let t33 = and_r(live, t32);
		let mut t34: [uint32x4_t; 8] = t32;
		if any(&t33) {
			let t35 = ix_on(t33, t4);
			let t36 = ld_u64((x0b).wrapping_add((16u64) as usize) as *const u8, t35, 64);
			let t37 = splat(1u32);
			let t38 = i4eb437be4f5090a7(l, lid0, t33, t36, x6, t37);
			let t39: [uint32x4_t; 8] = lo(t38);
			let t40 = ceq_r(t39, x2);
			t34 = bsl_r(t33, t40, t34);
		}
		res = bsl_r(live, t34, res);
		live = bic_r(live, live);
	}
	res
}

/// `atom_hash`.
#[inline(never)]
pub(super) unsafe fn i7cb00418a8788a6d(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [uint32x4_t; 16] {
	let mut x7: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6] = [[Z; 8]; 4];
	let [mut x1, mut x2] = [[Z; 16]; 2];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	x1 = splat64(2611923443488327891u64);
	let t0 = splat64(0u64);
	x2 = t0;
	let t1 = iota(x0i);
	let t2 = ix_on(live, t1);
	x3 = ld_u32((x0b).wrapping_add((8u64) as usize) as *const u8, t2, 56);
	let t3 = [Z; 8];
	x6 = t3;
	let mut t4 = live;
	loop {
		// Lanes part: each its own rounds.
		let t5 = i03e3f4a7294fd5e6(l, lid0, t4, x0b, x0i, &mut x3, &mut x4);
		x5 = t5;
		let t6 = cne_r(t5, t3);
		let t7 = splat(4294967295u32);
		let t8 = cne_r(x5, t7);
		let t9 = and_r(t6, t8);
		t4 = and_r(t4, t9);
		if !(any(&t4)) { break; }
		x7 = 0u32;
		let mut t10 = t4;
		loop {
			// Lanes part: each its own rounds.
			let t11 = splat(x7);
			let t12 = clt_r(t11, x5);
			t10 = and_r(t10, t12);
			if !(any(&t10)) { break; }
			let t13: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32((((8u32).wrapping_mul(x7)) & 31) as i32))));
			let t14 = splat(255u32);
			let t15 = and_r(t13, t14);
			let t16: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32)));
			let t17 = splat(8u32);
			let t18 = mul_r(t17, t16);
			let t19: [uint32x4_t; 8] = lo(t15);
			let t20: [uint32x4_t; 8] = lo(t18);
			let t21 = shlv64(cat_w(t19, [Z; 8]), t20);
			let t22 = orr_r(x2, t21);
			x2 = bsl_w(t10, t22, x2);
			let t23: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32)));
			let t24 = splat(7u32);
			let t25 = ceq_r(t23, t24);
			let t26 = and_r(t10, t25);
			{
				let t27 = ia858903c87028707(l, lid0, t26, x1, x2);
				x1 = bsl_w(t26, t27, x1);
				x2 = bsl_w(t26, t0, x2);
			}
			let t28 = and_r(t10, live);
			let t29 = x7;
			x7 = (x7).wrapping_add(1u32);
			let t30 = x6;
			x6 = sub_r(x6, t28);
		}
	}
	let t31: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32)));
	let t32 = cne_r(t31, t3);
	let t33 = and_r(live, t32);
	{
		let t34 = ia858903c87028707(l, lid0, t33, x1, x2);
		x1 = bsl_w(t33, t34, x1);
	}
	let t35 = cat_w(lo(x6), [Z; 8]);
	res = ia858903c87028707(l, lid0, live, x1, t35);
	return res;
}

/// `layer_get`.
#[inline(never)]
pub(super) unsafe fn i7d5081ff8117d543(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(56u64));
	let t1 = lda_u64(t0, live);
	if06e3cdc13152cc3(l, lid0, live, t1, 1u32);
	let t2 = lda_u64(x0, live);
	res = i4eb437be4f5090a7(l, lid0, live, t2, x1, x2);
	return res;
}

/// `rr_text`.
#[inline(never)]
pub(super) unsafe fn i7de19a53f870d677(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1: [uint32x4_t; 8]) -> [[u8; 24]; 32] {
	let mut x2_16: bool = false;
	let mut x2_17: u8 = 0;
	let mut x2_18: u16 = 0;
	let mut x2_20: u32 = 0;
	let [mut x2_8, mut x2_12] = [[Z; 8]; 2];
	let mut x2_0 = [Z; 16];
	let mut live = k;
	let mut res: [[u8; 24]; 32] = [[0u8; 24]; 32];
	if !any(&live) { return res; }
	x2_0 = splat64((((0usize as *const u8)) as usize as u64));
	let t0 = addrs_w(x2_0, live);
	let t1 = [Z; 8];
	x2_8 = t1;
	x2_12 = t1;
	x2_16 = false;
	x2_17 = 0u8;
	x2_18 = 0u16;
	x2_20 = 0u32;
	x2_0 = (*x0)[0];
	let t2 = addrs_w(x2_0, live);
	let t3 = (*x0)[1];
	x2_8 = ia4bc271e0c6c3979(l, lid0, live, t3, &mut (*((*x0)[4..].as_mut_ptr() as *mut [[uint32x4_t; 16]; 21])), x1);
	let t4 = (*x0)[1];
	x2_12 = if6b523615fde3407(l, lid0, live, t4, &mut (*((*x0)[4..].as_mut_ptr() as *mut [[uint32x4_t; 16]; 21])), x1);
	x2_16 = ((0i32) != 0);
	let mut t5 = [[0u8; 24]; 32];
	let t6 = words16(x2_0);
	let t7 = words8(x2_8);
	let t8 = words8(x2_12);
	for j in 0..32 { (t5[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned((((t6[32 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8)); (t5[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t7[j]); (t5[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t8[j]); (t5[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x2_16); (t5[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x2_17); (t5[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x2_18); (t5[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); }
	for j in 0..32 { { res[j] = (((t5.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `clif_f16_end_stated`.
#[inline(always)]
pub(super) unsafe fn i7e279af59b2055ab(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = ie7d4cedbfdaccd81(l, lid0, live, x0, x1, x2);
	let t1 = i9f2e45cf719ae955(l, lid0, live, x0, x1, x2);
	res = add_r(t0, t1);
	return res;
}

/// `consolidate_count_inner`.
#[inline(never)]
pub(super) unsafe fn i7e96e6b7903cecfe(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let [mut x11, mut x13, mut x21, mut x22, mut x16_24, mut x16_28, mut x16_32, mut x15_36] = [[Z; 8]; 8];
	let [mut x17, mut x16_0] = [[Z; 16]; 2];
	let mut live = splat(u32::MAX);
	let t0 = [Z; 8];
	x11 = t0;
	x12 = iee8b7f1c84c1c788(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = (arg1).wrapping_add((((((((x12).wrapping_mul(a0)) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg2 = (arg2).wrapping_add(((((((x12).wrapping_mul(a1)) as u64)) as u64 as usize as *const u8)) as usize);
	arg4 = (arg4).wrapping_add((((((((x12).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg5 = (arg5).wrapping_add((((((((x12).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	let t1 = splat(x8);
	x13 = sub_r(t1, x11);
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = and_r(live, t3);
		{
			let t5 = splat((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = bic_r(t4, t6);
			let mut t8: [uint32x4_t; 8] = t6;
			if any(&t7) {
				let t9 = i1cf5822ae9a62d6d(l, lid0, t7, arg5);
				let t10 = splat(if t9 { u32::MAX } else { 0 });
				t8 = bsl_r(t7, t10, t8);
			}
			let mut t11 = [Z; 8];
			let t12 = and_r(t4, t8);
			let t13 = bic_r(t4, t8);
			{
				let t14 = splat(1u32);
				t11 = bsl_r(t12, t14, t11);
			}
			{
				t11 = bsl_r(t13, t0, t11);
			}
			let t15 = bits(&t4);
			if t15 != 0 {
			    let j = 31 - t15.leading_zeros() as usize;
			    (arg8.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t11)[j]);
			}
		}
	}
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	x14 = (((arg8.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t16 = i6a028b45a56b99f1(l, lid0, splat(u32::MAX), arg0, arg1, arg2, ((1i32) != 0));
	let t17 = iota(0u32);
	x15_36 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36) as *const u8, t17, 40);
	let t18 = splat64(((arg0) as usize as u64));
	let t19 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t20 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t18, t19);
	let t21 = i07cae3d296f5f096(l, lid0, splat(u32::MAX), t20, x15_36);
	x16_0 = ld_u64((t21.as_ptr() as *const u8) as *const u8, t17, 64);
	let t22 = addrs_w(x16_0, splat(u32::MAX));
	x16_24 = ld_u32((t21.as_ptr() as *const u8).wrapping_add(24) as *const u8, t17, 64);
	x16_28 = ld_u32((t21.as_ptr() as *const u8).wrapping_add(28) as *const u8, t17, 64);
	x16_32 = ld_u32((t21.as_ptr() as *const u8).wrapping_add(32) as *const u8, t17, 64);
	let t23 = splat64(((arg0) as usize as u64));
	let t24 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t23, t24);
	let t25 = addrs_w(x17, splat(u32::MAX));
	x18 = 0u32;
	x19 = 0u32;
	x20 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x20) < (64u32))) { break; }
		let t26 = splat(64u32);
		let t27 = mul_r(x13, t26);
		let t28 = splat(x20);
		let t29 = add_r(t27, t28);
		let t30 = iota(x9);
		x21 = add_r(t29, t30);
		let t31 = clt_r(x21, x15_36);
		let t32 = iota(x9.wrapping_add(x20));
		let t33 = clt_r(t32, t26);
		let t34 = and_r(t33, t31);
		let mut t35 = [Z; 8];
		let t36 = mvn_r(t34);
		{
			let t37 = splat(4u32);
			let t38 = mul_r(t37, x21);
			let t39 = add_r(x16_24, t38);
			let t40: [uint32x4_t; 8] = lo(t39);
			let t41 = add64(x16_0, cat_w(t40, [Z; 8]));
			let t42 = lda_u32(t41, t34);
			t35 = bsl_r(t34, t42, t35);
		}
		{
			let t43 = splat(((0i32) as u32));
			t35 = bsl_r(t36, t43, t35);
		}
		x22 = t35;
		let t44 = splat(((0i32) as u32));
		let t45 = cne_r(x22, t44);
		let mut t46 = [Z; 8];
		let t47 = mvn_r(t45);
		{
			let t48 = splat(1u32);
			t46 = bsl_r(t45, t48, t46);
		}
		{
			t46 = bsl_r(t47, t0, t46);
		}
		let t49 = i7f7a5196cb109211(l, lid0, splat(u32::MAX), t46, x9, x10, arg8);
		x18 = (x18).wrapping_add(t49);
		let t50: [uint32x4_t; 8] = core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x22[r]), vreinterpretq_s32_u32(t44[r])));
		let mut t51 = [Z; 8];
		let t52 = mvn_r(t50);
		{
			let t53 = splat(1u32);
			t51 = bsl_r(t50, t53, t51);
		}
		{
			t51 = bsl_r(t52, t0, t51);
		}
		let t54 = i7f7a5196cb109211(l, lid0, splat(u32::MAX), t51, x9, x10, arg8);
		x19 = (x19).wrapping_add(t54);
		x20 = (x20).wrapping_add(x10);
	}
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t55 = iota(x9);
		let t56 = ceq_r(t55, t0);
		let t57 = and_r(live, t56);
		{
			let t58 = splat(4u32);
			let t59 = mul_r(t58, x13);
			let t60 = add_r(x16_28, t59);
			let t61: [uint32x4_t; 8] = lo(t60);
			let t62 = add64(x16_0, cat_w(t61, [Z; 8]));
			let t63 = splat(x18);
			sta_u32(t62, t57, t63);
			let t64 = mul_r(t58, x13);
			let t65 = add_r(x16_32, t64);
			let t66: [uint32x4_t; 8] = lo(t65);
			let t67 = add64(x16_0, cat_w(t66, [Z; 8]));
			let t68 = splat(x19);
			sta_u32(t67, t57, t68);
		}
	}
}

/// `sk_label_put`.
#[inline(never)]
pub(super) unsafe fn i7eaaba2fde60dbe7(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 16]) {
	let mut x3 = [Z; 8];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = eq64(x2, splat64(0u64));
	let t1 = and_r(t0, live);
	if any(&t1) {
		return;
	}
	i9483e46a87f9a6ed(l, lid0, live, x0);
	x3 = i968bbc1ecc30423a(l, lid0, live, x0, x1);
	let t2 = add64(x0, splat64(18768u64));
	let t3: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r]));
	let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r]));
	let t5 = cat_w(t3, t4);
	let t6 = add64(t2, t5);
	let t7 = add64(t6, splat64((0u64).wrapping_mul(8u64)));
	let t8 = lda_u64(t7, live);
	let t9 = eq64(t8, splat64(((-1i64) as u64)));
	let t10 = and_r(t9, live);
	if any(&t10) {
		let t11 = add64(x0, splat64(56u64));
		let t12 = lda_u64(t11, live);
		let t13 = t12;
		let t14 = add64(t12, splat64(1u64));
		sta_u64(t11, live, t14);
	}
	let t15 = add64(x0, splat64(18768u64));
	let t16: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r]));
	let t17: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r]));
	let t18 = cat_w(t16, t17);
	let t19 = add64(t15, t18);
	let t20 = add64(t19, splat64((0u64).wrapping_mul(8u64)));
	sta_u64(t20, live, x1);
	let t21 = add64(x0, splat64(18768u64));
	let t22: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r]));
	let t23: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r]));
	let t24 = cat_w(t22, t23);
	let t25 = add64(t21, t24);
	let t26 = add64(t25, splat64((1u64).wrapping_mul(8u64)));
	sta_u64(t26, live, x2);
	let t27 = add64(x0, splat64(64u64));
	let t28 = lda_u64(t27, live);
	let t29 = mul64(x2, x2);
	let t30 = add64(t28, t29);
	sta_u64(t27, live, t30);
}

/// `layer_get`.
#[inline(never)]
pub(super) unsafe fn i7ed4352c1c73a61b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64((x0b).wrapping_add((56u64) as usize) as *const u8, t1, 64);
	i6ec9e45baf2c6f17(l, lid0, live, t2, 1u32);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b as *const u8, t3, 64);
	res = i4eb437be4f5090a7(l, lid0, live, t4, x1, x2);
	return res;
}

/// `ukl_stc_window`.
#[inline(never)]
pub(super) unsafe fn i7ef8f07abe801c6f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], mut x2: [uint32x4_t; 16], x3: u32) {
	let mut x6: u64 = 0;
	let [mut x5, mut x7] = [[Z; 8]; 2];
	let mut x4 = [Z; 16];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = add64(x0, x1);
	let t1 = add64(x0, x1);
	let t2 = splat(7u32);
	let t3 = and_r(lo(t1), t2);
	let t4: [uint32x4_t; 8] = lo(t3);
	x4 = sub64(t0, cat_w(t4, [Z; 8]));
	let t5 = addrs_w(x4, live);
	let t6 = add64(x0, x1);
	let t7 = and_r(lo(t6), t2);
	let t8 = splat(8u32);
	x5 = mul_r(t7, t8);
	x6 = ia309bdc976f74080(l, lid0, live, x3);
	x2 = and_r(x2, splat64(x6));
	let t9 = ldj_u64(|j| (t5[j] as *const u8) as *const u8);
	let t10: [uint32x4_t; 8] = lo(x5);
	let t11 = shlv64(splat64(x6), t10);
	let t12 = mvn_r(t11);
	let t13 = and_r(t9, t12);
	let t14: [uint32x4_t; 8] = lo(x5);
	let t15 = shlv64(x2, t14);
	let t16 = orr_r(t13, t15);
	sta_u64(x4, live, t16);
	let t17 = [Z; 8];
	let t18 = cne_r(x5, t17);
	let t19 = splat(x3);
	let t20 = add_r(x5, t19);
	let t21 = splat(64u32);
	let t22 = cgt_r(t20, t21);
	let t23 = and_r(t18, t22);
	let t24 = and_r(live, t23);
	{
		x7 = sub_r(t21, x5);
		let t25 = add64(x4, splat64((1u64).wrapping_mul(8u64)));
		let t26: [usize; 32] = core::array::from_fn(|j| t5[j].wrapping_add(((1u64).wrapping_mul(8u64)) as u64 as usize));
		let t27 = ldj_u64(|j| (t26[j] as *const u8) as *const u8);
		let t28: [uint32x4_t; 8] = lo(x7);
		let t29 = shrv64(splat64(x6), t28);
		let t30 = mvn_r(t29);
		let t31 = and_r(t27, t30);
		let t32: [uint32x4_t; 8] = lo(x7);
		let t33 = shrv64(x2, t32);
		let t34 = orr_r(t31, t33);
		let t35 = add64(x4, splat64((1u64).wrapping_mul(8u64)));
		let t36: [usize; 32] = core::array::from_fn(|j| t5[j].wrapping_add(((1u64).wrapping_mul(8u64)) as u64 as usize));
		sta_u64(t35, t24, t34);
	}
}

/// `k0_walk`.
#[inline(never)]
pub(super) unsafe fn i7f23467379c44067(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8], x3: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x10 = [[0u8; 24]; 32];
	let mut x21 = [[0u8; 48]; 32];
	let mut x24 = [[0u8; 48]; 32];
	let mut x22: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x9, mut x11, mut x12, mut x13, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x23, mut x25] = [[Z; 8]; 15];
	let [mut x4, mut x8, mut x14] = [[Z; 16]; 3];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200)));
	let t2: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200)));
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = add64(splat64(((x0b) as usize as u64)), t3);
	x4 = cat_w(lo(t4), hi(t4));
	let t5 = addrs_w(x4, live);
	let t6 = i93348e91ec15e7a7(l, lid0, live, x4, x2);
	let t7 = splat(21u32);
	let t8 = cne_r(t6, t7);
	let t9 = and_r(live, t8);
	if any(&t9) {
		let mut t10 = t9;
		loop {
			(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t10, x2, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
			let t11 = splat(4u32);
			res = bsl_r(t10, t11, res);
			live = bic_r(live, t10);
			t10 = and_r(t10, live);
			if any(&t10) {
				let t12 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
				t10 = and_r(t10, t12);
			}
			if !(any(&t10)) { break; }
		}
	}
	if any(&live) {
		let t13 = splat(4294967295u32);
		x5 = t13;
		let t14 = [Z; 8];
		x6 = t14;
		x7 = i5475825ebef91c59(l, lid0, live, x4, x2);
		let mut t15 = live;
		loop {
			// Lanes part: each its own rounds.
			let t16 = cne_r(x7, t13);
			t15 = and_r(t15, t16);
			if !(any(&t15)) { break; }
			let t17 = if965f251d04f4e67(l, lid0, t15, x4, x7);
			let t18 = splat(26u32);
			let t19 = ceq_r(t17, t18);
			let t20 = and_r(t15, t19);
			{
				let t21 = ceq_r(x6, t14);
				let mut t22 = [Z; 8];
				let t23 = and_r(t20, t21);
				let t24 = bic_r(t20, t21);
				{
					t22 = bsl_r(t23, x7, t22);
				}
				{
					t22 = bsl_r(t24, x5, t22);
				}
				x5 = bsl_r(t20, t22, x5);
				let t25 = x6;
				x6 = sub_r(x6, t20);
			}
			let t26 = and_r(t15, live);
			x7 = i3d52022d1a64dcbf(l, lid0, t26, x4, x2, x7);
		}
		let t27 = splat(1u32);
		let t28 = cne_r(x6, t27);
		let t29 = and_r(live, t28);
		if any(&t29) {
			let mut t30 = t29;
			loop {
				(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t30, x2, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
				let t31 = splat(5u32);
				res = bsl_r(t30, t31, res);
				live = bic_r(live, t30);
				t30 = and_r(t30, live);
				if any(&t30) {
					let t32 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
					t30 = and_r(t30, t32);
				}
				if !(any(&t30)) { break; }
			}
		}
		if any(&live) {
			let t33 = i76c547392e2e63f0(l, lid0, live, x4, x5, 29u32);
			let t34 = cne_r(t33, t13);
			let t35 = and_r(live, t34);
			if any(&t35) {
				let mut t36 = t35;
				loop {
					(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t36, x5, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
					let t37 = splat(6u32);
					res = bsl_r(t36, t37, res);
					live = bic_r(live, t36);
					t36 = and_r(t36, live);
					if any(&t36) {
						let t38 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
						t36 = and_r(t36, t38);
					}
					if !(any(&t36)) { break; }
				}
			}
			if any(&live) {
				let t39 = i76c547392e2e63f0(l, lid0, live, x4, x2, 28u32);
				let t40 = cne_r(t39, t13);
				let t41 = and_r(live, t40);
				if any(&t41) {
					let mut t42 = t41;
					loop {
						(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t42, x2, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
						let t43 = splat(7u32);
						res = bsl_r(t42, t43, res);
						live = bic_r(live, t42);
						t42 = and_r(t42, live);
						if any(&t42) {
							let t44 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
							t42 = and_r(t42, t44);
						}
						if !(any(&t42)) { break; }
					}
				}
				if any(&live) {
					let mut t45 = live;
					loop {
						x9 = i5c84745ac56dd044(l, lid0, t45, x0b, x0i, x5, &mut x8, &mut (*x3));
						let t46 = cne_r(x9, t13);
						let t47 = and_r(t45, t46);
						{
							res = bsl_r(t47, x9, res);
							live = bic_r(live, t47);
						}
						t45 = and_r(t45, live);
						if any(&t45) {
							let t48 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
							t45 = and_r(t45, t48);
						}
						if !(any(&t45)) { break; }
					}
					if any(&live) {
						loop {
							let t49 = words8(live);
							for j in 0..32 { if t49[j] != 0 { core::ptr::write_bytes(((x10.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
							let t50 = ix_on(live, t0);
							let t51 = ld_u64((x0b).wrapping_add((168u64) as usize) as *const u8, t50, 200);
							let t52 = iota(0u32);
							let t53 = words8(t52);
							stj_u64(live, t51, |j| ((x10.as_mut_ptr() as *const u8) as *mut u8).add(t53[j] as usize * 24));
							let t54 = cat_w(lo(x2), [Z; 8]);
							let t55 = words8(t52);
							stj_u64(live, t54, |j| ((x10.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t55[j] as usize * 24));
							let t56 = words8(t52);
							stj_u64(live, x8, |j| ((x10.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t56[j] as usize * 24));
							let t57: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t52[r], vdupq_n_u32(24)));
							let t58: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t52[r], vdupq_n_u32(24)));
							let t59 = cat_w(lo(t57), lo(t58));
							let t60 = add64(splat64((((x10.as_mut_ptr() as *const u8)) as usize as u64)), t59);
							let t61 = cat_w(lo(t60), hi(t60));
							ib4accc27c4548351(l, lid0, live, x1b, x1i, 0u32, t61);
							if !(((0i32) != 0)) { break; }
						}
						x11 = i76c547392e2e63f0(l, lid0, live, x4, x5, 30u32);
						let t62 = cne_r(x11, t13);
						let t63 = and_r(live, t62);
						if any(&t63) {
							let mut t64 = t63;
							loop {
								let t65 = splat64(((((-1i32) as i64)) as u64));
								x12 = ia723c6160b82215d(l, lid0, t64, x0b, x0i, x1b, x1i, x2, t65, x11, &mut (*x3));
								let t66 = cne_r(x12, t13);
								let t67 = and_r(t64, t66);
								{
									res = bsl_r(t67, x12, res);
									live = bic_r(live, t67);
								}
								t64 = and_r(t64, live);
								if any(&t64) {
									let t68 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
									t64 = and_r(t64, t68);
								}
								if !(any(&t64)) { break; }
							}
						}
						if any(&live) {
							x13 = i76c547392e2e63f0(l, lid0, live, x4, x2, 27u32);
							let t69 = ceq_r(x13, t13);
							let t70 = and_r(live, t69);
							{
								res = bsl_r(t70, t13, res);
								live = bic_r(live, t70);
							}
							if any(&live) {
								let t71 = i93348e91ec15e7a7(l, lid0, live, x4, x13);
								let t72 = splat(23u32);
								let t73 = cne_r(t71, t72);
								let t74 = and_r(live, t73);
								if any(&t74) {
									let mut t75 = t74;
									loop {
										(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t75, x13, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
										let t76 = splat(8u32);
										res = bsl_r(t75, t76, res);
										live = bic_r(live, t75);
										t75 = and_r(t75, live);
										if any(&t75) {
											let t77 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
											t75 = and_r(t75, t77);
										}
										if !(any(&t75)) { break; }
									}
								}
								if any(&live) {
									x14 = splat64(((0i64) as u64));
									x15 = i5475825ebef91c59(l, lid0, live, x4, x13);
									let mut t78 = live;
									loop {
										// Lanes part: each its own rounds.
										let t79 = cne_r(x15, t13);
										t78 = and_r(t78, t79);
										if !(any(&t78)) { break; }
										let mut t80 = [Z; 8];
										let t81 = i49649507f09e4211(l, lid0, t78, x4, x15);
										let t82 = mvn_r(t81);
										let t83 = and_r(t78, t82);
										if any(&t83) {
											t80 = orr_r(t80, t83);
										}
										let t84: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t78[r], live[r]), t80[r]));
										if any(&t84) {
											x16 = i93348e91ec15e7a7(l, lid0, t84, x4, x15);
											let t85 = splat(25u32);
											let t86 = ceq_r(x16, t85);
											let t87 = and_r(t84, t86);
											if any(&t87) {
												let mut t88 = t87;
												loop {
													let t89 = ix_on(t88, t0);
													let t90 = ld_u64((x0b).wrapping_add((176u64) as usize) as *const u8, t89, 200);
													x17 = iea4f9ea94bcd560a(l, lid0, t88, x0b, x0i, x1b, x1i, x2, x14, t90, x15, &mut (*x3));
													let t91 = cne_r(x17, t13);
													let t92 = and_r(t88, t91);
													{
														res = bsl_r(t92, x17, res);
														live = bic_r(live, t92);
													}
													t88 = and_r(t88, live);
													if any(&t88) {
														let t93 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
														t88 = and_r(t88, t93);
													}
													if !(any(&t88)) { break; }
												}
											}
											let t94 = bic_r(t84, t86);
											if any(&t94) {
												let t95 = splat(26u32);
												let t96 = ceq_r(x16, t95);
												let t97 = and_r(t94, t96);
												if any(&t97) {
													x18 = i76c547392e2e63f0(l, lid0, t97, x4, x15, 33u32);
													let t98 = ceq_r(x18, t13);
													let t99 = and_r(t97, t98);
													if any(&t99) {
														let mut t100 = t99;
														loop {
															(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t100, x15, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
															let t101 = splat(9u32);
															res = bsl_r(t100, t101, res);
															live = bic_r(live, t100);
															t100 = and_r(t100, live);
															if any(&t100) {
																let t102 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
																t100 = and_r(t100, t102);
															}
															if !(any(&t100)) { break; }
														}
													}
													let t103: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t97[r], live[r]), t80[r]));
													if any(&t103) {
														let t104 = i93348e91ec15e7a7(l, lid0, t103, x4, x18);
														let t105 = cne_r(t104, t85);
														let t106 = and_r(t103, t105);
														if any(&t106) {
															let mut t107 = t106;
															loop {
																(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t107, x18, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
																let t108 = splat(10u32);
																res = bsl_r(t107, t108, res);
																live = bic_r(live, t107);
																t107 = and_r(t107, live);
																if any(&t107) {
																	let t109 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
																	t107 = and_r(t107, t109);
																}
																if !(any(&t107)) { break; }
															}
														}
														let t110: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t103[r], live[r]), t80[r]));
														if any(&t110) {
															let mut t111 = t110;
															loop {
																let t112 = ix_on(t111, t0);
																let t113 = ld_u64((x0b).wrapping_add((184u64) as usize) as *const u8, t112, 200);
																x19 = iea4f9ea94bcd560a(l, lid0, t111, x0b, x0i, x1b, x1i, x2, x14, t113, x18, &mut (*x3));
																let t114 = cne_r(x19, t13);
																let t115 = and_r(t111, t114);
																{
																	res = bsl_r(t115, x19, res);
																	live = bic_r(live, t115);
																}
																t111 = and_r(t111, live);
																if any(&t111) {
																	let t116 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
																	t111 = and_r(t111, t116);
																}
																if !(any(&t111)) { break; }
															}
														}
													}
												}
												let t117 = bic_r(t94, t96);
												if any(&t117) {
													let t118 = splat(27u32);
													let t119 = ceq_r(x16, t118);
													let t120 = and_r(t117, t119);
													if any(&t120) {
														x20 = i76c547392e2e63f0(l, lid0, t120, x4, x15, 35u32);
														let t121 = ceq_r(x20, t13);
														let t122 = and_r(t120, t121);
														if any(&t122) {
															let mut t123 = t122;
															loop {
																(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t123, x15, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
																let t124 = splat(11u32);
																res = bsl_r(t123, t124, res);
																live = bic_r(live, t123);
																t123 = and_r(t123, live);
																if any(&t123) {
																	let t125 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
																	t123 = and_r(t123, t125);
																}
																if !(any(&t123)) { break; }
															}
														}
														let t126: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t120[r], live[r]), t80[r]));
														if any(&t126) {
															loop {
																let t127 = words8(t126);
																for j in 0..32 { if t127[j] != 0 { core::ptr::write_bytes(((x21.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(48)) as *mut u8, 0, 48); } }
																let t128 = ix_on(t126, t0);
																let t129 = ld_u64((x0b).wrapping_add((168u64) as usize) as *const u8, t128, 200);
																let t130 = iota(0u32);
																let t131 = words8(t130);
																stj_u64(t126, t129, |j| ((x21.as_mut_ptr() as *const u8) as *mut u8).add(t131[j] as usize * 48));
																let t132 = cat_w(lo(x2), [Z; 8]);
																let t133 = words8(t130);
																stj_u64(t126, t132, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t133[j] as usize * 48));
																let t134 = words8(t130);
																stj_u64(t126, x14, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t134[j] as usize * 48));
																let t135 = splat64(((((-1i32) as i64)) as u64));
																let t136 = words8(t130);
																stj_u64(t126, t135, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t136[j] as usize * 48));
																let t137 = ix_on(t126, t0);
																let t138 = ld_u64((x0b).wrapping_add((192u64) as usize) as *const u8, t137, 200);
																let t139 = words8(t130);
																stj_u64(t126, t138, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t139[j] as usize * 48));
																let t140 = i039c6aea1a4f3fb1(l, lid0, t126, x0b, x0i, x20);
																let t141 = words8(t130);
																stj_u64(t126, t140, |j| ((x21.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t141[j] as usize * 48));
																let t142: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t130[r], vdupq_n_u32(48)));
																let t143: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t130[r], vdupq_n_u32(48)));
																let t144 = cat_w(lo(t142), lo(t143));
																let t145 = add64(splat64((((x21.as_mut_ptr() as *const u8)) as usize as u64)), t144);
																let t146 = cat_w(lo(t145), hi(t145));
																ib4accc27c4548351(l, lid0, t126, x1b, x1i, 1u32, t146);
																if !(((0i32) != 0)) { break; }
															}
															x22 = 0u32;
															let mut t147 = t126;
															loop {
																// Lanes part: each its own rounds.
																let t148 = splat(if ((x22) < (2u32)) { u32::MAX } else { 0 });
																t147 = and_r(t147, t148);
																if !(any(&t147)) { break; }
																let t149: u32;
																if ((x22) == (0u32)) {
																	t149 = 34u32;
																} else {
																	t149 = 36u32;
																}
																x23 = i76c547392e2e63f0(l, lid0, t147, x4, x15, t149);
																let t150 = ceq_r(x23, t13);
																let t151 = and_r(t147, t150);
																if any(&t151) {
																	let mut t152 = t151;
																	loop {
																		(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t152, x15, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
																		let t153 = splat(12u32);
																		res = bsl_r(t152, t153, res);
																		live = bic_r(live, t152);
																		t152 = and_r(t152, live);
																		if any(&t152) {
																			let t154 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
																			t152 = and_r(t152, t154);
																		}
																		if !(any(&t152)) { break; }
																	}
																}
																let t155 = and_r(t147, live);
																if any(&t155) {
																	loop {
																		let t156 = words8(t155);
																		for j in 0..32 { if t156[j] != 0 { core::ptr::write_bytes(((x24.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(48)) as *mut u8, 0, 48); } }
																		let t157 = ix_on(t155, t0);
																		let t158 = ld_u64((x0b).wrapping_add((168u64) as usize) as *const u8, t157, 200);
																		let t159 = iota(0u32);
																		let t160 = words8(t159);
																		stj_u64(t155, t158, |j| ((x24.as_mut_ptr() as *const u8) as *mut u8).add(t160[j] as usize * 48));
																		let t161 = cat_w(lo(x2), [Z; 8]);
																		let t162 = words8(t159);
																		stj_u64(t155, t161, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t162[j] as usize * 48));
																		let t163 = words8(t159);
																		stj_u64(t155, x14, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t163[j] as usize * 48));
																		let t164 = splat64(((((-1i32) as i64)) as u64));
																		let t165 = words8(t159);
																		stj_u64(t155, t164, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t165[j] as usize * 48));
																		let t166 = splat64(((((x22) as i64)) as u64));
																		let t167 = words8(t159);
																		stj_u64(t155, t166, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t167[j] as usize * 48));
																		let t168 = cat_w(lo(x23), [Z; 8]);
																		let t169 = words8(t159);
																		stj_u64(t155, t168, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t169[j] as usize * 48));
																		let t170: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t159[r], vdupq_n_u32(48)));
																		let t171: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t159[r], vdupq_n_u32(48)));
																		let t172 = cat_w(lo(t170), lo(t171));
																		let t173 = add64(splat64((((x24.as_mut_ptr() as *const u8)) as usize as u64)), t172);
																		let t174 = cat_w(lo(t173), hi(t173));
																		ib4accc27c4548351(l, lid0, t155, x1b, x1i, 2u32, t174);
																		if !(((0i32) != 0)) { break; }
																	}
																	let mut t175 = t155;
																	loop {
																		x25 = i447ca9777f6865c8(l, lid0, t175, x0b, x0i, x1b, x1i, x23, &mut (*x3));
																		let t176 = cne_r(x25, t13);
																		let t177 = and_r(t175, t176);
																		{
																			res = bsl_r(t177, x25, res);
																			live = bic_r(live, t177);
																		}
																		t175 = and_r(t175, live);
																		if any(&t175) {
																			let t178 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
																			t175 = and_r(t175, t178);
																		}
																		if !(any(&t175)) { break; }
																	}
																}
																let t179 = and_r(t147, live);
																let t180 = x22;
																x22 = (x22).wrapping_add(1u32);
																t147 = and_r(t147, live);
															}
														}
													}
													let t181 = bic_r(t117, t119);
													if any(&t181) {
														let mut t182 = t181;
														loop {
															(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t182, x15, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
															let t183 = splat(13u32);
															res = bsl_r(t182, t183, res);
															live = bic_r(live, t182);
															t182 = and_r(t182, live);
															if any(&t182) {
																let t184 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
																t182 = and_r(t182, t184);
															}
															if !(any(&t182)) { break; }
														}
													}
												}
											}
											let t185: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t84[r], live[r]), t80[r]));
											if any(&t185) {
												let t186 = add64(x14, splat64(((1i64) as u64)));
												let t187 = x14;
												x14 = bsl_w(t185, t186, x14);
											}
										}
										let t188 = and_r(t78, live);
										let t189 = i3d52022d1a64dcbf(l, lid0, t188, x4, x13, x15);
										x15 = bsl_r(t188, t189, x15);
										t78 = and_r(t78, live);
									}
									if any(&live) {
										res = bsl_r(live, t13, res);
										live = bic_r(live, live);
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

/// `cache_commit_commit_inner`.
#[inline(never)]
pub(super) unsafe fn i7f385954dd710aa8(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let [mut x7, mut x9] = [[Z; 8]; 2];
	let mut x10 = [Z; 16];
	let mut live = splat(u32::MAX);
	x7 = [Z; 8];
	let t0 = (gid0 >> 5);
	x8 = iee8b7f1c84c1c788(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = (arg1).wrapping_add((((((((x8).wrapping_mul(a0)) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg2 = (arg2).wrapping_add(((((((x8).wrapping_mul(a1)) as u64)) as u64 as usize as *const u8)) as usize);
	arg4 = (arg4).wrapping_add((((((((x8).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg5 = (arg5).wrapping_add((((((((x8).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	let t1 = splat(32u32);
	let t2 = mul_r(x7, t1);
	let t3 = iota(gid0);
	x9 = sub_r(t3, t2);
	let t4 = splat((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = mvn_r(t5);
	let mut t7: [uint32x4_t; 8] = t5;
	if any(&t6) {
		let t8 = i1cf5822ae9a62d6d(l, lid0, t6, arg5);
		let t9 = splat(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = bic_r(live, t7);
	}
	if any(&live) {
		let t10 = splat64(((arg0) as usize as u64));
		let t11 = splat((arg1.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x10 = if7427150a26a82ee(l, lid0, live, t10, t11);
		let t12 = addrs_w(x10, live);
		let t13 = add64(x10, splat64(328u64));
		let t14: [usize; 32] = core::array::from_fn(|j| t12[j].wrapping_add((328u64) as u64 as usize));
		let t15 = splat64((arg2 as *const u64).read_unaligned());
		sta_u64(t13, live, t15);
		let t16 = add64(x10, splat64(336u64));
		let t17: [usize; 32] = core::array::from_fn(|j| t12[j].wrapping_add((336u64) as u64 as usize));
		let t18 = splat64(0u64);
		sta_u64(t16, live, t18);
	}
}

/// `ukl_sg_sum`.
#[inline(always)]
pub(super) unsafe fn i7f3e4ad474d4cc81(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8]) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = ifc735fa258c087d0(l, lid0, live, x0);
	return res;
}

/// `sk_labelled`.
#[inline(always)]
pub(super) unsafe fn i7f54ce1435ba8d27(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = ge64s(x0, splat64(((0i64) as u64)));
	let t1 = lt64(x0, splat64(4294967296u64));
	res = and_r(t0, t1);
	return res;
}

/// `ukl_tg_sum`.
#[inline(never)]
pub(super) unsafe fn i7f7a5196cb109211(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: u32, x2: u32, arg8: *const u8) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x8 = [Z; 8];
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = (x1 & 31u32);
	x5 = (x1 >> 5);
	x6 = (x2).checked_div(32u32).unwrap_or(0);
	if ((x6) <= (1u32)) {
		res = i7f3e4ad474d4cc81(l, lid0, live, x0);
		return res;
	}
	x7 = i7f3e4ad474d4cc81(l, lid0, live, x0);
	let t0 = iota(x4);
	let t1 = [Z; 8];
	let t2 = ceq_r(t0, t1);
	let t3 = and_r(live, t2);
	{
		if any(&t3) { (arg8.wrapping_add((((x5) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x7); }
	}
	i5fd0095a33e0e8fd(l, lid0, live);
	x8 = t1;
	x9 = x4;
	let mut t4 = live;
	loop {
		let t5 = bits(&t4);
		if t5.count_ones() <= 2 {
			let mut t6 = t5;
			while t6 != 0 {
				let j = t6.trailing_zeros() as usize;
				t6 &= t6 - 1;
				let t7 = words8(x8);
				let mut x8_j: u32 = t7[j];
				let mut x9_j: u32 = (x9).wrapping_add(j as u32);
				loop {
					if !(((x9_j) < (x6))) { break; }
					x8_j = (x8_j).wrapping_add((arg8.wrapping_add((((x9_j) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					x9_j = (x9_j).wrapping_add(32u32);
				}
				let mut t8 = words8(x8);
				t8[j] = x8_j as u32;
				x8 = regs8(t8);
			}
			break;
		}
		// Lanes part: each its own rounds.
		let t9 = iota(x9);
		let t10 = splat(x6);
		let t11 = clt_r(t9, t10);
		t4 = and_r(t4, t11);
		if !(any(&t4)) { break; }
		let mut t12: [uint32x4_t; 8];
		if all(&t4) {
			let t13 = (arg8 as *const u32).add((x9) as usize);
			t12 = [vld1q_u32(t13.add(0)), vld1q_u32(t13.add(4)), vld1q_u32(t13.add(8)), vld1q_u32(t13.add(12)), vld1q_u32(t13.add(16)), vld1q_u32(t13.add(20)), vld1q_u32(t13.add(24)), vld1q_u32(t13.add(28))];
		} else {
			let t14 = ix_on(t4, t9);
			let t15 = arg8 as *const u32;
			let mut t16 = [Z; 8];
			let t17 = words8(t14);
			t16 = ldj_u32(|j| t15.add(t17[j] as usize) as *const u8);
			t12 = t16;
		}
		let t18 = add_r(x8, t12);
		x8 = bsl_r(t4, t18, x8);
		let t19 = and_r(t4, live);
		x9 = x9.wrapping_add(32u32);
	}
	x10 = i7f3e4ad474d4cc81(l, lid0, live, x8);
	i5fd0095a33e0e8fd(l, lid0, live);
	res = x10;
	return res;
}

/// `semi_flipped`.
#[inline(never)]
pub(super) unsafe fn i7fe4cd0987836a52(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: u32, x3: bool, x4: [uint32x4_t; 8], x5: &mut [uint32x4_t; 16]) -> [uint32x4_t; 8] {
    let a0: u32 = (x1.wrapping_add(4u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x1 as *const u32).read_unaligned();
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0: u32;
	if x3 {
		t0 = a0;
	} else {
		t0 = a1;
	}
	x6 = t0;
	let t1: u32;
	if x3 {
		t1 = a1;
	} else {
		t1 = a0;
	}
	x7 = t1;
	let t2 = splat64(((arg0) as usize as u64));
	let t3 = splat(x6);
	let t4 = i22c230e4ab4b950c(l, lid0, live, t2, t3, x4);
	let t5 = mvn_r(t4);
	let t6 = bic_r(live, t5);
	let mut t7: [uint32x4_t; 8] = t5;
	if any(&t6) {
		let t8 = splat64(((arg0) as usize as u64));
		let t9 = splat(x7);
		let t10 = i22c230e4ab4b950c(l, lid0, t6, t8, t9, x4);
		t7 = bsl_r(t6, t10, t7);
	}
	let t11 = and_r(live, t7);
	{
		let t12 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(t11, t12, res);
		live = bic_r(live, t11);
	}
	if any(&live) {
		let t13 = splat64(((arg0) as usize as u64));
		let t14 = splat(x6);
		let t15 = splat(x2);
		let t16 = i4ac94ae4f513be3b(l, lid0, live, t13, t14, x4, t15);
		(*(core::ptr::addr_of_mut!((*x5)) as *mut [[uint32x4_t; 16]; 1]))[0] = bsl_w(live, t16, (*(core::ptr::addr_of_mut!((*x5)) as *mut [[uint32x4_t; 16]; 1]))[0]);
		let t17 = ic23667914f2358ea(l, lid0, live, arg0, x7, x2, (*(core::ptr::addr_of_mut!((*x5)) as *mut [[uint32x4_t; 16]; 1]))[0]);
		let t18 = mvn_r(t17);
		let t19 = and_r(live, t18);
		let mut t20: [uint32x4_t; 8] = t18;
		if any(&t19) {
			let t21 = i1057f3ce328b63a2(l, lid0, t19, arg0, x6, x2, (*(core::ptr::addr_of_mut!((*x5)) as *mut [[uint32x4_t; 16]; 1]))[0]);
			let t22 = ceq_r(t21, x4);
			t20 = bsl_r(t19, t22, t20);
		}
		res = bsl_r(live, t20, res);
		live = bic_r(live, live);
	}
	res
}

/// `ukl_atomic_add`.
#[inline(never)]
pub(super) unsafe fn i80271ceade114d9a(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = words16(x0);
	let t1 = words8(x1);
	let mut t2 = [0u32; 32];
	let t3 = words8(live);
	for j in 0..32 { if t3[j] != 0 { t2[j] = AtomicU32::from_ptr(((((t0[32 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32)).fetch_add((t1[j] as u32), Relaxed) as u32; } }
	res = [vld1q_u32(t2.as_ptr().add(0)), vld1q_u32(t2.as_ptr().add(4)), vld1q_u32(t2.as_ptr().add(8)), vld1q_u32(t2.as_ptr().add(12)), vld1q_u32(t2.as_ptr().add(16)), vld1q_u32(t2.as_ptr().add(20)), vld1q_u32(t2.as_ptr().add(24)), vld1q_u32(t2.as_ptr().add(28))];
	return res;
}

/// `k0_pass_count_items_n`.
#[inline(never)]
pub(super) unsafe fn i80a7bdeb733dc4c2(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x9 = [Z; 8];
	let [mut x6, mut x7, mut x8] = [[Z; 16]; 3];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat64(((arg0) as usize as u64));
	let t1 = splat((x1.wrapping_add((2u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x6 = i335cdf2d5e145d93(l, lid0, live, t0, t1);
	let t2 = addrs_w(x6, live);
	x7 = i260a9cb7e7e91b08(l, lid0, live, arg0, x2);
	let t3 = addrs_w(x7, live);
	let t4 = splat64(((arg0) as usize as u64));
	let t5 = splat((x1.wrapping_add((13u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i335cdf2d5e145d93(l, lid0, live, t4, t5);
	let t6 = addrs_w(x8, live);
	x9 = ifa3c062e7d5a68c9(l, lid0, live, x7);
	res = i394eac75ede6698c(l, lid0, live, x6, x9);
	return res;
}

/// `cache_col`.
#[inline(never)]
pub(super) unsafe fn i8150f7a37d234bd7(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0: [uint32x4_t; 8] = lo(x1);
	let t1 = add64(x0, cat_w(t0, [Z; 8]));
	let t2 = add64(t1, splat64(8u64));
	let t3 = add64(t2, splat64((((2u32).wrapping_mul(x2)) as u64)));
	res = lda_u16(t3, live);
	return res;
}

/// `sk_hash`.
#[inline(always)]
pub(super) unsafe fn i819cc91ca6ba0719(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	res = i49512e7e16c42d4f(l, lid0, live, ((0u64) as u64 as usize as *const u8), 0u64, x0);
	return res;
}

/// `rel_own`.
#[inline(always)]
pub(super) unsafe fn i81ed1dea64fea392(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = splat(40u32);
	let t1 = add_r(x1, t0);
	let t2 = cat_w(lo(t1), [Z; 8]);
	res = i6b7d9c15158b90d2(l, lid0, live, x0, t2, x2, x3);
	return res;
}

/// `consolidate_count_items_n`.
#[inline(never)]
pub(super) unsafe fn i81ed83396efefcce(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let [mut x7_12, mut x6_36] = [[Z; 8]; 2];
	let mut x8 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i6a028b45a56b99f1(l, lid0, live, arg0, x1, x2, ((1i32) != 0));
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x6_36 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36) as *const u8, t2, 40);
	let t3 = splat64(((arg0) as usize as u64));
	let t4 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = i335cdf2d5e145d93(l, lid0, live, t3, t4);
	let t6 = i07cae3d296f5f096(l, lid0, live, t5, x6_36);
	let t7 = ix_on(live, t1);
	x7_12 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(12) as *const u8, t7, 64);
	let t8 = splat64(((arg0) as usize as u64));
	let t9 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i335cdf2d5e145d93(l, lid0, live, t8, t9);
	let t10 = addrs_w(x8, live);
	res = x7_12;
	return res;
}

/// `order_seal_items_inner`.
#[inline(never)]
pub(super) unsafe fn i826c6f081d56f4da(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t0 = iota(gid0);
		let t1 = [Z; 8];
		let t2 = cne_r(t0, t1);
		let t3 = and_r(live, t2);
		{
			live = bic_r(live, t3);
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t4: bool = (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
				if t4 {
					let t5 = i1cf5822ae9a62d6d(l, lid0, live, x9);
					t4 = !(t5);
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t11 = i8e1f7210ca49ef43(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			ia8785de5dfb9ce94(l, lid0, live, arg5, x3);
		}
	}
}

/// `one_chunk`.
#[inline(never)]
pub(super) unsafe fn i826d5347f511e7c5(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8]) -> u32 {
	let mut x1: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x1 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		let t0 = splat(1u32);
		let t1 = cgt_r(x0, t0);
		let mut t2 = [Z; 8];
		let t3 = and_r(live, t1);
		let t4 = bic_r(live, t1);
		{
			t2 = bsl_r(t3, x0, t2);
		}
		{
			t2 = bsl_r(t4, t0, t2);
		}
		let t5 = splat((1u32).wrapping_shl((x1) as u32));
		let t6 = clt_r(t5, t2);
		let t7 = and_r(t6, live);
		if !(any(&t7)) { break; }
		let t8 = x1;
		x1 = (x1).wrapping_add(1u32);
	}
	let t9: u32;
	if (((x1).wrapping_add(2u32)) > (4u32)) {
		t9 = (x1).wrapping_add(2u32);
	} else {
		t9 = 4u32;
	}
	res = t9;
	return res;
}

/// `state_get`.
#[inline(always)]
pub(super) unsafe fn i82e3a1265395c029(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = i2f10dfb0c9cfc788(l, lid0, live, x0, x1, x2);
	let t1 = if8422deec4cd9356(l, lid0, live, x0, t0);
	res = i66aee9adaf94770b(l, lid0, live, (t1.as_ptr() as *const u8), 0u32, x2, x3);
	return res;
}

/// `runs_diff`.
#[inline(never)]
pub(super) unsafe fn i8354c0011105e940(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = add64(x0, splat64(600u64));
	let t1 = lda_u64(t0, live);
	let t2 = splat(4u32);
	let t3 = mul_r(t2, x1);
	let t4: [uint32x4_t; 8] = lo(t3);
	let t5 = add64(t1, cat_w(t4, [Z; 8]));
	let t6 = add64(x0, t5);
	sta_u32(t6, live, x2);
}

/// `ukl_popcount64`.
#[inline(always)]
pub(super) unsafe fn i83e4c1146d101f9d(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	res = core::array::from_fn(|r| vaddq_u32(vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(x0[r])))), vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(x0[(r + 8)]))))));
	return res;
}

/// `drop_parts_drop_items_n`.
#[inline(always)]
pub(super) unsafe fn i83f6766475c279f2(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `text_unicode`.
#[inline(never)]
pub(super) unsafe fn i8496cafe75f9d9c3(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [[Z; 8]; 7];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x2 = (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0];
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t1, 32);
	let t3 = clt_r(x2, t2);
	let t4 = ix_on(live, t0);
	let t5 = ld_u64(x0b as *const u8, t4, 32);
	let t6: [uint32x4_t; 8] = lo(x2);
	let t7 = add64(t5, cat_w(t6, [Z; 8]));
	let t8 = lda_u8(t7, live);
	let t9 = splat(((123i32) as u32));
	let t10 = ceq_r(t8, t9);
	let t11 = and_r(t3, t10);
	let t12 = and_r(live, t11);
	if any(&t12) {
		let t13 = splat(1u32);
		let t14 = add_r(x2, t13);
		x3 = bsl_r(t12, t14, x3);
		x4 = bsl_r(t12, x3, x4);
		let mut t15 = t12;
		loop {
			let t16 = bits(&t15);
			if t16.count_ones() <= 2 {
				let mut t17 = t16;
				while t17 != 0 {
					let j = t17.trailing_zeros() as usize;
					t17 &= t17 - 1;
					let t18 = words8(x4);
					let mut x4_j: u32 = t18[j];
					loop {
						let mut t19: bool = ((x4_j) < ((((((((x0b as *const u8).wrapping_add((((x0i).wrapping_add(j as u32)) as usize).wrapping_mul(32))) as usize as u64)) as u64)).wrapping_add(12u64) as *const u32).read_unaligned()));
						if t19 {
							t19 = (((((((((x0b as *const u8).wrapping_add((((x0i).wrapping_add(j as u32)) as usize).wrapping_mul(32))) as usize as u64) as *const *const u8).read_unaligned().wrapping_add(((x4_j) as u64) as usize) as *const u8).read_unaligned()) as i32)) != (125i32));
						}
						if !(t19) { break; }
						let t20 = x4_j;
						x4_j = (x4_j).wrapping_add(1u32);
					}
					let mut t21 = words8(x4);
					t21[j] = x4_j as u32;
					x4 = regs8(t21);
				}
				break;
			}
			// Lanes part: each its own rounds.
			let t22 = ix_on(t15, t0);
			let t23 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t22, 32);
			let t24 = clt_r(x4, t23);
			let t25 = ix_on(t15, t0);
			let t26 = ld_u64(x0b as *const u8, t25, 32);
			let t27: [uint32x4_t; 8] = lo(x4);
			let t28 = add64(t26, cat_w(t27, [Z; 8]));
			let t29 = lda_u8(t28, t15);
			let t30 = splat(((125i32) as u32));
			let t31 = cne_r(t29, t30);
			let t32 = and_r(t24, t31);
			t15 = and_r(t15, t32);
			if !(any(&t15)) { break; }
			let t33 = and_r(t15, live);
			let t34 = x4;
			x4 = sub_r(x4, t33);
		}
		let t35 = ix_on(t12, t0);
		let t36 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t35, 32);
		let t37 = clt_r(x4, t36);
		let mut t38 = [Z; 8];
		let t39 = and_r(t12, t37);
		let t40 = bic_r(t12, t37);
		{
			let t41 = add_r(x4, t13);
			t38 = bsl_r(t39, t41, t38);
		}
		{
			t38 = bsl_r(t40, x4, t38);
		}
		x5 = bsl_r(t12, t38, x5);
	}
	let t42 = bic_r(live, t11);
	if any(&t42) {
		x3 = bsl_r(t42, x2, x3);
		let t43 = ix_on(t42, t0);
		let t44 = ld_u64(x0b as *const u8, t43, 32);
		let t45 = ix_on(t42, t0);
		let t46 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t45, 32);
		let t47 = i41956e23d237f1ef(l, lid0, t42, t44, x2, t46, 4u32);
		x5 = bsl_r(t42, t47, x5);
		x4 = bsl_r(t42, t47, x4);
		let t48 = splat(4294967295u32);
		let t49 = ceq_r(x4, t48);
		let t50 = and_r(t42, t49);
		{
			res = bsl_r(t50, t48, res);
			live = bic_r(live, t50);
		}
	}
	if any(&live) {
		let t51 = ix_on(live, t0);
		let t52 = ld_u64(x0b as *const u8, t51, 32);
		x6 = i1f7d6104ba746771(l, lid0, live, t52, x3, x4);
		(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, x5, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
		let t53 = splat(4294967295u32);
		let t54 = ceq_r(x6, t53);
		let t55 = and_r(live, t54);
		{
			res = bsl_r(t55, t53, res);
			live = bic_r(live, t55);
		}
		if any(&live) {
			let t56 = splat(55296u32);
			let t57 = cge_r(x6, t56);
			let t58 = splat(56320u32);
			let t59 = clt_r(x6, t58);
			let t60 = and_r(t57, t59);
			let t61 = splat(1u32);
			let t62 = add_r(x5, t61);
			let t63 = ix_on(live, t0);
			let t64 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t63, 32);
			let t65 = clt_r(t62, t64);
			let t66 = and_r(t60, t65);
			let t67 = ix_on(live, t0);
			let t68 = ld_u64(x0b as *const u8, t67, 32);
			let t69: [uint32x4_t; 8] = lo(x5);
			let t70 = add64(t68, cat_w(t69, [Z; 8]));
			let t71 = lda_u8(t70, live);
			let t72 = splat(((92i32) as u32));
			let t73 = ceq_r(t71, t72);
			let t74 = and_r(t66, t73);
			let t75 = ix_on(live, t0);
			let t76 = ld_u64(x0b as *const u8, t75, 32);
			let t77 = add_r(x5, t61);
			let t78: [uint32x4_t; 8] = lo(t77);
			let t79 = add64(t76, cat_w(t78, [Z; 8]));
			let t80 = lda_u8(t79, live);
			let t81 = splat(((117i32) as u32));
			let t82 = ceq_r(t80, t81);
			let t83 = and_r(t74, t82);
			let t84 = and_r(live, t83);
			if any(&t84) {
				let t85 = ix_on(t84, t0);
				let t86 = ld_u64(x0b as *const u8, t85, 32);
				let t87 = splat(2u32);
				let t88 = add_r(x5, t87);
				let t89 = ix_on(t84, t0);
				let t90 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t89, 32);
				x7 = i41956e23d237f1ef(l, lid0, t84, t86, t88, t90, 4u32);
				let t91 = ceq_r(x7, t53);
				let mut t92 = [Z; 8];
				let t93 = and_r(t84, t91);
				let t94 = bic_r(t84, t91);
				{
					t92 = bsl_r(t93, t53, t92);
				}
				if any(&t94) {
					let t95 = ix_on(t94, t0);
					let t96 = ld_u64(x0b as *const u8, t95, 32);
					let t97 = add_r(x5, t87);
					let t98: [uint32x4_t; 8];
					let t99 = bits(&t94);
					if t99.count_ones() <= 2 {
						let t100 = words16(t96);
						let t101 = words8(t97);
						let t102 = words8(x7);
						let mut t103 = [0u32; 32];
						let mut t104 = t99;
						while t104 != 0 {
							let j = t104.trailing_zeros() as usize;
							t104 &= t104 - 1;
							let t105 = splat64((((((t100[32 + j] as u64) << 32 | t100[j] as u64) as usize as *const u8)) as usize as u64));
							let t106 = splat(t101[j]);
							let t107 = splat(t102[j]);
							let t108 = i1f7d6104ba746771(l, lid0, splat(u32::MAX), t105, t106, t107);
							t103[j] = vgetq_lane_u32::<0>(t108[0]);
						}
						t98 = regs8(t103);
					} else {
						t98 = i1f7d6104ba746771(l, lid0, t94, t96, t97, x7);
					}
					t92 = bsl_r(t94, t98, t92);
				}
				x8 = t92;
				let t109 = cge_r(x8, t58);
				let t110 = splat(57344u32);
				let t111 = clt_r(x8, t110);
				let t112 = and_r(t109, t111);
				let t113 = and_r(t84, t112);
				if any(&t113) {
					(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t113, x7, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
					let t114 = sub_r(x6, t56);
					let t115: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t114[r], vdupq_n_s32(((10u32) & 31) as i32)));
					let t116 = splat(65536u32);
					let t117 = add_r(t116, t115);
					let t118 = sub_r(x8, t58);
					let t119 = add_r(t117, t118);
					res = bsl_r(t113, t119, res);
					live = bic_r(live, t113);
				}
			}
			if any(&live) {
				let t120 = i9bf4c3f9b1f97555(l, lid0, live, x6);
				let mut t121 = [Z; 8];
				let t122 = and_r(live, t120);
				let t123 = bic_r(live, t120);
				{
					t121 = bsl_r(t122, x6, t121);
				}
				{
					t121 = bsl_r(t123, t53, t121);
				}
				res = bsl_r(live, t121, res);
				live = bic_r(live, live);
			}
		}
	}
	res
}

/// `own_hash`.
#[inline(never)]
pub(super) unsafe fn i84de99b18c6f6850(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 16], x4: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x6: u32 = 0;
	let mut x5 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	x5 = splat64(2611923443488327891u64);
	x6 = 0u32;
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = splat(x6);
		let t2 = clt_r(t1, x4);
		t0 = and_r(t0, t2);
		if !(any(&t0)) { break; }
		let t3 = add64(x3, splat64((((x6) as u64)).wrapping_mul(4u64)));
		let t4 = lda_u32(t3, t0);
		let t5 = id7e0665712525224(l, lid0, t0, x0, x1, x2, t4);
		let t6 = i3a185f5d84a3618b(l, lid0, t0, x0, 0u64, x5, t5);
		x5 = bsl_w(t0, t6, x5);
		let t7 = and_r(t0, live);
		let t8 = x6;
		x6 = (x6).wrapping_add(1u32);
	}
	res = x5;
	return res;
}

/// `k0_pass_keep_inner`.
#[inline(never)]
pub(super) unsafe fn i855a94f3e3711f44(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x13: u32 = 0;
	let mut x15: u32 = 0;
	let mut x20: u32 = 0;
	let mut x23: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let [mut x7, mut x9, mut x14, mut x17, mut x18, mut x19, mut x21, mut x22, mut x24, mut x25, mut x26, mut x27, mut x28, mut x29] = [[Z; 8]; 14];
	let [mut x10, mut x11, mut x12, mut x16] = [[Z; 16]; 4];
	let mut live = splat(u32::MAX);
	let t0 = [Z; 8];
	x7 = t0;
	let t1 = (gid0 >> 5);
	x8 = iee8b7f1c84c1c788(l, lid0, arg5, x3, t1, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = (arg1).wrapping_add((((((((x8).wrapping_mul(a0)) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg2 = (arg2).wrapping_add(((((((x8).wrapping_mul(a1)) as u64)) as u64 as usize as *const u8)) as usize);
	arg4 = (arg4).wrapping_add((((((((x8).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg5 = (arg5).wrapping_add((((((((x8).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	let t2 = splat(32u32);
	let t3 = mul_r(x7, t2);
	let t4 = iota(gid0);
	x9 = sub_r(t4, t3);
	let t5 = splat((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t6 = cge_r(x9, t5);
	let t7 = mvn_r(t6);
	let mut t8: [uint32x4_t; 8] = t6;
	if any(&t7) {
		let t9 = i1cf5822ae9a62d6d(l, lid0, t7, arg5);
		let t10 = splat(if t9 { u32::MAX } else { 0 });
		t8 = bsl_r(t7, t10, t8);
	}
	{
		live = bic_r(live, t8);
	}
	if any(&live) {
		let t11 = splat64(((arg0) as usize as u64));
		let t12 = splat((arg1.wrapping_add((2u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x10 = if7427150a26a82ee(l, lid0, live, t11, t12);
		let t13 = addrs_w(x10, live);
		let t14 = add64(x10, splat64(320u64));
		let t15: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add((320u64) as u64 as usize));
		let t16 = ldj_u64(|j| (t15[j] as *const u8) as *const u8);
		let t17 = ne64(t16, splat64(18446744073709551615u64));
		let t18 = and_r(live, t17);
		{
			live = bic_r(live, t18);
		}
		if any(&live) {
			let t19 = splat64(((arg0) as usize as u64));
			let t20 = splat((arg1.wrapping_add((12u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x11 = if7427150a26a82ee(l, lid0, live, t19, t20);
			let t21 = addrs_w(x11, live);
			let t22 = splat64(((arg0) as usize as u64));
			let t23 = splat((arg1.wrapping_add((3u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x12 = if7427150a26a82ee(l, lid0, live, t22, t23);
			let t24 = addrs_w(x12, live);
			x13 = 0u32;
			let mut t25 = live;
			loop {
				// Lanes part: each its own rounds.
				let t26 = i3c6dc8bcdedbe1e6(l, lid0, t25, x12);
				let t27 = splat(x13);
				let t28 = clt_r(t27, t26);
				t25 = and_r(t25, t28);
				if !(any(&t25)) { break; }
				let mut t29 = [Z; 8];
				let t30 = splat(x13);
				let t31 = if618bfd2adfeebd2(l, lid0, t25, x12, t30);
				let t32: [uint32x4_t; 8] = lo(t31);
				x14 = i2ea74c3d9427f759(l, lid0, t25, x11, t32);
				let t33 = splat(4294967295u32);
				let t34 = ceq_r(x14, t33);
				let t35 = and_r(t25, t34);
				if any(&t35) {
					t29 = orr_r(t29, t35);
				}
				let t36: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t25[r], live[r]), t29[r]));
				if any(&t36) {
					let t37: [uint32x4_t; 8] = lo(x14);
					let t38 = add64(x11, cat_w(t37, [Z; 8]));
					sta_u32(t38, t36, t33);
					let t39 = add64(x11, splat64(376u64));
					let t40: [usize; 32] = core::array::from_fn(|j| t21[j].wrapping_add((376u64) as u64 as usize));
					let t41 = ldj_u64(|j| (t40[j] as *const u8) as *const u8);
					let t42: [uint32x4_t; 8] = lo(t41);
					let t43 = splat(8u32);
					let t44 = add_r(x14, t43);
					let t45: [uint32x4_t; 8] = lo(t44);
					let t46 = add64(x11, cat_w(t45, [Z; 8]));
					sta_u32(t46, t36, t42);
					let t47 = add64(x11, splat64(376u64));
					let t48: [usize; 32] = core::array::from_fn(|j| t21[j].wrapping_add((376u64) as u64 as usize));
					let t49 = cat_w(lo(x14), [Z; 8]);
					sta_u64(t47, t36, t49);
				}
				let t50 = and_r(t25, live);
				let t51 = x13;
				x13 = (x13).wrapping_add(1u32);
			}
			x15 = 0u32;
			let mut t52 = live;
			loop {
				// Lanes part: each its own rounds.
				let t53 = splat(if ((x15) < (8u32)) { u32::MAX } else { 0 });
				t52 = and_r(t52, t53);
				if !(any(&t52)) { break; }
				let t54 = add64(x10, splat64((((352u32).wrapping_add((4u32).wrapping_mul(x15))) as u64)));
				let t55: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add(((((352u32).wrapping_add((4u32).wrapping_mul(x15))) as u64)) as u64 as usize));
				let t56 = ldj_u32(|j| (t55[j] as *const u8) as *const u8);
				let t57 = splat(4294967295u32);
				let t58 = ceq_r(t56, t57);
				let t59 = and_r(t52, t58);
				{
					live = bic_r(live, t59);
				}
				let t60 = and_r(t52, live);
				let t61 = x15;
				x15 = (x15).wrapping_add(1u32);
				t52 = and_r(t52, live);
			}
			if any(&live) {
				x16 = i8e0ded937e120bda(l, lid0, live, arg0, arg2);
				let t62 = addrs_w(x16, live);
				x17 = ifa3c062e7d5a68c9(l, lid0, live, x16);
				x18 = i394eac75ede6698c(l, lid0, live, x10, x17);
				x19 = t0;
				x20 = 0u32;
				let mut t63 = live;
				loop {
					// Lanes part: each its own rounds.
					let t64 = splat(x20);
					let t65 = clt_r(t64, x17);
					t63 = and_r(t63, t65);
					if !(any(&t63)) { break; }
					let t66 = add64(x10, splat64((((400u32).wrapping_add((4u32).wrapping_mul(x20))) as u64)));
					let t67: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add(((((400u32).wrapping_add((4u32).wrapping_mul(x20))) as u64)) as u64 as usize));
					x21 = ldj_u32(|j| (t67[j] as *const u8) as *const u8);
					let t68 = splat(x20);
					let t69 = ie796b11575408d11(l, lid0, t63, x16, t68);
					x22 = lo(t69);
					x23 = 64u32;
					x24 = i2ea74c3d9427f759(l, lid0, t63, x11, x22);
					let t70 = add64(x11, splat64(376u64));
					let t71: [usize; 32] = core::array::from_fn(|j| t21[j].wrapping_add((376u64) as u64 as usize));
					let t72 = ldj_u64(|j| (t71[j] as *const u8) as *const u8);
					x25 = lo(t72);
					let t73 = splat(4294967295u32);
					let t74 = cne_r(x24, t73);
					let t75 = splat(24u32);
					let t76 = add_r(x24, t75);
					let t77: [uint32x4_t; 8] = lo(t76);
					let t78 = add64(x11, cat_w(t77, [Z; 8]));
					let t79 = lda_u32(t78, t63);
					let t80 = splat(8u32);
					let t81 = cne_r(t79, t80);
					let t82 = and_r(t74, t81);
					let t83 = and_r(t63, t82);
					{
						x24 = bsl_r(t83, t73, x24);
					}
					let t84 = ceq_r(x24, t73);
					let t85 = cne_r(x25, t0);
					let t86 = and_r(t84, t85);
					let t87 = add_r(x25, t75);
					let t88: [uint32x4_t; 8] = lo(t87);
					let t89 = add64(x11, cat_w(t88, [Z; 8]));
					let t90 = lda_u32(t89, t63);
					let t91 = ceq_r(t90, t80);
					let t92 = and_r(t86, t91);
					let mut t93 = [Z; 8];
					let t94 = and_r(t63, t92);
					let t95 = bic_r(t63, t92);
					{
						t93 = bsl_r(t94, x25, t93);
					}
					{
						t93 = bsl_r(t95, t73, t93);
					}
					x26 = t93;
					let t96 = cne_r(x24, t73);
					let mut t97 = [Z; 8];
					let t98 = and_r(t63, t96);
					let t99 = bic_r(t63, t96);
					{
						t97 = bsl_r(t98, t0, t97);
					}
					if any(&t99) {
						let t100 = i161a2983fb23b35a(l, lid0, t99, x11);
						let t101 = cne_r(x26, t73);
						let mut t102 = [Z; 8];
						let t103 = and_r(t99, t101);
						let t104 = bic_r(t99, t101);
						{
							t102 = bsl_r(t103, t0, t102);
						}
						{
							let t105 = splat(x23);
							t102 = bsl_r(t104, t105, t102);
						}
						let t106 = add_r(t100, t102);
						t97 = bsl_r(t99, t106, t97);
					}
					x27 = t97;
					let t107 = cgt_r(x27, t0);
					let t108 = and_r(t63, t107);
					let mut t109: [uint32x4_t; 8] = t107;
					if any(&t108) {
						let t110 = add64(x11, splat64(352u64));
						let t111: [usize; 32] = core::array::from_fn(|j| t21[j].wrapping_add((352u64) as u64 as usize));
						let t112 = ldj_u64(|j| (t111[j] as *const u8) as *const u8);
						let t113: [uint32x4_t; 8] = lo(t112);
						let t114 = splat(384u32);
						let t115 = add_r(t114, t113);
						let t116 = add_r(t115, x27);
						let t117 = cat_w(lo(t116), [Z; 8]);
						let t118 = i877373b799177294(l, lid0, t108, arg5, 12u32, t117);
						let t119 = mvn_r(t118);
						t109 = bsl_r(t108, t119, t109);
					}
					let t120 = and_r(t63, t109);
					{
						live = bic_r(live, t120);
					}
					let t121 = and_r(t63, live);
					if any(&t121) {
						let t122 = ceq_r(x24, t73);
						let t123 = and_r(t121, t122);
						{
							i67b4a3493b17f59b(l, lid0, t123, x11);
						}
						let t124 = cne_r(x26, t73);
						let t125 = and_r(t121, t124);
						{
							let t126 = add_r(x26, t80);
							let t127: [uint32x4_t; 8] = lo(t126);
							let t128 = add64(x11, cat_w(t127, [Z; 8]));
							let t129 = lda_u32(t128, t125);
							let t130 = add64(x11, splat64(376u64));
							let t131: [usize; 32] = core::array::from_fn(|j| t21[j].wrapping_add((376u64) as u64 as usize));
							let t132 = cat_w(lo(t129), [Z; 8]);
							sta_u64(t130, t125, t132);
						}
						let t133 = ceq_r(x24, t73);
						let t134 = ceq_r(x26, t73);
						x28 = and_r(t133, t134);
						let t135 = cne_r(x24, t73);
						let mut t136 = [Z; 8];
						let t137 = and_r(t121, t135);
						let t138 = bic_r(t121, t135);
						{
							t136 = bsl_r(t137, x24, t136);
						}
						{
							let t139 = cne_r(x26, t73);
							let mut t140 = [Z; 8];
							let t141 = and_r(t138, t139);
							let t142 = bic_r(t138, t139);
							{
								t140 = bsl_r(t141, x26, t140);
							}
							{
								let t143 = add64(x11, splat64(352u64));
								let t144: [usize; 32] = core::array::from_fn(|j| t21[j].wrapping_add((352u64) as u64 as usize));
								let t145 = ldj_u64(|j| (t144[j] as *const u8) as *const u8);
								let t146: [uint32x4_t; 8] = lo(t145);
								let t147 = splat(384u32);
								let t148 = add_r(t147, t146);
								t140 = bsl_r(t142, t148, t140);
							}
							t136 = bsl_r(t138, t140, t136);
						}
						x29 = t136;
						let t149 = splat(4u32);
						let t150 = add_r(x29, t149);
						let t151: [uint32x4_t; 8] = lo(t150);
						let t152 = add64(x11, cat_w(t151, [Z; 8]));
						sta_u32(t152, t121, t0);
						x30 = 0u32;
						loop {
							// Rounds of one condition: every lane goes on.
							if !(((x30) < (4u32))) { break; }
							let t153: [uint32x4_t; 8] = lo(x29);
							let t154 = add64(x11, cat_w(t153, [Z; 8]));
							let t155 = add64(t154, splat64(8u64));
							let t156 = add64(t155, splat64((((2u32).wrapping_mul(x30)) as u64)));
							let t157 = splat(((0u16) as u32));
							sta_u16(t156, t121, t157);
							let t158 = x30;
							x30 = (x30).wrapping_add(1u32);
						}
						let t159 = add_r(x29, t75);
						let t160: [uint32x4_t; 8] = lo(t159);
						let t161 = add64(x11, cat_w(t160, [Z; 8]));
						sta_u32(t161, t121, t80);
						let t162 = splat(28u32);
						let t163 = add_r(x29, t162);
						let t164: [uint32x4_t; 8] = lo(t163);
						let t165 = add64(x11, cat_w(t164, [Z; 8]));
						sta_u32(t165, t121, t0);
						x31 = 0u32;
						loop {
							// Rounds of one condition: every lane goes on.
							if !(((x31) < (8u32))) { break; }
							let t166 = add_r(x19, x21);
							let t167 = i06a91349470a5fc5(l, lid0, t121, x10, x17, x18, t166, x31);
							let t168 = i06a91349470a5fc5(l, lid0, t121, x10, x17, x18, x19, x31);
							let t169 = sub_r(t167, t168);
							let t170 = add_r(x29, t2);
							let t171 = splat((4u32).wrapping_mul(x31));
							let t172 = add_r(t170, t171);
							let t173: [uint32x4_t; 8] = lo(t172);
							let t174 = add64(x11, cat_w(t173, [Z; 8]));
							sta_u32(t174, t121, t169);
							let t175 = x31;
							x31 = (x31).wrapping_add(1u32);
						}
						let t176: [uint32x4_t; 8] = lo(x29);
						let t177 = add64(x11, cat_w(t176, [Z; 8]));
						sta_u32(t177, t121, x22);
						let t178 = and_r(t121, x28);
						{
							let t179 = splat(x23);
							let t180 = add_r(x29, t179);
							let t181 = splat(384u32);
							let t182 = sub_r(t180, t181);
							let t183 = add64(x11, splat64(352u64));
							let t184: [usize; 32] = core::array::from_fn(|j| t21[j].wrapping_add((352u64) as u64 as usize));
							let t185 = cat_w(lo(t182), [Z; 8]);
							sta_u64(t183, t178, t185);
						}
						let t186 = ceq_r(x24, t73);
						let t187 = and_r(t121, t186);
						{
							i3cdb25f3f3ce213e(l, lid0, t187, x11, x29);
						}
						x19 = add_r(x19, x21);
					}
					let t188 = and_r(t63, live);
					let t189 = x20;
					x20 = (x20).wrapping_add(1u32);
					t63 = and_r(t63, live);
				}
			}
		}
	}
}

/// `consolidate_count_items_inner`.
#[inline(never)]
pub(super) unsafe fn i856c810a48593a5e(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t0 = iota(gid0);
		let t1 = [Z; 8];
		let t2 = cne_r(t0, t1);
		let t3 = and_r(live, t2);
		{
			live = bic_r(live, t3);
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t4: bool = (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
				if t4 {
					let t5 = i1cf5822ae9a62d6d(l, lid0, live, x9);
					t4 = !(t5);
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t11 = i81ed83396efefcce(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			ia8785de5dfb9ce94(l, lid0, live, arg5, x3);
		}
	}
}

