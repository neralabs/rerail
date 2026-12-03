//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `rr_view`.
pub(super) unsafe fn idcdaea927c1f45aa(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<4>) {
	let mut x3: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let [mut x4, mut x5, mut x6, mut x7, mut x8, mut x9] = [Z2; 6];
	let mut live = k;
	if !any(&live) { return; }
	x3 = 0u32;
	loop {
		if !(x3 < 34u32) { break; }
		let t0 = x2 + splat64((x3 as u64).wrapping_mul(4u64));
		let t1 = Z2;
		sta_u32(t0, live, t1);
		let t2 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	let t3 = ic9055e7edbf5b0da(l, lid0, live, x0, 24u64);
	let t4 = x2 + splat64(1u64.wrapping_mul(4u64));
	sta_u32(t4, live, t3);
	let t5 = x2 + splat64(19u64.wrapping_mul(4u64));
	let t6 = splat(255u32);
	sta_u32(t5, live, t6);
	let t7 = x2 + splat64(20u64.wrapping_mul(4u64));
	let t8 = splat(14641u32);
	sta_u32(t7, live, t8);
	let t9 = ic9055e7edbf5b0da(l, lid0, live, x0, 16u64);
	let t10 = x2 + splat64(23u64.wrapping_mul(4u64));
	sta_u32(t10, live, t9);
	let t11 = ic9055e7edbf5b0da(l, lid0, live, x0, 12u64);
	let t12 = splat(1u32);
	let t13 = t11 + t12;
	let t14 = x2 + splat64(25u64.wrapping_mul(4u64));
	sta_u32(t14, live, t13);
	let t15 = ic9055e7edbf5b0da(l, lid0, live, x0, 0u64);
	let t16 = splat(1414548820u32);
	let t17 = ceq_r(t15, t16);
	let t18 = live & t17;
	let mut t19: R<2> = t17;
	if any(&t18) {
		let t20: R<2>;
		let t21 = bits(&t18);
		if t21.count_ones() <= 2 {
			let t22 = words4(x0);
			let mut t23 = [0u32; 8];
			let mut t24 = t21;
			while t24 != 0 {
				let j = t24.trailing_zeros() as usize;
				t24 &= t24 - 1;
				let t25 = i020a41f1fc91f3cf(l, lid0, splat(u32::MAX), ((t22[8 + j] as u64) << 32 | t22[j] as u64) as usize as *const u8, 4u64);
				t23[j] = t25;
			}
			t20 = regs2(t23);
		} else {
			t20 = ic9055e7edbf5b0da(l, lid0, t18, x0, 4u64);
		}
		let t26 = splat(927092801u32);
		let t27 = ceq_r(t20, t26);
		t19 = bsl_r(t18, t27, t19);
	}
	let t28 = live & t19;
	{
		let t29: R<2>;
		let t30 = bits(&t28);
		if t30.count_ones() <= 2 {
			let t31 = words4(x0);
			let mut t32 = [0u32; 8];
			let mut t33 = t30;
			while t33 != 0 {
				let j = t33.trailing_zeros() as usize;
				t33 &= t33 - 1;
				let t34 = i020a41f1fc91f3cf(l, lid0, splat(u32::MAX), ((t31[8 + j] as u64) << 32 | t31[j] as u64) as usize as *const u8, 60u64);
				t32[j] = t34;
			}
			t29 = regs2(t32);
		} else {
			t29 = ic9055e7edbf5b0da(l, lid0, t28, x0, 60u64);
		}
		let t35 = ceq_r(t29, t12);
		x5 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t35[r])));
		let t36 = x2 + splat64(3u64.wrapping_mul(4u64));
		let t37 = splat(17u32);
		sta_u32(t36, t28, t37);
		let t38: R<2>;
		let t39 = bits(&t28);
		if t39.count_ones() <= 2 {
			let t40 = words4(x0);
			let mut t41 = [0u32; 8];
			let mut t42 = t39;
			while t42 != 0 {
				let j = t42.trailing_zeros() as usize;
				t42 &= t42 - 1;
				let t43 = i020a41f1fc91f3cf(l, lid0, splat(u32::MAX), ((t40[8 + j] as u64) << 32 | t40[j] as u64) as usize as *const u8, 32u64);
				t41[j] = t43;
			}
			t38 = regs2(t41);
		} else {
			t38 = ic9055e7edbf5b0da(l, lid0, t28, x0, 32u64);
		}
		let t44 = x2 + splat64(5u64.wrapping_mul(4u64));
		sta_u32(t44, t28, t38);
		let t45: R<2>;
		let t46 = bits(&t28);
		if t46.count_ones() <= 2 {
			let t47 = words4(x0);
			let mut t48 = [0u32; 8];
			let mut t49 = t46;
			while t49 != 0 {
				let j = t49.trailing_zeros() as usize;
				t49 &= t49 - 1;
				let t50 = i020a41f1fc91f3cf(l, lid0, splat(u32::MAX), ((t47[8 + j] as u64) << 32 | t47[j] as u64) as usize as *const u8, 36u64);
				t48[j] = t50;
			}
			t45 = regs2(t48);
		} else {
			t45 = ic9055e7edbf5b0da(l, lid0, t28, x0, 36u64);
		}
		let t51 = x2 + splat64(6u64.wrapping_mul(4u64));
		sta_u32(t51, t28, t45);
		let t52: R<2>;
		let t53 = bits(&t28);
		if t53.count_ones() <= 2 {
			let t54 = words4(x0);
			let mut t55 = [0u32; 8];
			let mut t56 = t53;
			while t56 != 0 {
				let j = t56.trailing_zeros() as usize;
				t56 &= t56 - 1;
				let t57 = i020a41f1fc91f3cf(l, lid0, splat(u32::MAX), ((t54[8 + j] as u64) << 32 | t54[j] as u64) as usize as *const u8, 56u64);
				t55[j] = t57;
			}
			t52 = regs2(t55);
		} else {
			t52 = ic9055e7edbf5b0da(l, lid0, t28, x0, 56u64);
		}
		let t58 = x2 + splat64(7u64.wrapping_mul(4u64));
		sta_u32(t58, t28, t52);
		let t59: R<2>;
		let t60 = bits(&t28);
		if t60.count_ones() <= 2 {
			let t61 = words4(x0);
			let mut t62 = [0u32; 8];
			let mut t63 = t60;
			while t63 != 0 {
				let j = t63.trailing_zeros() as usize;
				t63 &= t63 - 1;
				let t64 = i020a41f1fc91f3cf(l, lid0, splat(u32::MAX), ((t61[8 + j] as u64) << 32 | t61[j] as u64) as usize as *const u8, 60u64);
				t62[j] = t64;
			}
			t59 = regs2(t62);
		} else {
			t59 = ic9055e7edbf5b0da(l, lid0, t28, x0, 60u64);
		}
		let t65 = x2 + splat64(8u64.wrapping_mul(4u64));
		sta_u32(t65, t28, t59);
		let t66: R<2>;
		let t67 = bits(&t28);
		if t67.count_ones() <= 2 {
			let t68 = words4(x0);
			let mut t69 = [0u32; 8];
			let mut t70 = t67;
			while t70 != 0 {
				let j = t70.trailing_zeros() as usize;
				t70 &= t70 - 1;
				let t71 = i020a41f1fc91f3cf(l, lid0, splat(u32::MAX), ((t68[8 + j] as u64) << 32 | t68[j] as u64) as usize as *const u8, 64u64);
				t69[j] = t71;
			}
			t66 = regs2(t69);
		} else {
			t66 = ic9055e7edbf5b0da(l, lid0, t28, x0, 64u64);
		}
		let t72 = x2 + splat64(9u64.wrapping_mul(4u64));
		sta_u32(t72, t28, t66);
		let t73 = tst_r(x5, x5);
		let mut t74 = Z2;
		let t75 = t28 & t73;
		let t76 = t28 & !t73;
		{
			let t77 = splat(12u32);
			t74 = bsl_r(t75, t77, t74);
		}
		{
			let t78 = splat(15u32);
			t74 = bsl_r(t76, t78, t74);
		}
		let t79 = x2 + splat64(10u64.wrapping_mul(4u64));
		sta_u32(t79, t28, t74);
		let t80 = tst_r(x5, x5);
		let mut t81 = Z2;
		let t82 = t28 & t80;
		let t83 = t28 & !t80;
		{
			let t84 = splat(2863311531u32);
			t81 = bsl_r(t82, t84, t81);
		}
		{
			let t85 = splat(2290649225u32);
			t81 = bsl_r(t83, t85, t81);
		}
		let t86 = x2 + splat64(11u64.wrapping_mul(4u64));
		sta_u32(t86, t28, t81);
		let t87: R<2>;
		let t88 = bits(&t28);
		if t88.count_ones() <= 2 {
			let t89 = words4(x0);
			let mut t90 = [0u32; 8];
			let mut t91 = t88;
			while t91 != 0 {
				let j = t91.trailing_zeros() as usize;
				t91 &= t91 - 1;
				let t92 = i020a41f1fc91f3cf(l, lid0, splat(u32::MAX), ((t89[8 + j] as u64) << 32 | t89[j] as u64) as usize as *const u8, 40u64);
				t90[j] = t92;
			}
			t87 = regs2(t90);
		} else {
			t87 = ic9055e7edbf5b0da(l, lid0, t28, x0, 40u64);
		}
		let t93 = x2 + splat64(24u64.wrapping_mul(4u64));
		sta_u32(t93, t28, t87);
		let t94: R<2>;
		let t95 = bits(&t28);
		if t95.count_ones() <= 2 {
			let t96 = words4(x0);
			let mut t97 = [0u32; 8];
			let mut t98 = t95;
			while t98 != 0 {
				let j = t98.trailing_zeros() as usize;
				t98 &= t98 - 1;
				let t99 = i020a41f1fc91f3cf(l, lid0, splat(u32::MAX), ((t96[8 + j] as u64) << 32 | t96[j] as u64) as usize as *const u8, 48u64);
				t97[j] = t99;
			}
			t94 = regs2(t97);
		} else {
			t94 = ic9055e7edbf5b0da(l, lid0, t28, x0, 48u64);
		}
		x4 = bsl_r(t28, t94, x4);
	}
	let t100 = live & !t19;
	{
		let t101 = x0 + splat64(36u64);
		x6 = lda_u8(t101, t100);
		let t102 = x0 + splat64(37u64);
		x7 = lda_u8(t102, t100);
		let t103 = x0 + splat64(38u64);
		x8 = lda_u8(t103, t100);
		let t104: R<2> = R(core::array::from_fn(|r| vshlq_u32(x7[r], vdupq_n_s32((4u32 & 31) as i32))));
		let t105 = x6 | t104;
		let t106: R<2> = R(core::array::from_fn(|r| vshlq_u32(x8[r], vdupq_n_s32((8u32 & 31) as i32))));
		let t107 = t105 | t106;
		let t108 = x0 + splat64(10u64);
		let t109 = lda_u8(t108, t100);
		let t110: R<2> = R(core::array::from_fn(|r| vshlq_u32(t109[r], vdupq_n_s32((12u32 & 31) as i32))));
		x9 = t107 | t110;
		x10 = 0u32;
		loop {
			if !(x10 < 4u32) { break; }
			let t111 = x0 + splat64(32u32.wrapping_add(x10) as u64);
			let t112 = lda_u8(t111, t100);
			let t113: R<2> = R(core::array::from_fn(|r| vshlq_u32(t112[r], vdupq_n_s32((16u32.wrapping_add(4u32.wrapping_mul(x10)) & 31) as i32))));
			x9 = x9 | t113;
			let t114 = x10;
			x10 = x10.wrapping_add(1u32);
		}
		let t115 = x2 + splat64(3u64.wrapping_mul(4u64));
		let t116 = splat(16u32);
		sta_u32(t115, t100, t116);
		let t117 = x2 + splat64(4u64.wrapping_mul(4u64));
		sta_u32(t117, t100, x9);
		let t118: R<2>;
		let t119 = bits(&t100);
		if t119.count_ones() <= 2 {
			let t120 = words4(x0);
			let mut t121 = [0u32; 8];
			let mut t122 = t119;
			while t122 != 0 {
				let j = t122.trailing_zeros() as usize;
				t122 &= t122 - 1;
				let t123 = i020a41f1fc91f3cf(l, lid0, splat(u32::MAX), ((t120[8 + j] as u64) << 32 | t120[j] as u64) as usize as *const u8, 44u64);
				t121[j] = t123;
			}
			t118 = regs2(t121);
		} else {
			t118 = ic9055e7edbf5b0da(l, lid0, t100, x0, 44u64);
		}
		let t124 = x2 + splat64(5u64.wrapping_mul(4u64));
		sta_u32(t124, t100, t118);
		let t125 = x2 + splat64(6u64.wrapping_mul(4u64));
		sta_u32(t125, t100, t12);
		let t126 = t12 + x6;
		let t127 = x2 + splat64(7u64.wrapping_mul(4u64));
		sta_u32(t127, t100, t126);
		let t128 = t12 + x6;
		let t129 = t128 + x7;
		let t130 = x2 + splat64(8u64.wrapping_mul(4u64));
		sta_u32(t130, t100, t129);
		let t131 = t12 + x6;
		let t132 = t131 + x7;
		let t133 = t132 + x8;
		let t134 = x2 + splat64(9u64.wrapping_mul(4u64));
		sta_u32(t134, t100, t133);
		let t135: R<2>;
		let t136 = bits(&t100);
		if t136.count_ones() <= 2 {
			let t137 = words4(x0);
			let mut t138 = [0u32; 8];
			let mut t139 = t136;
			while t139 != 0 {
				let j = t139.trailing_zeros() as usize;
				t139 &= t139 - 1;
				let t140 = i020a41f1fc91f3cf(l, lid0, splat(u32::MAX), ((t137[8 + j] as u64) << 32 | t137[j] as u64) as usize as *const u8, 40u64);
				t138[j] = t140;
			}
			t135 = regs2(t138);
		} else {
			t135 = ic9055e7edbf5b0da(l, lid0, t100, x0, 40u64);
		}
		let t141 = x2 + splat64(10u64.wrapping_mul(4u64));
		sta_u32(t141, t100, t135);
		x11 = 0u32;
		loop {
			if !(x11 < 8u32) { break; }
			let t142: R<2>;
			let t143 = bits(&t100);
			if t143.count_ones() <= 2 {
				let t144 = words4(x0);
				let mut t145 = [0u32; 8];
				let mut t146 = t143;
				while t146 != 0 {
					let j = t146.trailing_zeros() as usize;
					t146 &= t146 - 1;
					let t147 = i020a41f1fc91f3cf(l, lid0, splat(u32::MAX), ((t144[8 + j] as u64) << 32 | t144[j] as u64) as usize as *const u8, 48u32.wrapping_add(4u32.wrapping_mul(x11)) as u64);
					t145[j] = t147;
				}
				t142 = regs2(t145);
			} else {
				t142 = ic9055e7edbf5b0da(l, lid0, t100, x0, 48u32.wrapping_add(4u32.wrapping_mul(x11)) as u64);
			}
			let t148 = x2 + splat64((11u32.wrapping_add(x11) as u64).wrapping_mul(4u64));
			sta_u32(t148, t100, t142);
			let t149 = x11;
			x11 = x11.wrapping_add(1u32);
		}
		let t150: R<2>;
		let t151 = bits(&t100);
		if t151.count_ones() <= 2 {
			let t152 = words4(x0);
			let mut t153 = [0u32; 8];
			let mut t154 = t151;
			while t154 != 0 {
				let j = t154.trailing_zeros() as usize;
				t154 &= t154 - 1;
				let t155 = i020a41f1fc91f3cf(l, lid0, splat(u32::MAX), ((t152[8 + j] as u64) << 32 | t152[j] as u64) as usize as *const u8, 80u64);
				t153[j] = t155;
			}
			t150 = regs2(t153);
		} else {
			t150 = ic9055e7edbf5b0da(l, lid0, t100, x0, 80u64);
		}
		let t156 = x2 + splat64(24u64.wrapping_mul(4u64));
		sta_u32(t156, t100, t150);
		let t157: R<2>;
		let t158 = bits(&t100);
		if t158.count_ones() <= 2 {
			let t159 = words4(x0);
			let mut t160 = [0u32; 8];
			let mut t161 = t158;
			while t161 != 0 {
				let j = t161.trailing_zeros() as usize;
				t161 &= t161 - 1;
				let t162 = i020a41f1fc91f3cf(l, lid0, splat(u32::MAX), ((t159[8 + j] as u64) << 32 | t159[j] as u64) as usize as *const u8, 84u64);
				t160[j] = t162;
			}
			t157 = regs2(t160);
		} else {
			t157 = ic9055e7edbf5b0da(l, lid0, t100, x0, 84u64);
		}
		x4 = bsl_r(t100, t157, x4);
	}
	let t163: R<2> = lo(x4);
	let t164 = lt64(cat_w(t163, Z2), x1);
	let mut t165 = Z2;
	let t166 = live & t164;
	let t167 = live & !t164;
	{
		let t168 = splat(7u32);
		let t169 = x4 + t168;
		let t170: R<2> = R(core::array::from_fn(|r| vshlq_u32(t169[r], vdupq_n_s32(-3))));
		let t171 = splat(8u32);
		let t172 = t170 * t171;
		t165 = bsl_r(t166, t172, t165);
	}
	{
		let t173 = Z2;
		t165 = bsl_r(t167, t173, t165);
	}
	let t174 = x2 + splat64(30u64.wrapping_mul(4u64));
	sta_u32(t174, live, t165);
}

/// `rr_string`.
pub(super) unsafe fn idce04577c02d9052(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<4>) -> R<2> {
	let mut x4_16: bool = false;
	let mut x4_17: u8 = 0;
	let mut x4_18: u16 = 0;
	let mut x4_20: u32 = 0;
	let [mut x3_8, mut x4_8, mut x3_12, mut x4_12] = [Z2; 4];
	let [mut x3_0, mut x4_0] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = ia5e1fb37fb17acf3(l, lid0, live, x0, x1);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x3_0 = ld_u64((t0.as_ptr() as *const u8) as *const u8, t2, 24);
	let t3 = addrs_w(x3_0, live);
	let t4 = ix_on(live, t1);
	x3_8 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(8) as *const u8, t4, 24);
	let t5 = ix_on(live, t1);
	x3_12 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(12) as *const u8, t5, 24);
	let t6 = i09defec436cd3d48(l, lid0, live, x0, x1);
	let t7 = splat(46u32);
	let t8 = cne_r(t6, t7);
	let t9 = x3_12 - x3_8;
	let t10 = splat(2u32);
	let t11 = clt_r(t9, t10);
	let t12 = t8 | t11;
	let t13: R<2> = lo(x3_8);
	let t14 = x3_0 + cat_w(t13, Z2);
	let t15 = lda_u8(t14, live);
	let t16 = splat(34i32 as u32);
	let t17 = cne_r(t15, t16);
	let t18 = t12 | t17;
	let t19 = splat(1u32);
	let t20 = x3_12 - t19;
	let t21: R<2> = lo(t20);
	let t22 = x3_0 + cat_w(t21, Z2);
	let t23 = lda_u8(t22, live);
	let t24 = cne_r(t23, t16);
	let t25 = t18 | t24;
	let t26 = live & t25;
	{
		let t27 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t26, t27, res);
		live = live & !t26;
	}
	if any(&live) {
		x4_0 = splat64((0usize as *const u8) as usize as u64);
		let t28 = addrs_w(x4_0, live);
		let t29 = Z2;
		x4_8 = t29;
		x4_12 = t29;
		x4_16 = false;
		x4_17 = 0u8;
		x4_18 = 0u16;
		x4_20 = 0u32;
		x4_0 = x3_0;
		let t30 = addrs_w(x4_0, live);
		x4_8 = x3_8 + t19;
		x4_12 = x3_12 - t19;
		x4_16 = 1i32 != 0;
		sta_u64(x2, live, x4_0);
		let t31 = x2 + splat64(8u64);
		sta_u32(t31, live, x4_8);
		let t32 = x2 + splat64(12u64);
		sta_u32(t32, live, x4_12);
		let t33 = x2 + splat64(16u64);
		let t34 = words4(t33);
		let t35 = words2(live);
		for j in 0..8 { if t35[j] != 0 { ((((t34[8 + j] as u64) << 32 | t34[j] as u64) as usize as *const u8) as *mut u8).write_unaligned(x4_16 as u8); } }
		let t36 = x2 + splat64(17u64);
		let t37 = splat(x4_17 as u32);
		sta_u8(t36, live, t37);
		let t38 = x2 + splat64(18u64);
		let t39 = splat(x4_18 as u32);
		sta_u16(t38, live, t39);
		let t40 = x2 + splat64(20u64);
		let t41 = splat(x4_20);
		sta_u32(t40, live, t41);
		let mut t42 = [[0u8; 24]; 8];
		let t43 = words4(x4_0);
		let t44 = words2(x4_8);
		let t45 = words2(x4_12);
		for j in 0..8 { (t42[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t43[8 + j] as u64) << 32 | t43[j] as u64) as usize as *const u8); (t42[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t44[j]); (t42[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t45[j]); (t42[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x4_16); (t42[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x4_17); (t42[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x4_18); (t42[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x4_20); }
		let t46: R<2>;
		let t47 = bits(&live);
		if t47.count_ones() <= 2 {
			let mut t48 = [0u32; 8];
			let mut t49 = t47;
			while t49 != 0 {
				let j = t49.trailing_zeros() as usize;
				t49 &= t49 - 1;
				let t50: *const u8 = ((t42.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
				let t51 = i27b3db16f66a4b2f(l, lid0, splat(u32::MAX), t50);
				t48[j] = vgetq_lane_u32::<0>(t51[0]);
			}
			t46 = regs2(t48);
		} else {
			t46 = if2bedaee70eec559(l, lid0, live, t42.as_ptr() as *const u8, 0u32);
		}
		res = bsl_r(live, t46, res);
		live = live & !live;
	}
	res
}

/// `is_delta`.
#[inline]
pub(super) unsafe fn idd17666eae9f8eed(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(328usize) as *const u32).read_unaligned() == 810440018u32;
	return res;
}

/// `rec_b`.
pub(super) unsafe fn idd9cb147293cdf05(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t1, 352);
	let t3 = splat(2u32);
	let t4 = t3 * x1;
	let t5 = t4 + x2;
	let t6 = ix_on(live, t0);
	let t7 = ld_u32(x0b.wrapping_add(92u64 as usize) as *const u8, t6, 352);
	let t8 = t5 * t7;
	let t9 = t8 + x3;
	let t10 = splat(64u32);
	let t11 = t9 * t10;
	res = t2 + t11;
	return res;
}

/// `wv_own_set_chain`.
pub(super) unsafe fn idda97b4c84ffd154(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let [mut x1, mut x2, mut x3, mut x4] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t1, 256);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t3, 256);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x0b.wrapping_add(200u64 as usize) as *const u8, t5, 256);
	let t7 = Z2;
	let t8 = i3440cf059c1b5924(l, lid0, live, t4, t6, t7);
	let t9: R<2> = lo(t8);
	let t10 = t2 + cat_w(t9, Z2);
	x1 = lda_u32(t10, live);
	let t11 = ix_on(live, t0);
	let t12 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t11, 256);
	let t13 = ix_on(live, t0);
	let t14 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t13, 256);
	let t15 = ix_on(live, t0);
	let t16 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t15, 256);
	let t17 = i3235ebf0dfd9f4aa(l, lid0, live, t16, x1);
	let t18 = splat(24u32);
	let t19 = t17 + t18;
	let t20: R<2> = lo(t19);
	let t21 = t14 + cat_w(t20, Z2);
	let t22 = lda_u32(t21, live);
	x2 = i5ad524bd31389b49(l, lid0, live, t12, x1, t22);
	let t23 = ix_on(live, t0);
	let t24 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t23, 256);
	let t25 = i57573a10148c7564(l, lid0, live, t24, x2);
	let t26 = splat(6u32);
	let t27 = cne_r(t25, t26);
	let t28 = live & !t27;
	let mut t29: R<2> = t27;
	if any(&t28) {
		let t30 = ix_on(t28, t0);
		let t31 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t30, 256);
		let t32: R<2>;
		let t33 = bits(&t28);
		if t33.count_ones() <= 2 {
			let t34 = words4(t31);
			let t35 = words2(x2);
			let mut t36 = [0u32; 8];
			let mut t37 = t33;
			while t37 != 0 {
				let j = t37.trailing_zeros() as usize;
				t37 &= t37 - 1;
				let t38 = i6e4935fbf878fea9(l, lid0, splat(u32::MAX), ((t34[8 + j] as u64) << 32 | t34[j] as u64) as usize as *const u8, t35[j]);
				t36[j] = if t38 { u32::MAX } else { 0 };
			}
			t32 = regs2(t36);
		} else {
			t32 = ib20786128e90e4c4(l, lid0, t28, t31, x2);
		}
		t29 = bsl_r(t28, t32, t29);
	}
	let t39 = live & t29;
	{
		let t40 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t39, t40, res);
		live = live & !t39;
	}
	if any(&live) {
		let t41 = ix_on(live, t0);
		let t42 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t41, 256);
		let t43 = ix_on(live, t0);
		let t44 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t43, 256);
		let t45: R<2>;
		let t46 = bits(&live);
		if t46.count_ones() <= 2 {
			let t47 = words4(t44);
			let t48 = words2(x2);
			let mut t49 = [0u32; 8];
			let mut t50 = t46;
			while t50 != 0 {
				let j = t50.trailing_zeros() as usize;
				t50 &= t50 - 1;
				let t51 = i363b06b5ed58c25c(l, lid0, splat(u32::MAX), ((t47[8 + j] as u64) << 32 | t47[j] as u64) as usize as *const u8, t48[j]);
				t49[j] = t51;
			}
			t45 = regs2(t49);
		} else {
			t45 = id903ea0259d66032(l, lid0, live, t44, x2);
		}
		let t52: R<2>;
		let t53 = bits(&live);
		if t53.count_ones() <= 2 {
			let t54 = words4(t42);
			let t55 = words2(t45);
			let mut t56 = [0u32; 8];
			let mut t57 = t53;
			while t57 != 0 {
				let j = t57.trailing_zeros() as usize;
				t57 &= t57 - 1;
				let t58 = i2b9699e1792e407b(l, lid0, splat(u32::MAX), ((t54[8 + j] as u64) << 32 | t54[j] as u64) as usize as *const u8, t55[j]);
				t56[j] = vgetq_lane_u32::<0>(t58[0]);
			}
			t52 = regs2(t56);
		} else {
			t52 = i1a46d011370c78c3(l, lid0, live, t42, t45);
		}
		x3 = t52;
		let t59 = splat(4294967295u32);
		let t60 = ceq_r(x3, t59);
		let mut t61 = Z2;
		let t62 = live & t60;
		let t63 = live & !t60;
		{
			t61 = bsl_r(t62, t59, t61);
		}
		if any(&t63) {
			let t64 = ix_on(t63, t0);
			let t65 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t64, 256);
			let t66: R<2>;
			let t67 = bits(&t63);
			if t67.count_ones() <= 2 {
				let t68 = words4(t65);
				let t69 = words2(x3);
				let mut t70 = [0u32; 8];
				let mut t71 = t67;
				while t71 != 0 {
					let j = t71.trailing_zeros() as usize;
					t71 &= t71 - 1;
					let t72: *const u8 = (x0b.wrapping_add(208u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256));
					let t73 = i7c39b2c8a27be3d3(l, lid0, splat(u32::MAX), ((t68[8 + j] as u64) << 32 | t68[j] as u64) as usize as *const u8, t72, t69[j]);
					t70[j] = t73;
				}
				t66 = regs2(t70);
			} else {
				t66 = i2b2ca66abf4c9f9f(l, lid0, t63, t65, x0b.wrapping_add(208u64 as usize), x0i, x3);
			}
			t61 = bsl_r(t63, t66, t61);
		}
		x4 = t61;
		let t74 = cne_r(x4, t59);
		let t75 = live & t74;
		let mut t76: R<2> = t74;
		if any(&t75) {
			let t77 = ix_on(t75, t0);
			let t78 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t77, 256);
			let t79 = ix_on(t75, t0);
			let t80 = ld_u32(x0b.wrapping_add(208u64 as usize).wrapping_add(28u64 as usize) as *const u8, t79, 256);
			let t81 = splat(8u32);
			let t82 = t80 * t81;
			let t83 = t82 + x4;
			let t84: R<2>;
			let t85 = bits(&t75);
			if t85.count_ones() <= 2 {
				let t86 = words4(t78);
				let t87 = words2(t83);
				let mut t88 = [0u32; 8];
				let mut t89 = t85;
				while t89 != 0 {
					let j = t89.trailing_zeros() as usize;
					t89 &= t89 - 1;
					let t90 = icc4d9245d95b658a(l, lid0, splat(u32::MAX), ((t86[8 + j] as u64) << 32 | t86[j] as u64) as usize as *const u8, t87[j]);
					t88[j] = if t90 { u32::MAX } else { 0 };
				}
				t84 = regs2(t88);
			} else {
				t84 = i8012ae76150c141c(l, lid0, t75, t78, t83);
			}
			t76 = bsl_r(t75, t84, t76);
		}
		res = bsl_r(live, t76, res);
		live = live & !live;
	}
	res
}

/// `replace_group`.
pub(super) unsafe fn iddcdddd99d7b9a53(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: u32, x5: u32, shared: *const u8, shared_x7: *const u8) {
    let a0: u64 = (x1 as *const u64).read_unaligned();
    let a1: u32 = (x1.wrapping_add(28usize) as *const u32).read_unaligned();
    let a2: u32 = (x1.wrapping_add(24usize) as *const u32).read_unaligned();
    let a3: u32 = (x1.wrapping_add(16usize) as *const u32).read_unaligned();
    let a4: u32 = (x1.wrapping_add(20usize) as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let [mut x10, mut x15, mut x18, mut x22, mut x19_0, mut x23_0, mut x19_4, mut x23_4] = [Z2; 8];
	let mut live = splat(u32::MAX);
	x8 = a0 as u32;
	let t0: u32;
	if ((a1) != (0u32)) {
		t0 = 0u32;
	} else {
		t0 = ib982d6185cf64269(l, lid0, splat(u32::MAX), x2);
	}
	x9 = t0;
	let t1 = Z2;
	x10 = t1;
	let mut t2: bool = a2 != 0u32;
	if !t2 {
		t2 = a1 != 0u32;
	}
	let mut t3: bool = t2;
	if t3 {
		t3 = x8 != 4294967295u32;
	}
	let t4: u32;
	if t3 {
		t4 = i8814d466cdc1eeaa(l, lid0, splat(u32::MAX), x0, x8);
	} else {
		t4 = 0u32;
	}
	x11 = t4;
	x12 = x4;
	loop {
		let t5 = iota(x12);
		let t6 = splat(x11);
		let t7 = clt_r(t5, t6);
		if !all(&t7) { break; }
		let t8 = ic291fb63301ebf91(l, lid0, splat(u32::MAX), x0, x8, x12, x2, a3, a1, 0u64 as u64 as usize as *const u8, t1);
		x10 = x10 + t8;
		x12 = x12.wrapping_add(x5);
	}
	let mut t9 = live;
	loop {
		let t10 = iota(x12);
		let t11 = splat(x11);
		let t12 = clt_r(t10, t11);
		t9 = t9 & t12;
		if !any(&t9) { break; }
		let t13 = ic291fb63301ebf91(l, lid0, t9, x0, x8, x12, x2, a3, a1, 0u64 as u64 as usize as *const u8, t1);
		let t14 = x10 + t13;
		x10 = bsl_r(t9, t14, x10);
		let t15 = t9 & live;
		x12 = x12.wrapping_add(x5);
	}
	x13 = x4;
	loop {
		let t16 = iota(x13);
		let t17 = splat(x9);
		let t18 = clt_r(t16, t17);
		if !all(&t18) { break; }
		let t19 = ibda2605735634088(l, lid0, splat(u32::MAX), x0, x8, x2, x13, a3, a4, 0u64 as u64 as usize as *const u8, t1);
		x10 = x10 + t19;
		x13 = x13.wrapping_add(x5);
	}
	let mut t20 = live;
	loop {
		let t21 = iota(x13);
		let t22 = splat(x9);
		let t23 = clt_r(t21, t22);
		t20 = t20 & t23;
		if !any(&t20) { break; }
		let t24 = ibda2605735634088(l, lid0, t20, x0, x8, x2, x13, a3, a4, 0u64 as u64 as usize as *const u8, t1);
		let t25 = x10 + t24;
		x10 = bsl_r(t20, t25, x10);
		let t26 = t20 & live;
		x13 = x13.wrapping_add(x5);
	}
	let t27 = i2a34cd348d0cbfa9(l, lid0, splat(u32::MAX), x10, x4, x5, shared);
	x10 = splat(t27);
	if (((x4) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 7))) {
	} else {
		let t28 = iota(x4);
		let t29 = ceq_r(t28, t1);
		let t30 = live & t29;
		{
			let t31 = splat64(x3 as usize as u64);
			let t32 = i40237ba8c1f6ecbd(l, lid0, t30, t31, x10);
			let t33 = bits(&t30);
			if t33 != 0 {
			    let j = 31 - t33.leading_zeros() as usize;
			    (shared_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t32)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x14 = (shared_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	x15 = t1;
	x16 = 0u32;
	loop {
		if !(x16 < x11) { break; }
		x17 = x4.wrapping_add(x16);
		let t34 = iota(x17);
		let t35 = splat(x11);
		let t36 = clt_r(t34, t35);
		let mut t37 = Z2;
		let t38 = !t36;
		if any(&t36) {
			let t39 = ic291fb63301ebf91(l, lid0, t36, x0, x8, x17, x2, a3, a1, 0u64 as u64 as usize as *const u8, t1);
			t37 = bsl_r(t36, t39, t37);
		}
		{
			t37 = bsl_r(t38, t1, t37);
		}
		x18 = t37;
		let t40 = idb5e05d71bba5f16(l, lid0, splat(u32::MAX), x18, x4, x5, shared);
		let t41 = iota(0u32);
		x19_0 = ld_u32((t40.as_ptr() as *const u8) as *const u8, t41, 8);
		x19_4 = ld_u32((t40.as_ptr() as *const u8).wrapping_add(4) as *const u8, t41, 8);
		let t42 = cne_r(x18, t1);
		let t43 = splat(if x14 != 4294967295u32 { u32::MAX } else { 0 });
		let t44 = t42 & t43;
		if any(&t44) {
			let t45 = splat(x14);
			let t46 = t45 + x15;
			let t47 = t46 + x19_0;
			let t48 = ic291fb63301ebf91(l, lid0, t44, x0, x8, x17, x2, a3, a1, x3, t47);
		}
		x15 = x15 + x19_4;
		x16 = x16.wrapping_add(x5);
	}
	x20 = 0u32;
	loop {
		if !(x20 < x9) { break; }
		x21 = x4.wrapping_add(x20);
		let t49 = iota(x21);
		let t50 = splat(x9);
		let t51 = clt_r(t49, t50);
		let mut t52 = Z2;
		let t53 = !t51;
		if any(&t51) {
			let t54 = ibda2605735634088(l, lid0, t51, x0, x8, x2, x21, a3, a4, 0u64 as u64 as usize as *const u8, t1);
			t52 = bsl_r(t51, t54, t52);
		}
		{
			t52 = bsl_r(t53, t1, t52);
		}
		x22 = t52;
		let t55 = idb5e05d71bba5f16(l, lid0, splat(u32::MAX), x22, x4, x5, shared);
		let t56 = iota(0u32);
		x23_0 = ld_u32((t55.as_ptr() as *const u8) as *const u8, t56, 8);
		x23_4 = ld_u32((t55.as_ptr() as *const u8).wrapping_add(4) as *const u8, t56, 8);
		let t57 = cne_r(x22, t1);
		let t58 = splat(if x14 != 4294967295u32 { u32::MAX } else { 0 });
		let t59 = t57 & t58;
		if any(&t59) {
			let t60 = splat(x14);
			let t61 = t60 + x15;
			let t62 = t61 + x23_0;
			let t63 = ibda2605735634088(l, lid0, t59, x0, x8, x2, x21, a3, a4, x3, t62);
		}
		x15 = x15 + x23_4;
		x20 = x20.wrapping_add(x5);
	}
}

/// `k0_pass_scan_inner`.
pub(super) unsafe fn iddeb4ee7f1492f5a(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, shared: *const u8, shared_x28: *const u8, x29: u32, x30: u32, x31: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x46: [R<4>; 25] = [Z4; 25];
	let mut x50 = [[0u8; 136]; 8];
	let mut x51: [R<2>; 8] = [Z2; 8];
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: bool = false;
	let mut x37: *const u8 = core::ptr::null();
	let mut x38: *const u8 = core::ptr::null();
	let mut x39: *const u8 = core::ptr::null();
	let mut x40: u32 = 0;
	let mut x41: u32 = 0;
	let mut x42: u32 = 0;
	let mut x43: u32 = 0;
	let mut x44: u32 = 0;
	let mut x45: u32 = 0;
	let mut x52: u32 = 0;
	let mut x53: u32 = 0;
	let mut x54: u32 = 0;
	let mut x55: u32 = 0;
	let mut x59: u32 = 0;
	let mut x61: u32 = 0;
	let mut x62: u32 = 0;
	let [mut x47, mut x48, mut x49, mut x56, mut x58, mut x60, mut x57_0, mut x57_4] = [Z2; 8];
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
	x33 = i1cd563c92c82b2cd(l, lid0, arg5, ph, x29);
	if ((x33) == (4294967295u32)) {
		return;
	}
	x34 = i4c2ae06c35142095(l, lid0, arg5, ph, x33);
	arg1 = arg1.wrapping_add(((x33.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x33.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x33.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x33.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x35 = x29.wrapping_sub(x34);
	if (((x30) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x30) as u64) || ((0u32) as u64) > ((x30) as u64 + 7))) {
	} else {
		let t1 = iota(x30);
		let t2 = Z2;
		let t3 = ceq_r(t1, t2);
		let t4 = live & t3;
		{
			let mut t5 = splat(if x35 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x35) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t6: R<2>;
				let t7 = bits(&t4);
				let mut t8 = [0u32; 8];
				let mut t9 = t7;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
					t8[j] = if t10 { u32::MAX } else { 0 };
				}
				t6 = regs2(t8);
				t5 = t6;
			}
			let mut t11 = Z2;
			let t12 = t4 & t5;
			let t13 = t4 & !t5;
			{
				let t14 = splat(1u32);
				t11 = bsl_r(t12, t14, t11);
			}
			{
				t11 = bsl_r(t13, t2, t11);
			}
			let t15 = bits(&t4);
			if t15 != 0 {
			    let j = 31 - t15.leading_zeros() as usize;
			    (shared.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t11)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x36 = (shared.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	if x36 {
		return;
	}
	x37 = if229e26828adcf7e(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x38 = i37de4d65f9a48ba9(l, lid0, splat(u32::MAX), t0.as_ptr(), arg2);
	x39 = if229e26828adcf7e(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x40 = i6416d751ff0676a5(l, lid0, splat(u32::MAX), x38);
	x41 = i1bb0b02f9dad0f9f(l, lid0, splat(u32::MAX), x37, x40);
	x42 = 4294967295u32;
	x43 = 0u32;
	loop {
		if !(x43 < x41) { break; }
		x44 = x30.wrapping_add(x43);
		let t16 = iota(x44);
		let t17 = splat(x41);
		let t18 = clt_r(t16, t17);
		let mut t19: R<2> = t18;
		if any(&t18) {
			let t20: R<2>;
			let t21 = bits(&t18);
			if t21.count_ones() <= 2 {
				let mut t22 = [0u32; 8];
				let mut t23 = t21;
				while t23 != 0 {
					let j = t23.trailing_zeros() as usize;
					t23 &= t23 - 1;
					let t24 = ia4ac07dfdbc72a06(l, lid0, splat(u32::MAX), x40);
					t22[j] = t24;
				}
				t20 = regs2(t22);
			} else {
				let t25 = ia4ac07dfdbc72a06(l, lid0, t18, x40);
				t20 = splat(t25);
			}
			let t26: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x44.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))));
			let t27 = t20 + t26;
			let t28 = ix_on(t18, t27);
			let t29 = ld_u32(x37 as *const u8, t28, 1);
			let t30 = splat(4294967295u32);
			let t31 = ceq_r(t29, t30);
			t19 = bsl_r(t18, t31, t19);
		}
		let mut t32 = Z2;
		let t33 = !t19;
		{
			t32 = bsl_r(t19, t16, t32);
		}
		{
			let t34 = splat(4294967295u32);
			t32 = bsl_r(t33, t34, t32);
		}
		x45 = i022f67c35f6e9be6(l, lid0, splat(u32::MAX), t32, x30, x31, shared);
		let t35: u32;
		if ((x45) < (x42)) {
			t35 = x45;
		} else {
			t35 = x42;
		}
		x42 = t35;
		x43 = x43.wrapping_add(x31);
	}
	if ((x42) != (4294967295u32)) {
		if (((x30) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x30) as u64) || ((0u32) as u64) > ((x30) as u64 + 7))) {
			return;
		} else {
			let t36 = iota(x30);
			let t37 = Z2;
			let t38 = cne_r(t36, t37);
			let t39 = live & t38;
			{
				live = live & !t39;
			}
			if any(&live) {
				x48 = splat(4294967295u32);
				let t40 = splat(x42);
				let t41 = t0.as_ptr();
				x49 = i589ce61d8cb07148(l, lid0, live, t41, arg1, arg2, t40, &mut x46, &mut x47);
				let t42 = words2(live);
				for j in 0..8 { if t42[j] != 0 { core::ptr::write_bytes(((x50.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 136); } }
				let t43 = words2(live);
				for j in 0..8 { if t43[j] != 0 { core::ptr::write_bytes(((x50.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 32); } }
				let t44 = iota(0u32);
				let t45 = words2(t44);
				stj_u32(live, t37, |j| ((x50.as_mut_ptr() as *const u8) as *mut u8).add(t45[j] as usize * 136));
				let t46 = words2(live);
				for j in 0..8 { if t46[j] != 0 { core::ptr::write_bytes(((x50.as_mut_ptr() as *const u8).wrapping_add(32) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 32); } }
				let t47 = words2(t44);
				stj_u32(live, t37, |j| ((x50.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t47[j] as usize * 136));
				let t48 = words2(live);
				for j in 0..8 { if t48[j] != 0 { core::ptr::write_bytes(((x50.as_mut_ptr() as *const u8).wrapping_add(64) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 64); } }
				let t49 = splat64(0u64);
				let t50 = words2(t44);
				stj_u64(live, t49, |j| ((x50.as_mut_ptr() as *const u8).wrapping_add(64) as *mut u8).add(t50[j] as usize * 136));
				let t51 = splat(if 0i32 != 0 { 1 } else { 0 });
				let t52 = words2(t44);
				stj_u8(live, t51, |j| ((x50.as_mut_ptr() as *const u8).wrapping_add(128) as *mut u8).add(t52[j] as usize * 136));
				let t53 = splat(0i32 as u32);
				let t54 = words2(t44);
				stj_u32(live, t53, |j| ((x50.as_mut_ptr() as *const u8).wrapping_add(132) as *mut u8).add(t54[j] as usize * 136));
				let t55 = x50.as_mut_ptr() as *const u8;
				let t56 = i7394c89b070e9d33(l, lid0, live, &mut x46, t55, 0u32, x49, &mut x48);
				let t57 = bits(&live);
				if t57 != 0 {
				    let j = 31 - t57.leading_zeros() as usize;
				    (x37.wrapping_add(328usize) as *mut u32).write_unaligned(words2(t56)[j]);
				}
				let t58 = words2(x48);
				let t59 = bits(&live);
				if t59 != 0 { let j = 31 - t59.leading_zeros() as usize; (x37.wrapping_add(320usize) as *mut u64).write_unaligned((t58[j] as usize).wrapping_mul(1) as u64); }
				let t60 = bits(&live);
				if t60 != 0 {
				    let j = 31 - t60.leading_zeros() as usize;
				    (x37.wrapping_add(332usize) as *mut u32).write_unaligned(words2(x47)[j]);
				}
				let t61 = words4(x46[21]);
				let t62 = bits(&live);
				if t62 != 0 { let j = 31 - t62.leading_zeros() as usize; (x37.wrapping_add(344usize) as *mut i64).write_unaligned(((t61[8 + j] as u64) << 32 | t61[j] as u64) as i64); }
				(arg5.wrapping_add(90u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(2147483648u32);
				return;
			}
		}
	}
	if any(&live) {
		x52 = 0u32;
		loop {
			if !(x52 < 8u32) { break; }
			let t63 = (x52 as u64).wrapping_mul(4u64) as usize / 4;
			let t64 = Z2;
			x51[t63] = bsl_r(live, t64, x51[t63]);
			let t65 = x52;
			x52 = x52.wrapping_add(1u32);
		}
		x53 = 0u32;
		loop {
			if !(x53 < x41) { break; }
			x54 = x30.wrapping_add(x53);
			x55 = 0u32;
			loop {
				if !(x55 < 8u32) { break; }
				let t66 = iota(x54);
				let t67 = splat(x41);
				let t68 = clt_r(t66, t67);
				let mut t69 = Z2;
				let t70 = live & t68;
				let t71 = live & !t68;
				if any(&t70) {
					let t72: R<2>;
					let t73 = bits(&t70);
					if t73.count_ones() <= 2 {
						let mut t74 = [0u32; 8];
						let mut t75 = t73;
						while t75 != 0 {
							let j = t75.trailing_zeros() as usize;
							t75 &= t75 - 1;
							let t76 = ia4ac07dfdbc72a06(l, lid0, splat(u32::MAX), x40);
							t74[j] = t76;
						}
						t72 = regs2(t74);
					} else {
						let t77 = ia4ac07dfdbc72a06(l, lid0, t70, x40);
						t72 = splat(t77);
					}
					let t78: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x54.wrapping_mul(8u32).wrapping_add(x55).wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))));
					let t79 = t72 + t78;
					let t80 = ix_on(t70, t79);
					let t81 = ld_u32(x37 as *const u8, t80, 1);
					t69 = bsl_r(t70, t81, t69);
				}
				{
					let t82 = Z2;
					t69 = bsl_r(t71, t82, t69);
				}
				x56 = t69;
				let t83 = idb5e05d71bba5f16(l, lid0, live, x56, x30, x31, shared);
				let t84 = iota(0u32);
				let t85 = ix_on(live, t84);
				x57_0 = ld_u32((t83.as_ptr() as *const u8) as *const u8, t85, 8);
				let t86 = ix_on(live, t84);
				x57_4 = ld_u32((t83.as_ptr() as *const u8).wrapping_add(4) as *const u8, t86, 8);
				let t87 = splat(x41);
				let t88 = clt_r(t66, t87);
				let t89 = live & t88;
				{
					let t90 = (x55 as u64).wrapping_mul(4u64) as usize / 4;
					let t91 = x51[t90] + x57_0;
					let t92: R<2>;
					let t93 = bits(&t89);
					if t93.count_ones() <= 2 {
						let mut t94 = [0u32; 8];
						let mut t95 = t93;
						while t95 != 0 {
							let j = t95.trailing_zeros() as usize;
							t95 &= t95 - 1;
							let t96 = ia4ac07dfdbc72a06(l, lid0, splat(u32::MAX), x40);
							t94[j] = t96;
						}
						t92 = regs2(t94);
					} else {
						let t97 = ia4ac07dfdbc72a06(l, lid0, t89, x40);
						t92 = splat(t97);
					}
					let t98: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x54.wrapping_mul(8u32).wrapping_add(x55).wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))));
					let t99 = t92 + t98;
					let t100 = words2(t99);
					stj_u32(t89, t91, |j| (x37 as *mut u8).add(t100[j] as usize * 1));
				}
				let t101 = (x55 as u64).wrapping_mul(4u64) as usize / 4;
				let t102 = x51[t101] + x57_4;
				x51[t101] = bsl_r(live, t102, x51[t101]);
				let t103 = x55;
				x55 = x55.wrapping_add(1u32);
			}
			x53 = x53.wrapping_add(x31);
		}
		let t104 = iota(x30);
		let t105 = Z2;
		let t106 = ceq_r(t104, t105);
		let t107 = live & t106;
		{
			x58 = t105;
			x59 = 0u32;
			loop {
				if !(x59 < 8u32) { break; }
				let t108 = (x59 as u64).wrapping_mul(4u64) as usize / 4;
				let t109 = ceq_r(x51[t108], t105);
				let mut t110 = Z2;
				let t111 = t107 & t109;
				let t112 = t107 & !t109;
				{
					t110 = bsl_r(t111, t105, t110);
				}
				if any(&t112) {
					let t113: R<4>;
					let t114 = bits(&t112);
					let mut t115 = [0u32; 16];
					let mut t116 = t114;
					while t116 != 0 {
						let j = t116.trailing_zeros() as usize;
						t116 &= t116 - 1;
						let t117: u32 = (arg1.wrapping_add((4u32.wrapping_add(x59) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
						let t118 = if229e26828adcf7e(l, lid0, splat(u32::MAX), t0.as_ptr(), t117);
						let t119: u64 = t118 as usize as u64;
						t115[j] = t119 as u32;
						t115[8 + j] = (t119 >> 32) as u32;
					}
					t113 = regs4(t115);
					let t120 = (x59 as u64).wrapping_mul(4u64) as usize / 4;
					let t121 = i40237ba8c1f6ecbd(l, lid0, t112, t113, x51[t120]);
					t110 = bsl_r(t112, t121, t110);
				}
				x60 = t110;
				let t122 = bits(&t107);
				if t122 != 0 {
				    let j = 31 - t122.leading_zeros() as usize;
				    (shared_x28.wrapping_add((x59 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(x60)[j]);
				}
				let t123 = splat(4294967295u32);
				let t124 = ceq_r(x60, t123);
				let mut t125 = Z2;
				let t126 = t107 & t124;
				let t127 = t107 & !t124;
				{
					t125 = bsl_r(t126, t123, t125);
				}
				{
					let t128 = (x59 as u64).wrapping_mul(4u64) as usize / 4;
					let t129 = x60 + x51[t128];
					t125 = bsl_r(t127, t129, t125);
				}
				let t130 = bits(&t107);
				if t130 != 0 {
				    let j = 31 - t130.leading_zeros() as usize;
				    (x37.wrapping_add((352u32.wrapping_add(4u32.wrapping_mul(x59)) as u64) as usize) as *mut u32).write_unaligned(words2(t125)[j]);
				}
				let t131 = ceq_r(x60, t123);
				let mut t132 = Z2;
				let t133 = t107 & t131;
				let t134 = t107 & !t131;
				{
					t132 = bsl_r(t133, t105, t132);
				}
				{
					let t135 = (x59 as u64).wrapping_mul(4u64) as usize / 4;
					t132 = bsl_r(t134, x51[t135], t132);
				}
				x58 = x58 + t132;
				let t136 = x59;
				x59 = x59.wrapping_add(1u32);
			}
			let t137 = words2(x58);
			let t138 = bits(&t107);
			if t138 != 0 { let j = 31 - t138.leading_zeros() as usize; (x37.wrapping_add(336usize) as *mut u64).write_unaligned((t137[j] as usize).wrapping_mul(1) as u64); }
		}
		i07563fa947a53de0(l, lid0, live);
		x61 = x30;
		let mut t139 = live;
		loop {
			let t140 = iota(x61);
			let t141 = splat(x41);
			let t142 = clt_r(t140, t141);
			t139 = t139 & t142;
			if !any(&t139) { break; }
			x62 = 0u32;
			loop {
				if !(x62 < 8u32) { break; }
				let t143: R<2>;
				if (((shared_x28.wrapping_add((((x62) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (4294967295u32)) {
					t143 = splat(4294967295u32);
				} else {
					let t144: R<2>;
					let t145 = bits(&t139);
					if t145.count_ones() <= 2 {
						let mut t146 = [0u32; 8];
						let mut t147 = t145;
						while t147 != 0 {
							let j = t147.trailing_zeros() as usize;
							t147 &= t147 - 1;
							let t148 = ia4ac07dfdbc72a06(l, lid0, splat(u32::MAX), x40);
							t146[j] = t148;
						}
						t144 = regs2(t146);
					} else {
						let t149 = ia4ac07dfdbc72a06(l, lid0, t139, x40);
						t144 = splat(t149);
					}
					let t150: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x61.wrapping_mul(8u32).wrapping_add(x62).wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))));
					let t151 = t144 + t150;
					let t152 = ix_on(t139, t151);
					let t153 = ld_u32(x37 as *const u8, t152, 1);
					let t154 = splat((shared_x28.wrapping_add((x62 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					t143 = t154 + t153;
				}
				let t155: R<2>;
				let t156 = bits(&t139);
				if t156.count_ones() <= 2 {
					let mut t157 = [0u32; 8];
					let mut t158 = t156;
					while t158 != 0 {
						let j = t158.trailing_zeros() as usize;
						t158 &= t158 - 1;
						let t159 = ia4ac07dfdbc72a06(l, lid0, splat(u32::MAX), x40);
						t157[j] = t159;
					}
					t155 = regs2(t157);
				} else {
					let t160 = ia4ac07dfdbc72a06(l, lid0, t139, x40);
					t155 = splat(t160);
				}
				let t161: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x61.wrapping_mul(8u32).wrapping_add(x62).wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))));
				let t162 = t155 + t161;
				let t163 = words2(t162);
				stj_u32(t139, t143, |j| (x37 as *mut u8).add(t163[j] as usize * 1));
				let t164 = x62;
				x62 = x62.wrapping_add(1u32);
			}
			let t165 = t139 & live;
			x61 = x61.wrapping_add(x31);
		}
	}
}

/// `merge_encwords_inner`.
pub(super) unsafe fn ide204a891807dfc4(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: *const u8 = core::ptr::null();
	let mut x36: u32 = 0;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
	x30 = i1cd563c92c82b2cd(l, lid0, arg5, ph, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i4c2ae06c35142095(l, lid0, arg5, ph, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x32 = x28.wrapping_add(x27.wrapping_sub(x31).wrapping_mul(8u32));
	let t1 = iota(x32);
	let t2 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = cge_r(t1, t2);
	let t4 = !t3;
	let mut t5: R<2> = t3;
	if any(&t4) {
		let t6: R<2>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 8];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t8[j] = if t10 { u32::MAX } else { 0 };
			}
			t6 = regs2(t8);
		} else {
			let t11 = ia64281cdbdba3f28(l, lid0, t4, arg5);
			t6 = splat(if t11 { u32::MAX } else { 0 });
		}
		t5 = bsl_r(t4, t6, t5);
	}
	{
		live = live & !t5;
	}
	if any(&live) {
		let t12 = i8b7ca0d1cd88d51d(l, lid0, live, t0.as_ptr(), arg1, arg2, 0i32 != 0);
		let t13 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t12.as_ptr() as *const u8).wrapping_add(204u64 as usize) as *const u8, t15, 208);
		let t17 = ia57580007c500a69(l, lid0, live, t13, t16);
		x35 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t19 = i85c279888c4e1613(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t20 = i5935b28153691759(l, lid0, live, t18, t12.as_ptr() as *const u8, 0u32, t19);
		let t21 = ia683930e0f316f52(l, lid0, live, t12.as_ptr() as *const u8, 0u32, t17.as_ptr() as *const u8, 0u32, x35, t20.as_ptr() as *const u8, 0u32);
		iaabee2a2a3ed90af(l, lid0, live, t21.as_ptr() as *const u8, 0u32, x35, x32);
	}
}

/// `packed_get`.
pub(super) unsafe fn ide535b85c8040910(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<4> {
	let mut x6 = Z2;
	let [mut x3, mut x4, mut x5, mut x7] = [Z4; 4];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x3 = i22ce7e368ed25e52(l, lid0, live, x0, x2);
	let t0 = addrs_w(x3, live);
	let t1 = x3 + splat64(4u64);
	let t2: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(4u64 as u64 as usize));
	let t3 = ldj_u32(|j| (t2[j] as *const u8) as *const u8);
	let t4 = Z2;
	let t5 = ceq_r(t3, t4);
	let t6 = t5 & live;
	if any(&t6) {
		res = icf7fba870d0e9c63(l, lid0, live, x3, x1);
		return res;
	}
	let t7 = i22ce7e368ed25e52(l, lid0, live, x0, t4);
	x4 = icf7fba870d0e9c63(l, lid0, live, t7, x1);
	let t8 = x3 + splat64(8u64);
	let t9: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(8u64 as u64 as usize));
	x5 = i1f97cc149e811899(l, lid0, live, t8, x1);
	let t10 = x3 + splat64(0u64);
	let t11: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(0u64 as u64 as usize));
	x6 = ldj_u32(|j| (t11[j] as *const u8) as *const u8);
	let t12 = ceq_r(x6, t4);
	let t13 = t12 & live;
	if any(&t13) {
		res = x5 + x4;
		return res;
	}
	let t14 = x3 + splat64(72u64);
	let t15: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(72u64 as u64 as usize));
	let t16 = i1f97cc149e811899(l, lid0, live, t14, x1);
	let t17: R<2> = lo(x6);
	let t18 = shlv64(splat64(1i64 as u64), t17);
	let t19 = t18 - splat64(1i64 as u64);
	let t20 = x4 & t19;
	x7 = t16 + t20;
	let t21: R<2> = lo(x6);
	let t22 = sarv64(x4, t21);
	let t23 = x5 + t22;
	let t24: R<2> = lo(x6);
	let t25 = shlv64(t23, t24);
	res = t25 | x7;
	return res;
}

/// `wave_head_count_items_inner`.
pub(super) unsafe fn ide73b38732cdc50e(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z2;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t1 = iota(gid0);
		let t2 = Z2;
		let t3 = cne_r(t1, t2);
		let t4 = live & t3;
		{
			live = live & !t4;
		}
		if any(&live) {
			if ((ph.k) == (0u32)) {
				let t5 = bits(&live);
				let mut t6 = t5;
				while t6 != 0 {
					let j = t6.trailing_zeros() as usize;
					t6 &= t6 - 1;
					i7d8a7bb2f68accfe(l, lid0, t0.as_ptr());
				}
			}
			x29 = 0u32;
			loop {
				if !(x29 < ph.w) { break; }
				x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t8: R<2>;
					let t9 = bits(&live);
					let mut t10 = [0u32; 8];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x31);
						t10[j] = if t12 { u32::MAX } else { 0 };
					}
					t8 = regs2(t10);
					t7 = !t8;
				}
				x32 = t7;
				let t13 = x32 & live;
				if any(&t13) {
					(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t14 = Z2;
				let t15 = live & x32;
				let t16 = live & !x32;
				if any(&t15) {
					let t17: R<2>;
					let t18 = bits(&t15);
					if t18.count_ones() <= 2 {
						let mut t19 = [0u32; 8];
						let mut t20 = t18;
						while t20 != 0 {
							let j = t20.trailing_zeros() as usize;
							t20 &= t20 - 1;
							let t21: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t23: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t25 = i0f9d610d3f7caa08(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = regs2(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = i0f9d610d3f7caa08(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
						t17 = splat(t30);
					}
					t14 = bsl_r(t15, t17, t14);
				}
				{
					t14 = bsl_r(t16, t2, t14);
				}
				let t31 = bits(&live);
				let t32 = words2(t14);
				let mut t33 = t31;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					i1f8468974e8540cf(l, lid0, x30, ph, t32[j]);
				}
				let t34 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t35 = bits(&live);
			let mut t36 = t35;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				ifa39a623ee81741a(l, lid0, meter, ph);
			}
		}
	}
}

/// `named_row`.
pub(super) unsafe fn ide99eca7a5697f32(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<2>, x3b: *const u8, x3i: u32) -> R<2> {
    let a0: u32 = (x1.wrapping_add(24usize) as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(28usize) as *const u32).read_unaligned();
    let a2: u32 = (x1.wrapping_add(32usize) as *const u32).read_unaligned();
    let a3: u64 = (x1 as *const u64).read_unaligned();
    let a4: u64 = (x1.wrapping_add(8usize) as *const u64).read_unaligned();
	let mut x4 = [0u8; 12];
	let mut x7: [R<4>; 4] = [Z4; 4];
	let mut x9: [R<2>; 3] = [Z2; 3];
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	if any(&live) { core::ptr::write_bytes((x4.as_mut_ptr() as *const u8) as *mut u8, 0, 12); }
	((x4.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(a0);
	((x4.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u32).write_unaligned(a1);
	((x4.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u32).write_unaligned(a2);
	x5 = Z2;
	x6 = 0u32;
	loop {
		if !(x6 < 3u32) { break; }
		x8 = 0u32;
		loop {
			if !(x8 < 4u32) { break; }
			let t0: u32 = ((x4.as_mut_ptr() as *const u8).wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(x8);
			let t1 = splat(a3 as u32);
			let t2 = splat(t0);
			let t3 = i2b13f9cbe198b186(l, lid0, live, x0, t1, x2, t2);
			let t4 = (x8 as u64).wrapping_mul(8u64) as usize / 8;
			x7[t4] = bsl_w(live, t3, x7[t4]);
			let t5 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t6 = splat(a4 as u32);
		let t7 = ic72f4b8c6004d68e(l, lid0, live, x0, t6, &mut x7, &mut x9);
		let t8 = live & t7;
		{
			let t9 = splat(1u32.wrapping_shl(x6 as u32));
			let t10 = x5 | t9;
			x5 = bsl_r(t8, t10, x5);
			let t11 = iota(x3i);
			let t12 = words2(t11);
			stj_u32(t8, x9[0], |j| (x3b.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t12[j] as usize * 12));
		}
		let t13 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = x5;
	return res;
}

/// `atom_mix`.
#[inline]
pub(super) unsafe fn ideda5aa3b0d0b4c7(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	res = core::mem::transmute::<[[u32; 8]; 2], R<4>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_rel_key_mix(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>((0u64 as u64 as usize as *const u8) as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(0u32), ::rerail_ukl_lanes::of64::<u64, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(x0)), ::rerail_ukl_lanes::of64::<u64, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(x1)))));
	return res;
}

/// `is_delta`.
pub(super) unsafe fn idf1bf0d3e4699a50(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(328u64);
	let t1 = lda_u32(t0, live);
	let t2 = splat(810440018u32);
	res = ceq_r(t1, t2);
	return res;
}

/// `k0_pass_stmts_items_n`.
pub(super) unsafe fn idf35dccfa457650a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: *const u8 = core::ptr::null();
	let mut x7: *const u8 = core::ptr::null();
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x6 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = i37de4d65f9a48ba9(l, lid0, live, x0, x2);
	x8 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x9 = i6416d751ff0676a5(l, lid0, live, x7);
	x10 = 0u32;
	x11 = 0u32;
	loop {
		if !(x11 < x9) { break; }
		x10 = x10.wrapping_add((x6.wrapping_add((400u32.wrapping_add(4u32.wrapping_mul(x11)) as u64) as usize) as *const u32).read_unaligned());
		let t0 = x11;
		x11 = x11.wrapping_add(1u32);
	}
	(x6.wrapping_add((400u32.wrapping_add(4u32.wrapping_mul(x9)) as u64) as usize) as *mut u32).write_unaligned(x10);
	res = x9;
	return res;
}

/// `wv_run_get`.
#[inline]
pub(super) unsafe fn idf54c48554557a98(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32) -> i64 {
	let mut live = k;
	let mut res: i64 = 0;
	let t0 = ice4b29b35e9a9851(l, lid0, live, x0, x1, x2);
	res = i6f40dc79b0e1cf37(l, lid0, live, t0, x3 & 268435455u32, x4);
	return res;
}

/// `desc_row`.
pub(super) unsafe fn idfa1a83c27d7ed48(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> *const u8 {
	let mut x2: u32 = 0;
	let mut x3: *const u8 = core::ptr::null();
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	x2 = (x0 as *const u32).read_unaligned();
	x3 = x0.wrapping_add(8usize);
	x4 = 0u32;
	x5 = x2;
	loop {
		if !(x4 < x5) { break; }
		x6 = x4.wrapping_add(x5).checked_div(2u32).unwrap_or(0);
		if (((x3.wrapping_add((((x6) as u64)).wrapping_mul(32u64) as usize) as *const u32).read_unaligned()) < (x1)) {
			x4 = x6.wrapping_add(1u32);
		} else {
			x5 = x6;
		}
	}
	let mut t0: bool = x4 < x2;
	if t0 {
		t0 = (x3.wrapping_add((x4 as u64).wrapping_mul(32u64) as usize) as *const u32).read_unaligned() == x1;
	}
	let t1: *const u8;
	if t0 {
		t1 = x3.wrapping_add((x4 as u64).wrapping_mul(32u64) as usize);
	} else {
		t1 = 0u64 as u64 as usize as *const u8;
	}
	res = t1;
	return res;
}

/// `wave_join_count_inner`.
pub(super) unsafe fn idfa30e6099272ea7(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: *const u8 = core::ptr::null();
	let mut x34: *const u8 = core::ptr::null();
	let mut x36: u32 = 0;
	let [mut x35, mut x37] = [Z2; 2];
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
	x30 = i1cd563c92c82b2cd(l, lid0, arg5, ph, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i4c2ae06c35142095(l, lid0, arg5, ph, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x32 = x28.wrapping_add(x27.wrapping_sub(x31).wrapping_mul(8u32));
	let t1 = iota(x32);
	let t2 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = cge_r(t1, t2);
	let t4 = !t3;
	let mut t5: R<2> = t3;
	if any(&t4) {
		let t6: R<2>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 8];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t8[j] = if t10 { u32::MAX } else { 0 };
			}
			t6 = regs2(t8);
		} else {
			let t11 = ia64281cdbdba3f28(l, lid0, t4, arg5);
			t6 = splat(if t11 { u32::MAX } else { 0 });
		}
		t5 = bsl_r(t4, t6, t5);
	}
	{
		live = live & !t5;
	}
	if any(&live) {
		x33 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x34 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t12 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x35 = i6e2333e4d98b90e2(l, lid0, live, x33, t12, x34, x32, (arg2 as *const u32).read_unaligned(), 2u32);
		let t13 = splat(4294967295u32);
		let t14 = ceq_r(x35, t13);
		let t15 = live & t14;
		{
			live = live & !t15;
		}
		if any(&live) {
			let t16 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t17 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t18 = i3155d5f1660c1e67(l, lid0, live, arg1, t16, t17, 8u32, (arg2.wrapping_add(12usize) as *const u32).read_unaligned(), (arg2.wrapping_add(8usize) as *const u32).read_unaligned());
			let t19 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t20 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t21 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t22 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t23 = splat64(0u64);
			let t24 = Z2;
			x37 = i640b85936849fe70(l, lid0, live, t0.as_ptr(), x33, t19, t20, t21, t22, t18.as_ptr(), x34, x32, x35, 2u32, t23, t24);
			let t25 = splat(536870912u32);
			let t26 = t25 | x37;
			let t27 = splat64(x34 as usize as u64);
			let t28 = splat(3u32);
			let t29 = i3440cf059c1b5924(l, lid0, live, t27, t1, t28);
			let t30 = words2(t29);
			stj_u32(live, t26, |j| (x34 as *mut u8).add(t30[j] as usize * 1));
		}
	}
}

/// `atoms_find`.
pub(super) unsafe fn idfd2509a171d008f(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<4>) -> R<2> {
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
	let mut t4 = live;
	loop {
		let t5 = splat(if true { u32::MAX } else { 0 });
		t4 = t4 & t5;
		if !any(&t4) { break; }
		let t6 = splat(8u32);
		let t7 = t6 * x8;
		let t8 = splat(x6);
		let t9 = t8 + t7;
		let t10 = ix_on(t4, t9);
		x9 = ld_u32(a0 as *const u8, t10, 1);
		let t11 = Z2;
		let t12 = ceq_r(x9, t11);
		let t13 = t4 & t12;
		{
			let t14 = splat(4294967295u32);
			res = bsl_r(t13, t14, res);
			live = live & !t13;
		}
		let t15 = t4 & live;
		if any(&t15) {
			let t16 = splat(1u32);
			x10 = x9 - t16;
			let t17 = t6 * x8;
			let t18 = splat(x6);
			let t19 = t18 + t17;
			let t20 = splat(4u32);
			let t21 = t19 + t20;
			let t22 = ix_on(t15, t21);
			let t23 = ld_u32(a0 as *const u8, t22, 1);
			let t24 = ceq_r(t23, x7);
			let t25 = splat(x3);
			let t26 = cge_r(x10, t25);
			let t27 = t24 & t26;
			let t28 = splat(x4);
			let t29 = clt_r(x10, t28);
			let t30 = t27 & t29;
			let t31 = t15 & t30;
			let mut t32: R<2> = t30;
			if any(&t31) {
				let t33 = splat(x3);
				let t34 = x10 - t33;
				let t35: R<2>;
				let t36 = bits(&t31);
				if t36.count_ones() <= 2 {
					let t37 = words2(t34);
					let mut t38 = [0u32; 8];
					let mut t39 = t36;
					while t39 != 0 {
						let j = t39.trailing_zeros() as usize;
						t39 &= t39 - 1;
						let t40 = i9a19e449c4feb9f0(l, lid0, splat(u32::MAX), x0, t37[j], (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(32)));
						t38[j] = vgetq_lane_u32::<0>(t40[0]);
					}
					t35 = regs2(t38);
				} else {
					t35 = i53bfdeb20d1674fd(l, lid0, t31, x0, t34, x1b, x1i);
				}
				t32 = bsl_r(t31, t35, t32);
			}
			let t41 = t15 & t32;
			{
				res = bsl_r(t41, x10, res);
				live = live & !t41;
			}
		}
		let t42 = t4 & live;
		let t43 = splat(1u32);
		let t44 = x8 + t43;
		let t45 = splat(x5);
		x8 = t44 & t45;
		t4 = t4 & live;
	}
	res
}

/// `delta_group_scan`.
pub(super) unsafe fn idfe7fdea39643abe(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: u32, shared: *const u8) -> R<2> {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let [mut x6, mut x9, mut x10_0, mut x10_4] = [Z2; 4];
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	let t0 = Z2;
	x6 = t0;
	x7 = 0u32;
	loop {
		if !(x7 < x2) { break; }
		x8 = x3.wrapping_add(x7);
		let t1 = iota(x8);
		let t2 = splat(x2);
		let t3 = clt_r(t1, t2);
		let mut t4 = Z2;
		let t5 = !t3;
		if any(&t3) {
			let t6: R<2>;
			if (4u32) == 4u32 && ((x8.wrapping_mul(4u32).wrapping_add(x1)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t3) {
				let t7 = (x0 as *const u8).add((x8.wrapping_mul(4u32).wrapping_add(x1) as usize) * 1);
				t6 = R(core::array::from_fn(|r| vld1q_u32((t7 as *const u32).add(4 * r))));
			} else {
				let mut t8 = Z2;
				if ((x8.wrapping_mul(4u32).wrapping_add(x1)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t3) {
					let t9 = (x0 as *const u8).add((x8.wrapping_mul(4u32).wrapping_add(x1) as usize) * 1);
					let t10 = (4u32 as usize) * 1;
					t8 = ldj_u32(|j| t9.add(j * t10) as *const u8);
				} else {
					let t11: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x8.wrapping_mul(4u32).wrapping_add(x1)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
					let t12 = ix_on(t3, t11);
					t8 = ld_u32(x0 as *const u8, t12, 1);
				}
				t6 = t8;
			}
			t4 = bsl_r(t3, t6, t4);
		}
		{
			t4 = bsl_r(t5, t0, t4);
		}
		x9 = t4;
		let t13 = idb5e05d71bba5f16(l, lid0, splat(u32::MAX), x9, x3, x4, shared);
		let t14 = iota(0u32);
		x10_0 = ld_u32((t13.as_ptr() as *const u8) as *const u8, t14, 8);
		x10_4 = ld_u32((t13.as_ptr() as *const u8).wrapping_add(4) as *const u8, t14, 8);
		if (((x8) as u64 + 7) <= u32::MAX as u64 && ((x8) as u64) >= ((x2) as u64)) {
		} else if ((x8) as u64 + 7) < ((x2) as u64) {
			let t15 = x6 + x10_0;
			let t16: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x8.wrapping_mul(4u32).wrapping_add(x1)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
			let t17 = words2(t16);
			stjf_u32(t15, |j| (x0 as *mut u8).add(t17[j] as usize * 1));
		} else {
			let t18 = splat(x2);
			let t19 = clt_r(t1, t18);
			let t20 = live & t19;
			{
				let t21 = x6 + x10_0;
				let t22: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x8.wrapping_mul(4u32).wrapping_add(x1)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
				let t23 = words2(t22);
				stj_u32(t20, t21, |j| (x0 as *mut u8).add(t23[j] as usize * 1));
			}
		}
		x6 = x6 + x10_4;
		x7 = x7.wrapping_add(x4);
	}
	res = x6;
	return res;
}

/// `state_end`.
pub(super) unsafe fn idff7eb1daeb7ba93(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x1, t0);
	let mut t2 = Z2;
	let t3 = live & t1;
	let t4 = live & !t1;
	{
		let t5 = Z2;
		t2 = bsl_r(t3, t5, t2);
	}
	if any(&t4) {
		let t6 = i35433d4f0890e285(l, lid0, t4, x0, x1);
		let t7 = iota(0u32);
		let t8 = ix_on(t4, t7);
		let t9 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t8, 80);
		t2 = bsl_r(t4, t9, t2);
	}
	res = t2;
	return res;
}

/// `rr_next`.
pub(super) unsafe fn ie0325941cb01a809(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 25], x1: R<2>, x2: R<2>) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = (*x0)[1];
	let t1 = (*x0)[1];
	x3 = i291616e21e90c657(l, lid0, live, t0, &mut (*((*x0)[4..].as_mut_ptr() as *mut [R<4>; 21])), t1, x2);
	let t2 = (*x0)[1];
	let t3 = (*x0)[1];
	let t4 = i291616e21e90c657(l, lid0, live, t2, &mut (*((*x0)[4..].as_mut_ptr() as *mut [R<4>; 21])), t3, x1);
	let t5 = clt_r(x3, t4);
	let mut t6 = Z2;
	let t7 = live & t5;
	let t8 = live & !t5;
	{
		t6 = bsl_r(t7, x3, t6);
	}
	{
		let t9 = splat(4294967295u32);
		t6 = bsl_r(t8, t9, t6);
	}
	res = t6;
	return res;
}

/// `intern_scan_inner`.
pub(super) unsafe fn ie0331d77dd754fcc(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, shared: *const u8, shared_x28: *const u8, x29: u32, x30: u32, x31: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: bool = false;
	let mut x37: u32 = 0;
	let mut x38: u32 = 0;
	let mut x39: *const u8 = core::ptr::null();
	let mut x40: *const u8 = core::ptr::null();
	let mut x41: u32 = 0;
	let mut x42: u32 = 0;
	let mut x43: u32 = 0;
	let mut x46: u32 = 0;
	let mut x47: u32 = 0;
	let mut x48: u32 = 0;
	let mut x49: u32 = 0;
	let mut x50: *const u8 = core::ptr::null();
	let mut x51: *const u8 = core::ptr::null();
	let mut x52: u32 = 0;
	let mut x53: u64 = 0;
	let mut x60: u32 = 0;
	let mut x74: u32 = 0;
	let mut x75: u32 = 0;
	let mut x76: u32 = 0;
	let [mut x44, mut x45, mut x54, mut x57, mut x58, mut x59, mut x61, mut x62, mut x65, mut x66, mut x67, mut x68, mut x69, mut x70, mut x71, mut x72, mut x73, mut x77, mut x78, mut x55_0, mut x63_0, mut x64_0, mut x55_4, mut x55_8, mut x55_12, mut x55_16, mut x55_20, mut x55_24, mut x55_25, mut x55_26, mut x55_28] = [Z2; 31];
	let mut x56 = Z4;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
	x33 = i1cd563c92c82b2cd(l, lid0, arg5, ph, x29);
	if ((x33) == (4294967295u32)) {
		return;
	}
	x34 = i4c2ae06c35142095(l, lid0, arg5, ph, x33);
	arg1 = arg1.wrapping_add(((x33.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x33.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x33.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x33.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x35 = x29.wrapping_sub(x34);
	if (((x30) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x30) as u64) || ((0u32) as u64) > ((x30) as u64 + 7))) {
	} else {
		let t1 = iota(x30);
		let t2 = Z2;
		let t3 = ceq_r(t1, t2);
		let t4 = live & t3;
		{
			let mut t5 = splat(if x35 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x35) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t6: R<2>;
				let t7 = bits(&t4);
				let mut t8 = [0u32; 8];
				let mut t9 = t7;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
					t8[j] = if t10 { u32::MAX } else { 0 };
				}
				t6 = regs2(t8);
				t5 = t6;
			}
			let mut t11 = Z2;
			let t12 = t4 & t5;
			let t13 = t4 & !t5;
			{
				let t14 = splat(1u32);
				t11 = bsl_r(t12, t14, t11);
			}
			{
				t11 = bsl_r(t13, t2, t11);
			}
			let t15 = bits(&t4);
			if t15 != 0 {
			    let j = 31 - t15.leading_zeros() as usize;
			    (shared.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t11)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x36 = (shared.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	if x36 {
		return;
	}
	let t16 = i1067075585380cd5(l, lid0, splat(u32::MAX), t0.as_ptr(), arg1, arg2);
	let t17 = if229e26828adcf7e(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t18 = ifcad5b58eb78c146(l, lid0, splat(u32::MAX), t17);
	x39 = if229e26828adcf7e(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x40 = if229e26828adcf7e(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x41 = i5f254c85d9d175fc(l, lid0, splat(u32::MAX), (t16.as_ptr().wrapping_add(24usize) as *const *const u8).read_unaligned());
	x42 = i920e942b95977ca7(l, lid0, splat(u32::MAX), t16.as_ptr());
	let t19 = ib316ba7b47acd3cf(l, lid0, splat(u32::MAX), (t16.as_ptr().wrapping_add(24usize) as *const *const u8).read_unaligned(), x41.wrapping_sub(1u32));
	let t20 = ifafc7fa70d3a8696(l, lid0, splat(u32::MAX), t19.as_ptr());
	let t21 = i132b44ac70fff378(l, lid0, splat(u32::MAX), t18.as_ptr(), t19.as_ptr(), t20);
	let t22 = splat(4294967295u32);
	let t23 = ceq_r(t21, t22);
	let mut t24 = Z2;
	let t25 = !t23;
	{
		let t26 = splat(x41);
		t24 = bsl_r(t23, t26, t24);
	}
	{
		let t27 = Z2;
		t24 = bsl_r(t25, t27, t24);
	}
	x44 = t24;
	let t28 = splat(2u32);
	let t29 = x44 + t28;
	let t30 = splat(2u32.wrapping_mul(x42));
	x45 = t29 + t30;
	x46 = i0770a6795668aa05(l, lid0, splat(u32::MAX), t18.as_ptr(), 0u32);
	x47 = i0770a6795668aa05(l, lid0, splat(u32::MAX), t18.as_ptr(), 16u32);
	x48 = i0770a6795668aa05(l, lid0, splat(u32::MAX), t18.as_ptr(), 24u32);
	let t31 = i0770a6795668aa05(l, lid0, splat(u32::MAX), t18.as_ptr(), 48u32);
	x49 = t31.wrapping_add(1u32).checked_div(4u32).unwrap_or(0).wrapping_mul(3u32);
	x50 = shared_x28.wrapping_add((2u32.wrapping_mul(x31) as u64).wrapping_mul(4u64) as usize);
	x51 = shared_x28.wrapping_add((3u32.wrapping_mul(x31) as u64).wrapping_mul(4u64) as usize);
	x52 = 0u32;
	let mut t32 = live;
	loop {
		let t33 = splat(x52);
		let t34 = clt_r(t33, x45);
		t32 = t32 & t34;
		if !any(&t32) { break; }
		x53 = ic0e342985531c7c8(l, lid0, t32, t16.as_ptr(), x39, x44, x45, x52, x51, x30, x31, shared);
		x52 = x53.wrapping_shr(32u64 as u32) as u32;
		let t35 = iota(x30);
		let t36 = splat(x53 as u32);
		let t37 = clt_r(t35, t36);
		let mut t38 = Z2;
		let t39 = t32 & t37;
		let t40 = t32 & !t37;
		if any(&t39) {
			let mut t41: R<2>;
			if all(&t39) {
				let t42 = (x51 as *const u32).add(x30 as usize);
				t41 = R([vld1q_u32(t42.add(0)), vld1q_u32(t42.add(4))]);
			} else {
				let t43 = ix_on(t39, t35);
				let t44 = x51 as *const u32;
				let mut t45 = Z2;
				let t46 = words2(t43);
				t45 = ldj_u32(|j| t44.add(t46[j] as usize) as *const u8);
				t41 = t45;
			}
			t38 = bsl_r(t39, t41, t38);
		}
		{
			t38 = bsl_r(t40, t22, t38);
		}
		x54 = t38;
		x55_24 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		x55_25 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		x55_28 = t22;
		let t47 = cne_r(x54, t22);
		let t48 = t32 & t47;
		if any(&t48) {
			let t49 = i230d9bc7301be5d8(l, lid0, t48, t16.as_ptr(), x39, x40, x44, x54);
			let t50 = iota(0u32);
			let t51 = ix_on(t48, t50);
			let t52 = ld_u32((t49.as_ptr() as *const u8) as *const u8, t51, 32);
			x55_0 = bsl_r(t48, t52, x55_0);
			let t53 = ix_on(t48, t50);
			let t54 = ld_u32((t49.as_ptr() as *const u8).wrapping_add(4) as *const u8, t53, 32);
			x55_4 = bsl_r(t48, t54, x55_4);
			let t55 = ix_on(t48, t50);
			let t56 = ld_u32((t49.as_ptr() as *const u8).wrapping_add(8) as *const u8, t55, 32);
			x55_8 = bsl_r(t48, t56, x55_8);
			let t57 = ix_on(t48, t50);
			let t58 = ld_u32((t49.as_ptr() as *const u8).wrapping_add(12) as *const u8, t57, 32);
			x55_12 = bsl_r(t48, t58, x55_12);
			let t59 = ix_on(t48, t50);
			let t60 = ld_u32((t49.as_ptr() as *const u8).wrapping_add(16) as *const u8, t59, 32);
			x55_16 = bsl_r(t48, t60, x55_16);
			let t61 = ix_on(t48, t50);
			let t62 = ld_u32((t49.as_ptr() as *const u8).wrapping_add(20) as *const u8, t61, 32);
			x55_20 = bsl_r(t48, t62, x55_20);
			let t63 = ix_on(t48, t50);
			let t64 = ld_u8((t49.as_ptr() as *const u8).wrapping_add(24) as *const u8, t63, 32);
			let t65 = tst_r(t64, t64);
			x55_24 = bsl_r(t48, t65, x55_24);
			let t66 = ix_on(t48, t50);
			let t67 = ld_u8((t49.as_ptr() as *const u8).wrapping_add(25) as *const u8, t66, 32);
			let t68 = tst_r(t67, t67);
			x55_25 = bsl_r(t48, t68, x55_25);
			let t69 = ix_on(t48, t50);
			let t70 = ld_u16((t49.as_ptr() as *const u8).wrapping_add(26) as *const u8, t69, 32);
			x55_26 = bsl_r(t48, t70, x55_26);
			let t71 = ix_on(t48, t50);
			let t72 = ld_u32((t49.as_ptr() as *const u8).wrapping_add(28) as *const u8, t71, 32);
			x55_28 = bsl_r(t48, t72, x55_28);
		}
		let mut t73 = Z4;
		let t74 = t32 & x55_24;
		let t75 = t32 & !x55_24;
		if any(&t74) {
			let mut t76 = [[0u8; 32]; 8];
			let t77 = words2(x55_0);
			let t78 = words2(x55_4);
			let t79 = words2(x55_8);
			let t80 = words2(x55_12);
			let t81 = words2(x55_16);
			let t82 = words2(x55_20);
			let t83 = words2(x55_24);
			let t84 = words2(x55_25);
			let t85 = words2(x55_26);
			let t86 = words2(x55_28);
			for j in 0..8 { (t76[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t77[j]); (t76[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t78[j]); (t76[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t79[j]); (t76[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t80[j]); (t76[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t81[j]); (t76[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t82[j]); (t76[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t83[j] != 0); (t76[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t84[j] != 0); (t76[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t85[j] as u16); (t76[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t86[j]); }
			let t87: R<4>;
			let t88 = bits(&t74);
			if t88.count_ones() <= 2 {
				let mut t89 = [0u32; 16];
				let mut t90 = t88;
				while t90 != 0 {
					let j = t90.trailing_zeros() as usize;
					t90 &= t90 - 1;
					let t91: *const u8 = ((t76.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
					let t92 = ifafc7fa70d3a8696(l, lid0, splat(u32::MAX), t91);
					t89[j] = vgetq_lane_u32::<0>(t92[0]);
					t89[8 + j] = vgetq_lane_u32::<0>(t92[2]);
				}
				t87 = regs4(t89);
			} else {
				t87 = i398f656691953fcf(l, lid0, t74, t76.as_ptr() as *const u8, 0u32);
			}
			t73 = bsl_w(t74, t87, t73);
		}
		{
			let t93 = splat64(0u64);
			t73 = bsl_w(t75, t93, t73);
		}
		x56 = t73;
		let mut t94 = Z2;
		let t95 = t32 & x55_24;
		let t96 = t32 & !x55_24;
		if any(&t95) {
			let mut t97 = [[0u8; 32]; 8];
			let t98 = words2(x55_0);
			let t99 = words2(x55_4);
			let t100 = words2(x55_8);
			let t101 = words2(x55_12);
			let t102 = words2(x55_16);
			let t103 = words2(x55_20);
			let t104 = words2(x55_24);
			let t105 = words2(x55_25);
			let t106 = words2(x55_26);
			let t107 = words2(x55_28);
			for j in 0..8 { (t97[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t98[j]); (t97[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t99[j]); (t97[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t100[j]); (t97[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t101[j]); (t97[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t102[j]); (t97[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t103[j]); (t97[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t104[j] != 0); (t97[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t105[j] != 0); (t97[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t106[j] as u16); (t97[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t107[j]); }
			let t108: R<2>;
			let t109 = bits(&t95);
			if t109.count_ones() <= 2 {
				let t110 = words4(x56);
				let mut t111 = [0u32; 8];
				let mut t112 = t109;
				while t112 != 0 {
					let j = t112.trailing_zeros() as usize;
					t112 &= t112 - 1;
					let t113: *const u8 = ((t97.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
					let t114 = i3ce9df8a7baaa943(l, lid0, splat(u32::MAX), t18.as_ptr(), t113, (t110[8 + j] as u64) << 32 | t110[j] as u64);
					t111[j] = vgetq_lane_u32::<0>(t114[0]);
				}
				t108 = regs2(t111);
			} else {
				t108 = idfd2509a171d008f(l, lid0, t95, t18.as_ptr(), t97.as_ptr() as *const u8, 0u32, x56);
			}
			t94 = bsl_r(t95, t108, t94);
		}
		{
			t94 = bsl_r(t96, t22, t94);
		}
		x57 = t94;
		let t115 = x55_24 & x55_25;
		let t116 = ceq_r(x57, t22);
		x58 = t115 & t116;
		let mut t117 = Z2;
		let t118 = t32 & x58;
		let t119 = t32 & !x58;
		{
			t117 = bsl_r(t118, x54, t117);
		}
		{
			t117 = bsl_r(t119, t22, t117);
		}
		if ((x30.wrapping_mul(2u32)) as u64) + 7 * ((2u32) as u64) <= u32::MAX as u64 {
			let t120 = (shared_x28 as *mut u32).add(x30.wrapping_mul(2u32) as usize);
			let t121 = 2u32 as usize;
			stj_u32(t32, t117, |j| t120.add(j * t121) as *mut u8);
		} else {
			let t122: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x30.wrapping_mul(2u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(2u32))));
			let t123 = words2(t122);
			stj_u32(t32, t117, |j| (shared_x28 as *mut u32).add(t123[j] as usize) as *mut u8);
		}
		let t124: R<2> = lo(x56);
		if ((x30.wrapping_mul(2u32).wrapping_add(1u32)) as u64) + 7 * ((2u32) as u64) <= u32::MAX as u64 {
			let t125 = (shared_x28 as *mut u32).add(x30.wrapping_mul(2u32).wrapping_add(1u32) as usize);
			let t126 = 2u32 as usize;
			stj_u32(t32, t124, |j| t125.add(j * t126) as *mut u8);
		} else {
			let t127: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x30.wrapping_mul(2u32).wrapping_add(1u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(2u32))));
			let t128 = words2(t127);
			stj_u32(t32, t124, |j| (shared_x28 as *mut u32).add(t128[j] as usize) as *mut u8);
		}
		i07563fa947a53de0(l, lid0, t32);
		x59 = t22;
		x60 = 0u32;
		let mut t129 = t32;
		loop {
			let t130 = splat(x60);
			let t131 = cgt_r(t35, t130);
			let t132 = x58 & t131;
			let t133 = ceq_r(x59, t22);
			let t134 = t132 & t133;
			t129 = t129 & t134;
			if !any(&t129) { break; }
			let mut t135 = splat(if (shared_x28.wrapping_add((2u32.wrapping_mul(x60) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 4294967295u32 { u32::MAX } else { 0 });
			if ((((shared_x28.wrapping_add(((((2u32).wrapping_mul(x60)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (4294967295u32))) {
				let t136: R<2> = lo(x56);
				let t137 = splat((shared_x28.wrapping_add((2u32.wrapping_mul(x60).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				t135 = ceq_r(t137, t136);
			}
			let t138 = t129 & t135;
			let mut t139: R<2> = t135;
			if any(&t138) {
				let t140: u32 = (shared_x28.wrapping_add((2u32.wrapping_mul(x60) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
				let t141 = splat(t140);
				let t142 = i230d9bc7301be5d8(l, lid0, t138, t16.as_ptr(), x39, x40, x44, t141);
				let mut t143 = [[0u8; 32]; 8];
				let t144 = words2(x55_0);
				let t145 = words2(x55_4);
				let t146 = words2(x55_8);
				let t147 = words2(x55_12);
				let t148 = words2(x55_16);
				let t149 = words2(x55_20);
				let t150 = words2(x55_24);
				let t151 = words2(x55_25);
				let t152 = words2(x55_26);
				let t153 = words2(x55_28);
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
						let t160 = ic539752b812f6beb(l, lid0, splat(u32::MAX), t158, t159);
						t156[j] = if t160 { u32::MAX } else { 0 };
					}
					t154 = regs2(t156);
				} else {
					t154 = i862490146e0c318f(l, lid0, t138, t142.as_ptr() as *const u8, 0u32, t143.as_ptr() as *const u8, 0u32);
				}
				t139 = bsl_r(t138, t154, t139);
			}
			let t161 = t129 & t139;
			{
				let t162 = splat(x60);
				x59 = bsl_r(t161, t162, x59);
			}
			let t163 = t129 & live;
			let t164 = x60;
			x60 = x60.wrapping_add(1u32);
		}
		let t165 = ceq_r(x59, t22);
		x61 = x58 & t165;
		let mut t166 = Z2;
		let t167 = t32 & x61;
		let t168 = t32 & !x61;
		if any(&t167) {
			let mut t169 = [[0u8; 32]; 8];
			let t170 = words2(x55_0);
			let t171 = words2(x55_4);
			let t172 = words2(x55_8);
			let t173 = words2(x55_12);
			let t174 = words2(x55_16);
			let t175 = words2(x55_20);
			let t176 = words2(x55_24);
			let t177 = words2(x55_25);
			let t178 = words2(x55_26);
			let t179 = words2(x55_28);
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
					let t185 = i4bd26c19830075e7(l, lid0, t184);
					t182[j] = vgetq_lane_u32::<0>(t185[0]);
				}
				t180 = regs2(t182);
			} else {
				t180 = ie9c8d1cbae7a6b96(l, lid0, t167, t169.as_ptr() as *const u8, 0u32);
			}
			t166 = bsl_r(t167, t180, t166);
		}
		{
			let t186 = Z2;
			t166 = bsl_r(t168, t186, t166);
		}
		x62 = t166;
		let mut t187 = Z2;
		let t188 = t32 & x61;
		let t189 = t32 & !x61;
		{
			let t190 = splat(1u32);
			t187 = bsl_r(t188, t190, t187);
		}
		{
			let t191 = Z2;
			t187 = bsl_r(t189, t191, t187);
		}
		let t192 = idb5e05d71bba5f16(l, lid0, t32, t187, x30, x31, shared);
		let t193 = iota(0u32);
		let t194 = ix_on(t32, t193);
		x63_0 = ld_u32((t192.as_ptr() as *const u8) as *const u8, t194, 8);
		let t195 = idb5e05d71bba5f16(l, lid0, t32, x62, x30, x31, shared);
		let t196 = ix_on(t32, t193);
		x64_0 = ld_u32((t195.as_ptr() as *const u8) as *const u8, t196, 8);
		let t197: R<2>;
		let t198 = bits(&t32);
		if t198.count_ones() <= 2 {
			let mut t199 = [0u32; 8];
			let mut t200 = t198;
			while t200 != 0 {
				let j = t200.trailing_zeros() as usize;
				t200 &= t200 - 1;
				let t201 = i0770a6795668aa05(l, lid0, splat(u32::MAX), t18.as_ptr(), 32u32);
				t199[j] = t201;
			}
			t197 = regs2(t199);
		} else {
			let t202 = i0770a6795668aa05(l, lid0, t32, t18.as_ptr(), 32u32);
			t197 = splat(t202);
		}
		x65 = t197;
		let t203: R<2>;
		let t204 = bits(&t32);
		if t204.count_ones() <= 2 {
			let mut t205 = [0u32; 8];
			let mut t206 = t204;
			while t206 != 0 {
				let j = t206.trailing_zeros() as usize;
				t206 &= t206 - 1;
				let t207 = i0770a6795668aa05(l, lid0, splat(u32::MAX), t18.as_ptr(), 40u32);
				t205[j] = t207;
			}
			t203 = regs2(t205);
		} else {
			let t208 = i0770a6795668aa05(l, lid0, t32, t18.as_ptr(), 40u32);
			t203 = splat(t208);
		}
		x66 = t203;
		let t209: R<2>;
		let t210 = bits(&t32);
		if t210.count_ones() <= 2 {
			let mut t211 = [0u32; 8];
			let mut t212 = t210;
			while t212 != 0 {
				let j = t212.trailing_zeros() as usize;
				t212 &= t212 - 1;
				let t213 = i0770a6795668aa05(l, lid0, splat(u32::MAX), t18.as_ptr(), 56u32);
				t211[j] = t213;
			}
			t209 = regs2(t211);
		} else {
			let t214 = i0770a6795668aa05(l, lid0, t32, t18.as_ptr(), 56u32);
			t209 = splat(t214);
		}
		x67 = t209;
		let t215 = x65 + x63_0;
		let t216 = splat(x47);
		let t217 = clt_r(t215, t216);
		let t218 = x61 & t217;
		let t219 = x66 + x64_0;
		let t220 = t219 + x62;
		let t221 = splat(x48);
		let t222 = cle_r(t220, t221);
		let t223 = t218 & t222;
		let t224 = x67 + x63_0;
		let t225 = splat(x49);
		let t226 = clt_r(t224, t225);
		x68 = t223 & t226;
		x69 = t22;
		let t227 = t32 & x68;
		if any(&t227) {
			let t228: R<2>;
			let t229 = bits(&t227);
			if t229.count_ones() <= 2 {
				let mut t230 = [0u32; 8];
				let mut t231 = t229;
				while t231 != 0 {
					let j = t231.trailing_zeros() as usize;
					t231 &= t231 - 1;
					let t232 = ib161abb0e61ee47a(l, lid0, splat(u32::MAX), t18.as_ptr(), 88u32, 1u32);
					t230[j] = t232;
				}
				t228 = regs2(t230);
			} else {
				let t233 = ib161abb0e61ee47a(l, lid0, t227, t18.as_ptr(), 88u32, 1u32);
				t228 = splat(t233);
			}
			let t234 = t228 + x66;
			x70 = t234 + x64_0;
			x71 = x55_8;
			let mut t235 = t227;
			loop {
				let mut t236 = [[0u8; 32]; 8];
				let t237 = words2(x55_0);
				let t238 = words2(x55_4);
				let t239 = words2(x55_8);
				let t240 = words2(x55_12);
				let t241 = words2(x55_16);
				let t242 = words2(x55_20);
				let t243 = words2(x55_24);
				let t244 = words2(x55_25);
				let t245 = words2(x55_26);
				let t246 = words2(x55_28);
				for j in 0..8 { (t236[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t237[j]); (t236[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t238[j]); (t236[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t239[j]); (t236[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t240[j]); (t236[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t241[j]); (t236[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t242[j]); (t236[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t243[j] != 0); (t236[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t244[j] != 0); (t236[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t245[j] as u16); (t236[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t246[j]); }
				let t247 = t236.as_ptr() as *const u8;
				let t248 = ie62acdb38c0bffa5(l, lid0, t235, t247, 0u32, &mut x71, &mut x72);
				x73 = bsl_r(t235, t248, x73);
				let t249 = Z2;
				let t250 = cne_r(t248, t249);
				let t251 = cne_r(x73, t22);
				let t252 = t250 & t251;
				t235 = t235 & t252;
				if !any(&t235) { break; }
				x74 = 0u32;
				let mut t253 = t235;
				loop {
					let t254 = splat(x74);
					let t255 = clt_r(t254, x73);
					t253 = t253 & t255;
					if !any(&t253) { break; }
					let t256: R<2> = R(core::array::from_fn(|r| vshlq_u32(x72[r], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x74) & 31) as i32)))));
					let t257: R<2> = R(core::array::from_fn(|r| vandq_u32(t256[r], vdupq_n_u32(255))));
					let t258 = x70;
					x70 = x70 - t253;
					let t259 = words2(t258);
					stj_u8(t253, t257, |j| ((t18.as_ptr() as *const *const u8).read_unaligned() as *mut u8).add(t259[j] as usize * 1));
					let t260 = t253 & live;
					let t261 = x74;
					x74 = x74.wrapping_add(1u32);
				}
			}
			let t262 = x66 + x64_0;
			let t263 = t262 + x62;
			let t264: R<2>;
			let t265 = bits(&t227);
			if t265.count_ones() <= 2 {
				let mut t266 = [0u32; 8];
				let mut t267 = t265;
				while t267 != 0 {
					let j = t267.trailing_zeros() as usize;
					t267 &= t267 - 1;
					let t268 = ib161abb0e61ee47a(l, lid0, splat(u32::MAX), t18.as_ptr(), 64u32, 8u32);
					t266[j] = t268;
				}
				t264 = regs2(t266);
			} else {
				let t269 = ib161abb0e61ee47a(l, lid0, t227, t18.as_ptr(), 64u32, 8u32);
				t264 = splat(t269);
			}
			let t270 = x65 + x63_0;
			let t271 = splat(8u32);
			let t272 = t271 * t270;
			let t273 = t264 + t272;
			let t274 = cat_w(lo(t263), Z2);
			let t275 = words2(t273);
			stj_u64(t227, t274, |j| ((t18.as_ptr() as *const *const u8).read_unaligned() as *mut u8).add(t275[j] as usize * 1));
			let t276: R<2>;
			let t277 = bits(&t227);
			if t277.count_ones() <= 2 {
				let mut t278 = [0u32; 8];
				let mut t279 = t277;
				while t279 != 0 {
					let j = t279.trailing_zeros() as usize;
					t279 &= t279 - 1;
					let t280 = ib161abb0e61ee47a(l, lid0, splat(u32::MAX), t18.as_ptr(), 72u32, 8u32);
					t278[j] = t280;
				}
				t276 = regs2(t278);
			} else {
				let t281 = ib161abb0e61ee47a(l, lid0, t227, t18.as_ptr(), 72u32, 8u32);
				t276 = splat(t281);
			}
			let t282 = x65 + x63_0;
			let t283 = t271 * t282;
			let t284 = t276 + t283;
			let t285 = words2(t284);
			stj_u64(t227, x56, |j| ((t18.as_ptr() as *const *const u8).read_unaligned() as *mut u8).add(t285[j] as usize * 1));
			let t286 = splat(x46);
			let t287 = t286 + x65;
			let t288 = t287 + x63_0;
			x69 = bsl_r(t227, t288, x69);
		}
		let t289 = (x50 as *mut u32).add(x30 as usize);
		if all(&t32) {
			vst1q_u32(t289.add(0), x69[0]);
			vst1q_u32(t289.add(4), x69[1]);
		} else {
			stj_u32(t32, x69, |j| t289.add(j) as *mut u8);
		}
		let mut t290 = Z2;
		let t291 = t32 & x68;
		let t292 = t32 & !x68;
		{
			let t293 = splat(1u32);
			t290 = bsl_r(t291, t293, t290);
		}
		{
			let t294 = Z2;
			t290 = bsl_r(t292, t294, t290);
		}
		x75 = i2a34cd348d0cbfa9(l, lid0, t32, t290, x30, x31, shared);
		let mut t295 = Z2;
		let t296 = t32 & x68;
		let t297 = t32 & !x68;
		{
			t295 = bsl_r(t296, x62, t295);
		}
		{
			let t298 = Z2;
			t295 = bsl_r(t297, t298, t295);
		}
		x76 = i2a34cd348d0cbfa9(l, lid0, t32, t295, x30, x31, shared);
		i33c4e8cd5e2c45f5(l, lid0, t32);
		let t299 = Z2;
		let t300 = ceq_r(t35, t299);
		let t301 = t32 & t300;
		{
			let t302 = bits(&t301);
			let t303 = words2(x65);
			let t304 = words2(x67);
			let t305 = words2(x66);
			let mut t306 = t302;
			while t306 != 0 {
				let j = t306.trailing_zeros() as usize;
				t306 &= t306 - 1;
				i6539dc1390e92472(l, lid0, t18.as_ptr(), x46, t303[j], x75, t304[j], t305[j], x76);
			}
		}
		i33c4e8cd5e2c45f5(l, lid0, t32);
		let t307 = cne_r(x55_28, t22);
		let t308 = x55_24 & t307;
		let t309 = t32 & t308;
		if any(&t309) {
			x77 = x57;
			let t310 = !x55_25;
			let t311 = ceq_r(x57, t22);
			let t312 = t310 & t311;
			let t313 = t309 & t312;
			if any(&t313) {
				let mut t314 = [[0u8; 32]; 8];
				let t315 = words2(x55_0);
				let t316 = words2(x55_4);
				let t317 = words2(x55_8);
				let t318 = words2(x55_12);
				let t319 = words2(x55_16);
				let t320 = words2(x55_20);
				let t321 = words2(x55_24);
				let t322 = words2(x55_25);
				let t323 = words2(x55_26);
				let t324 = words2(x55_28);
				for j in 0..8 { (t314[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t315[j]); (t314[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t316[j]); (t314[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t317[j]); (t314[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t318[j]); (t314[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t319[j]); (t314[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t320[j]); (t314[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t321[j] != 0); (t314[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t322[j] != 0); (t314[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t323[j] as u16); (t314[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t324[j]); }
				let t325: R<2>;
				let t326 = bits(&t313);
				if t326.count_ones() <= 2 {
					let t327 = words4(x56);
					let mut t328 = [0u32; 8];
					let mut t329 = t326;
					while t329 != 0 {
						let j = t329.trailing_zeros() as usize;
						t329 &= t329 - 1;
						let t330: *const u8 = ((t314.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
						let t331 = i3ce9df8a7baaa943(l, lid0, splat(u32::MAX), t18.as_ptr(), t330, (t327[8 + j] as u64) << 32 | t327[j] as u64);
						t328[j] = vgetq_lane_u32::<0>(t331[0]);
					}
					t325 = regs2(t328);
				} else {
					t325 = idfd2509a171d008f(l, lid0, t313, t18.as_ptr(), t314.as_ptr() as *const u8, 0u32, x56);
				}
				x78 = t325;
				let t332 = cne_r(x78, t22);
				let t333 = splat(x46);
				let t334 = t333 + x65;
				let t335 = t334 + x63_0;
				let t336 = clt_r(x78, t335);
				let t337 = t332 & t336;
				let mut t338 = Z2;
				let t339 = t313 & t337;
				let t340 = t313 & !t337;
				{
					t338 = bsl_r(t339, x78, t338);
				}
				{
					t338 = bsl_r(t340, t299, t338);
				}
				x77 = bsl_r(t313, t338, x77);
			}
			let t341 = t309 & !t312;
			if any(&t341) {
				let t342 = t341 & x61;
				{
					x77 = bsl_r(t342, x69, x77);
				}
				let t343 = t341 & !x61;
				if any(&t343) {
					let t344 = t343 & x58;
					if any(&t344) {
						let t345 = ix_on(t344, x59);
						let t346 = x50 as *const u32;
						let mut t347 = Z2;
						let t348 = words2(t345);
						t347 = ldj_u32(|j| t346.add(t348[j] as usize) as *const u8);
						x77 = bsl_r(t344, t347, x77);
					}
				}
			}
			let t349 = words2(x55_28);
			stj_u32(t309, x77, |j| (x39 as *mut u8).add(t349[j] as usize * 1));
		}
		i07563fa947a53de0(l, lid0, t32);
		let t350 = t32 & live;
	}
	if (((x30) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x30) as u64) || ((0u32) as u64) > ((x30) as u64 + 7))) {
	} else {
		let t351 = iota(x30);
		let t352 = Z2;
		let t353 = ceq_r(t351, t352);
		let t354 = live & t353;
		{
			if any(&t354) { (arg5.wrapping_add(95u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(8u32.wrapping_add(8u32.wrapping_mul(x42))); }
		}
	}
}

/// `sk_vlen`.
pub(super) unsafe fn ie04de57c446abec7(l: &Launch, lid0: u32, k: R<2>, mut x0: R<4>) -> R<2> {
	let mut x1 = Z2;
	let mut live = k;
	let mut res = Z2;
	x1 = splat(1u32);
	let mut t0 = live;
	loop {
		let t1 = ge64(x0, splat64(128u64));
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let t2 = bits(&t0);
		if t2.count_ones() <= 2 {
			let mut t3 = t2;
			while t3 != 0 {
				let j = t3.trailing_zeros() as usize;
				t3 &= t3 - 1;
				let t4 = words4(x0);
				let mut x0_j: u64 = (t4[8 + j] as u64) << 32 | t4[j] as u64;
				let t5 = words2(x1);
				let mut x1_j: u32 = t5[j];
				loop {
					if !(x0_j >= 128u64) { break; }
					let t6 = x1_j;
					x1_j = x1_j.wrapping_add(1u32);
					x0_j = x0_j.wrapping_shr(7u64 as u32);
				}
				let mut t7 = words4(x0);
				t7[j] = x0_j as u32;
				t7[8 + j] = (x0_j as u64 >> 32) as u32;
				x0 = regs4(t7);
				let mut t8 = words2(x1);
				t8[j] = x1_j as u32;
				x1 = regs2(t8);
			}
			break;
		}
		let t9 = x1;
		x1 = x1 - t0;
		let t10 = t0 & live;
		x0 = shr64(x0, 7u64 as u32);
	}
	res = x1;
	return res;
}

/// `side_b`.
pub(super) unsafe fn ie0aca342e0e9e438(l: &Launch, lid0: u32, k: R<2>, arg2: *const u8) -> [u8; 8] {
	let mut x1_0: u32 = 0;
	let mut x1_4: u32 = 0;
	let mut live = k;
	let mut res: [u8; 8] = [0u8; 8];
	if !any(&live) { return res; }
	x1_0 = 0u32;
	x1_4 = 0u32;
	x1_0 = (arg2.wrapping_add(16usize) as *const u64).read_unaligned() as u32;
	x1_4 = (arg2.wrapping_add(24usize) as *const u64).read_unaligned() as u32;
	let mut t0 = [0u8; 8];
	(t0.as_mut_ptr().add(0) as *mut u32).write_unaligned(x1_0);
	(t0.as_mut_ptr().add(4) as *mut u32).write_unaligned(x1_4);
	res = (t0.as_ptr() as *const [u8; 8]).read_unaligned();
	return res;
}

/// `docs_seal`.
#[inline]
pub(super) unsafe fn ie0bf86c1849e04e2(l: &Launch, lid0: u32, x0: *const u8, x1: u32) {
	let mut live = splat(u32::MAX);
	(x0.wrapping_add(320usize) as *mut u64).write_unaligned(32u32.wrapping_add(64u32.wrapping_mul(x1)) as u64);
	(x0.wrapping_add(328usize) as *mut u64).write_unaligned(x1 as u64);
}

/// `probe_cmp`.
pub(super) unsafe fn ie0cfbbde17523fa2(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: *const u8, x2: R<2>, x3: R<2>) -> R<2> {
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
				let t8 = iaeb9ff0a51ffc48c(l, lid0, splat(u32::MAX), ((t5[8 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, x4);
				t6[j] = t8;
			}
			t3 = regs2(t6);
		} else {
			let t9 = splat(x4);
			t3 = i1f7911cc5fc8b50a(l, lid0, t0, x0, t9);
		}
		x5 = i9979b73d1746b66f(l, lid0, t0, x1, x2, t3);
		let t10: R<4>;
		let t11 = bits(&t0);
		if t11.count_ones() <= 2 {
			let t12 = words4(x0);
			let mut t13 = [0u32; 16];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i6ff592d4c0c90ba2(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, x4);
				let t16: u64 = t15 as u64;
				t13[j] = t16 as u32;
				t13[8 + j] = (t16 >> 32) as u32;
			}
			t10 = regs4(t13);
		} else {
			t10 = if5b4bcc41cd9f87d(l, lid0, t0, x0, x4);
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

/// `ranged_get`.
pub(super) unsafe fn ie0e2c73980546bd8(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<4> {
	let [mut x5, mut x6] = [Z2; 2];
	let [mut x3, mut x4, mut x7, mut x8] = [Z4; 4];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = i1c43e472eaa43ec5(l, lid0, live, x0, t0, 4u32);
	let t2: R<2> = lo(t1);
	let t3 = x0 + cat_w(t2, Z2);
	let t4 = splat(24u32);
	let t5 = x2 * t4;
	let t6: R<2> = lo(t5);
	x3 = t3 + cat_w(t6, Z2);
	let t7 = addrs_w(x3, live);
	let t8 = splat(16u32);
	let t9 = i1c43e472eaa43ec5(l, lid0, live, x3, t8, 8u32);
	let t10: R<2> = lo(t9);
	x4 = x3 + cat_w(t10, Z2);
	let t11 = addrs_w(x4, live);
	x5 = R(core::array::from_fn(|r| vshlq_u32(x1[r], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))));
	let t12 = splat(4095u32);
	x6 = x1 & t12;
	let t13 = x3 + splat64(8u64);
	let t14: [usize; 8] = core::array::from_fn(|j| t7[j].wrapping_add(8u64 as u64 as usize));
	let t15 = ldj_u32(|j| (t14[j] as *const u8) as *const u8);
	let t16 = splat(1u32);
	let t17 = ceq_r(t15, t16);
	let t18 = t17 & live;
	if any(&t18) {
		let t19 = splat(64u32);
		let t20 = x5 * t19;
		let t21: R<2> = lo(t20);
		let t22 = x4 + cat_w(t21, Z2);
		res = i1f97cc149e811899(l, lid0, live, t22, x6);
		return res;
	}
	let t23 = splat(2u32);
	let t24 = t23 * x5;
	let t25 = splat(64u32);
	let t26 = t24 * t25;
	let t27: R<2> = lo(t26);
	let t28 = x4 + cat_w(t27, Z2);
	x7 = i1f97cc149e811899(l, lid0, live, t28, x6);
	let t29 = t23 * x5;
	let t30 = t29 + t16;
	let t31 = t30 * t25;
	let t32: R<2> = lo(t31);
	let t33 = x4 + cat_w(t32, Z2);
	x8 = i1f97cc149e811899(l, lid0, live, t33, x6);
	let t34 = x3 + splat64(4u64);
	let t35: [usize; 8] = core::array::from_fn(|j| t7[j].wrapping_add(4u64 as u64 as usize));
	let t36 = ldj_u32(|j| (t35[j] as *const u8) as *const u8);
	let t37: R<2> = lo(t36);
	let t38 = shlv64(x7, t37);
	res = t38 | x8;
	return res;
}

/// `span_at`.
#[inline]
pub(super) unsafe fn ie0ed307f4b175115(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = ((x1 & (!x2.wrapping_sub(1u32))) as i64).wrapping_add(((x0.wrapping_add((x1 as u64) as usize) as *const i32).read_unaligned() as i64).wrapping_mul(x2 as i64)) as u32;
	return res;
}

/// `merge_sort_items_inner`.
pub(super) unsafe fn ie0f6cea9d6850171(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z2;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t1 = iota(gid0);
		let t2 = Z2;
		let t3 = cne_r(t1, t2);
		let t4 = live & t3;
		{
			live = live & !t4;
		}
		if any(&live) {
			if ((ph.k) == (0u32)) {
				let t5 = bits(&live);
				let mut t6 = t5;
				while t6 != 0 {
					let j = t6.trailing_zeros() as usize;
					t6 &= t6 - 1;
					i7d8a7bb2f68accfe(l, lid0, t0.as_ptr());
				}
			}
			x29 = 0u32;
			loop {
				if !(x29 < ph.w) { break; }
				x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t8: R<2>;
					let t9 = bits(&live);
					let mut t10 = [0u32; 8];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x31);
						t10[j] = if t12 { u32::MAX } else { 0 };
					}
					t8 = regs2(t10);
					t7 = !t8;
				}
				x32 = t7;
				let t13 = x32 & live;
				if any(&t13) {
					(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t14 = Z2;
				let t15 = live & x32;
				let t16 = live & !x32;
				if any(&t15) {
					let t17: R<2>;
					let t18 = bits(&t15);
					if t18.count_ones() <= 2 {
						let mut t19 = [0u32; 8];
						let mut t20 = t18;
						while t20 != 0 {
							let j = t20.trailing_zeros() as usize;
							t20 &= t20 - 1;
							let t21: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t23: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t25 = ib34174062141f8f5(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = regs2(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = ib34174062141f8f5(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
						t17 = splat(t30);
					}
					t14 = bsl_r(t15, t17, t14);
				}
				{
					t14 = bsl_r(t16, t2, t14);
				}
				let t31 = bits(&live);
				let t32 = words2(t14);
				let mut t33 = t31;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					i1f8468974e8540cf(l, lid0, x30, ph, t32[j]);
				}
				let t34 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t35 = bits(&live);
			let mut t36 = t35;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				ifa39a623ee81741a(l, lid0, meter, ph);
			}
		}
	}
}

