//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `po_price`.
pub(super) unsafe fn id58017d769fa4788(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<4>) -> [[u8; 48]; 8] {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x4 = [[0u8; 48]; 8];
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x14, mut x15, mut x16, mut x18, mut x21, mut x22] = [Z2; 14];
	let [mut x13, mut x17, mut x19, mut x20, mut x23, mut x24] = [Z4; 6];
	let mut live = k;
	let mut res: [[u8; 48]; 8] = [[0u8; 48]; 8];
	if !any(&live) { return res; }
	let t0 = splat64(0u64);
	let t1 = iota(0u32);
	let t2 = words2(t1);
	stj_u64(live, t0, |j| ((x4.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 48));
	let t3 = words2(t1);
	stj_u64(live, t0, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t3[j] as usize * 48));
	let t4 = words2(t1);
	stj_u64(live, t0, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t4[j] as usize * 48));
	let t5 = words2(t1);
	stj_u64(live, t0, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t5[j] as usize * 48));
	let t6 = words2(t1);
	stj_u64(live, t0, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t6[j] as usize * 48));
	let t7 = Z2;
	let t8 = words2(t1);
	stj_u32(live, t7, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t8[j] as usize * 48));
	let t9 = words2(t1);
	stj_u32(live, t7, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *mut u8).add(t9[j] as usize * 48));
	x5 = i030bcf89adf327f3(l, lid0, live, x0, x1b, x1i, x2);
	x8 = ib66e0cd0570c2c7e(l, lid0, live, x0, x1b, x1i, x2, x3, &mut x6);
	let t10 = splat(4294967295u32);
	x9 = t10;
	x10 = idc8b21adb39fe020(l, lid0, live, x0, x1b, x1i, x2, x3, &mut x9);
	let t11 = iota(x1i);
	let t12 = ix_on(live, t11);
	let t13 = ld_u64(x1b.wrapping_add(16u64 as usize) as *const u8, t12, 128);
	let t14 = ix_on(live, t11);
	let t15 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t14, 128);
	let t16 = splat(1448u32);
	let t17 = t15 + t16;
	let t18 = splat(4u32);
	let t19 = t18 * x2;
	let t20 = t17 + t19;
	let t21: R<2> = lo(t20);
	let t22 = t13 + cat_w(t21, Z2);
	let t23 = lda_u32(t22, live);
	x11 = ceq_r(t23, x8);
	let t24 = ix_on(live, t11);
	let t25 = ld_u64(x1b.wrapping_add(16u64 as usize) as *const u8, t24, 128);
	let t26 = ix_on(live, t11);
	let t27 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t26, 128);
	let t28 = t27 + t16;
	let t29 = t18 * x2;
	let t30 = t28 + t29;
	let t31: R<2> = lo(t30);
	let t32 = t25 + cat_w(t31, Z2);
	let t33 = lda_u32(t32, live);
	let t34 = cne_r(x10, t10);
	let mut t35 = Z2;
	let t36 = live & t34;
	let t37 = live & !t34;
	{
		let t38 = splat(2147483648u32);
		t35 = bsl_r(t36, t38, t35);
	}
	{
		t35 = bsl_r(t37, t7, t35);
	}
	let t39 = x8 | t35;
	x12 = ceq_r(t33, t39);
	let t40 = ix_on(live, t11);
	let t41 = ld_u64(x1b.wrapping_add(16u64 as usize) as *const u8, t40, 128);
	let t42 = ix_on(live, t11);
	let t43 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t42, 128);
	let t44 = splat(936u32);
	let t45 = t43 + t44;
	let t46 = splat(8u32);
	let t47 = t46 * x2;
	let t48 = t45 + t47;
	let t49: R<2> = lo(t48);
	let t50 = t41 + cat_w(t49, Z2);
	x13 = lda_u64(t50, live);
	let t51 = i60f1dc78cb417d69(l, lid0, live, x0, x1b, x1i, x2);
	let t52 = !t51;
	let t53 = live & t52;
	let mut t54: R<2> = t52;
	if any(&t53) {
		let t55 = ix_on(t53, t11);
		let t56 = ld_u64(x1b as *const u8, t55, 128);
		let t57 = id6083e0096e6dcb3(l, lid0, t53, x0, x1b, x1i, x2);
		let t58: R<2>;
		let t59 = bits(&t53);
		if t59.count_ones() <= 2 {
			let t60 = words4(t56);
			let t61 = words4(t57);
			let mut t62 = [0u32; 8];
			let mut t63 = t59;
			while t63 != 0 {
				let j = t63.trailing_zeros() as usize;
				t63 &= t63 - 1;
				let t64 = icbed154f2bface7a(l, lid0, splat(u32::MAX), ((t60[8 + j] as u64) << 32 | t60[j] as u64) as usize as *const u8, ((t61[8 + j] as u64) << 32 | t61[j] as u64) as i64);
				t62[j] = if t64 { u32::MAX } else { 0 };
			}
			t58 = regs2(t62);
		} else {
			t58 = i8b09ae887d7f6382(l, lid0, t53, t56, t57);
		}
		t54 = bsl_r(t53, t58, t54);
	}
	let t65 = live & t54;
	if any(&t65) {
		let t66 = splat(1u32);
		let t67 = words2(t1);
		stj_u32(t65, t66, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *mut u8).add(t67[j] as usize * 48));
		let mut t68 = Z4;
		let t69 = t65 & x11;
		let t70 = t65 & !x11;
		{
			let t71 = lt64(x13, splat64(65536u64));
			let mut t72 = Z4;
			let t73 = t69 & t71;
			let t74 = t69 & !t71;
			{
				t72 = bsl_w(t73, x13, t72);
			}
			{
				let t75 = splat64(65536u64);
				t72 = bsl_w(t74, t75, t72);
			}
			t68 = bsl_w(t69, t72, t68);
		}
		{
			let t76 = splat64(65536u64);
			t68 = bsl_w(t70, t76, t68);
		}
		let t77 = words2(t1);
		stj_u64(t65, t68, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t77[j] as usize * 48));
		let mut t78 = Z2;
		let t79 = t65 & x11;
		let t80 = t65 & !x11;
		{
			let t81 = splat(7u32);
			t78 = bsl_r(t79, t81, t78);
		}
		{
			let t82 = splat(5u32);
			t78 = bsl_r(t80, t82, t78);
		}
		let t83 = splat(128u32);
		let t84 = t78 | t83;
		let t85 = words2(t1);
		stj_u32(t65, t84, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t85[j] as usize * 48));
		let t86 = ix_on(t65, t1);
		let t87 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t86, 48);
		let t88 = words2(t1);
		stj_u64(t65, t87, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t88[j] as usize * 48));
		let t89 = words2(t65);
		for j in 0..8 { if t89[j] != 0 { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *const [u8; 48]).read_unaligned(); } }
		live = live & !t65;
	}
	if any(&live) {
		let t90 = i832feab2d6c503fc(l, lid0, live, x0, x1b, x1i, x2, &mut x14, &mut x15);
		let t91 = ceq_r(t90, t10);
		let t92 = live & t91;
		let mut t93: R<2> = t91;
		if any(&t92) {
			let t94 = ix_on(t92, t11);
			let t95 = ld_u64(x1b as *const u8, t94, 128);
			let t96 = i085a087569082b9a(l, lid0, t92, x0, x1b, x1i, x2);
			let t97 = i030bcf89adf327f3(l, lid0, t92, x0, x1b, x1i, x2);
			let t98: R<2>;
			let t99 = bits(&t92);
			if t99.count_ones() <= 2 {
				let t100 = words4(t95);
				let t101 = words4(t96);
				let t102 = words2(t97);
				let mut t103 = [0u32; 8];
				let mut t104 = t99;
				while t104 != 0 {
					let j = t104.trailing_zeros() as usize;
					t104 &= t104 - 1;
					let t105 = i0eb8d705886288cd(l, lid0, splat(u32::MAX), ((t100[8 + j] as u64) << 32 | t100[j] as u64) as usize as *const u8, ((t101[8 + j] as u64) << 32 | t101[j] as u64) as i64, t102[j]);
					t103[j] = t105;
				}
				t98 = regs2(t103);
			} else {
				t98 = iec951196566f6949(l, lid0, t92, t95, t96, t97);
			}
			let t106 = cne_r(t98, t10);
			t93 = bsl_r(t92, t106, t93);
		}
		let t107 = live & t93;
		{
			let t108 = words2(t107);
			for j in 0..8 { if t108[j] != 0 { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *const [u8; 48]).read_unaligned(); } }
			live = live & !t107;
		}
		if any(&live) {
			let t109 = cne_r(x15, t10);
			let mut t110 = Z2;
			let t111 = live & t109;
			let t112 = live & !t109;
			{
				t110 = bsl_r(t111, x15, t110);
			}
			{
				t110 = bsl_r(t112, x14, t110);
			}
			x16 = t110;
			x17 = ic6fe18415dee801c(l, lid0, live, x5, x8, &mut x7);
			let t113 = splat(1u32);
			let t114 = words2(t1);
			stj_u32(live, t113, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *mut u8).add(t114[j] as usize * 48));
			let t115: R<4>;
			let t116 = bits(&live);
			if t116.count_ones() <= 2 {
				let t117 = words2(x16);
				let mut t118 = [0u32; 16];
				let mut t119 = t116;
				while t119 != 0 {
					let j = t119.trailing_zeros() as usize;
					t119 &= t119 - 1;
					let t120 = id2b0f0572c80bbc6(l, lid0, splat(u32::MAX), a0, t117[j], 0u64, 0u32);
					t118[j] = vgetq_lane_u32::<0>(t120[0]);
					t118[8 + j] = vgetq_lane_u32::<0>(t120[2]);
				}
				t115 = regs4(t118);
			} else {
				t115 = i977548d325894b7d(l, lid0, live, a0, x16, t0, t7);
			}
			let t121 = words2(t1);
			stj_u64(live, t115, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t121[j] as usize * 48));
			let t122 = cne_r(x10, t10);
			let mut t123 = Z4;
			let t124 = live & t122;
			let t125 = live & !t122;
			if any(&t124) {
				let t126 = t18 * x7;
				let t127: R<2> = lo(x9);
				let t128: R<2> = lo(t126);
				let t129 = shlv64(cat_w(t127, Z2), t128);
				let t130 = x17 | t129;
				let t131 = x7 + t113;
				let t132: R<4>;
				let t133 = bits(&t124);
				if t133.count_ones() <= 2 {
					let t134 = words2(x16);
					let t135 = words4(t130);
					let t136 = words2(t131);
					let mut t137 = [0u32; 16];
					let mut t138 = t133;
					while t138 != 0 {
						let j = t138.trailing_zeros() as usize;
						t138 &= t138 - 1;
						let t139: *const u8 = ((x4.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48));
						let t140 = ic77589f597a598e5(l, lid0, a0, t134[j], (t135[8 + j] as u64) << 32 | t135[j] as u64, t136[j], t139);
						t137[j] = vgetq_lane_u32::<0>(t140[0]);
						t137[8 + j] = vgetq_lane_u32::<0>(t140[2]);
					}
					t132 = regs4(t137);
				} else {
					t132 = if00dbc03412af296(l, lid0, t124, a0, x16, t130, t131, (x4.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize), 0u32);
				}
				t123 = bsl_w(t124, t132, t123);
			}
			if any(&t125) {
				let t141: R<4>;
				let t142 = bits(&t125);
				if t142.count_ones() <= 2 {
					let t143 = words2(x16);
					let t144 = words4(x17);
					let t145 = words2(x7);
					let mut t146 = [0u32; 16];
					let mut t147 = t142;
					while t147 != 0 {
						let j = t147.trailing_zeros() as usize;
						t147 &= t147 - 1;
						let t148: *const u8 = ((x4.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48));
						let t149 = ic77589f597a598e5(l, lid0, a0, t143[j], (t144[8 + j] as u64) << 32 | t144[j] as u64, t145[j], t148);
						t146[j] = vgetq_lane_u32::<0>(t149[0]);
						t146[8 + j] = vgetq_lane_u32::<0>(t149[2]);
					}
					t141 = regs4(t146);
				} else {
					t141 = if00dbc03412af296(l, lid0, t125, a0, x16, x17, x7, (x4.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize), 0u32);
				}
				t123 = bsl_w(t125, t141, t123);
			}
			let t150 = words2(t1);
			stj_u64(live, t123, |j| ((x4.as_mut_ptr() as *const u8) as *mut u8).add(t150[j] as usize * 48));
			let t151 = i60f1dc78cb417d69(l, lid0, live, x0, x1b, x1i, x2);
			let t152 = !t151;
			let t153 = live & t152;
			if any(&t153) {
				let t154 = splat64(65536u64);
				let t155 = words2(t1);
				stj_u64(t153, t154, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t155[j] as usize * 48));
				let t156 = splat(5u32);
				let t157 = words2(t1);
				stj_u32(t153, t156, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t157[j] as usize * 48));
				let t158 = t153 & x11;
				{
					let t159 = lt64(x13, splat64(65536u64));
					let mut t160 = Z4;
					let t161 = t158 & t159;
					let t162 = t158 & !t159;
					{
						t160 = bsl_w(t161, x13, t160);
					}
					{
						t160 = bsl_w(t162, t154, t160);
					}
					let t163 = words2(t1);
					stj_u64(t158, t160, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t163[j] as usize * 48));
					let t164 = splat(7u32);
					let t165 = words2(t1);
					stj_u32(t158, t164, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t165[j] as usize * 48));
				}
				let t166 = ix_on(t153, t1);
				let t167 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t166, 48);
				let t168 = splat(128u32);
				let t169 = t167 | t168;
				let t170 = words2(t1);
				stj_u32(t153, t169, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t170[j] as usize * 48));
				let t171 = ix_on(t153, t1);
				let t172 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t171, 48);
				let t173 = words2(t1);
				stj_u64(t153, t172, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t173[j] as usize * 48));
				let t174 = words2(t153);
				for j in 0..8 { if t174[j] != 0 { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *const [u8; 48]).read_unaligned(); } }
				live = live & !t153;
			}
			if any(&live) {
				let t175 = ix_on(live, t1);
				let t176 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t175, 48);
				x19 = i661b5e2072c32f68(l, lid0, live, x0, x1b, x1i, x2, x16, x8, t176, &mut x18);
				let mut t177 = Z4;
				let t178 = live & x12;
				let t179 = live & !x12;
				{
					t177 = bsl_w(t178, x13, t177);
				}
				{
					t177 = bsl_w(t179, x19, t177);
				}
				let t180 = words2(t1);
				stj_u64(live, t177, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t180[j] as usize * 48));
				let mut t181 = Z2;
				let t182 = live & x12;
				let t183 = live & !x12;
				{
					let t184 = splat(7u32);
					t181 = bsl_r(t182, t184, t181);
				}
				{
					t181 = bsl_r(t183, x18, t181);
				}
				let t185 = words2(t1);
				stj_u32(live, t181, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t185[j] as usize * 48));
				let t186 = cne_r(x6, t7);
				let t187 = live & t186;
				if any(&t187) {
					let t188 = ix_on(t187, t1);
					let t189 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t188, 48);
					let t190 = lt64(splat64(65536u64), t189);
					let t191 = t187 & t190;
					{
						let t192 = splat64(65536u64);
						let t193 = words2(t1);
						stj_u64(t191, t192, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t193[j] as usize * 48));
					}
					let t194 = ix_on(t187, t1);
					let t195 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t194, 48);
					let t196 = splat(128u32);
					let t197 = t195 | t196;
					let t198 = words2(t1);
					stj_u32(t187, t197, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t198[j] as usize * 48));
				}
				let t199 = splat64(65536u64);
				x20 = t199;
				let t200 = cne_r(x10, t10);
				let t201 = live & t200;
				if any(&t201) {
					let t202: R<2> = lo(x2);
					let t203 = shlv64(splat64(1u64), t202);
					let t204 = x3 | t203;
					x22 = ib66e0cd0570c2c7e(l, lid0, t201, x0, x1b, x1i, x10, t204, &mut x21);
					let t205 = ix_on(t201, t11);
					let t206 = ld_u64(x1b.wrapping_add(16u64 as usize) as *const u8, t205, 128);
					let t207 = ix_on(t201, t11);
					let t208 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t207, 128);
					let t209 = t208 + t16;
					let t210 = t18 * x10;
					let t211 = t209 + t210;
					let t212: R<2> = lo(t211);
					let t213 = t206 + cat_w(t212, Z2);
					let t214 = lda_u32(t213, t201);
					let t215 = ceq_r(t214, x22);
					let t216 = t201 & t215;
					if any(&t216) {
						let t217 = ix_on(t216, t11);
						let t218 = ld_u64(x1b.wrapping_add(16u64 as usize) as *const u8, t217, 128);
						let t219 = ix_on(t216, t11);
						let t220 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t219, 128);
						let t221 = t220 + t44;
						let t222 = t46 * x10;
						let t223 = t221 + t222;
						let t224: R<2> = lo(t223);
						let t225 = t218 + cat_w(t224, Z2);
						x23 = lda_u64(t225, t216);
						let t226 = lt64(x23, splat64(65536u64));
						let mut t227 = Z4;
						let t228 = t216 & t226;
						let t229 = t216 & !t226;
						{
							t227 = bsl_w(t228, x23, t227);
						}
						{
							t227 = bsl_w(t229, t199, t227);
						}
						x20 = bsl_w(t216, t227, x20);
					}
				}
				let t230 = ix_on(live, t1);
				let t231 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t230, 48);
				let t232: R<4>;
				let t233 = bits(&live);
				if t233.count_ones() <= 2 {
					let t234 = words4(t231);
					let t235 = words4(x20);
					let mut t236 = [0u32; 16];
					let mut t237 = t233;
					while t237 != 0 {
						let j = t237.trailing_zeros() as usize;
						t237 &= t237 - 1;
						let t238 = ie070f1a2064cd147(l, lid0, splat(u32::MAX), (t234[8 + j] as u64) << 32 | t234[j] as u64, (t235[8 + j] as u64) << 32 | t235[j] as u64);
						let t239: u64 = t238;
						t236[j] = t239 as u32;
						t236[8 + j] = (t239 >> 32) as u32;
					}
					t232 = regs4(t236);
				} else {
					t232 = i6ed99ee7df14066b(l, lid0, live, t231, x20);
				}
				let t240 = words2(t1);
				stj_u64(live, t232, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t240[j] as usize * 48));
				let t241 = cne_r(x6, t7);
				let mut t242 = Z4;
				let t243 = live & t241;
				let t244 = live & !t241;
				{
					let t245 = splat64(18446744073709551615u64);
					t242 = bsl_w(t243, t245, t242);
				}
				if any(&t244) {
					let t246 = i372bb355c61288a2(l, lid0, t244, x0, x1b, x1i, x2, x3, x19);
					t242 = bsl_w(t244, t246, t242);
				}
				x24 = t242;
				let t247 = ne64(x24, splat64(18446744073709551615u64));
				let t248 = live & t247;
				{
					let t249 = words2(t1);
					stj_u64(t248, x24, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t249[j] as usize * 48));
				}
				let t250 = words2(live);
				for j in 0..8 { if t250[j] != 0 { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *const [u8; 48]).read_unaligned(); } }
				live = live & !live;
			}
		}
	}
	res
}

/// `atom_hash`.
pub(super) unsafe fn id5848830e09731fe(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<4> {
	let mut x7: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6] = [Z2; 4];
	let [mut x1, mut x2] = [Z4; 2];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x1 = splat64(2611923443488327891u64);
	let t0 = splat64(0u64);
	x2 = t0;
	let t1 = iota(x0i);
	let t2 = ix_on(live, t1);
	x3 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t2, 24);
	let t3 = Z2;
	x6 = t3;
	let mut t4 = live;
	loop {
		let t5 = i06ea902436709e22(l, lid0, t4, x0b, x0i, &mut x3, &mut x4);
		x5 = t5;
		let t6 = cne_r(t5, t3);
		let t7 = splat(4294967295u32);
		let t8 = cne_r(x5, t7);
		let t9 = t6 & t8;
		t4 = t4 & t9;
		if !any(&t4) { break; }
		x7 = 0u32;
		let mut t10 = t4;
		loop {
			let t11 = splat(x7);
			let t12 = clt_r(t11, x5);
			t10 = t10 & t12;
			if !any(&t10) { break; }
			let t13: R<2> = R(core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x7) & 31) as i32)))));
			let t14 = splat(255u32);
			let t15 = t13 & t14;
			let t16: R<2> = R(core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32))));
			let t17 = splat(8u32);
			let t18 = t17 * t16;
			let t19: R<2> = lo(t15);
			let t20: R<2> = lo(t18);
			let t21 = shlv64(cat_w(t19, Z2), t20);
			let t22 = x2 | t21;
			x2 = bsl_w(t10, t22, x2);
			let t23: R<2> = R(core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32))));
			let t24 = splat(7u32);
			let t25 = ceq_r(t23, t24);
			let t26 = t10 & t25;
			{
				let t27: R<4>;
				let t28 = bits(&t26);
				if t28.count_ones() <= 2 {
					let t29 = words4(x1);
					let t30 = words4(x2);
					let mut t31 = [0u32; 16];
					let mut t32 = t28;
					while t32 != 0 {
						let j = t32.trailing_zeros() as usize;
						t32 &= t32 - 1;
						let t33 = i7d91501c8582fa84(l, lid0, splat(u32::MAX), (t29[8 + j] as u64) << 32 | t29[j] as u64, (t30[8 + j] as u64) << 32 | t30[j] as u64);
						let t34: u64 = t33;
						t31[j] = t34 as u32;
						t31[8 + j] = (t34 >> 32) as u32;
					}
					t27 = regs4(t31);
				} else {
					t27 = i0a4e63736ece0b4f(l, lid0, t26, x1, x2);
				}
				x1 = bsl_w(t26, t27, x1);
				x2 = bsl_w(t26, t0, x2);
			}
			let t35 = t10 & live;
			let t36 = x7;
			x7 = x7.wrapping_add(1u32);
			let t37 = x6;
			x6 = x6 - t35;
		}
	}
	let t38: R<2> = R(core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32))));
	let t39 = cne_r(t38, t3);
	let t40 = live & t39;
	{
		let t41: R<4>;
		let t42 = bits(&t40);
		if t42.count_ones() <= 2 {
			let t43 = words4(x1);
			let t44 = words4(x2);
			let mut t45 = [0u32; 16];
			let mut t46 = t42;
			while t46 != 0 {
				let j = t46.trailing_zeros() as usize;
				t46 &= t46 - 1;
				let t47 = i7d91501c8582fa84(l, lid0, splat(u32::MAX), (t43[8 + j] as u64) << 32 | t43[j] as u64, (t44[8 + j] as u64) << 32 | t44[j] as u64);
				let t48: u64 = t47;
				t45[j] = t48 as u32;
				t45[8 + j] = (t48 >> 32) as u32;
			}
			t41 = regs4(t45);
		} else {
			t41 = i0a4e63736ece0b4f(l, lid0, t40, x1, x2);
		}
		x1 = bsl_w(t40, t41, x1);
	}
	let t49 = cat_w(lo(x6), Z2);
	res = i0a4e63736ece0b4f(l, lid0, live, x1, t49);
	return res;
}

/// `clif_f16_checkpoint`.
pub(super) unsafe fn id5a932b1465afc85(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<4> {
	let [mut x3, mut x4] = [Z2; 2];
	let mut live = k;
	let mut res = Z4;
	x3 = ibf12e0dfc47d0513(l, lid0, live, x0, x1, 3u32);
	let t0: R<2> = R(core::array::from_fn(|r| vshlq_u32(x2[r], vnegq_s32(vdupq_n_s32((7u32 & 31) as i32)))));
	x4 = i8c4b0bf47ab15e17(l, lid0, live, x0, x1, 4u32, t0);
	let t1 = splat(1024u32.checked_div(8u32).unwrap_or(0).wrapping_sub(1u32));
	let t2 = x2 & t1;
	let t3 = t2 * x3;
	let t4 = ic65a01c882b55ec6(l, lid0, live, x0, x1, x4, t3, 8u32);
	let t5 = icaf6156530ff21ea(l, lid0, live, x3);
	res = t4 & t5;
	return res;
}

/// `delta_work`.
pub(super) unsafe fn id5db5c6602de181a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> *const u8 {
	let mut x1: u64 = 0;
	let mut x2: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	x1 = (x0 as *const u64).read_unaligned();
	x2 = x0.wrapping_add(8usize).wrapping_add(x1.wrapping_sub(1u64).wrapping_mul(32u64) as usize);
	let mut t0: bool = x1 != 0u64;
	if t0 {
		t0 = (x2 as *const u32).read_unaligned() == 4294967295u32;
	}
	let t1: *const u8;
	if t0 {
		t1 = (x2.wrapping_add(16usize) as *const *const u8).read_unaligned().wrapping_add(320usize);
	} else {
		t1 = 0u64 as u64 as usize as *const u8;
	}
	res = t1;
	return res;
}

/// `wv_seeds`.
pub(super) unsafe fn id5ded39d41530801(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: u32) -> u32 {
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x5 = (x2.wrapping_add(352usize) as *const u32).read_unaligned();
	let mut t0: bool = x4 != 3u32;
	if t0 {
		t0 = x5 != 0u32;
	}
	let mut t1: bool = t0;
	if t1 {
		t1 = (x2.wrapping_add(356usize) as *const u32).read_unaligned() != 0u32;
	}
	if t1 {
		res = 0u32;
		return res;
	}
	if ((x4) == (0u32)) {
		let t2 = i6416d751ff0676a5(l, lid0, live, x1);
		res = (x0.wrapping_add(532usize) as *const u32).read_unaligned().wrapping_mul(t2);
		return res;
	}
	if ((x4) == (1u32)) {
		res = (x0.wrapping_add(544usize) as *const u32).read_unaligned().wrapping_add((x0.wrapping_add(576usize) as *const u32).read_unaligned());
		return res;
	}
	let mut t3: bool = x4 == 2u32;
	if t3 {
		t3 = x5 >= 2u32;
	}
	let mut t4: bool = t3;
	if t4 {
		t4 = (x2.wrapping_add(364usize) as *const u32).read_unaligned() != 2u32;
	}
	if t4 {
		let t5 = ia8b884d4224aa183(l, lid0, live, x0, x2);
		res = (x0.wrapping_add(568usize) as *const u32).read_unaligned().wrapping_sub(t5);
		return res;
	}
	if ((x4) == (2u32)) {
		let t6 = ia8b884d4224aa183(l, lid0, live, x0, x2);
		res = (x0.wrapping_add(552usize) as *const u32).read_unaligned().wrapping_sub(t6).wrapping_add((x0.wrapping_add(576usize) as *const u32).read_unaligned());
		return res;
	}
	let mut t7: bool = x4 == 4u32;
	if t7 {
		t7 = (x2.wrapping_add(364usize) as *const u32).read_unaligned() == 0u32;
	}
	if t7 {
		res = 0u32;
		return res;
	}
	if ((x5) != (0u32)) {
		res = (x0.wrapping_add(560usize) as *const u32).read_unaligned().wrapping_mul((x3.wrapping_add(320usize) as *const u32).read_unaligned());
		return res;
	}
	let t8 = id97af64fc56f8a79(l, lid0, live, x2);
	res = (x0.wrapping_add(560usize) as *const u32).read_unaligned().wrapping_mul(t8);
	return res;
}

/// `consolidate_header_inner`.
pub(super) unsafe fn id5f34aa184b4acaa(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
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
		let t11 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		i1d8114d53f61549b(l, lid0, live, t11, arg2.wrapping_add(0usize), 1u32);
	}
}

/// `cache_hash`.
pub(super) unsafe fn id5f3bfe3600ac355(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: u32, x2: *const u8) -> R<2> {
	let mut x3: u64 = 0;
	let mut x4: u32 = 0;
	let mut x5 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = 0u64;
	x4 = 0u32;
	loop {
		if !(x4 < x1) { break; }
		x3 = x3 | ((x2.wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl((16u32.wrapping_mul(x4) as u64) as u32);
		let t0 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t1: u64 = (x1 as u64).wrapping_shl(40u64 as u32);
	let t2 = splat(t1 as u32);
	let t3 = splat((t1 >> 32) as u32);
	let t4 = x0 ^ t2;
	let t5 = cat_w(t4, lo(t3));
	x5 = t5 * splat64(11400714819323198485u64);
	x5 = x5 ^ splat64(x3.wrapping_mul(14029467366897019727u64));
	let t6 = shr64(x5, 29u64 as u32);
	x5 = x5 ^ t6;
	let t7 = shr64(x5, 32u64 as u32);
	res = lo(t7);
	return res;
}

/// `po_kind`.
pub(super) unsafe fn id6083e0096e6dcb3(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 128);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x1b as *const u8, t3, 128);
	let t5 = i9e51a5d49d9a1b7e(l, lid0, live, x0, t4, x1b.wrapping_add(72u64 as usize), x1i, x2);
	res = if5b8ea083169c527(l, lid0, live, x0, t2, x1b.wrapping_add(72u64 as usize), x1i, t5);
	return res;
}

/// `wv_ends_here`.
#[inline]
pub(super) unsafe fn id6832111927e4854(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: u32) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let t0 = i42df9b8a8d868343(l, lid0, live, x1, x2, 0u32);
	let t1 = i8b4ab68150035ed2(l, lid0, live, x0, (x1.wrapping_add((t0 as u64) as usize) as *const u32).read_unaligned(), x3);
	let t2 = if0a5a4c89b79c623(l, lid0, live, x0, t1);
	res = i3abc32d4dd4c7f9e(l, lid0, live, t2);
	return res;
}

/// `fx_inputs`.
pub(super) unsafe fn id69bfeaa6e3fcff4(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t1, 120);
	let t3 = splat(1u32);
	let t4 = cle_r(t2, t3);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t5, 120);
	let t7 = splat(2u32);
	let t8 = ceq_r(t6, t7);
	res = t4 | t8;
	return res;
}

/// `bloom_words`.
pub(super) unsafe fn id6a5a87afdb46d2f(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> R<2> {
	let [mut x1, mut x2] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(10u32);
	let t1 = x0 * t0;
	let t2 = splat(63u32);
	let t3 = t1 + t2;
	x1 = R(core::array::from_fn(|r| vshlq_u32(t3[r], vdupq_n_s32(-6))));
	x2 = splat(1u32);
	let mut t4 = live;
	loop {
		let t5 = bits(&t4);
		if t5.count_ones() <= 2 {
			let mut t6 = t5;
			while t6 != 0 {
				let j = t6.trailing_zeros() as usize;
				t6 &= t6 - 1;
				let t7 = words2(x1);
				let mut x1_j: u32 = t7[j];
				let t8 = words2(x2);
				let mut x2_j: u32 = t8[j];
				loop {
					if !(x2_j < x1_j) { break; }
					x2_j = x2_j.wrapping_mul(2u32);
				}
				let mut t9 = words2(x2);
				t9[j] = x2_j as u32;
				x2 = regs2(t9);
			}
			break;
		}
		let t10 = clt_r(x2, x1);
		t4 = t4 & t10;
		if !any(&t4) { break; }
		let t11 = splat(2u32);
		let t12 = x2 * t11;
		x2 = bsl_r(t4, t12, x2);
	}
	res = x2;
	return res;
}

/// `plan_order_order_inner`.
pub(super) unsafe fn id6ad9101f9665a3e(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: u32 = 0;
	let mut x14 = Z2;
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
		x11 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = (x11.wrapping_add(484usize) as *const u32).read_unaligned();
		let t11: R<2>;
		if (((arg2.wrapping_add(80usize) as *const u64).read_unaligned()) != (0u64)) {
			let t12: R<2>;
			if (4u32) == 4u32 && ((x10.wrapping_mul(4u32).wrapping_add((336u32).wrapping_add((1704u32).wrapping_mul(x13)))) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
				let t13 = (x12 as *const u8).add((x10.wrapping_mul(4u32).wrapping_add(336u32.wrapping_add(1704u32.wrapping_mul(x13))) as usize) * 1);
				t12 = R(core::array::from_fn(|r| vld1q_u32((t13 as *const u32).add(4 * r))));
			} else {
				let mut t14 = Z2;
				if ((x10.wrapping_mul(4u32).wrapping_add((336u32).wrapping_add((1704u32).wrapping_mul(x13)))) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
					let t15 = (x12 as *const u8).add((x10.wrapping_mul(4u32).wrapping_add(336u32.wrapping_add(1704u32.wrapping_mul(x13))) as usize) * 1);
					let t16 = (4u32 as usize) * 1;
					t14 = ldj_u32(|j| t15.add(j * t16) as *const u8);
				} else {
					let t17: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(4u32).wrapping_add(336u32.wrapping_add(1704u32.wrapping_mul(x13)))), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
					let t18 = ix_on(live, t17);
					t14 = ld_u32(x12 as *const u8, t18, 1);
				}
				t12 = t14;
			}
			t11 = t12;
		} else {
			t11 = t0;
		}
		x14 = t11;
		let t19 = ie321e516ef3e2ad4(l, lid0, live, arg0, arg2);
		let t20 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t21 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		i5d0ac22400884ffa(l, lid0, live, t19.as_ptr(), x11, x12, t20, t21, x14, (arg2.wrapping_add(72usize) as *const u64).read_unaligned());
	}
}

/// `wv_xany`.
pub(super) unsafe fn id752d234b8539276(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: u32) -> R<2> {
	let mut x5 = [[0u8; 208]; 8];
	let [mut x3, mut x4, mut x6] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 120);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 120);
	let t5 = id903ea0259d66032(l, lid0, live, t4, x1);
	x3 = i1a46d011370c78c3(l, lid0, live, t2, t5);
	let t6 = splat(4294967295u32);
	let t7 = ceq_r(x3, t6);
	let t8 = live & t7;
	{
		let t9 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t8, t9, res);
		live = live & !t8;
	}
	if any(&live) {
		let t10 = ix_on(live, t0);
		let t11 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t10, 120);
		let t12 = ix_on(live, t0);
		let t13 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t12, 120);
		let t14 = ix_on(live, t0);
		let t15 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t14, 120);
		let t16: R<2>;
		let t17 = bits(&live);
		if t17.count_ones() <= 2 {
			let t18 = words4(t13);
			let t19 = words2(t15);
			let mut t20 = [0u32; 8];
			let mut t21 = t17;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), ((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j], 2u32);
				t20[j] = t22;
			}
			t16 = regs2(t20);
		} else {
			let t23 = splat(2u32);
			t16 = i3440cf059c1b5924(l, lid0, live, t13, t15, t23);
		}
		let t24: R<2> = lo(t16);
		let t25 = t11 + cat_w(t24, Z2);
		let t26 = lda_u32(t25, live);
		let t27: R<2>;
		let t28 = bits(&live);
		if t28.count_ones() <= 2 {
			let t29 = words2(x3);
			let t30 = words2(t26);
			let mut t31 = [0u32; 8];
			let mut t32 = t28;
			while t32 != 0 {
				let j = t32.trailing_zeros() as usize;
				t32 &= t32 - 1;
				let t33 = i93b0ad20c28ad0e4(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t29[j], x2, t30[j] as i32);
				t31[j] = t33;
			}
			t27 = regs2(t31);
		} else {
			let t34 = splat(x2);
			t27 = i8f09894f348f5fe2(l, lid0, live, x0b, x0i, x3, t34, t26);
		}
		x4 = t27;
		let t35 = ceq_r(x4, t6);
		let t36 = live & t35;
		{
			let t37 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t36, t37, res);
			live = live & !t36;
		}
		if any(&live) {
			let t38 = iea2271da19bdb293(l, lid0, live, x0b, x0i, x1, x3, x4);
			let t39 = words2(live);
			for j in 0..8 { if t39[j] != 0 { core::ptr::copy(((t38.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
			x6 = i57f635dfcafdb72d(l, lid0, live, x5.as_mut_ptr() as *const u8, 0u32);
			let mut t40 = live;
			loop {
				let t41 = cne_r(x6, t6);
				t40 = t40 & t41;
				if !any(&t40) { break; }
				let t42 = ibbd8566de4ae0561(l, lid0, t40, x0b, x0i, x1, x3, x4, x6);
				let t43 = t40 & t42;
				{
					let t44 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
					res = bsl_r(t43, t44, res);
					live = live & !t43;
				}
				let t45 = t40 & live;
				x6 = i57f635dfcafdb72d(l, lid0, t45, x5.as_mut_ptr() as *const u8, 0u32);
				t40 = t40 & live;
			}
			if any(&live) {
				let t46 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(live, t46, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `merge_encwords_inner`.
pub(super) unsafe fn id79749d2c4ff773e(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t20 = i67fb54258533faf9(l, lid0, live, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x13, t19.as_ptr() as *const u8, 0u32);
		if85fc865d743700d(l, lid0, live, t20.as_ptr() as *const u8, 0u32, x13, x10);
	}
}

/// `wv_run_bound`.
pub(super) unsafe fn id7b4b9ce7ac0e00c(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<2> {
	let [mut x3, mut x4, mut x5, mut x7] = [Z2; 4];
	let mut x6 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = idc387e634f61b641(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i);
	let t1 = live & t0;
	{
		let t2 = Z2;
		res = bsl_r(t1, t2, res);
		live = live & !t1;
	}
	if any(&live) {
		let t3 = Z2;
		x3 = t3;
		x4 = i28196489909e4061(l, lid0, live, x0b, x0i, x1, x2, &mut x3);
		x5 = t3;
		let t4 = splat(4294967295u32);
		let t5 = ceq_r(x4, t4);
		let t6 = live & t5;
		{
			res = bsl_r(t6, t3, res);
			live = live & !t6;
		}
		if any(&live) {
			let t7 = iota(x0i);
			let t8 = ix_on(live, t7);
			let t9 = ld_u64(x0b as *const u8, t8, 120);
			let t10: R<4>;
			let t11 = bits(&live);
			if t11.count_ones() <= 2 {
				let t12 = words4(t9);
				let t13 = words2(x2);
				let mut t14 = [0u32; 16];
				let mut t15 = t11;
				while t15 != 0 {
					let j = t15.trailing_zeros() as usize;
					t15 &= t15 - 1;
					let t16: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
					let t17 = iec06a9e3618a3b3a(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, t16, t13[j]);
					let t18: u64 = t17 as usize as u64;
					t14[j] = t18 as u32;
					t14[8 + j] = (t18 >> 32) as u32;
				}
				t10 = regs4(t14);
			} else {
				t10 = i267111b96051d50f(l, lid0, live, t9, x0b.wrapping_add(40u64 as usize), x0i, x2);
			}
			x6 = t10;
			let t19 = addrs_w(x6, live);
			let t20 = ix_on(live, t7);
			let t21 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(16u64 as usize) as *const u8, t20, 120);
			let t22: R<2> = lo(x4);
			let t23 = t21 + cat_w(t22, Z2);
			x7 = lda_u32(t23, live);
			let mut t24 = live;
			loop {
				let t25 = cne_r(x7, t3);
				t24 = t24 & t25;
				if !any(&t24) { break; }
				let t26 = splat(1u32);
				let t27 = x7 - t26;
				let t28 = i79dc4826695598da(l, lid0, t24, x0b, x0i, x1, x6, t27);
				let t29 = t24 & t28;
				{
					let t30 = x5;
					x5 = x5 - t29;
				}
				let t31 = t24 & live;
				if any(&t31) {
					let t32 = ix_on(t31, t7);
					let t33 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(16u64 as usize) as *const u8, t32, 120);
					let t34 = x7 - t26;
					let t35 = splat(4u32);
					let t36 = t35 * t34;
					let t37 = x3 + t36;
					let t38: R<2> = lo(t37);
					let t39 = t33 + cat_w(t38, Z2);
					x7 = lda_u32(t39, t31);
				}
			}
			res = bsl_r(live, x5, res);
			live = live & !live;
		}
	}
	res
}

/// `wave_map_scan_inner`.
pub(super) unsafe fn id7b6161963eefc5b(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		x16 = ic989400e34b835cf(l, lid0, live, x11);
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
				let t15 = id6832111927e4854(l, lid0, live, x11, x12, x22, x17);
				if t15 {
					x15 = x15.wrapping_add(x23 & 268435455u32);
				} else {
					x14 = x14.wrapping_add(x23 & 268435455u32);
				}
				let t16 = iee2d8add38516bee(l, lid0, live, x11, x12, x22, x17, &mut x20, &mut x21);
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
		i1d2aac030367f64f(l, lid0, live, x11, x12, t38, x13, x17, 9u32);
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
				let t41 = iee2d8add38516bee(l, lid0, live, x11, x12, x34, x17, &mut x20, &mut x21);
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
				let t70 = id6832111927e4854(l, lid0, live, x11, x12, x38, x17);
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

/// `rr_first`.
#[inline]
pub(super) unsafe fn id7b78e7d020d5b1a(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 36], x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = (*x0)[1];
	res = i5ef3274d26c18235(l, lid0, live, t0, &mut (*((*x0)[5..].as_mut_ptr() as *mut [R<4>; 31])), x1);
	return res;
}

/// `src_item`.
pub(super) unsafe fn id7e51b8da91501c0(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, mut x1: R<2>, x2: &mut R<2>, x3: &mut R<2>) -> [[u8; 80]; 8] {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(32usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(36usize) as *const u32).read_unaligned();
	let mut x4 = [[0u8; 80]; 8];
	let mut x5: u32 = 0;
	let [mut x6, mut x7] = [Z2; 2];
	let mut live = k;
	let mut res: [[u8; 80]; 8] = [[0u8; 80]; 8];
	if !any(&live) { return res; }
	let t0 = i4560adcb0cc2c4fa(l, lid0, live, a0, a1);
	let t1 = words2(live);
	for j in 0..8 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 80); } }
	x5 = 0u32;
	let mut t2 = live;
	loop {
		let t3 = splat(if true { u32::MAX } else { 0 });
		t2 = t2 & t3;
		if !any(&t2) { break; }
		let t4 = iota(0u32);
		let t5 = ix_on(t2, t4);
		let t6 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t5, 80);
		let t7 = ix_on(t2, t4);
		let t8 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t7, 80);
		x6 = t6 - t8;
		let t9: R<2>;
		let t10 = bits(&t2);
		if t10.count_ones() <= 2 {
			let mut t11 = [0u32; 8];
			let mut t12 = t10;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
				let t14 = i90ec3571dd8c45c9(l, lid0, splat(u32::MAX), t13);
				t11[j] = t14;
			}
			t9 = regs2(t11);
		} else {
			t9 = i20da1b892bfed53a(l, lid0, t2, x4.as_mut_ptr() as *const u8, 0u32);
		}
		x7 = t9;
		let t15 = x6 + x7;
		let t16 = clt_r(x1, t15);
		let t17 = splat(if x5.wrapping_add(1u32) == a2 { u32::MAX } else { 0 });
		let t18 = t16 | t17;
		let t19 = t2 & t18;
		if any(&t19) {
			let t20 = cge_r(x1, x6);
			(*x3) = bsl_r(t19, t20, *x3);
			let mut t21 = Z2;
			let t22 = t19 & (*x3);
			let t23 = t19 & !(*x3);
			if any(&t22) {
				let t24 = ix_on(t22, t4);
				let t25 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t24, 80);
				let t26 = ix_on(t22, t4);
				let t27 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t26, 80);
				let t28: R<2>;
				let t29 = bits(&t22);
				if t29.count_ones() <= 2 {
					let t30 = words4(t27);
					let mut t31 = [0u32; 8];
					let mut t32 = t29;
					while t32 != 0 {
						let j = t32.trailing_zeros() as usize;
						t32 &= t32 - 1;
						let t33 = i155e2e3d3c310fd2(l, lid0, splat(u32::MAX), ((t30[8 + j] as u64) << 32 | t30[j] as u64) as usize as *const u8);
						t31[j] = t33;
					}
					t28 = regs2(t31);
				} else {
					t28 = ied1a1717c6a5b3c8(l, lid0, t22, t27);
				}
				let t34 = t28 + x1;
				let t35 = t34 - x6;
				let t36: R<4>;
				let t37 = bits(&t22);
				if t37.count_ones() <= 2 {
					let t38 = words4(t25);
					let t39 = words2(t35);
					let mut t40 = [0u32; 16];
					let mut t41 = t37;
					while t41 != 0 {
						let j = t41.trailing_zeros() as usize;
						t41 &= t41 - 1;
						let t42 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), ((t38[8 + j] as u64) << 32 | t38[j] as u64) as usize as *const u8, t39[j], 1u32);
						t40[j] = vgetq_lane_u32::<0>(t42[0]);
						t40[8 + j] = vgetq_lane_u32::<0>(t42[2]);
					}
					t36 = regs4(t40);
				} else {
					let t43 = splat(1u32);
					t36 = iafb2cfadabd7f763(l, lid0, t22, t25, t35, t43);
				}
				let t44: R<2> = lo(t36);
				t21 = bsl_r(t22, t44, t21);
			}
			if any(&t23) {
				let t45 = ix_on(t23, t4);
				let t46 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t45, 80);
				let t47 = t46 + x1;
				t21 = bsl_r(t23, t47, t21);
			}
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(t19, t21, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
			let t48 = words2(t19);
			for j in 0..8 { if t48[j] != 0 { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
			live = live & !t19;
		}
		let t49 = t2 & live;
		if any(&t49) {
			let t50 = x6 + x7;
			x1 = x1 - t50;
			let t51 = ix_on(t49, t4);
			let t52 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t51, 80);
			let t53 = splat64(a0 as usize as u64);
			let t54 = ief9a5e5d927dcf60(l, lid0, t49, t53, t52);
			let t55 = words2(t49);
			for j in 0..8 { if t55[j] != 0 { core::ptr::copy(((t54.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 80); } }
		}
		let t56 = t2 & live;
		let t57 = x5;
		x5 = x5.wrapping_add(1u32);
		t2 = t2 & live;
	}
	res
}

/// `ch_ctx_var`.
pub(super) unsafe fn id810e24373b23b36(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<4> {
	let mut x4: u32 = 0;
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z4;
	x3 = i1d6107b802806e0e(l, lid0, live, x0, x1, 16u32);
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = bits(&t0);
		if t1.count_ones() <= 2 {
			let mut t2 = t1;
			while t2 != 0 {
				let j = t2.trailing_zeros() as usize;
				t2 &= t2 - 1;
				let t3 = words2(x2);
				let mut x2_j: u32 = t3[j];
				let t4 = words2(x3);
				let mut x3_j: u32 = t4[j];
				let mut x4_j: u32 = x4;
				loop {
					if !(x4_j < x2_j) { break; }
					x3_j = x3_j & x3_j.wrapping_sub(1u32);
					let t5 = x4_j;
					x4_j = x4_j.wrapping_add(1u32);
				}
				let mut t6 = words2(x3);
				t6[j] = x3_j as u32;
				x3 = regs2(t6);
			}
			break;
		}
		let t7 = splat(x4);
		let t8 = clt_r(t7, x2);
		t0 = t0 & t8;
		if !any(&t0) { break; }
		let t9 = splat(1u32);
		let t10 = x3 - t9;
		let t11 = x3 & t10;
		x3 = bsl_r(t0, t11, x3);
		let t12 = t0 & live;
		let t13 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t14 = i51df17bd0d2b48f5(l, lid0, live, x3);
	res = i500d08dd0fe91648(l, lid0, live, x0, x1, t14);
	return res;
}

/// `rr_lang_fns_at`.
pub(super) unsafe fn id835f5f0473d9410(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
	let mut x1: u32 = 0;
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x1 = (x0.wrapping_add(328usize) as *const u32).read_unaligned();
	x2 = (x0.wrapping_add(332usize) as *const u32).read_unaligned();
	x3 = 336u32.wrapping_add(4u32.wrapping_mul(x1));
	res = x3.wrapping_add(4u32.wrapping_mul(x2)).wrapping_add((x0.wrapping_add((x3.wrapping_add(4u32.wrapping_mul(x2.wrapping_sub(1u32))) as u64) as usize) as *const u32).read_unaligned()).wrapping_add(3u32) & (!3u32);
	return res;
}

/// `wv_of_run`.
pub(super) unsafe fn id83a44851a935d1d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: u32) -> bool {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x4 = (x1.wrapping_add(328usize) as *const u32).read_unaligned();
	x5 = i5360d3009e6c665d(l, lid0, live, x0, x2);
	x6 = iaa38944780448e04(l, lid0, live, x0, x2);
	let mut t0: bool = x4 != 4294967295u32;
	if t0 {
		t0 = (x0.wrapping_add((x5.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned() != x4;
	}
	if t0 {
		res = 0i32 != 0;
		return res;
	}
	if ((x6) != ((x1.wrapping_add(332usize) as *const u32).read_unaligned())) {
		res = 0i32 != 0;
		return res;
	}
	let mut t1: bool = x6 == 0u32;
	if !t1 {
		t1 = (((x0.wrapping_add((x5.wrapping_add(16u32) as u64) as usize) as *const u32).read_unaligned() == 4294967295u32) as i32) == ((x3 == 1u32) as i32);
	}
	res = t1;
	return res;
}

/// `sk_labels_begin`.
pub(super) unsafe fn id84be3b65dfadb76(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) {
	let mut x1: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	(x0.wrapping_add(48usize) as *mut u64).write_unaligned(128u64);
	x1 = 0u32;
	loop {
		if !(x1 < 128u32) { break; }
		(x0.wrapping_add(18768usize).wrapping_add((x1 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(-1i64);
		(x0.wrapping_add(18768usize).wrapping_add((x1 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(0i64);
		let t0 = x1;
		x1 = x1.wrapping_add(1u32);
	}
	(x0.wrapping_add(72usize) as *mut u64).write_unaligned(0u64);
	(x0.wrapping_add(64usize) as *mut u64).write_unaligned(0u64);
	(x0.wrapping_add(56usize) as *mut u64).write_unaligned(0u64);
	(x0.wrapping_add(8usize) as *mut u64).write_unaligned(2u64);
	(x0.wrapping_add(16usize) as *mut u64).write_unaligned(18446744073709551615u64);
}

/// `st_rel`.
pub(super) unsafe fn id903ea0259d66032(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(4u32);
	let t1 = x1 + t0;
	let t2: R<2> = lo(t1);
	let t3 = x0 + cat_w(t2, Z2);
	res = lda_u32(t3, live);
	return res;
}

/// `cd_n`.
#[inline]
pub(super) unsafe fn id97af64fc56f8a79(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(320usize) as *const u32).read_unaligned();
	return res;
}

/// `consolidate_passes_items_inner`.
pub(super) unsafe fn id97b3361030aa52c(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ief1e61236c7f4f8c(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ief1e61236c7f4f8c(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `po_cheaper`.
#[inline]
pub(super) unsafe fn id97e938e9bdbf24a(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<4>, x2: R<2>, x3: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = clt_r(x0, x2);
	let t1 = ceq_r(x0, x2);
	let t2 = lt64(x1, x3);
	let t3 = t1 & t2;
	res = t0 | t3;
	return res;
}

/// `clif_rows_get`.
pub(super) unsafe fn id99151583d553e8f(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<2>) -> R<4> {
	let [mut x4, mut x5, mut x6, mut x7, mut x8] = [Z2; 5];
	let mut x9 = Z4;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = Z2;
	x4 = t0;
	x5 = t0;
	x6 = t0;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	let t1 = splat(8u32);
	let t2 = x4 + t1;
	let t3: R<2> = lo(t2);
	let t4 = x0 + cat_w(t3, Z2);
	x7 = lda_u32(t4, live);
	x8 = i20806e5a1a1214f9(l, lid0, live, x0, x4, x6);
	let t5: R<4>;
	let t6 = bits(&live);
	let t7 = words4(x0);
	let t8 = words2(x8);
	let t9 = words2(x7);
	let t10 = words2(x5);
	let mut t11 = [0u32; 16];
	let mut t12 = t6;
	while t12 != 0 {
		let j = t12.trailing_zeros() as usize;
		t12 &= t12 - 1;
		let t13 = ic8eea3aa1b823a87(l, lid0, ((t7[8 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, t8[j], t9[j], t10[j]);
		t11[j] = vgetq_lane_u32::<0>(t13[0]);
		t11[8 + j] = vgetq_lane_u32::<0>(t13[2]);
	}
	t5 = regs4(t11);
	x9 = t5;
	res = x9;
	return res;
}

/// `merge_xpasses_again_inner`.
pub(super) unsafe fn id9a0a777d6db8c29(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
						let t23 = i5f5fda3f8d5031c6(l, lid0, arg0, t19, t20, x3, t21, t22);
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
								let t41 = i4099ef71abfaffa2(l, lid0, splat(u32::MAX), arg0, t37, t38, x3, t39, t40);
								t35[j] = t41;
							}
							t33 = regs2(t35);
						} else {
							let t42: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t43: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t44: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t45: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t46 = i4099ef71abfaffa2(l, lid0, t31, arg0, t42, t43, x3, t44, t45);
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

/// `ch_pv_of`.
#[inline(never)]
pub(super) unsafe fn id9aed9c14c9db3ca(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<2>, mut x3: R<2>, x4: R<4>) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	let mut x13 = [[0u8; 208]; 8];
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x10, mut x11, mut x12, mut x14] = [Z2; 7];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iec62c99b447070c7(l, lid0, live, x0, x2);
	let t1 = splat(4294967295u32);
	let t2 = ceq_r(t0, t1);
	let t3 = live & t2;
	{
		let t4 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t3, t4, res);
		live = live & !t3;
	}
	if any(&live) {
		let t5 = splat(24u32);
		let t6 = t5 * x2;
		let t7 = splat(2560u32);
		x5 = t7 + t6;
		let t8 = splat64(a0 as usize as u64);
		let t9 = splat(a1);
		let t10 = Z2;
		let t11 = ib22974c45b223b2c(l, lid0, live, t8, t9, x2, t10);
		sta_u64(x4, live, t11);
		let t12 = splat(1u32);
		let t13 = ib22974c45b223b2c(l, lid0, live, t8, t9, x2, t12);
		let t14 = x4 + splat64(8u64);
		sta_u64(t14, live, t13);
		let t15 = splat(2u32);
		let t16 = ib22974c45b223b2c(l, lid0, live, t8, t9, x2, t15);
		let t17 = x4 + splat64(16u64);
		sta_u64(t17, live, t16);
		let t18 = x4 + splat64(24u64);
		sta_u32(t18, live, x2);
		let t19 = splat(16u32);
		let t20 = x5 + t19;
		let t21 = ix_on(live, t20);
		let t22 = ld_u32(x1 as *const u8, t21, 1);
		let t23 = x4 + splat64(40u64);
		sta_u32(t23, live, t22);
		let t24 = splat(20u32);
		let t25 = x5 + t24;
		let t26 = ix_on(live, t25);
		let t27 = ld_u32(x1 as *const u8, t26, 1);
		let t28 = splat(168u32);
		let t29 = t28 * t27;
		let t30 = splat((x1.wrapping_add(584usize) as *const u32).read_unaligned());
		let t31 = t30 + t29;
		let t32 = x4 + splat64(36u64);
		sta_u32(t32, live, t31);
		let t33 = x4 + splat64(28u64);
		sta_u32(t33, live, t10);
		let t34 = x4 + splat64(32u64);
		sta_u32(t34, live, t10);
		let t35 = splat(4u32);
		let t36 = x5 + t35;
		let t37 = ix_on(live, t36);
		x6 = ld_u32(x1 as *const u8, t37, 1);
		x7 = t10;
		x8 = 0u32;
		let mut t38 = live;
		loop {
			let t39 = x4 + splat64(40u64);
			let t40 = lda_u32(t39, t38);
			let t41 = splat(x8);
			let t42 = clt_r(t41, t40);
			t38 = t38 & t42;
			if !any(&t38) { break; }
			let t43 = x4 + splat64(36u64);
			let t44 = lda_u32(t43, t38);
			let t45 = splat(168u32.wrapping_mul(x8));
			let t46 = t44 + t45;
			let t47: R<2>;
			let t48 = bits(&t38);
			if t48.count_ones() <= 2 {
				let t49 = words2(t46);
				let mut t50 = [0u32; 8];
				let mut t51 = t48;
				while t51 != 0 {
					let j = t51.trailing_zeros() as usize;
					t51 &= t51 - 1;
					let t52 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), x1, t49[j], 32u32);
					t50[j] = t52;
				}
				t47 = regs2(t50);
			} else {
				let t53 = splat64(x1 as usize as u64);
				t47 = i1d6107b802806e0e(l, lid0, t38, t53, t46, 32u32);
			}
			let t54 = x4 + splat64(36u64);
			let t55 = lda_u32(t54, t38);
			let t56 = splat(168u32.wrapping_mul(x8));
			let t57 = t55 + t56;
			let t58: R<2>;
			let t59 = bits(&t38);
			if t59.count_ones() <= 2 {
				let t60 = words2(t57);
				let mut t61 = [0u32; 8];
				let mut t62 = t59;
				while t62 != 0 {
					let j = t62.trailing_zeros() as usize;
					t62 &= t62 - 1;
					let t63 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), x1, t60[j], 36u32);
					t61[j] = t63;
				}
				t58 = regs2(t61);
			} else {
				let t64 = splat64(x1 as usize as u64);
				t58 = i1d6107b802806e0e(l, lid0, t38, t64, t57, 36u32);
			}
			let t65 = t47 + t58;
			let t66 = x7 + t65;
			x7 = bsl_r(t38, t66, x7);
			let t67 = t38 & live;
			let t68 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t69 = x6 - x7;
		let t70 = cge_r(x3, t69);
		let t71 = live & t70;
		if any(&t71) {
			let t72 = x6 - x7;
			let t73 = x3 - t72;
			x3 = bsl_r(t71, t73, x3);
			x9 = 0u32;
			let mut t74 = t71;
			let mut t75 = Z2;
			loop {
				let t76 = x4 + splat64(40u64);
				let t77 = lda_u32(t76, t74);
				let t78 = splat(x9);
				let t79 = clt_r(t78, t77);
				t74 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t74[r], t75[r]), t79[r])));
				if !any(&t74) { break; }
				let t80 = x4 + splat64(36u64);
				let t81 = lda_u32(t80, t74);
				let t82 = splat(168u32.wrapping_mul(x9));
				x10 = t81 + t82;
				let t83: R<2>;
				let t84 = bits(&t74);
				if t84.count_ones() <= 2 {
					let t85 = words2(x10);
					let mut t86 = [0u32; 8];
					let mut t87 = t84;
					while t87 != 0 {
						let j = t87.trailing_zeros() as usize;
						t87 &= t87 - 1;
						let t88 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), x1, t85[j], 32u32);
						t86[j] = t88;
					}
					t83 = regs2(t86);
				} else {
					let t89 = splat64(x1 as usize as u64);
					t83 = i1d6107b802806e0e(l, lid0, t74, t89, x10, 32u32);
				}
				x11 = t83;
				let t90: R<2>;
				let t91 = bits(&t74);
				if t91.count_ones() <= 2 {
					let t92 = words2(x10);
					let mut t93 = [0u32; 8];
					let mut t94 = t91;
					while t94 != 0 {
						let j = t94.trailing_zeros() as usize;
						t94 &= t94 - 1;
						let t95 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), x1, t92[j], 36u32);
						t93[j] = t95;
					}
					t90 = regs2(t93);
				} else {
					let t96 = splat64(x1 as usize as u64);
					t90 = i1d6107b802806e0e(l, lid0, t74, t96, x10, 36u32);
				}
				x12 = t90;
				let t97 = clt_r(x3, x11);
				let t98 = t74 & t97;
				if any(&t98) {
					let t99 = x4 + splat64(28u64);
					sta_u32(t99, t98, t12);
					let t100 = x4 + splat64(32u64);
					sta_u32(t100, t98, x10);
					t75 = t75 | t98;
				}
				let t101: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t74[r], live[r]), t75[r])));
				if any(&t101) {
					let t102 = x11 + x12;
					let t103 = clt_r(x3, t102);
					let t104 = t101 & t103;
					if any(&t104) {
						let t105 = x4 + splat64(28u64);
						sta_u32(t105, t104, t15);
						let t106 = x4 + splat64(32u64);
						sta_u32(t106, t104, x10);
						let t107 = x3 - x11;
						x3 = bsl_r(t104, t107, x3);
						t75 = t75 | t104;
					}
					let t108: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t101[r], live[r]), t75[r])));
					if any(&t108) {
						let t109 = x11 + x12;
						let t110 = x3 - t109;
						x3 = bsl_r(t108, t110, x3);
					}
				}
				let t111: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t74[r], live[r]), t75[r])));
				let t112 = x9;
				x9 = x9.wrapping_add(1u32);
			}
		}
		let t113 = x4 + splat64(44u64);
		sta_u32(t113, live, x3);
		let t114 = x4 + splat64(28u64);
		let t115 = lda_u32(t114, live);
		let t116 = ceq_r(t115, t15);
		let t117 = live & t116;
		let mut t118: R<2> = t116;
		if any(&t117) {
			let t119 = x4 + splat64(32u64);
			let t120 = lda_u32(t119, t117);
			let t121: R<2>;
			let t122 = bits(&t117);
			if t122.count_ones() <= 2 {
				let t123 = words2(t120);
				let mut t124 = [0u32; 8];
				let mut t125 = t122;
				while t125 != 0 {
					let j = t125.trailing_zeros() as usize;
					t125 &= t125 - 1;
					let t126 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), x1, t123[j], 20u32);
					t124[j] = t126;
				}
				t121 = regs2(t124);
			} else {
				let t127 = splat64(x1 as usize as u64);
				t121 = i1d6107b802806e0e(l, lid0, t117, t127, t120, 20u32);
			}
			let t128 = cne_r(t121, t10);
			t118 = bsl_r(t117, t128, t118);
		}
		let mut t129 = Z2;
		let t130 = live & t118;
		let t131 = live & !t118;
		{
			t129 = bsl_r(t130, t12, t129);
		}
		{
			t129 = bsl_r(t131, t10, t129);
		}
		let t132 = x4 + splat64(48u64);
		sta_u32(t132, live, t129);
		let t133 = addrs_w(x4, live);
		let t134 = ldj_u64(|j| (t133[j] as *const u8) as *const u8);
		let t135 = x4 + splat64(8u64);
		let t136: [usize; 8] = core::array::from_fn(|j| t133[j].wrapping_add(8u64 as u64 as usize));
		let t137 = ldj_u64(|j| (t136[j] as *const u8) as *const u8);
		let t138 = ic2501c0538e846b5(l, lid0, live, x0, t134, t137);
		let t139 = words2(live);
		for j in 0..8 { if t139[j] != 0 { core::ptr::copy(((t138.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x13.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
		x14 = i57f635dfcafdb72d(l, lid0, live, x13.as_mut_ptr() as *const u8, 0u32);
		let mut t140 = live;
		loop {
			let t141 = cne_r(x14, t1);
			t140 = t140 & t141;
			if !any(&t140) { break; }
			let t142 = x4 + splat64(28u64);
			let t143: [usize; 8] = core::array::from_fn(|j| t133[j].wrapping_add(28u64 as u64 as usize));
			let t144 = ldj_u32(|j| (t143[j] as *const u8) as *const u8);
			let t145 = x4 + splat64(32u64);
			let t146: [usize; 8] = core::array::from_fn(|j| t133[j].wrapping_add(32u64 as u64 as usize));
			let t147 = ldj_u32(|j| (t146[j] as *const u8) as *const u8);
			let t148 = splat64(x1 as usize as u64);
			let t149 = icf626096bdf400eb(l, lid0, t140, x0, t148, t144, t147, x14);
			let t150 = x4 + splat64(48u64);
			let t151: [usize; 8] = core::array::from_fn(|j| t133[j].wrapping_add(48u64 as u64 as usize));
			let t152 = ldj_u32(|j| (t151[j] as *const u8) as *const u8);
			let t153 = splat(64u32);
			let t154 = clt_r(t152, t153);
			let t155 = t149 & t154;
			let t156 = t140 & t155;
			{
				let t157 = x4 + splat64(48u64);
				let t158: [usize; 8] = core::array::from_fn(|j| t133[j].wrapping_add(48u64 as u64 as usize));
				let t159 = ldj_u32(|j| (t158[j] as *const u8) as *const u8);
				let t160 = t159;
				let t161 = t159 + t12;
				sta_u32(t157, t156, t161);
			}
			let t162 = t140 & live;
			x14 = i57f635dfcafdb72d(l, lid0, t162, x13.as_mut_ptr() as *const u8, 0u32);
		}
		let t163 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t163, res);
		live = live & !live;
	}
	res
}

/// `i128_lt`.
pub(super) unsafe fn id9ca17cde85251c6(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 16);
	let t3 = iota(x1i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u64(x1b.wrapping_add(8u64 as usize) as *const u8, t4, 88);
	let t6 = lt64s(t2, t5);
	let t7 = ix_on(live, t0);
	let t8 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t7, 16);
	let t9 = ix_on(live, t3);
	let t10 = ld_u64(x1b.wrapping_add(8u64 as usize) as *const u8, t9, 88);
	let t11 = eq64(t8, t10);
	let t12 = ix_on(live, t0);
	let t13 = ld_u64(x0b as *const u8, t12, 16);
	let t14 = ix_on(live, t3);
	let t15 = ld_u64(x1b as *const u8, t14, 88);
	let t16 = lt64(t13, t15);
	let t17 = t11 & t16;
	res = t6 | t17;
	return res;
}

/// `wv_room_value`.
#[inline]
pub(super) unsafe fn ida16f58f53057246(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> i64 {
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((384u32.wrapping_add(16u32.wrapping_mul(x1)) as u64) as usize) as *const u64).read_unaligned() as i64;
	return res;
}

/// `wave_gate_lowest_inner`.
pub(super) unsafe fn ida37899c6d9b5358(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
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
		x11 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t11: R<2>;
		if (8u32.wrapping_mul(4u32)) == 4u32 && ((x10.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
			let t12 = (x11 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
			t11 = R(core::array::from_fn(|r| vld1q_u32((t12 as *const u32).add(4 * r))));
		} else {
			let mut t13 = Z2;
			if ((x10.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
				let t14 = (x11 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
				let t15 = (8u32.wrapping_mul(4u32) as usize) * 1;
				t13 = ldj_u32(|j| t14.add(j * t15) as *const u8);
			} else {
				let t16: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(480u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))));
				let t17 = ix_on(live, t16);
				t13 = ld_u32(x11 as *const u8, t17, 1);
			}
			t11 = t13;
		}
		let t18 = splat(1u32);
		let t19 = ceq_r(t11, t18);
		let t20 = live & t19;
		if any(&t20) {
			let t21: R<2>;
			if (8u32.wrapping_mul(4u32)) == 4u32 && ((x10.wrapping_mul(8u32).wrapping_add(4u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&t20) {
				let t22 = (x11 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(4u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
				t21 = R(core::array::from_fn(|r| vld1q_u32((t22 as *const u32).add(4 * r))));
			} else {
				let mut t23 = Z2;
				if ((x10.wrapping_mul(8u32).wrapping_add(4u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&t20) {
					let t24 = (x11 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(4u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
					let t25 = (8u32.wrapping_mul(4u32) as usize) * 1;
					t23 = ldj_u32(|j| t24.add(j * t25) as *const u8);
				} else {
					let t26: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(8u32).wrapping_add(4u32).wrapping_mul(4u32).wrapping_add(480u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))));
					let t27 = ix_on(t20, t26);
					t23 = ld_u32(x11 as *const u8, t27, 1);
				}
				t21 = t23;
			}
			let t28 = splat(4294967295u32);
			let t29 = t28 - t21;
			let t30 = splat64(x11.wrapping_add(372usize) as usize as u64);
			let t31 = i574d8ee121029aee(l, lid0, t20, t30, t29);
		}
	}
}

/// `row_blob`.
pub(super) unsafe fn ida429672426cc1f8(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: u32, x2: *const u8, x3: R<2>, x4: u32, x5: &mut [R<2>; 3]) -> R<2> {
	let mut x6: [R<4>; 4] = [Z4; 4];
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x7 = 0u32;
	loop {
		if !(x7 < 4u32) { break; }
		let t0 = splat64(x2 as usize as u64);
		let t1 = splat(x4.wrapping_add(x7));
		let t2 = i1c5ec8f209decd30(l, lid0, live, t0, x3, t1);
		let t3 = (x7 as u64).wrapping_mul(8u64) as usize / 8;
		x6[t3] = bsl_w(live, t2, x6[t3]);
		let t4 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	let t5 = splat64(arg0 as usize as u64);
	let t6 = splat(x1);
	res = i9cc2b9321e4b3c17(l, lid0, live, t5, t6, &mut x6, &mut (*x5));
	return res;
}

/// `wave_filter_count_inner`.
pub(super) unsafe fn ida5527e1fd19266c(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		x13 = ifd1ef3c35fa33406(l, lid0, live, x11, t11, x12, x10, (arg2 as *const u32).read_unaligned(), 5u32, (arg2.wrapping_add(8usize) as *const u32).read_unaligned());
		let t12 = splat(4294967295u32);
		let t13 = ceq_r(x13, t12);
		let t14 = live & t13;
		{
			live = live & !t14;
		}
		if any(&live) {
			let t15 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t16 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t17 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(18u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t18 = ibd9704073a446717(l, lid0, live, arg1, t15, t16, 8u32, (arg2.wrapping_add(12usize) as *const u32).read_unaligned(), (arg2.wrapping_add(8usize) as *const u32).read_unaligned(), t17);
			let t19 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t20 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t21 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t22 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x15 = ie73a3ab2f55d8924(l, lid0, live, arg0, x11, t19, t20, t21, t22, t18.as_ptr(), x12, x10, x13, 5u32);
			let t23 = splat(1342177280u32);
			let t24 = t23 | x15;
			let t25 = splat64(x12 as usize as u64);
			let t26 = splat(3u32);
			let t27 = i3440cf059c1b5924(l, lid0, live, t25, t0, t26);
			let t28 = words2(t27);
			stj_u32(live, t24, |j| (x12 as *mut u8).add(t28[j] as usize * 1));
		}
	}
}

/// `member_kill`.
pub(super) unsafe fn idab68e9c429e9cd7(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1b: *const u8, x1i: u32, x2: R<2>) -> R<2> {
	let mut x3 = [[0u8; 208]; 8];
	let mut x6: u32 = 0;
	let [mut x4, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x1b.wrapping_add(64u64 as usize) as *const u8, t1, 80);
	let t3: R<2> = R(core::array::from_fn(|r| vceqzq_u32(t2[r])));
	let t4 = live & t3;
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u64(x1b.wrapping_add(16u64 as usize) as *const u8, t5, 80);
		let t7 = ix_on(t4, t0);
		let t8 = ld_u64(x1b.wrapping_add(16u64 as usize) as *const u8, t7, 80);
		let t9: R<2>;
		let t10 = bits(&t4);
		if t10.count_ones() <= 2 {
			let t11 = words4(t8);
			let mut t12 = [0u32; 8];
			let mut t13 = t10;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i155e2e3d3c310fd2(l, lid0, splat(u32::MAX), ((t11[8 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8);
				t12[j] = t14;
			}
			t9 = regs2(t12);
		} else {
			t9 = ied1a1717c6a5b3c8(l, lid0, t4, t8);
		}
		let t15 = t9 + x2;
		let t16: R<4>;
		let t17 = bits(&t4);
		if t17.count_ones() <= 2 {
			let t18 = words4(t6);
			let t19 = words2(t15);
			let mut t20 = [0u32; 16];
			let mut t21 = t17;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), ((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j], 1u32);
				t20[j] = vgetq_lane_u32::<0>(t22[0]);
				t20[8 + j] = vgetq_lane_u32::<0>(t22[2]);
			}
			t16 = regs4(t20);
		} else {
			let t23 = splat(1u32);
			t16 = iafb2cfadabd7f763(l, lid0, t4, t6, t15, t23);
		}
		let t24: R<2> = lo(t16);
		res = bsl_r(t4, t24, res);
		live = live & !t4;
	}
	if any(&live) {
		let t25 = ix_on(live, t0);
		let t26 = ld_u64(x1b as *const u8, t25, 80);
		let t27: R<2>;
		let t28 = bits(&live);
		if t28.count_ones() <= 2 {
			let t29 = words4(t26);
			let t30 = words2(x2);
			let mut t31 = [0u32; 8];
			let mut t32 = t28;
			while t32 != 0 {
				let j = t32.trailing_zeros() as usize;
				t32 &= t32 - 1;
				let t33 = i0a4d444644e35857(l, lid0, splat(u32::MAX), ((t29[8 + j] as u64) << 32 | t29[j] as u64) as usize as *const u8, t30[j]);
				t31[j] = if t33 { u32::MAX } else { 0 };
			}
			t27 = regs2(t31);
		} else {
			t27 = ic2cfa652d24348c0(l, lid0, live, t26, x2);
		}
		let t34 = !t27;
		let t35 = live & !t34;
		let mut t36: R<2> = t34;
		if any(&t35) {
			let t37 = ix_on(t35, t0);
			let t38 = ld_u64(x1b as *const u8, t37, 80);
			let t39: R<2>;
			let t40 = bits(&t35);
			if t40.count_ones() <= 2 {
				let t41 = words4(t38);
				let t42 = words2(x2);
				let mut t43 = [0u32; 8];
				let mut t44 = t40;
				while t44 != 0 {
					let j = t44.trailing_zeros() as usize;
					t44 &= t44 - 1;
					let t45 = ifb57c48b9450edad(l, lid0, splat(u32::MAX), ((t41[8 + j] as u64) << 32 | t41[j] as u64) as usize as *const u8, t42[j]);
					t43[j] = t45 as u32;
				}
				t39 = regs2(t43);
			} else {
				t39 = i3cb15ad2945a3dbc(l, lid0, t35, t38, x2);
			}
			let t46 = splat(0i32 as u32);
			let t47: R<2> = R(core::array::from_fn(|r| vcgeq_s32(vreinterpretq_s32_u32(t39[r]), vreinterpretq_s32_u32(t46[r]))));
			t36 = bsl_r(t35, t47, t36);
		}
		let t48 = live & t36;
		{
			let t49 = splat(4294967295u32);
			res = bsl_r(t48, t49, res);
			live = live & !t48;
		}
		if any(&live) {
			let t50 = ix_on(live, t0);
			let t51 = ld_u32(x1b.wrapping_add(52u64 as usize) as *const u8, t50, 80);
			let t52 = ix_on(live, t0);
			let t53 = ld_u64(x1b as *const u8, t52, 80);
			let t54 = ix_on(live, t0);
			let t55 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t54, 80);
			let t56 = ib5b139fb4f22a02d(l, lid0, live, x0, t51, t53, x2, t55);
			let t57 = words2(live);
			for j in 0..8 { if t57[j] != 0 { core::ptr::copy(((t56.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
			x4 = i4e5e18e2fe9aab18(l, lid0, live, x3.as_mut_ptr() as *const u8, 0u32);
			let mut t58 = live;
			loop {
				let t59 = splat(4294967295u32);
				let t60 = cne_r(x4, t59);
				t58 = t58 & t60;
				if !any(&t58) { break; }
				x5 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				x6 = 0u32;
				let mut t61 = t58;
				loop {
					let t62 = ix_on(t61, t0);
					let t63 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t62, 80);
					let t64 = splat(x6);
					let t65 = clt_r(t64, t63);
					let t66 = t65 & x5;
					t61 = t61 & t66;
					if !any(&t61) { break; }
					let t67 = splat(x6);
					let t68 = ie90e66d41d6f32eb(l, lid0, t61, (x3.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize), 0u32, x4, t67);
					let t69 = ix_on(t61, t0);
					let t70 = ld_u64(x1b as *const u8, t69, 80);
					let t71: R<4>;
					let t72 = bits(&t61);
					if t72.count_ones() <= 2 {
						let t73 = words4(t70);
						let t74 = words2(x2);
						let mut t75 = [0u32; 16];
						let mut t76 = t72;
						while t76 != 0 {
							let j = t76.trailing_zeros() as usize;
							t76 &= t76 - 1;
							let t77 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t73[8 + j] as u64) << 32 | t73[j] as u64) as usize as *const u8, t74[j], x6);
							let t78: u64 = t77 as u64;
							t75[j] = t78 as u32;
							t75[8 + j] = (t78 >> 32) as u32;
						}
						t71 = regs4(t75);
					} else {
						let t79 = splat(x6);
						t71 = i1c5ec8f209decd30(l, lid0, t61, t70, x2, t79);
					}
					let t80 = eq64(t68, t71);
					x5 = bsl_r(t61, t80, x5);
					let t81 = t61 & live;
					let t82 = x6;
					x6 = x6.wrapping_add(1u32);
				}
				let t83 = t58 & x5;
				{
					res = bsl_r(t83, x4, res);
					live = live & !t83;
				}
				let t84 = t58 & live;
				x4 = i4e5e18e2fe9aab18(l, lid0, t84, x3.as_mut_ptr() as *const u8, 0u32);
				t58 = t58 & live;
			}
			if any(&live) {
				let t85 = splat(4294967295u32);
				res = bsl_r(live, t85, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `ch_lower_fn`.
pub(super) unsafe fn idadfd8d37cdb6fff(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<2>, x3: R<2>, x4: R<4>, x5: R<4>, x6: R<2>, x7: &mut R<2>, x8: &mut R<2>) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x26: u32 = 0;
	let [mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x25, mut x27, mut x28, mut x29, mut x30, mut x32, mut x33, mut x34] = [Z2; 21];
	let [mut x9, mut x10, mut x11, mut x31] = [Z4; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x9 = i13051206617fb895(l, lid0, live, x0, x6);
	x10 = i01879d3765351561(l, lid0, live, x0, x6);
	let t0 = splat64(a0 as usize as u64);
	let t1 = splat(a1);
	let t2 = splat(5u32);
	x11 = ib22974c45b223b2c(l, lid0, live, t0, t1, x6, t2);
	x12 = icfb3d2082cf714c9(l, lid0, live, x0, x4, x5, x9, x10);
	let t3 = splat(4294967295u32);
	x15 = t3;
	let t4 = iceb4b1819d9a2cd7(l, lid0, live, x0, x1, x2, x3, x4, x5, x6, x12, &mut x13, &mut x14);
	let mut t5 = Z2;
	let t6 = live & t4;
	let t7 = live & !t4;
	if any(&t6) {
		let t8 = splat64(x1 as usize as u64);
		let t9 = i29daff6d4536f9e5(l, lid0, t6, t8, x11, x12, x13, x14, &mut x15);
		t5 = bsl_r(t6, t9, t5);
	}
	{
		t5 = bsl_r(t7, t3, t5);
	}
	x16 = t5;
	let t10 = ceq_r(x16, t3);
	let t11 = live & t10;
	if any(&t11) {
		let t12 = Z2;
		let t13 = ceq_r(x12, t12);
		let mut t14 = Z2;
		let t15 = t11 & t13;
		let t16 = t11 & !t13;
		{
			t14 = bsl_r(t15, t12, t14);
		}
		{
			let t17 = splat(1u32);
			let t18 = x12 - t17;
			t14 = bsl_r(t16, t18, t14);
		}
		let t19: R<2>;
		let t20 = bits(&t11);
		if t20.count_ones() <= 2 {
			let t21 = words4(x11);
			let t22 = words2(t14);
			let mut t23 = [0u32; 8];
			let mut t24 = t20;
			while t24 != 0 {
				let j = t24.trailing_zeros() as usize;
				t24 &= t24 - 1;
				let t25 = i207aba98f9cea33c(l, lid0, splat(u32::MAX), x1, ((t21[8 + j] as u64) << 32 | t21[j] as u64) as i64, t22[j]);
				t23[j] = t25;
			}
			t19 = regs2(t23);
		} else {
			let t26 = splat64(x1 as usize as u64);
			t19 = i0248f7468e0d64f3(l, lid0, t11, t26, x11, t14);
		}
		let t27 = ceq_r(t19, t3);
		let mut t28 = Z2;
		let t29 = t11 & t27;
		let t30 = t11 & !t27;
		{
			let t31 = splat(10u32);
			t28 = bsl_r(t29, t31, t28);
		}
		{
			let t32 = splat(11u32);
			t28 = bsl_r(t30, t32, t28);
		}
		res = bsl_r(t11, t28, res);
		live = live & !t11;
	}
	if any(&live) {
		let t33 = splat(1u32);
		x17 = x12 - t33;
		let t34: R<2>;
		let t35 = bits(&live);
		if t35.count_ones() <= 2 {
			let t36 = words2(x15);
			let mut t37 = [0u32; 8];
			let mut t38 = t35;
			while t38 != 0 {
				let j = t38.trailing_zeros() as usize;
				t38 &= t38 - 1;
				let t39 = i449e511c5ae2966c(l, lid0, splat(u32::MAX), x1, t36[j]);
				t37[j] = if t39 { u32::MAX } else { 0 };
			}
			t34 = regs2(t37);
		} else {
			let t40 = splat64(x1 as usize as u64);
			t34 = ic0c70dc70125ac03(l, lid0, live, t40, x15);
		}
		x18 = t34;
		let t41: R<2>;
		let t42 = bits(&live);
		if t42.count_ones() <= 2 {
			let t43 = words2(x15);
			let mut t44 = [0u32; 8];
			let mut t45 = t42;
			while t45 != 0 {
				let j = t45.trailing_zeros() as usize;
				t45 &= t45 - 1;
				let t46 = if9d3cb6ed03785aa(l, lid0, splat(u32::MAX), x1, t43[j]);
				t44[j] = t46;
			}
			t41 = regs2(t44);
		} else {
			t41 = i4c1cc5e47916e4ac(l, lid0, live, x1, x15);
		}
		x19 = t41;
		x20 = x17;
		x21 = splat(528u32);
		x22 = x17;
		let t47 = Z2;
		let t48 = cne_r(x16, t47);
		let t49 = live & t48;
		{
			let t50 = t33 + x16;
			let t51: R<2>;
			let t52 = bits(&t49);
			if t52.count_ones() <= 2 {
				let t53 = words2(x15);
				let t54 = words2(t50);
				let mut t55 = [0u32; 8];
				let mut t56 = t52;
				while t56 != 0 {
					let j = t56.trailing_zeros() as usize;
					t56 &= t56 - 1;
					let t57 = i23810e1cd5166f70(l, lid0, splat(u32::MAX), x1, t53[j], t54[j]);
					t55[j] = t57;
				}
				t51 = regs2(t55);
			} else {
				let t58 = splat64(x1 as usize as u64);
				t51 = i964e6830cbee7fa4(l, lid0, t49, t58, x15, t50);
			}
			x23 = t51;
			let t59: R<2> = R(core::array::from_fn(|r| vshlq_u32(x23[r], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))));
			let t60 = splat(255u32);
			let t61 = t59 & t60;
			x19 = bsl_r(t49, t61, x19);
			let t62: R<2> = R(core::array::from_fn(|r| vshlq_u32(x23[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
			let t63 = splat(15u32);
			let t64 = t62 & t63;
			x20 = bsl_r(t49, t64, x20);
			let t65: R<2> = R(core::array::from_fn(|r| vshlq_u32(x23[r], vnegq_s32(vdupq_n_s32((20u32 & 31) as i32)))));
			x21 = bsl_r(t49, t65, x21);
			let t66: R<2> = R(core::array::from_fn(|r| vshlq_u32(x23[r], vnegq_s32(vdupq_n_s32((4u32 & 31) as i32)))));
			let t67 = t66 & t63;
			let t68: R<2>;
			let t69 = bits(&t49);
			if t69.count_ones() <= 2 {
				let t70 = words2(t67);
				let t71 = words2(x18);
				let mut t72 = [0u32; 8];
				let mut t73 = t69;
				while t73 != 0 {
					let j = t73.trailing_zeros() as usize;
					t73 &= t73 - 1;
					let t74 = ib913d1ed374064b3(l, lid0, splat(u32::MAX), t70[j], t71[j] != 0);
					t72[j] = t74;
				}
				t68 = regs2(t72);
			} else {
				t68 = if076ab38a54b64c7(l, lid0, t49, t67, x18);
			}
			x22 = bsl_r(t49, t68, x22);
		}
		let t75 = splat(4u32);
		let t76 = t75 * x3;
		let t77 = x2 + t76;
		let t78 = splat(9u32);
		let t79 = words2(t77);
		stj_u32(live, t78, |j| (x1 as *mut u8).add(t79[j] as usize * 1));
		let t80: R<2> = lo(x11);
		let t81 = x3 + t33;
		let t82 = t75 * t81;
		let t83 = x2 + t82;
		let t84 = words2(t83);
		stj_u32(live, t80, |j| (x1 as *mut u8).add(t84[j] as usize * 1));
		let t85 = x20 + t33;
		let t86 = splat(2u32);
		let t87 = x3 + t86;
		let t88 = t75 * t87;
		let t89 = x2 + t88;
		let t90 = words2(t89);
		stj_u32(live, t85, |j| (x1 as *mut u8).add(t90[j] as usize * 1));
		let t91 = splat(3u32);
		let t92 = x3 + t91;
		let t93 = t75 * t92;
		let t94 = x2 + t93;
		let t95 = words2(t94);
		stj_u32(live, x19, |j| (x1 as *mut u8).add(t95[j] as usize * 1));
		let t96: R<2> = lo(x9);
		let t97 = x3 + t75;
		let t98 = t75 * t97;
		let t99 = x2 + t98;
		let t100 = words2(t99);
		stj_u32(live, t96, |j| (x1 as *mut u8).add(t100[j] as usize * 1));
		let t101: R<2> = lo(x10);
		let t102 = x3 + t2;
		let t103 = t75 * t102;
		let t104 = x2 + t103;
		let t105 = words2(t104);
		stj_u32(live, t101, |j| (x1 as *mut u8).add(t105[j] as usize * 1));
		let t106 = splat(6u32);
		let t107 = x3 + t106;
		let t108 = t75 * t107;
		let t109 = x2 + t108;
		let t110 = words2(t109);
		stj_u32(live, t3, |j| (x1 as *mut u8).add(t110[j] as usize * 1));
		let t111 = splat(7u32);
		let t112 = x3 + t111;
		let t113 = t75 * t112;
		let t114 = x2 + t113;
		let t115 = words2(t114);
		stj_u32(live, t47, |j| (x1 as *mut u8).add(t115[j] as usize * 1));
		x24 = t3;
		x25 = t47;
		x26 = 0u32;
		let mut t116 = live;
		loop {
			let t117 = splat(x26);
			let t118 = cle_r(t117, x20);
			t116 = t116 & t118;
			if !any(&t116) { break; }
			let t119 = splat(8u32);
			let t120 = x3 + t119;
			let t121 = splat(4u32.wrapping_mul(x26));
			x27 = t120 + t121;
			let t122 = t75 * x27;
			let t123 = x2 + t122;
			let t124 = words2(t123);
			stj_u32(t116, t47, |j| (x1 as *mut u8).add(t124[j] as usize * 1));
			let t125 = splat(x26);
			let t126 = ceq_r(t125, x20);
			let mut t127 = Z2;
			let t128 = t116 & t126;
			let t129 = t116 & !t126;
			{
				t127 = bsl_r(t128, t3, t127);
			}
			{
				let t130: R<2> = R(core::array::from_fn(|r| vshlq_u32(x21[r], vnegq_s32(vdupq_n_s32((4u32.wrapping_mul(x26) & 31) as i32)))));
				let t131 = splat(15u32);
				let t132 = t130 & t131;
				t127 = bsl_r(t129, t132, t127);
			}
			x28 = t127;
			x29 = t111;
			x30 = t47;
			let t133 = splat64(0i64 as u64);
			x31 = t133;
			let t134 = splat(15u32);
			let t135 = cne_r(x28, t134);
			let t136 = t116 & t135;
			if any(&t136) {
				let t137 = splat(x26);
				let t138 = ceq_r(t137, x20);
				let mut t139 = Z2;
				let t140 = t136 & t138;
				let t141 = t136 & !t138;
				{
					t139 = bsl_r(t140, x22, t139);
				}
				if any(&t141) {
					let t142 = splat(14u32);
					let t143 = ceq_r(x28, t142);
					let mut t144 = Z2;
					let t145 = t141 & t143;
					let t146 = t141 & !t143;
					{
						t144 = bsl_r(t145, x17, t144);
					}
					if any(&t146) {
						let t147: R<2>;
						let t148 = bits(&t146);
						if t148.count_ones() <= 2 {
							let t149 = words2(x28);
							let t150 = words2(x18);
							let mut t151 = [0u32; 8];
							let mut t152 = t148;
							while t152 != 0 {
								let j = t152.trailing_zeros() as usize;
								t152 &= t152 - 1;
								let t153 = ib913d1ed374064b3(l, lid0, splat(u32::MAX), t149[j], t150[j] != 0);
								t151[j] = t153;
							}
							t147 = regs2(t151);
						} else {
							t147 = if076ab38a54b64c7(l, lid0, t146, x28, x18);
						}
						t144 = bsl_r(t146, t147, t144);
					}
					t139 = bsl_r(t141, t144, t139);
				}
				x32 = t139;
				let t154 = splat64(x1 as usize as u64);
				x33 = i71c34491d04b3719(l, lid0, t136, x0, t154, x4, x5, x6, x32);
				let t155 = ceq_r(x33, t3);
				let mut t156 = Z2;
				let t157 = t136 & t155;
				let t158 = t136 & !t155;
				{
					t156 = bsl_r(t157, t47, t156);
				}
				if any(&t158) {
					let t159 = cat_w(lo(x33), Z2);
					let t160 = ic09a6fd44be45b2f(l, lid0, t158, x0, x4, t159, &mut x31);
					t156 = bsl_r(t158, t160, t156);
				}
				x29 = bsl_r(t136, t156, x29);
				let t161 = ceq_r(x33, t3);
				let t162 = t136 & t161;
				{
					x31 = bsl_w(t162, t133, x31);
				}
			}
			let t163 = ceq_r(x29, t33);
			let t164 = t116 & t163;
			if any(&t164) {
				let t165: R<2>;
				let t166 = bits(&t164);
				if t166.count_ones() <= 2 {
					let t167 = words2(x2);
					let t168 = words2(x27);
					let t169 = words4(x31);
					let mut t170 = [0u32; 8];
					let mut t171 = t166;
					while t171 != 0 {
						let j = t171.trailing_zeros() as usize;
						t171 &= t171 - 1;
						let t172 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t167[j], t168[j], ((t169[8 + j] as u64) << 32 | t169[j] as u64) as i64);
						t170[j] = t172;
					}
					t165 = regs2(t170);
				} else {
					t165 = i54bcb1da4862f156(l, lid0, t164, x1, x2, x27, x31);
				}
				x34 = t165;
				let t173 = cne_r(x34, t3);
				let t174 = t164 & t173;
				if any(&t174) {
					x29 = bsl_r(t174, t86, x29);
					let t175 = x34 + t33;
					let t176 = t75 * t175;
					let t177 = x2 + t176;
					let t178 = ix_on(t174, t177);
					let t179 = ld_u32(x1 as *const u8, t178, 1);
					x30 = bsl_r(t174, t179, x30);
				}
				let t180 = t164 & !t173;
				if any(&t180) {
					let t181 = splat(x26);
					let t182 = ceq_r(t181, x20);
					let t183 = t180 & t182;
					if any(&t183) {
						x24 = bsl_r(t183, (*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0], x24);
						let t184 = (*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0] + t33;
						(*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0] = bsl_r(t183, t184, (*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0]);
						let t185: R<2>;
						let t186 = bits(&t183);
						if t186.count_ones() <= 2 {
							let t187 = words2(x24);
							let mut t188 = [0u32; 8];
							let mut t189 = t186;
							while t189 != 0 {
								let j = t189.trailing_zeros() as usize;
								t189 &= t189 - 1;
								let t190 = i1810c14a5cd977f1(l, lid0, splat(u32::MAX), t187[j], 253u32, 0u32);
								t188[j] = t190;
							}
							t185 = regs2(t188);
						} else {
							let t191 = splat(253u32);
							t185 = ice59b9c68fba87dd(l, lid0, t183, x24, t191, 0u32);
						}
						x30 = bsl_r(t183, t185, x30);
					}
					let t192 = t180 & !t182;
					{
						let t193 = splat(11u32);
						res = bsl_r(t192, t193, res);
						live = live & !t192;
					}
				}
			}
			let t194 = t116 & !t163;
			if any(&t194) {
				let t195 = ceq_r(x29, t106);
				let t196 = t194 & t195;
				if any(&t196) {
					let t197 = splat(x26);
					let t198 = cne_r(t197, x20);
					let t199 = t196 & t198;
					{
						let t200 = splat(11u32);
						res = bsl_r(t199, t200, res);
						live = live & !t199;
					}
				}
				let t201 = t194 & !t195;
				if any(&t201) {
					let t202 = ceq_r(x29, t47);
					let t203 = t201 & t202;
					{
						res = bsl_r(t203, t119, res);
						live = live & !t203;
					}
				}
			}
			let t204 = t116 & live;
			if any(&t204) {
				let t205 = ceq_r(x29, t86);
				let t206 = ceq_r(x29, t75);
				let t207 = t205 | t206;
				let t208 = ceq_r(x29, t2);
				let t209 = t207 | t208;
				let t210 = ceq_r(x29, t111);
				let t211 = t209 | t210;
				let t212 = t204 & t211;
				{
					let t213 = splat(1u32.wrapping_shl(x26 as u32));
					let t214 = x25 | t213;
					x25 = bsl_r(t212, t214, x25);
				}
				let t215 = t75 * x27;
				let t216 = x2 + t215;
				let t217 = words2(t216);
				stj_u32(t204, x29, |j| (x1 as *mut u8).add(t217[j] as usize * 1));
				let t218 = x27 + t33;
				let t219 = t75 * t218;
				let t220 = x2 + t219;
				let t221 = words2(t220);
				stj_u32(t204, x30, |j| (x1 as *mut u8).add(t221[j] as usize * 1));
				let t222: R<2> = lo(x31);
				let t223 = x27 + t86;
				let t224 = t75 * t223;
				let t225 = x2 + t224;
				let t226 = words2(t225);
				stj_u32(t204, t222, |j| (x1 as *mut u8).add(t226[j] as usize * 1));
				let t227 = shr64(x31, 32u64 as u32);
				let t228: R<2> = lo(t227);
				let t229 = x27 + t91;
				let t230 = t75 * t229;
				let t231 = x2 + t230;
				let t232 = words2(t231);
				stj_u32(t204, t228, |j| (x1 as *mut u8).add(t232[j] as usize * 1));
			}
			let t233 = t116 & live;
			let t234 = x26;
			x26 = x26.wrapping_add(1u32);
			t116 = t116 & live;
		}
		if any(&live) {
			let t235 = x3 + t106;
			let t236 = t75 * t235;
			let t237 = x2 + t236;
			let t238 = words2(t237);
			stj_u32(live, x24, |j| (x1 as *mut u8).add(t238[j] as usize * 1));
			let t239 = x3 + t111;
			let t240 = t75 * t239;
			let t241 = x2 + t240;
			let t242 = words2(t241);
			stj_u32(live, x25, |j| (x1 as *mut u8).add(t242[j] as usize * 1));
			let t243 = splat(8u32);
			let t244 = x3 + t243;
			let t245 = x20 + t33;
			let t246 = t75 * t245;
			let t247 = t244 + t246;
			(*(core::ptr::addr_of_mut!(*x8) as *mut [R<2>; 1]))[0] = bsl_r(live, t247, (*(core::ptr::addr_of_mut!(*x8) as *mut [R<2>; 1]))[0]);
			res = bsl_r(live, t47, res);
			live = live & !live;
		}
	}
	res
}

/// `enc_rel`.
pub(super) unsafe fn idafac2e6b2f1e769(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut x3: bool = false;
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	if ((x2) == (0u32)) {
		res = 0u32;
		return res;
	}
	x3 = 0i32 != 0;
	x4 = 0u32;
	loop {
		let t0: u32;
		if ((x1) < (8u32)) {
			t0 = x1;
		} else {
			t0 = 8u32;
		}
		if !(x4 < t0) { break; }
		let mut t1: bool = x3;
		if !t1 {
			t1 = ((x0.wrapping_add((48u32.wrapping_add(x4) as u64) as usize) as *const u8).read_unaligned() as u32) == x2;
		}
		x3 = t1;
		let t2 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t3: u32;
	if !(x3) {
		t3 = 2u32;
	} else {
		let t4: u32;
		if (((((x0.wrapping_add(48usize) as *const u8).read_unaligned()) as u32)) == (0u32)) {
			t4 = 1u32;
		} else {
			t4 = 0u32;
		}
		t3 = t4;
	}
	res = t3;
	return res;
}

