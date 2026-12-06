//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `phase_enc`.
pub(super) unsafe fn ic1f9567a9aca19d0(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: u32) {
	let mut x9: [R<4>; 6] = [Z4; 6];
	let mut x10: [R<4>; 6] = [Z4; 6];
	let mut x11: [R<4>; 6] = [Z4; 6];
	let mut x12: [R<4>; 6] = [Z4; 6];
	let mut x13: [R<4>; 6] = [Z4; 6];
	let mut x14: [R<4>; 6] = [Z4; 6];
	let mut x16: [R<4>; 6] = [Z4; 6];
	let mut x15: [R<4>; 6] = [Z4; 6];
	let mut x17: [R<4>; 6] = [Z4; 6];
	let mut x18: [R<2>; 6] = [Z2; 6];
	let mut x5: u32 = 0;
	let mut x27: u32 = 0;
	let mut x32: u32 = 0;
	let mut x34: u32 = 0;
	let mut x37: u32 = 0;
	let [mut x2, mut x3, mut x4, mut x6, mut x7, mut x8, mut x23, mut x24, mut x28, mut x38] = [Z2; 10];
	let [mut x19, mut x20, mut x21, mut x22, mut x25, mut x26, mut x29, mut x30, mut x31, mut x33, mut x35_0, mut x36_0, mut x35_8, mut x36_8] = [Z4; 14];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(88u64 as usize) as *const u8, t1, 192);
	let t3 = iota(x1);
	let mut t4x = [0u32; 8];
	let mut t4y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t4x.as_mut_ptr().add(4 * r), t3[r]); vst1q_u32(t4y.as_mut_ptr().add(4 * r), t2[r]); }
	for j in 0..8 { t4x[j] = (t4x[j] as u32).checked_div(t4y[j] as u32).unwrap_or(0) as u32; }
	x2 = R([vld1q_u32(t4x.as_ptr().add(0)), vld1q_u32(t4x.as_ptr().add(4))]);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(88u64 as usize) as *const u8, t5, 192);
	let mut t7x = [0u32; 8];
	let mut t7y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t7x.as_mut_ptr().add(4 * r), t3[r]); vst1q_u32(t7y.as_mut_ptr().add(4 * r), t6[r]); }
	for j in 0..8 { t7x[j] = (t7x[j] as u32).checked_rem(t7y[j] as u32).unwrap_or(0) as u32; }
	x3 = R([vld1q_u32(t7x.as_ptr().add(0)), vld1q_u32(t7x.as_ptr().add(4))]);
	let t8 = ix_on(live, t0);
	let t9 = ld_u64(x0b.wrapping_add(32u64 as usize).wrapping_add(16u64 as usize) as *const u8, t8, 192);
	x4 = ic67af2eb699899f5(l, lid0, live, x0b.wrapping_add(80u64 as usize), x0i, t9, x2);
	let t10 = Z2;
	let t11 = ceq_r(x4, t10);
	let t12 = live & t11;
	{
		live = live & !t12;
	}
	if any(&live) {
		let t13 = ix_on(live, t0);
		let t14 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(72u64 as usize) as *const u8, t13, 192);
		let t15 = splat(2u32);
		let t16 = ceq_r(t14, t15);
		let mut t17 = Z2;
		let t18 = live & t16;
		let t19 = live & !t16;
		{
			let t20 = splat(128u32);
			let t21 = x3 * t20;
			let t22: R<2> = R(core::array::from_fn(|r| vshlq_u32(t21[r], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))));
			t17 = bsl_r(t18, t22, t17);
		}
		{
			t17 = bsl_r(t19, t10, t17);
		}
		let t23 = if0f246f94cd13376(l, lid0, live, x0b.wrapping_add(80u64 as usize), x0i, x2, t10, t17);
		let t24 = splat(128u32);
		let t25 = x3 * t24;
		let t26 = iota(0u32);
		let t27 = ix_on(live, t26);
		let t28 = ld_u32((t23.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t27, 32);
		x6 = t25 - t28;
		let t29 = ix_on(live, t26);
		let t30 = ld_u32((t23.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t29, 32);
		let t31 = x6 + t24;
		x7 = i3fbb7c903d16894b(l, lid0, live, t30, t31);
		let t32 = splat(6u32);
		x8 = ceq_r(x4, t32);
		x19 = i542d66b5a4a13bb3(l, lid0, live, x0b, x0i, t23.as_ptr() as *const u8, 0u32, t10);
		x20 = i636ba8dcf43a2c62(l, lid0, live, x0b, x0i, t23.as_ptr() as *const u8, 0u32, t10, x8);
		let t33 = ix_on(live, t26);
		let t34 = ld_u32((t23.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t33, 32);
		let t35 = splat(1u32);
		let t36 = t34 - t35;
		x21 = i542d66b5a4a13bb3(l, lid0, live, x0b, x0i, t23.as_ptr() as *const u8, 0u32, t36);
		let t37 = ix_on(live, t26);
		let t38 = ld_u32((t23.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t37, 32);
		let t39 = t38 - t35;
		x22 = i636ba8dcf43a2c62(l, lid0, live, x0b, x0i, t23.as_ptr() as *const u8, 0u32, t39, x8);
		x23 = cgt_r(x6, t10);
		x24 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		let mut t40 = Z4;
		let t41 = live & x23;
		let t42 = live & !x23;
		if any(&t41) {
			let t43 = x6 - t35;
			let t44 = i542d66b5a4a13bb3(l, lid0, t41, x0b, x0i, t23.as_ptr() as *const u8, 0u32, t43);
			t40 = bsl_w(t41, t44, t40);
		}
		{
			let t45 = splat64(0i64 as u64);
			t40 = bsl_w(t42, t45, t40);
		}
		x25 = t40;
		let mut t46 = Z4;
		let t47 = live & x23;
		let t48 = live & !x23;
		if any(&t47) {
			let t49 = x6 - t35;
			let t50 = i636ba8dcf43a2c62(l, lid0, t47, x0b, x0i, t23.as_ptr() as *const u8, 0u32, t49, x8);
			t46 = bsl_w(t47, t50, t46);
		}
		{
			let t51 = splat64(0i64 as u64);
			t46 = bsl_w(t48, t51, t46);
		}
		x26 = t46;
		x27 = 0u32;
		let mut t52 = live;
		loop {
			let t53 = splat(x27);
			let t54 = clt_r(t53, x4);
			t52 = t52 & t54;
			if !any(&t52) { break; }
			let t55: R<4>;
			let t56 = bits(&t52);
			if t56.count_ones() <= 2 {
				let t57 = words4(x19);
				let t58 = words4(x20);
				let mut t59 = [0u32; 16];
				let mut t60 = t56;
				while t60 != 0 {
					let j = t60.trailing_zeros() as usize;
					t60 &= t60 - 1;
					let t61 = i71d15240d8745ba2(l, lid0, splat(u32::MAX), x27, ((t57[8 + j] as u64) << 32 | t57[j] as u64) as i64, ((t58[8 + j] as u64) << 32 | t58[j] as u64) as i64);
					let t62: u64 = t61 as u64;
					t59[j] = t62 as u32;
					t59[8 + j] = (t62 >> 32) as u32;
				}
				t55 = regs4(t59);
			} else {
				let t63 = splat(x27);
				t55 = i442736a7501b38d7(l, lid0, t52, t63, x19, x20);
			}
			let t64 = (x27 as u64).wrapping_mul(8u64) as usize / 8;
			x9[t64] = bsl_w(t52, t55, x9[t64]);
			let t65 = (x27 as u64).wrapping_mul(8u64) as usize / 8;
			let t66: R<4>;
			let t67 = bits(&t52);
			if t67.count_ones() <= 2 {
				let t68 = words4(x21);
				let t69 = words4(x22);
				let mut t70 = [0u32; 16];
				let mut t71 = t67;
				while t71 != 0 {
					let j = t71.trailing_zeros() as usize;
					t71 &= t71 - 1;
					let t72 = i71d15240d8745ba2(l, lid0, splat(u32::MAX), x27, ((t68[8 + j] as u64) << 32 | t68[j] as u64) as i64, ((t69[8 + j] as u64) << 32 | t69[j] as u64) as i64);
					let t73: u64 = t72 as u64;
					t70[j] = t73 as u32;
					t70[8 + j] = (t73 >> 32) as u32;
				}
				t66 = regs4(t70);
			} else {
				let t74 = splat(x27);
				t66 = i442736a7501b38d7(l, lid0, t52, t74, x21, x22);
			}
			let t75 = ix_on(t52, t26);
			let t76 = ld_u32((t23.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t75, 32);
			let t77: R<4>;
			let t78 = bits(&t52);
			if t78.count_ones() <= 2 {
				let t79 = words4(x9[t65]);
				let t80 = words4(t66);
				let t81 = words2(t76);
				let mut t82 = [0u32; 16];
				let mut t83 = t78;
				while t83 != 0 {
					let j = t83.trailing_zeros() as usize;
					t83 &= t83 - 1;
					let t84 = ibd7d757c3beef502(l, lid0, splat(u32::MAX), ((t79[8 + j] as u64) << 32 | t79[j] as u64) as i64, ((t80[8 + j] as u64) << 32 | t80[j] as u64) as i64, t81[j]);
					let t85: u64 = t84 as u64;
					t82[j] = t85 as u32;
					t82[8 + j] = (t85 >> 32) as u32;
				}
				t77 = regs4(t82);
			} else {
				t77 = ib8bc61976d86f639(l, lid0, t52, x9[t65], t66, t76);
			}
			let t86 = (x27 as u64).wrapping_mul(8u64) as usize / 8;
			x10[t86] = bsl_w(t52, t77, x10[t86]);
			let t87 = (x27 as u64).wrapping_mul(8u64) as usize / 8;
			let t88 = splat64(9223372036854775807i64 as u64);
			x11[t87] = bsl_w(t52, t88, x11[t87]);
			let t89 = (x27 as u64).wrapping_mul(8u64) as usize / 8;
			let t90 = splat64((-9223372036854775807i64).wrapping_sub(1i64) as u64);
			x12[t89] = bsl_w(t52, t90, x12[t89]);
			let t91: R<4>;
			let t92 = bits(&t52);
			if t92.count_ones() <= 2 {
				let t93 = words4(x25);
				let t94 = words4(x26);
				let mut t95 = [0u32; 16];
				let mut t96 = t92;
				while t96 != 0 {
					let j = t96.trailing_zeros() as usize;
					t96 &= t96 - 1;
					let t97 = i71d15240d8745ba2(l, lid0, splat(u32::MAX), x27, ((t93[8 + j] as u64) << 32 | t93[j] as u64) as i64, ((t94[8 + j] as u64) << 32 | t94[j] as u64) as i64);
					let t98: u64 = t97 as u64;
					t95[j] = t98 as u32;
					t95[8 + j] = (t98 >> 32) as u32;
				}
				t91 = regs4(t95);
			} else {
				let t99 = splat(x27);
				t91 = i442736a7501b38d7(l, lid0, t52, t99, x25, x26);
			}
			let t100 = (x27 as u64).wrapping_mul(8u64) as usize / 8;
			x13[t100] = bsl_w(t52, t91, x13[t100]);
			let t101 = (x27 as u64).wrapping_mul(8u64) as usize / 8;
			let t102 = splat64(!0u64);
			x14[t101] = bsl_w(t52, t102, x14[t101]);
			let t103 = (x27 as u64).wrapping_mul(8u64) as usize / 8;
			let t104 = splat64(9223372036854775807i64 as u64);
			x16[t103] = bsl_w(t52, t104, x16[t103]);
			let t105 = (x27 as u64).wrapping_mul(8u64) as usize / 8;
			let t106 = splat64(0u64);
			x15[t105] = bsl_w(t52, t106, x15[t105]);
			let t107 = (x27 as u64).wrapping_mul(8u64) as usize / 8;
			let t108 = splat64((-9223372036854775807i64).wrapping_sub(1i64) as u64);
			x17[t107] = bsl_w(t52, t108, x17[t107]);
			let t109 = (x27 as u64).wrapping_mul(4u64) as usize / 4;
			x18[t109] = bsl_r(t52, t10, x18[t109]);
			let t110 = t52 & live;
			let t111 = x27;
			x27 = x27.wrapping_add(1u32);
		}
		x28 = x6;
		let mut t112 = live;
		loop {
			let t113 = clt_r(x28, x7);
			t112 = t112 & t113;
			if !any(&t112) { break; }
			x29 = i542d66b5a4a13bb3(l, lid0, t112, x0b, x0i, t23.as_ptr() as *const u8, 0u32, x28);
			x30 = i636ba8dcf43a2c62(l, lid0, t112, x0b, x0i, t23.as_ptr() as *const u8, 0u32, x28, x8);
			x31 = x29 - x30;
			let t114 = x29 ^ x30;
			let t115 = x29 ^ x31;
			let t116 = t114 & t115;
			let t117 = lt64s(t116, splat64(0i64 as u64));
			let t118 = x8 & t117;
			let t119 = x24 | t118;
			x24 = bsl_r(t112, t119, x24);
			x32 = 0u32;
			let mut t120 = t112;
			loop {
				let t121 = splat(x32);
				let t122 = clt_r(t121, x4);
				t120 = t120 & t122;
				if !any(&t120) { break; }
				let t123: R<4>;
				let t124 = bits(&t120);
				if t124.count_ones() <= 2 {
					let t125 = words4(x29);
					let t126 = words4(x30);
					let mut t127 = [0u32; 16];
					let mut t128 = t124;
					while t128 != 0 {
						let j = t128.trailing_zeros() as usize;
						t128 &= t128 - 1;
						let t129 = i71d15240d8745ba2(l, lid0, splat(u32::MAX), x32, ((t125[8 + j] as u64) << 32 | t125[j] as u64) as i64, ((t126[8 + j] as u64) << 32 | t126[j] as u64) as i64);
						let t130: u64 = t129 as u64;
						t127[j] = t130 as u32;
						t127[8 + j] = (t130 >> 32) as u32;
					}
					t123 = regs4(t127);
				} else {
					let t131 = splat(x32);
					t123 = i442736a7501b38d7(l, lid0, t120, t131, x29, x30);
				}
				x33 = t123;
				let t132 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				let t133 = lt64s(x33, x11[t132]);
				let mut t134 = Z4;
				let t135 = t120 & t133;
				let t136 = t120 & !t133;
				{
					t134 = bsl_w(t135, x33, t134);
				}
				{
					let t137 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
					t134 = bsl_w(t136, x11[t137], t134);
				}
				let t138 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				x11[t138] = bsl_w(t120, t134, x11[t138]);
				let t139 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				let t140 = lt64s(x12[t139], x33);
				let mut t141 = Z4;
				let t142 = t120 & t140;
				let t143 = t120 & !t140;
				{
					t141 = bsl_w(t142, x33, t141);
				}
				{
					let t144 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
					t141 = bsl_w(t143, x12[t144], t141);
				}
				let t145 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				x12[t145] = bsl_w(t120, t141, x12[t145]);
				let t146 = (x32 as u64).wrapping_mul(4u64) as usize / 4;
				let t147 = !x23;
				let t148 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				let t149 = ne64(x33, x13[t148]);
				let t150 = t147 | t149;
				let mut t151 = Z2;
				let t152 = t120 & t150;
				let t153 = t120 & !t150;
				{
					t151 = bsl_r(t152, t35, t151);
				}
				{
					t151 = bsl_r(t153, t10, t151);
				}
				let t154 = x18[t146] + t151;
				x18[t146] = bsl_r(t120, t154, x18[t146]);
				let t155 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				x13[t155] = bsl_w(t120, x33, x13[t155]);
				let t156 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				let t157 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				let t158 = i3d2399c3f172273a(l, lid0, t120, x33, x9[t156], x28, x10[t157]);
				let t159 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				x35_0 = x14[t159];
				let t160 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				x35_8 = x16[t160];
				let t161 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				x36_0 = x15[t161];
				let t162 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				x36_8 = x17[t162];
				let mut t163 = [[0u8; 16]; 8];
				let t164 = words4(x35_0);
				let t165 = words4(x35_8);
				for j in 0..8 { (t163[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t164[8 + j] as u64) << 32 | t164[j] as u64); (t163[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t165[8 + j] as u64) << 32 | t165[j] as u64) as i64); }
				let t166 = i9d36d878d8d1dbaf(l, lid0, t120, t163.as_ptr() as *const u8, 0u32, t158.as_ptr() as *const u8, 0u32);
				let t167 = ix_on(t120, t26);
				x35_0 = ld_u64((t166.as_ptr() as *const u8) as *const u8, t167, 16);
				let t168 = ix_on(t120, t26);
				x35_8 = ld_u64((t166.as_ptr() as *const u8).wrapping_add(8) as *const u8, t168, 16);
				let mut t169 = [[0u8; 16]; 8];
				let t170 = words4(x36_0);
				let t171 = words4(x36_8);
				for j in 0..8 { (t169[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t170[8 + j] as u64) << 32 | t170[j] as u64); (t169[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t171[8 + j] as u64) << 32 | t171[j] as u64) as i64); }
				let t172 = i1d982a365fc955e1(l, lid0, t120, t169.as_ptr() as *const u8, 0u32, t158.as_ptr() as *const u8, 0u32);
				let t173 = ix_on(t120, t26);
				x36_0 = ld_u64((t172.as_ptr() as *const u8) as *const u8, t173, 16);
				let t174 = ix_on(t120, t26);
				x36_8 = ld_u64((t172.as_ptr() as *const u8).wrapping_add(8) as *const u8, t174, 16);
				let t175 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				x14[t175] = bsl_w(t120, x35_0, x14[t175]);
				let t176 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				x16[t176] = bsl_w(t120, x35_8, x16[t176]);
				let t177 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				x15[t177] = bsl_w(t120, x36_0, x15[t177]);
				let t178 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				x17[t178] = bsl_w(t120, x36_8, x17[t178]);
				let t179 = t120 & live;
				let t180 = x32;
				x32 = x32.wrapping_add(1u32);
			}
			x23 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			let t181 = t112 & live;
			let t182 = x28 + t35;
			let t183 = x28;
			x28 = t182;
		}
		x37 = 0u32;
		let mut t184 = live;
		loop {
			let t185 = splat(x37);
			let t186 = clt_r(t185, x4);
			t184 = t184 & t186;
			if !any(&t184) { break; }
			let t187: R<2>;
			let t188 = bits(&t184);
			if t188.count_ones() <= 2 {
				let t189 = words2(x2);
				let t190 = words2(x3);
				let mut t191 = [0u32; 8];
				let mut t192 = t188;
				while t192 != 0 {
					let j = t192.trailing_zeros() as usize;
					t192 &= t192 - 1;
					let t193: *const u8 = (x0b.wrapping_add(80u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(192));
					let t194 = i4fb2673becf516c2(l, lid0, splat(u32::MAX), t193, t189[j], t190[j], x37);
					t191[j] = t194;
				}
				t187 = regs2(t191);
			} else {
				let t195 = splat(x37);
				t187 = i4bda9d76e9432d3a(l, lid0, t184, x0b.wrapping_add(80u64 as usize), x0i, x2, x3, t195);
			}
			x38 = t187;
			let t196 = (x37 as u64).wrapping_mul(8u64) as usize / 8;
			let t197 = ix_on(t184, t0);
			let t198 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t197, 192);
			let t199: R<2> = lo(x38);
			let t200 = t198 + cat_w(t199, Z2);
			sta_u64(t200, t184, x11[t196]);
			let t201 = (x37 as u64).wrapping_mul(8u64) as usize / 8;
			let t202 = ix_on(t184, t0);
			let t203 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t202, 192);
			let t204 = splat(8u32);
			let t205 = x38 + t204;
			let t206: R<2> = lo(t205);
			let t207 = t203 + cat_w(t206, Z2);
			sta_u64(t207, t184, x12[t201]);
			let t208 = (x37 as u64).wrapping_mul(8u64) as usize / 8;
			let t209 = ix_on(t184, t0);
			let t210 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t209, 192);
			let t211 = splat(16u32);
			let t212 = x38 + t211;
			let t213: R<2> = lo(t212);
			let t214 = t210 + cat_w(t213, Z2);
			sta_u64(t214, t184, x14[t208]);
			let t215 = (x37 as u64).wrapping_mul(8u64) as usize / 8;
			let t216 = ix_on(t184, t0);
			let t217 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t216, 192);
			let t218 = splat(24u32);
			let t219 = x38 + t218;
			let t220: R<2> = lo(t219);
			let t221 = t217 + cat_w(t220, Z2);
			sta_u64(t221, t184, x16[t215]);
			let t222 = (x37 as u64).wrapping_mul(8u64) as usize / 8;
			let t223 = ix_on(t184, t0);
			let t224 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t223, 192);
			let t225 = splat(32u32);
			let t226 = x38 + t225;
			let t227: R<2> = lo(t226);
			let t228 = t224 + cat_w(t227, Z2);
			sta_u64(t228, t184, x15[t222]);
			let t229 = (x37 as u64).wrapping_mul(8u64) as usize / 8;
			let t230 = ix_on(t184, t0);
			let t231 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t230, 192);
			let t232 = splat(40u32);
			let t233 = x38 + t232;
			let t234: R<2> = lo(t233);
			let t235 = t231 + cat_w(t234, Z2);
			sta_u64(t235, t184, x17[t229]);
			let t236 = (x37 as u64).wrapping_mul(4u64) as usize / 4;
			let t237: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x37 == 0u32 { u32::MAX } else { 0 }), x24[r])));
			let mut t238 = Z2;
			let t239 = t184 & t237;
			let t240 = t184 & !t237;
			{
				let t241 = splat(65536u32);
				t238 = bsl_r(t239, t241, t238);
			}
			{
				t238 = bsl_r(t240, t10, t238);
			}
			let t242 = x18[t236] | t238;
			let t243 = ix_on(t184, t0);
			let t244 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t243, 192);
			let t245 = splat(56u32);
			let t246 = x38 + t245;
			let t247: R<2> = lo(t246);
			let t248 = t244 + cat_w(t247, Z2);
			sta_u32(t248, t184, t242);
			let t249 = t184 & live;
			let t250 = x37;
			x37 = x37.wrapping_add(1u32);
		}
	}
}

/// `src_item`.
pub(super) unsafe fn ic1fca8baeddcb2ef(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, mut x1: R<2>, x2: &mut R<2>, x3: &mut R<2>) -> [[u8; 80]; 8] {
	let mut x4 = [[0u8; 80]; 8];
	let mut x5: u32 = 0;
	let [mut x6, mut x7] = [Z2; 2];
	let mut live = k;
	let mut res: [[u8; 80]; 8] = [[0u8; 80]; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 48);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t3, 48);
	let t5 = ief9a5e5d927dcf60(l, lid0, live, t2, t4);
	let t6 = words2(live);
	for j in 0..8 { if t6[j] != 0 { core::ptr::copy(((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 80); } }
	x5 = 0u32;
	let mut t7 = live;
	loop {
		let t8 = splat(if true { u32::MAX } else { 0 });
		t7 = t7 & t8;
		if !any(&t7) { break; }
		let t9 = iota(0u32);
		let t10 = ix_on(t7, t9);
		let t11 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t10, 80);
		let t12 = ix_on(t7, t9);
		let t13 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t12, 80);
		x6 = t11 - t13;
		let t14: R<2>;
		let t15 = bits(&t7);
		if t15.count_ones() <= 2 {
			let mut t16 = [0u32; 8];
			let mut t17 = t15;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
				let t19 = i90ec3571dd8c45c9(l, lid0, splat(u32::MAX), t18);
				t16[j] = t19;
			}
			t14 = regs2(t16);
		} else {
			t14 = i20da1b892bfed53a(l, lid0, t7, x4.as_mut_ptr() as *const u8, 0u32);
		}
		x7 = t14;
		let t20 = x6 + x7;
		let t21 = clt_r(x1, t20);
		let t22 = ix_on(t7, t0);
		let t23 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t22, 48);
		let t24 = splat(x5.wrapping_add(1u32));
		let t25 = ceq_r(t24, t23);
		let t26 = t21 | t25;
		let t27 = t7 & t26;
		if any(&t27) {
			let t28 = cge_r(x1, x6);
			(*x3) = bsl_r(t27, t28, *x3);
			let mut t29 = Z2;
			let t30 = t27 & (*x3);
			let t31 = t27 & !(*x3);
			if any(&t30) {
				let t32 = ix_on(t30, t9);
				let t33 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t32, 80);
				let t34 = ix_on(t30, t9);
				let t35 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t34, 80);
				let t36: R<2>;
				let t37 = bits(&t30);
				if t37.count_ones() <= 2 {
					let t38 = words4(t35);
					let mut t39 = [0u32; 8];
					let mut t40 = t37;
					while t40 != 0 {
						let j = t40.trailing_zeros() as usize;
						t40 &= t40 - 1;
						let t41 = i155e2e3d3c310fd2(l, lid0, splat(u32::MAX), ((t38[8 + j] as u64) << 32 | t38[j] as u64) as usize as *const u8);
						t39[j] = t41;
					}
					t36 = regs2(t39);
				} else {
					t36 = ied1a1717c6a5b3c8(l, lid0, t30, t35);
				}
				let t42 = t36 + x1;
				let t43 = t42 - x6;
				let t44: R<4>;
				let t45 = bits(&t30);
				if t45.count_ones() <= 2 {
					let t46 = words4(t33);
					let t47 = words2(t43);
					let mut t48 = [0u32; 16];
					let mut t49 = t45;
					while t49 != 0 {
						let j = t49.trailing_zeros() as usize;
						t49 &= t49 - 1;
						let t50 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), ((t46[8 + j] as u64) << 32 | t46[j] as u64) as usize as *const u8, t47[j], 1u32);
						t48[j] = vgetq_lane_u32::<0>(t50[0]);
						t48[8 + j] = vgetq_lane_u32::<0>(t50[2]);
					}
					t44 = regs4(t48);
				} else {
					let t51 = splat(1u32);
					t44 = iafb2cfadabd7f763(l, lid0, t30, t33, t43, t51);
				}
				let t52: R<2> = lo(t44);
				t29 = bsl_r(t30, t52, t29);
			}
			if any(&t31) {
				let t53 = ix_on(t31, t9);
				let t54 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t53, 80);
				let t55 = t54 + x1;
				t29 = bsl_r(t31, t55, t29);
			}
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(t27, t29, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
			let t56 = words2(t27);
			for j in 0..8 { if t56[j] != 0 { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
			live = live & !t27;
		}
		let t57 = t7 & live;
		if any(&t57) {
			let t58 = x6 + x7;
			x1 = x1 - t58;
			let t59 = ix_on(t57, t0);
			let t60 = ld_u64(x0b as *const u8, t59, 48);
			let t61 = ix_on(t57, t9);
			let t62 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t61, 80);
			let t63 = ief9a5e5d927dcf60(l, lid0, t57, t60, t62);
			let t64 = words2(t57);
			for j in 0..8 { if t64[j] != 0 { core::ptr::copy(((t63.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 80); } }
		}
		let t65 = t7 & live;
		let t66 = x5;
		x5 = x5.wrapping_add(1u32);
		t7 = t7 & live;
	}
	res
}

/// `wave_filter_count_inner`.
pub(super) unsafe fn ic21430dbe7f36674(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		x13 = i5c42c030236a75e3(l, lid0, live, x11, t11, x12, x10, (arg2 as *const u32).read_unaligned(), 5u32);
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
			x15 = i09beb5125d7c2441(l, lid0, live, arg0, x11, t19, t20, t21, t22, t18.as_ptr(), x12, x10, x13, 5u32);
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

/// `square_map_inner`.
pub(super) unsafe fn ic219430cf365e86e(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: u64 = 0;
	let mut x14 = Z4;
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
		x13 = (x11.wrapping_add(328usize) as *const u64).read_unaligned();
		(x12.wrapping_add(320usize) as *mut u64).write_unaligned(16u64.wrapping_add(8u64.wrapping_mul(x13)));
		(x12.wrapping_add(328usize) as *mut u64).write_unaligned(x13);
		let t11 = (x11.wrapping_add(336usize) as *const u8).add((x10 as usize) * 8);
		let mut t12: R<4>;
		if all(&live) {
			let t13 = vld2q_u32((t11 as *const u32).add(0));
			let t14 = vld2q_u32((t11 as *const u32).add(8));
			t12 = R([t13.0, t14.0, t13.1, t14.1]);
		} else {
			let t15 = ix_on(live, t0);
			t12 = ld_u64(x11.wrapping_add(336usize) as *const u8, t15, 8);
		}
		x14 = t12;
		let t16 = x14 * x14;
		let t17 = t16 * x14;
		let t18 = (x12.wrapping_add(336usize) as *const u8).add((x10 as usize) * 8);
		if all(&live) {
			vst2q_u32((t18 as *mut u32).add(0), uint32x4x2_t(t17[0], t17[2]));
			vst2q_u32((t18 as *mut u32).add(8), uint32x4x2_t(t17[1], t17[3]));
		} else {
			stj_u64(live, t17, |j| (t18 as *mut u64).add(j) as *mut u8);
		}
	}
}

/// `delta_start`.
pub(super) unsafe fn ic22eaedf5ac4dfc6(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let [mut x2, mut x3] = [Z2; 2];
	let mut x4 = Z4;
	let mut live = k;
	let mut res = Z2;
	x2 = Z2;
	x3 = x1;
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x3, t1);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3: R<4>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let t5 = words4(x0);
			let t6 = words2(x3);
			let mut t7 = [0u32; 16];
			let mut t8 = t4;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = if760e5411abc21d8(l, lid0, splat(u32::MAX), ((t5[8 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, t6[j]);
				let t10: u64 = t9 as usize as u64;
				t7[j] = t10 as u32;
				t7[8 + j] = (t10 >> 32) as u32;
			}
			t3 = regs4(t7);
		} else {
			t3 = i09ae6b003498f218(l, lid0, t0, x0, x3);
		}
		x4 = t3;
		let t11 = addrs_w(x4, t0);
		let t12: R<2>;
		let t13 = bits(&t0);
		if t13.count_ones() <= 2 {
			let t14 = words4(x4);
			let mut t15 = [0u32; 8];
			let mut t16 = t13;
			while t16 != 0 {
				let j = t16.trailing_zeros() as usize;
				t16 &= t16 - 1;
				let t17 = idd17666eae9f8eed(l, lid0, splat(u32::MAX), ((t14[8 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8);
				t15[j] = if t17 { u32::MAX } else { 0 };
			}
			t12 = regs2(t15);
		} else {
			t12 = idf1bf0d3e4699a50(l, lid0, t0, x4);
		}
		let t18 = !t12;
		let t19 = t0 & t18;
		if any(&t19) {
			let t20: R<2>;
			let t21 = bits(&t19);
			if t21.count_ones() <= 2 {
				let t22 = words4(x4);
				let mut t23 = [0u32; 8];
				let mut t24 = t21;
				while t24 != 0 {
					let j = t24.trailing_zeros() as usize;
					t24 &= t24 - 1;
					let t25 = i6660b36bab760404(l, lid0, splat(u32::MAX), ((t22[8 + j] as u64) << 32 | t22[j] as u64) as usize as *const u8);
					t23[j] = t25;
				}
				t20 = regs2(t23);
			} else {
				t20 = i46ef57e543a83427(l, lid0, t19, x4);
			}
			let t26 = x2 + t20;
			res = bsl_r(t19, t26, res);
			live = live & !t19;
		}
		let t27 = t0 & live;
		if any(&t27) {
			let t28: R<2>;
			let t29 = bits(&t27);
			if t29.count_ones() <= 2 {
				let t30 = words4(x4);
				let mut t31 = [0u32; 8];
				let mut t32 = t29;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					let t33 = ib982d6185cf64269(l, lid0, splat(u32::MAX), ((t30[8 + j] as u64) << 32 | t30[j] as u64) as usize as *const u8);
					t31[j] = t33;
				}
				t28 = regs2(t31);
			} else {
				t28 = ibac6f3f262721009(l, lid0, t27, x4);
			}
			let t34 = x2 + t28;
			x2 = bsl_r(t27, t34, x2);
			let t35: R<2>;
			let t36 = bits(&t27);
			if t36.count_ones() <= 2 {
				let t37 = words4(x4);
				let mut t38 = [0u32; 8];
				let mut t39 = t36;
				while t39 != 0 {
					let j = t39.trailing_zeros() as usize;
					t39 &= t39 - 1;
					let t40 = ia1d39e564367d042(l, lid0, splat(u32::MAX), ((t37[8 + j] as u64) << 32 | t37[j] as u64) as usize as *const u8);
					t38[j] = t40;
				}
				t35 = regs2(t38);
			} else {
				t35 = i6f108149736d4ed5(l, lid0, t27, x4);
			}
			x3 = t35;
		}
		t0 = t0 & live;
	}
	if any(&live) {
		res = bsl_r(live, x2, res);
		live = live & !live;
	}
	res
}

/// `ch_steps`.
#[inline]
pub(super) unsafe fn ic2501c0538e846b5(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: R<4>) -> [[u8; 208]; 8] {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: [[u8; 208]; 8] = [[0u8; 208]; 8];
	if !any(&live) { return res; }
	let t0 = i56a767b4ec2b84cf(l, lid0, live, a0, a1, 0u32, x1, 1u32, x2);
	for j in 0..8 { { res[j] = (((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *const [u8; 208]).read_unaligned(); } }
	return res;
}

/// `wv_settled`.
pub(super) unsafe fn ic2857a3e659cefad(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32) -> R<2> {
	let [mut x5, mut x6, mut x7] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0: R<2>;
	if (8u32.wrapping_mul(4u32)) == 4u32 && ((x2.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
		let t1 = (x1 as *const u8).add((x2.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
		t0 = R(core::array::from_fn(|r| vld1q_u32((t1 as *const u32).add(4 * r))));
	} else {
		let mut t2 = Z2;
		if ((x2.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
			let t3 = (x1 as *const u8).add((x2.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
			let t4 = (8u32.wrapping_mul(4u32) as usize) * 1;
			t2 = ldj_u32(|j| t3.add(j * t4) as *const u8);
		} else {
			let t5: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32).wrapping_add(480u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))));
			let t6 = ix_on(live, t5);
			t2 = ld_u32(x1 as *const u8, t6, 1);
		}
		t0 = t2;
	}
	let t7 = splat64(x0 as usize as u64);
	x5 = iac98e9ce7091c25a(l, lid0, live, t7, t0, 4u32);
	let t8: R<2>;
	if (8u32.wrapping_mul(4u32)) == 4u32 && ((x2.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
		let t9 = (x1 as *const u8).add((x2.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
		t8 = R(core::array::from_fn(|r| vld1q_u32((t9 as *const u32).add(4 * r))));
	} else {
		let mut t10 = Z2;
		if ((x2.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
			let t11 = (x1 as *const u8).add((x2.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
			let t12 = (8u32.wrapping_mul(4u32) as usize) * 1;
			t10 = ldj_u32(|j| t11.add(j * t12) as *const u8);
		} else {
			let t13: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(480u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))));
			let t14 = ix_on(live, t13);
			t10 = ld_u32(x1 as *const u8, t14, 1);
		}
		t8 = t10;
	}
	x6 = t8;
	let t15 = splat(4294967295u32);
	let t16 = ceq_r(x5, t15);
	let t17: R<2> = R(core::array::from_fn(|r| vshlq_u32(x5[r], vdupq_n_s32(-3))));
	let t18 = splat(x3);
	let t19 = cne_r(t17, t18);
	let t20 = t16 | t19;
	let t21 = live & t20;
	{
		res = bsl_r(t21, t15, res);
		live = live & !t21;
	}
	if any(&live) {
		let t22: R<2>;
		if ((x4) == (4u32)) {
			let t23 = splat(5u32);
			let t24 = ceq_r(x6, t23);
			let t25 = splat(6u32);
			let t26 = ceq_r(x6, t25);
			let t27 = t24 | t26;
			let t28 = splat(7u32);
			let t29 = ceq_r(x6, t28);
			let t30 = t27 | t29;
			t22 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t30[r])));
		} else {
			let t31 = Z2;
			let t32 = ceq_r(x6, t31);
			let t33: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x4 == 3u32 { u32::MAX } else { 0 }), t32[r])));
			let t34: R<2>;
			if (8u32.wrapping_mul(4u32)) == 4u32 && ((x2.wrapping_mul(8u32).wrapping_add(2u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
				let t35 = (x1 as *const u8).add((x2.wrapping_mul(8u32).wrapping_add(2u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
				t34 = R(core::array::from_fn(|r| vld1q_u32((t35 as *const u32).add(4 * r))));
			} else {
				let mut t36 = Z2;
				if ((x2.wrapping_mul(8u32).wrapping_add(2u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
					let t37 = (x1 as *const u8).add((x2.wrapping_mul(8u32).wrapping_add(2u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
					let t38 = (8u32.wrapping_mul(4u32) as usize) * 1;
					t36 = ldj_u32(|j| t37.add(j * t38) as *const u8);
				} else {
					let t39: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(8u32).wrapping_add(2u32).wrapping_mul(4u32).wrapping_add(480u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))));
					let t40 = ix_on(live, t39);
					t36 = ld_u32(x1 as *const u8, t40, 1);
				}
				t34 = t36;
			}
			let t41 = ceq_r(t34, t31);
			let t42 = t33 & t41;
			t22 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t42[r])));
		}
		x7 = tst_r(t22, t22);
		let mut t43 = Z2;
		let t44 = live & x7;
		let t45 = live & !x7;
		{
			let t46: R<2> = R(core::array::from_fn(|r| vandq_u32(x5[r], vdupq_n_u32(7u32))));
			t43 = bsl_r(t44, t46, t43);
		}
		{
			t43 = bsl_r(t45, t15, t43);
		}
		res = bsl_r(live, t43, res);
		live = live & !live;
	}
	res
}

/// `xt_of`.
#[inline]
pub(super) unsafe fn ic2cecc68645f5f82(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: R<4>, x3: *const u8, x4: R<2>, x5b: *const u8, x5i: u32) -> [[u8; 120]; 8] {
	let mut live = k;
	let mut res: [[u8; 120]; 8] = [[0u8; 120]; 8];
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat64(x1 as usize as u64);
	let t2 = splat64(x3 as usize as u64);
	let t3 = splat(4294967295u32);
	let t4 = Z2;
	let t5 = i58996f2dfd8eb505(l, lid0, live, t0, t1, x2, t2, x4, x5b, x5i, t3, t3, t4, t4, t4, t3);
	for j in 0..8 { { res[j] = (((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(120)) as *const [u8; 120]).read_unaligned(); } }
	return res;
}

/// `runs_first`.
pub(super) unsafe fn ic2cfa652d24348c0(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i225409e879c226f2(l, lid0, live, x0);
	let t1 = i7cb0a6d71b7d99ed(l, lid0, live, x0, x1);
	let t2: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t1[r])));
	let t3: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t1[r])));
	let t4 = cat_w(t2, t3);
	let t5 = t0 + t4;
	let t6 = ib6e985dd9d3ad122(l, lid0, live, t5);
	let t7 = splat(1u32);
	let t8 = x1 + t7;
	res = ceq_r(t6, t8);
	return res;
}

/// `rr_number`.
pub(super) unsafe fn ic2e68a523d5088c7(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 36], x1: R<2>, x2: &mut R<4>) -> R<2> {
	let [mut x4, mut x5, mut x8, mut x3_8, mut x3_12] = [Z2; 5];
	let [mut x6, mut x7, mut x3_0] = [Z4; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i99a4191c8c8b927e(l, lid0, live, &mut (*x0), x1);
	let t1 = splat(44u32);
	let t2 = cne_r(t0, t1);
	let t3 = live & t2;
	{
		let t4 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t3, t4, res);
		live = live & !t3;
	}
	if any(&live) {
		let t5 = i02c71eaf8fcd10ea(l, lid0, live, &mut (*x0), x1);
		let t6 = iota(0u32);
		let t7 = ix_on(live, t6);
		x3_0 = ld_u64((t5.as_ptr() as *const u8) as *const u8, t7, 24);
		let t8 = addrs_w(x3_0, live);
		let t9 = ix_on(live, t6);
		x3_8 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(8) as *const u8, t9, 24);
		let t10 = ix_on(live, t6);
		x3_12 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(12) as *const u8, t10, 24);
		x4 = x3_8;
		let t11 = clt_r(x4, x3_12);
		let t12: R<2> = lo(x4);
		let t13 = x3_0 + cat_w(t12, Z2);
		let t14 = lda_u8(t13, live);
		let t15 = splat(45i32 as u32);
		let t16 = ceq_r(t14, t15);
		x5 = t11 & t16;
		let t17 = clt_r(x4, x3_12);
		let t18: R<2> = lo(x4);
		let t19 = x3_0 + cat_w(t18, Z2);
		let t20 = lda_u8(t19, live);
		let t21 = ceq_r(t20, t15);
		let t22: R<2> = lo(x4);
		let t23 = x3_0 + cat_w(t22, Z2);
		let t24 = lda_u8(t23, live);
		let t25 = splat(43i32 as u32);
		let t26 = ceq_r(t24, t25);
		let t27 = t21 | t26;
		let t28 = t17 & t27;
		let t29 = live & t28;
		{
			let t30 = x4;
			x4 = x4 - t29;
		}
		let t31 = ceq_r(x4, x3_12);
		let t32 = live & t31;
		{
			let t33 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t32, t33, res);
			live = live & !t32;
		}
		if any(&live) {
			x6 = splat64(0u64);
			let mut t34 = Z4;
			let t35 = live & x5;
			let t36 = live & !x5;
			{
				let t37 = splat64(9223372036854775808u64);
				t34 = bsl_w(t35, t37, t34);
			}
			{
				let t38 = splat64(9223372036854775807u64);
				t34 = bsl_w(t36, t38, t34);
			}
			x7 = t34;
			let mut t39 = live;
			loop {
				let t40 = clt_r(x4, x3_12);
				t39 = t39 & t40;
				if !any(&t39) { break; }
				let t41: R<2> = lo(x4);
				let t42 = x3_0 + cat_w(t41, Z2);
				let t43 = lda_u8(t42, t39);
				let t44 = splat(48u32);
				x8 = t43 - t44;
				let t45 = splat(9u32);
				let t46 = cgt_r(x8, t45);
				let t47: R<2> = lo(x8);
				let t48 = x7 - cat_w(t47, Z2);
				let t49 = splat(10u32);
				let (mut t50xl, mut t50xh, mut t50yl, mut t50yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
				vst1q_u32(t50xl.as_mut_ptr().add(0), t48[0]); vst1q_u32(t50xh.as_mut_ptr().add(0), t48[2]); vst1q_u32(t50yl.as_mut_ptr().add(0), t49[0]); vst1q_u32(t50yh.as_mut_ptr().add(0), Z);
				vst1q_u32(t50xl.as_mut_ptr().add(4), t48[1]); vst1q_u32(t50xh.as_mut_ptr().add(4), t48[3]); vst1q_u32(t50yl.as_mut_ptr().add(4), t49[1]); vst1q_u32(t50yh.as_mut_ptr().add(4), Z);
				for j in 0..8 { let q = (((t50xh[j] as u64) << 32 | t50xl[j] as u64) as u64).checked_div(((t50yh[j] as u64) << 32 | t50yl[j] as u64) as u64).unwrap_or(0) as u64; t50xl[j] = q as u32; t50xh[j] = (q >> 32) as u32; }
				let t51: R<2> = R([vld1q_u32(t50xl.as_ptr().add(0)), vld1q_u32(t50xl.as_ptr().add(4))]);
				let t52: R<2> = R([vld1q_u32(t50xh.as_ptr().add(0)), vld1q_u32(t50xh.as_ptr().add(4))]);
				let t53 = cat_w(t51, t52);
				let t54 = lt64(t53, x6);
				let t55 = t46 | t54;
				let t56 = t39 & t55;
				{
					let t57 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = bsl_r(t56, t57, res);
					live = live & !t56;
				}
				let t58 = t39 & live;
				if any(&t58) {
					let t59 = x6 * splat64(10u64);
					let t60: R<2> = lo(x8);
					let t61 = t59 + cat_w(t60, Z2);
					x6 = bsl_w(t58, t61, x6);
				}
				let t62 = t39 & live;
				let t63 = splat(1u32);
				let t64 = x4 + t63;
				let t65 = x4;
				x4 = t64;
				t39 = t39 & live;
			}
			if any(&live) {
				let mut t66 = Z4;
				let t67 = live & x5;
				let t68 = live & !x5;
				{
					let t69 = splat64(0u64) - x6;
					t66 = bsl_w(t67, t69, t66);
				}
				{
					t66 = bsl_w(t68, x6, t66);
				}
				(*(core::ptr::addr_of_mut!(*x2) as *mut [R<4>; 1]))[0] = bsl_w(live, t66, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<4>; 1]))[0]);
				let t70 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(live, t70, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `kill_place`.
pub(super) unsafe fn ic2e6caaa621da007(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2: R<2>, x3: R<2>, x4: R<2>, x5: u32) -> R<2> {
	let [mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15] = [Z2; 10];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(16u32);
	x6 = x4 * t0;
	let t1 = iota(x5);
	let mut t2x = [0u32; 8];
	let mut t2y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t2x.as_mut_ptr().add(4 * r), t1[r]); vst1q_u32(t2y.as_mut_ptr().add(4 * r), x6[r]); }
	for j in 0..8 { t2x[j] = (t2x[j] as u32).checked_div(t2y[j] as u32).unwrap_or(0) as u32; }
	let t3: R<2> = R([vld1q_u32(t2x.as_ptr().add(0)), vld1q_u32(t2x.as_ptr().add(4))]);
	x7 = t3 * x6;
	let mut t4x = [0u32; 8];
	let mut t4y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t4x.as_mut_ptr().add(4 * r), t1[r]); vst1q_u32(t4y.as_mut_ptr().add(4 * r), x4[r]); }
	for j in 0..8 { t4x[j] = (t4x[j] as u32).checked_div(t4y[j] as u32).unwrap_or(0) as u32; }
	let t5: R<2> = R([vld1q_u32(t4x.as_ptr().add(0)), vld1q_u32(t4x.as_ptr().add(4))]);
	x8 = t5 * x4;
	let t6: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x5.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
	let t7 = x2 + t6;
	let t8: R<2> = lo(t7);
	let t9 = x1 + cat_w(t8, Z2);
	x9 = lda_u32(t9, live);
	let t10 = t1 - x8;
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
				let t32 = splat(4u32);
				let t33 = t32 * x15;
				let t34 = x2 + t33;
				let t35: R<2> = lo(t34);
				let t36 = x1 + cat_w(t35, Z2);
				let t37 = lda_u32(t36, t29);
				let t38: R<2>;
				let t39 = bits(&t29);
				if t39.count_ones() <= 2 {
					let t40 = words2(t37);
					let t41 = words2(x9);
					let mut t42 = [0u32; 8];
					let mut t43 = t39;
					while t43 != 0 {
						let j = t43.trailing_zeros() as usize;
						t43 &= t43 - 1;
						let t44 = i7abf894af2b501d6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(16)), t40[j], t41[j]);
						t42[j] = if t44 { u32::MAX } else { 0 };
					}
					t38 = regs2(t42);
				} else {
					t38 = i242d02716d9b09dc(l, lid0, t29, x0b, x0i, t37, x9);
				}
				let t45 = t29 & t38;
				{
					let t46 = splat(1u32);
					let t47 = x15 + t46;
					x13 = bsl_r(t45, t47, x13);
				}
				let t48 = t29 & !t38;
				{
					x14 = bsl_r(t48, x15, x14);
				}
			}
			let t49 = x13 - x12;
			let t50 = x10 + t49;
			x10 = bsl_r(t22, t50, x10);
		}
		let t51 = t17 & live;
		let t52 = x12 + x4;
		x12 = bsl_r(t51, t52, x12);
	}
	res = x10;
	return res;
}

/// `chunks_hold`.
pub(super) unsafe fn ic32376666e416898(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<2>) -> R<4> {
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z4;
	x2 = R(core::array::from_fn(|r| vshlq_u32(x0[r], vdupq_n_s32(-2))));
	let t0: R<2> = lo(x2);
	let t1 = shlv64(splat64(1u64), t0);
	let t2 = t1 - splat64(1u64);
	let t3: R<2> = lo(x1);
	let t4 = shlv64(t2, t3);
	let t5: R<2> = R(core::array::from_fn(|r| vandq_u32(x0[r], vdupq_n_u32(3u32))));
	let t6 = i7854d5b16008f027(l, lid0, live, x0, x1);
	let t7: R<2> = lo(t5);
	let t8 = cat_w(t7, Z2) * t6;
	res = t4 + t8;
	return res;
}

/// `runs_diff`.
pub(super) unsafe fn ic32ca02fe5bc3792(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = x0 + splat64(600u64);
	let t1 = lda_u64(t0, live);
	let t2 = splat(4u32);
	let t3 = t2 * x1;
	let t4: R<2> = lo(t3);
	let t5 = t1 + cat_w(t4, Z2);
	let t6 = x0 + t5;
	sta_u32(t6, live, x2);
	iae650d0a29f9a758(l, lid0, live, x0, x1, x2);
}

/// `atoms_place`.
pub(super) unsafe fn ic34ddcccff3acc59(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: R<4>) {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	x3 = ib161abb0e61ee47a(l, lid0, live, x0, 80u32, 8u32);
	x4 = i0770a6795668aa05(l, lid0, live, x0, 48u32);
	let t0: R<2> = lo(x2);
	let t1 = splat(x4);
	x5 = t0 & t1;
	loop {
		let t2 = splat(8u32);
		let t3 = t2 * x5;
		let t4 = splat(x3);
		let t5 = t4 + t3;
		let t6 = ix_on(live, t5);
		let t7 = ld_u32((x0 as *const *const u8).read_unaligned() as *const u8, t6, 1);
		let t8 = Z2;
		let t9 = cne_r(t7, t8);
		let t10 = t9 & live;
		if !any(&t10) { break; }
		let t11 = splat(1u32);
		let t12 = x5 + t11;
		let t13 = splat(x4);
		x5 = t12 & t13;
	}
	let t14 = shr64(x2, 32u64 as u32);
	let t15: R<2> = lo(t14);
	let t16 = splat(8u32);
	let t17 = t16 * x5;
	let t18 = splat(x3);
	let t19 = t18 + t17;
	let t20 = splat(4u32);
	let t21 = t19 + t20;
	let t22 = words2(t21);
	stj_u32(live, t15, |j| ((x0 as *const *const u8).read_unaligned() as *mut u8).add(t22[j] as usize * 1));
	let t23 = t16 * x5;
	let t24 = splat(x3);
	let t25 = t24 + t23;
	let t26 = splat(x1.wrapping_add(1u32));
	let t27 = words2(t25);
	stj_u32(live, t26, |j| ((x0 as *const *const u8).read_unaligned() as *mut u8).add(t27[j] as usize * 1));
}

/// `reach`.
pub(super) unsafe fn ic39b5577d2f0ba3d(l: &Launch, lid0: u32, k: R<2>, arg5: *const u8, x1: u32, x2: R<4>) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let t0 = ge64(splat64((arg5.wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64), x2);
	let t1 = t0 & live;
	if any(&t1) {
		res = 1i32 != 0;
		return res;
	}
	let t2 = lt64(splat64(4294967295u64), x2);
	let mut t3 = Z2;
	let t4 = live & t2;
	let t5 = live & !t2;
	{
		let t6 = splat(4294967295u32);
		t3 = bsl_r(t4, t6, t3);
	}
	{
		let t7: R<2> = lo(x2);
		t3 = bsl_r(t5, t7, t3);
	}
	let t8 = id4dc394187a5c3ac(l, lid0, live, arg5.wrapping_add((30u32.wrapping_add(x1) as u64).wrapping_mul(4u64) as usize), t3);
	(arg5.wrapping_add(91u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
	res = 0i32 != 0;
	return res;
}

/// `own_get`.
pub(super) unsafe fn ic4013653012b2b21(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> R<4> {
    let a0: bool = (x0.wrapping_add(24usize) as *const bool).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a2: u32 = (x0.wrapping_add(20usize) as *const u32).read_unaligned();
    let a3: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a4: u32 = (x0.wrapping_add(16usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0: R<4>;
	if a0 {
		let t1: u32 = (a1.wrapping_add((a2.wrapping_add(4u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned();
		t0 = i3a8f2c5af5c87a47(l, lid0, live, x0.wrapping_add(32usize), t1, x2);
	} else {
		t0 = i2a7d88ba22bba310(l, lid0, live, a3, a4, x1, x2);
	}
	res = t0;
	return res;
}

/// `state_end`.
pub(super) unsafe fn ic456bd3858f50895(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if ((x1) == (4294967295u32)) {
		t0 = 0u32;
	} else {
		let t1 = i4560adcb0cc2c4fa(l, lid0, live, x0, x1);
		let t2 = iota(0u32);
		let t3 = ix_on(live, t2);
		let t4 = ld_u32((t1.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t3, 80);
		let t5 = (bits(&live).trailing_zeros() as usize).min(7);
		let t6 = words2(t4);
		t0 = { let j = t5; t6[j] };
	}
	res = t0;
	return res;
}

/// `room_of_room_of_inner`.
pub(super) unsafe fn ic46ee099deb1d25d(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x19: [R<2>; 9] = [Z2; 9];
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x15: *const u8 = core::ptr::null();
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: *const u8 = core::ptr::null();
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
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
	x15 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x16 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x20 = 0u32;
	x21 = 0u32;
	loop {
		if !(x21 < 9u32) { break; }
		let t15 = (x21 as u64).wrapping_mul(4u64) as usize / 4;
		let t16 = Z2;
		x19[t15] = t16;
		let t17 = x21;
		x21 = x21.wrapping_add(1u32);
	}
	x22 = i2f8ba3661375c634(l, lid0, x16);
	x23 = x9;
	loop {
		let t18 = iota(x23);
		let t19 = splat(x22);
		let t20 = clt_r(t18, t19);
		if !all(&t20) { break; }
		let t21 = i5b44927bd5e820af(l, lid0, splat(u32::MAX), x16, x23);
		let t22: R<2> = lo(t21);
		let t23 = splat(u32::MAX);
		ia9bac99d5be5885b(l, lid0, t23, x15, t22, &mut x19);
		x23 = x23.wrapping_add(x10);
	}
	let mut t24 = live;
	loop {
		let t25 = iota(x23);
		let t26 = splat(x22);
		let t27 = clt_r(t25, t26);
		t24 = t24 & t27;
		if !any(&t24) { break; }
		let t28: R<4>;
		let t29 = bits(&t24);
		if t29.count_ones() <= 2 {
			let mut t30 = [0u32; 16];
			let mut t31 = t29;
			while t31 != 0 {
				let j = t31.trailing_zeros() as usize;
				t31 &= t31 - 1;
				let t32 = ic7474d6b40a5db1b(l, lid0, x16, x23.wrapping_add(j as u32));
				let t33: u64 = t32 as u64;
				t30[j] = t33 as u32;
				t30[8 + j] = (t33 >> 32) as u32;
			}
			t28 = regs4(t30);
		} else {
			t28 = i5b44927bd5e820af(l, lid0, t24, x16, x23);
		}
		let t34: R<2> = lo(t28);
		ia9bac99d5be5885b(l, lid0, t24, x15, t34, &mut x19);
		let t35 = t24 & live;
		x23 = x23.wrapping_add(x10);
	}
	x20 = (x17.wrapping_add(344usize) as *const u64).read_unaligned() as u32;
	x24 = 0u32;
	loop {
		if !(x24 < 9u32) { break; }
		let t36 = (x24 as u64).wrapping_mul(4u64) as usize / 4;
		x25 = i095ce40603a4dd25(l, lid0, splat(u32::MAX), x19[t36], x9, x10, arg8);
		if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
		} else {
			let t37 = iota(x9);
			let t38 = Z2;
			let t39 = ceq_r(t37, t38);
			let t40 = live & t39;
			{
				if any(&t40) { (x18.wrapping_add((320u32.wrapping_add(8u32.wrapping_mul(x24)) as u64) as usize) as *mut u64).write_unaligned((x25 as u64).wrapping_add(x20 as u64)); }
			}
		}
		let t41 = x24;
		x24 = x24.wrapping_add(1u32);
	}
}

/// `wv_chain_at`.
pub(super) unsafe fn ic4722b9aa74024dd(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(520u64);
	let t1 = lda_u32(t0, live);
	let t2 = splat(4u32);
	let t3 = t2 * x1;
	let t4 = t1 + t3;
	let t5: R<2> = lo(t4);
	let t6 = x0 + cat_w(t5, Z2);
	res = lda_u32(t6, live);
	return res;
}

/// `wv_adder`.
pub(super) unsafe fn ic49eb2124985899e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = ic4722b9aa74024dd(l, lid0, live, x0, x1);
	let t1 = splat(24u32);
	let t2 = t0 + t1;
	let t3: R<2> = lo(t2);
	let t4 = x0 + cat_w(t3, Z2);
	x3 = lda_u32(t4, live);
	x4 = 0u32;
	let mut t5 = live;
	loop {
		let t6 = splat(x4);
		let t7 = cle_r(t6, x3);
		t5 = t5 & t7;
		if !any(&t5) { break; }
		let t8: R<2>;
		let t9 = bits(&t5);
		if t9.count_ones() <= 2 {
			let t10 = words4(x0);
			let t11 = words2(x1);
			let mut t12 = [0u32; 8];
			let mut t13 = t9;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i8b4ab68150035ed2(l, lid0, splat(u32::MAX), ((t10[8 + j] as u64) << 32 | t10[j] as u64) as usize as *const u8, t11[j], x4);
				t12[j] = t14;
			}
			t8 = regs2(t12);
		} else {
			let t15 = splat(x4);
			t8 = iff65a2ae1240dfca(l, lid0, t5, x0, x1, t15);
		}
		x5 = t8;
		let t16: R<2>;
		let t17 = bits(&t5);
		if t17.count_ones() <= 2 {
			let t18 = words4(x0);
			let t19 = words2(x5);
			let mut t20 = [0u32; 8];
			let mut t21 = t17;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = ia8c1ceacce0f0c69(l, lid0, splat(u32::MAX), ((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j]);
				t20[j] = t22;
			}
			t16 = regs2(t20);
		} else {
			t16 = ic0feac778f5355a9(l, lid0, t5, x0, x5);
		}
		let t23 = ceq_r(t16, x2);
		let t24 = t5 & t23;
		{
			res = bsl_r(t24, x5, res);
			live = live & !t24;
		}
		let t25 = t5 & live;
		let t26 = x4;
		x4 = x4.wrapping_add(1u32);
		t5 = t5 & live;
	}
	if any(&live) {
		let t27 = splat(4294967295u32);
		res = bsl_r(live, t27, res);
		live = live & !live;
	}
	res
}

/// `plan_order_order_items_n`.
pub(super) unsafe fn ic4bf2ce3a5080bfd(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	if (((x2.wrapping_add(80usize) as *const u64).read_unaligned()) != (0u64)) {
		let t0 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		res = (t0.wrapping_add(320usize) as *const u32).read_unaligned();
		return res;
	}
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = (t1.wrapping_add(484usize) as *const u32).read_unaligned();
	return res;
}

/// `ord_a1`.
pub(super) unsafe fn ic4e8741f44147df2(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
    let a0: u32 = (x0.wrapping_add(108usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(132usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(120usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i81a1ec6efbb41758(l, lid0, live, a0);
	let t1: u32;
	if (((t0).checked_rem(2u32).unwrap_or(0)) == (0u32)) {
		t1 = a1;
	} else {
		t1 = a2;
	}
	res = t1;
	return res;
}

/// `ic_words`.
#[inline]
pub(super) unsafe fn ic5274842bcb4f6c2(l: &Launch, lid0: u32, k: R<2>, x0: u64, x1: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	res = x0.wrapping_mul(x1 as u64).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
	return res;
}

/// `wv_own_set_chain`.
pub(super) unsafe fn ic527d3cc2ad0c658(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let [mut x1, mut x2, mut x3, mut x4] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t1, 120);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t3, 120);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t5, 120);
	let t7 = Z2;
	let t8 = i3440cf059c1b5924(l, lid0, live, t4, t6, t7);
	let t9: R<2> = lo(t8);
	let t10 = t2 + cat_w(t9, Z2);
	x1 = lda_u32(t10, live);
	let t11 = ix_on(live, t0);
	let t12 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t11, 120);
	let t13 = ix_on(live, t0);
	let t14 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t13, 120);
	let t15 = ix_on(live, t0);
	let t16 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t15, 120);
	let t17 = ic4722b9aa74024dd(l, lid0, live, t16, x1);
	let t18 = splat(24u32);
	let t19 = t17 + t18;
	let t20: R<2> = lo(t19);
	let t21 = t14 + cat_w(t20, Z2);
	let t22 = lda_u32(t21, live);
	x2 = iff65a2ae1240dfca(l, lid0, live, t12, x1, t22);
	let t23 = ix_on(live, t0);
	let t24 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t23, 120);
	let t25 = i57573a10148c7564(l, lid0, live, t24, x2);
	let t26 = splat(6u32);
	let t27 = cne_r(t25, t26);
	let t28 = live & !t27;
	let mut t29: R<2> = t27;
	if any(&t28) {
		let t30 = ix_on(t28, t0);
		let t31 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t30, 120);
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
		let t42 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t41, 120);
		let t43 = ix_on(live, t0);
		let t44 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t43, 120);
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
			let t65 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t64, 120);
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
					let t72: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
					let t73 = i32782b651db07a7e(l, lid0, splat(u32::MAX), ((t68[8 + j] as u64) << 32 | t68[j] as u64) as usize as *const u8, t72, t69[j]);
					t70[j] = t73;
				}
				t66 = regs2(t70);
			} else {
				t66 = i9dc78484e9b0ed48(l, lid0, t63, t65, x0b.wrapping_add(40u64 as usize), x0i, x3);
			}
			t61 = bsl_r(t63, t66, t61);
		}
		x4 = t61;
		let t74 = cne_r(x4, t59);
		let t75 = live & t74;
		let mut t76: R<2> = t74;
		if any(&t75) {
			let t77 = ix_on(t75, t0);
			let t78 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t77, 120);
			let t79 = ix_on(t75, t0);
			let t80 = ld_u32(x0b.wrapping_add(40u64 as usize).wrapping_add(36u64 as usize) as *const u8, t79, 120);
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

/// `ch_analyse`.
pub(super) unsafe fn ic5540c893457f7f8(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<2>, x3: R<2>, x4: R<4>, x5: R<4>) -> R<2> {
    let a0: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x8 = [[0u8; 208]; 8];
	let mut x17 = [[0u8; 208]; 8];
	let mut x40 = [[0u8; 208]; 8];
	let mut x46 = [[0u8; 208]; 8];
	let mut x53 = [[0u8; 208]; 8];
	let mut x58 = [[0u8; 208]; 8];
	let mut x63 = [[0u8; 208]; 8];
	let mut x65 = [[0u8; 208]; 8];
	let mut x67 = [[0u8; 208]; 8];
	let mut x14: u32 = 0;
	let mut x22: u32 = 0;
	let mut x25: u32 = 0;
	let mut x32: u32 = 0;
	let mut x36: u32 = 0;
	let mut x38: u32 = 0;
	let mut x49: u32 = 0;
	let mut x55: u32 = 0;
	let mut x61: u32 = 0;
	let [mut x6, mut x7, mut x9, mut x10, mut x13, mut x15, mut x18, mut x21, mut x23, mut x26, mut x27, mut x29, mut x33, mut x35, mut x37, mut x39, mut x41, mut x43, mut x44, mut x45, mut x47, mut x51, mut x52, mut x54, mut x56, mut x59, mut x62, mut x64, mut x66, mut x68] = [Z2; 30];
	let [mut x11, mut x12, mut x16, mut x19, mut x20, mut x24, mut x28, mut x30, mut x31, mut x34, mut x42, mut x48, mut x50, mut x57, mut x60] = [Z4; 15];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	if ((a0) == (4294967295u32)) {
		res = Z2;
		return res;
	}
	let t0 = splat(32u32);
	let t1 = cgt_r(x3, t0);
	let t2 = live & t1;
	{
		let t3 = splat(1u32);
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4 = Z2;
		x6 = t4;
		x7 = t4;
		let t5 = ic2501c0538e846b5(l, lid0, live, x0, x4, x5);
		let t6 = words2(live);
		for j in 0..8 { if t6[j] != 0 { core::ptr::copy(((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
		x9 = i57f635dfcafdb72d(l, lid0, live, x8.as_mut_ptr() as *const u8, 0u32);
		let mut t7 = live;
		loop {
			let t8 = splat(4294967295u32);
			let t9 = cne_r(x9, t8);
			t7 = t7 & t9;
			if !any(&t7) { break; }
			let t10 = x7;
			x7 = x7 - t7;
			let t11 = t7 & live;
			x9 = i57f635dfcafdb72d(l, lid0, t11, x8.as_mut_ptr() as *const u8, 0u32);
		}
		let t12 = splat(64u32);
		let t13 = cgt_r(x7, t12);
		let t14 = live & t13;
		{
			let t15 = splat(1u32);
			res = bsl_r(t14, t15, res);
			live = live & !t14;
		}
		if any(&live) {
			let t16 = splat64(0i64 as u64);
			x10 = i7dbdae0436ccd8e1(l, lid0, live, x0, x4, x5, 1i32 != 0, t16, t16);
			let mut t17 = live;
			loop {
				let t18 = splat(4294967295u32);
				let t19 = cne_r(x10, t18);
				t17 = t17 & t19;
				if !any(&t17) { break; }
				let mut t20 = Z2;
				x11 = i13051206617fb895(l, lid0, t17, x0, x10);
				x12 = i01879d3765351561(l, lid0, t17, x0, x10);
				let t21 = lt64s(x11, splat64(0i64 as u64));
				let t22 = ge64s(x11, splat64(64i64 as u64));
				let t23 = t21 | t22;
				let t24 = ge64s(x12, splat64(64i64 as u64));
				let t25 = t23 | t24;
				let t26 = t17 & t25;
				{
					let t27 = splat(1u32);
					res = bsl_r(t26, t27, res);
					live = live & !t26;
				}
				let t28: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t17[r], live[r]), t20[r])));
				if any(&t28) {
					let t29 = splat64(x1 as usize as u64);
					let t30 = i0384e824da11eec9(l, lid0, t28, x0, t29, x10);
					let t31 = !t30;
					let t32 = t28 & t31;
					if any(&t32) {
						t20 = t20 | t32;
					}
					let t33: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t28[r], live[r]), t20[r])));
					if any(&t33) {
						x13 = t18;
						x14 = 0u32;
						let mut t34 = t33;
						loop {
							let t35 = ceq_r(x13, t18);
							let t36: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x14 < 4u32 { u32::MAX } else { 0 }), t35[r])));
							t34 = t34 & t36;
							if !any(&t34) { break; }
							let t37: R<4>;
							let t38 = bits(&t34);
							if t38.count_ones() <= 2 {
								let mut t39 = [0u32; 16];
								let mut t40 = t38;
								while t40 != 0 {
									let j = t40.trailing_zeros() as usize;
									t40 &= t40 - 1;
									let t41 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 29u32.wrapping_add(x14));
									let t42: u64 = t41 as u64;
									t39[j] = t42 as u32;
									t39[8 + j] = (t42 >> 32) as u32;
								}
								t37 = regs4(t39);
							} else {
								let t43 = i2d811dd0d40d6ed8(l, lid0, t34, x1, 29u32.wrapping_add(x14));
								t37 = splat64(t43 as u64);
							}
							let t44 = ne64(t37, splat64(0i64 as u64));
							let t45 = t34 & t44;
							let mut t46: R<2> = t44;
							if any(&t45) {
								let t47: R<4>;
								let t48 = bits(&t45);
								if t48.count_ones() <= 2 {
									let mut t49 = [0u32; 16];
									let mut t50 = t48;
									while t50 != 0 {
										let j = t50.trailing_zeros() as usize;
										t50 &= t50 - 1;
										let t51 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 29u32.wrapping_add(x14));
										let t52: u64 = t51 as u64;
										t49[j] = t52 as u32;
										t49[8 + j] = (t52 >> 32) as u32;
									}
									t47 = regs4(t49);
								} else {
									let t53 = i2d811dd0d40d6ed8(l, lid0, t45, x1, 29u32.wrapping_add(x14));
									t47 = splat64(t53 as u64);
								}
								let t54 = splat64(a1 as usize as u64);
								let t55 = splat(a0);
								let t56 = splat(5u32);
								let t57 = ib22974c45b223b2c(l, lid0, t45, t54, t55, x10, t56);
								let t58 = eq64(t47, t57);
								t46 = bsl_r(t45, t58, t46);
							}
							let t59 = t34 & t46;
							{
								let t60 = splat(x14);
								x13 = bsl_r(t59, t60, x13);
							}
							let t61 = t34 & live;
							let t62 = x14;
							x14 = x14.wrapping_add(1u32);
						}
						let t63 = ceq_r(x13, t18);
						let t64 = t33 & t63;
						{
							let t65 = splat(14u32);
							res = bsl_r(t64, t65, res);
							live = live & !t64;
						}
						let t66: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t33[r], live[r]), t20[r])));
						if any(&t66) {
							let t67 = splat(168u32);
							let t68 = t67 * x6;
							x15 = x2 + t68;
							let t69: R<2> = lo(x11);
							let t70 = x15 + t4;
							let t71 = words2(t70);
							stj_u32(t66, t69, |j| (x1 as *mut u8).add(t71[j] as usize * 1));
							let t72 = splat(1u32);
							let t73 = x13 + t72;
							let t74 = splat(4u32);
							let t75 = x15 + t74;
							let t76 = words2(t75);
							stj_u32(t66, t73, |j| (x1 as *mut u8).add(t76[j] as usize * 1));
							let t77 = splat(8u32);
							let t78 = x15 + t77;
							let t79 = words2(t78);
							stj_u32(t66, x6, |j| (x1 as *mut u8).add(t79[j] as usize * 1));
							let t80 = splat(12u32);
							let t81 = x15 + t80;
							let t82 = words2(t81);
							stj_u32(t66, t4, |j| (x1 as *mut u8).add(t82[j] as usize * 1));
							let t83 = splat(16u32);
							let t84 = x15 + t83;
							let t85 = words2(t84);
							stj_u32(t66, t4, |j| (x1 as *mut u8).add(t85[j] as usize * 1));
							let t86 = splat(20u32);
							let t87 = x15 + t86;
							let t88 = words2(t87);
							stj_u32(t66, t4, |j| (x1 as *mut u8).add(t88[j] as usize * 1));
							let t89 = x15 + t0;
							let t90 = words2(t89);
							stj_u32(t66, t4, |j| (x1 as *mut u8).add(t90[j] as usize * 1));
							let t91 = splat(36u32);
							let t92 = x15 + t91;
							let t93 = words2(t92);
							stj_u32(t66, t4, |j| (x1 as *mut u8).add(t93[j] as usize * 1));
							let t94 = splat(24u32);
							let t95 = x15 + t94;
							let t96 = splat64(0u64);
							let t97 = words2(t95);
							stj_u64(t66, t96, |j| (x1 as *mut u8).add(t97[j] as usize * 1));
							let t98 = x6;
							x6 = x6 - t66;
						}
					}
				}
				let t99 = t17 & live;
				let t100 = i13051206617fb895(l, lid0, t99, x0, x10);
				let t101 = i01879d3765351561(l, lid0, t99, x0, x10);
				let t102 = i7dbdae0436ccd8e1(l, lid0, t99, x0, x4, x5, 0i32 != 0, t100, t101);
				x10 = bsl_r(t99, t102, x10);
				t17 = t17 & live;
			}
			if any(&live) {
				let t103 = splat64(0u64);
				x16 = bsl_w(live, t103, x16);
				let t104 = ic2501c0538e846b5(l, lid0, live, x0, x4, x5);
				let t105 = words2(live);
				for j in 0..8 { if t105[j] != 0 { core::ptr::copy(((t104.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x17.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
				let t106 = i57f635dfcafdb72d(l, lid0, live, x17.as_mut_ptr() as *const u8, 0u32);
				x18 = bsl_r(live, t106, x18);
				let mut t107 = live;
				loop {
					let t108 = splat(4294967295u32);
					let t109 = cne_r(x18, t108);
					t107 = t107 & t109;
					if !any(&t107) { break; }
					let mut t110 = Z2;
					x19 = i13051206617fb895(l, lid0, t107, x0, x18);
					x20 = i01879d3765351561(l, lid0, t107, x0, x18);
					let t111 = ge64s(x20, splat64(0i64 as u64));
					let t112 = t107 & !t111;
					let mut t113: R<2> = t111;
					if any(&t112) {
						let t114 = splat64(x1 as usize as u64);
						let t115 = i0384e824da11eec9(l, lid0, t112, x0, t114, x18);
						t113 = bsl_r(t112, t115, t113);
					}
					let t116 = t107 & t113;
					if any(&t116) {
						t110 = t110 | t116;
					}
					let t117: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t107[r], live[r]), t110[r])));
					if any(&t117) {
						x21 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						x22 = 0u32;
						x23 = icfb3d2082cf714c9(l, lid0, t117, x0, x4, x5, x19, x20);
						let mut t118 = t117;
						loop {
							let t119 = splat(x22);
							let t120 = clt_r(t119, x23);
							let t121 = t120 & x21;
							t118 = t118 & t121;
							if !any(&t118) { break; }
							let t122 = splat64(x1 as usize as u64);
							let t123 = splat(x22);
							let t124 = ic98e7ffd3d19992c(l, lid0, t118, x0, t122, x4, x5, x18, t123, &mut x24);
							let t125 = splat(1u32);
							let t126 = ceq_r(t124, t125);
							let t127 = t118 & t126;
							let mut t128: R<2> = t126;
							if any(&t127) {
								let t129 = i07d4fc492c7088af(l, lid0, t127, x0, x1, x4, x5, x24);
								t128 = bsl_r(t127, t129, t128);
							}
							let t130 = t118 & t128;
							{
								let t131 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								x21 = bsl_r(t130, t131, x21);
							}
							let t132 = t118 & live;
							let t133 = x22;
							x22 = x22.wrapping_add(1u32);
						}
						let t134 = t117 & x21;
						{
							let t135: R<2> = lo(x19);
							let t136 = shlv64(splat64(1u64), t135);
							let t137 = x16 | t136;
							x16 = bsl_w(t134, t137, x16);
						}
					}
					let t138 = t107 & live;
					let t139 = i57f635dfcafdb72d(l, lid0, t138, x17.as_mut_ptr() as *const u8, 0u32);
					x18 = bsl_r(t138, t139, x18);
				}
				x25 = 0u32;
				let mut t140 = live;
				loop {
					let t141 = splat(x25);
					let t142 = clt_r(t141, x3);
					t140 = t140 & t142;
					if !any(&t140) { break; }
					let mut t143 = Z2;
					let t144 = splat(168u32.wrapping_mul(x25));
					x26 = x2 + t144;
					x27 = t4;
					let t145: R<4>;
					let t146 = bits(&t140);
					if t146.count_ones() <= 2 {
						let t147 = words2(x26);
						let mut t148 = [0u32; 16];
						let mut t149 = t146;
						while t149 != 0 {
							let j = t149.trailing_zeros() as usize;
							t149 &= t149 - 1;
							let t150 = if359ff6b56e8e44a(l, lid0, splat(u32::MAX), x1, t147[j]);
							let t151: u64 = t150 as u64;
							t148[j] = t151 as u32;
							t148[8 + j] = (t151 >> 32) as u32;
						}
						t145 = regs4(t148);
					} else {
						let t152 = splat64(x1 as usize as u64);
						t145 = i1e933406717761bf(l, lid0, t140, t152, x26);
					}
					x28 = t145;
					x29 = i7dbdae0436ccd8e1(l, lid0, t140, x0, x4, x5, 1i32 != 0, t16, t16);
					let mut t153 = t140;
					loop {
						let t154 = splat(4294967295u32);
						let t155 = cne_r(x29, t154);
						t153 = t153 & t155;
						if !any(&t153) { break; }
						let mut t156 = Z2;
						x30 = i13051206617fb895(l, lid0, t153, x0, x29);
						x31 = i01879d3765351561(l, lid0, t153, x0, x29);
						let t157 = ne64(x30, x28);
						let t158 = lt64s(x31, splat64(0i64 as u64));
						let t159 = t157 | t158;
						let t160 = t153 & t159;
						if any(&t160) {
							t156 = t156 | t160;
						}
						let t161: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t153[r], live[r]), t156[r])));
						if any(&t161) {
							x32 = 0u32;
							x33 = icfb3d2082cf714c9(l, lid0, t161, x0, x4, x5, x30, x31);
							let mut t162 = t161;
							loop {
								let t163 = splat(x32);
								let t164 = clt_r(t163, x33);
								t162 = t162 & t164;
								if !any(&t162) { break; }
								let mut t165 = Z2;
								let t166 = splat64(x1 as usize as u64);
								let t167 = splat(x32);
								let t168 = ic98e7ffd3d19992c(l, lid0, t162, x0, t166, x4, x5, x29, t167, &mut x34);
								let t169 = splat(1u32);
								let t170 = cne_r(t168, t169);
								let t171 = t162 & t170;
								if any(&t171) {
									t165 = t165 | t171;
								}
								let t172: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t162[r], live[r]), t165[r])));
								if any(&t172) {
									x35 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
									x36 = 0u32;
									let mut t173 = t172;
									loop {
										let t174 = splat(x36);
										let t175 = clt_r(t174, x27);
										t173 = t173 & t175;
										if !any(&t173) { break; }
										let t176 = t173 & !x35;
										let mut t177: R<2> = x35;
										if any(&t176) {
											let t178: R<4>;
											let t179 = bits(&t176);
											if t179.count_ones() <= 2 {
												let t180 = words2(x26);
												let mut t181 = [0u32; 16];
												let mut t182 = t179;
												while t182 != 0 {
													let j = t182.trailing_zeros() as usize;
													t182 &= t182 - 1;
													let t183 = ibea4d9f4ddb81805(l, lid0, splat(u32::MAX), x1, t180[j], x36);
													let t184: u64 = t183 as u64;
													t181[j] = t184 as u32;
													t181[8 + j] = (t184 >> 32) as u32;
												}
												t178 = regs4(t181);
											} else {
												let t185 = splat64(x1 as usize as u64);
												let t186 = splat(x36);
												t178 = i500d08dd0fe91648(l, lid0, t176, t185, x26, t186);
											}
											let t187 = eq64(t178, x34);
											t177 = bsl_r(t176, t187, t177);
										}
										x35 = bsl_r(t173, t177, x35);
										let t188 = t173 & live;
										let t189 = x36;
										x36 = x36.wrapping_add(1u32);
									}
									let t190 = t172 & !x35;
									let mut t191: R<2> = x35;
									if any(&t190) {
										let t192 = i91666255e24c37ca(l, lid0, t190, x0, x4, x5, x28, x34);
										let t193 = !t192;
										t191 = bsl_r(t190, t193, t191);
									}
									let t194 = t172 & t191;
									if any(&t194) {
										t165 = t165 | t194;
									}
									let t195: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t172[r], live[r]), t165[r])));
									if any(&t195) {
										let t196 = x27 + t169;
										let t197 = splat(16u32);
										let t198 = cge_r(t196, t197);
										let t199 = t195 & t198;
										{
											let t200 = splat(2u32);
											res = bsl_r(t199, t200, res);
											live = live & !t199;
										}
										let t201: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t195[r], live[r]), t165[r])));
										if any(&t201) {
											let t202 = splat(40u32);
											let t203 = x26 + t202;
											let t204 = splat(8u32);
											let t205 = t204 * x27;
											let t206 = t203 + t205;
											let t207 = words2(t206);
											stj_u64(t201, x34, |j| (x1 as *mut u8).add(t207[j] as usize * 1));
											let t208 = x27;
											x27 = x27 - t201;
										}
									}
								}
								let t209 = t162 & live;
								let t210 = x32;
								x32 = x32.wrapping_add(1u32);
								t162 = t162 & live;
							}
						}
						let t211 = t153 & live;
						let t212 = i13051206617fb895(l, lid0, t211, x0, x29);
						let t213 = i01879d3765351561(l, lid0, t211, x0, x29);
						let t214 = i7dbdae0436ccd8e1(l, lid0, t211, x0, x4, x5, 0i32 != 0, t212, t213);
						x29 = bsl_r(t211, t214, x29);
						t153 = t153 & live;
					}
					let t215: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t140[r], live[r]), t143[r])));
					if any(&t215) {
						x37 = t4;
						x38 = 0u32;
						let mut t216 = t215;
						loop {
							let t217 = splat(x38);
							let t218 = clt_r(t217, x27);
							t216 = t216 & t218;
							if !any(&t216) { break; }
							x39 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							let t219 = ic2501c0538e846b5(l, lid0, t216, x0, x4, x5);
							let t220 = words2(t216);
							for j in 0..8 { if t220[j] != 0 { core::ptr::copy(((t219.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x40.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
							x41 = i57f635dfcafdb72d(l, lid0, t216, x40.as_mut_ptr() as *const u8, 0u32);
							let mut t221 = t216;
							loop {
								let t222 = splat(4294967295u32);
								let t223 = cne_r(x41, t222);
								let t224 = !x39;
								let t225 = t223 & t224;
								t221 = t221 & t225;
								if !any(&t221) { break; }
								let t226 = i13051206617fb895(l, lid0, t221, x0, x41);
								let t227 = eq64(t226, x28);
								let t228 = t221 & t227;
								let mut t229: R<2> = t227;
								if any(&t228) {
									let t230 = i01879d3765351561(l, lid0, t228, x0, x41);
									let t231 = ge64s(t230, splat64(0i64 as u64));
									t229 = bsl_r(t228, t231, t229);
								}
								let t232 = t221 & t229;
								let mut t233: R<2> = t229;
								if any(&t232) {
									let t234: R<4>;
									let t235 = bits(&t232);
									if t235.count_ones() <= 2 {
										let t236 = words2(x26);
										let mut t237 = [0u32; 16];
										let mut t238 = t235;
										while t238 != 0 {
											let j = t238.trailing_zeros() as usize;
											t238 &= t238 - 1;
											let t239 = ibea4d9f4ddb81805(l, lid0, splat(u32::MAX), x1, t236[j], x38);
											let t240: u64 = t239 as u64;
											t237[j] = t240 as u32;
											t237[8 + j] = (t240 >> 32) as u32;
										}
										t234 = regs4(t237);
									} else {
										let t241 = splat64(x1 as usize as u64);
										let t242 = splat(x38);
										t234 = i500d08dd0fe91648(l, lid0, t232, t241, x26, t242);
									}
									let t243 = splat64(x1 as usize as u64);
									let t244 = i6f846ffac2ebf84d(l, lid0, t232, x0, t243, x4, x5, x41, t234);
									t233 = bsl_r(t232, t244, t233);
								}
								x39 = bsl_r(t221, t233, x39);
								let t245 = t221 & live;
								let t246 = i57f635dfcafdb72d(l, lid0, t245, x40.as_mut_ptr() as *const u8, 0u32);
								x41 = bsl_r(t245, t246, x41);
							}
							let t247 = !x39;
							let t248 = t216 & t247;
							{
								let t249 = splat(1u32.wrapping_shl(x38 as u32));
								let t250 = x37 | t249;
								x37 = bsl_r(t248, t250, x37);
							}
							let t251 = t216 & live;
							let t252 = x38;
							x38 = x38.wrapping_add(1u32);
						}
						x42 = t103;
						x43 = t4;
						x44 = t4;
						let t253 = cne_r(x37, t4);
						let mut t254 = Z2;
						let t255 = t215 & t253;
						let t256 = t215 & !t253;
						{
							let t257 = splat(1u32);
							t254 = bsl_r(t255, t257, t254);
						}
						{
							t254 = bsl_r(t256, t4, t254);
						}
						let t258 = splat(1u32);
						x45 = t258 + t254;
						let t259 = cne_r(x37, t4);
						let t260 = t215 & t259;
						if any(&t260) {
							let t261 = ic2501c0538e846b5(l, lid0, t260, x0, x4, x5);
							let t262 = words2(t260);
							for j in 0..8 { if t262[j] != 0 { core::ptr::copy(((t261.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x46.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
							x47 = i57f635dfcafdb72d(l, lid0, t260, x46.as_mut_ptr() as *const u8, 0u32);
							let mut t263 = t260;
							loop {
								let t264 = splat(4294967295u32);
								let t265 = cne_r(x47, t264);
								t263 = t263 & t265;
								if !any(&t263) { break; }
								let mut t266 = Z2;
								x48 = i13051206617fb895(l, lid0, t263, x0, x47);
								let t267: R<2> = lo(x48);
								let t268 = shrv64(x16, t267);
								let t269 = lo(t268) & t258;
								let t270 = eq64(cat_w(t269, Z2), splat64(0u64));
								let t271 = t263 & t270;
								if any(&t271) {
									t266 = t266 | t271;
								}
								let t272: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t263[r], live[r]), t266[r])));
								if any(&t272) {
									x49 = 0u32;
									let mut t273 = t272;
									loop {
										let t274 = splat(x49);
										let t275 = clt_r(t274, x27);
										t273 = t273 & t275;
										if !any(&t273) { break; }
										let t276: R<2> = R(core::array::from_fn(|r| vshlq_u32(x37[r], vnegq_s32(vdupq_n_s32((x49 & 31) as i32)))));
										let t277 = t276 & t258;
										let t278 = cne_r(t277, t4);
										let t279 = t273 & t278;
										let mut t280: R<2> = t278;
										if any(&t279) {
											let t281: R<4>;
											let t282 = bits(&t279);
											if t282.count_ones() <= 2 {
												let t283 = words2(x26);
												let mut t284 = [0u32; 16];
												let mut t285 = t282;
												while t285 != 0 {
													let j = t285.trailing_zeros() as usize;
													t285 &= t285 - 1;
													let t286 = ibea4d9f4ddb81805(l, lid0, splat(u32::MAX), x1, t283[j], x49);
													let t287: u64 = t286 as u64;
													t284[j] = t287 as u32;
													t284[8 + j] = (t287 >> 32) as u32;
												}
												t281 = regs4(t284);
											} else {
												let t288 = splat64(x1 as usize as u64);
												let t289 = splat(x49);
												t281 = i500d08dd0fe91648(l, lid0, t279, t288, x26, t289);
											}
											let t290 = splat64(x1 as usize as u64);
											let t291 = i2e9e1a21b568a077(l, lid0, t279, x0, t290, x4, x5, x47, t281);
											t280 = bsl_r(t279, t291, t280);
										}
										let t292 = t273 & t280;
										{
											let t293: R<2> = lo(x48);
											let t294 = shlv64(splat64(1u64), t293);
											let t295 = x42 | t294;
											x42 = bsl_w(t292, t295, x42);
										}
										let t296 = t273 & live;
										let t297 = x49;
										x49 = x49.wrapping_add(1u32);
									}
								}
								let t298 = t263 & live;
								let t299 = i57f635dfcafdb72d(l, lid0, t298, x46.as_mut_ptr() as *const u8, 0u32);
								x47 = bsl_r(t298, t299, x47);
							}
							x50 = t103;
							let mut t300 = t260;
							loop {
								let t301 = !x50;
								let t302 = x42 & t301;
								let t303 = ne64(t302, splat64(0u64));
								t300 = t300 & t303;
								if !any(&t300) { break; }
								let mut t304 = Z2;
								let t305 = !x50;
								let t306 = x42 & t305;
								let t307: R<2>;
								let t308 = bits(&t300);
								if t308.count_ones() <= 2 {
									let t309 = words4(t306);
									let mut t310 = [0u32; 8];
									let mut t311 = t308;
									while t311 != 0 {
										let j = t311.trailing_zeros() as usize;
										t311 &= t311 - 1;
										let t312 = i45d40a537f1db57c(l, lid0, splat(u32::MAX), (t309[8 + j] as u64) << 32 | t309[j] as u64);
										t310[j] = t312;
									}
									t307 = regs2(t310);
								} else {
									t307 = i652df109aec80a27(l, lid0, t300, t306);
								}
								x51 = t307;
								let t313: R<2> = lo(x51);
								let t314 = shlv64(splat64(1u64), t313);
								let t315 = x50 | t314;
								x50 = bsl_w(t300, t315, x50);
								let t316 = splat(4294967295u32);
								x52 = t316;
								let t317 = ic2501c0538e846b5(l, lid0, t300, x0, x4, x5);
								let t318 = words2(t300);
								for j in 0..8 { if t318[j] != 0 { core::ptr::copy(((t317.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x53.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
								x54 = i57f635dfcafdb72d(l, lid0, t300, x53.as_mut_ptr() as *const u8, 0u32);
								let mut t319 = t300;
								loop {
									let t320 = cne_r(x54, t316);
									let t321 = ceq_r(x52, t316);
									let t322 = t320 & t321;
									t319 = t319 & t322;
									if !any(&t319) { break; }
									let t323 = i13051206617fb895(l, lid0, t319, x0, x54);
									let t324: R<2> = lo(x51);
									let t325 = eq64(t323, cat_w(t324, Z2));
									let t326 = t319 & t325;
									let mut t327: R<2> = t325;
									if any(&t326) {
										let t328 = i01879d3765351561(l, lid0, t326, x0, x54);
										let t329 = eq64(t328, splat64(((-1i32) as i64) as u64));
										t327 = bsl_r(t326, t329, t327);
									}
									let t330 = t319 & t327;
									{
										x52 = bsl_r(t330, x54, x52);
									}
									let t331 = t319 & live;
									let t332 = i57f635dfcafdb72d(l, lid0, t331, x53.as_mut_ptr() as *const u8, 0u32);
									x54 = bsl_r(t331, t332, x54);
								}
								let t333 = ceq_r(x52, t316);
								let t334 = t300 & t333;
								if any(&t334) {
									t304 = t304 | t334;
								}
								let t335: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t300[r], live[r]), t304[r])));
								if any(&t335) {
									x55 = 0u32;
									let t336 = cat_w(lo(x51), Z2);
									let t337 = splat64(((-1i32) as i64) as u64);
									x56 = icfb3d2082cf714c9(l, lid0, t335, x0, x4, x5, t336, t337);
									let mut t338 = t335;
									loop {
										let t339 = splat(x55);
										let t340 = clt_r(t339, x56);
										t338 = t338 & t340;
										if !any(&t338) { break; }
										let mut t341 = Z2;
										let t342 = splat64(x1 as usize as u64);
										let t343 = splat(x55);
										let t344 = ic98e7ffd3d19992c(l, lid0, t338, x0, t342, x4, x5, x52, t343, &mut x57);
										let t345 = cne_r(t344, t258);
										let t346 = t338 & t345;
										if any(&t346) {
											t341 = t341 | t346;
										}
										let t347: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t338[r], live[r]), t341[r])));
										if any(&t347) {
											let t348 = ic2501c0538e846b5(l, lid0, t347, x0, x4, x5);
											let t349 = words2(t347);
											for j in 0..8 { if t349[j] != 0 { core::ptr::copy(((t348.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x58.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
											x59 = i57f635dfcafdb72d(l, lid0, t347, x58.as_mut_ptr() as *const u8, 0u32);
											let mut t350 = t347;
											loop {
												let t351 = cne_r(x59, t316);
												t350 = t350 & t351;
												if !any(&t350) { break; }
												x60 = i13051206617fb895(l, lid0, t350, x0, x59);
												let t352: R<2> = lo(x60);
												let t353 = shrv64(x16, t352);
												let t354 = lo(t353) & t258;
												let t355 = ne64(cat_w(t354, Z2), splat64(0u64));
												let t356: R<2> = lo(x60);
												let t357 = shrv64(x42, t356);
												let t358 = lo(t357) & t258;
												let t359 = eq64(cat_w(t358, Z2), splat64(0u64));
												let t360 = t355 & t359;
												let t361 = t350 & t360;
												let mut t362: R<2> = t360;
												if any(&t361) {
													let t363 = splat64(x1 as usize as u64);
													let t364 = i2e9e1a21b568a077(l, lid0, t361, x0, t363, x4, x5, x59, x57);
													t362 = bsl_r(t361, t364, t362);
												}
												let t365 = t350 & t362;
												{
													let t366: R<2> = lo(x60);
													let t367 = shlv64(splat64(1u64), t366);
													let t368 = x42 | t367;
													x42 = bsl_w(t365, t368, x42);
												}
												let t369 = t350 & live;
												let t370 = i57f635dfcafdb72d(l, lid0, t369, x58.as_mut_ptr() as *const u8, 0u32);
												x59 = bsl_r(t369, t370, x59);
											}
										}
										let t371 = t338 & live;
										let t372 = x55;
										x55 = x55.wrapping_add(1u32);
									}
								}
							}
							x61 = 0u32;
							let mut t373 = t260;
							loop {
								let t374 = splat(x61);
								let t375 = clt_r(t374, x27);
								t373 = t373 & t375;
								if !any(&t373) { break; }
								x62 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								let t376 = ic2501c0538e846b5(l, lid0, t373, x0, x4, x5);
								let t377 = words2(t373);
								for j in 0..8 { if t377[j] != 0 { core::ptr::copy(((t376.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x63.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
								x64 = i57f635dfcafdb72d(l, lid0, t373, x63.as_mut_ptr() as *const u8, 0u32);
								let mut t378 = t373;
								loop {
									let t379 = splat(4294967295u32);
									let t380 = cne_r(x64, t379);
									let t381 = !x62;
									let t382 = t380 & t381;
									t378 = t378 & t382;
									if !any(&t378) { break; }
									let t383 = i01879d3765351561(l, lid0, t378, x0, x64);
									let t384 = lt64s(t383, splat64(0i64 as u64));
									let t385 = t378 & t384;
									let mut t386: R<2> = t384;
									if any(&t385) {
										let t387 = i13051206617fb895(l, lid0, t385, x0, x64);
										let t388: R<2> = lo(t387);
										let t389 = shrv64(x42, t388);
										let t390 = lo(t389) & t258;
										let t391 = ne64(cat_w(t390, Z2), splat64(0u64));
										t386 = bsl_r(t385, t391, t386);
									}
									let t392 = t378 & t386;
									let mut t393: R<2> = t386;
									if any(&t392) {
										let t394: R<4>;
										let t395 = bits(&t392);
										if t395.count_ones() <= 2 {
											let t396 = words2(x26);
											let mut t397 = [0u32; 16];
											let mut t398 = t395;
											while t398 != 0 {
												let j = t398.trailing_zeros() as usize;
												t398 &= t398 - 1;
												let t399 = ibea4d9f4ddb81805(l, lid0, splat(u32::MAX), x1, t396[j], x61);
												let t400: u64 = t399 as u64;
												t397[j] = t400 as u32;
												t397[8 + j] = (t400 >> 32) as u32;
											}
											t394 = regs4(t397);
										} else {
											let t401 = splat64(x1 as usize as u64);
											let t402 = splat(x61);
											t394 = i500d08dd0fe91648(l, lid0, t392, t401, x26, t402);
										}
										let t403 = splat64(x1 as usize as u64);
										let t404 = i6f846ffac2ebf84d(l, lid0, t392, x0, t403, x4, x5, x64, t394);
										t393 = bsl_r(t392, t404, t393);
									}
									x62 = bsl_r(t378, t393, x62);
									let t405 = t378 & live;
									let t406 = i57f635dfcafdb72d(l, lid0, t405, x63.as_mut_ptr() as *const u8, 0u32);
									x64 = bsl_r(t405, t406, x64);
								}
								let t407 = t373 & x62;
								{
									let t408 = splat(1u32.wrapping_shl(x61 as u32));
									let t409 = x43 | t408;
									x43 = bsl_r(t407, t409, x43);
								}
								let t410 = t373 & live;
								let t411 = x61;
								x61 = x61.wrapping_add(1u32);
							}
							let t412 = !x43;
							let t413 = x37 & t412;
							let t414 = cne_r(t413, t4);
							let t415 = t260 & t414;
							{
								let t416 = splat(15u32);
								res = bsl_r(t415, t416, res);
								live = live & !t415;
							}
							let t417: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t260[r], live[r]), t143[r])));
							if any(&t417) {
								x44 = bsl_r(t417, t258, x44);
								let t418 = ic2501c0538e846b5(l, lid0, t417, x0, x4, x5);
								let t419 = words2(t417);
								for j in 0..8 { if t419[j] != 0 { core::ptr::copy(((t418.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x65.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
								x66 = i57f635dfcafdb72d(l, lid0, t417, x65.as_mut_ptr() as *const u8, 0u32);
								let mut t420 = t417;
								loop {
									let t421 = splat(4294967295u32);
									let t422 = cne_r(x66, t421);
									t420 = t420 & t422;
									if !any(&t420) { break; }
									let t423 = i01879d3765351561(l, lid0, t420, x0, x66);
									let t424 = lt64s(t423, splat64(0i64 as u64));
									let t425 = t420 & t424;
									let mut t426: R<2> = t424;
									if any(&t425) {
										let t427 = i13051206617fb895(l, lid0, t425, x0, x66);
										let t428: R<2> = lo(t427);
										let t429 = shrv64(x42, t428);
										let t430 = lo(t429) & t258;
										let t431 = ne64(cat_w(t430, Z2), splat64(0u64));
										t426 = bsl_r(t425, t431, t426);
									}
									let t432 = t420 & t426;
									let mut t433: R<2> = t426;
									if any(&t432) {
										let t434 = splat64(a1 as usize as u64);
										let t435 = splat(a0);
										let t436 = splat(4u32);
										let t437 = ib22974c45b223b2c(l, lid0, t432, t434, t435, x66, t436);
										let t438: R<2>;
										let t439 = bits(&t432);
										if t439.count_ones() <= 2 {
											let t440 = words4(t437);
											let mut t441 = [0u32; 8];
											let mut t442 = t439;
											while t442 != 0 {
												let j = t442.trailing_zeros() as usize;
												t442 &= t442 - 1;
												let t443 = icbed154f2bface7a(l, lid0, splat(u32::MAX), x1, ((t440[8 + j] as u64) << 32 | t440[j] as u64) as i64);
												t441[j] = if t443 { u32::MAX } else { 0 };
											}
											t438 = regs2(t441);
										} else {
											let t444 = splat64(x1 as usize as u64);
											t438 = i8b09ae887d7f6382(l, lid0, t432, t444, t437);
										}
										let t445 = !t438;
										t433 = bsl_r(t432, t445, t433);
									}
									let t446 = t420 & t433;
									{
										let t447 = x44;
										x44 = x44 - t446;
									}
									let t448 = t420 & live;
									let t449 = i57f635dfcafdb72d(l, lid0, t448, x65.as_mut_ptr() as *const u8, 0u32);
									x66 = bsl_r(t448, t449, x66);
								}
							}
						}
						let t450: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t215[r], live[r]), t143[r])));
						if any(&t450) {
							let t451 = ic2501c0538e846b5(l, lid0, t450, x0, x4, x5);
							let t452 = words2(t450);
							for j in 0..8 { if t452[j] != 0 { core::ptr::copy(((t451.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x67.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
							x68 = i57f635dfcafdb72d(l, lid0, t450, x67.as_mut_ptr() as *const u8, 0u32);
							let mut t453 = t450;
							loop {
								let t454 = splat(4294967295u32);
								let t455 = cne_r(x68, t454);
								t453 = t453 & t455;
								if !any(&t453) { break; }
								let t456 = i13051206617fb895(l, lid0, t453, x0, x68);
								let t457 = eq64(t456, x28);
								let t458 = t453 & t457;
								let mut t459: R<2> = t457;
								if any(&t458) {
									let t460 = i01879d3765351561(l, lid0, t458, x0, x68);
									let t461 = ge64s(t460, splat64(0i64 as u64));
									t459 = bsl_r(t458, t461, t459);
								}
								let t462 = t453 & t459;
								let mut t463: R<2> = t459;
								if any(&t462) {
									let t464 = splat64(a1 as usize as u64);
									let t465 = splat(a0);
									let t466 = splat(4u32);
									let t467 = ib22974c45b223b2c(l, lid0, t462, t464, t465, x68, t466);
									let t468: R<2>;
									let t469 = bits(&t462);
									if t469.count_ones() <= 2 {
										let t470 = words4(t467);
										let mut t471 = [0u32; 8];
										let mut t472 = t469;
										while t472 != 0 {
											let j = t472.trailing_zeros() as usize;
											t472 &= t472 - 1;
											let t473 = icbed154f2bface7a(l, lid0, splat(u32::MAX), x1, ((t470[8 + j] as u64) << 32 | t470[j] as u64) as i64);
											t471[j] = if t473 { u32::MAX } else { 0 };
										}
										t468 = regs2(t471);
									} else {
										let t474 = splat64(x1 as usize as u64);
										t468 = i8b09ae887d7f6382(l, lid0, t462, t474, t467);
									}
									let t475 = !t468;
									t463 = bsl_r(t462, t475, t463);
								}
								let t476 = t453 & t463;
								{
									let t477 = x45;
									x45 = x45 - t476;
								}
								let t478 = t453 & live;
								let t479 = i57f635dfcafdb72d(l, lid0, t478, x67.as_mut_ptr() as *const u8, 0u32);
								x68 = bsl_r(t478, t479, x68);
							}
							let t480 = splat(12u32);
							let t481 = x26 + t480;
							let t482 = words2(t481);
							stj_u32(t450, x27, |j| (x1 as *mut u8).add(t482[j] as usize * 1));
							let t483 = splat(16u32);
							let t484 = x26 + t483;
							let t485 = words2(t484);
							stj_u32(t450, x43, |j| (x1 as *mut u8).add(t485[j] as usize * 1));
							let t486 = splat(20u32);
							let t487 = x26 + t486;
							let t488 = words2(t487);
							stj_u32(t450, x37, |j| (x1 as *mut u8).add(t488[j] as usize * 1));
							let t489 = x26 + t0;
							let t490 = words2(t489);
							stj_u32(t450, x44, |j| (x1 as *mut u8).add(t490[j] as usize * 1));
							let t491 = splat(36u32);
							let t492 = x26 + t491;
							let t493 = words2(t492);
							stj_u32(t450, x45, |j| (x1 as *mut u8).add(t493[j] as usize * 1));
							let t494 = splat(24u32);
							let t495 = x26 + t494;
							let t496 = words2(t495);
							stj_u64(t450, x42, |j| (x1 as *mut u8).add(t496[j] as usize * 1));
						}
					}
					let t497 = t140 & live;
					let t498 = x25;
					x25 = x25.wrapping_add(1u32);
					t140 = t140 & live;
				}
				if any(&live) {
					res = bsl_r(live, t4, res);
					live = live & !live;
				}
			}
		}
	}
	res
}

/// `clif_f16_end_of`.
#[inline]
pub(super) unsafe fn ic5b92ed2aaba1128(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 31], x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = ibf112e3fa33cf74c(l, lid0, live, x0, &mut (*x1), x2);
	res = ide7e1b53531ad047(l, lid0, live, x0, &mut (*x1), x2, t0);
	return res;
}

/// `merge_ranges_items_inner`.
pub(super) unsafe fn ic5c50c6256c1a1d4(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ib7ec651c79f235e7(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ib7ec651c79f235e7(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `i128_of`.
pub(super) unsafe fn ic5cb638050d1e405(l: &Launch, lid0: u32, k: R<2>, x0: i64) -> [u8; 16] {
	let mut x1_0: u64 = 0;
	let mut x1_8: i64 = 0;
	let mut live = k;
	let mut res: [u8; 16] = [0u8; 16];
	if !any(&live) { return res; }
	x1_0 = x0 as u64;
	x1_8 = x0.wrapping_shr(63i64 as u32);
	let mut t0 = [0u8; 16];
	(t0.as_mut_ptr().add(0) as *mut u64).write_unaligned(x1_0);
	(t0.as_mut_ptr().add(8) as *mut i64).write_unaligned(x1_8);
	res = (t0.as_ptr() as *const [u8; 16]).read_unaligned();
	return res;
}

/// `cache_index_one`.
pub(super) unsafe fn ic5d8ae5b97cc6aea(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) {
	let mut x5: [R<2>; 4] = [Z2; 4];
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	x2 = if6cfa2182ee8fe25(l, lid0, live, x0);
	x3 = ia472937c579aa773(l, lid0, live, x0);
	x4 = (x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
	x6 = 0u32;
	loop {
		if !(x6 < 4u32) { break; }
		let t0 = i94d9672ba2518313(l, lid0, live, x0, x1, x6);
		let t1 = (x6 as u64).wrapping_mul(4u64) as usize / 4;
		let t2 = splat(t0);
		x5[t1] = bsl_r(live, t2, x5[t1]);
		let t3 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t4 = splat((x0.wrapping_add((x1 as u64) as usize) as *const u32).read_unaligned());
	let t5 = i7c18cd262a36a9ac(l, lid0, live, t4, x4, &mut x5);
	let t6 = splat(x2.wrapping_sub(1u32));
	x7 = t5 & t6;
	let mut t7 = live;
	loop {
		let t8 = bits(&t7);
		if t8.count_ones() <= 2 {
			let mut t9 = t8;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = words2(x7);
				let mut x7_j: u32 = t10[j];
				loop {
					if !((x0.wrapping_add((x3.wrapping_add(4u32.wrapping_mul(x7_j)) as u64) as usize) as *const u32).read_unaligned() != 0u32) { break; }
					x7_j = x7_j.wrapping_add(1u32) & x2.wrapping_sub(1u32);
				}
				let mut t11 = words2(x7);
				t11[j] = x7_j as u32;
				x7 = regs2(t11);
			}
			break;
		}
		let t12 = splat(4u32);
		let t13 = t12 * x7;
		let t14 = splat(x3);
		let t15 = t14 + t13;
		let t16 = ix_on(t7, t15);
		let t17 = ld_u32(x0 as *const u8, t16, 1);
		let t18 = Z2;
		let t19 = cne_r(t17, t18);
		t7 = t7 & t19;
		if !any(&t7) { break; }
		let t20 = splat(1u32);
		let t21 = x7 + t20;
		let t22 = splat(x2.wrapping_sub(1u32));
		let t23 = t21 & t22;
		x7 = bsl_r(t7, t23, x7);
	}
	let t24 = splat(4u32);
	let t25 = t24 * x7;
	let t26 = splat(x3);
	let t27 = t26 + t25;
	let t28 = splat(x1);
	let t29 = words2(t27);
	stj_u32(live, t28, |j| (x0 as *mut u8).add(t29[j] as usize * 1));
	(x0.wrapping_add(368usize) as *mut u64).write_unaligned((x0.wrapping_add(368usize) as *const u64).read_unaligned().wrapping_add(1u64));
}

/// `sk_vput`.
pub(super) unsafe fn ic5de1b2bef998174(l: &Launch, lid0: u32, x0: *const u8, mut x1: u32, mut x2: u64) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	loop {
		if !(x2 >= 128u64) { break; }
		let t0 = x1;
		x1 = x1.wrapping_add(1u32);
		(x0.wrapping_add((t0 as u64) as usize) as *mut u8).write_unaligned((x2 | 128u64) as u8);
		x2 = x2.wrapping_shr(7u64 as u32);
	}
	let t1 = x1;
	x1 = x1.wrapping_add(1u32);
	(x0.wrapping_add((t1 as u64) as usize) as *mut u8).write_unaligned(x2 as u8);
	res = x1;
	return res;
}

/// `wv_held_in`.
pub(super) unsafe fn ic5fdeef9682d8e22(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: R<2>, x3: R<2>, x4: R<2>) -> R<2> {
	let mut x5 = [[0u8; 208]; 8];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x4, t0);
	let t2 = live & t1;
	{
		res = bsl_r(t2, t0, res);
		live = live & !t2;
	}
	if any(&live) {
		let t3: R<2>;
		let t4 = bits(&live);
		if t4.count_ones() <= 2 {
			let t5 = words2(x2);
			let mut t6 = [0u32; 8];
			let mut t7 = t4;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = i13babbf6d7dbc257(l, lid0, splat(u32::MAX), x1, t5[j]);
				t6[j] = t8;
			}
			t3 = regs2(t6);
		} else {
			t3 = i398b978bd722342d(l, lid0, live, x1, x2);
		}
		let t9 = i4f7da1564dd5b663(l, lid0, live, arg0, x4, x1, t3, x3);
		let t10 = words2(live);
		for j in 0..8 { if t10[j] != 0 { core::ptr::copy(((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
		let t11 = i4e5e18e2fe9aab18(l, lid0, live, x5.as_mut_ptr() as *const u8, 0u32);
		res = bsl_r(live, t11, res);
		live = live & !live;
	}
	res
}

