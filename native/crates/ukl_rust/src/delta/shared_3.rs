//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `src_place`.
pub(super) unsafe fn i101f0c51728f6b7a(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2: R<2>, x3: R<2>, x4: R<2>, x5: u32) -> R<2> {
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
				let t38 = i09ffbc1ed4fc91da(l, lid0, t29, x0b, x0i, t37, x9);
				let t39 = t29 & t38;
				{
					let t40 = splat(1u32);
					let t41 = x15 + t40;
					x13 = bsl_r(t39, t41, x13);
				}
				let t42 = t29 & !t38;
				{
					x14 = bsl_r(t42, x15, x14);
				}
			}
			let t43 = x13 - x12;
			let t44 = x10 + t43;
			x10 = bsl_r(t22, t44, x10);
		}
		let t45 = t17 & live;
		let t46 = x12 + x4;
		x12 = bsl_r(t45, t46, x12);
	}
	res = x10;
	return res;
}

/// `consolidate_stats_inner`.
pub(super) unsafe fn i102c640f0fad58be(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let t15 = i2d77f76d95ae4c9c(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 1i32 != 0);
	let t16 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = iota(0u32);
	let t18 = ld_u32((t15.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t17, 40);
	let t19 = ia57580007c500a69(l, lid0, splat(u32::MAX), t16, t18);
	x17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t20 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t21 = i85c279888c4e1613(l, lid0, splat(u32::MAX), t19.as_ptr() as *const u8, 0u32);
	let t22 = i7ecc7e43b0d5e686(l, lid0, splat(u32::MAX), t20, t15.as_ptr() as *const u8, 0u32, t21);
	let t23 = id9f62f4ea96f5e40(l, lid0, splat(u32::MAX), t15.as_ptr() as *const u8, 0u32, x17);
	ic5ce95876e6a5b0b(l, lid0, x17, t22.as_ptr() as *const u8, 0u32, t23.as_ptr() as *const u8, 0u32, x13, x9, x10, arg8_x7);
}

/// `ch_lower`.
pub(super) unsafe fn i107d2871635398c8(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: R<2>) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x15: bool = false;
	let mut x26: u32 = 0;
	let mut x33: u32 = 0;
	let mut x36: u32 = 0;
	let mut x37: u32 = 0;
	let mut x48: u32 = 0;
	let mut x57: u32 = 0;
	let mut x68: u32 = 0;
	let mut x76: u32 = 0;
	let [mut x8, mut x11, mut x12, mut x13, mut x14, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x25, mut x27, mut x29, mut x30, mut x31, mut x32, mut x34, mut x35, mut x38, mut x43, mut x44, mut x45, mut x46, mut x47, mut x49, mut x51, mut x52, mut x53, mut x54, mut x55, mut x56, mut x58, mut x59, mut x60, mut x61, mut x62, mut x63, mut x65, mut x66, mut x67, mut x69, mut x71, mut x72, mut x73, mut x74, mut x75, mut x77, mut x79, mut x80, mut x81, mut x82] = [Z2; 52];
	let [mut x5, mut x6, mut x7, mut x9, mut x10, mut x16, mut x17, mut x24, mut x28, mut x39, mut x40, mut x41, mut x42, mut x50, mut x64, mut x70, mut x78] = [Z4; 17];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i387df36babf3e81f(l, lid0, live, x0, x2);
	let t1 = splat(4294967295u32);
	let t2 = ceq_r(t0, t1);
	let t3 = live & t2;
	{
		let t4 = Z2;
		res = bsl_r(t3, t4, res);
		live = live & !t3;
	}
	if any(&live) {
		let t5 = splat64(a0 as usize as u64);
		let t6 = splat(a1);
		let t7 = iota(x2);
		let t8 = Z2;
		x5 = ib22974c45b223b2c(l, lid0, live, t5, t6, t7, t8);
		let t9 = splat(1u32);
		x6 = ib22974c45b223b2c(l, lid0, live, t5, t6, t7, t9);
		let t10 = splat(2u32);
		x7 = ib22974c45b223b2c(l, lid0, live, t5, t6, t7, t10);
		x8 = i38f6d898777e6b62(l, lid0, live, x0, x1, x5, x6);
		let t11: R<4>;
		let t12 = bits(&live);
		if t12.count_ones() <= 2 {
			let mut t13 = [0u32; 16];
			let mut t14 = t12;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 23u32);
				let t16: u64 = t15 as u64;
				t13[j] = t16 as u32;
				t13[8 + j] = (t16 >> 32) as u32;
			}
			t11 = regs4(t13);
		} else {
			let t17 = i2d811dd0d40d6ed8(l, lid0, live, x1, 23u32);
			t11 = splat64(t17 as u64);
		}
		x9 = t11;
		let t18: R<4>;
		let t19 = bits(&live);
		if t19.count_ones() <= 2 {
			let mut t20 = [0u32; 16];
			let mut t21 = t19;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 22u32);
				let t23: u64 = t22 as u64;
				t20[j] = t23 as u32;
				t20[8 + j] = (t23 >> 32) as u32;
			}
			t18 = regs4(t20);
		} else {
			let t24 = i2d811dd0d40d6ed8(l, lid0, live, x1, 22u32);
			t18 = splat64(t24 as u64);
		}
		x10 = t18;
		x11 = t1;
		x12 = t1;
		x13 = t8;
		x14 = t8;
		x15 = 1i32 != 0;
		let t25 = splat64(0i64 as u64);
		x16 = t25;
		x17 = t25;
		x18 = i9a1c6842e8ed2944(l, lid0, live, x0, x5, x6, 1i32 != 0, t25, t25);
		let mut t26 = live;
		loop {
			let t27 = cne_r(x18, t1);
			t26 = t26 & t27;
			if !any(&t26) { break; }
			x16 = i13051206617fb895(l, lid0, t26, x0, x18);
			x17 = i01879d3765351561(l, lid0, t26, x0, x18);
			x15 = 0i32 != 0;
			let t28 = splat(a2);
			let t29 = splat(4u32);
			let t30 = ib22974c45b223b2c(l, lid0, t26, t5, t28, x18, t29);
			let t31 = ne64(t30, x9);
			let t32 = t26 & t31;
			{
				let t33 = x14;
				x14 = x14 - t32;
				let t34 = splat(x3);
				let t35 = ceq_r(x14, t34);
				let t36: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x3 > 0u32 { u32::MAX } else { 0 }), t35[r])));
				let t37 = t32 & t36;
				{
					x11 = bsl_r(t37, x18, x11);
					x12 = bsl_r(t37, x13, x12);
				}
			}
			let t38 = x13;
			x13 = x13 - t26;
			let t39 = t26 & live;
			x18 = i9a1c6842e8ed2944(l, lid0, t39, x0, x5, x6, x15, x16, x17);
		}
		let t40 = !x8;
		let t41 = x14 + t9;
		let t42 = splat(x3);
		let t43 = ceq_r(t42, t41);
		x19 = t40 & t43;
		let t44 = splat64(((-1i32) as i64) as u64);
		let t45 = splat64(((-1i32) as i64) as u64);
		x20 = ib3c07048ba9bbcec(l, lid0, live, x0, x5, x6, t44, t45);
		let t46: R<2> = lo(x5);
		let t47 = x4 + t8;
		let t48 = words2(t47);
		stj_u32(live, t46, |j| (x1 as *mut u8).add(t48[j] as usize * 1));
		let t49: R<2> = lo(x6);
		let t50 = splat(4u32);
		let t51 = x4 + t50;
		let t52 = words2(t51);
		stj_u32(live, t49, |j| (x1 as *mut u8).add(t52[j] as usize * 1));
		let t53: R<2> = lo(x7);
		let t54 = splat(8u32);
		let t55 = x4 + t54;
		let t56 = words2(t55);
		stj_u32(live, t53, |j| (x1 as *mut u8).add(t56[j] as usize * 1));
		let t57 = i99ddd22952378858(l, lid0, live, x0, x5);
		let t58 = splat(12u32);
		let t59 = x4 + t58;
		let t60 = words2(t59);
		stj_u32(live, t57, |j| (x1 as *mut u8).add(t60[j] as usize * 1));
		let t61 = splat(16u32);
		let t62 = x4 + t61;
		let t63 = words2(t62);
		stj_u32(live, x12, |j| (x1 as *mut u8).add(t63[j] as usize * 1));
		let mut t64 = Z2;
		let t65 = live & x8;
		let t66 = live & !x8;
		{
			t64 = bsl_r(t65, t8, t64);
		}
		{
			let mut t67 = Z2;
			let t68 = t66 & x19;
			let t69 = t66 & !x19;
			{
				t67 = bsl_r(t68, t10, t67);
			}
			{
				t67 = bsl_r(t69, t9, t67);
			}
			t64 = bsl_r(t66, t67, t64);
		}
		let t70 = splat(20u32);
		let t71 = x4 + t70;
		let t72 = words2(t71);
		stj_u32(live, t64, |j| (x1 as *mut u8).add(t72[j] as usize * 1));
		let mut t73 = Z2;
		let t74 = live & x19;
		let t75 = live & !x19;
		{
			t73 = bsl_r(t74, t9, t73);
		}
		{
			t73 = bsl_r(t75, t8, t73);
		}
		let t76 = x13 + t73;
		let t77 = splat(24u32);
		let t78 = x4 + t77;
		let t79 = words2(t78);
		stj_u32(live, t76, |j| (x1 as *mut u8).add(t79[j] as usize * 1));
		let t80 = splat(28u32);
		let t81 = x4 + t80;
		let t82 = words2(t81);
		stj_u32(live, t8, |j| (x1 as *mut u8).add(t82[j] as usize * 1));
		let t83 = splat(32u32);
		let t84 = x4 + t83;
		let t85 = words2(t84);
		stj_u32(live, x20, |j| (x1 as *mut u8).add(t85[j] as usize * 1));
		let t86 = splat(36u32);
		let t87 = x4 + t86;
		let t88 = words2(t87);
		stj_u32(live, t7, |j| (x1 as *mut u8).add(t88[j] as usize * 1));
		let t89 = splat(40u32);
		let t90 = x4 + t89;
		let t91 = splat(x3);
		let t92 = words2(t90);
		stj_u32(live, t91, |j| (x1 as *mut u8).add(t92[j] as usize * 1));
		let t93 = splat(44u32);
		let t94 = x4 + t93;
		let t95 = words2(t94);
		stj_u32(live, t8, |j| (x1 as *mut u8).add(t95[j] as usize * 1));
		x21 = t58;
		x22 = t8;
		x23 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x24 = splat64(0u64);
		let t96 = live & x19;
		if any(&t96) {
			let t97 = t50 * x21;
			let t98 = x4 + t97;
			let t99 = splat(7u32);
			let t100 = words2(t98);
			stj_u32(t96, t99, |j| (x1 as *mut u8).add(t100[j] as usize * 1));
			let t101: R<2> = lo(x7);
			let t102 = x21 + t9;
			let t103 = t50 * t102;
			let t104 = x4 + t103;
			let t105 = words2(t104);
			stj_u32(t96, t101, |j| (x1 as *mut u8).add(t105[j] as usize * 1));
			let t106 = x21 + t10;
			let t107 = t50 * t106;
			let t108 = x4 + t107;
			let t109 = words2(t108);
			stj_u32(t96, x20, |j| (x1 as *mut u8).add(t109[j] as usize * 1));
			let t110 = splat(3u32);
			let t111 = x21 + t110;
			let t112 = t50 * t111;
			let t113 = x4 + t112;
			let t114 = splat(511u32);
			let t115 = words2(t113);
			stj_u32(t96, t114, |j| (x1 as *mut u8).add(t115[j] as usize * 1));
			let t116 = x21 + t50;
			let t117 = t50 * t116;
			let t118 = x4 + t117;
			let t119 = words2(t118);
			stj_u32(t96, t1, |j| (x1 as *mut u8).add(t119[j] as usize * 1));
			let t120 = splat(5u32);
			let t121 = x21 + t120;
			let t122 = t50 * t121;
			let t123 = x4 + t122;
			let t124 = words2(t123);
			stj_u32(t96, t1, |j| (x1 as *mut u8).add(t124[j] as usize * 1));
			let t125 = splat(6u32);
			let t126 = x21 + t125;
			let t127 = t50 * t126;
			let t128 = x4 + t127;
			let t129 = words2(t128);
			stj_u32(t96, t8, |j| (x1 as *mut u8).add(t129[j] as usize * 1));
			x25 = t8;
			x26 = 0u32;
			let mut t130 = t96;
			loop {
				let t131 = splat(x26);
				let t132 = clt_r(t131, x20);
				t130 = t130 & t132;
				if !any(&t130) { break; }
				let t133 = splat64(((-1i32) as i64) as u64);
				let t134 = splat64(((-1i32) as i64) as u64);
				let t135 = splat(x26);
				x27 = iddea39a3432d0a27(l, lid0, t130, x0, x5, x6, t133, t134, t135);
				let t136 = ceq_r(x27, t1);
				let t137 = t130 & t136;
				{
					res = bsl_r(t137, t54, res);
					live = live & !t137;
				}
				let t138 = t130 & live;
				if any(&t138) {
					let t139 = cat_w(lo(x27), Z2);
					x29 = ice247759345a403d(l, lid0, t138, x0, x5, t139, &mut x28);
					x30 = t8;
					let t140 = x21 + t54;
					let t141 = splat(4u32.wrapping_mul(x26));
					x31 = t140 + t141;
					let t142 = t50 * x31;
					let t143 = x4 + t142;
					let t144 = words2(t143);
					stj_u32(t138, t8, |j| (x1 as *mut u8).add(t144[j] as usize * 1));
					let t145 = ceq_r(x29, t9);
					let t146 = t138 & t145;
					if any(&t146) {
						let t147: R<2>;
						let t148 = bits(&t146);
						if t148.count_ones() <= 2 {
							let t149 = words2(x4);
							let t150 = words2(x31);
							let t151 = words4(x28);
							let mut t152 = [0u32; 8];
							let mut t153 = t148;
							while t153 != 0 {
								let j = t153.trailing_zeros() as usize;
								t153 &= t153 - 1;
								let t154 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t149[j], t150[j], ((t151[8 + j] as u64) << 32 | t151[j] as u64) as i64);
								t152[j] = t154;
							}
							t147 = regs2(t152);
						} else {
							t147 = i54bcb1da4862f156(l, lid0, t146, x1, x4, x31, x28);
						}
						x32 = t147;
						let t155 = cne_r(x32, t1);
						let t156 = t146 & t155;
						if any(&t156) {
							x29 = bsl_r(t156, t110, x29);
							let t157 = x32 + t9;
							let t158 = t50 * t157;
							let t159 = x4 + t158;
							let t160 = ix_on(t156, t159);
							let t161 = ld_u32(x1 as *const u8, t160, 1);
							x30 = bsl_r(t156, t161, x30);
						}
						let t162 = t146 & !t155;
						{
							let t163: R<2>;
							let t164 = bits(&t162);
							if t164.count_ones() <= 2 {
								let mut t165 = [0u32; 8];
								let mut t166 = t164;
								while t166 != 0 {
									let j = t166.trailing_zeros() as usize;
									t166 &= t166 - 1;
									let t167 = i1810c14a5cd977f1(l, lid0, splat(u32::MAX), 0u32, 254u32, x26);
									t165[j] = t167;
								}
								t163 = regs2(t165);
							} else {
								let t168 = i1810c14a5cd977f1(l, lid0, t162, 0u32, 254u32, x26);
								t163 = splat(t168);
							}
							x30 = bsl_r(t162, t163, x30);
						}
					}
					let t169 = t138 & !t145;
					if any(&t169) {
						let t170 = ceq_r(x29, t125);
						let t171 = t169 & t170;
						{
							res = bsl_r(t171, t125, res);
							live = live & !t171;
						}
						let t172 = t169 & !t170;
						if any(&t172) {
							let t173 = ceq_r(x29, t8);
							let t174 = t172 & t173;
							{
								res = bsl_r(t174, t54, res);
								live = live & !t174;
							}
						}
					}
					let t175 = t138 & live;
					if any(&t175) {
						let t176 = ceq_r(x29, t50);
						let t177 = ceq_r(x29, t120);
						let t178 = t176 | t177;
						let t179 = t175 & t178;
						{
							let t180 = splat(1u32.wrapping_shl(x26 as u32));
							let t181 = x25 | t180;
							x25 = bsl_r(t179, t181, x25);
						}
						let t182 = t50 * x31;
						let t183 = x4 + t182;
						let t184 = words2(t183);
						stj_u32(t175, x29, |j| (x1 as *mut u8).add(t184[j] as usize * 1));
						let t185 = x31 + t9;
						let t186 = t50 * t185;
						let t187 = x4 + t186;
						let t188 = words2(t187);
						stj_u32(t175, x30, |j| (x1 as *mut u8).add(t188[j] as usize * 1));
						let t189: R<2> = lo(x28);
						let t190 = x31 + t10;
						let t191 = t50 * t190;
						let t192 = x4 + t191;
						let t193 = words2(t192);
						stj_u32(t175, t189, |j| (x1 as *mut u8).add(t193[j] as usize * 1));
						let t194 = shr64(x28, 32u64 as u32);
						let t195: R<2> = lo(t194);
						let t196 = x31 + t110;
						let t197 = t50 * t196;
						let t198 = x4 + t197;
						let t199 = words2(t198);
						stj_u32(t175, t195, |j| (x1 as *mut u8).add(t199[j] as usize * 1));
					}
				}
				let t200 = t130 & live;
				let t201 = x26;
				x26 = x26.wrapping_add(1u32);
				t130 = t130 & live;
			}
			let t202 = t96 & live;
			if any(&t202) {
				let t203 = x21 + t99;
				let t204 = t50 * t203;
				let t205 = x4 + t204;
				let t206 = words2(t205);
				stj_u32(t202, x25, |j| (x1 as *mut u8).add(t206[j] as usize * 1));
				let t207 = t50 * x20;
				let t208 = t54 + t207;
				let t209 = x21 + t208;
				x21 = bsl_r(t202, t209, x21);
				x22 = bsl_r(t202, t9, x22);
				let t210 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x23 = bsl_r(t202, t210, x23);
			}
		}
		if any(&live) {
			x33 = 0u32;
			let mut t211 = live;
			loop {
				let t212 = splat(x33);
				let t213 = clt_r(t212, x13);
				t211 = t211 & t213;
				if !any(&t211) { break; }
				x34 = t1;
				let t214 = cne_r(x11, t1);
				let t215: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x33 == 0u32 { u32::MAX } else { 0 }), t214[r])));
				let t216 = t211 & t215;
				{
					x34 = bsl_r(t216, x12, x34);
				}
				let t217 = t211 & !t215;
				if any(&t217) {
					let t218 = cne_r(x11, t1);
					let t219: R<2> = R(core::array::from_fn(|r| vorrq_u32(vdupq_n_u32(if x33 > 0u32 { u32::MAX } else { 0 }), t218[r])));
					x35 = t219 | x19;
					x36 = 0u32;
					let mut t220 = t217;
					loop {
						let t221 = splat(x36);
						let t222 = clt_r(t221, x13);
						let t223 = ceq_r(x34, t1);
						let t224 = t222 & t223;
						let t225 = t224 & x35;
						t220 = t220 & t225;
						if !any(&t220) { break; }
						let t226 = shr64(x24, (x36 as u64) as u32);
						let t227 = lo(t226) & t9;
						let t228 = eq64(cat_w(t227, Z2), splat64(0u64));
						let t229 = t220 & t228;
						let mut t230: R<2> = t228;
						if any(&t229) {
							let t231 = splat(x36);
							let t232 = ie5aea0e470af2aeb(l, lid0, t229, x0, x5, x6, t231);
							let t233 = ie3b61b75a72a7fa8(l, lid0, t229, x0, x1, x4, x21, x5, x6, t232, x8, x19, x7);
							t230 = bsl_r(t229, t233, t230);
						}
						let t234 = t220 & t230;
						{
							let t235 = splat(x36);
							x34 = bsl_r(t234, t235, x34);
						}
						let t236 = t220 & live;
						let t237 = x36;
						x36 = x36.wrapping_add(1u32);
					}
					x37 = 0u32;
					let mut t238 = t217;
					loop {
						let t239 = bits(&t238);
						if t239.count_ones() <= 2 {
							let mut t240 = t239;
							while t240 != 0 {
								let j = t240.trailing_zeros() as usize;
								t240 &= t240 - 1;
								let t241 = words2(x13);
								let mut x13_j: u32 = t241[j];
								let t242 = words4(x24);
								let mut x24_j: u64 = (t242[8 + j] as u64) << 32 | t242[j] as u64;
								let t243 = words2(x34);
								let mut x34_j: u32 = t243[j];
								let mut x37_j: u32 = x37;
								loop {
									let mut t244: bool = x37_j < x13_j;
									if t244 {
										t244 = x34_j == 4294967295u32;
									}
									if !t244 { break; }
									if (((((x24_j).wrapping_shr((((x37_j) as u64)) as u32)) & (1u64))) == (0u64)) {
										x34_j = x37_j;
									}
									let t245 = x37_j;
									x37_j = x37_j.wrapping_add(1u32);
								}
								let mut t246 = words2(x34);
								t246[j] = x34_j as u32;
								x34 = regs2(t246);
							}
							break;
						}
						let t247 = splat(x37);
						let t248 = clt_r(t247, x13);
						let t249 = ceq_r(x34, t1);
						let t250 = t248 & t249;
						t238 = t238 & t250;
						if !any(&t238) { break; }
						let t251 = shr64(x24, (x37 as u64) as u32);
						let t252 = lo(t251) & t9;
						let t253 = eq64(cat_w(t252, Z2), splat64(0u64));
						let t254 = t238 & t253;
						{
							let t255 = splat(x37);
							x34 = bsl_r(t254, t255, x34);
						}
						let t256 = t238 & live;
						let t257 = x37;
						x37 = x37.wrapping_add(1u32);
					}
				}
				let t258: R<2> = lo(x34);
				let t259 = shlv64(splat64(1u64), t258);
				x24 = x24 | t259;
				x38 = ie5aea0e470af2aeb(l, lid0, t211, x0, x5, x6, x34);
				x39 = i13051206617fb895(l, lid0, t211, x0, x38);
				x40 = i01879d3765351561(l, lid0, t211, x0, x38);
				let t260 = splat(a2);
				x41 = ib22974c45b223b2c(l, lid0, t211, t5, t260, x38, t50);
				let t261 = splat(5u32);
				x42 = ib22974c45b223b2c(l, lid0, t211, t5, t260, x38, t261);
				x43 = ib3c07048ba9bbcec(l, lid0, t211, x0, x5, x6, x39, x40);
				let t262 = cne_r(x11, t1);
				x44 = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x33 == 0u32 { u32::MAX } else { 0 }), t262[r])));
				let t263 = ceq_r(x11, t1);
				let t264 = eq64(x41, x9);
				let t265 = t263 | t264;
				let mut t266 = Z2;
				let t267 = t211 & t265;
				let t268 = t211 & !t265;
				{
					t266 = bsl_r(t267, t8, t266);
				}
				{
					let mut t269 = Z2;
					let t270 = t268 & x44;
					let t271 = t268 & !x44;
					{
						t269 = bsl_r(t270, t10, t269);
					}
					{
						let t272 = clt_r(x34, x12);
						let mut t273 = Z2;
						let t274 = t271 & t272;
						let t275 = t271 & !t272;
						{
							t273 = bsl_r(t274, t50, t273);
						}
						{
							let t276 = splat(3u32);
							t273 = bsl_r(t275, t276, t273);
						}
						t269 = bsl_r(t271, t273, t269);
					}
					t266 = bsl_r(t268, t269, t266);
				}
				x45 = t266;
				x46 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x47 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x48 = 0u32;
				let mut t277 = t211;
				loop {
					let t278 = splat(x48);
					let t279 = clt_r(t278, x43);
					t277 = t277 & t279;
					if !any(&t277) { break; }
					let t280 = splat(x48);
					x49 = iddea39a3432d0a27(l, lid0, t277, x0, x5, x6, x39, x40, t280);
					let t281 = ceq_r(x49, t1);
					let t282 = t277 & t281;
					{
						res = bsl_r(t282, t54, res);
						live = live & !t282;
					}
					let t283 = t277 & live;
					if any(&t283) {
						let t284 = cat_w(lo(x49), Z2);
						x51 = ice247759345a403d(l, lid0, t283, x0, x5, t284, &mut x50);
						let t285 = ceq_r(x51, t8);
						let t286 = t283 & t285;
						{
							res = bsl_r(t286, t54, res);
							live = live & !t286;
						}
						let t287 = t283 & live;
						if any(&t287) {
							let t288 = ceq_r(x51, t9);
							let t289 = t287 & t288;
							let mut t290: R<2> = t288;
							if any(&t289) {
								let t291: R<2>;
								let t292 = bits(&t289);
								if t292.count_ones() <= 2 {
									let t293 = words2(x4);
									let t294 = words2(x21);
									let t295 = words4(x50);
									let mut t296 = [0u32; 8];
									let mut t297 = t292;
									while t297 != 0 {
										let j = t297.trailing_zeros() as usize;
										t297 &= t297 - 1;
										let t298 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t293[j], t294[j], ((t295[8 + j] as u64) << 32 | t295[j] as u64) as i64);
										t296[j] = t298;
									}
									t291 = regs2(t296);
								} else {
									t291 = i54bcb1da4862f156(l, lid0, t289, x1, x4, x21, x50);
								}
								let t299 = ceq_r(t291, t1);
								t290 = bsl_r(t289, t299, t290);
							}
							let t300 = t287 & t290;
							{
								let t301 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
								x46 = bsl_r(t300, t301, x46);
							}
							let t302 = splat(6u32);
							let t303 = ceq_r(x51, t302);
							let t304 = t287 & t303;
							{
								let t305 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
								x47 = bsl_r(t304, t305, x47);
							}
						}
					}
					let t306 = t277 & live;
					let t307 = x48;
					x48 = x48.wrapping_add(1u32);
					t277 = t277 & live;
				}
				let t308 = t211 & live;
				if any(&t308) {
					let t309 = eq64(x41, x9);
					let mut t310 = Z2;
					let t311 = t308 & t309;
					let t312 = t308 & !t309;
					{
						t310 = bsl_r(t311, t1, t310);
					}
					if any(&t312) {
						let t313: R<2>;
						let t314 = bits(&t312);
						if t314.count_ones() <= 2 {
							let t315 = words4(x42);
							let t316 = words2(x43);
							let mut t317 = [0u32; 8];
							let mut t318 = t314;
							while t318 != 0 {
								let j = t318.trailing_zeros() as usize;
								t318 &= t318 - 1;
								let t319 = i0eb8d705886288cd(l, lid0, splat(u32::MAX), x1, ((t315[8 + j] as u64) << 32 | t315[j] as u64) as i64, t316[j]);
								t317[j] = t319;
							}
							t313 = regs2(t317);
						} else {
							t313 = ia7d0f0f6849ad5f8(l, lid0, t312, x1, x42, x43);
						}
						t310 = bsl_r(t312, t313, t310);
					}
					x52 = t310;
					x55 = t8;
					let t320 = eq64(x41, x9);
					let t321 = t308 & t320;
					if any(&t321) {
						x56 = t1;
						x57 = 0u32;
						let mut t322 = t321;
						loop {
							let t323 = ceq_r(x56, t1);
							let t324: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x57 < 6u32 { u32::MAX } else { 0 }), t323[r])));
							t322 = t322 & t324;
							if !any(&t322) { break; }
							let t325: R<4>;
							let t326 = bits(&t322);
							if t326.count_ones() <= 2 {
								let mut t327 = [0u32; 16];
								let mut t328 = t326;
								while t328 != 0 {
									let j = t328.trailing_zeros() as usize;
									t328 &= t328 - 1;
									let t329 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x57));
									let t330: u64 = t329 as u64;
									t327[j] = t330 as u32;
									t327[8 + j] = (t330 >> 32) as u32;
								}
								t325 = regs4(t327);
							} else {
								let t331 = i2d811dd0d40d6ed8(l, lid0, t322, x1, 7u32.wrapping_add(x57));
								t325 = splat64(t331 as u64);
							}
							let t332 = ne64(t325, splat64(0i64 as u64));
							let t333 = t322 & t332;
							let mut t334: R<2> = t332;
							if any(&t333) {
								let t335: R<4>;
								let t336 = bits(&t333);
								if t336.count_ones() <= 2 {
									let mut t337 = [0u32; 16];
									let mut t338 = t336;
									while t338 != 0 {
										let j = t338.trailing_zeros() as usize;
										t338 &= t338 - 1;
										let t339 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x57));
										let t340: u64 = t339 as u64;
										t337[j] = t340 as u32;
										t337[8 + j] = (t340 >> 32) as u32;
									}
									t335 = regs4(t337);
								} else {
									let t341 = i2d811dd0d40d6ed8(l, lid0, t333, x1, 7u32.wrapping_add(x57));
									t335 = splat64(t341 as u64);
								}
								let t342 = eq64(t335, x42);
								t334 = bsl_r(t333, t342, t334);
							}
							let t343 = t322 & t334;
							{
								let t344 = splat(x57);
								x56 = bsl_r(t343, t344, x56);
							}
							let t345 = t322 & live;
							let t346 = x57;
							x57 = x57.wrapping_add(1u32);
						}
						let t347 = ceq_r(x56, t1);
						let t348 = t321 & t347;
						{
							let t349 = splat(7u32);
							res = bsl_r(t348, t349, res);
							live = live & !t348;
						}
						let t350 = t321 & live;
						if any(&t350) {
							let t351 = x46 | x47;
							let t352 = t350 & t351;
							{
								res = bsl_r(t352, t261, res);
								live = live & !t352;
							}
							let t353 = t350 & live;
							if any(&t353) {
								x53 = bsl_r(t353, t261, x53);
								x54 = bsl_r(t353, x56, x54);
							}
						}
					}
					let t354 = t308 & !t320;
					if any(&t354) {
						let t355 = eq64(x41, x10);
						let t356 = t354 & t355;
						if any(&t356) {
							let t357 = !x44;
							let t358 = t357 & x46;
							let t359 = t356 & t358;
							{
								res = bsl_r(t359, t50, res);
								live = live & !t359;
							}
							let t360 = t356 & live;
							if any(&t360) {
								let mut t361 = Z2;
								let t362 = t360 & x44;
								let t363 = t360 & !x44;
								{
									t361 = bsl_r(t362, t9, t361);
								}
								{
									t361 = bsl_r(t363, t50, t361);
								}
								x53 = bsl_r(t360, t361, x53);
								let t364 = ceq_r(x52, t1);
								let mut t365 = Z2;
								let t366 = t360 & t364;
								let t367 = t360 & !t364;
								{
									let t368 = splat(255u32);
									t365 = bsl_r(t366, t368, t365);
								}
								{
									t365 = bsl_r(t367, x52, t365);
								}
								x54 = bsl_r(t360, t365, x54);
								x55 = bsl_r(t360, t9, x55);
							}
						}
						let t369 = t354 & !t355;
						if any(&t369) {
							let t370 = !x8;
							let t371 = x47 & t370;
							let t372 = !x19;
							let t373 = t371 & t372;
							let t374 = x46 | t373;
							let t375 = t369 & !t374;
							let mut t376: R<2> = t374;
							if any(&t375) {
								let t377 = !x8;
								let t378 = t375 & t377;
								let mut t379: R<2> = t377;
								if any(&t378) {
									let t380 = eq64(x42, x7);
									let t381 = t378 & !t380;
									let mut t382: R<2> = t380;
									if any(&t381) {
										let t383 = i716b424fdf467c2e(l, lid0, t381, x0, x42);
										t382 = bsl_r(t381, t383, t382);
									}
									t379 = bsl_r(t378, t382, t379);
								}
								t376 = bsl_r(t375, t379, t376);
							}
							x58 = t376;
							let t384 = x58 & x23;
							let t385 = x44 | t384;
							let mut t386 = Z2;
							let t387 = t369 & t385;
							let t388 = t369 & !t385;
							{
								t386 = bsl_r(t387, t9, t386);
							}
							{
								let mut t389 = Z2;
								let t390 = t388 & x58;
								let t391 = t388 & !x58;
								{
									t389 = bsl_r(t390, t10, t389);
								}
								{
									let t392 = splat(3u32);
									t389 = bsl_r(t391, t392, t389);
								}
								t386 = bsl_r(t388, t389, t386);
							}
							x53 = bsl_r(t369, t386, x53);
							let t393 = ceq_r(x52, t1);
							let mut t394 = Z2;
							let t395 = t369 & t393;
							let t396 = t369 & !t393;
							{
								let t397 = splat(255u32);
								t394 = bsl_r(t395, t397, t394);
							}
							{
								t394 = bsl_r(t396, x52, t394);
							}
							x54 = bsl_r(t369, t394, x54);
						}
					}
					let t398 = t308 & live;
					if any(&t398) {
						x59 = t1;
						x60 = splat(255u32);
						let t399 = ceq_r(x53, t9);
						let t400 = ceq_r(x53, t10);
						let t401 = t399 | t400;
						let t402 = t398 & t401;
						if any(&t402) {
							let t403 = ceq_r(x52, t1);
							let mut t404 = Z2;
							let t405 = t402 & t403;
							let t406 = t402 & !t403;
							{
								t404 = bsl_r(t405, t1, t404);
							}
							if any(&t406) {
								let t407: R<2>;
								let t408 = bits(&t406);
								if t408.count_ones() <= 2 {
									let t409 = words2(x52);
									let mut t410 = [0u32; 8];
									let mut t411 = t408;
									while t411 != 0 {
										let j = t411.trailing_zeros() as usize;
										t411 &= t411 - 1;
										let t412 = icf4397005e52595b(l, lid0, splat(u32::MAX), t409[j]);
										t410[j] = t412;
									}
									t407 = regs2(t410);
								} else {
									t407 = i85d1fdb37ae7eb81(l, lid0, t406, x52);
								}
								t404 = bsl_r(t406, t407, t404);
							}
							x61 = t404;
							x62 = t1;
							let t413 = cne_r(x61, t1);
							let t414 = t402 & t413;
							if any(&t414) {
								x63 = iddea39a3432d0a27(l, lid0, t414, x0, x5, x6, x39, x40, x61);
								let t415 = cne_r(x63, t1);
								let t416 = t414 & t415;
								let mut t417: R<2> = t415;
								if any(&t416) {
									let t418 = cat_w(lo(x63), Z2);
									let t419 = ice247759345a403d(l, lid0, t416, x0, x5, t418, &mut x64);
									let t420 = ceq_r(t419, t9);
									t417 = bsl_r(t416, t420, t417);
								}
								let t421 = t414 & t417;
								if any(&t421) {
									let t422: R<2>;
									let t423 = bits(&t421);
									if t423.count_ones() <= 2 {
										let t424 = words2(x4);
										let t425 = words2(x21);
										let t426 = words4(x64);
										let mut t427 = [0u32; 8];
										let mut t428 = t423;
										while t428 != 0 {
											let j = t428.trailing_zeros() as usize;
											t428 &= t428 - 1;
											let t429 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t424[j], t425[j], ((t426[8 + j] as u64) << 32 | t426[j] as u64) as i64);
											t427[j] = t429;
										}
										t422 = regs2(t427);
									} else {
										t422 = i54bcb1da4862f156(l, lid0, t421, x1, x4, x21, x64);
									}
									x65 = t422;
									let t430 = cne_r(x65, t1);
									let t431 = t421 & t430;
									if any(&t431) {
										let t432 = x65 + t9;
										let t433 = t50 * t432;
										let t434 = x4 + t433;
										let t435 = ix_on(t431, t434);
										x66 = ld_u32(x1 as *const u8, t435, 1);
										let t436: R<2>;
										let t437 = bits(&t431);
										if t437.count_ones() <= 2 {
											let t438 = words2(x66);
											let mut t439 = [0u32; 8];
											let mut t440 = t437;
											while t440 != 0 {
												let j = t440.trailing_zeros() as usize;
												t440 &= t440 - 1;
												let t441 = ia25fcd562dabfb73(l, lid0, splat(u32::MAX), t438[j]);
												t439[j] = t441;
											}
											t436 = regs2(t439);
										} else {
											t436 = i08a8dcbf66ebc119(l, lid0, t431, x66);
										}
										let t442 = splat(6u32);
										let t443 = clt_r(t436, t442);
										let t444 = t431 & t443;
										let mut t445: R<2> = t443;
										if any(&t444) {
											let t446: R<2>;
											let t447 = bits(&t444);
											if t447.count_ones() <= 2 {
												let t448 = words2(x66);
												let mut t449 = [0u32; 8];
												let mut t450 = t447;
												while t450 != 0 {
													let j = t450.trailing_zeros() as usize;
													t450 &= t450 - 1;
													let t451 = i0e1cf35503f2806a(l, lid0, splat(u32::MAX), t448[j]);
													t449[j] = t451;
												}
												t446 = regs2(t449);
											} else {
												t446 = i573ef13bf854d876(l, lid0, t444, x66);
											}
											let t452: R<2>;
											let t453 = bits(&t444);
											if t453.count_ones() <= 2 {
												let t454 = words2(x66);
												let mut t455 = [0u32; 8];
												let mut t456 = t453;
												while t456 != 0 {
													let j = t456.trailing_zeros() as usize;
													t456 &= t456 - 1;
													let t457 = ia25fcd562dabfb73(l, lid0, splat(u32::MAX), t454[j]);
													t455[j] = t457;
												}
												t452 = regs2(t455);
											} else {
												t452 = i08a8dcbf66ebc119(l, lid0, t444, x66);
											}
											let t458: R<2>;
											let t459 = bits(&t444);
											if t459.count_ones() <= 2 {
												let t460 = words2(t452);
												let mut t461 = [0u32; 8];
												let mut t462 = t459;
												while t462 != 0 {
													let j = t462.trailing_zeros() as usize;
													t462 &= t462 - 1;
													let t463 = icf4397005e52595b(l, lid0, splat(u32::MAX), t460[j]);
													t461[j] = t463;
												}
												t458 = regs2(t461);
											} else {
												t458 = i85d1fdb37ae7eb81(l, lid0, t444, t452);
											}
											let t464 = ceq_r(t446, t458);
											t445 = bsl_r(t444, t464, t445);
										}
										let t465 = t431 & t445;
										{
											x62 = bsl_r(t465, x66, x62);
										}
									}
								}
							}
							let t466 = cne_r(x62, t1);
							let t467 = t402 & t466;
							{
								let t468: R<2>;
								let t469 = bits(&t467);
								if t469.count_ones() <= 2 {
									let t470 = words2(x62);
									let mut t471 = [0u32; 8];
									let mut t472 = t469;
									while t472 != 0 {
										let j = t472.trailing_zeros() as usize;
										t472 &= t472 - 1;
										let t473 = ia7539ad540ac8326(l, lid0, splat(u32::MAX), t470[j]);
										t471[j] = t473;
									}
									t468 = regs2(t471);
								} else {
									t468 = ia483ae27748a776f(l, lid0, t467, x62);
								}
								x60 = bsl_r(t467, t468, x60);
							}
							let t474 = t402 & !t466;
							{
								let t475 = splat(6u32);
								let t476 = ceq_r(x52, t475);
								let t477 = x8 & t476;
								let t478 = !t477;
								let t479 = t478 | x44;
								let t480 = t474 & t479;
								{
									x59 = bsl_r(t480, x22, x59);
									x60 = bsl_r(t480, x22, x60);
									let t481 = x22;
									x22 = x22 - t480;
								}
							}
						}
						let t482 = t50 * x21;
						let t483 = x4 + t482;
						let t484 = words2(t483);
						stj_u32(t398, x53, |j| (x1 as *mut u8).add(t484[j] as usize * 1));
						let t485: R<2> = lo(x42);
						let t486 = x21 + t9;
						let t487 = t50 * t486;
						let t488 = x4 + t487;
						let t489 = words2(t488);
						stj_u32(t398, t485, |j| (x1 as *mut u8).add(t489[j] as usize * 1));
						let t490 = x21 + t10;
						let t491 = t50 * t490;
						let t492 = x4 + t491;
						let t493 = words2(t492);
						stj_u32(t398, x43, |j| (x1 as *mut u8).add(t493[j] as usize * 1));
						let t494: R<2> = R(core::array::from_fn(|r| vshlq_u32(x45[r], vdupq_n_s32((8u32 & 31) as i32))));
						let t495 = x54 | t494;
						let t496: R<2> = R(core::array::from_fn(|r| vshlq_u32(x55[r], vdupq_n_s32((16u32 & 31) as i32))));
						let t497 = t495 | t496;
						let t498 = splat(3u32);
						let t499 = x21 + t498;
						let t500 = t50 * t499;
						let t501 = x4 + t500;
						let t502 = words2(t501);
						stj_u32(t398, t497, |j| (x1 as *mut u8).add(t502[j] as usize * 1));
						let t503: R<2> = lo(x39);
						let t504 = x21 + t50;
						let t505 = t50 * t504;
						let t506 = x4 + t505;
						let t507 = words2(t506);
						stj_u32(t398, t503, |j| (x1 as *mut u8).add(t507[j] as usize * 1));
						let t508: R<2> = lo(x40);
						let t509 = x21 + t261;
						let t510 = t50 * t509;
						let t511 = x4 + t510;
						let t512 = words2(t511);
						stj_u32(t398, t508, |j| (x1 as *mut u8).add(t512[j] as usize * 1));
						let t513 = splat(6u32);
						let t514 = x21 + t513;
						let t515 = t50 * t514;
						let t516 = x4 + t515;
						let t517 = words2(t516);
						stj_u32(t398, x59, |j| (x1 as *mut u8).add(t517[j] as usize * 1));
						x67 = t8;
						x68 = 0u32;
						let mut t518 = t398;
						loop {
							let t519 = splat(x68);
							let t520 = clt_r(t519, x43);
							t518 = t518 & t520;
							if !any(&t518) { break; }
							let t521 = splat(x68);
							x69 = iddea39a3432d0a27(l, lid0, t518, x0, x5, x6, x39, x40, t521);
							let t522 = cat_w(lo(x69), Z2);
							x71 = ice247759345a403d(l, lid0, t518, x0, x5, t522, &mut x70);
							x72 = t8;
							let t523 = x21 + t54;
							let t524 = splat(4u32.wrapping_mul(x68));
							x73 = t523 + t524;
							let t525 = t50 * x73;
							let t526 = x4 + t525;
							let t527 = words2(t526);
							stj_u32(t518, t8, |j| (x1 as *mut u8).add(t527[j] as usize * 1));
							let t528 = ceq_r(x71, t9);
							let t529 = t518 & t528;
							if any(&t529) {
								let t530: R<2>;
								let t531 = bits(&t529);
								if t531.count_ones() <= 2 {
									let t532 = words2(x4);
									let t533 = words2(x73);
									let t534 = words4(x70);
									let mut t535 = [0u32; 8];
									let mut t536 = t531;
									while t536 != 0 {
										let j = t536.trailing_zeros() as usize;
										t536 &= t536 - 1;
										let t537 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t532[j], t533[j], ((t534[8 + j] as u64) << 32 | t534[j] as u64) as i64);
										t535[j] = t537;
									}
									t530 = regs2(t535);
								} else {
									t530 = i54bcb1da4862f156(l, lid0, t529, x1, x4, x73, x70);
								}
								x74 = t530;
								let t538 = cne_r(x74, t1);
								let t539 = cge_r(x74, x21);
								let t540 = t538 & t539;
								let t541 = t529 & t540;
								if any(&t541) {
									x71 = bsl_r(t541, t498, x71);
									let t542 = x74 + t9;
									let t543 = t50 * t542;
									let t544 = x4 + t543;
									let t545 = ix_on(t541, t544);
									let t546 = ld_u32(x1 as *const u8, t545, 1);
									x72 = bsl_r(t541, t546, x72);
								}
								let t547 = t529 & !t540;
								if any(&t547) {
									let t548 = cne_r(x74, t1);
									let t549 = t547 & t548;
									if any(&t549) {
										x71 = bsl_r(t549, t10, x71);
										let t550 = x74 + t9;
										let t551 = t50 * t550;
										let t552 = x4 + t551;
										let t553 = ix_on(t549, t552);
										let t554 = ld_u32(x1 as *const u8, t553, 1);
										x72 = bsl_r(t549, t554, x72);
									}
									let t555 = t547 & !t548;
									{
										let t556 = cne_r(x52, t1);
										let t557 = x8 & t556;
										let t558 = splat(if x68 == 0u32 { u32::MAX } else { 0 });
										let t559 = t557 & t558;
										let t560 = t555 & t559;
										{
											let t561: R<2>;
											let t562 = bits(&t560);
											if t562.count_ones() <= 2 {
												let mut t563 = [0u32; 8];
												let mut t564 = t562;
												while t564 != 0 {
													let j = t564.trailing_zeros() as usize;
													t564 &= t564 - 1;
													let t565 = i1810c14a5cd977f1(l, lid0, splat(u32::MAX), 255u32, 255u32, 0u32);
													t563[j] = t565;
												}
												t561 = regs2(t563);
											} else {
												let t566 = i1810c14a5cd977f1(l, lid0, t560, 255u32, 255u32, 0u32);
												t561 = splat(t566);
											}
											x72 = bsl_r(t560, t561, x72);
										}
										let t567 = t555 & !t559;
										{
											let t568 = ceq_r(x52, t1);
											let mut t569 = Z2;
											let t570 = t567 & t568;
											let t571 = t567 & !t568;
											{
												let t572 = splat(254u32);
												t569 = bsl_r(t570, t572, t569);
											}
											{
												t569 = bsl_r(t571, x52, t569);
											}
											let t573: R<2>;
											let t574 = bits(&t567);
											if t574.count_ones() <= 2 {
												let t575 = words2(x60);
												let t576 = words2(t569);
												let mut t577 = [0u32; 8];
												let mut t578 = t574;
												while t578 != 0 {
													let j = t578.trailing_zeros() as usize;
													t578 &= t578 - 1;
													let t579 = i1810c14a5cd977f1(l, lid0, splat(u32::MAX), t575[j], t576[j], x68);
													t577[j] = t579;
												}
												t573 = regs2(t577);
											} else {
												t573 = ice59b9c68fba87dd(l, lid0, t567, x60, t569, x68);
											}
											x72 = bsl_r(t567, t573, x72);
										}
									}
								}
							}
							let t580 = ceq_r(x71, t10);
							let t581 = ceq_r(x71, t50);
							let t582 = t580 | t581;
							let t583 = ceq_r(x71, t261);
							let t584 = t582 | t583;
							let t585 = t518 & t584;
							{
								let t586 = splat(1u32.wrapping_shl(x68 as u32));
								let t587 = x67 | t586;
								x67 = bsl_r(t585, t587, x67);
							}
							let t588 = t50 * x73;
							let t589 = x4 + t588;
							let t590 = words2(t589);
							stj_u32(t518, x71, |j| (x1 as *mut u8).add(t590[j] as usize * 1));
							let t591 = x73 + t9;
							let t592 = t50 * t591;
							let t593 = x4 + t592;
							let t594 = words2(t593);
							stj_u32(t518, x72, |j| (x1 as *mut u8).add(t594[j] as usize * 1));
							let t595: R<2> = lo(x70);
							let t596 = x73 + t10;
							let t597 = t50 * t596;
							let t598 = x4 + t597;
							let t599 = words2(t598);
							stj_u32(t518, t595, |j| (x1 as *mut u8).add(t599[j] as usize * 1));
							let t600 = shr64(x70, 32u64 as u32);
							let t601: R<2> = lo(t600);
							let t602 = x73 + t498;
							let t603 = t50 * t602;
							let t604 = x4 + t603;
							let t605 = words2(t604);
							stj_u32(t518, t601, |j| (x1 as *mut u8).add(t605[j] as usize * 1));
							let t606 = t518 & live;
							let t607 = x68;
							x68 = x68.wrapping_add(1u32);
						}
						let t608 = splat(7u32);
						let t609 = x21 + t608;
						let t610 = t50 * t609;
						let t611 = x4 + t610;
						let t612 = words2(t611);
						stj_u32(t398, x67, |j| (x1 as *mut u8).add(t612[j] as usize * 1));
						let t613 = t50 * x43;
						let t614 = t54 + t613;
						let t615 = x21 + t614;
						x21 = bsl_r(t398, t615, x21);
						let t616 = ne64(x41, x9);
						let t617 = t398 & t616;
						{
							let t618 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							x23 = bsl_r(t617, t618, x23);
						}
					}
				}
				let t619 = t211 & live;
				let t620 = x33;
				x33 = x33.wrapping_add(1u32);
				t211 = t211 & live;
			}
			if any(&live) {
				let t621 = live & x19;
				if any(&t621) {
					let t622 = t50 * x21;
					let t623 = x4 + t622;
					let t624 = words2(t623);
					stj_u32(t621, t54, |j| (x1 as *mut u8).add(t624[j] as usize * 1));
					let t625: R<2> = lo(x7);
					let t626 = x21 + t9;
					let t627 = t50 * t626;
					let t628 = x4 + t627;
					let t629 = words2(t628);
					stj_u32(t621, t625, |j| (x1 as *mut u8).add(t629[j] as usize * 1));
					let t630 = x21 + t10;
					let t631 = t50 * t630;
					let t632 = x4 + t631;
					let t633 = words2(t632);
					stj_u32(t621, t8, |j| (x1 as *mut u8).add(t633[j] as usize * 1));
					let t634 = splat(3u32);
					let t635 = x21 + t634;
					let t636 = t50 * t635;
					let t637 = x4 + t636;
					let t638 = splat(255u32);
					let t639 = words2(t637);
					stj_u32(t621, t638, |j| (x1 as *mut u8).add(t639[j] as usize * 1));
					let t640 = x21 + t50;
					let t641 = t50 * t640;
					let t642 = x4 + t641;
					let t643 = words2(t642);
					stj_u32(t621, t1, |j| (x1 as *mut u8).add(t643[j] as usize * 1));
					let t644 = splat(5u32);
					let t645 = x21 + t644;
					let t646 = t50 * t645;
					let t647 = x4 + t646;
					let t648 = words2(t647);
					stj_u32(t621, t1, |j| (x1 as *mut u8).add(t648[j] as usize * 1));
					let t649 = splat(6u32);
					let t650 = x21 + t649;
					let t651 = t50 * t650;
					let t652 = x4 + t651;
					let t653 = words2(t652);
					stj_u32(t621, t1, |j| (x1 as *mut u8).add(t653[j] as usize * 1));
					let t654 = splat(7u32);
					let t655 = x21 + t654;
					let t656 = t50 * t655;
					let t657 = x4 + t656;
					let t658 = words2(t657);
					stj_u32(t621, t8, |j| (x1 as *mut u8).add(t658[j] as usize * 1));
					let t659 = x4 + t80;
					let t660 = words2(t659);
					stj_u32(t621, x22, |j| (x1 as *mut u8).add(t660[j] as usize * 1));
					res = bsl_r(t621, t8, res);
					live = live & !t621;
				}
				if any(&live) {
					let t661 = t50 * x21;
					let t662 = x4 + t661;
					let t663 = splat(6u32);
					let t664 = words2(t662);
					stj_u32(live, t663, |j| (x1 as *mut u8).add(t664[j] as usize * 1));
					let t665: R<2> = lo(x7);
					let t666 = x21 + t9;
					let t667 = t50 * t666;
					let t668 = x4 + t667;
					let t669 = words2(t668);
					stj_u32(live, t665, |j| (x1 as *mut u8).add(t669[j] as usize * 1));
					let t670 = x21 + t10;
					let t671 = t50 * t670;
					let t672 = x4 + t671;
					let t673 = words2(t672);
					stj_u32(live, x20, |j| (x1 as *mut u8).add(t673[j] as usize * 1));
					let t674 = splat(3u32);
					let t675 = x21 + t674;
					let t676 = t50 * t675;
					let t677 = x4 + t676;
					let t678 = splat(255u32);
					let t679 = words2(t677);
					stj_u32(live, t678, |j| (x1 as *mut u8).add(t679[j] as usize * 1));
					let t680 = x21 + t50;
					let t681 = t50 * t680;
					let t682 = x4 + t681;
					let t683 = words2(t682);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t683[j] as usize * 1));
					let t684 = splat(5u32);
					let t685 = x21 + t684;
					let t686 = t50 * t685;
					let t687 = x4 + t686;
					let t688 = words2(t687);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t688[j] as usize * 1));
					let t689 = x21 + t663;
					let t690 = t50 * t689;
					let t691 = x4 + t690;
					let t692 = words2(t691);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t692[j] as usize * 1));
					x75 = t8;
					x76 = 0u32;
					let mut t693 = live;
					loop {
						let t694 = splat(x76);
						let t695 = clt_r(t694, x20);
						t693 = t693 & t695;
						if !any(&t693) { break; }
						let t696 = splat64(((-1i32) as i64) as u64);
						let t697 = splat64(((-1i32) as i64) as u64);
						let t698 = splat(x76);
						x77 = iddea39a3432d0a27(l, lid0, t693, x0, x5, x6, t696, t697, t698);
						let t699 = ceq_r(x77, t1);
						let t700 = t693 & t699;
						{
							res = bsl_r(t700, t54, res);
							live = live & !t700;
						}
						let t701 = t693 & live;
						if any(&t701) {
							let t702 = cat_w(lo(x77), Z2);
							x79 = ice247759345a403d(l, lid0, t701, x0, x5, t702, &mut x78);
							x80 = t8;
							let t703 = x21 + t54;
							let t704 = splat(4u32.wrapping_mul(x76));
							x81 = t703 + t704;
							let t705 = ceq_r(x79, t9);
							let t706 = t701 & t705;
							if any(&t706) {
								let t707: R<2>;
								let t708 = bits(&t706);
								if t708.count_ones() <= 2 {
									let t709 = words2(x4);
									let t710 = words2(x21);
									let t711 = words4(x78);
									let mut t712 = [0u32; 8];
									let mut t713 = t708;
									while t713 != 0 {
										let j = t713.trailing_zeros() as usize;
										t713 &= t713 - 1;
										let t714 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t709[j], t710[j], ((t711[8 + j] as u64) << 32 | t711[j] as u64) as i64);
										t712[j] = t714;
									}
									t707 = regs2(t712);
								} else {
									t707 = i54bcb1da4862f156(l, lid0, t706, x1, x4, x21, x78);
								}
								x82 = t707;
								let t715 = ceq_r(x82, t1);
								let t716 = t706 & t715;
								{
									res = bsl_r(t716, t663, res);
									live = live & !t716;
								}
								let t717 = t706 & live;
								if any(&t717) {
									x79 = bsl_r(t717, t10, x79);
									let t718 = x82 + t9;
									let t719 = t50 * t718;
									let t720 = x4 + t719;
									let t721 = ix_on(t717, t720);
									let t722 = ld_u32(x1 as *const u8, t721, 1);
									x80 = bsl_r(t717, t722, x80);
								}
							}
							let t723 = t701 & !t705;
							if any(&t723) {
								let t724 = ceq_r(x79, t663);
								let t725 = t723 & t724;
								{
									res = bsl_r(t725, t663, res);
									live = live & !t725;
								}
								let t726 = t723 & !t724;
								if any(&t726) {
									let t727 = ceq_r(x79, t8);
									let t728 = t726 & t727;
									{
										res = bsl_r(t728, t54, res);
										live = live & !t728;
									}
								}
							}
							let t729 = t701 & live;
							if any(&t729) {
								let t730 = splat(1u32.wrapping_shl(x76 as u32));
								let t731 = x75 | t730;
								x75 = bsl_r(t729, t731, x75);
								let t732 = t50 * x81;
								let t733 = x4 + t732;
								let t734 = words2(t733);
								stj_u32(t729, x79, |j| (x1 as *mut u8).add(t734[j] as usize * 1));
								let t735 = x81 + t9;
								let t736 = t50 * t735;
								let t737 = x4 + t736;
								let t738 = words2(t737);
								stj_u32(t729, x80, |j| (x1 as *mut u8).add(t738[j] as usize * 1));
								let t739: R<2> = lo(x78);
								let t740 = x81 + t10;
								let t741 = t50 * t740;
								let t742 = x4 + t741;
								let t743 = words2(t742);
								stj_u32(t729, t739, |j| (x1 as *mut u8).add(t743[j] as usize * 1));
								let t744 = shr64(x78, 32u64 as u32);
								let t745: R<2> = lo(t744);
								let t746 = x81 + t674;
								let t747 = t50 * t746;
								let t748 = x4 + t747;
								let t749 = words2(t748);
								stj_u32(t729, t745, |j| (x1 as *mut u8).add(t749[j] as usize * 1));
							}
						}
						let t750 = t693 & live;
						let t751 = x76;
						x76 = x76.wrapping_add(1u32);
						t693 = t693 & live;
					}
					if any(&live) {
						let t752 = splat(7u32);
						let t753 = x21 + t752;
						let t754 = t50 * t753;
						let t755 = x4 + t754;
						let t756 = words2(t755);
						stj_u32(live, x75, |j| (x1 as *mut u8).add(t756[j] as usize * 1));
						let t757 = x4 + t80;
						let t758 = words2(t757);
						stj_u32(live, x22, |j| (x1 as *mut u8).add(t758[j] as usize * 1));
						res = bsl_r(live, t8, res);
						live = live & !live;
					}
				}
			}
		}
	}
	res
}

/// `wv_map_holds`.
pub(super) unsafe fn i108a999a5ceffd33(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: *const u8, x3: R<2>, x4: R<2>, x5b: *const u8, x5i: u32, x6: R<2>) -> R<2> {
    let a0: *const u8 = (x2.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let mut x11: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x7, mut x8, mut x9, mut x10] = [Z2; 4];
	let mut x12 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(268435455u32);
	let t1 = x4 & t0;
	let t2 = splat(1u32);
	x7 = t1 - t2;
	let t3 = splat(2147483648u32);
	let t4 = x4 & t3;
	let t5 = Z2;
	let t6 = cne_r(t4, t5);
	let t7 = live & t6;
	if any(&t7) {
		let t8 = splat(8u32);
		let t9 = t8 * x7;
		let t10 = t9 + t5;
		let t11 = splat(4u32);
		let t12 = t11 * t10;
		let t13 = splat(448u32);
		let t14 = t13 + t12;
		let t15 = ix_on(t7, t14);
		x8 = ld_u32(a0 as *const u8, t15, 1);
		let t16: R<2>;
		let t17 = bits(&t7);
		if t17.count_ones() <= 2 {
			let t18 = words4(x1);
			let t19 = words2(x8);
			let mut t20 = [0u32; 8];
			let mut t21 = t17;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j], 2u32);
				t20[j] = t22;
			}
			t16 = regs2(t20);
		} else {
			t16 = iac98e9ce7091c25a(l, lid0, t7, x1, x8, 2u32);
		}
		x9 = t16;
		let t23 = t8 * x7;
		let t24 = t23 + t2;
		let t25 = t11 * t24;
		let t26 = t13 + t25;
		let t27 = ix_on(t7, t26);
		x10 = ld_u32(a0 as *const u8, t27, 1);
		x11 = 0u32;
		let mut t28 = t7;
		loop {
			let t29 = splat(x11);
			let t30 = clt_r(t29, x6);
			t28 = t28 & t30;
			if !any(&t28) { break; }
			let t31 = splat(x11);
			let t32 = i5369cc88dbea5df7(l, lid0, t28, x0, x1, x8, x9, x10, t31);
			let t33 = iota(x5i);
			let t34 = ix_on(t28, t33);
			let t35 = ld_u64(x5b.wrapping_add((x11 as u64).wrapping_mul(8u64) as usize) as *const u8, t34, 128);
			let t36 = ne64(t32, t35);
			let t37 = t28 & t36;
			{
				let t38 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t37, t38, res);
				live = live & !t37;
			}
			let t39 = t28 & live;
			let t40 = x11;
			x11 = x11.wrapping_add(1u32);
			t28 = t28 & live;
		}
		let t41 = t7 & live;
		if any(&t41) {
			let t42 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t41, t42, res);
			live = live & !t41;
		}
	}
	if any(&live) {
		let t43: R<4>;
		let t44 = bits(&live);
		if t44.count_ones() <= 2 {
			let t45 = words4(x0);
			let t46 = words2(x3);
			let mut t47 = [0u32; 16];
			let mut t48 = t44;
			while t48 != 0 {
				let j = t48.trailing_zeros() as usize;
				t48 &= t48 - 1;
				let t49 = i1ad727a5708afe63(l, lid0, splat(u32::MAX), ((t45[8 + j] as u64) << 32 | t45[j] as u64) as usize as *const u8, x2, t46[j]);
				let t50: u64 = t49 as usize as u64;
				t47[j] = t50 as u32;
				t47[8 + j] = (t50 >> 32) as u32;
			}
			t43 = regs4(t47);
		} else {
			t43 = i5529e19255337dce(l, lid0, live, x0, x2, x3);
		}
		x12 = t43;
		let t51 = addrs_w(x12, live);
		x13 = 0u32;
		let mut t52 = live;
		loop {
			let t53 = splat(x13);
			let t54 = clt_r(t53, x6);
			t52 = t52 & t54;
			if !any(&t52) { break; }
			let t55: R<4>;
			let t56 = bits(&t52);
			if t56.count_ones() <= 2 {
				let t57 = words4(x12);
				let t58 = words2(x7);
				let mut t59 = [0u32; 16];
				let mut t60 = t56;
				while t60 != 0 {
					let j = t60.trailing_zeros() as usize;
					t60 &= t60 - 1;
					let t61 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t57[8 + j] as u64) << 32 | t57[j] as u64) as usize as *const u8, t58[j], x13);
					let t62: u64 = t61 as u64;
					t59[j] = t62 as u32;
					t59[8 + j] = (t62 >> 32) as u32;
				}
				t55 = regs4(t59);
			} else {
				let t63 = splat(x13);
				t55 = i1c5ec8f209decd30(l, lid0, t52, x12, x7, t63);
			}
			let t64 = iota(x5i);
			let t65 = ix_on(t52, t64);
			let t66 = ld_u64(x5b.wrapping_add((x13 as u64).wrapping_mul(8u64) as usize) as *const u8, t65, 128);
			let t67 = ne64(t55, t66);
			let t68 = t52 & t67;
			{
				let t69 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t68, t69, res);
				live = live & !t68;
			}
			let t70 = t52 & live;
			let t71 = x13;
			x13 = x13.wrapping_add(1u32);
			t52 = t52 & live;
		}
		if any(&live) {
			let t72 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t72, res);
			live = live & !live;
		}
	}
	res
}

/// `ukl_atomic_add`.
pub(super) unsafe fn i10f8f4ce6b9f29da(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let mut t0 = [0u32; 8];
	for r in 0..2 { vst1q_u32(t0.as_mut_ptr().add(4 * r), live[r]); }
	let mut t1 = [0u32; 8];
	let mut t2 = 0u32;
	for j in 0..8 { t1[j] = t2; t2 += t0[j] & 1; }
	let t3: R<2> = R([vld1q_u32(t1.as_ptr().add(0)), vld1q_u32(t1.as_ptr().add(4))]);
	let t4 = AtomicU32::from_ptr(x0 as *mut u32).fetch_add(x1.wrapping_mul(t2), Relaxed);
	res = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(t4), t3[r], vdupq_n_u32(x1))));
	return res;
}

/// `wave_head_write_items_inner`.
pub(super) unsafe fn i115fa9a8fb122513(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					id0cf9d0055c9bfeb(l, lid0, arg0);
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
							let t24 = ib0b661c789cd88e0(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ib0b661c789cd88e0(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `wv_map_entry`.
pub(super) unsafe fn i11b8360df3cb0889(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2b: *const u8, x2i: u32, x3: R<2>, x4: &mut [R<4>; 16], x5: R<2>) -> R<2> {
	let mut x9: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x10] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x2b.wrapping_add(8u64 as usize) as *const u8, t1, 88);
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
		let t8 = i9092d42e56992cec(l, lid0, live, x3, &mut (*x4), x5);
		x8 = t8 & x7;
		x9 = 0u32;
		let mut t9 = live;
		loop {
			let t10 = splat(x9);
			let t11 = cle_r(t10, x7);
			t9 = t9 & t11;
			if !any(&t9) { break; }
			let t12 = ix_on(t9, t0);
			let t13 = ld_u64(x2b.wrapping_add(16u64 as usize) as *const u8, t12, 88);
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
					let t29 = i2602a98b9ead4667(l, lid0, t27, x0, x1, x2b, x2i, x3, x10, &mut (*x4), x5);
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

/// `blob_find`.
pub(super) unsafe fn i11c8e06b6bcec8d0(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: &mut [R<4>; 4], x3: &mut [R<2>; 3]) -> R<2> {
	let mut x4: u32 = 0;
	let mut x7: u32 = 0;
	let [mut x5, mut x6] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = 0u64.wrapping_mul(8u64) as usize / 8;
	let t1 = i0a64e6086920f776(l, lid0, live, x0, x1, 0u32, (*x2)[t0]);
	x5 = i565ed32d5e2cd1d2(l, lid0, live, t1.as_ptr() as *const u8, 0u32);
	let mut t2 = live;
	loop {
		let t3 = splat(4294967295u32);
		let t4 = cne_r(x5, t3);
		t2 = t2 & t4;
		if !any(&t2) { break; }
		let mut t5 = Z2;
		x6 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x7 = 1u32;
		let mut t6 = t2;
		loop {
			let t7: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x7 < 4u32 { u32::MAX } else { 0 }), x6[r])));
			t6 = t6 & t7;
			if !any(&t6) { break; }
			let t8 = splat(x7);
			let t9 = ib22974c45b223b2c(l, lid0, t6, x0, x1, x5, t8);
			let t10 = (x7 as u64).wrapping_mul(8u64) as usize / 8;
			let t11 = eq64(t9, (*x2)[t10]);
			x6 = bsl_r(t6, t11, x6);
			let t12 = t6 & live;
			let t13 = x7;
			x7 = x7.wrapping_add(1u32);
		}
		let t14 = !x6;
		let t15 = t2 & t14;
		if any(&t15) {
			t5 = t5 | t15;
		}
		let t16: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t2[r], live[r]), t5[r])));
		if any(&t16) {
			let t17 = splat(4u32);
			let t18 = ib22974c45b223b2c(l, lid0, t16, x0, x1, x5, t17);
			let t19: R<2> = lo(t18);
			(*x3)[0] = bsl_r(t16, t19, (*x3)[0]);
			let t20 = splat(5u32);
			let t21 = ib22974c45b223b2c(l, lid0, t16, x0, x1, x5, t20);
			let t22: R<2> = lo(t21);
			(*x3)[1] = bsl_r(t16, t22, (*x3)[1]);
			let t23 = splat(6u32);
			let t24 = ib22974c45b223b2c(l, lid0, t16, x0, x1, x5, t23);
			let t25: R<2> = lo(t24);
			(*x3)[2] = bsl_r(t16, t25, (*x3)[2]);
			let t26 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t16, t26, res);
			live = live & !t16;
		}
		let t27 = t2 & live;
		let t28 = i565ed32d5e2cd1d2(l, lid0, t27, t1.as_ptr() as *const u8, 0u32);
		x5 = bsl_r(t27, t28, x5);
		t2 = t2 & live;
	}
	if any(&live) {
		let t29 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t29, res);
		live = live & !live;
	}
	res
}

/// `ch_item_head`.
#[inline]
pub(super) unsafe fn i11e4c49613bc6079(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(((x0.wrapping_add((x1.wrapping_add(4u32.wrapping_mul((x0.wrapping_add((1200u32.wrapping_add(16u32.wrapping_mul(x2)) as u64) as usize) as *const u32).read_unaligned())) as u64) as usize) as *const u32).read_unaligned().wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `clif_rel_group`.
pub(super) unsafe fn i121ee0d20bc50bf1(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32, x2: u32, x3: R<4>) -> R<4> {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x20: u64 = 0;
	let mut x21: u64 = 0;
	let [mut x6, mut x7, mut x9, mut x10, mut x13, mut x14, mut x17, mut x19, mut x22, mut x23, mut x24, mut x25, mut x26, mut x27, mut x28, mut x29, mut x30, mut x31, mut x32, mut x33, mut x34] = [Z2; 21];
	let [mut x8, mut x18, mut x35, mut x36, mut x37, mut x38, mut x39] = [Z4; 7];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x4 = 0u32;
	x5 = 0u32;
	let t0 = Z2;
	x6 = t0;
	x7 = t0;
	x8 = splat64(0u64);
	x4 = x1;
	x5 = x2;
	x6 = lo(x3);
	let t1 = x0 + splat64(x4.wrapping_add(112u32) as u64);
	x9 = lda_u32(t1, live);
	x10 = x9;
	x11 = x4.wrapping_add(112u32);
	x12 = x11 & (18446744073709551608u64 as u32);
	let t2 = splat(8u32);
	x13 = x10 * t2;
	let t3 = splat(x12);
	x14 = t3 + x13;
	x15 = x5;
	x16 = x15.wrapping_mul(120u32);
	let t4 = splat(x16);
	x7 = x14 + t4;
	let t5 = splat(36u32);
	let t6 = x7 + t5;
	let t7: R<2> = lo(t6);
	let t8 = x0 + cat_w(t7, Z2);
	x17 = lda_u32(t8, live);
	x18 = cat_w(lo(x17), Z2);
	let t9 = eq64(x18, splat64(0u64));
	x19 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t9[r])));
	let t10 = splat(0i32 as u32);
	let t11 = cne_r(x19, t10);
	let t12 = live & t11;
	{
		x20 = 0u64;
		x21 = x20;
		let t13 = splat64(x21);
		x8 = bsl_w(t12, t13, x8);
	}
	let t14 = live & !t11;
	{
		let t15 = splat(24u32);
		let t16 = x7 + t15;
		let t17: R<2> = lo(t16);
		let t18 = x0 + cat_w(t17, Z2);
		x22 = lda_u32(t18, t14);
		x23 = x6 & x22;
		let t19 = splat(32u32);
		let t20 = x7 + t19;
		let t21: R<2> = lo(t20);
		let t22 = x0 + cat_w(t21, Z2);
		x24 = lda_u32(t22, t14);
		x25 = x24;
		x26 = x7 + t19;
		let t23 = splat(18446744073709551612u64 as u32);
		x27 = x26 & t23;
		let t24 = splat(4u32);
		x28 = x25 * t24;
		x29 = x27 + x28;
		let t25: R<2>;
		if ((2u32) < (32u32)) {
			t25 = R(core::array::from_fn(|r| vshlq_u32(x23[r], vdupq_n_s32((2u32 & 31) as i32))));
		} else {
			t25 = t0;
		}
		x30 = t25;
		x31 = x29 + x30;
		let t26: R<2> = lo(x31);
		let t27 = x0 + cat_w(t26, Z2);
		x32 = lda_u32(t27, t14);
		let t28 = x31 + t24;
		let t29: R<2> = lo(t28);
		let t30 = x0 + cat_w(t29, Z2);
		x33 = lda_u32(t30, t14);
		x34 = x33 - x32;
		x35 = cat_w(lo(x32), Z2);
		x36 = shl64(x35, 32u64 as u32);
		x37 = cat_w(lo(x34), Z2);
		x38 = x36 | x37;
		x39 = x38;
		x8 = bsl_w(t14, x39, x8);
	}
	res = x8;
	return res;
}

/// `probe_cmp`.
pub(super) unsafe fn i127c1a5a88677cf8(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<2>) -> R<2> {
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
		x5 = id32b86ce211559fa(l, lid0, t0, x1b, x1i, x2, t3);
		let t10: R<4>;
		let t11 = bits(&t0);
		if t11.count_ones() <= 2 {
			let t12 = words4(x0);
			let mut t13 = [0u32; 16];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i78b4390185000550(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, x4);
				let t16: u64 = t15 as u64;
				t13[j] = t16 as u32;
				t13[8 + j] = (t16 >> 32) as u32;
			}
			t10 = regs4(t13);
		} else {
			t10 = i95408792bd69b80d(l, lid0, t0, x0, x4);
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

/// `merge_xpasses_more`.
pub(super) unsafe fn i1294b4a702b6d718(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> bool {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: bool = false;
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	let t0 = i967e50dd4d3dab34(l, lid0, splat(u32::MAX), arg0, x1, x2, 0i32 != 0);
	let t1 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, splat(u32::MAX), t1, (t0.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x8 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i736016fbe3cc6873(l, lid0, splat(u32::MAX), t2.as_ptr());
	if t3 {
		res = 0i32 != 0;
		return res;
	}
	let t4 = i09079509f58307b1(l, lid0, splat(u32::MAX), t2.as_ptr());
	x9 = i0ae9de9c8bf4cb17(l, lid0, (t2.as_ptr() as *const *const u8).read_unaligned(), 24u32, t4);
	let t5 = i506ec0c0a150216d(l, lid0, splat(u32::MAX), t0.as_ptr());
	let t6 = i506ec0c0a150216d(l, lid0, splat(u32::MAX), t0.as_ptr());
	let t7 = i5530df9743aa1ba0(l, lid0, splat(u32::MAX), t2.as_ptr());
	let t8: u32 = (t5.as_ptr() as *const u32).read_unaligned().wrapping_add((t6.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned()).wrapping_mul(t7);
	x10 = i0ae9de9c8bf4cb17(l, lid0, (t2.as_ptr() as *const *const u8).read_unaligned(), 32u32, t8);
	let mut t9: bool = x9;
	if !t9 {
		t9 = x10;
	}
	res = t9;
	return res;
}

/// `rr_text`.
pub(super) unsafe fn i12a47b229aff6a48(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> [[u8; 24]; 8] {
	let mut x2_0: *const u8 = core::ptr::null();
	let mut x2_16: bool = false;
	let mut x2_17: u8 = 0;
	let mut x2_18: u16 = 0;
	let mut x2_20: u32 = 0;
	let [mut x2_8, mut x2_12] = [Z2; 2];
	let mut live = k;
	let mut res: [[u8; 24]; 8] = [[0u8; 24]; 8];
	if !any(&live) { return res; }
	x2_0 = 0usize as *const u8;
	let t0 = Z2;
	x2_8 = t0;
	x2_12 = t0;
	x2_16 = false;
	x2_17 = 0u8;
	x2_18 = 0u16;
	x2_20 = 0u32;
	x2_0 = (x0 as *const *const u8).read_unaligned();
	x2_8 = ia509dae4e5390207(l, lid0, live, (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(32usize), x1);
	x2_12 = i311ec5eee0046483(l, lid0, live, (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(32usize), x1);
	x2_16 = 0i32 != 0;
	let mut t1 = [[0u8; 24]; 8];
	let t2 = words2(x2_8);
	let t3 = words2(x2_12);
	for j in 0..8 { (t1[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x2_0); (t1[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t2[j]); (t1[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t3[j]); (t1[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x2_16); (t1[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x2_17); (t1[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x2_18); (t1[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); }
	for j in 0..8 { { res[j] = (((t1.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `ch_sk`.
pub(super) unsafe fn i13051206617fb895(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> R<4> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat64(a0 as usize as u64);
	let t1 = splat(a1);
	let t2 = splat(2u32);
	res = ib22974c45b223b2c(l, lid0, live, t0, t1, x1, t2);
	return res;
}

/// `cache_order`.
#[inline]
pub(super) unsafe fn i131a5e37e2071bfb(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: *const u8) -> u32 {
    let a0: u32 = (x2.wrapping_add(96usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = i4cdfbbebd37ec974(l, lid0, live, x0, x1, a0, x2.wrapping_add(80usize));
	return res;
}

/// `k0_pass_scan_items_n`.
#[inline]
pub(super) unsafe fn i131cb315b1b13886(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `phase_ranges`.
pub(super) unsafe fn i135d85f188c0fbce(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) {
    let a0: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a1: u32 = (x1.wrapping_add(16usize) as *const u32).read_unaligned();
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: i64 = 0;
	let mut x8: i64 = 0;
	let mut x9: u32 = 0;
	let mut x10: i64 = 0;
	let mut x11: i64 = 0;
	let mut x12: u32 = 0;
	let mut live = splat(u32::MAX);
	x4 = 0u32;
	x5 = x3;
	x6 = 0u32;
	loop {
		if !(x5 >= (x2.wrapping_add(12usize).wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) { break; }
		x6 = x6.wrapping_add((x2.wrapping_add(12usize).wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_mul((x2.wrapping_add(24usize).wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		x5 = x5.wrapping_sub((x2.wrapping_add(12usize).wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t0 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	x6 = x6.wrapping_add(x5.wrapping_mul((x2.wrapping_add(24usize).wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
	x7 = 9223372036854775807i64;
	x8 = (-9223372036854775807i64).wrapping_sub(1i64);
	x9 = 0u32;
	loop {
		if !(x9 < (x2.wrapping_add(24usize).wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) { break; }
		x10 = (a0.wrapping_add((a1.wrapping_add(16u32.wrapping_mul(x6.wrapping_add(x9))) as u64) as usize) as *const i64).read_unaligned();
		x11 = (a0.wrapping_add((a1.wrapping_add(16u32.wrapping_mul(x6.wrapping_add(x9))).wrapping_add(8u32) as u64) as usize) as *const i64).read_unaligned();
		let t1: i64;
		if ((x10) < (x7)) {
			t1 = x10;
		} else {
			t1 = x7;
		}
		x7 = t1;
		let t2: i64;
		if ((x11) > (x8)) {
			t2 = x11;
		} else {
			t2 = x8;
		}
		x8 = t2;
		let t3 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	let t4: u32 = (x2.wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(120u32);
	x12 = ie0ed307f4b175115(l, lid0, splat(u32::MAX), x0, t4, 8u32);
	(x0.wrapping_add((x12.wrapping_add(16u32.wrapping_mul(x5)) as u64) as usize) as *mut i64).write_unaligned(x7);
	(x0.wrapping_add((x12.wrapping_add(16u32.wrapping_mul(x5)).wrapping_add(8u32) as u64) as usize) as *mut i64).write_unaligned(x8);
}

/// `merge_sort_items_inner`.
pub(super) unsafe fn i137b869e1fe317f4(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					id0cf9d0055c9bfeb(l, lid0, arg0);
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
							let t24 = i38ebc321d30711c4(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i38ebc321d30711c4(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `rr_field`.
#[inline]
pub(super) unsafe fn i13b170812632ec14(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i0d21aa6378918d48(l, lid0, live, x0, x1);
	let t1 = splat(!2147483648u32);
	let t2 = t0 & t1;
	res = R(core::array::from_fn(|r| vshlq_u32(t2[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
	return res;
}

/// `sk_few_add`.
pub(super) unsafe fn i13bfcce8758bdb49(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: i64) -> R<2> {
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if (x3 as u64) < (x0.wrapping_add(16usize) as *const u64).read_unaligned() { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let t2 = eq64(splat64((x0.wrapping_add(1360usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64), x1);
		let t3 = t0 & t2;
		if any(&t3) {
			if any(&t3) { (x0.wrapping_add(1360usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned((x0.wrapping_add(1360usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned().wrapping_add(x2)); }
			let t4 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t3, t4, res);
			live = live & !t3;
		}
		let t5 = t0 & live;
		let t6 = x3;
		x3 = x3.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		if (((x0.wrapping_add(16usize) as *const u64).read_unaligned()) == (64u64)) {
			let t7 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t7, res);
			live = live & !live;
		}
		if any(&live) {
			let t8 = words4(x1);
			let t9 = bits(&live);
			if t9 != 0 { let j = 31 - t9.leading_zeros() as usize; (x0.wrapping_add(1360usize).wrapping_add((x0.wrapping_add(16usize) as *const u64).read_unaligned().wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(((t8[8 + j] as u64) << 32 | t8[j] as u64) as i64); }
			if any(&live) { (x0.wrapping_add(1360usize).wrapping_add((x0.wrapping_add(16usize) as *const u64).read_unaligned().wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(x2); }
			let t10 = (x0.wrapping_add(16usize) as *const u64).read_unaligned();
			if any(&live) { (x0.wrapping_add(16usize) as *mut u64).write_unaligned((x0.wrapping_add(16usize) as *const u64).read_unaligned().wrapping_add(1u64)); }
			let t11 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t11, res);
			live = live & !live;
		}
	}
	res
}

/// `ukl_atomic_cas`.
#[inline]
pub(super) unsafe fn i141511a9b46e88c6(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = words4(x0);
	let t1 = words2(x1);
	let t2 = words2(x2);
	let mut t3 = [0u32; 8];
	let t4 = words2(live);
	for j in 0..8 { if t4[j] != 0 { t3[j] = AtomicU32::from_ptr((((t0[8 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32).compare_exchange(t1[j] as u32, t2[j] as u32, Relaxed, Relaxed).unwrap_or_else(|x| x) as u32; } }
	return res;
}

/// `wave_source_scan_items_n`.
#[inline]
pub(super) unsafe fn i142b16e2015acf60(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `probe_open`.
pub(super) unsafe fn i1462f90e97460ae9(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) {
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
	let t2 = ld_u64(x0b as *const u8, t1, 184);
	let t3 = ief9a5e5d927dcf60(l, lid0, live, t2, x1);
	let t4 = words2(live);
	for j in 0..8 { if t4[j] != 0 { core::ptr::copy(((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), (x0b.wrapping_add(16u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(184)) as *mut u8, 80); } }
	let t5 = words2(t0);
	stj_u32(live, x1, |j| (x0b.wrapping_add(140u64 as usize) as *mut u8).add(t5[j] as usize * 184));
	let t6 = iota(0u32);
	let t7 = ix_on(live, t6);
	let t8 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t7, 80);
	let t9 = words2(t0);
	stj_u32(live, t8, |j| (x0b.wrapping_add(144u64 as usize) as *mut u8).add(t9[j] as usize * 184));
	let t10 = ix_on(live, t6);
	let t11 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t10, 80);
	let t12 = words2(t0);
	stj_u32(live, t11, |j| (x0b.wrapping_add(156u64 as usize) as *mut u8).add(t12[j] as usize * 184));
	let t13 = ix_on(live, t6);
	let t14 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t13, 80);
	let t15 = words2(t0);
	stj_u32(live, t14, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t15[j] as usize * 184));
	let t16 = splat(2u32);
	let t17 = words2(t0);
	stj_u32(live, t16, |j| (x0b.wrapping_add(148u64 as usize) as *mut u8).add(t17[j] as usize * 184));
	let t18 = ix_on(live, t6);
	let t19 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t18, 80);
	let t20 = ix_on(live, t6);
	let t21 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t20, 80);
	let t22 = ceq_r(t19, t21);
	let t23 = ix_on(live, t0);
	let t24 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t23, 184);
	let t25 = Z2;
	let t26 = ceq_r(t24, t25);
	let t27 = t22 | t26;
	let t28 = live & t27;
	{
		live = live & !t28;
	}
	if any(&live) {
		let t29 = ix_on(live, t6);
		let t30 = ld_u8((t3.as_ptr() as *const u8).wrapping_add(64u64 as usize) as *const u8, t29, 80);
		let t31 = tst_r(t30, t30);
		let t32 = live & t31;
		if any(&t32) {
			let t33: R<2>;
			let t34 = bits(&t32);
			if t34.count_ones() <= 2 {
				let mut t35 = [0u32; 8];
				let mut t36 = t34;
				while t36 != 0 {
					let j = t36.trailing_zeros() as usize;
					t36 &= t36 - 1;
					let t37 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(184)), 0u32);
					t35[j] = t37;
				}
				t33 = regs2(t35);
			} else {
				let t38: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(184))));
				let t39: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(184))));
				let t40 = cat_w(lo(t38), lo(t39));
				let t41 = splat64(x0b as usize as u64) + t40;
				let t42 = cat_w(lo(t41), hi(t41));
				t33 = icf0024cbfeca44f8(l, lid0, t32, t42, t25);
			}
			let t43 = splat(16u32);
			let t44 = clt_r(t33, t43);
			let mut t45 = Z4;
			let t46 = t32 & t44;
			let t47 = t32 & !t44;
			if any(&t46) {
				let t48 = ix_on(t46, t6);
				let t49 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t48, 80);
				let t50: R<2>;
				let t51 = bits(&t46);
				if t51.count_ones() <= 2 {
					let mut t52 = [0u32; 8];
					let mut t53 = t51;
					while t53 != 0 {
						let j = t53.trailing_zeros() as usize;
						t53 &= t53 - 1;
						let t54 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(184)), 0u32);
						t52[j] = t54;
					}
					t50 = regs2(t52);
				} else {
					let t55: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(184))));
					let t56: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(184))));
					let t57 = cat_w(lo(t55), lo(t56));
					let t58 = splat64(x0b as usize as u64) + t57;
					let t59 = cat_w(lo(t58), hi(t58));
					t50 = icf0024cbfeca44f8(l, lid0, t46, t59, t25);
				}
				let t60 = splat(8u32);
				let t61 = t60 * t50;
				let t62 = splat(648u32);
				let t63 = t62 + t61;
				let t64: R<2> = lo(t63);
				let t65 = t49 + cat_w(t64, Z2);
				let t66 = lda_u64(t65, t46);
				t45 = bsl_w(t46, t66, t45);
			}
			{
				let t67 = splat64(0u64);
				t45 = bsl_w(t47, t67, t45);
			}
			x3 = t45;
			let t68 = eq64(x3, splat64(0u64));
			let t69 = t32 & t68;
			{
				live = live & !t69;
			}
			let t70 = t32 & live;
			if any(&t70) {
				let t71 = ix_on(t70, t6);
				let t72 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t71, 80);
				let t73 = t72 + splat64(632u64);
				x4 = lda_u32(t73, t70);
				let t74 = splat(3u32);
				let t75 = words2(t0);
				stj_u32(t70, t74, |j| (x0b.wrapping_add(148u64 as usize) as *mut u8).add(t75[j] as usize * 184));
				let t76: R<4>;
				let t77 = bits(&t70);
				if t77.count_ones() <= 2 {
					let t78 = words4(x3);
					let t79 = words2(x4);
					let mut t80 = [0u32; 16];
					let mut t81 = t77;
					while t81 != 0 {
						let j = t81.trailing_zeros() as usize;
						t81 &= t81 - 1;
						let t82 = ie86df168e04c778f(l, lid0, splat(u32::MAX), (t78[8 + j] as u64) << 32 | t78[j] as u64, t79[j]);
						let t83: u64 = t82;
						t80[j] = t83 as u32;
						t80[8 + j] = (t83 >> 32) as u32;
					}
					t76 = regs4(t80);
				} else {
					t76 = ib9319917d47ffa77(l, lid0, t70, x3, x4);
				}
				let t84 = words2(t0);
				stj_u64(t70, t76, |j| (x0b.wrapping_add(176u64 as usize) as *mut u8).add(t84[j] as usize * 184));
				let t85 = ix_on(t70, t6);
				let t86 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t85, 80);
				let t87: R<4>;
				let t88 = bits(&t70);
				if t88.count_ones() <= 2 {
					let mut t89 = [0u32; 16];
					let mut t90 = t88;
					while t90 != 0 {
						let j = t90.trailing_zeros() as usize;
						t90 &= t90 - 1;
						let t91 = i78b4390185000550(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(184)), 0u32);
						let t92: u64 = t91 as u64;
						t89[j] = t92 as u32;
						t89[8 + j] = (t92 >> 32) as u32;
					}
					t87 = regs4(t89);
				} else {
					let t93: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(184))));
					let t94: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(184))));
					let t95 = cat_w(lo(t93), lo(t94));
					let t96 = splat64(x0b as usize as u64) + t95;
					let t97 = cat_w(lo(t96), hi(t96));
					t87 = i95408792bd69b80d(l, lid0, t70, t97, 0u32);
				}
				let t98: R<2>;
				let t99 = bits(&t70);
				if t99.count_ones() <= 2 {
					let t100 = words4(t87);
					let t101 = words2(x4);
					let mut t102 = [0u32; 8];
					let mut t103 = t99;
					while t103 != 0 {
						let j = t103.trailing_zeros() as usize;
						t103 &= t103 - 1;
						let t104 = i0564154e4e0dd4d3(l, lid0, splat(u32::MAX), ((t100[8 + j] as u64) << 32 | t100[j] as u64) as i64, t101[j]);
						t102[j] = t104;
					}
					t98 = regs2(t102);
				} else {
					t98 = i6d69a71eb8b38c81(l, lid0, t70, t87, x4);
				}
				let t105 = splat(4u32);
				let t106 = t105 * t98;
				let t107: R<2> = lo(t106);
				let t108 = x3 + cat_w(t107, Z2);
				let t109 = t86 + t108;
				let t110 = lda_u32(t109, t70);
				let t111 = words2(t0);
				stj_u32(t70, t110, |j| (x0b.wrapping_add(156u64 as usize) as *mut u8).add(t111[j] as usize * 184));
				let t112 = words2(t0);
				stj_u32(t70, t25, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t112[j] as usize * 184));
				live = live & !t70;
			}
		}
		if any(&live) {
			let t113: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(184))));
			let t114: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(184))));
			let t115 = cat_w(lo(t113), lo(t114));
			let t116 = splat64(x0b as usize as u64) + t115;
			let t117 = cat_w(lo(t116), hi(t116));
			let t118 = ib029daa5f1c5d911(l, lid0, live, t117, x1);
			let t119 = !t118;
			let t120 = live & t119;
			if any(&t120) {
				let t121 = ix_on(t120, t0);
				let t122 = ld_u32(x0b.wrapping_add(156u64 as usize) as *const u8, t121, 184);
				let t123 = words2(t0);
				stj_u32(t120, t122, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t123[j] as usize * 184));
				live = live & !t120;
			}
			if any(&live) {
				x5 = t25;
				let mut t124 = live;
				loop {
					let t125 = ix_on(t124, t0);
					let t126 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t125, 184);
					let t127 = clt_r(x5, t126);
					let t128 = ix_on(t124, t6);
					let t129 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(56u64 as usize) as *const u8, t128, 80);
					let t130 = clt_r(x5, t129);
					let t131 = t127 & t130;
					let t132 = t124 & t131;
					let mut t133: R<2> = t131;
					if any(&t132) {
						let t134 = ix_on(t132, t6);
						let t135 = ld_u64((t3.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t134, 80);
						let t136: R<2> = lo(x5);
						let t137 = t135 + cat_w(t136, Z2);
						let t138 = lda_u8(t137, t132);
						let t139: R<2>;
						let t140 = bits(&t132);
						if t140.count_ones() <= 2 {
							let t141 = words2(x5);
							let mut t142 = [0u32; 8];
							let mut t143 = t140;
							while t143 != 0 {
								let j = t143.trailing_zeros() as usize;
								t143 &= t143 - 1;
								let t144 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(184)), t141[j]);
								t142[j] = t144;
							}
							t139 = regs2(t142);
						} else {
							let t145: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(184))));
							let t146: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(184))));
							let t147 = cat_w(lo(t145), lo(t146));
							let t148 = splat64(x0b as usize as u64) + t147;
							let t149 = cat_w(lo(t148), hi(t148));
							t139 = icf0024cbfeca44f8(l, lid0, t132, t149, x5);
						}
						let t150 = ceq_r(t138, t139);
						t133 = bsl_r(t132, t150, t133);
					}
					t124 = t124 & t133;
					if !any(&t124) { break; }
					let t151 = x5;
					x5 = x5 - t124;
				}
				x6 = 0u32;
				let mut t152 = live;
				loop {
					let mut t153 = splat(if x6 < 2u32 { u32::MAX } else { 0 });
					if (((x6) < (2u32))) {
						let t154 = ix_on(t152, t0);
						let t155 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t154, 184);
						t153 = clt_r(x5, t155);
					}
					t152 = t152 & t153;
					if !any(&t152) { break; }
					let mut t156 = Z2;
					let mut t157 = splat(if x6 == 1u32 { u32::MAX } else { 0 });
					if (((x6) == (1u32))) {
						let t158 = ix_on(t152, t0);
						let t159 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t158, 184);
						let t160 = splat(1u32);
						t157 = ceq_r(t159, t160);
					}
					let t161 = ix_on(t152, t6);
					let t162 = ld_u64((t3.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t161, 80);
					let t163 = ne64(t162, splat64(0u64));
					let t164 = t157 & t163;
					let t165 = ix_on(t152, t6);
					let t166 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t165, 80);
					let t167 = cne_r(t166, t16);
					let t168 = t164 & t167;
					let t169 = t152 & t168;
					if any(&t169) {
						let t170 = ix_on(t169, t6);
						let t171 = ld_u64((t3.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t170, 80);
						let t172: R<2>;
						let t173 = bits(&t169);
						if t173.count_ones() <= 2 {
							let mut t174 = [0u32; 8];
							let mut t175 = t173;
							while t175 != 0 {
								let j = t175.trailing_zeros() as usize;
								t175 &= t175 - 1;
								let t176 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(184)), 0u32);
								t174[j] = t176;
							}
							t172 = regs2(t174);
						} else {
							let t177: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(184))));
							let t178: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(184))));
							let t179 = cat_w(lo(t177), lo(t178));
							let t180 = splat64(x0b as usize as u64) + t179;
							let t181 = cat_w(lo(t180), hi(t180));
							t172 = icf0024cbfeca44f8(l, lid0, t169, t181, t25);
						}
						let t182: R<4>;
						let t183 = bits(&t169);
						if t183.count_ones() <= 2 {
							let t184 = words4(t171);
							let t185 = words2(t172);
							let mut t186 = [0u32; 16];
							let mut t187 = t183;
							while t187 != 0 {
								let j = t187.trailing_zeros() as usize;
								t187 &= t187 - 1;
								let t188 = i628b15295eef7236(l, lid0, splat(u32::MAX), ((t184[8 + j] as u64) << 32 | t184[j] as u64) as usize as *const u8, t185[j]);
								let t189: u64 = t188 as usize as u64;
								t186[j] = t189 as u32;
								t186[8 + j] = (t189 >> 32) as u32;
							}
							t182 = regs4(t186);
						} else {
							t182 = i36d67f34075042e9(l, lid0, t169, t171, t172);
						}
						x7 = t182;
						let t190 = addrs_w(x7, t169);
						let t191 = ne64(x7, splat64(0u64));
						let t192 = t169 & t191;
						if any(&t192) {
							let t193: R<4>;
							let t194 = bits(&t192);
							if t194.count_ones() <= 2 {
								let mut t195 = [0u32; 16];
								let mut t196 = t194;
								while t196 != 0 {
									let j = t196.trailing_zeros() as usize;
									t196 &= t196 - 1;
									let t197 = i78b4390185000550(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(184)), 0u32);
									let t198: u64 = t197 as u64;
									t195[j] = t198 as u32;
									t195[8 + j] = (t198 >> 32) as u32;
								}
								t193 = regs4(t195);
							} else {
								let t199: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(184))));
								let t200: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(184))));
								let t201 = cat_w(lo(t199), lo(t200));
								let t202 = splat64(x0b as usize as u64) + t201;
								let t203 = cat_w(lo(t202), hi(t202));
								t193 = i95408792bd69b80d(l, lid0, t192, t203, 0u32);
							}
							let t204 = i581794477f5ef7a3(l, lid0, t192, x7, t193);
							let t205 = ix_on(t192, t6);
							let t206 = ld_u32((t204.as_ptr() as *const u8) as *const u8, t205, 8);
							x8_0 = bsl_r(t192, t206, x8_0);
							let t207 = ix_on(t192, t6);
							let t208 = ld_u32((t204.as_ptr() as *const u8).wrapping_add(4) as *const u8, t207, 8);
							x8_4 = bsl_r(t192, t208, x8_4);
							let t209 = splat(5u32);
							let t210 = words2(t0);
							stj_u32(t192, t209, |j| (x0b.wrapping_add(148u64 as usize) as *mut u8).add(t210[j] as usize * 184));
							let t211 = x7 + splat64(136u64);
							let t212: [usize; 8] = core::array::from_fn(|j| t190[j].wrapping_add(136u64 as u64 as usize));
							let t213 = ix_on(t192, t6);
							let t214 = ld_u64((t3.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t213, 80);
							let t215 = t211 - t214;
							let t216: u64 = 1i64 as u64;
							let t217 = splat(t216 as u32);
							let t218 = splat((t216 >> 32) as u32);
							let (mut t219xl, mut t219xh, mut t219yl, mut t219yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
							vst1q_u32(t219xl.as_mut_ptr().add(0), t215[0]); vst1q_u32(t219xh.as_mut_ptr().add(0), t215[2]); vst1q_u32(t219yl.as_mut_ptr().add(0), t217[0]); vst1q_u32(t219yh.as_mut_ptr().add(0), t218[0]);
							vst1q_u32(t219xl.as_mut_ptr().add(4), t215[1]); vst1q_u32(t219xh.as_mut_ptr().add(4), t215[3]); vst1q_u32(t219yl.as_mut_ptr().add(4), t217[1]); vst1q_u32(t219yh.as_mut_ptr().add(4), t218[1]);
							for j in 0..8 { let q = (((t219xh[j] as u64) << 32 | t219xl[j] as u64) as i64).checked_div(((t219yh[j] as u64) << 32 | t219yl[j] as u64) as i64).unwrap_or(0) as u64; t219xl[j] = q as u32; t219xh[j] = (q >> 32) as u32; }
							let t220: R<2> = R([vld1q_u32(t219xl.as_ptr().add(0)), vld1q_u32(t219xl.as_ptr().add(4))]);
							let t221: R<2> = R([vld1q_u32(t219xh.as_ptr().add(0)), vld1q_u32(t219xh.as_ptr().add(4))]);
							let t222 = cat_w(t220, t221);
							let t223: R<2> = lo(t222);
							let t224 = words2(t0);
							stj_u32(t192, t223, |j| (x0b.wrapping_add(168u64 as usize) as *mut u8).add(t224[j] as usize * 184));
							let t225 = words2(t0);
							stj_u32(t192, x8_0, |j| (x0b.wrapping_add(156u64 as usize) as *mut u8).add(t225[j] as usize * 184));
							let t226 = words2(t0);
							stj_u32(t192, x8_4, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t226[j] as usize * 184));
							live = live & !t192;
						}
					}
					let t227: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t152[r], live[r]), t156[r])));
					if any(&t227) {
						x9 = 0u32;
						let t228: R<2>;
						let t229 = bits(&t227);
						if t229.count_ones() <= 2 {
							let mut t230 = [0u32; 8];
							let mut t231 = t229;
							while t231 != 0 {
								let j = t231.trailing_zeros() as usize;
								t231 &= t231 - 1;
								let t232: *const u8 = ((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
								let t233 = i8eb4362199b4fe16(l, lid0, splat(u32::MAX), t232);
								t230[j] = t233;
							}
							t228 = regs2(t230);
						} else {
							t228 = if0d8b5b59f0be40f(l, lid0, t227, t3.as_ptr() as *const u8, 0u32);
						}
						x10 = t228;
						let mut t234 = t227;
						loop {
							let t235 = splat(x9);
							let t236 = clt_r(t235, x10);
							t234 = t234 & t236;
							if !any(&t234) { break; }
							let mut t237 = Z2;
							let t238: R<4>;
							let t239 = bits(&t234);
							if t239.count_ones() <= 2 {
								let mut t240 = [0u32; 16];
								let mut t241 = t239;
								while t241 != 0 {
									let j = t241.trailing_zeros() as usize;
									t241 &= t241 - 1;
									let t242: *const u8 = ((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
									let t243 = ic74a0ba20f882411(l, lid0, splat(u32::MAX), t242, x9);
									let t244: u64 = t243 as usize as u64;
									t240[j] = t244 as u32;
									t240[8 + j] = (t244 >> 32) as u32;
								}
								t238 = regs4(t240);
							} else {
								t238 = ia40b53429d39a233(l, lid0, t234, t3.as_ptr() as *const u8, 0u32, x9);
							}
							x11 = t238;
							let t245 = addrs_w(x11, t234);
							let t246 = x11 + splat64(0u64);
							let t247: [usize; 8] = core::array::from_fn(|j| t245[j].wrapping_add(0u64 as u64 as usize));
							x12 = ldj_u32(|j| (t247[j] as *const u8) as *const u8);
							let t248 = x11 + splat64(4u64);
							let t249: [usize; 8] = core::array::from_fn(|j| t245[j].wrapping_add(4u64 as u64 as usize));
							x13 = ldj_u32(|j| (t249[j] as *const u8) as *const u8);
							let t250: R<2>;
							if ((x6) == (0u32)) {
								let t251 = ceq_r(x13, t16);
								let t252 = ix_on(t234, t0);
								let t253 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t252, 184);
								let t254 = cge_r(x12, t253);
								let t255 = t251 & t254;
								t250 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t255[r])));
							} else {
								let t256 = ceq_r(x13, t25);
								let t257 = ix_on(t234, t0);
								let t258 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t257, 184);
								let t259 = ceq_r(x12, t258);
								let t260 = t256 & t259;
								t250 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t260[r])));
							}
							x14 = tst_r(t250, t250);
							x15 = 0u32;
							let mut t261 = t234;
							loop {
								let t262 = ix_on(t261, t0);
								let t263 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t262, 184);
								let t264 = splat(x15);
								let t265 = clt_r(t264, t263);
								let t266 = t265 & x14;
								t261 = t261 & t266;
								if !any(&t261) { break; }
								let t267: R<2>;
								let t268 = bits(&t261);
								if t268.count_ones() <= 2 {
									let t269 = words4(x11);
									let mut t270 = [0u32; 8];
									let mut t271 = t268;
									while t271 != 0 {
										let j = t271.trailing_zeros() as usize;
										t271 &= t271 - 1;
										let t272 = i5420a553dc7525b2(l, lid0, splat(u32::MAX), ((t269[8 + j] as u64) << 32 | t269[j] as u64) as usize as *const u8, x15);
										t270[j] = t272;
									}
									t267 = regs2(t270);
								} else {
									t267 = ie75e9e4cef5c6720(l, lid0, t261, x11, x15);
								}
								let t273: R<2>;
								let t274 = bits(&t261);
								if t274.count_ones() <= 2 {
									let mut t275 = [0u32; 8];
									let mut t276 = t274;
									while t276 != 0 {
										let j = t276.trailing_zeros() as usize;
										t276 &= t276 - 1;
										let t277 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(184)), x15);
										t275[j] = t277;
									}
									t273 = regs2(t275);
								} else {
									let t278: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(184))));
									let t279: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(184))));
									let t280 = cat_w(lo(t278), lo(t279));
									let t281 = splat64(x0b as usize as u64) + t280;
									let t282 = cat_w(lo(t281), hi(t281));
									let t283 = splat(x15);
									t273 = icf0024cbfeca44f8(l, lid0, t261, t282, t283);
								}
								let t284 = ceq_r(t267, t273);
								x14 = bsl_r(t261, t284, x14);
								let t285 = t261 & live;
								let t286 = x15;
								x15 = x15.wrapping_add(1u32);
							}
							let t287 = !x14;
							let t288 = t234 & t287;
							if any(&t288) {
								t237 = t237 | t288;
							}
							let t289: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t234[r], live[r]), t237[r])));
							if any(&t289) {
								if ((x6) == (0u32)) {
									let t290 = splat(4u32);
									let t291 = words2(t0);
									stj_u32(t289, t290, |j| (x0b.wrapping_add(148u64 as usize) as *mut u8).add(t291[j] as usize * 184));
									let t292: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(184))));
									let t293: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(184))));
									let t294 = cat_w(lo(t292), lo(t293));
									let t295 = splat64(x0b as usize as u64) + t294;
									let t296 = cat_w(lo(t295), hi(t295));
									ida57a639e58a41fc(l, lid0, t289, t296, x11);
									live = live & !t289;
								}
								let t297: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t289[r], live[r]), t237[r])));
								if any(&t297) {
									x16 = splat64(2611923443488327891u64);
									x17 = 0u32;
									let mut t298 = t297;
									loop {
										let t299 = ix_on(t298, t0);
										let t300 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t299, 184);
										let t301 = splat(x17);
										let t302 = clt_r(t301, t300);
										t298 = t298 & t302;
										if !any(&t298) { break; }
										let t303 = ix_on(t298, t6);
										let t304 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t303, 80);
										let t305: R<4>;
										let t306 = bits(&t298);
										if t306.count_ones() <= 2 {
											let mut t307 = [0u32; 16];
											let mut t308 = t306;
											while t308 != 0 {
												let j = t308.trailing_zeros() as usize;
												t308 &= t308 - 1;
												let t309 = i78b4390185000550(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(184)), x17);
												let t310: u64 = t309 as u64;
												t307[j] = t310 as u32;
												t307[8 + j] = (t310 >> 32) as u32;
											}
											t305 = regs4(t307);
										} else {
											let t311: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(184))));
											let t312: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(184))));
											let t313 = cat_w(lo(t311), lo(t312));
											let t314 = splat64(x0b as usize as u64) + t313;
											let t315 = cat_w(lo(t314), hi(t314));
											t305 = i95408792bd69b80d(l, lid0, t298, t315, x17);
										}
										let t316: R<4>;
										let t317 = bits(&t298);
										if t317.count_ones() <= 2 {
											let t318 = words4(t304);
											let t319 = words4(x16);
											let t320 = words4(t305);
											let mut t321 = [0u32; 16];
											let mut t322 = t317;
											while t322 != 0 {
												let j = t322.trailing_zeros() as usize;
												t322 &= t322 - 1;
												let t323 = i643aab572f1ef094(l, lid0, splat(u32::MAX), ((t318[8 + j] as u64) << 32 | t318[j] as u64) as usize as *const u8, 0u32, (t319[8 + j] as u64) << 32 | t319[j] as u64, (t320[8 + j] as u64) << 32 | t320[j] as u64);
												let t324: u64 = t323;
												t321[j] = t324 as u32;
												t321[8 + j] = (t324 >> 32) as u32;
											}
											t316 = regs4(t321);
										} else {
											t316 = icc0936314fd6ce59(l, lid0, t298, t304, 0u32, x16, t305);
										}
										x16 = bsl_w(t298, t316, x16);
										let t325 = t298 & live;
										let t326 = x17;
										x17 = x17.wrapping_add(1u32);
									}
									let t327 = ix_on(t297, t6);
									let t328 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t327, 80);
									let t329: R<4>;
									let t330 = bits(&t297);
									if t330.count_ones() <= 2 {
										let t331 = words4(t328);
										let t332 = words4(x16);
										let mut t333 = [0u32; 16];
										let mut t334 = t330;
										while t334 != 0 {
											let j = t334.trailing_zeros() as usize;
											t334 &= t334 - 1;
											let t335 = i3e811829acc2f529(l, lid0, splat(u32::MAX), ((t331[8 + j] as u64) << 32 | t331[j] as u64) as usize as *const u8, 0u32, x9, (t332[8 + j] as u64) << 32 | t332[j] as u64);
											let t336: u64 = t335;
											t333[j] = t336 as u32;
											t333[8 + j] = (t336 >> 32) as u32;
										}
										t329 = regs4(t333);
									} else {
										t329 = i121ee0d20bc50bf1(l, lid0, t297, t328, 0u32, x9, x16);
									}
									x18 = t329;
									let t337 = splat(1u32);
									let t338 = words2(t0);
									stj_u32(t297, t337, |j| (x0b.wrapping_add(148u64 as usize) as *mut u8).add(t338[j] as usize * 184));
									let t339 = splat(x9);
									let t340 = words2(t0);
									stj_u32(t297, t339, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t340[j] as usize * 184));
									let t341 = shr64(x18, 32u64 as u32);
									let t342: R<2> = lo(t341);
									let t343 = words2(t0);
									stj_u32(t297, t342, |j| (x0b.wrapping_add(156u64 as usize) as *mut u8).add(t343[j] as usize * 184));
									let t344 = ix_on(t297, t0);
									let t345 = ld_u32(x0b.wrapping_add(156u64 as usize) as *const u8, t344, 184);
									let t346: R<2> = lo(x18);
									let t347 = t345 + t346;
									let t348 = words2(t0);
									stj_u32(t297, t347, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t348[j] as usize * 184));
									live = live & !t297;
								}
							}
							let t349 = t234 & live;
							let t350 = x9;
							x9 = x9.wrapping_add(1u32);
							t234 = t234 & live;
						}
					}
					let t351 = t152 & live;
					let t352 = x6;
					x6 = x6.wrapping_add(1u32);
					t152 = t152 & live;
				}
				if any(&live) {
					let t353 = ceq_r(x5, t25);
					let t354 = live & t353;
					{
						live = live & !t354;
					}
					if any(&live) {
						let t355 = ix_on(live, t6);
						x19 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t355, 80);
						let t356 = ix_on(live, t6);
						x20 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t356, 80);
						let mut t357 = live;
						loop {
							let t358 = clt_r(x19, x20);
							t357 = t357 & t358;
							if !any(&t357) { break; }
							let t359 = x19 + x20;
							x21 = R(core::array::from_fn(|r| vshlq_u32(t359[r], vdupq_n_s32(-1))));
							let t360: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(184))));
							let t361: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(184))));
							let t362 = cat_w(lo(t360), lo(t361));
							let t363 = splat64(x0b as usize as u64) + t362;
							let t364 = cat_w(lo(t363), hi(t363));
							let t365 = i127c1a5a88677cf8(l, lid0, t357, t364, t3.as_ptr() as *const u8, 0u32, x21, x5);
							let t366 = splat(0i32 as u32);
							let t367: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(t365[r]), vreinterpretq_s32_u32(t366[r]))));
							let t368 = t357 & t367;
							{
								let t369 = splat(1u32);
								let t370 = x21 + t369;
								x19 = bsl_r(t368, t370, x19);
							}
							let t371 = t357 & !t367;
							{
								x20 = bsl_r(t371, x21, x20);
							}
						}
						let t372 = words2(t0);
						stj_u32(live, t25, |j| (x0b.wrapping_add(148u64 as usize) as *mut u8).add(t372[j] as usize * 184));
						let t373 = words2(t0);
						stj_u32(live, x5, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t373[j] as usize * 184));
						let t374 = words2(t0);
						stj_u32(live, x19, |j| (x0b.wrapping_add(156u64 as usize) as *mut u8).add(t374[j] as usize * 184));
					}
				}
			}
		}
	}
}

/// `refuse`.
#[inline]
pub(super) unsafe fn i146bee5e3689b34e(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: u32) {
	let mut live = k;
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 64);
	let t3 = t2 + splat64(8u64);
	let t4 = Z2;
	let t5 = splat(x1);
	let t6 = i141511a9b46e88c6(l, lid0, live, t3, t4, t5);
}

