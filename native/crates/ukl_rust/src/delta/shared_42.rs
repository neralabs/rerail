//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `k0_pass_keep_inner`.
pub(super) unsafe fn id3a9fa06e061b3f8(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
		x23 = i04e8b1d19b388ab6(l, lid0, splat(u32::MAX), x15, x22);
		x24 = 32u32.wrapping_add(43u32 & (!7u32));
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
					let t27 = splat64(x21 as usize as u64);
					t21 = ic5c2c3e00dec9560(l, lid0, t19, t27, t17);
				}
				let t28: R<2> = lo(t21);
				let t29: R<2>;
				let t30 = bits(&t19);
				if t30.count_ones() <= 2 {
					let t31 = words2(t28);
					let mut t32 = [0u32; 8];
					let mut t33 = t30;
					while t33 != 0 {
						let j = t33.trailing_zeros() as usize;
						t33 &= t33 - 1;
						let t34 = ie1e7791e88d68590(l, lid0, splat(u32::MAX), x16, t31[j]);
						t32[j] = t34;
					}
					t29 = regs2(t32);
				} else {
					t29 = i9e8dcb5503d33112(l, lid0, t19, x16, t28);
				}
				let t35 = splat(4294967295u32);
				let t36 = ceq_r(t29, t35);
				t20 = bsl_r(t19, t36, t20);
			}
			x28 = t20;
			let mut t37 = Z2;
			let t38 = !x28;
			{
				let t39 = splat(1u32);
				t37 = bsl_r(x28, t39, t37);
			}
			{
				let t40 = Z2;
				t37 = bsl_r(t38, t40, t37);
			}
			let t41 = i095ce40603a4dd25(l, lid0, splat(u32::MAX), t37, x9, x10, arg8);
			x25 = x25.wrapping_add(t41);
			x26 = x26.wrapping_add(x10);
		}
		let t42 = splat(x25);
		x25 = ie582e0d07ffefe09(l, lid0, splat(u32::MAX), t42, x9, arg8);
		let t43 = Z2;
		x29 = t43;
		if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
		} else {
			let t44 = iota(x9);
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
					let t51 = i1423e850b4f1c39f(l, lid0, x16, x25);
					t49[j] = t51;
				}
				t47 = regs2(t49);
				x29 = bsl_r(t46, t47, x29);
			}
		}
		x30 = ie582e0d07ffefe09(l, lid0, splat(u32::MAX), x29, x9, arg8);
		x31 = ie8c4148a3aa998d1(l, lid0, splat(u32::MAX), x16, x25);
		let t52 = if6cfa2182ee8fe25(l, lid0, splat(u32::MAX), x16);
		let t53: u32;
		if ((x31) != (t52)) {
			t53 = 32u32.wrapping_add(4u32.wrapping_mul(x31));
		} else {
			t53 = 0u32;
		}
		x32 = t53;
		let t54: u64 = 384u64.wrapping_add((x16.wrapping_add(352usize) as *const u64).read_unaligned()).wrapping_add(x32 as u64).wrapping_add((x25.wrapping_sub(x30) as u64).wrapping_mul(x24 as u64));
		x33 = i8e0c80718530827d(l, lid0, splat(u32::MAX), arg5, 13u32, t54);
		let t55: u32;
		if x33 {
			t55 = 1u32;
		} else {
			t55 = 0u32;
		}
		let t56 = splat(t55);
		let t57 = i2e0b654f51d69200(l, lid0, splat(u32::MAX), t56, x9, x10, arg8);
		let t58 = splat(t57);
		let t59 = ie582e0d07ffefe09(l, lid0, splat(u32::MAX), t58, x9, arg8);
		if ((t59) == (0u32)) {
			return;
		}
		if ((x32) != (0u32)) {
			i5628afa93e096e5a(l, lid0, splat(u32::MAX), x16, x31, x9, x10);
		}
		x34 = 384u32.wrapping_add((x16.wrapping_add(352usize) as *const u64).read_unaligned() as u32);
		x35 = t43;
		x36 = t43;
		x37 = 0u32;
		loop {
			if !(x37 < x22) { break; }
			x38 = x9.wrapping_add(x37);
			x39 = t43;
			let t60 = splat(4294967295u32);
			x40 = t60;
			x41 = t43;
			if (((x38) as u64 + 7) <= u32::MAX as u64 && ((x38) as u64) >= ((x22) as u64)) {
			} else if ((x38) as u64 + 7) < ((x22) as u64) {
				let t61 = splat64(x21 as usize as u64);
				let t62 = iota(x38);
				let t63 = ic5c2c3e00dec9560(l, lid0, splat(u32::MAX), t61, t62);
				x39 = lo(t63);
				x40 = i9e8dcb5503d33112(l, lid0, splat(u32::MAX), x16, x39);
				let t64: R<2>;
				if (4u32) == 4u32 && ((x38.wrapping_mul(4u32).wrapping_add(436u32)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 {
					let t65 = (x15 as *const u8).add((x38.wrapping_mul(4u32).wrapping_add(436u32) as usize) * 1);
					t64 = R(core::array::from_fn(|r| vld1q_u32((t65 as *const u32).add(4 * r))));
				} else {
					let mut t66 = Z2;
					if ((x38.wrapping_mul(4u32).wrapping_add(436u32)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 {
						let t67 = (x15 as *const u8).add((x38.wrapping_mul(4u32).wrapping_add(436u32) as usize) * 1);
						let t68 = (4u32 as usize) * 1;
						t66 = ldj_u32(|j| t67.add(j * t68) as *const u8);
					} else {
						let t69: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x38.wrapping_mul(4u32).wrapping_add(436u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
						t66 = ld_u32(x15 as *const u8, t69, 1);
					}
					t64 = t66;
				}
				x41 = t64;
			} else {
				let t70 = iota(x38);
				let t71 = splat(x22);
				let t72 = clt_r(t70, t71);
				let t73 = live & t72;
				if any(&t73) {
					let t74: R<4>;
					let t75 = bits(&t73);
					if t75.count_ones() <= 2 {
						let mut t76 = [0u32; 16];
						let mut t77 = t75;
						while t77 != 0 {
							let j = t77.trailing_zeros() as usize;
							t77 &= t77 - 1;
							let t78 = i3fb2d955a343f832(l, lid0, splat(u32::MAX), x21, x38.wrapping_add(j as u32));
							let t79: u64 = t78 as u64;
							t76[j] = t79 as u32;
							t76[8 + j] = (t79 >> 32) as u32;
						}
						t74 = regs4(t76);
					} else {
						let t80 = splat64(x21 as usize as u64);
						t74 = ic5c2c3e00dec9560(l, lid0, t73, t80, t70);
					}
					let t81: R<2> = lo(t74);
					x39 = bsl_r(t73, t81, x39);
					let t82: R<2>;
					let t83 = bits(&t73);
					if t83.count_ones() <= 2 {
						let t84 = words2(x39);
						let mut t85 = [0u32; 8];
						let mut t86 = t83;
						while t86 != 0 {
							let j = t86.trailing_zeros() as usize;
							t86 &= t86 - 1;
							let t87 = ie1e7791e88d68590(l, lid0, splat(u32::MAX), x16, t84[j]);
							t85[j] = t87;
						}
						t82 = regs2(t85);
					} else {
						t82 = i9e8dcb5503d33112(l, lid0, t73, x16, x39);
					}
					x40 = bsl_r(t73, t82, x40);
					let t88: R<2>;
					if (4u32) == 4u32 && ((x38.wrapping_mul(4u32).wrapping_add(436u32)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t73) {
						let t89 = (x15 as *const u8).add((x38.wrapping_mul(4u32).wrapping_add(436u32) as usize) * 1);
						t88 = R(core::array::from_fn(|r| vld1q_u32((t89 as *const u32).add(4 * r))));
					} else {
						let mut t90 = Z2;
						if ((x38.wrapping_mul(4u32).wrapping_add(436u32)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t73) {
							let t91 = (x15 as *const u8).add((x38.wrapping_mul(4u32).wrapping_add(436u32) as usize) * 1);
							let t92 = (4u32 as usize) * 1;
							t90 = ldj_u32(|j| t91.add(j * t92) as *const u8);
						} else {
							let t93: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x38.wrapping_mul(4u32).wrapping_add(436u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
							let t94 = ix_on(t73, t93);
							t90 = ld_u32(x15 as *const u8, t94, 1);
						}
						t88 = t90;
					}
					x41 = bsl_r(t73, t88, x41);
				}
			}
			let t95 = ceq_r(x40, t60);
			let t96 = iota(x38);
			let t97 = splat(x22);
			let t98 = clt_r(t96, t97);
			x42 = t98 & t95;
			let mut t99 = Z2;
			let t100 = !x42;
			{
				let t101 = splat(1u32);
				t99 = bsl_r(x42, t101, t99);
			}
			{
				t99 = bsl_r(t100, t43, t99);
			}
			let t102 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), t99, x9, x10, arg8);
			let t103 = iota(0u32);
			x43_0 = ld_u32((t102.as_ptr() as *const u8) as *const u8, t103, 8);
			x43_4 = ld_u32((t102.as_ptr() as *const u8).wrapping_add(4) as *const u8, t103, 8);
			let t104 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), x41, x9, x10, arg8);
			x44_0 = ld_u32((t104.as_ptr() as *const u8) as *const u8, t103, 8);
			x44_4 = ld_u32((t104.as_ptr() as *const u8).wrapping_add(4) as *const u8, t103, 8);
			let t105 = splat(x30);
			let t106 = clt_r(x36, t105);
			let mut t107 = Z2;
			let t108 = !t106;
			{
				let t109 = splat(x30);
				let t110 = t109 - x36;
				let t111 = clt_r(t110, x43_4);
				let mut t112 = Z2;
				let t113 = t106 & t111;
				let t114 = t106 & !t111;
				{
					let t115 = splat(x30);
					let t116 = t115 - x36;
					t112 = bsl_r(t113, t116, t112);
				}
				{
					t112 = bsl_r(t114, x43_4, t112);
				}
				t107 = bsl_r(t106, t112, t107);
			}
			{
				t107 = bsl_r(t108, t43, t107);
			}
			x45 = t107;
			if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
			} else {
				let t117 = iota(x9);
				let t118 = ceq_r(t117, t43);
				let t119 = live & t118;
				{
					x46 = 0u32;
					let mut t120 = t119;
					loop {
						let t121 = splat(x46);
						let t122 = clt_r(t121, x45);
						t120 = t120 & t122;
						if !any(&t120) { break; }
						x47 = (x16.wrapping_add(376usize) as *const u64).read_unaligned() as u32;
						if any(&t120) { (arg8_x7.wrapping_add((1u32.wrapping_add(x46) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x47); }
						if any(&t120) { (x16.wrapping_add(376usize) as *mut u64).write_unaligned((x16.wrapping_add((x47.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned() as u64); }
						let t123 = t120 & live;
						let t124 = x46;
						x46 = x46.wrapping_add(1u32);
					}
				}
			}
			i33c4e8cd5e2c45f5(l, lid0, splat(u32::MAX));
			if (((x38) as u64 + 7) <= u32::MAX as u64 && ((x38) as u64) >= ((x22) as u64)) {
			} else if ((x38) as u64 + 7) < ((x22) as u64) {
				x48 = x36 + x43_0;
				let t125 = cne_r(x40, t60);
				let mut t126 = Z2;
				let t127 = !t125;
				{
					t126 = bsl_r(t125, x40, t126);
				}
				if any(&t127) {
					let t128 = splat(x30);
					let t129 = clt_r(x48, t128);
					let mut t130 = Z2;
					let t131 = t127 & t129;
					let t132 = t127 & !t129;
					if any(&t131) {
						let t133 = splat(1u32);
						let t134 = t133 + x43_0;
						let t135 = ix_on(t131, t134);
						let t136 = arg8_x7 as *const u32;
						let mut t137 = Z2;
						let t138 = words2(t135);
						t137 = ldj_u32(|j| t136.add(t138[j] as usize) as *const u8);
						t130 = bsl_r(t131, t137, t130);
					}
					{
						let t139 = splat(x30);
						let t140 = x48 - t139;
						let t141 = splat(x24);
						let t142 = t140 * t141;
						let t143 = splat(x34);
						let t144 = t143 + t142;
						t130 = bsl_r(t132, t144, t130);
					}
					t126 = bsl_r(t127, t130, t126);
				}
				x49 = t126;
				x50 = x35 + x44_0;
				let t145 = splat(4u32);
				let t146 = x49 + t145;
				let t147 = words2(t146);
				stjf_u32(t43, |j| (x16 as *mut u8).add(t147[j] as usize * 1));
				x51 = 0u32;
				loop {
					if !(x51 < 4u32) { break; }
					let t148 = splat(0u16 as u32);
					let t149 = words2(x49);
					stjf_u16(t148, |j| (x16.wrapping_add(8u64 as usize).wrapping_add((2u32.wrapping_mul(x51) as u64) as usize) as *mut u8).add(t149[j] as usize * 1));
					let t150 = x51;
					x51 = x51.wrapping_add(1u32);
				}
				let t151 = splat(24u32);
				let t152 = x49 + t151;
				let t153 = splat(9u32);
				let t154 = words2(t152);
				stjf_u32(t153, |j| (x16 as *mut u8).add(t154[j] as usize * 1));
				let t155 = splat(28u32);
				let t156 = x49 + t155;
				let t157 = words2(t156);
				stjf_u32(t43, |j| (x16 as *mut u8).add(t157[j] as usize * 1));
				x52 = 0u32;
				loop {
					if !(x52 < 9u32) { break; }
					let t158 = x50 + x41;
					let t159 = i6ea6fdb5a06b95c9(l, lid0, splat(u32::MAX), x15, x22, x23, t158, x52);
					let t160 = i6ea6fdb5a06b95c9(l, lid0, splat(u32::MAX), x15, x22, x23, x50, x52);
					let t161 = t159 - t160;
					let t162 = splat(32u32);
					let t163 = x49 + t162;
					let t164 = splat(4u32.wrapping_mul(x52));
					let t165 = t163 + t164;
					let t166 = words2(t165);
					stjf_u32(t161, |j| (x16 as *mut u8).add(t166[j] as usize * 1));
					let t167 = x52;
					x52 = x52.wrapping_add(1u32);
				}
				let t168 = words2(x49);
				stjf_u32(x39, |j| (x16 as *mut u8).add(t168[j] as usize * 1));
				if any(&x42) {
					i721977ba6ac56a3d(l, lid0, x42, x16, x49);
				}
			} else {
				let t169 = splat(x22);
				let t170 = clt_r(t96, t169);
				let t171 = live & t170;
				if any(&t171) {
					x48 = x36 + x43_0;
					let t172 = cne_r(x40, t60);
					let mut t173 = Z2;
					let t174 = t171 & t172;
					let t175 = t171 & !t172;
					{
						t173 = bsl_r(t174, x40, t173);
					}
					if any(&t175) {
						let t176 = splat(x30);
						let t177 = clt_r(x48, t176);
						let mut t178 = Z2;
						let t179 = t175 & t177;
						let t180 = t175 & !t177;
						if any(&t179) {
							let t181 = splat(1u32);
							let t182 = t181 + x43_0;
							let t183 = ix_on(t179, t182);
							let t184 = arg8_x7 as *const u32;
							let mut t185 = Z2;
							let t186 = words2(t183);
							t185 = ldj_u32(|j| t184.add(t186[j] as usize) as *const u8);
							t178 = bsl_r(t179, t185, t178);
						}
						{
							let t187 = splat(x30);
							let t188 = x48 - t187;
							let t189 = splat(x24);
							let t190 = t188 * t189;
							let t191 = splat(x34);
							let t192 = t191 + t190;
							t178 = bsl_r(t180, t192, t178);
						}
						t173 = bsl_r(t175, t178, t173);
					}
					x49 = t173;
					x50 = x35 + x44_0;
					let t193 = splat(4u32);
					let t194 = x49 + t193;
					let t195 = words2(t194);
					stj_u32(t171, t43, |j| (x16 as *mut u8).add(t195[j] as usize * 1));
					x51 = 0u32;
					loop {
						if !(x51 < 4u32) { break; }
						let t196 = splat(0u16 as u32);
						let t197 = words2(x49);
						stj_u16(t171, t196, |j| (x16.wrapping_add(8u64 as usize).wrapping_add((2u32.wrapping_mul(x51) as u64) as usize) as *mut u8).add(t197[j] as usize * 1));
						let t198 = x51;
						x51 = x51.wrapping_add(1u32);
					}
					let t199 = splat(24u32);
					let t200 = x49 + t199;
					let t201 = splat(9u32);
					let t202 = words2(t200);
					stj_u32(t171, t201, |j| (x16 as *mut u8).add(t202[j] as usize * 1));
					let t203 = splat(28u32);
					let t204 = x49 + t203;
					let t205 = words2(t204);
					stj_u32(t171, t43, |j| (x16 as *mut u8).add(t205[j] as usize * 1));
					x52 = 0u32;
					loop {
						if !(x52 < 9u32) { break; }
						let t206 = x50 + x41;
						let t207: R<2>;
						let t208 = bits(&t171);
						if t208.count_ones() <= 2 {
							let t209 = words2(t206);
							let mut t210 = [0u32; 8];
							let mut t211 = t208;
							while t211 != 0 {
								let j = t211.trailing_zeros() as usize;
								t211 &= t211 - 1;
								let t212 = i44e76e2d2ab8e592(l, lid0, splat(u32::MAX), x15, x22, x23, t209[j], x52);
								t210[j] = t212;
							}
							t207 = regs2(t210);
						} else {
							t207 = i6ea6fdb5a06b95c9(l, lid0, t171, x15, x22, x23, t206, x52);
						}
						let t213: R<2>;
						let t214 = bits(&t171);
						if t214.count_ones() <= 2 {
							let t215 = words2(x50);
							let mut t216 = [0u32; 8];
							let mut t217 = t214;
							while t217 != 0 {
								let j = t217.trailing_zeros() as usize;
								t217 &= t217 - 1;
								let t218 = i44e76e2d2ab8e592(l, lid0, splat(u32::MAX), x15, x22, x23, t215[j], x52);
								t216[j] = t218;
							}
							t213 = regs2(t216);
						} else {
							t213 = i6ea6fdb5a06b95c9(l, lid0, t171, x15, x22, x23, x50, x52);
						}
						let t219 = t207 - t213;
						let t220 = splat(32u32);
						let t221 = x49 + t220;
						let t222 = splat(4u32.wrapping_mul(x52));
						let t223 = t221 + t222;
						let t224 = words2(t223);
						stj_u32(t171, t219, |j| (x16 as *mut u8).add(t224[j] as usize * 1));
						let t225 = x52;
						x52 = x52.wrapping_add(1u32);
					}
					let t226 = words2(x49);
					stj_u32(t171, x39, |j| (x16 as *mut u8).add(t226[j] as usize * 1));
					let t227 = t171 & x42;
					if any(&t227) {
						i721977ba6ac56a3d(l, lid0, t227, x16, x49);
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
			let t228 = iota(x9);
			let t229 = ceq_r(t228, t43);
			let t230 = live & t229;
			{
				if any(&t230) { (x16.wrapping_add(368usize) as *mut u64).write_unaligned((x16.wrapping_add(368usize) as *const u64).read_unaligned().wrapping_add(x25 as u64)); }
				if ((x25) > (x30)) {
					if any(&t230) { (x16.wrapping_add(352usize) as *mut u64).write_unaligned(x34.wrapping_add(x25.wrapping_sub(x30).wrapping_mul(x24)).wrapping_sub(384u32) as u64); }
				}
			}
		}
	} else {
		let t231 = iota(x9);
		let t232 = Z2;
		let t233 = ceq_r(t231, t232);
		let t234 = live & t233;
		if any(&t234) {
			x18 = 0u32;
			let mut t235 = t234;
			loop {
				let t236: R<2>;
				let t237 = bits(&t235);
				let mut t238 = [0u32; 8];
				let mut t239 = t237;
				while t239 != 0 {
					let j = t239.trailing_zeros() as usize;
					t239 &= t239 - 1;
					let t240 = i2f8ba3661375c634(l, lid0, x17);
					t238[j] = t240;
				}
				t236 = regs2(t238);
				let t241 = splat(x18);
				let t242 = clt_r(t241, t236);
				t235 = t235 & t242;
				if !any(&t235) { break; }
				let mut t243 = Z2;
				let t244: R<4>;
				let t245 = bits(&t235);
				let mut t246 = [0u32; 16];
				let mut t247 = t245;
				while t247 != 0 {
					let j = t247.trailing_zeros() as usize;
					t247 &= t247 - 1;
					let t248 = ic7474d6b40a5db1b(l, lid0, x17, x18);
					let t249: u64 = t248 as u64;
					t246[j] = t249 as u32;
					t246[8 + j] = (t249 >> 32) as u32;
				}
				t244 = regs4(t246);
				let t250: R<2> = lo(t244);
				let t251: R<2>;
				let t252 = bits(&t235);
				let t253 = words2(t250);
				let mut t254 = [0u32; 8];
				let mut t255 = t252;
				while t255 != 0 {
					let j = t255.trailing_zeros() as usize;
					t255 &= t255 - 1;
					let t256 = i69825a8425b8a772(l, lid0, splat(u32::MAX), x16, t253[j]);
					t254[j] = t256;
				}
				t251 = regs2(t254);
				x19 = t251;
				let t257 = splat(4294967295u32);
				let t258 = ceq_r(x19, t257);
				let t259 = t235 & t258;
				if any(&t259) {
					t243 = t243 | t259;
				}
				let t260: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t235[r], live[r]), t243[r])));
				if any(&t260) {
					let t261 = words2(x19);
					stj_u32(t260, t257, |j| (x16 as *mut u8).add(t261[j] as usize * 1));
					let t262 = splat(8u32);
					let t263 = x19 + t262;
					let t264 = splat((x16.wrapping_add(376usize) as *const u64).read_unaligned() as u32);
					let t265 = words2(t263);
					stj_u32(t260, t264, |j| (x16 as *mut u8).add(t265[j] as usize * 1));
					let t266 = words2(x19);
					let t267 = bits(&t260);
					if t267 != 0 { let j = 31 - t267.leading_zeros() as usize; (x16.wrapping_add(376usize) as *mut u64).write_unaligned((t266[j] as usize).wrapping_mul(1) as u64); }
				}
				let t268 = t235 & live;
				let t269 = x18;
				x18 = x18.wrapping_add(1u32);
			}
		}
		i33c4e8cd5e2c45f5(l, lid0, live);
		x20 = 0u32;
		't270: loop {
			if !(x20 < 9u32) { break; }
			if (((x15.wrapping_add((((352u32).wrapping_add((4u32).wrapping_mul(x20))) as u64) as usize) as *const u32).read_unaligned()) == (4294967295u32)) {
				return;
			}
			let t271 = x20;
			x20 = x20.wrapping_add(1u32);
		}
		x21 = ib13af61765e5a2b3(l, lid0, live, arg0, arg2);
		x22 = i6416d751ff0676a5(l, lid0, live, x21);
		x23 = i04e8b1d19b388ab6(l, lid0, live, x15, x22);
		x24 = 32u32.wrapping_add(43u32 & (!7u32));
		x25 = 0u32;
		x26 = 0u32;
		loop {
			if !(x26 < x22) { break; }
			x27 = x9.wrapping_add(x26);
			let t272 = iota(x27);
			let t273 = splat(x22);
			let t274 = clt_r(t272, t273);
			let t275 = live & t274;
			let mut t276: R<2> = t274;
			if any(&t275) {
				let t277: R<4>;
				let t278 = bits(&t275);
				if t278.count_ones() <= 2 {
					let mut t279 = [0u32; 16];
					let mut t280 = t278;
					while t280 != 0 {
						let j = t280.trailing_zeros() as usize;
						t280 &= t280 - 1;
						let t281 = i3fb2d955a343f832(l, lid0, splat(u32::MAX), x21, x27.wrapping_add(j as u32));
						let t282: u64 = t281 as u64;
						t279[j] = t282 as u32;
						t279[8 + j] = (t282 >> 32) as u32;
					}
					t277 = regs4(t279);
				} else {
					let t283 = splat64(x21 as usize as u64);
					t277 = ic5c2c3e00dec9560(l, lid0, t275, t283, t272);
				}
				let t284: R<2> = lo(t277);
				let t285: R<2>;
				let t286 = bits(&t275);
				if t286.count_ones() <= 2 {
					let t287 = words2(t284);
					let mut t288 = [0u32; 8];
					let mut t289 = t286;
					while t289 != 0 {
						let j = t289.trailing_zeros() as usize;
						t289 &= t289 - 1;
						let t290 = ie1e7791e88d68590(l, lid0, splat(u32::MAX), x16, t287[j]);
						t288[j] = t290;
					}
					t285 = regs2(t288);
				} else {
					t285 = i9e8dcb5503d33112(l, lid0, t275, x16, t284);
				}
				let t291 = splat(4294967295u32);
				let t292 = ceq_r(t285, t291);
				t276 = bsl_r(t275, t292, t276);
			}
			x28 = t276;
			let mut t293 = Z2;
			let t294 = live & x28;
			let t295 = live & !x28;
			{
				let t296 = splat(1u32);
				t293 = bsl_r(t294, t296, t293);
			}
			{
				t293 = bsl_r(t295, t232, t293);
			}
			let t297 = i095ce40603a4dd25(l, lid0, live, t293, x9, x10, arg8);
			x25 = x25.wrapping_add(t297);
			x26 = x26.wrapping_add(x10);
		}
		let t298 = splat(x25);
		x25 = ie582e0d07ffefe09(l, lid0, live, t298, x9, arg8);
		x29 = t232;
		let t299 = ceq_r(t231, t232);
		let t300 = live & t299;
		{
			let t301: R<2>;
			let t302 = bits(&t300);
			let mut t303 = [0u32; 8];
			let mut t304 = t302;
			while t304 != 0 {
				let j = t304.trailing_zeros() as usize;
				t304 &= t304 - 1;
				let t305 = i1423e850b4f1c39f(l, lid0, x16, x25);
				t303[j] = t305;
			}
			t301 = regs2(t303);
			x29 = bsl_r(t300, t301, x29);
		}
		x30 = ie582e0d07ffefe09(l, lid0, live, x29, x9, arg8);
		x31 = ie8c4148a3aa998d1(l, lid0, live, x16, x25);
		let t306 = if6cfa2182ee8fe25(l, lid0, live, x16);
		let t307: u32;
		if ((x31) != (t306)) {
			t307 = 32u32.wrapping_add(4u32.wrapping_mul(x31));
		} else {
			t307 = 0u32;
		}
		x32 = t307;
		let t308: u64 = 384u64.wrapping_add((x16.wrapping_add(352usize) as *const u64).read_unaligned()).wrapping_add(x32 as u64).wrapping_add((x25.wrapping_sub(x30) as u64).wrapping_mul(x24 as u64));
		x33 = i8e0c80718530827d(l, lid0, live, arg5, 13u32, t308);
		let t309: u32;
		if x33 {
			t309 = 1u32;
		} else {
			t309 = 0u32;
		}
		let t310 = splat(t309);
		let t311 = i2e0b654f51d69200(l, lid0, live, t310, x9, x10, arg8);
		let t312 = splat(t311);
		let t313 = ie582e0d07ffefe09(l, lid0, live, t312, x9, arg8);
		if ((t313) == (0u32)) {
			return;
		}
		if ((x32) != (0u32)) {
			i5628afa93e096e5a(l, lid0, live, x16, x31, x9, x10);
		}
		x34 = 384u32.wrapping_add((x16.wrapping_add(352usize) as *const u64).read_unaligned() as u32);
		x35 = t232;
		x36 = t232;
		x37 = 0u32;
		loop {
			if !(x37 < x22) { break; }
			x38 = x9.wrapping_add(x37);
			x39 = t232;
			let t314 = splat(4294967295u32);
			x40 = t314;
			x41 = t232;
			let t315 = iota(x38);
			let t316 = splat(x22);
			let t317 = clt_r(t315, t316);
			let t318 = live & t317;
			if any(&t318) {
				let t319: R<4>;
				let t320 = bits(&t318);
				if t320.count_ones() <= 2 {
					let mut t321 = [0u32; 16];
					let mut t322 = t320;
					while t322 != 0 {
						let j = t322.trailing_zeros() as usize;
						t322 &= t322 - 1;
						let t323 = i3fb2d955a343f832(l, lid0, splat(u32::MAX), x21, x38.wrapping_add(j as u32));
						let t324: u64 = t323 as u64;
						t321[j] = t324 as u32;
						t321[8 + j] = (t324 >> 32) as u32;
					}
					t319 = regs4(t321);
				} else {
					let t325 = splat64(x21 as usize as u64);
					t319 = ic5c2c3e00dec9560(l, lid0, t318, t325, t315);
				}
				let t326: R<2> = lo(t319);
				x39 = bsl_r(t318, t326, x39);
				let t327: R<2>;
				let t328 = bits(&t318);
				if t328.count_ones() <= 2 {
					let t329 = words2(x39);
					let mut t330 = [0u32; 8];
					let mut t331 = t328;
					while t331 != 0 {
						let j = t331.trailing_zeros() as usize;
						t331 &= t331 - 1;
						let t332 = ie1e7791e88d68590(l, lid0, splat(u32::MAX), x16, t329[j]);
						t330[j] = t332;
					}
					t327 = regs2(t330);
				} else {
					t327 = i9e8dcb5503d33112(l, lid0, t318, x16, x39);
				}
				x40 = bsl_r(t318, t327, x40);
				let t333: R<2>;
				if (4u32) == 4u32 && ((x38.wrapping_mul(4u32).wrapping_add(436u32)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t318) {
					let t334 = (x15 as *const u8).add((x38.wrapping_mul(4u32).wrapping_add(436u32) as usize) * 1);
					t333 = R(core::array::from_fn(|r| vld1q_u32((t334 as *const u32).add(4 * r))));
				} else {
					let mut t335 = Z2;
					if ((x38.wrapping_mul(4u32).wrapping_add(436u32)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t318) {
						let t336 = (x15 as *const u8).add((x38.wrapping_mul(4u32).wrapping_add(436u32) as usize) * 1);
						let t337 = (4u32 as usize) * 1;
						t335 = ldj_u32(|j| t336.add(j * t337) as *const u8);
					} else {
						let t338: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x38.wrapping_mul(4u32).wrapping_add(436u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
						let t339 = ix_on(t318, t338);
						t335 = ld_u32(x15 as *const u8, t339, 1);
					}
					t333 = t335;
				}
				x41 = bsl_r(t318, t333, x41);
			}
			let t340 = ceq_r(x40, t314);
			let t341 = splat(x22);
			let t342 = clt_r(t315, t341);
			x42 = t342 & t340;
			let mut t343 = Z2;
			let t344 = live & x42;
			let t345 = live & !x42;
			{
				let t346 = splat(1u32);
				t343 = bsl_r(t344, t346, t343);
			}
			{
				t343 = bsl_r(t345, t232, t343);
			}
			let t347 = i0f499d605d2cc203(l, lid0, live, t343, x9, x10, arg8);
			let t348 = iota(0u32);
			let t349 = ix_on(live, t348);
			x43_0 = ld_u32((t347.as_ptr() as *const u8) as *const u8, t349, 8);
			let t350 = ix_on(live, t348);
			x43_4 = ld_u32((t347.as_ptr() as *const u8).wrapping_add(4) as *const u8, t350, 8);
			let t351 = i0f499d605d2cc203(l, lid0, live, x41, x9, x10, arg8);
			let t352 = ix_on(live, t348);
			x44_0 = ld_u32((t351.as_ptr() as *const u8) as *const u8, t352, 8);
			let t353 = ix_on(live, t348);
			x44_4 = ld_u32((t351.as_ptr() as *const u8).wrapping_add(4) as *const u8, t353, 8);
			let t354 = splat(x30);
			let t355 = clt_r(x36, t354);
			let mut t356 = Z2;
			let t357 = live & t355;
			let t358 = live & !t355;
			{
				let t359 = splat(x30);
				let t360 = t359 - x36;
				let t361 = clt_r(t360, x43_4);
				let mut t362 = Z2;
				let t363 = t357 & t361;
				let t364 = t357 & !t361;
				{
					let t365 = splat(x30);
					let t366 = t365 - x36;
					t362 = bsl_r(t363, t366, t362);
				}
				{
					t362 = bsl_r(t364, x43_4, t362);
				}
				t356 = bsl_r(t357, t362, t356);
			}
			{
				t356 = bsl_r(t358, t232, t356);
			}
			x45 = t356;
			let t367 = ceq_r(t231, t232);
			let t368 = live & t367;
			{
				x46 = 0u32;
				let mut t369 = t368;
				loop {
					let t370 = splat(x46);
					let t371 = clt_r(t370, x45);
					t369 = t369 & t371;
					if !any(&t369) { break; }
					x47 = (x16.wrapping_add(376usize) as *const u64).read_unaligned() as u32;
					if any(&t369) { (arg8_x7.wrapping_add((1u32.wrapping_add(x46) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x47); }
					if any(&t369) { (x16.wrapping_add(376usize) as *mut u64).write_unaligned((x16.wrapping_add((x47.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned() as u64); }
					let t372 = t369 & live;
					let t373 = x46;
					x46 = x46.wrapping_add(1u32);
				}
			}
			i33c4e8cd5e2c45f5(l, lid0, live);
			let t374 = splat(x22);
			let t375 = clt_r(t315, t374);
			let t376 = live & t375;
			if any(&t376) {
				x48 = x36 + x43_0;
				let t377 = cne_r(x40, t314);
				let mut t378 = Z2;
				let t379 = t376 & t377;
				let t380 = t376 & !t377;
				{
					t378 = bsl_r(t379, x40, t378);
				}
				if any(&t380) {
					let t381 = splat(x30);
					let t382 = clt_r(x48, t381);
					let mut t383 = Z2;
					let t384 = t380 & t382;
					let t385 = t380 & !t382;
					if any(&t384) {
						let t386 = splat(1u32);
						let t387 = t386 + x43_0;
						let t388 = ix_on(t384, t387);
						let t389 = arg8_x7 as *const u32;
						let mut t390 = Z2;
						let t391 = words2(t388);
						t390 = ldj_u32(|j| t389.add(t391[j] as usize) as *const u8);
						t383 = bsl_r(t384, t390, t383);
					}
					{
						let t392 = splat(x30);
						let t393 = x48 - t392;
						let t394 = splat(x24);
						let t395 = t393 * t394;
						let t396 = splat(x34);
						let t397 = t396 + t395;
						t383 = bsl_r(t385, t397, t383);
					}
					t378 = bsl_r(t380, t383, t378);
				}
				x49 = t378;
				x50 = x35 + x44_0;
				let t398 = splat(4u32);
				let t399 = x49 + t398;
				let t400 = words2(t399);
				stj_u32(t376, t232, |j| (x16 as *mut u8).add(t400[j] as usize * 1));
				x51 = 0u32;
				loop {
					if !(x51 < 4u32) { break; }
					let t401 = splat(0u16 as u32);
					let t402 = words2(x49);
					stj_u16(t376, t401, |j| (x16.wrapping_add(8u64 as usize).wrapping_add((2u32.wrapping_mul(x51) as u64) as usize) as *mut u8).add(t402[j] as usize * 1));
					let t403 = x51;
					x51 = x51.wrapping_add(1u32);
				}
				let t404 = splat(24u32);
				let t405 = x49 + t404;
				let t406 = splat(9u32);
				let t407 = words2(t405);
				stj_u32(t376, t406, |j| (x16 as *mut u8).add(t407[j] as usize * 1));
				let t408 = splat(28u32);
				let t409 = x49 + t408;
				let t410 = words2(t409);
				stj_u32(t376, t232, |j| (x16 as *mut u8).add(t410[j] as usize * 1));
				x52 = 0u32;
				loop {
					if !(x52 < 9u32) { break; }
					let t411 = x50 + x41;
					let t412: R<2>;
					let t413 = bits(&t376);
					if t413.count_ones() <= 2 {
						let t414 = words2(t411);
						let mut t415 = [0u32; 8];
						let mut t416 = t413;
						while t416 != 0 {
							let j = t416.trailing_zeros() as usize;
							t416 &= t416 - 1;
							let t417 = i44e76e2d2ab8e592(l, lid0, splat(u32::MAX), x15, x22, x23, t414[j], x52);
							t415[j] = t417;
						}
						t412 = regs2(t415);
					} else {
						t412 = i6ea6fdb5a06b95c9(l, lid0, t376, x15, x22, x23, t411, x52);
					}
					let t418: R<2>;
					let t419 = bits(&t376);
					if t419.count_ones() <= 2 {
						let t420 = words2(x50);
						let mut t421 = [0u32; 8];
						let mut t422 = t419;
						while t422 != 0 {
							let j = t422.trailing_zeros() as usize;
							t422 &= t422 - 1;
							let t423 = i44e76e2d2ab8e592(l, lid0, splat(u32::MAX), x15, x22, x23, t420[j], x52);
							t421[j] = t423;
						}
						t418 = regs2(t421);
					} else {
						t418 = i6ea6fdb5a06b95c9(l, lid0, t376, x15, x22, x23, x50, x52);
					}
					let t424 = t412 - t418;
					let t425 = splat(32u32);
					let t426 = x49 + t425;
					let t427 = splat(4u32.wrapping_mul(x52));
					let t428 = t426 + t427;
					let t429 = words2(t428);
					stj_u32(t376, t424, |j| (x16 as *mut u8).add(t429[j] as usize * 1));
					let t430 = x52;
					x52 = x52.wrapping_add(1u32);
				}
				let t431 = words2(x49);
				stj_u32(t376, x39, |j| (x16 as *mut u8).add(t431[j] as usize * 1));
				let t432 = t376 & x42;
				if any(&t432) {
					i721977ba6ac56a3d(l, lid0, t432, x16, x49);
				}
			}
			x36 = x36 + x43_4;
			x35 = x35 + x44_4;
			i33c4e8cd5e2c45f5(l, lid0, live);
			x37 = x37.wrapping_add(x10);
		}
		let t433 = ceq_r(t231, t232);
		let t434 = live & t433;
		{
			if any(&t434) { (x16.wrapping_add(368usize) as *mut u64).write_unaligned((x16.wrapping_add(368usize) as *const u64).read_unaligned().wrapping_add(x25 as u64)); }
			if ((x25) > (x30)) {
				if any(&t434) { (x16.wrapping_add(352usize) as *mut u64).write_unaligned(x34.wrapping_add(x25.wrapping_sub(x30).wrapping_mul(x24)).wrapping_sub(384u32) as u64); }
			}
		}
	}
}

/// `ic_run_start`.
pub(super) unsafe fn id3dcf45f96c227e1(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(12u64);
	x2 = lda_u32(t0, live);
	let t1 = x0 + splat64(16u64);
	let t2 = lda_u32(t1, live);
	let t3 = cge_r(x1, t2);
	let mut t4 = Z2;
	let t5 = live & t3;
	let t6 = live & !t3;
	if any(&t5) {
		let t7: R<2>;
		let t8 = bits(&t5);
		if t8.count_ones() <= 2 {
			let t9 = words4(x0);
			let mut t10 = [0u32; 8];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i3f7528a7f65c4592(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8);
				t10[j] = t12;
			}
			t7 = regs2(t10);
		} else {
			t7 = ia91eaf7b013fae08(l, lid0, t5, x0);
		}
		t4 = bsl_r(t5, t7, t4);
	}
	if any(&t6) {
		let t13: R<4>;
		let t14 = bits(&t6);
		if t14.count_ones() <= 2 {
			let t15 = words4(x0);
			let mut t16 = [0u32; 16];
			let mut t17 = t14;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = i29b115a976c7bf8e(l, lid0, splat(u32::MAX), ((t15[8 + j] as u64) << 32 | t15[j] as u64) as usize as *const u8);
				let t19: u64 = t18 as usize as u64;
				t16[j] = t19 as u32;
				t16[8 + j] = (t19 >> 32) as u32;
			}
			t13 = regs4(t16);
		} else {
			t13 = i33587c85458ef7c7(l, lid0, t6, x0);
		}
		let t20: R<2> = lo(x1);
		let t21: R<2> = lo(x2);
		let t22 = cat_w(t20, Z2) * cat_w(t21, Z2);
		let t23: R<4>;
		let t24 = bits(&t6);
		if t24.count_ones() <= 2 {
			let t25 = words2(x2);
			let mut t26 = [0u32; 16];
			let mut t27 = t24;
			while t27 != 0 {
				let j = t27.trailing_zeros() as usize;
				t27 &= t27 - 1;
				let t28 = i7f6e73bf88b6e7ad(l, lid0, splat(u32::MAX), t25[j]);
				let t29: u64 = t28;
				t26[j] = t29 as u32;
				t26[8 + j] = (t29 >> 32) as u32;
			}
			t23 = regs4(t26);
		} else {
			t23 = i8f3062660cf2841b(l, lid0, t6, x2);
		}
		let t30: R<4>;
		let t31 = bits(&t6);
		if t31.count_ones() <= 2 {
			let t32 = words4(t13);
			let t33 = words4(t22);
			let t34 = words4(t23);
			let mut t35 = [0u32; 16];
			let mut t36 = t31;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				let t37 = i2227fffacd1c5c72(l, lid0, splat(u32::MAX), ((t32[8 + j] as u64) << 32 | t32[j] as u64) as usize as *const u8, (t33[8 + j] as u64) << 32 | t33[j] as u64, (t34[8 + j] as u64) << 32 | t34[j] as u64);
				let t38: u64 = t37;
				t35[j] = t38 as u32;
				t35[8 + j] = (t38 >> 32) as u32;
			}
			t30 = regs4(t35);
		} else {
			t30 = if686c342a652ee2a(l, lid0, t6, t13, t22, t23);
		}
		let t39: R<2> = lo(t30);
		t4 = bsl_r(t6, t39, t4);
	}
	res = t4;
	return res;
}

/// `wv_level`.
pub(super) unsafe fn id403b3a9f7d6f9dc(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3b: *const u8, x3i: u32, x4: *const u8, x5: u32) -> R<4> {
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x6, mut x7, mut x11, mut x12, mut x13, mut x14] = [Z2; 6];
	let [mut x9, mut x15, mut x16] = [Z4; 3];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat64(x4 as usize as u64);
	let t1 = iota(x5);
	let t2 = Z2;
	let t3 = i3440cf059c1b5924(l, lid0, live, t0, t1, t2);
	let t4 = ix_on(live, t3);
	x6 = ld_u32(x4 as *const u8, t4, 1);
	let t5 = splat64(x1 as usize as u64);
	let t6 = i3235ebf0dfd9f4aa(l, lid0, live, t5, x6);
	let t7 = splat(24u32);
	let t8 = t6 + t7;
	let t9 = ix_on(live, t8);
	x7 = ld_u32(x1 as *const u8, t9, 1);
	let t10 = splat64(x2 as usize as u64);
	let t11 = ic2cecc68645f5f82(l, lid0, live, arg0, x1, t10, x4, t1, x3b, x3i);
	x9 = splat64(0i64 as u64);
	x10 = 0u32;
	let mut t12 = live;
	let mut t13 = Z2;
	loop {
		let t14 = splat(x10);
		let t15 = clt_r(t14, x7);
		t12 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t12[r], t13[r]), t15[r])));
		if !any(&t12) { break; }
		let mut t16 = Z2;
		let t17: R<2>;
		let t18 = bits(&t12);
		if t18.count_ones() <= 2 {
			let t19 = words2(x6);
			let mut t20 = [0u32; 8];
			let mut t21 = t18;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = ice037572c33bfb1c(l, lid0, splat(u32::MAX), x1, t19[j], x10);
				t20[j] = t22;
			}
			t17 = regs2(t20);
		} else {
			let t23 = splat64(x1 as usize as u64);
			let t24 = splat(x10);
			t17 = i72803df6c5acb82f(l, lid0, t12, t23, x6, t24);
		}
		x11 = t17;
		let t25: R<2>;
		let t26 = bits(&t12);
		if t26.count_ones() <= 2 {
			let t27 = words2(x11);
			let mut t28 = [0u32; 8];
			let mut t29 = t26;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = if0a5a4c89b79c623(l, lid0, splat(u32::MAX), x1, t27[j]);
				t28[j] = t30;
			}
			t25 = regs2(t28);
		} else {
			let t31 = splat64(x1 as usize as u64);
			t25 = i57573a10148c7564(l, lid0, t12, t31, x11);
		}
		let t32: R<2>;
		let t33 = bits(&t12);
		if t33.count_ones() <= 2 {
			let t34 = words2(t25);
			let mut t35 = [0u32; 8];
			let mut t36 = t33;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				let t37 = i3abc32d4dd4c7f9e(l, lid0, splat(u32::MAX), t34[j]);
				t35[j] = if t37 { u32::MAX } else { 0 };
			}
			t32 = regs2(t35);
		} else {
			t32 = i9bf1d2051ef4eca5(l, lid0, t12, t25);
		}
		let t38 = t12 & t32;
		if any(&t38) {
			t13 = t13 | t38;
		}
		let t39: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t12[r], live[r]), t13[r]), t16[r])));
		if any(&t39) {
			let t40: R<2>;
			let t41 = bits(&t39);
			if t41.count_ones() <= 2 {
				let t42 = words2(x11);
				let mut t43 = [0u32; 8];
				let mut t44 = t41;
				while t44 != 0 {
					let j = t44.trailing_zeros() as usize;
					t44 &= t44 - 1;
					let t45 = ia8c1ceacce0f0c69(l, lid0, splat(u32::MAX), x1, t42[j]);
					t43[j] = t45;
				}
				t40 = regs2(t43);
			} else {
				let t46 = splat64(x1 as usize as u64);
				t40 = ic0feac778f5355a9(l, lid0, t39, t46, x11);
			}
			let t47 = splat(4294967295u32);
			let t48 = ceq_r(t40, t47);
			let t49 = t39 & !t48;
			let mut t50: R<2> = t48;
			if any(&t49) {
				let t51: R<2>;
				let t52 = bits(&t49);
				if t52.count_ones() <= 2 {
					let t53 = words2(x11);
					let mut t54 = [0u32; 8];
					let mut t55 = t52;
					while t55 != 0 {
						let j = t55.trailing_zeros() as usize;
						t55 &= t55 - 1;
						let t56 = ifb066e14d7cc12e7(l, lid0, splat(u32::MAX), x1, t53[j]);
						t54[j] = t56;
					}
					t51 = regs2(t54);
				} else {
					let t57 = splat64(x1 as usize as u64);
					t51 = i64766a7a4af7cd88(l, lid0, t49, t57, x11);
				}
				let t58 = splat(255u32);
				let t59 = cne_r(t51, t58);
				t50 = bsl_r(t49, t59, t50);
			}
			let t60 = t39 & !t50;
			let mut t61: R<2> = t50;
			if any(&t60) {
				let t62: R<2>;
				let t63 = bits(&t60);
				if t63.count_ones() <= 2 {
					let t64 = words2(x11);
					let mut t65 = [0u32; 8];
					let mut t66 = t63;
					while t66 != 0 {
						let j = t66.trailing_zeros() as usize;
						t66 &= t66 - 1;
						let t67 = if0a5a4c89b79c623(l, lid0, splat(u32::MAX), x1, t64[j]);
						t65[j] = t67;
					}
					t62 = regs2(t65);
				} else {
					let t68 = splat64(x1 as usize as u64);
					t62 = i57573a10148c7564(l, lid0, t60, t68, x11);
				}
				let t69 = splat(7u32);
				let t70 = ceq_r(t62, t69);
				t61 = bsl_r(t60, t70, t61);
			}
			let t71 = t39 & t61;
			if any(&t71) {
				t16 = t16 | t71;
			}
			let t72: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t39[r], live[r]), t13[r]), t16[r])));
			if any(&t72) {
				let t73: R<2>;
				let t74 = bits(&t72);
				if t74.count_ones() <= 2 {
					let t75 = words2(x11);
					let mut t76 = [0u32; 8];
					let mut t77 = t74;
					while t77 != 0 {
						let j = t77.trailing_zeros() as usize;
						t77 &= t77 - 1;
						let t78 = i363b06b5ed58c25c(l, lid0, splat(u32::MAX), x1, t75[j]);
						t76[j] = t78;
					}
					t73 = regs2(t76);
				} else {
					let t79 = splat64(x1 as usize as u64);
					t73 = id903ea0259d66032(l, lid0, t72, t79, x11);
				}
				let t80: R<2>;
				let t81 = bits(&t72);
				if t81.count_ones() <= 2 {
					let t82 = words2(t73);
					let mut t83 = [0u32; 8];
					let mut t84 = t81;
					while t84 != 0 {
						let j = t84.trailing_zeros() as usize;
						t84 &= t84 - 1;
						let t85 = i2b9699e1792e407b(l, lid0, splat(u32::MAX), x2, t82[j]);
						t83[j] = vgetq_lane_u32::<0>(t85[0]);
					}
					t80 = regs2(t83);
				} else {
					let t86 = splat64(x2 as usize as u64);
					t80 = i1a46d011370c78c3(l, lid0, t72, t86, t73);
				}
				x12 = t80;
				let t87 = ceq_r(x12, t47);
				let t88 = t72 & !t87;
				let mut t89: R<2> = t87;
				if any(&t88) {
					let t90: R<2>;
					let t91 = bits(&t88);
					if t91.count_ones() <= 2 {
						let t92 = words2(x12);
						let mut t93 = [0u32; 8];
						let mut t94 = t91;
						while t94 != 0 {
							let j = t94.trailing_zeros() as usize;
							t94 &= t94 - 1;
							let t95 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x2, t92[j], 4u32);
							t93[j] = t95;
						}
						t90 = regs2(t93);
					} else {
						let t96 = splat64(x2 as usize as u64);
						t90 = iac98e9ce7091c25a(l, lid0, t88, t96, x12, 4u32);
					}
					let t97 = ceq_r(t90, t47);
					t89 = bsl_r(t88, t97, t89);
				}
				let t98 = t72 & !t89;
				let mut t99: R<2> = t89;
				if any(&t98) {
					let t100: R<2>;
					let t101 = bits(&t98);
					if t101.count_ones() <= 2 {
						let t102 = words2(x12);
						let mut t103 = [0u32; 8];
						let mut t104 = t101;
						while t104 != 0 {
							let j = t104.trailing_zeros() as usize;
							t104 &= t104 - 1;
							let t105 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x2, t102[j], 4u32);
							t103[j] = t105;
						}
						t100 = regs2(t103);
					} else {
						let t106 = splat64(x2 as usize as u64);
						t100 = iac98e9ce7091c25a(l, lid0, t98, t106, x12, 4u32);
					}
					let t107: R<2>;
					let t108 = bits(&t98);
					if t108.count_ones() <= 2 {
						let t109 = words2(t100);
						let mut t110 = [0u32; 8];
						let mut t111 = t108;
						while t111 != 0 {
							let j = t111.trailing_zeros() as usize;
							t111 &= t111 - 1;
							let t112 = icc4d9245d95b658a(l, lid0, splat(u32::MAX), x2, t109[j]);
							t110[j] = if t112 { u32::MAX } else { 0 };
						}
						t107 = regs2(t110);
					} else {
						let t113 = splat64(x2 as usize as u64);
						t107 = i8012ae76150c141c(l, lid0, t98, t113, t100);
					}
					let t114 = !t107;
					t99 = bsl_r(t98, t114, t99);
				}
				let t115 = t72 & t99;
				if any(&t115) {
					t16 = t16 | t115;
				}
				let t116: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t72[r], live[r]), t13[r]), t16[r])));
				if any(&t116) {
					let t117: R<2>;
					let t118 = bits(&t116);
					if t118.count_ones() <= 2 {
						let t119 = words2(x11);
						let mut t120 = [0u32; 8];
						let mut t121 = t118;
						while t121 != 0 {
							let j = t121.trailing_zeros() as usize;
							t121 &= t121 - 1;
							let t122 = ia8c1ceacce0f0c69(l, lid0, splat(u32::MAX), x1, t119[j]);
							t120[j] = t122;
						}
						t117 = regs2(t120);
					} else {
						let t123 = splat64(x1 as usize as u64);
						t117 = ic0feac778f5355a9(l, lid0, t116, t123, x11);
					}
					let t124 = splat(4u32);
					let t125 = t124 + t117;
					let t126: R<2>;
					let t127 = bits(&t116);
					if t127.count_ones() <= 2 {
						let t128 = words2(t125);
						let mut t129 = [0u32; 8];
						let mut t130 = t127;
						while t130 != 0 {
							let j = t130.trailing_zeros() as usize;
							t130 &= t130 - 1;
							let t131 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x4, x5.wrapping_add(j as u32), t128[j]);
							t129[j] = t131;
						}
						t126 = regs2(t129);
					} else {
						let t132 = splat64(x4 as usize as u64);
						t126 = i3440cf059c1b5924(l, lid0, t116, t132, t1, t125);
					}
					let t133 = ix_on(t116, t126);
					x13 = ld_u32(x4 as *const u8, t133, 1);
					let t134: R<2>;
					let t135 = bits(&t116);
					if t135.count_ones() <= 2 {
						let t136 = words2(x11);
						let mut t137 = [0u32; 8];
						let mut t138 = t135;
						while t138 != 0 {
							let j = t138.trailing_zeros() as usize;
							t138 &= t138 - 1;
							let t139 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), x1, t136[j]);
							t137[j] = t139;
						}
						t134 = regs2(t137);
					} else {
						let t140 = splat64(x1 as usize as u64);
						t134 = i781c451ddbdf025e(l, lid0, t116, t140, x11);
					}
					let t141 = splat(2u32);
					let t142 = ceq_r(t134, t141);
					let mut t143 = Z2;
					let t144 = t116 & t142;
					let t145 = t116 & !t142;
					if any(&t144) {
						let t146: R<2>;
						let t147 = bits(&t144);
						if t147.count_ones() <= 2 {
							let t148 = words2(x12);
							let mut t149 = [0u32; 8];
							let mut t150 = t147;
							while t150 != 0 {
								let j = t150.trailing_zeros() as usize;
								t150 &= t150 - 1;
								let t151 = i32782b651db07a7e(l, lid0, splat(u32::MAX), x2, (x3b as *const u8).wrapping_add((x3i.wrapping_add(j as u32) as usize).wrapping_mul(56)), t148[j]);
								t149[j] = t151;
							}
							t146 = regs2(t149);
						} else {
							let t152 = splat64(x2 as usize as u64);
							t146 = i7c39eae2be8cedfd(l, lid0, t144, t152, x3b, x3i, x12);
						}
						t143 = bsl_r(t144, t146, t143);
					}
					{
						t143 = bsl_r(t145, t47, t143);
					}
					x14 = t143;
					let t153 = ceq_r(x14, t47);
					let t154 = splat(2147483648u32);
					let t155 = x13 & t154;
					let t156 = cne_r(t155, t2);
					let t157 = t153 & t156;
					let t158 = t116 & t157;
					let mut t159: R<2> = t157;
					if any(&t158) {
						let t160: R<2>;
						let t161 = bits(&t158);
						if t161.count_ones() <= 2 {
							let t162 = words2(x12);
							let mut t163 = [0u32; 8];
							let mut t164 = t161;
							while t164 != 0 {
								let j = t164.trailing_zeros() as usize;
								t164 &= t164 - 1;
								let t165 = i71722801c4105559(l, lid0, splat(u32::MAX), x2, (x3b as *const u8).wrapping_add((x3i.wrapping_add(j as u32) as usize).wrapping_mul(56)), t162[j]);
								t163[j] = t165;
							}
							t160 = regs2(t163);
						} else {
							let t166 = splat64(x2 as usize as u64);
							t160 = i4d9554465195c778(l, lid0, t158, t166, x3b, x3i, x12);
						}
						let t167 = cne_r(t160, t47);
						t159 = bsl_r(t158, t167, t159);
					}
					let t168 = t116 & t159;
					if any(&t168) {
						let t169: R<2>;
						let t170 = bits(&t168);
						if t170.count_ones() <= 2 {
							let t171 = words2(x12);
							let mut t172 = [0u32; 8];
							let mut t173 = t170;
							while t173 != 0 {
								let j = t173.trailing_zeros() as usize;
								t173 &= t173 - 1;
								let t174 = i71722801c4105559(l, lid0, splat(u32::MAX), x2, (x3b as *const u8).wrapping_add((x3i.wrapping_add(j as u32) as usize).wrapping_mul(56)), t171[j]);
								t172[j] = t174;
							}
							t169 = regs2(t172);
						} else {
							let t175 = splat64(x2 as usize as u64);
							t169 = i4d9554465195c778(l, lid0, t168, t175, x3b, x3i, x12);
						}
						let t176: R<2>;
						let t177 = bits(&t168);
						if t177.count_ones() <= 2 {
							let t178 = words2(x12);
							let mut t179 = [0u32; 8];
							let mut t180 = t177;
							while t180 != 0 {
								let j = t180.trailing_zeros() as usize;
								t180 &= t180 - 1;
								let t181 = i71722801c4105559(l, lid0, splat(u32::MAX), x2, (x3b as *const u8).wrapping_add((x3i.wrapping_add(j as u32) as usize).wrapping_mul(56)), t178[j]);
								t179[j] = t181;
							}
							t176 = regs2(t179);
						} else {
							let t182 = splat64(x2 as usize as u64);
							t176 = i4d9554465195c778(l, lid0, t168, t182, x3b, x3i, x12);
						}
						let t183: R<4>;
						let t184 = bits(&t168);
						if t184.count_ones() <= 2 {
							let t185 = words2(t176);
							let mut t186 = [0u32; 16];
							let mut t187 = t184;
							while t187 != 0 {
								let j = t187.trailing_zeros() as usize;
								t187 &= t187 - 1;
								let t188 = iec06a9e3618a3b3a(l, lid0, splat(u32::MAX), arg0, (x3b as *const u8).wrapping_add((x3i.wrapping_add(j as u32) as usize).wrapping_mul(56)), t185[j]);
								let t189: u64 = t188 as usize as u64;
								t186[j] = t189 as u32;
								t186[8 + j] = (t189 >> 32) as u32;
							}
							t183 = regs4(t186);
						} else {
							let t190 = splat64(arg0 as usize as u64);
							t183 = if598d890363ca533(l, lid0, t168, t190, x3b, x3i, t176);
						}
						let t191: R<2>;
						let t192 = bits(&t168);
						if t192.count_ones() <= 2 {
							let t193 = words4(t183);
							let mut t194 = [0u32; 8];
							let mut t195 = t192;
							while t195 != 0 {
								let j = t195.trailing_zeros() as usize;
								t195 &= t195 - 1;
								let t196 = i41f7a573c6422e95(l, lid0, splat(u32::MAX), ((t193[8 + j] as u64) << 32 | t193[j] as u64) as usize as *const u8);
								t194[j] = t196;
							}
							t191 = regs2(t194);
						} else {
							t191 = i61236e0dd72aa90f(l, lid0, t168, t183);
						}
						let t197 = splat(1u32);
						let t198 = t191 - t197;
						let t199: R<4>;
						let t200 = bits(&t168);
						if t200.count_ones() <= 2 {
							let t201 = words2(t169);
							let t202 = words2(x13);
							let t203 = words2(t198);
							let mut t204 = [0u32; 16];
							let mut t205 = t200;
							while t205 != 0 {
								let j = t205.trailing_zeros() as usize;
								t205 &= t205 - 1;
								let t206 = i7e4fbc0894b0a7a0(l, lid0, splat(u32::MAX), arg0, (x3b as *const u8).wrapping_add((x3i.wrapping_add(j as u32) as usize).wrapping_mul(56)), t201[j], t202[j], t203[j]);
								let t207: u64 = t206 as u64;
								t204[j] = t207 as u32;
								t204[8 + j] = (t207 >> 32) as u32;
							}
							t199 = regs4(t204);
						} else {
							let t208 = splat64(arg0 as usize as u64);
							t199 = i5263852c5b9c8a75(l, lid0, t168, t208, x3b, x3i, t169, x13, t198);
						}
						x15 = bsl_w(t168, t199, x15);
					}
					let t209 = t116 & !t159;
					if any(&t209) {
						let t210 = cne_r(x14, t47);
						let t211 = t209 & t210;
						if any(&t211) {
							let t212: R<4>;
							let t213 = bits(&t211);
							if t213.count_ones() <= 2 {
								let t214 = words2(x14);
								let mut t215 = [0u32; 16];
								let mut t216 = t213;
								while t216 != 0 {
									let j = t216.trailing_zeros() as usize;
									t216 &= t216 - 1;
									let t217 = iec06a9e3618a3b3a(l, lid0, splat(u32::MAX), arg0, (x3b as *const u8).wrapping_add((x3i.wrapping_add(j as u32) as usize).wrapping_mul(56)), t214[j]);
									let t218: u64 = t217 as usize as u64;
									t215[j] = t218 as u32;
									t215[8 + j] = (t218 >> 32) as u32;
								}
								t212 = regs4(t215);
							} else {
								let t219 = splat64(arg0 as usize as u64);
								t212 = if598d890363ca533(l, lid0, t211, t219, x3b, x3i, x14);
							}
							x16 = t212;
							let t220 = addrs_w(x16, t211);
							let t221: R<2>;
							let t222 = bits(&t211);
							if t222.count_ones() <= 2 {
								let t223 = words4(x16);
								let mut t224 = [0u32; 8];
								let mut t225 = t222;
								while t225 != 0 {
									let j = t225.trailing_zeros() as usize;
									t225 &= t225 - 1;
									let t226 = i41f7a573c6422e95(l, lid0, splat(u32::MAX), ((t223[8 + j] as u64) << 32 | t223[j] as u64) as usize as *const u8);
									t224[j] = t226;
								}
								t221 = regs2(t224);
							} else {
								t221 = i61236e0dd72aa90f(l, lid0, t211, x16);
							}
							let t227 = splat(1u32);
							let t228 = t221 - t227;
							let t229: R<4>;
							let t230 = bits(&t211);
							if t230.count_ones() <= 2 {
								let t231 = words4(x16);
								let t232 = words2(x13);
								let t233 = words2(t228);
								let mut t234 = [0u32; 16];
								let mut t235 = t230;
								while t235 != 0 {
									let j = t235.trailing_zeros() as usize;
									t235 &= t235 - 1;
									let t236 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t231[8 + j] as u64) << 32 | t231[j] as u64) as usize as *const u8, t232[j], t233[j]);
									let t237: u64 = t236 as u64;
									t234[j] = t237 as u32;
									t234[8 + j] = (t237 >> 32) as u32;
								}
								t229 = regs4(t234);
							} else {
								t229 = i1c5ec8f209decd30(l, lid0, t211, x16, x13, t228);
							}
							x15 = bsl_w(t211, t229, x15);
						}
						let t238 = t209 & !t210;
						if any(&t238) {
							let t239: R<2>;
							let t240 = bits(&t238);
							if t240.count_ones() <= 2 {
								let t241 = words2(x11);
								let mut t242 = [0u32; 8];
								let mut t243 = t240;
								while t243 != 0 {
									let j = t243.trailing_zeros() as usize;
									t243 &= t243 - 1;
									let t244 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), x1, t241[j]);
									t242[j] = t244;
								}
								t239 = regs2(t242);
							} else {
								let t245 = splat64(x1 as usize as u64);
								t239 = i781c451ddbdf025e(l, lid0, t238, t245, x11);
							}
							let t246: R<2>;
							let t247 = bits(&t238);
							if t247.count_ones() <= 2 {
								let mut t248 = [0u32; 8];
								let mut t249 = t247;
								while t249 != 0 {
									let j = t249.trailing_zeros() as usize;
									t249 &= t249 - 1;
									let t250 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x4, x5.wrapping_add(j as u32), 2u32);
									t248[j] = t250;
								}
								t246 = regs2(t248);
							} else {
								let t251 = splat64(x4 as usize as u64);
								t246 = i3440cf059c1b5924(l, lid0, t238, t251, t1, t141);
							}
							let t252 = ix_on(t238, t246);
							let t253 = ld_u32(x4 as *const u8, t252, 1);
							let t254: R<2>;
							let t255 = bits(&t238);
							if t255.count_ones() <= 2 {
								let t256 = words2(x12);
								let t257 = words2(t239);
								let t258 = words2(t253);
								let mut t259 = [0u32; 8];
								let mut t260 = t255;
								while t260 != 0 {
									let j = t260.trailing_zeros() as usize;
									t260 &= t260 - 1;
									let t261: *const u8 = ((t11.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(120));
									let t262 = i93b0ad20c28ad0e4(l, lid0, splat(u32::MAX), t261, t256[j], t257[j], t258[j] as i32);
									t259[j] = t262;
								}
								t254 = regs2(t259);
							} else {
								t254 = i48d43dbb69230dc9(l, lid0, t238, t11.as_ptr() as *const u8, 0u32, x12, t239, t253);
							}
							let t263: R<2>;
							let t264 = bits(&t238);
							if t264.count_ones() <= 2 {
								let t265 = words2(x12);
								let mut t266 = [0u32; 8];
								let mut t267 = t264;
								while t267 != 0 {
									let j = t267.trailing_zeros() as usize;
									t267 &= t267 - 1;
									let t268 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x2, t265[j], 1u32);
									t266[j] = t268;
								}
								t263 = regs2(t266);
							} else {
								let t269 = splat64(x2 as usize as u64);
								t263 = iac98e9ce7091c25a(l, lid0, t238, t269, x12, 1u32);
							}
							let t270 = splat(1u32);
							let t271 = t263 - t270;
							let t272 = splat64(arg0 as usize as u64);
							let t273 = i6fd4fd02b9903dc0(l, lid0, t238, t272, t254, x13, t271);
							x15 = bsl_w(t238, t273, x15);
						}
					}
					let t274 = lt64s(x9, x15);
					let t275 = t116 & t274;
					{
						x9 = bsl_w(t275, x15, x9);
					}
				}
			}
		}
		let t276: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t12[r], live[r]), t13[r])));
		let t277 = x10;
		x10 = x10.wrapping_add(1u32);
	}
	res = x9 + splat64(1i64 as u64);
	return res;
}

/// `clif_f16_start`.
pub(super) unsafe fn id421588afdbe737e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = ia179677e1ebaf64a(l, lid0, live, x0, x1, x2);
	let t1 = x1 + splat64((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t2 = lda_u32(t1, live);
	res = if09668606600aa7b(l, lid0, live, t0, t2);
	return res;
}

/// `r64`.
#[inline]
pub(super) unsafe fn id485d043f084d5f2(l: &Launch, lid0: u32, k: R<2>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = x0.wrapping_add(63u32) & (!63u32);
	return res;
}

/// `chains_names_inner`.
pub(super) unsafe fn id493b2e31ef24578(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
	let mut x17: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x23: u32 = 0;
	let [mut x16, mut x18, mut x22] = [Z2; 3];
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
		x12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t11 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t12 = ifcad5b58eb78c146(l, lid0, live, t11);
		x14 = 0u32;
		loop {
			if !(x14 < 31u32) { break; }
			let t13 = i5f254c85d9d175fc(l, lid0, live, x12);
			let t14 = ib316ba7b47acd3cf(l, lid0, live, x12, t13.wrapping_sub(31u32).wrapping_add(x14));
			let t15 = ica59fc5153e68e59(l, lid0, live, t14.as_ptr());
			x16 = i6e66bea2ffb3a525(l, lid0, live, t12.as_ptr(), t14.as_ptr(), t15);
			let t16 = splat(4294967295u32);
			let t17 = ceq_r(x16, t16);
			let mut t18 = Z2;
			let t19 = live & t17;
			let t20 = live & !t17;
			{
				let t21 = Z2;
				t18 = bsl_r(t19, t21, t18);
			}
			{
				t18 = bsl_r(t20, x16, t18);
			}
			let t22 = bits(&live);
			if t22 != 0 {
			    let j = 31 - t22.leading_zeros() as usize;
			    (x11.wrapping_add((320u32.wrapping_add(4u32.wrapping_mul(x14)) as u64) as usize) as *mut u32).write_unaligned(words2(t18)[j]);
			}
			let t23 = x14;
			x14 = x14.wrapping_add(1u32);
		}
		x17 = 0u32;
		loop {
			if !(x17 < 156u32) { break; }
			let t24 = splat(4294967295u32);
			x18 = t24;
			let mut t25: bool = x17 != 0u32;
			if t25 {
				t25 = x17 != 111u32;
			}
			if t25 {
				let t26: u32;
				if ((x17) < (111u32)) {
					t26 = x17.wrapping_sub(1u32);
				} else {
					t26 = x17.wrapping_sub(2u32);
				}
				let t27 = ib316ba7b47acd3cf(l, lid0, live, x12, t26);
				let t28 = ica59fc5153e68e59(l, lid0, live, t27.as_ptr());
				x18 = i6e66bea2ffb3a525(l, lid0, live, t12.as_ptr(), t27.as_ptr(), t28);
			}
			let t29 = ceq_r(x18, t24);
			let mut t30 = Z2;
			let t31 = live & t29;
			let t32 = live & !t29;
			{
				let t33 = Z2;
				t30 = bsl_r(t31, t33, t30);
			}
			{
				t30 = bsl_r(t32, x18, t30);
			}
			let t34 = bits(&live);
			if t34 != 0 {
			    let j = 31 - t34.leading_zeros() as usize;
			    (x11.wrapping_add((576u32.wrapping_add(4u32.wrapping_mul(x17)) as u64) as usize) as *mut u32).write_unaligned(words2(t30)[j]);
			}
			let t35 = x17;
			x17 = x17.wrapping_add(1u32);
		}
		x20 = 0u32;
		loop {
			if !(x20 < 99u32) { break; }
			let t36 = i5f254c85d9d175fc(l, lid0, live, x12);
			let t37 = ib316ba7b47acd3cf(l, lid0, live, x12, t36.wrapping_sub(31u32).wrapping_sub(99u32).wrapping_add(x20));
			let t38 = ica59fc5153e68e59(l, lid0, live, t37.as_ptr());
			x22 = i6e66bea2ffb3a525(l, lid0, live, t12.as_ptr(), t37.as_ptr(), t38);
			let t39 = splat(4294967295u32);
			let t40 = ceq_r(x22, t39);
			let mut t41 = Z2;
			let t42 = live & t40;
			let t43 = live & !t40;
			{
				let t44 = Z2;
				t41 = bsl_r(t42, t44, t41);
			}
			{
				t41 = bsl_r(t43, x22, t41);
			}
			let t45 = bits(&live);
			if t45 != 0 {
			    let j = 31 - t45.leading_zeros() as usize;
			    (x11.wrapping_add((1200u32.wrapping_add(16u32.wrapping_mul(x20)) as u64) as usize) as *mut u32).write_unaligned(words2(t41)[j]);
			}
			x23 = 0u32;
			loop {
				if !(x23 < 3u32) { break; }
				let t46 = id835f5f0473d9410(l, lid0, live, x12);
				(x11.wrapping_add((1200u32.wrapping_add(16u32.wrapping_mul(x20)).wrapping_add(4u32).wrapping_add(4u32.wrapping_mul(x23)) as u64) as usize) as *mut u32).write_unaligned((x12.wrapping_add((t46.wrapping_add(4u32.wrapping_mul(3u32.wrapping_mul(x20).wrapping_add(x23))) as u64) as usize) as *const u32).read_unaligned());
				let t47 = x23;
				x23 = x23.wrapping_add(1u32);
			}
			let t48 = x20;
			x20 = x20.wrapping_add(1u32);
		}
		(x11.wrapping_add(452usize) as *mut u32).write_unaligned(0u32);
		(x11.wrapping_add(456usize) as *mut u32).write_unaligned(0u32);
		(x11.wrapping_add(460usize) as *mut u32).write_unaligned(0u32);
		(x11.wrapping_add(464usize) as *mut u32).write_unaligned(0u32);
		(x11.wrapping_add(468usize) as *mut u32).write_unaligned(0u32);
		(x11.wrapping_add(472usize) as *mut u32).write_unaligned(0u32);
		(x11.wrapping_add(476usize) as *mut u32).write_unaligned(0u32);
		(x11.wrapping_add(480usize) as *mut u32).write_unaligned(0u32);
		(x11.wrapping_add(496usize) as *mut u32).write_unaligned(0u32);
		(x11.wrapping_add(500usize) as *mut u32).write_unaligned(0u32);
		(x11.wrapping_add(508usize) as *mut u32).write_unaligned(0u32);
		(x11.wrapping_add(512usize) as *mut u32).write_unaligned(0u32);
		(x11.wrapping_add(520usize) as *mut u32).write_unaligned(0u32);
		(x11.wrapping_add(528usize) as *mut u32).write_unaligned(0u32);
		(x11.wrapping_add(536usize) as *mut u32).write_unaligned(0u32);
		(x11.wrapping_add(540usize) as *mut u32).write_unaligned(0u32);
	}
}

/// `ukl_atomic_max`.
#[inline]
pub(super) unsafe fn id4dc394187a5c3ac(l: &Launch, lid0: u32, k: R<2>, arg5_x0: *const u8, x1: R<2>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: R<2> = R(core::array::from_fn(|r| vbslq_u32(live[r], x1[r], Z)));
	let t1 = vmaxvq_u32(vmaxq_u32(t0[0], t0[1]));
	if t1 != 0 { AtomicU32::from_ptr(arg5_x0 as *mut u32).fetch_max(t1, Relaxed); }
	return res;
}

/// `delta_batch_in_inner`.
pub(super) unsafe fn id51918f3e2a19461(l: &Launch, lid0: u32, x0: *const u8, arg1: *const u8, arg2: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x4: bool = false;
	let mut x5: u32 = 0;
	let mut x6: *const u8 = core::ptr::null();
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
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
			x4 = (arg2.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
			if x4 {
				(arg2.wrapping_add((8u32.wrapping_add((x0.wrapping_add(8usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
			} else {
				(arg2.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((arg2.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
			}
			x5 = 0u32;
			loop {
				if !(x5 < (x0 as *const u32).read_unaligned()) { break; }
				x6 = arg1.wrapping_add((x5.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				if x4 {
					(x6.wrapping_add(91u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
				}
				x7 = 0u32;
				loop {
					if !(x7 < (x0.wrapping_add(4usize) as *const u32).read_unaligned()) { break; }
					x8 = (arg2.wrapping_add(((x0.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_add(x5.wrapping_mul((x0.wrapping_add(4usize) as *const u32).read_unaligned())).wrapping_add(x7) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
					if ((x8) != (4294967295u32)) {
						(x6.wrapping_add((60u32.wrapping_add(x7) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((arg2.wrapping_add((72u32.wrapping_add(x8) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					}
					let t4 = x7;
					x7 = x7.wrapping_add(1u32);
				}
				let t5 = x5;
				x5 = x5.wrapping_add(1u32);
			}
		}
	}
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

/// `layer_end`.
pub(super) unsafe fn id5b59eaf3cbf8865(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut x2 = Z2;
	let mut x1 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(336u64);
	let t1 = lda_u64(t0, live);
	x1 = x0 + t1;
	let t2 = addrs_w(x1, live);
	let t3 = x0 + splat64(444u64);
	x2 = lda_u32(t3, live);
	let t4 = Z2;
	let t5 = ceq_r(x2, t4);
	let t6 = live & !t5;
	let mut t7: R<2> = t5;
	if any(&t6) {
		let t8 = x0 + splat64(392u64);
		let t9 = lda_u64(t8, t6);
		let t10 = eq64(t9, splat64(0u64));
		t7 = bsl_r(t6, t10, t7);
	}
	let t11 = live & t7;
	if any(&t11) {
		let t12: R<2>;
		let t13 = bits(&t11);
		if t13.count_ones() <= 2 {
			let t14 = words4(x1);
			let mut t15 = [0u32; 8];
			let mut t16 = t13;
			while t16 != 0 {
				let j = t16.trailing_zeros() as usize;
				t16 &= t16 - 1;
				let t17 = i75e0822080ef6781(l, lid0, splat(u32::MAX), ((t14[8 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8);
				t15[j] = t17;
			}
			t12 = regs2(t15);
		} else {
			t12 = iab637e69ae2fad5d(l, lid0, t11, x1);
		}
		res = bsl_r(t11, t12, res);
		live = live & !t11;
	}
	if any(&live) {
		let t18: R<2>;
		let t19 = bits(&live);
		if t19.count_ones() <= 2 {
			let t20 = words4(x1);
			let mut t21 = [0u32; 8];
			let mut t22 = t19;
			while t22 != 0 {
				let j = t22.trailing_zeros() as usize;
				t22 &= t22 - 1;
				let t23 = i155e2e3d3c310fd2(l, lid0, splat(u32::MAX), ((t20[8 + j] as u64) << 32 | t20[j] as u64) as usize as *const u8);
				t21[j] = t23;
			}
			t18 = regs2(t21);
		} else {
			t18 = ied1a1717c6a5b3c8(l, lid0, live, x1);
		}
		let t24 = x0 + splat64(392u64);
		let t25 = lda_u64(t24, live);
		let t26 = x0 + t25;
		let t27 = splat(2u32);
		let t28 = ceq_r(x2, t27);
		let mut t29 = Z2;
		let t30 = live & t28;
		let t31 = live & !t28;
		{
			let t32 = splat(4u32);
			t29 = bsl_r(t30, t32, t29);
		}
		{
			let t33 = splat(4u32);
			t29 = bsl_r(t31, t33, t29);
		}
		let t34: R<2> = lo(t29);
		let t35 = t26 + cat_w(t34, Z2);
		let t36 = lda_u32(t35, live);
		let t37 = t18 + t36;
		res = bsl_r(live, t37, res);
		live = live & !live;
	}
	res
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

/// `atom_is`.
pub(super) unsafe fn id5f5a128c9d3b9ab(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: *const u8) -> R<2> {
    let a0: u32 = (x2.wrapping_add(8usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x6, mut x7, mut x8] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = ib161abb0e61ee47a(l, lid0, live, x0, 88u32, 1u32);
	let t0: u32;
	if ((x1) == (0u32)) {
		t0 = 0u32;
	} else {
		t0 = i8789064763663711(l, lid0, live, x0, x1.wrapping_sub(1u32));
	}
	x4 = t0;
	x5 = i8789064763663711(l, lid0, live, x0, x1);
	x6 = splat(a0);
	let mut t1 = live;
	loop {
		let t2 = if1a329d55dbcbb82(l, lid0, t1, x2, &mut x6, &mut x7);
		x8 = bsl_r(t1, t2, x8);
		let t3 = Z2;
		let t4 = cne_r(t2, t3);
		let t5 = splat(4294967295u32);
		let t6 = cne_r(x8, t5);
		let t7 = t4 & t6;
		t1 = t1 & t7;
		if !any(&t1) { break; }
		x9 = 0u32;
		let mut t8 = t1;
		loop {
			let t9 = splat(x9);
			let t10 = clt_r(t9, x8);
			t8 = t8 & t10;
			if !any(&t8) { break; }
			let mut t11 = splat(if x4 >= x5 { u32::MAX } else { 0 });
			if !(((x4) >= (x5))) {
				let t12: R<2> = R(core::array::from_fn(|r| vshlq_u32(x7[r], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x9) & 31) as i32)))));
				let t13 = splat(255u32);
				let t14 = t12 & t13;
				let t15 = splat((a1.wrapping_add((x3.wrapping_add(x4) as u64) as usize) as *const u8).read_unaligned() as u32);
				t11 = cne_r(t15, t14);
			}
			let t16 = t11 & t8;
			if any(&t16) {
				let t17 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t8, t17, res);
				live = live & !t8;
			}
			let t18 = t8 & live;
			let t19 = x9;
			x9 = x9.wrapping_add(1u32);
			let t20 = x4;
			x4 = x4.wrapping_add(1u32);
			t8 = t8 & live;
		}
		t1 = t1 & live;
	}
	if any(&live) {
		let t21 = Z2;
		let t22 = ceq_r(x8, t21);
		let t23 = splat(if x4 == x5 { u32::MAX } else { 0 });
		let t24 = t22 & t23;
		res = bsl_r(live, t24, res);
		return res;
	}
	res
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

/// `state_first`.
pub(super) unsafe fn id7d15ff9ae16096e(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: R<4>) -> R<2> {
	let mut x4 = [[0u8; 200]; 8];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(x0 as usize as u64);
	let t1 = splat(x1);
	let t2 = i851e628b688fdd07(l, lid0, live, t0, t1, x2, x3);
	let t3 = words2(live);
	for j in 0..8 { if t3[j] != 0 { core::ptr::copy(((t2.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 200); } }
	res = ia1e5bde1aff41bb7(l, lid0, live, x4.as_mut_ptr() as *const u8, 0u32);
	return res;
}

/// `layer_get`.
pub(super) unsafe fn id82f446fd66e91d4(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t1, 200);
	i44c231b308580042(l, lid0, live, t2, 1u32);
	let t3 = ix_on(live, t0);
	let t4 = ld_u8(x0b.wrapping_add(64u64 as usize) as *const u8, t3, 200);
	let t5 = tst_r(t4, t4);
	let t6 = live & t5;
	if any(&t6) {
		let t7 = ix_on(t6, t0);
		let t8 = ld_u64(x0b as *const u8, t7, 200);
		let t9 = ix_on(t6, t0);
		let t10 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t9, 200);
		let t11 = x1 - t10;
		let t12: R<4>;
		let t13 = bits(&t6);
		if t13.count_ones() <= 2 {
			let t14 = words4(t8);
			let t15 = words2(t11);
			let t16 = words2(x2);
			let mut t17 = [0u32; 16];
			let mut t18 = t13;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t14[8 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j], t16[j]);
				let t20: u64 = t19 as u64;
				t17[j] = t20 as u32;
				t17[8 + j] = (t20 >> 32) as u32;
			}
			t12 = regs4(t17);
		} else {
			t12 = i1c5ec8f209decd30(l, lid0, t6, t8, t11, x2);
		}
		res = bsl_w(t6, t12, res);
		live = live & !t6;
	}
	if any(&live) {
		let t21 = ix_on(live, t0);
		let t22 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t21, 200);
		let t23 = eq64(t22, splat64(0u64));
		let t24 = live & t23;
		if any(&t24) {
			let t25 = ix_on(t24, t0);
			let t26 = ld_u64(x0b as *const u8, t25, 200);
			let t27: R<4>;
			let t28 = bits(&t24);
			if t28.count_ones() <= 2 {
				let t29 = words4(t26);
				let t30 = words2(x1);
				let t31 = words2(x2);
				let mut t32 = [0u32; 16];
				let mut t33 = t28;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					let t34 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), ((t29[8 + j] as u64) << 32 | t29[j] as u64) as usize as *const u8, t30[j], t31[j]);
					t32[j] = vgetq_lane_u32::<0>(t34[0]);
					t32[8 + j] = vgetq_lane_u32::<0>(t34[2]);
				}
				t27 = regs4(t32);
			} else {
				t27 = iafb2cfadabd7f763(l, lid0, t24, t26, x1, x2);
			}
			res = bsl_w(t24, t27, res);
			live = live & !t24;
		}
		if any(&live) {
			let t35 = ix_on(live, t0);
			let t36 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t35, 200);
			let t37 = splat(2u32);
			let t38 = ceq_r(t36, t37);
			let mut t39 = Z4;
			let t40 = live & t38;
			let t41 = live & !t38;
			if any(&t40) {
				let t42 = ix_on(t40, t0);
				let t43 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t42, 200);
				let t44 = ix_on(t40, t0);
				let t45 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t44, 200);
				let t46 = x1 - t45;
				let t47: R<4>;
				let t48 = bits(&t40);
				if t48.count_ones() <= 2 {
					let t49 = words4(t43);
					let t50 = words2(t46);
					let t51 = words2(x2);
					let mut t52 = [0u32; 16];
					let mut t53 = t48;
					while t53 != 0 {
						let j = t53.trailing_zeros() as usize;
						t53 &= t53 - 1;
						let t54 = ifd4caa56b51b686f(l, lid0, splat(u32::MAX), ((t49[8 + j] as u64) << 32 | t49[j] as u64) as usize as *const u8, t50[j], t51[j]);
						let t55: u64 = t54 as u64;
						t52[j] = t55 as u32;
						t52[8 + j] = (t55 >> 32) as u32;
					}
					t47 = regs4(t52);
				} else {
					t47 = i80d994ca27dbd6c7(l, lid0, t40, t43, t46, x2);
				}
				t39 = bsl_w(t40, t47, t39);
			}
			if any(&t41) {
				let t56 = ix_on(t41, t0);
				let t57 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t56, 200);
				let t58 = ix_on(t41, t0);
				let t59 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t58, 200);
				let t60 = x1 - t59;
				let t61: R<4>;
				let t62 = bits(&t41);
				if t62.count_ones() <= 2 {
					let t63 = words4(t57);
					let t64 = words2(t60);
					let t65 = words2(x2);
					let mut t66 = [0u32; 16];
					let mut t67 = t62;
					while t67 != 0 {
						let j = t67.trailing_zeros() as usize;
						t67 &= t67 - 1;
						let t68 = i725d74c5282a2592(l, lid0, splat(u32::MAX), ((t63[8 + j] as u64) << 32 | t63[j] as u64) as usize as *const u8, t64[j], t65[j]);
						let t69: u64 = t68 as u64;
						t66[j] = t69 as u32;
						t66[8 + j] = (t69 >> 32) as u32;
					}
					t61 = regs4(t66);
				} else {
					t61 = i65892bd76409583f(l, lid0, t41, t57, t60, x2);
				}
				t39 = bsl_w(t41, t61, t39);
			}
			res = bsl_w(live, t39, res);
			live = live & !live;
		}
	}
	res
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

/// `wave_filter_scan_inner`.
pub(super) unsafe fn id88ff0683bb9f50e(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: *const u8 = core::ptr::null();
	let mut x24: *const u8 = core::ptr::null();
	let mut x25: *const u8 = core::ptr::null();
	let mut x26: u32 = 0;
	let mut x27: u32 = 0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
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
		x16 = 0u32;
		x17 = i6c8d9ff3a92adc0d(l, lid0, live, x11);
		x18 = (arg2 as *const u32).read_unaligned();
		x19 = 0u32;
		't11: loop {
			if !(x19 < x13) { break; }
			't12: {
				let t13 = i42df9b8a8d868343(l, lid0, live, x12, x19, 3u32);
				x20 = (x12.wrapping_add((t13 as u64) as usize) as *const u32).read_unaligned();
				if (((x20).wrapping_shr((28u32) as u32)) != (5u32)) {
					break 't12;
				}
				let t14 = i9568d7140582a59f(l, lid0, live, x11, x12, x19, x18);
				if t14 {
					x15 = x15.wrapping_add(x20 & 268435455u32);
				} else {
					x14 = x14.wrapping_add(x20 & 268435455u32);
					let t15 = x16;
					x16 = x16.wrapping_add(1u32);
				}
			}
			let t16 = x19;
			x19 = x19.wrapping_add(1u32);
		}
		let t17: u32;
		if (((arg2.wrapping_add(4usize) as *const u32).read_unaligned()) != (0u32)) {
			t17 = 0u32;
		} else {
			let t18 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			t17 = ib088d4c63183690b(l, lid0, live, t18);
		}
		x21 = t17;
		let t19 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x22 = ib088d4c63183690b(l, lid0, live, t19);
		let t20: u64 = 384u32.wrapping_add(4u32.wrapping_mul(x17).wrapping_mul(x21.wrapping_add(x14))) as u64;
		let t21 = i8e0c80718530827d(l, lid0, live, arg5, 4u32, t20);
		if !(t21) {
			return;
		}
		let t22: u64 = 384u32.wrapping_add(4u32.wrapping_mul(x17).wrapping_mul(x22.wrapping_add(x15))) as u64;
		let t23 = i8e0c80718530827d(l, lid0, live, arg5, 7u32, t22);
		if !(t23) {
			return;
		}
		let t24 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(17u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		i6d204e5f9f891431(l, lid0, live, x11, x12, t24, x13, x18, 5u32);
		x23 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x24 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x25 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x26 = x21;
		x27 = x22;
		x28 = 0u32;
		't25: loop {
			if !(x28 < x13) { break; }
			't26: {
				let t27 = i42df9b8a8d868343(l, lid0, live, x12, x28, 3u32);
				x29 = (x12.wrapping_add((t27 as u64) as usize) as *const u32).read_unaligned();
				if (((x29).wrapping_shr((28u32) as u32)) != (5u32)) {
					break 't26;
				}
				let t28 = i9568d7140582a59f(l, lid0, live, x11, x12, x28, x18);
				if t28 {
					let t29 = i42df9b8a8d868343(l, lid0, live, x12, x28, 3u32);
					(x12.wrapping_add((t29 as u64) as usize) as *mut u32).write_unaligned(1342177280u32 | x27);
					x27 = x27.wrapping_add(x29 & 268435455u32);
				} else {
					let t30 = i42df9b8a8d868343(l, lid0, live, x12, x28, 3u32);
					(x12.wrapping_add((t30 as u64) as usize) as *mut u32).write_unaligned(1342177280u32 | x26);
					x26 = x26.wrapping_add(x29 & 268435455u32);
				}
			}
			let t31 = x28;
			x28 = x28.wrapping_add(1u32);
		}
		(x23.wrapping_add(320usize) as *mut u32).write_unaligned(x26);
		(x23.wrapping_add(324usize) as *mut u32).write_unaligned(x17);
		(x24.wrapping_add(320usize) as *mut u32).write_unaligned(x27);
		(x24.wrapping_add(324usize) as *mut u32).write_unaligned(x17);
		let mut t32: bool = 5u32 == 1u32;
		if !t32 {
			t32 = 5u32 == 2u32;
		}
		let mut t33: bool = t32;
		if !t33 {
			t33 = 5u32 == 3u32;
		}
		if t33 {
			(x25.wrapping_add(336usize) as *mut u64).write_unaligned((x25.wrapping_add(336usize) as *const u64).read_unaligned().wrapping_add(x16 as u64));
		}
	}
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

/// `wv_present`.
pub(super) unsafe fn id998220b1ab1eee5(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2b: *const u8, x2i: u32, x3: R<2>, x4: R<2>, x5: R<2>, x6: R<2>, x7: R<2>) -> R<2> {
	let mut x11: [R<4>; 16] = [Z4; 16];
	let mut x12: u32 = 0;
	let [mut x8, mut x10, mut x13, mut x14] = [Z2; 4];
	let mut x9 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iac98e9ce7091c25a(l, lid0, live, x1, x3, 1u32);
	let t1 = splat(1u32);
	x8 = t0 - t1;
	x9 = ia67d20369d5c0b98(l, lid0, live, x0, x1, x3, x5, x6, x8);
	let t2 = if99e63e9e76a5f25(l, lid0, live, x2b, x2i);
	let t3 = live & t2;
	let mut t4: R<2> = t2;
	if any(&t3) {
		let t5 = iota(x2i);
		let t6 = ix_on(t3, t5);
		let t7 = ld_u32(x2b.wrapping_add(48u64 as usize) as *const u8, t6, 120);
		let t8: R<2> = lo(t7);
		let t9 = lt64s(cat_w(t8, Z2), x9);
		t4 = bsl_r(t3, t9, t4);
	}
	let t10 = live & t4;
	{
		let t11 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t10, t11, res);
		live = live & !t10;
	}
	if any(&live) {
		let t12: R<2>;
		let t13 = bits(&live);
		if t13.count_ones() <= 2 {
			let mut t14 = [0u32; 8];
			let mut t15 = t13;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = ib6294ed1fdc3a1aa(l, lid0, splat(u32::MAX), (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(120)));
				t14[j] = if t16 { u32::MAX } else { 0 };
			}
			t12 = regs2(t14);
		} else {
			t12 = if99e63e9e76a5f25(l, lid0, live, x2b, x2i);
		}
		let t17 = live & t12;
		let mut t18: R<2> = t12;
		if any(&t17) {
			let t19 = iota(x2i);
			let t20 = ix_on(t17, t19);
			let t21 = ld_u32(x2b.wrapping_add(48u64 as usize) as *const u8, t20, 120);
			let t22: R<2> = lo(t21);
			let t23 = eq64(x9, cat_w(t22, Z2));
			t18 = bsl_r(t17, t23, t18);
		}
		x10 = t18;
		x12 = 0u32;
		let mut t24 = live;
		loop {
			let t25 = splat(x12);
			let t26 = clt_r(t25, x8);
			t24 = t24 & t26;
			if !any(&t24) { break; }
			let t27 = splat(x12);
			let t28 = ia67d20369d5c0b98(l, lid0, t24, x0, x1, x3, x5, x6, t27);
			let t29 = x12 as usize;
			x11[t29] = bsl_w(t24, t28, x11[t29]);
			let t30 = t24 & live;
			let t31 = x12;
			x12 = x12.wrapping_add(1u32);
		}
		x13 = i2b1a20cf33bd7f27(l, lid0, live, x0, x1, x2b, x2i, x4, &mut x11, x8);
		let t32 = Z2;
		let t33 = ceq_r(x13, t32);
		let t34 = live & t33;
		{
			let t35 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t34, t35, res);
			live = live & !t34;
		}
		if any(&live) {
			let t36 = splat(2147483648u32);
			let t37 = x13 & t36;
			let t38 = cne_r(t37, t32);
			let t39 = live & t38;
			{
				let t40 = !x10;
				res = bsl_r(t39, t40, res);
				live = live & !t39;
			}
			if any(&live) {
				let t41 = splat(268435455u32);
				let t42 = x13 & t41;
				x14 = t42 - t1;
				let t43 = live & x7;
				let mut t44: R<2> = x7;
				if any(&t43) {
					let t45: R<2>;
					let t46 = bits(&t43);
					if t46.count_ones() <= 2 {
						let t47 = words2(x4);
						let mut t48 = [0u32; 8];
						let mut t49 = t46;
						while t49 != 0 {
							let j = t49.trailing_zeros() as usize;
							t49 &= t49 - 1;
							let t50 = i96e579cacd6ed857(l, lid0, splat(u32::MAX), (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t47[j]);
							t48[j] = t50;
						}
						t45 = regs2(t48);
					} else {
						t45 = ib02e2bdb232ec22f(l, lid0, t43, x2b, x2i, x4);
					}
					let t51 = cge_r(x14, t45);
					t44 = bsl_r(t43, t51, t44);
				}
				let t52 = live & t44;
				let mut t53: R<2> = t44;
				if any(&t52) {
					let t54: R<2>;
					let t55 = bits(&t52);
					if t55.count_ones() <= 2 {
						let t56 = words2(x4);
						let mut t57 = [0u32; 8];
						let mut t58 = t55;
						while t58 != 0 {
							let j = t58.trailing_zeros() as usize;
							t58 &= t58 - 1;
							let t59 = i88757a78aa575d89(l, lid0, splat(u32::MAX), (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t56[j]);
							t57[j] = t59;
						}
						t54 = regs2(t57);
					} else {
						t54 = i1d90177fe1bf76b0(l, lid0, t52, x2b, x2i, x4);
					}
					let t60 = clt_r(x14, t54);
					t53 = bsl_r(t52, t60, t53);
				}
				let t61 = live & t53;
				let mut t62: R<2> = t53;
				if any(&t61) {
					let t63: R<2>;
					let t64 = bits(&t61);
					if t64.count_ones() <= 2 {
						let mut t65 = [0u32; 8];
						let mut t66 = t64;
						while t66 != 0 {
							let j = t66.trailing_zeros() as usize;
							t66 &= t66 - 1;
							let t67 = i7a0335b93e6afd38(l, lid0, splat(u32::MAX), (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(120)));
							t65[j] = if t67 { u32::MAX } else { 0 };
						}
						t63 = regs2(t65);
					} else {
						t63 = if16236dec3605959(l, lid0, t61, x2b, x2i);
					}
					let t68 = t61 & !t63;
					let mut t69: R<2> = t63;
					if any(&t68) {
						let t70: R<4>;
						let t71 = bits(&t68);
						if t71.count_ones() <= 2 {
							let t72 = words4(x0);
							let t73 = words2(x4);
							let mut t74 = [0u32; 16];
							let mut t75 = t71;
							while t75 != 0 {
								let j = t75.trailing_zeros() as usize;
								t75 &= t75 - 1;
								let t76 = iec06a9e3618a3b3a(l, lid0, splat(u32::MAX), ((t72[8 + j] as u64) << 32 | t72[j] as u64) as usize as *const u8, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t73[j]);
								let t77: u64 = t76 as usize as u64;
								t74[j] = t77 as u32;
								t74[8 + j] = (t77 >> 32) as u32;
							}
							t70 = regs4(t74);
						} else {
							t70 = ifdd55757cc152651(l, lid0, t68, x0, x2b, x2i, x4);
						}
						let t78: R<2>;
						let t79 = bits(&t68);
						if t79.count_ones() <= 2 {
							let t80 = words4(t70);
							let t81 = words2(x14);
							let mut t82 = [0u32; 8];
							let mut t83 = t79;
							while t83 != 0 {
								let j = t83.trailing_zeros() as usize;
								t83 &= t83 - 1;
								let t84 = i529b6981f76f2f69(l, lid0, splat(u32::MAX), ((t80[8 + j] as u64) << 32 | t80[j] as u64) as usize as *const u8, t81[j]);
								t82[j] = t84 as u32;
							}
							t78 = regs2(t82);
						} else {
							t78 = i3a9a1e2bf6fa96be(l, lid0, t68, t70, x14);
						}
						let t85 = splat(0i32 as u32);
						let t86: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(t78[r]), vreinterpretq_s32_u32(t85[r]))));
						t69 = bsl_r(t68, t86, t69);
					}
					t62 = bsl_r(t61, t69, t62);
				}
				res = bsl_r(live, t62, res);
				live = live & !live;
			}
		}
	}
	res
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

/// `text_ok`.
pub(super) unsafe fn id9aee56b4f365fcc(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let [mut x1, mut x2, mut x3] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x1 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 24);
	let mut t2 = live;
	loop {
		let t3 = i40964d36aa373a5e(l, lid0, t2, x0b, x0i, &mut x1, &mut x2);
		x3 = t3;
		let t4 = Z2;
		let t5 = cne_r(t3, t4);
		t2 = t2 & t5;
		if !any(&t2) { break; }
		let t6 = splat(4294967295u32);
		let t7 = ceq_r(x3, t6);
		let t8 = t2 & t7;
		{
			let t9 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t8, t9, res);
			live = live & !t8;
		}
		t2 = t2 & live;
	}
	if any(&live) {
		let t10 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t10, res);
		live = live & !live;
	}
	res
}

/// `names_of`.
pub(super) unsafe fn id9d6272b782a2386(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> [[u8; 56]; 8] {
	let mut x3 = [[0u8; 56]; 8];
	let mut x2 = Z2;
	let mut live = k;
	let mut res: [[u8; 56]; 8] = [[0u8; 56]; 8];
	if !any(&live) { return res; }
	let t0 = splat64(x0 as usize as u64);
	x2 = icd83627117990083(l, lid0, live, t0, x1);
	let t1 = splat64(x0 as usize as u64);
	let t2 = i6f522408235fa469(l, lid0, live, t1, x1);
	let t3 = words2(live);
	for j in 0..8 { if t3[j] != 0 { core::ptr::copy(((t2.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)), ((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56)) as *mut u8, 24); } }
	let t4 = splat(41u32);
	let t5 = ceq_r(x2, t4);
	let t6 = splat(42u32);
	let t7 = ceq_r(x2, t6);
	let t8 = t5 | t7;
	let t9: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t8[r])));
	let t10 = iota(0u32);
	let t11 = words2(t10);
	stj_u8(live, t9, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(49u64 as usize) as *mut u8).add(t11[j] as usize * 56));
	let t12 = ix_on(live, t10);
	let t13 = ld_u8((x3.as_mut_ptr() as *const u8).wrapping_add(49u64 as usize) as *const u8, t12, 56);
	let t14 = tst_r(t13, t13);
	let t15 = live & !t14;
	let mut t16: R<2> = t14;
	if any(&t15) {
		let t17 = splat(51u32);
		let t18 = cge_r(x2, t17);
		let t19 = t15 & t18;
		let mut t20: R<2> = t18;
		if any(&t19) {
			let t21: R<2>;
			let t22 = bits(&t19);
			if t22.count_ones() <= 2 {
				let t23 = words2(x1);
				let mut t24 = [0u32; 8];
				let mut t25 = t22;
				while t25 != 0 {
					let j = t25.trailing_zeros() as usize;
					t25 &= t25 - 1;
					let t26 = i873dec13b6db2788(l, lid0, splat(u32::MAX), x0, t23[j]);
					t24[j] = vgetq_lane_u32::<0>(t26[0]);
				}
				t21 = regs2(t24);
			} else {
				t21 = i8b02d6c3dab11e7e(l, lid0, t19, x0, x1);
			}
			t20 = bsl_r(t19, t21, t20);
		}
		t16 = bsl_r(t15, t20, t16);
	}
	let t27: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t16[r])));
	let t28 = words2(t10);
	stj_u8(live, t27, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *mut u8).add(t28[j] as usize * 56));
	let t29 = splat64(x0 as usize as u64);
	let t30: R<2> = R(core::array::from_fn(|r| vmulq_u32(t10[r], vdupq_n_u32(56))));
	let t31: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t10[r], vdupq_n_u32(56))));
	let t32 = cat_w(lo(t30), lo(t31));
	let t33 = splat64((x3.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as usize as u64) + t32;
	let t34 = cat_w(lo(t33), hi(t33));
	let t35 = i7233517530b6a92b(l, lid0, live, t29, x1, t34);
	let t36: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t35[r])));
	let t37 = words2(t10);
	stj_u8(live, t36, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(50u64 as usize) as *mut u8).add(t37[j] as usize * 56));
	for j in 0..8 { { res[j] = (((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56)) as *const [u8; 56]).read_unaligned(); } }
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

