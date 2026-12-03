//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `k0_pass_keep_inner`.
pub(super) unsafe fn ie90ae619ee0a4987(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg6: *const u8, arg7: *const u8, arg8: *const u8, arg9: *const u8, arg10: *const u8, arg11: *const u8, arg12: *const u8, arg13: *const u8, arg14: *const u8, arg15: *const u8, arg16: *const u8, arg17: *const u8, arg18: *const u8, arg19: *const u8, arg20: *const u8, arg21: *const u8, arg22: *const u8, arg23: *const u8, arg24: *const u8, arg25: *const u8, arg26: *const u8, arg29: *const u8, arg29_x28: *const u8, x29: u32, x30: u32, x31: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: bool = false;
	let mut x37: *const u8 = core::ptr::null();
	let mut x38: *const u8 = core::ptr::null();
	let mut x39: *const u8 = core::ptr::null();
	let mut x40: u32 = 0;
	let mut x42: u32 = 0;
	let mut x43: *const u8 = core::ptr::null();
	let mut x44: u32 = 0;
	let mut x45: u32 = 0;
	let mut x46: u32 = 0;
	let mut x47: u32 = 0;
	let mut x48: u32 = 0;
	let mut x49: u32 = 0;
	let mut x52: u32 = 0;
	let mut x53: u32 = 0;
	let mut x54: u32 = 0;
	let mut x55: bool = false;
	let mut x56: u32 = 0;
	let mut x59: u32 = 0;
	let mut x60: u32 = 0;
	let mut x68: u32 = 0;
	let mut x69: u32 = 0;
	let mut x73: u32 = 0;
	let mut x74: u32 = 0;
	let [mut x41, mut x50, mut x51, mut x57, mut x58, mut x61, mut x62, mut x63, mut x64, mut x67, mut x70, mut x71, mut x72, mut x65_0, mut x66_0, mut x65_4, mut x66_4] = [Z2; 17];
	let mut live = splat(u32::MAX);
	let t0 = i8c77112a7f5fe8d8(l, lid0, arg0, arg6, arg7, arg8, arg9, arg10, arg11, arg12, arg13, arg14, arg15, arg16, arg17, arg18, arg19, arg20, arg21, arg22, arg23, arg24, arg25, arg26);
	x33 = ia633b00d1c38c00e(l, lid0, arg5, x3, x29);
	if ((x33) == (4294967295u32)) {
		return;
	}
	x34 = i15ab0b271dd7a7a8(l, lid0, arg5, x3, x33);
	arg1 = arg1.wrapping_add(((x33.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x33.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x33.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x33.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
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
			    (arg29.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t11)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x36 = (arg29.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	if x36 {
		return;
	}
	x37 = if229e26828adcf7e(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	if (((x37.wrapping_add(320usize) as *const u64).read_unaligned()) != (18446744073709551615u64)) {
		return;
	}
	x38 = if229e26828adcf7e(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x39 = if229e26828adcf7e(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	if (((x30) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x30) as u64) || ((0u32) as u64) > ((x30) as u64 + 7))) {
		i33c4e8cd5e2c45f5(l, lid0, splat(u32::MAX));
		x42 = 0u32;
		't16: loop {
			if !(x42 < 8u32) { break; }
			if (((x37.wrapping_add((((352u32).wrapping_add((4u32).wrapping_mul(x42))) as u64) as usize) as *const u32).read_unaligned()) == (4294967295u32)) {
				return;
			}
			let t17 = x42;
			x42 = x42.wrapping_add(1u32);
		}
		x43 = i37de4d65f9a48ba9(l, lid0, splat(u32::MAX), t0.as_ptr(), arg2);
		x44 = i6416d751ff0676a5(l, lid0, splat(u32::MAX), x43);
		x45 = i1bb0b02f9dad0f9f(l, lid0, splat(u32::MAX), x37, x44);
		x46 = 64u32;
		x47 = 0u32;
		x48 = 0u32;
		loop {
			if !(x48 < x44) { break; }
			x49 = x30.wrapping_add(x48);
			let t18 = iota(x49);
			let t19 = splat(x44);
			let t20 = clt_r(t18, t19);
			let mut t21: R<2> = t20;
			if any(&t20) {
				let t22: R<4>;
				let t23 = bits(&t20);
				if t23.count_ones() <= 2 {
					let mut t24 = [0u32; 16];
					let mut t25 = t23;
					while t25 != 0 {
						let j = t25.trailing_zeros() as usize;
						t25 &= t25 - 1;
						let t26 = i3fb2d955a343f832(l, lid0, splat(u32::MAX), x43, x49.wrapping_add(j as u32));
						let t27: u64 = t26 as u64;
						t24[j] = t27 as u32;
						t24[8 + j] = (t27 >> 32) as u32;
					}
					t22 = regs4(t24);
				} else {
					t22 = i0f38248479890c42(l, lid0, t20, x43, t18);
				}
				let t28: R<2> = lo(t22);
				let t29: R<2>;
				let t30 = bits(&t20);
				if t30.count_ones() <= 2 {
					let t31 = words2(t28);
					let mut t32 = [0u32; 8];
					let mut t33 = t30;
					while t33 != 0 {
						let j = t33.trailing_zeros() as usize;
						t33 &= t33 - 1;
						let t34 = iaea155dbcabd9965(l, lid0, splat(u32::MAX), x38, t31[j]);
						t32[j] = t34;
					}
					t29 = regs2(t32);
				} else {
					t29 = i25a178ab43344164(l, lid0, t20, x38, t28);
				}
				let t35 = splat(4294967295u32);
				let t36 = ceq_r(t29, t35);
				t21 = bsl_r(t20, t36, t21);
			}
			x50 = t21;
			let mut t37 = Z2;
			let t38 = !x50;
			{
				let t39 = splat(1u32);
				t37 = bsl_r(x50, t39, t37);
			}
			{
				let t40 = Z2;
				t37 = bsl_r(t38, t40, t37);
			}
			let t41 = i36dc43b142ddab40(l, lid0, splat(u32::MAX), t37, x30, x31, arg29);
			x47 = x47.wrapping_add(t41);
			x48 = x48.wrapping_add(x31);
		}
		let t42 = splat(x47);
		x47 = i1f18baabe789c972(l, lid0, splat(u32::MAX), t42, x30, arg29);
		let t43 = Z2;
		x51 = t43;
		if (((x30) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x30) as u64) || ((0u32) as u64) > ((x30) as u64 + 7))) {
		} else {
			let t44 = iota(x30);
			let t45 = ceq_r(t44, t43);
			let t46 = live & t45;
			{
				let t47: R<2>;
				let t48 = bits(&t46);
				let mut t49 = [0u32; 8];
				let mut t50 = t48;
				while t50 != 0 {
					let j = t50.trailing_zeros() as usize;
					t50 &= t50 - 1;
					let t51 = if4a789fdf7d52a3e(l, lid0, x38, x47);
					t49[j] = t51;
				}
				t47 = regs2(t49);
				x51 = bsl_r(t46, t47, x51);
			}
		}
		x52 = i1f18baabe789c972(l, lid0, splat(u32::MAX), x51, x30, arg29);
		x53 = ie8c4148a3aa998d1(l, lid0, splat(u32::MAX), x38, x47);
		let t52 = if6cfa2182ee8fe25(l, lid0, splat(u32::MAX), x38);
		let t53: u32;
		if ((x53) != (t52)) {
			t53 = 32u32.wrapping_add(4u32.wrapping_mul(x53));
		} else {
			t53 = 0u32;
		}
		x54 = t53;
		let t54: u64 = 384u64.wrapping_add((x38.wrapping_add(352usize) as *const u64).read_unaligned()).wrapping_add(x54 as u64).wrapping_add((x47.wrapping_sub(x52) as u64).wrapping_mul(x46 as u64));
		x55 = i8e0c80718530827d(l, lid0, splat(u32::MAX), arg5, 12u32, t54);
		let t55: u32;
		if x55 {
			t55 = 1u32;
		} else {
			t55 = 0u32;
		}
		let t56 = splat(t55);
		let t57 = i994f3eb67a515e2c(l, lid0, splat(u32::MAX), t56, x30, x31, arg29);
		let t58 = splat(t57);
		let t59 = i1f18baabe789c972(l, lid0, splat(u32::MAX), t58, x30, arg29);
		if ((t59) == (0u32)) {
			return;
		}
		if ((x54) != (0u32)) {
			i2aab61c1047d938d(l, lid0, splat(u32::MAX), x38, x53, x30, x31);
		}
		x56 = 384u32.wrapping_add((x38.wrapping_add(352usize) as *const u64).read_unaligned() as u32);
		x57 = t43;
		x58 = t43;
		x59 = 0u32;
		loop {
			if !(x59 < x44) { break; }
			x60 = x30.wrapping_add(x59);
			x61 = t43;
			let t60 = splat(4294967295u32);
			x62 = t60;
			x63 = t43;
			if (((x60) as u64 + 7) <= u32::MAX as u64 && ((x60) as u64) >= ((x44) as u64)) {
			} else if ((x60) as u64 + 7) < ((x44) as u64) {
				let t61 = iota(x60);
				let t62 = i0f38248479890c42(l, lid0, splat(u32::MAX), x43, t61);
				x61 = lo(t62);
				x62 = i25a178ab43344164(l, lid0, splat(u32::MAX), x38, x61);
				let t63: R<2>;
				if (4u32) == 4u32 && ((x60.wrapping_mul(4u32).wrapping_add(400u32)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 {
					let t64 = (x37 as *const u8).add((x60.wrapping_mul(4u32).wrapping_add(400u32) as usize) * 1);
					t63 = R(core::array::from_fn(|r| vld1q_u32((t64 as *const u32).add(4 * r))));
				} else {
					let mut t65 = Z2;
					if ((x60.wrapping_mul(4u32).wrapping_add(400u32)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 {
						let t66 = (x37 as *const u8).add((x60.wrapping_mul(4u32).wrapping_add(400u32) as usize) * 1);
						let t67 = (4u32 as usize) * 1;
						t65 = ldj_u32(|j| t66.add(j * t67) as *const u8);
					} else {
						let t68: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x60.wrapping_mul(4u32).wrapping_add(400u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
						t65 = ld_u32(x37 as *const u8, t68, 1);
					}
					t63 = t65;
				}
				x63 = t63;
			} else {
				let t69 = iota(x60);
				let t70 = splat(x44);
				let t71 = clt_r(t69, t70);
				let t72 = live & t71;
				if any(&t72) {
					let t73: R<4>;
					let t74 = bits(&t72);
					if t74.count_ones() <= 2 {
						let mut t75 = [0u32; 16];
						let mut t76 = t74;
						while t76 != 0 {
							let j = t76.trailing_zeros() as usize;
							t76 &= t76 - 1;
							let t77 = i3fb2d955a343f832(l, lid0, splat(u32::MAX), x43, x60.wrapping_add(j as u32));
							let t78: u64 = t77 as u64;
							t75[j] = t78 as u32;
							t75[8 + j] = (t78 >> 32) as u32;
						}
						t73 = regs4(t75);
					} else {
						t73 = i0f38248479890c42(l, lid0, t72, x43, t69);
					}
					let t79: R<2> = lo(t73);
					x61 = bsl_r(t72, t79, x61);
					let t80: R<2>;
					let t81 = bits(&t72);
					if t81.count_ones() <= 2 {
						let t82 = words2(x61);
						let mut t83 = [0u32; 8];
						let mut t84 = t81;
						while t84 != 0 {
							let j = t84.trailing_zeros() as usize;
							t84 &= t84 - 1;
							let t85 = iaea155dbcabd9965(l, lid0, splat(u32::MAX), x38, t82[j]);
							t83[j] = t85;
						}
						t80 = regs2(t83);
					} else {
						t80 = i25a178ab43344164(l, lid0, t72, x38, x61);
					}
					x62 = bsl_r(t72, t80, x62);
					let t86: R<2>;
					if (4u32) == 4u32 && ((x60.wrapping_mul(4u32).wrapping_add(400u32)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t72) {
						let t87 = (x37 as *const u8).add((x60.wrapping_mul(4u32).wrapping_add(400u32) as usize) * 1);
						t86 = R(core::array::from_fn(|r| vld1q_u32((t87 as *const u32).add(4 * r))));
					} else {
						let mut t88 = Z2;
						if ((x60.wrapping_mul(4u32).wrapping_add(400u32)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t72) {
							let t89 = (x37 as *const u8).add((x60.wrapping_mul(4u32).wrapping_add(400u32) as usize) * 1);
							let t90 = (4u32 as usize) * 1;
							t88 = ldj_u32(|j| t89.add(j * t90) as *const u8);
						} else {
							let t91: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x60.wrapping_mul(4u32).wrapping_add(400u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
							let t92 = ix_on(t72, t91);
							t88 = ld_u32(x37 as *const u8, t92, 1);
						}
						t86 = t88;
					}
					x63 = bsl_r(t72, t86, x63);
				}
			}
			let t93 = ceq_r(x62, t60);
			let t94 = iota(x60);
			let t95 = splat(x44);
			let t96 = clt_r(t94, t95);
			x64 = t96 & t93;
			let mut t97 = Z2;
			let t98 = !x64;
			{
				let t99 = splat(1u32);
				t97 = bsl_r(x64, t99, t97);
			}
			{
				t97 = bsl_r(t98, t43, t97);
			}
			let t100 = i44a0ad7e9764c1b8(l, lid0, splat(u32::MAX), t97, x30, x31, arg29);
			let t101 = iota(0u32);
			x65_0 = ld_u32((t100.as_ptr() as *const u8) as *const u8, t101, 8);
			x65_4 = ld_u32((t100.as_ptr() as *const u8).wrapping_add(4) as *const u8, t101, 8);
			let t102 = i44a0ad7e9764c1b8(l, lid0, splat(u32::MAX), x63, x30, x31, arg29);
			x66_0 = ld_u32((t102.as_ptr() as *const u8) as *const u8, t101, 8);
			x66_4 = ld_u32((t102.as_ptr() as *const u8).wrapping_add(4) as *const u8, t101, 8);
			let t103 = splat(x52);
			let t104 = clt_r(x58, t103);
			let mut t105 = Z2;
			let t106 = !t104;
			{
				let t107 = splat(x52);
				let t108 = t107 - x58;
				let t109 = clt_r(t108, x65_4);
				let mut t110 = Z2;
				let t111 = t104 & t109;
				let t112 = t104 & !t109;
				{
					let t113 = splat(x52);
					let t114 = t113 - x58;
					t110 = bsl_r(t111, t114, t110);
				}
				{
					t110 = bsl_r(t112, x65_4, t110);
				}
				t105 = bsl_r(t104, t110, t105);
			}
			{
				t105 = bsl_r(t106, t43, t105);
			}
			x67 = t105;
			if (((x30) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x30) as u64) || ((0u32) as u64) > ((x30) as u64 + 7))) {
			} else {
				let t115 = iota(x30);
				let t116 = ceq_r(t115, t43);
				let t117 = live & t116;
				{
					x68 = 0u32;
					let mut t118 = t117;
					loop {
						let t119 = splat(x68);
						let t120 = clt_r(t119, x67);
						t118 = t118 & t120;
						if !any(&t118) { break; }
						x69 = (x38.wrapping_add(376usize) as *const u64).read_unaligned() as u32;
						if any(&t118) { (arg29_x28.wrapping_add((1u32.wrapping_add(x68) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x69); }
						if any(&t118) { (x38.wrapping_add(376usize) as *mut u64).write_unaligned((x38.wrapping_add((x69.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned() as u64); }
						let t121 = t118 & live;
						let t122 = x68;
						x68 = x68.wrapping_add(1u32);
					}
				}
			}
			i33c4e8cd5e2c45f5(l, lid0, splat(u32::MAX));
			if (((x60) as u64 + 7) <= u32::MAX as u64 && ((x60) as u64) >= ((x44) as u64)) {
			} else if ((x60) as u64 + 7) < ((x44) as u64) {
				x70 = x58 + x65_0;
				let t123 = cne_r(x62, t60);
				let mut t124 = Z2;
				let t125 = !t123;
				{
					t124 = bsl_r(t123, x62, t124);
				}
				if any(&t125) {
					let t126 = splat(x52);
					let t127 = clt_r(x70, t126);
					let mut t128 = Z2;
					let t129 = t125 & t127;
					let t130 = t125 & !t127;
					if any(&t129) {
						let t131 = splat(1u32);
						let t132 = t131 + x65_0;
						let t133 = ix_on(t129, t132);
						let t134 = arg29_x28 as *const u32;
						let mut t135 = Z2;
						let t136 = words2(t133);
						t135 = ldj_u32(|j| t134.add(t136[j] as usize) as *const u8);
						t128 = bsl_r(t129, t135, t128);
					}
					{
						let t137 = splat(x52);
						let t138 = x70 - t137;
						let t139 = splat(x46);
						let t140 = t138 * t139;
						let t141 = splat(x56);
						let t142 = t141 + t140;
						t128 = bsl_r(t130, t142, t128);
					}
					t124 = bsl_r(t125, t128, t124);
				}
				x71 = t124;
				x72 = x57 + x66_0;
				let t143 = splat(4u32);
				let t144 = x71 + t143;
				let t145 = words2(t144);
				stjf_u32(t43, |j| (x38 as *mut u8).add(t145[j] as usize * 1));
				x73 = 0u32;
				loop {
					if !(x73 < 4u32) { break; }
					let t146 = splat(0u16 as u32);
					let t147 = words2(x71);
					stjf_u16(t146, |j| (x38.wrapping_add(8u64 as usize).wrapping_add((2u32.wrapping_mul(x73) as u64) as usize) as *mut u8).add(t147[j] as usize * 1));
					let t148 = x73;
					x73 = x73.wrapping_add(1u32);
				}
				let t149 = splat(24u32);
				let t150 = x71 + t149;
				let t151 = splat(8u32);
				let t152 = words2(t150);
				stjf_u32(t151, |j| (x38 as *mut u8).add(t152[j] as usize * 1));
				let t153 = splat(28u32);
				let t154 = x71 + t153;
				let t155 = words2(t154);
				stjf_u32(t43, |j| (x38 as *mut u8).add(t155[j] as usize * 1));
				x74 = 0u32;
				loop {
					if !(x74 < 8u32) { break; }
					let t156 = x72 + x63;
					let t157 = i1a4cb9d486c9f4c4(l, lid0, splat(u32::MAX), x37, x44, x45, t156, x74);
					let t158 = i1a4cb9d486c9f4c4(l, lid0, splat(u32::MAX), x37, x44, x45, x72, x74);
					let t159 = t157 - t158;
					let t160 = splat(32u32);
					let t161 = x71 + t160;
					let t162 = splat(4u32.wrapping_mul(x74));
					let t163 = t161 + t162;
					let t164 = words2(t163);
					stjf_u32(t159, |j| (x38 as *mut u8).add(t164[j] as usize * 1));
					let t165 = x74;
					x74 = x74.wrapping_add(1u32);
				}
				let t166 = words2(x71);
				stjf_u32(x61, |j| (x38 as *mut u8).add(t166[j] as usize * 1));
				if any(&x64) {
					i721977ba6ac56a3d(l, lid0, x64, x38, x71);
				}
			} else {
				let t167 = splat(x44);
				let t168 = clt_r(t94, t167);
				let t169 = live & t168;
				if any(&t169) {
					x70 = x58 + x65_0;
					let t170 = cne_r(x62, t60);
					let mut t171 = Z2;
					let t172 = t169 & t170;
					let t173 = t169 & !t170;
					{
						t171 = bsl_r(t172, x62, t171);
					}
					if any(&t173) {
						let t174 = splat(x52);
						let t175 = clt_r(x70, t174);
						let mut t176 = Z2;
						let t177 = t173 & t175;
						let t178 = t173 & !t175;
						if any(&t177) {
							let t179 = splat(1u32);
							let t180 = t179 + x65_0;
							let t181 = ix_on(t177, t180);
							let t182 = arg29_x28 as *const u32;
							let mut t183 = Z2;
							let t184 = words2(t181);
							t183 = ldj_u32(|j| t182.add(t184[j] as usize) as *const u8);
							t176 = bsl_r(t177, t183, t176);
						}
						{
							let t185 = splat(x52);
							let t186 = x70 - t185;
							let t187 = splat(x46);
							let t188 = t186 * t187;
							let t189 = splat(x56);
							let t190 = t189 + t188;
							t176 = bsl_r(t178, t190, t176);
						}
						t171 = bsl_r(t173, t176, t171);
					}
					x71 = t171;
					x72 = x57 + x66_0;
					let t191 = splat(4u32);
					let t192 = x71 + t191;
					let t193 = words2(t192);
					stj_u32(t169, t43, |j| (x38 as *mut u8).add(t193[j] as usize * 1));
					x73 = 0u32;
					loop {
						if !(x73 < 4u32) { break; }
						let t194 = splat(0u16 as u32);
						let t195 = words2(x71);
						stj_u16(t169, t194, |j| (x38.wrapping_add(8u64 as usize).wrapping_add((2u32.wrapping_mul(x73) as u64) as usize) as *mut u8).add(t195[j] as usize * 1));
						let t196 = x73;
						x73 = x73.wrapping_add(1u32);
					}
					let t197 = splat(24u32);
					let t198 = x71 + t197;
					let t199 = splat(8u32);
					let t200 = words2(t198);
					stj_u32(t169, t199, |j| (x38 as *mut u8).add(t200[j] as usize * 1));
					let t201 = splat(28u32);
					let t202 = x71 + t201;
					let t203 = words2(t202);
					stj_u32(t169, t43, |j| (x38 as *mut u8).add(t203[j] as usize * 1));
					x74 = 0u32;
					loop {
						if !(x74 < 8u32) { break; }
						let t204 = x72 + x63;
						let t205: R<2>;
						let t206 = bits(&t169);
						if t206.count_ones() <= 2 {
							let t207 = words2(t204);
							let mut t208 = [0u32; 8];
							let mut t209 = t206;
							while t209 != 0 {
								let j = t209.trailing_zeros() as usize;
								t209 &= t209 - 1;
								let t210 = i6845239a470c3bea(l, lid0, splat(u32::MAX), x37, x44, x45, t207[j], x74);
								t208[j] = t210;
							}
							t205 = regs2(t208);
						} else {
							t205 = i1a4cb9d486c9f4c4(l, lid0, t169, x37, x44, x45, t204, x74);
						}
						let t211: R<2>;
						let t212 = bits(&t169);
						if t212.count_ones() <= 2 {
							let t213 = words2(x72);
							let mut t214 = [0u32; 8];
							let mut t215 = t212;
							while t215 != 0 {
								let j = t215.trailing_zeros() as usize;
								t215 &= t215 - 1;
								let t216 = i6845239a470c3bea(l, lid0, splat(u32::MAX), x37, x44, x45, t213[j], x74);
								t214[j] = t216;
							}
							t211 = regs2(t214);
						} else {
							t211 = i1a4cb9d486c9f4c4(l, lid0, t169, x37, x44, x45, x72, x74);
						}
						let t217 = t205 - t211;
						let t218 = splat(32u32);
						let t219 = x71 + t218;
						let t220 = splat(4u32.wrapping_mul(x74));
						let t221 = t219 + t220;
						let t222 = words2(t221);
						stj_u32(t169, t217, |j| (x38 as *mut u8).add(t222[j] as usize * 1));
						let t223 = x74;
						x74 = x74.wrapping_add(1u32);
					}
					let t224 = words2(x71);
					stj_u32(t169, x61, |j| (x38 as *mut u8).add(t224[j] as usize * 1));
					let t225 = t169 & x64;
					if any(&t225) {
						i721977ba6ac56a3d(l, lid0, t225, x38, x71);
					}
				}
			}
			x58 = x58 + x65_4;
			x57 = x57 + x66_4;
			i33c4e8cd5e2c45f5(l, lid0, splat(u32::MAX));
			x59 = x59.wrapping_add(x31);
		}
		if (((x30) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x30) as u64) || ((0u32) as u64) > ((x30) as u64 + 7))) {
		} else {
			let t226 = iota(x30);
			let t227 = ceq_r(t226, t43);
			let t228 = live & t227;
			{
				if any(&t228) { (x38.wrapping_add(368usize) as *mut u64).write_unaligned((x38.wrapping_add(368usize) as *const u64).read_unaligned().wrapping_add(x47 as u64)); }
				if ((x47) > (x52)) {
					if any(&t228) { (x38.wrapping_add(352usize) as *mut u64).write_unaligned(x56.wrapping_add(x47.wrapping_sub(x52).wrapping_mul(x46)).wrapping_sub(384u32) as u64); }
				}
			}
		}
	} else {
		let t229 = iota(x30);
		let t230 = Z2;
		let t231 = ceq_r(t229, t230);
		let t232 = live & t231;
		if any(&t232) {
			x40 = 0u32;
			let mut t233 = t232;
			loop {
				let t234: R<2>;
				let t235 = bits(&t233);
				let mut t236 = [0u32; 8];
				let mut t237 = t235;
				while t237 != 0 {
					let j = t237.trailing_zeros() as usize;
					t237 &= t237 - 1;
					let t238 = i2f8ba3661375c634(l, lid0, x39);
					t236[j] = t238;
				}
				t234 = regs2(t236);
				let t239 = splat(x40);
				let t240 = clt_r(t239, t234);
				t233 = t233 & t240;
				if !any(&t233) { break; }
				let mut t241 = Z2;
				let t242: R<4>;
				let t243 = bits(&t233);
				let mut t244 = [0u32; 16];
				let mut t245 = t243;
				while t245 != 0 {
					let j = t245.trailing_zeros() as usize;
					t245 &= t245 - 1;
					let t246 = ic7474d6b40a5db1b(l, lid0, x39, x40);
					let t247: u64 = t246 as u64;
					t244[j] = t247 as u32;
					t244[8 + j] = (t247 >> 32) as u32;
				}
				t242 = regs4(t244);
				let t248: R<2> = lo(t242);
				let t249: R<2>;
				let t250 = bits(&t233);
				let t251 = words2(t248);
				let mut t252 = [0u32; 8];
				let mut t253 = t250;
				while t253 != 0 {
					let j = t253.trailing_zeros() as usize;
					t253 &= t253 - 1;
					let t254 = i69825a8425b8a772(l, lid0, splat(u32::MAX), x38, t251[j]);
					t252[j] = t254;
				}
				t249 = regs2(t252);
				x41 = t249;
				let t255 = splat(4294967295u32);
				let t256 = ceq_r(x41, t255);
				let t257 = t233 & t256;
				if any(&t257) {
					t241 = t241 | t257;
				}
				let t258: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t233[r], live[r]), t241[r])));
				if any(&t258) {
					let t259 = words2(x41);
					stj_u32(t258, t255, |j| (x38 as *mut u8).add(t259[j] as usize * 1));
					let t260 = splat(8u32);
					let t261 = x41 + t260;
					let t262 = splat((x38.wrapping_add(376usize) as *const u64).read_unaligned() as u32);
					let t263 = words2(t261);
					stj_u32(t258, t262, |j| (x38 as *mut u8).add(t263[j] as usize * 1));
					let t264 = words2(x41);
					let t265 = bits(&t258);
					if t265 != 0 { let j = 31 - t265.leading_zeros() as usize; (x38.wrapping_add(376usize) as *mut u64).write_unaligned((t264[j] as usize).wrapping_mul(1) as u64); }
				}
				let t266 = t233 & live;
				let t267 = x40;
				x40 = x40.wrapping_add(1u32);
			}
		}
		i33c4e8cd5e2c45f5(l, lid0, live);
		x42 = 0u32;
		't268: loop {
			if !(x42 < 8u32) { break; }
			if (((x37.wrapping_add((((352u32).wrapping_add((4u32).wrapping_mul(x42))) as u64) as usize) as *const u32).read_unaligned()) == (4294967295u32)) {
				return;
			}
			let t269 = x42;
			x42 = x42.wrapping_add(1u32);
		}
		x43 = i37de4d65f9a48ba9(l, lid0, live, t0.as_ptr(), arg2);
		x44 = i6416d751ff0676a5(l, lid0, live, x43);
		x45 = i1bb0b02f9dad0f9f(l, lid0, live, x37, x44);
		x46 = 64u32;
		x47 = 0u32;
		x48 = 0u32;
		loop {
			if !(x48 < x44) { break; }
			x49 = x30.wrapping_add(x48);
			let t270 = iota(x49);
			let t271 = splat(x44);
			let t272 = clt_r(t270, t271);
			let t273 = live & t272;
			let mut t274: R<2> = t272;
			if any(&t273) {
				let t275: R<4>;
				let t276 = bits(&t273);
				if t276.count_ones() <= 2 {
					let mut t277 = [0u32; 16];
					let mut t278 = t276;
					while t278 != 0 {
						let j = t278.trailing_zeros() as usize;
						t278 &= t278 - 1;
						let t279 = i3fb2d955a343f832(l, lid0, splat(u32::MAX), x43, x49.wrapping_add(j as u32));
						let t280: u64 = t279 as u64;
						t277[j] = t280 as u32;
						t277[8 + j] = (t280 >> 32) as u32;
					}
					t275 = regs4(t277);
				} else {
					t275 = i0f38248479890c42(l, lid0, t273, x43, t270);
				}
				let t281: R<2> = lo(t275);
				let t282: R<2>;
				let t283 = bits(&t273);
				if t283.count_ones() <= 2 {
					let t284 = words2(t281);
					let mut t285 = [0u32; 8];
					let mut t286 = t283;
					while t286 != 0 {
						let j = t286.trailing_zeros() as usize;
						t286 &= t286 - 1;
						let t287 = iaea155dbcabd9965(l, lid0, splat(u32::MAX), x38, t284[j]);
						t285[j] = t287;
					}
					t282 = regs2(t285);
				} else {
					t282 = i25a178ab43344164(l, lid0, t273, x38, t281);
				}
				let t288 = splat(4294967295u32);
				let t289 = ceq_r(t282, t288);
				t274 = bsl_r(t273, t289, t274);
			}
			x50 = t274;
			let mut t290 = Z2;
			let t291 = live & x50;
			let t292 = live & !x50;
			{
				let t293 = splat(1u32);
				t290 = bsl_r(t291, t293, t290);
			}
			{
				t290 = bsl_r(t292, t230, t290);
			}
			let t294 = i36dc43b142ddab40(l, lid0, live, t290, x30, x31, arg29);
			x47 = x47.wrapping_add(t294);
			x48 = x48.wrapping_add(x31);
		}
		let t295 = splat(x47);
		x47 = i1f18baabe789c972(l, lid0, live, t295, x30, arg29);
		x51 = t230;
		let t296 = ceq_r(t229, t230);
		let t297 = live & t296;
		{
			let t298: R<2>;
			let t299 = bits(&t297);
			let mut t300 = [0u32; 8];
			let mut t301 = t299;
			while t301 != 0 {
				let j = t301.trailing_zeros() as usize;
				t301 &= t301 - 1;
				let t302 = if4a789fdf7d52a3e(l, lid0, x38, x47);
				t300[j] = t302;
			}
			t298 = regs2(t300);
			x51 = bsl_r(t297, t298, x51);
		}
		x52 = i1f18baabe789c972(l, lid0, live, x51, x30, arg29);
		x53 = ie8c4148a3aa998d1(l, lid0, live, x38, x47);
		let t303 = if6cfa2182ee8fe25(l, lid0, live, x38);
		let t304: u32;
		if ((x53) != (t303)) {
			t304 = 32u32.wrapping_add(4u32.wrapping_mul(x53));
		} else {
			t304 = 0u32;
		}
		x54 = t304;
		let t305: u64 = 384u64.wrapping_add((x38.wrapping_add(352usize) as *const u64).read_unaligned()).wrapping_add(x54 as u64).wrapping_add((x47.wrapping_sub(x52) as u64).wrapping_mul(x46 as u64));
		x55 = i8e0c80718530827d(l, lid0, live, arg5, 12u32, t305);
		let t306: u32;
		if x55 {
			t306 = 1u32;
		} else {
			t306 = 0u32;
		}
		let t307 = splat(t306);
		let t308 = i994f3eb67a515e2c(l, lid0, live, t307, x30, x31, arg29);
		let t309 = splat(t308);
		let t310 = i1f18baabe789c972(l, lid0, live, t309, x30, arg29);
		if ((t310) == (0u32)) {
			return;
		}
		if ((x54) != (0u32)) {
			i2aab61c1047d938d(l, lid0, live, x38, x53, x30, x31);
		}
		x56 = 384u32.wrapping_add((x38.wrapping_add(352usize) as *const u64).read_unaligned() as u32);
		x57 = t230;
		x58 = t230;
		x59 = 0u32;
		loop {
			if !(x59 < x44) { break; }
			x60 = x30.wrapping_add(x59);
			x61 = t230;
			let t311 = splat(4294967295u32);
			x62 = t311;
			x63 = t230;
			let t312 = iota(x60);
			let t313 = splat(x44);
			let t314 = clt_r(t312, t313);
			let t315 = live & t314;
			if any(&t315) {
				let t316: R<4>;
				let t317 = bits(&t315);
				if t317.count_ones() <= 2 {
					let mut t318 = [0u32; 16];
					let mut t319 = t317;
					while t319 != 0 {
						let j = t319.trailing_zeros() as usize;
						t319 &= t319 - 1;
						let t320 = i3fb2d955a343f832(l, lid0, splat(u32::MAX), x43, x60.wrapping_add(j as u32));
						let t321: u64 = t320 as u64;
						t318[j] = t321 as u32;
						t318[8 + j] = (t321 >> 32) as u32;
					}
					t316 = regs4(t318);
				} else {
					t316 = i0f38248479890c42(l, lid0, t315, x43, t312);
				}
				let t322: R<2> = lo(t316);
				x61 = bsl_r(t315, t322, x61);
				let t323: R<2>;
				let t324 = bits(&t315);
				if t324.count_ones() <= 2 {
					let t325 = words2(x61);
					let mut t326 = [0u32; 8];
					let mut t327 = t324;
					while t327 != 0 {
						let j = t327.trailing_zeros() as usize;
						t327 &= t327 - 1;
						let t328 = iaea155dbcabd9965(l, lid0, splat(u32::MAX), x38, t325[j]);
						t326[j] = t328;
					}
					t323 = regs2(t326);
				} else {
					t323 = i25a178ab43344164(l, lid0, t315, x38, x61);
				}
				x62 = bsl_r(t315, t323, x62);
				let t329: R<2>;
				if (4u32) == 4u32 && ((x60.wrapping_mul(4u32).wrapping_add(400u32)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t315) {
					let t330 = (x37 as *const u8).add((x60.wrapping_mul(4u32).wrapping_add(400u32) as usize) * 1);
					t329 = R(core::array::from_fn(|r| vld1q_u32((t330 as *const u32).add(4 * r))));
				} else {
					let mut t331 = Z2;
					if ((x60.wrapping_mul(4u32).wrapping_add(400u32)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t315) {
						let t332 = (x37 as *const u8).add((x60.wrapping_mul(4u32).wrapping_add(400u32) as usize) * 1);
						let t333 = (4u32 as usize) * 1;
						t331 = ldj_u32(|j| t332.add(j * t333) as *const u8);
					} else {
						let t334: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x60.wrapping_mul(4u32).wrapping_add(400u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
						let t335 = ix_on(t315, t334);
						t331 = ld_u32(x37 as *const u8, t335, 1);
					}
					t329 = t331;
				}
				x63 = bsl_r(t315, t329, x63);
			}
			let t336 = ceq_r(x62, t311);
			let t337 = splat(x44);
			let t338 = clt_r(t312, t337);
			x64 = t338 & t336;
			let mut t339 = Z2;
			let t340 = live & x64;
			let t341 = live & !x64;
			{
				let t342 = splat(1u32);
				t339 = bsl_r(t340, t342, t339);
			}
			{
				t339 = bsl_r(t341, t230, t339);
			}
			let t343 = i44a0ad7e9764c1b8(l, lid0, live, t339, x30, x31, arg29);
			let t344 = iota(0u32);
			let t345 = ix_on(live, t344);
			x65_0 = ld_u32((t343.as_ptr() as *const u8) as *const u8, t345, 8);
			let t346 = ix_on(live, t344);
			x65_4 = ld_u32((t343.as_ptr() as *const u8).wrapping_add(4) as *const u8, t346, 8);
			let t347 = i44a0ad7e9764c1b8(l, lid0, live, x63, x30, x31, arg29);
			let t348 = ix_on(live, t344);
			x66_0 = ld_u32((t347.as_ptr() as *const u8) as *const u8, t348, 8);
			let t349 = ix_on(live, t344);
			x66_4 = ld_u32((t347.as_ptr() as *const u8).wrapping_add(4) as *const u8, t349, 8);
			let t350 = splat(x52);
			let t351 = clt_r(x58, t350);
			let mut t352 = Z2;
			let t353 = live & t351;
			let t354 = live & !t351;
			{
				let t355 = splat(x52);
				let t356 = t355 - x58;
				let t357 = clt_r(t356, x65_4);
				let mut t358 = Z2;
				let t359 = t353 & t357;
				let t360 = t353 & !t357;
				{
					let t361 = splat(x52);
					let t362 = t361 - x58;
					t358 = bsl_r(t359, t362, t358);
				}
				{
					t358 = bsl_r(t360, x65_4, t358);
				}
				t352 = bsl_r(t353, t358, t352);
			}
			{
				t352 = bsl_r(t354, t230, t352);
			}
			x67 = t352;
			let t363 = ceq_r(t229, t230);
			let t364 = live & t363;
			{
				x68 = 0u32;
				let mut t365 = t364;
				loop {
					let t366 = splat(x68);
					let t367 = clt_r(t366, x67);
					t365 = t365 & t367;
					if !any(&t365) { break; }
					x69 = (x38.wrapping_add(376usize) as *const u64).read_unaligned() as u32;
					if any(&t365) { (arg29_x28.wrapping_add((1u32.wrapping_add(x68) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x69); }
					if any(&t365) { (x38.wrapping_add(376usize) as *mut u64).write_unaligned((x38.wrapping_add((x69.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned() as u64); }
					let t368 = t365 & live;
					let t369 = x68;
					x68 = x68.wrapping_add(1u32);
				}
			}
			i33c4e8cd5e2c45f5(l, lid0, live);
			let t370 = splat(x44);
			let t371 = clt_r(t312, t370);
			let t372 = live & t371;
			if any(&t372) {
				x70 = x58 + x65_0;
				let t373 = cne_r(x62, t311);
				let mut t374 = Z2;
				let t375 = t372 & t373;
				let t376 = t372 & !t373;
				{
					t374 = bsl_r(t375, x62, t374);
				}
				if any(&t376) {
					let t377 = splat(x52);
					let t378 = clt_r(x70, t377);
					let mut t379 = Z2;
					let t380 = t376 & t378;
					let t381 = t376 & !t378;
					if any(&t380) {
						let t382 = splat(1u32);
						let t383 = t382 + x65_0;
						let t384 = ix_on(t380, t383);
						let t385 = arg29_x28 as *const u32;
						let mut t386 = Z2;
						let t387 = words2(t384);
						t386 = ldj_u32(|j| t385.add(t387[j] as usize) as *const u8);
						t379 = bsl_r(t380, t386, t379);
					}
					{
						let t388 = splat(x52);
						let t389 = x70 - t388;
						let t390 = splat(x46);
						let t391 = t389 * t390;
						let t392 = splat(x56);
						let t393 = t392 + t391;
						t379 = bsl_r(t381, t393, t379);
					}
					t374 = bsl_r(t376, t379, t374);
				}
				x71 = t374;
				x72 = x57 + x66_0;
				let t394 = splat(4u32);
				let t395 = x71 + t394;
				let t396 = words2(t395);
				stj_u32(t372, t230, |j| (x38 as *mut u8).add(t396[j] as usize * 1));
				x73 = 0u32;
				loop {
					if !(x73 < 4u32) { break; }
					let t397 = splat(0u16 as u32);
					let t398 = words2(x71);
					stj_u16(t372, t397, |j| (x38.wrapping_add(8u64 as usize).wrapping_add((2u32.wrapping_mul(x73) as u64) as usize) as *mut u8).add(t398[j] as usize * 1));
					let t399 = x73;
					x73 = x73.wrapping_add(1u32);
				}
				let t400 = splat(24u32);
				let t401 = x71 + t400;
				let t402 = splat(8u32);
				let t403 = words2(t401);
				stj_u32(t372, t402, |j| (x38 as *mut u8).add(t403[j] as usize * 1));
				let t404 = splat(28u32);
				let t405 = x71 + t404;
				let t406 = words2(t405);
				stj_u32(t372, t230, |j| (x38 as *mut u8).add(t406[j] as usize * 1));
				x74 = 0u32;
				loop {
					if !(x74 < 8u32) { break; }
					let t407 = x72 + x63;
					let t408: R<2>;
					let t409 = bits(&t372);
					if t409.count_ones() <= 2 {
						let t410 = words2(t407);
						let mut t411 = [0u32; 8];
						let mut t412 = t409;
						while t412 != 0 {
							let j = t412.trailing_zeros() as usize;
							t412 &= t412 - 1;
							let t413 = i6845239a470c3bea(l, lid0, splat(u32::MAX), x37, x44, x45, t410[j], x74);
							t411[j] = t413;
						}
						t408 = regs2(t411);
					} else {
						t408 = i1a4cb9d486c9f4c4(l, lid0, t372, x37, x44, x45, t407, x74);
					}
					let t414: R<2>;
					let t415 = bits(&t372);
					if t415.count_ones() <= 2 {
						let t416 = words2(x72);
						let mut t417 = [0u32; 8];
						let mut t418 = t415;
						while t418 != 0 {
							let j = t418.trailing_zeros() as usize;
							t418 &= t418 - 1;
							let t419 = i6845239a470c3bea(l, lid0, splat(u32::MAX), x37, x44, x45, t416[j], x74);
							t417[j] = t419;
						}
						t414 = regs2(t417);
					} else {
						t414 = i1a4cb9d486c9f4c4(l, lid0, t372, x37, x44, x45, x72, x74);
					}
					let t420 = t408 - t414;
					let t421 = splat(32u32);
					let t422 = x71 + t421;
					let t423 = splat(4u32.wrapping_mul(x74));
					let t424 = t422 + t423;
					let t425 = words2(t424);
					stj_u32(t372, t420, |j| (x38 as *mut u8).add(t425[j] as usize * 1));
					let t426 = x74;
					x74 = x74.wrapping_add(1u32);
				}
				let t427 = words2(x71);
				stj_u32(t372, x61, |j| (x38 as *mut u8).add(t427[j] as usize * 1));
				let t428 = t372 & x64;
				if any(&t428) {
					i721977ba6ac56a3d(l, lid0, t428, x38, x71);
				}
			}
			x58 = x58 + x65_4;
			x57 = x57 + x66_4;
			i33c4e8cd5e2c45f5(l, lid0, live);
			x59 = x59.wrapping_add(x31);
		}
		let t429 = ceq_r(t229, t230);
		let t430 = live & t429;
		{
			if any(&t430) { (x38.wrapping_add(368usize) as *mut u64).write_unaligned((x38.wrapping_add(368usize) as *const u64).read_unaligned().wrapping_add(x47 as u64)); }
			if ((x47) > (x52)) {
				if any(&t430) { (x38.wrapping_add(352usize) as *mut u64).write_unaligned(x56.wrapping_add(x47.wrapping_sub(x52).wrapping_mul(x46)).wrapping_sub(384u32) as u64); }
			}
		}
	}
}

/// `sk_page_add`.
pub(super) unsafe fn ie951e060103e5fb2(l: &Launch, lid0: u32, x0: *const u8, x1: i64, x2: u64) -> bool {
	let mut x3: u32 = 0;
	let mut x4: u64 = 0;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	x3 = i5bb967b4933df6de(l, lid0, splat(u32::MAX), x0, x1);
	if ((x3) == (4294967295u32)) {
		res = 0i32 != 0;
		return res;
	}
	x4 = (x0.wrapping_add(2384usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64;
	if ((x4) == (0u64)) {
		let t0 = (x0.wrapping_add(32usize) as *const u64).read_unaligned();
		(x0.wrapping_add(32usize) as *mut u64).write_unaligned((x0.wrapping_add(32usize) as *const u64).read_unaligned().wrapping_add(1u64));
	}
	(x0.wrapping_add(40usize) as *mut u64).write_unaligned((x0.wrapping_add(40usize) as *const u64).read_unaligned().wrapping_add(2u64.wrapping_mul(x4).wrapping_mul(x2).wrapping_add(x2.wrapping_mul(x2))));
	(x0.wrapping_add(2384usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x0.wrapping_add(2384usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(x2 as u32));
	res = 1i32 != 0;
	return res;
}

/// `sk_clear`.
pub(super) unsafe fn iea1a89895a6ffe6b(l: &Launch, lid0: u32, x0: *const u8) {
	let mut x1: u32 = 0;
	let mut x2: u32 = 0;
	let mut live = splat(u32::MAX);
	(x0 as *mut u64).write_unaligned(0u64);
	(x0.wrapping_add(8usize) as *mut u64).write_unaligned(0u64);
	(x0.wrapping_add(16usize) as *mut u64).write_unaligned(0u64);
	x1 = 0u32;
	loop {
		if !(x1 < 256u32) { break; }
		(x0.wrapping_add(80usize).wrapping_add((x1 as u64) as usize) as *mut u8).write_unaligned(0u8);
		let t0 = x1;
		x1 = x1.wrapping_add(1u32);
	}
	x2 = 0u32;
	loop {
		if !(x2 < 256u32) { break; }
		(x0.wrapping_add(336usize).wrapping_add((x2 as u64).wrapping_mul(4u64) as usize) as *mut i32).write_unaligned(0i32);
		let t1 = x2;
		x2 = x2.wrapping_add(1u32);
	}
}

/// `rr_extra`.
#[inline]
pub(super) unsafe fn iea3ff343142f2b88(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = ic23d1a32ff37aa9a(l, lid0, live, x0, x1);
	let t1 = splat(2147483648u32);
	let t2 = t0 & t1;
	let t3 = Z2;
	res = cne_r(t2, t3);
	return res;
}

/// `text_utf8`.
pub(super) unsafe fn iea4ea46c36fcc1b9(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	if ((x0) < (128u32)) {
		(x1 as *mut u32).write_unaligned(x0);
		res = 1u32;
		return res;
	}
	if ((x0) < (2048u32)) {
		(x1 as *mut u32).write_unaligned((192u32 | x0.wrapping_shr(6u32 as u32)) | (128u32 | (x0 & 63u32)).wrapping_shl(8u32 as u32));
		res = 2u32;
		return res;
	}
	if ((x0) < (65536u32)) {
		(x1 as *mut u32).write_unaligned(((224u32 | x0.wrapping_shr(12u32 as u32)) | (128u32 | (x0.wrapping_shr(6u32 as u32) & 63u32)).wrapping_shl(8u32 as u32)) | (128u32 | (x0 & 63u32)).wrapping_shl(16u32 as u32));
		res = 3u32;
		return res;
	}
	(x1 as *mut u32).write_unaligned((((240u32 | x0.wrapping_shr(18u32 as u32)) | (128u32 | (x0.wrapping_shr(12u32 as u32) & 63u32)).wrapping_shl(8u32 as u32)) | (128u32 | (x0.wrapping_shr(6u32 as u32) & 63u32)).wrapping_shl(16u32 as u32)) | (128u32 | (x0 & 63u32)).wrapping_shl(24u32 as u32));
	res = 4u32;
	return res;
}

/// `stat_max`.
#[inline]
pub(super) unsafe fn iea78971b3326b1b8(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vdupq_n_s32(-10))));
	let t1 = splat(1u32);
	let t2 = t0 + t1;
	let t3 = splat(24u32);
	res = t3 * t2;
	return res;
}

/// `rr_of`.
pub(super) unsafe fn ieaa4684079f48d61(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u64, x2: *const u8, x3: u64, x4: *const u8, x5: *const u8) -> [u8; 168] {
	let mut x6 = [0u8; 168];
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res: [u8; 168] = [0u8; 168];
	if !any(&live) { return res; }
	((x6.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(x0.wrapping_add(x1 as usize));
	((x6.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(x2.wrapping_add(x3 as usize));
	((x6.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut *const u8).write_unaligned(x4);
	((x6.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut *const u8).write_unaligned(x5);
	x7 = 0u32;
	loop {
		if !(x7 < 34u32) { break; }
		((x6.as_mut_ptr() as *const u8).wrapping_add(32usize).wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x4.wrapping_add((352u32.wrapping_add(4u32.wrapping_mul(x7)) as u64) as usize) as *const u32).read_unaligned());
		let t0 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	res = ((x6.as_mut_ptr() as *const u8) as *const [u8; 168]).read_unaligned();
	return res;
}

/// `clif_f17_size`.
pub(super) unsafe fn iead6c4fe6f135ca4(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: R<4>, x3: R<2>) -> R<2> {
	let mut x4 = Z4;
	let mut live = k;
	let mut res = Z2;
	x4 = i53428a3efec80be4(l, lid0, live, x0, &mut (*x1), x2, x3);
	let t0 = shr64(x4, 32u64 as u32);
	let t1: R<2> = lo(t0);
	let t2: R<2> = lo(x4);
	let t3 = i86941c8edee5386e(l, lid0, live, x0, &mut (*x1), x2, t1, t2, 0u32, 1u32, x3);
	let t4 = splat(1u32);
	res = i5e81ecd502428075(l, lid0, live, t3, t4);
	return res;
}

/// `gone_rel`.
#[inline]
pub(super) unsafe fn ieae8c45a690e4b58(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(352usize) as *const u64).read_unaligned() as u32;
	return res;
}

/// `runs_diff`.
pub(super) unsafe fn ieb155301f9059575(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) {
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
}

/// `rel_continue_far`.
pub(super) unsafe fn ieb6d1902bf2cca7e(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: u32, x3: u32, x4: u32) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(8u32);
	let t1 = x1 + t0;
	let t2 = splat(x4);
	let t3 = words2(t1);
	stj_u32(live, t2, |j| (x0 as *mut u8).add(t3[j] as usize * 1));
	let t4 = splat(208u32);
	let t5 = x1 + t4;
	let t6 = splat(x2);
	let t7 = words2(t5);
	stj_u32(live, t6, |j| (x0 as *mut u8).add(t7[j] as usize * 1));
	let t8 = splat(144u32);
	let t9 = x1 + t8;
	let t10 = splat64((x3 as i64) as u64);
	let t11 = words2(t9);
	stj_u64(live, t10, |j| (x0 as *mut u8).add(t11[j] as usize * 1));
	let t12 = splat(4u32);
	let t13 = x1 + t12;
	let t14 = ix_on(live, t13);
	let t15 = ld_u32(x0 as *const u8, t14, 1);
	let t16 = splat(82u32);
	let t17 = t15 | t16;
	let t18 = words2(t13);
	stj_u32(live, t17, |j| (x0 as *mut u8).add(t18[j] as usize * 1));
}

/// `shape_ix_key`.
pub(super) unsafe fn ieb7c7d5648b11926(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32, x2: R<4>) -> R<2> {
	let mut x3: u32 = 0;
	let mut x5: u32 = 0;
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = 64u32.wrapping_add(x1.wrapping_mul(16u32));
	let t0 = x0 + splat64(x3.wrapping_add(4u32) as u64);
	x4 = lda_u32(t0, live);
	x5 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = splat(x5);
		let t3 = clt_r(t2, x4);
		t1 = t1 & t3;
		if !any(&t1) { break; }
		let t4 = x0 + splat64(x3.wrapping_add(8u32).wrapping_add(x5) as u64);
		let t5 = lda_u8(t4, t1);
		let t6 = x2 + splat64((x5 as u64).wrapping_mul(4u64));
		sta_u32(t6, t1, t5);
		let t7 = t1 & live;
		let t8 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res = x4;
	return res;
}

/// `semi_key`.
pub(super) unsafe fn ieba9fee78a2371d5(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: R<2>, x4: &mut R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = 1i32 != 0;
	let t1 = i5ccbbc5678c39e20(l, lid0, live, x0, x1, x2, t0, x3, &mut (*x4));
	let t2 = live & t1;
	{
		let t3 = splat(1i32 as u32);
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4 = 0i32 != 0;
		let t5 = i5ccbbc5678c39e20(l, lid0, live, x0, x1, x2, t4, x3, &mut (*x4));
		let mut t6 = Z2;
		let t7 = live & t5;
		let t8 = live & !t5;
		{
			let t9 = splat((-1i32) as u32);
			t6 = bsl_r(t7, t9, t6);
		}
		{
			let t10 = splat(0i32 as u32);
			t6 = bsl_r(t8, t10, t6);
		}
		res = bsl_r(live, t6, res);
		live = live & !live;
	}
	res
}

/// `src_written`.
pub(super) unsafe fn iebb1687d38c3cbea(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> bool {
    let a0: *const u8 = (x0.wrapping_add(184usize) as *const *const u8).read_unaligned();
	let mut x1: bool = false;
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x1 = 1i32 != 0;
	x2 = 0u32;
	loop {
		if !(x2 < (a0.wrapping_add(24usize) as *const u32).read_unaligned()) { break; }
		let mut t0: bool = x1;
		if t0 {
			let t1 = ic8b6703c8ebe9a0a(l, lid0, live, a0, x2);
			t0 = t1 == 8u32;
		}
		x1 = t0;
		let t2 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	let mut t3: bool = x1;
	if t3 {
		t3 = (a0.wrapping_add(12usize) as *const u32).read_unaligned() == 0u32;
	}
	let mut t4: bool = t3;
	if t4 {
		t4 = (a0.wrapping_add(8usize) as *const u32).read_unaligned() == 0u32;
	}
	let mut t5: bool = t4;
	if t5 {
		let t6 = ib8d61d524b324278(l, lid0, live, x0);
		t5 = t6 <= 16u32;
	}
	res = t5;
	return res;
}

/// `phase_seal`.
pub(super) unsafe fn iec0070a7f28dac76(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8) {
    let a0: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(200usize) as *const u32).read_unaligned();
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x4 = (a0.wrapping_add(8usize) as *const u32).read_unaligned();
	x5 = 0u32;
	x6 = 0u32;
	if ((x4) == (0u32)) {
		let t0 = ib9507f17ac7b4be4(l, lid0, live, x2);
		x5 = iab27b13fd62717fc(l, lid0, live, x2, t0);
		let t1 = ieae8c45a690e4b58(l, lid0, live, x2);
		x6 = iab27b13fd62717fc(l, lid0, live, x2, t1);
		(x2.wrapping_add(360usize) as *mut u32).write_unaligned(x5);
		(x2.wrapping_add(364usize) as *mut u32).write_unaligned(x6);
		let t2 = i9d514009506246fc(l, lid0, live, x2);
		let t3 = iab27b13fd62717fc(l, lid0, live, x2, t2);
		(x2.wrapping_add(368usize) as *mut u32).write_unaligned(t3);
		(x2.wrapping_add(376usize) as *mut u64).write_unaligned((a0.wrapping_add(40usize) as *const u64).read_unaligned());
		(x2.wrapping_add(332usize) as *mut u32).write_unaligned(2u32);
	}
	if ((x3) == (((0u64) as u64 as usize as *const u8))) {
		return;
	}
	(x3.wrapping_add(320usize) as *mut u64).write_unaligned(48u64);
	(x3.wrapping_add(328usize) as *mut u64).write_unaligned(x4 as u64);
	let t4 = i09079509f58307b1(l, lid0, live, x1);
	(x3.wrapping_add(336usize) as *mut u64).write_unaligned(t4 as u64);
	(x3.wrapping_add(344usize) as *mut u64).write_unaligned(x5 as u64);
	(x3.wrapping_add(352usize) as *mut u64).write_unaligned(x6 as u64);
	let t5: u32;
	if ((x4) == (0u32)) {
		t5 = ia89c6230898bec8d(l, lid0, live, x0, a1, x5.wrapping_add(x6));
	} else {
		t5 = 0u32;
	}
	(x3.wrapping_add(360usize) as *mut u64).write_unaligned(t5 as u64);
}

/// `clif_tape_end`.
pub(super) unsafe fn iec07cb50d152ac3c(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: R<4>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = (12u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize;
	let t1 = splat(17u32);
	let t2 = ceq_r(*((*x1)[t0 / 8].as_mut_ptr().add((t0 % 8 / 4) * 2) as *mut R<2>), t1);
	let t3 = live & t2;
	if any(&t3) {
		let t4 = i8275ca4f67073bea(l, lid0, t3, x0, &mut (*x1), x2, x3);
		res = bsl_r(t3, t4, res);
		live = live & !t3;
	}
	if any(&live) {
		let t5 = i18998e41a484bc57(l, lid0, live, x0, &mut (*x1), x2, x3);
		res = bsl_r(live, t5, res);
		live = live & !live;
	}
	res
}

/// `consolidate_seal_items_n`.
#[inline]
pub(super) unsafe fn iec7b290c89a592c6(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `state_has`.
#[inline]
pub(super) unsafe fn ieca29929347c3419(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i4bb67c1b67c7099c(l, lid0, live, x0, x1, x2, x3);
	let t1 = splat(4294967295u32);
	res = cne_r(t0, t1);
	return res;
}

/// `clif_t_hop`.
pub(super) unsafe fn iecd6c8dbb72a7eea(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<4>, x3: R<2>, x4: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x3 + x4;
	let t1 = splat(1u32);
	let t2 = x3 + t1;
	let t3 = i5e81ecd502428075(l, lid0, live, t0, t2);
	let t4 = x1 + splat64((4u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t5 = lda_u32(t4, live);
	let t6 = if09668606600aa7b(l, lid0, live, t3, t5);
	let t7 = x3 + t1;
	res = i5e81ecd502428075(l, lid0, live, t6, t7);
	return res;
}

/// `delta_touch`.
#[inline]
pub(super) unsafe fn ied0335fec0661bcb(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) {
	let mut live = k;
	if ((x0) != (((0u64) as u64 as usize as *const u8))) {
		let t0 = i10f8f4ce6b9f29da(l, lid0, live, x0, x1);
	}
}

/// `rel_start`.
#[inline]
pub(super) unsafe fn ied1a1717c6a5b3c8(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(8u64);
	res = lda_u32(t0, live);
	return res;
}

/// `consolidate_segments_items_inner`.
pub(super) unsafe fn ied5bab8a23e0b99f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8, arg6: *const u8, arg7: *const u8, arg8: *const u8, arg9: *const u8, arg10: *const u8, arg11: *const u8, arg12: *const u8, arg13: *const u8, arg14: *const u8, arg15: *const u8, arg16: *const u8, arg17: *const u8, arg18: *const u8, arg19: *const u8, arg20: *const u8, arg21: *const u8, arg22: *const u8, arg23: *const u8, arg24: *const u8, arg25: *const u8, arg26: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z2;
	let mut live = splat(u32::MAX);
	let t0 = i8c77112a7f5fe8d8(l, lid0, arg0, arg6, arg7, arg8, arg9, arg10, arg11, arg12, arg13, arg14, arg15, arg16, arg17, arg18, arg19, arg20, arg21, arg22, arg23, arg24, arg25, arg26);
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
			x29 = 0u32;
			loop {
				if !(x29 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x30 = arg4.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = arg5.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t5 = splat(if (x30.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t6: R<2>;
					let t7 = bits(&live);
					let mut t8 = [0u32; 8];
					let mut t9 = t7;
					while t9 != 0 {
						let j = t9.trailing_zeros() as usize;
						t9 &= t9 - 1;
						let t10 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x31);
						t8[j] = if t10 { u32::MAX } else { 0 };
					}
					t6 = regs2(t8);
					t5 = !t6;
				}
				x32 = t5;
				let t11 = x32 & live;
				if any(&t11) {
					(x30.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t12 = Z2;
				let t13 = live & x32;
				let t14 = live & !x32;
				if any(&t13) {
					let t15: R<2>;
					let t16 = bits(&t13);
					if t16.count_ones() <= 2 {
						let mut t17 = [0u32; 8];
						let mut t18 = t16;
						while t18 != 0 {
							let j = t18.trailing_zeros() as usize;
							t18 &= t18 - 1;
							let t19: *const u8 = arg1.wrapping_add((x29.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t20: *const u8 = arg2.wrapping_add((x29.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t21: *const u8 = arg4.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = arg5.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23 = ia94dde55a12b716c(l, lid0, splat(u32::MAX), t0.as_ptr(), t19, t20, x3, t21, t22);
							t17[j] = t23;
						}
						t15 = regs2(t17);
					} else {
						let t24: *const u8 = arg1.wrapping_add((x29.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t25: *const u8 = arg2.wrapping_add((x29.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t26: *const u8 = arg4.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = arg5.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28 = ia94dde55a12b716c(l, lid0, t13, t0.as_ptr(), t24, t25, x3, t26, t27);
						t15 = splat(t28);
					}
					t12 = bsl_r(t13, t15, t12);
				}
				{
					t12 = bsl_r(t14, t2, t12);
				}
				let t29 = bits(&live);
				let t30 = words2(t12);
				let mut t31 = t29;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					if86a1b14a932516f(l, lid0, x30, x3, t30[j]);
				}
				let t32 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t33 = bits(&live);
			let mut t34 = t33;
			while t34 != 0 {
				let j = t34.trailing_zeros() as usize;
				t34 &= t34 - 1;
				i6a5329ccc31de9e1(l, lid0, arg5, x3);
			}
		}
	}
}

/// `runs_set`.
pub(super) unsafe fn iedffcc8985d70d1a(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: u32, x3: R<4>) {
	let mut x4 = Z4;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = x0 + splat64(472u32.wrapping_add(8u32.wrapping_mul(x2)) as u64);
	x4 = lda_u64(t0, live);
	let t1 = x0 + splat64(376u32.wrapping_add(x2) as u64);
	let t2 = lda_u8(t1, live);
	let t3 = Z2;
	let t4 = cne_r(t2, t3);
	let t5 = live & t4;
	{
		let t6 = splat(8u32);
		let t7 = t6 * x1;
		let t8: R<2> = lo(t7);
		let t9 = x4 + cat_w(t8, Z2);
		let t10 = x0 + t9;
		sta_u64(t10, t5, x3);
	}
	let t11 = live & !t4;
	{
		let t12: R<2> = lo(x3);
		let t13 = splat(4u32);
		let t14 = t13 * x1;
		let t15: R<2> = lo(t14);
		let t16 = x4 + cat_w(t15, Z2);
		let t17 = x0 + t16;
		sta_u32(t17, t11, t12);
	}
}

/// `sk_count`.
pub(super) unsafe fn iee4d143567b94949(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: i64) {
	let mut x3 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	x3 = ice2ec0769c6f4f4a(l, lid0, live, x1);
	let t0 = ix_on(live, x3);
	let t1 = x0.wrapping_add(336usize) as *const u32;
	let mut t2 = Z2;
	let t3 = words2(t0);
	t2 = ldj_u32(|j| t1.add(t3[j] as usize) as *const u8);
	let t4 = i9d70ab63abee4082(l, lid0, live, x1);
	let t5 = splat(x2 as u32);
	let t6 = t4 * t5;
	let t7 = t2 + t6;
	let t8 = words2(x3);
	stj_u32(live, t7, |j| (x0.wrapping_add(336usize) as *mut u32).add(t8[j] as usize) as *mut u8);
}

/// `chunk_rows`.
#[inline]
pub(super) unsafe fn iee58707c3c356a0e(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	res = 1u64.wrapping_shl((x1.wrapping_add(x0.checked_div(4u32).unwrap_or(0)).wrapping_sub(2u32) as u64) as u32);
	return res;
}

/// `delta_touch`.
#[inline]
pub(super) unsafe fn ieed7a9f8320a919b(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32) {
	let mut live = k;
	let t0 = ne64(x0, splat64(0u64));
	let t1 = live & t0;
	{
		let t2 = splat(x1);
		let t3 = i1e5b5188ef48fa5e(l, lid0, t1, x0, t2);
	}
}

/// `clif_col_at`.
pub(super) unsafe fn ief37e0268e2e6fe0(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u64 = 0;
	let mut x10: u64 = 0;
	let mut x11: u64 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u64 = 0;
	let mut x15: u64 = 0;
	let mut x16: u64 = 0;
	let mut x17: u64 = 0;
	let mut x18: u64 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x27: u32 = 0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = 0u32;
	x5 = 0u32;
	x6 = 0u32;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	x7 = (x0.wrapping_add((x4 as u64) as usize) as *const u32).read_unaligned();
	x8 = x5;
	x9 = x6 as u64;
	x10 = x9.wrapping_shr(((x8 & 63u32) as u64) as u32);
	x11 = x10.wrapping_add(1u64);
	x12 = i99da79998611ed9f(l, lid0, live, x11);
	x13 = 63u32.wrapping_sub(x12);
	x14 = 1u64;
	x15 = x14.wrapping_shl(((x13 & 63u32) as u64) as u32);
	x16 = x15.wrapping_add(18446744073709551615u64);
	x17 = x16.wrapping_shl(((x8 & 63u32) as u64) as u32);
	x18 = x9.wrapping_sub(x17);
	x19 = x8.wrapping_add(x13);
	x20 = x19.wrapping_add(18446744073709551614u64 as u32);
	x21 = x18.wrapping_shr(((x20 & 63u32) as u64) as u32) as u32;
	let t0: u32;
	if ((2u32) < (32u32)) {
		t0 = x13.wrapping_shl(2u32 as u32);
	} else {
		t0 = 0u32;
	}
	x22 = t0;
	x23 = x22.wrapping_add(x21);
	let t1: u32;
	if ((((x20) & (63u32))) < (32u32)) {
		t1 = (x14 as u32).wrapping_shl((x20 & 31u32) as u32);
	} else {
		t1 = 0u32;
	}
	x24 = t1;
	x25 = x24.wrapping_add(18446744073709551615u64 as u32);
	x26 = (x18 as u32) & x25;
	let t2: u32;
	if ((3u32) < (32u32)) {
		t2 = x23.wrapping_shl(3u32 as u32);
	} else {
		t2 = 0u32;
	}
	x27 = t2;
	x28 = x4.wrapping_add(x27);
	x29 = (x0.wrapping_add((x28.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
	x30 = x4.wrapping_add(x29);
	x31 = x7;
	x32 = x26.wrapping_mul(x31);
	x33 = x30.wrapping_add(x32);
	res = x33;
	return res;
}

/// `merge_count_items_n`.
pub(super) unsafe fn if0437a0e3a810bf8(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x8: *const u8 = core::ptr::null();
	let mut x7_12: u32 = 0;
	let mut x6_204: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i99fb3ac0f42751bf(l, lid0, live, x0, x1, x2, 0i32 != 0);
	x6_204 = (t0.as_ptr().wrapping_add(204) as *const u32).read_unaligned();
	let t1 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = ia6023b791ea6df9c(l, lid0, live, t1, x6_204);
	x7_12 = (t2.as_ptr().wrapping_add(12) as *const u32).read_unaligned();
	x8 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = x7_12;
	return res;
}

/// `sk_end_few`.
pub(super) unsafe fn if0531f5440f394a2(l: &Launch, lid0: u32, x0: *const u8, x1: i64, x2: u64) {
	let mut x3: i64 = 0;
	let mut x4: u32 = 0;
	let mut x5: bool = false;
	let mut x6: bool = false;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut live = splat(u32::MAX);
	x3 = x1 & (!4096i64.wrapping_sub(1i64));
	x4 = (x0.wrapping_add(16usize) as *const u64).read_unaligned() as u32;
	x5 = i19fcaa672e9c3893(l, lid0, splat(u32::MAX), x1);
	x6 = i19fcaa672e9c3893(l, lid0, splat(u32::MAX), x1);
	x7 = 0u32;
	loop {
		if !(x7 < x4) { break; }
		let mut t0: bool = x5;
		if t0 {
			t0 = (x0.wrapping_add(1360usize).wrapping_add((x7 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() >= x3;
		}
		let mut t1: bool = t0;
		if t1 {
			t1 = (x0.wrapping_add(1360usize).wrapping_add((x7 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned().wrapping_sub(x3) < 4096i64;
		}
		x5 = t1;
		let mut t2: bool = x6;
		if t2 {
			let t3: i64 = (x0.wrapping_add(1360usize).wrapping_add((x7 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
			t2 = i19fcaa672e9c3893(l, lid0, splat(u32::MAX), t3);
		}
		x6 = t2;
		let t4 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	if x5 {
		x8 = 0u32;
		loop {
			if !(x8 < 4096u32) { break; }
			(x0.wrapping_add(2384usize).wrapping_add((x8 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(0u32);
			let t5 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		(x0.wrapping_add(24usize) as *mut i64).write_unaligned(x3);
		(x0.wrapping_add(32usize) as *mut u64).write_unaligned(0u64);
		(x0.wrapping_add(40usize) as *mut u64).write_unaligned(0u64);
		x9 = 0u32;
		loop {
			if !(x9 < x4) { break; }
			let t6: u32;
			if (((x0.wrapping_add(1360usize).wrapping_add((((x9) as u64)).wrapping_mul(16u64) as usize).wrapping_add((1u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()) > (0i64)) {
				t6 = 1u32;
			} else {
				t6 = 0u32;
			}
			(x0.wrapping_add(32usize) as *mut u64).write_unaligned((x0.wrapping_add(32usize) as *const u64).read_unaligned().wrapping_add(t6 as u64));
			(x0.wrapping_add(2384usize).wrapping_add((((x0.wrapping_add(1360usize).wrapping_add((x9 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned().wrapping_sub(x3) as u32) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x0.wrapping_add(1360usize).wrapping_add((x9 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u32);
			(x0.wrapping_add(40usize) as *mut u64).write_unaligned((x0.wrapping_add(40usize) as *const u64).read_unaligned().wrapping_add(((x0.wrapping_add(1360usize).wrapping_add((x9 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64).wrapping_mul((x0.wrapping_add(1360usize).wrapping_add((x9 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64)));
			let t7 = x9;
			x9 = x9.wrapping_add(1u32);
		}
		let t8 = ie951e060103e5fb2(l, lid0, x0, x1, x2);
		(x0.wrapping_add(8usize) as *mut u64).write_unaligned(1u64);
		(x0.wrapping_add(16usize) as *mut u64).write_unaligned(18446744073709551615u64);
	} else {
		if x6 {
			id84be3b65dfadb76(l, lid0, splat(u32::MAX), x0);
			x10 = 0u32;
			loop {
				if !(x10 < x4) { break; }
				let t9: i64 = (x0.wrapping_add(1360usize).wrapping_add((x10 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
				let t10: u64 = (x0.wrapping_add(1360usize).wrapping_add((x10 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
				i86f4914f715e4109(l, lid0, splat(u32::MAX), x0, t9, t10);
				let t11 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			let t12 = i85173e0093e400bd(l, lid0, x0, x1, x2);
		} else {
			i7d8b1704d682291d(l, lid0, splat(u32::MAX), x0);
			x11 = 0u32;
			loop {
				if !(x11 < x4) { break; }
				let t13: i64 = (x0.wrapping_add(1360usize).wrapping_add((x11 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
				let t14: u64 = (x0.wrapping_add(1360usize).wrapping_add((x11 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
				ibbc77d3b7a0c1334(l, lid0, splat(u32::MAX), x0, t13, t14);
				let t15 = x11;
				x11 = x11.wrapping_add(1u32);
			}
			ibbc77d3b7a0c1334(l, lid0, splat(u32::MAX), x0, x1, x2);
			i994006b7f41d1245(l, lid0, splat(u32::MAX), x0);
		}
	}
}

/// `text_len`.
pub(super) unsafe fn if07a14d06792504b(l: &Launch, lid0: u32, x0: *const u8) -> R<2> {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	let [mut x1, mut x2, mut x3, mut x4] = [Z2; 4];
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	x1 = splat(a0);
	let t0 = Z2;
	x4 = t0;
	let mut t1 = live;
	loop {
		let t2 = idfd99ab8a85b85a5(l, lid0, t1, x0, &mut x1, &mut x2);
		x3 = t2;
		let t3 = cne_r(t2, t0);
		let t4 = splat(4294967295u32);
		let t5 = cne_r(x3, t4);
		let t6 = t3 & t5;
		t1 = t1 & t6;
		if !any(&t1) { break; }
		let t7 = x4 + x3;
		x4 = bsl_r(t1, t7, x4);
	}
	res = x4;
	return res;
}

/// `ukl_min`.
pub(super) unsafe fn if09668606600aa7b(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = clt_r(x0, x1);
	let mut t1 = Z2;
	let t2 = live & t0;
	let t3 = live & !t0;
	{
		t1 = bsl_r(t2, x0, t1);
	}
	{
		t1 = bsl_r(t3, x1, t1);
	}
	res = t1;
	return res;
}

/// `sk_bucket`.
#[inline]
pub(super) unsafe fn if13626cb31185d47(l: &Launch, lid0: u32, k: R<2>, x0: u64) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = (x0.wrapping_shr(8u64 as u32) & 255u64) as u32;
	return res;
}

/// `k0_doc`.
pub(super) unsafe fn if13698059fe55bbc(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> [u8; 168] {
	let mut live = splat(u32::MAX);
	let mut res: [u8; 168] = [0u8; 168];
	let t0: u32 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x3).wrapping_add(1u32))) as u64) as usize) as *const u64).read_unaligned() as u32;
	let t1 = if229e26828adcf7e(l, lid0, splat(u32::MAX), x0, t0);
	let t2: u32 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x3).wrapping_add(2u32))) as u64) as usize) as *const u64).read_unaligned() as u32;
	let t3 = if229e26828adcf7e(l, lid0, splat(u32::MAX), x0, t2);
	let t4: u32 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x3).wrapping_add(3u32))) as u64) as usize) as *const u64).read_unaligned() as u32;
	let t5 = if229e26828adcf7e(l, lid0, splat(u32::MAX), x0, t4);
	let t6: u64 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x3).wrapping_add(4u32))) as u64) as usize) as *const u64).read_unaligned();
	let t7: u64 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x3).wrapping_add(6u32))) as u64) as usize) as *const u64).read_unaligned();
	let t8 = ieaa4684079f48d61(l, lid0, splat(u32::MAX), t1, t6, t3, t7, t5, x2);
	res = (t8.as_ptr() as *const [u8; 168]).read_unaligned();
	return res;
}

/// `phase_sketch`.
pub(super) unsafe fn if1399f5034d8e8e1(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32, x5: u32, arg29: *const u8, arg29_x7: *const u8, arg5: *const u8) {
    let a0: u32 = (x0.wrapping_add(200usize) as *const u32).read_unaligned();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: *const u8 = core::ptr::null();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x18: u32 = 0;
	let mut x17 = Z2;
	let mut live = splat(u32::MAX);
	x9 = x2.wrapping_add(((383u32 & (!63u32)) as u64) as usize).wrapping_add((x3.wrapping_mul(84352u32) as u64) as usize);
	x10 = 0u64 as u64 as usize as *const u8;
	x11 = 4294967295u32;
	x12 = 0u32;
	if ((a0) != (4294967295u32)) {
		x10 = if229e26828adcf7e(l, lid0, splat(u32::MAX), x0, a0);
		x13 = (x10.wrapping_add(336usize) as *const u64).read_unaligned() as u32;
		x14 = ie0ed307f4b175115(l, lid0, splat(u32::MAX), x10, x13.wrapping_add(216u32), 1u32);
		let t0 = i8e57f017c4174f5f(l, lid0, x10, x13.wrapping_add(216u32));
		let mut t1: bool = t0 > 8u32.wrapping_mul(x3);
		if t1 {
			let t2 = i8e57f017c4174f5f(l, lid0, x10, x14.wrapping_add(8u32.wrapping_mul(x3)));
			t1 = t2 > 0u32;
		}
		if t1 {
			x11 = ie0ed307f4b175115(l, lid0, splat(u32::MAX), x10, x14.wrapping_add(8u32.wrapping_mul(x3)), 1u32);
			let t3 = i8e57f017c4174f5f(l, lid0, x10, x14.wrapping_add(8u32.wrapping_mul(x3)));
			x12 = x11.wrapping_add(t3);
		}
	}
	if ((x11) != (4294967295u32)) {
		i8658ba6f8ff7fb00(l, lid0, x9, x10, x11, x12, x4, x5);
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x15 = ib9507f17ac7b4be4(l, lid0, splat(u32::MAX), x1);
	x16 = ieae8c45a690e4b58(l, lid0, splat(u32::MAX), x1);
	if (((x4) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 7))) {
	} else {
		let t4 = iota(x4);
		let t5 = Z2;
		let t6 = ceq_r(t4, t5);
		let t7 = live & t6;
		{
			let t8 = bits(&t7);
			let mut t9 = t8;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				iea1a89895a6ffe6b(l, lid0, x9);
			}
			let mut t10 = splat(if x11 != 4294967295u32 { u32::MAX } else { 0 });
			if (((x11) != (4294967295u32))) {
				let t11: R<2>;
				let t12 = bits(&t7);
				let mut t13 = [0u32; 8];
				let mut t14 = t12;
				while t14 != 0 {
					let j = t14.trailing_zeros() as usize;
					t14 &= t14 - 1;
					let t15 = ie2e650408f56415c(l, lid0, x9, x10, x11, x12);
					t13[j] = if t15 { u32::MAX } else { 0 };
				}
				t11 = regs2(t13);
				t10 = !t11;
			}
			let t16 = t10 & t7;
			if any(&t16) {
				let t17 = bits(&t7);
				let mut t18 = t17;
				while t18 != 0 {
					let j = t18.trailing_zeros() as usize;
					t18 &= t18 - 1;
					iea1a89895a6ffe6b(l, lid0, x9);
				}
			}
		}
	}
	i33c4e8cd5e2c45f5(l, lid0, splat(u32::MAX));
	ib1c6eef270bc84c1(l, lid0, x9, x1, x15, x3, x4, x5, arg29);
	i0a2fa0ea19a03f08(l, lid0, x9, x0, a0, x1, x16, x3, x4, x5, arg29);
	x17 = ia7c7c084c68a3ce6(l, lid0, x9, 0u64 as u64 as usize as *const u8, 0u32, x4, x5, arg29);
	if (((x4) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 7))) {
	} else {
		let t19 = iota(x4);
		let t20 = Z2;
		let t21 = ceq_r(t19, t20);
		let t22 = live & t21;
		{
			let t23 = splat(8u32);
			let t24 = i9768c76b245be2e4(l, lid0, t22, arg5, 1u32, x17, t23);
			let t25 = bits(&t22);
			if t25 != 0 {
			    let j = 31 - t25.leading_zeros() as usize;
			    (arg29_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t24)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x18 = (arg29_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	if ((x18) == (4294967295u32)) {
		return;
	}
	let t26 = ia7c7c084c68a3ce6(l, lid0, x9, x1, x18, x4, x5, arg29);
	if (((x4) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 7))) {
	} else {
		let t27 = iota(x4);
		let t28 = Z2;
		let t29 = ceq_r(t27, t28);
		let t30 = live & t29;
		{
			let t31: R<2>;
			let t32 = bits(&t30);
			let mut t33 = [0u32; 8];
			let mut t34 = t32;
			while t34 != 0 {
				let j = t34.trailing_zeros() as usize;
				t34 &= t34 - 1;
				let t35 = ie0ed307f4b175115(l, lid0, splat(u32::MAX), x1, x15.wrapping_add(216u32), 1u32);
				t33[j] = t35;
			}
			t31 = regs2(t33);
			let t36 = splat(8u32.wrapping_mul(x3));
			let t37 = t31 + t36;
			let t38 = bits(&t30);
			let t39 = words2(t37);
			let t40 = words2(x17);
			let mut t41 = t38;
			while t41 != 0 {
				let j = t41.trailing_zeros() as usize;
				t41 &= t41 - 1;
				i44cba45c1a449cc7(l, lid0, splat(u32::MAX), x1, t39[j], x18, t40[j], 1u32);
			}
		}
	}
}

/// `sk_label_slot`.
pub(super) unsafe fn if1e07663626b592f(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: i64) -> u32 {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = ((x0.wrapping_add(48usize) as *const u64).read_unaligned() as u32).wrapping_sub(1u32);
	let t0 = i82d5e9f9a24ae36f(l, lid0, live, x1);
	x3 = (t0 as u32) & x2;
	loop {
		let mut t1: bool = (x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() != (-1i64);
		if t1 {
			t1 = (x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() != x1;
		}
		if !t1 { break; }
		x3 = x3.wrapping_add(1u32) & x2;
	}
	res = x3;
	return res;
}

/// `blk`.
pub(super) unsafe fn if229e26828adcf7e(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> *const u8 {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(8usize).wrapping_add(160usize) as *const *const u8).read_unaligned();
    let a2: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a3: *const u8 = (x0.wrapping_add(8usize).wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a4: *const u8 = (x0.wrapping_add(8usize).wrapping_add(16usize) as *const *const u8).read_unaligned();
    let a5: *const u8 = (x0.wrapping_add(8usize).wrapping_add(24usize) as *const *const u8).read_unaligned();
    let a6: *const u8 = (x0.wrapping_add(8usize).wrapping_add(32usize) as *const *const u8).read_unaligned();
    let a7: *const u8 = (x0.wrapping_add(8usize).wrapping_add(40usize) as *const *const u8).read_unaligned();
    let a8: *const u8 = (x0.wrapping_add(8usize).wrapping_add(48usize) as *const *const u8).read_unaligned();
    let a9: *const u8 = (x0.wrapping_add(8usize).wrapping_add(56usize) as *const *const u8).read_unaligned();
    let a10: *const u8 = (x0.wrapping_add(8usize).wrapping_add(64usize) as *const *const u8).read_unaligned();
    let a11: *const u8 = (x0.wrapping_add(8usize).wrapping_add(72usize) as *const *const u8).read_unaligned();
    let a12: *const u8 = (x0.wrapping_add(8usize).wrapping_add(80usize) as *const *const u8).read_unaligned();
    let a13: *const u8 = (x0.wrapping_add(8usize).wrapping_add(88usize) as *const *const u8).read_unaligned();
    let a14: *const u8 = (x0.wrapping_add(8usize).wrapping_add(96usize) as *const *const u8).read_unaligned();
    let a15: *const u8 = (x0.wrapping_add(8usize).wrapping_add(104usize) as *const *const u8).read_unaligned();
    let a16: *const u8 = (x0.wrapping_add(8usize).wrapping_add(112usize) as *const *const u8).read_unaligned();
    let a17: *const u8 = (x0.wrapping_add(8usize).wrapping_add(120usize) as *const *const u8).read_unaligned();
    let a18: *const u8 = (x0.wrapping_add(8usize).wrapping_add(128usize) as *const *const u8).read_unaligned();
    let a19: *const u8 = (x0.wrapping_add(8usize).wrapping_add(136usize) as *const *const u8).read_unaligned();
    let a20: *const u8 = (x0.wrapping_add(8usize).wrapping_add(144usize) as *const *const u8).read_unaligned();
    let a21: *const u8 = (x0.wrapping_add(8usize).wrapping_add(152usize) as *const *const u8).read_unaligned();
	let mut x2: u64 = 0;
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	let t0 = idfa1a83c27d7ed48(l, lid0, live, a0, x1);
	x2 = (t0.wrapping_add(16usize) as *const u64).read_unaligned();
	let t1: *const u8;
	if (((a1.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == ((((x2).wrapping_shr((32u64) as u32)) as u32))) {
		t1 = (a2 as usize).wrapping_sub((((a1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8;
	} else {
		let t2: *const u8;
		if (((a1.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
			t2 = 0u64 as u64 as usize as *const u8;
		} else {
			let t3: *const u8;
			if (((a1.wrapping_add((2u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == ((((x2).wrapping_shr((32u64) as u32)) as u32))) {
				t3 = (a3 as usize).wrapping_sub((((a1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8;
			} else {
				let t4: *const u8;
				if (((a1.wrapping_add((2u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
					t4 = 0u64 as u64 as usize as *const u8;
				} else {
					let t5: *const u8;
					if (((a1.wrapping_add((4u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == ((((x2).wrapping_shr((32u64) as u32)) as u32))) {
						t5 = (a4 as usize).wrapping_sub((((a1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8;
					} else {
						let t6: *const u8;
						if (((a1.wrapping_add((4u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
							t6 = 0u64 as u64 as usize as *const u8;
						} else {
							let t7: *const u8;
							if (((a1.wrapping_add((6u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == ((((x2).wrapping_shr((32u64) as u32)) as u32))) {
								t7 = (a5 as usize).wrapping_sub((((a1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8;
							} else {
								let t8: *const u8;
								if (((a1.wrapping_add((6u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
									t8 = 0u64 as u64 as usize as *const u8;
								} else {
									let t9: *const u8;
									if (((a1.wrapping_add((8u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == ((((x2).wrapping_shr((32u64) as u32)) as u32))) {
										t9 = (a6 as usize).wrapping_sub((((a1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8;
									} else {
										let t10: *const u8;
										if (((a1.wrapping_add((8u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
											t10 = 0u64 as u64 as usize as *const u8;
										} else {
											let t11: *const u8;
											if (((a1.wrapping_add((10u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == ((((x2).wrapping_shr((32u64) as u32)) as u32))) {
												t11 = (a7 as usize).wrapping_sub((((a1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8;
											} else {
												let t12: *const u8;
												if (((a1.wrapping_add((10u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
													t12 = 0u64 as u64 as usize as *const u8;
												} else {
													let t13: *const u8;
													if (((a1.wrapping_add((12u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == ((((x2).wrapping_shr((32u64) as u32)) as u32))) {
														t13 = (a8 as usize).wrapping_sub((((a1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8;
													} else {
														let t14: *const u8;
														if (((a1.wrapping_add((12u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
															t14 = 0u64 as u64 as usize as *const u8;
														} else {
															let t15: *const u8;
															if (((a1.wrapping_add((14u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == ((((x2).wrapping_shr((32u64) as u32)) as u32))) {
																t15 = (a9 as usize).wrapping_sub((((a1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8;
															} else {
																let t16: *const u8;
																if (((a1.wrapping_add((14u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																	t16 = 0u64 as u64 as usize as *const u8;
																} else {
																	let t17: *const u8;
																	if (((a1.wrapping_add((16u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == ((((x2).wrapping_shr((32u64) as u32)) as u32))) {
																		t17 = (a10 as usize).wrapping_sub((((a1.wrapping_add(17u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8;
																	} else {
																		let t18: *const u8;
																		if (((a1.wrapping_add((16u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																			t18 = 0u64 as u64 as usize as *const u8;
																		} else {
																			let t19: *const u8;
																			if (((a1.wrapping_add((18u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == ((((x2).wrapping_shr((32u64) as u32)) as u32))) {
																				t19 = (a11 as usize).wrapping_sub((((a1.wrapping_add(19u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8;
																			} else {
																				let t20: *const u8;
																				if (((a1.wrapping_add((18u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																					t20 = 0u64 as u64 as usize as *const u8;
																				} else {
																					let t21: *const u8;
																					if (((a1.wrapping_add((20u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == ((((x2).wrapping_shr((32u64) as u32)) as u32))) {
																						t21 = (a12 as usize).wrapping_sub((((a1.wrapping_add(21u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8;
																					} else {
																						let t22: *const u8;
																						if (((a1.wrapping_add((20u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																							t22 = 0u64 as u64 as usize as *const u8;
																						} else {
																							let t23: *const u8;
																							if (((a1.wrapping_add((22u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == ((((x2).wrapping_shr((32u64) as u32)) as u32))) {
																								t23 = (a13 as usize).wrapping_sub((((a1.wrapping_add(23u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8;
																							} else {
																								let t24: *const u8;
																								if (((a1.wrapping_add((22u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																									t24 = 0u64 as u64 as usize as *const u8;
																								} else {
																									let t25: *const u8;
																									if (((a1.wrapping_add((24u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == ((((x2).wrapping_shr((32u64) as u32)) as u32))) {
																										t25 = (a14 as usize).wrapping_sub((((a1.wrapping_add(25u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8;
																									} else {
																										let t26: *const u8;
																										if (((a1.wrapping_add((24u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																											t26 = 0u64 as u64 as usize as *const u8;
																										} else {
																											let t27: *const u8;
																											if (((a1.wrapping_add((26u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == ((((x2).wrapping_shr((32u64) as u32)) as u32))) {
																												t27 = (a15 as usize).wrapping_sub((((a1.wrapping_add(27u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8;
																											} else {
																												let t28: *const u8;
																												if (((a1.wrapping_add((26u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																													t28 = 0u64 as u64 as usize as *const u8;
																												} else {
																													let t29: *const u8;
																													if (((a1.wrapping_add((28u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == ((((x2).wrapping_shr((32u64) as u32)) as u32))) {
																														t29 = (a16 as usize).wrapping_sub((((a1.wrapping_add(29u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8;
																													} else {
																														let t30: *const u8;
																														if (((a1.wrapping_add((28u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																															t30 = 0u64 as u64 as usize as *const u8;
																														} else {
																															let t31: *const u8;
																															if (((a1.wrapping_add((30u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == ((((x2).wrapping_shr((32u64) as u32)) as u32))) {
																																t31 = (a17 as usize).wrapping_sub((((a1.wrapping_add(31u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8;
																															} else {
																																let t32: *const u8;
																																if (((a1.wrapping_add((30u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																																	t32 = 0u64 as u64 as usize as *const u8;
																																} else {
																																	let t33: *const u8;
																																	if (((a1.wrapping_add((32u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == ((((x2).wrapping_shr((32u64) as u32)) as u32))) {
																																		t33 = (a18 as usize).wrapping_sub((((a1.wrapping_add(33u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8;
																																	} else {
																																		let t34: *const u8;
																																		if (((a1.wrapping_add((32u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																																			t34 = 0u64 as u64 as usize as *const u8;
																																		} else {
																																			let t35: *const u8;
																																			if (((a1.wrapping_add((34u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == ((((x2).wrapping_shr((32u64) as u32)) as u32))) {
																																				t35 = (a19 as usize).wrapping_sub((((a1.wrapping_add(35u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8;
																																			} else {
																																				let t36: *const u8;
																																				if (((a1.wrapping_add((34u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																																					t36 = 0u64 as u64 as usize as *const u8;
																																				} else {
																																					let t37: *const u8;
																																					if (((a1.wrapping_add((36u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == ((((x2).wrapping_shr((32u64) as u32)) as u32))) {
																																						t37 = (a20 as usize).wrapping_sub((((a1.wrapping_add(37u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8;
																																					} else {
																																						let t38: *const u8;
																																						if (((a1.wrapping_add((36u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																																							t38 = 0u64 as u64 as usize as *const u8;
																																						} else {
																																							let t39: *const u8;
																																							if (((a1.wrapping_add((38u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == ((((x2).wrapping_shr((32u64) as u32)) as u32))) {
																																								t39 = (a21 as usize).wrapping_sub((((a1.wrapping_add(39u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8;
																																							} else {
																																								let t40: *const u8;
																																								if (((a1.wrapping_add((38u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																																									t40 = 0u64 as u64 as usize as *const u8;
																																								} else {
																																									t40 = 0u64 as u64 as usize as *const u8;
																																								}
																																								t39 = t40;
																																							}
																																							t38 = t39;
																																						}
																																						t37 = t38;
																																					}
																																					t36 = t37;
																																				}
																																				t35 = t36;
																																			}
																																			t34 = t35;
																																		}
																																		t33 = t34;
																																	}
																																	t32 = t33;
																																}
																																t31 = t32;
																															}
																															t30 = t31;
																														}
																														t29 = t30;
																													}
																													t28 = t29;
																												}
																												t27 = t28;
																											}
																											t26 = t27;
																										}
																										t25 = t26;
																									}
																									t24 = t25;
																								}
																								t23 = t24;
																							}
																							t22 = t23;
																						}
																						t21 = t22;
																					}
																					t20 = t21;
																				}
																				t19 = t20;
																			}
																			t18 = t19;
																		}
																		t17 = t18;
																	}
																	t16 = t17;
																}
																t15 = t16;
															}
															t14 = t15;
														}
														t13 = t14;
													}
													t12 = t13;
												}
												t11 = t12;
											}
											t10 = t11;
										}
										t9 = t10;
									}
									t8 = t9;
								}
								t7 = t8;
							}
							t6 = t7;
						}
						t5 = t6;
					}
					t4 = t5;
				}
				t3 = t4;
			}
			t2 = t3;
		}
		t1 = t2;
	}
	res = t1.wrapping_add(((x2 as u32) as u64) as usize);
	return res;
}

/// `cache_reindex`.
pub(super) unsafe fn if26a2df008cf06ca(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) {
	let mut x1: u32 = 0;
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = i27e58c64bb71e7c3(l, lid0, live, x0);
	if !(t0) {
		return;
	}
	let t1 = if6cfa2182ee8fe25(l, lid0, live, x0);
	x1 = 2u32.wrapping_mul(t1);
	x2 = 384u32.wrapping_add((x0.wrapping_add(352usize) as *const u64).read_unaligned() as u32);
	let t2: u32;
	if ((x1) > (16u32)) {
		t2 = x1;
	} else {
		t2 = 16u32;
	}
	x1 = t2;
	(x0.wrapping_add((x2 as u64) as usize) as *mut u32).write_unaligned(0u32);
	(x0.wrapping_add((x2.wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(5u32);
	x3 = 0u32;
	loop {
		if !(x3 < 4u32) { break; }
		(x0.wrapping_add((x2 as u64) as usize).wrapping_add(8usize).wrapping_add((2u32.wrapping_mul(x3) as u64) as usize) as *mut u16).write_unaligned(0u16);
		let t3 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	(x0.wrapping_add((x2.wrapping_add(24u32) as u64) as usize) as *mut u32).write_unaligned(x1);
	(x0.wrapping_add((x2.wrapping_add(28u32) as u64) as usize) as *mut u32).write_unaligned(0u32);
	x4 = 0u32;
	loop {
		if !(x4 < x1) { break; }
		(x0.wrapping_add((x2.wrapping_add(32u32).wrapping_add(4u32.wrapping_mul(x4)) as u64) as usize) as *mut u32).write_unaligned(0u32);
		let t4 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	(x0.wrapping_add(352usize) as *mut u64).write_unaligned(x2.wrapping_add(32u32).wrapping_add(4u32.wrapping_mul(x1)).wrapping_sub(384u32) as u64);
	(x0.wrapping_add(360usize) as *mut u64).write_unaligned(x2 as u64);
	(x0.wrapping_add(368usize) as *mut u64).write_unaligned(0u64);
	x5 = 384u32;
	loop {
		if !(x5 < x2) { break; }
		let mut t5: bool = (x0.wrapping_add((x5.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() <= 4u32;
		if t5 {
			t5 = (x0.wrapping_add((x5 as u64) as usize) as *const u32).read_unaligned() != 4294967295u32;
		}
		if t5 {
			ie883873d3317f3e4(l, lid0, live, x0, x5);
		}
		x5 = i691bc2074e04df60(l, lid0, live, x0, x5);
	}
}

/// `src_place`.
pub(super) unsafe fn if3040b28f4eac4d0(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2: R<2>, x3: R<2>, x4: R<2>, x5: u32) -> R<2> {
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
				let t38 = i42249cc27f397f0a(l, lid0, t29, x0b, x0i, t37, x9);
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

/// `order_passes_items_n`.
pub(super) unsafe fn if35ec1e3c21077a9(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: *const u8 = core::ptr::null();
	let mut x6_92: u32 = 0;
	let mut x6_112: u32 = 0;
	let mut x6_120: bool = false;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i38bf72961bfc1f9d(l, lid0, live, x0, x1, x2);
	x6_92 = (t0.as_ptr().wrapping_add(92) as *const u32).read_unaligned();
	x6_112 = (t0.as_ptr().wrapping_add(112) as *const u32).read_unaligned();
	x6_120 = (t0.as_ptr().wrapping_add(120) as *const bool).read_unaligned();
	x7 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t1: u32;
	if x6_120 {
		t1 = 0u32;
	} else {
		t1 = i87c56e5e4d20cdae(l, lid0, live, x7, x6_112, x6_92);
	}
	res = t1;
	return res;
}

/// `merge_sort_items_inner`.
pub(super) unsafe fn if368c4c6d72ec7dc(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8, arg6: *const u8, arg7: *const u8, arg8: *const u8, arg9: *const u8, arg10: *const u8, arg11: *const u8, arg12: *const u8, arg13: *const u8, arg14: *const u8, arg15: *const u8, arg16: *const u8, arg17: *const u8, arg18: *const u8, arg19: *const u8, arg20: *const u8, arg21: *const u8, arg22: *const u8, arg23: *const u8, arg24: *const u8, arg25: *const u8, arg26: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z2;
	let mut live = splat(u32::MAX);
	let t0 = i8c77112a7f5fe8d8(l, lid0, arg0, arg6, arg7, arg8, arg9, arg10, arg11, arg12, arg13, arg14, arg15, arg16, arg17, arg18, arg19, arg20, arg21, arg22, arg23, arg24, arg25, arg26);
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
			x29 = 0u32;
			loop {
				if !(x29 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x30 = arg4.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = arg5.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t5 = splat(if (x30.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t6: R<2>;
					let t7 = bits(&live);
					let mut t8 = [0u32; 8];
					let mut t9 = t7;
					while t9 != 0 {
						let j = t9.trailing_zeros() as usize;
						t9 &= t9 - 1;
						let t10 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x31);
						t8[j] = if t10 { u32::MAX } else { 0 };
					}
					t6 = regs2(t8);
					t5 = !t6;
				}
				x32 = t5;
				let t11 = x32 & live;
				if any(&t11) {
					(x30.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t12 = Z2;
				let t13 = live & x32;
				let t14 = live & !x32;
				if any(&t13) {
					let t15: R<2>;
					let t16 = bits(&t13);
					if t16.count_ones() <= 2 {
						let mut t17 = [0u32; 8];
						let mut t18 = t16;
						while t18 != 0 {
							let j = t18.trailing_zeros() as usize;
							t18 &= t18 - 1;
							let t19: *const u8 = arg1.wrapping_add((x29.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t20: *const u8 = arg2.wrapping_add((x29.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t21: *const u8 = arg4.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = arg5.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23 = ib7b50280869e0bdb(l, lid0, splat(u32::MAX), t0.as_ptr(), t19, t20, x3, t21, t22);
							t17[j] = t23;
						}
						t15 = regs2(t17);
					} else {
						let t24: *const u8 = arg1.wrapping_add((x29.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t25: *const u8 = arg2.wrapping_add((x29.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t26: *const u8 = arg4.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = arg5.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28 = ib7b50280869e0bdb(l, lid0, t13, t0.as_ptr(), t24, t25, x3, t26, t27);
						t15 = splat(t28);
					}
					t12 = bsl_r(t13, t15, t12);
				}
				{
					t12 = bsl_r(t14, t2, t12);
				}
				let t29 = bits(&live);
				let t30 = words2(t12);
				let mut t31 = t29;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					if86a1b14a932516f(l, lid0, x30, x3, t30[j]);
				}
				let t32 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t33 = bits(&live);
			let mut t34 = t33;
			while t34 != 0 {
				let j = t34.trailing_zeros() as usize;
				t34 &= t34 - 1;
				i6a5329ccc31de9e1(l, lid0, arg5, x3);
			}
		}
	}
}

/// `consolidate_pscan_items_n`.
pub(super) unsafe fn if3a8b04c80fb894f(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x6_204: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i99fb3ac0f42751bf(l, lid0, live, x0, x1, x2, 1i32 != 0);
	x6_204 = (t0.as_ptr().wrapping_add(204) as *const u32).read_unaligned();
	let t1 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = ia6023b791ea6df9c(l, lid0, live, t1, x6_204);
	x8 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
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

/// `clif_f17_byte`.
#[inline]
pub(super) unsafe fn if3ece151f5ca0482(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<4>, x3: R<2>, x4: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = ic854225e04112459(l, lid0, live, x0, x3, x4, 1u32);
	res = lo(t0);
	return res;
}

/// `state_live`.
pub(super) unsafe fn if46681eb758719fe(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>) -> R<2> {
	let mut x6: u32 = 0;
	let [mut x3, mut x5] = [Z2; 2];
	let mut x4 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = idac9f1861da267f6(l, lid0, live, x0, x1, x2);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x3, t0);
	let t2 = live & t1;
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4 = i8a22c0d35d8a3e06(l, lid0, live, x0, x3);
		x4 = i5b41ac6aa7e11557(l, lid0, live, t4.as_ptr() as *const u8, 0u32, x2);
		x5 = x1;
		let mut t5 = live;
		loop {
			let t6 = cne_r(x5, x3);
			t5 = t5 & t6;
			if !any(&t5) { break; }
			let t7 = i8a22c0d35d8a3e06(l, lid0, t5, x0, x5);
			let t8 = ide852d724afa2979(l, lid0, t5, t7.as_ptr() as *const u8, 0u32, x4, x2);
			let t9 = t5 & t8;
			{
				let t10 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t9, t10, res);
				live = live & !t9;
			}
			let t11 = t5 & live;
			if any(&t11) {
				let t12 = iota(0u32);
				let t13 = ix_on(t11, t12);
				x5 = ld_u32((t7.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t13, 64);
			}
			let t14 = t5 & live;
			t5 = t5 & live;
		}
		if any(&live) {
			let t15 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t15, res);
			live = live & !live;
		}
	}
	res
}

/// `ukl_reduce64`.
pub(super) unsafe fn if46d1f2ab5c86547(l: &Launch, lid0: u32, x0: u32, x1: u64, x2: u64) -> u64 {
	let mut x3: bool = false;
	let mut live = splat(u32::MAX);
	let mut res: u64 = 0;
	if ((x0) == (0u32)) {
		res = x1.wrapping_add(x2);
		return res;
	}
	x3 = (x1 as i64) < (x2 as i64);
	let t0: u64;
	if ((x0) == (1u32)) {
		let t1: u64;
		if x3 {
			t1 = x1;
		} else {
			t1 = x2;
		}
		t0 = t1;
	} else {
		let t2: u64;
		if x3 {
			t2 = x2;
		} else {
			t2 = x1;
		}
		t0 = t2;
	}
	res = t0;
	return res;
}

/// `k0_free_count`.
pub(super) unsafe fn if4a789fdf7d52a3e(l: &Launch, lid0: u32, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	x2 = 0u32;
	x3 = (x0.wrapping_add(376usize) as *const u64).read_unaligned() as u32;
	loop {
		let mut t0: bool = x3 != 0u32;
		if t0 {
			t0 = x2 < x1;
		}
		let mut t1: bool = t0;
		if t1 {
			t1 = (x0.wrapping_add((x3.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned() == 8u32;
		}
		if !t1 { break; }
		let t2 = x2;
		x2 = x2.wrapping_add(1u32);
		x3 = (x0.wrapping_add((x3.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
	}
	res = x2;
	return res;
}

/// `cand_id`.
pub(super) unsafe fn if4ad4d68b9a08ff3(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, mut x2: R<2>) -> R<2> {
    let a0: bool = (x1.wrapping_add(20usize) as *const bool).read_unaligned();
    let a1: u32 = (x1.wrapping_add(12usize) as *const u32).read_unaligned();
    let a2: u32 = (x1.wrapping_add(8usize) as *const u32).read_unaligned();
    let a3: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
    let a4: u32 = (x1 as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4_16: *const u8 = core::ptr::null();
	let mut x4_40: u32 = 0;
	let [mut x5, mut x6, mut x7] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	if a0 {
		res = x2;
		return res;
	}
	let t0 = splat(a1.wrapping_sub(a2));
	let t1 = clt_r(x2, t0);
	let t2 = live & t1;
	{
		let t3 = splat(a2);
		let t4 = t3 + x2;
		res = bsl_r(t2, t4, res);
		live = live & !t2;
	}
	if any(&live) {
		let t5 = splat(a1.wrapping_sub(a2));
		x2 = x2 - t5;
		x3 = a3;
		let mut t6 = live;
		loop {
			let mut t7: bool = x3 != a4;
			if t7 {
				t7 = x3 != 4294967295u32;
			}
			let t8 = splat(if t7 { u32::MAX } else { 0 });
			t6 = t6 & t8;
			if !any(&t6) { break; }
			let t9 = ie255ca3db77b3c51(l, lid0, t6, x0, x3);
			x4_16 = (t9.as_ptr().wrapping_add(16) as *const *const u8).read_unaligned();
			x4_40 = (t9.as_ptr().wrapping_add(40) as *const u32).read_unaligned();
			let t10: R<2>;
			let t11 = bits(&t6);
			if t11.count_ones() <= 2 {
				let mut t12 = [0u32; 8];
				let mut t13 = t11;
				while t13 != 0 {
					let j = t13.trailing_zeros() as usize;
					t13 &= t13 - 1;
					let t14 = i155e2e3d3c310fd2(l, lid0, splat(u32::MAX), x4_16);
					t12[j] = t14;
				}
				t10 = regs2(t12);
			} else {
				let t15 = i155e2e3d3c310fd2(l, lid0, t6, x4_16);
				t10 = splat(t15);
			}
			x5 = t10;
			let t16: R<2>;
			let t17 = bits(&t6);
			if t17.count_ones() <= 2 {
				let mut t18 = [0u32; 8];
				let mut t19 = t17;
				while t19 != 0 {
					let j = t19.trailing_zeros() as usize;
					t19 &= t19 - 1;
					let t20 = i75e0822080ef6781(l, lid0, splat(u32::MAX), x4_16);
					t18[j] = t20;
				}
				t16 = regs2(t18);
			} else {
				let t21 = i75e0822080ef6781(l, lid0, t6, x4_16);
				t16 = splat(t21);
			}
			x6 = t16 - x5;
			let t22 = clt_r(x2, x6);
			let t23 = t6 & t22;
			if any(&t23) {
				let t24 = x5 + x2;
				let t25: R<4>;
				let t26 = bits(&t23);
				if t26.count_ones() <= 2 {
					let t27 = words2(t24);
					let mut t28 = [0u32; 16];
					let mut t29 = t26;
					while t29 != 0 {
						let j = t29.trailing_zeros() as usize;
						t29 &= t29 - 1;
						let t30 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), x4_16, t27[j], 1u32);
						t28[j] = vgetq_lane_u32::<0>(t30[0]);
						t28[8 + j] = vgetq_lane_u32::<0>(t30[2]);
					}
					t25 = regs4(t28);
				} else {
					let t31 = splat64(x4_16 as usize as u64);
					let t32 = splat(1u32);
					t25 = iafb2cfadabd7f763(l, lid0, t23, t31, t24, t32);
				}
				x7 = lo(t25);
				let t33 = splat(a2);
				let t34 = clt_r(x7, t33);
				let mut t35 = Z2;
				let t36 = t23 & t34;
				let t37 = t23 & !t34;
				{
					t35 = bsl_r(t36, x7, t35);
				}
				{
					let t38 = splat(4294967295u32);
					t35 = bsl_r(t37, t38, t35);
				}
				res = bsl_r(t23, t35, res);
				live = live & !t23;
			}
			let t39 = t6 & live;
			if any(&t39) {
				x2 = x2 - x6;
				x3 = x4_40;
			}
			let t40 = t6 & live;
			t6 = t6 & live;
		}
		if any(&live) {
			let t41 = splat(4294967295u32);
			res = bsl_r(live, t41, res);
			live = live & !live;
		}
	}
	res
}

/// `square_map_inner`.
pub(super) unsafe fn if5e10b960ab9ecb5(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg6: *const u8, arg7: *const u8, arg8: *const u8, arg9: *const u8, arg10: *const u8, arg11: *const u8, arg12: *const u8, arg13: *const u8, arg14: *const u8, arg15: *const u8, arg16: *const u8, arg17: *const u8, arg18: *const u8, arg19: *const u8, arg20: *const u8, arg21: *const u8, arg22: *const u8, arg23: *const u8, arg24: *const u8, arg25: *const u8, arg26: *const u8, x27: u32, x28: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: *const u8 = core::ptr::null();
	let mut x34: *const u8 = core::ptr::null();
	let mut x35: u64 = 0;
	let mut x36 = Z4;
	let mut live = splat(u32::MAX);
	let t0 = i8c77112a7f5fe8d8(l, lid0, arg0, arg6, arg7, arg8, arg9, arg10, arg11, arg12, arg13, arg14, arg15, arg16, arg17, arg18, arg19, arg20, arg21, arg22, arg23, arg24, arg25, arg26);
	x30 = ia633b00d1c38c00e(l, lid0, arg5, x3, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i15ab0b271dd7a7a8(l, lid0, arg5, x3, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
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
		x35 = (x33.wrapping_add(328usize) as *const u64).read_unaligned();
		(x34.wrapping_add(320usize) as *mut u64).write_unaligned(16u64.wrapping_add(8u64.wrapping_mul(x35)));
		(x34.wrapping_add(328usize) as *mut u64).write_unaligned(x35);
		let t12 = (x33.wrapping_add(336usize) as *const u8).add((x32 as usize) * 8);
		let mut t13: R<4>;
		if all(&live) {
			let t14 = vld2q_u32((t12 as *const u32).add(0));
			let t15 = vld2q_u32((t12 as *const u32).add(8));
			t13 = R([t14.0, t15.0, t14.1, t15.1]);
		} else {
			let t16 = ix_on(live, t1);
			t13 = ld_u64(x33.wrapping_add(336usize) as *const u8, t16, 8);
		}
		x36 = t13;
		let t17 = x36 * x36;
		let t18 = t17 * x36;
		let t19 = (x34.wrapping_add(336usize) as *const u8).add((x32 as usize) * 8);
		if all(&live) {
			vst2q_u32((t19 as *mut u32).add(0), uint32x4x2_t(t18[0], t18[2]));
			vst2q_u32((t19 as *mut u32).add(8), uint32x4x2_t(t18[1], t18[3]));
		} else {
			stj_u64(live, t18, |j| (t19 as *mut u64).add(j) as *mut u8);
		}
	}
}

/// `probe_of`.
pub(super) unsafe fn if6160b2db2656004(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: R<4>) -> [[u8; 280]; 8] {
	let mut x4 = [[0u8; 280]; 8];
	let mut live = k;
	let mut res: [[u8; 280]; 8] = [[0u8; 280]; 8];
	if !any(&live) { return res; }
	let t0 = words2(live);
	for j in 0..8 { if t0[j] != 0 { core::ptr::copy(x0, ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(280)) as *mut u8, 176); } }
	let t1 = splat(x1);
	let t2 = iota(0u32);
	let t3 = words2(t2);
	stj_u32(live, t1, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(248u64 as usize) as *mut u8).add(t3[j] as usize * 280));
	let t4 = splat(4294967295u32);
	let t5 = words2(t2);
	stj_u32(live, t4, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(252u64 as usize) as *mut u8).add(t5[j] as usize * 280));
	let t6 = splat(x1);
	let t7 = words2(t2);
	stj_u32(live, t6, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(256u64 as usize) as *mut u8).add(t7[j] as usize * 280));
	let t8 = splat(x2);
	let t9 = words2(t2);
	stj_u32(live, t8, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(260u64 as usize) as *mut u8).add(t9[j] as usize * 280));
	let t10 = words2(t2);
	stj_u64(live, x3, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(240u64 as usize) as *mut u8).add(t10[j] as usize * 280));
	let t11 = splat(2u32);
	let t12 = words2(t2);
	stj_u32(live, t11, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(264u64 as usize) as *mut u8).add(t12[j] as usize * 280));
	let t13 = words2(t2);
	stj_u32(live, t4, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(268u64 as usize) as *mut u8).add(t13[j] as usize * 280));
	let t14 = Z2;
	let t15 = words2(t2);
	stj_u32(live, t14, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(272u64 as usize) as *mut u8).add(t15[j] as usize * 280));
	let t16 = words2(t2);
	stj_u32(live, t14, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(276u64 as usize) as *mut u8).add(t16[j] as usize * 280));
	for j in 0..8 { { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(280)) as *const [u8; 280]).read_unaligned(); } }
	return res;
}

/// `clif_f16_first_child`.
pub(super) unsafe fn if62275a3ae723841(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<4>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = ie7b95af18d82bb18(l, lid0, live, x0, x1, x2, x3);
	let t1 = splat(1u32);
	let t2 = cgt_r(t0, t1);
	let mut t3 = Z2;
	let t4 = live & t2;
	let t5 = live & !t2;
	{
		let t6 = x3 + t1;
		t3 = bsl_r(t4, t6, t3);
	}
	{
		let t7 = splat(4294967295u32);
		t3 = bsl_r(t5, t7, t3);
	}
	res = t3;
	return res;
}

/// `ukl_sg_shuffle_up`.
pub(super) unsafe fn if6a0d53e184e9146(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: u32) -> R<2> {
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = bits(&live);
	let t1 = words2(x0);
	let t2 = splat(x1);
	let t3 = words2(t2);
	let mut t4 = [0u32; 8];
	for j in 0..8 { let v: u32 = match (j as usize).checked_sub(t3[j] as usize) { Some(s) if (t0 >> s) & 1 != 0 => t1[s], Some(_) if !true => 0, _ => t1[j] }; t4[j] = v; }
	x2 = regs2(t4);
	let t5 = iota(lid0);
	let t6 = splat(x1);
	let t7 = cge_r(t5, t6);
	let mut t8 = Z2;
	let t9 = live & t7;
	let t10 = live & !t7;
	{
		t8 = bsl_r(t9, x2, t8);
	}
	{
		t8 = bsl_r(t10, x0, t8);
	}
	res = t8;
	return res;
}

