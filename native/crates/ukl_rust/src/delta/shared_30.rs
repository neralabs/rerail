//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `intern_scan_inner`.
pub(super) unsafe fn i9d1628d69866fb1a(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let mut x18: *const u8 = core::ptr::null();
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x27: u32 = 0;
	let mut x28: *const u8 = core::ptr::null();
	let mut x29: *const u8 = core::ptr::null();
	let mut x30: u32 = 0;
	let mut x31: u64 = 0;
	let mut x38: u32 = 0;
	let mut x52: u32 = 0;
	let mut x53: u32 = 0;
	let mut x54: u32 = 0;
	let [mut x22, mut x23, mut x32, mut x35, mut x36, mut x37, mut x39, mut x40, mut x43, mut x44, mut x45, mut x46, mut x47, mut x48, mut x49, mut x50, mut x51, mut x55, mut x56, mut x33_0, mut x41_0, mut x42_0, mut x33_4, mut x33_8, mut x33_12, mut x33_16, mut x33_20, mut x33_24, mut x33_25, mut x33_26, mut x33_28] = [Z2; 31];
	let mut x34 = Z4;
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
	let t15 = i7f4ccdb4c2987d5b(l, lid0, splat(u32::MAX), arg0, arg1, arg2);
	let t16 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = ifcad5b58eb78c146(l, lid0, splat(u32::MAX), t16);
	x17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x19 = i5f254c85d9d175fc(l, lid0, splat(u32::MAX), (t15.as_ptr().wrapping_add(24usize) as *const *const u8).read_unaligned());
	x20 = i3564456b4c7d24f6(l, lid0, splat(u32::MAX), t15.as_ptr());
	let t18 = ib316ba7b47acd3cf(l, lid0, splat(u32::MAX), (t15.as_ptr().wrapping_add(24usize) as *const *const u8).read_unaligned(), x19.wrapping_sub(1u32));
	let t19 = i701a0479915b7a21(l, lid0, splat(u32::MAX), t18.as_ptr());
	let t20 = ib8a82b4c0c141550(l, lid0, splat(u32::MAX), t17.as_ptr(), t18.as_ptr(), t19);
	let t21 = splat(4294967295u32);
	let t22 = ceq_r(t20, t21);
	let mut t23 = Z2;
	let t24 = !t22;
	{
		let t25 = splat(x19);
		t23 = bsl_r(t22, t25, t23);
	}
	{
		let t26 = Z2;
		t23 = bsl_r(t24, t26, t23);
	}
	x22 = t23;
	let t27 = splat(2u32);
	let t28 = x22 + t27;
	let t29 = splat(2u32.wrapping_mul(x20));
	x23 = t28 + t29;
	x24 = i0770a6795668aa05(l, lid0, splat(u32::MAX), t17.as_ptr(), 0u32);
	x25 = i0770a6795668aa05(l, lid0, splat(u32::MAX), t17.as_ptr(), 16u32);
	x26 = i0770a6795668aa05(l, lid0, splat(u32::MAX), t17.as_ptr(), 24u32);
	let t30 = i0770a6795668aa05(l, lid0, splat(u32::MAX), t17.as_ptr(), 48u32);
	x27 = t30.wrapping_add(1u32).checked_div(4u32).unwrap_or(0).wrapping_mul(3u32);
	x28 = arg8_x7.wrapping_add((2u32.wrapping_mul(x10) as u64).wrapping_mul(4u64) as usize);
	x29 = arg8_x7.wrapping_add((3u32.wrapping_mul(x10) as u64).wrapping_mul(4u64) as usize);
	x30 = 0u32;
	let mut t31 = live;
	loop {
		let t32 = splat(x30);
		let t33 = clt_r(t32, x23);
		t31 = t31 & t33;
		if !any(&t31) { break; }
		x31 = i81449de98578a493(l, lid0, t31, t15.as_ptr(), x17, x22, x23, x30, x29, x9, x10, arg8);
		x30 = x31.wrapping_shr(32u64 as u32) as u32;
		let t34 = iota(x9);
		let t35 = splat(x31 as u32);
		let t36 = clt_r(t34, t35);
		let mut t37 = Z2;
		let t38 = t31 & t36;
		let t39 = t31 & !t36;
		if any(&t38) {
			let mut t40: R<2>;
			if all(&t38) {
				let t41 = (x29 as *const u32).add(x9 as usize);
				t40 = R([vld1q_u32(t41.add(0)), vld1q_u32(t41.add(4))]);
			} else {
				let t42 = ix_on(t38, t34);
				let t43 = x29 as *const u32;
				let mut t44 = Z2;
				let t45 = words2(t42);
				t44 = ldj_u32(|j| t43.add(t45[j] as usize) as *const u8);
				t40 = t44;
			}
			t37 = bsl_r(t38, t40, t37);
		}
		{
			t37 = bsl_r(t39, t21, t37);
		}
		x32 = t37;
		x33_24 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		x33_25 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		x33_28 = t21;
		let t46 = cne_r(x32, t21);
		let t47 = t31 & t46;
		if any(&t47) {
			let t48 = i02fdd1c449ab3616(l, lid0, t47, t15.as_ptr(), x17, x18, x22, x32);
			let t49 = iota(0u32);
			let t50 = ix_on(t47, t49);
			let t51 = ld_u32((t48.as_ptr() as *const u8) as *const u8, t50, 32);
			x33_0 = bsl_r(t47, t51, x33_0);
			let t52 = ix_on(t47, t49);
			let t53 = ld_u32((t48.as_ptr() as *const u8).wrapping_add(4) as *const u8, t52, 32);
			x33_4 = bsl_r(t47, t53, x33_4);
			let t54 = ix_on(t47, t49);
			let t55 = ld_u32((t48.as_ptr() as *const u8).wrapping_add(8) as *const u8, t54, 32);
			x33_8 = bsl_r(t47, t55, x33_8);
			let t56 = ix_on(t47, t49);
			let t57 = ld_u32((t48.as_ptr() as *const u8).wrapping_add(12) as *const u8, t56, 32);
			x33_12 = bsl_r(t47, t57, x33_12);
			let t58 = ix_on(t47, t49);
			let t59 = ld_u32((t48.as_ptr() as *const u8).wrapping_add(16) as *const u8, t58, 32);
			x33_16 = bsl_r(t47, t59, x33_16);
			let t60 = ix_on(t47, t49);
			let t61 = ld_u32((t48.as_ptr() as *const u8).wrapping_add(20) as *const u8, t60, 32);
			x33_20 = bsl_r(t47, t61, x33_20);
			let t62 = ix_on(t47, t49);
			let t63 = ld_u8((t48.as_ptr() as *const u8).wrapping_add(24) as *const u8, t62, 32);
			let t64 = tst_r(t63, t63);
			x33_24 = bsl_r(t47, t64, x33_24);
			let t65 = ix_on(t47, t49);
			let t66 = ld_u8((t48.as_ptr() as *const u8).wrapping_add(25) as *const u8, t65, 32);
			let t67 = tst_r(t66, t66);
			x33_25 = bsl_r(t47, t67, x33_25);
			let t68 = ix_on(t47, t49);
			let t69 = ld_u16((t48.as_ptr() as *const u8).wrapping_add(26) as *const u8, t68, 32);
			x33_26 = bsl_r(t47, t69, x33_26);
			let t70 = ix_on(t47, t49);
			let t71 = ld_u32((t48.as_ptr() as *const u8).wrapping_add(28) as *const u8, t70, 32);
			x33_28 = bsl_r(t47, t71, x33_28);
		}
		let mut t72 = Z4;
		let t73 = t31 & x33_24;
		let t74 = t31 & !x33_24;
		if any(&t73) {
			let mut t75 = [[0u8; 32]; 8];
			let t76 = words2(x33_0);
			let t77 = words2(x33_4);
			let t78 = words2(x33_8);
			let t79 = words2(x33_12);
			let t80 = words2(x33_16);
			let t81 = words2(x33_20);
			let t82 = words2(x33_24);
			let t83 = words2(x33_25);
			let t84 = words2(x33_26);
			let t85 = words2(x33_28);
			for j in 0..8 { (t75[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t76[j]); (t75[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t77[j]); (t75[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t78[j]); (t75[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t79[j]); (t75[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t80[j]); (t75[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t81[j]); (t75[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t82[j] != 0); (t75[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t83[j] != 0); (t75[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t84[j] as u16); (t75[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t85[j]); }
			let t86: R<4>;
			let t87 = bits(&t73);
			if t87.count_ones() <= 2 {
				let mut t88 = [0u32; 16];
				let mut t89 = t87;
				while t89 != 0 {
					let j = t89.trailing_zeros() as usize;
					t89 &= t89 - 1;
					let t90: *const u8 = ((t75.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
					let t91 = i701a0479915b7a21(l, lid0, splat(u32::MAX), t90);
					t88[j] = vgetq_lane_u32::<0>(t91[0]);
					t88[8 + j] = vgetq_lane_u32::<0>(t91[2]);
				}
				t86 = regs4(t88);
			} else {
				t86 = i6bedb4e248c1b2f3(l, lid0, t73, t75.as_ptr() as *const u8, 0u32);
			}
			t72 = bsl_w(t73, t86, t72);
		}
		{
			let t92 = splat64(0u64);
			t72 = bsl_w(t74, t92, t72);
		}
		x34 = t72;
		let mut t93 = Z2;
		let t94 = t31 & x33_24;
		let t95 = t31 & !x33_24;
		if any(&t94) {
			let mut t96 = [[0u8; 32]; 8];
			let t97 = words2(x33_0);
			let t98 = words2(x33_4);
			let t99 = words2(x33_8);
			let t100 = words2(x33_12);
			let t101 = words2(x33_16);
			let t102 = words2(x33_20);
			let t103 = words2(x33_24);
			let t104 = words2(x33_25);
			let t105 = words2(x33_26);
			let t106 = words2(x33_28);
			for j in 0..8 { (t96[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t97[j]); (t96[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t98[j]); (t96[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t99[j]); (t96[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t100[j]); (t96[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t101[j]); (t96[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t102[j]); (t96[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t103[j] != 0); (t96[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t104[j] != 0); (t96[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t105[j] as u16); (t96[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t106[j]); }
			let t107: R<2>;
			let t108 = bits(&t94);
			if t108.count_ones() <= 2 {
				let t109 = words4(x34);
				let mut t110 = [0u32; 8];
				let mut t111 = t108;
				while t111 != 0 {
					let j = t111.trailing_zeros() as usize;
					t111 &= t111 - 1;
					let t112: *const u8 = ((t96.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
					let t113 = if958850ad45ce17b(l, lid0, splat(u32::MAX), t17.as_ptr(), t112, (t109[8 + j] as u64) << 32 | t109[j] as u64);
					t110[j] = vgetq_lane_u32::<0>(t113[0]);
				}
				t107 = regs2(t110);
			} else {
				t107 = i108d2d5a0251ff1a(l, lid0, t94, t17.as_ptr(), t96.as_ptr() as *const u8, 0u32, x34);
			}
			t93 = bsl_r(t94, t107, t93);
		}
		{
			t93 = bsl_r(t95, t21, t93);
		}
		x35 = t93;
		let t114 = t31 & x33_24;
		let mut t115: R<2> = x33_24;
		if any(&t114) {
			t115 = bsl_r(t114, x33_25, t115);
		}
		let t116 = ceq_r(x35, t21);
		x36 = t115 & t116;
		let mut t117 = Z2;
		let t118 = t31 & x36;
		let t119 = t31 & !x36;
		{
			t117 = bsl_r(t118, x32, t117);
		}
		{
			t117 = bsl_r(t119, t21, t117);
		}
		if ((x9.wrapping_mul(2u32)) as u64) + 7 * ((2u32) as u64) <= u32::MAX as u64 {
			let t120 = (arg8_x7 as *mut u32).add(x9.wrapping_mul(2u32) as usize);
			let t121 = 2u32 as usize;
			stj_u32(t31, t117, |j| t120.add(j * t121) as *mut u8);
		} else {
			let t122: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(2u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(2u32))));
			let t123 = words2(t122);
			stj_u32(t31, t117, |j| (arg8_x7 as *mut u32).add(t123[j] as usize) as *mut u8);
		}
		let t124: R<2> = lo(x34);
		if ((x9.wrapping_mul(2u32).wrapping_add(1u32)) as u64) + 7 * ((2u32) as u64) <= u32::MAX as u64 {
			let t125 = (arg8_x7 as *mut u32).add(x9.wrapping_mul(2u32).wrapping_add(1u32) as usize);
			let t126 = 2u32 as usize;
			stj_u32(t31, t124, |j| t125.add(j * t126) as *mut u8);
		} else {
			let t127: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(2u32).wrapping_add(1u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(2u32))));
			let t128 = words2(t127);
			stj_u32(t31, t124, |j| (arg8_x7 as *mut u32).add(t128[j] as usize) as *mut u8);
		}
		i07563fa947a53de0(l, lid0, t31);
		x37 = t21;
		x38 = 0u32;
		let mut t129 = t31;
		loop {
			let t130 = splat(x38);
			let t131 = cgt_r(t34, t130);
			let t132 = x36 & t131;
			let t133 = ceq_r(x37, t21);
			let t134 = t132 & t133;
			t129 = t129 & t134;
			if !any(&t129) { break; }
			let mut t135 = splat(if (arg8_x7.wrapping_add((2u32.wrapping_mul(x38) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 4294967295u32 { u32::MAX } else { 0 });
			if ((((arg8_x7.wrapping_add(((((2u32).wrapping_mul(x38)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (4294967295u32))) {
				let t136: R<2> = lo(x34);
				let t137 = splat((arg8_x7.wrapping_add((2u32.wrapping_mul(x38).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				t135 = ceq_r(t137, t136);
			}
			let t138 = t129 & t135;
			let mut t139: R<2> = t135;
			if any(&t138) {
				let t140: u32 = (arg8_x7.wrapping_add((2u32.wrapping_mul(x38) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
				let t141 = splat(t140);
				let t142 = i02fdd1c449ab3616(l, lid0, t138, t15.as_ptr(), x17, x18, x22, t141);
				let mut t143 = [[0u8; 32]; 8];
				let t144 = words2(x33_0);
				let t145 = words2(x33_4);
				let t146 = words2(x33_8);
				let t147 = words2(x33_12);
				let t148 = words2(x33_16);
				let t149 = words2(x33_20);
				let t150 = words2(x33_24);
				let t151 = words2(x33_25);
				let t152 = words2(x33_26);
				let t153 = words2(x33_28);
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
						let t160 = i332c01ff86261d11(l, lid0, splat(u32::MAX), t158, t159);
						t156[j] = vgetq_lane_u32::<0>(t160[0]);
					}
					t154 = regs2(t156);
				} else {
					t154 = ied22f2968e15b4a9(l, lid0, t138, t142.as_ptr() as *const u8, 0u32, t143.as_ptr() as *const u8, 0u32);
				}
				t139 = bsl_r(t138, t154, t139);
			}
			let t161 = t129 & t139;
			{
				let t162 = splat(x38);
				x37 = bsl_r(t161, t162, x37);
			}
			let t163 = t129 & live;
			let t164 = x38;
			x38 = x38.wrapping_add(1u32);
		}
		let t165 = ceq_r(x37, t21);
		x39 = x36 & t165;
		let mut t166 = Z2;
		let t167 = t31 & x39;
		let t168 = t31 & !x39;
		if any(&t167) {
			let mut t169 = [[0u8; 32]; 8];
			let t170 = words2(x33_0);
			let t171 = words2(x33_4);
			let t172 = words2(x33_8);
			let t173 = words2(x33_12);
			let t174 = words2(x33_16);
			let t175 = words2(x33_20);
			let t176 = words2(x33_24);
			let t177 = words2(x33_25);
			let t178 = words2(x33_26);
			let t179 = words2(x33_28);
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
					let t185 = i4bf635fb74c9c5ec(l, lid0, splat(u32::MAX), t184);
					t182[j] = vgetq_lane_u32::<0>(t185[0]);
				}
				t180 = regs2(t182);
			} else {
				t180 = if52da5ad1e445368(l, lid0, t167, t169.as_ptr() as *const u8, 0u32);
			}
			t166 = bsl_r(t167, t180, t166);
		}
		{
			let t186 = Z2;
			t166 = bsl_r(t168, t186, t166);
		}
		x40 = t166;
		let mut t187 = Z2;
		let t188 = t31 & x39;
		let t189 = t31 & !x39;
		{
			let t190 = splat(1u32);
			t187 = bsl_r(t188, t190, t187);
		}
		{
			let t191 = Z2;
			t187 = bsl_r(t189, t191, t187);
		}
		let t192 = i0f499d605d2cc203(l, lid0, t31, t187, x9, x10, arg8);
		let t193 = iota(0u32);
		let t194 = ix_on(t31, t193);
		x41_0 = ld_u32((t192.as_ptr() as *const u8) as *const u8, t194, 8);
		let t195 = i0f499d605d2cc203(l, lid0, t31, x40, x9, x10, arg8);
		let t196 = ix_on(t31, t193);
		x42_0 = ld_u32((t195.as_ptr() as *const u8) as *const u8, t196, 8);
		let t197: R<2>;
		let t198 = bits(&t31);
		if t198.count_ones() <= 2 {
			let mut t199 = [0u32; 8];
			let mut t200 = t198;
			while t200 != 0 {
				let j = t200.trailing_zeros() as usize;
				t200 &= t200 - 1;
				let t201 = i0770a6795668aa05(l, lid0, splat(u32::MAX), t17.as_ptr(), 32u32);
				t199[j] = t201;
			}
			t197 = regs2(t199);
		} else {
			let t202 = i0770a6795668aa05(l, lid0, t31, t17.as_ptr(), 32u32);
			t197 = splat(t202);
		}
		x43 = t197;
		let t203: R<2>;
		let t204 = bits(&t31);
		if t204.count_ones() <= 2 {
			let mut t205 = [0u32; 8];
			let mut t206 = t204;
			while t206 != 0 {
				let j = t206.trailing_zeros() as usize;
				t206 &= t206 - 1;
				let t207 = i0770a6795668aa05(l, lid0, splat(u32::MAX), t17.as_ptr(), 40u32);
				t205[j] = t207;
			}
			t203 = regs2(t205);
		} else {
			let t208 = i0770a6795668aa05(l, lid0, t31, t17.as_ptr(), 40u32);
			t203 = splat(t208);
		}
		x44 = t203;
		let t209: R<2>;
		let t210 = bits(&t31);
		if t210.count_ones() <= 2 {
			let mut t211 = [0u32; 8];
			let mut t212 = t210;
			while t212 != 0 {
				let j = t212.trailing_zeros() as usize;
				t212 &= t212 - 1;
				let t213 = i0770a6795668aa05(l, lid0, splat(u32::MAX), t17.as_ptr(), 56u32);
				t211[j] = t213;
			}
			t209 = regs2(t211);
		} else {
			let t214 = i0770a6795668aa05(l, lid0, t31, t17.as_ptr(), 56u32);
			t209 = splat(t214);
		}
		x45 = t209;
		let t215 = x43 + x41_0;
		let t216 = splat(x25);
		let t217 = clt_r(t215, t216);
		let t218 = x39 & t217;
		let t219 = x44 + x42_0;
		let t220 = t219 + x40;
		let t221 = splat(x26);
		let t222 = cle_r(t220, t221);
		let t223 = t218 & t222;
		let t224 = x45 + x41_0;
		let t225 = splat(x27);
		let t226 = clt_r(t224, t225);
		x46 = t223 & t226;
		x47 = t21;
		let t227 = t31 & x46;
		if any(&t227) {
			let t228: R<2>;
			let t229 = bits(&t227);
			if t229.count_ones() <= 2 {
				let mut t230 = [0u32; 8];
				let mut t231 = t229;
				while t231 != 0 {
					let j = t231.trailing_zeros() as usize;
					t231 &= t231 - 1;
					let t232 = ib161abb0e61ee47a(l, lid0, splat(u32::MAX), t17.as_ptr(), 88u32, 1u32);
					t230[j] = t232;
				}
				t228 = regs2(t230);
			} else {
				let t233 = ib161abb0e61ee47a(l, lid0, t227, t17.as_ptr(), 88u32, 1u32);
				t228 = splat(t233);
			}
			let t234 = t228 + x44;
			x48 = t234 + x42_0;
			x49 = x33_8;
			let mut t235 = t227;
			loop {
				let mut t236 = [[0u8; 32]; 8];
				let t237 = words2(x33_0);
				let t238 = words2(x33_4);
				let t239 = words2(x33_8);
				let t240 = words2(x33_12);
				let t241 = words2(x33_16);
				let t242 = words2(x33_20);
				let t243 = words2(x33_24);
				let t244 = words2(x33_25);
				let t245 = words2(x33_26);
				let t246 = words2(x33_28);
				for j in 0..8 { (t236[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t237[j]); (t236[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t238[j]); (t236[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t239[j]); (t236[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t240[j]); (t236[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t241[j]); (t236[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t242[j]); (t236[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t243[j] != 0); (t236[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t244[j] != 0); (t236[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t245[j] as u16); (t236[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t246[j]); }
				let t247 = t236.as_ptr() as *const u8;
				let t248 = i4e80f12e2638dc1c(l, lid0, t235, t247, 0u32, &mut x49, &mut x50);
				x51 = bsl_r(t235, t248, x51);
				let t249 = Z2;
				let t250 = cne_r(t248, t249);
				let t251 = cne_r(x51, t21);
				let t252 = t250 & t251;
				t235 = t235 & t252;
				if !any(&t235) { break; }
				x52 = 0u32;
				let mut t253 = t235;
				loop {
					let t254 = splat(x52);
					let t255 = clt_r(t254, x51);
					t253 = t253 & t255;
					if !any(&t253) { break; }
					let t256: R<2> = R(core::array::from_fn(|r| vshlq_u32(x50[r], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x52) & 31) as i32)))));
					let t257: R<2> = R(core::array::from_fn(|r| vandq_u32(t256[r], vdupq_n_u32(255))));
					let t258 = x48;
					x48 = x48 - t253;
					let t259 = words2(t258);
					stj_u8(t253, t257, |j| ((t17.as_ptr() as *const *const u8).read_unaligned() as *mut u8).add(t259[j] as usize * 1));
					let t260 = t253 & live;
					let t261 = x52;
					x52 = x52.wrapping_add(1u32);
				}
			}
			let t262 = x44 + x42_0;
			let t263 = t262 + x40;
			let t264: R<2>;
			let t265 = bits(&t227);
			if t265.count_ones() <= 2 {
				let mut t266 = [0u32; 8];
				let mut t267 = t265;
				while t267 != 0 {
					let j = t267.trailing_zeros() as usize;
					t267 &= t267 - 1;
					let t268 = ib161abb0e61ee47a(l, lid0, splat(u32::MAX), t17.as_ptr(), 64u32, 8u32);
					t266[j] = t268;
				}
				t264 = regs2(t266);
			} else {
				let t269 = ib161abb0e61ee47a(l, lid0, t227, t17.as_ptr(), 64u32, 8u32);
				t264 = splat(t269);
			}
			let t270 = x43 + x41_0;
			let t271 = splat(8u32);
			let t272 = t271 * t270;
			let t273 = t264 + t272;
			let t274 = cat_w(lo(t263), Z2);
			let t275 = words2(t273);
			stj_u64(t227, t274, |j| ((t17.as_ptr() as *const *const u8).read_unaligned() as *mut u8).add(t275[j] as usize * 1));
			let t276: R<2>;
			let t277 = bits(&t227);
			if t277.count_ones() <= 2 {
				let mut t278 = [0u32; 8];
				let mut t279 = t277;
				while t279 != 0 {
					let j = t279.trailing_zeros() as usize;
					t279 &= t279 - 1;
					let t280 = ib161abb0e61ee47a(l, lid0, splat(u32::MAX), t17.as_ptr(), 72u32, 8u32);
					t278[j] = t280;
				}
				t276 = regs2(t278);
			} else {
				let t281 = ib161abb0e61ee47a(l, lid0, t227, t17.as_ptr(), 72u32, 8u32);
				t276 = splat(t281);
			}
			let t282 = x43 + x41_0;
			let t283 = t271 * t282;
			let t284 = t276 + t283;
			let t285 = words2(t284);
			stj_u64(t227, x34, |j| ((t17.as_ptr() as *const *const u8).read_unaligned() as *mut u8).add(t285[j] as usize * 1));
			let t286 = splat(x24);
			let t287 = t286 + x43;
			let t288 = t287 + x41_0;
			x47 = bsl_r(t227, t288, x47);
		}
		let t289 = (x28 as *mut u32).add(x9 as usize);
		if all(&t31) {
			vst1q_u32(t289.add(0), x47[0]);
			vst1q_u32(t289.add(4), x47[1]);
		} else {
			stj_u32(t31, x47, |j| t289.add(j) as *mut u8);
		}
		let mut t290 = Z2;
		let t291 = t31 & x46;
		let t292 = t31 & !x46;
		{
			let t293 = splat(1u32);
			t290 = bsl_r(t291, t293, t290);
		}
		{
			let t294 = Z2;
			t290 = bsl_r(t292, t294, t290);
		}
		x53 = i095ce40603a4dd25(l, lid0, t31, t290, x9, x10, arg8);
		let mut t295 = Z2;
		let t296 = t31 & x46;
		let t297 = t31 & !x46;
		{
			t295 = bsl_r(t296, x40, t295);
		}
		{
			let t298 = Z2;
			t295 = bsl_r(t297, t298, t295);
		}
		x54 = i095ce40603a4dd25(l, lid0, t31, t295, x9, x10, arg8);
		i33c4e8cd5e2c45f5(l, lid0, t31);
		let t299 = Z2;
		let t300 = ceq_r(t34, t299);
		let t301 = t31 & t300;
		{
			let t302 = bits(&t301);
			let t303 = words2(x43);
			let t304 = words2(x45);
			let t305 = words2(x44);
			let mut t306 = t302;
			while t306 != 0 {
				let j = t306.trailing_zeros() as usize;
				t306 &= t306 - 1;
				i4db7a8dd5bc3acdd(l, lid0, t17.as_ptr(), x24, t303[j], x53, t304[j], t305[j], x54);
			}
		}
		i33c4e8cd5e2c45f5(l, lid0, t31);
		let t307 = t31 & x33_24;
		let mut t308: R<2> = x33_24;
		if any(&t307) {
			let t309 = cne_r(x33_28, t21);
			t308 = bsl_r(t307, t309, t308);
		}
		let t310 = t31 & t308;
		if any(&t310) {
			x55 = x35;
			let t311 = !x33_25;
			let t312 = ceq_r(x35, t21);
			let t313 = t311 & t312;
			let t314 = t310 & t313;
			if any(&t314) {
				let mut t315 = [[0u8; 32]; 8];
				let t316 = words2(x33_0);
				let t317 = words2(x33_4);
				let t318 = words2(x33_8);
				let t319 = words2(x33_12);
				let t320 = words2(x33_16);
				let t321 = words2(x33_20);
				let t322 = words2(x33_24);
				let t323 = words2(x33_25);
				let t324 = words2(x33_26);
				let t325 = words2(x33_28);
				for j in 0..8 { (t315[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t316[j]); (t315[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t317[j]); (t315[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t318[j]); (t315[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t319[j]); (t315[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t320[j]); (t315[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t321[j]); (t315[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t322[j] != 0); (t315[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t323[j] != 0); (t315[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t324[j] as u16); (t315[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t325[j]); }
				let t326: R<2>;
				let t327 = bits(&t314);
				if t327.count_ones() <= 2 {
					let t328 = words4(x34);
					let mut t329 = [0u32; 8];
					let mut t330 = t327;
					while t330 != 0 {
						let j = t330.trailing_zeros() as usize;
						t330 &= t330 - 1;
						let t331: *const u8 = ((t315.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
						let t332 = if958850ad45ce17b(l, lid0, splat(u32::MAX), t17.as_ptr(), t331, (t328[8 + j] as u64) << 32 | t328[j] as u64);
						t329[j] = vgetq_lane_u32::<0>(t332[0]);
					}
					t326 = regs2(t329);
				} else {
					t326 = i108d2d5a0251ff1a(l, lid0, t314, t17.as_ptr(), t315.as_ptr() as *const u8, 0u32, x34);
				}
				x56 = t326;
				let t333 = cne_r(x56, t21);
				let t334 = splat(x24);
				let t335 = t334 + x43;
				let t336 = t335 + x41_0;
				let t337 = clt_r(x56, t336);
				let t338 = t333 & t337;
				let mut t339 = Z2;
				let t340 = t314 & t338;
				let t341 = t314 & !t338;
				{
					t339 = bsl_r(t340, x56, t339);
				}
				{
					t339 = bsl_r(t341, t299, t339);
				}
				x55 = bsl_r(t314, t339, x55);
			}
			let t342 = t310 & !t313;
			if any(&t342) {
				let t343 = t342 & x39;
				{
					x55 = bsl_r(t343, x47, x55);
				}
				let t344 = t342 & !x39;
				if any(&t344) {
					let t345 = t344 & x36;
					if any(&t345) {
						let t346 = ix_on(t345, x37);
						let t347 = x28 as *const u32;
						let mut t348 = Z2;
						let t349 = words2(t346);
						t348 = ldj_u32(|j| t347.add(t349[j] as usize) as *const u8);
						x55 = bsl_r(t345, t348, x55);
					}
				}
			}
			let t350 = words2(x33_28);
			stj_u32(t310, x55, |j| (x17 as *mut u8).add(t350[j] as usize * 1));
		}
		i07563fa947a53de0(l, lid0, t31);
		let t351 = t31 & live;
	}
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t352 = iota(x9);
		let t353 = Z2;
		let t354 = ceq_r(t352, t353);
		let t355 = live & t354;
		{
			if any(&t355) { (arg5.wrapping_add(95u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(8u32.wrapping_add(8u32.wrapping_mul(x20))); }
		}
	}
}

/// `text_hex`.
pub(super) unsafe fn i9d202145cd399286(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, mut x1: R<2>, x2: R<2>) -> R<2> {
	let [mut x4, mut x5] = [Z2; 2];
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = clt_r(x1, x2);
	let t1 = live & t0;
	let mut t2: R<2> = t0;
	if any(&t1) {
		let t3: R<2> = lo(x1);
		let t4 = x0 + cat_w(t3, Z2);
		let t5 = lda_u8(t4, t1);
		let t6 = splat(43i32 as u32);
		let t7 = ceq_r(t5, t6);
		t2 = bsl_r(t1, t7, t2);
	}
	let t8 = live & t2;
	{
		let t9 = x1;
		x1 = x1 - t8;
	}
	let t10 = ceq_r(x1, x2);
	let t11 = live & t10;
	{
		let t12 = splat(4294967295u32);
		res = bsl_r(t11, t12, res);
		live = live & !t11;
	}
	if any(&live) {
		x3 = splat64(0u64);
		let mut t13 = live;
		loop {
			let t14 = clt_r(x1, x2);
			t13 = t13 & t14;
			if !any(&t13) { break; }
			let t15: R<2> = lo(x1);
			let t16 = x0 + cat_w(t15, Z2);
			x4 = lda_u8(t16, t13);
			let t17 = splat(48u32);
			let t18 = x4 - t17;
			let t19 = splat(10u32);
			let t20 = clt_r(t18, t19);
			let mut t21 = Z2;
			let t22 = t13 & t20;
			let t23 = t13 & !t20;
			{
				let t24 = x4 - t17;
				t21 = bsl_r(t22, t24, t21);
			}
			{
				let t25 = splat(32u32);
				let t26 = x4 | t25;
				let t27 = splat(97u32);
				let t28 = t26 - t27;
				let t29 = splat(6u32);
				let t30 = clt_r(t28, t29);
				let mut t31 = Z2;
				let t32 = t23 & t30;
				let t33 = t23 & !t30;
				{
					let t34 = x4 | t25;
					let t35 = t34 - t27;
					let t36 = t35 + t19;
					t31 = bsl_r(t32, t36, t31);
				}
				{
					let t37 = splat(16u32);
					t31 = bsl_r(t33, t37, t31);
				}
				t21 = bsl_r(t23, t31, t21);
			}
			x5 = t21;
			let t38 = splat(16u32);
			let t39 = ceq_r(x5, t38);
			let t40 = t13 & t39;
			{
				let t41 = splat(4294967295u32);
				res = bsl_r(t40, t41, res);
				live = live & !t40;
			}
			let t42 = t13 & live;
			if any(&t42) {
				let t43 = x3 * splat64(16u64);
				let t44: R<2> = lo(x5);
				let t45 = t43 + cat_w(t44, Z2);
				x3 = bsl_w(t42, t45, x3);
				let t46 = lt64(splat64(4294967295u64), x3);
				let t47 = t42 & t46;
				{
					let t48 = splat(4294967295u32);
					res = bsl_r(t47, t48, res);
					live = live & !t47;
				}
			}
			let t49 = t13 & live;
			let t50 = splat(1u32);
			let t51 = x1 + t50;
			let t52 = x1;
			x1 = t51;
			t13 = t13 & live;
		}
		if any(&live) {
			let t53: R<2> = lo(x3);
			res = bsl_r(live, t53, res);
			live = live & !live;
		}
	}
	res
}

/// `ch_mark_groups`.
pub(super) unsafe fn i9d3cf762b0b59a8f(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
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
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x2 = (x0.wrapping_add((x1.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
	x3 = x1.wrapping_add(48u32);
	x4 = 0u32;
	't0: loop {
		if !(x4 < x2) { break; }
		x5 = ib9586f6cc7133904(l, lid0, live, x0, x3);
		if (((x0.wrapping_add(((x3) as u64) as usize) as *const u32).read_unaligned()) == (2u32)) {
			x6 = (x0.wrapping_add((x3.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
			x7 = (x0.wrapping_add((x3.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned();
			x8 = (x0.wrapping_add((x3.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
			x9 = 0u32;
			x10 = 0u32;
			x11 = 0u32;
			x12 = 0u32;
			loop {
				if !(x12 < x6) { break; }
				x13 = (x0.wrapping_add((x3.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(x12)))) as u64) as usize) as *const u32).read_unaligned();
				if ((x13) == (6u32)) {
					x9 = 1u32;
				}
				if ((x13) == (1u32)) {
					x10 = x10 | 1u32.wrapping_shl(x12 as u32);
				}
				let t1 = x12;
				x12 = x12.wrapping_add(1u32);
			}
			let mut t2: bool = (x7 & 255u32) == 255u32;
			if t2 {
				t2 = x9 == 0u32;
			}
			let mut t3: bool = t2;
			if t3 {
				t3 = x10 != 0u32;
			}
			let mut t4: bool = t3;
			if t4 {
				t4 = x8 != 4294967295u32;
			}
			if t4 {
				x14 = x5;
				let t5: u32;
				if ((((x2).wrapping_sub(1u32)).wrapping_sub(x4)) < (8u32)) {
					t5 = x2.wrapping_sub(1u32).wrapping_sub(x4);
				} else {
					t5 = 8u32;
				}
				x15 = t5;
				x16 = 1u32;
				't6: loop {
					if !(x16 <= x15) { break; }
					x17 = (x0.wrapping_add((x14 as u64) as usize) as *const u32).read_unaligned();
					x18 = (x0.wrapping_add((x14.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned();
					let mut t7: bool = x17 != 3u32;
					if t7 {
						t7 = x17 != 4u32;
					}
					let mut t8: bool = t7;
					if t8 {
						t8 = x17 != 5u32;
					}
					if t8 {
						break 't6;
					}
					let t9 = ic0f7c4606b1d1be4(l, lid0, live, x0, x14, x8, 1u32);
					x19 = (x0.wrapping_add((x14.wrapping_add(28u32) as u64) as usize) as *const u32).read_unaligned() & (!t9);
					let mut t10: bool = x17 == 3u32;
					if t10 {
						t10 = (x18.wrapping_shr(16u32 as u32) & 1u32) == 0u32;
					}
					let mut t11: bool = t10;
					if t11 {
						t11 = (x18 & 255u32) == 255u32;
					}
					let mut t12: bool = t11;
					if t12 {
						let t13 = i88a97e9b578f12f3(l, lid0, live, x0, x14);
						t12 = !t13;
					}
					let mut t14: bool = t12;
					if t14 {
						t14 = x19 != 0u32;
					}
					let mut t15: bool = t14;
					if t15 {
						let t16 = ic0f7c4606b1d1be4(l, lid0, live, x0, x14, x8, 0u32);
						t15 = (t16 & x10) == x10;
					}
					if t15 {
						x11 = x11 | 1u32.wrapping_shl(x16.wrapping_sub(1u32) as u32);
					}
					x14 = ib9586f6cc7133904(l, lid0, live, x0, x14);
					let t17 = x16;
					x16 = x16.wrapping_add(1u32);
				}
			}
			(x0.wrapping_add((x3.wrapping_add(12u32) as u64) as usize) as *mut u32).write_unaligned((x7 & (!33423360u32)) | x11.wrapping_shl(17u32 as u32));
		}
		x3 = x5;
		let t18 = x4;
		x4 = x4.wrapping_add(1u32);
	}
}

/// `layer_serves`.
pub(super) unsafe fn i9d3d6e130e646e21(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u64, x2: u32) -> bool {
    let a0: u32 = (x0.wrapping_add(56usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(24usize) as *const *const u8).read_unaligned();
    let a2: *const u8 = (x0.wrapping_add(32usize) as *const *const u8).read_unaligned();
    let a3: u32 = (x0.wrapping_add(40usize) as *const u32).read_unaligned();
	let mut x3: bool = false;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: *const u8 = core::ptr::null();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: bool = false;
	let mut x11: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	if ((x2) == (0u32)) {
		res = 0i32 != 0;
		return res;
	}
	x3 = x2 <= a0;
	x4 = 0u32;
	loop {
		let mut t0: bool = x4 < x2;
		if t0 {
			t0 = x3;
		}
		if !t0 { break; }
		x3 = ((a1.wrapping_add((x4 as u64) as usize) as *const u8).read_unaligned() as u32) == ((x1.wrapping_shr((4u32.wrapping_mul(x4) as u64) as u32) as u32) & 15u32);
		let t1 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	if x3 {
		res = 1i32 != 0;
		return res;
	}
	let mut t2: bool = x2 == 1u32;
	if t2 {
		t2 = a2 != (0u64 as u64 as usize as *const u8);
	}
	let mut t3: bool = t2;
	if t3 {
		t3 = a3 != 2u32;
	}
	let mut t4: bool = t3;
	if t4 {
		let t5 = i628b15295eef7236(l, lid0, live, a2, (x1 as u32) & 15u32);
		t4 = t5 != (0u64 as u64 as usize as *const u8);
	}
	if t4 {
		res = 1i32 != 0;
		return res;
	}
	x5 = 0u32;
	x6 = i8eb4362199b4fe16(l, lid0, live, x0);
	't6: loop {
		if !(x5 < x6) { break; }
		x7 = ic74a0ba20f882411(l, lid0, live, x0, x5);
		x8 = (x7.wrapping_add(0usize) as *const u32).read_unaligned();
		x9 = (x7.wrapping_add(4usize) as *const u32).read_unaligned();
		let mut t7: bool = x9 == 2u32;
		if !t7 {
			t7 = x9 == 3u32;
		}
		let t8: i32;
		if t7 {
			t8 = (x8 >= x2) as i32;
		} else {
			let mut t9: bool = x9 == 0u32;
			if t9 {
				t9 = x8 == x2;
			}
			t8 = t9 as i32;
		}
		x10 = t8 != 0;
		x11 = 0u32;
		loop {
			let mut t10: bool = x11 < x2;
			if t10 {
				t10 = x10;
			}
			if !t10 { break; }
			let t11 = i5420a553dc7525b2(l, lid0, live, x7, x11);
			x10 = t11 == ((x1.wrapping_shr((4u32.wrapping_mul(x11) as u64) as u32) as u32) & 15u32);
			let t12 = x11;
			x11 = x11.wrapping_add(1u32);
		}
		if x10 {
			res = 1i32 != 0;
			return res;
		}
		let t13 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res = 0i32 != 0;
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

/// `wv_fits`.
pub(super) unsafe fn i9d9c3623d2e545e8(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: i64, x3: *const u8, x4: u32, x5: u32, x6: u32) -> R<2> {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10 = Z2;
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	x7 = ifb066e14d7cc12e7(l, lid0, splat(u32::MAX), x0, x5);
	x8 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), x0, x5);
	let t0 = ic956504c591253af(l, lid0, splat(u32::MAX), x1, x7, x6);
	let t1 = !t0;
	{
		let t2 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t1, t2, res);
		live = live & !t1;
	}
	if any(&live) {
		x9 = 0u32;
		let mut t3 = live;
		loop {
			let t4 = splat(if x9 < x8 { u32::MAX } else { 0 });
			t3 = t3 & t4;
			if !any(&t3) { break; }
			let mut t5 = Z2;
			let t6: R<2>;
			let t7 = bits(&t3);
			if t7.count_ones() <= 2 {
				let mut t8 = [0u32; 8];
				let mut t9 = t7;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = i810d499c41928af9(l, lid0, splat(u32::MAX), x5, x9);
					t8[j] = t10;
				}
				t6 = regs2(t8);
			} else {
				let t11 = i810d499c41928af9(l, lid0, t3, x5, x9);
				t6 = splat(t11);
			}
			x10 = t6;
			let t12 = ix_on(t3, x10);
			let t13 = ld_u32(x0 as *const u8, t12, 1);
			let t14 = splat(3u32);
			let t15 = ceq_r(t13, t14);
			let t16 = t3 & t15;
			if any(&t16) {
				let t17: R<4>;
				let t18 = bits(&t16);
				if t18.count_ones() <= 2 {
					let mut t19 = [0u32; 16];
					let mut t20 = t18;
					while t20 != 0 {
						let j = t20.trailing_zeros() as usize;
						t20 &= t20 - 1;
						let t21 = i7ffdc8a1cb4abf97(l, lid0, splat(u32::MAX), x0, x1, x2, x7, x6, x9);
						t19[j] = vgetq_lane_u32::<0>(t21[0]);
						t19[8 + j] = vgetq_lane_u32::<0>(t21[2]);
					}
					t17 = regs4(t19);
				} else {
					t17 = i7ffdc8a1cb4abf97(l, lid0, t16, x0, x1, x2, x7, x6, x9);
				}
				let t22 = splat(4u32);
				let t23 = x10 + t22;
				let t24 = ix_on(t16, t23);
				let t25 = ld_u32(x0 as *const u8, t24, 1);
				let t26: R<2> = R(core::array::from_fn(|r| vshlq_u32(t25[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
				let t27 = splat(255u32);
				let t28 = t26 & t27;
				let t29: R<4>;
				let t30 = bits(&t16);
				if t30.count_ones() <= 2 {
					let t31 = words2(t28);
					let mut t32 = [0u32; 16];
					let mut t33 = t30;
					while t33 != 0 {
						let j = t33.trailing_zeros() as usize;
						t33 &= t33 - 1;
						let t34 = i7ffdc8a1cb4abf97(l, lid0, splat(u32::MAX), x0, x1, x2, x7, x6, t31[j]);
						t32[j] = vgetq_lane_u32::<0>(t34[0]);
						t32[8 + j] = vgetq_lane_u32::<0>(t34[2]);
					}
					t29 = regs4(t32);
				} else {
					let t35 = splat64(x1 as usize as u64);
					let t36 = splat64(x2 as u64);
					let t37 = splat(x7);
					let t38 = splat(x6);
					t29 = i1b02496bc9307979(l, lid0, t16, x0, t35, t36, t37, t38, t28);
				}
				let t39 = ne64(t17, t29);
				let t40 = t16 & t39;
				{
					let t41 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = bsl_r(t40, t41, res);
					live = live & !t40;
				}
				let t42: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t16[r], live[r]), t5[r])));
				if any(&t42) {
					t5 = t5 | t42;
				}
			}
			let t43: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t3[r], live[r]), t5[r])));
			if any(&t43) {
				let t44: R<2>;
				let t45 = bits(&t43);
				if t45.count_ones() <= 2 {
					let t46 = words2(x10);
					let mut t47 = [0u32; 8];
					let mut t48 = t45;
					while t48 != 0 {
						let j = t48.trailing_zeros() as usize;
						t48 &= t48 - 1;
						let t49 = ib45829c242896b34(l, lid0, splat(u32::MAX), x0, t46[j]);
						t47[j] = if t49 { u32::MAX } else { 0 };
					}
					t44 = regs2(t47);
				} else {
					let t50 = splat64(x0 as usize as u64);
					t44 = i6fc59f1b4ef46230(l, lid0, t43, t50, x10);
				}
				let t51 = t43 & t44;
				let mut t52: R<2> = t44;
				if any(&t51) {
					let t53: R<4>;
					let t54 = bits(&t51);
					if t54.count_ones() <= 2 {
						let mut t55 = [0u32; 16];
						let mut t56 = t54;
						while t56 != 0 {
							let j = t56.trailing_zeros() as usize;
							t56 &= t56 - 1;
							let t57 = i7ffdc8a1cb4abf97(l, lid0, splat(u32::MAX), x0, x1, x2, x7, x6, x9);
							t55[j] = vgetq_lane_u32::<0>(t57[0]);
							t55[8 + j] = vgetq_lane_u32::<0>(t57[2]);
						}
						t53 = regs4(t55);
					} else {
						t53 = i7ffdc8a1cb4abf97(l, lid0, t51, x0, x1, x2, x7, x6, x9);
					}
					let t58: R<4>;
					let t59 = bits(&t51);
					if t59.count_ones() <= 2 {
						let t60 = words2(x10);
						let mut t61 = [0u32; 16];
						let mut t62 = t59;
						while t62 != 0 {
							let j = t62.trailing_zeros() as usize;
							t62 &= t62 - 1;
							let t63 = i0c51d6f7f200e446(l, lid0, splat(u32::MAX), x0, x1, x2, x3, x4, t60[j]);
							t61[j] = vgetq_lane_u32::<0>(t63[0]);
							t61[8 + j] = vgetq_lane_u32::<0>(t63[2]);
						}
						t58 = regs4(t61);
					} else {
						let t64 = splat64(x1 as usize as u64);
						let t65 = splat64(x2 as u64);
						let t66 = splat(x4);
						t58 = iead073cef3f67566(l, lid0, t51, x0, t64, t65, x3, t66, x10);
					}
					let t67 = ne64(t53, t58);
					t52 = bsl_r(t51, t67, t52);
				}
				let t68 = t43 & t52;
				{
					let t69 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = bsl_r(t68, t69, res);
					live = live & !t68;
				}
			}
			let t70 = t3 & live;
			let t71 = x9;
			x9 = x9.wrapping_add(1u32);
			t3 = t3 & live;
		}
		if any(&live) {
			let t72 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t72, res);
			live = live & !live;
		}
	}
	res
}

/// `ch_item_live`.
#[inline]
pub(super) unsafe fn i9d9c7bcfe8e9391c(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let mut t0: bool = (x0.wrapping_add((2656u32.wrapping_add(16u32.wrapping_mul(x1)).wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned() == 0u32;
	if t0 {
		t0 = (x0.wrapping_add((2656u32.wrapping_add(16u32.wrapping_mul(x1)).wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() > 0u32;
	}
	res = t0;
	return res;
}

/// `own_print`.
pub(super) unsafe fn i9db4fcff398bb2df(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<4>, x3: R<2>) -> R<2> {
	let mut x5: u32 = 0;
	let mut x4 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = splat64(2685821657736338717u64);
	x5 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x5);
		let t2 = clt_r(t1, x3);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = x2 + splat64((x5 as u64).wrapping_mul(4u64));
		let t4 = lda_u32(t3, t0);
		let t5 = if6a353ef6075ef4d(l, lid0, t0, x0b, x0i, x1, t4);
		let t6 = x4 ^ t5;
		let t7 = t6 * splat64(15485907386658061715u64);
		x4 = bsl_w(t0, t7, x4);
		let t8 = t0 & live;
		let t9 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	let t10 = shr64(x4, 56u64 as u32);
	res = lo(t10);
	return res;
}

/// `state_has`.
#[inline]
pub(super) unsafe fn i9e0890bf2a00ed63(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: u32, x2: u32, x3: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = id7d15ff9ae16096e(l, lid0, live, arg0, x1, x2, x3);
	let t1 = splat(4294967295u32);
	res = cne_r(t0, t1);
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

/// `k0_own`.
pub(super) unsafe fn i9e8dcb5503d33112(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> R<2> {
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x2 = i9b39d666f8901092(l, lid0, live, x0, x1);
	let t0 = splat(4294967295u32);
	let t1 = cne_r(x2, t0);
	let t2 = live & t1;
	let mut t3: R<2> = t1;
	if any(&t2) {
		let t4 = splat(24u32);
		let t5 = x2 + t4;
		let t6 = ix_on(t2, t5);
		let t7 = ld_u32(x0 as *const u8, t6, 1);
		let t8 = splat(9u32);
		let t9 = ceq_r(t7, t8);
		t3 = bsl_r(t2, t9, t3);
	}
	let mut t10 = Z2;
	let t11 = live & t3;
	let t12 = live & !t3;
	{
		t10 = bsl_r(t11, x2, t10);
	}
	{
		t10 = bsl_r(t12, t0, t10);
	}
	res = t10;
	return res;
}

/// `wv_given`.
pub(super) unsafe fn i9e906fb89f170cbf(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: *const u8, x2: R<2>) -> R<2> {
	let mut x6: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x7, mut x8] = [Z2; 5];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 120);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 120);
	let t5 = id903ea0259d66032(l, lid0, live, t4, x2);
	x3 = i1a46d011370c78c3(l, lid0, live, t2, t5);
	let t6 = splat(4294967295u32);
	let t7 = ceq_r(x3, t6);
	let t8 = live & !t7;
	let mut t9: R<2> = t7;
	if any(&t8) {
		let t10 = ix_on(t8, t0);
		let t11 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t10, 120);
		let t12 = ix_on(t8, t0);
		let t13 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t12, 120);
		let t14 = ix_on(t8, t0);
		let t15 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t14, 120);
		let t16: R<2>;
		let t17 = bits(&t8);
		if t17.count_ones() <= 2 {
			let t18 = words4(t13);
			let t19 = words2(t15);
			let mut t20 = [0u32; 8];
			let mut t21 = t17;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), ((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j], 1u32);
				t20[j] = t22;
			}
			t16 = regs2(t20);
		} else {
			let t23 = splat(1u32);
			t16 = i3440cf059c1b5924(l, lid0, t8, t13, t15, t23);
		}
		let t24: R<2> = lo(t16);
		let t25 = t11 + cat_w(t24, Z2);
		let t26 = lda_u32(t25, t8);
		let t27 = splat(8u32);
		let t28 = t27 * t26;
		let t29 = Z2;
		let t30 = t28 + t29;
		let t31 = splat(4u32);
		let t32 = t31 * t30;
		let t33 = splat(480u32);
		let t34 = t33 + t32;
		let t35 = ix_on(t8, t34);
		let t36 = ld_u32(x1 as *const u8, t35, 1);
		let t37 = cne_r(t36, x3);
		t9 = bsl_r(t8, t37, t9);
	}
	let t38 = live & !t9;
	let mut t39: R<2> = t9;
	if any(&t38) {
		let t40 = ix_on(t38, t0);
		let t41 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t40, 120);
		let t42 = ix_on(t38, t0);
		let t43 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t42, 120);
		let t44 = ix_on(t38, t0);
		let t45 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t44, 120);
		let t46: R<2>;
		let t47 = bits(&t38);
		if t47.count_ones() <= 2 {
			let t48 = words4(t43);
			let t49 = words2(t45);
			let mut t50 = [0u32; 8];
			let mut t51 = t47;
			while t51 != 0 {
				let j = t51.trailing_zeros() as usize;
				t51 &= t51 - 1;
				let t52 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), ((t48[8 + j] as u64) << 32 | t48[j] as u64) as usize as *const u8, t49[j], 1u32);
				t50[j] = t52;
			}
			t46 = regs2(t50);
		} else {
			let t53 = splat(1u32);
			t46 = i3440cf059c1b5924(l, lid0, t38, t43, t45, t53);
		}
		let t54: R<2> = lo(t46);
		let t55 = t41 + cat_w(t54, Z2);
		let t56 = lda_u32(t55, t38);
		let t57: R<2>;
		let t58 = bits(&t38);
		if t58.count_ones() <= 2 {
			let t59 = words2(t56);
			let mut t60 = [0u32; 8];
			let mut t61 = t58;
			while t61 != 0 {
				let j = t61.trailing_zeros() as usize;
				t61 &= t61 - 1;
				let t62: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
				let t63 = i2cc945b1e21eb147(l, lid0, splat(u32::MAX), t62, t59[j]);
				t60[j] = if t63 { u32::MAX } else { 0 };
			}
			t57 = regs2(t60);
		} else {
			t57 = i87979ca71af527ca(l, lid0, t38, x0b.wrapping_add(40u64 as usize), x0i, t56);
		}
		let t64 = !t57;
		t39 = bsl_r(t38, t64, t39);
	}
	let t65 = live & t39;
	{
		let t66 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t65, t66, res);
		live = live & !t65;
	}
	if any(&live) {
		let t67 = ix_on(live, t0);
		let t68 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t67, 120);
		let t69: R<2>;
		let t70 = bits(&live);
		if t70.count_ones() <= 2 {
			let t71 = words4(t68);
			let t72 = words2(x3);
			let mut t73 = [0u32; 8];
			let mut t74 = t70;
			while t74 != 0 {
				let j = t74.trailing_zeros() as usize;
				t74 &= t74 - 1;
				let t75 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t71[8 + j] as u64) << 32 | t71[j] as u64) as usize as *const u8, t72[j], 2u32);
				t73[j] = t75;
			}
			t69 = regs2(t73);
		} else {
			t69 = iac98e9ce7091c25a(l, lid0, live, t68, x3, 2u32);
		}
		x4 = t69;
		let t76 = ix_on(live, t0);
		let t77 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t76, 120);
		let t78 = ix_on(live, t0);
		let t79 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t78, 120);
		let t80 = ix_on(live, t0);
		let t81 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t80, 120);
		let t82: R<2>;
		let t83 = bits(&live);
		if t83.count_ones() <= 2 {
			let t84 = words4(t79);
			let t85 = words2(t81);
			let mut t86 = [0u32; 8];
			let mut t87 = t83;
			while t87 != 0 {
				let j = t87.trailing_zeros() as usize;
				t87 &= t87 - 1;
				let t88 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), ((t84[8 + j] as u64) << 32 | t84[j] as u64) as usize as *const u8, t85[j], 4u32);
				t86[j] = t88;
			}
			t82 = regs2(t86);
		} else {
			let t89 = splat(4u32);
			t82 = i3440cf059c1b5924(l, lid0, live, t79, t81, t89);
		}
		let t90: R<2> = lo(t82);
		let t91 = t77 + cat_w(t90, Z2);
		x5 = lda_u32(t91, live);
		let t92 = ceq_r(x4, t6);
		let t93 = live & t92;
		{
			let t94 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t93, t94, res);
			live = live & !t93;
		}
		if any(&live) {
			x6 = 0u32;
			let mut t95 = live;
			loop {
				let t96 = ix_on(t95, t0);
				let t97 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t96, 120);
				let t98: R<2>;
				let t99 = bits(&t95);
				if t99.count_ones() <= 2 {
					let t100 = words4(t97);
					let t101 = words2(x2);
					let mut t102 = [0u32; 8];
					let mut t103 = t99;
					while t103 != 0 {
						let j = t103.trailing_zeros() as usize;
						t103 &= t103 - 1;
						let t104 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), ((t100[8 + j] as u64) << 32 | t100[j] as u64) as usize as *const u8, t101[j]);
						t102[j] = t104;
					}
					t98 = regs2(t102);
				} else {
					t98 = icbe997ebadc373c4(l, lid0, t95, t97, x2);
				}
				let t105 = splat(x6);
				let t106 = clt_r(t105, t98);
				t95 = t95 & t106;
				if !any(&t95) { break; }
				let t107: R<2>;
				let t108 = bits(&t95);
				if t108.count_ones() <= 2 {
					let t109 = words2(x2);
					let mut t110 = [0u32; 8];
					let mut t111 = t108;
					while t111 != 0 {
						let j = t111.trailing_zeros() as usize;
						t111 &= t111 - 1;
						let t112 = i810d499c41928af9(l, lid0, splat(u32::MAX), t109[j], x6);
						t110[j] = t112;
					}
					t107 = regs2(t110);
				} else {
					let t113 = splat(x6);
					t107 = ia1359a0fdae0f49b(l, lid0, t95, x2, t113);
				}
				x7 = t107;
				let t114 = ix_on(t95, t0);
				let t115 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t114, 120);
				let t116: R<2> = lo(x7);
				let t117 = t115 + cat_w(t116, Z2);
				x8 = lda_u32(t117, t95);
				let t118 = splat(3u32);
				let t119 = ceq_r(x8, t118);
				let t120 = t95 & t119;
				let mut t121: R<2> = t119;
				if any(&t120) {
					let t122 = ix_on(t120, t0);
					let t123 = ld_u64(x0b as *const u8, t122, 120);
					let t124 = ix_on(t120, t0);
					let t125 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t124, 120);
					let t126 = splat(x6);
					let t127 = i4676da23e769e1d0(l, lid0, t120, t123, t125, x3, x4, x5, t126);
					let t128 = ix_on(t120, t0);
					let t129 = ld_u64(x0b as *const u8, t128, 120);
					let t130 = ix_on(t120, t0);
					let t131 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t130, 120);
					let t132 = ix_on(t120, t0);
					let t133 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t132, 120);
					let t134 = splat(4u32);
					let t135 = x7 + t134;
					let t136: R<2> = lo(t135);
					let t137 = t133 + cat_w(t136, Z2);
					let t138 = lda_u32(t137, t120);
					let t139: R<2> = R(core::array::from_fn(|r| vshlq_u32(t138[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
					let t140 = splat(255u32);
					let t141 = t139 & t140;
					let t142 = i4676da23e769e1d0(l, lid0, t120, t129, t131, x3, x4, x5, t141);
					let t143 = ne64(t127, t142);
					t121 = bsl_r(t120, t143, t121);
				}
				let t144 = t95 & t121;
				{
					let t145 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = bsl_r(t144, t145, res);
					live = live & !t144;
				}
				let t146 = t95 & live;
				if any(&t146) {
					let t147 = splat(4u32);
					let t148 = ceq_r(x8, t147);
					let t149 = splat(5u32);
					let t150 = ceq_r(x8, t149);
					let t151 = t148 | t150;
					let t152 = t146 & t151;
					let mut t153: R<2> = t151;
					if any(&t152) {
						let t154 = ix_on(t152, t0);
						let t155 = ld_u64(x0b as *const u8, t154, 120);
						let t156 = ix_on(t152, t0);
						let t157 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t156, 120);
						let t158 = splat(x6);
						let t159 = i4676da23e769e1d0(l, lid0, t152, t155, t157, x3, x4, x5, t158);
						let t160 = ix_on(t152, t0);
						let t161 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t160, 120);
						let t162: R<4>;
						let t163 = bits(&t152);
						if t163.count_ones() <= 2 {
							let t164 = words4(t161);
							let t165 = words2(x7);
							let mut t166 = [0u32; 16];
							let mut t167 = t163;
							while t167 != 0 {
								let j = t167.trailing_zeros() as usize;
								t167 &= t167 - 1;
								let t168 = i9c44fd97a340ad79(l, lid0, splat(u32::MAX), ((t164[8 + j] as u64) << 32 | t164[j] as u64) as usize as *const u8, t165[j]);
								let t169: u64 = t168 as u64;
								t166[j] = t169 as u32;
								t166[8 + j] = (t169 >> 32) as u32;
							}
							t162 = regs4(t166);
						} else {
							t162 = i4cd05dd80ba711de(l, lid0, t152, t161, x7);
						}
						let t170 = ne64(t159, t162);
						t153 = bsl_r(t152, t170, t153);
					}
					let t171 = t146 & t153;
					{
						let t172 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = bsl_r(t171, t172, res);
						live = live & !t171;
					}
				}
				let t173 = t95 & live;
				let t174 = x6;
				x6 = x6.wrapping_add(1u32);
				t95 = t95 & live;
			}
			if any(&live) {
				let t175 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(live, t175, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `k0_name`.
pub(super) unsafe fn i9ed6e7fc29cb6299(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32) -> R<2> {
	let mut x3: u32 = 0;
	let mut x4 = Z2;
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	let t0 = i5f254c85d9d175fc(l, lid0, splat(u32::MAX), x1);
	let t1 = ib316ba7b47acd3cf(l, lid0, splat(u32::MAX), x1, t0.wrapping_sub(31u32).wrapping_add(x2));
	let t2 = i701a0479915b7a21(l, lid0, splat(u32::MAX), t1.as_ptr());
	x4 = ib8a82b4c0c141550(l, lid0, splat(u32::MAX), x0, t1.as_ptr(), t2);
	let t3 = splat(4294967295u32);
	let t4 = ceq_r(x4, t3);
	let mut t5 = Z2;
	let t6 = !t4;
	{
		let t7 = Z2;
		t5 = bsl_r(t4, t7, t5);
	}
	{
		t5 = bsl_r(t6, x4, t5);
	}
	res = t5;
	return res;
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

/// `replace_rows_replace_inner`.
pub(super) unsafe fn i9f095f74b44a2752(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x15_0: u32 = 0;
	let mut x15_4: u32 = 0;
	let mut x15_8: u64 = 0;
	let mut x15_16: u32 = 0;
	let mut x15_20: u32 = 0;
	let mut x15_24: u32 = 0;
	let mut x15_28: u32 = 0;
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
	x15_0 = (arg2 as *const u32).read_unaligned();
	x15_4 = (arg2.wrapping_add(4) as *const u32).read_unaligned();
	x15_8 = (arg2.wrapping_add(8) as *const u64).read_unaligned();
	x15_16 = (arg2.wrapping_add(16) as *const u32).read_unaligned();
	x15_20 = (arg2.wrapping_add(20) as *const u32).read_unaligned();
	x15_24 = (arg2.wrapping_add(24) as *const u32).read_unaligned();
	x15_28 = (arg2.wrapping_add(28) as *const u32).read_unaligned();
	let mut t15 = [0u8; 32];
	(t15.as_mut_ptr().add(0) as *mut u32).write_unaligned(x15_0);
	(t15.as_mut_ptr().add(4) as *mut u32).write_unaligned(x15_4);
	(t15.as_mut_ptr().add(8) as *mut u64).write_unaligned(x15_8);
	(t15.as_mut_ptr().add(16) as *mut u32).write_unaligned(x15_16);
	(t15.as_mut_ptr().add(20) as *mut u32).write_unaligned(x15_20);
	(t15.as_mut_ptr().add(24) as *mut u32).write_unaligned(x15_24);
	(t15.as_mut_ptr().add(28) as *mut u32).write_unaligned(x15_28);
	let t16 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	i112909fbd6d6a272(l, lid0, arg0, t15.as_ptr(), t16.wrapping_add(x15_8 as usize), t17, x9, x10, arg8, arg8_x7);
}

/// `wv_map_set`.
pub(super) unsafe fn i9f17786d2a79483d(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: R<4>, x4: R<2>, x5b: *const u8, x5i: u32, x6: R<2>, x7: R<2>, x8: R<2>) {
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
				let t25 = i1791974d6f570577(l, lid0, t21, t23, t24, x2, x4, x13, x5b, x5i, x6);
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

/// `wv_live`.
pub(super) unsafe fn i9f33d5e2d94e8cc3(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<2> {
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
					let t13 = i7da9cde435c5ddae(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j]);
					t11[j] = vgetq_lane_u32::<0>(t13[0]);
				}
				t7 = regs2(t11);
			} else {
				t7 = ifba2ebb051417312(l, lid0, t6, x0, x2);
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
						let t24 = ia8755e6bcf41cdcd(l, lid0, splat(u32::MAX), ((t20[8 + j] as u64) << 32 | t20[j] as u64) as usize as *const u8, t21[j]);
						t22[j] = vgetq_lane_u32::<0>(t24[0]);
					}
					t18 = regs2(t22);
				} else {
					t18 = iaf0770190a521fdb(l, lid0, t16, x0, x2);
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
						let t36 = ide0b91f5240ed81a(l, lid0, splat(u32::MAX), ((t32[8 + j] as u64) << 32 | t32[j] as u64) as usize as *const u8, t33[j]);
						t34[j] = vgetq_lane_u32::<0>(t36[0]);
					}
					t30 = regs2(t34);
				} else {
					t30 = i2ec516cdbf5d05e8(l, lid0, t29, x0, x2);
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
							let t45 = ia8755e6bcf41cdcd(l, lid0, splat(u32::MAX), ((t41[8 + j] as u64) << 32 | t41[j] as u64) as usize as *const u8, t42[j]);
							t43[j] = vgetq_lane_u32::<0>(t45[0]);
						}
						t39 = regs2(t43);
					} else {
						t39 = iaf0770190a521fdb(l, lid0, t37, x0, x2);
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
						let t63 = i0290408561fa9b4b(l, lid0, t62, x0, x2, &mut x3);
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
									let t73 = i5d8f2ef0a7c5d675(l, lid0, ((t68[8 + j] as u64) << 32 | t68[j] as u64) as usize as *const u8, t69[j], t72);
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
								t66 = i7d77d83421986c31(l, lid0, t64, x0, x2, t79);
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

/// `wv_count_before`.
pub(super) unsafe fn i9fa79e2e5708fe68(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: R<2>, x4: R<2>, x5: R<2>) -> R<4> {
	let [mut x6, mut x7] = [Z2; 2];
	let mut live = k;
	let mut res = Z4;
	let t0 = splat64(x1 as usize as u64);
	x6 = iac98e9ce7091c25a(l, lid0, live, t0, x5, 2u32);
	x7 = ic07e8cda5745deae(l, lid0, live, arg0, x2, x3, x4, x6);
	let t1 = splat(4294967295u32);
	let t2 = ceq_r(x7, t1);
	let mut t3 = Z4;
	let t4 = live & t2;
	let t5 = live & !t2;
	{
		let t6 = splat64(0i64 as u64);
		t3 = bsl_w(t4, t6, t3);
	}
	if any(&t5) {
		let t7 = splat64(arg0 as usize as u64);
		let t8 = i6fd4fd02b9903dc0(l, lid0, t5, t7, x6, x7, x4);
		t3 = bsl_w(t5, t8, t3);
	}
	res = t3;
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

/// `wave_retract_write_items_inner`.
pub(super) unsafe fn ia00306e50d83ee68(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i572007173314cc42(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i572007173314cc42(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `own_of`.
pub(super) unsafe fn ia03c8e1ff5d46667(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: *const u8) -> [[u8; 80]; 8] {
	let mut x2 = [[0u8; 80]; 8];
	let mut live = k;
	let mut res: [[u8; 80]; 8] = [[0u8; 80]; 8];
	if !any(&live) { return res; }
	let t0 = splat64(x1 as usize as u64);
	let t1 = iota(0u32);
	let t2 = words2(t1);
	stj_u64(live, t0, |j| ((x2.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 80));
	let t3 = id485d043f084d5f2(l, lid0, live, 560u32);
	let t4 = splat64(x1.wrapping_add((t3 as u64) as usize) as usize as u64);
	let t5 = words2(t1);
	stj_u64(live, t4, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t5[j] as usize * 80));
	let t6 = splat((x1.wrapping_add(336usize) as *const u64).read_unaligned() as u32);
	let t7 = words2(t1);
	stj_u32(live, t6, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t7[j] as usize * 80));
	let t8 = iota(x0i);
	let t9 = ix_on(live, t8);
	let t10 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t9, 48);
	let t11 = ia57580007c500a69(l, lid0, live, x1, t10);
	let t12 = ix_on(live, t1);
	let t13 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(60u64 as usize) as *const u8, t12, 64);
	let t14 = words2(t1);
	stj_u32(live, t13, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(20u64 as usize) as *mut u8).add(t14[j] as usize * 80));
	let t15 = ix_on(live, t8);
	let t16 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t15, 48);
	let t17 = t16 + splat64(12u64);
	let t18 = lda_u32(t17, live);
	let t19 = Z2;
	let t20 = cne_r(t18, t19);
	let t21: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t20[r])));
	let t22 = words2(t1);
	stj_u8(live, t21, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t22[j] as usize * 80));
	let t23 = words2(live);
	for j in 0..8 { if t23[j] != 0 { core::ptr::copy((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(48)), ((x2.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 48); } }
	for j in 0..8 { { res[j] = (((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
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

/// `consolidate_rowsout_items_inner`.
pub(super) unsafe fn ia07c4a799665ad9e(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i41020981979d7b81(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i41020981979d7b81(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `po_line`.
pub(super) unsafe fn ia0b009948342951a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: R<2>, x6: u64) {
	let mut x14: u32 = 0;
	let mut x38: u32 = 0;
	let [mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x21, mut x22, mut x23, mut x24, mut x25, mut x26, mut x27, mut x28, mut x29, mut x30, mut x31, mut x32, mut x33, mut x35, mut x36, mut x37, mut x39] = [Z2; 24];
	let [mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x34] = [Z4; 7];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(4u32);
	let t1 = t0 * x5;
	let t2 = splat((x1.wrapping_add(488usize) as *const u32).read_unaligned());
	let t3 = t2 + t1;
	let t4 = ix_on(live, t3);
	x7 = ld_u32(x1 as *const u8, t4, 1);
	let t5 = splat(1704u32);
	let t6 = t5 * x5;
	let t7 = splat(336u32);
	x8 = t7 + t6;
	let t8 = splat(16u32);
	let t9 = x7 + t8;
	let t10 = ix_on(live, t9);
	x9 = ld_u32(x1 as *const u8, t10, 1);
	let t11 = splat(20u32);
	let t12 = x7 + t11;
	let t13 = ix_on(live, t12);
	x10 = ld_u32(x1 as *const u8, t13, 1);
	let t14 = splat(36u32);
	let t15 = x7 + t14;
	let t16 = ix_on(live, t15);
	x11 = ld_u32(x1 as *const u8, t16, 1);
	let t17 = splat(40u32);
	let t18 = x7 + t17;
	let t19 = ix_on(live, t18);
	x12 = ld_u32(x1 as *const u8, t19, 1);
	let t20 = splat(416u32);
	let t21 = x8 + t20;
	let t22 = ix_on(live, t21);
	x13 = ld_u32(x2 as *const u8, t22, 1);
	let t23 = x8 + t20;
	let t24 = Z2;
	let t25 = words2(t23);
	stj_u32(live, t24, |j| (x2 as *mut u8).add(t25[j] as usize * 1));
	let t26 = ceq_r(x10, t24);
	let t27 = live & !t26;
	let mut t28: R<2> = t26;
	if any(&t27) {
		let t29 = t8 * x11;
		let t30 = splat(2656u32);
		let t31 = t30 + t29;
		let t32 = splat(12u32);
		let t33 = t31 + t32;
		let t34 = ix_on(t27, t33);
		let t35 = ld_u32(x1 as *const u8, t34, 1);
		let t36 = cne_r(t35, t24);
		t28 = bsl_r(t27, t36, t28);
	}
	let t37 = live & t28;
	if any(&t37) {
		let t38 = x8 + t8;
		let t39 = words2(t38);
		stj_u32(t37, t24, |j| (x2 as *mut u8).add(t39[j] as usize * 1));
		live = live & !t37;
	}
	if any(&live) {
		let t40 = i10a66d6e9c5b2552(l, lid0, live, x0, x1, x3, x2, x5, x7);
		let t41 = splat(4294967295u32);
		let t42 = ceq_r(x9, t41);
		let mut t43 = Z4;
		let t44 = live & t42;
		let t45 = live & !t42;
		{
			let t46 = splat64(0u64);
			t43 = bsl_w(t44, t46, t43);
		}
		{
			let t47: R<2> = lo(x9);
			let t48 = shlv64(splat64(1u64), t47);
			t43 = bsl_w(t45, t48, t43);
		}
		x15 = t43;
		let t49 = splat(420u32);
		let t50 = x8 + t49;
		let t51 = ix_on(live, t50);
		let t52 = ld_u32(x2 as *const u8, t51, 1);
		x16 = cat_w(lo(t52), Z2);
		let t53 = eq64(x16, splat64(0u64));
		let t54 = live & t53;
		{
			let t55 = splat64(1u64);
			x16 = bsl_w(t54, t55, x16);
		}
		let t56 = splat64(0u64);
		x17 = t56;
		x18 = t56;
		x19 = t56;
		x20 = t56;
		x22 = t24;
		x23 = t24;
		x24 = t24;
		x25 = t24;
		x26 = t24;
		x27 = t24;
		x28 = t24;
		x29 = t24;
		if ((x6) != (0u64)) {
			i45a3b1fa6d0b1a77(l, lid0, live, x2, x8, x6, x5);
			x21 = t0;
		} else {
			let t57 = t40.as_ptr() as *const u8;
			let t58 = 0i32 != 0;
			x30 = i378d406b0bb767f2(l, lid0, live, x0, t57, 0u32, x15, t24, &mut x18, &mut x26, x2, t58, &mut x23);
			let t59 = live & x30;
			let mut t60: R<2> = x30;
			if any(&t59) {
				let t61 = splat(1u32);
				let t62 = t40.as_ptr() as *const u8;
				let t63 = 0i32 != 0;
				let t64 = i378d406b0bb767f2(l, lid0, t59, x0, t62, 0u32, x15, t61, &mut x19, &mut x27, x2, t63, &mut x24);
				t60 = bsl_r(t59, t64, t60);
			}
			x31 = t60;
			let t65 = !x30;
			let t66 = !x31;
			let t67 = t65 | t66;
			let t68 = live & t67;
			{
				let t69 = bits(&t68);
				if t69.count_ones() <= 2 {
					let t70 = words2(x8);
					let mut t71 = t69;
					while t71 != 0 {
						let j = t71.trailing_zeros() as usize;
						t71 &= t71 - 1;
						if464055420a9151c(l, lid0, splat(u32::MAX), x2, t70[j]);
					}
				} else {
					ie8d03947708eac90(l, lid0, t68, x2, x8);
				}
				x18 = bsl_w(t68, t56, x18);
				let t72 = splat(3u32);
				x21 = bsl_r(t68, t72, x21);
			}
			let t73 = live & !t67;
			if any(&t73) {
				let t74: R<2>;
				let t75 = bits(&t73);
				if t75.count_ones() <= 2 {
					let t76 = words2(x27);
					let t77 = words4(x19);
					let t78 = words2(x26);
					let t79 = words4(x18);
					let mut t80 = [0u32; 8];
					let mut t81 = t75;
					while t81 != 0 {
						let j = t81.trailing_zeros() as usize;
						t81 &= t81 - 1;
						let t82 = i87327cd8dd0f58b9(l, lid0, splat(u32::MAX), t76[j], (t77[8 + j] as u64) << 32 | t77[j] as u64, t78[j], (t79[8 + j] as u64) << 32 | t79[j] as u64);
						t80[j] = if t82 { u32::MAX } else { 0 };
					}
					t74 = regs2(t80);
				} else {
					t74 = id97e938e9bdbf24a(l, lid0, t73, x27, x19, x26, x18);
				}
				x32 = t74;
				let mut t83 = Z2;
				let t84 = t73 & x32;
				let t85 = t73 & !x32;
				{
					let t86 = splat(1u32);
					t83 = bsl_r(t84, t86, t83);
				}
				{
					t83 = bsl_r(t85, t24, t83);
				}
				x33 = t83;
				let mut t87 = Z4;
				let t88 = t73 & x32;
				let t89 = t73 & !x32;
				{
					t87 = bsl_w(t88, x19, t87);
				}
				{
					t87 = bsl_w(t89, x18, t87);
				}
				x34 = t87;
				let mut t90 = Z2;
				let t91 = t73 & x32;
				let t92 = t73 & !x32;
				{
					t90 = bsl_r(t91, x27, t90);
				}
				{
					t90 = bsl_r(t92, x26, t90);
				}
				x35 = t90;
				let mut t93 = Z2;
				let t94 = t73 & x32;
				let t95 = t73 & !x32;
				{
					let t96 = splat(2u32);
					t93 = bsl_r(t94, t96, t93);
				}
				{
					let t97 = splat(1u32);
					t93 = bsl_r(t95, t97, t93);
				}
				x21 = bsl_r(t73, t93, x21);
				let t98 = splat(2u32);
				let t99 = ceq_r(x13, t98);
				let t100 = t73 & !t99;
				let mut t101: R<2> = t99;
				if any(&t100) {
					let t102 = shr64(x19, 16u64 as u32);
					let t103: R<4>;
					let t104 = bits(&t100);
					if t104.count_ones() <= 2 {
						let t105 = words4(t102);
						let t106 = words4(x16);
						let mut t107 = [0u32; 16];
						let mut t108 = t104;
						while t108 != 0 {
							let j = t108.trailing_zeros() as usize;
							t108 &= t108 - 1;
							let t109 = ie97479e23b5acb05(l, lid0, splat(u32::MAX), (t105[8 + j] as u64) << 32 | t105[j] as u64, (t106[8 + j] as u64) << 32 | t106[j] as u64);
							let t110: u64 = t109;
							t107[j] = t110 as u32;
							t107[8 + j] = (t110 >> 32) as u32;
						}
						t103 = regs4(t107);
					} else {
						t103 = ifa48334e9f5ddb03(l, lid0, t100, t102, x16);
					}
					let t111 = ge64(t103, splat64(250u64));
					t101 = bsl_r(t100, t111, t101);
				}
				let t112 = t73 & t101;
				let mut t113: R<2> = t101;
				if any(&t112) {
					let t114 = splat(114704u32);
					let t115 = t114 * x5;
					let t116 = splat(320u32);
					let t117 = t116 + t115;
					let t118 = i41d54d6fed319aaa(l, lid0, t112, x0, t40.as_ptr() as *const u8, 0u32, x15, x4, t117, x2);
					t113 = bsl_r(t112, t118, t113);
				}
				let t119 = t73 & t113;
				let mut t120: R<2> = t113;
				if any(&t119) {
					let t121 = t40.as_ptr() as *const u8;
					let t122 = 0i32 != 0;
					let t123 = i378d406b0bb767f2(l, lid0, t119, x0, t121, 0u32, x15, t98, &mut x20, &mut x28, x2, t122, &mut x25);
					t120 = bsl_r(t119, t123, t120);
				}
				let t124 = t73 & t120;
				let mut t125: R<2> = t120;
				if any(&t124) {
					let t126: R<2>;
					let t127 = bits(&t124);
					if t127.count_ones() <= 2 {
						let t128 = words2(x28);
						let t129 = words4(x20);
						let t130 = words2(x35);
						let t131 = words4(x34);
						let mut t132 = [0u32; 8];
						let mut t133 = t127;
						while t133 != 0 {
							let j = t133.trailing_zeros() as usize;
							t133 &= t133 - 1;
							let t134 = i87327cd8dd0f58b9(l, lid0, splat(u32::MAX), t128[j], (t129[8 + j] as u64) << 32 | t129[j] as u64, t130[j], (t131[8 + j] as u64) << 32 | t131[j] as u64);
							t132[j] = if t134 { u32::MAX } else { 0 };
						}
						t126 = regs2(t132);
					} else {
						t126 = id97e938e9bdbf24a(l, lid0, t124, x28, x20, x35, x34);
					}
					t125 = bsl_r(t124, t126, t125);
				}
				let t135 = t73 & t125;
				{
					x33 = bsl_r(t135, t98, x33);
					let t136 = splat(5u32);
					x21 = bsl_r(t135, t136, x21);
				}
				let t137 = t40.as_ptr() as *const u8;
				let t138 = 1i32 != 0;
				let t139 = i378d406b0bb767f2(l, lid0, t73, x0, t137, 0u32, x15, x33, &mut x17, &mut x29, x2, t138, &mut x22);
			}
		}
		let t140 = shr64(x17, 16u64 as u32);
		let t141 = x8 + t24;
		let t142 = words2(t141);
		stj_u64(live, t140, |j| (x2 as *mut u8).add(t142[j] as usize * 1));
		let t143 = shr64(x18, 16u64 as u32);
		let t144 = splat(8u32);
		let t145 = x8 + t144;
		let t146 = words2(t145);
		stj_u64(live, t143, |j| (x2 as *mut u8).add(t146[j] as usize * 1));
		let t147 = x8 + t8;
		let t148 = words2(t147);
		stj_u32(live, x21, |j| (x2 as *mut u8).add(t148[j] as usize * 1));
		let t149 = x8 + t11;
		let t150 = words2(t149);
		stj_u32(live, x22, |j| (x2 as *mut u8).add(t150[j] as usize * 1));
		let t151 = splat(44u32);
		let t152 = x7 + t151;
		let t153 = ix_on(live, t152);
		x36 = ld_u32(x1 as *const u8, t153, 1);
		let t154 = splat(48u32);
		x37 = x7 + t154;
		x38 = 0u32;
		let mut t155 = live;
		loop {
			let t156 = bits(&t155);
			if t156.count_ones() <= 2 {
				let mut t157 = t156;
				while t157 != 0 {
					let j = t157.trailing_zeros() as usize;
					t157 &= t157 - 1;
					let t158 = words2(x7);
					let mut x7_j: u32 = t158[j];
					let t159 = words2(x37);
					let mut x37_j: u32 = t159[j];
					let mut x38_j: u32 = x38;
					loop {
						if !(x38_j < (x1.wrapping_add((x7_j.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned()) { break; }
						x37_j = x37_j.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul((x1.wrapping_add((x37_j.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned()))));
						let t160 = x38_j;
						x38_j = x38_j.wrapping_add(1u32);
					}
					let mut t161 = words2(x37);
					t161[j] = x37_j as u32;
					x37 = regs2(t161);
				}
				break;
			}
			let t162 = splat(24u32);
			let t163 = x7 + t162;
			let t164 = ix_on(t155, t163);
			let t165 = ld_u32(x1 as *const u8, t164, 1);
			let t166 = splat(x38);
			let t167 = clt_r(t166, t165);
			t155 = t155 & t167;
			if !any(&t155) { break; }
			let t168 = x37 + t144;
			let t169 = ix_on(t155, t168);
			let t170 = ld_u32(x1 as *const u8, t169, 1);
			let t171 = t0 * t170;
			let t172 = t144 + t171;
			let t173 = t0 * t172;
			let t174 = x37 + t173;
			x37 = bsl_r(t155, t174, x37);
			let t175 = t155 & live;
			let t176 = x38;
			x38 = x38.wrapping_add(1u32);
		}
		let t177 = splat(12u32);
		let t178 = x37 + t177;
		let t179 = ix_on(live, t178);
		let t180 = ld_u32(x1 as *const u8, t179, 1);
		let t181 = splat(16777216u32);
		x39 = t180 & t181;
		let t182 = splat(24u32);
		let t183 = x8 + t182;
		let t184 = i8a9bdb876a4a8095(l, lid0, live, x0, x1, x11, x12, x7, x2, t183, 1i32 != 0);
		let t185 = cne_r(t184, t24);
		let t186 = live & t185;
		if any(&t186) {
			let t187 = x8 + t182;
			let t188 = i8a9bdb876a4a8095(l, lid0, t186, x0, x1, x11, x12, x7, x2, t187, 0i32 != 0);
			let t189 = x8 + t8;
			let t190 = splat(3u32);
			let t191 = words2(t189);
			stj_u32(t186, t190, |j| (x2 as *mut u8).add(t191[j] as usize * 1));
		}
		let t192 = x7 + t151;
		let t193 = words2(t192);
		stj_u32(live, x36, |j| (x1 as *mut u8).add(t193[j] as usize * 1));
		let t194 = x37 + t177;
		let t195 = ix_on(live, t194);
		let t196 = ld_u32(x1 as *const u8, t195, 1);
		let t197 = t196 | x39;
		let t198 = words2(t194);
		stj_u32(live, t197, |j| (x1 as *mut u8).add(t198[j] as usize * 1));
	}
}

/// `layer_reading`.
pub(super) unsafe fn ia0b44ea8f6c3a923(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: u32, x2: &mut [R<4>; 3]) -> R<2> {
	let [mut x3, mut x4] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	let t0 = i95b7b1a4dba09098(l, lid0, live, x0b, x0i, x1, &mut x3, &mut x4);
	let t1 = live & t0;
	let mut t2: R<2> = t0;
	if any(&t1) {
		let t3 = iota(x0i);
		let t4 = ix_on(t1, t3);
		let t5 = ld_u64(x0b as *const u8, t4, 80);
		let t6 = i4bfb639dc8479bf4(l, lid0, t1, t5, x3, x4, &mut (*x2));
		t2 = bsl_r(t1, t6, t2);
	}
	res = t2;
	return res;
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

/// `phase_ixhash`.
pub(super) unsafe fn ia16c03e2c7f14445(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: u32) {
	let mut x4 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t1, 312);
	let t3 = iota(x3);
	let mut t4x = [0u32; 8];
	let mut t4y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t4x.as_mut_ptr().add(4 * r), t3[r]); vst1q_u32(t4y.as_mut_ptr().add(4 * r), t2[r]); }
	for j in 0..8 { t4x[j] = (t4x[j] as u32).checked_div(t4y[j] as u32).unwrap_or(0) as u32; }
	x4 = R([vld1q_u32(t4x.as_ptr().add(0)), vld1q_u32(t4x.as_ptr().add(4))]);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x2b as *const u8, t5, 312);
	let t7 = cge_r(x4, t6);
	let t8 = live & !t7;
	let mut t9: R<2> = t7;
	if any(&t8) {
		let t10: R<2>;
		let t11 = bits(&t8);
		if t11.count_ones() <= 2 {
			let t12 = words2(x4);
			let mut t13 = [0u32; 8];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i484e05a42db164fa(l, lid0, splat(u32::MAX), x0, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(312)), t12[j]);
				t13[j] = if t15 { u32::MAX } else { 0 };
			}
			t10 = regs2(t13);
		} else {
			t10 = i102e6ccedea24673(l, lid0, t8, x0, x2b, x2i, x4);
		}
		t9 = bsl_r(t8, t10, t9);
	}
	let mut t16 = Z4;
	let t17 = live & t9;
	let t18 = live & !t9;
	{
		let t19 = splat64(0u64);
		t16 = bsl_w(t17, t19, t16);
	}
	if any(&t18) {
		let t20 = ix_on(t18, t0);
		let t21 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t20, 312);
		let mut t22x = [0u32; 8];
		let mut t22y = [0u32; 8];
		for r in 0..2 { vst1q_u32(t22x.as_mut_ptr().add(4 * r), t3[r]); vst1q_u32(t22y.as_mut_ptr().add(4 * r), t21[r]); }
		for j in 0..8 { t22x[j] = (t22x[j] as u32).checked_rem(t22y[j] as u32).unwrap_or(0) as u32; }
		let t23: R<2> = R([vld1q_u32(t22x.as_ptr().add(0)), vld1q_u32(t22x.as_ptr().add(4))]);
		let t24: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(312))));
		let t25: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(312))));
		let t26 = cat_w(lo(t24), lo(t25));
		let t27 = splat64(x2b.wrapping_add(56u64 as usize) as usize as u64) + t26;
		let t28 = cat_w(lo(t27), hi(t27));
		let t29: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(x4[r])));
		let t30: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(x4[r])));
		let t31 = cat_w(t29, t30);
		let t32 = t28 + t31;
		let t33: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(312))));
		let t34: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(312))));
		let t35 = cat_w(lo(t33), lo(t34));
		let t36 = splat64(x2b.wrapping_add(16u64 as usize) as usize as u64) + t35;
		let t37 = cat_w(lo(t36), hi(t36));
		let t38: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x4[r])));
		let t39: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x4[r])));
		let t40 = cat_w(t38, t39);
		let t41 = t37 + t40;
		let t42 = lda_u32(t41, t18);
		let t43 = iaffc621f40ccf653(l, lid0, t18, x2b.wrapping_add(232u64 as usize), x2i, t23, t32, t42);
		t16 = bsl_w(t18, t43, t16);
	}
	let t44 = iota(x1i);
	let t45 = ix_on(live, t44);
	let t46 = ld_u64(x1b as *const u8, t45, 104);
	let t47 = ix_on(live, t44);
	let t48 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t47, 104);
	let t49: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x3.wrapping_mul(8u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32))));
	let t50 = t48 + t49;
	let t51: R<2> = lo(t50);
	let t52 = t46 + cat_w(t51, Z2);
	sta_u64(t52, live, t16);
}

