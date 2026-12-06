//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `po_price`.
pub(super) unsafe fn if8c06f87c11ea759(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<4>) -> [[u8; 48]; 8] {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x4 = [[0u8; 48]; 8];
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x11, mut x12, mut x13, mut x15] = [Z2; 9];
	let [mut x10, mut x14, mut x16, mut x17] = [Z4; 4];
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
	x5 = i5109f06bb624f2fe(l, lid0, live, x0, x1b, x1i, x2);
	x8 = i2eee3238b314fffd(l, lid0, live, x0, x1b, x1i, x2, x3, &mut x6);
	let t10 = iota(x1i);
	let t11 = ix_on(live, t10);
	let t12 = ld_u64(x1b.wrapping_add(16u64 as usize) as *const u8, t11, 64);
	let t13 = ix_on(live, t10);
	let t14 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t13, 64);
	let t15 = splat(1448u32);
	let t16 = t14 + t15;
	let t17 = splat(4u32);
	let t18 = t17 * x2;
	let t19 = t16 + t18;
	let t20: R<2> = lo(t19);
	let t21 = t12 + cat_w(t20, Z2);
	let t22 = lda_u32(t21, live);
	x9 = ceq_r(t22, x8);
	let t23 = ix_on(live, t10);
	let t24 = ld_u64(x1b.wrapping_add(16u64 as usize) as *const u8, t23, 64);
	let t25 = ix_on(live, t10);
	let t26 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t25, 64);
	let t27 = splat(936u32);
	let t28 = t26 + t27;
	let t29 = splat(8u32);
	let t30 = t29 * x2;
	let t31 = t28 + t30;
	let t32: R<2> = lo(t31);
	let t33 = t24 + cat_w(t32, Z2);
	x10 = lda_u64(t33, live);
	let t34 = i236591244c9e4f27(l, lid0, live, x0, x1b, x1i, x2);
	let t35 = !t34;
	let t36 = live & t35;
	let mut t37: R<2> = t35;
	if any(&t36) {
		let t38 = ix_on(t36, t10);
		let t39 = ld_u64(x1b as *const u8, t38, 64);
		let t40 = i62aaaba0c328132a(l, lid0, t36, x0, x1b, x1i, x2);
		let t41: R<2>;
		let t42 = bits(&t36);
		if t42.count_ones() <= 2 {
			let t43 = words4(t39);
			let t44 = words4(t40);
			let mut t45 = [0u32; 8];
			let mut t46 = t42;
			while t46 != 0 {
				let j = t46.trailing_zeros() as usize;
				t46 &= t46 - 1;
				let t47 = icbed154f2bface7a(l, lid0, splat(u32::MAX), ((t43[8 + j] as u64) << 32 | t43[j] as u64) as usize as *const u8, ((t44[8 + j] as u64) << 32 | t44[j] as u64) as i64);
				t45[j] = if t47 { u32::MAX } else { 0 };
			}
			t41 = regs2(t45);
		} else {
			t41 = i8b09ae887d7f6382(l, lid0, t36, t39, t40);
		}
		t37 = bsl_r(t36, t41, t37);
	}
	let t48 = live & t37;
	if any(&t48) {
		let t49 = splat(1u32);
		let t50 = words2(t1);
		stj_u32(t48, t49, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *mut u8).add(t50[j] as usize * 48));
		let mut t51 = Z4;
		let t52 = t48 & x9;
		let t53 = t48 & !x9;
		{
			let t54 = lt64(x10, splat64(65536u64));
			let mut t55 = Z4;
			let t56 = t52 & t54;
			let t57 = t52 & !t54;
			{
				t55 = bsl_w(t56, x10, t55);
			}
			{
				let t58 = splat64(65536u64);
				t55 = bsl_w(t57, t58, t55);
			}
			t51 = bsl_w(t52, t55, t51);
		}
		{
			let t59 = splat64(65536u64);
			t51 = bsl_w(t53, t59, t51);
		}
		let t60 = words2(t1);
		stj_u64(t48, t51, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t60[j] as usize * 48));
		let mut t61 = Z2;
		let t62 = t48 & x9;
		let t63 = t48 & !x9;
		{
			let t64 = splat(7u32);
			t61 = bsl_r(t62, t64, t61);
		}
		{
			let t65 = splat(5u32);
			t61 = bsl_r(t63, t65, t61);
		}
		let t66 = splat(128u32);
		let t67 = t61 | t66;
		let t68 = words2(t1);
		stj_u32(t48, t67, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t68[j] as usize * 48));
		let t69 = ix_on(t48, t1);
		let t70 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t69, 48);
		let t71 = words2(t1);
		stj_u64(t48, t70, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t71[j] as usize * 48));
		let t72 = words2(t48);
		for j in 0..8 { if t72[j] != 0 { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *const [u8; 48]).read_unaligned(); } }
		live = live & !t48;
	}
	if any(&live) {
		let t73 = icf7f0c7db758ab1b(l, lid0, live, x0, x1b, x1i, x2, &mut x11, &mut x12);
		let t74 = splat(4294967295u32);
		let t75 = ceq_r(t73, t74);
		let t76 = live & t75;
		let mut t77: R<2> = t75;
		if any(&t76) {
			let t78 = ix_on(t76, t10);
			let t79 = ld_u64(x1b as *const u8, t78, 64);
			let t80 = i384c813e73049926(l, lid0, t76, x0, x1b, x1i, x2);
			let t81 = i5109f06bb624f2fe(l, lid0, t76, x0, x1b, x1i, x2);
			let t82: R<2>;
			let t83 = bits(&t76);
			if t83.count_ones() <= 2 {
				let t84 = words4(t79);
				let t85 = words4(t80);
				let t86 = words2(t81);
				let mut t87 = [0u32; 8];
				let mut t88 = t83;
				while t88 != 0 {
					let j = t88.trailing_zeros() as usize;
					t88 &= t88 - 1;
					let t89 = i0eb8d705886288cd(l, lid0, splat(u32::MAX), ((t84[8 + j] as u64) << 32 | t84[j] as u64) as usize as *const u8, ((t85[8 + j] as u64) << 32 | t85[j] as u64) as i64, t86[j]);
					t87[j] = t89;
				}
				t82 = regs2(t87);
			} else {
				t82 = iec951196566f6949(l, lid0, t76, t79, t80, t81);
			}
			let t90 = cne_r(t82, t74);
			t77 = bsl_r(t76, t90, t77);
		}
		let t91 = live & t77;
		{
			let t92 = words2(t91);
			for j in 0..8 { if t92[j] != 0 { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *const [u8; 48]).read_unaligned(); } }
			live = live & !t91;
		}
		if any(&live) {
			let t93 = cne_r(x12, t74);
			let mut t94 = Z2;
			let t95 = live & t93;
			let t96 = live & !t93;
			{
				t94 = bsl_r(t95, x12, t94);
			}
			{
				t94 = bsl_r(t96, x11, t94);
			}
			x13 = t94;
			x14 = ic6fe18415dee801c(l, lid0, live, x5, x8, &mut x7);
			let t97 = splat(1u32);
			let t98 = words2(t1);
			stj_u32(live, t97, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *mut u8).add(t98[j] as usize * 48));
			let t99: R<4>;
			let t100 = bits(&live);
			if t100.count_ones() <= 2 {
				let t101 = words2(x13);
				let mut t102 = [0u32; 16];
				let mut t103 = t100;
				while t103 != 0 {
					let j = t103.trailing_zeros() as usize;
					t103 &= t103 - 1;
					let t104 = id2b0f0572c80bbc6(l, lid0, splat(u32::MAX), a0, t101[j], 0u64, 0u32);
					t102[j] = vgetq_lane_u32::<0>(t104[0]);
					t102[8 + j] = vgetq_lane_u32::<0>(t104[2]);
				}
				t99 = regs4(t102);
			} else {
				t99 = i977548d325894b7d(l, lid0, live, a0, x13, t0, t7);
			}
			let t105 = words2(t1);
			stj_u64(live, t99, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t105[j] as usize * 48));
			let t106: R<4>;
			let t107 = bits(&live);
			if t107.count_ones() <= 2 {
				let t108 = words2(x13);
				let t109 = words4(x14);
				let t110 = words2(x7);
				let mut t111 = [0u32; 16];
				let mut t112 = t107;
				while t112 != 0 {
					let j = t112.trailing_zeros() as usize;
					t112 &= t112 - 1;
					let t113: *const u8 = ((x4.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48));
					let t114 = ic77589f597a598e5(l, lid0, a0, t108[j], (t109[8 + j] as u64) << 32 | t109[j] as u64, t110[j], t113);
					t111[j] = vgetq_lane_u32::<0>(t114[0]);
					t111[8 + j] = vgetq_lane_u32::<0>(t114[2]);
				}
				t106 = regs4(t111);
			} else {
				t106 = if00dbc03412af296(l, lid0, live, a0, x13, x14, x7, (x4.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize), 0u32);
			}
			let t115 = words2(t1);
			stj_u64(live, t106, |j| ((x4.as_mut_ptr() as *const u8) as *mut u8).add(t115[j] as usize * 48));
			let t116 = i236591244c9e4f27(l, lid0, live, x0, x1b, x1i, x2);
			let t117 = !t116;
			let t118 = live & t117;
			if any(&t118) {
				let t119 = splat64(65536u64);
				let t120 = words2(t1);
				stj_u64(t118, t119, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t120[j] as usize * 48));
				let t121 = splat(5u32);
				let t122 = words2(t1);
				stj_u32(t118, t121, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t122[j] as usize * 48));
				let t123 = t118 & x9;
				{
					let t124 = lt64(x10, splat64(65536u64));
					let mut t125 = Z4;
					let t126 = t123 & t124;
					let t127 = t123 & !t124;
					{
						t125 = bsl_w(t126, x10, t125);
					}
					{
						t125 = bsl_w(t127, t119, t125);
					}
					let t128 = words2(t1);
					stj_u64(t123, t125, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t128[j] as usize * 48));
					let t129 = splat(7u32);
					let t130 = words2(t1);
					stj_u32(t123, t129, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t130[j] as usize * 48));
				}
				let t131 = ix_on(t118, t1);
				let t132 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t131, 48);
				let t133 = splat(128u32);
				let t134 = t132 | t133;
				let t135 = words2(t1);
				stj_u32(t118, t134, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t135[j] as usize * 48));
				let t136 = ix_on(t118, t1);
				let t137 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t136, 48);
				let t138 = words2(t1);
				stj_u64(t118, t137, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t138[j] as usize * 48));
				let t139 = words2(t118);
				for j in 0..8 { if t139[j] != 0 { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *const [u8; 48]).read_unaligned(); } }
				live = live & !t118;
			}
			if any(&live) {
				let t140 = ix_on(live, t1);
				let t141 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t140, 48);
				x16 = ie9407a8756bcece2(l, lid0, live, x0, x1b, x1i, x2, x13, x8, t141, &mut x15);
				let mut t142 = Z4;
				let t143 = live & x9;
				let t144 = live & !x9;
				{
					t142 = bsl_w(t143, x10, t142);
				}
				{
					t142 = bsl_w(t144, x16, t142);
				}
				let t145 = words2(t1);
				stj_u64(live, t142, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t145[j] as usize * 48));
				let mut t146 = Z2;
				let t147 = live & x9;
				let t148 = live & !x9;
				{
					let t149 = splat(7u32);
					t146 = bsl_r(t147, t149, t146);
				}
				{
					t146 = bsl_r(t148, x15, t146);
				}
				let t150 = words2(t1);
				stj_u32(live, t146, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t150[j] as usize * 48));
				let t151 = cne_r(x6, t7);
				let t152 = live & t151;
				if any(&t152) {
					let t153 = ix_on(t152, t1);
					let t154 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t153, 48);
					let t155 = lt64(splat64(65536u64), t154);
					let t156 = t152 & t155;
					{
						let t157 = splat64(65536u64);
						let t158 = words2(t1);
						stj_u64(t156, t157, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t158[j] as usize * 48));
					}
					let t159 = ix_on(t152, t1);
					let t160 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t159, 48);
					let t161 = splat(128u32);
					let t162 = t160 | t161;
					let t163 = words2(t1);
					stj_u32(t152, t162, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t163[j] as usize * 48));
				}
				let t164 = ix_on(live, t1);
				let t165 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t164, 48);
				let t166 = words2(t1);
				stj_u64(live, t165, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t166[j] as usize * 48));
				let t167 = cne_r(x6, t7);
				let mut t168 = Z4;
				let t169 = live & t167;
				let t170 = live & !t167;
				{
					let t171 = splat64(18446744073709551615u64);
					t168 = bsl_w(t169, t171, t168);
				}
				if any(&t170) {
					let t172 = i3a5f590f213f51a1(l, lid0, t170, x0, x1b, x1i, x2, x3, x16);
					t168 = bsl_w(t170, t172, t168);
				}
				x17 = t168;
				let t173 = ne64(x17, splat64(18446744073709551615u64));
				let t174 = live & t173;
				{
					let t175 = words2(t1);
					stj_u64(t174, x17, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t175[j] as usize * 48));
				}
				let t176 = words2(live);
				for j in 0..8 { if t176[j] != 0 { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *const [u8; 48]).read_unaligned(); } }
				live = live & !live;
			}
		}
	}
	res
}

/// `tot_b`.
#[inline]
pub(super) unsafe fn if8cd1d344a5c367a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> u32 {
    let a0: u32 = (x0.wrapping_add(48usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = a0.wrapping_add(2u32.wrapping_mul(x1).wrapping_add(x2).wrapping_mul(128u32));
	return res;
}

/// `i128_min`.
#[inline]
pub(super) unsafe fn if8cf5903955962d1(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> [[u8; 16]; 8] {
	let mut live = k;
	let mut res: [[u8; 16]; 8] = [[0u8; 16]; 8];
	let t0 = id9ca17cde85251c6(l, lid0, live, x1b, x1i, x0b, x0i);
	let t1 = i9a4372d8cb3d8956(l, lid0, live, t0, x1b, x1i, x0b, x0i);
	for j in 0..8 { { res[j] = (((t1.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `delta_runs_cap`.
pub(super) unsafe fn if90636a8eaa64427(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u64) -> u32 {
	let mut x2: u32 = 0;
	let mut x3: u64 = 0;
	let mut x4: u64 = 0;
	let mut x5: u64 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add(344usize) as *const u32).read_unaligned();
	x3 = 0u64;
	x4 = x1;
	loop {
		if !(x3 < x4) { break; }
		x5 = x3.wrapping_add(x4.wrapping_sub(x3).wrapping_add(1u64).checked_div(2u64).unwrap_or(0));
		let t0 = if4bac6e5356afdfa(l, lid0, live, x0, x2, x5);
		if (((320u64).wrapping_add((t0).wrapping_sub(320u64))) <= (x1)) {
			x3 = x5;
		} else {
			x4 = x5.wrapping_sub(1u64);
		}
	}
	res = x3 as u32;
	return res;
}

/// `rr_view`.
pub(super) unsafe fn if90ce4306912dfb4(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u64, x2: *const u8) {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x3 = (x0.wrapping_add(36usize) as *const u8).read_unaligned() as u32;
	x4 = (x0.wrapping_add(37usize) as *const u8).read_unaligned() as u32;
	x5 = (x0.wrapping_add(38usize) as *const u8).read_unaligned() as u32;
	x6 = ((x3 | x4.wrapping_shl(4u32 as u32)) | x5.wrapping_shl(8u32 as u32)) | ((x0.wrapping_add(10usize) as *const u8).read_unaligned() as u32).wrapping_shl(12u32 as u32);
	x7 = 0u32;
	loop {
		if !(x7 < 4u32) { break; }
		x6 = x6 | ((x0.wrapping_add((32u32.wrapping_add(x7) as u64) as usize) as *const u8).read_unaligned() as u32).wrapping_shl(16u32.wrapping_add(4u32.wrapping_mul(x7)) as u32);
		let t0 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	x8 = i020a41f1fc91f3cf(l, lid0, live, x0, 84u64);
	x9 = 0u32;
	loop {
		if !(x9 < 34u32) { break; }
		(x2.wrapping_add((x9 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(0u32);
		let t1 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	let t2 = i020a41f1fc91f3cf(l, lid0, live, x0, 24u64);
	(x2.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t2);
	(x2.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(16u32);
	(x2.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x6);
	let t3 = i020a41f1fc91f3cf(l, lid0, live, x0, 44u64);
	(x2.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t3);
	(x2.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
	(x2.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32.wrapping_add(x3));
	(x2.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32.wrapping_add(x3).wrapping_add(x4));
	(x2.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32.wrapping_add(x3).wrapping_add(x4).wrapping_add(x5));
	let t4 = i020a41f1fc91f3cf(l, lid0, live, x0, 40u64);
	(x2.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t4);
	x10 = 0u32;
	loop {
		if !(x10 < 8u32) { break; }
		let t5 = i020a41f1fc91f3cf(l, lid0, live, x0, 48u32.wrapping_add(4u32.wrapping_mul(x10)) as u64);
		(x2.wrapping_add((11u32.wrapping_add(x10) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t5);
		let t6 = x10;
		x10 = x10.wrapping_add(1u32);
	}
	(x2.wrapping_add(19u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(255u32);
	(x2.wrapping_add(20u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(14641u32);
	let t7 = i020a41f1fc91f3cf(l, lid0, live, x0, 16u64);
	(x2.wrapping_add(23u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t7);
	let t8 = i020a41f1fc91f3cf(l, lid0, live, x0, 80u64);
	(x2.wrapping_add(24u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t8);
	let t9 = i020a41f1fc91f3cf(l, lid0, live, x0, 12u64);
	(x2.wrapping_add(25u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t9.wrapping_add(1u32));
	let t10: u32;
	if ((x1) > (((x8) as u64))) {
		t10 = x8.wrapping_add(7u32).checked_div(8u32).unwrap_or(0).wrapping_mul(8u32);
	} else {
		t10 = 0u32;
	}
	(x2.wrapping_add(30u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t10);
}

/// `phase_stats`.
pub(super) unsafe fn if93e2e75e4a8051e(l: &Launch, lid0: u32, x0: *const u8, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: u32, x4: u32, x5: u32, arg8_x6: *const u8) {
	let [mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x15] = [Z2; 7];
	let [mut x13, mut x14, mut x16] = [Z4; 3];
	let mut live = splat(u32::MAX);
	let t0 = Z2;
	x7 = t0;
	x8 = splat(x3);
	let mut t1 = live;
	loop {
		let t2 = bits(&t1);
		if t2.count_ones() <= 2 {
			let mut t3 = t2;
			while t3 != 0 {
				let j = t3.trailing_zeros() as usize;
				t3 &= t3 - 1;
				let t4 = words2(x7);
				let mut x7_j: u32 = t4[j];
				let t5 = words2(x8);
				let mut x8_j: u32 = t5[j];
				loop {
					if !(x8_j >= ((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(120)) as usize as u64) as u64).wrapping_add(12u64).wrapping_add((x7_j as u64).wrapping_mul(4u64)) as *const u32).read_unaligned().wrapping_mul(((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(120)) as usize as u64) as u64).wrapping_add(24u64).wrapping_add((x7_j as u64).wrapping_mul(4u64)) as *const u32).read_unaligned())) { break; }
					x8_j = x8_j.wrapping_sub(((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(120)) as usize as u64) as u64).wrapping_add(12u64).wrapping_add((x7_j as u64).wrapping_mul(4u64)) as *const u32).read_unaligned().wrapping_mul(((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(120)) as usize as u64) as u64).wrapping_add(24u64).wrapping_add((x7_j as u64).wrapping_mul(4u64)) as *const u32).read_unaligned()));
					let t6 = x7_j;
					x7_j = x7_j.wrapping_add(1u32);
				}
				let mut t7 = words2(x7);
				t7[j] = x7_j as u32;
				x7 = regs2(t7);
				let mut t8 = words2(x8);
				t8[j] = x8_j as u32;
				x8 = regs2(t8);
			}
			break;
		}
		let t9 = iota(x2i);
		let t10: R<2> = R(core::array::from_fn(|r| vmulq_u32(t9[r], vdupq_n_u32(120))));
		let t11: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t9[r], vdupq_n_u32(120))));
		let t12 = cat_w(lo(t10), lo(t11));
		let t13 = splat64(x2b.wrapping_add(12u64 as usize) as usize as u64) + t12;
		let t14 = cat_w(lo(t13), hi(t13));
		let t15: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x7[r])));
		let t16: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x7[r])));
		let t17 = cat_w(t15, t16);
		let t18 = t14 + t17;
		let t19 = lda_u32(t18, t1);
		let t20: R<2> = R(core::array::from_fn(|r| vmulq_u32(t9[r], vdupq_n_u32(120))));
		let t21: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t9[r], vdupq_n_u32(120))));
		let t22 = cat_w(lo(t20), lo(t21));
		let t23 = splat64(x2b.wrapping_add(24u64 as usize) as usize as u64) + t22;
		let t24 = cat_w(lo(t23), hi(t23));
		let t25: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x7[r])));
		let t26: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x7[r])));
		let t27 = cat_w(t25, t26);
		let t28 = t24 + t27;
		let t29 = lda_u32(t28, t1);
		let t30 = t19 * t29;
		let t31 = cge_r(x8, t30);
		t1 = t1 & t31;
		if !any(&t1) { break; }
		let t32: R<2> = R(core::array::from_fn(|r| vmulq_u32(t9[r], vdupq_n_u32(120))));
		let t33: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t9[r], vdupq_n_u32(120))));
		let t34 = cat_w(lo(t32), lo(t33));
		let t35 = splat64(x2b.wrapping_add(12u64 as usize) as usize as u64) + t34;
		let t36 = cat_w(lo(t35), hi(t35));
		let t37: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x7[r])));
		let t38: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x7[r])));
		let t39 = cat_w(t37, t38);
		let t40 = t36 + t39;
		let t41 = lda_u32(t40, t1);
		let t42: R<2> = R(core::array::from_fn(|r| vmulq_u32(t9[r], vdupq_n_u32(120))));
		let t43: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t9[r], vdupq_n_u32(120))));
		let t44 = cat_w(lo(t42), lo(t43));
		let t45 = splat64(x2b.wrapping_add(24u64 as usize) as usize as u64) + t44;
		let t46 = cat_w(lo(t45), hi(t45));
		let t47: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x7[r])));
		let t48: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x7[r])));
		let t49 = cat_w(t47, t48);
		let t50 = t46 + t49;
		let t51 = lda_u32(t50, t1);
		let t52 = t41 * t51;
		let t53 = x8 - t52;
		x8 = bsl_r(t1, t53, x8);
		let t54 = x7;
		x7 = x7 - t1;
	}
	let t55 = iota(x2i);
	let t56: R<2> = R(core::array::from_fn(|r| vmulq_u32(t55[r], vdupq_n_u32(120))));
	let t57: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t55[r], vdupq_n_u32(120))));
	let t58 = cat_w(lo(t56), lo(t57));
	let t59 = splat64(x2b.wrapping_add(24u64 as usize) as usize as u64) + t58;
	let t60 = cat_w(lo(t59), hi(t59));
	let t61: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x7[r])));
	let t62: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x7[r])));
	let t63 = cat_w(t61, t62);
	let t64 = t60 + t63;
	let t65 = lda_u32(t64, splat(u32::MAX));
	let mut t66x = [0u32; 8];
	let mut t66y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t66x.as_mut_ptr().add(4 * r), x8[r]); vst1q_u32(t66y.as_mut_ptr().add(4 * r), t65[r]); }
	for j in 0..8 { t66x[j] = (t66x[j] as u32).checked_div(t66y[j] as u32).unwrap_or(0) as u32; }
	x9 = R([vld1q_u32(t66x.as_ptr().add(0)), vld1q_u32(t66x.as_ptr().add(4))]);
	let t67: R<2> = R(core::array::from_fn(|r| vmulq_u32(t55[r], vdupq_n_u32(120))));
	let t68: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t55[r], vdupq_n_u32(120))));
	let t69 = cat_w(lo(t67), lo(t68));
	let t70 = splat64(x2b.wrapping_add(24u64 as usize) as usize as u64) + t69;
	let t71 = cat_w(lo(t70), hi(t70));
	let t72: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x7[r])));
	let t73: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x7[r])));
	let t74 = cat_w(t72, t73);
	let t75 = t71 + t74;
	let t76 = lda_u32(t75, splat(u32::MAX));
	let mut t77x = [0u32; 8];
	let mut t77y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t77x.as_mut_ptr().add(4 * r), x8[r]); vst1q_u32(t77y.as_mut_ptr().add(4 * r), t76[r]); }
	for j in 0..8 { t77x[j] = (t77x[j] as u32).checked_rem(t77y[j] as u32).unwrap_or(0) as u32; }
	x10 = R([vld1q_u32(t77x.as_ptr().add(0)), vld1q_u32(t77x.as_ptr().add(4))]);
	let t78 = ceq_r(x7, t0);
	let mut t79 = Z2;
	let t80 = !t78;
	if any(&t78) {
		let t81: R<2>;
		let t82 = bits(&t78);
		if t82.count_ones() <= 2 {
			let mut t83 = [0u32; 8];
			let mut t84 = t82;
			while t84 != 0 {
				let j = t84.trailing_zeros() as usize;
				t84 &= t84 - 1;
				let t85: *const u8 = (x2b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(120));
				let t86 = id0f7700759e2e227(l, lid0, splat(u32::MAX), t85);
				t83[j] = t86;
			}
			t81 = regs2(t83);
		} else {
			t81 = icda1be88ed5ea6a8(l, lid0, t78, x2b.wrapping_add(40u64 as usize), x2i);
		}
		t79 = bsl_r(t78, t81, t79);
	}
	if any(&t80) {
		let t87: R<2> = R(core::array::from_fn(|r| vmulq_u32(t55[r], vdupq_n_u32(120))));
		let t88: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t55[r], vdupq_n_u32(120))));
		let t89 = cat_w(lo(t87), lo(t88));
		let t90 = splat64(x2b as usize as u64) + t89;
		let t91 = cat_w(lo(t90), hi(t90));
		let t92: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x7[r])));
		let t93: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x7[r])));
		let t94 = cat_w(t92, t93);
		let t95 = t91 + t94;
		let t96 = lda_u32(t95, t80);
		let t97: R<2>;
		let t98 = bits(&t80);
		if t98.count_ones() <= 2 {
			let t99 = words2(t96);
			let mut t100 = [0u32; 8];
			let mut t101 = t98;
			while t101 != 0 {
				let j = t101.trailing_zeros() as usize;
				t101 &= t101 - 1;
				let t102 = iab27b13fd62717fc(l, lid0, splat(u32::MAX), x0, t99[j]);
				t100[j] = t102;
			}
			t97 = regs2(t100);
		} else {
			let t103 = splat64(x0 as usize as u64);
			t97 = if7097fcf22841b78(l, lid0, t80, t103, t96);
		}
		t79 = bsl_r(t80, t97, t79);
	}
	x11 = t79;
	let t104 = splat(1u32);
	let t105 = x10 + t104;
	let t106 = splat(1024u32);
	let t107 = t105 * t106;
	let t108 = clt_r(t107, x11);
	let mut t109 = Z2;
	let t110 = !t108;
	{
		let t111 = x10 + t104;
		let t112 = t111 * t106;
		t109 = bsl_r(t108, t112, t109);
	}
	{
		t109 = bsl_r(t110, x11, t109);
	}
	x12 = t109;
	x13 = splat64(9223372036854775807i64 as u64);
	x14 = splat64((-9223372036854775807i64).wrapping_sub(1i64) as u64);
	let t113 = x10 * t106;
	let t114 = iota(x4);
	x15 = t113 + t114;
	let mut t115 = live;
	loop {
		let t116 = clt_r(x15, x12);
		t115 = t115 & t116;
		if !any(&t115) { break; }
		let t117 = ceq_r(x7, t0);
		let mut t118 = Z4;
		let t119 = t115 & t117;
		let t120 = t115 & !t117;
		if any(&t119) {
			let t121 = i5de75ca0f8423b10(l, lid0, t119, x2b.wrapping_add(40u64 as usize), x2i, x15, x9);
			t118 = bsl_w(t119, t121, t118);
		}
		if any(&t120) {
			let t122: R<2> = R(core::array::from_fn(|r| vmulq_u32(t55[r], vdupq_n_u32(120))));
			let t123: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t55[r], vdupq_n_u32(120))));
			let t124 = cat_w(lo(t122), lo(t123));
			let t125 = splat64(x2b as usize as u64) + t124;
			let t126 = cat_w(lo(t125), hi(t125));
			let t127: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x7[r])));
			let t128: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x7[r])));
			let t129 = cat_w(t127, t128);
			let t130 = t126 + t129;
			let t131 = lda_u32(t130, t120);
			let t132: R<4>;
			let t133 = bits(&t120);
			if t133.count_ones() <= 2 {
				let t134 = words2(t131);
				let t135 = words2(x15);
				let t136 = words2(x9);
				let mut t137 = [0u32; 16];
				let mut t138 = t133;
				while t138 != 0 {
					let j = t138.trailing_zeros() as usize;
					t138 &= t138 - 1;
					let t139 = i2a7d88ba22bba310(l, lid0, splat(u32::MAX), x0, t134[j], t135[j], t136[j]);
					t137[j] = vgetq_lane_u32::<0>(t139[0]);
					t137[8 + j] = vgetq_lane_u32::<0>(t139[2]);
				}
				t132 = regs4(t137);
			} else {
				let t140 = splat64(x0 as usize as u64);
				t132 = i947fcedc5fa78b41(l, lid0, t120, t140, t131, x15, x9);
			}
			t118 = bsl_w(t120, t132, t118);
		}
		x16 = t118;
		let t141 = lt64s(x16, x13);
		let mut t142 = Z4;
		let t143 = t115 & t141;
		let t144 = t115 & !t141;
		{
			t142 = bsl_w(t143, x16, t142);
		}
		{
			t142 = bsl_w(t144, x13, t142);
		}
		x13 = bsl_w(t115, t142, x13);
		let t145 = lt64s(x14, x16);
		let mut t146 = Z4;
		let t147 = t115 & t145;
		let t148 = t115 & !t145;
		{
			t146 = bsl_w(t147, x16, t146);
		}
		{
			t146 = bsl_w(t148, x14, t146);
		}
		x14 = bsl_w(t115, t146, x14);
		let t149 = t115 & live;
		let t150 = splat(x5);
		x15 = x15 + t150;
	}
	x13 = i24871e9c6b1eb006(l, lid0, 1u32, x13, x4, x5, arg8_x6);
	x14 = i24871e9c6b1eb006(l, lid0, 2u32, x14, x4, x5, arg8_x6);
	if (((x4) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 7))) {
		return;
	} else {
		let t151 = cne_r(t114, t0);
		let t152 = live & t151;
		{
			live = live & !t152;
		}
		if any(&live) {
			let t153 = iota(x1i);
			let t154 = ix_on(live, t153);
			let t155 = ld_u64(x1b as *const u8, t154, 104);
			let t156 = ix_on(live, t153);
			let t157 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t156, 104);
			let t158 = splat(16u32.wrapping_mul(x3));
			let t159 = t157 + t158;
			let t160: R<2> = lo(t159);
			let t161 = t155 + cat_w(t160, Z2);
			sta_u64(t161, live, x13);
			let t162 = ix_on(live, t153);
			let t163 = ld_u64(x1b as *const u8, t162, 104);
			let t164 = ix_on(live, t153);
			let t165 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t164, 104);
			let t166 = splat(16u32.wrapping_mul(x3));
			let t167 = t165 + t166;
			let t168 = splat(8u32);
			let t169 = t167 + t168;
			let t170: R<2> = lo(t169);
			let t171 = t163 + cat_w(t170, Z2);
			sta_u64(t171, live, x14);
		}
	}
}

/// `wv_hole`.
pub(super) unsafe fn if95e4e6dd2e959f3(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x2 = if736152a29a6eb13(l, lid0, live, x0);
	x3 = i42df9b8a8d868343(l, lid0, live, x0, x1, 0u32);
	x4 = 0u32;
	loop {
		if !(x4 < x2) { break; }
		let t0: u32;
		if ((x4) == (0u32)) {
			t0 = 4294967295u32;
		} else {
			t0 = 0u32;
		}
		(x0.wrapping_add((x3.wrapping_add(4u32.wrapping_mul(x4)) as u64) as usize) as *mut u32).write_unaligned(t0);
		let t1 = x4;
		x4 = x4.wrapping_add(1u32);
	}
}

/// `wv_xvalue`.
pub(super) unsafe fn if963438c5b04bab9(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> R<4> {
    let a0: *const u8 = (x0.wrapping_add(40usize).wrapping_add(24usize) as *const *const u8).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(24usize) as *const *const u8).read_unaligned();
    let a2: u32 = (x0.wrapping_add(32usize) as *const u32).read_unaligned();
    let a3: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a4: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
    let a5: *const u8 = (x0 as *const *const u8).read_unaligned();
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10] = [Z2; 9];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat(255u32);
	x2 = x1 & t0;
	let t1: R<2> = R(core::array::from_fn(|r| vshlq_u32(x1[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
	x3 = t1 & t0;
	let t2: R<2> = R(core::array::from_fn(|r| vshlq_u32(x1[r], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))));
	let t3 = t2 & t0;
	let t4 = splat(253u32);
	let t5 = ceq_r(t3, t4);
	let t6 = live & t5;
	if any(&t6) {
		let t7 = splat(4u32);
		let t8 = t7 + x2;
		let t9: R<2>;
		let t10 = bits(&t6);
		if t10.count_ones() <= 2 {
			let t11 = words2(t8);
			let mut t12 = [0u32; 8];
			let mut t13 = t10;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), a1, a2, t11[j]);
				t12[j] = t14;
			}
			t9 = regs2(t12);
		} else {
			let t15 = splat64(a1 as usize as u64);
			let t16 = splat(a2);
			t9 = i3440cf059c1b5924(l, lid0, t6, t15, t16, t8);
		}
		let t17 = ix_on(t6, t9);
		let t18 = ld_u32(a1 as *const u8, t17, 1);
		let t19: R<4>;
		let t20 = bits(&t6);
		if t20.count_ones() <= 2 {
			let t21 = words2(t18);
			let mut t22 = [0u32; 16];
			let mut t23 = t20;
			while t23 != 0 {
				let j = t23.trailing_zeros() as usize;
				t23 &= t23 - 1;
				let t24 = ida16f58f53057246(l, lid0, splat(u32::MAX), a0, t21[j]);
				let t25: u64 = t24 as u64;
				t22[j] = t25 as u32;
				t22[8 + j] = (t25 >> 32) as u32;
			}
			t19 = regs4(t22);
		} else {
			let t26 = splat64(a0 as usize as u64);
			t19 = i57c85fee6628e56a(l, lid0, t6, t26, t18);
		}
		res = bsl_w(t6, t19, res);
		live = live & !t6;
	}
	if any(&live) {
		let t27: R<2>;
		let t28 = bits(&live);
		if t28.count_ones() <= 2 {
			let mut t29 = [0u32; 8];
			let mut t30 = t28;
			while t30 != 0 {
				let j = t30.trailing_zeros() as usize;
				t30 &= t30 - 1;
				let t31 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), a1, a2, 0u32);
				t29[j] = t31;
			}
			t27 = regs2(t29);
		} else {
			let t32 = i42df9b8a8d868343(l, lid0, live, a1, a2, 0u32);
			t27 = splat(t32);
		}
		let t33 = ix_on(live, t27);
		let t34 = ld_u32(a1 as *const u8, t33, 1);
		let t35: R<2>;
		let t36 = bits(&live);
		if t36.count_ones() <= 2 {
			let t37 = words2(t34);
			let t38 = words2(x2);
			let mut t39 = [0u32; 8];
			let mut t40 = t36;
			while t40 != 0 {
				let j = t40.trailing_zeros() as usize;
				t40 &= t40 - 1;
				let t41 = i7a44388b20c0866e(l, lid0, splat(u32::MAX), a3, t37[j], t38[j]);
				t39[j] = t41;
			}
			t35 = regs2(t39);
		} else {
			let t42 = splat64(a3 as usize as u64);
			t35 = i67def9cfcde437ab(l, lid0, live, t42, t34, x2);
		}
		x4 = t35;
		let t43: R<2>;
		let t44 = bits(&live);
		if t44.count_ones() <= 2 {
			let t45 = words2(x4);
			let mut t46 = [0u32; 8];
			let mut t47 = t44;
			while t47 != 0 {
				let j = t47.trailing_zeros() as usize;
				t47 &= t47 - 1;
				let t48 = i363b06b5ed58c25c(l, lid0, splat(u32::MAX), a3, t45[j]);
				t46[j] = t48;
			}
			t43 = regs2(t46);
		} else {
			let t49 = splat64(a3 as usize as u64);
			t43 = id903ea0259d66032(l, lid0, live, t49, x4);
		}
		let t50: R<2>;
		let t51 = bits(&live);
		if t51.count_ones() <= 2 {
			let t52 = words2(t43);
			let mut t53 = [0u32; 8];
			let mut t54 = t51;
			while t54 != 0 {
				let j = t54.trailing_zeros() as usize;
				t54 &= t54 - 1;
				let t55 = i2b9699e1792e407b(l, lid0, splat(u32::MAX), a4, t52[j]);
				t53[j] = vgetq_lane_u32::<0>(t55[0]);
			}
			t50 = regs2(t53);
		} else {
			let t56 = splat64(a4 as usize as u64);
			t50 = i1a46d011370c78c3(l, lid0, live, t56, t43);
		}
		x5 = t50;
		let t57: R<2>;
		let t58 = bits(&live);
		if t58.count_ones() <= 2 {
			let t59 = words2(x4);
			let mut t60 = [0u32; 8];
			let mut t61 = t58;
			while t61 != 0 {
				let j = t61.trailing_zeros() as usize;
				t61 &= t61 - 1;
				let t62 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), a3, t59[j]);
				t60[j] = t62;
			}
			t57 = regs2(t60);
		} else {
			let t63 = splat64(a3 as usize as u64);
			t57 = i781c451ddbdf025e(l, lid0, live, t63, x4);
		}
		let t64 = splat(2u32);
		let t65 = ceq_r(t57, t64);
		let mut t66 = Z2;
		let t67 = live & t65;
		let t68 = live & !t65;
		if any(&t67) {
			let t69: R<2>;
			let t70 = bits(&t67);
			if t70.count_ones() <= 2 {
				let t71 = words2(x5);
				let mut t72 = [0u32; 8];
				let mut t73 = t70;
				while t73 != 0 {
					let j = t73.trailing_zeros() as usize;
					t73 &= t73 - 1;
					let t74 = i32782b651db07a7e(l, lid0, splat(u32::MAX), a4, x0.wrapping_add(40usize), t71[j]);
					t72[j] = t74;
				}
				t69 = regs2(t72);
			} else {
				let t75 = splat64(a4 as usize as u64);
				t69 = ic7bc473933786b7b(l, lid0, t67, t75, x0.wrapping_add(40usize), x5);
			}
			t66 = bsl_r(t67, t69, t66);
		}
		{
			let t76 = splat(4294967295u32);
			t66 = bsl_r(t68, t76, t66);
		}
		x6 = t66;
		let t77 = splat(4294967295u32);
		let t78 = cne_r(x6, t77);
		let t79 = live & t78;
		if any(&t79) {
			let t80: R<4>;
			let t81 = bits(&t79);
			if t81.count_ones() <= 2 {
				let t82 = words2(x6);
				let mut t83 = [0u32; 16];
				let mut t84 = t81;
				while t84 != 0 {
					let j = t84.trailing_zeros() as usize;
					t84 &= t84 - 1;
					let t85 = iec06a9e3618a3b3a(l, lid0, splat(u32::MAX), a5, x0.wrapping_add(40usize), t82[j]);
					let t86: u64 = t85 as usize as u64;
					t83[j] = t86 as u32;
					t83[8 + j] = (t86 >> 32) as u32;
				}
				t80 = regs4(t83);
			} else {
				let t87 = splat64(a5 as usize as u64);
				t80 = iff24b5ab0e9fa887(l, lid0, t79, t87, x0.wrapping_add(40usize), x6);
			}
			let t88 = splat(4u32);
			let t89 = t88 + x2;
			let t90: R<2>;
			let t91 = bits(&t79);
			if t91.count_ones() <= 2 {
				let t92 = words2(t89);
				let mut t93 = [0u32; 8];
				let mut t94 = t91;
				while t94 != 0 {
					let j = t94.trailing_zeros() as usize;
					t94 &= t94 - 1;
					let t95 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), a1, a2, t92[j]);
					t93[j] = t95;
				}
				t90 = regs2(t93);
			} else {
				let t96 = splat64(a1 as usize as u64);
				let t97 = splat(a2);
				t90 = i3440cf059c1b5924(l, lid0, t79, t96, t97, t89);
			}
			let t98 = ix_on(t79, t90);
			let t99 = ld_u32(a1 as *const u8, t98, 1);
			let t100: R<4>;
			let t101 = bits(&t79);
			if t101.count_ones() <= 2 {
				let t102 = words4(t80);
				let t103 = words2(t99);
				let t104 = words2(x3);
				let mut t105 = [0u32; 16];
				let mut t106 = t101;
				while t106 != 0 {
					let j = t106.trailing_zeros() as usize;
					t106 &= t106 - 1;
					let t107 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t102[8 + j] as u64) << 32 | t102[j] as u64) as usize as *const u8, t103[j], t104[j]);
					let t108: u64 = t107 as u64;
					t105[j] = t108 as u32;
					t105[8 + j] = (t108 >> 32) as u32;
				}
				t100 = regs4(t105);
			} else {
				t100 = i1c5ec8f209decd30(l, lid0, t79, t80, t99, x3);
			}
			res = bsl_w(t79, t100, res);
			live = live & !t79;
		}
		if any(&live) {
			let t109: R<2>;
			let t110 = bits(&live);
			if t110.count_ones() <= 2 {
				let mut t111 = [0u32; 8];
				let mut t112 = t110;
				while t112 != 0 {
					let j = t112.trailing_zeros() as usize;
					t112 &= t112 - 1;
					let t113 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), a1, a2, 2u32);
					t111[j] = t113;
				}
				t109 = regs2(t111);
			} else {
				let t114 = i42df9b8a8d868343(l, lid0, live, a1, a2, 2u32);
				t109 = splat(t114);
			}
			let t115 = ix_on(live, t109);
			x7 = ld_u32(a1 as *const u8, t115, 1);
			let t116: R<2>;
			let t117 = bits(&live);
			if t117.count_ones() <= 2 {
				let t118 = words2(x4);
				let mut t119 = [0u32; 8];
				let mut t120 = t117;
				while t120 != 0 {
					let j = t120.trailing_zeros() as usize;
					t120 &= t120 - 1;
					let t121 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), a3, t118[j]);
					t119[j] = t121;
				}
				t116 = regs2(t119);
			} else {
				let t122 = splat64(a3 as usize as u64);
				t116 = i781c451ddbdf025e(l, lid0, live, t122, x4);
			}
			let t123 = ceq_r(t116, t64);
			let t124 = live & t123;
			let mut t125: R<2> = t123;
			if any(&t124) {
				let t126: R<2>;
				let t127 = bits(&t124);
				if t127.count_ones() <= 2 {
					let t128 = words2(x4);
					let mut t129 = [0u32; 8];
					let mut t130 = t127;
					while t130 != 0 {
						let j = t130.trailing_zeros() as usize;
						t130 &= t130 - 1;
						let t131 = ia5d73a627542e81d(l, lid0, splat(u32::MAX), a3, t128[j]);
						t129[j] = if t131 { u32::MAX } else { 0 };
					}
					t126 = regs2(t129);
				} else {
					let t132 = splat64(a3 as usize as u64);
					t126 = i263e13c2604cb973(l, lid0, t124, t132, x4);
				}
				t125 = bsl_r(t124, t126, t125);
			}
			let t133 = live & t125;
			{
				let t134: R<2> = R(core::array::from_fn(|r| vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x7[r])))));
				x7 = bsl_r(t133, t134, x7);
			}
			let t135 = splat(4u32);
			let t136 = t135 + x2;
			let t137: R<2>;
			let t138 = bits(&live);
			if t138.count_ones() <= 2 {
				let t139 = words2(t136);
				let mut t140 = [0u32; 8];
				let mut t141 = t138;
				while t141 != 0 {
					let j = t141.trailing_zeros() as usize;
					t141 &= t141 - 1;
					let t142 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), a1, a2, t139[j]);
					t140[j] = t142;
				}
				t137 = regs2(t140);
			} else {
				let t143 = splat64(a1 as usize as u64);
				let t144 = splat(a2);
				t137 = i3440cf059c1b5924(l, lid0, live, t143, t144, t136);
			}
			let t145 = ix_on(live, t137);
			x8 = ld_u32(a1 as *const u8, t145, 1);
			let t146: R<2>;
			let t147 = bits(&live);
			if t147.count_ones() <= 2 {
				let t148 = words2(x5);
				let mut t149 = [0u32; 8];
				let mut t150 = t147;
				while t150 != 0 {
					let j = t150.trailing_zeros() as usize;
					t150 &= t150 - 1;
					let t151 = i71722801c4105559(l, lid0, splat(u32::MAX), a4, x0.wrapping_add(40usize), t148[j]);
					t149[j] = t151;
				}
				t146 = regs2(t149);
			} else {
				let t152 = splat64(a4 as usize as u64);
				t146 = ia557c74d307fb81d(l, lid0, live, t152, x0.wrapping_add(40usize), x5);
			}
			x9 = t146;
			let t153 = splat(2147483648u32);
			let t154 = x8 & t153;
			let t155 = Z2;
			let t156 = cne_r(t154, t155);
			let t157 = cne_r(x9, t77);
			let t158 = t156 & t157;
			let t159 = live & t158;
			if any(&t159) {
				let t160: R<4>;
				let t161 = bits(&t159);
				if t161.count_ones() <= 2 {
					let t162 = words2(x9);
					let t163 = words2(x8);
					let t164 = words2(x3);
					let mut t165 = [0u32; 16];
					let mut t166 = t161;
					while t166 != 0 {
						let j = t166.trailing_zeros() as usize;
						t166 &= t166 - 1;
						let t167 = i7e4fbc0894b0a7a0(l, lid0, splat(u32::MAX), a5, x0.wrapping_add(40usize), t162[j], t163[j], t164[j]);
						let t168: u64 = t167 as u64;
						t165[j] = t168 as u32;
						t165[8 + j] = (t168 >> 32) as u32;
					}
					t160 = regs4(t165);
				} else {
					let t169 = splat64(a5 as usize as u64);
					t160 = i831563435a69735f(l, lid0, t159, t169, x0.wrapping_add(40usize), x9, x8, x3);
				}
				res = bsl_w(t159, t160, res);
				live = live & !t159;
			}
			if any(&live) {
				let t170: R<2>;
				let t171 = bits(&live);
				if t171.count_ones() <= 2 {
					let t172 = words2(x4);
					let mut t173 = [0u32; 8];
					let mut t174 = t171;
					while t174 != 0 {
						let j = t174.trailing_zeros() as usize;
						t174 &= t174 - 1;
						let t175 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), a3, t172[j]);
						t173[j] = t175;
					}
					t170 = regs2(t173);
				} else {
					let t176 = splat64(a3 as usize as u64);
					t170 = i781c451ddbdf025e(l, lid0, live, t176, x4);
				}
				let t177: R<2>;
				let t178 = bits(&live);
				if t178.count_ones() <= 2 {
					let t179 = words2(x5);
					let t180 = words2(t170);
					let t181 = words2(x7);
					let mut t182 = [0u32; 8];
					let mut t183 = t178;
					while t183 != 0 {
						let j = t183.trailing_zeros() as usize;
						t183 &= t183 - 1;
						let t184 = i93b0ad20c28ad0e4(l, lid0, splat(u32::MAX), x0, t179[j], t180[j], t181[j] as i32);
						t182[j] = t184;
					}
					t177 = regs2(t182);
				} else {
					t177 = ic7f10d891c873f9f(l, lid0, live, x0, x5, t170, x7);
				}
				x10 = t177;
				let t185 = splat64(a5 as usize as u64);
				let t186 = splat64(a4 as usize as u64);
				let t187 = i9e84726d9a4d923f(l, lid0, live, t185, t186, x5, x10, x8, x3);
				res = bsl_w(live, t187, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `state_owner`.
pub(super) unsafe fn ifa46a9c4b99a643c(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> R<2> {
	let [mut x3, mut x4_44, mut x4_48, mut x4_52] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = splat(x1);
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x3, t1);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = splat64(x0 as usize as u64);
		let t4 = ief9a5e5d927dcf60(l, lid0, t0, t3, x3);
		let t5 = iota(0u32);
		let t6 = ix_on(t0, t5);
		x4_44 = ld_u32((t4.as_ptr() as *const u8).wrapping_add(44) as *const u8, t6, 80);
		let t7 = ix_on(t0, t5);
		x4_48 = ld_u32((t4.as_ptr() as *const u8).wrapping_add(48) as *const u8, t7, 80);
		let t8 = ix_on(t0, t5);
		x4_52 = ld_u32((t4.as_ptr() as *const u8).wrapping_add(52) as *const u8, t8, 80);
		let t9 = splat(x2);
		let t10 = cge_r(t9, x4_44);
		let t11 = t0 & t10;
		{
			let t12 = splat(x2);
			let t13 = clt_r(t12, x4_48);
			let mut t14 = Z2;
			let t15 = t11 & t13;
			let t16 = t11 & !t13;
			{
				t14 = bsl_r(t15, x3, t14);
			}
			{
				t14 = bsl_r(t16, t1, t14);
			}
			res = bsl_r(t11, t14, res);
			live = live & !t11;
		}
		let t17 = t0 & live;
		if any(&t17) {
			x3 = x4_52;
		}
		let t18 = t0 & live;
		t0 = t0 & live;
	}
	if any(&live) {
		let t19 = splat(4294967295u32);
		res = bsl_r(live, t19, res);
		live = live & !live;
	}
	res
}

/// `sk_sat_mul`.
pub(super) unsafe fn ifa48334e9f5ddb03(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>) -> R<4> {
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z4; 7];
	let mut live = k;
	let mut res = Z4;
	x2 = shr64(x0, 32u64 as u32);
	let t0 = splat(4294967295u32);
	let t1 = lo(x0) & t0;
	x3 = cat_w(lo(t1), Z2);
	x4 = shr64(x1, 32u64 as u32);
	let t2 = lo(x1) & t0;
	x5 = cat_w(lo(t2), Z2);
	let t3 = ne64(x2, splat64(0u64));
	let t4 = ne64(x4, splat64(0u64));
	let t5 = t3 & t4;
	let t6 = live & t5;
	{
		let t7 = splat64(18446744073709551615u64);
		res = bsl_w(t6, t7, res);
		live = live & !t6;
	}
	if any(&live) {
		let t8 = x2 * x5;
		let t9 = x3 * x4;
		x6 = t8 + t9;
		let t10 = lt64(splat64(4294967295u64), x6);
		let t11 = live & t10;
		{
			let t12 = splat64(18446744073709551615u64);
			res = bsl_w(t11, t12, res);
			live = live & !t11;
		}
		if any(&live) {
			x7 = x3 * x5;
			let t13 = shl64(x6, 32u64 as u32);
			x8 = x7 + t13;
			let t14 = lt64(x8, x7);
			let mut t15 = Z4;
			let t16 = live & t14;
			let t17 = live & !t14;
			{
				let t18 = splat64(18446744073709551615u64);
				t15 = bsl_w(t16, t18, t15);
			}
			{
				t15 = bsl_w(t17, x8, t15);
			}
			res = bsl_w(live, t15, res);
			live = live & !live;
		}
	}
	res
}

/// `sk_label_add`.
pub(super) unsafe fn ifa49ba47416eaa35(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: i64, x2: u64) -> bool {
	let mut x3: u32 = 0;
	let mut x4: u64 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let t0 = i19fcaa672e9c3893(l, lid0, live, x1);
	if !(t0) {
		res = 0i32 != 0;
		return res;
	}
	let mut t1: bool = (x0.wrapping_add(56usize) as *const u64).read_unaligned() >= 1024u64;
	if t1 {
		let t2 = if1e07663626b592f(l, lid0, live, x0, x1);
		t1 = (x0.wrapping_add(18768usize).wrapping_add((t2 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() == (-1i64);
	}
	if t1 {
		res = 0i32 != 0;
		return res;
	}
	icb9bd5c53a915464(l, lid0, live, x0);
	x3 = if1e07663626b592f(l, lid0, live, x0, x1);
	if (((x0.wrapping_add(18768usize).wrapping_add((((x3) as u64)).wrapping_mul(16u64) as usize).wrapping_add((0u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()) == (-1i64)) {
		(x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(x1);
		(x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(0i64);
		let t3 = (x0.wrapping_add(56usize) as *const u64).read_unaligned();
		(x0.wrapping_add(56usize) as *mut u64).write_unaligned((x0.wrapping_add(56usize) as *const u64).read_unaligned().wrapping_add(1u64));
	} else {
		if (((x0.wrapping_add(18768usize).wrapping_add((((x3) as u64)).wrapping_mul(16u64) as usize).wrapping_add((1u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()) == (0i64)) {
			let t4 = (x0.wrapping_add(72usize) as *const u64).read_unaligned();
			(x0.wrapping_add(72usize) as *mut u64).write_unaligned((x0.wrapping_add(72usize) as *const u64).read_unaligned().wrapping_sub(1u64));
		}
	}
	x4 = (x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
	(x0.wrapping_add(64usize) as *mut u64).write_unaligned((x0.wrapping_add(64usize) as *const u64).read_unaligned().wrapping_add(2u64.wrapping_mul(x4).wrapping_mul(x2).wrapping_add(x2.wrapping_mul(x2))));
	(x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned((x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned().wrapping_add(x2 as i64));
	res = 1i32 != 0;
	return res;
}

/// `plan_lines_fold_items_n`.
#[inline]
pub(super) unsafe fn ifa8118d9fab40c17(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = (t0.wrapping_add(452usize) as *const u32).read_unaligned();
	return res;
}

/// `src_written`.
pub(super) unsafe fn ifa83f7d732412d41(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> bool {
    let a0: *const u8 = (x0.wrapping_add(24usize) as *const *const u8).read_unaligned();
	let mut x1: *const u8 = core::ptr::null();
	let mut x2: bool = false;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: bool = false;
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x1 = a0;
	x2 = 1i32 != 0;
	x3 = 0u32;
	loop {
		if !(x3 < (x1.wrapping_add(24usize) as *const u32).read_unaligned()) { break; }
		x4 = ic8b6703c8ebe9a0a(l, lid0, live, x1, x3);
		let mut t0: bool = x2;
		if t0 {
			let mut t1: bool = x4 == 8u32;
			if !t1 {
				t1 = x4 == 16u32;
			}
			let mut t2: bool = t1;
			if !t2 {
				t2 = x4 == 32u32;
			}
			let mut t3: bool = t2;
			if !t3 {
				t3 = (x4 & (!6u32)) == 1u32;
			}
			t0 = t3;
		}
		x2 = t0;
		let t4 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	x5 = (x1.wrapping_add(12usize) as *const u32).read_unaligned();
	x6 = 0i32 != 0;
	x7 = 0u32;
	loop {
		if !(x7 < (x1.wrapping_add(24usize) as *const u32).read_unaligned()) { break; }
		let mut t5: bool = x6;
		if !t5 {
			let t6 = ic8b6703c8ebe9a0a(l, lid0, live, x1, x7);
			t5 = t6 == 32u32;
		}
		x6 = t5;
		let t7 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	let mut t8: bool = x2;
	if t8 {
		t8 = x5 <= 3u32;
	}
	let mut t9: bool = t8;
	if t9 {
		let mut t10: bool = x5 == 2u32;
		if t10 {
			t10 = x6;
		}
		t9 = !t10;
	}
	let mut t11: bool = t9;
	if t11 {
		t11 = (x1.wrapping_add(0usize) as *const u32).read_unaligned() <= 16u32;
	}
	res = t11;
	return res;
}

/// `st_view`.
#[inline]
pub(super) unsafe fn ifb066e14d7cc12e7(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x1.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned() & 255u32;
	return res;
}

/// `entry_col`.
pub(super) unsafe fn ifb0d6a70d95b3f3a(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(8u64);
	let t1 = splat(2u32);
	let t2 = t1 * x1;
	let t3: R<2> = lo(t2);
	let t4 = t0 + cat_w(t3, Z2);
	res = lda_u16(t4, live);
	return res;
}

/// `ch_arity`.
pub(super) unsafe fn ifb20166b9eee5a8c(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: R<4>, x3: R<4>, x4: R<4>) -> R<2> {
    let a0: u32 = (x0.wrapping_add(16usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x6 = [[0u8; 200]; 8];
	let [mut x5, mut x7] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	if ((a0) == (4294967295u32)) {
		res = Z2;
		return res;
	}
	x5 = Z2;
	let t0 = idb88899c82cb6d22(l, lid0, live, a1, a0, 0u32, x1, 1u32, x2);
	let t1 = words2(live);
	for j in 0..8 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)), ((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 200); } }
	x7 = i5c84ccaafcb193ce(l, lid0, live, x6.as_mut_ptr() as *const u8, 0u32);
	let mut t2 = live;
	loop {
		let t3 = splat(4294967295u32);
		let t4 = cne_r(x7, t3);
		t2 = t2 & t4;
		if !any(&t2) { break; }
		let t5 = splat64(a1 as usize as u64);
		let t6 = splat(a0);
		let t7 = splat(2u32);
		let t8 = ib22974c45b223b2c(l, lid0, t2, t5, t6, x7, t7);
		let t9 = eq64(t8, x3);
		let t10 = t2 & t9;
		let mut t11: R<2> = t9;
		if any(&t10) {
			let t12 = splat(3u32);
			let t13 = ib22974c45b223b2c(l, lid0, t10, t5, t6, x7, t12);
			let t14 = eq64(t13, x4);
			t11 = bsl_r(t10, t14, t11);
		}
		let t15 = t2 & t11;
		{
			let t16 = x5;
			x5 = x5 - t15;
		}
		let t17 = t2 & live;
		x7 = i5c84ccaafcb193ce(l, lid0, t17, x6.as_mut_ptr() as *const u8, 0u32);
	}
	res = x5;
	return res;
}

/// `state_live`.
pub(super) unsafe fn ifb4fe82a4a368ba3(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	x3 = i38679ee84258c964(l, lid0, live, x0, x1, x2);
	let t0 = splat(4294967295u32);
	let t1 = cne_r(x3, t0);
	let t2 = live & t1;
	let mut t3: R<2> = t1;
	if any(&t2) {
		let t4 = ief9a5e5d927dcf60(l, lid0, t2, x0, x3);
		let t5 = i46e8369a64d201c9(l, lid0, t2, x0, x1, x3, t4.as_ptr() as *const u8, 0u32, x2);
		t3 = bsl_r(t2, t5, t3);
	}
	res = t3;
	return res;
}

/// `uglycl_gate_run_items_inner`.
pub(super) unsafe fn ifb5469049bfd0151(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i8c42ab8d187c551f(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i8c42ab8d187c551f(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `runs_net`.
#[inline]
pub(super) unsafe fn ifb57c48b9450edad(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> i32 {
	let mut live = k;
	let mut res: i32 = 0;
	let t0 = i82bd232b6bfb46f6(l, lid0, live, x0, x1);
	res = i324276ec227befc0(l, lid0, live, x0, t0);
	return res;
}

/// `wave_source_count_inner`.
pub(super) unsafe fn ifb59d9c1414a1852(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		x13 = ib23290c7d4749a89(l, lid0, live, x11, t11, x12, x10, (arg2 as *const u32).read_unaligned(), 1u32);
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
			x15 = ibd8720b799c9b87f(l, lid0, live, arg0, x11, t19, t20, t21, t22, t18.as_ptr(), x12, x10, x13, 1u32);
			let t23 = splat(268435456u32);
			let t24 = t23 | x15;
			let t25 = splat64(x12 as usize as u64);
			let t26 = splat(3u32);
			let t27 = i3440cf059c1b5924(l, lid0, live, t25, t0, t26);
			let t28 = words2(t27);
			stj_u32(live, t24, |j| (x12 as *mut u8).add(t28[j] as usize * 1));
		}
	}
}

/// `clif_rel_get`.
pub(super) unsafe fn ifb775c7899067a58(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: u64) -> R<4> {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u64 = 0;
	let mut x14: u64 = 0;
	let mut x15: u8 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: u8 = 0;
	let mut x19: u8 = 0;
	let mut x20: u8 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u64 = 0;
	let mut x26: u32 = 0;
	let mut x27: u8 = 0;
	let mut x28: u8 = 0;
	let mut x29: u8 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: u32 = 0;
	let mut x39: u32 = 0;
	let mut x40: u32 = 0;
	let mut x41: u32 = 0;
	let [mut x9, mut x37, mut x38, mut x42, mut x43] = [Z4; 5];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x5 = 0u32;
	x6 = 0u32;
	x7 = 0u32;
	x8 = 0u32;
	x9 = splat64(0u64);
	x10 = 0u32;
	x11 = 0u32;
	x12 = 0u32;
	x13 = 0u64;
	x5 = x1;
	x6 = x2;
	x7 = x3;
	x8 = x4 as u32;
	x14 = (x0.wrapping_add((x5.wrapping_add(144u32) as u64) as usize) as *const u64).read_unaligned();
	x15 = (x14 != 0u64) as u8;
	if ((((x15) as i32)) != (0i32)) {
		x16 = x5;
		x10 = x16;
		't0: loop {
			if !(1i32 != 0) { break; }
			't1: {
				x17 = (x0.wrapping_add((x10.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
				x13 = (x0.wrapping_add((x10.wrapping_add(144u32) as u64) as usize) as *const u64).read_unaligned();
				x18 = (x6 < x17) as u8;
				x19 = (x13 != 0u64) as u8;
				x20 = ((x18 as i32) & (x19 as i32)) as u8;
				if ((((x20) as i32)) != (0i32)) {
					x21 = (x0.wrapping_add((x10.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
					x22 = x21 & 64u32;
					let t2: u32;
					if ((x22) != (0u32)) {
						t2 = x8;
					} else {
						t2 = x10;
					}
					x23 = t2;
					x24 = x23.wrapping_add(x13 as u32);
					x25 = (x0.wrapping_add((x10.wrapping_add(152u32) as u64) as usize) as *const u64).read_unaligned();
					x26 = (x0.wrapping_add((x10.wrapping_add(160u32) as u64) as usize) as *const u32).read_unaligned();
					x27 = (x25 != 0u64) as u8;
					x28 = (x6 < x26) as u8;
					x29 = ((x27 as i32) & (x28 as i32)) as u8;
					x30 = x10.wrapping_add(x25 as u32);
					let t3: u32;
					if ((((x29) as i32)) != (0i32)) {
						t3 = x30;
					} else {
						t3 = x24;
					}
					x31 = t3;
					x32 = x31;
					x10 = x32;
					break 't1;
				} else {
					x33 = x10;
					x34 = x17;
					x11 = x33;
					x12 = x34;
					break 't0;
				}
			}
		}
		x35 = x6.wrapping_sub(x12);
		x36 = x11.wrapping_add(40u32);
		x37 = i6480e056465cad7e(l, lid0, live, x0, x36, x35, x7);
		x38 = x37;
		x9 = x38;
	} else {
		x39 = (x0.wrapping_add((x5.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
		x40 = x6.wrapping_sub(x39);
		x41 = x5.wrapping_add(40u32);
		x42 = i6480e056465cad7e(l, lid0, live, x0, x41, x40, x7);
		x43 = x42;
		x9 = x43;
	}
	res = x9;
	return res;
}

/// `wv_xfits`.
pub(super) unsafe fn ifb8d21aa1b1fb9e1(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: R<2>, x4: R<2>) -> R<2> {
	let mut x5: u32 = 0;
	let mut x6 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x5 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = iota(x0i);
		let t2 = ix_on(t0, t1);
		let t3 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t2, 120);
		let t4: R<2>;
		let t5 = bits(&t0);
		if t5.count_ones() <= 2 {
			let t6 = words4(t3);
			let t7 = words2(x1);
			let mut t8 = [0u32; 8];
			let mut t9 = t5;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), ((t6[8 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8, t7[j]);
				t8[j] = t10;
			}
			t4 = regs2(t8);
		} else {
			t4 = icbe997ebadc373c4(l, lid0, t0, t3, x1);
		}
		let t11 = splat(x5);
		let t12 = clt_r(t11, t4);
		t0 = t0 & t12;
		if !any(&t0) { break; }
		let t13: R<2>;
		let t14 = bits(&t0);
		if t14.count_ones() <= 2 {
			let t15 = words2(x1);
			let mut t16 = [0u32; 8];
			let mut t17 = t14;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = i810d499c41928af9(l, lid0, splat(u32::MAX), t15[j], x5);
				t16[j] = t18;
			}
			t13 = regs2(t16);
		} else {
			let t19 = splat(x5);
			t13 = ia1359a0fdae0f49b(l, lid0, t0, x1, t19);
		}
		x6 = t13;
		let t20 = ix_on(t0, t1);
		let t21 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t20, 120);
		let t22: R<2> = lo(x6);
		let t23 = t21 + cat_w(t22, Z2);
		let t24 = lda_u32(t23, t0);
		let t25 = splat(3u32);
		let t26 = ceq_r(t24, t25);
		let t27 = t0 & t26;
		if any(&t27) {
			let t28 = ix_on(t27, t1);
			let t29 = ld_u64(x0b as *const u8, t28, 120);
			let t30 = ix_on(t27, t1);
			let t31 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t30, 120);
			let t32 = splat(x5);
			let t33 = i5a5bcc541e2a5b25(l, lid0, t27, t29, t31, x2, x3, x4, t32);
			let t34 = ix_on(t27, t1);
			let t35 = ld_u64(x0b as *const u8, t34, 120);
			let t36 = ix_on(t27, t1);
			let t37 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t36, 120);
			let t38 = ix_on(t27, t1);
			let t39 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t38, 120);
			let t40 = splat(4u32);
			let t41 = x6 + t40;
			let t42: R<2> = lo(t41);
			let t43 = t39 + cat_w(t42, Z2);
			let t44 = lda_u32(t43, t27);
			let t45: R<2> = R(core::array::from_fn(|r| vshlq_u32(t44[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
			let t46 = splat(255u32);
			let t47 = t45 & t46;
			let t48 = i5a5bcc541e2a5b25(l, lid0, t27, t35, t37, x2, x3, x4, t47);
			let t49 = ne64(t33, t48);
			let t50 = t27 & t49;
			{
				let t51 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t50, t51, res);
				live = live & !t50;
			}
		}
		let t52 = t0 & !t26;
		if any(&t52) {
			let t53: R<2>;
			let t54 = bits(&t52);
			if t54.count_ones() <= 2 {
				let t55 = words2(x1);
				let mut t56 = [0u32; 8];
				let mut t57 = t54;
				while t57 != 0 {
					let j = t57.trailing_zeros() as usize;
					t57 &= t57 - 1;
					let t58 = i7c395f9954614df1(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t55[j], x5);
					t56[j] = vgetq_lane_u32::<0>(t58[0]);
				}
				t53 = regs2(t56);
			} else {
				t53 = i815c852c082d6460(l, lid0, t52, x0b, x0i, x1, x5);
			}
			let t59 = t52 & t53;
			let mut t60: R<2> = t53;
			if any(&t59) {
				let t61 = ix_on(t59, t1);
				let t62 = ld_u64(x0b as *const u8, t61, 120);
				let t63 = ix_on(t59, t1);
				let t64 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t63, 120);
				let t65 = splat(x5);
				let t66 = i5a5bcc541e2a5b25(l, lid0, t59, t62, t64, x2, x3, x4, t65);
				let t67 = i757ae6c823d8e324(l, lid0, t59, x0b, x0i, x1, x5);
				let t68 = ne64(t66, t67);
				t60 = bsl_r(t59, t68, t60);
			}
			let t69 = t52 & t60;
			{
				let t70 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t69, t70, res);
				live = live & !t69;
			}
		}
		let t71 = t0 & live;
		let t72 = x5;
		x5 = x5.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t73 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t73, res);
		live = live & !live;
	}
	res
}

/// `rr_field`.
#[inline]
pub(super) unsafe fn ifba2ebb051417312(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i9b8a89e6882b2313(l, lid0, live, x0, x1);
	let t1 = splat(!2147483648u32);
	let t2 = t0 & t1;
	res = R(core::array::from_fn(|r| vshlq_u32(t2[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
	return res;
}

/// `semi_change_semi_items_n`.
#[inline]
pub(super) unsafe fn ifbc28ab93f782049(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `k0_pass_place_items_inner`.
pub(super) unsafe fn ifbd59188107c32ac(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i1fa30abd8e00a5bb(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i1fa30abd8e00a5bb(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `gone_one`.
pub(super) unsafe fn ifbf7c7d56ed73c2c(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: u32, x2: u32, x3: *const u8, x4: u32, x5: u32, x6: *const u8, x7: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0: R<2>;
	if ((x5) != (0u32)) {
		t0 = i0566ee45851f1e2e(l, lid0, live, arg0, x1, x2, x3, x4, x5.wrapping_sub(1u32), x6, x7);
	} else {
		t0 = i76ba62ef6f89f1f9(l, lid0, live, arg0, x1, x2, x3, x4, x6, x7);
	}
	res = t0;
	return res;
}

/// `po_term`.
pub(super) unsafe fn ifbf87612b1dca214(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<2>, x3: u32, x4: &mut R<4>) -> R<2> {
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 64);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x1b.wrapping_add(24u64 as usize) as *const u8, t3, 64);
	let t5 = ix_on(live, t0);
	let t6 = ld_u64(x1b.wrapping_add(32u64 as usize) as *const u8, t5, 64);
	let t7 = ix_on(live, t0);
	let t8 = ld_u64(x1b.wrapping_add(24u64 as usize) as *const u8, t7, 64);
	let t9 = ix_on(live, t0);
	let t10 = ld_u64(x1b.wrapping_add(32u64 as usize) as *const u8, t9, 64);
	let t11 = i31632f8871a1504b(l, lid0, live, x0, t8, t10, x2);
	let t12 = splat(x3);
	x5 = ib6e2c48124e6e563(l, lid0, live, x0, t2, t4, t6, t11, t12);
	let t13 = splat64(0i64 as u64);
	(*(core::ptr::addr_of_mut!(*x4) as *mut [R<4>; 1]))[0] = bsl_w(live, t13, (*(core::ptr::addr_of_mut!(*x4) as *mut [R<4>; 1]))[0]);
	let t14 = splat(4294967295u32);
	let t15 = ceq_r(x5, t14);
	let t16 = live & t15;
	{
		let t17 = Z2;
		res = bsl_r(t16, t17, res);
		live = live & !t16;
	}
	if any(&live) {
		let t18 = ix_on(live, t0);
		let t19 = ld_u64(x1b.wrapping_add(24u64 as usize) as *const u8, t18, 64);
		let t20 = cat_w(lo(x5), Z2);
		let t21 = i69dc2ebab9443057(l, lid0, live, x0, t19, t20, &mut (*x4));
		res = bsl_r(live, t21, res);
		live = live & !live;
	}
	res
}

/// `sk_page_remove`.
pub(super) unsafe fn ifbf9035fa4b2c381(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, mut x2: u64) {
	let t0 = splat64(x2);
	let mut x2_w: R<4> = t0;
	let mut x3 = Z2;
	let mut x4 = Z4;
	let mut live = k;
	if !any(&live) { return; }
	x3 = i68763132ef77cfc5(l, lid0, live, x0, x1);
	let t1 = splat(4294967295u32);
	let t2 = ceq_r(x3, t1);
	let t3 = live & t2;
	{
		live = live & !t3;
	}
	if any(&live) {
		let t4 = ix_on(live, x3);
		let t5 = x0.wrapping_add(2384usize) as *const u32;
		let mut t6 = Z2;
		let t7 = words2(t4);
		t6 = ldj_u32(|j| t5.add(t7[j] as usize) as *const u8);
		x4 = cat_w(lo(t6), Z2);
		let t8 = lt64(x2_w, x4);
		let mut t9 = Z4;
		let t10 = live & t8;
		let t11 = live & !t8;
		{
			t9 = bsl_w(t10, x2_w, t9);
		}
		{
			t9 = bsl_w(t11, x4, t9);
		}
		x2_w = t9;
		let t12 = eq64(x2_w, splat64(0u64));
		let t13 = live & t12;
		{
			live = live & !t13;
		}
		if any(&live) {
			let t14 = splat64(2u64) * x4;
			let t15 = t14 * x2_w;
			let t16 = x2_w * x2_w;
			let t17 = t15 - t16;
			let t18 = splat64((x0.wrapping_add(40usize) as *const u64).read_unaligned()) - t17;
			let t19 = words4(t18);
			let t20 = bits(&live);
			if t20 != 0 { let j = 31 - t20.leading_zeros() as usize; (x0.wrapping_add(40usize) as *mut u64).write_unaligned((t19[8 + j] as u64) << 32 | t19[j] as u64); }
			let t21 = ix_on(live, x3);
			let t22 = x0.wrapping_add(2384usize) as *const u32;
			let mut t23 = Z2;
			let t24 = words2(t21);
			t23 = ldj_u32(|j| t22.add(t24[j] as usize) as *const u8);
			let t25: R<2> = lo(x2_w);
			let t26 = t23 - t25;
			let t27 = words2(x3);
			stj_u32(live, t26, |j| (x0.wrapping_add(2384usize) as *mut u32).add(t27[j] as usize) as *mut u8);
			let t28 = ix_on(live, x3);
			let t29 = x0.wrapping_add(2384usize) as *const u32;
			let mut t30 = Z2;
			let t31 = words2(t28);
			t30 = ldj_u32(|j| t29.add(t31[j] as usize) as *const u8);
			let t32 = Z2;
			let t33 = ceq_r(t30, t32);
			let t34 = live & t33;
			{
				let t35 = (x0.wrapping_add(32usize) as *const u64).read_unaligned();
				if any(&t34) { (x0.wrapping_add(32usize) as *mut u64).write_unaligned((x0.wrapping_add(32usize) as *const u64).read_unaligned().wrapping_sub(1u64)); }
			}
		}
	}
}

/// `probe_cmp`.
pub(super) unsafe fn ifc126db09d5a6d0f(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<2>) -> R<2> {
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
		x5 = i28cd41d04e698da9(l, lid0, t0, x1b, x1i, x2, t3);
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

/// `wv_px_chain`.
pub(super) unsafe fn ifc2dc792248371e5(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add(520usize) as *const u32).read_unaligned();
	let t0: u32;
	if ((x1) < (x2)) {
		t0 = id0261111f972eda2(l, lid0, live, x0, 520u32, x1);
	} else {
		t0 = id0261111f972eda2(l, lid0, live, x0, 528u32, x1.wrapping_sub(x2));
	}
	res = t0;
	return res;
}

/// `wv_live`.
pub(super) unsafe fn ifc3c2b68abe4443a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> R<2> {
	let mut x4 = [[0u8; 24]; 8];
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z2;
	if ((x1) <= (1u32)) {
		res = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	if ((x1) == (2u32)) {
		let t0 = i7da9cde435c5ddae(l, lid0, live, x0, x2);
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
					let t9 = ia8755e6bcf41cdcd(l, lid0, splat(u32::MAX), x0, x2);
					t7[j] = vgetq_lane_u32::<0>(t9[0]);
				}
				t5 = regs2(t7);
			} else {
				t5 = ia8755e6bcf41cdcd(l, lid0, t3, x0, x2);
			}
			let t10 = splat(4294967295u32);
			let t11 = cne_r(t5, t10);
			t4 = bsl_r(t3, t11, t4);
		}
		res = t4;
		return res;
	}
	if ((x1) == (3u32)) {
		let t12 = ide0b91f5240ed81a(l, lid0, live, x0, x2);
		let t13 = live & t12;
		let mut t14: R<2> = t12;
		if any(&t13) {
			let t15: R<2>;
			let t16 = bits(&t13);
			if t16.count_ones() <= 2 {
				let mut t17 = [0u32; 8];
				let mut t18 = t16;
				while t18 != 0 {
					let j = t18.trailing_zeros() as usize;
					t18 &= t18 - 1;
					let t19 = ia8755e6bcf41cdcd(l, lid0, splat(u32::MAX), x0, x2);
					t17[j] = vgetq_lane_u32::<0>(t19[0]);
				}
				t15 = regs2(t17);
			} else {
				t15 = ia8755e6bcf41cdcd(l, lid0, t13, x0, x2);
			}
			let t20 = splat(4294967295u32);
			let t21 = cne_r(t15, t20);
			t14 = bsl_r(t13, t21, t14);
		}
		res = t14;
		return res;
	}
	if ((x1) == (4u32)) {
		let t22 = i70eaec09a0f80a70(l, lid0, live, x0, x2);
		res = splat(if t22 != 0u32 { u32::MAX } else { 0 });
		return res;
	}
	if ((x1) == (5u32)) {
		x3 = splat64(0i64 as u64);
		let t23 = splat64(x0 as usize as u64);
		let t24 = splat(x2);
		let t25 = i991c053b1fe4dcf9(l, lid0, live, t23, t24, &mut x3);
		let t26 = live & !t25;
		let mut t27: R<2> = t25;
		if any(&t26) {
			let t28: R<2>;
			let t29 = bits(&t26);
			if t29.count_ones() <= 2 {
				let mut t30 = [0u32; 8];
				let mut t31 = t29;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					let t32: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
					let t33 = i435ff72453c4d9d9(l, lid0, x0, x2, t32);
					t30[j] = vgetq_lane_u32::<0>(t33[0]);
				}
				t28 = regs2(t30);
			} else {
				let t34 = splat64(x0 as usize as u64);
				let t35 = splat(x2);
				let t36 = iota(0u32);
				let t37: R<2> = R(core::array::from_fn(|r| vmulq_u32(t36[r], vdupq_n_u32(24))));
				let t38: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t36[r], vdupq_n_u32(24))));
				let t39 = cat_w(lo(t37), lo(t38));
				let t40 = splat64((x4.as_mut_ptr() as *const u8) as usize as u64) + t39;
				let t41 = cat_w(lo(t40), hi(t40));
				t28 = i626be88924628571(l, lid0, t26, t34, t35, t41);
			}
			t27 = bsl_r(t26, t28, t27);
		}
		res = t27;
		return res;
	}
	res = splat(if x2 == 0u32 { u32::MAX } else { 0 });
	return res;
}

/// `state_owner`.
pub(super) unsafe fn ifc56bd0ba8570b03(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut x3: u32 = 0;
	let mut x4_44: u32 = 0;
	let mut x4_48: u32 = 0;
	let mut x4_52: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = x1;
	't0: loop {
		if !(x3 != 4294967295u32) { break; }
		let t1 = i73e42819266dde6d(l, lid0, live, x0, x3);
		x4_44 = (t1.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
		x4_48 = (t1.as_ptr().wrapping_add(48) as *const u32).read_unaligned();
		x4_52 = (t1.as_ptr().wrapping_add(52) as *const u32).read_unaligned();
		if ((x2) >= (x4_44)) {
			let t2: u32;
			if ((x2) < (x4_48)) {
				t2 = x3;
			} else {
				t2 = 4294967295u32;
			}
			res = t2;
			return res;
		}
		x3 = x4_52;
	}
	res = 4294967295u32;
	return res;
}

/// `wave_gate_lowest_items_inner`.
pub(super) unsafe fn ifc6c0e9afde5720b(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = iae8bbbbdcee838e6(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = iae8bbbbdcee838e6(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `atoms_of`.
pub(super) unsafe fn ifcad5b58eb78c146(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> [u8; 16] {
	let mut x1_0: *const u8 = core::ptr::null();
	let mut x1_8: u32 = 0;
	let mut x1_12: u32 = 0;
	let mut live = k;
	let mut res: [u8; 16] = [0u8; 16];
	if !any(&live) { return res; }
	x1_0 = 0usize as *const u8;
	x1_8 = 0u32;
	x1_12 = 0u32;
	x1_0 = x0;
	x1_8 = (x0.wrapping_add(40usize) as *const u32).read_unaligned();
	let mut t0 = [0u8; 16];
	(t0.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x1_0);
	(t0.as_mut_ptr().add(8) as *mut u32).write_unaligned(x1_8);
	(t0.as_mut_ptr().add(12) as *mut u32).write_unaligned(x1_12);
	res = (t0.as_ptr() as *const [u8; 16]).read_unaligned();
	return res;
}

/// `rec_b`.
#[inline]
pub(super) unsafe fn ifd164391b4825da7(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
    let a0: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(92usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = a0.wrapping_add(2u32.wrapping_mul(x1).wrapping_add(x2).wrapping_mul(a1).wrapping_add(x3).wrapping_mul(64u32));
	return res;
}

/// `state_live`.
pub(super) unsafe fn ifd16ebe0544f57d1(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	x3 = i38679ee84258c964(l, lid0, live, x0, x1, x2);
	let t0 = splat(4294967295u32);
	let t1 = cne_r(x3, t0);
	let t2 = live & t1;
	let mut t3: R<2> = t1;
	if any(&t2) {
		let t4 = ief9a5e5d927dcf60(l, lid0, t2, x0, x3);
		let t5 = i8f21f7a4087aa8cf(l, lid0, t2, x0, x1, x3, t4.as_ptr() as *const u8, 0u32, x2);
		t3 = bsl_r(t2, t5, t3);
	}
	res = t3;
	return res;
}

/// `merge_xpasses_items_inner`.
pub(super) unsafe fn ifd48a9b0181774af(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i4099ef71abfaffa2(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i4099ef71abfaffa2(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `ranged_get`.
pub(super) unsafe fn ifd4caa56b51b686f(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> i64 {
	let mut x3: *const u8 = core::ptr::null();
	let mut x4: *const u8 = core::ptr::null();
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: i64 = 0;
	let mut x8: i64 = 0;
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	let t0 = ie0ed307f4b175115(l, lid0, live, x0, 8u32, 4u32);
	x3 = x0.wrapping_add((t0 as u64) as usize).wrapping_add((x2.wrapping_mul(24u32) as u64) as usize);
	let t1 = ie0ed307f4b175115(l, lid0, live, x3, 16u32, 8u32);
	x4 = x3.wrapping_add((t1 as u64) as usize);
	x5 = x1.wrapping_shr(12u32 as u32);
	x6 = x1 & 4095u32;
	if (((x3.wrapping_add(8usize) as *const u32).read_unaligned()) == (1u32)) {
		res = i858d8ff0e83197a8(l, lid0, live, x4.wrapping_add((x5.wrapping_mul(64u32) as u64) as usize), x6);
		return res;
	}
	x7 = i858d8ff0e83197a8(l, lid0, live, x4.wrapping_add((2u32.wrapping_mul(x5).wrapping_mul(64u32) as u64) as usize), x6);
	let t2: *const u8 = x4.wrapping_add((2u32.wrapping_mul(x5).wrapping_add(1u32).wrapping_mul(64u32) as u64) as usize);
	x8 = i858d8ff0e83197a8(l, lid0, live, t2, x6);
	res = ((x7 as u64).wrapping_shl(((x3.wrapping_add(4usize) as *const u32).read_unaligned() as u64) as u32) | (x8 as u64)) as i64;
	return res;
}

