//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `docs_of_docs_of_inner`.
pub(super) unsafe fn i9b650d01c33a7a94(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x25: [R<2>; 3] = [Z2; 3];
	let mut x26: [R<2>; 3] = [Z2; 3];
	let mut x27: [R<2>; 3] = [Z2; 3];
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x31: u32 = 0;
	let mut x15_0: u64 = 0;
	let mut x15_8: u32 = 0;
	let mut x15_12: u32 = 0;
	let mut x15_16: u32 = 0;
	let mut x15_20: u32 = 0;
	let [mut x19, mut x28, mut x29, mut x32, mut x30_0, mut x30_4] = [Z2; 6];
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
	x15_0 = (arg2 as *const u64).read_unaligned();
	x15_8 = (arg2.wrapping_add(8) as *const u32).read_unaligned();
	x15_12 = (arg2.wrapping_add(12) as *const u32).read_unaligned();
	x15_16 = (arg2.wrapping_add(16) as *const u32).read_unaligned();
	x15_20 = (arg2.wrapping_add(20) as *const u32).read_unaligned();
	x16 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = x15_0 as u32;
	let t15 = Z2;
	x19 = t15;
	x20 = ib982d6185cf64269(l, lid0, splat(u32::MAX), x16);
	x21 = 4294967295u32;
	x22 = 0u32;
	x23 = 0u32;
	loop {
		if !(x23 < x20) { break; }
		x24 = x9.wrapping_add(x23);
		let t16 = iota(x24);
		let t17 = splat(x20);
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
					let t24 = i529b6981f76f2f69(l, lid0, splat(u32::MAX), x16, x24.wrapping_add(j as u32));
					t22[j] = t24 as u32;
				}
				t20 = regs2(t22);
			} else {
				let t25 = splat64(x16 as usize as u64);
				t20 = i3a9a1e2bf6fa96be(l, lid0, t18, t25, t16);
			}
			let t26 = splat(0i32 as u32);
			let t27: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(t20[r]), vreinterpretq_s32_u32(t26[r]))));
			t19 = bsl_r(t18, t27, t19);
		}
		x28 = t19;
		x29 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		if any(&x28) {
			let t28 = ia624b58e9e2a6a1e(l, lid0, x28, arg0, x18, x16, t16, x15_12, &mut x25);
			x29 = bsl_r(x28, t28, x29);
			let t29 = ia624b58e9e2a6a1e(l, lid0, x28, arg0, x18, x16, t16, x15_16, &mut x26);
			let t30 = t29 & x29;
			x29 = bsl_r(x28, t30, x29);
			let t31 = ia624b58e9e2a6a1e(l, lid0, x28, arg0, x18, x16, t16, x15_20, &mut x27);
			let t32 = t31 & x29;
			x29 = bsl_r(x28, t32, x29);
		}
		let mut t33 = Z2;
		let t34 = !x29;
		{
			let t35 = splat(1u32);
			t33 = bsl_r(x29, t35, t33);
		}
		{
			t33 = bsl_r(t34, t15, t33);
		}
		let t36 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), t33, x9, x10, arg8);
		let t37 = iota(0u32);
		x30_0 = ld_u32((t36.as_ptr() as *const u8) as *const u8, t37, 8);
		x30_4 = ld_u32((t36.as_ptr() as *const u8).wrapping_add(4) as *const u8, t37, 8);
		let t38 = !x29;
		let t39 = x28 & t38;
		let mut t40 = Z2;
		let t41 = !t39;
		{
			t40 = bsl_r(t39, t16, t40);
		}
		{
			let t42 = splat(4294967295u32);
			t40 = bsl_r(t41, t42, t40);
		}
		x31 = i2e0b654f51d69200(l, lid0, splat(u32::MAX), t40, x9, x10, arg8);
		let t43: u32;
		if ((x31) < (x21)) {
			t43 = x31;
		} else {
			t43 = x21;
		}
		x21 = t43;
		let mut t44 = Z2;
		let t45 = !x29;
		{
			let t46: R<2> = R(core::array::from_fn(|r| vshlq_u32(x27[2][r], vdupq_n_s32(-3))));
			t44 = bsl_r(x29, t46, t44);
		}
		{
			t44 = bsl_r(t45, t15, t44);
		}
		let t47 = i095ce40603a4dd25(l, lid0, splat(u32::MAX), t44, x9, x10, arg8);
		x22 = x22.wrapping_add(t47);
		{
			x32 = x19 + x30_0;
			let t48: R<4>;
			let t49 = bits(&x29);
			if t49.count_ones() <= 2 {
				let mut t50 = [0u32; 16];
				let mut t51 = t49;
				while t51 != 0 {
					let j = t51.trailing_zeros() as usize;
					t51 &= t51 - 1;
					let t52 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), x16, x24.wrapping_add(j as u32), x15_8);
					let t53: u64 = t52 as u64;
					t50[j] = t53 as u32;
					t50[8 + j] = (t53 >> 32) as u32;
				}
				t48 = regs4(t50);
			} else {
				let t54 = splat64(x16 as usize as u64);
				let t55 = splat(x15_8);
				t48 = i1c5ec8f209decd30(l, lid0, x29, t54, t16, t55);
			}
			let t56 = splat(8u32);
			let t57 = t56 * x32;
			let t58 = t57 + t15;
			let t59 = t56 * t58;
			let t60 = splat(352u32);
			let t61 = t60 + t59;
			let t62 = words2(t61);
			stj_u64(x29, t48, |j| (x17 as *mut u8).add(t62[j] as usize * 1));
			let t63 = t56 * x32;
			let t64 = splat(1u32);
			let t65 = t63 + t64;
			let t66 = t56 * t65;
			let t67 = t60 + t66;
			let t68: R<2> = lo(x25[0]);
			let t69 = cat_w(t68, Z2);
			let t70 = words2(t67);
			stj_u64(x29, t69, |j| (x17 as *mut u8).add(t70[j] as usize * 1));
			let t71 = t56 * x32;
			let t72 = splat(2u32);
			let t73 = t71 + t72;
			let t74 = t56 * t73;
			let t75 = t60 + t74;
			let t76: R<2> = lo(x26[0]);
			let t77 = cat_w(t76, Z2);
			let t78 = words2(t75);
			stj_u64(x29, t77, |j| (x17 as *mut u8).add(t78[j] as usize * 1));
			let t79 = t56 * x32;
			let t80 = splat(3u32);
			let t81 = t79 + t80;
			let t82 = t56 * t81;
			let t83 = t60 + t82;
			let t84: R<2> = lo(x27[0]);
			let t85 = cat_w(t84, Z2);
			let t86 = words2(t83);
			stj_u64(x29, t85, |j| (x17 as *mut u8).add(t86[j] as usize * 1));
			let t87 = t56 * x32;
			let t88 = splat(4u32);
			let t89 = t87 + t88;
			let t90 = t56 * t89;
			let t91 = t60 + t90;
			let t92: R<2> = lo(x25[1]);
			let t93 = cat_w(t92, Z2);
			let t94 = words2(t91);
			stj_u64(x29, t93, |j| (x17 as *mut u8).add(t94[j] as usize * 1));
			let t95 = t56 * x32;
			let t96 = splat(5u32);
			let t97 = t95 + t96;
			let t98 = t56 * t97;
			let t99 = t60 + t98;
			let t100: R<2> = lo(x25[2]);
			let t101 = cat_w(t100, Z2);
			let t102 = words2(t99);
			stj_u64(x29, t101, |j| (x17 as *mut u8).add(t102[j] as usize * 1));
			let t103 = t56 * x32;
			let t104 = splat(6u32);
			let t105 = t103 + t104;
			let t106 = t56 * t105;
			let t107 = t60 + t106;
			let t108: R<2> = lo(x26[1]);
			let t109 = cat_w(t108, Z2);
			let t110 = words2(t107);
			stj_u64(x29, t109, |j| (x17 as *mut u8).add(t110[j] as usize * 1));
			let t111 = t56 * x32;
			let t112 = splat(7u32);
			let t113 = t111 + t112;
			let t114 = t56 * t113;
			let t115 = t60 + t114;
			let t116: R<2> = lo(x26[2]);
			let t117 = cat_w(t116, Z2);
			let t118 = words2(t115);
			stj_u64(x29, t117, |j| (x17 as *mut u8).add(t118[j] as usize * 1));
		}
		x19 = x19 + x30_4;
		x23 = x23.wrapping_add(x10);
	}
	i33c4e8cd5e2c45f5(l, lid0, splat(u32::MAX));
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
		return;
	} else {
		let t119 = iota(x9);
		let t120 = cne_r(t119, t15);
		let t121 = live & t120;
		{
			live = live & !t121;
		}
		if any(&live) {
			let t122: R<4>;
			if ((x21) != (4294967295u32)) {
				let t123: R<4>;
				let t124 = bits(&live);
				let mut t125 = [0u32; 16];
				let mut t126 = t124;
				while t126 != 0 {
					let j = t126.trailing_zeros() as usize;
					t126 &= t126 - 1;
					let t127 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), x16, x21, x15_8);
					let t128: u64 = t127 as u64;
					t125[j] = t128 as u32;
					t125[8 + j] = (t128 >> 32) as u32;
				}
				t123 = regs4(t125);
				t122 = t123;
			} else {
				t122 = splat64((9223372036854775808u64 as i64) as u64);
			}
			let t129 = words4(t122);
			let t130 = bits(&live);
			if t130 != 0 { let j = 31 - t130.leading_zeros() as usize; (x17.wrapping_add(336usize) as *mut i64).write_unaligned(((t129[8 + j] as u64) << 32 | t129[j] as u64) as i64); }
			let t131 = bits(&live);
			let t132 = words2(x19);
			let mut t133 = t131;
			while t133 != 0 {
				let j = t133.trailing_zeros() as usize;
				t133 &= t133 - 1;
				ie0bf86c1849e04e2(l, lid0, x17, t132[j]);
			}
			(x17.wrapping_add(344usize) as *mut u64).write_unaligned(x22 as u64);
			let t134 = splat(64u32);
			let t135 = t134 * x19;
			let t136 = splat(32u32);
			let t137 = t136 + t135;
			let t138 = bits(&live);
			if t138 != 0 {
			    let j = 31 - t138.leading_zeros() as usize;
			    (arg5.wrapping_add(94u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t137)[j]);
			}
		}
	}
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

/// `wv_rfits`.
pub(super) unsafe fn i9bb4786d1374a36a(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<4>, x3: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = iota(x0i);
		let t2 = ix_on(t0, t1);
		let t3 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t2, 88);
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
		let t11 = splat(x4);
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
				let t18 = i810d499c41928af9(l, lid0, splat(u32::MAX), t15[j], x4);
				t16[j] = t18;
			}
			t13 = regs2(t16);
		} else {
			let t19 = splat(x4);
			t13 = ia1359a0fdae0f49b(l, lid0, t0, x1, t19);
		}
		x5 = t13;
		let t20 = ix_on(t0, t1);
		let t21 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t20, 88);
		let t22: R<2> = lo(x5);
		let t23 = t21 + cat_w(t22, Z2);
		let t24 = lda_u32(t23, t0);
		let t25 = splat(3u32);
		let t26 = ceq_r(t24, t25);
		let t27 = t0 & t26;
		if any(&t27) {
			let t28: R<4>;
			let t29 = bits(&t27);
			if t29.count_ones() <= 2 {
				let t30 = words4(x2);
				let t31 = words2(x3);
				let mut t32 = [0u32; 16];
				let mut t33 = t29;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					let t34 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t30[8 + j] as u64) << 32 | t30[j] as u64) as usize as *const u8, t31[j], x4);
					let t35: u64 = t34 as u64;
					t32[j] = t35 as u32;
					t32[8 + j] = (t35 >> 32) as u32;
				}
				t28 = regs4(t32);
			} else {
				let t36 = splat(x4);
				t28 = i1c5ec8f209decd30(l, lid0, t27, x2, x3, t36);
			}
			let t37 = ix_on(t27, t1);
			let t38 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t37, 88);
			let t39 = splat(4u32);
			let t40 = x5 + t39;
			let t41: R<2> = lo(t40);
			let t42 = t38 + cat_w(t41, Z2);
			let t43 = lda_u32(t42, t27);
			let t44: R<2> = R(core::array::from_fn(|r| vshlq_u32(t43[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
			let t45 = splat(255u32);
			let t46 = t44 & t45;
			let t47: R<4>;
			let t48 = bits(&t27);
			if t48.count_ones() <= 2 {
				let t49 = words4(x2);
				let t50 = words2(x3);
				let t51 = words2(t46);
				let mut t52 = [0u32; 16];
				let mut t53 = t48;
				while t53 != 0 {
					let j = t53.trailing_zeros() as usize;
					t53 &= t53 - 1;
					let t54 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t49[8 + j] as u64) << 32 | t49[j] as u64) as usize as *const u8, t50[j], t51[j]);
					let t55: u64 = t54 as u64;
					t52[j] = t55 as u32;
					t52[8 + j] = (t55 >> 32) as u32;
				}
				t47 = regs4(t52);
			} else {
				t47 = i1c5ec8f209decd30(l, lid0, t27, x2, x3, t46);
			}
			let t56 = ne64(t28, t47);
			let t57 = t27 & t56;
			{
				let t58 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t57, t58, res);
				live = live & !t57;
			}
		}
		let t59 = t0 & !t26;
		if any(&t59) {
			let t60 = ix_on(t59, t1);
			let t61 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t60, 88);
			let t62: R<2>;
			let t63 = bits(&t59);
			if t63.count_ones() <= 2 {
				let t64 = words4(t61);
				let t65 = words2(x5);
				let mut t66 = [0u32; 8];
				let mut t67 = t63;
				while t67 != 0 {
					let j = t67.trailing_zeros() as usize;
					t67 &= t67 - 1;
					let t68 = ib45829c242896b34(l, lid0, splat(u32::MAX), ((t64[8 + j] as u64) << 32 | t64[j] as u64) as usize as *const u8, t65[j]);
					t66[j] = if t68 { u32::MAX } else { 0 };
				}
				t62 = regs2(t66);
			} else {
				t62 = i6fc59f1b4ef46230(l, lid0, t59, t61, x5);
			}
			let t69 = t59 & t62;
			let mut t70: R<2> = t62;
			if any(&t69) {
				let t71: R<4>;
				let t72 = bits(&t69);
				if t72.count_ones() <= 2 {
					let t73 = words4(x2);
					let t74 = words2(x3);
					let mut t75 = [0u32; 16];
					let mut t76 = t72;
					while t76 != 0 {
						let j = t76.trailing_zeros() as usize;
						t76 &= t76 - 1;
						let t77 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t73[8 + j] as u64) << 32 | t73[j] as u64) as usize as *const u8, t74[j], x4);
						let t78: u64 = t77 as u64;
						t75[j] = t78 as u32;
						t75[8 + j] = (t78 >> 32) as u32;
					}
					t71 = regs4(t75);
				} else {
					let t79 = splat(x4);
					t71 = i1c5ec8f209decd30(l, lid0, t69, x2, x3, t79);
				}
				let t80 = ic1a111d6b43f154c(l, lid0, t69, x0b, x0i, x5);
				let t81 = ne64(t71, t80);
				t70 = bsl_r(t69, t81, t70);
			}
			let t82 = t59 & t70;
			{
				let t83 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t82, t83, res);
				live = live & !t82;
			}
		}
		let t84 = t0 & live;
		let t85 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t86 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t86, res);
		live = live & !live;
	}
	res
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

/// `wave_head_size_items_inner`.
pub(super) unsafe fn i9c2584211fc65f8b(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i2235be93eb46b82f(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i2235be93eb46b82f(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `col_val`.
#[inline]
pub(super) unsafe fn i9c44fd97a340ad79(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> i64 {
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	res = (((x0.wrapping_add((x1.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned() as u64) | ((x0.wrapping_add((x1.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl(32u64 as u32)) as i64;
	return res;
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

/// `desc_row`.
pub(super) unsafe fn i9cbdf4098a24124e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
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
				let t8 = words4(x3);
				let mut x3_j: *const u8 = ((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8;
				let t9 = words2(x4);
				let mut x4_j: u32 = t9[j];
				let t10 = words2(x5);
				let mut x5_j: u32 = t10[j];
				let t11 = words2(x6);
				let mut x6_j: u32 = t11[j];
				loop {
					if !(x4_j < x5_j) { break; }
					x6_j = x4_j.wrapping_add(x5_j).checked_div(2u32).unwrap_or(0);
					if (((x3_j.wrapping_add((((x6_j) as u64)).wrapping_mul(32u64) as usize) as *const u32).read_unaligned()) < (x1_j)) {
						x4_j = x6_j.wrapping_add(1u32);
					} else {
						x5_j = x6_j;
					}
				}
				let mut t12 = words2(x4);
				t12[j] = x4_j as u32;
				x4 = regs2(t12);
				let mut t13 = words2(x5);
				t13[j] = x5_j as u32;
				x5 = regs2(t13);
				let mut t14 = words2(x6);
				t14[j] = x6_j as u32;
				x6 = regs2(t14);
			}
			break;
		}
		let t15 = clt_r(x4, x5);
		t4 = t4 & t15;
		if !any(&t4) { break; }
		let t16 = x4 + x5;
		x6 = R(core::array::from_fn(|r| vshlq_u32(t16[r], vdupq_n_s32(-1))));
		let t17: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(x6[r])));
		let t18: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(x6[r])));
		let t19 = cat_w(t17, t18);
		let t20 = x3 + t19;
		let t21 = lda_u32(t20, t4);
		let t22 = clt_r(t21, x1);
		let t23 = t4 & t22;
		{
			let t24 = splat(1u32);
			let t25 = x6 + t24;
			x4 = bsl_r(t23, t25, x4);
		}
		let t26 = t4 & !t22;
		{
			x5 = bsl_r(t26, x6, x5);
		}
	}
	let t27 = clt_r(x4, x2);
	let t28: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(x4[r])));
	let t29: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(x4[r])));
	let t30 = cat_w(t28, t29);
	let t31 = x3 + t30;
	let t32 = lda_u32(t31, live);
	let t33 = ceq_r(t32, x1);
	let t34 = t27 & t33;
	let mut t35 = Z4;
	let t36 = live & t34;
	let t37 = live & !t34;
	{
		let t38: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(x4[r])));
		let t39: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(x4[r])));
		let t40 = cat_w(t38, t39);
		let t41 = x3 + t40;
		t35 = bsl_w(t36, t41, t35);
	}
	{
		let t42 = splat64(0u64);
		t35 = bsl_w(t37, t42, t35);
	}
	res = t35;
	return res;
}

/// `wave_gate_pick_inner`.
pub(super) unsafe fn i9ccdcb5e0ee195f3(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: *const u8 = core::ptr::null();
	let mut x13 = Z2;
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
		let t12 = i3155d5f1660c1e67(l, lid0, live, arg1, t11, 0u64 as u64 as usize as *const u8, 2u32, (arg2.wrapping_add(4usize) as *const u32).read_unaligned(), (arg2 as *const u32).read_unaligned());
		let t13 = i5652e55e6369bad7(l, lid0, live, t12.as_ptr(), t0);
		let t14 = !t13;
		let t15 = live & t14;
		{
			live = live & !t15;
		}
		if any(&live) {
			x12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x13 = i10f8f4ce6b9f29da(l, lid0, live, x12.wrapping_add(320usize), 1u32);
			let t16 = splat(4u32);
			let t17 = t16 * x13;
			let t18 = splat(384u32);
			let t19 = t18 + t17;
			let t20 = words2(t19);
			stj_u32(live, t0, |j| (x12 as *mut u8).add(t20[j] as usize * 1));
		}
	}
}

/// `consolidate_encplan_inner`.
pub(super) unsafe fn i9d0a9c0ad6e826a0(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = i967e50dd4d3dab34(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = i8011cc25480912c7(l, lid0, live, t12, (t11.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t15 = i5530df9743aa1ba0(l, lid0, live, t13.as_ptr());
		let t16 = i2fe4c665d2f99699(l, lid0, live, t14, t11.as_ptr(), t15);
		let t17 = id03fd9658afb3eef(l, lid0, live, t11.as_ptr(), t13.as_ptr(), x13, t16.as_ptr());
		i6d06b8ac7c86b3e6(l, lid0, live, t17.as_ptr(), x13, arg5);
	}
}

/// `wave_seed_seed_inner`.
pub(super) unsafe fn i9d1b4a7519dd62be(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: *const u8 = core::ptr::null();
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let [mut x16, mut x17, mut x18, mut x19] = [Z2; 4];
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
		x12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x14 = (arg2.wrapping_add(8usize) as *const u32).read_unaligned();
		x15 = if736152a29a6eb13(l, lid0, live, x13);
		let t11 = splat64(x13 as usize as u64);
		let t12 = Z2;
		x16 = i3440cf059c1b5924(l, lid0, live, t11, t0, t12);
		x18 = t12;
		x19 = t12;
		if ((x14) == (0u32)) {
			x20 = (x11.wrapping_add(500usize) as *const u32).read_unaligned();
			let t13 = splat(x20);
			let mut t14x = [0u32; 8];
			let mut t14y = [0u32; 8];
			for r in 0..2 { vst1q_u32(t14x.as_mut_ptr().add(4 * r), t0[r]); vst1q_u32(t14y.as_mut_ptr().add(4 * r), t13[r]); }
			for j in 0..8 { t14x[j] = (t14x[j] as u32).checked_rem(t14y[j] as u32).unwrap_or(0) as u32; }
			let t15: R<2> = R([vld1q_u32(t14x.as_ptr().add(0)), vld1q_u32(t14x.as_ptr().add(4))]);
			x17 = i44c9d32aa4862b75(l, lid0, live, x11, 500u32, t15);
			let t16 = splat(x20);
			let mut t17x = [0u32; 8];
			let mut t17y = [0u32; 8];
			for r in 0..2 { vst1q_u32(t17x.as_mut_ptr().add(4 * r), t0[r]); vst1q_u32(t17y.as_mut_ptr().add(4 * r), t16[r]); }
			for j in 0..8 { t17x[j] = (t17x[j] as u32).checked_div(t17y[j] as u32).unwrap_or(0) as u32; }
			x18 = R([vld1q_u32(t17x.as_ptr().add(0)), vld1q_u32(t17x.as_ptr().add(4))]);
		} else {
			if ((x14) == (1u32)) {
				x17 = i44c9d32aa4862b75(l, lid0, live, x11, 512u32, t0);
			} else {
				if ((x14) == (2u32)) {
					let t18 = i40aaead3a3d64864(l, lid0, live, x11, x12);
					let t19 = iota(x10.wrapping_add(t18));
					x17 = i44c9d32aa4862b75(l, lid0, live, x11, 520u32, t19);
				} else {
					x21 = (x11.wrapping_add(528usize) as *const u32).read_unaligned();
					let t20 = splat(x21);
					let mut t21x = [0u32; 8];
					let mut t21y = [0u32; 8];
					for r in 0..2 { vst1q_u32(t21x.as_mut_ptr().add(4 * r), t0[r]); vst1q_u32(t21y.as_mut_ptr().add(4 * r), t20[r]); }
					for j in 0..8 { t21x[j] = (t21x[j] as u32).checked_rem(t21y[j] as u32).unwrap_or(0) as u32; }
					let t22: R<2> = R([vld1q_u32(t21x.as_ptr().add(0)), vld1q_u32(t21x.as_ptr().add(4))]);
					x17 = i44c9d32aa4862b75(l, lid0, live, x11, 528u32, t22);
					let t23: R<2>;
					if (((x12.wrapping_add(352usize) as *const u32).read_unaligned()) != (0u32)) {
						let t24 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						let t25 = splat(x21);
						let mut t26x = [0u32; 8];
						let mut t26y = [0u32; 8];
						for r in 0..2 { vst1q_u32(t26x.as_mut_ptr().add(4 * r), t0[r]); vst1q_u32(t26y.as_mut_ptr().add(4 * r), t25[r]); }
						for j in 0..8 { t26x[j] = (t26x[j] as u32).checked_div(t26y[j] as u32).unwrap_or(0) as u32; }
						let t27: R<2> = R([vld1q_u32(t26x.as_ptr().add(0)), vld1q_u32(t26x.as_ptr().add(4))]);
						let t28 = splat(4u32);
						let t29 = t28 * t27;
						let t30 = splat(384u32);
						let t31 = t30 + t29;
						let t32 = ix_on(live, t31);
						t23 = ld_u32(t24 as *const u8, t32, 1);
					} else {
						let t33 = splat(x21);
						let mut t34x = [0u32; 8];
						let mut t34y = [0u32; 8];
						for r in 0..2 { vst1q_u32(t34x.as_mut_ptr().add(4 * r), t0[r]); vst1q_u32(t34y.as_mut_ptr().add(4 * r), t33[r]); }
						for j in 0..8 { t34x[j] = (t34x[j] as u32).checked_div(t34y[j] as u32).unwrap_or(0) as u32; }
						t23 = R([vld1q_u32(t34x.as_ptr().add(0)), vld1q_u32(t34x.as_ptr().add(4))]);
					}
					x18 = t23;
					let t35 = splat(8u32);
					let t36 = t35 * x18;
					let t37 = splat(1u32);
					let t38 = t36 + t37;
					let t39 = splat(4u32);
					let t40 = t39 * t38;
					let t41 = splat(448u32);
					let t42 = t41 + t40;
					let t43 = ix_on(live, t42);
					x19 = ld_u32(x12 as *const u8, t43, 1);
				}
			}
		}
		x22 = 0u32;
		loop {
			if !(x22 < x15) { break; }
			let t44 = splat(4u32.wrapping_mul(x22));
			let t45 = x16 + t44;
			let t46 = words2(t45);
			stj_u32(live, t12, |j| (x13 as *mut u8).add(t46[j] as usize * 1));
			let t47 = x22;
			x22 = x22.wrapping_add(1u32);
		}
		let t48 = x16 + t12;
		let t49 = words2(t48);
		stj_u32(live, x17, |j| (x13 as *mut u8).add(t49[j] as usize * 1));
		let t50 = splat(4u32);
		let t51 = x16 + t50;
		let t52 = words2(t51);
		stj_u32(live, x18, |j| (x13 as *mut u8).add(t52[j] as usize * 1));
		let t53 = splat(8u32);
		let t54 = x16 + t53;
		let t55 = splat(1u32);
		let t56 = words2(t54);
		stj_u32(live, t55, |j| (x13 as *mut u8).add(t56[j] as usize * 1));
		if ((x15) > (4u32)) {
			let t57 = splat(16u32);
			let t58 = x16 + t57;
			let t59 = words2(t58);
			stj_u32(live, x19, |j| (x13 as *mut u8).add(t59[j] as usize * 1));
		}
	}
}

/// `i128_min`.
#[inline]
pub(super) unsafe fn i9d36d878d8d1dbaf(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> [[u8; 16]; 8] {
	let mut live = k;
	let mut res: [[u8; 16]; 8] = [[0u8; 16]; 8];
	let t0 = i4a8d0c90f1d71eb9(l, lid0, live, x1b, x1i, x0b, x0i);
	let t1 = i9725f55a1aebd758(l, lid0, live, t0, x1b, x1i, x0b, x0i);
	for j in 0..8 { { res[j] = (((t1.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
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

/// `probe_id`.
#[inline]
pub(super) unsafe fn i9d92004fb9cc832b(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = ((x0.wrapping_add(16usize) as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(168usize) as *const u32).read_unaligned().wrapping_add(4u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `rec_a`.
pub(super) unsafe fn i9dc3d0eee19dc4fc(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t1, 184);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(88u64 as usize) as *const u8, t3, 184);
	let t5 = x1 * t4;
	let t6 = t5 + x2;
	let t7 = splat(6u32);
	let t8 = t6 * t7;
	let t9 = t8 + x3;
	let t10 = splat(64u32);
	let t11 = t9 * t10;
	res = t2 + t11;
	return res;
}

/// `wv_live`.
pub(super) unsafe fn i9e0220ddaa4b81a1(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<2> {
	let mut x4 = [[0u8; 24]; 8];
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(1u32);
	let t1 = cle_r(x1, t0);
	let t2 = live & t1;
	{
		let t3 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4 = splat(2u32);
		let t5 = ceq_r(x1, t4);
		let t6 = live & t5;
		if any(&t6) {
			let t7: R<2>;
			let t8 = bits(&t6);
			if t8.count_ones() <= 2 {
				let t9 = words4(x0);
				let t10 = words2(x2);
				let mut t11 = [0u32; 8];
				let mut t12 = t8;
				while t12 != 0 {
					let j = t12.trailing_zeros() as usize;
					t12 &= t12 - 1;
					let t13 = i3c2be5ec5c907793(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j]);
					t11[j] = vgetq_lane_u32::<0>(t13[0]);
				}
				t7 = regs2(t11);
			} else {
				t7 = i13b170812632ec14(l, lid0, t6, x0, x2);
			}
			let t14 = Z2;
			let t15 = cne_r(t7, t14);
			let t16 = t6 & t15;
			let mut t17: R<2> = t15;
			if any(&t16) {
				let t18: R<2>;
				let t19 = bits(&t16);
				if t19.count_ones() <= 2 {
					let t20 = words4(x0);
					let t21 = words2(x2);
					let mut t22 = [0u32; 8];
					let mut t23 = t19;
					while t23 != 0 {
						let j = t23.trailing_zeros() as usize;
						t23 &= t23 - 1;
						let t24 = iee7b516e4ee9501a(l, lid0, splat(u32::MAX), ((t20[8 + j] as u64) << 32 | t20[j] as u64) as usize as *const u8, t21[j]);
						t22[j] = vgetq_lane_u32::<0>(t24[0]);
					}
					t18 = regs2(t22);
				} else {
					t18 = i623436407e2e9fea(l, lid0, t16, x0, x2);
				}
				let t25 = splat(4294967295u32);
				let t26 = cne_r(t18, t25);
				t17 = bsl_r(t16, t26, t17);
			}
			res = bsl_r(t6, t17, res);
			live = live & !t6;
		}
		if any(&live) {
			let t27 = splat(3u32);
			let t28 = ceq_r(x1, t27);
			let t29 = live & t28;
			if any(&t29) {
				let t30: R<2>;
				let t31 = bits(&t29);
				if t31.count_ones() <= 2 {
					let t32 = words4(x0);
					let t33 = words2(x2);
					let mut t34 = [0u32; 8];
					let mut t35 = t31;
					while t35 != 0 {
						let j = t35.trailing_zeros() as usize;
						t35 &= t35 - 1;
						let t36 = i634a554b1170625f(l, lid0, splat(u32::MAX), ((t32[8 + j] as u64) << 32 | t32[j] as u64) as usize as *const u8, t33[j]);
						t34[j] = vgetq_lane_u32::<0>(t36[0]);
					}
					t30 = regs2(t34);
				} else {
					t30 = i221d7c11e4a5eef4(l, lid0, t29, x0, x2);
				}
				let t37 = t29 & t30;
				let mut t38: R<2> = t30;
				if any(&t37) {
					let t39: R<2>;
					let t40 = bits(&t37);
					if t40.count_ones() <= 2 {
						let t41 = words4(x0);
						let t42 = words2(x2);
						let mut t43 = [0u32; 8];
						let mut t44 = t40;
						while t44 != 0 {
							let j = t44.trailing_zeros() as usize;
							t44 &= t44 - 1;
							let t45 = iee7b516e4ee9501a(l, lid0, splat(u32::MAX), ((t41[8 + j] as u64) << 32 | t41[j] as u64) as usize as *const u8, t42[j]);
							t43[j] = vgetq_lane_u32::<0>(t45[0]);
						}
						t39 = regs2(t43);
					} else {
						t39 = i623436407e2e9fea(l, lid0, t37, x0, x2);
					}
					let t46 = splat(4294967295u32);
					let t47 = cne_r(t39, t46);
					t38 = bsl_r(t37, t47, t38);
				}
				res = bsl_r(t29, t38, res);
				live = live & !t29;
			}
			if any(&live) {
				let t48 = splat(4u32);
				let t49 = ceq_r(x1, t48);
				let t50 = live & t49;
				if any(&t50) {
					let t51: R<2>;
					let t52 = bits(&t50);
					if t52.count_ones() <= 2 {
						let t53 = words4(x0);
						let t54 = words2(x2);
						let mut t55 = [0u32; 8];
						let mut t56 = t52;
						while t56 != 0 {
							let j = t56.trailing_zeros() as usize;
							t56 &= t56 - 1;
							let t57 = i70eaec09a0f80a70(l, lid0, splat(u32::MAX), ((t53[8 + j] as u64) << 32 | t53[j] as u64) as usize as *const u8, t54[j]);
							t55[j] = t57;
						}
						t51 = regs2(t55);
					} else {
						t51 = i39548da37fca9810(l, lid0, t50, x0, x2);
					}
					let t58 = Z2;
					let t59 = cne_r(t51, t58);
					res = bsl_r(t50, t59, res);
					live = live & !t50;
				}
				if any(&live) {
					let t60 = splat(5u32);
					let t61 = ceq_r(x1, t60);
					let t62 = live & t61;
					if any(&t62) {
						x3 = splat64(0i64 as u64);
						let t63 = i3f6a4dc3382e1806(l, lid0, t62, x0, x2, &mut x3);
						let t64 = t62 & !t63;
						let mut t65: R<2> = t63;
						if any(&t64) {
							let t66: R<2>;
							let t67 = bits(&t64);
							if t67.count_ones() <= 2 {
								let t68 = words4(x0);
								let t69 = words2(x2);
								let mut t70 = [0u32; 8];
								let mut t71 = t67;
								while t71 != 0 {
									let j = t71.trailing_zeros() as usize;
									t71 &= t71 - 1;
									let t72: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
									let t73 = id2acdcb17576ff47(l, lid0, ((t68[8 + j] as u64) << 32 | t68[j] as u64) as usize as *const u8, t69[j], t72);
									t70[j] = vgetq_lane_u32::<0>(t73[0]);
								}
								t66 = regs2(t70);
							} else {
								let t74 = iota(0u32);
								let t75: R<2> = R(core::array::from_fn(|r| vmulq_u32(t74[r], vdupq_n_u32(24))));
								let t76: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t74[r], vdupq_n_u32(24))));
								let t77 = cat_w(lo(t75), lo(t76));
								let t78 = splat64((x4.as_mut_ptr() as *const u8) as usize as u64) + t77;
								let t79 = cat_w(lo(t78), hi(t78));
								t66 = i64f7293091e2d68c(l, lid0, t64, x0, x2, t79);
							}
							t65 = bsl_r(t64, t66, t65);
						}
						res = bsl_r(t62, t65, res);
						live = live & !t62;
					}
					if any(&live) {
						let t80 = Z2;
						let t81 = ceq_r(x2, t80);
						res = bsl_r(live, t81, res);
						live = live & !live;
					}
				}
			}
		}
	}
	res
}

/// `rr_kind`.
#[inline]
pub(super) unsafe fn i9e044b8f013a640e(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = ied776bcf0e71166d(l, lid0, live, x0, x1);
	let t1 = splat(65535u32);
	res = t0 & t1;
	return res;
}

/// `wave_join_scan_items_n`.
#[inline]
pub(super) unsafe fn i9e68a010a06d1685(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `rr_first`.
#[inline]
pub(super) unsafe fn i9eb8b08daae6946a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	res = ie34c4b48ba7d2636(l, lid0, live, (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(32usize), x1);
	return res;
}

/// `consolidate_encruns_items_inner`.
pub(super) unsafe fn i9ecce145d132b84f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ia51f9b9dc17e53ad(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ia51f9b9dc17e53ad(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `kept_of`.
pub(super) unsafe fn i9f528d0dd0c53c15(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: R<4>, x5: R<2>, x6: *const u8, x7: R<2>, x8: *const u8, x9: R<2>, x10: u32) -> R<2> {
    let a0: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x14: u32 = 0;
	let [mut x12, mut x13] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat(a0);
	let t2 = i7638995851f19fba(l, lid0, live, t0, t1, x2, x4);
	x12 = Z2;
	x13 = i565ed32d5e2cd1d2(l, lid0, live, t2.as_ptr() as *const u8, 0u32);
	let mut t3 = live;
	loop {
		let t4 = splat(4294967295u32);
		let t5 = cne_r(x13, t4);
		t3 = t3 & t5;
		if !any(&t3) { break; }
		let mut t6 = Z2;
		let t7 = i02199ce381e56ffe(l, lid0, t3, arg0, x1, x13);
		let t8 = !t7;
		let t9 = t3 & t8;
		if any(&t9) {
			t6 = t6 | t9;
		}
		let t10: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t3[r], live[r]), t6[r])));
		if any(&t10) {
			if ((x6) != (((0u64) as u64 as usize as *const u8))) {
				x14 = 0u32;
				loop {
					if !(x14 < x3) { break; }
					let t11 = x7 + x12;
					let t12 = splat64(arg0 as usize as u64);
					let t13 = splat(x14);
					let t14 = if08e35f1cfba5c48(l, lid0, t10, t12, t1, x13, t13);
					let t15 = bits(&t10);
					if t15.count_ones() <= 2 {
						let t16 = words2(t11);
						let t17 = words4(t14);
						let mut t18 = t15;
						while t18 != 0 {
							let j = t18.trailing_zeros() as usize;
							t18 &= t18 - 1;
							ia8276a87e970ddf6(l, lid0, splat(u32::MAX), x6, t16[j], x14, ((t17[8 + j] as u64) << 32 | t17[j] as u64) as i64);
						}
					} else {
						let t19 = splat64(x6 as usize as u64);
						let t20 = splat(x14);
						i82f47eb9807485e2(l, lid0, t10, t19, t11, t20, t14);
					}
					let t21 = x14;
					x14 = x14.wrapping_add(1u32);
				}
				let t22 = x7 + x12;
				let t23 = splat64(x6 as usize as u64);
				ic32ca02fe5bc3792(l, lid0, t10, t23, t22, x5);
			}
			let t24 = splat(x10);
			let t25 = ceq_r(x5, t24);
			let t26: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x8 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), t25[r])));
			let t27 = t10 & t26;
			{
				let t28 = x9 + x12;
				let t29 = bits(&t27);
				if t29.count_ones() <= 2 {
					let t30 = words2(t28);
					let t31 = words4(x4);
					let mut t32 = t29;
					while t32 != 0 {
						let j = t32.trailing_zeros() as usize;
						t32 &= t32 - 1;
						i48e67b186993ebd1(l, lid0, splat(u32::MAX), x8, t30[j], ((t31[8 + j] as u64) << 32 | t31[j] as u64) as i64);
					}
				} else {
					i4ffaa5eee5fc2c74(l, lid0, t27, x8, t28, x4);
				}
			}
			let t33 = x12;
			x12 = x12 - t10;
		}
		let t34 = t3 & live;
		let t35 = i565ed32d5e2cd1d2(l, lid0, t34, t2.as_ptr() as *const u8, 0u32);
		x13 = bsl_r(t34, t35, x13);
	}
	res = x12;
	return res;
}

/// `clif_f16_start_stated`.
#[inline(never)]
pub(super) unsafe fn i9fa008b4f0859a74(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> R<2> {
	let mut x3: u32 = 0;
	let mut x4: u64 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u64 = 0;
	let mut x8: u64 = 0;
	let mut x9: u64 = 0;
	let mut x10: u64 = 0;
	let mut x12: u32 = 0;
	let mut x11 = Z4;
	let mut live = k;
	let mut res = Z2;
	x3 = x2.wrapping_shr(3u32 as u32);
	x4 = ic915fb6aebd89fd1(l, lid0, live, x0, x1, x3);
	x5 = x3.wrapping_mul(8u32);
	x6 = x2.wrapping_sub(x5);
	if ((x6) == (0u32)) {
		res = splat(x4 as u32);
		return res;
	}
	let t0 = i05d8562f3c727123(l, lid0, live, x0, x1, 1u32);
	if ((t0) == (1u32)) {
		let t1 = iaeda6d3dce6dac8f(l, lid0, live, x0, x1, 2u32, x5.wrapping_shr(10u32 as u32));
		x7 = id24ad362ddeee67f(l, lid0, live, x0, x1, t1, x5 & 1023u32, 8u32);
		x8 = (!0u64).wrapping_shr((7u32.wrapping_sub(x6).wrapping_mul(8u32) as u64) as u32) & (!255u64);
		x7 = x7 & x8;
		x9 = !x7;
		x10 = (!((x9 & 9187201950435737471u64).wrapping_add(9187201950435737471u64) | x9)) & 9259542123273814144u64;
		if ((((x10) & (x8))) == (0u64)) {
			x7 = (x7 & 71777214294589695u64).wrapping_add(x7.wrapping_shr(8u64 as u32) & 71777214294589695u64);
			x7 = (x7 & 281470681808895u64).wrapping_add(x7.wrapping_shr(16u64 as u32) & 281470681808895u64);
			x7 = (x7 & 4294967295u64).wrapping_add(x7.wrapping_shr(32u64 as u32));
			res = splat(x4.wrapping_add(x7) as u32);
			return res;
		}
	}
	x11 = splat64(x4);
	x12 = x5.wrapping_add(1u32);
	loop {
		if !(x12 <= x2) { break; }
		let t2 = i7403ab9df5a606ff(l, lid0, live, x0, x1, 1u32, x12);
		x11 = x11 + t2;
		let t3 = x12;
		x12 = x12.wrapping_add(1u32);
	}
	res = lo(x11);
	return res;
}

/// `clif_f16_side`.
pub(super) unsafe fn i9ffe2023ea0d1fe7(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32) -> u64 {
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
	let mut x16: u64 = 0;
	let mut x17: u64 = 0;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u64 = 0;
	let mut x21: u64 = 0;
	let mut x22: u64 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u64 = 0;
	x4 = ie952ef4b7529861b(l, lid0, splat(u32::MAX), x0, x1, 44u32.wrapping_add(4u32.wrapping_mul(x2)));
	x5 = ie952ef4b7529861b(l, lid0, splat(u32::MAX), x0, x1, 60u32.wrapping_add(4u32.wrapping_mul(x2)));
	x6 = x3.wrapping_shr(10u32 as u32);
	let t0 = id24ad362ddeee67f(l, lid0, splat(u32::MAX), x0, x1, x5, x6.wrapping_mul(4u32), 4u32);
	x7 = t0 as u32;
	let t1 = id24ad362ddeee67f(l, lid0, splat(u32::MAX), x0, x1, x5, x6.wrapping_mul(4u32).wrapping_add(4u32), 4u32);
	x8 = t1 as u32;
	let t2 = ie952ef4b7529861b(l, lid0, splat(u32::MAX), x0, x1, 4u32);
	x9 = t2.wrapping_add(255u32).wrapping_shr(8u32 as u32);
	x10 = i27dadecff22edf84(l, lid0, splat(u32::MAX), 4u32, x9.wrapping_sub(x6.wrapping_mul(4u32)));
	x11 = x3.wrapping_shr(8u32 as u32) & 3u32;
	let t3: u32;
	if ((x11) == (0u32)) {
		t3 = 0u32;
	} else {
		let t4 = i27dadecff22edf84(l, lid0, splat(u32::MAX), x7.wrapping_add(2u32.wrapping_mul(x11.wrapping_sub(1u32))), x8);
		let t5 = id24ad362ddeee67f(l, lid0, splat(u32::MAX), x0, x1, x4, t4, 2u32);
		t3 = t5 as u32;
	}
	x12 = t3;
	let t6 = i27dadecff22edf84(l, lid0, splat(u32::MAX), x7.wrapping_add(2u32.wrapping_mul(x11)), x8);
	let t7 = id24ad362ddeee67f(l, lid0, splat(u32::MAX), x0, x1, x4, t6, 2u32);
	x13 = t7 as u32;
	x14 = x7.wrapping_add(2u32.wrapping_mul(x10));
	x15 = x3 & 255u32;
	x16 = 9259542123273814144u64;
	x17 = (x15 as u64).wrapping_mul(72340172838076673u64);
	x18 = x12;
	x19 = x12;
	loop {
		if !(x19 < x13) { break; }
		let t8 = i27dadecff22edf84(l, lid0, splat(u32::MAX), x14.wrapping_add(x19), x8);
		x20 = id24ad362ddeee67f(l, lid0, splat(u32::MAX), x0, x1, x4, t8, 8u32);
		x21 = (x20 | x16).wrapping_sub(x17 & (!x16));
		x22 = x16 & (((!x20) & x17) | ((!(x20 ^ x17)) & (!x21)));
		x23 = x13.wrapping_sub(x19);
		let t9: u64;
		if ((x23) >= (8u32)) {
			t9 = x22;
		} else {
			t9 = x22 & 1u64.wrapping_shl((8u32.wrapping_mul(x23) as u64) as u32).wrapping_sub(1u64);
		}
		let t10 = i91cfb0dcbc0b2d23(l, lid0, splat(u32::MAX), t9);
		x18 = x18.wrapping_add(t10);
		x19 = x19.wrapping_add(8u32);
	}
	x12 = x18;
	let t11 = ie952ef4b7529861b(l, lid0, splat(u32::MAX), x0, x1, 16u32);
	x24 = t11.wrapping_shr((4u32.wrapping_mul(x2).wrapping_add(16u32) & 31u32) as u32) & 15u32;
	let t12 = i27dadecff22edf84(l, lid0, splat(u32::MAX), x7.wrapping_add(2u32.wrapping_mul(x10.wrapping_sub(1u32))), x8);
	let t13 = id24ad362ddeee67f(l, lid0, splat(u32::MAX), x0, x1, x4, t12, 2u32);
	x25 = t13 as u32;
	x26 = i27dadecff22edf84(l, lid0, splat(u32::MAX), x14.wrapping_add(x25).wrapping_add(x12.wrapping_mul(x24)), x8);
	let t14 = id24ad362ddeee67f(l, lid0, splat(u32::MAX), x0, x1, x4, x26, 8u32);
	let t15 = i994290b359c24673(l, lid0, splat(u32::MAX), x24);
	res = t14 & t15;
	return res;
}

/// `layer_kills`.
pub(super) unsafe fn ia03d76c79544e6d7(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2: R<2>) -> R<2> {
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z2; 6];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i491086509b327e99(l, lid0, live, x0b, x0i, x1);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x3, t0);
	let t2 = live & t1;
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4 = iota(x0i);
		let t5 = ix_on(live, t4);
		let t6 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t5, 80);
		let t7: R<2>;
		let t8 = bits(&live);
		if t8.count_ones() <= 2 {
			let t9 = words4(t6);
			let mut t10 = [0u32; 8];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i155e2e3d3c310fd2(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8);
				t10[j] = t12;
			}
			t7 = regs2(t10);
		} else {
			t7 = ied1a1717c6a5b3c8(l, lid0, live, t6);
		}
		let t13 = ix_on(live, t4);
		let t14 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t13, 80);
		let t15: R<4>;
		let t16 = bits(&live);
		if t16.count_ones() <= 2 {
			let t17 = words4(t14);
			let t18 = words2(x3);
			let mut t19 = [0u32; 16];
			let mut t20 = t16;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), ((t17[8 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8, t18[j], 5u32);
				t19[j] = vgetq_lane_u32::<0>(t21[0]);
				t19[8 + j] = vgetq_lane_u32::<0>(t21[2]);
			}
			t15 = regs4(t19);
		} else {
			let t22 = splat(5u32);
			t15 = iafb2cfadabd7f763(l, lid0, live, t14, x3, t22);
		}
		let t23: R<2> = lo(t15);
		x4 = t7 + t23;
		let t24 = ix_on(live, t4);
		let t25 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t24, 80);
		let t26: R<4>;
		let t27 = bits(&live);
		if t27.count_ones() <= 2 {
			let t28 = words4(t25);
			let t29 = words2(x3);
			let mut t30 = [0u32; 16];
			let mut t31 = t27;
			while t31 != 0 {
				let j = t31.trailing_zeros() as usize;
				t31 &= t31 - 1;
				let t32 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), ((t28[8 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8, t29[j], 3u32);
				t30[j] = vgetq_lane_u32::<0>(t32[0]);
				t30[8 + j] = vgetq_lane_u32::<0>(t32[2]);
			}
			t26 = regs4(t30);
		} else {
			let t33 = splat(3u32);
			t26 = iafb2cfadabd7f763(l, lid0, live, t25, x3, t33);
		}
		x5 = lo(t26);
		x6 = x4;
		x7 = x4 + x5;
		let mut t34 = live;
		loop {
			let t35 = clt_r(x6, x7);
			t34 = t34 & t35;
			if !any(&t34) { break; }
			let t36 = x6 + x7;
			x8 = R(core::array::from_fn(|r| vshlq_u32(t36[r], vdupq_n_s32(-1))));
			let t37 = ix_on(t34, t4);
			let t38 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t37, 80);
			ieed7a9f8320a919b(l, lid0, t34, t38, 1u32);
			let t39 = ix_on(t34, t4);
			let t40 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t39, 80);
			let t41: R<4>;
			let t42 = bits(&t34);
			if t42.count_ones() <= 2 {
				let t43 = words4(t40);
				let t44 = words2(x8);
				let mut t45 = [0u32; 16];
				let mut t46 = t42;
				while t46 != 0 {
					let j = t46.trailing_zeros() as usize;
					t46 &= t46 - 1;
					let t47 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), ((t43[8 + j] as u64) << 32 | t43[j] as u64) as usize as *const u8, t44[j], 1u32);
					t45[j] = vgetq_lane_u32::<0>(t47[0]);
					t45[8 + j] = vgetq_lane_u32::<0>(t47[2]);
				}
				t41 = regs4(t45);
			} else {
				let t48 = splat(1u32);
				t41 = iafb2cfadabd7f763(l, lid0, t34, t40, x8, t48);
			}
			let t49: R<2> = lo(t41);
			let t50 = clt_r(t49, x2);
			let t51 = t34 & t50;
			{
				let t52 = splat(1u32);
				let t53 = x8 + t52;
				x6 = bsl_r(t51, t53, x6);
			}
			let t54 = t34 & !t50;
			{
				x7 = bsl_r(t54, x8, x7);
			}
		}
		let t55 = x4 + x5;
		let t56 = clt_r(x6, t55);
		let t57 = live & t56;
		let mut t58: R<2> = t56;
		if any(&t57) {
			let t59 = ix_on(t57, t4);
			let t60 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t59, 80);
			let t61: R<4>;
			let t62 = bits(&t57);
			if t62.count_ones() <= 2 {
				let t63 = words4(t60);
				let t64 = words2(x6);
				let mut t65 = [0u32; 16];
				let mut t66 = t62;
				while t66 != 0 {
					let j = t66.trailing_zeros() as usize;
					t66 &= t66 - 1;
					let t67 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), ((t63[8 + j] as u64) << 32 | t63[j] as u64) as usize as *const u8, t64[j], 1u32);
					t65[j] = vgetq_lane_u32::<0>(t67[0]);
					t65[8 + j] = vgetq_lane_u32::<0>(t67[2]);
				}
				t61 = regs4(t65);
			} else {
				let t68 = splat(1u32);
				t61 = iafb2cfadabd7f763(l, lid0, t57, t60, x6, t68);
			}
			let t69: R<2> = lo(t61);
			let t70 = ceq_r(t69, x2);
			t58 = bsl_r(t57, t70, t58);
		}
		res = bsl_r(live, t58, res);
		live = live & !live;
	}
	res
}

/// `clif_f16_number`.
pub(super) unsafe fn ia0457a273a0244b2(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> R<2> {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z2;
	let t0 = iaeda6d3dce6dac8f(l, lid0, live, x0, x1, 0u32, x2.wrapping_shr(10u32 as u32));
	let t1 = id24ad362ddeee67f(l, lid0, live, x0, x1, t0, x2 & 1023u32, 1u32);
	x3 = t1 as u32;
	x4 = ie952ef4b7529861b(l, lid0, live, x0, x1, 76u32);
	if ((x3) < (x4)) {
		res = splat(x3);
		return res;
	}
	let t2: R<4>;
	let t3 = bits(&live);
	let mut t4 = [0u32; 16];
	let mut t5 = t3;
	while t5 != 0 {
		let j = t5.trailing_zeros() as usize;
		t5 &= t5 - 1;
		let t6 = i9ffe2023ea0d1fe7(l, lid0, x0, x1, 0u32, x2);
		let t7: u64 = t6;
		t4[j] = t7 as u32;
		t4[8 + j] = (t7 >> 32) as u32;
	}
	t2 = regs4(t4);
	x5 = lo(t2);
	let t8 = ie952ef4b7529861b(l, lid0, live, x0, x1, 80u32);
	let t9 = splat(x4.wrapping_add(x3.wrapping_sub(x4).wrapping_mul(t8)));
	res = t9 + x5;
	return res;
}

/// `sk_rank_put`.
pub(super) unsafe fn ia05117e733b86a7c(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: u64) {
	let mut x3 = Z4;
	let mut live = k;
	if !any(&live) { return; }
	x3 = ia759442367c80db3(l, lid0, live, x1);
	let t0 = id3920262b53e903a(l, lid0, live, x3);
	let t1 = i43d0fbee369d1fce(l, lid0, live, x3);
	let t2 = ib0878767ac240d2f(l, lid0, live, t0, t1);
	let t3 = ix_on(live, t2);
	let t4 = x0.wrapping_add(51536usize) as *const u32;
	let mut t5 = Z2;
	let t6 = words2(t3);
	t5 = ldj_u32(|j| t4.add(t6[j] as usize) as *const u8);
	let t7 = splat(x2 as u32);
	let t8 = t5 + t7;
	let t9 = words2(t2);
	stj_u32(live, t8, |j| (x0.wrapping_add(51536usize) as *mut u32).add(t9[j] as usize) as *mut u8);
}

/// `wv_map_set`.
pub(super) unsafe fn ia053549695aa6793(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: R<4>, x4: R<2>, x5b: *const u8, x5i: u32, x6: R<2>, x7: R<2>, x8: R<2>) {
    let a0: *const u8 = (x2.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let mut x9: u32 = 0;
	let mut x11: u32 = 0;
	let [mut x10, mut x13, mut x14] = [Z2; 3];
	let mut x12 = Z4;
	let mut live = k;
	if !any(&live) { return; }
	x9 = (a0.wrapping_add(360usize) as *const u32).read_unaligned().wrapping_sub(1u32);
	let t0 = i61f6438d28732ad7(l, lid0, live, x4, x5b, x5i, x6);
	let t1 = splat(x9);
	x10 = t0 & t1;
	x11 = 0u32;
	let mut t2 = live;
	loop {
		let t3 = splat(if x11 <= x9 { u32::MAX } else { 0 });
		t2 = t2 & t3;
		if !any(&t2) { break; }
		let mut t4 = Z2;
		let t5 = x3 + splat64(328u64);
		let t6 = splat(4u32);
		let t7 = t6 * x10;
		let t8: R<2> = lo(t7);
		x12 = t5 + cat_w(t8, Z2);
		let t9 = addrs_w(x12, t2);
		let t10 = t2 & x7;
		if any(&t10) {
			let t11: R<2>;
			let t12 = bits(&t10);
			if t12.count_ones() <= 2 {
				let t13 = words4(x12);
				let mut t14 = [0u32; 8];
				let mut t15 = t12;
				while t15 != 0 {
					let j = t15.trailing_zeros() as usize;
					t15 &= t15 - 1;
					let t16 = icb00ca30815f117c(l, lid0, splat(u32::MAX), ((t13[8 + j] as u64) << 32 | t13[j] as u64) as usize as *const u8);
					t14[j] = t16;
				}
				t11 = regs2(t14);
			} else {
				t11 = ib6e985dd9d3ad122(l, lid0, t10, x12);
			}
			x13 = t11;
			let t17: R<2> = R(core::array::from_fn(|r| vshlq_u32(x13[r], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))));
			let t18 = splat(7u32);
			let t19 = t17 & t18;
			let t20 = ceq_r(t19, x4);
			let t21 = t10 & t20;
			let mut t22: R<2> = t20;
			if any(&t21) {
				let t23 = splat64(arg0 as usize as u64);
				let t24 = splat64(x1 as usize as u64);
				let t25 = i108a999a5ceffd33(l, lid0, t21, t23, t24, x2, x4, x13, x5b, x5i, x6);
				t22 = bsl_r(t21, t25, t22);
			}
			let t26 = t10 & t22;
			if any(&t26) {
				let t27 = bits(&t26);
				if t27.count_ones() <= 2 {
					let t28 = words4(x12);
					let t29 = words2(x8);
					let mut t30 = t27;
					while t30 != 0 {
						let j = t30.trailing_zeros() as usize;
						t30 &= t30 - 1;
						id2b74a05461dc3bb(l, lid0, splat(u32::MAX), ((t28[8 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8, t29[j]);
					}
				} else {
					i6af184a55b33fc5a(l, lid0, t26, x12, x8);
				}
				live = live & !t26;
			}
		}
		let t31 = t2 & !x7;
		if any(&t31) {
			let t32 = Z2;
			x14 = ife9d57c6dc79fc4e(l, lid0, t31, x12, t32, x8);
			let t33 = splat(4294967295u32);
			let t34 = ceq_r(x14, t33);
			let t35 = t31 & t34;
			if any(&t35) {
				t4 = t4 | t35;
			}
			let t36: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t31[r], live[r]), t4[r])));
			if any(&t36) {
				let t37 = ceq_r(x14, t32);
				let t38 = t36 & t37;
				{
					live = live & !t38;
				}
			}
		}
		let t39: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t2[r], live[r]), t4[r])));
		if any(&t39) {
			let t40 = splat(1u32);
			let t41 = x10 + t40;
			let t42 = splat(x9);
			let t43 = t41 & t42;
			x10 = bsl_r(t39, t43, x10);
		}
		let t44 = t2 & live;
		let t45 = x11;
		x11 = x11.wrapping_add(1u32);
		t2 = t2 & live;
	}
}

/// `clif_f16_size`.
pub(super) unsafe fn ia061ef9dd1b68524(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: R<2>) -> R<2> {
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z2;
	x3 = i6a4a96988d5c3e82(l, lid0, live, x0, &mut (*x1), x2);
	let t0 = splat(1u32);
	let t1 = lo(x3) & t0;
	let t2 = ne64(cat_w(t1, Z2), splat64(0u64));
	let mut t3 = Z2;
	let t4 = live & t2;
	let t5 = live & !t2;
	{
		t3 = bsl_r(t4, t0, t3);
	}
	if any(&t5) {
		let t6 = shr64(x3, 1u64 as u32);
		let t7: R<2> = lo(t6);
		let t8: R<2>;
		let t9 = bits(&t5);
		if t9.count_ones() <= 2 {
			let t10 = words2(t7);
			let mut t11 = [0u32; 8];
			let mut t12 = t9;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = i510e486e7e244b00(l, lid0, splat(u32::MAX), t10[j], 1u32);
				t11[j] = t13;
			}
			t8 = regs2(t11);
		} else {
			t8 = i5e81ecd502428075(l, lid0, t5, t7, t0);
		}
		t3 = bsl_r(t5, t8, t3);
	}
	res = t3;
	return res;
}

/// `text_ascii`.
pub(super) unsafe fn ia06205cb649db67e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: u32) -> R<2> {
	let [mut x4, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(x3);
	let t1 = x1 + t0;
	x4 = if09668606600aa7b(l, lid0, live, t1, x2);
	x5 = x1;
	let mut t2 = live;
	loop {
		let t3 = clt_r(x5, x4);
		t2 = t2 & t3;
		if !any(&t2) { break; }
		let t4: R<2> = lo(x5);
		let t5 = x0 + cat_w(t4, Z2);
		let t6 = lda_u8(t5, t2);
		let t7 = splat(128u32);
		let t8 = cge_r(t6, t7);
		let t9 = t2 & t8;
		{
			let t10 = splat(4294967295u32);
			res = bsl_r(t9, t10, res);
			live = live & !t9;
		}
		let t11 = t2 & live;
		let t12 = splat(1u32);
		let t13 = x5 + t12;
		let t14 = x5;
		x5 = t13;
		t2 = t2 & live;
	}
	if any(&live) {
		res = bsl_r(live, x4, res);
		live = live & !live;
	}
	res
}

/// `member_kills`.
pub(super) unsafe fn ia0c79a085aa7fe20(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: *const u8, x2: R<4>, x3: R<2>) -> R<2> {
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
		let t7 = i52ed38ac1854ad4a(l, lid0, t5, x0b, x0i, x1, x3);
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

/// `consolidate_enc_items_inner`.
pub(super) unsafe fn ia12c04b66d4115c9(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i047446f8a6207346(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i047446f8a6207346(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `cache_commit_commit_inner`.
pub(super) unsafe fn ia1328bdb65c31fe6(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		x11 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		(x11.wrapping_add(328usize) as *mut u64).write_unaligned((arg2 as *const u64).read_unaligned());
		(x11.wrapping_add(336usize) as *mut u64).write_unaligned(0u64);
	}
}

/// `st_col`.
#[inline]
pub(super) unsafe fn ia1359a0fdae0f49b(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(4u32);
	let t1 = t0 * x1;
	let t2 = splat(8u32);
	let t3 = t2 + t1;
	let t4 = t0 * t3;
	res = x0 + t4;
	return res;
}

/// `clif_f16_start_stated`.
#[inline(never)]
pub(super) unsafe fn ia179677e1ebaf64a(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
	let [mut x3, mut x5, mut x6, mut x12] = [Z2; 4];
	let [mut x4, mut x7, mut x8, mut x9, mut x10, mut x11] = [Z4; 6];
	let mut live = k;
	let mut res = Z2;
	x3 = R(core::array::from_fn(|r| vshlq_u32(x2[r], vnegq_s32(vdupq_n_s32((3u32 & 31) as i32)))));
	x4 = id5a932b1465afc85(l, lid0, live, x0, x1, x3);
	let t0 = splat(8u32);
	x5 = x3 * t0;
	x6 = x2 - x5;
	let t1 = Z2;
	let t2 = ceq_r(x6, t1);
	let t3 = live & t2;
	{
		let t4: R<2> = lo(x4);
		res = bsl_r(t3, t4, res);
		live = live & !t3;
	}
	if any(&live) {
		let t5: R<2>;
		let t6 = bits(&live);
		if t6.count_ones() <= 2 {
			let t7 = words4(x0);
			let t8 = words4(x1);
			let mut t9 = [0u32; 8];
			let mut t10 = t6;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = i05d8562f3c727123(l, lid0, splat(u32::MAX), ((t7[8 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, ((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, 1u32);
				t9[j] = t11;
			}
			t5 = regs2(t9);
		} else {
			t5 = ibf12e0dfc47d0513(l, lid0, live, x0, x1, 1u32);
		}
		let t12 = splat(1u32);
		let t13 = ceq_r(t5, t12);
		let t14 = live & t13;
		if any(&t14) {
			let t15: R<2> = R(core::array::from_fn(|r| vshlq_u32(x5[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
			let t16: R<2>;
			let t17 = bits(&t14);
			if t17.count_ones() <= 2 {
				let t18 = words4(x0);
				let t19 = words4(x1);
				let t20 = words2(t15);
				let mut t21 = [0u32; 8];
				let mut t22 = t17;
				while t22 != 0 {
					let j = t22.trailing_zeros() as usize;
					t22 &= t22 - 1;
					let t23 = iaeda6d3dce6dac8f(l, lid0, splat(u32::MAX), ((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, ((t19[8 + j] as u64) << 32 | t19[j] as u64) as usize as *const u8, 2u32, t20[j]);
					t21[j] = t23;
				}
				t16 = regs2(t21);
			} else {
				t16 = i8c4b0bf47ab15e17(l, lid0, t14, x0, x1, 2u32, t15);
			}
			let t24 = splat(1023u32);
			let t25 = x5 & t24;
			let t26: R<4>;
			let t27 = bits(&t14);
			if t27.count_ones() <= 2 {
				let t28 = words4(x0);
				let t29 = words4(x1);
				let t30 = words2(t16);
				let t31 = words2(t25);
				let mut t32 = [0u32; 16];
				let mut t33 = t27;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					let t34 = id24ad362ddeee67f(l, lid0, splat(u32::MAX), ((t28[8 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8, ((t29[8 + j] as u64) << 32 | t29[j] as u64) as usize as *const u8, t30[j], t31[j], 8u32);
					let t35: u64 = t34;
					t32[j] = t35 as u32;
					t32[8 + j] = (t35 >> 32) as u32;
				}
				t26 = regs4(t32);
			} else {
				t26 = ic65a01c882b55ec6(l, lid0, t14, x0, x1, t16, t25, 8u32);
			}
			x7 = t26;
			let t36 = splat(7u32);
			let t37 = t36 - x6;
			let t38 = t37 * t0;
			let t39: R<2> = lo(t38);
			let t40 = shrv64(splat64(!0u64), t39);
			x8 = t40 & splat64(!255u64);
			x7 = x7 & x8;
			x9 = R(core::array::from_fn(|r| vmvnq_u32(x7[r])));
			let t41 = x9 & splat64(9187201950435737471u64);
			let t42 = t41 + splat64(9187201950435737471u64);
			let t43 = t42 | x9;
			let t44 = !t43;
			x10 = t44 & splat64(9259542123273814144u64);
			let t45 = x10 & x8;
			let t46 = eq64(t45, splat64(0u64));
			let t47 = t14 & t46;
			if any(&t47) {
				let t48 = x7 & splat64(71777214294589695u64);
				let t49 = shr64(x7, 8u64 as u32);
				let t50 = t49 & splat64(71777214294589695u64);
				let t51 = t48 + t50;
				x7 = bsl_w(t47, t51, x7);
				let t52 = x7 & splat64(281470681808895u64);
				let t53 = shr64(x7, 16u64 as u32);
				let t54 = t53 & splat64(281470681808895u64);
				let t55 = t52 + t54;
				x7 = bsl_w(t47, t55, x7);
				let t56 = splat(4294967295u32);
				let t57 = lo(x7) & t56;
				let t58 = shr64(x7, 32u64 as u32);
				let t59 = cat_w(t57, Z2) + t58;
				x7 = bsl_w(t47, t59, x7);
				let t60 = x4 + x7;
				let t61: R<2> = lo(t60);
				res = bsl_r(t47, t61, res);
				live = live & !t47;
			}
		}
		if any(&live) {
			x11 = x4;
			x12 = x5 + t12;
			let mut t62 = live;
			loop {
				let t63 = cle_r(x12, x2);
				t62 = t62 & t63;
				if !any(&t62) { break; }
				let t64: R<4>;
				let t65 = bits(&t62);
				if t65.count_ones() <= 2 {
					let t66 = words4(x0);
					let t67 = words4(x1);
					let t68 = words2(x12);
					let mut t69 = [0u32; 16];
					let mut t70 = t65;
					while t70 != 0 {
						let j = t70.trailing_zeros() as usize;
						t70 &= t70 - 1;
						let t71 = i7403ab9df5a606ff(l, lid0, splat(u32::MAX), ((t66[8 + j] as u64) << 32 | t66[j] as u64) as usize as *const u8, ((t67[8 + j] as u64) << 32 | t67[j] as u64) as usize as *const u8, 1u32, t68[j]);
						t69[j] = vgetq_lane_u32::<0>(t71[0]);
						t69[8 + j] = vgetq_lane_u32::<0>(t71[2]);
					}
					t64 = regs4(t69);
				} else {
					t64 = ib08d0af99551e023(l, lid0, t62, x0, x1, 1u32, x12);
				}
				let t72 = x11 + t64;
				x11 = bsl_w(t62, t72, x11);
				let t73 = t62 & live;
				let t74 = x12 + t12;
				let t75 = x12;
				x12 = t74;
			}
			let t76: R<2> = lo(x11);
			res = bsl_r(live, t76, res);
			live = live & !live;
		}
	}
	res
}

/// `delta_below`.
pub(super) unsafe fn ia1d39e564367d042(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let mut t0: bool = (x0.wrapping_add(64usize) as *const u32).read_unaligned() == 809911634u32;
	if t0 {
		t0 = (x0.wrapping_add(68usize) as *const u32).read_unaligned() > 0u32;
	}
	let t1: u32;
	if t0 {
		t1 = (x0.wrapping_add(72usize) as *const u32).read_unaligned();
	} else {
		t1 = 4294967295u32;
	}
	res = t1;
	return res;
}

/// `replace_group`.
pub(super) unsafe fn ia25d53e9217d30ef(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: u32, x5: u32, arg8: *const u8, arg8_x7: *const u8) {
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
		t4 = ic456bd3858f50895(l, lid0, splat(u32::MAX), arg0, x8);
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
		let t8 = ifbf7c7d56ed73c2c(l, lid0, splat(u32::MAX), arg0, x8, x12, x2, a3, a1, 0u64 as u64 as usize as *const u8, t1);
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
		let t13 = ifbf7c7d56ed73c2c(l, lid0, t9, arg0, x8, x12, x2, a3, a1, 0u64 as u64 as usize as *const u8, t1);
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
		let t19 = i3ea9305e677af463(l, lid0, splat(u32::MAX), arg0, x8, x2, x13, a3, a4, 0u64 as u64 as usize as *const u8, t1);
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
		let t24 = i3ea9305e677af463(l, lid0, t20, arg0, x8, x2, x13, a3, a4, 0u64 as u64 as usize as *const u8, t1);
		let t25 = x10 + t24;
		x10 = bsl_r(t20, t25, x10);
		let t26 = t20 & live;
		x13 = x13.wrapping_add(x5);
	}
	let t27 = i095ce40603a4dd25(l, lid0, splat(u32::MAX), x10, x4, x5, arg8);
	x10 = splat(t27);
	if (((x4) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 7))) {
	} else {
		let t28 = iota(x4);
		let t29 = ceq_r(t28, t1);
		let t30 = live & t29;
		{
			let t31 = splat64(x3 as usize as u64);
			let t32 = ifdd8b38b53c3bef1(l, lid0, t30, t31, x10);
			let t33 = bits(&t30);
			if t33 != 0 {
			    let j = 31 - t33.leading_zeros() as usize;
			    (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t32)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x14 = (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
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
			let t39 = ifbf7c7d56ed73c2c(l, lid0, t36, arg0, x8, x17, x2, a3, a1, 0u64 as u64 as usize as *const u8, t1);
			t37 = bsl_r(t36, t39, t37);
		}
		{
			t37 = bsl_r(t38, t1, t37);
		}
		x18 = t37;
		let t40 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), x18, x4, x5, arg8);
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
			let t48 = ifbf7c7d56ed73c2c(l, lid0, t44, arg0, x8, x17, x2, a3, a1, x3, t47);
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
			let t54 = i3ea9305e677af463(l, lid0, t51, arg0, x8, x2, x21, a3, a4, 0u64 as u64 as usize as *const u8, t1);
			t52 = bsl_r(t51, t54, t52);
		}
		{
			t52 = bsl_r(t53, t1, t52);
		}
		x22 = t52;
		let t55 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), x22, x4, x5, arg8);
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
			let t63 = i3ea9305e677af463(l, lid0, t59, arg0, x8, x2, x21, a3, a4, x3, t62);
		}
		x15 = x15 + x23_4;
		x20 = x20.wrapping_add(x5);
	}
}

/// `ch_loc_src`.
#[inline]
pub(super) unsafe fn ia25fcd562dabfb73(l: &Launch, lid0: u32, k: R<2>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = x0.wrapping_shr(8u32 as u32) & 255u32;
	return res;
}

/// `wv_flips`.
pub(super) unsafe fn ia2f219ba184a1f72(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: R<2>, x4: i32) -> R<2> {
	let [mut x5, mut x6] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 88);
	let t3 = i263e13c2604cb973(l, lid0, live, t2, x1);
	let t4 = !t3;
	let t5 = live & t4;
	{
		let t6 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t5, t6, res);
		live = live & !t5;
	}
	if any(&live) {
		let t7 = ix_on(live, t0);
		let t8 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t7, 88);
		let t9: u32;
		if ((x4) > (0i32)) {
			t9 = 3u32;
		} else {
			t9 = 2u32;
		}
		let t10: R<2>;
		let t11 = bits(&live);
		if t11.count_ones() <= 2 {
			let t12 = words4(t8);
			let t13 = words2(x2);
			let mut t14 = [0u32; 8];
			let mut t15 = t11;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, t13[j], t9);
				t14[j] = t16;
			}
			t10 = regs2(t14);
		} else {
			t10 = iac98e9ce7091c25a(l, lid0, live, t8, x2, t9);
		}
		x5 = t10;
		let t17 = ix_on(live, t0);
		let t18 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t17, 88);
		let t19: u32;
		if ((x4) > (0i32)) {
			t19 = 2u32;
		} else {
			t19 = 3u32;
		}
		let t20: R<2>;
		let t21 = bits(&live);
		if t21.count_ones() <= 2 {
			let t22 = words4(t18);
			let t23 = words2(x2);
			let mut t24 = [0u32; 8];
			let mut t25 = t21;
			while t25 != 0 {
				let j = t25.trailing_zeros() as usize;
				t25 &= t25 - 1;
				let t26 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t22[8 + j] as u64) << 32 | t22[j] as u64) as usize as *const u8, t23[j], t19);
				t24[j] = t26;
			}
			t20 = regs2(t24);
		} else {
			t20 = iac98e9ce7091c25a(l, lid0, live, t18, x2, t19);
		}
		x6 = t20;
		let t27 = ic293d2e76af480b5(l, lid0, live, x0b, x0i, x1, x2, x5, x3, x6);
		let t28 = splat(4294967295u32);
		let t29 = ceq_r(t27, t28);
		let t30 = live & t29;
		let mut t31: R<2> = t29;
		if any(&t30) {
			let t32 = ic293d2e76af480b5(l, lid0, t30, x0b, x0i, x1, x2, x5, x3, x5);
			let t33 = ceq_r(t32, x3);
			t31 = bsl_r(t30, t33, t31);
		}
		res = bsl_r(live, t31, res);
		live = live & !live;
	}
	res
}

/// `packed_get`.
pub(super) unsafe fn ia385fc427766afcc(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<4> {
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
		res = i8c6329187d1b822f(l, lid0, live, x3, x1);
		return res;
	}
	let t7 = i22ce7e368ed25e52(l, lid0, live, x0, t4);
	x4 = i8c6329187d1b822f(l, lid0, live, t7, x1);
	let t8 = x3 + splat64(8u64);
	let t9: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(8u64 as u64 as usize));
	x5 = ib2eedb7de6deb8a6(l, lid0, live, t8, x1);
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
	let t16 = ib2eedb7de6deb8a6(l, lid0, live, t14, x1);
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

/// `layer_entry`.
pub(super) unsafe fn ia40b53429d39a233(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: u32) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 80);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b as *const u8, t3, 80);
	let t5 = splat(112u32);
	let t6 = i1c43e472eaa43ec5(l, lid0, live, t4, t5, 8u32);
	let t7: R<2> = lo(t6);
	let t8 = t2 + cat_w(t7, Z2);
	res = t8 + splat64(x1.wrapping_mul(120u32) as u64);
	return res;
}

/// `cache_slots_at`.
#[inline]
pub(super) unsafe fn ia472937c579aa773(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = ((x0.wrapping_add(360usize) as *const u64).read_unaligned() as u32).wrapping_add(32u32);
	return res;
}

/// `ix_ordered`.
pub(super) unsafe fn ia47522eff0b360e3(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = id4a696b29b2932fe(l, lid0, live, x0, x1b, x1i, x2);
	let t1 = splat(4u32);
	let t2 = t0 + t1;
	let t3 = ix_on(live, t2);
	let t4 = ld_u32(x0 as *const u8, t3, 1);
	let t5 = Z2;
	res = cne_r(t4, t5);
	return res;
}

/// `ch_loc_fcol`.
#[inline]
pub(super) unsafe fn ia483ae27748a776f(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(255u32);
	res = x0 & t0;
	return res;
}

/// `k0_places`.
#[inline]
pub(super) unsafe fn ia4ac07dfdbc72a06(l: &Launch, lid0: u32, k: R<2>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 400u32.wrapping_add(4u32.wrapping_mul(x0.wrapping_add(1u32)));
	return res;
}

/// `sk_group_steps`.
pub(super) unsafe fn ia4c3a1814736d2f9(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: *const u8, x3: u32, mut x4: R<2>, x5: u32, x6: u32, arg8: *const u8) -> R<2> {
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x8, mut x11, mut x13, mut x12_0, mut x14_0, mut x12_4, mut x14_4] = [Z2; 7];
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	let t0 = Z2;
	x8 = t0;
	x9 = 0u32;
	loop {
		if !(x9 < x1) { break; }
		x10 = x5.wrapping_add(x9);
		let t1 = iota(x10);
		let t2 = splat(x1);
		let t3 = clt_r(t1, t2);
		let mut t4 = Z2;
		let t5 = !t3;
		if any(&t3) {
			let mut t6: R<2>;
			if all(&t3) {
				let t7 = (x0 as *const u32).add(x10 as usize);
				t6 = R([vld1q_u32(t7.add(0)), vld1q_u32(t7.add(4))]);
			} else {
				let t8 = ix_on(t3, t1);
				let t9 = x0 as *const u32;
				let mut t10 = Z2;
				let t11 = words2(t8);
				t10 = ldj_u32(|j| t9.add(t11[j] as usize) as *const u8);
				t6 = t10;
			}
			t4 = bsl_r(t3, t6, t4);
		}
		{
			t4 = bsl_r(t5, t0, t4);
		}
		x11 = t4;
		let t12 = cne_r(x11, t0);
		let mut t13 = Z2;
		let t14 = !t12;
		{
			let t15 = iota(x10.wrapping_add(1u32));
			t13 = bsl_r(t12, t15, t13);
		}
		{
			t13 = bsl_r(t14, t0, t13);
		}
		let t16 = i0b37bc2e7fa0b135(l, lid0, t13, x5, x6, arg8);
		let t17 = iota(0u32);
		x12_0 = ld_u32((t16.as_ptr() as *const u8) as *const u8, t17, 8);
		x12_4 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(4) as *const u8, t17, 8);
		let t18 = cne_r(x12_0, t0);
		let mut t19 = Z2;
		let t20 = !t18;
		{
			let t21 = splat(1u32);
			let t22 = x12_0 - t21;
			t19 = bsl_r(t18, t22, t19);
		}
		{
			t19 = bsl_r(t20, x8, t19);
		}
		x13 = t19;
		let t23 = cne_r(x11, t0);
		let mut t24 = Z2;
		let t25 = !t23;
		if any(&t23) {
			let t26 = t1 - x13;
			let t27: R<2>;
			let t28 = bits(&t23);
			if t28.count_ones() <= 2 {
				let t29 = words2(t26);
				let mut t30 = [0u32; 8];
				let mut t31 = t28;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					let t32 = i9aad63a0f8b8847a(l, lid0, splat(u32::MAX), (t29[j] as usize).wrapping_mul(1) as u64);
					t30[j] = t32;
				}
				t27 = regs2(t30);
			} else {
				let t33 = cat_w(lo(t26), Z2);
				t27 = iccde66a80b979156(l, lid0, t23, t33);
			}
			let t34: R<2>;
			let t35 = bits(&t23);
			if t35.count_ones() <= 2 {
				let t36 = words2(x11);
				let mut t37 = [0u32; 8];
				let mut t38 = t35;
				while t38 != 0 {
					let j = t38.trailing_zeros() as usize;
					t38 &= t38 - 1;
					let t39 = i9aad63a0f8b8847a(l, lid0, splat(u32::MAX), (t36[j] as usize).wrapping_mul(1) as u64);
					t37[j] = t39;
				}
				t34 = regs2(t37);
			} else {
				let t40 = cat_w(lo(x11), Z2);
				t34 = iccde66a80b979156(l, lid0, t23, t40);
			}
			let t41 = t27 + t34;
			t24 = bsl_r(t23, t41, t24);
		}
		{
			t24 = bsl_r(t25, t0, t24);
		}
		let t42 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), t24, x5, x6, arg8);
		x14_0 = ld_u32((t42.as_ptr() as *const u8) as *const u8, t17, 8);
		x14_4 = ld_u32((t42.as_ptr() as *const u8).wrapping_add(4) as *const u8, t17, 8);
		let t43 = cne_r(x11, t0);
		let t44: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x2 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), t43[r])));
		{
			let t45 = splat(x3);
			let t46 = t45 + x4;
			let t47 = t46 + x14_0;
			let t48 = t1 - x13;
			let t49: R<2>;
			let t50 = bits(&t44);
			if t50.count_ones() <= 2 {
				let t51 = words2(t47);
				let t52 = words2(t48);
				let mut t53 = [0u32; 8];
				let mut t54 = t50;
				while t54 != 0 {
					let j = t54.trailing_zeros() as usize;
					t54 &= t54 - 1;
					let t55 = ic5de1b2bef998174(l, lid0, x2, t51[j], (t52[j] as usize).wrapping_mul(1) as u64);
					t53[j] = t55;
				}
				t49 = regs2(t53);
			} else {
				let t56 = cat_w(lo(t48), Z2);
				t49 = i6bfa34284e90deaa(l, lid0, t44, x2, t47, t56);
			}
			let t57: R<2>;
			let t58 = bits(&t44);
			if t58.count_ones() <= 2 {
				let t59 = words2(t49);
				let t60 = words2(x11);
				let mut t61 = [0u32; 8];
				let mut t62 = t58;
				while t62 != 0 {
					let j = t62.trailing_zeros() as usize;
					t62 &= t62 - 1;
					let t63 = ic5de1b2bef998174(l, lid0, x2, t59[j], (t60[j] as usize).wrapping_mul(1) as u64);
					t61[j] = t63;
				}
				t57 = regs2(t61);
			} else {
				let t64 = cat_w(lo(x11), Z2);
				t57 = i6bfa34284e90deaa(l, lid0, t44, x2, t49, t64);
			}
		}
		x4 = x4 + x14_4;
		let t65 = cne_r(x12_4, t0);
		if any(&t65) {
			let t66 = splat(1u32);
			x8 = x12_4 - t66;
		}
		x9 = x9.wrapping_add(x6);
	}
	res = x4;
	return res;
}

/// `replace_rows_header_items_inner`.
pub(super) unsafe fn ia4c6f23e3985384f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i7e8ae8518216e1b7(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i7e8ae8518216e1b7(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `state_get`.
#[inline]
pub(super) unsafe fn ia4c7ba2e38eb0621(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = i38679ee84258c964(l, lid0, live, x0, x1, x2);
	let t1 = ief9a5e5d927dcf60(l, lid0, live, x0, t0);
	res = i28cd41d04e698da9(l, lid0, live, t1.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
}

/// `clif_f16_side`.
pub(super) unsafe fn ia506212ae8d56a3e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: u32, x3: R<2>) -> R<4> {
	let mut x16: u64 = 0;
	let [mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x18, mut x19, mut x23, mut x24, mut x25, mut x26] = [Z2; 18];
	let [mut x17, mut x20, mut x21, mut x22] = [Z4; 4];
	let mut live = k;
	let mut res = Z4;
	let t0 = 44u32.wrapping_add(4u32.wrapping_mul(x2));
	x4 = ifae9b95e5cbf8944(l, lid0, live, x0, &mut (*x1), t0);
	let t1 = 60u32.wrapping_add(4u32.wrapping_mul(x2));
	x5 = ifae9b95e5cbf8944(l, lid0, live, x0, &mut (*x1), t1);
	x6 = R(core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
	let t2 = splat(4u32);
	let t3 = x6 * t2;
	let t4 = i7156d73922a7b8ca(l, lid0, live, x0, &mut (*x1), x5, t3, 4u32);
	x7 = lo(t4);
	let t5 = x6 * t2;
	let t6 = t5 + t2;
	let t7 = i7156d73922a7b8ca(l, lid0, live, x0, &mut (*x1), x5, t6, 4u32);
	x8 = lo(t7);
	let t8 = ifae9b95e5cbf8944(l, lid0, live, x0, &mut (*x1), 4u32);
	let t9 = splat(255u32);
	let t10 = t8 + t9;
	x9 = R(core::array::from_fn(|r| vshlq_u32(t10[r], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))));
	let t11 = x6 * t2;
	let t12 = x9 - t11;
	x10 = if09668606600aa7b(l, lid0, live, t2, t12);
	let t13: R<2> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))));
	let t14 = splat(3u32);
	x11 = t13 & t14;
	let t15 = Z2;
	let t16 = ceq_r(x11, t15);
	let mut t17 = Z2;
	let t18 = live & t16;
	let t19 = live & !t16;
	{
		t17 = bsl_r(t18, t15, t17);
	}
	if any(&t19) {
		let t20 = splat(1u32);
		let t21 = x11 - t20;
		let t22 = splat(2u32);
		let t23 = t22 * t21;
		let t24 = x7 + t23;
		let t25: R<2>;
		let t26 = bits(&t19);
		if t26.count_ones() <= 2 {
			let t27 = words2(t24);
			let t28 = words2(x8);
			let mut t29 = [0u32; 8];
			let mut t30 = t26;
			while t30 != 0 {
				let j = t30.trailing_zeros() as usize;
				t30 &= t30 - 1;
				let t31 = i27dadecff22edf84(l, lid0, splat(u32::MAX), t27[j], t28[j]);
				t29[j] = t31;
			}
			t25 = regs2(t29);
		} else {
			t25 = if09668606600aa7b(l, lid0, t19, t24, x8);
		}
		let t32 = i7156d73922a7b8ca(l, lid0, t19, x0, &mut (*x1), x4, t25, 2u32);
		let t33: R<2> = lo(t32);
		t17 = bsl_r(t19, t33, t17);
	}
	x12 = t17;
	let t34 = splat(2u32);
	let t35 = t34 * x11;
	let t36 = x7 + t35;
	let t37 = if09668606600aa7b(l, lid0, live, t36, x8);
	let t38 = i7156d73922a7b8ca(l, lid0, live, x0, &mut (*x1), x4, t37, 2u32);
	x13 = lo(t38);
	let t39 = t34 * x10;
	x14 = x7 + t39;
	x15 = x3 & t9;
	x16 = 9259542123273814144u64;
	let t40: R<2> = lo(x15);
	x17 = cat_w(t40, Z2) * splat64(72340172838076673u64);
	x18 = x12;
	x19 = x12;
	let mut t41 = live;
	loop {
		let t42 = clt_r(x19, x13);
		t41 = t41 & t42;
		if !any(&t41) { break; }
		let t43 = x14 + x19;
		let t44: R<2>;
		let t45 = bits(&t41);
		if t45.count_ones() <= 2 {
			let t46 = words2(t43);
			let t47 = words2(x8);
			let mut t48 = [0u32; 8];
			let mut t49 = t45;
			while t49 != 0 {
				let j = t49.trailing_zeros() as usize;
				t49 &= t49 - 1;
				let t50 = i27dadecff22edf84(l, lid0, splat(u32::MAX), t46[j], t47[j]);
				t48[j] = t50;
			}
			t44 = regs2(t48);
		} else {
			t44 = if09668606600aa7b(l, lid0, t41, t43, x8);
		}
		x20 = i7156d73922a7b8ca(l, lid0, t41, x0, &mut (*x1), x4, t44, 8u32);
		let t51 = x20 | splat64(x16);
		let t52 = x17 & splat64(!x16);
		x21 = t51 - t52;
		let t53: R<4> = R(core::array::from_fn(|r| vmvnq_u32(x20[r])));
		let t54 = t53 & x17;
		let t55 = x20 ^ x17;
		let t56 = !t55;
		let t57 = !x21;
		let t58 = t56 & t57;
		let t59 = t54 | t58;
		x22 = splat64(x16) & t59;
		x23 = x13 - x19;
		let t60 = splat(8u32);
		let t61 = cge_r(x23, t60);
		let mut t62 = Z4;
		let t63 = t41 & t61;
		let t64 = t41 & !t61;
		{
			t62 = bsl_w(t63, x22, t62);
		}
		{
			let t65 = t60 * x23;
			let t66: R<2> = lo(t65);
			let t67 = shlv64(splat64(1u64), t66);
			let t68 = t67 - splat64(1u64);
			let t69 = x22 & t68;
			t62 = bsl_w(t64, t69, t62);
		}
		let t70: R<2>;
		let t71 = bits(&t41);
		if t71.count_ones() <= 2 {
			let t72 = words4(t62);
			let mut t73 = [0u32; 8];
			let mut t74 = t71;
			while t74 != 0 {
				let j = t74.trailing_zeros() as usize;
				t74 &= t74 - 1;
				let t75 = i91cfb0dcbc0b2d23(l, lid0, splat(u32::MAX), (t72[8 + j] as u64) << 32 | t72[j] as u64);
				t73[j] = t75;
			}
			t70 = regs2(t73);
		} else {
			t70 = i4b09f1674e15d1ae(l, lid0, t41, t62);
		}
		let t76 = x18 + t70;
		x18 = bsl_r(t41, t76, x18);
		let t77 = t41 & live;
		x19 = x19 + t60;
	}
	x12 = x18;
	let t78 = ifae9b95e5cbf8944(l, lid0, live, x0, &mut (*x1), 16u32);
	let t79: R<2> = R(core::array::from_fn(|r| vshlq_u32(t78[r], vnegq_s32(vdupq_n_s32(((4u32.wrapping_mul(x2).wrapping_add(16u32) & 31u32) & 31) as i32)))));
	let t80 = splat(15u32);
	x24 = t79 & t80;
	let t81 = splat(1u32);
	let t82 = x10 - t81;
	let t83 = t34 * t82;
	let t84 = x7 + t83;
	let t85 = if09668606600aa7b(l, lid0, live, t84, x8);
	let t86 = i7156d73922a7b8ca(l, lid0, live, x0, &mut (*x1), x4, t85, 2u32);
	x25 = lo(t86);
	let t87 = x14 + x25;
	let t88 = x12 * x24;
	let t89 = t87 + t88;
	x26 = if09668606600aa7b(l, lid0, live, t89, x8);
	let t90 = i7156d73922a7b8ca(l, lid0, live, x0, &mut (*x1), x4, x26, 8u32);
	let t91 = icaf6156530ff21ea(l, lid0, live, x24);
	res = t90 & t91;
	return res;
}

/// `clif_f16_start`.
#[inline]
pub(super) unsafe fn ia509dae4e5390207(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i9fa008b4f0859a74(l, lid0, live, x0, x1, x2);
	let t1: u32 = (x1.wrapping_add((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	let t2 = splat(t1);
	res = if09668606600aa7b(l, lid0, live, t0, t2);
	return res;
}

/// `rl_col`.
pub(super) unsafe fn ia512dc333bf3c837(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = i4e5e03d51a50f3d7(l, lid0, live, x0, x1, 5u32);
	if ((t0) != (1u32)) {
		res = x2;
		return res;
	}
	let t1: u32;
	if ((x2) == (0u32)) {
		t1 = 0u32;
	} else {
		let t2: u32;
		if ((x2) == (1u32)) {
			t2 = 1u32;
		} else {
			t2 = 4294967295u32;
		}
		t1 = t2;
	}
	res = t1;
	return res;
}

/// `consolidate_digests_inner`.
pub(super) unsafe fn ia513324bcca4fef5(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	i8bd42ea3748d04fa(l, lid0, t15.as_ptr() as *const u8, 0u32, t19.as_ptr() as *const u8, 0u32, t22.as_ptr() as *const u8, 0u32, x13, x9, x10, arg8_x7);
}

