//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `k0_pass_keep_inner`.
pub(super) unsafe fn icd3ea3e153ca2778(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
		x23 = i9df818d002f3de21(l, lid0, splat(u32::MAX), x15, x22);
		x24 = 68u32;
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
				if (4u32) == 4u32 && ((x38.wrapping_mul(4u32).wrapping_add(420u32)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 {
					let t63 = (x15 as *const u8).add((x38.wrapping_mul(4u32).wrapping_add(420u32) as usize) * 1);
					t62 = R(core::array::from_fn(|r| vld1q_u32((t63 as *const u32).add(4 * r))));
				} else {
					let mut t64 = Z2;
					if ((x38.wrapping_mul(4u32).wrapping_add(420u32)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 {
						let t65 = (x15 as *const u8).add((x38.wrapping_mul(4u32).wrapping_add(420u32) as usize) * 1);
						let t66 = (4u32 as usize) * 1;
						t64 = ldj_u32(|j| t65.add(j * t66) as *const u8);
					} else {
						let t67: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x38.wrapping_mul(4u32).wrapping_add(420u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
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
					if (4u32) == 4u32 && ((x38.wrapping_mul(4u32).wrapping_add(420u32)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t71) {
						let t86 = (x15 as *const u8).add((x38.wrapping_mul(4u32).wrapping_add(420u32) as usize) * 1);
						t85 = R(core::array::from_fn(|r| vld1q_u32((t86 as *const u32).add(4 * r))));
					} else {
						let mut t87 = Z2;
						if ((x38.wrapping_mul(4u32).wrapping_add(420u32)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t71) {
							let t88 = (x15 as *const u8).add((x38.wrapping_mul(4u32).wrapping_add(420u32) as usize) * 1);
							let t89 = (4u32 as usize) * 1;
							t87 = ldj_u32(|j| t88.add(j * t89) as *const u8);
						} else {
							let t90: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x38.wrapping_mul(4u32).wrapping_add(420u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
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
					let t156 = i0cd99ce751f6e9a5(l, lid0, splat(u32::MAX), x15, x22, x23, t155, x52);
					let t157 = i0cd99ce751f6e9a5(l, lid0, splat(u32::MAX), x15, x22, x23, x50, x52);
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
								let t209 = i21c158dbd155397e(l, lid0, splat(u32::MAX), x15, x22, x23, t206[j], x52);
								t207[j] = t209;
							}
							t204 = regs2(t207);
						} else {
							t204 = i0cd99ce751f6e9a5(l, lid0, t168, x15, x22, x23, t203, x52);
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
								let t215 = i21c158dbd155397e(l, lid0, splat(u32::MAX), x15, x22, x23, t212[j], x52);
								t213[j] = t215;
							}
							t210 = regs2(t213);
						} else {
							t210 = i0cd99ce751f6e9a5(l, lid0, t168, x15, x22, x23, x50, x52);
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
		x23 = i9df818d002f3de21(l, lid0, live, x15, x22);
		x24 = 68u32;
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
				if (4u32) == 4u32 && ((x38.wrapping_mul(4u32).wrapping_add(420u32)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t314) {
					let t329 = (x15 as *const u8).add((x38.wrapping_mul(4u32).wrapping_add(420u32) as usize) * 1);
					t328 = R(core::array::from_fn(|r| vld1q_u32((t329 as *const u32).add(4 * r))));
				} else {
					let mut t330 = Z2;
					if ((x38.wrapping_mul(4u32).wrapping_add(420u32)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t314) {
						let t331 = (x15 as *const u8).add((x38.wrapping_mul(4u32).wrapping_add(420u32) as usize) * 1);
						let t332 = (4u32 as usize) * 1;
						t330 = ldj_u32(|j| t331.add(j * t332) as *const u8);
					} else {
						let t333: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x38.wrapping_mul(4u32).wrapping_add(420u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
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
							let t412 = i21c158dbd155397e(l, lid0, splat(u32::MAX), x15, x22, x23, t409[j], x52);
							t410[j] = t412;
						}
						t407 = regs2(t410);
					} else {
						t407 = i0cd99ce751f6e9a5(l, lid0, t371, x15, x22, x23, t406, x52);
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
							let t418 = i21c158dbd155397e(l, lid0, splat(u32::MAX), x15, x22, x23, t415[j], x52);
							t416[j] = t418;
						}
						t413 = regs2(t416);
					} else {
						t413 = i0cd99ce751f6e9a5(l, lid0, t371, x15, x22, x23, x50, x52);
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

/// `clif_f16_end_of`.
#[inline]
pub(super) unsafe fn icd53d20c0589f8cb(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 27], x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i43a25736b1bd76fb(l, lid0, live, x0, &mut (*x1), x2);
	res = i9695fdf0c595baee(l, lid0, live, x0, &mut (*x1), x2, t0);
	return res;
}

/// `scan_marked`.
pub(super) unsafe fn icd652ada8d801c58(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<2>, mut x3: R<2>) -> R<2> {
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(2u32);
	let t1 = x2 + t0;
	let t2 = clt_r(x3, t1);
	let t3 = live & t2;
	{
		let t4 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t3, t4, res);
		live = live & !t3;
	}
	if any(&live) {
		let t5 = x2 + t0;
		x3 = x3 - t5;
		let t6: R<2> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vdupq_n_s32(-1))));
		let t7: R<4>;
		let t8 = bits(&live);
		if t8.count_ones() <= 2 {
			let t9 = words2(t6);
			let mut t10 = [0u32; 16];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i615bbdcd81715c06(l, lid0, splat(u32::MAX), x0, t9[j]);
				let t13: u64 = t12;
				t10[j] = t13 as u32;
				t10[8 + j] = (t13 >> 32) as u32;
			}
			t7 = regs4(t10);
		} else {
			let t14 = splat64(x0 as usize as u64);
			t7 = icfb064eb423a1332(l, lid0, live, t14, t6);
		}
		let t15: R<2> = lo(t7);
		let t16: R<2> = R(core::array::from_fn(|r| vandq_u32(x3[r], vdupq_n_u32(1u32))));
		let t17 = splat(4u32);
		let t18 = t17 * t16;
		let t19 = t15 + t18;
		let t20 = ix_on(live, t19);
		x4 = ld_u32(x1 as *const u8, t20, 1);
		let t21: R<2> = R(core::array::from_fn(|r| vandq_u32(x3[r], vdupq_n_u32(1u32))));
		let t22 = splat(1u32);
		let t23 = ceq_r(t21, t22);
		let mut t24 = Z2;
		let t25 = live & t23;
		let t26 = live & !t23;
		{
			let t27 = splat(4294967295u32);
			let t28 = ceq_r(x4, t27);
			let t29: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t28[r])));
			t24 = bsl_r(t25, t29, t24);
		}
		{
			let t30 = splat(4294967295u32);
			let t31 = ceq_r(x4, t30);
			let t32 = splat(4294967294u32);
			let t33 = ceq_r(x4, t32);
			let t34 = t31 | t33;
			let t35: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t34[r])));
			t24 = bsl_r(t26, t35, t24);
		}
		let t36 = tst_r(t24, t24);
		res = bsl_r(live, t36, res);
		live = live & !live;
	}
	res
}

/// `sk_unzigzag`.
#[inline]
pub(super) unsafe fn icd685fd906a1fa87(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = shr64(x0, 1u64 as u32);
	let t1 = splat(1u32);
	let t2 = lo(x0) & t1;
	let t3 = splat64(0u64) - cat_w(t2, Z2);
	res = t0 ^ t3;
	return res;
}

/// `consolidate_count_inner`.
pub(super) unsafe fn icd972a65336d2997(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x16_0: *const u8 = core::ptr::null();
	let mut x16_24: u32 = 0;
	let mut x16_28: u32 = 0;
	let mut x16_32: u32 = 0;
	let mut x15_44: u32 = 0;
	let mut x22 = Z2;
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
	let t15 = idd32b09375fe1f49(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 1i32 != 0);
	x15_44 = (t15.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
	let t16 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = i8011cc25480912c7(l, lid0, splat(u32::MAX), t16, x15_44);
	x16_0 = (t17.as_ptr() as *const *const u8).read_unaligned();
	x16_24 = (t17.as_ptr().wrapping_add(24) as *const u32).read_unaligned();
	x16_28 = (t17.as_ptr().wrapping_add(28) as *const u32).read_unaligned();
	x16_32 = (t17.as_ptr().wrapping_add(32) as *const u32).read_unaligned();
	x17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = 0u32;
	x19 = 0u32;
	x20 = 0u32;
	loop {
		if !(x20 < 64u32) { break; }
		x21 = x9.wrapping_add(x13.wrapping_mul(64u32).wrapping_add(x20));
		let t18 = iota(x9.wrapping_add(x20));
		let t19 = splat(64u32);
		let t20 = clt_r(t18, t19);
		let t21 = iota(x21);
		let t22 = splat(x15_44);
		let t23 = clt_r(t21, t22);
		let t24 = t20 & t23;
		let mut t25 = Z2;
		let t26 = !t24;
		if any(&t24) {
			let t27: R<2>;
			if (4u32) == 4u32 && ((x21.wrapping_mul(4u32).wrapping_add(x16_24)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t24) {
				let t28 = (x16_0 as *const u8).add((x21.wrapping_mul(4u32).wrapping_add(x16_24) as usize) * 1);
				t27 = R(core::array::from_fn(|r| vld1q_u32((t28 as *const u32).add(4 * r))));
			} else {
				let mut t29 = Z2;
				if ((x21.wrapping_mul(4u32).wrapping_add(x16_24)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t24) {
					let t30 = (x16_0 as *const u8).add((x21.wrapping_mul(4u32).wrapping_add(x16_24) as usize) * 1);
					let t31 = (4u32 as usize) * 1;
					t29 = ldj_u32(|j| t30.add(j * t31) as *const u8);
				} else {
					let t32: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x21.wrapping_mul(4u32).wrapping_add(x16_24)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
					let t33 = ix_on(t24, t32);
					t29 = ld_u32(x16_0 as *const u8, t33, 1);
				}
				t27 = t29;
			}
			t25 = bsl_r(t24, t27, t25);
		}
		{
			let t34 = splat(0i32 as u32);
			t25 = bsl_r(t26, t34, t25);
		}
		x22 = t25;
		let t35 = splat(0i32 as u32);
		let t36 = cne_r(x22, t35);
		let mut t37 = Z2;
		let t38 = !t36;
		{
			let t39 = splat(1u32);
			t37 = bsl_r(t36, t39, t37);
		}
		{
			let t40 = Z2;
			t37 = bsl_r(t38, t40, t37);
		}
		let t41 = i095ce40603a4dd25(l, lid0, splat(u32::MAX), t37, x9, x10, arg8);
		x18 = x18.wrapping_add(t41);
		let t42: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x22[r]), vreinterpretq_s32_u32(t35[r]))));
		let mut t43 = Z2;
		let t44 = !t42;
		{
			let t45 = splat(1u32);
			t43 = bsl_r(t42, t45, t43);
		}
		{
			let t46 = Z2;
			t43 = bsl_r(t44, t46, t43);
		}
		let t47 = i095ce40603a4dd25(l, lid0, splat(u32::MAX), t43, x9, x10, arg8);
		x19 = x19.wrapping_add(t47);
		x20 = x20.wrapping_add(x10);
	}
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t48 = iota(x9);
		let t49 = Z2;
		let t50 = ceq_r(t48, t49);
		let t51 = live & t50;
		{
			if any(&t51) { (x16_0.wrapping_add((x16_28.wrapping_add(4u32.wrapping_mul(x13)) as u64) as usize) as *mut u32).write_unaligned(x18); }
			if any(&t51) { (x16_0.wrapping_add((x16_32.wrapping_add(4u32.wrapping_mul(x13)) as u64) as usize) as *mut u32).write_unaligned(x19); }
		}
	}
}

/// `own_len`.
pub(super) unsafe fn icda1be88ed5ea6a8(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(24u64 as usize) as *const u8, t1, 120);
	let t3 = tst_r(t2, t2);
	let mut t4 = Z2;
	let t5 = live & t3;
	let t6 = live & !t3;
	if any(&t5) {
		let t7 = ix_on(t5, t0);
		let t8 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t7, 120);
		let t9 = t8 + splat64(4u64);
		let t10 = lda_u32(t9, t5);
		t4 = bsl_r(t5, t10, t4);
	}
	if any(&t6) {
		let t11 = ix_on(t6, t0);
		let t12 = ld_u64(x0b as *const u8, t11, 120);
		let t13 = ix_on(t6, t0);
		let t14 = ld_u32(x0b.wrapping_add(16u64 as usize) as *const u8, t13, 120);
		let t15: R<2>;
		let t16 = bits(&t6);
		if t16.count_ones() <= 2 {
			let t17 = words4(t12);
			let t18 = words2(t14);
			let mut t19 = [0u32; 8];
			let mut t20 = t16;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = iab27b13fd62717fc(l, lid0, splat(u32::MAX), ((t17[8 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8, t18[j]);
				t19[j] = t21;
			}
			t15 = regs2(t19);
		} else {
			t15 = if7097fcf22841b78(l, lid0, t6, t12, t14);
		}
		t4 = bsl_r(t6, t15, t4);
	}
	res = t4;
	return res;
}

/// `wv_step`.
pub(super) unsafe fn ice037572c33bfb1c(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = i62155d9512bf46fa(l, lid0, live, x0, x1);
	x4 = (x0.wrapping_add((x3.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
	x5 = x3.wrapping_add(48u32);
	x6 = 0u32;
	loop {
		let mut t0: bool = x6 < x2;
		if t0 {
			t0 = x6 < x4;
		}
		if !t0 { break; }
		x5 = x5.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul((x0.wrapping_add((x5.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned()))));
		let t1 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = x5;
	return res;
}

/// `sk_sat_mul`.
pub(super) unsafe fn ice0ab666fb82e7e9(l: &Launch, lid0: u32, k: R<2>, x0: u64, x1: u64) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	let mut t0: bool = x0 != 0u64;
	if t0 {
		t0 = x1 > 18446744073709551615u64.checked_div(x0).unwrap_or(0);
	}
	let t1: u64;
	if t0 {
		t1 = 18446744073709551615u64;
	} else {
		t1 = x0.wrapping_mul(x1);
	}
	res = t1;
	return res;
}

/// `sk_remove`.
pub(super) unsafe fn ice0d748c78a3f8e3(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, mut x2: u64) {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u64 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x4, mut x5, mut x11, mut x12] = [Z2; 4];
	let mut x3 = Z4;
	let mut live = k;
	if !any(&live) { return; }
	let t0: u64;
	if ((x2) < ((x0 as *const u64).read_unaligned())) {
		t0 = x2;
	} else {
		t0 = (x0 as *const u64).read_unaligned();
	}
	x2 = t0;
	if ((x2) == (0u64)) {
		return;
	}
	x3 = ia759442367c80db3(l, lid0, live, x1);
	x4 = id3920262b53e903a(l, lid0, live, x3);
	x5 = i43d0fbee369d1fce(l, lid0, live, x3);
	iee4d143567b94949(l, lid0, live, x0, x3, (x2 as i64).wrapping_neg());
	(x0 as *mut u64).write_unaligned((x0 as *const u64).read_unaligned().wrapping_sub(x2));
	if (((x0.wrapping_add(8usize) as *const u64).read_unaligned()) == (2u64)) {
		i5e79fc73b24d01df(l, lid0, live, x0, x1, x2);
	} else {
		if (((x0.wrapping_add(8usize) as *const u64).read_unaligned()) == (1u64)) {
			ifbf9035fa4b2c381(l, lid0, live, x0, x1, x2);
		} else {
			if (((x0.wrapping_add(8usize) as *const u64).read_unaligned()) == (0u64)) {
				let t1 = i69fb0dbee3ba0dd2(l, lid0, live, x0, x1, x2 as i64);
				let t2 = ne64(t1, splat64(0i64 as u64));
				let t3 = live & t2;
				{
					live = live & !t3;
				}
				if any(&live) {
					x6 = 0u32;
					loop {
						if !(x6 < 256u32) { break; }
						(x0.wrapping_add(80usize).wrapping_add((x6 as u64) as usize) as *mut u8).write_unaligned(0u8);
						let t4 = x6;
						x6 = x6.wrapping_add(1u32);
					}
					x7 = 0u32;
					't5: loop {
						if !((x7 as u64) < (x0.wrapping_add(16usize) as *const u64).read_unaligned()) { break; }
						't6: {
							if (((x0.wrapping_add(1360usize).wrapping_add((((x7) as u64)).wrapping_mul(16u64) as usize).wrapping_add((1u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()) <= (0i64)) {
								break 't6;
							}
							let t7: i64 = (x0.wrapping_add(1360usize).wrapping_add((x7 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
							x8 = i82d5e9f9a24ae36f(l, lid0, live, t7);
							x9 = i9c95cad1ff42e2de(l, lid0, live, x8);
							x10 = i57e3d928ef3cb995(l, lid0, live, x8);
							if ((x10) > ((((x0.wrapping_add(80usize).wrapping_add(((x9) as u64) as usize) as *const u8).read_unaligned()) as u32))) {
								(x0.wrapping_add(80usize).wrapping_add((x9 as u64) as usize) as *mut u8).write_unaligned(x10 as u8);
							}
						}
						let t8 = x7;
						x7 = x7.wrapping_add(1u32);
					}
				}
			} else {
				x11 = ib0878767ac240d2f(l, lid0, live, x4, x5);
				let t9 = ix_on(live, x11);
				let t10 = x0.wrapping_add(51536usize) as *const u32;
				let mut t11 = Z2;
				let t12 = words2(t9);
				t11 = ldj_u32(|j| t10.add(t12[j] as usize) as *const u8);
				let t13 = splat(x2 as u32);
				let t14 = cgt_r(t11, t13);
				let mut t15 = Z2;
				let t16 = live & t14;
				let t17 = live & !t14;
				if any(&t16) {
					let t18 = ix_on(t16, x11);
					let t19 = x0.wrapping_add(51536usize) as *const u32;
					let mut t20 = Z2;
					let t21 = words2(t18);
					t20 = ldj_u32(|j| t19.add(t21[j] as usize) as *const u8);
					let t22 = splat(x2 as u32);
					let t23 = t20 - t22;
					t15 = bsl_r(t16, t23, t15);
				}
				{
					let t24 = Z2;
					t15 = bsl_r(t17, t24, t15);
				}
				let t25 = words2(x11);
				stj_u32(live, t15, |j| (x0.wrapping_add(51536usize) as *mut u32).add(t25[j] as usize) as *mut u8);
				let t26 = splat(32u32);
				let t27 = clt_r(x5, t26);
				let mut t28 = Z2;
				let t29 = live & t27;
				let t30 = live & !t27;
				{
					t28 = bsl_r(t29, x5, t28);
				}
				{
					t28 = bsl_r(t30, t26, t28);
				}
				x12 = t28;
				let t31 = ix_on(live, x11);
				let t32 = x0.wrapping_add(51536usize) as *const u32;
				let mut t33 = Z2;
				let t34 = words2(t31);
				t33 = ldj_u32(|j| t32.add(t34[j] as usize) as *const u8);
				let t35 = Z2;
				let t36 = ceq_r(t33, t35);
				let t37 = ix_on(live, x4);
				let t38 = ld_u8(x0.wrapping_add(80usize) as *const u8, t37, 1);
				let t39 = cge_r(x12, t38);
				let t40 = t36 & t39;
				let t41 = live & t40;
				if any(&t41) {
					let t42 = i8023114378e37f59(l, lid0, t41, x0, x4);
					let t43 = words2(x4);
					stj_u8(t41, t42, |j| (x0.wrapping_add(80usize) as *mut u8).add(t43[j] as usize * 1));
				}
			}
		}
	}
}

/// `sk_bucket`.
#[inline]
pub(super) unsafe fn ice2ec0769c6f4f4a(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = shr64(x0, 8u64 as u32);
	let t1 = splat(255u32);
	res = lo(t0) & t1;
	return res;
}

/// `wv_held_before`.
#[inline]
pub(super) unsafe fn ice4bd5b9adead84d(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: R<2>, x4: R<2>, x5: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat64(x1 as usize as u64);
	let t1 = iac98e9ce7091c25a(l, lid0, live, t0, x5, 2u32);
	res = ic930150d6ba5c3a4(l, lid0, live, arg0, x2, x3, x4, t1);
	return res;
}

/// `ch_loc`.
#[inline]
pub(super) unsafe fn ice59b9c68fba87dd(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<2>, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0: R<2> = R(core::array::from_fn(|r| vshlq_u32(x1[r], vdupq_n_s32((8u32 & 31) as i32))));
	let t1 = x0 | t0;
	let t2 = splat(x2.wrapping_shl(16u32 as u32));
	res = t1 | t2;
	return res;
}

/// `wv_holds`.
pub(super) unsafe fn ice771fcb7c81a1e2(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: i64, x3: *const u8, x4: u32, x5: u32) -> R<2> {
	let mut x8: u32 = 0;
	let [mut x6, mut x7] = [Z4; 2];
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	let t0 = i810d499c41928af9(l, lid0, splat(u32::MAX), x5, 0u32);
	x6 = id8ca0cc452a728e2(l, lid0, splat(u32::MAX), x0, x1, x2, x3, x4, t0);
	let t1 = i810d499c41928af9(l, lid0, splat(u32::MAX), x5, 1u32);
	x7 = id8ca0cc452a728e2(l, lid0, splat(u32::MAX), x0, x1, x2, x3, x4, t1);
	x8 = ifb066e14d7cc12e7(l, lid0, splat(u32::MAX), x0, x5);
	if ((x8) == (0u32)) {
		res = eq64(x6, x7);
		return res;
	}
	if ((x8) == (1u32)) {
		res = ne64(x6, x7);
		return res;
	}
	if ((x8) == (2u32)) {
		res = lt64s(x6, x7);
		return res;
	}
	if ((x8) == (3u32)) {
		res = ge64s(x7, x6);
		return res;
	}
	if ((x8) == (4u32)) {
		res = lt64s(x7, x6);
		return res;
	}
	res = ge64s(x6, x7);
	return res;
}

/// `delta_sort_from`.
pub(super) unsafe fn ice860f928a9372d0(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if (((x0.wrapping_add((((x1).wrapping_add(4u32)) as u64) as usize) as *const u32).read_unaligned()) != (0u32)) {
		t0 = x3;
	} else {
		t0 = x2;
	}
	res = t0;
	return res;
}

/// `rel_put`.
#[inline]
pub(super) unsafe fn icebc6bd4484b74ed(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>, x3: u32, x4: R<4>) {
	let mut live = k;
	let t0 = splat(40u32);
	let t1 = x1 + t0;
	let t2 = i7f76bbd538fb5359(l, lid0, live, x0, t1, x2, x3, x4);
}

/// `ukl_atomic_or`.
#[inline]
pub(super) unsafe fn icec81c4cac42541e(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: R<2>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let (mut t0, mut t1, mut t2, mut t3) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
	for r in 0..2 { vst1q_u32(t0.as_mut_ptr().add(4 * r), live[r]); vst1q_u32(t1.as_mut_ptr().add(4 * r), x0i[r]); vst1q_u32(t2.as_mut_ptr().add(4 * r), x1[r]); }
	for j in 0..8 { if t0[j] != 0 { t3[j] = AtomicU32::from_ptr((x0b as *mut u8).add(t1[j] as usize * 1) as *mut u32).fetch_or(t2[j], Relaxed); } }
	res = R([vld1q_u32(t3.as_ptr().add(0)), vld1q_u32(t3.as_ptr().add(4))]);
	return res;
}

/// `wv_head_col`.
pub(super) unsafe fn icec960d58fa8060e(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: R<2>, x8: R<2>, x9: u32) -> R<4> {
	let mut x11: u32 = 0;
	let mut x10 = Z2;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat64(x6 as usize as u64);
	let t1 = Z2;
	let t2 = i3440cf059c1b5924(l, lid0, live, t0, x7, t1);
	let t3 = ix_on(live, t2);
	let t4 = ld_u32(x6 as *const u8, t3, 1);
	let t5 = i5ea6efd146c1e7fe(l, lid0, live, x1, t4);
	let t6 = cne_r(t5, t1);
	let t7 = live & t6;
	if any(&t7) {
		let t8 = splat64(x4 as usize as u64);
		let t9 = i4a6e63972c54adba(l, lid0, t7, arg0, x1, t8, x6, x7, x5);
		let t10: R<2>;
		let t11 = bits(&t7);
		if t11.count_ones() <= 2 {
			let t12 = words2(x8);
			let mut t13 = [0u32; 8];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i810d499c41928af9(l, lid0, splat(u32::MAX), t12[j], x9);
				t13[j] = t15;
			}
			t10 = regs2(t13);
		} else {
			let t16 = splat(x9);
			t10 = ia1359a0fdae0f49b(l, lid0, t7, x8, t16);
		}
		let t17 = i3a3d3e0f6ccef6ce(l, lid0, t7, t9.as_ptr(), t10);
		res = bsl_w(t7, t17, res);
		live = live & !t7;
	}
	if any(&live) {
		let t18: R<2>;
		let t19 = bits(&live);
		if t19.count_ones() <= 2 {
			let t20 = words2(x7);
			let mut t21 = [0u32; 8];
			let mut t22 = t19;
			while t22 != 0 {
				let j = t22.trailing_zeros() as usize;
				t22 &= t22 - 1;
				let t23 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x6, t20[j], 1u32);
				t21[j] = t23;
			}
			t18 = regs2(t21);
		} else {
			let t24 = splat64(x6 as usize as u64);
			let t25 = splat(1u32);
			t18 = i3440cf059c1b5924(l, lid0, live, t24, x7, t25);
		}
		let t26 = ix_on(live, t18);
		x10 = ld_u32(x6 as *const u8, t26, 1);
		let t27 = i92966c271da297b0(l, lid0, live, arg0, x2, x10, x3);
		let t28: R<4>;
		let t29 = bits(&live);
		if t29.count_ones() <= 2 {
			let t30 = words2(x10);
			let mut t31 = [0u32; 16];
			let mut t32 = t29;
			while t32 != 0 {
				let j = t32.trailing_zeros() as usize;
				t32 &= t32 - 1;
				let t33 = i3fb2d955a343f832(l, lid0, splat(u32::MAX), x2, t30[j]);
				let t34: u64 = t33 as u64;
				t31[j] = t34 as u32;
				t31[8 + j] = (t34 >> 32) as u32;
			}
			t28 = regs4(t31);
		} else {
			t28 = i0f38248479890c42(l, lid0, live, x2, x10);
		}
		let t35: R<2>;
		let t36 = bits(&live);
		if t36.count_ones() <= 2 {
			let t37 = words2(x8);
			let mut t38 = [0u32; 8];
			let mut t39 = t36;
			while t39 != 0 {
				let j = t39.trailing_zeros() as usize;
				t39 &= t39 - 1;
				let t40 = i810d499c41928af9(l, lid0, splat(u32::MAX), t37[j], x9);
				t38[j] = t40;
			}
			t35 = regs2(t38);
		} else {
			let t41 = splat(x9);
			t35 = ia1359a0fdae0f49b(l, lid0, live, x8, t41);
		}
		let t42: R<4>;
		let t43 = bits(&live);
		if t43.count_ones() <= 2 {
			let t44 = words4(t28);
			let t45 = words2(x7);
			let t46 = words2(t35);
			let mut t47 = [0u32; 16];
			let mut t48 = t43;
			while t48 != 0 {
				let j = t48.trailing_zeros() as usize;
				t48 &= t48 - 1;
				let t49 = id8ca0cc452a728e2(l, lid0, splat(u32::MAX), x1, t27.as_ptr(), ((t44[8 + j] as u64) << 32 | t44[j] as u64) as i64, x6, t45[j], t46[j]);
				t47[j] = vgetq_lane_u32::<0>(t49[0]);
				t47[8 + j] = vgetq_lane_u32::<0>(t49[2]);
			}
			t42 = regs4(t47);
		} else {
			let t50 = splat64(t27.as_ptr() as usize as u64);
			t42 = i93e420f144ec6cbe(l, lid0, live, x1, t50, t28, x6, x7, t35);
		}
		res = bsl_w(live, t42, res);
		live = live & !live;
	}
	res
}

/// `consolidate_xpasses_more`.
pub(super) unsafe fn iced739c792b8e4de(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> bool {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: bool = false;
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	let t0 = idd32b09375fe1f49(l, lid0, splat(u32::MAX), arg0, x1, x2, 1i32 != 0);
	let t1 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, splat(u32::MAX), t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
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

/// `probe_col`.
pub(super) unsafe fn icf0024cbfeca44f8(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(112u64);
	let t1 = lda_u64(t0, live);
	let t2 = splat(4u32);
	let t3 = t2 * x1;
	let t4: R<2> = lo(t3);
	let t5 = shrv64(t1, t4);
	let t6: R<2> = lo(t5);
	let t7 = splat(15u32);
	res = t6 & t7;
	return res;
}

/// `chunks_hold`.
#[inline]
pub(super) unsafe fn icf1c6ce9c599e276(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: u32) -> u64 {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	x2 = x0.checked_div(4u32).unwrap_or(0);
	let t0 = iee58707c3c356a0e(l, lid0, live, x0, x1);
	res = 1u64.wrapping_shl((x2 as u64) as u32).wrapping_sub(1u64).wrapping_shl((x1 as u64) as u32).wrapping_add((x0.checked_rem(4u32).unwrap_or(0) as u64).wrapping_mul(t0));
	return res;
}

/// `rr_of`.
pub(super) unsafe fn icf228d49ee844fbc(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<4>, x3: R<4>, x4: R<4>, x5: R<4>, x6: *const u8) -> [[u8; 168]; 8] {
	let mut x7 = [[0u8; 168]; 8];
	let mut live = k;
	let mut res: [[u8; 168]; 8] = [[0u8; 168]; 8];
	if !any(&live) { return res; }
	let t0 = x0 + x1;
	let t1 = iota(0u32);
	let t2 = words2(t1);
	stj_u64(live, t0, |j| ((x7.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 168));
	let t3 = x2 + x3;
	let t4 = words2(t1);
	stj_u64(live, t3, |j| ((x7.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t4[j] as usize * 168));
	let t5 = words2(t1);
	stj_u64(live, x5, |j| ((x7.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t5[j] as usize * 168));
	let t6 = splat64(x6 as usize as u64);
	let t7 = words2(t1);
	stj_u64(live, t6, |j| ((x7.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t7[j] as usize * 168));
	let t8 = ix_on(live, t1);
	let t9 = ld_u64((x7.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t8, 168);
	let t10: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(168))));
	let t11: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(168))));
	let t12 = cat_w(lo(t10), lo(t11));
	let t13 = splat64((x7.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as usize as u64) + t12;
	let t14 = cat_w(lo(t13), hi(t13));
	i9b2a1f29c1efe9b5(l, lid0, live, t9, x4, t14);
	for j in 0..8 { { res[j] = (((x7.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168)) as *const [u8; 168]).read_unaligned(); } }
	return res;
}

/// `consolidate_header_items_inner`.
pub(super) unsafe fn icf367116f450cdae(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i0585a0490821cf16(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i0585a0490821cf16(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `ch_view_node_col`.
pub(super) unsafe fn icf4397005e52595b(l: &Launch, lid0: u32, k: R<2>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0: u32;
	if ((x0) == (2u32)) {
		t0 = 3u32;
	} else {
		let t1: u32;
		if ((x0) == (3u32)) {
			t1 = 2u32;
		} else {
			let t2: u32;
			if ((x0) == (6u32)) {
				t2 = 4294967295u32;
			} else {
				t2 = 1u32;
			}
			t1 = t2;
		}
		t0 = t1;
	}
	res = t0;
	return res;
}

/// `merge_encsum_inner`.
pub(super) unsafe fn icf67607833205996(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		i7ade6c3257ee762b(l, lid0, live, t20.as_ptr() as *const u8, 0u32, x10);
	}
}

/// `pcol_whole`.
pub(super) unsafe fn icf7fba870d0e9c63(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
	let mut x2 = Z2;
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(0u64);
	x2 = lda_u32(t0, live);
	let t1 = x0 + splat64(8u64);
	x3 = i1f97cc149e811899(l, lid0, live, t1, x1);
	let t2 = Z2;
	let t3 = ceq_r(x2, t2);
	let mut t4 = Z4;
	let t5 = live & t3;
	let t6 = live & !t3;
	{
		t4 = bsl_w(t5, x3, t4);
	}
	if any(&t6) {
		let t7: R<2> = lo(x2);
		let t8 = shlv64(x3, t7);
		let t9 = x0 + splat64(72u64);
		let t10: R<4>;
		let t11 = bits(&t6);
		if t11.count_ones() <= 2 {
			let t12 = words4(t9);
			let t13 = words2(x1);
			let mut t14 = [0u32; 16];
			let mut t15 = t11;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i858d8ff0e83197a8(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as u64 as usize as *const u8, t13[j]);
				let t17: u64 = t16 as u64;
				t14[j] = t17 as u32;
				t14[8 + j] = (t17 >> 32) as u32;
			}
			t10 = regs4(t14);
		} else {
			t10 = i1f97cc149e811899(l, lid0, t6, t9, x1);
		}
		let t18 = t8 | t10;
		t4 = bsl_w(t6, t18, t4);
	}
	res = t4;
	return res;
}

/// `rr_sym_at`.
#[inline]
pub(super) unsafe fn icfb064eb423a1332(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = splat(8u32);
	let t1 = t0 * x1;
	let t2 = splat(328u32);
	let t3 = t2 + t1;
	res = cat_w(lo(t3), Z2);
	return res;
}

/// `wave_filter_count_inner`.
pub(super) unsafe fn icfb737db97ecd28c(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		x13 = ib23290c7d4749a89(l, lid0, live, x11, t11, x12, x10, (arg2 as *const u32).read_unaligned(), 5u32);
		let t12 = splat(4294967295u32);
		let t13 = ceq_r(x13, t12);
		let t14 = live & t13;
		{
			live = live & !t14;
		}
		if any(&live) {
			let t15 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t16 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t17 = i3155d5f1660c1e67(l, lid0, live, arg1, t15, t16, 8u32, (arg2.wrapping_add(12usize) as *const u32).read_unaligned(), (arg2.wrapping_add(8usize) as *const u32).read_unaligned());
			let t18 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t19 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t20 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t21 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x15 = i7e64ed4ba6b8268e(l, lid0, live, arg0, x11, t18, t19, t20, t21, t17.as_ptr(), x12, x10, x13, 5u32);
			let t22 = splat(1342177280u32);
			let t23 = t22 | x15;
			let t24 = splat64(x12 as usize as u64);
			let t25 = splat(3u32);
			let t26 = i3440cf059c1b5924(l, lid0, live, t24, t0, t25);
			let t27 = words2(t26);
			stj_u32(live, t23, |j| (x12 as *mut u8).add(t27[j] as usize * 1));
		}
	}
}

/// `ord_place_pass`.
pub(super) unsafe fn icfd54ded0cd01f50(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: *const u8, x4: u32, x5: u32, x6: u32, x7: u32) {
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x8 = ice860f928a9372d0(l, lid0, live, x1, x2, x4, x5);
	x9 = ic69443f126937187(l, lid0, live, x1, x2, x4, x5);
	let t0: R<2>;
	if (4u32) == 4u32 && ((x7.wrapping_mul(4u32).wrapping_add(x8)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
		let t1 = (x3 as *const u8).add((x7.wrapping_mul(4u32).wrapping_add(x8) as usize) * 1);
		t0 = R(core::array::from_fn(|r| vld1q_u32((t1 as *const u32).add(4 * r))));
	} else {
		let mut t2 = Z2;
		if ((x7.wrapping_mul(4u32).wrapping_add(x8)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
			let t3 = (x3 as *const u8).add((x7.wrapping_mul(4u32).wrapping_add(x8) as usize) * 1);
			let t4 = (4u32 as usize) * 1;
			t2 = ldj_u32(|j| t3.add(j * t4) as *const u8);
		} else {
			let t5: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x7.wrapping_mul(4u32).wrapping_add(x8)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
			let t6 = ix_on(live, t5);
			t2 = ld_u32(x3 as *const u8, t6, 1);
		}
		t0 = t2;
	}
	let t7 = ide0d4114c2118a8c(l, lid0, live, x0, x3, x8, x6, (x1.wrapping_add((x2 as u64) as usize) as *const u32).read_unaligned(), x7);
	let t8 = splat(4u32);
	let t9 = t8 * t7;
	let t10 = splat(x9);
	let t11 = t10 + t9;
	let t12 = words2(t11);
	stj_u32(live, t0, |j| (x3 as *mut u8).add(t12[j] as usize * 1));
}

/// `wave_head_count_items_n`.
#[inline]
pub(super) unsafe fn id00edba513386468(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = ib088d4c63183690b(l, lid0, live, t0);
	return res;
}

/// `fx_checked_here`.
pub(super) unsafe fn id01722adfde3ed3b(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(36usize) as *const u32).read_unaligned();
    let a3: u32 = (x0.wrapping_add(40usize) as *const u32).read_unaligned();
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = t0 * x1;
	let t2 = splat(5u32);
	let t3 = t1 + t2;
	let t4 = splat(4u32);
	let t5 = t4 * t3;
	let t6 = splat(480u32);
	let t7 = t6 + t5;
	let t8 = ix_on(live, t7);
	x2 = ld_u32(a0 as *const u8, t8, 1);
	let mut t9: bool = a1 == 4u32;
	if t9 {
		t9 = a2 == 1u32;
	}
	if t9 {
		let t10 = splat(1u32);
		let t11 = ceq_r(x2, t10);
		let t12 = t0 * x1;
		let t13 = t12 + t4;
		let t14 = t4 * t13;
		let t15 = t6 + t14;
		let t16 = ix_on(live, t15);
		let t17 = ld_u32(a0 as *const u8, t16, 1);
		let t18 = splat(a3);
		let t19 = ceq_r(t17, t18);
		res = t11 & t19;
		return res;
	}
	if ((a1) == (4u32)) {
		let t20 = splat(3u32);
		res = ceq_r(x2, t20);
		return res;
	}
	let t21 = Z2;
	res = ceq_r(x2, t21);
	return res;
}

/// `wv_list`.
#[inline]
pub(super) unsafe fn id0261111f972eda2(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(((x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned().wrapping_add(4u32.wrapping_mul(x2)) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `anti_rows_header_items_inner`.
pub(super) unsafe fn id04ead998ed0a663(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i1eaebd08e07f1f6f(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i1eaebd08e07f1f6f(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `wave_join_scan_items_inner`.
pub(super) unsafe fn id050ae29daf7b891(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i9e68a010a06d1685(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i9e68a010a06d1685(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `src_diff`.
pub(super) unsafe fn id05d9707aad15595(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let [mut x2, mut x3, mut x4_44, mut x4_64] = [Z2; 4];
	let mut x4_0 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	if ((a0) != (((0u64) as u64 as usize as *const u8))) {
		let t0 = i529b6981f76f2f69(l, lid0, live, a0, x1);
		res = splat(t0 as u32);
		return res;
	}
	let t1 = splat(x1);
	let t2 = id7e51b8da91501c0(l, lid0, live, x0, t1, &mut x2, &mut x3);
	let t3 = iota(0u32);
	let t4 = ix_on(live, t3);
	x4_0 = ld_u64((t2.as_ptr() as *const u8) as *const u8, t4, 80);
	let t5 = addrs_w(x4_0, live);
	let t6 = ix_on(live, t3);
	x4_44 = ld_u32((t2.as_ptr() as *const u8).wrapping_add(44) as *const u8, t6, 80);
	let t7 = ix_on(live, t3);
	let t8 = ld_u8((t2.as_ptr() as *const u8).wrapping_add(64) as *const u8, t7, 80);
	x4_64 = tst_r(t8, t8);
	let mut t9 = Z2;
	let t10 = live & x3;
	let t11 = live & !x3;
	{
		let t12 = splat((-1i32) as u32);
		t9 = bsl_r(t10, t12, t9);
	}
	if any(&t11) {
		let mut t13 = Z2;
		let t14 = t11 & x4_64;
		let t15 = t11 & !x4_64;
		if any(&t14) {
			let t16 = x2 - x4_44;
			let t17: R<2>;
			let t18 = bits(&t14);
			if t18.count_ones() <= 2 {
				let t19 = words4(x4_0);
				let t20 = words2(t16);
				let mut t21 = [0u32; 8];
				let mut t22 = t18;
				while t22 != 0 {
					let j = t22.trailing_zeros() as usize;
					t22 &= t22 - 1;
					let t23 = i529b6981f76f2f69(l, lid0, splat(u32::MAX), ((t19[8 + j] as u64) << 32 | t19[j] as u64) as usize as *const u8, t20[j]);
					t21[j] = t23 as u32;
				}
				t17 = regs2(t21);
			} else {
				t17 = i3a9a1e2bf6fa96be(l, lid0, t14, x4_0, t16);
			}
			t13 = bsl_r(t14, t17, t13);
		}
		{
			let t24 = splat(1i32 as u32);
			t13 = bsl_r(t15, t24, t13);
		}
		t9 = bsl_r(t11, t13, t9);
	}
	res = t9;
	return res;
}

/// `clif_col_at`.
pub(super) unsafe fn id08793eb1f8b5ee0(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>, x3: R<2>) -> R<2> {
	let mut x14: u64 = 0;
	let [mut x4, mut x5, mut x6, mut x7, mut x8, mut x12, mut x13, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x25, mut x26, mut x27, mut x28, mut x29, mut x30, mut x31, mut x32, mut x33] = [Z2; 22];
	let [mut x9, mut x10, mut x11, mut x15, mut x16, mut x17, mut x18] = [Z4; 7];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = Z2;
	x4 = t0;
	x5 = t0;
	x6 = t0;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	let t1 = ix_on(live, x4);
	x7 = ld_u32(x0 as *const u8, t1, 1);
	x8 = x5;
	x9 = cat_w(lo(x6), Z2);
	let t2 = splat(63u32);
	let t3 = x8 & t2;
	let t4: R<2> = lo(t3);
	x10 = shrv64(x9, t4);
	x11 = x10 + splat64(1u64);
	x12 = i0cfeab65699c236e(l, lid0, live, x11);
	x13 = t2 - x12;
	x14 = 1u64;
	let t5 = x13 & t2;
	let t6: R<2> = lo(t5);
	x15 = shlv64(splat64(x14), t6);
	x16 = x15 + splat64(18446744073709551615u64);
	let t7 = x8 & t2;
	let t8: R<2> = lo(t7);
	x17 = shlv64(x16, t8);
	x18 = x9 - x17;
	x19 = x8 + x13;
	let t9 = splat(18446744073709551614u64 as u32);
	x20 = x19 + t9;
	let t10 = x20 & t2;
	let t11: R<2> = lo(t10);
	let t12 = shrv64(x18, t11);
	x21 = lo(t12);
	let t13: R<2>;
	if ((2u32) < (32u32)) {
		t13 = R(core::array::from_fn(|r| vshlq_u32(x13[r], vdupq_n_s32((2u32 & 31) as i32))));
	} else {
		t13 = t0;
	}
	x22 = t13;
	x23 = x22 + x21;
	let t14 = x20 & t2;
	let t15 = splat(32u32);
	let t16 = clt_r(t14, t15);
	let mut t17 = Z2;
	let t18 = live & t16;
	let t19 = live & !t16;
	{
		let t20 = splat(31u32);
		let t21 = x20 & t20;
		let t22 = splat(x14 as u32);
		let t23: R<2> = R(core::array::from_fn(|r| vshlq_u32(t22[r], vreinterpretq_s32_u32(vandq_u32(t21[r], vdupq_n_u32(31))))));
		t17 = bsl_r(t18, t23, t17);
	}
	{
		t17 = bsl_r(t19, t0, t17);
	}
	x24 = t17;
	let t24 = splat(18446744073709551615u64 as u32);
	x25 = x24 + t24;
	let t25: R<2> = lo(x18);
	x26 = t25 & x25;
	let t26: R<2>;
	if ((3u32) < (32u32)) {
		t26 = R(core::array::from_fn(|r| vshlq_u32(x23[r], vdupq_n_s32((3u32 & 31) as i32))));
	} else {
		t26 = t0;
	}
	x27 = t26;
	x28 = x4 + x27;
	let t27 = splat(8u32);
	let t28 = x28 + t27;
	let t29 = ix_on(live, t28);
	x29 = ld_u32(x0 as *const u8, t29, 1);
	x30 = x4 + x29;
	x31 = x7;
	x32 = x26 * x31;
	x33 = x30 + x32;
	res = x33;
	return res;
}

/// `semi_flipped`.
pub(super) unsafe fn id09c125719b062c1(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: u32, x3: bool, x4: R<2>, x5: &mut R<4>) -> R<2> {
    let a0: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
    let a1: u32 = (x1 as *const u32).read_unaligned();
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res = Z2;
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
	let t2 = splat64(arg0 as usize as u64);
	let t3 = splat(x6);
	let t4 = i3a6737fe9119ad83(l, lid0, live, t2, t3, x4);
	let t5 = !t4;
	let t6 = live & !t5;
	let mut t7: R<2> = t5;
	if any(&t6) {
		let t8 = splat64(arg0 as usize as u64);
		let t9 = splat(x7);
		let t10 = i3a6737fe9119ad83(l, lid0, t6, t8, t9, x4);
		t7 = bsl_r(t6, t10, t7);
	}
	let t11 = live & t7;
	{
		let t12 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t11, t12, res);
		live = live & !t11;
	}
	if any(&live) {
		let t13 = splat64(arg0 as usize as u64);
		let t14 = splat(x6);
		let t15 = splat(x2);
		let t16 = if08e35f1cfba5c48(l, lid0, live, t13, t14, x4, t15);
		(*(core::ptr::addr_of_mut!(*x5) as *mut [R<4>; 1]))[0] = bsl_w(live, t16, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<4>; 1]))[0]);
		let t17 = i19914518c272b641(l, lid0, live, arg0, x7, x2, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<4>; 1]))[0]);
		let t18 = !t17;
		let t19 = live & t18;
		let mut t20: R<2> = t18;
		if any(&t19) {
			let t21 = id0f0b3be46d000e6(l, lid0, t19, arg0, x6, x2, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<4>; 1]))[0]);
			let t22 = ceq_r(t21, x4);
			t20 = bsl_r(t19, t22, t20);
		}
		res = bsl_r(live, t20, res);
		live = live & !live;
	}
	res
}

/// `merge_ranks_items_n`.
pub(super) unsafe fn id0a9b459a338ba53(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = idd32b09375fe1f49(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i09079509f58307b1(l, lid0, live, t2.as_ptr());
		let t6: u32 = ((t2.as_ptr() as *const *const u8).read_unaligned().wrapping_add(20usize) as *const u32).read_unaligned();
		let t7 = i77d0fa05e70b412e(l, lid0, live, t6, t5);
		let t8 = i506ec0c0a150216d(l, lid0, live, t0.as_ptr());
		let t9 = i506ec0c0a150216d(l, lid0, live, t0.as_ptr());
		let t10 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
		let t11: u32 = (t8.as_ptr() as *const u32).read_unaligned().wrapping_add((t9.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned()).wrapping_mul(t10);
		t4 = i77d0fa05e70b412e(l, lid0, live, t7, t11);
	}
	res = t4;
	return res;
}

/// `merge_enckeys_items_n`.
pub(super) unsafe fn id0b6469bcced0963(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_76: u32 = 0;
	let mut x9_92: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = idd32b09375fe1f49(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
	let t5 = i7f6576c8cc8f6078(l, lid0, live, t3, t0.as_ptr(), t4);
	x9_76 = (t5.as_ptr().wrapping_add(76) as *const u32).read_unaligned();
	x9_92 = (t5.as_ptr().wrapping_add(92) as *const u32).read_unaligned();
	let t6 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t7: u32;
	if t6 {
		t7 = 0u32;
	} else {
		t7 = 2u32.wrapping_mul(x9_76).wrapping_mul(x9_92);
	}
	res = t7;
	return res;
}

/// `consolidate_encwords_items_inner`.
pub(super) unsafe fn id0d59c27dd792088(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i123c91d7d355733f(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i123c91d7d355733f(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `fx_rounds_own`.
pub(super) unsafe fn id0eede2566d32eb1(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1b: *const u8, x1i: u32, x2: R<2>) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i4166ddd8c50cf310(l, lid0, live, x0, x1b, x1i, x2);
	let t0 = splat(4294967295u32);
	let t1 = cne_r(x3, t0);
	let t2 = iota(x1i);
	let t3 = ix_on(live, t2);
	let t4 = ld_u32(x1b.wrapping_add(32u64 as usize) as *const u8, t3, 48);
	let t5 = Z2;
	let t6 = cne_r(t4, t5);
	let t7 = t1 & t6;
	let t8 = live & t7;
	let mut t9: R<2> = t7;
	if any(&t8) {
		let t10 = ix_on(t8, t2);
		let t11 = ld_u32(x1b.wrapping_add(28u64 as usize) as *const u8, t10, 48);
		let t12 = splat(8u32);
		let t13 = t11 * t12;
		let t14 = t13 + x3;
		let t15: R<2>;
		let t16 = bits(&t8);
		if t16.count_ones() <= 2 {
			let t17 = words4(x0);
			let t18 = words2(t14);
			let mut t19 = [0u32; 8];
			let mut t20 = t16;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = icc4d9245d95b658a(l, lid0, splat(u32::MAX), ((t17[8 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8, t18[j]);
				t19[j] = if t21 { u32::MAX } else { 0 };
			}
			t15 = regs2(t19);
		} else {
			t15 = i8012ae76150c141c(l, lid0, t8, x0, t14);
		}
		t9 = bsl_r(t8, t15, t9);
	}
	let mut t22 = Z2;
	let t23 = live & t9;
	let t24 = live & !t9;
	{
		t22 = bsl_r(t23, x3, t22);
	}
	{
		t22 = bsl_r(t24, t0, t22);
	}
	res = t22;
	return res;
}

/// `state_first`.
#[inline]
pub(super) unsafe fn id0f0b3be46d000e6(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: R<4>) -> R<2> {
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(x0 as usize as u64);
	let t1 = splat(x1);
	let t2 = i851e628b688fdd07(l, lid0, live, t0, t1, x2, x3);
	res = ifa0fd9df13f4070d(l, lid0, live, t2.as_ptr() as *const u8, 0u32);
	return res;
}

/// `own_len`.
pub(super) unsafe fn id0f7700759e2e227(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
    let a0: bool = (x0.wrapping_add(24usize) as *const bool).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a2: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a3: u32 = (x0.wrapping_add(16usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if a0 {
		t0 = (a1.wrapping_add(4usize) as *const u32).read_unaligned();
	} else {
		t0 = iab27b13fd62717fc(l, lid0, live, a2, a3);
	}
	res = t0;
	return res;
}

/// `rr_kind`.
#[inline]
pub(super) unsafe fn id0fda6ac88ec5cb5(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i0d21aa6378918d48(l, lid0, live, x0, x1);
	let t1 = splat(65535u32);
	res = t0 & t1;
	return res;
}

/// `doc_of`.
pub(super) unsafe fn id12e0f33fa70c5af(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, arg1: *const u8, arg2: *const u8) -> [u8; 168] {
	let mut x3_0: u64 = 0;
	let mut x3_16: u64 = 0;
	let mut x3_24: u64 = 0;
	let mut live = k;
	let mut res: [u8; 168] = [0u8; 168];
	if !any(&live) { return res; }
	x3_0 = (arg2 as *const u64).read_unaligned();
	x3_16 = (arg2.wrapping_add(16) as *const u64).read_unaligned();
	x3_24 = (arg2.wrapping_add(24) as *const u64).read_unaligned();
	let t0 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = idbdb701b7e3bab3e(l, lid0, live, t0, x3_0, t1, x3_16, x3_24, t2, t3);
	res = (t4.as_ptr() as *const [u8; 168]).read_unaligned();
	return res;
}

/// `rr_text`.
pub(super) unsafe fn id16265330270b2d0(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> [[u8; 24]; 8] {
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
	let t7 = x0 + splat64(32u64);
	let t8: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(32u64 as u64 as usize));
	x2_8 = id421588afdbe737e(l, lid0, live, t6, t7, x1);
	let t9 = x0 + splat64(8u64);
	let t10: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(8u64 as u64 as usize));
	let t11 = ldj_u64(|j| (t10[j] as *const u8) as *const u8);
	let t12 = x0 + splat64(32u64);
	let t13: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(32u64 as u64 as usize));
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

/// `merge_encruns_items_n`.
pub(super) unsafe fn id1724fbced14a698(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_80: u32 = 0;
	let mut x9_88: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = idd32b09375fe1f49(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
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

/// `merge_count_items_inner`.
pub(super) unsafe fn id1811580928231a7(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ia9308fac009e553a(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ia9308fac009e553a(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `rr_first`.
#[inline]
pub(super) unsafe fn id1d554eca387b5a3(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 31], x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = (*x0)[1];
	res = i684e1b77499549c1(l, lid0, live, t0, &mut (*((*x0)[4..].as_mut_ptr() as *mut [R<4>; 27])), x1);
	return res;
}

