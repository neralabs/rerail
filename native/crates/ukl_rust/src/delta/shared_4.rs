//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `k0_pass_keep_inner`.
pub(super) unsafe fn i192bd5c152b2a995(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	x16 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
		i33c4e8cd5e2c45f5(l, lid0, splat(u32::MAX));
		x20 = 0u32;
		't15: loop {
			if !(x20 < 8u32) { break; }
			if (((x15.wrapping_add((((352u32).wrapping_add((4u32).wrapping_mul(x20))) as u64) as usize) as *const u32).read_unaligned()) == (4294967295u32)) {
				return;
			}
			let t16 = x20;
			x20 = x20.wrapping_add(1u32);
		}
		x21 = ib13af61765e5a2b3(l, lid0, splat(u32::MAX), arg0, arg2);
		x22 = i6416d751ff0676a5(l, lid0, splat(u32::MAX), x21);
		x23 = i1bb0b02f9dad0f9f(l, lid0, splat(u32::MAX), x15, x22);
		x24 = 64u32;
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
						let t33 = iaea155dbcabd9965(l, lid0, splat(u32::MAX), x16, t30[j]);
						t31[j] = t33;
					}
					t28 = regs2(t31);
				} else {
					t28 = i25a178ab43344164(l, lid0, t19, x16, t27);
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
					let t50 = if4a789fdf7d52a3e(l, lid0, x16, x25);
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
		x33 = i8e0c80718530827d(l, lid0, splat(u32::MAX), arg5, 12u32, t53);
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
				x40 = i25a178ab43344164(l, lid0, splat(u32::MAX), x16, x39);
				let t62: R<2>;
				if (4u32) == 4u32 && ((x38.wrapping_mul(4u32).wrapping_add(400u32)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 {
					let t63 = (x15 as *const u8).add((x38.wrapping_mul(4u32).wrapping_add(400u32) as usize) * 1);
					t62 = R(core::array::from_fn(|r| vld1q_u32((t63 as *const u32).add(4 * r))));
				} else {
					let mut t64 = Z2;
					if ((x38.wrapping_mul(4u32).wrapping_add(400u32)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 {
						let t65 = (x15 as *const u8).add((x38.wrapping_mul(4u32).wrapping_add(400u32) as usize) * 1);
						let t66 = (4u32 as usize) * 1;
						t64 = ldj_u32(|j| t65.add(j * t66) as *const u8);
					} else {
						let t67: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x38.wrapping_mul(4u32).wrapping_add(400u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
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
							let t84 = iaea155dbcabd9965(l, lid0, splat(u32::MAX), x16, t81[j]);
							t82[j] = t84;
						}
						t79 = regs2(t82);
					} else {
						t79 = i25a178ab43344164(l, lid0, t71, x16, x39);
					}
					x40 = bsl_r(t71, t79, x40);
					let t85: R<2>;
					if (4u32) == 4u32 && ((x38.wrapping_mul(4u32).wrapping_add(400u32)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t71) {
						let t86 = (x15 as *const u8).add((x38.wrapping_mul(4u32).wrapping_add(400u32) as usize) * 1);
						t85 = R(core::array::from_fn(|r| vld1q_u32((t86 as *const u32).add(4 * r))));
					} else {
						let mut t87 = Z2;
						if ((x38.wrapping_mul(4u32).wrapping_add(400u32)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t71) {
							let t88 = (x15 as *const u8).add((x38.wrapping_mul(4u32).wrapping_add(400u32) as usize) * 1);
							let t89 = (4u32 as usize) * 1;
							t87 = ldj_u32(|j| t88.add(j * t89) as *const u8);
						} else {
							let t90: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x38.wrapping_mul(4u32).wrapping_add(400u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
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
				let t150 = splat(8u32);
				let t151 = words2(t149);
				stjf_u32(t150, |j| (x16 as *mut u8).add(t151[j] as usize * 1));
				let t152 = splat(28u32);
				let t153 = x49 + t152;
				let t154 = words2(t153);
				stjf_u32(t42, |j| (x16 as *mut u8).add(t154[j] as usize * 1));
				x52 = 0u32;
				loop {
					if !(x52 < 8u32) { break; }
					let t155 = x50 + x41;
					let t156 = i1a4cb9d486c9f4c4(l, lid0, splat(u32::MAX), x15, x22, x23, t155, x52);
					let t157 = i1a4cb9d486c9f4c4(l, lid0, splat(u32::MAX), x15, x22, x23, x50, x52);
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
					let t198 = splat(8u32);
					let t199 = words2(t197);
					stj_u32(t168, t198, |j| (x16 as *mut u8).add(t199[j] as usize * 1));
					let t200 = splat(28u32);
					let t201 = x49 + t200;
					let t202 = words2(t201);
					stj_u32(t168, t42, |j| (x16 as *mut u8).add(t202[j] as usize * 1));
					x52 = 0u32;
					loop {
						if !(x52 < 8u32) { break; }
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
								let t209 = i6845239a470c3bea(l, lid0, splat(u32::MAX), x15, x22, x23, t206[j], x52);
								t207[j] = t209;
							}
							t204 = regs2(t207);
						} else {
							t204 = i1a4cb9d486c9f4c4(l, lid0, t168, x15, x22, x23, t203, x52);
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
								let t215 = i6845239a470c3bea(l, lid0, splat(u32::MAX), x15, x22, x23, t212[j], x52);
								t213[j] = t215;
							}
							t210 = regs2(t213);
						} else {
							t210 = i1a4cb9d486c9f4c4(l, lid0, t168, x15, x22, x23, x50, x52);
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
			if !(x20 < 8u32) { break; }
			if (((x15.wrapping_add((((352u32).wrapping_add((4u32).wrapping_mul(x20))) as u64) as usize) as *const u32).read_unaligned()) == (4294967295u32)) {
				return;
			}
			let t268 = x20;
			x20 = x20.wrapping_add(1u32);
		}
		x21 = ib13af61765e5a2b3(l, lid0, live, arg0, arg2);
		x22 = i6416d751ff0676a5(l, lid0, live, x21);
		x23 = i1bb0b02f9dad0f9f(l, lid0, live, x15, x22);
		x24 = 64u32;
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
						let t286 = iaea155dbcabd9965(l, lid0, splat(u32::MAX), x16, t283[j]);
						t284[j] = t286;
					}
					t281 = regs2(t284);
				} else {
					t281 = i25a178ab43344164(l, lid0, t272, x16, t280);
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
				let t301 = if4a789fdf7d52a3e(l, lid0, x16, x25);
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
		x33 = i8e0c80718530827d(l, lid0, live, arg5, 12u32, t304);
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
						let t327 = iaea155dbcabd9965(l, lid0, splat(u32::MAX), x16, t324[j]);
						t325[j] = t327;
					}
					t322 = regs2(t325);
				} else {
					t322 = i25a178ab43344164(l, lid0, t314, x16, x39);
				}
				x40 = bsl_r(t314, t322, x40);
				let t328: R<2>;
				if (4u32) == 4u32 && ((x38.wrapping_mul(4u32).wrapping_add(400u32)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t314) {
					let t329 = (x15 as *const u8).add((x38.wrapping_mul(4u32).wrapping_add(400u32) as usize) * 1);
					t328 = R(core::array::from_fn(|r| vld1q_u32((t329 as *const u32).add(4 * r))));
				} else {
					let mut t330 = Z2;
					if ((x38.wrapping_mul(4u32).wrapping_add(400u32)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t314) {
						let t331 = (x15 as *const u8).add((x38.wrapping_mul(4u32).wrapping_add(400u32) as usize) * 1);
						let t332 = (4u32 as usize) * 1;
						t330 = ldj_u32(|j| t331.add(j * t332) as *const u8);
					} else {
						let t333: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x38.wrapping_mul(4u32).wrapping_add(400u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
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
				let t401 = splat(8u32);
				let t402 = words2(t400);
				stj_u32(t371, t401, |j| (x16 as *mut u8).add(t402[j] as usize * 1));
				let t403 = splat(28u32);
				let t404 = x49 + t403;
				let t405 = words2(t404);
				stj_u32(t371, t229, |j| (x16 as *mut u8).add(t405[j] as usize * 1));
				x52 = 0u32;
				loop {
					if !(x52 < 8u32) { break; }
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
							let t412 = i6845239a470c3bea(l, lid0, splat(u32::MAX), x15, x22, x23, t409[j], x52);
							t410[j] = t412;
						}
						t407 = regs2(t410);
					} else {
						t407 = i1a4cb9d486c9f4c4(l, lid0, t371, x15, x22, x23, t406, x52);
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
							let t418 = i6845239a470c3bea(l, lid0, splat(u32::MAX), x15, x22, x23, t415[j], x52);
							t416[j] = t418;
						}
						t413 = regs2(t416);
					} else {
						t413 = i1a4cb9d486c9f4c4(l, lid0, t371, x15, x22, x23, x50, x52);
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

/// `rl_col`.
pub(super) unsafe fn i193d88961943e24a(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = iac98e9ce7091c25a(l, lid0, live, x0, x1, 5u32);
	let t1 = splat(1u32);
	let t2 = cne_r(t0, t1);
	let t3 = live & t2;
	{
		res = bsl_r(t3, x2, res);
		live = live & !t3;
	}
	if any(&live) {
		let t4 = Z2;
		let t5 = ceq_r(x2, t4);
		let mut t6 = Z2;
		let t7 = live & t5;
		let t8 = live & !t5;
		{
			t6 = bsl_r(t7, t4, t6);
		}
		{
			let t9 = ceq_r(x2, t1);
			let mut t10 = Z2;
			let t11 = t8 & t9;
			let t12 = t8 & !t9;
			{
				t10 = bsl_r(t11, t1, t10);
			}
			{
				let t13 = splat(4294967295u32);
				t10 = bsl_r(t12, t13, t10);
			}
			t6 = bsl_r(t8, t10, t6);
		}
		res = bsl_r(live, t6, res);
		live = live & !live;
	}
	res
}

/// `wv_find`.
pub(super) unsafe fn i1950683219ea9e3e(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: R<2>, x8: R<2>, x9: R<2>, x10: u32, x11: u32) -> R<2> {
	let mut x12: u32 = 0;
	let mut x14: u32 = 0;
	let [mut x13, mut x15] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x12 = (x6.wrapping_add(320usize) as *const u32).read_unaligned().wrapping_sub(1u32);
	let t0 = i3ce95dd9b82b990f(l, lid0, live, arg0, x1, x2, x3, x4, x5, x7, x8, x9);
	let t1 = splat(x12);
	x13 = t0 & t1;
	x14 = 0u32;
	let mut t2 = live;
	loop {
		let t3 = splat(if x14 <= x12 { u32::MAX } else { 0 });
		t2 = t2 & t3;
		if !any(&t2) { break; }
		let t4 = splat(4u32);
		let t5 = t4 * x13;
		let t6 = Z2;
		let t7 = t5 + t6;
		let t8 = t4 * t7;
		let t9 = splat(384u32);
		let t10 = t9 + t8;
		let t11 = ix_on(t2, t10);
		x15 = ld_u32(x6 as *const u8, t11, 1);
		let t12 = ceq_r(x15, t6);
		let t13 = t2 & t12;
		{
			let t14 = splat(4294967295u32);
			res = bsl_r(t13, t14, res);
			live = live & !t13;
		}
		let t15 = t2 & live;
		if any(&t15) {
			let t16 = splat(1u32);
			let t17 = x15 - t16;
			let t18 = i2f295f8a3cafc2da(l, lid0, t15, arg0, x1, x2, x3, x4, x5, x7, x8, x9, t17, x10, x11);
			let t19 = t15 & t18;
			{
				res = bsl_r(t19, x13, res);
				live = live & !t19;
			}
			let t20 = t15 & live;
			if any(&t20) {
				let t21 = x13 + t16;
				let t22 = splat(x12);
				x13 = t21 & t22;
			}
		}
		let t23 = t2 & live;
		let t24 = x14;
		x14 = x14.wrapping_add(1u32);
		t2 = t2 & live;
	}
	if any(&live) {
		let t25 = splat(4294967295u32);
		res = bsl_r(live, t25, res);
		live = live & !live;
	}
	res
}

/// `house_places`.
#[inline]
pub(super) unsafe fn i1985c62cc6a5e372(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, arg0: *const u8, x2: *const u8) -> *const u8 {
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	let t0 = if760e5411abc21d8(l, lid0, live, arg0, (x0.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = t0.wrapping_add((x2 as *const u64).read_unaligned() as usize);
	return res;
}

/// `kill_place_pass`.
pub(super) unsafe fn i19ab2297ca75ab39(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2: u32, x3: R<4>, x4: R<2>, x5: R<2>, x6: R<2>, x7: u32) {
	let [mut x8, mut x9] = [Z2; 2];
	let mut live = k;
	if !any(&live) { return; }
	x8 = ic7aab19cdb1ec431(l, lid0, live, x1, x2, x4, x5);
	x9 = i955fa142e7515784(l, lid0, live, x1, x2, x4, x5);
	let t0: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x7.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
	let t1 = x8 + t0;
	let t2: R<2> = lo(t1);
	let t3 = x3 + cat_w(t2, Z2);
	let t4 = lda_u32(t3, live);
	let t5 = x1 + splat64(x2 as u64);
	let t6 = lda_u32(t5, live);
	let t7 = ic2e6caaa621da007(l, lid0, live, x0b, x0i, x3, x8, x6, t6, x7);
	let t8 = splat(4u32);
	let t9 = t8 * t7;
	let t10 = x9 + t9;
	let t11: R<2> = lo(t10);
	let t12 = x3 + cat_w(t11, Z2);
	sta_u32(t12, live, t4);
}

/// `consolidate_ranges_items_inner`.
pub(super) unsafe fn i19bd8ff3ae4fc71f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					i2dbcbc73de655b8f(l, lid0, arg0);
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
							let t24 = ib65f5feda66aacbd(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ib65f5feda66aacbd(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `ukl_word_at`.
#[inline]
pub(super) unsafe fn i19f6ee631142a583(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0: R<2> = lo(x1i);
	let t1 = splat64(x0.wrapping_add(x1b as usize) as usize as u64) + cat_w(t0, Z2);
	res = cat_w(lo(t1), hi(t1));
	return res;
}

/// `sk_labelled`.
#[inline]
pub(super) unsafe fn i19fcaa672e9c3893(l: &Launch, lid0: u32, k: R<2>, x0: i64) -> bool {
	let mut live = k;
	let mut res: bool = false;
	let mut t0: bool = x0 >= 0i64;
	if t0 {
		t0 = (x0 as u64) < 4294967296u64;
	}
	res = t0;
	return res;
}

/// `layer_kills`.
pub(super) unsafe fn i1a23bb16be0aab74(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: R<2>) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a2: *const u8 = (x0.wrapping_add(72usize) as *const *const u8).read_unaligned();
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z2; 6];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = ib2681b627c3889d7(l, lid0, live, x0, x1);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x3, t0);
	let t2 = live & t1;
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = live & !t2;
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
				let t8 = i155e2e3d3c310fd2(l, lid0, splat(u32::MAX), a0);
				t6[j] = t8;
			}
			t4 = regs2(t6);
		} else {
			let t9 = i155e2e3d3c310fd2(l, lid0, live, a0);
			t4 = splat(t9);
		}
		let t10: R<4>;
		let t11 = bits(&live);
		if t11.count_ones() <= 2 {
			let t12 = words2(x3);
			let mut t13 = [0u32; 16];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), a1, t12[j], 5u32);
				t13[j] = vgetq_lane_u32::<0>(t15[0]);
				t13[8 + j] = vgetq_lane_u32::<0>(t15[2]);
			}
			t10 = regs4(t13);
		} else {
			let t16 = splat64(a1 as usize as u64);
			let t17 = splat(5u32);
			t10 = iafb2cfadabd7f763(l, lid0, live, t16, x3, t17);
		}
		let t18: R<2> = lo(t10);
		x4 = t4 + t18;
		let t19: R<4>;
		let t20 = bits(&live);
		if t20.count_ones() <= 2 {
			let t21 = words2(x3);
			let mut t22 = [0u32; 16];
			let mut t23 = t20;
			while t23 != 0 {
				let j = t23.trailing_zeros() as usize;
				t23 &= t23 - 1;
				let t24 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), a1, t21[j], 3u32);
				t22[j] = vgetq_lane_u32::<0>(t24[0]);
				t22[8 + j] = vgetq_lane_u32::<0>(t24[2]);
			}
			t19 = regs4(t22);
		} else {
			let t25 = splat64(a1 as usize as u64);
			let t26 = splat(3u32);
			t19 = iafb2cfadabd7f763(l, lid0, live, t25, x3, t26);
		}
		x5 = lo(t19);
		x6 = x4;
		x7 = x4 + x5;
		let mut t27 = live;
		loop {
			let t28 = clt_r(x6, x7);
			t27 = t27 & t28;
			if !any(&t27) { break; }
			let t29 = x6 + x7;
			x8 = R(core::array::from_fn(|r| vshlq_u32(t29[r], vdupq_n_s32(-1))));
			i2dbb1acd05ccc691(l, lid0, t27, a2, 1u32);
			let t30: R<4>;
			let t31 = bits(&t27);
			if t31.count_ones() <= 2 {
				let t32 = words2(x8);
				let mut t33 = [0u32; 16];
				let mut t34 = t31;
				while t34 != 0 {
					let j = t34.trailing_zeros() as usize;
					t34 &= t34 - 1;
					let t35 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), a0, t32[j], 1u32);
					t33[j] = vgetq_lane_u32::<0>(t35[0]);
					t33[8 + j] = vgetq_lane_u32::<0>(t35[2]);
				}
				t30 = regs4(t33);
			} else {
				let t36 = splat64(a0 as usize as u64);
				let t37 = splat(1u32);
				t30 = iafb2cfadabd7f763(l, lid0, t27, t36, x8, t37);
			}
			let t38: R<2> = lo(t30);
			let t39 = clt_r(t38, x2);
			let t40 = t27 & t39;
			{
				let t41 = splat(1u32);
				let t42 = x8 + t41;
				x6 = bsl_r(t40, t42, x6);
			}
			let t43 = t27 & !t39;
			{
				x7 = bsl_r(t43, x8, x7);
			}
		}
		let t44 = x4 + x5;
		let t45 = clt_r(x6, t44);
		let t46 = live & t45;
		let mut t47: R<2> = t45;
		if any(&t46) {
			let t48: R<4>;
			let t49 = bits(&t46);
			if t49.count_ones() <= 2 {
				let t50 = words2(x6);
				let mut t51 = [0u32; 16];
				let mut t52 = t49;
				while t52 != 0 {
					let j = t52.trailing_zeros() as usize;
					t52 &= t52 - 1;
					let t53 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), a0, t50[j], 1u32);
					t51[j] = vgetq_lane_u32::<0>(t53[0]);
					t51[8 + j] = vgetq_lane_u32::<0>(t53[2]);
				}
				t48 = regs4(t51);
			} else {
				let t54 = splat64(a0 as usize as u64);
				let t55 = splat(1u32);
				t48 = iafb2cfadabd7f763(l, lid0, t46, t54, x6, t55);
			}
			let t56: R<2> = lo(t48);
			let t57 = ceq_r(t56, x2);
			t47 = bsl_r(t46, t57, t47);
		}
		res = bsl_r(live, t47, res);
		live = live & !live;
	}
	res
}

/// `rl_find`.
pub(super) unsafe fn i1a46d011370c78c3(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	let t0 = Z2;
	let t1 = ceq_r(x1, t0);
	let t2 = live & t1;
	{
		let t3 = splat(4294967295u32);
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		x2 = 0u32;
		let mut t4 = live;
		loop {
			let t5: R<2>;
			let t6 = bits(&t4);
			if t6.count_ones() <= 2 {
				let t7 = words4(x0);
				let mut t8 = [0u32; 8];
				let mut t9 = t6;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = i5970ec8cf571d498(l, lid0, splat(u32::MAX), ((t7[8 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8);
					t8[j] = t10;
				}
				t5 = regs2(t8);
			} else {
				t5 = i9edaac871c6884e8(l, lid0, t4, x0);
			}
			let t11 = splat(x2);
			let t12 = clt_r(t11, t5);
			t4 = t4 & t12;
			if !any(&t4) { break; }
			let t13: R<2>;
			let t14 = bits(&t4);
			if t14.count_ones() <= 2 {
				let t15 = words4(x0);
				let mut t16 = [0u32; 8];
				let mut t17 = t14;
				while t17 != 0 {
					let j = t17.trailing_zeros() as usize;
					t17 &= t17 - 1;
					let t18 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t15[8 + j] as u64) << 32 | t15[j] as u64) as usize as *const u8, x2, 0u32);
					t16[j] = t18;
				}
				t13 = regs2(t16);
			} else {
				let t19 = splat(x2);
				t13 = iac98e9ce7091c25a(l, lid0, t4, x0, t19, 0u32);
			}
			let t20 = ceq_r(t13, x1);
			let t21 = t4 & t20;
			{
				let t22 = splat(x2);
				res = bsl_r(t21, t22, res);
				live = live & !t21;
			}
			let t23 = t4 & live;
			let t24 = x2;
			x2 = x2.wrapping_add(1u32);
			t4 = t4 & live;
		}
		if any(&live) {
			let t25 = splat(4294967295u32);
			res = bsl_r(live, t25, res);
			live = live & !live;
		}
	}
	res
}

/// `k0_start`.
pub(super) unsafe fn i1a4cb9d486c9f4c4(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: R<2>, x4: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(x2);
	let t1 = ceq_r(x3, t0);
	let mut t2 = Z2;
	let t3 = live & t1;
	let t4 = live & !t1;
	{
		let t5 = splat((x0.wrapping_add((352u32.wrapping_add(4u32.wrapping_mul(x4)) as u64) as usize) as *const u32).read_unaligned());
		t2 = bsl_r(t3, t5, t2);
	}
	if any(&t4) {
		let t6: R<2>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 8];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = ia4ac07dfdbc72a06(l, lid0, splat(u32::MAX), x1);
				t8[j] = t10;
			}
			t6 = regs2(t8);
		} else {
			let t11 = ia4ac07dfdbc72a06(l, lid0, t4, x1);
			t6 = splat(t11);
		}
		let t12 = splat(8u32);
		let t13 = t12 * x3;
		let t14 = splat(x4);
		let t15 = t13 + t14;
		let t16 = splat(4u32);
		let t17 = t16 * t15;
		let t18 = t6 + t17;
		let t19 = ix_on(t4, t18);
		let t20 = ld_u32(x0 as *const u8, t19, 1);
		t2 = bsl_r(t4, t20, t2);
	}
	res = t2;
	return res;
}

/// `wv_cell`.
pub(super) unsafe fn i1ac3ad522856c133(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: R<4>, x3: R<2>, x4: R<2>, x5: R<2>) -> R<4> {
	let [mut x6, mut x7] = [Z2; 2];
	let mut x8 = Z4;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = Z2;
	let t1 = ceq_r(x5, t0);
	let t2 = live & t1;
	{
		res = bsl_w(t2, x2, res);
		live = live & !t2;
	}
	if any(&live) {
		let t3 = splat(6u32);
		let t4 = ceq_r(x3, t3);
		let t5 = live & t4;
		{
			let t6 = x1 + splat64(16u64);
			let t7 = lda_u64(t6, t5);
			let t8 = splat(1u32);
			let t9 = ceq_r(x5, t8);
			let mut t10 = Z2;
			let t11 = t5 & t9;
			let t12 = t5 & !t9;
			{
				let t13 = splat(320u32);
				t10 = bsl_r(t11, t13, t10);
			}
			{
				let t14 = splat(324u32);
				t10 = bsl_r(t12, t14, t10);
			}
			let t15: R<2> = lo(t10);
			let t16 = t7 + cat_w(t15, Z2);
			let t17 = lda_u32(t16, t5);
			let t18 = cat_w(lo(t17), Z2);
			res = bsl_w(t5, t18, res);
			live = live & !t5;
		}
		if any(&live) {
			let t19 = splat(1u32);
			let t20 = cle_r(x3, t19);
			let t21 = splat(2u32);
			let t22 = ceq_r(x5, t21);
			let t23 = t20 & t22;
			let t24 = live & t23;
			if any(&t24) {
				let t25: R<2>;
				let t26 = bits(&t24);
				if t26.count_ones() <= 2 {
					let t27 = words4(x1);
					let t28 = words2(x4);
					let mut t29 = [0u32; 8];
					let mut t30 = t26;
					while t30 != 0 {
						let j = t30.trailing_zeros() as usize;
						t30 &= t30 - 1;
						let t31 = i9e044b8f013a640e(l, lid0, splat(u32::MAX), ((t27[8 + j] as u64) << 32 | t27[j] as u64) as usize as *const u8, t28[j]);
						t29[j] = vgetq_lane_u32::<0>(t31[0]);
					}
					t25 = regs2(t29);
				} else {
					t25 = id0fda6ac88ec5cb5(l, lid0, t24, x1, x4);
				}
				let t32 = splat(4u32);
				let t33 = t32 * t25;
				let t34 = splat(576u32);
				let t35 = t34 + t33;
				let t36 = ix_on(t24, t35);
				let t37 = ld_u32(x0 as *const u8, t36, 1);
				let t38 = cat_w(lo(t37), Z2);
				res = bsl_w(t24, t38, res);
				live = live & !t24;
			}
			if any(&live) {
				let t39 = ceq_r(x3, t0);
				let t40 = splat(3u32);
				let t41 = ceq_r(x5, t40);
				let t42 = t39 & t41;
				let t43 = live & t42;
				if any(&t43) {
					let t44 = x1 + splat64(8u64);
					let t45 = lda_u64(t44, t43);
					let t46 = x1 + splat64(32u64);
					let t47: R<2>;
					let t48 = bits(&t43);
					if t48.count_ones() <= 2 {
						let t49 = words4(t45);
						let t50 = words4(t46);
						let t51 = words2(x4);
						let mut t52 = [0u32; 8];
						let mut t53 = t48;
						while t53 != 0 {
							let j = t53.trailing_zeros() as usize;
							t53 &= t53 - 1;
							let t54 = ia509dae4e5390207(l, lid0, splat(u32::MAX), ((t49[8 + j] as u64) << 32 | t49[j] as u64) as usize as *const u8, ((t50[8 + j] as u64) << 32 | t50[j] as u64) as u64 as usize as *const u8, t51[j]);
							t52[j] = vgetq_lane_u32::<0>(t54[0]);
						}
						t47 = regs2(t52);
					} else {
						t47 = id421588afdbe737e(l, lid0, t43, t45, t46, x4);
					}
					let t55 = cat_w(lo(t47), Z2);
					res = bsl_w(t43, t55, res);
					live = live & !t43;
				}
				if any(&live) {
					let t56 = ceq_r(x3, t0);
					let t57 = splat(4u32);
					let t58 = ceq_r(x5, t57);
					let t59 = t56 & t58;
					let t60 = live & t59;
					if any(&t60) {
						let t61 = x1 + splat64(8u64);
						let t62 = lda_u64(t61, t60);
						let t63 = x1 + splat64(32u64);
						let t64: R<2>;
						let t65 = bits(&t60);
						if t65.count_ones() <= 2 {
							let t66 = words4(t62);
							let t67 = words4(t63);
							let t68 = words2(x4);
							let mut t69 = [0u32; 8];
							let mut t70 = t65;
							while t70 != 0 {
								let j = t70.trailing_zeros() as usize;
								t70 &= t70 - 1;
								let t71 = i311ec5eee0046483(l, lid0, splat(u32::MAX), ((t66[8 + j] as u64) << 32 | t66[j] as u64) as usize as *const u8, ((t67[8 + j] as u64) << 32 | t67[j] as u64) as u64 as usize as *const u8, t68[j]);
								t69[j] = vgetq_lane_u32::<0>(t71[0]);
							}
							t64 = regs2(t69);
						} else {
							t64 = ief8c10e3a5df0f8b(l, lid0, t60, t62, t63, x4);
						}
						let t72 = cat_w(lo(t64), Z2);
						res = bsl_w(t60, t72, res);
						live = live & !t60;
					}
					if any(&live) {
						let t73 = ceq_r(x3, t21);
						let t74 = ceq_r(x3, t40);
						let t75 = t73 | t74;
						let t76 = ceq_r(x5, t19);
						let t77 = t75 & t76;
						let t78 = live & t77;
						if any(&t78) {
							let t79: R<2>;
							let t80 = bits(&t78);
							if t80.count_ones() <= 2 {
								let t81 = words4(x1);
								let t82 = words2(x4);
								let mut t83 = [0u32; 8];
								let mut t84 = t80;
								while t84 != 0 {
									let j = t84.trailing_zeros() as usize;
									t84 &= t84 - 1;
									let t85 = iee7b516e4ee9501a(l, lid0, splat(u32::MAX), ((t81[8 + j] as u64) << 32 | t81[j] as u64) as usize as *const u8, t82[j]);
									t83[j] = vgetq_lane_u32::<0>(t85[0]);
								}
								t79 = regs2(t83);
							} else {
								t79 = i623436407e2e9fea(l, lid0, t78, x1, x4);
							}
							x6 = t79;
							let t86 = splat(4294967295u32);
							let t87 = ceq_r(x6, t86);
							let mut t88 = Z4;
							let t89 = t78 & t87;
							let t90 = t78 & !t87;
							{
								let t91 = splat64(((-1i32) as i64) as u64);
								t88 = bsl_w(t89, t91, t88);
							}
							{
								let t92 = cat_w(lo(x6), Z2);
								t88 = bsl_w(t90, t92, t88);
							}
							res = bsl_w(t78, t88, res);
							live = live & !t78;
						}
						if any(&live) {
							let t93 = ceq_r(x3, t21);
							let t94 = ceq_r(x5, t21);
							let t95 = t93 & t94;
							let t96 = live & t95;
							if any(&t96) {
								let t97: R<2>;
								let t98 = bits(&t96);
								if t98.count_ones() <= 2 {
									let t99 = words4(x1);
									let t100 = words2(x4);
									let mut t101 = [0u32; 8];
									let mut t102 = t98;
									while t102 != 0 {
										let j = t102.trailing_zeros() as usize;
										t102 &= t102 - 1;
										let t103 = i3c2be5ec5c907793(l, lid0, splat(u32::MAX), ((t99[8 + j] as u64) << 32 | t99[j] as u64) as usize as *const u8, t100[j]);
										t101[j] = vgetq_lane_u32::<0>(t103[0]);
									}
									t97 = regs2(t101);
								} else {
									t97 = i13b170812632ec14(l, lid0, t96, x1, x4);
								}
								let t104 = splat(111u32);
								let t105 = t104 + t97;
								let t106 = t57 * t105;
								let t107 = splat(576u32);
								let t108 = t107 + t106;
								let t109 = ix_on(t96, t108);
								let t110 = ld_u32(x0 as *const u8, t109, 1);
								let t111 = cat_w(lo(t110), Z2);
								res = bsl_w(t96, t111, res);
								live = live & !t96;
							}
							if any(&live) {
								let t112 = ceq_r(x3, t40);
								let t113 = ceq_r(x5, t40);
								let t114 = t112 & t113;
								let t115 = live & t114;
								if any(&t115) {
									let t116: R<2>;
									let t117 = bits(&t115);
									if t117.count_ones() <= 2 {
										let t118 = words4(x1);
										let t119 = words2(x4);
										let mut t120 = [0u32; 8];
										let mut t121 = t117;
										while t121 != 0 {
											let j = t121.trailing_zeros() as usize;
											t121 &= t121 - 1;
											let t122 = iee7b516e4ee9501a(l, lid0, splat(u32::MAX), ((t118[8 + j] as u64) << 32 | t118[j] as u64) as usize as *const u8, t119[j]);
											t120[j] = vgetq_lane_u32::<0>(t122[0]);
										}
										t116 = regs2(t120);
									} else {
										t116 = i623436407e2e9fea(l, lid0, t115, x1, x4);
									}
									x7 = t116;
									let t123 = splat(4294967295u32);
									let t124 = ceq_r(x7, t123);
									let mut t125 = Z4;
									let t126 = t115 & t124;
									let t127 = t115 & !t124;
									{
										let t128 = splat64(((-1i32) as i64) as u64);
										t125 = bsl_w(t126, t128, t125);
									}
									if any(&t127) {
										let t129: R<4>;
										let t130 = bits(&t127);
										if t130.count_ones() <= 2 {
											let t131 = words4(x1);
											let t132 = words2(x7);
											let t133 = words2(x4);
											let mut t134 = [0u32; 16];
											let mut t135 = t130;
											while t135 != 0 {
												let j = t135.trailing_zeros() as usize;
												t135 &= t135 - 1;
												let t136 = i6326a9adae438cab(l, lid0, splat(u32::MAX), ((t131[8 + j] as u64) << 32 | t131[j] as u64) as usize as *const u8, t132[j], t133[j]);
												t134[j] = vgetq_lane_u32::<0>(t136[0]);
												t134[8 + j] = vgetq_lane_u32::<0>(t136[2]);
											}
											t129 = regs4(t134);
										} else {
											t129 = i37a820d267120c9f(l, lid0, t127, x1, x7, x4);
										}
										t125 = bsl_w(t127, t129, t125);
									}
									res = bsl_w(t115, t125, res);
									live = live & !t115;
								}
								if any(&live) {
									let t137 = ceq_r(x3, t57);
									let t138 = ceq_r(x5, t21);
									let t139 = t137 & t138;
									let t140 = live & t139;
									if any(&t140) {
										let t141: R<2>;
										let t142 = bits(&t140);
										if t142.count_ones() <= 2 {
											let t143 = words4(x1);
											let t144 = words2(x4);
											let mut t145 = [0u32; 8];
											let mut t146 = t142;
											while t146 != 0 {
												let j = t146.trailing_zeros() as usize;
												t146 &= t146 - 1;
												let t147 = i70eaec09a0f80a70(l, lid0, splat(u32::MAX), ((t143[8 + j] as u64) << 32 | t143[j] as u64) as usize as *const u8, t144[j]);
												t145[j] = t147;
											}
											t141 = regs2(t145);
										} else {
											t141 = i39548da37fca9810(l, lid0, t140, x1, x4);
										}
										let t148 = cat_w(lo(t141), Z2);
										res = bsl_w(t140, t148, res);
										live = live & !t140;
									}
									if any(&live) {
										let t149 = splat(5u32);
										let t150 = ceq_r(x3, t149);
										let t151 = ceq_r(x5, t21);
										let t152 = t150 & t151;
										let t153 = live & t152;
										if any(&t153) {
											x8 = splat64(0i64 as u64);
											let t154 = i3f6a4dc3382e1806(l, lid0, t153, x1, x4, &mut x8);
											let t155 = t153 & t154;
											{
												res = bsl_w(t155, x8, res);
												live = live & !t155;
											}
											let t156 = t153 & live;
											if any(&t156) {
												let t157: R<2>;
												let t158 = bits(&t156);
												if t158.count_ones() <= 2 {
													let t159 = words4(x1);
													let t160 = words2(x4);
													let mut t161 = [0u32; 8];
													let mut t162 = t158;
													while t162 != 0 {
														let j = t162.trailing_zeros() as usize;
														t162 &= t162 - 1;
														let t163 = i4cc6d9b977b01ede(l, lid0, splat(u32::MAX), ((t159[8 + j] as u64) << 32 | t159[j] as u64) as usize as *const u8, t160[j]);
														t161[j] = t163;
													}
													t157 = regs2(t161);
												} else {
													t157 = i407c215275aceecd(l, lid0, t156, x1, x4);
												}
												let t164 = cat_w(lo(t157), Z2);
												res = bsl_w(t156, t164, res);
												live = live & !t156;
											}
										}
										if any(&live) {
											let t165 = cat_w(lo(x4), Z2);
											res = bsl_w(live, t165, res);
											live = live & !live;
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
	res
}

/// `own_live`.
pub(super) unsafe fn i1b286aa3d6087ca1(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3b: *const u8, x3i: u32, x4: R<2>) -> R<2> {
	let mut x7: u32 = 0;
	let mut x6 = Z2;
	let mut x5 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = idc9e210f62954e89(l, lid0, live, x3b, x3i, x4);
	let t1 = !t0;
	let t2 = live & t1;
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		x5 = ic5ca0aa7741e77d0(l, lid0, live, x3b, x3i, x4);
		x6 = x1;
		let mut t4 = live;
		loop {
			let t5 = cne_r(x6, x2);
			t4 = t4 & t5;
			if !any(&t4) { break; }
			let t6 = ief9a5e5d927dcf60(l, lid0, t4, x0, x6);
			let t7 = i54ef49fc9387b7c1(l, lid0, t4, t6.as_ptr() as *const u8, 0u32, x3b, x3i, x5, x4);
			let t8 = t4 & t7;
			{
				let t9 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t8, t9, res);
				live = live & !t8;
			}
			let t10 = t4 & live;
			if any(&t10) {
				let t11 = iota(0u32);
				let t12 = ix_on(t10, t11);
				x6 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t12, 80);
			}
			let t13 = t4 & live;
			t4 = t4 & live;
		}
		if any(&live) {
			let t14 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t14, res);
			live = live & !live;
		}
	}
	res
}

/// `rr_leaf`.
pub(super) unsafe fn i1b3bbe736d8b756b(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = ic5c78929f8acc955(l, lid0, live, x0, x1);
	let t1 = !t0;
	let t2 = live & t1;
	let mut t3: R<2> = t1;
	if any(&t2) {
		let t4: R<2>;
		let t5 = bits(&t2);
		if t5.count_ones() <= 2 {
			let mut t6 = [0u32; 8];
			let mut t7 = t5;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = ie34c4b48ba7d2636(l, lid0, splat(u32::MAX), (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(32usize), x1);
				t6[j] = vgetq_lane_u32::<0>(t8[0]);
			}
			t4 = regs2(t6);
		} else {
			t4 = ie34c4b48ba7d2636(l, lid0, t2, (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(32usize), x1);
		}
		let t9 = splat(4294967295u32);
		let t10 = ceq_r(t4, t9);
		t3 = bsl_r(t2, t10, t3);
	}
	res = t3;
	return res;
}

/// `enc_clear`.
#[inline]
pub(super) unsafe fn i1b62d6e41644d4df(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) {
	let mut x3: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x3 = 0u32;
	loop {
		if !(x3 < x2) { break; }
		(x0.wrapping_add((x1.wrapping_add(x3) as u64) as usize) as *mut u32).write_unaligned(0u32);
		x3 = x3.wrapping_add(4u32);
	}
}

/// `fr_stride`.
#[inline]
pub(super) unsafe fn i1b770397930c0f71(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(324u64);
	res = lda_u32(t0, live);
	return res;
}

/// `merge_encplan_inner`.
pub(super) unsafe fn i1b8445f60d09c101(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = i967e50dd4d3dab34(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = i8011cc25480912c7(l, lid0, live, t12, (t11.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t15 = i5530df9743aa1ba0(l, lid0, live, t13.as_ptr());
		let t16 = i2fe4c665d2f99699(l, lid0, live, t14, t11.as_ptr(), t15);
		let t17 = id03fd9658afb3eef(l, lid0, live, t11.as_ptr(), t13.as_ptr(), x13, t16.as_ptr());
		i6d06b8ac7c86b3e6(l, lid0, live, t17.as_ptr(), x13, arg5);
	}
}

/// `k0_total`.
#[inline]
pub(super) unsafe fn i1bb0b02f9dad0f9f(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((400u32.wrapping_add(4u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `ow_hash`.
pub(super) unsafe fn i1c2bf9ba30cbd3c6(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<4>, x3: R<2>) -> R<4> {
	let mut x5: u32 = 0;
	let mut x4 = Z4;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x4 = splat64(2611923443488327891u64);
	x5 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x5);
		let t2 = clt_r(t1, x3);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = iota(x0i);
		let t4 = ix_on(t0, t3);
		let t5 = ld_u64(x0b as *const u8, t4, 304);
		let t6 = x2 + splat64((x5 as u64).wrapping_mul(4u64));
		let t7 = lda_u32(t6, t0);
		let t8 = id97e25f9351766c3(l, lid0, t0, x0b, x0i, x1, t7);
		let t9: R<4>;
		let t10 = bits(&t0);
		if t10.count_ones() <= 2 {
			let t11 = words4(t5);
			let t12 = words4(x4);
			let t13 = words4(t8);
			let mut t14 = [0u32; 16];
			let mut t15 = t10;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i643aab572f1ef094(l, lid0, splat(u32::MAX), ((t11[8 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8, 0u32, (t12[8 + j] as u64) << 32 | t12[j] as u64, (t13[8 + j] as u64) << 32 | t13[j] as u64);
				let t17: u64 = t16;
				t14[j] = t17 as u32;
				t14[8 + j] = (t17 >> 32) as u32;
			}
			t9 = regs4(t14);
		} else {
			t9 = icc0936314fd6ce59(l, lid0, t0, t5, 0u32, x4, t8);
		}
		x4 = bsl_w(t0, t9, x4);
		let t18 = t0 & live;
		let t19 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res = x4;
	return res;
}

/// `enc_row`.
pub(super) unsafe fn i1c33aeed8a4c6f50(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t1, 184);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(176u64 as usize) as *const u8, t3, 184);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x0b.wrapping_add(72u64 as usize).wrapping_add(84u64 as usize) as *const u8, t5, 184);
	let t7 = t6 + x1;
	let t8 = ix_on(live, t0);
	let t9 = ld_u32(x0b.wrapping_add(72u64 as usize).wrapping_add(64u64 as usize) as *const u8, t8, 184);
	let t10 = t7 * t9;
	let t11 = t10 + x2;
	let t12 = splat(4u32);
	let t13 = t12 * t11;
	let t14 = t4 + t13;
	let t15: R<2> = lo(t14);
	let t16 = t2 + cat_w(t15, Z2);
	let t17 = lda_u32(t16, live);
	let t18 = ix_on(live, t0);
	let t19 = ld_u32(x0b.wrapping_add(72u64 as usize).wrapping_add(64u64 as usize) as *const u8, t18, 184);
	let mut t20x = [0u32; 8];
	let mut t20y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t20x.as_mut_ptr().add(4 * r), t17[r]); vst1q_u32(t20y.as_mut_ptr().add(4 * r), t19[r]); }
	for j in 0..8 { t20x[j] = (t20x[j] as u32).checked_rem(t20y[j] as u32).unwrap_or(0) as u32; }
	res = R([vld1q_u32(t20x.as_ptr().add(0)), vld1q_u32(t20x.as_ptr().add(4))]);
	return res;
}

/// `choice_const`.
pub(super) unsafe fn i1c37e5db077bc1a4(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: i64) -> [u8; 64] {
	let mut x2_0: u32 = 0;
	let mut x2_4: u32 = 0;
	let mut x2_8: u32 = 0;
	let mut x2_12: u32 = 0;
	let mut x2_16: u32 = 0;
	let mut x2_20: u32 = 0;
	let mut x2_24: i64 = 0;
	let mut x2_32: i64 = 0;
	let mut x2_40: i64 = 0;
	let mut x2_48: u64 = 0;
	let mut x2_56: u64 = 0;
	let mut live = k;
	let mut res: [u8; 64] = [0u8; 64];
	if !any(&live) { return res; }
	x2_0 = 0u32;
	x2_4 = 0u32;
	x2_8 = 0u32;
	x2_12 = 0u32;
	x2_16 = x0;
	x2_24 = x1;
	x2_32 = 0i64;
	x2_40 = 0i64;
	x2_48 = 1u64;
	x2_56 = 0u64;
	let mut t0 = [0u8; 64];
	(t0.as_mut_ptr().add(0) as *mut u32).write_unaligned(x2_0);
	(t0.as_mut_ptr().add(4) as *mut u32).write_unaligned(x2_4);
	(t0.as_mut_ptr().add(8) as *mut u32).write_unaligned(x2_8);
	(t0.as_mut_ptr().add(12) as *mut u32).write_unaligned(x2_12);
	(t0.as_mut_ptr().add(16) as *mut u32).write_unaligned(x2_16);
	(t0.as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20);
	(t0.as_mut_ptr().add(24) as *mut i64).write_unaligned(x2_24);
	(t0.as_mut_ptr().add(32) as *mut i64).write_unaligned(x2_32);
	(t0.as_mut_ptr().add(40) as *mut i64).write_unaligned(x2_40);
	(t0.as_mut_ptr().add(48) as *mut u64).write_unaligned(x2_48);
	(t0.as_mut_ptr().add(56) as *mut u64).write_unaligned(x2_56);
	res = (t0.as_ptr() as *const [u8; 64]).read_unaligned();
	return res;
}

/// `span_at`.
pub(super) unsafe fn i1c43e472eaa43ec5(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(!x2.wrapping_sub(1u32));
	let t1 = x1 & t0;
	let t2: R<2> = lo(x1);
	let t3 = x0 + cat_w(t2, Z2);
	let t4 = lda_u32(t3, live);
	let t5 = sx64(t4);
	let t6 = t5 * splat64((x2 as i64) as u64);
	let t7: R<2> = lo(t1);
	let t8 = cat_w(t7, Z2) + t6;
	res = lo(t8);
	return res;
}

/// `runs_get`.
pub(super) unsafe fn i1c5ec8f209decd30(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<4> {
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = t0 * x2;
	let t2 = splat(472u32);
	let t3 = t2 + t1;
	let t4: R<2> = lo(t3);
	let t5 = x0 + cat_w(t4, Z2);
	x3 = lda_u64(t5, live);
	let t6 = splat(376u32);
	let t7 = t6 + x2;
	let t8: R<2> = lo(t7);
	let t9 = x0 + cat_w(t8, Z2);
	let t10 = lda_u8(t9, live);
	let t11 = Z2;
	let t12 = cne_r(t10, t11);
	let mut t13 = Z4;
	let t14 = live & t12;
	let t15 = live & !t12;
	{
		let t16 = t0 * x1;
		let t17: R<2> = lo(t16);
		let t18 = x3 + cat_w(t17, Z2);
		let t19 = x0 + t18;
		let t20 = lda_u64(t19, t14);
		t13 = bsl_w(t14, t20, t13);
	}
	{
		let t21 = splat(4u32);
		let t22 = t21 * x1;
		let t23: R<2> = lo(t22);
		let t24 = x3 + cat_w(t23, Z2);
		let t25 = x0 + t24;
		let t26 = lda_u32(t25, t15);
		let t27 = sx64(t26);
		t13 = bsl_w(t15, t27, t13);
	}
	res = t13;
	return res;
}

/// `clif_f16_parent`.
pub(super) unsafe fn i1c8cc5d5b29e0c7f(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z2;
	x3 = i39a1122d2c39b2db(l, lid0, live, x0, x1, x2);
	let mut t0 = live;
	loop {
		let t1 = x3 & splat64(1u64.wrapping_shl(32u64 as u32));
		let t2 = ne64(t1, splat64(0u64));
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3: R<2> = lo(x3);
		let t4: R<4>;
		let t5 = bits(&t0);
		if t5.count_ones() <= 2 {
			let t6 = words4(x0);
			let t7 = words4(x1);
			let t8 = words2(t3);
			let mut t9 = [0u32; 16];
			let mut t10 = t5;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = ica222af4a3011d51(l, lid0, splat(u32::MAX), ((t6[8 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8, ((t7[8 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, t8[j]);
				t9[j] = vgetq_lane_u32::<0>(t11[0]);
				t9[8 + j] = vgetq_lane_u32::<0>(t11[2]);
			}
			t4 = regs4(t9);
		} else {
			t4 = i39a1122d2c39b2db(l, lid0, t0, x0, x1, t3);
		}
		x3 = bsl_w(t0, t4, x3);
	}
	res = lo(x3);
	return res;
}

/// `clif_rows_len`.
pub(super) unsafe fn i1d2b5c29f824b902(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32) -> R<2> {
	let mut x2: u32 = 0;
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x2 = 0u32;
	x2 = x1;
	let t0 = x0 + splat64(x2 as u64);
	x3 = lda_u32(t0, live);
	res = x3;
	return res;
}

/// `wv_mode`.
pub(super) unsafe fn i1d307324dcf4171d(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: i64, x3: *const u8, x4: u32, x5: u32) -> R<4> {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let [mut x9, mut x10] = [Z2; 2];
	let [mut x11, mut x12] = [Z4; 2];
	let mut live = splat(u32::MAX);
	let mut res = Z4;
	x6 = ifb066e14d7cc12e7(l, lid0, splat(u32::MAX), x0, x5);
	x7 = i920e942b95977ca7(l, lid0, splat(u32::MAX), x1);
	x8 = i810d499c41928af9(l, lid0, splat(u32::MAX), x5, 0u32);
	let t0 = ib45829c242896b34(l, lid0, splat(u32::MAX), x0, x8);
	let mut t1 = splat(if t0 { u32::MAX } else { 0 });
	if (t0) {
		let t2 = id8ca0cc452a728e2(l, lid0, splat(u32::MAX), x0, x1, x2, x3, x4, x8);
		t1 = ne64(t2, splat64(x2 as u64));
	}
	{
		let t3 = splat64(0u64.wrapping_shl(32u64 as u32));
		res = bsl_w(t1, t3, res);
		live = live & !t1;
	}
	if any(&live) {
		if ((x6) == (6u32)) {
			let t4 = splat64(1u64.wrapping_shl(32u64 as u32));
			res = bsl_w(live, t4, res);
			live = live & !live;
		}
		if any(&live) {
			let t5: u32;
			if ((x6) == (2u32)) {
				t5 = 3u32;
			} else {
				let t6: u32;
				if ((x6) == (3u32)) {
					t6 = 2u32;
				} else {
					t6 = 1u32;
				}
				t5 = t6;
			}
			let t7: R<2>;
			let t8 = bits(&live);
			if t8.count_ones() <= 2 {
				let mut t9 = [0u32; 8];
				let mut t10 = t8;
				while t10 != 0 {
					let j = t10.trailing_zeros() as usize;
					t10 &= t10 - 1;
					let t11 = i810d499c41928af9(l, lid0, splat(u32::MAX), x5, t5);
					t9[j] = t11;
				}
				t7 = regs2(t9);
			} else {
				let t12 = i810d499c41928af9(l, lid0, live, x5, t5);
				t7 = splat(t12);
			}
			x9 = t7;
			let t13: R<2>;
			let t14 = bits(&live);
			if t14.count_ones() <= 2 {
				let mut t15 = [0u32; 8];
				let mut t16 = t14;
				while t16 != 0 {
					let j = t16.trailing_zeros() as usize;
					t16 &= t16 - 1;
					let t17 = i810d499c41928af9(l, lid0, splat(u32::MAX), x5, 1u32);
					t15[j] = t17;
				}
				t13 = regs2(t15);
			} else {
				let t18 = i810d499c41928af9(l, lid0, live, x5, 1u32);
				t13 = splat(t18);
			}
			x10 = t13;
			let t19: R<2>;
			let t20 = bits(&live);
			if t20.count_ones() <= 2 {
				let t21 = words2(x9);
				let mut t22 = [0u32; 8];
				let mut t23 = t20;
				while t23 != 0 {
					let j = t23.trailing_zeros() as usize;
					t23 &= t23 - 1;
					let t24 = ib45829c242896b34(l, lid0, splat(u32::MAX), x0, t21[j]);
					t22[j] = if t24 { u32::MAX } else { 0 };
				}
				t19 = regs2(t22);
			} else {
				let t25 = splat64(x0 as usize as u64);
				t19 = i6fc59f1b4ef46230(l, lid0, live, t25, x9);
			}
			let t26 = live & t19;
			if any(&t26) {
				let t27: R<4>;
				let t28 = bits(&t26);
				if t28.count_ones() <= 2 {
					let t29 = words2(x9);
					let mut t30 = [0u32; 16];
					let mut t31 = t28;
					while t31 != 0 {
						let j = t31.trailing_zeros() as usize;
						t31 &= t31 - 1;
						let t32 = id8ca0cc452a728e2(l, lid0, splat(u32::MAX), x0, x1, x2, x3, x4, t29[j]);
						t30[j] = vgetq_lane_u32::<0>(t32[0]);
						t30[8 + j] = vgetq_lane_u32::<0>(t32[2]);
					}
					t27 = regs4(t30);
				} else {
					let t33 = splat64(x1 as usize as u64);
					let t34 = splat64(x2 as u64);
					let t35 = splat(x4);
					t27 = i93e420f144ec6cbe(l, lid0, t26, x0, t33, t34, x3, t35, x9);
				}
				x11 = t27;
				let t36 = lt64s(x11, splat64(0i64 as u64));
				let t37 = ge64s(x11, splat64((x7 as i64) as u64));
				let t38 = t36 | t37;
				let t39 = t26 & t38;
				{
					let t40 = splat64(0u64.wrapping_shl(32u64 as u32));
					res = bsl_w(t39, t40, res);
					live = live & !t39;
				}
				let t41 = t26 & live;
				if any(&t41) {
					let t42 = splat64(1u64.wrapping_shl(32u64 as u32)) | x11;
					res = bsl_w(t41, t42, res);
					live = live & !t41;
				}
			}
			if any(&live) {
				let mut t43: bool = x6 == 2u32;
				if !t43 {
					t43 = x6 == 3u32;
				}
				let mut t44 = splat(if t43 { u32::MAX } else { 0 });
				if (t43) {
					let t45: R<2>;
					let t46 = bits(&live);
					if t46.count_ones() <= 2 {
						let t47 = words2(x10);
						let mut t48 = [0u32; 8];
						let mut t49 = t46;
						while t49 != 0 {
							let j = t49.trailing_zeros() as usize;
							t49 &= t49 - 1;
							let t50 = ib45829c242896b34(l, lid0, splat(u32::MAX), x0, t47[j]);
							t48[j] = if t50 { u32::MAX } else { 0 };
						}
						t45 = regs2(t48);
					} else {
						let t51 = splat64(x0 as usize as u64);
						t45 = i6fc59f1b4ef46230(l, lid0, live, t51, x10);
					}
					t44 = t45;
				}
				let t52 = live & t44;
				if any(&t52) {
					let t53: R<4>;
					let t54 = bits(&t52);
					if t54.count_ones() <= 2 {
						let t55 = words2(x10);
						let mut t56 = [0u32; 16];
						let mut t57 = t54;
						while t57 != 0 {
							let j = t57.trailing_zeros() as usize;
							t57 &= t57 - 1;
							let t58 = id8ca0cc452a728e2(l, lid0, splat(u32::MAX), x0, x1, x2, x3, x4, t55[j]);
							t56[j] = vgetq_lane_u32::<0>(t58[0]);
							t56[8 + j] = vgetq_lane_u32::<0>(t58[2]);
						}
						t53 = regs4(t56);
					} else {
						let t59 = splat64(x1 as usize as u64);
						let t60 = splat64(x2 as u64);
						let t61 = splat(x4);
						t53 = i93e420f144ec6cbe(l, lid0, t52, x0, t59, t60, x3, t61, x10);
					}
					x12 = t53;
					let t62 = lt64s(x12, splat64(0i64 as u64));
					let t63 = ge64s(x12, splat64((x7 as i64) as u64));
					let t64 = t62 | t63;
					let t65 = t52 & t64;
					{
						let t66 = splat64(0u64.wrapping_shl(32u64 as u32));
						res = bsl_w(t65, t66, res);
						live = live & !t65;
					}
					let t67 = t52 & live;
					if any(&t67) {
						let t68 = splat64(2u64.wrapping_shl(32u64 as u32)) | x12;
						res = bsl_w(t67, t68, res);
						live = live & !t67;
					}
				}
				if any(&live) {
					let t69: u32;
					if ((x7) == (0u32)) {
						t69 = 0u32;
					} else {
						t69 = 3u32;
					}
					let t70 = splat64((t69 as u64).wrapping_shl(32u64 as u32));
					res = bsl_w(live, t70, res);
					live = live & !live;
				}
			}
		}
	}
	res
}

/// `sk_remove_rows`.
pub(super) unsafe fn i1d3f8600a5e05d33(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: *const u8, x4: u32, x5: u32, x6: u32, x7: u32) {
	let mut x8: u32 = 0;
	let mut live = k;
	x8 = x6;
	loop {
		if !(x8 < x7) { break; }
		let t0 = i2a7d88ba22bba310(l, lid0, live, x3, x4, x8, 1u32);
		let t1: R<2> = lo(t0);
		let t2 = splat64(x1 as usize as u64);
		let t3 = splat(x2);
		let t4 = splat(x5);
		let t5 = iae61a24e5c3a5235(l, lid0, live, t2, t3, t1, t4);
		ice0d748c78a3f8e3(l, lid0, live, x0, t5, 1u64);
		let t6 = x8;
		x8 = x8.wrapping_add(1u32);
	}
}

/// `src_item`.
pub(super) unsafe fn i1d7e48c7a8bdd340(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, mut x1: R<2>, x2: &mut R<2>, x3: &mut R<2>) -> [u8; 80] {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(24usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(28usize) as *const u32).read_unaligned();
	let mut x4 = [0u8; 80];
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res: [u8; 80] = [0u8; 80];
	if !any(&live) { return res; }
	let t0 = i73e42819266dde6d(l, lid0, live, a0, a1);
	if any(&live) { core::ptr::copy(t0.as_ptr(), (x4.as_mut_ptr() as *const u8) as *mut u8, 80); }
	x5 = 0u32;
	't1: loop {
		if !true { break; }
		x6 = ((x4.as_mut_ptr() as *const u8).wrapping_add(48usize) as *const u32).read_unaligned().wrapping_sub(((x4.as_mut_ptr() as *const u8).wrapping_add(44usize) as *const u32).read_unaligned());
		x7 = i90ec3571dd8c45c9(l, lid0, live, x4.as_mut_ptr() as *const u8);
		let t2 = splat(x6.wrapping_add(x7));
		let t3 = clt_r(x1, t2);
		let t4 = splat(if x5.wrapping_add(1u32) == a2 { u32::MAX } else { 0 });
		let t5 = t3 | t4;
		let t6 = t5 & live;
		if any(&t6) {
			let t7 = splat(x6);
			let t8 = cge_r(x1, t7);
			(*x3) = t8;
			let mut t9 = Z2;
			let t10 = live & (*x3);
			let t11 = live & !(*x3);
			if any(&t10) {
				let t12: R<2>;
				let t13 = bits(&t10);
				if t13.count_ones() <= 2 {
					let mut t14 = [0u32; 8];
					let mut t15 = t13;
					while t15 != 0 {
						let j = t15.trailing_zeros() as usize;
						t15 &= t15 - 1;
						let t16: *const u8 = ((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const *const u8).read_unaligned();
						let t17 = i155e2e3d3c310fd2(l, lid0, splat(u32::MAX), t16);
						t14[j] = t17;
					}
					t12 = regs2(t14);
				} else {
					let t18: *const u8 = ((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const *const u8).read_unaligned();
					let t19 = i155e2e3d3c310fd2(l, lid0, t10, t18);
					t12 = splat(t19);
				}
				let t20 = t12 + x1;
				let t21 = splat(x6);
				let t22 = t20 - t21;
				let t23: R<4>;
				let t24 = bits(&t10);
				if t24.count_ones() <= 2 {
					let t25 = words2(t22);
					let mut t26 = [0u32; 16];
					let mut t27 = t24;
					while t27 != 0 {
						let j = t27.trailing_zeros() as usize;
						t27 &= t27 - 1;
						let t28: *const u8 = ((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const *const u8).read_unaligned();
						let t29 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), t28, t25[j], 1u32);
						t26[j] = vgetq_lane_u32::<0>(t29[0]);
						t26[8 + j] = vgetq_lane_u32::<0>(t29[2]);
					}
					t23 = regs4(t26);
				} else {
					let t30: *const u8 = ((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const *const u8).read_unaligned();
					let t31 = splat64(t30 as usize as u64);
					let t32 = splat(1u32);
					t23 = i4fb7f6b3b6655369(l, lid0, t10, t31, t22, t32);
				}
				let t33: R<2> = lo(t23);
				t9 = bsl_r(t10, t33, t9);
			}
			{
				let t34 = splat(((x4.as_mut_ptr() as *const u8).wrapping_add(44usize) as *const u32).read_unaligned());
				let t35 = t34 + x1;
				t9 = bsl_r(t11, t35, t9);
			}
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(live, t9, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
			res = ((x4.as_mut_ptr() as *const u8) as *const [u8; 80]).read_unaligned();
			return res;
		}
		let t36 = splat(x6.wrapping_add(x7));
		x1 = x1 - t36;
		let t37 = i73e42819266dde6d(l, lid0, live, a0, ((x4.as_mut_ptr() as *const u8).wrapping_add(52usize) as *const u32).read_unaligned());
		if any(&live) { core::ptr::copy(t37.as_ptr(), (x4.as_mut_ptr() as *const u8) as *mut u8, 80); }
		let t38 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res
}

/// `delta_refer`.
pub(super) unsafe fn i1d8114d53f61549b(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, arg2_x1: *const u8, x2: u32) {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	(x0.wrapping_add(64usize) as *mut u32).write_unaligned(809911634u32);
	x3 = 0u32;
	x4 = 0u32;
	't0: loop {
		if !(x4 < x2) { break; }
		't1: {
			let mut t2: bool = (arg2_x1.wrapping_add((2u32.wrapping_mul(x4) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() == 4294967295u32;
			if !t2 {
				t2 = x3 >= 30u32;
			}
			if t2 {
				break 't1;
			}
			(x0.wrapping_add((72u32.wrapping_add(8u32.wrapping_mul(x3)) as u64) as usize) as *mut u32).write_unaligned((arg2_x1.wrapping_add((2u32.wrapping_mul(x4) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(x0.wrapping_add((76u32.wrapping_add(8u32.wrapping_mul(x3)) as u64) as usize) as *mut u32).write_unaligned((arg2_x1.wrapping_add((2u32.wrapping_mul(x4).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t3 = x3;
			x3 = x3.wrapping_add(1u32);
		}
		let t4 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	(x0.wrapping_add(68usize) as *mut u32).write_unaligned(x3);
}

/// `i128_max`.
#[inline]
pub(super) unsafe fn i1d982a365fc955e1(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> [[u8; 16]; 8] {
	let mut live = k;
	let mut res: [[u8; 16]; 8] = [[0u8; 16]; 8];
	let t0 = i4a8d0c90f1d71eb9(l, lid0, live, x0b, x0i, x1b, x1i);
	let t1 = i9725f55a1aebd758(l, lid0, live, t0, x1b, x1i, x0b, x0i);
	for j in 0..8 { { res[j] = (((t1.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `rows_init`.
pub(super) unsafe fn i1e129e640230e06e(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>, x3: *const u8, x4: u32, x5: R<2>) {
	let mut x6: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x6 = 0u32;
	loop {
		if !(x6 < x4) { break; }
		let t0 = splat(x6.wrapping_mul(776u32));
		let t1 = x2 + t0;
		let t2 = Z2;
		let t3 = t1 + t2;
		let t4 = splat((x3.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() & 255u32);
		let t5 = words2(t3);
		stj_u32(live, t4, |j| (x0 as *mut u8).add(t5[j] as usize * 1));
		let t6: i32;
		if (((x3.wrapping_add((((x6) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (65540u32)) {
			t6 = -2147483648i32;
		} else {
			t6 = 0i32;
		}
		let t7 = splat(x6.wrapping_mul(776u32));
		let t8 = x2 + t7;
		let t9 = splat(4u32);
		let t10 = t8 + t9;
		let t11 = splat(t6 as u32);
		let t12 = words2(t10);
		stj_u32(live, t11, |j| (x0 as *mut u8).add(t12[j] as usize * 1));
		let t13 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t14 = splat(8u32);
	let t15 = x1 + t14;
	let t16 = words2(t15);
	stj_u32(live, x5, |j| (x0 as *mut u8).add(t16[j] as usize * 1));
	let t17 = splat(20u32);
	let t18 = x1 + t17;
	let t19 = splat(x4);
	let t20 = words2(t18);
	stj_u32(live, t19, |j| (x0 as *mut u8).add(t20[j] as usize * 1));
	let t21 = splat(24u32);
	let t22 = x1 + t21;
	let t23 = splat(x4);
	i56bee6919b727b41(l, lid0, live, x0, t22, x2, t23, 8u32);
}

/// `sk_cell`.
#[inline]
pub(super) unsafe fn i1e17bc04b79df553(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0: u32;
	if ((x1) < (32u32)) {
		t0 = x1;
	} else {
		t0 = 32u32;
	}
	res = x0.wrapping_mul(32u32).wrapping_add(t0).wrapping_sub(1u32);
	return res;
}

/// `ukl_atomic_add`.
pub(super) unsafe fn i1e5b5188ef48fa5e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = words4(x0);
	let t1 = words2(x1);
	let mut t2 = [0u32; 8];
	let t3 = words2(live);
	for j in 0..8 { if t3[j] != 0 { t2[j] = AtomicU32::from_ptr((((t0[8 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32).fetch_add(t1[j] as u32, Relaxed) as u32; } }
	res = R([vld1q_u32(t2.as_ptr().add(0)), vld1q_u32(t2.as_ptr().add(4))]);
	return res;
}

/// `merge_places_inner`.
pub(super) unsafe fn i1e8b8773b4a03fa8(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = i2d77f76d95ae4c9c(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t14, 40);
		let t16 = ia57580007c500a69(l, lid0, live, t12, t15);
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = i85c279888c4e1613(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = i7ecc7e43b0d5e686(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = ix_on(live, t13);
		let t21 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t20, 64);
		let t22 = ix_on(live, t13);
		let t23 = ld_u32((t19.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t22, 104);
		let t24 = ix_on(live, t13);
		let t25 = ld_u32((t19.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t24, 104);
		x15 = ic7aab19cdb1ec431(l, lid0, live, t21, 32u32, t23, t25);
		let t26 = ix_on(live, t13);
		let t27 = ld_u64((t11.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t26, 40);
		let t28 = ie97465fd132fcc5e(l, lid0, live, t27);
		let t29 = i85c279888c4e1613(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t30 = t28 * t29;
		let t31 = clt_r(t0, t30);
		let t32 = live & t31;
		if any(&t32) {
			let t33 = ib168dc9bf30b59ac(l, lid0, t32, t11.as_ptr() as *const u8, 0u32, x13);
			i8d95ab4040a03559(l, lid0, t32, t11.as_ptr() as *const u8, 0u32, x13, t33.as_ptr() as *const u8, 0u32, x10);
		}
		let t34 = i64061235876550ca(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t35 = clt_r(t0, t34);
		let t36 = live & t35;
		if any(&t36) {
			ie1a7e3ac719fe62c(l, lid0, t36, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x13, x10);
		}
		let t37 = id620926582a9821e(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t38 = ix_on(live, t13);
		let t39 = ld_u32((t37.as_ptr() as *const u8) as *const u8, t38, 216);
		let t40 = id620926582a9821e(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t41 = ix_on(live, t13);
		let t42 = ld_u32((t40.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t41, 216);
		let t43 = t39 + t42;
		let t44 = i85c279888c4e1613(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t45 = t43 * t44;
		let t46 = clt_r(t0, t45);
		let t47 = live & t46;
		if any(&t47) {
			let t48 = ib168dc9bf30b59ac(l, lid0, t47, t11.as_ptr() as *const u8, 0u32, x13);
			icb6c87a6c5c4c942(l, lid0, t47, x13, t19.as_ptr() as *const u8, 0u32, t48.as_ptr() as *const u8, 0u32, x15, x10);
		}
		let t49 = id620926582a9821e(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t50 = ix_on(live, t13);
		let t51 = ld_u32((t49.as_ptr() as *const u8) as *const u8, t50, 216);
		let t52 = ib168dc9bf30b59ac(l, lid0, live, t11.as_ptr() as *const u8, 0u32, x13);
		let t53 = ix_on(live, t13);
		let t54 = ld_u32((t52.as_ptr() as *const u8).wrapping_add(228u64 as usize) as *const u8, t53, 304);
		let t55 = splat(1u32);
		let t56 = t54 + t55;
		let t57 = t51 * t56;
		let t58 = clt_r(t0, t57);
		let t59 = live & t58;
		if any(&t59) {
			let t60 = ib168dc9bf30b59ac(l, lid0, t59, t11.as_ptr() as *const u8, 0u32, x13);
			let t61 = bits(&t59);
			if t61.count_ones() <= 2 {
				let t62 = words2(x15);
				let mut t63 = t61;
				while t63 != 0 {
					let j = t63.trailing_zeros() as usize;
					t63 &= t63 - 1;
					let t64: *const u8 = ((t19.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(104));
					let t65: *const u8 = ((t60.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(304));
					i8ed4fdab4c5b9d61(l, lid0, x13, t64, t65, t62[j], x10.wrapping_add(j as u32));
				}
			} else {
				i5c274b2f7fc19dc8(l, lid0, t59, x13, t19.as_ptr() as *const u8, 0u32, t60.as_ptr() as *const u8, 0u32, x15, x10);
			}
		}
	}
}

/// `anti_rows_header_items_n`.
#[inline]
pub(super) unsafe fn i1eaebd08e07f1f6f(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `merge_rowsout_items_inner`.
pub(super) unsafe fn i1ee3d553a998cf8d(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					i2dbcbc73de655b8f(l, lid0, arg0);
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
							let t24 = i085e2cdc78c82cd1(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i085e2cdc78c82cd1(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `text_it`.
pub(super) unsafe fn i1f71eeb1ac36348e(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> [u8; 40] {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	let mut x1_0: u32 = 0;
	let mut x1_4: u32 = 0;
	let mut x1_8: u32 = 0;
	let mut x1_12: u32 = 0;
	let mut x1_16: u32 = 0;
	let mut x1_20: u32 = 0;
	let mut x1_24: u32 = 0;
	let mut x1_28: u32 = 0;
	let mut x1_32: u32 = 0;
	let mut x1_36: u32 = 0;
	let mut live = k;
	let mut res: [u8; 40] = [0u8; 40];
	if !any(&live) { return res; }
	x1_0 = (x0 as *const u32).read_unaligned();
	x1_4 = (x0.wrapping_add(4) as *const u32).read_unaligned();
	x1_8 = (x0.wrapping_add(8) as *const u32).read_unaligned();
	x1_12 = (x0.wrapping_add(12) as *const u32).read_unaligned();
	x1_16 = (x0.wrapping_add(16) as *const u32).read_unaligned();
	x1_20 = (x0.wrapping_add(20) as *const u32).read_unaligned();
	x1_24 = a0;
	x1_28 = 0u32;
	x1_32 = 0u32;
	x1_36 = 0u32;
	let mut t0 = [0u8; 40];
	(t0.as_mut_ptr().add(0) as *mut u32).write_unaligned(x1_0);
	(t0.as_mut_ptr().add(4) as *mut u32).write_unaligned(x1_4);
	(t0.as_mut_ptr().add(8) as *mut u32).write_unaligned(x1_8);
	(t0.as_mut_ptr().add(12) as *mut u32).write_unaligned(x1_12);
	(t0.as_mut_ptr().add(16) as *mut u32).write_unaligned(x1_16);
	(t0.as_mut_ptr().add(20) as *mut u32).write_unaligned(x1_20);
	(t0.as_mut_ptr().add(24) as *mut u32).write_unaligned(x1_24);
	(t0.as_mut_ptr().add(28) as *mut u32).write_unaligned(x1_28);
	(t0.as_mut_ptr().add(32) as *mut u32).write_unaligned(x1_32);
	(t0.as_mut_ptr().add(36) as *mut u32).write_unaligned(x1_36);
	res = (t0.as_ptr() as *const [u8; 40]).read_unaligned();
	return res;
}

/// `ic_get`.
pub(super) unsafe fn i1f97cc149e811899(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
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
		loop {
			let t20 = x7 - x6;
			let t21 = cgt_r(t20, t7);
			let t22 = t21 & live;
			if !any(&t22) { break; }
			let t23 = x6 + x7;
			x8 = R(core::array::from_fn(|r| vshlq_u32(t23[r], vdupq_n_s32(-1))));
			let t24 = id3dcf45f96c227e1(l, lid0, live, x0, x8);
			let t25 = cle_r(t24, x1);
			let t26 = t25 & live;
			if any(&t26) {
				x6 = x8;
			} else {
				x7 = x8;
			}
		}
		let t27 = i6a77f5b9a2577c76(l, lid0, live, x0);
		let t28: R<2> = lo(x6);
		let t29: R<2> = lo(x3);
		let t30 = cat_w(t28, Z2) * cat_w(t29, Z2);
		let t31 = i8f3062660cf2841b(l, lid0, live, x3);
		let t32 = if686c342a652ee2a(l, lid0, live, t27, t30, t31);
		res = x5 + t32;
		return res;
	}
	let t33 = splat(3u32);
	let t34 = ceq_r(x2, t33);
	let t35 = t34 & live;
	if any(&t35) {
		let t36 = ceq_r(x3, t4);
		let mut t37 = Z4;
		let t38 = live & t36;
		let t39 = live & !t36;
		{
			let t40 = splat64(0u64);
			t37 = bsl_w(t38, t40, t37);
		}
		if any(&t39) {
			let t41: R<4>;
			let t42 = bits(&t39);
			if t42.count_ones() <= 2 {
				let t43 = words4(x0);
				let mut t44 = [0u32; 16];
				let mut t45 = t42;
				while t45 != 0 {
					let j = t45.trailing_zeros() as usize;
					t45 &= t45 - 1;
					let t46 = i4d701c88fb99c125(l, lid0, splat(u32::MAX), ((t43[8 + j] as u64) << 32 | t43[j] as u64) as usize as *const u8);
					let t47: u64 = t46 as usize as u64;
					t44[j] = t47 as u32;
					t44[8 + j] = (t47 >> 32) as u32;
				}
				t41 = regs4(t44);
			} else {
				t41 = i6a77f5b9a2577c76(l, lid0, t39, x0);
			}
			let t48: R<2> = lo(x1);
			let t49: R<2> = lo(x3);
			let t50 = cat_w(t48, Z2) * cat_w(t49, Z2);
			let t51: R<4>;
			let t52 = bits(&t39);
			if t52.count_ones() <= 2 {
				let t53 = words2(x3);
				let mut t54 = [0u32; 16];
				let mut t55 = t52;
				while t55 != 0 {
					let j = t55.trailing_zeros() as usize;
					t55 &= t55 - 1;
					let t56 = i7f6e73bf88b6e7ad(l, lid0, splat(u32::MAX), t53[j]);
					let t57: u64 = t56;
					t54[j] = t57 as u32;
					t54[8 + j] = (t57 >> 32) as u32;
				}
				t51 = regs4(t54);
			} else {
				t51 = i8f3062660cf2841b(l, lid0, t39, x3);
			}
			let t58: R<4>;
			let t59 = bits(&t39);
			if t59.count_ones() <= 2 {
				let t60 = words4(t41);
				let t61 = words4(t50);
				let t62 = words4(t51);
				let mut t63 = [0u32; 16];
				let mut t64 = t59;
				while t64 != 0 {
					let j = t64.trailing_zeros() as usize;
					t64 &= t64 - 1;
					let t65 = i2227fffacd1c5c72(l, lid0, splat(u32::MAX), ((t60[8 + j] as u64) << 32 | t60[j] as u64) as usize as *const u8, (t61[8 + j] as u64) << 32 | t61[j] as u64, (t62[8 + j] as u64) << 32 | t62[j] as u64);
					let t66: u64 = t65;
					t63[j] = t66 as u32;
					t63[8 + j] = (t66 >> 32) as u32;
				}
				t58 = regs4(t63);
			} else {
				t58 = if686c342a652ee2a(l, lid0, t39, t41, t50, t51);
			}
			t37 = bsl_w(t39, t58, t37);
		}
		x9 = t37;
		let t67 = x0 + splat64(32u64);
		let t68 = lda_u64(t67, live);
		let t69 = i3a0e1f38775a9b72(l, lid0, live, x1, t68);
		let t70 = x5 + t69;
		let t71 = x0 + splat64(40u64);
		let t72 = lda_u64(t71, live);
		let t73 = t70 + t72;
		res = t73 + x9;
		return res;
	}
	let t74 = splat(4u32);
	let t75 = ceq_r(x2, t74);
	let t76 = t75 & live;
	if any(&t76) {
		x10 = i33587c85458ef7c7(l, lid0, live, x0);
		let t77 = addrs_w(x10, live);
		x11 = R(core::array::from_fn(|r| vshlq_u32(x1[r], vnegq_s32(vdupq_n_s32((7u32 & 31) as i32)))));
		let t78 = x0 + splat64(16u64);
		let t79 = lda_u32(t78, live);
		let t80 = cat_w(lo(t79), Z2);
		let t81 = i7a07396f215cbf07(l, lid0, live, t80, x3);
		x12 = t81 * splat64(64u64);
		let t82: R<2> = lo(x11);
		let t83: R<2> = lo(x3);
		let t84 = cat_w(t82, Z2) * cat_w(t83, Z2);
		let t85 = i8f3062660cf2841b(l, lid0, live, x3);
		x13 = if686c342a652ee2a(l, lid0, live, x10, t84, t85);
		let t86: R<2> = lo(x11);
		let t87: R<2> = lo(x4);
		let t88 = cat_w(t86, Z2) * cat_w(t87, Z2);
		let t89 = x12 + t88;
		let t90 = i8f3062660cf2841b(l, lid0, live, x4);
		x14 = if686c342a652ee2a(l, lid0, live, x10, t89, t90);
		let t91 = splat(127u32);
		x15 = lo(x14) & t91;
		let t92 = i6a77f5b9a2577c76(l, lid0, live, x0);
		let t93 = shr64(x14, 7u64 as u32);
		let t94 = x1 & t91;
		let t95: R<2> = lo(t94);
		let t96: R<2> = lo(x15);
		let t97 = cat_w(t95, Z2) * cat_w(t96, Z2);
		let t98 = t93 + t97;
		let t99 = i8f3062660cf2841b(l, lid0, live, x15);
		x16 = if686c342a652ee2a(l, lid0, live, t92, t98, t99);
		let t100 = x5 + x13;
		res = t100 + x16;
		return res;
	}
	let t101 = i6a77f5b9a2577c76(l, lid0, live, x0);
	let t102: R<2> = lo(x1);
	let t103: R<2> = lo(x4);
	let t104 = cat_w(t102, Z2) * cat_w(t103, Z2);
	let t105 = i8f3062660cf2841b(l, lid0, live, x4);
	x17 = if686c342a652ee2a(l, lid0, live, t101, t104, t105);
	let t106 = i33587c85458ef7c7(l, lid0, live, x0);
	let t107: R<2> = lo(x3);
	let t108 = x17 * cat_w(t107, Z2);
	let t109 = i8f3062660cf2841b(l, lid0, live, x3);
	let t110 = if686c342a652ee2a(l, lid0, live, t106, t108, t109);
	res = x5 + t110;
	return res;
}

/// `merge_stats_items_inner`.
pub(super) unsafe fn i1fef79d7fa7aab81(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					i2dbcbc73de655b8f(l, lid0, arg0);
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
							let t24 = ide688ee76ed5a76f(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ide688ee76ed5a76f(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `consolidate_pscan_items_n`.
pub(super) unsafe fn i202a31c412207ae6(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x6_36: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i967e50dd4d3dab34(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	x6_36 = (t0.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, x6_36);
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		t4 = 1u32;
	}
	res = t4;
	return res;
}

/// `clif_rows_col`.
pub(super) unsafe fn i20806e5a1a1214f9(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<2> {
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13] = [Z2; 11];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = Z2;
	x3 = t0;
	x4 = t0;
	x3 = x1;
	x4 = x2;
	let t1 = splat(24u32);
	let t2 = x3 + t1;
	let t3: R<2> = lo(t2);
	let t4 = x0 + cat_w(t3, Z2);
	x5 = lda_u32(t4, live);
	x6 = x5;
	x7 = x3 + t1;
	let t5 = splat(18446744073709551608u64 as u32);
	x8 = x7 & t5;
	let t6 = splat(8u32);
	x9 = x6 * t6;
	x10 = x8 + x9;
	x11 = x4;
	let t7 = splat(776u32);
	x12 = x11 * t7;
	x13 = x10 + x12;
	res = x13;
	return res;
}

/// `wv_ours`.
pub(super) unsafe fn i208d9c52db6c30da(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32) -> R<2> {
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(x1 as usize as u64);
	let t1 = iota(x2);
	let t2 = Z2;
	let t3 = i3440cf059c1b5924(l, lid0, live, t0, t1, t2);
	let t4 = ix_on(live, t3);
	let t5 = ld_u32(x1 as *const u8, t4, 1);
	let t6 = splat64(x0 as usize as u64);
	x5 = i6ce1f8fa7d5fa41e(l, lid0, live, t6, t5, x3);
	let mut t7 = splat(if x4 == 6u32 { u32::MAX } else { 0 });
	if !(((x4) == (6u32))) {
		let t8 = i17e9c53fa921bb74(l, lid0, live, x0, x5);
		let t9 = splat(x4);
		t7 = cne_r(t8, t9);
	}
	let t10 = live & t7;
	{
		let t11 = splat(4294967295u32);
		res = bsl_r(t10, t11, res);
		live = live & !t10;
	}
	if any(&live) {
		res = bsl_r(live, x5, res);
		live = live & !live;
	}
	res
}

/// `i128_pick`.
pub(super) unsafe fn i20c3674eb50ee109(l: &Launch, lid0: u32, k: R<2>, x0: bool, x1: *const u8, x2: *const u8) -> [u8; 16] {
    let a0: u64 = (x1 as *const u64).read_unaligned();
    let a1: u64 = (x2 as *const u64).read_unaligned();
    let a2: i64 = (x1.wrapping_add(8usize) as *const i64).read_unaligned();
    let a3: i64 = (x2.wrapping_add(8usize) as *const i64).read_unaligned();
	let mut x3_0: u64 = 0;
	let mut x3_8: i64 = 0;
	let mut live = k;
	let mut res: [u8; 16] = [0u8; 16];
	if !any(&live) { return res; }
	let t0: u64;
	if x0 {
		t0 = a0;
	} else {
		t0 = a1;
	}
	x3_0 = t0;
	let t1: i64;
	if x0 {
		t1 = a2;
	} else {
		t1 = a3;
	}
	x3_8 = t1;
	let mut t2 = [0u8; 16];
	(t2.as_mut_ptr().add(0) as *mut u64).write_unaligned(x3_0);
	(t2.as_mut_ptr().add(8) as *mut i64).write_unaligned(x3_8);
	res = (t2.as_ptr() as *const [u8; 16]).read_unaligned();
	return res;
}

