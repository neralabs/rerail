//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `intern_scan_inner`.
pub(super) unsafe fn iba7bac031ce50223(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let t19 = i4dba60c571212b6a(l, lid0, splat(u32::MAX), t18.as_ptr());
	let t20 = i321969ec677cac39(l, lid0, splat(u32::MAX), t17.as_ptr(), t18.as_ptr(), t19);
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
			let t48 = ia09b9f3d48dad4c3(l, lid0, t47, t15.as_ptr(), x17, x18, x22, x32);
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
					let t91 = i4dba60c571212b6a(l, lid0, splat(u32::MAX), t90);
					t88[j] = vgetq_lane_u32::<0>(t91[0]);
					t88[8 + j] = vgetq_lane_u32::<0>(t91[2]);
				}
				t86 = regs4(t88);
			} else {
				t86 = i92e04dbaf0be5e16(l, lid0, t73, t75.as_ptr() as *const u8, 0u32);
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
					let t113 = i4b62cc365a9eee01(l, lid0, splat(u32::MAX), t17.as_ptr(), t112, (t109[8 + j] as u64) << 32 | t109[j] as u64);
					t110[j] = vgetq_lane_u32::<0>(t113[0]);
				}
				t107 = regs2(t110);
			} else {
				t107 = i0fe92a222daf68b8(l, lid0, t94, t17.as_ptr(), t96.as_ptr() as *const u8, 0u32, x34);
			}
			t93 = bsl_r(t94, t107, t93);
		}
		{
			t93 = bsl_r(t95, t21, t93);
		}
		x35 = t93;
		let t114 = x33_24 & x33_25;
		let t115 = ceq_r(x35, t21);
		x36 = t114 & t115;
		let mut t116 = Z2;
		let t117 = t31 & x36;
		let t118 = t31 & !x36;
		{
			t116 = bsl_r(t117, x32, t116);
		}
		{
			t116 = bsl_r(t118, t21, t116);
		}
		if ((x9.wrapping_mul(2u32)) as u64) + 7 * ((2u32) as u64) <= u32::MAX as u64 {
			let t119 = (arg8_x7 as *mut u32).add(x9.wrapping_mul(2u32) as usize);
			let t120 = 2u32 as usize;
			stj_u32(t31, t116, |j| t119.add(j * t120) as *mut u8);
		} else {
			let t121: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(2u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(2u32))));
			let t122 = words2(t121);
			stj_u32(t31, t116, |j| (arg8_x7 as *mut u32).add(t122[j] as usize) as *mut u8);
		}
		let t123: R<2> = lo(x34);
		if ((x9.wrapping_mul(2u32).wrapping_add(1u32)) as u64) + 7 * ((2u32) as u64) <= u32::MAX as u64 {
			let t124 = (arg8_x7 as *mut u32).add(x9.wrapping_mul(2u32).wrapping_add(1u32) as usize);
			let t125 = 2u32 as usize;
			stj_u32(t31, t123, |j| t124.add(j * t125) as *mut u8);
		} else {
			let t126: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(2u32).wrapping_add(1u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(2u32))));
			let t127 = words2(t126);
			stj_u32(t31, t123, |j| (arg8_x7 as *mut u32).add(t127[j] as usize) as *mut u8);
		}
		i07563fa947a53de0(l, lid0, t31);
		x37 = t21;
		x38 = 0u32;
		let mut t128 = t31;
		loop {
			let t129 = splat(x38);
			let t130 = cgt_r(t34, t129);
			let t131 = x36 & t130;
			let t132 = ceq_r(x37, t21);
			let t133 = t131 & t132;
			t128 = t128 & t133;
			if !any(&t128) { break; }
			let mut t134 = splat(if (arg8_x7.wrapping_add((2u32.wrapping_mul(x38) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 4294967295u32 { u32::MAX } else { 0 });
			if ((((arg8_x7.wrapping_add(((((2u32).wrapping_mul(x38)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (4294967295u32))) {
				let t135: R<2> = lo(x34);
				let t136 = splat((arg8_x7.wrapping_add((2u32.wrapping_mul(x38).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				t134 = ceq_r(t136, t135);
			}
			let t137 = t128 & t134;
			let mut t138: R<2> = t134;
			if any(&t137) {
				let t139: u32 = (arg8_x7.wrapping_add((2u32.wrapping_mul(x38) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
				let t140 = splat(t139);
				let t141 = ia09b9f3d48dad4c3(l, lid0, t137, t15.as_ptr(), x17, x18, x22, t140);
				let mut t142 = [[0u8; 32]; 8];
				let t143 = words2(x33_0);
				let t144 = words2(x33_4);
				let t145 = words2(x33_8);
				let t146 = words2(x33_12);
				let t147 = words2(x33_16);
				let t148 = words2(x33_20);
				let t149 = words2(x33_24);
				let t150 = words2(x33_25);
				let t151 = words2(x33_26);
				let t152 = words2(x33_28);
				for j in 0..8 { (t142[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t143[j]); (t142[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t144[j]); (t142[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t145[j]); (t142[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t146[j]); (t142[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t147[j]); (t142[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t148[j]); (t142[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t149[j] != 0); (t142[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t150[j] != 0); (t142[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t151[j] as u16); (t142[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t152[j]); }
				let t153: R<2>;
				let t154 = bits(&t137);
				if t154.count_ones() <= 2 {
					let mut t155 = [0u32; 8];
					let mut t156 = t154;
					while t156 != 0 {
						let j = t156.trailing_zeros() as usize;
						t156 &= t156 - 1;
						let t157: *const u8 = ((t141.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
						let t158: *const u8 = ((t142.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
						let t159 = i35ceaaddb4ee9348(l, lid0, splat(u32::MAX), t157, t158);
						t155[j] = vgetq_lane_u32::<0>(t159[0]);
					}
					t153 = regs2(t155);
				} else {
					t153 = ibf2d62e05d846b20(l, lid0, t137, t141.as_ptr() as *const u8, 0u32, t142.as_ptr() as *const u8, 0u32);
				}
				t138 = bsl_r(t137, t153, t138);
			}
			let t160 = t128 & t138;
			{
				let t161 = splat(x38);
				x37 = bsl_r(t160, t161, x37);
			}
			let t162 = t128 & live;
			let t163 = x38;
			x38 = x38.wrapping_add(1u32);
		}
		let t164 = ceq_r(x37, t21);
		x39 = x36 & t164;
		let mut t165 = Z2;
		let t166 = t31 & x39;
		let t167 = t31 & !x39;
		if any(&t166) {
			let mut t168 = [[0u8; 32]; 8];
			let t169 = words2(x33_0);
			let t170 = words2(x33_4);
			let t171 = words2(x33_8);
			let t172 = words2(x33_12);
			let t173 = words2(x33_16);
			let t174 = words2(x33_20);
			let t175 = words2(x33_24);
			let t176 = words2(x33_25);
			let t177 = words2(x33_26);
			let t178 = words2(x33_28);
			for j in 0..8 { (t168[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t169[j]); (t168[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t170[j]); (t168[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t171[j]); (t168[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t172[j]); (t168[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t173[j]); (t168[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t174[j]); (t168[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t175[j] != 0); (t168[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t176[j] != 0); (t168[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t177[j] as u16); (t168[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t178[j]); }
			let t179: R<2>;
			let t180 = bits(&t166);
			if t180.count_ones() <= 2 {
				let mut t181 = [0u32; 8];
				let mut t182 = t180;
				while t182 != 0 {
					let j = t182.trailing_zeros() as usize;
					t182 &= t182 - 1;
					let t183: *const u8 = ((t168.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
					let t184 = ib58654d8057fb913(l, lid0, splat(u32::MAX), t183);
					t181[j] = vgetq_lane_u32::<0>(t184[0]);
				}
				t179 = regs2(t181);
			} else {
				t179 = i7290521960c4fbd7(l, lid0, t166, t168.as_ptr() as *const u8, 0u32);
			}
			t165 = bsl_r(t166, t179, t165);
		}
		{
			let t185 = Z2;
			t165 = bsl_r(t167, t185, t165);
		}
		x40 = t165;
		let mut t186 = Z2;
		let t187 = t31 & x39;
		let t188 = t31 & !x39;
		{
			let t189 = splat(1u32);
			t186 = bsl_r(t187, t189, t186);
		}
		{
			let t190 = Z2;
			t186 = bsl_r(t188, t190, t186);
		}
		let t191 = i0f499d605d2cc203(l, lid0, t31, t186, x9, x10, arg8);
		let t192 = iota(0u32);
		let t193 = ix_on(t31, t192);
		x41_0 = ld_u32((t191.as_ptr() as *const u8) as *const u8, t193, 8);
		let t194 = i0f499d605d2cc203(l, lid0, t31, x40, x9, x10, arg8);
		let t195 = ix_on(t31, t192);
		x42_0 = ld_u32((t194.as_ptr() as *const u8) as *const u8, t195, 8);
		let t196: R<2>;
		let t197 = bits(&t31);
		if t197.count_ones() <= 2 {
			let mut t198 = [0u32; 8];
			let mut t199 = t197;
			while t199 != 0 {
				let j = t199.trailing_zeros() as usize;
				t199 &= t199 - 1;
				let t200 = i0770a6795668aa05(l, lid0, splat(u32::MAX), t17.as_ptr(), 32u32);
				t198[j] = t200;
			}
			t196 = regs2(t198);
		} else {
			let t201 = i0770a6795668aa05(l, lid0, t31, t17.as_ptr(), 32u32);
			t196 = splat(t201);
		}
		x43 = t196;
		let t202: R<2>;
		let t203 = bits(&t31);
		if t203.count_ones() <= 2 {
			let mut t204 = [0u32; 8];
			let mut t205 = t203;
			while t205 != 0 {
				let j = t205.trailing_zeros() as usize;
				t205 &= t205 - 1;
				let t206 = i0770a6795668aa05(l, lid0, splat(u32::MAX), t17.as_ptr(), 40u32);
				t204[j] = t206;
			}
			t202 = regs2(t204);
		} else {
			let t207 = i0770a6795668aa05(l, lid0, t31, t17.as_ptr(), 40u32);
			t202 = splat(t207);
		}
		x44 = t202;
		let t208: R<2>;
		let t209 = bits(&t31);
		if t209.count_ones() <= 2 {
			let mut t210 = [0u32; 8];
			let mut t211 = t209;
			while t211 != 0 {
				let j = t211.trailing_zeros() as usize;
				t211 &= t211 - 1;
				let t212 = i0770a6795668aa05(l, lid0, splat(u32::MAX), t17.as_ptr(), 56u32);
				t210[j] = t212;
			}
			t208 = regs2(t210);
		} else {
			let t213 = i0770a6795668aa05(l, lid0, t31, t17.as_ptr(), 56u32);
			t208 = splat(t213);
		}
		x45 = t208;
		let t214 = x43 + x41_0;
		let t215 = splat(x25);
		let t216 = clt_r(t214, t215);
		let t217 = x39 & t216;
		let t218 = x44 + x42_0;
		let t219 = t218 + x40;
		let t220 = splat(x26);
		let t221 = cle_r(t219, t220);
		let t222 = t217 & t221;
		let t223 = x45 + x41_0;
		let t224 = splat(x27);
		let t225 = clt_r(t223, t224);
		x46 = t222 & t225;
		x47 = t21;
		let t226 = t31 & x46;
		if any(&t226) {
			let t227: R<2>;
			let t228 = bits(&t226);
			if t228.count_ones() <= 2 {
				let mut t229 = [0u32; 8];
				let mut t230 = t228;
				while t230 != 0 {
					let j = t230.trailing_zeros() as usize;
					t230 &= t230 - 1;
					let t231 = ib161abb0e61ee47a(l, lid0, splat(u32::MAX), t17.as_ptr(), 88u32, 1u32);
					t229[j] = t231;
				}
				t227 = regs2(t229);
			} else {
				let t232 = ib161abb0e61ee47a(l, lid0, t226, t17.as_ptr(), 88u32, 1u32);
				t227 = splat(t232);
			}
			let t233 = t227 + x44;
			x48 = t233 + x42_0;
			x49 = x33_8;
			let mut t234 = t226;
			loop {
				let mut t235 = [[0u8; 32]; 8];
				let t236 = words2(x33_0);
				let t237 = words2(x33_4);
				let t238 = words2(x33_8);
				let t239 = words2(x33_12);
				let t240 = words2(x33_16);
				let t241 = words2(x33_20);
				let t242 = words2(x33_24);
				let t243 = words2(x33_25);
				let t244 = words2(x33_26);
				let t245 = words2(x33_28);
				for j in 0..8 { (t235[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t236[j]); (t235[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t237[j]); (t235[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t238[j]); (t235[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t239[j]); (t235[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t240[j]); (t235[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t241[j]); (t235[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t242[j] != 0); (t235[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t243[j] != 0); (t235[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t244[j] as u16); (t235[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t245[j]); }
				let t246 = t235.as_ptr() as *const u8;
				let t247 = i65d3f2a85b7d1d24(l, lid0, t234, t246, 0u32, &mut x49, &mut x50);
				x51 = bsl_r(t234, t247, x51);
				let t248 = Z2;
				let t249 = cne_r(t247, t248);
				let t250 = cne_r(x51, t21);
				let t251 = t249 & t250;
				t234 = t234 & t251;
				if !any(&t234) { break; }
				x52 = 0u32;
				let mut t252 = t234;
				loop {
					let t253 = splat(x52);
					let t254 = clt_r(t253, x51);
					t252 = t252 & t254;
					if !any(&t252) { break; }
					let t255: R<2> = R(core::array::from_fn(|r| vshlq_u32(x50[r], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x52) & 31) as i32)))));
					let t256: R<2> = R(core::array::from_fn(|r| vandq_u32(t255[r], vdupq_n_u32(255))));
					let t257 = x48;
					x48 = x48 - t252;
					let t258 = words2(t257);
					stj_u8(t252, t256, |j| ((t17.as_ptr() as *const *const u8).read_unaligned() as *mut u8).add(t258[j] as usize * 1));
					let t259 = t252 & live;
					let t260 = x52;
					x52 = x52.wrapping_add(1u32);
				}
			}
			let t261 = x44 + x42_0;
			let t262 = t261 + x40;
			let t263: R<2>;
			let t264 = bits(&t226);
			if t264.count_ones() <= 2 {
				let mut t265 = [0u32; 8];
				let mut t266 = t264;
				while t266 != 0 {
					let j = t266.trailing_zeros() as usize;
					t266 &= t266 - 1;
					let t267 = ib161abb0e61ee47a(l, lid0, splat(u32::MAX), t17.as_ptr(), 64u32, 8u32);
					t265[j] = t267;
				}
				t263 = regs2(t265);
			} else {
				let t268 = ib161abb0e61ee47a(l, lid0, t226, t17.as_ptr(), 64u32, 8u32);
				t263 = splat(t268);
			}
			let t269 = x43 + x41_0;
			let t270 = splat(8u32);
			let t271 = t270 * t269;
			let t272 = t263 + t271;
			let t273 = cat_w(lo(t262), Z2);
			let t274 = words2(t272);
			stj_u64(t226, t273, |j| ((t17.as_ptr() as *const *const u8).read_unaligned() as *mut u8).add(t274[j] as usize * 1));
			let t275: R<2>;
			let t276 = bits(&t226);
			if t276.count_ones() <= 2 {
				let mut t277 = [0u32; 8];
				let mut t278 = t276;
				while t278 != 0 {
					let j = t278.trailing_zeros() as usize;
					t278 &= t278 - 1;
					let t279 = ib161abb0e61ee47a(l, lid0, splat(u32::MAX), t17.as_ptr(), 72u32, 8u32);
					t277[j] = t279;
				}
				t275 = regs2(t277);
			} else {
				let t280 = ib161abb0e61ee47a(l, lid0, t226, t17.as_ptr(), 72u32, 8u32);
				t275 = splat(t280);
			}
			let t281 = x43 + x41_0;
			let t282 = t270 * t281;
			let t283 = t275 + t282;
			let t284 = words2(t283);
			stj_u64(t226, x34, |j| ((t17.as_ptr() as *const *const u8).read_unaligned() as *mut u8).add(t284[j] as usize * 1));
			let t285 = splat(x24);
			let t286 = t285 + x43;
			let t287 = t286 + x41_0;
			x47 = bsl_r(t226, t287, x47);
		}
		let t288 = (x28 as *mut u32).add(x9 as usize);
		if all(&t31) {
			vst1q_u32(t288.add(0), x47[0]);
			vst1q_u32(t288.add(4), x47[1]);
		} else {
			stj_u32(t31, x47, |j| t288.add(j) as *mut u8);
		}
		let mut t289 = Z2;
		let t290 = t31 & x46;
		let t291 = t31 & !x46;
		{
			let t292 = splat(1u32);
			t289 = bsl_r(t290, t292, t289);
		}
		{
			let t293 = Z2;
			t289 = bsl_r(t291, t293, t289);
		}
		x53 = i095ce40603a4dd25(l, lid0, t31, t289, x9, x10, arg8);
		let mut t294 = Z2;
		let t295 = t31 & x46;
		let t296 = t31 & !x46;
		{
			t294 = bsl_r(t295, x40, t294);
		}
		{
			let t297 = Z2;
			t294 = bsl_r(t296, t297, t294);
		}
		x54 = i095ce40603a4dd25(l, lid0, t31, t294, x9, x10, arg8);
		i33c4e8cd5e2c45f5(l, lid0, t31);
		let t298 = Z2;
		let t299 = ceq_r(t34, t298);
		let t300 = t31 & t299;
		{
			let t301 = bits(&t300);
			let t302 = words2(x43);
			let t303 = words2(x45);
			let t304 = words2(x44);
			let mut t305 = t301;
			while t305 != 0 {
				let j = t305.trailing_zeros() as usize;
				t305 &= t305 - 1;
				i4db7a8dd5bc3acdd(l, lid0, t17.as_ptr(), x24, t302[j], x53, t303[j], t304[j], x54);
			}
		}
		i33c4e8cd5e2c45f5(l, lid0, t31);
		let t306 = cne_r(x33_28, t21);
		let t307 = x33_24 & t306;
		let t308 = t31 & t307;
		if any(&t308) {
			x55 = x35;
			let t309 = !x33_25;
			let t310 = ceq_r(x35, t21);
			let t311 = t309 & t310;
			let t312 = t308 & t311;
			if any(&t312) {
				let mut t313 = [[0u8; 32]; 8];
				let t314 = words2(x33_0);
				let t315 = words2(x33_4);
				let t316 = words2(x33_8);
				let t317 = words2(x33_12);
				let t318 = words2(x33_16);
				let t319 = words2(x33_20);
				let t320 = words2(x33_24);
				let t321 = words2(x33_25);
				let t322 = words2(x33_26);
				let t323 = words2(x33_28);
				for j in 0..8 { (t313[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t314[j]); (t313[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t315[j]); (t313[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t316[j]); (t313[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t317[j]); (t313[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t318[j]); (t313[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t319[j]); (t313[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t320[j] != 0); (t313[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t321[j] != 0); (t313[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t322[j] as u16); (t313[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t323[j]); }
				let t324: R<2>;
				let t325 = bits(&t312);
				if t325.count_ones() <= 2 {
					let t326 = words4(x34);
					let mut t327 = [0u32; 8];
					let mut t328 = t325;
					while t328 != 0 {
						let j = t328.trailing_zeros() as usize;
						t328 &= t328 - 1;
						let t329: *const u8 = ((t313.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
						let t330 = i4b62cc365a9eee01(l, lid0, splat(u32::MAX), t17.as_ptr(), t329, (t326[8 + j] as u64) << 32 | t326[j] as u64);
						t327[j] = vgetq_lane_u32::<0>(t330[0]);
					}
					t324 = regs2(t327);
				} else {
					t324 = i0fe92a222daf68b8(l, lid0, t312, t17.as_ptr(), t313.as_ptr() as *const u8, 0u32, x34);
				}
				x56 = t324;
				let t331 = cne_r(x56, t21);
				let t332 = splat(x24);
				let t333 = t332 + x43;
				let t334 = t333 + x41_0;
				let t335 = clt_r(x56, t334);
				let t336 = t331 & t335;
				let mut t337 = Z2;
				let t338 = t312 & t336;
				let t339 = t312 & !t336;
				{
					t337 = bsl_r(t338, x56, t337);
				}
				{
					t337 = bsl_r(t339, t298, t337);
				}
				x55 = bsl_r(t312, t337, x55);
			}
			let t340 = t308 & !t311;
			if any(&t340) {
				let t341 = t340 & x39;
				{
					x55 = bsl_r(t341, x47, x55);
				}
				let t342 = t340 & !x39;
				if any(&t342) {
					let t343 = t342 & x36;
					if any(&t343) {
						let t344 = ix_on(t343, x37);
						let t345 = x28 as *const u32;
						let mut t346 = Z2;
						let t347 = words2(t344);
						t346 = ldj_u32(|j| t345.add(t347[j] as usize) as *const u8);
						x55 = bsl_r(t343, t346, x55);
					}
				}
			}
			let t348 = words2(x33_28);
			stj_u32(t308, x55, |j| (x17 as *mut u8).add(t348[j] as usize * 1));
		}
		i07563fa947a53de0(l, lid0, t31);
		let t349 = t31 & live;
	}
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t350 = iota(x9);
		let t351 = Z2;
		let t352 = ceq_r(t350, t351);
		let t353 = live & t352;
		{
			if any(&t353) { (arg5.wrapping_add(95u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(8u32.wrapping_add(8u32.wrapping_mul(x20))); }
		}
	}
}

/// `consolidate_sketch_inner`.
pub(super) unsafe fn iba7c0cbdc44f4bc8(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let t16 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = i8011cc25480912c7(l, lid0, splat(u32::MAX), t16, (t15.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t18 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	ic34f5df2e250259d(l, lid0, t15.as_ptr(), x17, t18, x13, x9, x10, arg8, arg8_x7, arg5);
}

/// `k0_relation`.
pub(super) unsafe fn ibab39278e060a853(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 34], x1: R<2>, x2: &mut R<4>, x3: &mut R<2>) -> R<2> {
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = id7b7b92daa0cd349(l, lid0, live, &mut (*x0), x1, 7u32);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x4, t0);
	let t2 = live & t1;
	if any(&t2) {
		let mut t3 = t2;
		loop {
			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t3, x1, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
			let t4 = splat(3u32);
			res = bsl_r(t3, t4, res);
			live = live & !t3;
			t3 = t3 & live;
			if any(&t3) {
				let t5 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				t3 = t3 & t5;
			}
			if !any(&t3) { break; }
		}
	}
	if any(&live) {
		let t6 = i36c35a82d8785338(l, lid0, live, &mut (*x0), x4);
		(*(core::ptr::addr_of_mut!(*x2) as *mut [R<4>; 1]))[0] = bsl_w(live, t6, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<4>; 1]))[0]);
		res = bsl_r(live, t0, res);
		live = live & !live;
	}
	res
}

/// `consolidate_places_inner`.
pub(super) unsafe fn ibab839ed6908467b(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = i7761051ecbad1227(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t14, 48);
		let t16 = ia57580007c500a69(l, lid0, live, t12, t15);
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = i85c279888c4e1613(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = i31dbde9244ca8182(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = ix_on(live, t13);
		let t21 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t20, 64);
		let t22 = ix_on(live, t13);
		let t23 = ld_u32((t19.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t22, 104);
		let t24 = ix_on(live, t13);
		let t25 = ld_u32((t19.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t24, 104);
		x15 = ic7aab19cdb1ec431(l, lid0, live, t21, 32u32, t23, t25);
		let t26 = ix_on(live, t13);
		let t27 = ld_u64((t11.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t26, 48);
		let t28 = ie97465fd132fcc5e(l, lid0, live, t27);
		let t29 = i85c279888c4e1613(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t30 = t28 * t29;
		let t31 = clt_r(t0, t30);
		let t32 = live & t31;
		if any(&t32) {
			let t33 = i4367f4c19bc20b8b(l, lid0, t32, t11.as_ptr() as *const u8, 0u32, x13);
			i1dfe8a14702a896f(l, lid0, t32, t11.as_ptr() as *const u8, 0u32, x13, t33.as_ptr() as *const u8, 0u32, x10);
		}
		let t34 = i64061235876550ca(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t35 = clt_r(t0, t34);
		let t36 = live & t35;
		if any(&t36) {
			i5252260cdb397e23(l, lid0, t36, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x13, x10);
		}
		let t37 = if71359aadf1d9fd1(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t38 = ix_on(live, t13);
		let t39 = ld_u32((t37.as_ptr() as *const u8) as *const u8, t38, 216);
		let t40 = if71359aadf1d9fd1(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t41 = ix_on(live, t13);
		let t42 = ld_u32((t40.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t41, 216);
		let t43 = t39 + t42;
		let t44 = i85c279888c4e1613(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t45 = t43 * t44;
		let t46 = clt_r(t0, t45);
		let t47 = live & t46;
		if any(&t47) {
			let t48 = i4367f4c19bc20b8b(l, lid0, t47, t11.as_ptr() as *const u8, 0u32, x13);
			id4fdcd67feb3052b(l, lid0, t47, x13, t19.as_ptr() as *const u8, 0u32, t48.as_ptr() as *const u8, 0u32, x15, x10);
		}
		let t49 = if71359aadf1d9fd1(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t50 = ix_on(live, t13);
		let t51 = ld_u32((t49.as_ptr() as *const u8) as *const u8, t50, 216);
		let t52 = i4367f4c19bc20b8b(l, lid0, live, t11.as_ptr() as *const u8, 0u32, x13);
		let t53 = ix_on(live, t13);
		let t54 = ld_u32((t52.as_ptr() as *const u8).wrapping_add(228u64 as usize) as *const u8, t53, 312);
		let t55 = splat(1u32);
		let t56 = t54 + t55;
		let t57 = t51 * t56;
		let t58 = clt_r(t0, t57);
		let t59 = live & t58;
		if any(&t59) {
			let t60 = i4367f4c19bc20b8b(l, lid0, t59, t11.as_ptr() as *const u8, 0u32, x13);
			let t61 = bits(&t59);
			if t61.count_ones() <= 2 {
				let t62 = words2(x15);
				let mut t63 = t61;
				while t63 != 0 {
					let j = t63.trailing_zeros() as usize;
					t63 &= t63 - 1;
					let t64: *const u8 = ((t19.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(104));
					let t65: *const u8 = ((t60.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(312));
					i8ed4fdab4c5b9d61(l, lid0, x13, t64, t65, t62[j], x10.wrapping_add(j as u32));
				}
			} else {
				i12d9a258c735a3ef(l, lid0, t59, x13, t19.as_ptr() as *const u8, 0u32, t60.as_ptr() as *const u8, 0u32, x15, x10);
			}
		}
	}
}

/// `runs_len`.
pub(super) unsafe fn ibac6f3f262721009(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let [mut x1, mut x2] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(336u64);
	x1 = lda_u32(t0, live);
	let t1 = x0 + splat64(332u64);
	x2 = lda_u32(t1, live);
	let t2 = clt_r(x1, x2);
	let mut t3 = Z2;
	let t4 = live & t2;
	let t5 = live & !t2;
	{
		t3 = bsl_r(t4, x1, t3);
	}
	{
		t3 = bsl_r(t5, x2, t3);
	}
	res = t3;
	return res;
}

/// `merge_encsum_items_n`.
pub(super) unsafe fn ibac807e69163c8c2(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_96: u32 = 0;
	let mut x9_100: u32 = 0;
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
	x9_96 = (t5.as_ptr().wrapping_add(96) as *const u32).read_unaligned();
	x9_100 = (t5.as_ptr().wrapping_add(100) as *const u32).read_unaligned();
	let t6 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t7: u32;
	if t6 {
		t7 = 0u32;
	} else {
		t7 = x9_100.wrapping_mul(x9_96).wrapping_mul(6u32);
	}
	res = t7;
	return res;
}

/// `state_reading`.
pub(super) unsafe fn ibae887805e5794ad(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: u32, x3: &mut [R<4>; 3]) {
	let mut x5: u32 = 0;
	let mut x4 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat64(0u64);
	(*x3)[0] = bsl_w(live, t0, (*x3)[0]);
	(*x3)[1] = bsl_w(live, t0, (*x3)[1]);
	(*x3)[2] = bsl_w(live, t0, (*x3)[2]);
	x4 = x1;
	let mut t1 = live;
	loop {
		let t2 = splat(4294967295u32);
		let t3 = cne_r(x4, t2);
		t1 = t1 & t3;
		if !any(&t1) { break; }
		let t4 = splat64(x0 as usize as u64);
		let t5 = ief9a5e5d927dcf60(l, lid0, t1, t4, x4);
		let t6 = iota(0u32);
		let t7 = ix_on(t1, t6);
		let t8 = ld_u8((t5.as_ptr() as *const u8).wrapping_add(64u64 as usize) as *const u8, t7, 80);
		let t9: R<2> = R(core::array::from_fn(|r| vceqzq_u32(t8[r])));
		let t10 = t1 & t9;
		if any(&t10) {
			let t11 = t5.as_ptr() as *const u8;
			let t12 = i3b6dcec7d1957fdf(l, lid0, t10, t11, 0u32, x2, &mut (*x3));
			let t13 = !t12;
			let t14 = t10 & t13;
			{
				(*x3)[0] = bsl_w(t14, t0, (*x3)[0]);
				(*x3)[1] = bsl_w(t14, t0, (*x3)[1]);
				(*x3)[2] = bsl_w(t14, t0, (*x3)[2]);
			}
			live = live & !t10;
		}
		let t15 = t1 & live;
		if any(&t15) {
			let t16 = ix_on(t15, t6);
			x4 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t16, 80);
		}
		let t17 = t1 & live;
		t1 = t1 & live;
	}
}

/// `text_unicode`.
pub(super) unsafe fn ibaef8ffa532c78a1(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: &mut R<2>) -> R<2> {
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z2; 7];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x2 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 24);
	let t3 = clt_r(x2, t2);
	let t4 = ix_on(live, t0);
	let t5 = ld_u64(x0b as *const u8, t4, 24);
	let t6: R<2> = lo(x2);
	let t7 = t5 + cat_w(t6, Z2);
	let t8 = lda_u8(t7, live);
	let t9 = splat(123i32 as u32);
	let t10 = ceq_r(t8, t9);
	let t11 = t3 & t10;
	let t12 = live & t11;
	if any(&t12) {
		let t13 = splat(1u32);
		let t14 = x2 + t13;
		x3 = bsl_r(t12, t14, x3);
		x4 = bsl_r(t12, x3, x4);
		let mut t15 = t12;
		loop {
			let t16 = bits(&t15);
			if t16.count_ones() <= 2 {
				let mut t17 = t16;
				while t17 != 0 {
					let j = t17.trailing_zeros() as usize;
					t17 &= t17 - 1;
					let t18 = words2(x4);
					let mut x4_j: u32 = t18[j];
					loop {
						let mut t19: bool = x4_j < ((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(24)) as usize as u64) as u64).wrapping_add(12u64) as *const u32).read_unaligned();
						if t19 {
							t19 = (((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(24)) as usize as u64) as *const *const u8).read_unaligned().wrapping_add((x4_j as u64) as usize) as *const u8).read_unaligned() as i32) != 125i32;
						}
						if !t19 { break; }
						let t20 = x4_j;
						x4_j = x4_j.wrapping_add(1u32);
					}
					let mut t21 = words2(x4);
					t21[j] = x4_j as u32;
					x4 = regs2(t21);
				}
				break;
			}
			let t22 = ix_on(t15, t0);
			let t23 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t22, 24);
			let t24 = clt_r(x4, t23);
			let t25 = ix_on(t15, t0);
			let t26 = ld_u64(x0b as *const u8, t25, 24);
			let t27: R<2> = lo(x4);
			let t28 = t26 + cat_w(t27, Z2);
			let t29 = lda_u8(t28, t15);
			let t30 = splat(125i32 as u32);
			let t31 = cne_r(t29, t30);
			let t32 = t24 & t31;
			t15 = t15 & t32;
			if !any(&t15) { break; }
			let t33 = t15 & live;
			let t34 = x4;
			x4 = x4 - t33;
		}
		let t35 = ix_on(t12, t0);
		let t36 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t35, 24);
		let t37 = clt_r(x4, t36);
		let mut t38 = Z2;
		let t39 = t12 & t37;
		let t40 = t12 & !t37;
		{
			let t41 = x4 + t13;
			t38 = bsl_r(t39, t41, t38);
		}
		{
			t38 = bsl_r(t40, x4, t38);
		}
		x5 = bsl_r(t12, t38, x5);
	}
	let t42 = live & !t11;
	if any(&t42) {
		x3 = bsl_r(t42, x2, x3);
		let t43 = ix_on(t42, t0);
		let t44 = ld_u64(x0b as *const u8, t43, 24);
		let t45 = ix_on(t42, t0);
		let t46 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t45, 24);
		let t47: R<2>;
		let t48 = bits(&t42);
		if t48.count_ones() <= 2 {
			let t49 = words4(t44);
			let t50 = words2(x2);
			let t51 = words2(t46);
			let mut t52 = [0u32; 8];
			let mut t53 = t48;
			while t53 != 0 {
				let j = t53.trailing_zeros() as usize;
				t53 &= t53 - 1;
				let t54 = i4d6d972c4caa7c28(l, lid0, splat(u32::MAX), ((t49[8 + j] as u64) << 32 | t49[j] as u64) as usize as *const u8, t50[j], t51[j], 4u32);
				t52[j] = t54;
			}
			t47 = regs2(t52);
		} else {
			t47 = ia06205cb649db67e(l, lid0, t42, t44, x2, t46, 4u32);
		}
		x5 = bsl_r(t42, t47, x5);
		x4 = bsl_r(t42, t47, x4);
		let t55 = splat(4294967295u32);
		let t56 = ceq_r(x4, t55);
		let t57 = t42 & t56;
		{
			res = bsl_r(t57, t55, res);
			live = live & !t57;
		}
	}
	if any(&live) {
		let t58 = ix_on(live, t0);
		let t59 = ld_u64(x0b as *const u8, t58, 24);
		let t60: R<2>;
		let t61 = bits(&live);
		if t61.count_ones() <= 2 {
			let t62 = words4(t59);
			let t63 = words2(x3);
			let t64 = words2(x4);
			let mut t65 = [0u32; 8];
			let mut t66 = t61;
			while t66 != 0 {
				let j = t66.trailing_zeros() as usize;
				t66 &= t66 - 1;
				let t67 = i9a2495a57453add1(l, lid0, splat(u32::MAX), ((t62[8 + j] as u64) << 32 | t62[j] as u64) as usize as *const u8, t63[j], t64[j]);
				t65[j] = t67;
			}
			t60 = regs2(t65);
		} else {
			t60 = i3e28a35b8784092f(l, lid0, live, t59, x3, x4);
		}
		x6 = t60;
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, x5, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
		let t68 = splat(4294967295u32);
		let t69 = ceq_r(x6, t68);
		let t70 = live & t69;
		{
			res = bsl_r(t70, t68, res);
			live = live & !t70;
		}
		if any(&live) {
			let t71 = splat(55296u32);
			let t72 = cge_r(x6, t71);
			let t73 = splat(56320u32);
			let t74 = clt_r(x6, t73);
			let t75 = t72 & t74;
			let t76 = splat(1u32);
			let t77 = x5 + t76;
			let t78 = ix_on(live, t0);
			let t79 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t78, 24);
			let t80 = clt_r(t77, t79);
			let t81 = t75 & t80;
			let t82 = ix_on(live, t0);
			let t83 = ld_u64(x0b as *const u8, t82, 24);
			let t84: R<2> = lo(x5);
			let t85 = t83 + cat_w(t84, Z2);
			let t86 = lda_u8(t85, live);
			let t87 = splat(92i32 as u32);
			let t88 = ceq_r(t86, t87);
			let t89 = t81 & t88;
			let t90 = ix_on(live, t0);
			let t91 = ld_u64(x0b as *const u8, t90, 24);
			let t92 = x5 + t76;
			let t93: R<2> = lo(t92);
			let t94 = t91 + cat_w(t93, Z2);
			let t95 = lda_u8(t94, live);
			let t96 = splat(117i32 as u32);
			let t97 = ceq_r(t95, t96);
			let t98 = t89 & t97;
			let t99 = live & t98;
			if any(&t99) {
				let t100 = ix_on(t99, t0);
				let t101 = ld_u64(x0b as *const u8, t100, 24);
				let t102 = splat(2u32);
				let t103 = x5 + t102;
				let t104 = ix_on(t99, t0);
				let t105 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t104, 24);
				let t106: R<2>;
				let t107 = bits(&t99);
				if t107.count_ones() <= 2 {
					let t108 = words4(t101);
					let t109 = words2(t103);
					let t110 = words2(t105);
					let mut t111 = [0u32; 8];
					let mut t112 = t107;
					while t112 != 0 {
						let j = t112.trailing_zeros() as usize;
						t112 &= t112 - 1;
						let t113 = i4d6d972c4caa7c28(l, lid0, splat(u32::MAX), ((t108[8 + j] as u64) << 32 | t108[j] as u64) as usize as *const u8, t109[j], t110[j], 4u32);
						t111[j] = t113;
					}
					t106 = regs2(t111);
				} else {
					t106 = ia06205cb649db67e(l, lid0, t99, t101, t103, t105, 4u32);
				}
				x7 = t106;
				let t114 = ceq_r(x7, t68);
				let mut t115 = Z2;
				let t116 = t99 & t114;
				let t117 = t99 & !t114;
				{
					t115 = bsl_r(t116, t68, t115);
				}
				if any(&t117) {
					let t118 = ix_on(t117, t0);
					let t119 = ld_u64(x0b as *const u8, t118, 24);
					let t120 = x5 + t102;
					let t121: R<2>;
					let t122 = bits(&t117);
					if t122.count_ones() <= 2 {
						let t123 = words4(t119);
						let t124 = words2(t120);
						let t125 = words2(x7);
						let mut t126 = [0u32; 8];
						let mut t127 = t122;
						while t127 != 0 {
							let j = t127.trailing_zeros() as usize;
							t127 &= t127 - 1;
							let t128 = i9a2495a57453add1(l, lid0, splat(u32::MAX), ((t123[8 + j] as u64) << 32 | t123[j] as u64) as usize as *const u8, t124[j], t125[j]);
							t126[j] = t128;
						}
						t121 = regs2(t126);
					} else {
						t121 = i3e28a35b8784092f(l, lid0, t117, t119, t120, x7);
					}
					t115 = bsl_r(t117, t121, t115);
				}
				x8 = t115;
				let t129 = cge_r(x8, t73);
				let t130 = splat(57344u32);
				let t131 = clt_r(x8, t130);
				let t132 = t129 & t131;
				let t133 = t99 & t132;
				if any(&t133) {
					(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t133, x7, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
					let t134 = x6 - t71;
					let t135: R<2> = R(core::array::from_fn(|r| vshlq_u32(t134[r], vdupq_n_s32((10u32 & 31) as i32))));
					let t136 = splat(65536u32);
					let t137 = t136 + t135;
					let t138 = x8 - t73;
					let t139 = t137 + t138;
					res = bsl_r(t133, t139, res);
					live = live & !t133;
				}
			}
			if any(&live) {
				let t140: R<2>;
				let t141 = bits(&live);
				if t141.count_ones() <= 2 {
					let t142 = words2(x6);
					let mut t143 = [0u32; 8];
					let mut t144 = t141;
					while t144 != 0 {
						let j = t144.trailing_zeros() as usize;
						t144 &= t144 - 1;
						let t145 = i7a843731b7f7d17b(l, lid0, splat(u32::MAX), t142[j]);
						t143[j] = if t145 { u32::MAX } else { 0 };
					}
					t140 = regs2(t143);
				} else {
					t140 = i39de85c81bc55f60(l, lid0, live, x6);
				}
				let mut t146 = Z2;
				let t147 = live & t140;
				let t148 = live & !t140;
				{
					t146 = bsl_r(t147, x6, t146);
				}
				{
					t146 = bsl_r(t148, t68, t146);
				}
				res = bsl_r(live, t146, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `delta_unfold`.
#[inline]
pub(super) unsafe fn ibb0a623198241905(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) {
	let mut live = k;
	if ((x0) != (((0u64) as u64 as usize as *const u8))) {
		let t0 = i10f8f4ce6b9f29da(l, lid0, live, x0.wrapping_add(2u64.wrapping_mul(4u64) as usize), x1);
	}
}

/// `enc_run_start`.
pub(super) unsafe fn ibb170065219a765a(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>) -> R<2> {
	let [mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x11] = [Z2; 7];
	let [mut x3, mut x10, mut x12] = [Z4; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x3 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t1, 192);
	let t2 = addrs_w(x3, live);
	let t3 = Z2;
	x4 = t3;
	let t4 = iota(x1i);
	let t5 = ix_on(live, t4);
	let t6 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t5, 32);
	let t7 = splat(128u32);
	let t8 = t6 + t7;
	let t9 = splat(1u32);
	let t10 = t8 - t9;
	x5 = R(core::array::from_fn(|r| vshlq_u32(t10[r], vdupq_n_s32(-7))));
	let mut t11 = live;
	loop {
		let t12 = bits(&t11);
		if t12.count_ones() <= 2 {
			let mut t13 = t12;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = words2(x2);
				let mut x2_j: u32 = t14[j];
				let t15 = words4(x3);
				let mut x3_j: *const u8 = ((t15[8 + j] as u64) << 32 | t15[j] as u64) as usize as *const u8;
				let t16 = words2(x4);
				let mut x4_j: u32 = t16[j];
				let t17 = words2(x5);
				let mut x5_j: u32 = t17[j];
				let t18 = words2(x6);
				let mut x6_j: u32 = t18[j];
				loop {
					if !(x5_j.wrapping_sub(x4_j) > 1u32) { break; }
					x6_j = x4_j.wrapping_add(x5_j).checked_div(2u32).unwrap_or(0);
					if (((x3_j.wrapping_add((((((((((((x1b as *const u8).wrapping_add((((x1i).wrapping_add(j as u32)) as usize).wrapping_mul(32))) as usize as u64)) as u64)).wrapping_add(24u64) as *const u32).read_unaligned()).wrapping_add((x6_j).wrapping_mul((((((((x1b as *const u8).wrapping_add((((x1i).wrapping_add(j as u32)) as usize).wrapping_mul(32))) as usize as u64)) as u64)).wrapping_add(28u64) as *const u32).read_unaligned()))).wrapping_add(60u32)) as u64) as usize) as *const u32).read_unaligned()) <= (x2_j)) {
						x4_j = x6_j;
					} else {
						x5_j = x6_j;
					}
				}
				let mut t19 = words2(x4);
				t19[j] = x4_j as u32;
				x4 = regs2(t19);
				let mut t20 = words2(x5);
				t20[j] = x5_j as u32;
				x5 = regs2(t20);
				let mut t21 = words2(x6);
				t21[j] = x6_j as u32;
				x6 = regs2(t21);
			}
			break;
		}
		let t22 = x5 - x4;
		let t23 = cgt_r(t22, t9);
		t11 = t11 & t23;
		if !any(&t11) { break; }
		let t24 = x4 + x5;
		x6 = R(core::array::from_fn(|r| vshlq_u32(t24[r], vdupq_n_s32(-1))));
		let t25 = ix_on(t11, t4);
		let t26 = ld_u32(x1b.wrapping_add(24u64 as usize) as *const u8, t25, 32);
		let t27 = ix_on(t11, t4);
		let t28 = ld_u32(x1b.wrapping_add(28u64 as usize) as *const u8, t27, 32);
		let t29 = x6 * t28;
		let t30 = t26 + t29;
		let t31 = splat(60u32);
		let t32 = t30 + t31;
		let t33: R<2> = lo(t32);
		let t34 = x3 + cat_w(t33, Z2);
		let t35 = lda_u32(t34, t11);
		let t36 = cle_r(t35, x2);
		let t37 = t11 & t36;
		{
			x4 = bsl_r(t37, x6, x4);
		}
		let t38 = t11 & !t36;
		{
			x5 = bsl_r(t38, x6, x5);
		}
	}
	x7 = x4 * t7;
	let t39 = ix_on(live, t4);
	let t40 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t39, 32);
	let t41 = x7 + t7;
	x8 = i3fbb7c903d16894b(l, lid0, live, t40, t41);
	let t42 = ix_on(live, t4);
	let t43 = ld_u32(x1b.wrapping_add(24u64 as usize) as *const u8, t42, 32);
	let t44 = ix_on(live, t4);
	let t45 = ld_u32(x1b.wrapping_add(28u64 as usize) as *const u8, t44, 32);
	let t46 = x4 * t45;
	let t47 = t43 + t46;
	let t48 = splat(60u32);
	let t49 = t47 + t48;
	let t50: R<2> = lo(t49);
	let t51 = x3 + cat_w(t50, Z2);
	x9 = lda_u32(t51, live);
	let t52 = cgt_r(x7, t3);
	let mut t53 = Z4;
	let t54 = live & t52;
	let t55 = live & !t52;
	if any(&t54) {
		let t56 = x7 - t9;
		let t57 = i9968910a84b4550e(l, lid0, t54, x0b, x0i, x1b, x1i, t56);
		t53 = bsl_w(t54, t57, t53);
	}
	{
		let t58 = splat64(0i64 as u64);
		t53 = bsl_w(t55, t58, t53);
	}
	x10 = t53;
	x11 = x7;
	let mut t59 = live;
	loop {
		let t60 = clt_r(x11, x8);
		t59 = t59 & t60;
		if !any(&t59) { break; }
		x12 = i9968910a84b4550e(l, lid0, t59, x0b, x0i, x1b, x1i, x11);
		let t61 = ceq_r(x11, t3);
		let t62 = ne64(x12, x10);
		let t63 = t61 | t62;
		let t64 = t59 & t63;
		if any(&t64) {
			let t65 = ceq_r(x9, x2);
			let t66 = t64 & t65;
			{
				res = bsl_r(t66, x11, res);
				live = live & !t66;
			}
			let t67 = t64 & live;
			if any(&t67) {
				let t68 = x9;
				x9 = x9 - t67;
			}
		}
		let t69 = t59 & live;
		if any(&t69) {
			x10 = x12;
		}
		let t70 = t59 & live;
		let t71 = x11 + t9;
		let t72 = x11;
		x11 = t71;
		t59 = t59 & live;
	}
	if any(&live) {
		res = bsl_r(live, x8, res);
		live = live & !live;
	}
	res
}

/// `chains_finish_inner`.
pub(super) unsafe fn ibb34446f0d681b91(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x27: u32 = 0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: bool = false;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: u32 = 0;
	let mut x37: u32 = 0;
	let mut x38: u32 = 0;
	let mut x39: u32 = 0;
	let mut x40: u32 = 0;
	let mut x41: u32 = 0;
	let mut x42: u32 = 0;
	let mut x43: u32 = 0;
	let mut x44: bool = false;
	let mut x45: u32 = 0;
	let mut x46: u32 = 0;
	let mut x47: u32 = 0;
	let mut x48: u32 = 0;
	let mut x49: u32 = 0;
	let mut x50: u32 = 0;
	let mut x51: u32 = 0;
	let mut x52: u32 = 0;
	let mut x53: u32 = 0;
	let mut x54: u32 = 0;
	let mut x55: u32 = 0;
	let mut x56: u32 = 0;
	let mut x57: u32 = 0;
	let mut x58: u32 = 0;
	let mut x59: u32 = 0;
	let mut x60: u32 = 0;
	let mut x61: u32 = 0;
	let mut x64: bool = false;
	let mut x65: u32 = 0;
	let mut x66: u32 = 0;
	let mut x67: u32 = 0;
	let mut x68: u32 = 0;
	let mut x69: u32 = 0;
	let mut x70: u32 = 0;
	let mut x71: u32 = 0;
	let mut x72: u32 = 0;
	let mut x73: u32 = 0;
	let mut x11_8: u32 = 0;
	let [mut x18, mut x22, mut x62, mut x63] = [Z2; 4];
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
		let t11 = i75f67c85c0cc976a(l, lid0, live, arg0, arg2);
		x11_8 = (t11.as_ptr().wrapping_add(8) as *const u32).read_unaligned();
		x12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = i96dd00cb5a01aa24(l, lid0, live, arg0, arg2);
		x14 = (x12.wrapping_add(488usize) as *const u32).read_unaligned();
		x15 = (x12.wrapping_add(504usize) as *const u32).read_unaligned();
		x16 = 0u32;
		x17 = 0u32;
		x18 = Z2;
		x19 = 0u32;
		x20 = 0u32;
		x21 = 0u32;
		x22 = splat(0i32 as u32);
		x23 = 0u32;
		x24 = 0u32;
		x25 = 0u32;
		x26 = 0u32;
		x27 = 0u32;
		x28 = 0u32;
		loop {
			if !(x28 < x13) { break; }
			x29 = 2528u32.wrapping_add(16u32.wrapping_mul(x28));
			x30 = (x12.wrapping_add((x29 as u64) as usize) as *const u32).read_unaligned();
			x31 = (x12.wrapping_add((x29.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
			x32 = 0i32 != 0;
			let mut t12: bool = (x12.wrapping_add((x29.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned() == 0u32;
			if t12 {
				t12 = x31 > 0u32;
			}
			if t12 {
				x33 = (x12.wrapping_add((x14.wrapping_add(4u32.wrapping_mul(x30)) as u64) as usize) as *const u32).read_unaligned();
				let mut t13: bool = (x12.wrapping_add((x33.wrapping_add(20u32) as u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t13 {
					t13 = i188f16e2bc4f3c5b(l, lid0, live, x12, x33);
				}
				x32 = t13;
			}
			let t14: u32;
			if x32 {
				t14 = 1u32;
			} else {
				t14 = 0u32;
			}
			(x12.wrapping_add((x29.wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(t14);
			let t15 = x28;
			x28 = x28.wrapping_add(1u32);
		}
		x34 = 0u32;
		loop {
			if !(x34 < x13) { break; }
			x35 = 2528u32.wrapping_add(16u32.wrapping_mul(x34));
			let mut t16: bool = ((x12.wrapping_add((x35.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned() & 1u32) != 0u32;
			if t16 {
				t16 = i537956be206770dc(l, lid0, live, x12, x13, x14, x34);
			}
			if t16 {
				(x12.wrapping_add((x35.wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned((x12.wrapping_add((x35.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned() | 2u32);
			}
			let t17 = x34;
			x34 = x34.wrapping_add(1u32);
		}
		x36 = 0u32;
		loop {
			if !(x36 < x13) { break; }
			x37 = 2528u32.wrapping_add(16u32.wrapping_mul(x36));
			let t18 = i4796fab409c3abcc(l, lid0, live, x12, x36);
			let mut t19: bool = t18;
			if t19 {
				t19 = i8ccb54d072f2505b(l, lid0, live, x12, x13, x14, x36);
			}
			if t19 {
				(x12.wrapping_add((x37.wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned((x12.wrapping_add((x37.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned() | 8u32);
			}
			let t20 = x36;
			x36 = x36.wrapping_add(1u32);
		}
		x38 = 0u32;
		loop {
			if !(x38 < x13) { break; }
			x39 = 2528u32.wrapping_add(16u32.wrapping_mul(x38));
			if (((((x12.wrapping_add((((x39).wrapping_add(8u32)) as u64) as usize) as *const u32).read_unaligned()) & (8u32))) != (0u32)) {
				(x12.wrapping_add((x39.wrapping_add(12u32) as u64) as usize) as *mut u32).write_unaligned(9u32);
			}
			let t21 = x38;
			x38 = x38.wrapping_add(1u32);
		}
		x40 = 0u32;
		't22: loop {
			if !(x40 < x13) { break; }
			't23: {
				x41 = 2528u32.wrapping_add(16u32.wrapping_mul(x40));
				x42 = (x12.wrapping_add((x41 as u64) as usize) as *const u32).read_unaligned();
				x43 = (x12.wrapping_add((x41.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
				if (((x12.wrapping_add((((x41).wrapping_add(12u32)) as u64) as usize) as *const u32).read_unaligned()) != (0u32)) {
					break 't23;
				}
				x44 = i58b991bcb9a2d80c(l, lid0, live, x12, x13, x14, x40);
				x45 = 0u32;
				't24: loop {
					if !(x45 < x43) { break; }
					't25: {
						x46 = (x12.wrapping_add((x14.wrapping_add(4u32.wrapping_mul(x42.wrapping_add(x45))) as u64) as usize) as *const u32).read_unaligned();
						x47 = i991df96d0f74333b(l, lid0, live, x12, x46);
						let mut t26: bool = x44;
						if t26 {
							t26 = x47 == 3u32;
						}
						if t26 {
							break 't25;
						}
						if ((x47) == (0u32)) {
							let t27 = x23;
							x23 = x23.wrapping_add(1u32);
						} else {
							if ((x47) == (1u32)) {
								let t28 = x24;
								x24 = x24.wrapping_add(1u32);
							} else {
								if ((x47) == (2u32)) {
									let t29 = x25;
									x25 = x25.wrapping_add(1u32);
								} else {
									let t30 = x26;
									x26 = x26.wrapping_add(1u32);
								}
							}
						}
						let mut t31: bool = x47 == 2u32;
						if t31 {
							t31 = i5941b945132c67a8(l, lid0, live, x12, x13, x14, x46);
						}
						if t31 {
							let t32 = x27;
							x27 = x27.wrapping_add(1u32);
						}
					}
					let t33 = x45;
					x45 = x45.wrapping_add(1u32);
				}
			}
			let t34 = x40;
			x40 = x40.wrapping_add(1u32);
		}
		x48 = x15;
		x49 = x48.wrapping_add(4u32.wrapping_mul(x23));
		x50 = x49.wrapping_add(4u32.wrapping_mul(x24));
		x51 = x50.wrapping_add(4u32.wrapping_mul(x25));
		x52 = 0u32;
		x53 = 0u32;
		x54 = x27;
		x55 = 0u32;
		x56 = 0u32;
		x57 = 0u32;
		't35: loop {
			if !(x57 < x13) { break; }
			't36: {
				x58 = 2528u32.wrapping_add(16u32.wrapping_mul(x57));
				x59 = (x12.wrapping_add((x58 as u64) as usize) as *const u32).read_unaligned();
				x60 = (x12.wrapping_add((x58.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
				x61 = (x12.wrapping_add((x58.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned();
				if ((x61) != (0u32)) {
					let t37 = x16;
					x16 = x16.wrapping_add(1u32);
					let t38 = idf479d7f8e343e6f(l, lid0, live, arg0, x11_8, x57, 0u32);
					x62 = lo(t38);
					let t39 = idf479d7f8e343e6f(l, lid0, live, arg0, x11_8, x57, 1u32);
					x63 = lo(t39);
					let t40: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(x62[r]), vreinterpretq_s32_u32(x22[r]))));
					let t41: R<2> = R(core::array::from_fn(|r| vorrq_u32(vdupq_n_u32(if x17 == 0u32 { u32::MAX } else { 0 }), t40[r])));
					let t42 = ceq_r(x62, x22);
					let t43 = clt_r(x63, x18);
					let t44 = t42 & t43;
					let t45 = t41 | t44;
					let t46 = t45 & live;
					if any(&t46) {
						x22 = x62;
						x18 = x63;
						x17 = x61;
					}
					break 't36;
				}
				x64 = i58b991bcb9a2d80c(l, lid0, live, x12, x13, x14, x57);
				x65 = 0u32;
				't47: loop {
					if !(x65 < x60) { break; }
					't48: {
						x66 = (x12.wrapping_add((x14.wrapping_add(4u32.wrapping_mul(x59.wrapping_add(x65))) as u64) as usize) as *const u32).read_unaligned();
						x67 = (x12.wrapping_add((x66.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
						x68 = x66.wrapping_add(48u32);
						x69 = i991df96d0f74333b(l, lid0, live, x12, x66);
						let mut t49: bool = x64;
						if t49 {
							t49 = x69 == 3u32;
						}
						if t49 {
							break 't48;
						}
						x70 = (x12.wrapping_add((x66.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
						x71 = 4294967295u32;
						x72 = 0u32;
						loop {
							let mut t50: bool = x72 < 8u32;
							if t50 {
								t50 = x71 == 4294967295u32;
							}
							if !t50 { break; }
							let mut t51: bool = x70 != 0u32;
							if t51 {
								t51 = (x12.wrapping_add((320u32.wrapping_add(4u32.wrapping_mul(13u32.wrapping_add(x72))) as u64) as usize) as *const u32).read_unaligned() == x70;
							}
							if t51 {
								x71 = x72;
							}
							let t52 = x72;
							x72 = x72.wrapping_add(1u32);
						}
						(x12.wrapping_add((x66.wrapping_add(44u32) as u64) as usize) as *mut u32).write_unaligned(x71);
						let mut t53: bool = x71 == 4294967295u32;
						if t53 {
							t53 = x69 == 0u32;
						}
						if t53 {
							let t54 = x20;
							x20 = x20.wrapping_add(1u32);
						}
						if (((x12.wrapping_add((((x66).wrapping_add(28u32)) as u64) as usize) as *const u32).read_unaligned()) > (x19)) {
							x19 = (x12.wrapping_add((x66.wrapping_add(28u32) as u64) as usize) as *const u32).read_unaligned();
						}
						let t55 = iecadff7adeef9ac8(l, lid0, live, x12, x66);
						x21 = x21.wrapping_add(t55);
						if ((x69) == (0u32)) {
							let t56 = x52;
							x52 = x52.wrapping_add(1u32);
							(x12.wrapping_add((x48.wrapping_add(4u32.wrapping_mul(t56)) as u64) as usize) as *mut u32).write_unaligned(x59.wrapping_add(x65));
						} else {
							if ((x69) == (1u32)) {
								let t57 = x53;
								x53 = x53.wrapping_add(1u32);
								(x12.wrapping_add((x49.wrapping_add(4u32.wrapping_mul(t57)) as u64) as usize) as *mut u32).write_unaligned(x59.wrapping_add(x65));
							} else {
								let mut t58: bool = x69 == 2u32;
								if t58 {
									t58 = i5941b945132c67a8(l, lid0, live, x12, x13, x14, x66);
								}
								if t58 {
									let t59 = x56;
									x56 = x56.wrapping_add(1u32);
									(x12.wrapping_add((x50.wrapping_add(4u32.wrapping_mul(t59)) as u64) as usize) as *mut u32).write_unaligned(x59.wrapping_add(x65));
								} else {
									if ((x69) == (2u32)) {
										let t60 = x54;
										x54 = x54.wrapping_add(1u32);
										(x12.wrapping_add((x50.wrapping_add(4u32.wrapping_mul(t60)) as u64) as usize) as *mut u32).write_unaligned(x59.wrapping_add(x65));
									} else {
										let t61 = x55;
										x55 = x55.wrapping_add(1u32);
										(x12.wrapping_add((x51.wrapping_add(4u32.wrapping_mul(t61)) as u64) as usize) as *mut u32).write_unaligned(x59.wrapping_add(x65));
									}
								}
							}
						}
						x73 = 0u32;
						loop {
							if !(x73 < x67) { break; }
							x68 = x68.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul((x12.wrapping_add((x68.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned()))));
							let t62 = x73;
							x73 = x73.wrapping_add(1u32);
						}
						if x64 {
							(x12.wrapping_add((x68.wrapping_add(12u32) as u64) as usize) as *mut u32).write_unaligned((x12.wrapping_add((x68.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned() | 16777216u32);
						}
					}
					let t63 = x65;
					x65 = x65.wrapping_add(1u32);
				}
			}
			let t64 = x57;
			x57 = x57.wrapping_add(1u32);
		}
		let t65 = i446ca9c9dddddd3c(l, lid0, live, x12, x13);
		(x12.wrapping_add(476usize) as *mut u32).write_unaligned(t65);
		(x12.wrapping_add(460usize) as *mut u32).write_unaligned(x16);
		(x12.wrapping_add(496usize) as *mut u32).write_unaligned(x19);
		(x12.wrapping_add(500usize) as *mut u32).write_unaligned(x23);
		(x12.wrapping_add(504usize) as *mut u32).write_unaligned(x48);
		(x12.wrapping_add(512usize) as *mut u32).write_unaligned(x24);
		(x12.wrapping_add(516usize) as *mut u32).write_unaligned(x49);
		(x12.wrapping_add(520usize) as *mut u32).write_unaligned(x25);
		(x12.wrapping_add(524usize) as *mut u32).write_unaligned(x50);
		(x12.wrapping_add(528usize) as *mut u32).write_unaligned(x26);
		(x12.wrapping_add(532usize) as *mut u32).write_unaligned(x51);
		(x12.wrapping_add(508usize) as *mut u32).write_unaligned(x20);
		(x12.wrapping_add(536usize) as *mut u32).write_unaligned(x27);
		(x12.wrapping_add(540usize) as *mut u32).write_unaligned(x21);
		if ((x17) != (0u32)) {
			(x12.wrapping_add(464usize) as *mut u32).write_unaligned(x17);
			let t66 = bits(&live);
			if t66 != 0 {
			    let j = 31 - t66.leading_zeros() as usize;
			    (x12.wrapping_add(468usize) as *mut u32).write_unaligned(words2(x22)[j]);
			}
			let t67 = bits(&live);
			if t67 != 0 {
			    let j = 31 - t67.leading_zeros() as usize;
			    (x12.wrapping_add(472usize) as *mut u32).write_unaligned(words2(x18)[j]);
			}
		}
		(arg5.wrapping_add(103u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x12.wrapping_add(492usize) as *const u32).read_unaligned().wrapping_sub(320u32));
		if ((x16) != (0u32)) {
			(arg5.wrapping_add(90u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(2147483648u32 | x17);
		}
	}
}

/// `wv_px_first`.
pub(super) unsafe fn ibb38890e5d72d4af(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32, x5: u32) -> R<2> {
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x7 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x6 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if x6 <= x3 { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let t2: R<2>;
		let t3 = bits(&t0);
		if t3.count_ones() <= 2 {
			let mut t4 = [0u32; 8];
			let mut t5 = t3;
			while t5 != 0 {
				let j = t5.trailing_zeros() as usize;
				t5 &= t5 - 1;
				let t6 = ifc2dc792248371e5(l, lid0, splat(u32::MAX), x0, x6);
				t4[j] = t6;
			}
			t2 = regs2(t4);
		} else {
			let t7 = ifc2dc792248371e5(l, lid0, t0, x0, x6);
			t2 = splat(t7);
		}
		let t8: R<2>;
		let t9 = bits(&t0);
		if t9.count_ones() <= 2 {
			let t10 = words2(t2);
			let mut t11 = [0u32; 8];
			let mut t12 = t9;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = i62155d9512bf46fa(l, lid0, splat(u32::MAX), x0, t10[j]);
				t11[j] = t13;
			}
			t8 = regs2(t11);
		} else {
			let t14 = splat64(x0 as usize as u64);
			t8 = i3235ebf0dfd9f4aa(l, lid0, t0, t14, t2);
		}
		let t15 = splat(24u32);
		let t16 = t8 + t15;
		let t17 = ix_on(t0, t16);
		x7 = ld_u32(x0 as *const u8, t17, 1);
		x8 = 1u32;
		let mut t18 = t0;
		loop {
			let t19 = splat(x8);
			let t20 = clt_r(t19, x7);
			let mut t21: bool = x6 < x3;
			if !t21 {
				t21 = x8 < x4;
			}
			let t22 = splat(if t21 { u32::MAX } else { 0 });
			let t23 = t20 & t22;
			t18 = t18 & t23;
			if !any(&t18) { break; }
			let t24: R<2>;
			let t25 = bits(&t18);
			if t25.count_ones() <= 2 {
				let mut t26 = [0u32; 8];
				let mut t27 = t25;
				while t27 != 0 {
					let j = t27.trailing_zeros() as usize;
					t27 &= t27 - 1;
					let t28 = iee72b981b358870e(l, lid0, splat(u32::MAX), x0, x1, x2, x6, x8);
					t26[j] = vgetq_lane_u32::<0>(t28[0]);
				}
				t24 = regs2(t26);
			} else {
				t24 = iee72b981b358870e(l, lid0, t18, x0, x1, x2, x6, x8);
			}
			let t29 = splat(x5);
			let t30 = ceq_r(t24, t29);
			let t31 = t18 & t30;
			{
				let t32 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t31, t32, res);
				live = live & !t31;
			}
			let t33 = t18 & live;
			let t34 = x8;
			x8 = x8.wrapping_add(1u32);
			t18 = t18 & live;
		}
		let t35 = t0 & live;
		let t36 = x6;
		x6 = x6.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t37 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t37, res);
		live = live & !live;
	}
	res
}

/// `k0_atom`.
pub(super) unsafe fn ibb3e8944856514e5(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 34], x1b: *const u8, x1i: u32, x2: R<2>, x3: R<2>, x4: R<4>, x5: R<2>, x6: &mut R<2>) -> R<2> {
	let [mut x8, mut x9] = [Z2; 2];
	let mut x7 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		x8 = ibab39278e060a853(l, lid0, t0, &mut (*x0), x5, &mut x7, &mut (*x6));
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x8, t1);
		let t3 = t0 & t2;
		{
			res = bsl_r(t3, x8, res);
			live = live & !t3;
		}
		t0 = t0 & live;
		if any(&t0) {
			let t4 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			t0 = t0 & t4;
		}
		if !any(&t0) { break; }
	}
	if any(&live) {
		let t5 = sx64(x3);
		let t6 = cat_w(lo(x2), Z2);
		let t7 = splat64(((-1i32) as i64) as u64);
		i291dc1c62342b9aa(l, lid0, live, x1b, x1i, 1u32, (*x0)[22], t6, t5, t7, x4, x7);
		x9 = id7b7b92daa0cd349(l, lid0, live, &mut (*x0), x5, 30u32);
		let t8 = splat(4294967295u32);
		let t9 = ceq_r(x9, t8);
		let mut t10 = Z2;
		let t11 = live & t9;
		let t12 = live & !t9;
		{
			t10 = bsl_r(t11, t8, t10);
		}
		if any(&t12) {
			let t13 = i0cd77a12a54b5d50(l, lid0, t12, &mut (*x0), x1b, x1i, x2, x3, x9, &mut (*x6));
			t10 = bsl_r(t12, t13, t10);
		}
		res = bsl_r(live, t10, res);
		live = live & !live;
	}
	res
}

/// `runs_diff`.
pub(super) unsafe fn ibb48788fdacf9211(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) {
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
	i7f36615dcdab47b1(l, lid0, live, x0, x1, x2);
}

/// `wv_xemit`.
pub(super) unsafe fn ibb76d9f04fa9ab38(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: i32, x4: *const u8, x5: u32, x6: u32) -> u32 {
    let a0: *const u8 = (x0.wrapping_add(24usize) as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(32usize) as *const u32).read_unaligned();
    let a2: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	if ((x4) != (((0u64) as u64 as usize as *const u8))) {
		let t0 = ia8c1ceacce0f0c69(l, lid0, live, a2, x1);
		i801f0b8e448c8dac(l, lid0, live, a0, a1, x4, x5.wrapping_add(x6), x3, t0, x2);
	}
	res = x6.wrapping_add(1u32);
	return res;
}

/// `rl_head`.
pub(super) unsafe fn ibb919bbb73ddef64(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = Z2;
	let t1 = ceq_r(x2, t0);
	let t2 = splat(4u32);
	let t3 = ceq_r(x2, t2);
	let t4 = t1 | t3;
	let t5 = live & t4;
	if any(&t5) {
		let t6: R<2>;
		let t7 = bits(&t5);
		if t7.count_ones() <= 2 {
			let t8 = words4(x0);
			let t9 = words2(x1);
			let mut t10 = [0u32; 8];
			let mut t11 = t7;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, t9[j], 3u32);
				t10[j] = t12;
			}
			t6 = regs2(t10);
		} else {
			t6 = iac98e9ce7091c25a(l, lid0, t5, x0, x1, 3u32);
		}
		res = bsl_r(t5, t6, res);
		live = live & !t5;
	}
	if any(&live) {
		let t13 = splat(1u32);
		let t14 = ceq_r(x2, t13);
		let t15 = live & t14;
		if any(&t15) {
			let t16: R<2>;
			let t17 = bits(&t15);
			if t17.count_ones() <= 2 {
				let t18 = words4(x0);
				let t19 = words2(x1);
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
				t16 = iac98e9ce7091c25a(l, lid0, t15, x0, x1, 2u32);
			}
			res = bsl_r(t15, t16, res);
			live = live & !t15;
		}
		if any(&live) {
			let t23 = splat(0i32 as u32);
			let t24: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x3[r]), vreinterpretq_s32_u32(t23[r]))));
			let mut t25 = Z2;
			let t26 = live & t24;
			let t27 = live & !t24;
			if any(&t26) {
				let t28: R<2>;
				let t29 = bits(&t26);
				if t29.count_ones() <= 2 {
					let t30 = words4(x0);
					let t31 = words2(x1);
					let mut t32 = [0u32; 8];
					let mut t33 = t29;
					while t33 != 0 {
						let j = t33.trailing_zeros() as usize;
						t33 &= t33 - 1;
						let t34 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t30[8 + j] as u64) << 32 | t30[j] as u64) as usize as *const u8, t31[j], 3u32);
						t32[j] = t34;
					}
					t28 = regs2(t32);
				} else {
					t28 = iac98e9ce7091c25a(l, lid0, t26, x0, x1, 3u32);
				}
				t25 = bsl_r(t26, t28, t25);
			}
			if any(&t27) {
				let t35: R<2>;
				let t36 = bits(&t27);
				if t36.count_ones() <= 2 {
					let t37 = words4(x0);
					let t38 = words2(x1);
					let mut t39 = [0u32; 8];
					let mut t40 = t36;
					while t40 != 0 {
						let j = t40.trailing_zeros() as usize;
						t40 &= t40 - 1;
						let t41 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t37[8 + j] as u64) << 32 | t37[j] as u64) as usize as *const u8, t38[j], 2u32);
						t39[j] = t41;
					}
					t35 = regs2(t39);
				} else {
					t35 = iac98e9ce7091c25a(l, lid0, t27, x0, x1, 2u32);
				}
				t25 = bsl_r(t27, t35, t25);
			}
			res = bsl_r(live, t25, res);
			live = live & !live;
		}
	}
	res
}

/// `sk_rank_put`.
#[inline]
pub(super) unsafe fn ibbc77d3b7a0c1334(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: i64, x2: u64) {
	let mut x3: u64 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x3 = i82d5e9f9a24ae36f(l, lid0, live, x1);
	let t0 = i9c95cad1ff42e2de(l, lid0, live, x3);
	let t1 = i57e3d928ef3cb995(l, lid0, live, x3);
	let t2 = i1e17bc04b79df553(l, lid0, live, t0, t1);
	(x0.wrapping_add(51536usize).wrapping_add((t2 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x0.wrapping_add(51536usize).wrapping_add((t2 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(x2 as u32));
}

/// `clif_bloom_mask`.
pub(super) unsafe fn ibbfc0a44cf8a69a5(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u64) -> u64 {
	let mut x3: u32 = 0;
	let mut x4: u64 = 0;
	let mut x5: u64 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u64 = 0;
	let mut x9: u64 = 0;
	let mut x10: u64 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u64 = 0;
	let mut x14: u64 = 0;
	let mut x15: u64 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: u64 = 0;
	let mut x19: u64 = 0;
	let mut x20: u64 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u64 = 0;
	let mut x24: u64 = 0;
	let mut x25: u64 = 0;
	let mut x26: u32 = 0;
	let mut x27: u32 = 0;
	let mut x28: u64 = 0;
	let mut x29: u64 = 0;
	let mut x30: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	x3 = 0u32;
	x4 = 0u64;
	x3 = x1;
	x4 = x2;
	x5 = 0u64;
	x6 = x4.wrapping_shr(0u64 as u32) as u32;
	x7 = x6 & 63u32;
	x8 = 1u64;
	x9 = x8.wrapping_shl(((x7 & 63u32) as u64) as u32);
	x10 = x5 | x9;
	x11 = x4.wrapping_shr(6u64 as u32) as u32;
	x12 = x11 & 63u32;
	x13 = 1u64;
	x14 = x13.wrapping_shl(((x12 & 63u32) as u64) as u32);
	x15 = x10 | x14;
	x16 = x4.wrapping_shr(12u64 as u32) as u32;
	x17 = x16 & 63u32;
	x18 = 1u64;
	x19 = x18.wrapping_shl(((x17 & 63u32) as u64) as u32);
	x20 = x15 | x19;
	x21 = x4.wrapping_shr(18u64 as u32) as u32;
	x22 = x21 & 63u32;
	x23 = 1u64;
	x24 = x23.wrapping_shl(((x22 & 63u32) as u64) as u32);
	x25 = x20 | x24;
	x26 = x4.wrapping_shr(24u64 as u32) as u32;
	x27 = x26 & 63u32;
	x28 = 1u64;
	x29 = x28.wrapping_shl(((x27 & 63u32) as u64) as u32);
	x30 = x25 | x29;
	res = x30;
	return res;
}

/// `state_get`.
#[inline]
pub(super) unsafe fn ibc47929f9d0a8856(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = iba0bd80d9d113f35(l, lid0, live, x0, x1, x2);
	let t1 = ib9ad02f920ed03d6(l, lid0, live, x0, t0);
	res = i5cc1bed2d3229447(l, lid0, live, t1.as_ptr(), x2, x3);
	return res;
}

/// `wave_gate_gate_inner`.
pub(super) unsafe fn ibc79f2377f77deca(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x15: bool = false;
	let mut x16: bool = false;
	let mut x17: u32 = 0;
	let mut x22: u32 = 0;
	let mut x25: *const u8 = core::ptr::null();
	let mut x26: u32 = 0;
	let [mut x19, mut x20, mut x21, mut x23, mut x24] = [Z2; 5];
	let [mut x13, mut x14, mut x18] = [Z4; 3];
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
		let mut t11 = live;
		let mut t12 = Z2;
		loop {
			let mut t13 = Z2;
			x11 = (arg2.wrapping_add(4usize) as *const u32).read_unaligned();
			x12 = (arg2 as *const u32).read_unaligned();
			let mut t14: bool = x12 == 4u32;
			if !t14 {
				t14 = x12 == 3u32;
			}
			if t14 {
				let t15: R<4>;
				let t16 = bits(&t11);
				if t16.count_ones() <= 2 {
					let mut t17 = [0u32; 16];
					let mut t18 = t16;
					while t18 != 0 {
						let j = t18.trailing_zeros() as usize;
						t18 &= t18 - 1;
						let t19 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						let t20: u64 = t19 as usize as u64;
						t17[j] = t20 as u32;
						t17[8 + j] = (t20 >> 32) as u32;
					}
					t15 = regs4(t17);
				} else {
					let t21 = if760e5411abc21d8(l, lid0, t11, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					t15 = splat64(t21 as usize as u64);
				}
				let t22: R<2>;
				let t23 = bits(&t11);
				if t23.count_ones() <= 2 {
					let t24 = words4(t15);
					let mut t25 = [0u32; 8];
					let mut t26 = t23;
					while t26 != 0 {
						let j = t26.trailing_zeros() as usize;
						t26 &= t26 - 1;
						let t27 = id97af64fc56f8a79(l, lid0, splat(u32::MAX), ((t24[8 + j] as u64) << 32 | t24[j] as u64) as usize as *const u8);
						t25[j] = t27;
					}
					t22 = regs2(t25);
				} else {
					t22 = i4ced0396fb2023ef(l, lid0, t11, t15);
				}
				let t28 = splat(4u32);
				let t29 = t28 * t22;
				let t30 = splat(384u32);
				let t31 = t30 + t29;
				let t32 = cat_w(lo(t31), Z2);
				let t33 = ic39b5577d2f0ba3d(l, lid0, t11, arg5, 10u32, t32);
				if !(t33) {
					t12 = t12 | t11;
				}
				let t34: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t11[r], live[r]), t12[r]), t13[r])));
				if any(&t34) {
					let t35: R<4>;
					let t36 = bits(&t11);
					if t36.count_ones() <= 2 {
						let mut t37 = [0u32; 16];
						let mut t38 = t36;
						while t38 != 0 {
							let j = t38.trailing_zeros() as usize;
							t38 &= t38 - 1;
							let t39 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t40: u64 = t39 as usize as u64;
							t37[j] = t40 as u32;
							t37[8 + j] = (t40 >> 32) as u32;
						}
						t35 = regs4(t37);
					} else {
						let t41 = if760e5411abc21d8(l, lid0, t11, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t35 = splat64(t41 as usize as u64);
					}
					let t42 = t35 + splat64(320u64);
					let t43 = Z2;
					sta_u32(t42, t11, t43);
					if ((x12) == (3u32)) {
						t12 = t12 | t11;
					}
				}
			}
			let t44: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t11[r], live[r]), t12[r]), t13[r])));
			if any(&t44) {
				let t45: R<4>;
				let t46 = bits(&t11);
				if t46.count_ones() <= 2 {
					let mut t47 = [0u32; 16];
					let mut t48 = t46;
					while t48 != 0 {
						let j = t48.trailing_zeros() as usize;
						t48 &= t48 - 1;
						let t49 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						let t50: u64 = t49 as usize as u64;
						t47[j] = t50 as u32;
						t47[8 + j] = (t50 >> 32) as u32;
					}
					t45 = regs4(t47);
				} else {
					let t51 = if760e5411abc21d8(l, lid0, t11, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					t45 = splat64(t51 as usize as u64);
				}
				x13 = t45;
				let t52 = addrs_w(x13, t11);
				let t53: R<4>;
				let t54 = bits(&t11);
				if t54.count_ones() <= 2 {
					let mut t55 = [0u32; 16];
					let mut t56 = t54;
					while t56 != 0 {
						let j = t56.trailing_zeros() as usize;
						t56 &= t56 - 1;
						let t57 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						let t58: u64 = t57 as usize as u64;
						t55[j] = t58 as u32;
						t55[8 + j] = (t58 >> 32) as u32;
					}
					t53 = regs4(t55);
				} else {
					let t59 = if760e5411abc21d8(l, lid0, t11, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					t53 = splat64(t59 as usize as u64);
				}
				x14 = t53;
				let t60 = addrs_w(x14, t11);
				let t61 = x14 + splat64(352u64);
				let t62: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(352u64 as u64 as usize));
				let t63 = ldj_u32(|j| (t62[j] as *const u8) as *const u8);
				let t64 = Z2;
				let t65 = ceq_r(t63, t64);
				let t66 = x14 + splat64(356u64);
				let t67: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(356u64 as u64 as usize));
				let t68 = ldj_u32(|j| (t67[j] as *const u8) as *const u8);
				let t69 = cne_r(t68, t64);
				let t70 = t65 | t69;
				let t71 = t70 & t11;
				if any(&t71) {
					t12 = t12 | t11;
				}
				let t72: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t11[r], live[r]), t12[r]), t13[r])));
				if any(&t72) {
					let t73 = x14 + splat64(324u64);
					let t74: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(324u64 as u64 as usize));
					let t75 = ldj_u32(|j| (t74[j] as *const u8) as *const u8);
					let t76 = cne_r(t75, t64);
					let t77 = t76 & t11;
					if any(&t77) {
						let t78 = x14 + splat64(356u64);
						let t79: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(356u64 as u64 as usize));
						let t80 = splat(1u32);
						sta_u32(t78, t11, t80);
						t12 = t12 | t11;
					}
					let t81: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t11[r], live[r]), t12[r]), t13[r])));
					if any(&t81) {
						x15 = 0i32 != 0;
						x16 = 0i32 != 0;
						x17 = 0u32;
						't82: loop {
							if !(x17 < 8u32) { break; }
							't83: {
								let t84: R<2>;
								let t85 = bits(&t11);
								if t85.count_ones() <= 2 {
									let t86 = words4(x13);
									let mut t87 = [0u32; 8];
									let mut t88 = t85;
									while t88 != 0 {
										let j = t88.trailing_zeros() as usize;
										t88 &= t88 - 1;
										let t89 = icc4d9245d95b658a(l, lid0, splat(u32::MAX), ((t86[8 + j] as u64) << 32 | t86[j] as u64) as usize as *const u8, x11.wrapping_mul(8u32).wrapping_add(x17));
										t87[j] = if t89 { u32::MAX } else { 0 };
									}
									t84 = regs2(t87);
								} else {
									let t90 = splat(x11.wrapping_mul(8u32).wrapping_add(x17));
									t84 = i8012ae76150c141c(l, lid0, t11, x13, t90);
								}
								let t91 = !t84;
								let t92 = t91 & t11;
								if any(&t92) {
									break 't83;
								}
								let t93: R<4>;
								let t94 = bits(&t11);
								if t94.count_ones() <= 2 {
									let mut t95 = [0u32; 16];
									let mut t96 = t94;
									while t96 != 0 {
										let j = t96.trailing_zeros() as usize;
										t96 &= t96 - 1;
										let t97: u32 = (arg1.wrapping_add((2u32.wrapping_add(x17) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
										let t98 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, t97);
										let t99: u64 = t98 as usize as u64;
										t95[j] = t99 as u32;
										t95[8 + j] = (t99 >> 32) as u32;
									}
									t93 = regs4(t95);
								} else {
									let t100: u32 = (arg1.wrapping_add((2u32.wrapping_add(x17) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
									let t101 = if760e5411abc21d8(l, lid0, t11, arg0, t100);
									t93 = splat64(t101 as usize as u64);
								}
								x18 = t93;
								let t102 = addrs_w(x18, t11);
								let t103: R<2>;
								let t104 = bits(&t11);
								if t104.count_ones() <= 2 {
									let t105 = words4(x18);
									let mut t106 = [0u32; 8];
									let mut t107 = t104;
									while t107 != 0 {
										let j = t107.trailing_zeros() as usize;
										t107 &= t107 - 1;
										let t108 = idd17666eae9f8eed(l, lid0, splat(u32::MAX), ((t105[8 + j] as u64) << 32 | t105[j] as u64) as usize as *const u8);
										t106[j] = if t108 { u32::MAX } else { 0 };
									}
									t103 = regs2(t106);
								} else {
									t103 = idf1bf0d3e4699a50(l, lid0, t11, x18);
								}
								x19 = t103;
								let mut t109 = Z2;
								let t110 = t11 & x19;
								let t111 = t11 & !x19;
								if any(&t110) {
									let t112: R<2>;
									let t113 = bits(&t110);
									if t113.count_ones() <= 2 {
										let t114 = words4(x18);
										let mut t115 = [0u32; 8];
										let mut t116 = t113;
										while t116 != 0 {
											let j = t116.trailing_zeros() as usize;
											t116 &= t116 - 1;
											let t117 = ib982d6185cf64269(l, lid0, splat(u32::MAX), ((t114[8 + j] as u64) << 32 | t114[j] as u64) as usize as *const u8);
											t115[j] = t117;
										}
										t112 = regs2(t115);
									} else {
										t112 = ibac6f3f262721009(l, lid0, t110, x18);
									}
									t109 = bsl_r(t110, t112, t109);
								}
								{
									t109 = bsl_r(t111, t64, t109);
								}
								x20 = t109;
								let mut t118 = Z2;
								let t119 = t11 & x19;
								let t120 = t11 & !x19;
								{
									let t121 = x18 + splat64(340u64);
									let t122: [usize; 8] = core::array::from_fn(|j| t102[j].wrapping_add(340u64 as u64 as usize));
									let t123 = ldj_u32(|j| (t122[j] as *const u8) as *const u8);
									t118 = bsl_r(t119, t123, t118);
								}
								{
									t118 = bsl_r(t120, t64, t118);
								}
								x21 = t118;
								x22 = 384u32.wrapping_add(8u32.wrapping_mul(x17));
								let t124 = x14 + splat64(x22.wrapping_add(4u32) as u64);
								let t125: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add((x22.wrapping_add(4u32) as u64) as u64 as usize));
								x23 = ldj_u32(|j| (t125[j] as *const u8) as *const u8);
								let t126 = cgt_r(x21, t64);
								let t127 = t126 & t11;
								if any(&t127) {
									x16 = 1i32 != 0;
								}
								let t128 = cgt_r(x20, x23);
								let t129 = t128 & t11;
								if any(&t129) {
									x15 = 1i32 != 0;
								}
								if ((x12) == (2u32)) {
									let t130 = x14 + splat64(x22 as u64);
									let t131: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add((x22 as u64) as u64 as usize));
									sta_u32(t130, t11, x23);
									let t132 = x14 + splat64(x22.wrapping_add(4u32) as u64);
									let t133: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add((x22.wrapping_add(4u32) as u64) as u64 as usize));
									sta_u32(t132, t11, x20);
								}
							}
							let t134 = x17;
							x17 = x17.wrapping_add(1u32);
						}
						if ((x12) == (2u32)) {
							t12 = t12 | t11;
						}
						let t135: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t11[r], live[r]), t12[r]), t13[r])));
						if any(&t135) {
							if x16 {
								let t136 = x14 + splat64(356u64);
								let t137: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(356u64 as u64 as usize));
								let t138 = splat(2u32);
								sta_u32(t136, t11, t138);
								t12 = t12 | t11;
							}
							let t139: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t11[r], live[r]), t12[r]), t13[r])));
							if any(&t139) {
								let t140 = x14 + splat64(364u64);
								let t141: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(364u64 as u64 as usize));
								let t142 = ldj_u32(|j| (t141[j] as *const u8) as *const u8);
								let t143 = splat(1u32);
								let t144 = ceq_r(t142, t143);
								let t145 = t144 & t11;
								if any(&t145) {
									let t146 = x14 + splat64(372u64);
									let t147: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(372u64 as u64 as usize));
									x24 = ldj_u32(|j| (t147[j] as *const u8) as *const u8);
									let t148 = x14 + splat64(372u64);
									let t149: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(372u64 as u64 as usize));
									sta_u32(t148, t11, t64);
									let t150 = cne_r(x24, t64);
									let t151 = t150 & t11;
									if any(&t151) {
										let t152 = splat(4294967295u32);
										let t153 = t152 - x24;
										let t154 = x14 + splat64(368u64);
										let t155: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(368u64 as u64 as usize));
										sta_u32(t154, t11, t153);
									} else {
										let t156 = x14 + splat64(364u64);
										let t157: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(364u64 as u64 as usize));
										let t158 = splat(2u32);
										sta_u32(t156, t11, t158);
									}
								} else {
									let t159 = x14 + splat64(364u64);
									let t160: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(364u64 as u64 as usize));
									sta_u32(t159, t11, t64);
									if !(x15) {
										let t161 = x14 + splat64(356u64);
										let t162: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(356u64 as u64 as usize));
										sta_u32(t161, t11, t143);
										t12 = t12 | t11;
									}
								}
								let t163: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t11[r], live[r]), t12[r]), t13[r])));
								if any(&t163) {
									let t164 = x14 + splat64(352u64);
									let t165: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(352u64 as u64 as usize));
									let t166 = ldj_u32(|j| (t165[j] as *const u8) as *const u8);
									let t167 = splat(1024u32);
									let t168 = cge_r(t166, t167);
									let t169 = t168 & t11;
									if any(&t169) {
										let t170 = x14 + splat64(356u64);
										let t171: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(356u64 as u64 as usize));
										sta_u32(t170, t11, t143);
										i2329d7a816eb4e40(l, lid0, t11, x14, arg5, 6u32);
										t12 = t12 | t11;
									}
									let t172: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t11[r], live[r]), t12[r]), t13[r])));
									if any(&t172) {
										let t173 = x14 + splat64(352u64);
										let t174: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(352u64 as u64 as usize));
										let t175 = ldj_u32(|j| (t174[j] as *const u8) as *const u8);
										let t176 = t175 + t143;
										let t177 = x14 + splat64(352u64);
										let t178: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(352u64 as u64 as usize));
										sta_u32(t177, t11, t176);
									}
								}
							}
						}
					}
				}
			}
			t11 = t11 & !t12;
			if any(&t11) {
				let t179 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				t11 = t11 & t179;
			}
			if !any(&t11) { break; }
		}
		x25 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x26 = 320u32.wrapping_add(4u32.wrapping_mul((arg2.wrapping_add(8usize) as *const u32).read_unaligned()));
		if (((x26).wrapping_add(4u32)) <= ((arg5.wrapping_add((11u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned())) {
			let mut t180: bool = (x25.wrapping_add(352usize) as *const u32).read_unaligned() != 0u32;
			if t180 {
				t180 = (x25.wrapping_add(356usize) as *const u32).read_unaligned() == 0u32;
			}
			let t181: u32;
			if t180 {
				t181 = 1u32;
			} else {
				t181 = 0u32;
			}
			let t182 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t182.wrapping_add((x26 as u64) as usize) as *mut u32).write_unaligned(t181);
		}
	}
}

/// `named_row`.
pub(super) unsafe fn ibc8ccd5761193c00(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: R<2>, x3b: *const u8, x3i: u32) -> R<2> {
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
			let t1 = splat64(arg0 as usize as u64);
			let t2 = splat(a3 as u32);
			let t3 = splat(t0);
			let t4 = ib22974c45b223b2c(l, lid0, live, t1, t2, x2, t3);
			let t5 = (x8 as u64).wrapping_mul(8u64) as usize / 8;
			x7[t5] = bsl_w(live, t4, x7[t5]);
			let t6 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t7 = splat64(arg0 as usize as u64);
		let t8 = splat(a4 as u32);
		let t9 = i607681d775340f7a(l, lid0, live, t7, t8, &mut x7, &mut x9);
		let t10 = live & t9;
		{
			let t11 = splat(1u32.wrapping_shl(x6 as u32));
			let t12 = x5 | t11;
			x5 = bsl_r(t10, t12, x5);
			let t13 = iota(x3i);
			let t14 = words2(t13);
			stj_u32(t10, x9[0], |j| (x3b.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t14[j] as usize * 12));
		}
		let t15 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = x5;
	return res;
}

/// `wv_proposer`.
pub(super) unsafe fn ibc96a53822f3a309(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: &mut R<2>, x3: &mut R<2>) -> R<2> {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let [mut x4, mut x5, mut x6, mut x9] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = id7607e52564aacda(l, lid0, live, x0b, x0i, x1);
	(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(live, t0, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
	let t1 = Z2;
	(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(live, t1, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
	let t2 = iota(x0i);
	let t3 = ix_on(live, t2);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 120);
	let t5 = splat(12u32);
	let t6 = x1 + t5;
	let t7: R<2> = lo(t6);
	let t8 = t4 + cat_w(t7, Z2);
	let t9 = lda_u32(t8, live);
	let t10 = splat(33423360u32);
	let t11 = t9 & t10;
	x4 = R(core::array::from_fn(|r| vshlq_u32(t11[r], vnegq_s32(vdupq_n_s32((17u32 & 31) as i32)))));
	let t12 = splat(4294967295u32);
	x5 = t12;
	x6 = x1;
	let t13 = ix_on(live, t2);
	let t14 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t13, 120);
	let t15 = i57573a10148c7564(l, lid0, live, t14, x1);
	let t16 = splat(2u32);
	let t17 = cne_r(t15, t16);
	let t18 = ceq_r(x4, t1);
	let t19 = t17 | t18;
	let t20 = live & !t19;
	let mut t21: R<2> = t19;
	if any(&t20) {
		let t22: R<2>;
		let t23 = bits(&t20);
		if t23.count_ones() <= 2 {
			let t24 = words2(x1);
			let mut t25 = [0u32; 8];
			let mut t26 = t23;
			while t26 != 0 {
				let j = t26.trailing_zeros() as usize;
				t26 &= t26 - 1;
				let t27 = ie178aa810b1e4bf5(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t24[j]);
				t25[j] = vgetq_lane_u32::<0>(t27[0]);
			}
			t22 = regs2(t25);
		} else {
			t22 = i42d258598f05ffcf(l, lid0, t20, x0b, x0i, x1);
		}
		t21 = bsl_r(t20, t22, t21);
	}
	let t28 = live & t21;
	{
		res = bsl_r(t28, t12, res);
		live = live & !t28;
	}
	if any(&live) {
		let t29 = ix_on(live, t2);
		let t30 = ld_u64(x0b as *const u8, t29, 120);
		let t31 = ix_on(live, t2);
		let t32 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t31, 120);
		let t33 = ix_on(live, t2);
		let t34 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t33, 120);
		let t35 = ix_on(live, t2);
		let t36 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t35, 120);
		let t37 = ix_on(live, t2);
		let t38 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t37, 120);
		let t39 = ix_on(live, t2);
		let t40 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t39, 120);
		let t41: R<2>;
		let t42 = bits(&live);
		if t42.count_ones() <= 2 {
			let t43 = words4(t40);
			let t44 = words2(x1);
			let mut t45 = [0u32; 8];
			let mut t46 = t42;
			while t46 != 0 {
				let j = t46.trailing_zeros() as usize;
				t46 &= t46 - 1;
				let t47 = ia8c1ceacce0f0c69(l, lid0, splat(u32::MAX), ((t43[8 + j] as u64) << 32 | t43[j] as u64) as usize as *const u8, t44[j]);
				t45[j] = t47;
			}
			t41 = regs2(t45);
		} else {
			t41 = ic0feac778f5355a9(l, lid0, live, t40, x1);
		}
		let t48 = i926b6ac31b2c1475(l, lid0, live, t30, t32, t34, t36, t38, x0b.wrapping_add(40u64 as usize), x0i, t41, t12, t1, t1, t1, t12);
		x8 = 0u32;
		let mut t49 = live;
		loop {
			let t50: R<2> = R(core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32((x8 & 31) as i32)))));
			let t51 = cne_r(t50, t1);
			let t52: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x8 < 8u32 { u32::MAX } else { 0 }), t51[r])));
			t49 = t49 & t52;
			if !any(&t49) { break; }
			let mut t53 = Z2;
			let t54 = ix_on(t49, t2);
			let t55 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t54, 120);
			let t56: R<2>;
			let t57 = bits(&t49);
			if t57.count_ones() <= 2 {
				let t58 = words4(t55);
				let t59 = words2(x6);
				let mut t60 = [0u32; 8];
				let mut t61 = t57;
				while t61 != 0 {
					let j = t61.trailing_zeros() as usize;
					t61 &= t61 - 1;
					let t62 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), ((t58[8 + j] as u64) << 32 | t58[j] as u64) as usize as *const u8, t59[j]);
					t60[j] = t62;
				}
				t56 = regs2(t60);
			} else {
				t56 = icbe997ebadc373c4(l, lid0, t49, t55, x6);
			}
			let t63 = splat(4u32);
			let t64 = t63 * t56;
			let t65 = splat(8u32);
			let t66 = t65 + t64;
			let t67 = t63 * t66;
			let t68 = x6 + t67;
			x6 = bsl_r(t49, t68, x6);
			let t69: R<2> = R(core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32((x8 & 31) as i32)))));
			let t70 = splat(1u32);
			let t71 = t69 & t70;
			let t72 = ceq_r(t71, t1);
			let t73 = t49 & !t72;
			let mut t74: R<2> = t72;
			if any(&t73) {
				let t75: R<2>;
				let t76 = bits(&t73);
				if t76.count_ones() <= 2 {
					let t77 = words2(x6);
					let mut t78 = [0u32; 8];
					let mut t79 = t76;
					while t79 != 0 {
						let j = t79.trailing_zeros() as usize;
						t79 &= t79 - 1;
						let t80 = ie178aa810b1e4bf5(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t77[j]);
						t78[j] = vgetq_lane_u32::<0>(t80[0]);
					}
					t75 = regs2(t78);
				} else {
					t75 = i42d258598f05ffcf(l, lid0, t73, x0b, x0i, x6);
				}
				t74 = bsl_r(t73, t75, t74);
			}
			let t81 = t49 & t74;
			if any(&t81) {
				t53 = t53 | t81;
			}
			let t82: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t49[r], live[r]), t53[r])));
			if any(&t82) {
				let t83 = (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] + t70;
				(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t82, t83, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
				x9 = id7607e52564aacda(l, lid0, t82, t48.as_ptr() as *const u8, 0u32, x6);
				let t84 = clt_r(x9, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
				let t85 = t82 & t84;
				{
					(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(t85, x9, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
					x5 = bsl_r(t85, x6, x5);
				}
			}
			let t86 = t49 & live;
			let t87 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		res = bsl_r(live, x5, res);
		live = live & !live;
	}
	res
}

/// `r64`.
#[inline]
pub(super) unsafe fn ibcacd1d7ecc3da61(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(63u32);
	let t1 = x0 + t0;
	let t2 = splat(!63u32);
	res = t1 & t2;
	return res;
}

/// `enc_slope`.
pub(super) unsafe fn ibd7d757c3beef502(l: &Launch, lid0: u32, k: R<2>, x0: i64, x1: i64, x2: u32) -> i64 {
	let mut x4: bool = false;
	let mut x5: u64 = 0;
	let mut x6: u64 = 0;
	let mut x7: u64 = 0;
	let mut x8: u64 = 0;
	let mut x9: u64 = 0;
	let mut x10: u64 = 0;
	let mut x11: u64 = 0;
	let mut x3_0: u64 = 0;
	let mut x3_8: i64 = 0;
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	if ((x2) < (2u32)) {
		res = 0i64;
		return res;
	}
	let t0 = ic5cb638050d1e405(l, lid0, live, x1);
	let t1 = ic5cb638050d1e405(l, lid0, live, x0);
	let t2 = i15aca34bda10e412(l, lid0, live, t0.as_ptr(), t1.as_ptr());
	x3_0 = (t2.as_ptr() as *const u64).read_unaligned();
	x3_8 = (t2.as_ptr().wrapping_add(8) as *const i64).read_unaligned();
	x4 = x3_8 < 0i64;
	let t3 = ic5cb638050d1e405(l, lid0, live, 0i64);
	let mut t4 = [0u8; 16];
	(t4.as_mut_ptr().add(0) as *mut u64).write_unaligned(x3_0);
	(t4.as_mut_ptr().add(8) as *mut i64).write_unaligned(x3_8);
	let t5 = i15aca34bda10e412(l, lid0, live, t3.as_ptr(), t4.as_ptr());
	let mut t6 = [0u8; 16];
	(t6.as_mut_ptr().add(0) as *mut u64).write_unaligned(x3_0);
	(t6.as_mut_ptr().add(8) as *mut i64).write_unaligned(x3_8);
	let t7 = i20c3674eb50ee109(l, lid0, live, x4, t5.as_ptr(), t6.as_ptr());
	x3_0 = (t7.as_ptr() as *const u64).read_unaligned();
	x3_8 = (t7.as_ptr().wrapping_add(8) as *const i64).read_unaligned();
	x5 = x2.wrapping_sub(1u32) as u64;
	x6 = x3_0.wrapping_shl(16u64 as u32);
	x7 = x3_0.wrapping_shr(48u64 as u32);
	x8 = x7.checked_rem(x5).unwrap_or(0);
	x9 = x8.wrapping_shl(32u64 as u32) | x6.wrapping_shr(32u64 as u32);
	x10 = x9.checked_div(x5).unwrap_or(0);
	x8 = x9.checked_rem(x5).unwrap_or(0);
	x9 = x8.wrapping_shl(32u64 as u32) | (x6 & 4294967295u64);
	x11 = x10.wrapping_shl(32u64 as u32) | x9.checked_div(x5).unwrap_or(0);
	let t8: i64;
	if x4 {
		t8 = 0u64.wrapping_sub(x11) as i64;
	} else {
		t8 = x11 as i64;
	}
	res = t8;
	return res;
}

/// `wv_bound`.
pub(super) unsafe fn ibd8720b799c9b87f(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: *const u8, x8: u32, x9: R<2>, x10: u32) -> R<2> {
    let a0: *const u8 = (x6.wrapping_add(24usize) as *const *const u8).read_unaligned();
	let mut x13: u32 = 0;
	let [mut x11, mut x12, mut x14, mut x15] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(x1 as usize as u64);
	x11 = i57573a10148c7564(l, lid0, live, t0, x9);
	let t1 = i9bf1d2051ef4eca5(l, lid0, live, x11);
	let t2 = live & t1;
	if any(&t2) {
		let t3 = splat64(0u64);
		let t4 = Z2;
		let t5 = i3cad3a9d6a616241(l, lid0, t2, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x9, x10, t3, t4);
		res = bsl_r(t2, t5, res);
		live = live & !t2;
	}
	if any(&live) {
		let t6: R<2>;
		let t7 = bits(&live);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 8];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), 0u32);
				t8[j] = t10;
			}
			t6 = regs2(t8);
		} else {
			let t11 = splat64(x7 as usize as u64);
			let t12 = iota(x8);
			let t13 = Z2;
			t6 = i3440cf059c1b5924(l, lid0, live, t11, t12, t13);
		}
		let t14 = ix_on(live, t6);
		let t15 = ld_u32(x7 as *const u8, t14, 1);
		let t16: R<2>;
		let t17 = bits(&live);
		if t17.count_ones() <= 2 {
			let t18 = words2(t15);
			let mut t19 = [0u32; 8];
			let mut t20 = t17;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = ic9e63fa5ddec24e2(l, lid0, splat(u32::MAX), x1, t18[j]);
				t19[j] = t21;
			}
			t16 = regs2(t19);
		} else {
			t16 = i5ea6efd146c1e7fe(l, lid0, live, x1, t15);
		}
		let t22 = Z2;
		let t23 = ceq_r(t16, t22);
		let t24 = live & t23;
		if any(&t24) {
			let t25 = splat(3u32);
			let t26 = ceq_r(x11, t25);
			let t27 = splat(4u32);
			let t28 = ceq_r(x11, t27);
			let t29 = t26 | t28;
			let t30 = t24 & t29;
			{
				let t31 = splat(1u32);
				res = bsl_r(t30, t31, res);
				live = live & !t30;
			}
			let t32 = t24 & live;
			if any(&t32) {
				let t33 = splat(1u32);
				let t34 = cne_r(x11, t33);
				let t35 = splat(2u32);
				let t36 = cne_r(x11, t35);
				let t37 = t34 & t36;
				let t38 = t32 & t37;
				if any(&t38) {
					let t39 = splat64(0u64);
					let t40 = i3cad3a9d6a616241(l, lid0, t38, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x9, x10, t39, t22);
					res = bsl_r(t38, t40, res);
					live = live & !t38;
				}
				let t41 = t32 & live;
				if any(&t41) {
					let t42: R<2>;
					let t43 = bits(&t41);
					if t43.count_ones() <= 2 {
						let mut t44 = [0u32; 8];
						let mut t45 = t43;
						while t45 != 0 {
							let j = t45.trailing_zeros() as usize;
							t45 &= t45 - 1;
							let t46 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), 1u32);
							t44[j] = t46;
						}
						t42 = regs2(t44);
					} else {
						let t47 = splat64(x7 as usize as u64);
						let t48 = iota(x8);
						t42 = i3440cf059c1b5924(l, lid0, t41, t47, t48, t33);
					}
					let t49 = ix_on(t41, t42);
					x12 = ld_u32(x7 as *const u8, t49, 1);
					let t50 = ia258e27c05138de0(l, lid0, t41, arg0, x2, x12, x3, a0);
					let t51: R<4>;
					let t52 = bits(&t41);
					if t52.count_ones() <= 2 {
						let t53 = words2(x12);
						let mut t54 = [0u32; 16];
						let mut t55 = t52;
						while t55 != 0 {
							let j = t55.trailing_zeros() as usize;
							t55 &= t55 - 1;
							let t56 = i3fb2d955a343f832(l, lid0, splat(u32::MAX), x2, t53[j]);
							let t57: u64 = t56 as u64;
							t54[j] = t57 as u32;
							t54[8 + j] = (t57 >> 32) as u32;
						}
						t51 = regs4(t54);
					} else {
						t51 = i0f38248479890c42(l, lid0, t41, x2, x12);
					}
					let t58: R<2>;
					let t59 = bits(&t41);
					if t59.count_ones() <= 2 {
						let t60 = words4(t51);
						let t61 = words2(x9);
						let mut t62 = [0u32; 8];
						let mut t63 = t59;
						while t63 != 0 {
							let j = t63.trailing_zeros() as usize;
							t63 &= t63 - 1;
							let t64: *const u8 = ((t50.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176));
							let t65 = i42649d862f188465(l, lid0, x1, t64, ((t60[8 + j] as u64) << 32 | t60[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t61[j]);
							t62[j] = vgetq_lane_u32::<0>(t65[0]);
						}
						t58 = regs2(t62);
					} else {
						let t66 = iota(0u32);
						let t67: R<2> = R(core::array::from_fn(|r| vmulq_u32(t66[r], vdupq_n_u32(176))));
						let t68: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t66[r], vdupq_n_u32(176))));
						let t69 = cat_w(lo(t67), lo(t68));
						let t70 = splat64((t50.as_ptr() as *const u8) as usize as u64) + t69;
						let t71 = cat_w(lo(t70), hi(t70));
						t58 = i6f855bb5bc765c3b(l, lid0, t41, x1, t71, t51, x7, x8, x9);
					}
					res = bsl_r(t41, t58, res);
					live = live & !t41;
				}
			}
		}
		if any(&live) {
			let t72 = splat(1u32);
			let t73 = ceq_r(x11, t72);
			let t74 = live & t73;
			if any(&t74) {
				let t75 = splat64(x4 as usize as u64);
				let t76 = iota(x8);
				let t77 = ic62722e6e7455203(l, lid0, t74, arg0, x1, t75, x7, t76, x6);
				let t78 = i74adcf0978e7f65e(l, lid0, t74, t77.as_ptr() as *const u8, 0u32, x9);
				res = bsl_r(t74, t78, res);
				live = live & !t74;
			}
			if any(&live) {
				let t79 = splat(2u32);
				let t80 = ceq_r(x11, t79);
				let t81 = live & t80;
				if any(&t81) {
					x14 = t22;
					x15 = t22;
					let t82 = splat64(x4 as usize as u64);
					let t83 = iota(x8);
					let t84 = ic62722e6e7455203(l, lid0, t81, arg0, x1, t82, x7, t83, x6);
					let t85 = t84.as_ptr() as *const u8;
					let t86 = iaf60b8aa33ead301(l, lid0, t81, t85, 0u32, x9, &mut x14, &mut x15);
					res = bsl_r(t81, x14, res);
					live = live & !t81;
				}
				if any(&live) {
					let t87 = splat(3u32);
					let t88 = ceq_r(x11, t87);
					let t89 = splat(4u32);
					let t90 = ceq_r(x11, t89);
					let t91 = t88 | t90;
					let t92 = live & t91;
					{
						res = bsl_r(t92, t72, res);
						live = live & !t92;
					}
					if any(&live) {
						let t93 = splat64(0u64);
						let t94 = i3cad3a9d6a616241(l, lid0, live, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x9, x10, t93, t22);
						res = bsl_r(live, t94, res);
						live = live & !live;
					}
				}
			}
		}
	}
	res
}

