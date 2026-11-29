//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `merge_stats_items_n`.
pub(super) unsafe fn ib79a6c5c50a5ff88(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<2> {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i8054ef426f3d5374(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = splat64(arg0 as usize as u64);
	let t2 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i85bc70d2d1fc67db(l, lid0, live, t1, t2);
	let t4 = iota(0u32);
	let t5 = ix_on(live, t4);
	let t6 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t5, 40);
	let t7 = ie013b1464237841f(l, lid0, live, t3, t6);
	let t8 = splat64(arg0 as usize as u64);
	let t9 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i85bc70d2d1fc67db(l, lid0, live, t8, t9);
	let t10 = addrs_w(x8, live);
	let t11 = ie237a1a96c1a4737(l, lid0, live, t7.as_ptr() as *const u8, 0u32);
	let mut t12 = Z2;
	let t13 = live & t11;
	let t14 = live & !t11;
	{
		let t15 = Z2;
		t12 = bsl_r(t13, t15, t12);
	}
	if any(&t14) {
		let t16 = i44320737b8ba6a8a(l, lid0, t14, t0.as_ptr() as *const u8, 0u32);
		let t17 = ic98630a5463dc2aa(l, lid0, t14, x8, t16);
		let t18: R<2>;
		let t19 = bits(&t14);
		if t19.count_ones() <= 2 {
			let mut t20 = [0u32; 8];
			let mut t21 = t19;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22: *const u8 = ((t17.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(36));
				let t23 = i3985493897ff55d0(l, lid0, splat(u32::MAX), t22);
				t20[j] = t23;
			}
			t18 = regs2(t20);
		} else {
			t18 = i2536748b5c1d2bee(l, lid0, t14, t17.as_ptr() as *const u8, 0u32);
		}
		t12 = bsl_r(t14, t18, t12);
	}
	res = t12;
	return res;
}

/// `phase_stats`.
pub(super) unsafe fn ib85fee71e955b732(l: &Launch, lid0: u32, x0: R<4>, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: R<2>, x4: u32, x5: u32, arg8_x6: *const u8) {
	let mut x7: u32 = 0;
	let [mut x8, mut x9, mut x10, mut x11, mut x12, mut x15] = [Z2; 6];
	let [mut x13, mut x14, mut x16] = [Z4; 3];
	let mut live = splat(u32::MAX);
	x7 = 0u32;
	x8 = x3;
	loop {
		let t0 = iota(x2i);
		let t1 = ld_u32(x2b.wrapping_add(12u64 as usize).wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *const u8, t0, 36);
		let t2 = ld_u32(x2b.wrapping_add(24u64 as usize).wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *const u8, t0, 36);
		let t3 = t1 * t2;
		let t4 = cge_r(x8, t3);
		if !any(&t4) { break; }
		let t5 = ld_u32(x2b.wrapping_add(12u64 as usize).wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *const u8, t0, 36);
		let t6 = ld_u32(x2b.wrapping_add(24u64 as usize).wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *const u8, t0, 36);
		let t7 = t5 * t6;
		x8 = x8 - t7;
		let t8 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	let t9 = iota(x2i);
	let t10 = ld_u32(x2b.wrapping_add(24u64 as usize).wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *const u8, t9, 36);
	let mut t11x = [0u32; 8];
	let mut t11y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t11x.as_mut_ptr().add(4 * r), x8[r]); vst1q_u32(t11y.as_mut_ptr().add(4 * r), t10[r]); }
	for j in 0..8 { t11x[j] = (t11x[j] as u32).checked_div(t11y[j] as u32).unwrap_or(0) as u32; }
	x9 = R([vld1q_u32(t11x.as_ptr().add(0)), vld1q_u32(t11x.as_ptr().add(4))]);
	let t12 = ld_u32(x2b.wrapping_add(24u64 as usize).wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *const u8, t9, 36);
	let mut t13x = [0u32; 8];
	let mut t13y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t13x.as_mut_ptr().add(4 * r), x8[r]); vst1q_u32(t13y.as_mut_ptr().add(4 * r), t12[r]); }
	for j in 0..8 { t13x[j] = (t13x[j] as u32).checked_rem(t13y[j] as u32).unwrap_or(0) as u32; }
	x10 = R([vld1q_u32(t13x.as_ptr().add(0)), vld1q_u32(t13x.as_ptr().add(4))]);
	let t14 = ld_u32(x2b.wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *const u8, t9, 36);
	x11 = if7097fcf22841b78(l, lid0, splat(u32::MAX), x0, t14);
	let t15 = splat(1u32);
	let t16 = x10 + t15;
	let t17 = splat(1024u32);
	let t18 = t16 * t17;
	let t19 = clt_r(t18, x11);
	let mut t20 = Z2;
	let t21 = !t19;
	{
		let t22 = x10 + t15;
		let t23 = t22 * t17;
		t20 = bsl_r(t19, t23, t20);
	}
	{
		t20 = bsl_r(t21, x11, t20);
	}
	x12 = t20;
	x13 = splat64(9223372036854775807i64 as u64);
	x14 = splat64((-9223372036854775807i64).wrapping_sub(1i64) as u64);
	let t24 = x10 * t17;
	let t25 = iota(x4);
	x15 = t24 + t25;
	let mut t26 = live;
	loop {
		let t27 = clt_r(x15, x12);
		t26 = t26 & t27;
		if !any(&t26) { break; }
		let t28 = ix_on(t26, t9);
		let t29 = ld_u32(x2b.wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *const u8, t28, 36);
		x16 = i8c67fd6b8f520fda(l, lid0, t26, x0, t29, x15, x9);
		let t30 = lt64s(x16, x13);
		let mut t31 = Z4;
		let t32 = t26 & t30;
		let t33 = t26 & !t30;
		{
			t31 = bsl_w(t32, x16, t31);
		}
		{
			t31 = bsl_w(t33, x13, t31);
		}
		x13 = bsl_w(t26, t31, x13);
		let t34 = lt64s(x14, x16);
		let mut t35 = Z4;
		let t36 = t26 & t34;
		let t37 = t26 & !t34;
		{
			t35 = bsl_w(t36, x16, t35);
		}
		{
			t35 = bsl_w(t37, x14, t35);
		}
		x14 = bsl_w(t26, t35, x14);
		let t38 = t26 & live;
		let t39 = splat(x5);
		x15 = x15 + t39;
	}
	x13 = i18e6e90727f0c81e(l, lid0, 1u32, x13, x4, x5, arg8_x6);
	x14 = i18e6e90727f0c81e(l, lid0, 2u32, x14, x4, x5, arg8_x6);
	if (((x4) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 7))) {
		return;
	} else {
		let t40 = Z2;
		let t41 = cne_r(t25, t40);
		let t42 = live & t41;
		{
			live = live & !t42;
		}
		if any(&live) {
			let t43 = iota(x1i);
			let t44 = ix_on(live, t43);
			let t45 = ld_u64(x1b as *const u8, t44, 40);
			let t46 = ix_on(live, t43);
			let t47 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t46, 40);
			let t48 = splat(16u32);
			let t49 = t48 * x3;
			let t50 = t47 + t49;
			let t51: R<2> = lo(t50);
			let t52 = t45 + cat_w(t51, Z2);
			sta_u64(t52, live, x13);
			let t53 = ix_on(live, t43);
			let t54 = ld_u64(x1b as *const u8, t53, 40);
			let t55 = ix_on(live, t43);
			let t56 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t55, 40);
			let t57 = t48 * x3;
			let t58 = t56 + t57;
			let t59 = splat(8u32);
			let t60 = t58 + t59;
			let t61: R<2> = lo(t60);
			let t62 = t54 + cat_w(t61, Z2);
			sta_u64(t62, live, x14);
		}
	}
}

/// `k0_pass_docs_inner`.
pub(super) unsafe fn ib89af7ad9d503113(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x23: u32 = 0;
	let mut x26: u32 = 0;
	let [mut x11, mut x13, mut x18, mut x22, mut x24, mut x25] = [Z2; 6];
	let [mut x15, mut x16, mut x17] = [Z4; 3];
	let mut live = splat(u32::MAX);
	let t0 = Z2;
	x11 = t0;
	x12 = i7b4ee6ed0a185912(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x12.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x12.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(x8);
	x13 = t1 - x11;
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = live & t3;
		{
			let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = t4 & !t6;
			let mut t8: R<2> = t6;
			if any(&t7) {
				let t9 = ia64281cdbdba3f28(l, lid0, t7, arg5);
				let t10 = splat(if t9 { u32::MAX } else { 0 });
				t8 = bsl_r(t7, t10, t8);
			}
			let mut t11 = Z2;
			let t12 = t4 & t8;
			let t13 = t4 & !t8;
			{
				let t14 = splat(1u32);
				t11 = bsl_r(t12, t14, t11);
			}
			{
				t11 = bsl_r(t13, t0, t11);
			}
			let t15 = bits(&t4);
			if t15 != 0 {
			    let j = 31 - t15.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t11)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t16 = splat64(arg0 as usize as u64);
	let t17 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x15 = i85bc70d2d1fc67db(l, lid0, splat(u32::MAX), t16, t17);
	let t18 = addrs_w(x15, splat(u32::MAX));
	x16 = i70be7940f727e75f(l, lid0, splat(u32::MAX), arg0, arg2);
	let t19 = addrs_w(x16, splat(u32::MAX));
	let t20 = splat64(arg0 as usize as u64);
	let t21 = splat((arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i85bc70d2d1fc67db(l, lid0, splat(u32::MAX), t20, t21);
	let t22 = addrs_w(x17, splat(u32::MAX));
	x18 = i42e747b7a081e899(l, lid0, splat(u32::MAX), x16);
	let t23 = ia4bb37e588b9217d(l, lid0, splat(u32::MAX), x18);
	let t24 = cat_w(lo(t23), Z2);
	let t25 = ic39b5577d2f0ba3d(l, lid0, splat(u32::MAX), arg5, 2u32, t24);
	if !(t25) {
		return;
	}
	let t26 = ceq_r(x13, t0);
	let t27 = iota(x9);
	let t28 = ceq_r(t27, t0);
	let t29 = t26 & t28;
	if any(&t29) {
		let t30 = splat64(arg0 as usize as u64);
		let t31 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t32 = i85bc70d2d1fc67db(l, lid0, t29, t30, t31);
		let t33 = if27bf974fa23f35c(l, lid0, t29, t32);
		x20 = 0u32;
		loop {
			if !(x20 < 3u32) { break; }
			let t34 = i0b3293532b113252(l, lid0, t29, x17);
			let t35 = splat(3u32);
			let t36 = t34 - t35;
			let t37 = splat(x20);
			let t38 = t36 + t37;
			let t39 = ibef4860cc9073cb2(l, lid0, t29, x17, t38);
			let t40 = i743a1e8653793b67(l, lid0, t29, t39.as_ptr() as *const u8, 0u32);
			x22 = i646115c296c02cf5(l, lid0, t29, t33.as_ptr() as *const u8, 0u32, t39.as_ptr() as *const u8, 0u32, t40);
			let t41 = splat(4294967295u32);
			let t42 = ceq_r(x22, t41);
			let mut t43 = Z2;
			let t44 = t29 & t42;
			let t45 = t29 & !t42;
			{
				t43 = bsl_r(t44, t0, t43);
			}
			{
				t43 = bsl_r(t45, x22, t43);
			}
			let t46 = x15 + splat64(384u32.wrapping_add(4u32.wrapping_mul(x20)) as u64);
			let t47: [usize; 8] = core::array::from_fn(|j| t18[j].wrapping_add((384u32.wrapping_add(4u32.wrapping_mul(x20)) as u64) as u64 as usize));
			sta_u32(t46, t29, t43);
			let t48 = x20;
			x20 = x20.wrapping_add(1u32);
		}
	}
	let t49 = i426642d9cd6d75ec(l, lid0, splat(u32::MAX), arg0, x16, x17, x13);
	x24 = t0;
	x25 = if3346008455946a2(l, lid0, splat(u32::MAX), arg0, x16, x13);
	x26 = x9;
	let mut t50 = live;
	loop {
		let t51 = iota(x26);
		let t52 = clt_r(t51, x25);
		t50 = t50 & t52;
		if !any(&t50) { break; }
		let t53 = iota(0u32);
		let t54: R<2> = R(core::array::from_fn(|r| vmulq_u32(t53[r], vdupq_n_u32(168))));
		let t55: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t53[r], vdupq_n_u32(168))));
		let t56 = cat_w(lo(t54), lo(t55));
		let t57 = splat64((t49.as_ptr() as *const u8) as usize as u64) + t56;
		let t58 = cat_w(lo(t57), hi(t57));
		let t59 = i43b7322713bc14c5(l, lid0, t50, t58, t51);
		let mut t60 = Z2;
		let t61 = t50 & t59;
		let t62 = t50 & !t59;
		{
			let t63 = splat(1u32);
			t60 = bsl_r(t61, t63, t60);
		}
		{
			t60 = bsl_r(t62, t0, t60);
		}
		let t64 = x24 + t60;
		x24 = bsl_r(t50, t64, x24);
		let t65 = t50 & live;
		x26 = x26.wrapping_add(x10);
	}
	let t66 = i095ce40603a4dd25(l, lid0, splat(u32::MAX), x24, x9, x10, arg8);
	x24 = splat(t66);
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t67 = ceq_r(t27, t0);
		let t68 = live & t67;
		{
			let t69 = splat(4u32);
			let t70 = t69 * x13;
			let t71 = splat(400u32);
			let t72 = t71 + t70;
			let t73: R<2> = lo(t72);
			let t74 = x15 + cat_w(t73, Z2);
			sta_u32(t74, t68, x24);
		}
	}
}

/// `cands_of`.
pub(super) unsafe fn ib916457dd455f5b5(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8) -> [[u8; 24]; 8] {
    let a0: u32 = (x1 as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
	let mut x2_0: u32 = 0;
	let mut x2_4: u32 = 0;
	let mut x2_8: u32 = 0;
	let mut x2_12: u32 = 0;
	let mut x2_21: u8 = 0;
	let mut x2_22: u16 = 0;
	let [mut x3, mut x4, mut x2_16, mut x2_20, mut x5_40] = [Z2; 5];
	let mut x5_16 = Z4;
	let mut live = splat(u32::MAX);
	let mut res: [[u8; 24]; 8] = [[0u8; 24]; 8];
	x2_0 = a0;
	x2_4 = a1;
	x2_8 = i4078bf743bdd38fa(l, lid0, splat(u32::MAX), arg0, a0);
	x2_12 = i4078bf743bdd38fa(l, lid0, splat(u32::MAX), arg0, a1);
	x3 = splat(a1);
	x4 = Z2;
	loop {
		let t0 = splat(4294967295u32);
		let t1 = cne_r(x3, t0);
		let t2 = splat(a0);
		let t3 = cne_r(x3, t2);
		let t4 = t1 & t3;
		if !any(&t4) { break; }
		let t5 = splat64(arg0 as usize as u64);
		let t6 = i863d58e2cddbc513(l, lid0, splat(u32::MAX), t5, x3);
		let t7 = iota(0u32);
		x5_16 = ld_u64((t6.as_ptr() as *const u8).wrapping_add(16) as *const u8, t7, 64);
		let t8 = addrs_w(x5_16, splat(u32::MAX));
		x5_40 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(40) as *const u8, t7, 64);
		let t9 = i4a899bcd0288cc4e(l, lid0, splat(u32::MAX), x5_16);
		let t10 = ied1a1717c6a5b3c8(l, lid0, splat(u32::MAX), x5_16);
		let t11 = t9 - t10;
		x4 = x4 + t11;
		x3 = x5_40;
	}
	let t12 = splat(a0);
	let t13 = cne_r(x3, t12);
	x2_20 = R(core::array::from_fn(|r| vorrq_u32(vdupq_n_u32(if a0 == 4294967295u32 { u32::MAX } else { 0 }), t13[r])));
	let mut t14 = Z2;
	let t15 = !x2_20;
	{
		let t16: u32;
		if ((x2_8) > (x2_12)) {
			t16 = x2_8;
		} else {
			t16 = x2_12;
		}
		let t17 = splat(t16);
		t14 = bsl_r(x2_20, t17, t14);
	}
	{
		let t18 = splat(x2_12.wrapping_sub(x2_8));
		let t19 = t18 + x4;
		t14 = bsl_r(t15, t19, t14);
	}
	x2_16 = t14;
	let mut t20 = [[0u8; 24]; 8];
	let t21 = words2(x2_16);
	let t22 = words2(x2_20);
	for j in 0..8 { (t20[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(x2_0); (t20[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(x2_4); (t20[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(x2_8); (t20[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(x2_12); (t20[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t21[j]); (t20[j].as_mut_ptr().add(20) as *mut bool).write_unaligned(t22[j] != 0); (t20[j].as_mut_ptr().add(21) as *mut u8).write_unaligned(x2_21); (t20[j].as_mut_ptr().add(22) as *mut u16).write_unaligned(x2_22); }
	for j in 0..8 { { res[j] = (((t20.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `sk_vput`.
pub(super) unsafe fn ib916d68bcc2c1c3e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, mut x1: R<2>, mut x2: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	loop {
		let t0 = ge64(x2, splat64(128u64));
		let t1 = t0 & live;
		if !any(&t1) { break; }
		let t2 = x2 | splat64(128u64);
		let t3: R<2> = lo(t2);
		let t4: R<2> = R(core::array::from_fn(|r| vandq_u32(t3[r], vdupq_n_u32(255))));
		let t5 = splat(1u32);
		let t6 = x1 + t5;
		let t7 = x1;
		x1 = t6;
		let t8: R<2> = lo(t7);
		let t9 = x0 + cat_w(t8, Z2);
		sta_u8(t9, live, t4);
		x2 = shr64(x2, 7u64 as u32);
	}
	let t10: R<2> = lo(x2);
	let t11: R<2> = R(core::array::from_fn(|r| vandq_u32(t10[r], vdupq_n_u32(255))));
	let t12 = splat(1u32);
	let t13 = x1 + t12;
	let t14 = x1;
	x1 = t13;
	let t15: R<2> = lo(t14);
	let t16 = x0 + cat_w(t15, Z2);
	sta_u8(t16, live, t11);
	res = x1;
	return res;
}

/// `kill_rank`.
pub(super) unsafe fn iba247ead44889746(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<2> {
	let [mut x3, mut x4, mut x5, mut x6] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(!63u32);
	x3 = x2 & t0;
	let t1 = splat(64u32);
	let t2 = x3 + t1;
	let t3 = clt_r(t2, x1);
	let mut t4 = Z2;
	let t5 = live & t3;
	let t6 = live & !t3;
	{
		let t7 = x3 + t1;
		t4 = bsl_r(t5, t7, t4);
	}
	{
		t4 = bsl_r(t6, x1, t4);
	}
	x4 = t4;
	x5 = x3;
	x6 = x3;
	let mut t8 = live;
	loop {
		let t9 = clt_r(x6, x4);
		t8 = t8 & t9;
		if !any(&t8) { break; }
		let t10 = cne_r(x6, x2);
		let t11 = t8 & t10;
		let mut t12: R<2> = t10;
		if any(&t11) {
			let t13 = i242d02716d9b09dc(l, lid0, t11, x0b, x0i, x6, x2);
			t12 = bsl_r(t11, t13, t12);
		}
		let mut t14 = Z2;
		let t15 = t8 & t12;
		let t16 = t8 & !t12;
		{
			let t17 = splat(1u32);
			t14 = bsl_r(t15, t17, t14);
		}
		{
			let t18 = Z2;
			t14 = bsl_r(t16, t18, t14);
		}
		let t19 = x5 + t14;
		x5 = bsl_r(t8, t19, x5);
		let t20 = t8 & live;
		let t21 = splat(1u32);
		let t22 = x6 + t21;
		let t23 = x6;
		x6 = t22;
	}
	res = x5;
	return res;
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

/// `text_same`.
pub(super) unsafe fn ibb58e5c31905d262(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> R<2> {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let [mut x4, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i84e508317d5a7390(l, lid0, live, x0b, x0i);
	let t1 = i84e508317d5a7390(l, lid0, live, x1b, x1i);
	let mut t2 = live;
	loop {
		let t3 = splat(if true { u32::MAX } else { 0 });
		t2 = t2 & t3;
		if !any(&t2) { break; }
		let t4 = iota(0u32);
		let t5: R<2> = R(core::array::from_fn(|r| vmulq_u32(t4[r], vdupq_n_u32(40))));
		let t6: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t4[r], vdupq_n_u32(40))));
		let t7 = cat_w(lo(t5), lo(t6));
		let t8 = splat64((t0.as_ptr() as *const u8) as usize as u64) + t7;
		let t9 = cat_w(lo(t8), hi(t8));
		x4 = i1d2ee7f3e1136c28(l, lid0, t2, t9);
		let t10: R<2> = R(core::array::from_fn(|r| vmulq_u32(t4[r], vdupq_n_u32(40))));
		let t11: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t4[r], vdupq_n_u32(40))));
		let t12 = cat_w(lo(t10), lo(t11));
		let t13 = splat64((t1.as_ptr() as *const u8) as usize as u64) + t12;
		let t14 = cat_w(lo(t13), hi(t13));
		x5 = i1d2ee7f3e1136c28(l, lid0, t2, t14);
		let t15 = cne_r(x4, x5);
		let t16 = t2 & t15;
		{
			let t17 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t16, t17, res);
			live = live & !t16;
		}
		let t18 = t2 & live;
		if any(&t18) {
			let t19 = splat(0i32 as u32);
			let t20: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(x4[r]), vreinterpretq_s32_u32(t19[r]))));
			let t21 = t18 & t20;
			{
				let t22 = splat((-1i32) as u32);
				let t23 = ceq_r(x4, t22);
				res = bsl_r(t21, t23, res);
				live = live & !t21;
			}
		}
		let t24 = t2 & live;
		t2 = t2 & live;
	}
	res
}

/// `text_unicode`.
pub(super) unsafe fn ibc8ed233f09c035c(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: &mut R<2>) -> R<2> {
    let a0: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z2; 7];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x2 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
	let t0 = splat(a0);
	let t1 = clt_r(x2, t0);
	let t2 = ix_on(live, x2);
	let t3 = ld_u8(a1 as *const u8, t2, 1);
	let t4 = splat(123i32 as u32);
	let t5 = ceq_r(t3, t4);
	let t6 = t1 & t5;
	let t7 = live & t6;
	if any(&t7) {
		let t8 = splat(1u32);
		let t9 = x2 + t8;
		x3 = bsl_r(t7, t9, x3);
		x4 = bsl_r(t7, x3, x4);
		let mut t10 = t7;
		loop {
			let t11 = bits(&t10);
			if t11.count_ones() <= 2 {
				let mut t12 = t11;
				while t12 != 0 {
					let j = t12.trailing_zeros() as usize;
					t12 &= t12 - 1;
					let t13 = words2(x4);
					let mut x4_j: u32 = t13[j];
					loop {
						let mut t14: bool = x4_j < a0;
						if t14 {
							t14 = ((a1.wrapping_add((x4_j as u64) as usize) as *const u8).read_unaligned() as i32) != 125i32;
						}
						if !t14 { break; }
						let t15 = x4_j;
						x4_j = x4_j.wrapping_add(1u32);
					}
					let mut t16 = words2(x4);
					t16[j] = x4_j as u32;
					x4 = regs2(t16);
				}
				break;
			}
			let t17 = clt_r(x4, t0);
			let t18 = ix_on(t10, x4);
			let t19 = ld_u8(a1 as *const u8, t18, 1);
			let t20 = splat(125i32 as u32);
			let t21 = cne_r(t19, t20);
			let t22 = t17 & t21;
			t10 = t10 & t22;
			if !any(&t10) { break; }
			let t23 = t10 & live;
			let t24 = x4;
			x4 = x4 - t23;
		}
		let t25 = clt_r(x4, t0);
		let mut t26 = Z2;
		let t27 = t7 & t25;
		let t28 = t7 & !t25;
		{
			let t29 = x4 + t8;
			t26 = bsl_r(t27, t29, t26);
		}
		{
			t26 = bsl_r(t28, x4, t26);
		}
		x5 = bsl_r(t7, t26, x5);
	}
	let t30 = live & !t6;
	if any(&t30) {
		x3 = bsl_r(t30, x2, x3);
		let t31 = splat64(a1 as usize as u64);
		let t32 = ia06205cb649db67e(l, lid0, t30, t31, x2, t0, 4u32);
		x5 = bsl_r(t30, t32, x5);
		x4 = bsl_r(t30, t32, x4);
		let t33 = splat(4294967295u32);
		let t34 = ceq_r(x4, t33);
		let t35 = t30 & t34;
		{
			res = bsl_r(t35, t33, res);
			live = live & !t35;
		}
	}
	if any(&live) {
		let t36 = splat64(a1 as usize as u64);
		x6 = i3e28a35b8784092f(l, lid0, live, t36, x3, x4);
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, x5, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
		let t37 = splat(4294967295u32);
		let t38 = ceq_r(x6, t37);
		let t39 = live & t38;
		{
			res = bsl_r(t39, t37, res);
			live = live & !t39;
		}
		if any(&live) {
			let t40 = splat(55296u32);
			let t41 = cge_r(x6, t40);
			let t42 = splat(56320u32);
			let t43 = clt_r(x6, t42);
			let t44 = t41 & t43;
			let t45 = splat(1u32);
			let t46 = x5 + t45;
			let t47 = clt_r(t46, t0);
			let t48 = t44 & t47;
			let t49 = ix_on(live, x5);
			let t50 = ld_u8(a1 as *const u8, t49, 1);
			let t51 = splat(92i32 as u32);
			let t52 = ceq_r(t50, t51);
			let t53 = t48 & t52;
			let t54 = x5 + t45;
			let t55 = ix_on(live, t54);
			let t56 = ld_u8(a1 as *const u8, t55, 1);
			let t57 = splat(117i32 as u32);
			let t58 = ceq_r(t56, t57);
			let t59 = t53 & t58;
			let t60 = live & t59;
			if any(&t60) {
				let t61 = splat(2u32);
				let t62 = x5 + t61;
				x7 = ia06205cb649db67e(l, lid0, t60, t36, t62, t0, 4u32);
				let t63 = ceq_r(x7, t37);
				let mut t64 = Z2;
				let t65 = t60 & t63;
				let t66 = t60 & !t63;
				{
					t64 = bsl_r(t65, t37, t64);
				}
				if any(&t66) {
					let t67 = x5 + t61;
					let t68: R<2>;
					let t69 = bits(&t66);
					if t69.count_ones() <= 2 {
						let t70 = words2(t67);
						let t71 = words2(x7);
						let mut t72 = [0u32; 8];
						let mut t73 = t69;
						while t73 != 0 {
							let j = t73.trailing_zeros() as usize;
							t73 &= t73 - 1;
							let t74 = splat(t70[j]);
							let t75 = splat(t71[j]);
							let t76 = i3e28a35b8784092f(l, lid0, splat(u32::MAX), t36, t74, t75);
							t72[j] = vgetq_lane_u32::<0>(t76[0]);
						}
						t68 = regs2(t72);
					} else {
						t68 = i3e28a35b8784092f(l, lid0, t66, t36, t67, x7);
					}
					t64 = bsl_r(t66, t68, t64);
				}
				x8 = t64;
				let t77 = cge_r(x8, t42);
				let t78 = splat(57344u32);
				let t79 = clt_r(x8, t78);
				let t80 = t77 & t79;
				let t81 = t60 & t80;
				if any(&t81) {
					(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t81, x7, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
					let t82 = x6 - t40;
					let t83: R<2> = R(core::array::from_fn(|r| vshlq_u32(t82[r], vdupq_n_s32((10u32 & 31) as i32))));
					let t84 = splat(65536u32);
					let t85 = t84 + t83;
					let t86 = x8 - t42;
					let t87 = t85 + t86;
					res = bsl_r(t81, t87, res);
					live = live & !t81;
				}
			}
			if any(&live) {
				let t88 = i39de85c81bc55f60(l, lid0, live, x6);
				let mut t89 = Z2;
				let t90 = live & t88;
				let t91 = live & !t88;
				{
					t89 = bsl_r(t90, x6, t89);
				}
				{
					t89 = bsl_r(t91, t37, t89);
				}
				res = bsl_r(live, t89, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `consolidate_passes_inner`.
pub(super) unsafe fn ibc9451d4ccde62a6(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x7, mut x9, mut x11_16, mut x11_20] = [Z2; 4];
	let [mut x12, mut x11_0] = [Z4; 2];
	let mut live = splat(u32::MAX);
	x7 = Z2;
	let t0 = gid0 >> 3;
	x8 = i7b4ee6ed0a185912(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(8u32);
	let t2 = x7 * t1;
	let t3 = iota(gid0);
	x9 = t3 - t2;
	let t4 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = !t5;
	let mut t7: R<2> = t5;
	if any(&t6) {
		let t8 = ia64281cdbdba3f28(l, lid0, t6, arg5);
		let t9 = splat(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = live & !t7;
	}
	if any(&live) {
		let t10 = iedefa7f9f3d1457f(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t11 = splat64(arg0 as usize as u64);
		let t12 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = ia3e80698c8502d14(l, lid0, live, t11, t12);
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t15, 40);
		let t17 = ie013b1464237841f(l, lid0, live, t13, t16);
		let t18 = ix_on(live, t14);
		x11_0 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t18, 64);
		let t19 = addrs_w(x11_0, live);
		let t20 = ix_on(live, t14);
		x11_16 = ld_u32((t17.as_ptr() as *const u8).wrapping_add(16) as *const u8, t20, 64);
		let t21 = ix_on(live, t14);
		x11_20 = ld_u32((t17.as_ptr() as *const u8).wrapping_add(20) as *const u8, t21, 64);
		let t22 = splat64(arg0 as usize as u64);
		let t23 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = ia3e80698c8502d14(l, lid0, live, t22, t23);
		let t24 = addrs_w(x12, live);
		let t25 = ix_on(live, t14);
		let t26 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t25, 40);
		i2a2463f8f4e7a661(l, lid0, live, t10.as_ptr() as *const u8, 0u32, x11_0, 12u32, x11_0, x11_16, x11_20, t26, x9);
	}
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

/// `xctx`.
pub(super) unsafe fn ibceab667c14e2703(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> [[u8; 24]; 8] {
	let mut x2_20: u32 = 0;
	let [mut x2_8, mut x2_12, mut x2_16] = [Z2; 3];
	let mut x2_0 = Z4;
	let mut live = k;
	let mut res: [[u8; 24]; 8] = [[0u8; 24]; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x2_0 = ld_u64(x0b as *const u8, t1, 40);
	let t2 = addrs_w(x2_0, live);
	let t3 = ix_on(live, t0);
	x2_8 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t3, 40);
	let t4 = iota(x1i);
	let t5 = ix_on(live, t4);
	x2_12 = ld_u32(x1b.wrapping_add(188u64 as usize) as *const u8, t5, 200);
	let t6 = ix_on(live, t4);
	let t7 = ld_u32(x1b.wrapping_add(196u64 as usize) as *const u8, t6, 200);
	let t8 = splat(1u32);
	x2_16 = t7 - t8;
	let mut t9 = [[0u8; 24]; 8];
	let t10 = words4(x2_0);
	let t11 = words2(x2_8);
	let t12 = words2(x2_12);
	let t13 = words2(x2_16);
	for j in 0..8 { (t9[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t10[8 + j] as u64) << 32 | t10[j] as u64) as usize as *const u8); (t9[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t11[j]); (t9[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t12[j]); (t9[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t13[j]); (t9[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); }
	for j in 0..8 { { res[j] = (((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `cand_id`.
pub(super) unsafe fn ibd21fa211a33b6ca(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1b: *const u8, x1i: u32, mut x2: R<2>) -> R<2> {
	let [mut x3, mut x5, mut x6, mut x7, mut x4_40] = [Z2; 5];
	let mut x4_16 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x1b.wrapping_add(20u64 as usize) as *const u8, t1, 24);
	let t3 = tst_r(t2, t2);
	let t4 = t3 & live;
	if any(&t4) {
		res = x2;
		return res;
	}
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t5, 24);
	let t7 = ix_on(live, t0);
	let t8 = ld_u32(x1b.wrapping_add(8u64 as usize) as *const u8, t7, 24);
	let t9 = t6 - t8;
	let t10 = clt_r(x2, t9);
	let t11 = live & t10;
	if any(&t11) {
		let t12 = ix_on(t11, t0);
		let t13 = ld_u32(x1b.wrapping_add(8u64 as usize) as *const u8, t12, 24);
		let t14 = t13 + x2;
		res = bsl_r(t11, t14, res);
		live = live & !t11;
	}
	if any(&live) {
		let t15 = ix_on(live, t0);
		let t16 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t15, 24);
		let t17 = ix_on(live, t0);
		let t18 = ld_u32(x1b.wrapping_add(8u64 as usize) as *const u8, t17, 24);
		let t19 = t16 - t18;
		x2 = x2 - t19;
		let t20 = ix_on(live, t0);
		x3 = ld_u32(x1b.wrapping_add(4u64 as usize) as *const u8, t20, 24);
		let mut t21 = live;
		loop {
			let t22 = ix_on(t21, t0);
			let t23 = ld_u32(x1b as *const u8, t22, 24);
			let t24 = cne_r(x3, t23);
			let t25 = splat(4294967295u32);
			let t26 = cne_r(x3, t25);
			let t27 = t24 & t26;
			t21 = t21 & t27;
			if !any(&t21) { break; }
			let t28 = splat64(arg0 as usize as u64);
			let t29 = i863d58e2cddbc513(l, lid0, t21, t28, x3);
			let t30 = iota(0u32);
			let t31 = ix_on(t21, t30);
			x4_16 = ld_u64((t29.as_ptr() as *const u8).wrapping_add(16) as *const u8, t31, 64);
			let t32 = addrs_w(x4_16, t21);
			let t33 = ix_on(t21, t30);
			x4_40 = ld_u32((t29.as_ptr() as *const u8).wrapping_add(40) as *const u8, t33, 64);
			x5 = ied1a1717c6a5b3c8(l, lid0, t21, x4_16);
			let t34 = i4a899bcd0288cc4e(l, lid0, t21, x4_16);
			x6 = t34 - x5;
			let t35 = clt_r(x2, x6);
			let t36 = t21 & t35;
			if any(&t36) {
				let t37 = x5 + x2;
				let t38 = splat(1u32);
				let t39 = i10bbd5460fca6469(l, lid0, t36, x4_16, t37, t38);
				x7 = lo(t39);
				let t40 = ix_on(t36, t0);
				let t41 = ld_u32(x1b.wrapping_add(8u64 as usize) as *const u8, t40, 24);
				let t42 = clt_r(x7, t41);
				let mut t43 = Z2;
				let t44 = t36 & t42;
				let t45 = t36 & !t42;
				{
					t43 = bsl_r(t44, x7, t43);
				}
				{
					t43 = bsl_r(t45, t25, t43);
				}
				res = bsl_r(t36, t43, res);
				live = live & !t36;
			}
			let t46 = t21 & live;
			if any(&t46) {
				x2 = x2 - x6;
				x3 = x4_40;
			}
			let t47 = t21 & live;
			t21 = t21 & live;
		}
		if any(&live) {
			let t48 = splat(4294967295u32);
			res = bsl_r(live, t48, res);
			live = live & !live;
		}
	}
	res
}

/// `clif_t_hop`.
pub(super) unsafe fn ibd647075d33c4e84(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: R<2>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x2 + x3;
	let t1 = splat(1u32);
	let t2 = x2 + t1;
	let t3 = i5e81ecd502428075(l, lid0, live, t0, t2);
	let t4 = (4u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize;
	let t5 = if09668606600aa7b(l, lid0, live, t3, *((*x1)[t4 / 8].as_mut_ptr().add((t4 % 8 / 4) * 2) as *mut R<2>));
	let t6 = x2 + t1;
	res = i5e81ecd502428075(l, lid0, live, t5, t6);
	return res;
}

/// `merge_ranks_inner`.
pub(super) unsafe fn ibd81b3b59c03f779(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x7, mut x9] = [Z2; 2];
	let mut x12 = Z4;
	let mut live = splat(u32::MAX);
	x7 = Z2;
	let t0 = gid0 >> 3;
	x8 = i7b4ee6ed0a185912(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(8u32);
	let t2 = x7 * t1;
	let t3 = iota(gid0);
	x9 = t3 - t2;
	let t4 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = !t5;
	let mut t7: R<2> = t5;
	if any(&t6) {
		let t8 = ia64281cdbdba3f28(l, lid0, t6, arg5);
		let t9 = splat(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = live & !t7;
	}
	if any(&live) {
		let t10 = iedefa7f9f3d1457f(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t11 = splat64(arg0 as usize as u64);
		let t12 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = ia3e80698c8502d14(l, lid0, live, t11, t12);
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t15, 40);
		let t17 = ie013b1464237841f(l, lid0, live, t13, t16);
		let t18 = splat64(arg0 as usize as u64);
		let t19 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = ia3e80698c8502d14(l, lid0, live, t18, t19);
		let t20 = addrs_w(x12, live);
		let t21 = splat64(arg0 as usize as u64);
		let t22 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t23 = ia3e80698c8502d14(l, lid0, live, t21, t22);
		let t24 = ix_on(live, t14);
		let t25 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t24, 40);
		let t26 = ice2c6aa683adfae9(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t27 = ix_on(live, t14);
		let t28 = ld_u32((t26.as_ptr() as *const u8) as *const u8, t27, 184);
		let t29 = i85c279888c4e1613(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t30 = t28 * t29;
		let t31 = iabc79fb61febd41e(l, lid0, live, t23, t25, t30);
		let t32 = ix_on(live, t14);
		let t33 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t32, 64);
		let t34 = t33 + splat64(20u64);
		let t35 = lda_u32(t34, live);
		let t36 = clt_r(x9, t35);
		let t37 = live & t36;
		if any(&t37) {
			ib3e1622282fc8001(l, lid0, t37, t10.as_ptr() as *const u8, 0u32, t17.as_ptr() as *const u8, 0u32, t31.as_ptr() as *const u8, 0u32, x12, x9);
		}
		let t38 = i64061235876550ca(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t39 = clt_r(x9, t38);
		let t40 = live & t39;
		if any(&t40) {
			let t41 = ix_on(t40, t14);
			let t42 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t41, 64);
			let t43 = ix_on(t40, t14);
			let t44 = ld_u32((t17.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t43, 64);
			let t45 = i4b04de308366e025(l, lid0, t40, t17.as_ptr() as *const u8, 0u32);
			let t46 = i64061235876550ca(l, lid0, t40, t17.as_ptr() as *const u8, 0u32);
			let t47 = iba247ead44889746(l, lid0, t40, t45.as_ptr() as *const u8, 0u32, t46, x9);
			let t48 = splat(4u32);
			let t49 = t48 * t47;
			let t50 = t44 + t49;
			let t51: R<2> = lo(t50);
			let t52 = t42 + cat_w(t51, Z2);
			sta_u32(t52, t40, x9);
		}
		let t53 = ice2c6aa683adfae9(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t54 = ix_on(live, t14);
		let t55 = ld_u32((t53.as_ptr() as *const u8) as *const u8, t54, 184);
		let t56 = i85c279888c4e1613(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t57 = t55 * t56;
		let t58 = clt_r(x9, t57);
		let t59 = live & t58;
		if any(&t59) {
			let t60 = ix_on(t59, t14);
			let t61 = ld_u64((t31.as_ptr() as *const u8) as *const u8, t60, 40);
			let t62 = ix_on(t59, t14);
			let t63 = ld_u32((t31.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t62, 40);
			let t64 = if095d4b4a46fb21a(l, lid0, t59, t10.as_ptr() as *const u8, 0u32, x12);
			let t65 = ibceab667c14e2703(l, lid0, t59, t31.as_ptr() as *const u8, 0u32, t64.as_ptr() as *const u8, 0u32);
			let t66 = ice2c6aa683adfae9(l, lid0, t59, t10.as_ptr() as *const u8, 0u32);
			let t67 = ix_on(t59, t14);
			let t68 = ld_u32((t66.as_ptr() as *const u8) as *const u8, t67, 184);
			let t69 = i85c279888c4e1613(l, lid0, t59, t17.as_ptr() as *const u8, 0u32);
			let t70 = t68 * t69;
			let t71 = i33dfc7045590d841(l, lid0, t59, t65.as_ptr() as *const u8, 0u32, t70, x9);
			let t72 = splat(4u32);
			let t73 = t72 * t71;
			let t74 = t63 + t73;
			let t75: R<2> = lo(t74);
			let t76 = t61 + cat_w(t75, Z2);
			sta_u32(t76, t59, x9);
		}
	}
}

/// `ukl_stc_u64`.
pub(super) unsafe fn ibd8b34a19c12be21(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<4>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = x0 + x1;
	let t1 = splat(7u32);
	let t2 = lo(t0) & t1;
	let t3 = Z2;
	let t4 = ceq_r(t2, t3);
	let t5: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if 1i32 != 0 { u32::MAX } else { 0 }), t4[r])));
	let t6 = live & t5;
	{
		let t7 = x0 + x1;
		sta_u64(t7, t6, x2);
	}
	let t8 = live & !t5;
	{
		i39c58cca52da2930(l, lid0, t8, x0, x1, x2, 64u32);
	}
}

/// `order_passes_again_inner`.
pub(super) unsafe fn ibdbd05387176def1(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let mut t6: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() == 0u32;
					if !t6 {
						t6 = ia64281cdbdba3f28(l, lid0, live, x9);
					}
					if t6 {
						i6f5cf80dd2ffc61f(l, lid0, live, x8, x3, t1);
						break 't5;
					}
					let t7: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					x10 = i4f1047eb60021eb4(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let mut t11 = Z2;
					let t12 = live & x10;
					let t13 = live & !x10;
					{
						let t14 = splat(1u32);
						t11 = bsl_r(t12, t14, t11);
					}
					{
						t11 = bsl_r(t13, t1, t11);
					}
					let t15 = bits(&live);
					if t15 != 0 {
					    let j = 31 - t15.leading_zeros() as usize;
					    (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t11)[j]);
					}
					let t16 = x10 & live;
					if any(&t16) {
						(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
					}
					let mut t17 = Z2;
					let t18 = live & x10;
					let t19 = live & !x10;
					if any(&t18) {
						let t20: R<2>;
						let t21 = bits(&t18);
						if t21.count_ones() <= 2 {
							let mut t22 = [0u32; 8];
							let mut t23 = t21;
							while t23 != 0 {
								let j = t23.trailing_zeros() as usize;
								t23 &= t23 - 1;
								let t24: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
								let t25: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
								let t26: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t27: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t28 = i4117eb9c145e7418(l, lid0, splat(u32::MAX), arg0, t24, t25, x3, t26, t27);
								t22[j] = vgetq_lane_u32::<0>(t28[0]);
							}
							t20 = regs2(t22);
						} else {
							let t29: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t30: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t31: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t32: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							t20 = i4117eb9c145e7418(l, lid0, t18, arg0, t29, t30, x3, t31, t32);
						}
						t17 = bsl_r(t18, t20, t17);
					}
					{
						t17 = bsl_r(t19, t1, t17);
					}
					i6f5cf80dd2ffc61f(l, lid0, live, x8, x3, t17);
				}
				let t33 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i39f04e20a4b5c70e(l, lid0, live, arg5, x3);
		}
	}
}

/// `consolidate_digests_inner`.
pub(super) unsafe fn ibdde26a1374ae826(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x18: u32 = 0;
	let [mut x11, mut x13] = [Z2; 2];
	let mut x17 = Z4;
	let mut live = splat(u32::MAX);
	let t0 = Z2;
	x11 = t0;
	x12 = i7b4ee6ed0a185912(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x12.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x12.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(x8);
	x13 = t1 - x11;
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = live & t3;
		{
			let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = t4 & !t6;
			let mut t8: R<2> = t6;
			if any(&t7) {
				let t9 = ia64281cdbdba3f28(l, lid0, t7, arg5);
				let t10 = splat(if t9 { u32::MAX } else { 0 });
				t8 = bsl_r(t7, t10, t8);
			}
			let mut t11 = Z2;
			let t12 = t4 & t8;
			let t13 = t4 & !t8;
			{
				let t14 = splat(1u32);
				t11 = bsl_r(t12, t14, t11);
			}
			{
				t11 = bsl_r(t13, t0, t11);
			}
			let t15 = bits(&t4);
			if t15 != 0 {
			    let j = 31 - t15.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t11)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t16 = iedefa7f9f3d1457f(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 1i32 != 0);
	let t17 = splat64(arg0 as usize as u64);
	let t18 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t19 = ia3e80698c8502d14(l, lid0, splat(u32::MAX), t17, t18);
	let t20 = iota(0u32);
	let t21 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t20, 40);
	let t22 = ie013b1464237841f(l, lid0, splat(u32::MAX), t19, t21);
	let t23 = splat64(arg0 as usize as u64);
	let t24 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = ia3e80698c8502d14(l, lid0, splat(u32::MAX), t23, t24);
	let t25 = addrs_w(x17, splat(u32::MAX));
	let t26 = splat64(arg0 as usize as u64);
	let t27 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t28 = ia3e80698c8502d14(l, lid0, splat(u32::MAX), t26, t27);
	let t29 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t20, 40);
	let t30 = ice2c6aa683adfae9(l, lid0, splat(u32::MAX), t16.as_ptr() as *const u8, 0u32);
	let t31 = ld_u32((t30.as_ptr() as *const u8) as *const u8, t20, 184);
	let t32 = i85c279888c4e1613(l, lid0, splat(u32::MAX), t22.as_ptr() as *const u8, 0u32);
	let t33 = t31 * t32;
	let t34 = iabc79fb61febd41e(l, lid0, splat(u32::MAX), t28, t29, t33);
	ic1a194b360da8a0f(l, lid0, t16.as_ptr() as *const u8, 0u32, t22.as_ptr() as *const u8, 0u32, t34.as_ptr() as *const u8, 0u32, x13, x9, x10, arg8_x7);
}

/// `cache_order`.
pub(super) unsafe fn ibe3aaaee03fa2a2f(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32, x2b: *const u8, x2i: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x2b.wrapping_add(80u64 as usize) as *const u8, t1, 128);
	let t3 = splat(x1);
	let t4: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<7>(t0[r])));
	let t5: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<25>(t0[r])));
	let t6 = cat_w(t4, t5);
	let t7 = splat64(x2b.wrapping_add(64u64 as usize) as usize as u64) + t6;
	let t8 = cat_w(lo(t7), hi(t7));
	res = i8fdd5a694f46d42f(l, lid0, live, x0, t3, t2, t8);
	return res;
}

/// `semi_change_semi_items_inner`.
pub(super) unsafe fn ibe643e515a92f6c3(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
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
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = ia64281cdbdba3f28(l, lid0, live, x9);
					t4 = !t5;
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					t6 = ifbc28ab93f782049(l, lid0, live, arg0, t7, t8, x3, t9, t10);
				} else {
					t6 = 0u32;
				}
				let t11 = splat(t6);
				i6f5cf80dd2ffc61f(l, lid0, live, x8, x3, t11);
				let t12 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i39f04e20a4b5c70e(l, lid0, live, arg5, x3);
		}
	}
}

/// `rr_counted`.
pub(super) unsafe fn ibe6ca28b0cfb84b5(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 25], x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i79f81f5f597722bc(l, lid0, live, &mut (*x0), x1);
	let t1 = !t0;
	let t2 = live & t1;
	let mut t3: R<2> = t1;
	if any(&t2) {
		let t4 = iacf8c284cac246d7(l, lid0, t2, &mut (*x0), x1);
		let t5 = splat(51u32);
		let t6 = clt_r(t4, t5);
		t3 = bsl_r(t2, t6, t3);
	}
	res = t3;
	return res;
}

/// `merge_stats_inner`.
pub(super) unsafe fn ibe878b08bf51f087(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x18: u32 = 0;
	let [mut x11, mut x13] = [Z2; 2];
	let mut x17 = Z4;
	let mut live = splat(u32::MAX);
	let t0 = Z2;
	x11 = t0;
	x12 = i7b4ee6ed0a185912(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x12.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x12.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(x8);
	x13 = t1 - x11;
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = live & t3;
		{
			let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = t4 & !t6;
			let mut t8: R<2> = t6;
			if any(&t7) {
				let t9 = ia64281cdbdba3f28(l, lid0, t7, arg5);
				let t10 = splat(if t9 { u32::MAX } else { 0 });
				t8 = bsl_r(t7, t10, t8);
			}
			let mut t11 = Z2;
			let t12 = t4 & t8;
			let t13 = t4 & !t8;
			{
				let t14 = splat(1u32);
				t11 = bsl_r(t12, t14, t11);
			}
			{
				t11 = bsl_r(t13, t0, t11);
			}
			let t15 = bits(&t4);
			if t15 != 0 {
			    let j = 31 - t15.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t11)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t16 = i8054ef426f3d5374(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 0i32 != 0);
	let t17 = splat64(arg0 as usize as u64);
	let t18 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t19 = i85bc70d2d1fc67db(l, lid0, splat(u32::MAX), t17, t18);
	let t20 = iota(0u32);
	let t21 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t20, 40);
	let t22 = ie013b1464237841f(l, lid0, splat(u32::MAX), t19, t21);
	let t23 = splat64(arg0 as usize as u64);
	let t24 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i85bc70d2d1fc67db(l, lid0, splat(u32::MAX), t23, t24);
	let t25 = addrs_w(x17, splat(u32::MAX));
	let t26 = splat64(arg0 as usize as u64);
	let t27 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t28 = i85bc70d2d1fc67db(l, lid0, splat(u32::MAX), t26, t27);
	let t29 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t20, 40);
	let t30 = i57cae44a7d4446b8(l, lid0, splat(u32::MAX), t16.as_ptr() as *const u8, 0u32);
	let t31 = ld_u32((t30.as_ptr() as *const u8) as *const u8, t20, 184);
	let t32 = i85c279888c4e1613(l, lid0, splat(u32::MAX), t22.as_ptr() as *const u8, 0u32);
	let t33 = t31 * t32;
	let t34 = iabc79fb61febd41e(l, lid0, splat(u32::MAX), t28, t29, t33);
	let t35 = i44320737b8ba6a8a(l, lid0, splat(u32::MAX), t16.as_ptr() as *const u8, 0u32);
	let t36 = ic98630a5463dc2aa(l, lid0, splat(u32::MAX), x17, t35);
	ib85fee71e955b732(l, lid0, x17, t34.as_ptr() as *const u8, 0u32, t36.as_ptr() as *const u8, 0u32, x13, x9, x10, arg8_x7);
}

/// `rr_lang_name`.
pub(super) unsafe fn ibef4860cc9073cb2(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> [[u8; 24]; 8] {
	let mut x6_16: bool = false;
	let mut x6_17: u8 = 0;
	let mut x6_18: u16 = 0;
	let mut x6_20: u32 = 0;
	let [mut x2, mut x3, mut x4, mut x5, mut x6_8, mut x6_12] = [Z2; 6];
	let mut x6_0 = Z4;
	let mut live = k;
	let mut res: [[u8; 24]; 8] = [[0u8; 24]; 8];
	if !any(&live) { return res; }
	let t0 = x0 + splat64(328u64);
	x2 = lda_u32(t0, live);
	let t1 = x0 + splat64(332u64);
	x3 = lda_u32(t1, live);
	let t2 = splat(4u32);
	let t3 = t2 * x2;
	let t4 = splat(336u32);
	x4 = t4 + t3;
	let t5 = t2 * x3;
	x5 = x4 + t5;
	x6_0 = splat64((0usize as *const u8) as usize as u64);
	let t6 = addrs_w(x6_0, live);
	let t7 = Z2;
	x6_8 = t7;
	x6_12 = t7;
	x6_16 = false;
	x6_17 = 0u8;
	x6_18 = 0u16;
	x6_20 = 0u32;
	x6_0 = x0;
	let t8 = addrs_w(x6_0, live);
	let t9 = cgt_r(x1, t7);
	let mut t10 = Z2;
	let t11 = live & t9;
	let t12 = live & !t9;
	{
		let t13 = splat(1u32);
		let t14 = x1 - t13;
		let t15 = t2 * t14;
		let t16 = x4 + t15;
		let t17: R<2> = lo(t16);
		let t18 = x0 + cat_w(t17, Z2);
		let t19 = lda_u32(t18, t11);
		t10 = bsl_r(t11, t19, t10);
	}
	{
		t10 = bsl_r(t12, t7, t10);
	}
	x6_8 = x5 + t10;
	let t20 = t2 * x1;
	let t21 = x4 + t20;
	let t22: R<2> = lo(t21);
	let t23 = x0 + cat_w(t22, Z2);
	let t24 = lda_u32(t23, live);
	x6_12 = x5 + t24;
	x6_16 = 0i32 != 0;
	let mut t25 = [[0u8; 24]; 8];
	let t26 = words4(x6_0);
	let t27 = words2(x6_8);
	let t28 = words2(x6_12);
	for j in 0..8 { (t25[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t26[8 + j] as u64) << 32 | t26[j] as u64) as usize as *const u8); (t25[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t27[j]); (t25[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t28[j]); (t25[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x6_16); (t25[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x6_17); (t25[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x6_18); (t25[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x6_20); }
	for j in 0..8 { { res[j] = (((t25.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `clif_f16_width`.
#[inline]
pub(super) unsafe fn ibf12e0dfc47d0513(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = iac9fa283c5a82b22(l, lid0, live, x0, x1, 16u32);
	let t1: R<2> = R(core::array::from_fn(|r| vshlq_u32(t0[r], vnegq_s32(vdupq_n_s32((4u32.wrapping_mul(x2) & 31) as i32)))));
	let t2 = splat(15u32);
	res = t1 & t2;
	return res;
}

/// `delta_wide`.
#[inline]
pub(super) unsafe fn ibf161c3f2e7476e8(l: &Launch, lid0: u32, k: R<2>, arg5: *const u8, x1: *const u8) -> *const u8 {
    let a0: u32 = (x1.wrapping_add(8usize) as *const u32).read_unaligned();
    let a1: u32 = (x1 as *const u32).read_unaligned();
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	res = arg5.wrapping_add((a0.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize).wrapping_add((a1.wrapping_mul(36u32) as u64).wrapping_mul(4u64) as usize);
	return res;
}

/// `square_map_inner`.
pub(super) unsafe fn ibfdaea7e62202e99(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let [mut x7, mut x9] = [Z2; 2];
	let [mut x10, mut x11, mut x12, mut x13] = [Z4; 4];
	let mut live = splat(u32::MAX);
	x7 = Z2;
	let t0 = gid0 >> 3;
	x8 = i7b4ee6ed0a185912(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(8u32);
	let t2 = x7 * t1;
	let t3 = iota(gid0);
	x9 = t3 - t2;
	let t4 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = !t5;
	let mut t7: R<2> = t5;
	if any(&t6) {
		let t8 = ia64281cdbdba3f28(l, lid0, t6, arg5);
		let t9 = splat(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = live & !t7;
	}
	if any(&live) {
		let t10 = splat64(arg0 as usize as u64);
		let t11 = splat((arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x10 = ia3e80698c8502d14(l, lid0, live, t10, t11);
		let t12 = addrs_w(x10, live);
		let t13 = splat64(arg0 as usize as u64);
		let t14 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x11 = ia3e80698c8502d14(l, lid0, live, t13, t14);
		let t15 = addrs_w(x11, live);
		let t16 = x10 + splat64(328u64);
		let t17: [usize; 8] = core::array::from_fn(|j| t12[j].wrapping_add(328u64 as u64 as usize));
		x12 = ldj_u64(|j| (t17[j] as *const u8) as *const u8);
		let t18 = splat64(8u64) * x12;
		let t19 = splat64(16u64) + t18;
		let t20 = x11 + splat64(320u64);
		let t21: [usize; 8] = core::array::from_fn(|j| t15[j].wrapping_add(320u64 as u64 as usize));
		sta_u64(t20, live, t19);
		let t22 = x11 + splat64(328u64);
		let t23: [usize; 8] = core::array::from_fn(|j| t15[j].wrapping_add(328u64 as u64 as usize));
		sta_u64(t22, live, x12);
		let t24 = x10 + splat64(336u64);
		let t25: [usize; 8] = core::array::from_fn(|j| t12[j].wrapping_add(336u64 as u64 as usize));
		let t26: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<3>(x9[r])));
		let t27: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<29>(x9[r])));
		let t28 = cat_w(t26, t27);
		let t29 = t24 + t28;
		x13 = lda_u64(t29, live);
		let t30 = x13 * x13;
		let t31 = t30 * x13;
		let t32 = x11 + splat64(336u64);
		let t33: [usize; 8] = core::array::from_fn(|j| t15[j].wrapping_add(336u64 as u64 as usize));
		let t34: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<3>(x9[r])));
		let t35: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<29>(x9[r])));
		let t36 = cat_w(t34, t35);
		let t37 = t32 + t36;
		sta_u64(t37, live, t31);
	}
}

/// `k0_term`.
pub(super) unsafe fn ibfdf325d803309dd(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 25], x1b: *const u8, x1i: u32, x2: R<2>, x3: &mut R<2>) -> R<2> {
	let mut x6 = [[0u8; 24]; 8];
	let mut x7 = [[0u8; 24]; 8];
	let mut x8 = [[0u8; 24]; 8];
	let mut x9 = [[0u8; 16]; 8];
	let mut x4 = Z2;
	let mut x5 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = iacf8c284cac246d7(l, lid0, live, &mut (*x0), x2);
	let t0 = splat(42u32);
	let t1 = ceq_r(x4, t0);
	let t2 = live & t1;
	if any(&t2) {
		loop {
			let t3 = words2(t2);
			for j in 0..8 { if t3[j] != 0 { core::ptr::write_bytes(((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
			let t4 = iota(0u32);
			let t5 = words2(t4);
			stj_u64(t2, (*x0)[21], |j| ((x6.as_mut_ptr() as *const u8) as *mut u8).add(t5[j] as usize * 24));
			let t6 = cat_w(lo(x2), Z2);
			let t7 = words2(t4);
			stj_u64(t2, t6, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t7[j] as usize * 24));
			let t8 = i232802f0db455027(l, lid0, t2, &mut (*x0), x2);
			let t9 = words2(t4);
			stj_u64(t2, t8, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t9[j] as usize * 24));
			let t10: R<2> = R(core::array::from_fn(|r| vmulq_u32(t4[r], vdupq_n_u32(24))));
			let t11: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t4[r], vdupq_n_u32(24))));
			let t12 = cat_w(lo(t10), lo(t11));
			let t13 = splat64((x6.as_mut_ptr() as *const u8) as usize as u64) + t12;
			let t14 = cat_w(lo(t13), hi(t13));
			i3838b31b60c40d3d(l, lid0, t2, x1b, x1i, 3u32, t14);
			if !(0i32 != 0) { break; }
		}
	}
	let t15 = live & !t1;
	if any(&t15) {
		let t16 = splat(46u32);
		let t17 = ceq_r(x4, t16);
		let t18 = t15 & t17;
		if any(&t18) {
			let t19 = i880265c9929fb93b(l, lid0, t18, &mut (*x0), x2);
			let t20 = Z2;
			let t21 = ceq_r(t19, t20);
			let t22 = t18 & t21;
			if any(&t22) {
				let mut t23 = t22;
				loop {
					(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t23, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
					res = bsl_r(t23, t20, res);
					live = live & !t23;
					t23 = t23 & live;
					if any(&t23) {
						let t24 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						t23 = t23 & t24;
					}
					if !any(&t23) { break; }
				}
			}
			let t25 = t18 & live;
			if any(&t25) {
				loop {
					let t26 = words2(t25);
					for j in 0..8 { if t26[j] != 0 { core::ptr::write_bytes(((x7.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
					let t27 = iota(0u32);
					let t28 = words2(t27);
					stj_u64(t25, (*x0)[21], |j| ((x7.as_mut_ptr() as *const u8) as *mut u8).add(t28[j] as usize * 24));
					let t29 = cat_w(lo(x2), Z2);
					let t30 = words2(t27);
					stj_u64(t25, t29, |j| ((x7.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t30[j] as usize * 24));
					let t31 = i880265c9929fb93b(l, lid0, t25, &mut (*x0), x2);
					let t32 = cat_w(lo(t31), Z2);
					let t33 = words2(t27);
					stj_u64(t25, t32, |j| ((x7.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t33[j] as usize * 24));
					let t34: R<2> = R(core::array::from_fn(|r| vmulq_u32(t27[r], vdupq_n_u32(24))));
					let t35: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t27[r], vdupq_n_u32(24))));
					let t36 = cat_w(lo(t34), lo(t35));
					let t37 = splat64((x7.as_mut_ptr() as *const u8) as usize as u64) + t36;
					let t38 = cat_w(lo(t37), hi(t37));
					i3838b31b60c40d3d(l, lid0, t25, x1b, x1i, 4u32, t38);
					if !(0i32 != 0) { break; }
				}
			}
		}
		let t39 = t15 & !t17;
		if any(&t39) {
			let t40 = splat(44u32);
			let t41 = ceq_r(x4, t40);
			let t42 = t39 & t41;
			if any(&t42) {
				let t43 = i50c4c14a479233e1(l, lid0, t42, &mut (*x0), x2, &mut x5);
				let t44 = !t43;
				let t45 = t42 & t44;
				if any(&t45) {
					let mut t46 = t45;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t46, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
						let t47 = splat(1u32);
						res = bsl_r(t46, t47, res);
						live = live & !t46;
						t46 = t46 & live;
						if any(&t46) {
							let t48 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t46 = t46 & t48;
						}
						if !any(&t46) { break; }
					}
				}
				let t49 = t42 & live;
				if any(&t49) {
					loop {
						let t50 = words2(t49);
						for j in 0..8 { if t50[j] != 0 { core::ptr::write_bytes(((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
						let t51 = iota(0u32);
						let t52 = words2(t51);
						stj_u64(t49, (*x0)[21], |j| ((x8.as_mut_ptr() as *const u8) as *mut u8).add(t52[j] as usize * 24));
						let t53 = cat_w(lo(x2), Z2);
						let t54 = words2(t51);
						stj_u64(t49, t53, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t54[j] as usize * 24));
						let t55 = words2(t51);
						stj_u64(t49, x5, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t55[j] as usize * 24));
						let t56: R<2> = R(core::array::from_fn(|r| vmulq_u32(t51[r], vdupq_n_u32(24))));
						let t57: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t51[r], vdupq_n_u32(24))));
						let t58 = cat_w(lo(t56), lo(t57));
						let t59 = splat64((x8.as_mut_ptr() as *const u8) as usize as u64) + t58;
						let t60 = cat_w(lo(t59), hi(t59));
						i3838b31b60c40d3d(l, lid0, t49, x1b, x1i, 5u32, t60);
						if !(0i32 != 0) { break; }
					}
				}
			}
			let t61 = t39 & !t41;
			if any(&t61) {
				let t62 = splat(43u32);
				let t63 = ceq_r(x4, t62);
				let t64 = t61 & t63;
				if any(&t64) {
					loop {
						let t65 = words2(t64);
						for j in 0..8 { if t65[j] != 0 { core::ptr::write_bytes(((x9.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *mut u8, 0, 16); } }
						let t66 = iota(0u32);
						let t67 = words2(t66);
						stj_u64(t64, (*x0)[21], |j| ((x9.as_mut_ptr() as *const u8) as *mut u8).add(t67[j] as usize * 16));
						let t68 = cat_w(lo(x2), Z2);
						let t69 = words2(t66);
						stj_u64(t64, t68, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t69[j] as usize * 16));
						let t70: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(t66[r])));
						let t71: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(t66[r])));
						let t72 = cat_w(t70, t71);
						let t73 = splat64((x9.as_mut_ptr() as *const u8) as usize as u64) + t72;
						let t74 = cat_w(lo(t73), hi(t73));
						i3838b31b60c40d3d(l, lid0, t64, x1b, x1i, 6u32, t74);
						if !(0i32 != 0) { break; }
					}
				}
				let t75 = t61 & !t63;
				if any(&t75) {
					let mut t76 = t75;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t76, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
						let t77 = splat(2u32);
						res = bsl_r(t76, t77, res);
						live = live & !t76;
						t76 = t76 & live;
						if any(&t76) {
							let t78 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t76 = t76 & t78;
						}
						if !any(&t76) { break; }
					}
				}
			}
		}
	}
	if any(&live) {
		let t79 = splat(4294967295u32);
		res = bsl_r(live, t79, res);
		live = live & !live;
	}
	res
}

/// `delta_group_scan`.
pub(super) unsafe fn ic11b45f2b46008a3(l: &Launch, lid0: u32, x0: R<4>, x1: R<2>, x2: R<2>, x3: u32, x4: u32, arg8: *const u8) -> R<2> {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let [mut x6, mut x9, mut x10_0, mut x10_4] = [Z2; 4];
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	let t0 = Z2;
	x6 = t0;
	x7 = 0u32;
	loop {
		let t1 = splat(x7);
		let t2 = clt_r(t1, x2);
		if !any(&t2) { break; }
		x8 = x3.wrapping_add(x7);
		let t3 = iota(x8);
		let t4 = clt_r(t3, x2);
		let mut t5 = Z2;
		let t6 = !t4;
		{
			let t7: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x8.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
			let t8 = x1 + t7;
			let t9: R<2> = lo(t8);
			let t10 = x0 + cat_w(t9, Z2);
			let t11 = lda_u32(t10, t4);
			t5 = bsl_r(t4, t11, t5);
		}
		{
			t5 = bsl_r(t6, t0, t5);
		}
		x9 = t5;
		let t12 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), x9, x3, x4, arg8);
		let t13 = iota(0u32);
		x10_0 = ld_u32((t12.as_ptr() as *const u8) as *const u8, t13, 8);
		x10_4 = ld_u32((t12.as_ptr() as *const u8).wrapping_add(4) as *const u8, t13, 8);
		let t14 = clt_r(t3, x2);
		{
			let t15 = x6 + x10_0;
			let t16: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x8.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
			let t17 = x1 + t16;
			let t18: R<2> = lo(t17);
			let t19 = x0 + cat_w(t18, Z2);
			sta_u32(t19, t14, t15);
		}
		x6 = x6 + x10_4;
		x7 = x7.wrapping_add(x4);
	}
	res = x6;
	return res;
}

/// `phase_digests`.
pub(super) unsafe fn ic1a194b360da8a0f(l: &Launch, lid0: u32, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: R<2>, x4: u32, x5: u32, arg8_x6: *const u8) {
	let mut x9: u32 = 0;
	let [mut x7, mut x10, mut x11] = [Z2; 3];
	let [mut x8, mut x12, mut x13_0, mut x13_8] = [Z4; 4];
	let mut live = splat(u32::MAX);
	x7 = i64061235876550ca(l, lid0, splat(u32::MAX), x1b, x1i);
	let t0 = splat64(0u64);
	x8 = t0;
	x9 = 0u32;
	loop {
		if !(x9 < 64u32) { break; }
		let t1 = splat(64u32);
		let t2 = x3 * t1;
		let t3 = splat(x9);
		let t4 = t2 + t3;
		let t5 = iota(x4);
		x10 = t4 + t5;
		let t6 = clt_r(x10, x7);
		let t7 = iota(x4.wrapping_add(x9));
		let t8 = clt_r(t7, t1);
		x11 = t8 & t6;
		x12 = t0;
		if any(&x11) {
			let t9 = iota(x1i);
			let t10 = ix_on(x11, t9);
			let t11 = ld_u64(x1b as *const u8, t10, 64);
			let t12 = ix_on(x11, t9);
			let t13 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t12, 64);
			let t14 = splat(4u32);
			let t15 = t14 * x10;
			let t16 = t13 + t15;
			let t17: R<2> = lo(t16);
			let t18 = t11 + cat_w(t17, Z2);
			let t19 = lda_u32(t18, x11);
			let t20 = i56b5c98b9d09af2f(l, lid0, x11, x0b, x0i, t19);
			x12 = bsl_w(x11, t20, x12);
			let t21 = ix_on(x11, t9);
			let t22 = ld_u64(x1b as *const u8, t21, 64);
			let t23 = ix_on(x11, t9);
			let t24 = ld_u32(x1b.wrapping_add(40u64 as usize) as *const u8, t23, 64);
			let t25 = t14 * x10;
			let t26 = t24 + t25;
			let t27: R<2> = lo(t26);
			let t28 = t22 + cat_w(t27, Z2);
			let t29 = lda_u32(t28, x11);
			let t30 = splat(1u32);
			let t31 = ceq_r(t29, t30);
			let mut t32 = Z4;
			let t33 = x11 & t31;
			let t34 = x11 & !t31;
			{
				t32 = bsl_w(t33, x12, t32);
			}
			{
				let t35 = splat64(0u64) - x12;
				t32 = bsl_w(t34, t35, t32);
			}
			x12 = bsl_w(x11, t32, x12);
		}
		let t36 = i24f7515e5b43807d(l, lid0, x12, x4, x5, arg8_x6);
		let t37 = iota(0u32);
		x13_0 = ld_u64((t36.as_ptr() as *const u8) as *const u8, t37, 16);
		x13_8 = ld_u64((t36.as_ptr() as *const u8).wrapping_add(8) as *const u8, t37, 16);
		if any(&x11) {
			let t38 = x8 + x13_0;
			let t39 = iota(x2i);
			let t40 = ix_on(x11, t39);
			let t41 = ld_u64(x2b as *const u8, t40, 40);
			let t42 = ix_on(x11, t39);
			let t43 = ld_u32(x2b.wrapping_add(8u64 as usize) as *const u8, t42, 40);
			let t44 = splat(8u32);
			let t45 = t44 * x10;
			let t46 = t43 + t45;
			let t47: R<2> = lo(t46);
			let t48 = t41 + cat_w(t47, Z2);
			sta_u64(t48, x11, t38);
		}
		x8 = x8 + x13_8;
		x9 = x9.wrapping_add(x5);
	}
	if (((x4) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 7))) {
	} else {
		let t49 = iota(x4);
		let t50 = Z2;
		let t51 = ceq_r(t49, t50);
		let t52 = live & t51;
		if any(&t52) {
			let t53 = iota(x2i);
			let t54 = ix_on(t52, t53);
			let t55 = ld_u64(x2b as *const u8, t54, 40);
			let t56 = ix_on(t52, t53);
			let t57 = ld_u32(x2b.wrapping_add(12u64 as usize) as *const u8, t56, 40);
			let t58 = splat(8u32);
			let t59 = t58 * x3;
			let t60 = t57 + t59;
			let t61: R<2> = lo(t60);
			let t62 = t55 + cat_w(t61, Z2);
			sta_u64(t62, t52, x8);
		}
	}
}

/// `clif_f16_checkpoint`.
pub(super) unsafe fn ic227eeac31c379bc(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: R<2>) -> R<4> {
	let [mut x3, mut x4] = [Z2; 2];
	let mut live = k;
	let mut res = Z4;
	x3 = i34c2528f203ceb3f(l, lid0, live, x0, &mut (*x1), 3u32);
	let t0: R<2> = R(core::array::from_fn(|r| vshlq_u32(x2[r], vnegq_s32(vdupq_n_s32((7u32 & 31) as i32)))));
	x4 = i27659de0b5698625(l, lid0, live, x0, &mut (*x1), 4u32, t0);
	let t1 = splat(1024u32.checked_div(8u32).unwrap_or(0).wrapping_sub(1u32));
	let t2 = x2 & t1;
	let t3 = t2 * x3;
	let t4 = i7156d73922a7b8ca(l, lid0, live, x0, &mut (*x1), x4, t3, 8u32);
	let t5 = icaf6156530ff21ea(l, lid0, live, x3);
	res = t4 & t5;
	return res;
}

/// `digest_before`.
pub(super) unsafe fn ic282875e4227366c(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>) -> R<4> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x3 = i64061235876550ca(l, lid0, live, x0b, x0i);
	let t0 = ceq_r(x2, x3);
	let t1 = live & t0;
	if any(&t1) {
		let t2 = iota(x1i);
		let t3 = ix_on(t1, t2);
		let t4 = ld_u64(x1b as *const u8, t3, 40);
		let t5 = ix_on(t1, t2);
		let t6 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t5, 40);
		let t7 = splat(64u32);
		let t8 = x3 + t7;
		let t9 = splat(1u32);
		let t10 = t8 - t9;
		let t11: R<2> = R(core::array::from_fn(|r| vshlq_u32(t10[r], vdupq_n_s32(-6))));
		let t12 = splat(8u32);
		let t13 = t12 * t11;
		let t14 = t6 + t13;
		let t15: R<2> = lo(t14);
		let t16 = t4 + cat_w(t15, Z2);
		let t17 = lda_u64(t16, t1);
		res = bsl_w(t1, t17, res);
		live = live & !t1;
	}
	if any(&live) {
		let t18 = iota(x1i);
		let t19 = ix_on(live, t18);
		let t20 = ld_u64(x1b as *const u8, t19, 40);
		let t21 = ix_on(live, t18);
		let t22 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t21, 40);
		let t23: R<2> = R(core::array::from_fn(|r| vshlq_u32(x2[r], vdupq_n_s32(-6))));
		let t24 = splat(8u32);
		let t25 = t24 * t23;
		let t26 = t22 + t25;
		let t27: R<2> = lo(t26);
		let t28 = t20 + cat_w(t27, Z2);
		let t29 = lda_u64(t28, live);
		let t30 = ix_on(live, t18);
		let t31 = ld_u64(x1b as *const u8, t30, 40);
		let t32 = ix_on(live, t18);
		let t33 = ld_u32(x1b.wrapping_add(8u64 as usize) as *const u8, t32, 40);
		let t34 = t24 * x2;
		let t35 = t33 + t34;
		let t36: R<2> = lo(t35);
		let t37 = t31 + cat_w(t36, Z2);
		let t38 = lda_u64(t37, live);
		let t39 = t29 + t38;
		res = bsl_w(live, t39, res);
		live = live & !live;
	}
	res
}

/// `rr_first`.
#[inline]
pub(super) unsafe fn ic2a091f93934a422(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 25], x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = (*x0)[1];
	res = if4abea60e297efbc(l, lid0, live, t0, &mut (*((*x0)[4..].as_mut_ptr() as *mut [R<4>; 21])), x1);
	return res;
}

/// `sk_rank_put`.
pub(super) unsafe fn ic309f8fa924bf7e3(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<4>) {
	let mut x3 = Z4;
	let mut live = k;
	if !any(&live) { return; }
	x3 = i7073a4a70e5df7c9(l, lid0, live, x1);
	let t0 = x0 + splat64(51536u64);
	let t1 = id3920262b53e903a(l, lid0, live, x3);
	let t2 = ifdc090c5cd4618af(l, lid0, live, x3);
	let t3 = if539e22d375b85b3(l, lid0, live, t1, t2);
	let t4: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t3[r])));
	let t5: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t3[r])));
	let t6 = cat_w(t4, t5);
	let t7 = t0 + t6;
	let t8 = lda_u32(t7, live);
	let t9: R<2> = lo(x2);
	let t10 = t8 + t9;
	sta_u32(t7, live, t10);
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

/// `k0_args`.
pub(super) unsafe fn ic3ef000e4295c07e(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<4>, x4: R<2>, x5: &mut R<2>) -> R<2> {
	let mut x8 = [[0u8; 48]; 8];
	let [mut x7, mut x9] = [Z2; 2];
	let mut x6 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x6 = splat64(0i64 as u64);
	let t0 = iota(x0i);
	let t1: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
	let t2: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = splat64(x0b as usize as u64) + t3;
	let t5 = cat_w(lo(t4), hi(t4));
	x7 = ib6c491e611a23868(l, lid0, live, t5, x4);
	let mut t6 = live;
	loop {
		let t7 = splat(4294967295u32);
		let t8 = cne_r(x7, t7);
		t6 = t6 & t8;
		if !any(&t6) { break; }
		let mut t9 = Z2;
		let t10: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
		let t11: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
		let t12 = cat_w(lo(t10), lo(t11));
		let t13 = splat64(x0b as usize as u64) + t12;
		let t14 = cat_w(lo(t13), hi(t13));
		let t15 = id532626e11ce4aec(l, lid0, t6, t14, x7);
		let t16 = !t15;
		let t17 = t6 & t16;
		if any(&t17) {
			t9 = t9 | t17;
		}
		let t18: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t6[r], live[r]), t9[r])));
		if any(&t18) {
			loop {
				let t19 = words2(t18);
				for j in 0..8 { if t19[j] != 0 { core::ptr::write_bytes(((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *mut u8, 0, 48); } }
				let t20 = ix_on(t18, t0);
				let t21 = ld_u64(x0b.wrapping_add(168u64 as usize) as *const u8, t20, 200);
				let t22 = iota(0u32);
				let t23 = words2(t22);
				stj_u64(t18, t21, |j| ((x8.as_mut_ptr() as *const u8) as *mut u8).add(t23[j] as usize * 48));
				let t24 = cat_w(lo(x2), Z2);
				let t25 = words2(t22);
				stj_u64(t18, t24, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t25[j] as usize * 48));
				let t26 = words2(t22);
				stj_u64(t18, x3, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t26[j] as usize * 48));
				let t27 = splat64(((-1i32) as i64) as u64);
				let t28 = words2(t22);
				stj_u64(t18, t27, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t28[j] as usize * 48));
				let t29 = x6 + splat64(1i64 as u64);
				let t30 = x6;
				x6 = bsl_w(t18, t29, x6);
				let t31 = words2(t22);
				stj_u64(t18, t30, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t31[j] as usize * 48));
				let t32 = cat_w(lo(x7), Z2);
				let t33 = words2(t22);
				stj_u64(t18, t32, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t33[j] as usize * 48));
				let t34: R<2> = R(core::array::from_fn(|r| vmulq_u32(t22[r], vdupq_n_u32(48))));
				let t35: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t22[r], vdupq_n_u32(48))));
				let t36 = cat_w(lo(t34), lo(t35));
				let t37 = splat64((x8.as_mut_ptr() as *const u8) as usize as u64) + t36;
				let t38 = cat_w(lo(t37), hi(t37));
				i3838b31b60c40d3d(l, lid0, t18, x1b, x1i, 2u32, t38);
				if !(0i32 != 0) { break; }
			}
			let mut t39 = t18;
			loop {
				x9 = ie3885433fd892d83(l, lid0, t39, x0b, x0i, x1b, x1i, x7, &mut (*x5));
				let t40 = cne_r(x9, t7);
				let t41 = t39 & t40;
				{
					res = bsl_r(t41, x9, res);
					live = live & !t41;
				}
				t39 = t39 & live;
				if any(&t39) {
					let t42 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					t39 = t39 & t42;
				}
				if !any(&t39) { break; }
			}
		}
		let t43 = t6 & live;
		let t44: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
		let t45: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
		let t46 = cat_w(lo(t44), lo(t45));
		let t47 = splat64(x0b as usize as u64) + t46;
		let t48 = cat_w(lo(t47), hi(t47));
		let t49 = ia1df1b55f1f20b3b(l, lid0, t43, t48, x4, x7);
		x7 = bsl_r(t43, t49, x7);
		t6 = t6 & live;
	}
	if any(&live) {
		let t50 = splat(4294967295u32);
		res = bsl_r(live, t50, res);
		live = live & !live;
	}
	res
}

/// `sk_remove`.
pub(super) unsafe fn ic40c1fa6c3e7e5d0(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, mut x2: u64) {
	let t0 = splat64(x2);
	let mut x2_w: R<4> = t0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x10: u32 = 0;
	let mut x12: u32 = 0;
	let [mut x4, mut x9, mut x11] = [Z2; 3];
	let [mut x3, mut x8] = [Z4; 2];
	let mut live = k;
	if !any(&live) { return; }
	let t1 = addrs_w(x0, live);
	let t2 = ldj_u64(|j| (t1[j] as *const u8) as *const u8);
	let t3 = lt64(x2_w, t2);
	let mut t4 = Z4;
	let t5 = live & t3;
	let t6 = live & !t3;
	{
		t4 = bsl_w(t5, x2_w, t4);
	}
	{
		let t7 = ldj_u64(|j| (t1[j] as *const u8) as *const u8);
		t4 = bsl_w(t6, t7, t4);
	}
	x2_w = t4;
	let t8 = eq64(x2_w, splat64(0u64));
	let t9 = t8 & live;
	if any(&t9) {
		return;
	}
	x3 = i7073a4a70e5df7c9(l, lid0, live, x1);
	x4 = id3920262b53e903a(l, lid0, live, x3);
	x5 = ifdc090c5cd4618af(l, lid0, live, x3);
	let t10 = splat64(0u64) - x2_w;
	i09af2ee84df78b3d(l, lid0, live, x0, x3, t10);
	let t11 = ldj_u64(|j| (t1[j] as *const u8) as *const u8);
	let t12 = t11 - x2_w;
	sta_u64(x0, live, t12);
	let t13 = x0 + splat64(8u64);
	let t14: [usize; 8] = core::array::from_fn(|j| t1[j].wrapping_add(8u64 as u64 as usize));
	let t15 = ldj_u64(|j| (t14[j] as *const u8) as *const u8);
	let t16 = eq64(t15, splat64(2u64));
	let t17 = t16 & live;
	if any(&t17) {
		idea3bad5f7343790(l, lid0, live, x0, x1, x2_w);
	} else {
		let t18 = x0 + splat64(8u64);
		let t19: [usize; 8] = core::array::from_fn(|j| t1[j].wrapping_add(8u64 as u64 as usize));
		let t20 = ldj_u64(|j| (t19[j] as *const u8) as *const u8);
		let t21 = eq64(t20, splat64(1u64));
		let t22 = t21 & live;
		if any(&t22) {
			i6ac2f51250ff38ac(l, lid0, live, x0, x1, x2_w);
		} else {
			let t23 = x0 + splat64(8u64);
			let t24: [usize; 8] = core::array::from_fn(|j| t1[j].wrapping_add(8u64 as u64 as usize));
			let t25 = ldj_u64(|j| (t24[j] as *const u8) as *const u8);
			let t26 = eq64(t25, splat64(0u64));
			let t27 = t26 & live;
			if any(&t27) {
				let t28 = ie6c97e72967b7c24(l, lid0, live, x0, x1, x2_w);
				let t29 = ne64(t28, splat64(0i64 as u64));
				let t30 = t29 & live;
				if any(&t30) {
					return;
				}
				x6 = 0u32;
				loop {
					if !(x6 < 256u32) { break; }
					let t31 = x0 + splat64(80u64);
					let t32: [usize; 8] = core::array::from_fn(|j| t1[j].wrapping_add(80u64 as u64 as usize));
					let t33 = t31 + splat64(x6 as u64);
					let t34: [usize; 8] = core::array::from_fn(|j| t32[j].wrapping_add((x6 as u64) as u64 as usize));
					let t35 = splat(0u8 as u32);
					sta_u8(t33, live, t35);
					let t36 = x6;
					x6 = x6.wrapping_add(1u32);
				}
				x7 = 0u32;
				let mut t37 = live;
				loop {
					let t38 = x0 + splat64(16u64);
					let t39: [usize; 8] = core::array::from_fn(|j| t1[j].wrapping_add(16u64 as u64 as usize));
					let t40 = ldj_u64(|j| (t39[j] as *const u8) as *const u8);
					let t41 = lt64(splat64(x7 as u64), t40);
					t37 = t37 & t41;
					if !any(&t37) { break; }
					let mut t42 = Z2;
					let t43 = x0 + splat64(1360u64);
					let t44: [usize; 8] = core::array::from_fn(|j| t1[j].wrapping_add(1360u64 as u64 as usize));
					let t45 = t43 + splat64((x7 as u64).wrapping_mul(16u64));
					let t46: [usize; 8] = core::array::from_fn(|j| t44[j].wrapping_add((x7 as u64).wrapping_mul(16u64) as u64 as usize));
					let t47 = t45 + splat64(1u64.wrapping_mul(8u64));
					let t48: [usize; 8] = core::array::from_fn(|j| t46[j].wrapping_add(1u64.wrapping_mul(8u64) as u64 as usize));
					let t49 = ldj_u64(|j| (t48[j] as *const u8) as *const u8);
					let t50 = ge64s(splat64(0i64 as u64), t49);
					let t51 = t50 & t37;
					if any(&t51) {
						t42 = t42 | t37;
					}
					let t52: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t37[r], live[r]), t42[r])));
					if any(&t52) {
						let t53 = x0 + splat64(1360u64);
						let t54: [usize; 8] = core::array::from_fn(|j| t1[j].wrapping_add(1360u64 as u64 as usize));
						let t55 = t53 + splat64((x7 as u64).wrapping_mul(16u64));
						let t56: [usize; 8] = core::array::from_fn(|j| t54[j].wrapping_add((x7 as u64).wrapping_mul(16u64) as u64 as usize));
						let t57 = t55 + splat64(0u64.wrapping_mul(8u64));
						let t58: [usize; 8] = core::array::from_fn(|j| t56[j].wrapping_add(0u64.wrapping_mul(8u64) as u64 as usize));
						let t59 = ldj_u64(|j| (t58[j] as *const u8) as *const u8);
						x8 = i7073a4a70e5df7c9(l, lid0, t37, t59);
						x9 = id3920262b53e903a(l, lid0, t37, x8);
						x10 = ifdc090c5cd4618af(l, lid0, t37, x8);
						let t60 = x0 + splat64(80u64);
						let t61: [usize; 8] = core::array::from_fn(|j| t1[j].wrapping_add(80u64 as u64 as usize));
						let t62: R<2> = lo(x9);
						let t63 = t60 + cat_w(t62, Z2);
						let t64 = lda_u8(t63, t37);
						let t65 = splat(x10);
						let t66 = cgt_r(t65, t64);
						let t67 = t66 & t37;
						if any(&t67) {
							let t68 = x0 + splat64(80u64);
							let t69: [usize; 8] = core::array::from_fn(|j| t1[j].wrapping_add(80u64 as u64 as usize));
							let t70: R<2> = lo(x9);
							let t71 = t68 + cat_w(t70, Z2);
							let t72 = splat((x10 as u8) as u32);
							sta_u8(t71, t37, t72);
						}
					}
					let t73 = t37 & live;
					let t74 = x7;
					x7 = x7.wrapping_add(1u32);
				}
			} else {
				x11 = if539e22d375b85b3(l, lid0, live, x4, x5);
				let t75 = x0 + splat64(51536u64);
				let t76: [usize; 8] = core::array::from_fn(|j| t1[j].wrapping_add(51536u64 as u64 as usize));
				let t77: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x11[r])));
				let t78: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x11[r])));
				let t79 = cat_w(t77, t78);
				let t80 = t75 + t79;
				let t81 = lda_u32(t80, live);
				let t82: R<2> = lo(x2_w);
				let t83 = cgt_r(t81, t82);
				let mut t84 = Z2;
				let t85 = live & t83;
				let t86 = live & !t83;
				{
					let t87 = x0 + splat64(51536u64);
					let t88: [usize; 8] = core::array::from_fn(|j| t1[j].wrapping_add(51536u64 as u64 as usize));
					let t89: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x11[r])));
					let t90: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x11[r])));
					let t91 = cat_w(t89, t90);
					let t92 = t87 + t91;
					let t93 = lda_u32(t92, t85);
					let t94: R<2> = lo(x2_w);
					let t95 = t93 - t94;
					t84 = bsl_r(t85, t95, t84);
				}
				{
					let t96 = Z2;
					t84 = bsl_r(t86, t96, t84);
				}
				let t97 = x0 + splat64(51536u64);
				let t98: [usize; 8] = core::array::from_fn(|j| t1[j].wrapping_add(51536u64 as u64 as usize));
				let t99: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x11[r])));
				let t100: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x11[r])));
				let t101 = cat_w(t99, t100);
				let t102 = t97 + t101;
				sta_u32(t102, live, t84);
				let t103: u32;
				if ((x5) < (32u32)) {
					t103 = x5;
				} else {
					t103 = 32u32;
				}
				x12 = t103;
				let t104 = x0 + splat64(51536u64);
				let t105: [usize; 8] = core::array::from_fn(|j| t1[j].wrapping_add(51536u64 as u64 as usize));
				let t106: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x11[r])));
				let t107: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x11[r])));
				let t108 = cat_w(t106, t107);
				let t109 = t104 + t108;
				let t110 = lda_u32(t109, live);
				let t111 = Z2;
				let t112 = ceq_r(t110, t111);
				let t113 = x0 + splat64(80u64);
				let t114: [usize; 8] = core::array::from_fn(|j| t1[j].wrapping_add(80u64 as u64 as usize));
				let t115: R<2> = lo(x4);
				let t116 = t113 + cat_w(t115, Z2);
				let t117 = lda_u8(t116, live);
				let t118 = splat(x12);
				let t119 = cge_r(t118, t117);
				let t120 = t112 & t119;
				let t121 = t120 & live;
				if any(&t121) {
					let t122 = id864c6828bf275a4(l, lid0, live, x0, x4);
					let t123 = x0 + splat64(80u64);
					let t124: [usize; 8] = core::array::from_fn(|j| t1[j].wrapping_add(80u64 as u64 as usize));
					let t125: R<2> = lo(x4);
					let t126 = t123 + cat_w(t125, Z2);
					let t127 = splat(t122 as u32);
					sta_u8(t126, live, t127);
				}
			}
		}
	}
}

/// `merge_sketch_inner`.
pub(super) unsafe fn ic476d1d8ff71e96a(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let [mut x11, mut x13] = [Z2; 2];
	let mut x17 = Z4;
	let mut live = splat(u32::MAX);
	let t0 = Z2;
	x11 = t0;
	x12 = i7b4ee6ed0a185912(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x12.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x12.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(x8);
	x13 = t1 - x11;
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = live & t3;
		{
			let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = t4 & !t6;
			let mut t8: R<2> = t6;
			if any(&t7) {
				let t9 = ia64281cdbdba3f28(l, lid0, t7, arg5);
				let t10 = splat(if t9 { u32::MAX } else { 0 });
				t8 = bsl_r(t7, t10, t8);
			}
			let mut t11 = Z2;
			let t12 = t4 & t8;
			let t13 = t4 & !t8;
			{
				let t14 = splat(1u32);
				t11 = bsl_r(t12, t14, t11);
			}
			{
				t11 = bsl_r(t13, t0, t11);
			}
			let t15 = bits(&t4);
			if t15 != 0 {
			    let j = 31 - t15.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t11)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t16 = i8054ef426f3d5374(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 0i32 != 0);
	let t17 = splat64(arg0 as usize as u64);
	let t18 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t19 = i85bc70d2d1fc67db(l, lid0, splat(u32::MAX), t17, t18);
	let t20 = iota(0u32);
	let t21 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t20, 40);
	let t22 = ie013b1464237841f(l, lid0, splat(u32::MAX), t19, t21);
	let t23 = splat64(arg0 as usize as u64);
	let t24 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i85bc70d2d1fc67db(l, lid0, splat(u32::MAX), t23, t24);
	let t25 = addrs_w(x17, splat(u32::MAX));
	let t26 = splat64(arg0 as usize as u64);
	let t27 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t28 = i85bc70d2d1fc67db(l, lid0, splat(u32::MAX), t26, t27);
	i75b7de259bcf60c7(l, lid0, t16.as_ptr() as *const u8, 0u32, x17, t28, x13, x9, x10, arg8, arg8_x7, arg5);
}

/// `k0_pass_stmts_inner`.
pub(super) unsafe fn ic478c3aed3d6b99b(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let [mut x11, mut x13, mut x18, mut x19, mut x20, mut x23, mut x26, mut x27_0, mut x27_4] = [Z2; 9];
	let [mut x15, mut x16, mut x17] = [Z4; 3];
	let mut live = splat(u32::MAX);
	let t0 = Z2;
	x11 = t0;
	x12 = i7b4ee6ed0a185912(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x12.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x12.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(x8);
	x13 = t1 - x11;
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = live & t3;
		{
			let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = t4 & !t6;
			let mut t8: R<2> = t6;
			if any(&t7) {
				let t9 = ia64281cdbdba3f28(l, lid0, t7, arg5);
				let t10 = splat(if t9 { u32::MAX } else { 0 });
				t8 = bsl_r(t7, t10, t8);
			}
			let mut t11 = Z2;
			let t12 = t4 & t8;
			let t13 = t4 & !t8;
			{
				let t14 = splat(1u32);
				t11 = bsl_r(t12, t14, t11);
			}
			{
				t11 = bsl_r(t13, t0, t11);
			}
			let t15 = bits(&t4);
			if t15 != 0 {
			    let j = 31 - t15.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t11)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t16 = splat64(arg0 as usize as u64);
	let t17 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x15 = i85bc70d2d1fc67db(l, lid0, splat(u32::MAX), t16, t17);
	let t18 = addrs_w(x15, splat(u32::MAX));
	x16 = i70be7940f727e75f(l, lid0, splat(u32::MAX), arg0, arg2);
	let t19 = addrs_w(x16, splat(u32::MAX));
	let t20 = splat64(arg0 as usize as u64);
	let t21 = splat((arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i85bc70d2d1fc67db(l, lid0, splat(u32::MAX), t20, t21);
	let t22 = addrs_w(x17, splat(u32::MAX));
	x18 = i42e747b7a081e899(l, lid0, splat(u32::MAX), x16);
	x19 = i3f99d7c884144aec(l, lid0, splat(u32::MAX), x15, x18);
	let t23 = ia4bb37e588b9217d(l, lid0, splat(u32::MAX), x18);
	let t24 = cgt_r(x19, t0);
	let mut t25 = Z2;
	let t26 = !t24;
	{
		t25 = bsl_r(t24, x19, t25);
	}
	{
		let t27 = splat(1u32);
		t25 = bsl_r(t26, t27, t25);
	}
	let t28 = splat(40u32);
	let t29 = t28 * t25;
	let t30 = t23 + t29;
	let t31 = cat_w(lo(t30), Z2);
	let t32 = ic39b5577d2f0ba3d(l, lid0, splat(u32::MAX), arg5, 2u32, t31);
	if !(t32) {
		return;
	}
	x20 = t0;
	x21 = 0u32;
	loop {
		let t33 = splat(x21);
		let t34 = clt_r(t33, x13);
		if !any(&t34) { break; }
		let t35 = x15 + splat64(400u32.wrapping_add(4u32.wrapping_mul(x21)) as u64);
		let t36: [usize; 8] = core::array::from_fn(|j| t18[j].wrapping_add((400u32.wrapping_add(4u32.wrapping_mul(x21)) as u64) as u64 as usize));
		let t37 = ldj_u32(|j| (t36[j] as *const u8) as *const u8);
		x20 = x20 + t37;
		let t38 = x21;
		x21 = x21.wrapping_add(1u32);
	}
	let t39 = i426642d9cd6d75ec(l, lid0, splat(u32::MAX), arg0, x16, x17, x13);
	x23 = if3346008455946a2(l, lid0, splat(u32::MAX), arg0, x16, x13);
	x24 = 0u32;
	loop {
		let t40 = splat(x24);
		let t41 = clt_r(t40, x23);
		if !any(&t41) { break; }
		x25 = x9.wrapping_add(x24);
		let t42 = iota(x25);
		let t43 = clt_r(t42, x23);
		let mut t44: R<2> = t43;
		if any(&t43) {
			let t45 = iota(0u32);
			let t46: R<2> = R(core::array::from_fn(|r| vmulq_u32(t45[r], vdupq_n_u32(168))));
			let t47: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t45[r], vdupq_n_u32(168))));
			let t48 = cat_w(lo(t46), lo(t47));
			let t49 = splat64((t39.as_ptr() as *const u8) as usize as u64) + t48;
			let t50 = cat_w(lo(t49), hi(t49));
			let t51 = i43b7322713bc14c5(l, lid0, t43, t50, t42);
			t44 = bsl_r(t43, t51, t44);
		}
		x26 = t44;
		let mut t52 = Z2;
		let t53 = !x26;
		{
			let t54 = splat(1u32);
			t52 = bsl_r(x26, t54, t52);
		}
		{
			t52 = bsl_r(t53, t0, t52);
		}
		let t55 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), t52, x9, x10, arg8);
		let t56 = iota(0u32);
		x27_0 = ld_u32((t55.as_ptr() as *const u8) as *const u8, t56, 8);
		x27_4 = ld_u32((t55.as_ptr() as *const u8).wrapping_add(4) as *const u8, t56, 8);
		{
			let t57 = ia4bb37e588b9217d(l, lid0, x26, x18);
			let t58 = i3f99d7c884144aec(l, lid0, x26, x15, x18);
			let t59 = splat(32u32);
			let t60 = t59 * t58;
			let t61 = t57 + t60;
			let t62 = x20 + x27_0;
			let t63 = splat(2u32);
			let t64 = t63 * t62;
			let t65 = t64 + t0;
			let t66 = splat(4u32);
			let t67 = t66 * t65;
			let t68 = t61 + t67;
			let t69: R<2> = lo(t68);
			let t70 = x15 + cat_w(t69, Z2);
			sta_u32(t70, x26, x13);
			let t71 = ia4bb37e588b9217d(l, lid0, x26, x18);
			let t72 = i3f99d7c884144aec(l, lid0, x26, x15, x18);
			let t73 = t59 * t72;
			let t74 = t71 + t73;
			let t75 = x20 + x27_0;
			let t76 = t63 * t75;
			let t77 = splat(1u32);
			let t78 = t76 + t77;
			let t79 = t66 * t78;
			let t80 = t74 + t79;
			let t81: R<2> = lo(t80);
			let t82 = x15 + cat_w(t81, Z2);
			sta_u32(t82, x26, t42);
		}
		x20 = x20 + x27_4;
		x24 = x24.wrapping_add(x10);
	}
}

/// `docs_module`.
pub(super) unsafe fn ic5c2c3e00dec9560(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = t0 * x1;
	let t2 = Z2;
	let t3 = t1 + t2;
	let t4 = t0 * t3;
	let t5 = splat(352u32);
	let t6 = t5 + t4;
	let t7: R<2> = lo(t6);
	let t8 = x0 + cat_w(t7, Z2);
	res = lda_u64(t8, live);
	return res;
}

/// `atom_is`.
pub(super) unsafe fn ic623adc03f82eaa0(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: *const u8) -> R<2> {
    let a0: u32 = (x2.wrapping_add(8usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u64 = 0;
	let mut x9: u32 = 0;
	let [mut x6, mut x7, mut x8] = [Z2; 3];
	let [mut x4, mut x5] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i7cfc61b6699ca9a1(l, lid0, live, x0, 88u32, 1u32);
	let t0 = eq64(x1, splat64(0u64));
	let mut t1 = Z4;
	let t2 = live & t0;
	let t3 = live & !t0;
	{
		let t4 = splat64(0u64);
		t1 = bsl_w(t2, t4, t1);
	}
	if any(&t3) {
		let t5 = x1 - splat64(1u64);
		let t6: R<4>;
		let t7 = bits(&t3);
		if t7.count_ones() <= 2 {
			let t8 = words4(t5);
			let mut t9 = [0u32; 16];
			let mut t10 = t7;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = splat64((t8[8 + j] as u64) << 32 | t8[j] as u64);
				let t12 = i3ef2e6037b3adfc2(l, lid0, splat(u32::MAX), x0, t11);
				t9[j] = vgetq_lane_u32::<0>(t12[0]);
				t9[8 + j] = vgetq_lane_u32::<0>(t12[2]);
			}
			t6 = regs4(t9);
		} else {
			t6 = i3ef2e6037b3adfc2(l, lid0, t3, x0, t5);
		}
		t1 = bsl_w(t3, t6, t1);
	}
	x4 = t1;
	x5 = i3ef2e6037b3adfc2(l, lid0, live, x0, x1);
	x6 = splat(a0);
	let mut t13 = live;
	loop {
		let t14 = i44c528bc40db4058(l, lid0, t13, x2, &mut x6, &mut x7);
		x8 = bsl_r(t13, t14, x8);
		let t15 = Z2;
		let t16 = cne_r(t14, t15);
		let t17 = splat(4294967295u32);
		let t18 = cne_r(x8, t17);
		let t19 = t16 & t18;
		t13 = t13 & t19;
		if !any(&t13) { break; }
		x9 = 0u32;
		let mut t20 = t13;
		loop {
			let t21 = splat(x9);
			let t22 = clt_r(t21, x8);
			t20 = t20 & t22;
			if !any(&t20) { break; }
			let t23 = ge64(x4, x5);
			let t24 = splat64(x3) + x4;
			let t25 = cat_w(t20, t20);
			let t26 = t24 & t25;
			let t27 = splat64(a1 as usize as u64) + t26;
			let t28 = lda_u8(t27, t20);
			let t29: R<2> = R(core::array::from_fn(|r| vshlq_u32(x7[r], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x9) & 31) as i32)))));
			let t30 = splat(255u32);
			let t31 = t29 & t30;
			let t32 = cne_r(t28, t31);
			let t33 = t23 | t32;
			let t34 = t20 & t33;
			{
				let t35 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t34, t35, res);
				live = live & !t34;
			}
			let t36 = t20 & live;
			let t37 = x9;
			x9 = x9.wrapping_add(1u32);
			let t38 = x4 + splat64(1u64);
			let t39 = x4;
			x4 = bsl_w(t36, t38, x4);
			t20 = t20 & live;
		}
		t13 = t13 & live;
	}
	if any(&live) {
		let t40 = Z2;
		let t41 = ceq_r(x8, t40);
		let t42 = eq64(x4, x5);
		let t43 = t41 & t42;
		res = bsl_r(live, t43, res);
		live = live & !live;
	}
	res
}

/// `clif_f16_ld`.
#[inline]
pub(super) unsafe fn ic65a01c882b55ec6(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>, x3: R<2>, x4: u32) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	res = ic854225e04112459(l, lid0, live, x0, x2, x3, x4);
	return res;
}

/// `sk_end_few`.
pub(super) unsafe fn ic6a70b2ea5d95cec(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: u64) {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let [mut x4, mut x5, mut x6] = [Z2; 3];
	let mut x3 = Z4;
	let mut live = k;
	if !any(&live) { return; }
	x3 = x1 & splat64((!4096i64.wrapping_sub(1i64)) as u64);
	let t0 = x0 + splat64(16u64);
	let t1 = lda_u64(t0, live);
	x4 = lo(t1);
	x5 = ica40f2af5d38ade3(l, lid0, live, x1);
	x6 = ica40f2af5d38ade3(l, lid0, live, x1);
	x7 = 0u32;
	loop {
		let t2 = splat(x7);
		let t3 = clt_r(t2, x4);
		let t4 = t3 & live;
		if !any(&t4) { break; }
		let t5 = x0 + splat64(1360u64);
		let t6 = t5 + splat64((x7 as u64).wrapping_mul(16u64));
		let t7 = t6 + splat64(0u64.wrapping_mul(8u64));
		let t8 = lda_u64(t7, live);
		let t9 = ge64s(t8, x3);
		let t10 = x5 & t9;
		let t11 = x0 + splat64(1360u64);
		let t12 = t11 + splat64((x7 as u64).wrapping_mul(16u64));
		let t13 = t12 + splat64(0u64.wrapping_mul(8u64));
		let t14 = lda_u64(t13, live);
		let t15 = t14 - x3;
		let t16 = lt64s(t15, splat64(4096i64 as u64));
		x5 = t10 & t16;
		let t17 = live & x6;
		let mut t18: R<2> = x6;
		if any(&t17) {
			let t19 = x0 + splat64(1360u64);
			let t20 = t19 + splat64((x7 as u64).wrapping_mul(16u64));
			let t21 = t20 + splat64(0u64.wrapping_mul(8u64));
			let t22 = lda_u64(t21, t17);
			let t23 = ica40f2af5d38ade3(l, lid0, t17, t22);
			t18 = bsl_r(t17, t23, t18);
		}
		x6 = t18;
		let t24 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	let t25 = x5 & live;
	if any(&t25) {
		x8 = 0u32;
		loop {
			if !(x8 < 4096u32) { break; }
			let t26 = x0 + splat64(2384u64);
			let t27 = t26 + splat64((x8 as u64).wrapping_mul(4u64));
			let t28 = Z2;
			sta_u32(t27, live, t28);
			let t29 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t30 = x0 + splat64(24u64);
		sta_u64(t30, live, x3);
		let t31 = x0 + splat64(32u64);
		let t32 = splat64(0u64);
		sta_u64(t31, live, t32);
		let t33 = x0 + splat64(40u64);
		sta_u64(t33, live, t32);
		x9 = 0u32;
		loop {
			let t34 = splat(x9);
			let t35 = clt_r(t34, x4);
			let t36 = t35 & live;
			if !any(&t36) { break; }
			let t37 = x0 + splat64(32u64);
			let t38 = lda_u64(t37, live);
			let t39 = x0 + splat64(1360u64);
			let t40 = t39 + splat64((x9 as u64).wrapping_mul(16u64));
			let t41 = t40 + splat64(1u64.wrapping_mul(8u64));
			let t42 = lda_u64(t41, live);
			let t43 = lt64s(splat64(0i64 as u64), t42);
			let mut t44 = Z2;
			let t45 = live & t43;
			let t46 = live & !t43;
			{
				let t47 = splat(1u32);
				t44 = bsl_r(t45, t47, t44);
			}
			{
				let t48 = Z2;
				t44 = bsl_r(t46, t48, t44);
			}
			let t49: R<2> = lo(t44);
			let t50 = t38 + cat_w(t49, Z2);
			sta_u64(t37, live, t50);
			let t51 = x0 + splat64(1360u64);
			let t52 = t51 + splat64((x9 as u64).wrapping_mul(16u64));
			let t53 = t52 + splat64(1u64.wrapping_mul(8u64));
			let t54 = lda_u64(t53, live);
			let t55: R<2> = lo(t54);
			let t56 = x0 + splat64(2384u64);
			let t57 = x0 + splat64(1360u64);
			let t58 = t57 + splat64((x9 as u64).wrapping_mul(16u64));
			let t59 = t58 + splat64(0u64.wrapping_mul(8u64));
			let t60 = lda_u64(t59, live);
			let t61 = t60 - x3;
			let t62: R<2> = lo(t61);
			let t63: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t62[r])));
			let t64: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t62[r])));
			let t65 = cat_w(t63, t64);
			let t66 = t56 + t65;
			sta_u32(t66, live, t55);
			let t67 = x0 + splat64(40u64);
			let t68 = lda_u64(t67, live);
			let t69 = x0 + splat64(1360u64);
			let t70 = t69 + splat64((x9 as u64).wrapping_mul(16u64));
			let t71 = t70 + splat64(1u64.wrapping_mul(8u64));
			let t72 = lda_u64(t71, live);
			let t73 = x0 + splat64(1360u64);
			let t74 = t73 + splat64((x9 as u64).wrapping_mul(16u64));
			let t75 = t74 + splat64(1u64.wrapping_mul(8u64));
			let t76 = lda_u64(t75, live);
			let t77 = t72 * t76;
			let t78 = t68 + t77;
			sta_u64(t67, live, t78);
			let t79 = x9;
			x9 = x9.wrapping_add(1u32);
		}
		let t80 = i65de056d35d1b65a(l, lid0, live, x0, x1, x2);
		let t81 = x0 + splat64(8u64);
		let t82 = splat64(1u64);
		sta_u64(t81, live, t82);
		let t83 = x0 + splat64(16u64);
		let t84 = splat64(18446744073709551615u64);
		sta_u64(t83, live, t84);
	} else {
		let t85 = x6 & live;
		if any(&t85) {
			i588d315592b8772c(l, lid0, live, x0);
			x10 = 0u32;
			loop {
				let t86 = splat(x10);
				let t87 = clt_r(t86, x4);
				let t88 = t87 & live;
				if !any(&t88) { break; }
				let t89 = x0 + splat64(1360u64);
				let t90 = t89 + splat64((x10 as u64).wrapping_mul(16u64));
				let t91 = t90 + splat64(0u64.wrapping_mul(8u64));
				let t92 = lda_u64(t91, live);
				let t93 = x0 + splat64(1360u64);
				let t94 = t93 + splat64((x10 as u64).wrapping_mul(16u64));
				let t95 = t94 + splat64(1u64.wrapping_mul(8u64));
				let t96 = lda_u64(t95, live);
				i255d4ad9ce79d6e5(l, lid0, live, x0, t92, t96);
				let t97 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			let t98 = i8079b74d2a6c14ac(l, lid0, live, x0, x1, x2);
		} else {
			iebaad2b65e66b48b(l, lid0, live, x0);
			x11 = 0u32;
			loop {
				let t99 = splat(x11);
				let t100 = clt_r(t99, x4);
				let t101 = t100 & live;
				if !any(&t101) { break; }
				let t102 = x0 + splat64(1360u64);
				let t103 = t102 + splat64((x11 as u64).wrapping_mul(16u64));
				let t104 = t103 + splat64(0u64.wrapping_mul(8u64));
				let t105 = lda_u64(t104, live);
				let t106 = x0 + splat64(1360u64);
				let t107 = t106 + splat64((x11 as u64).wrapping_mul(16u64));
				let t108 = t107 + splat64(1u64.wrapping_mul(8u64));
				let t109 = lda_u64(t108, live);
				ic309f8fa924bf7e3(l, lid0, live, x0, t105, t109);
				let t110 = x11;
				x11 = x11.wrapping_add(1u32);
			}
			let t111 = splat64(x2);
			ic309f8fa924bf7e3(l, lid0, live, x0, x1, t111);
			i55c2d1c8e6dd5500(l, lid0, live, x0);
		}
	}
}

/// `text_unicode`.
pub(super) unsafe fn ic6b45d82dc822698(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>) -> R<2> {
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z2; 7];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x2 = lda_u32(x1, live);
	let t0 = x0 + splat64(12u64);
	let t1 = lda_u32(t0, live);
	let t2 = clt_r(x2, t1);
	let t3 = addrs_w(x0, live);
	let t4 = ldj_u64(|j| (t3[j] as *const u8) as *const u8);
	let t5: R<2> = lo(x2);
	let t6 = t4 + cat_w(t5, Z2);
	let t7 = lda_u8(t6, live);
	let t8 = splat(123i32 as u32);
	let t9 = ceq_r(t7, t8);
	let t10 = t2 & t9;
	let t11 = live & t10;
	if any(&t11) {
		let t12 = splat(1u32);
		let t13 = x2 + t12;
		x3 = bsl_r(t11, t13, x3);
		x4 = bsl_r(t11, x3, x4);
		let mut t14 = t11;
		loop {
			let t15 = bits(&t14);
			if t15.count_ones() <= 2 {
				let mut t16 = t15;
				while t16 != 0 {
					let j = t16.trailing_zeros() as usize;
					t16 &= t16 - 1;
					let t17 = words4(x0);
					let t18 = words2(x4);
					let mut x4_j: u32 = t18[j];
					loop {
						let mut t19: bool = x4_j < ((((t17[8 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8).wrapping_add(12usize) as *const u32).read_unaligned();
						if t19 {
							t19 = ((((((t17[8 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8) as *const *const u8).read_unaligned().wrapping_add((x4_j as u64) as usize) as *const u8).read_unaligned() as i32) != 125i32;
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
			let t22 = x0 + splat64(12u64);
			let t23: [usize; 8] = core::array::from_fn(|j| t3[j].wrapping_add(12u64 as u64 as usize));
			let t24 = ldj_u32(|j| (t23[j] as *const u8) as *const u8);
			let t25 = clt_r(x4, t24);
			let t26 = ldj_u64(|j| (t3[j] as *const u8) as *const u8);
			let t27: R<2> = lo(x4);
			let t28 = t26 + cat_w(t27, Z2);
			let t29 = lda_u8(t28, t14);
			let t30 = splat(125i32 as u32);
			let t31 = cne_r(t29, t30);
			let t32 = t25 & t31;
			t14 = t14 & t32;
			if !any(&t14) { break; }
			let t33 = t14 & live;
			let t34 = x4;
			x4 = x4 - t33;
		}
		let t35 = x0 + splat64(12u64);
		let t36: [usize; 8] = core::array::from_fn(|j| t3[j].wrapping_add(12u64 as u64 as usize));
		let t37 = ldj_u32(|j| (t36[j] as *const u8) as *const u8);
		let t38 = clt_r(x4, t37);
		let mut t39 = Z2;
		let t40 = t11 & t38;
		let t41 = t11 & !t38;
		{
			let t42 = x4 + t12;
			t39 = bsl_r(t40, t42, t39);
		}
		{
			t39 = bsl_r(t41, x4, t39);
		}
		x5 = bsl_r(t11, t39, x5);
	}
	let t43 = live & !t10;
	if any(&t43) {
		x3 = bsl_r(t43, x2, x3);
		let t44 = ldj_u64(|j| (t3[j] as *const u8) as *const u8);
		let t45 = x0 + splat64(12u64);
		let t46: [usize; 8] = core::array::from_fn(|j| t3[j].wrapping_add(12u64 as u64 as usize));
		let t47 = ldj_u32(|j| (t46[j] as *const u8) as *const u8);
		let t48 = ia06205cb649db67e(l, lid0, t43, t44, x2, t47, 4u32);
		x5 = bsl_r(t43, t48, x5);
		x4 = bsl_r(t43, t48, x4);
		let t49 = splat(4294967295u32);
		let t50 = ceq_r(x4, t49);
		let t51 = t43 & t50;
		{
			res = bsl_r(t51, t49, res);
			live = live & !t51;
		}
	}
	if any(&live) {
		let t52 = ldj_u64(|j| (t3[j] as *const u8) as *const u8);
		x6 = i3e28a35b8784092f(l, lid0, live, t52, x3, x4);
		sta_u32(x1, live, x5);
		let t53 = splat(4294967295u32);
		let t54 = ceq_r(x6, t53);
		let t55 = live & t54;
		{
			res = bsl_r(t55, t53, res);
			live = live & !t55;
		}
		if any(&live) {
			let t56 = splat(55296u32);
			let t57 = cge_r(x6, t56);
			let t58 = splat(56320u32);
			let t59 = clt_r(x6, t58);
			let t60 = t57 & t59;
			let t61 = splat(1u32);
			let t62 = x5 + t61;
			let t63 = x0 + splat64(12u64);
			let t64: [usize; 8] = core::array::from_fn(|j| t3[j].wrapping_add(12u64 as u64 as usize));
			let t65 = ldj_u32(|j| (t64[j] as *const u8) as *const u8);
			let t66 = clt_r(t62, t65);
			let t67 = t60 & t66;
			let t68 = ldj_u64(|j| (t3[j] as *const u8) as *const u8);
			let t69: R<2> = lo(x5);
			let t70 = t68 + cat_w(t69, Z2);
			let t71 = lda_u8(t70, live);
			let t72 = splat(92i32 as u32);
			let t73 = ceq_r(t71, t72);
			let t74 = t67 & t73;
			let t75 = ldj_u64(|j| (t3[j] as *const u8) as *const u8);
			let t76 = x5 + t61;
			let t77: R<2> = lo(t76);
			let t78 = t75 + cat_w(t77, Z2);
			let t79 = lda_u8(t78, live);
			let t80 = splat(117i32 as u32);
			let t81 = ceq_r(t79, t80);
			let t82 = t74 & t81;
			let t83 = live & t82;
			if any(&t83) {
				let t84 = ldj_u64(|j| (t3[j] as *const u8) as *const u8);
				let t85 = splat(2u32);
				let t86 = x5 + t85;
				let t87 = x0 + splat64(12u64);
				let t88: [usize; 8] = core::array::from_fn(|j| t3[j].wrapping_add(12u64 as u64 as usize));
				let t89 = ldj_u32(|j| (t88[j] as *const u8) as *const u8);
				x7 = ia06205cb649db67e(l, lid0, t83, t84, t86, t89, 4u32);
				let t90 = ceq_r(x7, t53);
				let mut t91 = Z2;
				let t92 = t83 & t90;
				let t93 = t83 & !t90;
				{
					t91 = bsl_r(t92, t53, t91);
				}
				if any(&t93) {
					let t94 = ldj_u64(|j| (t3[j] as *const u8) as *const u8);
					let t95 = x5 + t85;
					let t96: R<2>;
					let t97 = bits(&t93);
					if t97.count_ones() <= 2 {
						let t98 = words4(t94);
						let t99 = words2(t95);
						let t100 = words2(x7);
						let mut t101 = [0u32; 8];
						let mut t102 = t97;
						while t102 != 0 {
							let j = t102.trailing_zeros() as usize;
							t102 &= t102 - 1;
							let t103 = splat64((((t98[8 + j] as u64) << 32 | t98[j] as u64) as usize as *const u8) as usize as u64);
							let t104 = splat(t99[j]);
							let t105 = splat(t100[j]);
							let t106 = i3e28a35b8784092f(l, lid0, splat(u32::MAX), t103, t104, t105);
							t101[j] = vgetq_lane_u32::<0>(t106[0]);
						}
						t96 = regs2(t101);
					} else {
						t96 = i3e28a35b8784092f(l, lid0, t93, t94, t95, x7);
					}
					t91 = bsl_r(t93, t96, t91);
				}
				x8 = t91;
				let t107 = cge_r(x8, t58);
				let t108 = splat(57344u32);
				let t109 = clt_r(x8, t108);
				let t110 = t107 & t109;
				let t111 = t83 & t110;
				if any(&t111) {
					sta_u32(x1, t111, x7);
					let t112 = x6 - t56;
					let t113: R<2> = R(core::array::from_fn(|r| vshlq_u32(t112[r], vdupq_n_s32((10u32 & 31) as i32))));
					let t114 = splat(65536u32);
					let t115 = t114 + t113;
					let t116 = x8 - t58;
					let t117 = t115 + t116;
					res = bsl_r(t111, t117, res);
					live = live & !t111;
				}
			}
			if any(&live) {
				let t118 = i39de85c81bc55f60(l, lid0, live, x6);
				let mut t119 = Z2;
				let t120 = live & t118;
				let t121 = live & !t118;
				{
					t119 = bsl_r(t120, x6, t119);
				}
				{
					t119 = bsl_r(t121, t53, t119);
				}
				res = bsl_r(live, t119, res);
				live = live & !live;
			}
		}
	}
	res
}

