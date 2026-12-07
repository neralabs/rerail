//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `layer_of`.
pub(super) unsafe fn i4560adcb0cc2c4fa(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> [[u8; 80]; 8] {
	let mut x3 = [[0u8; 80]; 8];
	let mut x2: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: [[u8; 80]; 8] = [[0u8; 80]; 8];
	if !any(&live) { return res; }
	x2 = if760e5411abc21d8(l, lid0, live, x0, x1);
	let t0 = id5db5c6602de181a(l, lid0, live, x0);
	let t1 = splat64(t0 as usize as u64);
	let t2 = iota(0u32);
	let t3 = words2(t2);
	stj_u64(live, t1, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize) as *mut u8).add(t3[j] as usize * 80));
	let t4 = idd17666eae9f8eed(l, lid0, live, x2);
	if t4 {
		let t5 = splat(if 1i32 != 0 { 1 } else { 0 });
		let t6 = words2(t2);
		stj_u8(live, t5, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(64u64 as usize) as *mut u8).add(t6[j] as usize * 80));
		let t7 = splat64(x2 as usize as u64);
		let t8 = words2(t2);
		stj_u64(live, t7, |j| ((x3.as_mut_ptr() as *const u8) as *mut u8).add(t8[j] as usize * 80));
		let t9 = splat64(x2 as usize as u64);
		let t10 = words2(t2);
		stj_u64(live, t9, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t10[j] as usize * 80));
		let t11 = splat64(x2 as usize as u64);
		let t12 = words2(t2);
		stj_u64(live, t11, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t12[j] as usize * 80));
		let t13 = ia1d39e564367d042(l, lid0, live, x2);
		let t14 = splat(t13);
		let t15 = words2(t2);
		stj_u32(live, t14, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *mut u8).add(t15[j] as usize * 80));
		let t16 = ix_on(live, t2);
		let t17 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t16, 80);
		let t18 = splat64(x0 as usize as u64);
		let t19 = ic22eaedf5ac4dfc6(l, lid0, live, t18, t17);
		let t20 = words2(t2);
		stj_u32(live, t19, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *mut u8).add(t20[j] as usize * 80));
		let t21 = ix_on(live, t2);
		let t22 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t21, 80);
		let t23 = ib982d6185cf64269(l, lid0, live, x2);
		let t24 = splat(t23);
		let t25 = t22 + t24;
		let t26 = words2(t2);
		stj_u32(live, t25, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *mut u8).add(t26[j] as usize * 80));
		let t27 = splat((x2.wrapping_add(344usize) as *const u32).read_unaligned());
		let t28 = words2(t2);
		stj_u32(live, t27, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as *mut u8).add(t28[j] as usize * 80));
		let t29 = splat((x2.wrapping_add(348usize) as *const u32).read_unaligned());
		let t30 = words2(t2);
		stj_u32(live, t29, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(60u64 as usize) as *mut u8).add(t30[j] as usize * 80));
		let t31 = splat64(x2.wrapping_add(344usize).wrapping_add(48usize) as usize as u64);
		let t32 = words2(t2);
		stj_u64(live, t31, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t32[j] as usize * 80));
		let t33 = splat64(0u64);
		let t34 = words2(t2);
		stj_u64(live, t33, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t34[j] as usize * 80));
		let t35 = Z2;
		let t36 = words2(t2);
		stj_u32(live, t35, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t36[j] as usize * 80));
		for j in 0..8 { { res[j] = (((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
		return res;
	}
	let t37 = splat(if 0i32 != 0 { 1 } else { 0 });
	let t38 = words2(t2);
	stj_u8(live, t37, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(64u64 as usize) as *mut u8).add(t38[j] as usize * 80));
	let t39 = splat64(x2.wrapping_add((x2.wrapping_add(336usize) as *const u64).read_unaligned() as usize) as usize as u64);
	let t40 = words2(t2);
	stj_u64(live, t39, |j| ((x3.as_mut_ptr() as *const u8) as *mut u8).add(t40[j] as usize * 80));
	let t41 = splat64(x2.wrapping_add((x2.wrapping_add(344usize) as *const u64).read_unaligned() as usize) as usize as u64);
	let t42 = words2(t2);
	stj_u64(live, t41, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t42[j] as usize * 80));
	let t43 = splat64(x2.wrapping_add((x2.wrapping_add(352usize) as *const u64).read_unaligned() as usize) as usize as u64);
	let t44 = words2(t2);
	stj_u64(live, t43, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t44[j] as usize * 80));
	let t45 = ix_on(live, t2);
	let t46 = ld_u64((x3.as_mut_ptr() as *const u8) as *const u8, t45, 80);
	let t47 = ied1a1717c6a5b3c8(l, lid0, live, t46);
	let t48 = words2(t2);
	stj_u32(live, t47, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *mut u8).add(t48[j] as usize * 80));
	let t49 = splat((x2.wrapping_add(444usize) as *const u32).read_unaligned());
	let t50 = words2(t2);
	stj_u32(live, t49, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t50[j] as usize * 80));
	let t51 = ix_on(live, t2);
	let t52 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t51, 80);
	let t53 = Z2;
	let t54 = cne_r(t52, t53);
	let t55 = splat(if (x2.wrapping_add(392usize) as *const u64).read_unaligned() != 0u64 { u32::MAX } else { 0 });
	let t56 = t54 & t55;
	let mut t57 = Z4;
	let t58 = live & t56;
	let t59 = live & !t56;
	{
		let t60 = splat64(x2.wrapping_add((x2.wrapping_add(392usize) as *const u64).read_unaligned() as usize) as usize as u64);
		t57 = bsl_w(t58, t60, t57);
	}
	{
		let t61 = splat64(0u64);
		t57 = bsl_w(t59, t61, t57);
	}
	let t62 = words2(t2);
	stj_u64(live, t57, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t62[j] as usize * 80));
	let t63 = i6660b36bab760404(l, lid0, live, x2);
	let t64 = splat(t63);
	let t65 = words2(t2);
	stj_u32(live, t64, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *mut u8).add(t65[j] as usize * 80));
	let t66 = ix_on(live, t2);
	let t67 = ld_u64((x3.as_mut_ptr() as *const u8) as *const u8, t66, 80);
	let t68 = t67 + splat64(4u64);
	let t69 = lda_u32(t68, live);
	let t70 = splat(64u32);
	let t71 = t69 & t70;
	let t72 = cne_r(t71, t53);
	let mut t73 = Z2;
	let t74 = live & t72;
	let t75 = live & !t72;
	if any(&t74) {
		let t76 = ix_on(t74, t2);
		let t77 = ld_u64((x3.as_mut_ptr() as *const u8) as *const u8, t76, 80);
		let t78 = t77 + splat64(208u64);
		let t79 = lda_u32(t78, t74);
		t73 = bsl_r(t74, t79, t73);
	}
	{
		let t80 = splat(4294967295u32);
		t73 = bsl_r(t75, t80, t73);
	}
	let t81 = words2(t2);
	stj_u32(live, t73, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *mut u8).add(t81[j] as usize * 80));
	let t82 = splat((x2.wrapping_add(432usize) as *const u32).read_unaligned());
	let t83 = words2(t2);
	stj_u32(live, t82, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as *mut u8).add(t83[j] as usize * 80));
	let t84 = splat((x2.wrapping_add(436usize) as *const u32).read_unaligned());
	let t85 = words2(t2);
	stj_u32(live, t84, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(60u64 as usize) as *mut u8).add(t85[j] as usize * 80));
	let t86 = splat64(x2.wrapping_add(432usize).wrapping_add(48usize) as usize as u64);
	let t87 = words2(t2);
	stj_u64(live, t86, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t87[j] as usize * 80));
	for j in 0..8 { { res[j] = (((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
	return res;
}

/// `consolidate_seal_items_n`.
#[inline]
pub(super) unsafe fn i45687c8a530cd5f2(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `po_drawn`.
pub(super) unsafe fn i45a3b1fa6d0b1a77(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: u64, x3: R<2>) {
	let mut x5: u32 = 0;
	let [mut x7, mut x8] = [Z2; 2];
	let [mut x4, mut x6] = [Z4; 2];
	let mut live = k;
	if !any(&live) { return; }
	ie8d03947708eac90(l, lid0, live, x0, x1);
	let t0: R<2> = lo(x3);
	let t1 = cat_w(t0, Z2) * splat64(11400714819323198485u64);
	x4 = splat64(x2) ^ t1;
	x5 = 63u32;
	loop {
		if !(x5 >= 1u32) { break; }
		x4 = x4 + splat64(11400714819323198485u64);
		x6 = x4;
		let t2 = shr64(x6, 30u64 as u32);
		let t3 = x6 ^ t2;
		x6 = t3 * splat64(13787848793156543929u64);
		let t4 = shr64(x6, 27u64 as u32);
		let t5 = x6 ^ t4;
		x6 = t5 * splat64(10723151780598845931u64);
		let t6 = shr64(x6, 31u64 as u32);
		x6 = x6 ^ t6;
		let t7: u64 = x5.wrapping_add(1u32) as u64;
		let t8 = splat(t7 as u32);
		let t9 = splat((t7 >> 32) as u32);
		let (mut t10xl, mut t10xh, mut t10yl, mut t10yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
		vst1q_u32(t10xl.as_mut_ptr().add(0), x6[0]); vst1q_u32(t10xh.as_mut_ptr().add(0), x6[2]); vst1q_u32(t10yl.as_mut_ptr().add(0), t8[0]); vst1q_u32(t10yh.as_mut_ptr().add(0), t9[0]);
		vst1q_u32(t10xl.as_mut_ptr().add(4), x6[1]); vst1q_u32(t10xh.as_mut_ptr().add(4), x6[3]); vst1q_u32(t10yl.as_mut_ptr().add(4), t8[1]); vst1q_u32(t10yh.as_mut_ptr().add(4), t9[1]);
		for j in 0..8 { let q = (((t10xh[j] as u64) << 32 | t10xl[j] as u64) as u64).checked_rem(((t10yh[j] as u64) << 32 | t10yl[j] as u64) as u64).unwrap_or(0) as u64; t10xl[j] = q as u32; t10xh[j] = (q >> 32) as u32; }
		let t11: R<2> = R([vld1q_u32(t10xl.as_ptr().add(0)), vld1q_u32(t10xl.as_ptr().add(4))]);
		let t12: R<2> = R([vld1q_u32(t10xh.as_ptr().add(0)), vld1q_u32(t10xh.as_ptr().add(4))]);
		let t13 = cat_w(t11, t12);
		x7 = lo(t13);
		let t14 = splat(24u32);
		let t15 = x1 + t14;
		let t16 = splat(x5);
		let t17 = t15 + t16;
		let t18 = ix_on(live, t17);
		x8 = ld_u8(x0 as *const u8, t18, 1);
		let t19 = x1 + t14;
		let t20 = t19 + x7;
		let t21 = ix_on(live, t20);
		let t22 = ld_u8(x0 as *const u8, t21, 1);
		let t23 = x1 + t14;
		let t24 = splat(x5);
		let t25 = t23 + t24;
		let t26 = words2(t25);
		stj_u8(live, t22, |j| (x0 as *mut u8).add(t26[j] as usize * 1));
		let t27 = x1 + t14;
		let t28 = t27 + x7;
		let t29 = words2(t28);
		stj_u8(live, x8, |j| (x0 as *mut u8).add(t29[j] as usize * 1));
		let t30 = x5;
		x5 = x5.wrapping_sub(1u32);
	}
}

/// `ukl_ctz64`.
#[inline]
pub(super) unsafe fn i45d40a537f1db57c(l: &Launch, lid0: u32, k: R<2>, x0: u64) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0: u32;
	if ((x0) == (0u64)) {
		t0 = 64u32;
	} else {
		t0 = 63u32.wrapping_sub((((x0 & 0u64.wrapping_sub(x0)) as u64).leading_zeros() as u64) as u32);
	}
	res = t0;
	return res;
}

/// `consolidate_encplan_items_n`.
pub(super) unsafe fn i45e4d7c979133a5b(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_100: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = idd32b09375fe1f49(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
	let t5 = i7f6576c8cc8f6078(l, lid0, live, t3, t0.as_ptr(), t4);
	x9_100 = (t5.as_ptr().wrapping_add(100) as *const u32).read_unaligned();
	let t6 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t7: u32;
	if t6 {
		t7 = 0u32;
	} else {
		let t8: u32;
		if ((x9_100) != (0u32)) {
			t8 = 1u32;
		} else {
			t8 = 0u32;
		}
		t7 = t8;
	}
	res = t7;
	return res;
}

/// `delta_runs_shape_like`.
pub(super) unsafe fn i45fa684c90fd0cc6(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8) {
	let mut x2: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x2 = 0u32;
	loop {
		if !(x2 < 128u32.checked_div(4u32).unwrap_or(0)) { break; }
		(x0.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x2)) as u64) as usize) as *mut u32).write_unaligned((x1.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x2)) as u64) as usize) as *const u32).read_unaligned());
		let t0 = x2;
		x2 = x2.wrapping_add(1u32);
	}
}

/// `merge_enckeys_inner`.
pub(super) unsafe fn i462e3fd0c304feb9(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		i21528b6fcb88ea16(l, lid0, live, t20.as_ptr() as *const u8, 0u32, x10);
	}
}

/// `wave_head_window_inner`.
pub(super) unsafe fn i4662620b0e12edc3(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x22: [R<2>; 6] = [Z2; 6];
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: *const u8 = core::ptr::null();
	let mut x14: *const u8 = core::ptr::null();
	let mut x15: *const u8 = core::ptr::null();
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x37: u64 = 0;
	let [mut x23, mut x24, mut x25, mut x26, mut x34, mut x35, mut x36, mut x38, mut x39, mut x42, mut x44, mut x45] = [Z2; 12];
	let [mut x27, mut x28, mut x29, mut x30, mut x31, mut x32, mut x33, mut x40, mut x41, mut x43, mut x46, mut x47] = [Z4; 12];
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
		x12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x14 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x15 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x16 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x17 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(17u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x18 = (arg2 as *const u32).read_unaligned();
		x19 = (arg2.wrapping_add(12usize) as *const u32).read_unaligned();
		x20 = (arg2.wrapping_add(8usize) as *const u32).read_unaligned();
		let t11 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = ibd9704073a446717(l, lid0, live, arg1, t11, t12, 5u32, x19, 2u32, t13);
		let t15 = t14.as_ptr();
		x23 = i5e043f8d6f2f04be(l, lid0, live, arg0, x11, x12, x13, x14, t15, x15, x16, t0, x18, x19, &mut x22);
		let t16 = splat(4294967295u32);
		let t17 = ceq_r(x23, t16);
		let t18 = live & t17;
		{
			live = live & !t18;
		}
		if any(&live) {
			x24 = x22[1];
			x25 = x22[0];
			x26 = i5b5f1786a106057f(l, lid0, live, x16, x23);
			let t19 = i5b5f1786a106057f(l, lid0, live, x16, x23);
			let t20 = splat(1u32);
			let t21 = x24 + t20;
			let t22 = splat(8u32);
			let t23 = t22 * t21;
			let t24 = t19 + t23;
			let t25 = ix_on(live, t24);
			x27 = ld_u64(x16 as *const u8, t25, 1);
			let t26: R<2> = lo(x27);
			let t27 = i31d303d93b7d97e8(l, lid0, live, x16, x23, 1u32);
			let t28 = ix_on(live, t27);
			let t29 = ld_u32(x16 as *const u8, t28, 1);
			let t30 = sx64(t29);
			let t31: R<2> = lo(t26);
			x28 = cat_w(t31, Z2) + t30;
			let t32 = shr64(x27, 32u64 as u32);
			let t33: R<2> = lo(t32);
			let t34 = i31d303d93b7d97e8(l, lid0, live, x16, x23, 2u32);
			let t35 = ix_on(live, t34);
			let t36 = ld_u32(x16 as *const u8, t35, 1);
			let t37 = sx64(t36);
			let t38: R<2> = lo(t33);
			x29 = cat_w(t38, Z2) + t37;
			let t39 = i5b5f1786a106057f(l, lid0, live, x16, x23);
			let t40 = splat(5u32);
			let t41 = x24 + t40;
			let t42 = t22 * t41;
			let t43 = t39 + t42;
			let t44 = ix_on(live, t43);
			let t45 = ld_u64(x16 as *const u8, t44, 1);
			let t46: R<2> = lo(t45);
			x30 = cat_w(lo(t46), Z2);
			let t47 = i5b5f1786a106057f(l, lid0, live, x16, x23);
			let t48 = splat(2u32);
			let t49 = x24 + t48;
			let t50 = t22 * t49;
			let t51 = t47 + t50;
			let t52 = ix_on(live, t51);
			x31 = ld_u64(x16 as *const u8, t52, 1);
			let t53 = splat64(0i64 as u64);
			x33 = t53;
			let t54 = i31d303d93b7d97e8(l, lid0, live, x16, x23, 3u32);
			let t55 = ix_on(live, t54);
			let t56 = ld_u32(x16 as *const u8, t55, 1);
			x34 = i5544309823fde919(l, lid0, live, x16, t56, x24, x25);
			let t57 = Z2;
			x35 = t57;
			let t58 = i31d303d93b7d97e8(l, lid0, live, x16, x23, 3u32);
			let t59 = words2(t58);
			stj_u32(live, x34, |j| (x16 as *mut u8).add(t59[j] as usize * 1));
			let t60 = i6a166fea354a0ab7(l, lid0, live, x20);
			if !(t60) {
				x32 = x28;
				x33 = i68dc6404d0003d94(l, lid0, live, x16, x34, x24);
			} else {
				x36 = idcfd39f9d63f5e45(l, lid0, live, x17, x16, x26, x22[2], x24);
				let t61 = cne_r(x36, t16);
				let t62 = splat(if x20 == 5u32 { u32::MAX } else { 0 });
				let t63 = t61 & t62;
				let t64 = live & t63;
				if any(&t64) {
					let t65: R<2> = lo(x31);
					i6117ef3f77b5edc8(l, lid0, t64, x17, x36, t65);
				}
				let t66 = ceq_r(x36, t16);
				let t67 = live & t66;
				if any(&t67) {
					let t68: R<2> = lo(x31);
					let t69 = i6894f63751cb6378(l, lid0, t67, x17, x16, x26, x22[2], x24, t68);
					x36 = bsl_r(t67, t69, x36);
				}
				let t70 = i73a7a1d54d197ea5(l, lid0, live, x17, x36, x25);
				let t71 = x36 + t22;
				let t72 = i100028daf032426a(l, lid0, live, x17, 0u32);
				let t73 = splat(8u32.wrapping_mul(t72));
				let t74 = t71 + t73;
				let t75 = splat(20u32);
				let t76 = t74 + t75;
				let t77 = ix_on(live, t76);
				x38 = ld_u32(x17 as *const u8, t77, 1);
				x32 = x28 - x30;
				let t78: R<2> = lo(x38);
				let t79 = cat_w(t78, Z2) - x32;
				let t80 = lt64s(x32, t79);
				let t81 = live & t80;
				if any(&t81) {
					let t82 = i01a7690358b827be(l, lid0, t81, x17, x16, x26, x36, x25, x22[2], x24);
					x38 = bsl_r(t81, t82, x38);
				}
				x39 = x34;
				let mut t83 = live;
				loop {
					let t84 = cne_r(x39, t57);
					t83 = t83 & t84;
					if !any(&t83) { break; }
					let t85: R<4>;
					let t86 = bits(&t83);
					if t86.count_ones() <= 2 {
						let t87 = words2(x39);
						let t88 = words2(x24);
						let mut t89 = [0u32; 16];
						let mut t90 = t86;
						while t90 != 0 {
							let j = t90.trailing_zeros() as usize;
							t90 &= t90 - 1;
							let t91 = i323320aff45667e8(l, lid0, x16, t87[j], t88[j]);
							let t92: u64 = t91 as u64;
							t89[j] = t92 as u32;
							t89[8 + j] = (t92 >> 32) as u32;
						}
						t85 = regs4(t89);
					} else {
						t85 = i68dc6404d0003d94(l, lid0, t83, x16, x39, x24);
					}
					x40 = t85;
					let t93 = x39 - t20;
					let t94 = splat(4u32);
					let t95 = t94 * t93;
					let t96 = t95 + t48;
					let t97 = t94 * t96;
					let t98 = splat(384u32);
					let t99 = t98 + t97;
					let t100 = ix_on(t83, t99);
					let t101 = ld_u32(x16 as *const u8, t100, 1);
					let t102 = x39 - t20;
					let t103 = t94 * t102;
					let t104 = t103 + t20;
					let t105 = t94 * t104;
					let t106 = t98 + t105;
					let t107 = ix_on(t83, t106);
					let t108 = ld_u32(x16 as *const u8, t107, 1);
					let t109 = sx64(t108);
					let t110: R<2> = lo(t101);
					x41 = cat_w(t110, Z2) + t109;
					let t111: R<2>;
					let t112 = bits(&t83);
					if t112.count_ones() <= 2 {
						let t113 = words2(x39);
						let t114 = words2(x24);
						let mut t115 = [0u32; 8];
						let mut t116 = t112;
						while t116 != 0 {
							let j = t116.trailing_zeros() as usize;
							t116 &= t116 - 1;
							let t117 = i7332e7bc956a35f8(l, lid0, x16, t113[j], t114[j]);
							t115[j] = t117;
						}
						t111 = regs2(t115);
					} else {
						t111 = ie7cf34ec46e1595b(l, lid0, t83, x16, x39, x24);
					}
					x39 = t111;
					x42 = lt64s(x32, x31);
					let t118 = !x42;
					let t119 = t83 & t118;
					if any(&t119) {
						x43 = t53;
						let t120 = x22[2];
						let t121 = 0i32 != 0;
						let t122 = i84a494c415678a6c(l, lid0, t119, x17, x16, x26, x36, x25, t120, x24, t121, &mut x38, &mut x43);
						let t123: R<2>;
						let t124 = bits(&t119);
						if t124.count_ones() <= 2 {
							let t125 = words2(x25);
							let t126 = words4(x40);
							let t127 = words4(x43);
							let mut t128 = [0u32; 8];
							let mut t129 = t124;
							while t129 != 0 {
								let j = t129.trailing_zeros() as usize;
								t129 &= t129 - 1;
								let t130 = i088676441a878bd2(l, lid0, splat(u32::MAX), t125[j], ((t126[8 + j] as u64) << 32 | t126[j] as u64) as i64, ((t127[8 + j] as u64) << 32 | t127[j] as u64) as i64);
								t128[j] = if t130 { u32::MAX } else { 0 };
							}
							t123 = regs2(t128);
						} else {
							t123 = i1a17f54535bbaa2f(l, lid0, t119, x25, x40, x43);
						}
						x42 = bsl_r(t119, t123, x42);
						let t131 = t119 & x42;
						if any(&t131) {
							let t132: R<2>;
							let t133 = bits(&t131);
							if t133.count_ones() <= 2 {
								let t134 = words2(x26);
								let t135 = words2(x22[2]);
								let t136 = words2(x24);
								let t137 = words4(x43);
								let mut t138 = [0u32; 8];
								let mut t139 = t133;
								while t139 != 0 {
									let j = t139.trailing_zeros() as usize;
									t139 &= t139 - 1;
									let t140 = i0e4acd4eb67f5bae(l, lid0, x17, x16, t134[j], t135[j], t136[j], ((t137[8 + j] as u64) << 32 | t137[j] as u64) as i64);
									t138[j] = vgetq_lane_u32::<0>(t140[0]);
								}
								t132 = regs2(t138);
							} else {
								let t141 = splat64(x17 as usize as u64);
								t132 = i2b96268a25a3f049(l, lid0, t131, t141, x16, x26, x22[2], x24, x43);
							}
							x44 = t132;
							let t142 = x44 + t22;
							let t143: R<2>;
							let t144 = bits(&t131);
							if t144.count_ones() <= 2 {
								let mut t145 = [0u32; 8];
								let mut t146 = t144;
								while t146 != 0 {
									let j = t146.trailing_zeros() as usize;
									t146 &= t146 - 1;
									let t147 = i100028daf032426a(l, lid0, splat(u32::MAX), x17, 0u32);
									t145[j] = t147;
								}
								t143 = regs2(t145);
							} else {
								let t148 = i100028daf032426a(l, lid0, t131, x17, 0u32);
								t143 = splat(t148);
							}
							let t149 = t143 + t20;
							let t150 = t22 * t149;
							let t151 = t142 + t150;
							let t152 = ix_on(t131, t151);
							let t153 = ld_u32(x17 as *const u8, t152, 1);
							let t154: R<2> = lo(t153);
							let t155 = x29 + cat_w(t154, Z2);
							x29 = bsl_w(t131, t155, x29);
							if6d6d581bbf1a8ec(l, lid0, t131, x17, x44);
							let t156: R<2>;
							let t157 = bits(&t131);
							if t157.count_ones() <= 2 {
								let t158 = words2(x38);
								let mut t159 = [0u32; 8];
								let mut t160 = t157;
								while t160 != 0 {
									let j = t160.trailing_zeros() as usize;
									t160 &= t160 - 1;
									let t161: *const u8 = ((t70.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8));
									let t162 = if78b619232f3eb56(l, lid0, x17, t161, t158[j]);
									t159[j] = t162;
								}
								t156 = regs2(t159);
							} else {
								t156 = id3c7a03b4d4750bd(l, lid0, t131, x17, t70.as_ptr() as *const u8, 0u32, x38);
							}
							x38 = bsl_r(t131, t156, x38);
							let t163 = x32 - splat64(1i64 as u64);
							let t164 = x32;
							x32 = bsl_w(t131, t163, x32);
						}
					}
					let t165: R<2>;
					let t166 = bits(&t83);
					if t166.count_ones() <= 2 {
						let t167 = words2(x26);
						let t168 = words2(x22[2]);
						let t169 = words2(x24);
						let t170 = words4(x40);
						let mut t171 = [0u32; 8];
						let mut t172 = t166;
						while t172 != 0 {
							let j = t172.trailing_zeros() as usize;
							t172 &= t172 - 1;
							let t173 = i0e4acd4eb67f5bae(l, lid0, x17, x16, t167[j], t168[j], t169[j], ((t170[8 + j] as u64) << 32 | t170[j] as u64) as i64);
							t171[j] = vgetq_lane_u32::<0>(t173[0]);
						}
						t165 = regs2(t171);
					} else {
						let t174 = splat64(x17 as usize as u64);
						t165 = i2b96268a25a3f049(l, lid0, t83, t174, x16, x26, x22[2], x24, x40);
					}
					x45 = t165;
					let t175 = cne_r(x45, t16);
					let t176 = x42 & t175;
					let t177 = t83 & t176;
					{
						let t178: R<2> = lo(x41);
						let t179 = x45 + t22;
						let t180: R<2>;
						let t181 = bits(&t177);
						if t181.count_ones() <= 2 {
							let mut t182 = [0u32; 8];
							let mut t183 = t181;
							while t183 != 0 {
								let j = t183.trailing_zeros() as usize;
								t183 &= t183 - 1;
								let t184 = i100028daf032426a(l, lid0, splat(u32::MAX), x17, 0u32);
								t182[j] = t184;
							}
							t180 = regs2(t182);
						} else {
							let t185 = i100028daf032426a(l, lid0, t177, x17, 0u32);
							t180 = splat(t185);
						}
						let t186 = t180 + t20;
						let t187 = t22 * t186;
						let t188 = t179 + t187;
						let t189 = words2(t188);
						stj_u32(t177, t178, |j| (x17 as *mut u8).add(t189[j] as usize * 1));
					}
					let t190 = t83 & !t176;
					if any(&t190) {
						let t191 = t190 & x42;
						if any(&t191) {
							let t192: R<2>;
							let t193 = bits(&t191);
							if t193.count_ones() <= 2 {
								let t194 = words2(x38);
								let t195 = words4(x40);
								let mut t196 = [0u32; 8];
								let mut t197 = t193;
								while t197 != 0 {
									let j = t197.trailing_zeros() as usize;
									t197 &= t197 - 1;
									let t198: *const u8 = ((t70.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8));
									let t199 = i2f1932a4ca4a43a2(l, lid0, splat(u32::MAX), x17, t198, t194[j], ((t195[8 + j] as u64) << 32 | t195[j] as u64) as i64);
									t196[j] = t199;
								}
								t192 = regs2(t196);
							} else {
								t192 = i80065aea870f67a3(l, lid0, t191, x17, t70.as_ptr() as *const u8, 0u32, x38, x40);
							}
							x38 = bsl_r(t191, t192, x38);
							let t200: R<2> = lo(x41);
							i3cb5c22d1b40162e(l, lid0, t191, x17, x16, x26, x22[2], x24, x40, t200);
						}
						let t201 = t190 & !x42;
						{
							let t202 = x29 + x41;
							x29 = bsl_w(t201, t202, x29);
						}
					}
					let t203 = t83 & x42;
					{
						let t204 = x32 + splat64(1i64 as u64);
						let t205 = x32;
						x32 = bsl_w(t203, t204, x32);
					}
					let t206 = t83 & live;
				}
				let t207 = x36 + t22;
				let t208 = i100028daf032426a(l, lid0, live, x17, 0u32);
				let t209 = splat(8u32.wrapping_mul(t208));
				let t210 = t207 + t209;
				let t211 = t210 + t75;
				let t212 = words2(t211);
				stj_u32(live, x38, |j| (x17 as *mut u8).add(t212[j] as usize * 1));
				let t213 = eq64(x32, splat64(0i64 as u64));
				let t214 = live & t213;
				if any(&t214) {
					let t215 = eq64(x29, splat64(0i64 as u64));
					let mut t216 = Z2;
					let t217 = t214 & t215;
					let t218 = t214 & !t215;
					{
						t216 = bsl_r(t217, t20, t216);
					}
					{
						t216 = bsl_r(t218, t48, t216);
					}
					x35 = bsl_r(t214, t216, x35);
					i7aac297684e2c5be(l, lid0, t214, x17, x16, x26, x36, x25, x22[2], x24);
					let t219 = ceq_r(x35, t20);
					let t220 = t214 & t219;
					if any(&t220) {
						ic67af58c2a92bd6c(l, lid0, t220, x17, x36);
					}
					let t221 = t214 & !t219;
					{
						let t222 = x36 + t22;
						let t223: R<2>;
						let t224 = bits(&t221);
						if t224.count_ones() <= 2 {
							let mut t225 = [0u32; 8];
							let mut t226 = t224;
							while t226 != 0 {
								let j = t226.trailing_zeros() as usize;
								t226 &= t226 - 1;
								let t227 = i100028daf032426a(l, lid0, splat(u32::MAX), x17, 0u32);
								t225[j] = t227;
							}
							t223 = regs2(t225);
						} else {
							let t228 = i100028daf032426a(l, lid0, t221, x17, 0u32);
							t223 = splat(t228);
						}
						let t229 = t22 * t223;
						let t230 = t222 + t229;
						let t231 = t230 + t57;
						let t232 = words2(t231);
						stj_u32(t221, t57, |j| (x17 as *mut u8).add(t232[j] as usize * 1));
						let t233: R<2> = lo(x29);
						let t234 = x36 + t22;
						let t235: R<2>;
						let t236 = bits(&t221);
						if t236.count_ones() <= 2 {
							let mut t237 = [0u32; 8];
							let mut t238 = t236;
							while t238 != 0 {
								let j = t238.trailing_zeros() as usize;
								t238 &= t238 - 1;
								let t239 = i100028daf032426a(l, lid0, splat(u32::MAX), x17, 0u32);
								t237[j] = t239;
							}
							t235 = regs2(t237);
						} else {
							let t240 = i100028daf032426a(l, lid0, t221, x17, 0u32);
							t235 = splat(t240);
						}
						let t241 = t22 * t235;
						let t242 = t234 + t241;
						let t243 = splat(4u32);
						let t244 = t242 + t243;
						let t245 = words2(t244);
						stj_u32(t221, t233, |j| (x17 as *mut u8).add(t245[j] as usize * 1));
					}
				}
				let t246 = live & !t213;
				if any(&t246) {
					x46 = t53;
					x47 = t53;
					let t247 = x22[2];
					let t248 = 1i32 != 0;
					let t249 = i84a494c415678a6c(l, lid0, t246, x17, x16, x26, x36, x25, t247, x24, t248, &mut x38, &mut x46);
					let t250 = x22[2];
					let t251 = 0i32 != 0;
					let t252 = i84a494c415678a6c(l, lid0, t246, x17, x16, x26, x36, x25, t250, x24, t251, &mut x38, &mut x47);
					x33 = bsl_w(t246, x46, x33);
					let t253 = x36 + t22;
					let t254: R<2>;
					let t255 = bits(&t246);
					if t255.count_ones() <= 2 {
						let mut t256 = [0u32; 8];
						let mut t257 = t255;
						while t257 != 0 {
							let j = t257.trailing_zeros() as usize;
							t257 &= t257 - 1;
							let t258 = i100028daf032426a(l, lid0, splat(u32::MAX), x17, 0u32);
							t256[j] = t258;
						}
						t254 = regs2(t256);
					} else {
						let t259 = i100028daf032426a(l, lid0, t246, x17, 0u32);
						t254 = splat(t259);
					}
					let t260 = t22 * t254;
					let t261 = t253 + t260;
					let t262 = t261 + t75;
					let t263 = words2(t262);
					stj_u32(t246, x38, |j| (x17 as *mut u8).add(t263[j] as usize * 1));
					let t264: R<2> = lo(x32);
					let t265 = x36 + t22;
					let t266: R<2>;
					let t267 = bits(&t246);
					if t267.count_ones() <= 2 {
						let mut t268 = [0u32; 8];
						let mut t269 = t267;
						while t269 != 0 {
							let j = t269.trailing_zeros() as usize;
							t269 &= t269 - 1;
							let t270 = i100028daf032426a(l, lid0, splat(u32::MAX), x17, 0u32);
							t268[j] = t270;
						}
						t266 = regs2(t268);
					} else {
						let t271 = i100028daf032426a(l, lid0, t246, x17, 0u32);
						t266 = splat(t271);
					}
					let t272 = t22 * t266;
					let t273 = t265 + t272;
					let t274 = t273 + t57;
					let t275 = words2(t274);
					stj_u32(t246, t264, |j| (x17 as *mut u8).add(t275[j] as usize * 1));
					let t276: R<2> = lo(x29);
					let t277 = x36 + t22;
					let t278: R<2>;
					let t279 = bits(&t246);
					if t279.count_ones() <= 2 {
						let mut t280 = [0u32; 8];
						let mut t281 = t279;
						while t281 != 0 {
							let j = t281.trailing_zeros() as usize;
							t281 &= t281 - 1;
							let t282 = i100028daf032426a(l, lid0, splat(u32::MAX), x17, 0u32);
							t280[j] = t282;
						}
						t278 = regs2(t280);
					} else {
						let t283 = i100028daf032426a(l, lid0, t246, x17, 0u32);
						t278 = splat(t283);
					}
					let t284 = t22 * t278;
					let t285 = t277 + t284;
					let t286 = splat(4u32);
					let t287 = t285 + t286;
					let t288 = words2(t287);
					stj_u32(t246, t276, |j| (x17 as *mut u8).add(t288[j] as usize * 1));
					let t289 = x36 + t22;
					let t290: R<2>;
					let t291 = bits(&t246);
					if t291.count_ones() <= 2 {
						let mut t292 = [0u32; 8];
						let mut t293 = t291;
						while t293 != 0 {
							let j = t293.trailing_zeros() as usize;
							t293 &= t293 - 1;
							let t294 = i100028daf032426a(l, lid0, splat(u32::MAX), x17, 0u32);
							t292[j] = t294;
						}
						t290 = regs2(t292);
					} else {
						let t295 = i100028daf032426a(l, lid0, t246, x17, 0u32);
						t290 = splat(t295);
					}
					let t296 = t22 * t290;
					let t297 = t289 + t296;
					let t298 = splat(32u32);
					let t299 = t297 + t298;
					let t300 = words2(t299);
					stj_u64(t246, x33, |j| (x17 as *mut u8).add(t300[j] as usize * 1));
					let t301 = x36 + t22;
					let t302: R<2>;
					let t303 = bits(&t246);
					if t303.count_ones() <= 2 {
						let mut t304 = [0u32; 8];
						let mut t305 = t303;
						while t305 != 0 {
							let j = t305.trailing_zeros() as usize;
							t305 &= t305 - 1;
							let t306 = i100028daf032426a(l, lid0, splat(u32::MAX), x17, 0u32);
							t304[j] = t306;
						}
						t302 = regs2(t304);
					} else {
						let t307 = i100028daf032426a(l, lid0, t246, x17, 0u32);
						t302 = splat(t307);
					}
					let t308 = t22 * t302;
					let t309 = t301 + t308;
					let t310 = splat(40u32);
					let t311 = t309 + t310;
					let t312 = words2(t311);
					stj_u64(t246, x47, |j| (x17 as *mut u8).add(t312[j] as usize * 1));
					let t313 = x36 + t22;
					let t314: R<2>;
					let t315 = bits(&t246);
					if t315.count_ones() <= 2 {
						let mut t316 = [0u32; 8];
						let mut t317 = t315;
						while t317 != 0 {
							let j = t317.trailing_zeros() as usize;
							t317 &= t317 - 1;
							let t318 = i100028daf032426a(l, lid0, splat(u32::MAX), x17, 0u32);
							t316[j] = t318;
						}
						t314 = regs2(t316);
					} else {
						let t319 = i100028daf032426a(l, lid0, t246, x17, 0u32);
						t314 = splat(t319);
					}
					let t320 = t22 * t314;
					let t321 = t313 + t320;
					let t322 = splat(24u32);
					let t323 = t321 + t322;
					let t324 = ix_on(t246, t323);
					let t325 = ld_u32(x17 as *const u8, t324, 1);
					let t326 = t325 | t20;
					let t327 = x36 + t22;
					let t328: R<2>;
					let t329 = bits(&t246);
					if t329.count_ones() <= 2 {
						let mut t330 = [0u32; 8];
						let mut t331 = t329;
						while t331 != 0 {
							let j = t331.trailing_zeros() as usize;
							t331 &= t331 - 1;
							let t332 = i100028daf032426a(l, lid0, splat(u32::MAX), x17, 0u32);
							t330[j] = t332;
						}
						t328 = regs2(t330);
					} else {
						let t333 = i100028daf032426a(l, lid0, t246, x17, 0u32);
						t328 = splat(t333);
					}
					let t334 = t22 * t328;
					let t335 = t327 + t334;
					let t336 = t335 + t322;
					let t337 = words2(t336);
					stj_u32(t246, t326, |j| (x17 as *mut u8).add(t337[j] as usize * 1));
				}
			}
			let t338: R<2> = lo(x32);
			let t339: R<2> = lo(x29);
			let t340: R<2> = lo(t339);
			let t341 = shl64(cat_w(t340, Z2), 32u64 as u32);
			let t342: R<2> = lo(t338);
			let t343 = cat_w(t342, Z2) | t341;
			let t344 = i5b5f1786a106057f(l, lid0, live, x16, x23);
			let t345 = splat(6u32);
			let t346 = x24 + t345;
			let t347 = t22 * t346;
			let t348 = t344 + t347;
			let t349 = words2(t348);
			stj_u64(live, t343, |j| (x16 as *mut u8).add(t349[j] as usize * 1));
			let t350 = i5b5f1786a106057f(l, lid0, live, x16, x23);
			let t351 = splat(7u32);
			let t352 = x24 + t351;
			let t353 = t22 * t352;
			let t354 = t350 + t353;
			let t355 = words2(t354);
			stj_u64(live, x33, |j| (x16 as *mut u8).add(t355[j] as usize * 1));
			let t356 = i5b5f1786a106057f(l, lid0, live, x16, x23);
			let t357 = x24 + t22;
			let t358 = t22 * t357;
			let t359 = t356 + t358;
			let t360 = cat_w(lo(x35), Z2);
			let t361 = words2(t359);
			stj_u64(live, t360, |j| (x16 as *mut u8).add(t361[j] as usize * 1));
		}
	}
}

/// `wv_gtab`.
#[inline]
pub(super) unsafe fn i46a9a5b59f52e9ef(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = i13babbf6d7dbc257(l, lid0, live, x0, (x0.wrapping_add(320usize) as *const u32).read_unaligned());
	return res;
}

/// `wv_grows`.
pub(super) unsafe fn i46e32a972513728e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = eq64(x0, x1);
	let mut t1 = Z2;
	let t2 = live & t0;
	let t3 = live & !t0;
	{
		let t4 = Z2;
		t1 = bsl_r(t2, t4, t1);
	}
	{
		let t5 = ne64(x0, splat64(0i64 as u64));
		let mut t6 = Z2;
		let t7 = t3 & t5;
		let t8 = t3 & !t5;
		{
			let t9 = splat(1u32);
			t6 = bsl_r(t7, t9, t6);
		}
		{
			let t10 = Z2;
			t6 = bsl_r(t8, t10, t6);
		}
		let t11 = ne64(x1, splat64(0i64 as u64));
		let mut t12 = Z2;
		let t13 = t3 & t11;
		let t14 = t3 & !t11;
		{
			let t15 = splat(1u32);
			t12 = bsl_r(t13, t15, t12);
		}
		{
			let t16 = Z2;
			t12 = bsl_r(t14, t16, t12);
		}
		let t17 = t6 + t12;
		t1 = bsl_r(t3, t17, t1);
	}
	res = t1;
	return res;
}

/// `own_live`.
pub(super) unsafe fn i46e8369a64d201c9(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3b: *const u8, x3i: u32, x4: R<2>) -> R<2> {
	let mut x7: u32 = 0;
	let mut x6 = Z2;
	let mut x5 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i97aba4e36655b56f(l, lid0, live, x3b, x3i, x4);
	let t1 = !t0;
	let t2 = live & t1;
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		x5 = i3ce62223eb65716c(l, lid0, live, x3b, x3i, x4);
		x6 = x1;
		let mut t4 = live;
		loop {
			let t5 = cne_r(x6, x2);
			t4 = t4 & t5;
			if !any(&t4) { break; }
			let t6 = ief9a5e5d927dcf60(l, lid0, t4, x0, x6);
			let t7 = i6462ef23ed64044e(l, lid0, t4, t6.as_ptr() as *const u8, 0u32, x3b, x3i, x5, x4);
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

/// `own_get`.
pub(super) unsafe fn i46ea72f10d470bc0(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(24u64 as usize) as *const u8, t1, 120);
	let t3 = tst_r(t2, t2);
	let mut t4 = Z4;
	let t5 = live & t3;
	let t6 = live & !t3;
	if any(&t5) {
		let t7 = ix_on(t5, t0);
		let t8 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t7, 120);
		let t9 = ix_on(t5, t0);
		let t10 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t9, 120);
		let t11 = splat(4u32);
		let t12 = t11 * x1;
		let t13 = t10 + t12;
		let t14: R<2> = lo(t13);
		let t15 = t8 + cat_w(t14, Z2);
		let t16 = lda_u32(t15, t5);
		let t17 = i5c457842fa5d5b39(l, lid0, t5, x0b.wrapping_add(32u64 as usize), x0i, t16, x2);
		t4 = bsl_w(t5, t17, t4);
	}
	if any(&t6) {
		let t18 = ix_on(t6, t0);
		let t19 = ld_u64(x0b as *const u8, t18, 120);
		let t20 = ix_on(t6, t0);
		let t21 = ld_u32(x0b.wrapping_add(16u64 as usize) as *const u8, t20, 120);
		let t22: R<4>;
		let t23 = bits(&t6);
		if t23.count_ones() <= 2 {
			let t24 = words4(t19);
			let t25 = words2(t21);
			let t26 = words2(x1);
			let t27 = words2(x2);
			let mut t28 = [0u32; 16];
			let mut t29 = t23;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = i2a7d88ba22bba310(l, lid0, splat(u32::MAX), ((t24[8 + j] as u64) << 32 | t24[j] as u64) as usize as *const u8, t25[j], t26[j], t27[j]);
				t28[j] = vgetq_lane_u32::<0>(t30[0]);
				t28[8 + j] = vgetq_lane_u32::<0>(t30[2]);
			}
			t22 = regs4(t28);
		} else {
			t22 = i947fcedc5fa78b41(l, lid0, t6, t19, t21, x1, x2);
		}
		t4 = bsl_w(t6, t22, t4);
	}
	res = t4;
	return res;
}

/// `wv_holds_key`.
#[inline(never)]
pub(super) unsafe fn i46edf5b1c97363b1(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: R<2>, x4: R<2>, x5: R<2>) -> R<2> {
	let mut x7 = [[0u8; 208]; 8];
	let mut x10: u32 = 0;
	let [mut x6, mut x8, mut x9] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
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
		let t6 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t5, 144);
		let t7: R<2>;
		let t8 = bits(&live);
		if t8.count_ones() <= 2 {
			let t9 = words4(t6);
			let t10 = words2(x1);
			let mut t11 = [0u32; 8];
			let mut t12 = t8;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j]);
				t11[j] = t13;
			}
			t7 = regs2(t11);
		} else {
			t7 = icbe997ebadc373c4(l, lid0, live, t6, x1);
		}
		let t14 = splat(1u32);
		x6 = t7 - t14;
		let t15 = ix_on(live, t4);
		let t16 = ld_u64(x0b as *const u8, t15, 144);
		let t17 = i4adc73ec7020fc0b(l, lid0, live, t16, x3);
		let t18 = words2(live);
		for j in 0..8 { if t18[j] != 0 { core::ptr::copy(((t17.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x7.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
		let t19 = splat(2u32);
		let t20 = clt_r(x6, t19);
		let mut t21 = Z2;
		let t22 = live & t20;
		let t23 = live & !t20;
		{
			t21 = bsl_r(t22, x6, t21);
		}
		{
			t21 = bsl_r(t23, t19, t21);
		}
		let t24 = iota(0u32);
		let t25 = words2(t24);
		stj_u32(live, t21, |j| ((x7.as_mut_ptr() as *const u8).wrapping_add(136u64 as usize) as *mut u8).add(t25[j] as usize * 208));
		let t26 = ix_on(live, t4);
		let t27 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t26, 144);
		let t28: R<2>;
		let t29 = bits(&live);
		if t29.count_ones() <= 2 {
			let t30 = words4(t27);
			let t31 = words2(x2);
			let mut t32 = [0u32; 8];
			let mut t33 = t29;
			while t33 != 0 {
				let j = t33.trailing_zeros() as usize;
				t33 &= t33 - 1;
				let t34 = ia512dc333bf3c837(l, lid0, splat(u32::MAX), ((t30[8 + j] as u64) << 32 | t30[j] as u64) as usize as *const u8, t31[j], 0u32);
				t32[j] = t34;
			}
			t28 = regs2(t32);
		} else {
			let t35 = Z2;
			t28 = i193d88961943e24a(l, lid0, live, t27, x2, t35);
		}
		let t36 = cgt_r(x6, t14);
		let mut t37 = Z2;
		let t38 = live & t36;
		let t39 = live & !t36;
		if any(&t38) {
			let t40 = ix_on(t38, t4);
			let t41 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t40, 144);
			let t42: R<2>;
			let t43 = bits(&t38);
			if t43.count_ones() <= 2 {
				let t44 = words4(t41);
				let t45 = words2(x2);
				let mut t46 = [0u32; 8];
				let mut t47 = t43;
				while t47 != 0 {
					let j = t47.trailing_zeros() as usize;
					t47 &= t47 - 1;
					let t48 = ia512dc333bf3c837(l, lid0, splat(u32::MAX), ((t44[8 + j] as u64) << 32 | t44[j] as u64) as usize as *const u8, t45[j], 1u32);
					t46[j] = t48;
				}
				t42 = regs2(t46);
			} else {
				t42 = i193d88961943e24a(l, lid0, t38, t41, x2, t14);
			}
			t37 = bsl_r(t38, t42, t37);
		}
		{
			let t49 = Z2;
			t37 = bsl_r(t39, t49, t37);
		}
		let t50: R<2> = lo(t37);
		let t51 = shl64(cat_w(t50, Z2), 4u64 as u32);
		let t52: R<2> = lo(t28);
		let t53 = cat_w(t52, Z2) | t51;
		let t54 = words2(t24);
		stj_u64(live, t53, |j| ((x7.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *mut u8).add(t54[j] as usize * 208));
		let t55 = Z2;
		let t56 = cgt_r(x6, t55);
		let mut t57 = Z4;
		let t58 = live & t56;
		let t59 = live & !t56;
		if any(&t58) {
			let t60 = ia1cc370d79ac72e9(l, lid0, t58, x0b, x0i, x1, x2, x4, x5, 0u32);
			t57 = bsl_w(t58, t60, t57);
		}
		{
			let t61 = splat64(0i64 as u64);
			t57 = bsl_w(t59, t61, t57);
		}
		let t62 = words2(t24);
		stj_u64(live, t57, |j| ((x7.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *mut u8).add(t62[j] as usize * 208));
		let t63 = cgt_r(x6, t14);
		let mut t64 = Z4;
		let t65 = live & t63;
		let t66 = live & !t63;
		if any(&t65) {
			let t67 = ia1cc370d79ac72e9(l, lid0, t65, x0b, x0i, x1, x2, x4, x5, 1u32);
			t64 = bsl_w(t65, t67, t64);
		}
		{
			let t68 = splat64(0i64 as u64);
			t64 = bsl_w(t66, t68, t64);
		}
		let t69 = words2(t24);
		stj_u64(live, t64, |j| ((x7.as_mut_ptr() as *const u8).wrapping_add(104u64 as usize) as *mut u8).add(t69[j] as usize * 208));
		x8 = i4e5e18e2fe9aab18(l, lid0, live, x7.as_mut_ptr() as *const u8, 0u32);
		let mut t70 = live;
		loop {
			let t71 = cne_r(x8, t0);
			t70 = t70 & t71;
			if !any(&t70) { break; }
			x9 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			x10 = 2u32;
			let mut t72 = t70;
			loop {
				let t73 = splat(x10);
				let t74 = clt_r(t73, x6);
				let t75 = t74 & x9;
				t72 = t72 & t75;
				if !any(&t72) { break; }
				let t76 = ix_on(t72, t4);
				let t77 = ld_u64(x0b as *const u8, t76, 144);
				let t78 = ix_on(t72, t4);
				let t79 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t78, 144);
				let t80 = splat(x10);
				let t81 = i475c2383d8ba51d9(l, lid0, t72, t77, t79, x2, x3, x8, t80);
				let t82 = ia1cc370d79ac72e9(l, lid0, t72, x0b, x0i, x1, x2, x4, x5, x10);
				let t83 = eq64(t81, t82);
				x9 = bsl_r(t72, t83, x9);
				let t84 = t72 & live;
				let t85 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			let t86 = t70 & x9;
			{
				let t87 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t86, t87, res);
				live = live & !t86;
			}
			let t88 = t70 & live;
			x8 = i4e5e18e2fe9aab18(l, lid0, t88, x7.as_mut_ptr() as *const u8, 0u32);
			t70 = t70 & live;
		}
		if any(&live) {
			let t89 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t89, res);
			live = live & !live;
		}
	}
	res
}

/// `layer_end`.
pub(super) unsafe fn i46ef57e543a83427(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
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
	let t6 = x0 + splat64(392u64);
	let t7 = lda_u64(t6, live);
	let t8 = eq64(t7, splat64(0u64));
	let t9 = t5 | t8;
	let t10 = live & t9;
	if any(&t10) {
		let t11: R<2>;
		let t12 = bits(&t10);
		if t12.count_ones() <= 2 {
			let t13 = words4(x1);
			let mut t14 = [0u32; 8];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i75e0822080ef6781(l, lid0, splat(u32::MAX), ((t13[8 + j] as u64) << 32 | t13[j] as u64) as usize as *const u8);
				t14[j] = t16;
			}
			t11 = regs2(t14);
		} else {
			t11 = iab637e69ae2fad5d(l, lid0, t10, x1);
		}
		res = bsl_r(t10, t11, res);
		live = live & !t10;
	}
	if any(&live) {
		let t17: R<2>;
		let t18 = bits(&live);
		if t18.count_ones() <= 2 {
			let t19 = words4(x1);
			let mut t20 = [0u32; 8];
			let mut t21 = t18;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = i155e2e3d3c310fd2(l, lid0, splat(u32::MAX), ((t19[8 + j] as u64) << 32 | t19[j] as u64) as usize as *const u8);
				t20[j] = t22;
			}
			t17 = regs2(t20);
		} else {
			t17 = ied1a1717c6a5b3c8(l, lid0, live, x1);
		}
		let t23 = x0 + splat64(392u64);
		let t24 = lda_u64(t23, live);
		let t25 = x0 + t24;
		let t26 = splat(2u32);
		let t27 = ceq_r(x2, t26);
		let mut t28 = Z2;
		let t29 = live & t27;
		let t30 = live & !t27;
		{
			let t31 = splat(4u32);
			t28 = bsl_r(t29, t31, t28);
		}
		{
			let t32 = splat(4u32);
			t28 = bsl_r(t30, t32, t28);
		}
		let t33: R<2> = lo(t28);
		let t34 = t25 + cat_w(t33, Z2);
		let t35 = lda_u32(t34, live);
		let t36 = t17 + t35;
		res = bsl_r(live, t36, res);
		live = live & !live;
	}
	res
}

/// `semi_flipped`.
pub(super) unsafe fn i471ac3324321d44d(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: u32, x3: bool, x4: R<2>, x5: &mut R<4>) -> R<2> {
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
		let t17 = i9bbe6b8b16904bca(l, lid0, live, arg0, x7, x2, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<4>; 1]))[0]);
		let t18 = !t17;
		let t19 = live & t18;
		let mut t20: R<2> = t18;
		if any(&t19) {
			let t21 = iefe4a01043cff4fd(l, lid0, t19, arg0, x6, x2, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<4>; 1]))[0]);
			let t22 = ceq_r(t21, x4);
			t20 = bsl_r(t19, t22, t20);
		}
		res = bsl_r(live, t20, res);
		live = live & !live;
	}
	res
}

/// `pl_fold`.
pub(super) unsafe fn i4733f9ed405eaff2(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: u32) {
	let mut x11: u32 = 0;
	let mut x16: u32 = 0;
	let mut x22: u32 = 0;
	let mut x25: u32 = 0;
	let mut x31: u32 = 0;
	let mut x38: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x12, mut x15, mut x21, mut x26, mut x27, mut x28, mut x29, mut x30, mut x37] = [Z2; 15];
	let [mut x13, mut x14, mut x17, mut x18, mut x19, mut x20, mut x23, mut x24, mut x32, mut x33, mut x34, mut x35, mut x36, mut x39, mut x40] = [Z4; 15];
	let mut live = k;
	if !any(&live) { return; }
	x5 = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x4.wrapping_mul(1712u32).wrapping_add(336u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(1712u32))));
	let t0: R<2>;
	if (4u32) == 4u32 && ((x4.wrapping_mul(4u32).wrapping_add((x1.wrapping_add(520usize) as *const u32).read_unaligned())) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
		let t1 = (x1 as *const u8).add((x4.wrapping_mul(4u32).wrapping_add((x1.wrapping_add(520usize) as *const u32).read_unaligned()) as usize) * 1);
		t0 = R(core::array::from_fn(|r| vld1q_u32((t1 as *const u32).add(4 * r))));
	} else {
		let mut t2 = Z2;
		if ((x4.wrapping_mul(4u32).wrapping_add((x1.wrapping_add(520usize) as *const u32).read_unaligned())) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
			let t3 = (x1 as *const u8).add((x4.wrapping_mul(4u32).wrapping_add((x1.wrapping_add(520usize) as *const u32).read_unaligned()) as usize) * 1);
			let t4 = (4u32 as usize) * 1;
			t2 = ldj_u32(|j| t3.add(j * t4) as *const u8);
		} else {
			let t5: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x4.wrapping_mul(4u32).wrapping_add((x1.wrapping_add(520usize) as *const u32).read_unaligned())), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
			let t6 = ix_on(live, t5);
			t2 = ld_u32(x1 as *const u8, t6, 1);
		}
		t0 = t2;
	}
	x6 = t0;
	let t7 = splat(416u32);
	let t8 = x5 + t7;
	let t9 = Z2;
	let t10 = words2(t8);
	stj_u32(live, t9, |j| (x3 as *mut u8).add(t10[j] as usize * 1));
	let t11 = splat(16u32);
	let t12 = x6 + t11;
	let t13 = ix_on(live, t12);
	x7 = ld_u32(x1 as *const u8, t13, 1);
	let t14 = splat(20u32);
	let t15 = x6 + t14;
	let t16 = ix_on(live, t15);
	x8 = ld_u32(x1 as *const u8, t16, 1);
	let t17 = splat(36u32);
	let t18 = x6 + t17;
	let t19 = ix_on(live, t18);
	x9 = ld_u32(x1 as *const u8, t19, 1);
	let t20 = splat(24u32);
	let t21 = x6 + t20;
	let t22 = ix_on(live, t21);
	x10 = ld_u32(x1 as *const u8, t22, 1);
	let t23 = i1b99f5810af4c6f0(l, lid0, live, x8);
	let t24 = !t23;
	let t25 = t20 * x9;
	let t26 = splat(2560u32);
	let t27 = t26 + t25;
	let t28 = splat(12u32);
	let t29 = t27 + t28;
	let t30 = ix_on(live, t29);
	let t31 = ld_u32(x1 as *const u8, t30, 1);
	let t32 = cne_r(t31, t9);
	let t33 = t24 | t32;
	let t34 = live & t33;
	{
		live = live & !t34;
	}
	if any(&live) {
		let t35 = iota(x4);
		let t36 = i8b10369783be060a(l, lid0, live, x0, x1, x2, x3, t35, x6);
		let t37 = iota(0u32);
		let t38 = ix_on(live, t37);
		let t39 = ld_u32((t36.as_ptr() as *const u8).wrapping_add(64u64 as usize) as *const u8, t38, 128);
		let t40 = ceq_r(t39, t9);
		let t41 = live & t40;
		{
			live = live & !t41;
		}
		if any(&live) {
			let t42 = i400d7b5e9d4f446f(l, lid0, live, x3, x5, 0u32);
			x12 = ne64(t42, splat64(0u64));
			x13 = i400d7b5e9d4f446f(l, lid0, live, x3, x5, 1u32);
			x14 = splat64(0u64);
			let t43 = splat(48u32);
			x15 = x6 + t43;
			x16 = 0u32;
			let mut t44 = live;
			loop {
				let t45 = splat(x16);
				let t46 = clt_r(t45, x10);
				let t47 = splat(if x16 < 64u32 { u32::MAX } else { 0 });
				let t48 = t46 & t47;
				t44 = t44 & t48;
				if !any(&t44) { break; }
				let t49: R<4>;
				let t50 = bits(&t44);
				if t50.count_ones() <= 2 {
					let t51 = words2(x5);
					let mut t52 = [0u32; 16];
					let mut t53 = t50;
					while t53 != 0 {
						let j = t53.trailing_zeros() as usize;
						t53 &= t53 - 1;
						let t54 = i2d05040db15fc7f8(l, lid0, splat(u32::MAX), x3, t51[j], x16);
						let t55: u64 = t54;
						t52[j] = t55 as u32;
						t52[8 + j] = (t55 >> 32) as u32;
					}
					t49 = regs4(t52);
				} else {
					t49 = i400d7b5e9d4f446f(l, lid0, t44, x3, x5, x16);
				}
				x17 = t49;
				let t56 = splat(680u32);
				let t57 = x5 + t56;
				let t58 = splat(4u32.wrapping_mul(x16));
				let t59 = t57 + t58;
				let t60 = ix_on(t44, t59);
				let t61 = ld_u32(x3 as *const u8, t60, 1);
				x18 = cat_w(lo(t61), Z2);
				let t62 = lt64(splat64(0u64), x17);
				let t63 = t44 & t62;
				if any(&t63) {
					let t64 = x17 + x18;
					let t65: R<4>;
					let t66 = bits(&t63);
					if t66.count_ones() <= 2 {
						let t67 = words4(x14);
						let t68 = words4(t64);
						let mut t69 = [0u32; 16];
						let mut t70 = t66;
						while t70 != 0 {
							let j = t70.trailing_zeros() as usize;
							t70 &= t70 - 1;
							let t71 = i3945503ec1602e5e(l, lid0, splat(u32::MAX), (t67[8 + j] as u64) << 32 | t67[j] as u64, (t68[8 + j] as u64) << 32 | t68[j] as u64);
							let t72: u64 = t71;
							t69[j] = t72 as u32;
							t69[8 + j] = (t72 >> 32) as u32;
						}
						t65 = regs4(t69);
					} else {
						t65 = i439aef31cc1a78b9(l, lid0, t63, x14, t64);
					}
					x14 = bsl_w(t63, t65, x14);
					let t73 = x15 + t11;
					let t74 = ix_on(t63, t73);
					let t75 = ld_u32(x1 as *const u8, t74, 1);
					x19 = sx64(t75);
					let t76 = x15 + t14;
					let t77 = ix_on(t63, t76);
					let t78 = ld_u32(x1 as *const u8, t77, 1);
					x20 = sx64(t78);
					let t79 = splat(4294967295u32);
					x21 = t79;
					x22 = 0u32;
					let mut t80 = t63;
					loop {
						let t81 = ix_on(t80, t37);
						let t82 = ld_u32((t36.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t81, 128);
						let t83 = splat(x22);
						let t84 = clt_r(t83, t82);
						let t85 = ceq_r(x21, t79);
						let t86 = t84 & t85;
						t80 = t80 & t86;
						if !any(&t80) { break; }
						let t87 = splat64(x1 as usize as u64);
						let t88 = splat(x22);
						let t89 = i98b6dc2fd4ddd9ad(l, lid0, t80, x0, t87, (t36.as_ptr() as *const u8).wrapping_add(72u64 as usize), 0u32, t88);
						let t90 = splat64(x1 as usize as u64);
						let t91 = (t36.as_ptr() as *const u8).wrapping_add(72u64 as usize);
						i808c742637b2f003(l, lid0, t80, x0, t90, t91, 0u32, t89, &mut x23, &mut x24);
						let t92 = eq64(x23, x19);
						let t93 = eq64(x24, x20);
						let t94 = t92 & t93;
						let t95 = t80 & t94;
						{
							let t96 = splat(x22);
							x21 = bsl_r(t95, t96, x21);
						}
						let t97 = t80 & live;
						let t98 = x22;
						x22 = x22.wrapping_add(1u32);
					}
					let t99 = cne_r(x21, t79);
					let t100 = t63 & t99;
					if any(&t100) {
						let t101: R<4>;
						let t102 = bits(&t100);
						if t102.count_ones() <= 2 {
							let t103 = words2(x5);
							let mut t104 = [0u32; 16];
							let mut t105 = t102;
							while t105 != 0 {
								let j = t105.trailing_zeros() as usize;
								t105 &= t105 - 1;
								let t106 = i2d05040db15fc7f8(l, lid0, splat(u32::MAX), x3, t103[j], x16.wrapping_add(1u32));
								let t107: u64 = t106;
								t104[j] = t107 as u32;
								t104[8 + j] = (t107 >> 32) as u32;
							}
							t101 = regs4(t104);
						} else {
							t101 = i400d7b5e9d4f446f(l, lid0, t100, x3, x5, x16.wrapping_add(1u32));
						}
						let t108: R<4>;
						let t109 = bits(&t100);
						if t109.count_ones() <= 2 {
							let t110 = words4(t101);
							let mut t111 = [0u32; 16];
							let mut t112 = t109;
							while t112 != 0 {
								let j = t112.trailing_zeros() as usize;
								t112 &= t112 - 1;
								let t113 = ie97479e23b5acb05(l, lid0, splat(u32::MAX), (t110[8 + j] as u64) << 32 | t110[j] as u64, 65536u64);
								let t114: u64 = t113;
								t111[j] = t114 as u32;
								t111[8 + j] = (t114 >> 32) as u32;
							}
							t108 = regs4(t111);
						} else {
							let t115 = splat64(65536u64);
							t108 = ifa48334e9f5ddb03(l, lid0, t100, t101, t115);
						}
						let (mut t116xl, mut t116xh, mut t116yl, mut t116yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
						vst1q_u32(t116xl.as_mut_ptr().add(0), t108[0]); vst1q_u32(t116xh.as_mut_ptr().add(0), t108[2]); vst1q_u32(t116yl.as_mut_ptr().add(0), x17[0]); vst1q_u32(t116yh.as_mut_ptr().add(0), x17[2]);
						vst1q_u32(t116xl.as_mut_ptr().add(4), t108[1]); vst1q_u32(t116xh.as_mut_ptr().add(4), t108[3]); vst1q_u32(t116yl.as_mut_ptr().add(4), x17[1]); vst1q_u32(t116yh.as_mut_ptr().add(4), x17[3]);
						for j in 0..8 { let q = (((t116xh[j] as u64) << 32 | t116xl[j] as u64) as u64).checked_div(((t116yh[j] as u64) << 32 | t116yl[j] as u64) as u64).unwrap_or(0) as u64; t116xl[j] = q as u32; t116xh[j] = (q >> 32) as u32; }
						let t117: R<2> = R([vld1q_u32(t116xl.as_ptr().add(0)), vld1q_u32(t116xl.as_ptr().add(4))]);
						let t118: R<2> = R([vld1q_u32(t116xh.as_ptr().add(0)), vld1q_u32(t116xh.as_ptr().add(4))]);
						let t119 = cat_w(t117, t118);
						let t120 = splat(936u32);
						let t121 = x5 + t120;
						let t122 = splat(8u32);
						let t123 = t122 * x21;
						let t124 = t121 + t123;
						let t125 = words2(t124);
						stj_u64(t100, t119, |j| (x3 as *mut u8).add(t125[j] as usize * 1));
						let t126 = splat(28u32);
						let t127 = x15 + t126;
						let t128 = ix_on(t100, t127);
						let t129 = ld_u32(x1 as *const u8, t128, 1);
						let t130 = x15 + t28;
						let t131 = ix_on(t100, t130);
						let t132 = ld_u32(x1 as *const u8, t131, 1);
						let t133 = splat(234881024u32);
						let t134 = t132 & t133;
						let t135 = cne_r(t134, t9);
						let mut t136 = Z2;
						let t137 = t100 & t135;
						let t138 = t100 & !t135;
						{
							let t139 = splat(2147483648u32);
							t136 = bsl_r(t137, t139, t136);
						}
						{
							t136 = bsl_r(t138, t9, t136);
						}
						let t140 = t129 | t136;
						let t141 = splat(1448u32);
						let t142 = x5 + t141;
						let t143 = splat(4u32);
						let t144 = t143 * x21;
						let t145 = t142 + t144;
						let t146 = words2(t145);
						stj_u32(t100, t140, |j| (x3 as *mut u8).add(t146[j] as usize * 1));
					}
				}
				let t147 = splat(8u32);
				let t148 = x15 + t147;
				let t149 = ix_on(t44, t148);
				let t150 = ld_u32(x1 as *const u8, t149, 1);
				let t151 = splat(4u32);
				let t152 = t151 * t150;
				let t153 = t147 + t152;
				let t154 = t151 * t153;
				x15 = x15 + t154;
				let t155 = t44 & live;
				let t156 = x16;
				x16 = x16.wrapping_add(1u32);
			}
			x25 = 0u32;
			let mut t157 = live;
			loop {
				let t158 = splat(1u32);
				let t159 = x10 + t158;
				let t160 = splat(x25);
				let t161 = clt_r(t160, t159);
				let t162 = splat(if x25 < 64u32 { u32::MAX } else { 0 });
				let t163 = t161 & t162;
				t157 = t157 & t163;
				if !any(&t157) { break; }
				let t164 = splat(424u32);
				let t165 = x5 + t164;
				let t166 = splat(4u32.wrapping_mul(x25));
				let t167 = t165 + t166;
				let t168 = words2(t167);
				stj_u32(t157, t9, |j| (x3 as *mut u8).add(t168[j] as usize * 1));
				let t169 = splat(680u32);
				let t170 = x5 + t169;
				let t171 = splat(4u32.wrapping_mul(x25));
				let t172 = t170 + t171;
				let t173 = words2(t172);
				stj_u32(t157, t9, |j| (x3 as *mut u8).add(t173[j] as usize * 1));
				let t174 = t157 & live;
				let t175 = x25;
				x25 = x25.wrapping_add(1u32);
			}
			let t176 = live & x12;
			{
				let t177: R<2> = lo(x13);
				let t178 = splat(420u32);
				let t179 = x5 + t178;
				let t180 = words2(t179);
				stj_u32(t176, t177, |j| (x3 as *mut u8).add(t180[j] as usize * 1));
				let t181 = splat(408u32);
				let t182 = x5 + t181;
				let t183 = words2(t182);
				stj_u64(t176, x14, |j| (x3 as *mut u8).add(t183[j] as usize * 1));
			}
			let t184 = x5 + t11;
			let t185 = ix_on(live, t184);
			x26 = ld_u32(x3 as *const u8, t185, 1);
			x27 = t9;
			let t186 = ceq_r(x26, t9);
			let t187 = live & t186;
			if any(&t187) {
				x28 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				let t188 = splat(4294967295u32);
				let t189 = cne_r(x7, t188);
				let t190 = t187 & t189;
				if any(&t190) {
					let t191 = t36.as_ptr() as *const u8;
					let t192 = ib036520a2234e830(l, lid0, t190, x0, t191, 0u32, x7, &mut x29, &mut x30);
					let t193 = cne_r(t192, t188);
					let t194 = cne_r(x30, t188);
					let t195 = t193 & t194;
					let t196 = cne_r(x30, x29);
					let t197 = t195 & t196;
					x28 = bsl_r(t190, t197, x28);
				}
				x31 = 0u32;
				let mut t198 = t187;
				loop {
					let t199 = ix_on(t198, t37);
					let t200 = ld_u32((t36.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t199, 128);
					let t201 = splat(x31);
					let t202 = clt_r(t201, t200);
					let t203 = !x28;
					let t204 = t202 & t203;
					t198 = t198 & t204;
					if !any(&t198) { break; }
					let t205 = splat(x31);
					let t206 = cne_r(t205, x7);
					let t207 = t198 & t206;
					let mut t208: R<2> = t206;
					if any(&t207) {
						let t209 = splat(x31);
						let t210 = i3979a973b564007c(l, lid0, t207, x0, t36.as_ptr() as *const u8, 0u32, t209);
						t208 = bsl_r(t207, t210, t208);
					}
					let t211 = t198 & t208;
					let mut t212: R<2> = t208;
					if any(&t211) {
						let t213 = i40f952e2b687852e(l, lid0, t211, x0, t36.as_ptr() as *const u8, 0u32, x31);
						let t214 = lt64(splat64(0u64), t213);
						t212 = bsl_r(t211, t214, t212);
					}
					x28 = bsl_r(t198, t212, x28);
					let t215 = t198 & live;
					let t216 = x31;
					x31 = x31.wrapping_add(1u32);
				}
				let t217 = t187 & x28;
				{
					let t218 = splat(1u32);
					x27 = bsl_r(t217, t218, x27);
				}
			}
			let t219 = live & !t186;
			if any(&t219) {
				let t220 = splat(4u32);
				let t221 = cne_r(x26, t220);
				let t222 = t219 & t221;
				if any(&t222) {
					let t223 = splat(408u32);
					let t224 = x5 + t223;
					let t225 = ix_on(t222, t224);
					x32 = ld_u64(x3 as *const u8, t225, 1);
					let t226 = x5 + t9;
					let t227 = ix_on(t222, t226);
					x33 = ld_u64(x3 as *const u8, t227, 1);
					let t228 = splat(420u32);
					let t229 = x5 + t228;
					let t230 = ix_on(t222, t229);
					let t231 = ld_u32(x3 as *const u8, t230, 1);
					x34 = cat_w(lo(t231), Z2);
					let t232 = lt64(splat64(1u64), x34);
					let mut t233 = Z4;
					let t234 = t222 & t232;
					let t235 = t222 & !t232;
					{
						t233 = bsl_w(t234, x34, t233);
					}
					{
						let t236 = splat64(1u64);
						t233 = bsl_w(t235, t236, t233);
					}
					let t237: R<4>;
					let t238 = bits(&t222);
					if t238.count_ones() <= 2 {
						let t239 = words4(x33);
						let t240 = words4(t233);
						let mut t241 = [0u32; 16];
						let mut t242 = t238;
						while t242 != 0 {
							let j = t242.trailing_zeros() as usize;
							t242 &= t242 - 1;
							let t243 = ie97479e23b5acb05(l, lid0, splat(u32::MAX), (t239[8 + j] as u64) << 32 | t239[j] as u64, (t240[8 + j] as u64) << 32 | t240[j] as u64);
							let t244: u64 = t243;
							t241[j] = t244 as u32;
							t241[8 + j] = (t244 >> 32) as u32;
						}
						t237 = regs4(t241);
					} else {
						t237 = ifa48334e9f5ddb03(l, lid0, t222, x33, t233);
					}
					x35 = t237;
					let t245 = lt64(splat64(1u64), x32);
					let mut t246 = Z4;
					let t247 = t222 & t245;
					let t248 = t222 & !t245;
					{
						t246 = bsl_w(t247, x32, t246);
					}
					{
						let t249 = splat64(1u64);
						t246 = bsl_w(t248, t249, t246);
					}
					x36 = t246;
					x37 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					x38 = 0u32;
					let mut t250 = t222;
					loop {
						let t251 = ix_on(t250, t37);
						let t252 = ld_u32((t36.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t251, 128);
						let t253 = splat(x38);
						let t254 = clt_r(t253, t252);
						t250 = t250 & t254;
						if !any(&t250) { break; }
						let mut t255 = Z2;
						let t256 = splat(x38);
						let t257 = i3979a973b564007c(l, lid0, t250, x0, t36.as_ptr() as *const u8, 0u32, t256);
						let t258 = !t257;
						let t259 = t250 & t258;
						if any(&t259) {
							t255 = t255 | t259;
						}
						let t260: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t250[r], live[r]), t255[r])));
						if any(&t260) {
							let t261 = splat(152u32);
							let t262 = x5 + t261;
							let t263 = splat(4u32.wrapping_mul(x38));
							let t264 = t262 + t263;
							let t265 = ix_on(t260, t264);
							let t266 = ld_u32(x3 as *const u8, t265, 1);
							x39 = cat_w(lo(t266), Z2);
							x40 = i40f952e2b687852e(l, lid0, t260, x0, t36.as_ptr() as *const u8, 0u32, x38);
							let t267 = lt64(splat64(0u64), x39);
							let t268 = lt64(x39, x40);
							let t269 = t267 & t268;
							let t270 = t260 & t269;
							{
								let t271: R<4>;
								let t272 = bits(&t270);
								if t272.count_ones() <= 2 {
									let t273 = words4(x36);
									let t274 = words4(x40);
									let mut t275 = [0u32; 16];
									let mut t276 = t272;
									while t276 != 0 {
										let j = t276.trailing_zeros() as usize;
										t276 &= t276 - 1;
										let t277 = ie97479e23b5acb05(l, lid0, splat(u32::MAX), (t273[8 + j] as u64) << 32 | t273[j] as u64, (t274[8 + j] as u64) << 32 | t274[j] as u64);
										let t278: u64 = t277;
										t275[j] = t278 as u32;
										t275[8 + j] = (t278 >> 32) as u32;
									}
									t271 = regs4(t275);
								} else {
									t271 = ifa48334e9f5ddb03(l, lid0, t270, x36, x40);
								}
								let (mut t279xl, mut t279xh, mut t279yl, mut t279yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
								vst1q_u32(t279xl.as_mut_ptr().add(0), t271[0]); vst1q_u32(t279xh.as_mut_ptr().add(0), t271[2]); vst1q_u32(t279yl.as_mut_ptr().add(0), x39[0]); vst1q_u32(t279yh.as_mut_ptr().add(0), x39[2]);
								vst1q_u32(t279xl.as_mut_ptr().add(4), t271[1]); vst1q_u32(t279xh.as_mut_ptr().add(4), t271[3]); vst1q_u32(t279yl.as_mut_ptr().add(4), x39[1]); vst1q_u32(t279yh.as_mut_ptr().add(4), x39[3]);
								for j in 0..8 { let q = (((t279xh[j] as u64) << 32 | t279xl[j] as u64) as u64).checked_div(((t279yh[j] as u64) << 32 | t279yl[j] as u64) as u64).unwrap_or(0) as u64; t279xl[j] = q as u32; t279xh[j] = (q >> 32) as u32; }
								let t280: R<2> = R([vld1q_u32(t279xl.as_ptr().add(0)), vld1q_u32(t279xl.as_ptr().add(4))]);
								let t281: R<2> = R([vld1q_u32(t279xh.as_ptr().add(0)), vld1q_u32(t279xh.as_ptr().add(4))]);
								let t282 = cat_w(t280, t281);
								x36 = bsl_w(t270, t282, x36);
							}
							let t283 = eq64(x32, splat64(0u64));
							let t284 = splat(88u32);
							let t285 = x5 + t284;
							let t286 = splat(x38);
							let t287 = t285 + t286;
							let t288 = ix_on(t260, t287);
							let t289 = ld_u8(x3 as *const u8, t288, 1);
							let t290 = cne_r(t289, t9);
							let t291 = t283 & t290;
							let t292 = lt64(splat64(1u64), x39);
							let mut t293 = Z4;
							let t294 = t260 & t292;
							let t295 = t260 & !t292;
							{
								t293 = bsl_w(t294, x39, t293);
							}
							{
								let t296 = splat64(1u64);
								t293 = bsl_w(t295, t296, t293);
							}
							let t297 = splat64(2u64) * t293;
							let t298 = ge64(x40, t297);
							let t299 = t291 & t298;
							let t300 = t260 & t299;
							{
								let t301 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
								x37 = bsl_r(t300, t301, x37);
							}
						}
						let t302 = t250 & live;
						let t303 = x38;
						x38 = x38.wrapping_add(1u32);
					}
					let t304 = t222 & x12;
					let mut t305: R<2> = x12;
					if any(&t304) {
						let t306 = lt64(x35, splat64(250u64));
						let t307 = ge64(x32, splat64(250u64));
						let t308 = t306 & t307;
						let t309 = t304 & !t308;
						let mut t310: R<2> = t308;
						if any(&t309) {
							let t311: R<4>;
							let t312 = bits(&t309);
							if t312.count_ones() <= 2 {
								let t313 = words4(x35);
								let mut t314 = [0u32; 16];
								let mut t315 = t312;
								while t315 != 0 {
									let j = t315.trailing_zeros() as usize;
									t315 &= t315 - 1;
									let t316 = ie97479e23b5acb05(l, lid0, splat(u32::MAX), 8u64, (t313[8 + j] as u64) << 32 | t313[j] as u64);
									let t317: u64 = t316;
									t314[j] = t317 as u32;
									t314[8 + j] = (t317 >> 32) as u32;
								}
								t311 = regs4(t314);
							} else {
								let t318 = splat64(8u64);
								t311 = ifa48334e9f5ddb03(l, lid0, t309, t318, x35);
							}
							let t319 = lt64(t311, x32);
							t310 = bsl_r(t309, t319, t310);
						}
						t305 = bsl_r(t304, t310, t305);
					}
					let t320 = t222 & t305;
					{
						let t321 = splat(2u32);
						x27 = bsl_r(t320, t321, x27);
					}
					let t322 = t222 & !t305;
					{
						let t323 = ge64(x36, splat64(250u64));
						let t324 = t323 | x37;
						let t325 = t322 & t324;
						{
							let t326 = splat(1u32);
							x27 = bsl_r(t325, t326, x27);
						}
					}
				}
			}
			let t327 = x5 + t7;
			let t328 = words2(t327);
			stj_u32(live, x27, |j| (x3 as *mut u8).add(t328[j] as usize * 1));
		}
	}
}

/// `fx_checked_here`.
pub(super) unsafe fn i474a265e40a40c8b(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> bool {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(52usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a3: u32 = (x0.wrapping_add(48usize) as *const u32).read_unaligned();
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x2 = (a0.wrapping_add((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x1).wrapping_add(5u32))) as u64) as usize) as *const u32).read_unaligned();
	let mut t0: bool = a1 == 4u32;
	if t0 {
		t0 = a2 == 1u32;
	}
	if t0 {
		let mut t1: bool = x2 == 1u32;
		if t1 {
			t1 = (a0.wrapping_add((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x1).wrapping_add(4u32))) as u64) as usize) as *const u32).read_unaligned() == a3;
		}
		res = t1;
		return res;
	}
	if ((a1) == (4u32)) {
		res = x2 == 3u32;
		return res;
	}
	if ((a1) == (5u32)) {
		res = x2 == 8u32;
		return res;
	}
	res = x2 == 0u32;
	return res;
}

/// `order_passes_more`.
pub(super) unsafe fn i4756511ec015e010(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> bool {
	let mut x7: *const u8 = core::ptr::null();
	let mut x6_108: u32 = 0;
	let mut x6_128: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	let t0 = i8ad9f81663debd9f(l, lid0, splat(u32::MAX), arg0, x1, x2);
	x6_108 = (t0.as_ptr().wrapping_add(108) as *const u32).read_unaligned();
	x6_128 = (t0.as_ptr().wrapping_add(128) as *const u32).read_unaligned();
	x7 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i0ae9de9c8bf4cb17(l, lid0, x7, x6_128, x6_108);
	return res;
}

/// `rl_cell`.
pub(super) unsafe fn i475c2383d8ba51d9(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>, x3: R<2>, x4: R<2>, x5: R<2>) -> R<4> {
	let mut x7: [R<4>; 4] = [Z4; 4];
	let mut x9: [R<2>; 3] = [Z2; 3];
	let mut x8: u32 = 0;
	let mut x6 = Z2;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x6 = i193d88961943e24a(l, lid0, live, x1, x2, x5);
	let t0 = splat(4294967295u32);
	let t1 = cne_r(x6, t0);
	let t2 = live & t1;
	if any(&t2) {
		let t3 = ia4c7ba2e38eb0621(l, lid0, t2, x0, x3, x4, x6);
		res = bsl_w(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		x8 = 0u32;
		loop {
			if !(x8 < 4u32) { break; }
			let t4 = splat(11u32.wrapping_add(x8));
			let t5 = ia4c7ba2e38eb0621(l, lid0, live, x0, x3, x4, t4);
			let t6 = (x8 as u64).wrapping_mul(8u64) as usize / 8;
			x7[t6] = bsl_w(live, t5, x7[t6]);
			let t7 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t8: R<2>;
		let t9 = bits(&live);
		if t9.count_ones() <= 2 {
			let t10 = words4(x1);
			let t11 = words2(x2);
			let mut t12 = [0u32; 8];
			let mut t13 = t9;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t10[8 + j] as u64) << 32 | t10[j] as u64) as usize as *const u8, t11[j], 6u32);
				t12[j] = t14;
			}
			t8 = regs2(t12);
		} else {
			t8 = iac98e9ce7091c25a(l, lid0, live, x1, x2, 6u32);
		}
		let t15 = ia9f39fdde9cc5767(l, lid0, live, x0, t8, &mut x7, &mut x9);
		let t16 = !t15;
		let t17 = live & t16;
		{
			let t18 = splat64(0i64 as u64);
			res = bsl_w(t17, t18, res);
			live = live & !t17;
		}
		if any(&live) {
			let t19: R<4>;
			let t20 = bits(&live);
			if t20.count_ones() <= 2 {
				let t21 = words4(x0);
				let t22 = words2(x9[0]);
				let mut t23 = [0u32; 16];
				let mut t24 = t20;
				while t24 != 0 {
					let j = t24.trailing_zeros() as usize;
					t24 &= t24 - 1;
					let t25 = if760e5411abc21d8(l, lid0, splat(u32::MAX), ((t21[8 + j] as u64) << 32 | t21[j] as u64) as usize as *const u8, t22[j]);
					let t26: u64 = t25 as usize as u64;
					t23[j] = t26 as u32;
					t23[8 + j] = (t26 >> 32) as u32;
				}
				t19 = regs4(t23);
			} else {
				t19 = i09ae6b003498f218(l, lid0, live, x0, x9[0]);
			}
			let t27 = splat(324u32);
			let t28 = x9[1] + t27;
			let t29: R<2> = lo(t28);
			let t30 = t19 + cat_w(t29, Z2);
			let t31 = lda_u32(t30, live);
			let t32 = cat_w(lo(t31), Z2);
			res = bsl_w(live, t32, res);
			live = live & !live;
		}
	}
	res
}

/// `po_admitted`.
pub(super) unsafe fn i476d0f00a2483ac2(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<4>) -> R<2> {
    let a0: u32 = (x0.wrapping_add(40usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x7 = [[0u8; 208]; 8];
	let [mut x8, mut x11, mut x12, mut x13] = [Z2; 4];
	let [mut x4, mut x5, mut x6, mut x9, mut x10] = [Z4; 5];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i193357b29b564204(l, lid0, live, x0, x1b, x1i, x2, x3);
	let t1 = live & t0;
	{
		let t2 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t1, t2, res);
		live = live & !t1;
	}
	if any(&live) {
		let mut t3 = splat(if a0 == 4294967295u32 { u32::MAX } else { 0 });
		if !(((a0) == (4294967295u32))) {
			let t4 = i3979a973b564007c(l, lid0, live, x0, x1b, x1i, x2);
			t3 = !t4;
		}
		let t5 = live & t3;
		{
			let t6 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t5, t6, res);
			live = live & !t5;
		}
		if any(&live) {
			x4 = i03a0909294a60189(l, lid0, live, x0, x1b, x1i, x2);
			let t7 = iota(x1i);
			let t8 = ix_on(live, t7);
			let t9 = ld_u64(x1b as *const u8, t8, 128);
			let t10: R<4>;
			let t11 = bits(&live);
			if t11.count_ones() <= 2 {
				let t12 = words4(t9);
				let mut t13 = [0u32; 16];
				let mut t14 = t11;
				while t14 != 0 {
					let j = t14.trailing_zeros() as usize;
					t14 &= t14 - 1;
					let t15 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, 22u32);
					let t16: u64 = t15 as u64;
					t13[j] = t16 as u32;
					t13[8 + j] = (t16 >> 32) as u32;
				}
				t10 = regs4(t13);
			} else {
				t10 = i655228825d41843c(l, lid0, live, t9, 22u32);
			}
			x5 = t10;
			let t17 = ix_on(live, t7);
			let t18 = ld_u64(x1b as *const u8, t17, 128);
			let t19: R<4>;
			let t20 = bits(&live);
			if t20.count_ones() <= 2 {
				let t21 = words4(t18);
				let mut t22 = [0u32; 16];
				let mut t23 = t20;
				while t23 != 0 {
					let j = t23.trailing_zeros() as usize;
					t23 &= t23 - 1;
					let t24 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), ((t21[8 + j] as u64) << 32 | t21[j] as u64) as usize as *const u8, 23u32);
					let t25: u64 = t24 as u64;
					t22[j] = t25 as u32;
					t22[8 + j] = (t25 >> 32) as u32;
				}
				t19 = regs4(t22);
			} else {
				t19 = i655228825d41843c(l, lid0, live, t18, 23u32);
			}
			x6 = t19;
			let t26 = ix_on(live, t7);
			let t27 = ld_u64(x1b.wrapping_add(24u64 as usize) as *const u8, t26, 128);
			let t28 = ix_on(live, t7);
			let t29 = ld_u64(x1b.wrapping_add(40u64 as usize) as *const u8, t28, 128);
			let t30 = i56a767b4ec2b84cf(l, lid0, live, a1, a0, 0u32, t27, 1u32, t29);
			let t31 = words2(live);
			for j in 0..8 { if t31[j] != 0 { core::ptr::copy(((t30.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x7.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
			x8 = i57f635dfcafdb72d(l, lid0, live, x7.as_mut_ptr() as *const u8, 0u32);
			let mut t32 = live;
			loop {
				let t33 = splat(4294967295u32);
				let t34 = cne_r(x8, t33);
				t32 = t32 & t34;
				if !any(&t32) { break; }
				let mut t35 = Z2;
				let t36 = splat64(a1 as usize as u64);
				let t37 = splat(a0);
				let t38 = splat(2u32);
				let t39 = ib22974c45b223b2c(l, lid0, t32, t36, t37, x8, t38);
				let t40 = ne64(t39, x4);
				let t41 = t32 & t40;
				if any(&t41) {
					t35 = t35 | t41;
				}
				let t42: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t32[r], live[r]), t35[r])));
				if any(&t42) {
					let t43 = splat(3u32);
					x9 = ib22974c45b223b2c(l, lid0, t42, t36, t37, x8, t43);
					let t44 = splat(4u32);
					x10 = ib22974c45b223b2c(l, lid0, t42, t36, t37, x8, t44);
					x11 = eq64(x9, x5);
					let t45 = eq64(x9, x6);
					let mut t46 = Z2;
					let t47 = t42 & t45;
					let t48 = t42 & !t45;
					if any(&t47) {
						let t49 = i294cdbfe190b890a(l, lid0, t47, x0, x1b, x1i, x10, x3);
						let t50: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t49[r])));
						t46 = bsl_r(t47, t50, t46);
					}
					if any(&t48) {
						let t51 = i8020151e07b9562b(l, lid0, t48, x0, x1b, x1i, x2, x3, 1i32 != 0, x11, x10);
						let t52: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t51[r])));
						t46 = bsl_r(t48, t52, t46);
					}
					x12 = tst_r(t46, t46);
					let t53 = i8020151e07b9562b(l, lid0, t42, x0, x1b, x1i, x2, x3, 0i32 != 0, x11, x10);
					let t54 = eq64(x9, x6);
					let t55 = t54 & x12;
					x13 = t53 | t55;
					let t56 = !x12;
					let t57 = t56 & x13;
					let t58 = t42 & t57;
					{
						let t59 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = bsl_r(t58, t59, res);
						live = live & !t58;
					}
				}
				let t60 = t32 & live;
				let t61 = i57f635dfcafdb72d(l, lid0, t60, x7.as_mut_ptr() as *const u8, 0u32);
				x8 = bsl_r(t60, t61, x8);
				t32 = t32 & live;
			}
			if any(&live) {
				let t62 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(live, t62, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `merge_sort_inner`.
pub(super) unsafe fn i477fec7512d350bf(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: *const u8 = core::ptr::null();
	let mut x12_16 = Z2;
	let mut x12_0 = Z4;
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
		let t17 = ix_on(live, t13);
		x12_0 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t17, 64);
		let t18 = addrs_w(x12_0, live);
		let t19 = ix_on(live, t13);
		x12_16 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(16) as *const u8, t19, 64);
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t20 = ix_on(live, t13);
		let t21 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t20, 48);
		let t22 = i64b0ec0dd58aa9b5(l, lid0, live, t11.as_ptr() as *const u8, 0u32, t21, x10);
		let t23 = splat(4u32);
		let t24 = t23 * t22;
		let t25 = x12_16 + t24;
		let t26: R<2> = lo(t25);
		let t27 = x12_0 + cat_w(t26, Z2);
		sta_u32(t27, live, t0);
	}
}

/// `drop_parts_drop_items_inner`.
pub(super) unsafe fn i47822cd146c5195d(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i47ee47e1a735a2b7(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i47ee47e1a735a2b7(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `consolidate_encruns_inner`.
pub(super) unsafe fn i47888cb39c5f26aa(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t20 = i67fb54258533faf9(l, lid0, live, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x13, t19.as_ptr() as *const u8, 0u32);
		id444f7ec7de6f59e(l, lid0, live, t20.as_ptr() as *const u8, 0u32, x10);
	}
}

/// `fx_of`.
pub(super) unsafe fn i47995c72704be100(l: &Launch, lid0: u32, k: R<2>, arg1: *const u8, x1: *const u8, x2: R<4>, x3: u32, x4: u32, x5: u32, x6: R<4>) -> [[u8; 56]; 8] {
	let mut x7_0: *const u8 = core::ptr::null();
	let mut x7_8: *const u8 = core::ptr::null();
	let mut x7_32: u32 = 0;
	let mut x7_36: u32 = 0;
	let mut x7_40: u32 = 0;
	let mut x7_44: u32 = 0;
	let mut x7_48: u32 = 0;
	let mut x7_52: u32 = 0;
	let [mut x7_16, mut x7_24] = [Z4; 2];
	let mut live = k;
	let mut res: [[u8; 56]; 8] = [[0u8; 56]; 8];
	if !any(&live) { return res; }
	x7_0 = arg1;
	x7_8 = x1;
	x7_16 = x2;
	let t0 = addrs_w(x7_16, live);
	x7_24 = x6;
	let t1 = addrs_w(x7_24, live);
	x7_32 = x3;
	x7_36 = x4;
	x7_40 = (x1.wrapping_add(352usize) as *const u32).read_unaligned();
	x7_44 = (x1.wrapping_add(364usize) as *const u32).read_unaligned();
	x7_48 = (x1.wrapping_add(368usize) as *const u32).read_unaligned();
	x7_52 = x5;
	let mut t2 = [[0u8; 56]; 8];
	let t3 = words4(x7_16);
	let t4 = words4(x7_24);
	for j in 0..8 { (t2[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x7_0); (t2[j].as_mut_ptr().add(8) as *mut *const u8).write_unaligned(x7_8); (t2[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned(((t3[8 + j] as u64) << 32 | t3[j] as u64) as usize as *const u8); (t2[j].as_mut_ptr().add(24) as *mut *const u8).write_unaligned(((t4[8 + j] as u64) << 32 | t4[j] as u64) as usize as *const u8); (t2[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x7_32); (t2[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(x7_36); (t2[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(x7_40); (t2[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(x7_44); (t2[j].as_mut_ptr().add(48) as *mut u32).write_unaligned(x7_48); (t2[j].as_mut_ptr().add(52) as *mut u32).write_unaligned(x7_52); }
	for j in 0..8 { { res[j] = (((t2.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56)) as *const [u8; 56]).read_unaligned(); } }
	return res;
}

/// `ic_lower_bound`.
pub(super) unsafe fn i47ada9de22539ade(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>) -> R<2> {
	let [mut x2, mut x3, mut x4] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	x2 = Z2;
	x3 = ia91eaf7b013fae08(l, lid0, live, x0);
	let mut t0 = live;
	loop {
		let t1 = clt_r(x2, x3);
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let t2 = x2 + x3;
		x4 = R(core::array::from_fn(|r| vshlq_u32(t2[r], vdupq_n_s32(-1))));
		let t3: R<4>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let t5 = words4(x0);
			let t6 = words2(x4);
			let mut t7 = [0u32; 16];
			let mut t8 = t4;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i858d8ff0e83197a8(l, lid0, splat(u32::MAX), ((t5[8 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, t6[j]);
				let t10: u64 = t9 as u64;
				t7[j] = t10 as u32;
				t7[8 + j] = (t10 >> 32) as u32;
			}
			t3 = regs4(t7);
		} else {
			t3 = i9429ea1a8ac414d9(l, lid0, t0, x0, x4);
		}
		let t11 = lt64s(t3, x1);
		let t12 = t0 & t11;
		{
			let t13 = splat(1u32);
			let t14 = x4 + t13;
			x2 = bsl_r(t12, t14, x2);
		}
		let t15 = t0 & !t11;
		{
			x3 = bsl_r(t15, x4, x3);
		}
	}
	res = x2;
	return res;
}

/// `drop_parts_drop_items_n`.
#[inline]
pub(super) unsafe fn i47ee47e1a735a2b7(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `wv_single`.
pub(super) unsafe fn i481991158d741d5b(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> R<2> {
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z2;
	x2 = i4d09d2c046d1e3a3(l, lid0, live, x0, x1);
	let t0 = Z2;
	let t1 = ceq_r(x2, t0);
	let t2 = splat(5u32);
	let t3 = ceq_r(x2, t2);
	let t4 = t1 | t3;
	let t5 = splat(6u32);
	let t6 = ceq_r(x2, t5);
	let t7 = t4 | t6;
	let t8 = splat(10u32);
	let t9 = ceq_r(x2, t8);
	let t10 = t7 | t9;
	let t11 = splat(11u32);
	let t12 = ceq_r(x2, t11);
	res = t10 | t12;
	return res;
}

/// `wv_gfind`.
#[inline(never)]
pub(super) unsafe fn i481b73bb92b24b93(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: *const u8, x8: R<2>, x9: R<2>, x10: R<2>, x11: R<2>, x12: u32, x13: u32) -> R<2> {
	let mut x14: u32 = 0;
	let mut x16: u32 = 0;
	let [mut x15, mut x17] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x14 = (x7.wrapping_add(328usize) as *const u32).read_unaligned().wrapping_sub(1u32);
	let t0 = i3134c1b8ee87f7b7(l, lid0, live, arg0, x1, x2, x3, x4, x5, x6, x8, x9, x10, x11);
	let t1 = splat(x14);
	x15 = t0 & t1;
	x16 = 0u32;
	let mut t2 = live;
	loop {
		let t3 = splat(if x16 <= x14 { u32::MAX } else { 0 });
		t2 = t2 & t3;
		if !any(&t2) { break; }
		let t4: R<2>;
		let t5 = bits(&t2);
		if t5.count_ones() <= 2 {
			let t6 = words2(x15);
			let mut t7 = [0u32; 8];
			let mut t8 = t5;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i8822c234cfc1ffca(l, lid0, splat(u32::MAX), x7, t6[j], 0u32);
				t7[j] = t9;
			}
			t4 = regs2(t7);
		} else {
			t4 = i31d303d93b7d97e8(l, lid0, t2, x7, x15, 0u32);
		}
		let t10 = ix_on(t2, t4);
		x17 = ld_u32(x7 as *const u8, t10, 1);
		let t11 = Z2;
		let t12 = ceq_r(x17, t11);
		let t13 = t2 & t12;
		{
			let t14 = splat(4294967295u32);
			res = bsl_r(t13, t14, res);
			live = live & !t13;
		}
		let t15 = t2 & live;
		if any(&t15) {
			let t16 = splat(1u32);
			let t17 = x17 - t16;
			let t18 = if25b6f338647ab31(l, lid0, t15, arg0, x1, x2, x3, x4, x5, x6, x8, x9, x10, x11, t17, x12, x13);
			let t19 = t15 & t18;
			{
				res = bsl_r(t19, x15, res);
				live = live & !t19;
			}
			let t20 = t15 & live;
			if any(&t20) {
				let t21 = x15 + t16;
				let t22 = splat(x14);
				x15 = t21 & t22;
			}
		}
		let t23 = t2 & live;
		let t24 = x16;
		x16 = x16.wrapping_add(1u32);
		t2 = t2 & live;
	}
	if any(&live) {
		let t25 = splat(4294967295u32);
		res = bsl_r(live, t25, res);
		live = live & !live;
	}
	res
}

/// `by_cols`.
pub(super) unsafe fn i4826cab66bce2f14(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>) -> R<2> {
    let a0: u32 = (x0.wrapping_add(96usize) as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let [mut x4, mut x5] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if x3 < a0 { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let t2: u32 = (x0.wrapping_add(80usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		let t3 = splat(t2);
		x4 = i594446d77c34e6b4(l, lid0, t0, x0, x1, t3);
		let t4: u32 = (x0.wrapping_add(80usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		let t5 = splat(t4);
		x5 = i594446d77c34e6b4(l, lid0, t0, x0, x2, t5);
		let t6 = ne64(x4, x5);
		let t7 = t0 & t6;
		{
			let t8 = lt64s(x4, x5);
			res = bsl_r(t7, t8, res);
			live = live & !t7;
		}
		let t9 = t0 & live;
		let t10 = x3;
		x3 = x3.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t11 = clt_r(x1, x2);
		res = bsl_r(live, t11, res);
		live = live & !live;
	}
	res
}

/// `chains_scan_items_n`.
#[inline]
pub(super) unsafe fn i4842ca45fcc05a3d(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `ix_ordered`.
#[inline]
pub(super) unsafe fn i484e05a42db164fa(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let t0 = i7742afe5b101574c(l, lid0, live, x0, x1, x2);
	res = (x0.wrapping_add((t0.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() != 0u32;
	return res;
}

/// `wv_gcand`.
#[inline]
pub(super) unsafe fn i488a5356ac379b52(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>, x3: u32) -> R<2> {
	let [mut x4, mut x5, mut x6] = [Z2; 3];
	let [mut x7, mut x8] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	let t0 = iae392f945d2abb10(l, lid0, live, x0, x1, x2, x3, &mut x4, &mut x7, &mut x5, &mut x8, &mut x6);
	res = x6;
	return res;
}

/// `ukl_stc_u64`.
pub(super) unsafe fn i488ccdf68f33ad5e(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: R<4>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat64(x0 as usize as u64) + x1;
	let t1 = splat(7u32);
	let t2 = lo(t0) & t1;
	let t3 = Z2;
	let t4 = ceq_r(t2, t3);
	let t5: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if 1i32 != 0 { u32::MAX } else { 0 }), t4[r])));
	let t6 = live & t5;
	{
		let t7 = cat_w(t6, t6);
		let t8 = x1 & t7;
		let t9 = splat64(x0 as usize as u64) + t8;
		sta_u64(t9, t6, x2);
	}
	let t10 = live & !t5;
	{
		let t11 = bits(&t10);
		if t11.count_ones() <= 2 {
			let t12 = words4(x1);
			let t13 = words4(x2);
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				i4eeba803173490f2(l, lid0, splat(u32::MAX), x0, (t12[8 + j] as u64) << 32 | t12[j] as u64, (t13[8 + j] as u64) << 32 | t13[j] as u64, 64u32);
			}
		} else {
			ia6dfdb76760e17b9(l, lid0, t10, x0, x1, x2, 64u32);
		}
	}
}

/// `parts_put`.
#[inline]
pub(super) unsafe fn i48e67b186993ebd1(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: i64) {
	let mut live = k;
	if !any(&live) { return; }
	(x0.wrapping_add((336u32.wrapping_add(8u32.wrapping_mul(x1)) as u64) as usize) as *mut i64).write_unaligned(x2);
}

/// `wv_formed`.
pub(super) unsafe fn i48f3b61a419923fc(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> R<2> {
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9] = [Z2; 8];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(x0 as usize as u64);
	x2 = ic4722b9aa74024dd(l, lid0, live, t0, x1);
	let t1 = splat(20u32);
	let t2 = x2 + t1;
	let t3 = ix_on(live, t2);
	x3 = ld_u32(x0 as *const u8, t3, 1);
	let t4 = splat(4u32);
	let t5 = ceq_r(x3, t4);
	let t6 = splat(6u32);
	let t7 = ceq_r(x3, t6);
	x4 = t5 | t7;
	let t8 = splat(8u32);
	let t9 = ceq_r(x3, t8);
	let t10 = splat(9u32);
	let t11 = ceq_r(x3, t10);
	let t12 = t9 | t11;
	let t13 = splat(10u32);
	let t14 = ceq_r(x3, t13);
	let t15 = t12 | t14;
	let t16 = splat(11u32);
	let t17 = ceq_r(x3, t16);
	x5 = t15 | t17;
	let t18 = !x4;
	let t19 = !x5;
	let t20 = t18 & t19;
	let t21 = live & t20;
	{
		let t22 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t21, t22, res);
		live = live & !t21;
	}
	if any(&live) {
		let t23 = x2 + t8;
		let t24 = ix_on(live, t23);
		x6 = ld_u32(x0 as *const u8, t24, 1);
		let t25 = splat(36u32);
		let t26 = x2 + t25;
		let t27 = ix_on(live, t26);
		x7 = ld_u32(x0 as *const u8, t27, 1);
		let t28 = splat(2147483648u32);
		let t29 = x6 & t28;
		let t30 = Z2;
		let t31 = ceq_r(t29, t30);
		let t32 = live & t31;
		{
			let t33 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t32, t33, res);
			live = live & !t32;
		}
		if any(&live) {
			let t34 = splat(24u32);
			let t35 = t34 * x7;
			let t36 = splat(2560u32);
			let t37 = t36 + t35;
			let t38 = t37 + t1;
			let t39 = ix_on(live, t38);
			let t40 = ld_u32(x0 as *const u8, t39, 1);
			let t41 = splat(255u32);
			let t42 = x6 & t41;
			let t43: R<2> = R(core::array::from_fn(|r| vshlq_u32(t42[r], vdupq_n_s32(-2))));
			let t44 = t40 + t43;
			let t45 = splat(184u32);
			let t46 = t45 * t44;
			let t47 = splat((x0.wrapping_add(584usize) as *const u32).read_unaligned());
			x8 = t47 + t46;
			let t48 = splat(48u32);
			let t49 = x8 + t48;
			let t50 = ix_on(live, t49);
			let t51 = ld_u32(x0 as *const u8, t50, 1);
			let t52 = splat(1u32);
			x9 = ceq_r(t51, t52);
			let mut t53 = Z2;
			let t54 = live & x5;
			let t55 = live & !x5;
			{
				let t56: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(x9[r])));
				t53 = bsl_r(t54, t56, t53);
			}
			if any(&t55) {
				let t57 = !x9;
				let t58 = splat(16u32);
				let t59 = x2 + t58;
				let t60 = ix_on(t55, t59);
				let t61 = ld_u32(x0 as *const u8, t60, 1);
				let t62 = splat(4294967295u32);
				let t63 = cne_r(t61, t62);
				let t64 = t57 | t63;
				let t65: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t64[r])));
				t53 = bsl_r(t55, t65, t53);
			}
			let t66 = tst_r(t53, t53);
			res = bsl_r(live, t66, res);
			live = live & !live;
		}
	}
	res
}

/// `layer_part`.
pub(super) unsafe fn i491086509b327e99(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>) -> R<2> {
	let [mut x2, mut x3, mut x4, mut x5] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 80);
	x2 = ied1a1717c6a5b3c8(l, lid0, live, t2);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 80);
	x3 = iab637e69ae2fad5d(l, lid0, live, t4);
	x4 = x3;
	let mut t5 = live;
	loop {
		let t6 = clt_r(x2, x3);
		t5 = t5 & t6;
		if !any(&t5) { break; }
		let t7 = x2 + x3;
		x5 = R(core::array::from_fn(|r| vshlq_u32(t7[r], vdupq_n_s32(-1))));
		let t8 = ix_on(t5, t0);
		let t9 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t8, 80);
		let t10: R<4>;
		let t11 = bits(&t5);
		if t11.count_ones() <= 2 {
			let t12 = words4(t9);
			let t13 = words2(x5);
			let mut t14 = [0u32; 16];
			let mut t15 = t11;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, t13[j], 0u32);
				t14[j] = vgetq_lane_u32::<0>(t16[0]);
				t14[8 + j] = vgetq_lane_u32::<0>(t16[2]);
			}
			t10 = regs4(t14);
		} else {
			let t17 = Z2;
			t10 = iafb2cfadabd7f763(l, lid0, t5, t9, x5, t17);
		}
		let t18 = lt64s(t10, x1);
		let t19 = t5 & t18;
		{
			let t20 = splat(1u32);
			let t21 = x5 + t20;
			x2 = bsl_r(t19, t21, x2);
		}
		let t22 = t5 & !t18;
		{
			x3 = bsl_r(t22, x5, x3);
		}
	}
	let t23 = clt_r(x2, x4);
	let t24 = live & t23;
	let mut t25: R<2> = t23;
	if any(&t24) {
		let t26 = ix_on(t24, t0);
		let t27 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t26, 80);
		let t28: R<4>;
		let t29 = bits(&t24);
		if t29.count_ones() <= 2 {
			let t30 = words4(t27);
			let t31 = words2(x2);
			let mut t32 = [0u32; 16];
			let mut t33 = t29;
			while t33 != 0 {
				let j = t33.trailing_zeros() as usize;
				t33 &= t33 - 1;
				let t34 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), ((t30[8 + j] as u64) << 32 | t30[j] as u64) as usize as *const u8, t31[j], 0u32);
				t32[j] = vgetq_lane_u32::<0>(t34[0]);
				t32[8 + j] = vgetq_lane_u32::<0>(t34[2]);
			}
			t28 = regs4(t32);
		} else {
			let t35 = Z2;
			t28 = iafb2cfadabd7f763(l, lid0, t24, t27, x2, t35);
		}
		let t36 = eq64(t28, x1);
		t25 = bsl_r(t24, t36, t25);
	}
	let mut t37 = Z2;
	let t38 = live & t25;
	let t39 = live & !t25;
	{
		t37 = bsl_r(t38, x2, t37);
	}
	{
		let t40 = splat(4294967295u32);
		t37 = bsl_r(t39, t40, t37);
	}
	res = t37;
	return res;
}

/// `consolidate_enckeys_items_n`.
pub(super) unsafe fn i494c2b49e2845308(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_76: u32 = 0;
	let mut x9_92: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = idd32b09375fe1f49(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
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

/// `i128_bottom`.
pub(super) unsafe fn i49603c8a2b0ca8f2(l: &Launch, lid0: u32, k: R<2>) -> [u8; 16] {
	let mut x0_0: u64 = 0;
	let mut x0_8: i64 = 0;
	let mut live = k;
	let mut res: [u8; 16] = [0u8; 16];
	if !any(&live) { return res; }
	x0_0 = 0u64;
	x0_8 = (-9223372036854775807i64).wrapping_sub(1i64);
	let mut t0 = [0u8; 16];
	(t0.as_mut_ptr().add(0) as *mut u64).write_unaligned(x0_0);
	(t0.as_mut_ptr().add(8) as *mut i64).write_unaligned(x0_8);
	res = (t0.as_ptr() as *const [u8; 16]).read_unaligned();
	return res;
}

/// `consolidate_encsum_items_inner`.
pub(super) unsafe fn i498c52d40fffafd2(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i90b50608b272300f(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i90b50608b272300f(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

