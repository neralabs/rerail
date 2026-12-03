//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `k0_pass_header_inner`.
pub(super) unsafe fn iae9dd12445b0e8cb(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut live = splat(u32::MAX);
	let t0 = i65583c3ee345b74b(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	x30 = i1cd563c92c82b2cd(l, lid0, arg5, ph, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i4c2ae06c35142095(l, lid0, arg5, ph, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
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
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((0u32) as u32)) & (1u32))) != 0) {
			let t12 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t12.wrapping_add(344usize) as *mut u32).write_unaligned(3u32);
			let t13 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t13.wrapping_add(348usize) as *mut u32).write_unaligned(0u32);
			let t14 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t14.wrapping_add(352usize) as *mut u32).write_unaligned(0u32);
			let t15 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t15.wrapping_add(356usize) as *mut u32).write_unaligned(0u32);
			let t16 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t16.wrapping_add(360usize) as *mut u32).write_unaligned(0u32);
			let t17 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t17.wrapping_add(364usize) as *mut u32).write_unaligned(0u32);
			let t18 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t18.wrapping_add(368usize) as *mut u32).write_unaligned(0u32);
			let t19 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t19.wrapping_add(372usize) as *mut u32).write_unaligned(0u32);
			let t20 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t20.wrapping_add(376usize) as *mut u32).write_unaligned(0u32);
			let t21 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t21.wrapping_add(380usize) as *mut u32).write_unaligned(0u32);
			let t22 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t22.wrapping_add(384usize) as *mut u32).write_unaligned(0u32);
			let t23 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t23.wrapping_add(388usize) as *mut u32).write_unaligned(0u32);
			let t24 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t24.wrapping_add(392usize) as *mut u32).write_unaligned(131328u32);
			let t25 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t25.wrapping_add(396usize) as *mut u32).write_unaligned(0u32);
			let t26 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t26.wrapping_add(400usize) as *mut u32).write_unaligned(0u32);
			let t27 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t27.wrapping_add(404usize) as *mut u32).write_unaligned(0u32);
			let t28 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t28.wrapping_add(408usize) as *mut u32).write_unaligned(0u32);
			let t29 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t29.wrapping_add(412usize) as *mut u32).write_unaligned(0u32);
			let t30 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t30.wrapping_add(416usize) as *mut u32).write_unaligned(0u32);
			let t31 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t31.wrapping_add(420usize) as *mut u32).write_unaligned(0u32);
			let t32 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t32.wrapping_add(424usize) as *mut u32).write_unaligned(0u32);
			let t33 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t33.wrapping_add(428usize) as *mut u32).write_unaligned(0u32);
			let t34 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t34.wrapping_add(432usize) as *mut u32).write_unaligned(0u32);
			let t35 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t35.wrapping_add(436usize) as *mut u32).write_unaligned(0u32);
			let t36 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t36.wrapping_add(440usize) as *mut u32).write_unaligned(0u32);
			let t37 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t37.wrapping_add(444usize) as *mut u32).write_unaligned(0u32);
			let t38 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t38.wrapping_add(448usize) as *mut u32).write_unaligned(0u32);
			let t39 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t39.wrapping_add(452usize) as *mut u32).write_unaligned(0u32);
			let t40 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t40.wrapping_add(456usize) as *mut u32).write_unaligned(0u32);
			let t41 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t41.wrapping_add(460usize) as *mut u32).write_unaligned(0u32);
			let t42 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t42.wrapping_add(464usize) as *mut u32).write_unaligned(0u32);
			let t43 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t43.wrapping_add(468usize) as *mut u32).write_unaligned(0u32);
			let t44 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t45 = idfa1a83c27d7ed48(l, lid0, live, (t0.as_ptr() as *const *const u8).read_unaligned(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i5c7cd7c2f9ad3af6(l, lid0, live, t44, (t45.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((1u32) as u32)) & (1u32))) != 0) {
			let t46 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t46.wrapping_add(344usize) as *mut u32).write_unaligned(6u32);
			let t47 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t47.wrapping_add(348usize) as *mut u32).write_unaligned(0u32);
			let t48 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t48.wrapping_add(352usize) as *mut u32).write_unaligned(0u32);
			let t49 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t49.wrapping_add(356usize) as *mut u32).write_unaligned(0u32);
			let t50 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t50.wrapping_add(360usize) as *mut u32).write_unaligned(0u32);
			let t51 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t51.wrapping_add(364usize) as *mut u32).write_unaligned(0u32);
			let t52 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t52.wrapping_add(368usize) as *mut u32).write_unaligned(0u32);
			let t53 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t53.wrapping_add(372usize) as *mut u32).write_unaligned(0u32);
			let t54 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t54.wrapping_add(376usize) as *mut u32).write_unaligned(0u32);
			let t55 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t55.wrapping_add(380usize) as *mut u32).write_unaligned(0u32);
			let t56 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t56.wrapping_add(384usize) as *mut u32).write_unaligned(0u32);
			let t57 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t57.wrapping_add(388usize) as *mut u32).write_unaligned(0u32);
			let t58 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t58.wrapping_add(392usize) as *mut u32).write_unaligned(50462976u32);
			let t59 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t59.wrapping_add(396usize) as *mut u32).write_unaligned(1284u32);
			let t60 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t60.wrapping_add(400usize) as *mut u32).write_unaligned(0u32);
			let t61 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t61.wrapping_add(404usize) as *mut u32).write_unaligned(0u32);
			let t62 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t62.wrapping_add(408usize) as *mut u32).write_unaligned(0u32);
			let t63 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t63.wrapping_add(412usize) as *mut u32).write_unaligned(0u32);
			let t64 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t64.wrapping_add(416usize) as *mut u32).write_unaligned(0u32);
			let t65 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t65.wrapping_add(420usize) as *mut u32).write_unaligned(0u32);
			let t66 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t66.wrapping_add(424usize) as *mut u32).write_unaligned(0u32);
			let t67 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t67.wrapping_add(428usize) as *mut u32).write_unaligned(0u32);
			let t68 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t68.wrapping_add(432usize) as *mut u32).write_unaligned(0u32);
			let t69 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t69.wrapping_add(436usize) as *mut u32).write_unaligned(0u32);
			let t70 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t70.wrapping_add(440usize) as *mut u32).write_unaligned(0u32);
			let t71 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t71.wrapping_add(444usize) as *mut u32).write_unaligned(0u32);
			let t72 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t72.wrapping_add(448usize) as *mut u32).write_unaligned(0u32);
			let t73 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t73.wrapping_add(452usize) as *mut u32).write_unaligned(0u32);
			let t74 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t74.wrapping_add(456usize) as *mut u32).write_unaligned(0u32);
			let t75 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t75.wrapping_add(460usize) as *mut u32).write_unaligned(0u32);
			let t76 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t76.wrapping_add(464usize) as *mut u32).write_unaligned(0u32);
			let t77 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t77.wrapping_add(468usize) as *mut u32).write_unaligned(0u32);
			let t78 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t79 = idfa1a83c27d7ed48(l, lid0, live, (t0.as_ptr() as *const *const u8).read_unaligned(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i5c7cd7c2f9ad3af6(l, lid0, live, t78, (t79.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((2u32) as u32)) & (1u32))) != 0) {
			let t80 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t80.wrapping_add(344usize) as *mut u32).write_unaligned(6u32);
			let t81 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t81.wrapping_add(348usize) as *mut u32).write_unaligned(0u32);
			let t82 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t82.wrapping_add(352usize) as *mut u32).write_unaligned(0u32);
			let t83 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t83.wrapping_add(356usize) as *mut u32).write_unaligned(0u32);
			let t84 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t84.wrapping_add(360usize) as *mut u32).write_unaligned(0u32);
			let t85 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t85.wrapping_add(364usize) as *mut u32).write_unaligned(0u32);
			let t86 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t86.wrapping_add(368usize) as *mut u32).write_unaligned(0u32);
			let t87 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t87.wrapping_add(372usize) as *mut u32).write_unaligned(0u32);
			let t88 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t88.wrapping_add(376usize) as *mut u32).write_unaligned(0u32);
			let t89 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t89.wrapping_add(380usize) as *mut u32).write_unaligned(0u32);
			let t90 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t90.wrapping_add(384usize) as *mut u32).write_unaligned(0u32);
			let t91 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t91.wrapping_add(388usize) as *mut u32).write_unaligned(0u32);
			let t92 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t92.wrapping_add(392usize) as *mut u32).write_unaligned(50462976u32);
			let t93 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t93.wrapping_add(396usize) as *mut u32).write_unaligned(1284u32);
			let t94 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t94.wrapping_add(400usize) as *mut u32).write_unaligned(0u32);
			let t95 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t95.wrapping_add(404usize) as *mut u32).write_unaligned(0u32);
			let t96 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t96.wrapping_add(408usize) as *mut u32).write_unaligned(0u32);
			let t97 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t97.wrapping_add(412usize) as *mut u32).write_unaligned(0u32);
			let t98 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t98.wrapping_add(416usize) as *mut u32).write_unaligned(0u32);
			let t99 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t99.wrapping_add(420usize) as *mut u32).write_unaligned(0u32);
			let t100 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t100.wrapping_add(424usize) as *mut u32).write_unaligned(0u32);
			let t101 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t101.wrapping_add(428usize) as *mut u32).write_unaligned(0u32);
			let t102 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t102.wrapping_add(432usize) as *mut u32).write_unaligned(0u32);
			let t103 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t103.wrapping_add(436usize) as *mut u32).write_unaligned(0u32);
			let t104 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t104.wrapping_add(440usize) as *mut u32).write_unaligned(0u32);
			let t105 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t105.wrapping_add(444usize) as *mut u32).write_unaligned(0u32);
			let t106 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t106.wrapping_add(448usize) as *mut u32).write_unaligned(0u32);
			let t107 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t107.wrapping_add(452usize) as *mut u32).write_unaligned(0u32);
			let t108 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t108.wrapping_add(456usize) as *mut u32).write_unaligned(0u32);
			let t109 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t109.wrapping_add(460usize) as *mut u32).write_unaligned(0u32);
			let t110 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t110.wrapping_add(464usize) as *mut u32).write_unaligned(0u32);
			let t111 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t111.wrapping_add(468usize) as *mut u32).write_unaligned(0u32);
			let t112 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t113 = idfa1a83c27d7ed48(l, lid0, live, (t0.as_ptr() as *const *const u8).read_unaligned(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i5c7cd7c2f9ad3af6(l, lid0, live, t112, (t113.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((3u32) as u32)) & (1u32))) != 0) {
			let t114 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t114.wrapping_add(344usize) as *mut u32).write_unaligned(3u32);
			let t115 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t115.wrapping_add(348usize) as *mut u32).write_unaligned(0u32);
			let t116 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t116.wrapping_add(352usize) as *mut u32).write_unaligned(0u32);
			let t117 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t117.wrapping_add(356usize) as *mut u32).write_unaligned(0u32);
			let t118 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t118.wrapping_add(360usize) as *mut u32).write_unaligned(0u32);
			let t119 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t119.wrapping_add(364usize) as *mut u32).write_unaligned(0u32);
			let t120 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t120.wrapping_add(368usize) as *mut u32).write_unaligned(0u32);
			let t121 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t121.wrapping_add(372usize) as *mut u32).write_unaligned(0u32);
			let t122 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t122.wrapping_add(376usize) as *mut u32).write_unaligned(0u32);
			let t123 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t123.wrapping_add(380usize) as *mut u32).write_unaligned(0u32);
			let t124 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t124.wrapping_add(384usize) as *mut u32).write_unaligned(0u32);
			let t125 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t125.wrapping_add(388usize) as *mut u32).write_unaligned(0u32);
			let t126 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t126.wrapping_add(392usize) as *mut u32).write_unaligned(131328u32);
			let t127 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t127.wrapping_add(396usize) as *mut u32).write_unaligned(0u32);
			let t128 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t128.wrapping_add(400usize) as *mut u32).write_unaligned(0u32);
			let t129 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t129.wrapping_add(404usize) as *mut u32).write_unaligned(0u32);
			let t130 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t130.wrapping_add(408usize) as *mut u32).write_unaligned(0u32);
			let t131 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t131.wrapping_add(412usize) as *mut u32).write_unaligned(0u32);
			let t132 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t132.wrapping_add(416usize) as *mut u32).write_unaligned(0u32);
			let t133 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t133.wrapping_add(420usize) as *mut u32).write_unaligned(0u32);
			let t134 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t134.wrapping_add(424usize) as *mut u32).write_unaligned(0u32);
			let t135 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t135.wrapping_add(428usize) as *mut u32).write_unaligned(0u32);
			let t136 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t136.wrapping_add(432usize) as *mut u32).write_unaligned(0u32);
			let t137 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t137.wrapping_add(436usize) as *mut u32).write_unaligned(0u32);
			let t138 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t138.wrapping_add(440usize) as *mut u32).write_unaligned(0u32);
			let t139 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t139.wrapping_add(444usize) as *mut u32).write_unaligned(0u32);
			let t140 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t140.wrapping_add(448usize) as *mut u32).write_unaligned(0u32);
			let t141 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t141.wrapping_add(452usize) as *mut u32).write_unaligned(0u32);
			let t142 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t142.wrapping_add(456usize) as *mut u32).write_unaligned(0u32);
			let t143 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t143.wrapping_add(460usize) as *mut u32).write_unaligned(0u32);
			let t144 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t144.wrapping_add(464usize) as *mut u32).write_unaligned(0u32);
			let t145 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t145.wrapping_add(468usize) as *mut u32).write_unaligned(0u32);
			let t146 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t147 = idfa1a83c27d7ed48(l, lid0, live, (t0.as_ptr() as *const *const u8).read_unaligned(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i5c7cd7c2f9ad3af6(l, lid0, live, t146, (t147.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((4u32) as u32)) & (1u32))) != 0) {
			let t148 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t148.wrapping_add(344usize) as *mut u32).write_unaligned(3u32);
			let t149 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t149.wrapping_add(348usize) as *mut u32).write_unaligned(0u32);
			let t150 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t150.wrapping_add(352usize) as *mut u32).write_unaligned(0u32);
			let t151 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t151.wrapping_add(356usize) as *mut u32).write_unaligned(0u32);
			let t152 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t152.wrapping_add(360usize) as *mut u32).write_unaligned(0u32);
			let t153 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t153.wrapping_add(364usize) as *mut u32).write_unaligned(0u32);
			let t154 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t154.wrapping_add(368usize) as *mut u32).write_unaligned(0u32);
			let t155 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t155.wrapping_add(372usize) as *mut u32).write_unaligned(0u32);
			let t156 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t156.wrapping_add(376usize) as *mut u32).write_unaligned(0u32);
			let t157 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t157.wrapping_add(380usize) as *mut u32).write_unaligned(0u32);
			let t158 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t158.wrapping_add(384usize) as *mut u32).write_unaligned(0u32);
			let t159 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t159.wrapping_add(388usize) as *mut u32).write_unaligned(0u32);
			let t160 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t160.wrapping_add(392usize) as *mut u32).write_unaligned(131328u32);
			let t161 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t161.wrapping_add(396usize) as *mut u32).write_unaligned(0u32);
			let t162 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t162.wrapping_add(400usize) as *mut u32).write_unaligned(0u32);
			let t163 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t163.wrapping_add(404usize) as *mut u32).write_unaligned(0u32);
			let t164 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t164.wrapping_add(408usize) as *mut u32).write_unaligned(0u32);
			let t165 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t165.wrapping_add(412usize) as *mut u32).write_unaligned(0u32);
			let t166 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t166.wrapping_add(416usize) as *mut u32).write_unaligned(0u32);
			let t167 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t167.wrapping_add(420usize) as *mut u32).write_unaligned(0u32);
			let t168 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t168.wrapping_add(424usize) as *mut u32).write_unaligned(0u32);
			let t169 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t169.wrapping_add(428usize) as *mut u32).write_unaligned(0u32);
			let t170 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t170.wrapping_add(432usize) as *mut u32).write_unaligned(0u32);
			let t171 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t171.wrapping_add(436usize) as *mut u32).write_unaligned(0u32);
			let t172 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t172.wrapping_add(440usize) as *mut u32).write_unaligned(0u32);
			let t173 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t173.wrapping_add(444usize) as *mut u32).write_unaligned(0u32);
			let t174 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t174.wrapping_add(448usize) as *mut u32).write_unaligned(0u32);
			let t175 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t175.wrapping_add(452usize) as *mut u32).write_unaligned(0u32);
			let t176 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t176.wrapping_add(456usize) as *mut u32).write_unaligned(0u32);
			let t177 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t177.wrapping_add(460usize) as *mut u32).write_unaligned(0u32);
			let t178 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t178.wrapping_add(464usize) as *mut u32).write_unaligned(0u32);
			let t179 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t179.wrapping_add(468usize) as *mut u32).write_unaligned(0u32);
			let t180 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t181 = idfa1a83c27d7ed48(l, lid0, live, (t0.as_ptr() as *const *const u8).read_unaligned(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i5c7cd7c2f9ad3af6(l, lid0, live, t180, (t181.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((5u32) as u32)) & (1u32))) != 0) {
			let t182 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t182.wrapping_add(344usize) as *mut u32).write_unaligned(3u32);
			let t183 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t183.wrapping_add(348usize) as *mut u32).write_unaligned(0u32);
			let t184 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t184.wrapping_add(352usize) as *mut u32).write_unaligned(0u32);
			let t185 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t185.wrapping_add(356usize) as *mut u32).write_unaligned(0u32);
			let t186 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t186.wrapping_add(360usize) as *mut u32).write_unaligned(0u32);
			let t187 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t187.wrapping_add(364usize) as *mut u32).write_unaligned(0u32);
			let t188 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t188.wrapping_add(368usize) as *mut u32).write_unaligned(0u32);
			let t189 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t189.wrapping_add(372usize) as *mut u32).write_unaligned(0u32);
			let t190 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t190.wrapping_add(376usize) as *mut u32).write_unaligned(65536u32);
			let t191 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t191.wrapping_add(380usize) as *mut u32).write_unaligned(0u32);
			let t192 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t192.wrapping_add(384usize) as *mut u32).write_unaligned(0u32);
			let t193 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t193.wrapping_add(388usize) as *mut u32).write_unaligned(0u32);
			let t194 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t194.wrapping_add(392usize) as *mut u32).write_unaligned(131328u32);
			let t195 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t195.wrapping_add(396usize) as *mut u32).write_unaligned(0u32);
			let t196 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t196.wrapping_add(400usize) as *mut u32).write_unaligned(0u32);
			let t197 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t197.wrapping_add(404usize) as *mut u32).write_unaligned(0u32);
			let t198 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t198.wrapping_add(408usize) as *mut u32).write_unaligned(0u32);
			let t199 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t199.wrapping_add(412usize) as *mut u32).write_unaligned(0u32);
			let t200 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t200.wrapping_add(416usize) as *mut u32).write_unaligned(0u32);
			let t201 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t201.wrapping_add(420usize) as *mut u32).write_unaligned(0u32);
			let t202 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t202.wrapping_add(424usize) as *mut u32).write_unaligned(0u32);
			let t203 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t203.wrapping_add(428usize) as *mut u32).write_unaligned(0u32);
			let t204 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t204.wrapping_add(432usize) as *mut u32).write_unaligned(0u32);
			let t205 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t205.wrapping_add(436usize) as *mut u32).write_unaligned(0u32);
			let t206 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t206.wrapping_add(440usize) as *mut u32).write_unaligned(0u32);
			let t207 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t207.wrapping_add(444usize) as *mut u32).write_unaligned(0u32);
			let t208 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t208.wrapping_add(448usize) as *mut u32).write_unaligned(0u32);
			let t209 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t209.wrapping_add(452usize) as *mut u32).write_unaligned(0u32);
			let t210 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t210.wrapping_add(456usize) as *mut u32).write_unaligned(0u32);
			let t211 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t211.wrapping_add(460usize) as *mut u32).write_unaligned(0u32);
			let t212 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t212.wrapping_add(464usize) as *mut u32).write_unaligned(0u32);
			let t213 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t213.wrapping_add(468usize) as *mut u32).write_unaligned(0u32);
			let t214 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t215 = idfa1a83c27d7ed48(l, lid0, live, (t0.as_ptr() as *const *const u8).read_unaligned(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i5c7cd7c2f9ad3af6(l, lid0, live, t214, (t215.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((6u32) as u32)) & (1u32))) != 0) {
			let t216 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t216.wrapping_add(344usize) as *mut u32).write_unaligned(2u32);
			let t217 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t217.wrapping_add(348usize) as *mut u32).write_unaligned(0u32);
			let t218 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t218.wrapping_add(352usize) as *mut u32).write_unaligned(0u32);
			let t219 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t219.wrapping_add(356usize) as *mut u32).write_unaligned(0u32);
			let t220 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t220.wrapping_add(360usize) as *mut u32).write_unaligned(0u32);
			let t221 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t221.wrapping_add(364usize) as *mut u32).write_unaligned(0u32);
			let t222 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t222.wrapping_add(368usize) as *mut u32).write_unaligned(0u32);
			let t223 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t223.wrapping_add(372usize) as *mut u32).write_unaligned(0u32);
			let t224 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t224.wrapping_add(376usize) as *mut u32).write_unaligned(0u32);
			let t225 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t225.wrapping_add(380usize) as *mut u32).write_unaligned(0u32);
			let t226 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t226.wrapping_add(384usize) as *mut u32).write_unaligned(0u32);
			let t227 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t227.wrapping_add(388usize) as *mut u32).write_unaligned(0u32);
			let t228 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t228.wrapping_add(392usize) as *mut u32).write_unaligned(256u32);
			let t229 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t229.wrapping_add(396usize) as *mut u32).write_unaligned(0u32);
			let t230 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t230.wrapping_add(400usize) as *mut u32).write_unaligned(0u32);
			let t231 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t231.wrapping_add(404usize) as *mut u32).write_unaligned(0u32);
			let t232 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t232.wrapping_add(408usize) as *mut u32).write_unaligned(0u32);
			let t233 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t233.wrapping_add(412usize) as *mut u32).write_unaligned(0u32);
			let t234 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t234.wrapping_add(416usize) as *mut u32).write_unaligned(0u32);
			let t235 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t235.wrapping_add(420usize) as *mut u32).write_unaligned(0u32);
			let t236 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t236.wrapping_add(424usize) as *mut u32).write_unaligned(0u32);
			let t237 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t237.wrapping_add(428usize) as *mut u32).write_unaligned(0u32);
			let t238 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t238.wrapping_add(432usize) as *mut u32).write_unaligned(0u32);
			let t239 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t239.wrapping_add(436usize) as *mut u32).write_unaligned(0u32);
			let t240 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t240.wrapping_add(440usize) as *mut u32).write_unaligned(0u32);
			let t241 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t241.wrapping_add(444usize) as *mut u32).write_unaligned(0u32);
			let t242 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t242.wrapping_add(448usize) as *mut u32).write_unaligned(0u32);
			let t243 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t243.wrapping_add(452usize) as *mut u32).write_unaligned(0u32);
			let t244 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t244.wrapping_add(456usize) as *mut u32).write_unaligned(0u32);
			let t245 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t245.wrapping_add(460usize) as *mut u32).write_unaligned(0u32);
			let t246 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t246.wrapping_add(464usize) as *mut u32).write_unaligned(0u32);
			let t247 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t247.wrapping_add(468usize) as *mut u32).write_unaligned(0u32);
			let t248 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t249 = idfa1a83c27d7ed48(l, lid0, live, (t0.as_ptr() as *const *const u8).read_unaligned(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i5c7cd7c2f9ad3af6(l, lid0, live, t248, (t249.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((7u32) as u32)) & (1u32))) != 0) {
			let t250 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t250.wrapping_add(344usize) as *mut u32).write_unaligned(2u32);
			let t251 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t251.wrapping_add(348usize) as *mut u32).write_unaligned(0u32);
			let t252 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t252.wrapping_add(352usize) as *mut u32).write_unaligned(0u32);
			let t253 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t253.wrapping_add(356usize) as *mut u32).write_unaligned(0u32);
			let t254 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t254.wrapping_add(360usize) as *mut u32).write_unaligned(0u32);
			let t255 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t255.wrapping_add(364usize) as *mut u32).write_unaligned(0u32);
			let t256 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t256.wrapping_add(368usize) as *mut u32).write_unaligned(0u32);
			let t257 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t257.wrapping_add(372usize) as *mut u32).write_unaligned(0u32);
			let t258 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t258.wrapping_add(376usize) as *mut u32).write_unaligned(0u32);
			let t259 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t259.wrapping_add(380usize) as *mut u32).write_unaligned(0u32);
			let t260 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t260.wrapping_add(384usize) as *mut u32).write_unaligned(0u32);
			let t261 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t261.wrapping_add(388usize) as *mut u32).write_unaligned(0u32);
			let t262 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t262.wrapping_add(392usize) as *mut u32).write_unaligned(256u32);
			let t263 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t263.wrapping_add(396usize) as *mut u32).write_unaligned(0u32);
			let t264 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t264.wrapping_add(400usize) as *mut u32).write_unaligned(0u32);
			let t265 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t265.wrapping_add(404usize) as *mut u32).write_unaligned(0u32);
			let t266 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t266.wrapping_add(408usize) as *mut u32).write_unaligned(0u32);
			let t267 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t267.wrapping_add(412usize) as *mut u32).write_unaligned(0u32);
			let t268 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t268.wrapping_add(416usize) as *mut u32).write_unaligned(0u32);
			let t269 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t269.wrapping_add(420usize) as *mut u32).write_unaligned(0u32);
			let t270 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t270.wrapping_add(424usize) as *mut u32).write_unaligned(0u32);
			let t271 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t271.wrapping_add(428usize) as *mut u32).write_unaligned(0u32);
			let t272 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t272.wrapping_add(432usize) as *mut u32).write_unaligned(0u32);
			let t273 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t273.wrapping_add(436usize) as *mut u32).write_unaligned(0u32);
			let t274 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t274.wrapping_add(440usize) as *mut u32).write_unaligned(0u32);
			let t275 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t275.wrapping_add(444usize) as *mut u32).write_unaligned(0u32);
			let t276 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t276.wrapping_add(448usize) as *mut u32).write_unaligned(0u32);
			let t277 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t277.wrapping_add(452usize) as *mut u32).write_unaligned(0u32);
			let t278 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t278.wrapping_add(456usize) as *mut u32).write_unaligned(0u32);
			let t279 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t279.wrapping_add(460usize) as *mut u32).write_unaligned(0u32);
			let t280 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t280.wrapping_add(464usize) as *mut u32).write_unaligned(0u32);
			let t281 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t281.wrapping_add(468usize) as *mut u32).write_unaligned(0u32);
			let t282 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t283 = idfa1a83c27d7ed48(l, lid0, live, (t0.as_ptr() as *const *const u8).read_unaligned(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i5c7cd7c2f9ad3af6(l, lid0, live, t282, (t283.wrapping_add(24usize) as *const u64).read_unaligned());
		}
	}
}

/// `k0_own`.
pub(super) unsafe fn iaea155dbcabd9965(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = i69825a8425b8a772(l, lid0, live, x0, x1);
	let mut t0: bool = x2 != 4294967295u32;
	if t0 {
		t0 = (x0.wrapping_add((x2.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned() == 8u32;
	}
	let t1: u32;
	if t0 {
		t1 = x2;
	} else {
		t1 = 4294967295u32;
	}
	res = t1;
	return res;
}

/// `probe_col`.
#[inline]
pub(super) unsafe fn iaeb9ff0a51ffc48c(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = ((x0.wrapping_add(280usize) as *const u64).read_unaligned().wrapping_shr((4u32.wrapping_mul(x1) as u64) as u32) as u32) & 15u32;
	return res;
}

/// `consolidate_encwords_inner`.
pub(super) unsafe fn iaf4056c18459c854(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: *const u8 = core::ptr::null();
	let mut x36: u32 = 0;
	let mut live = splat(u32::MAX);
	let t0 = i65583c3ee345b74b(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	x30 = i1cd563c92c82b2cd(l, lid0, arg5, ph, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i4c2ae06c35142095(l, lid0, arg5, ph, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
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
		let t12 = i8b7ca0d1cd88d51d(l, lid0, live, t0.as_ptr(), arg1, arg2, 1i32 != 0);
		let t13 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t12.as_ptr() as *const u8).wrapping_add(204u64 as usize) as *const u8, t15, 208);
		let t17 = ia57580007c500a69(l, lid0, live, t13, t16);
		x35 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t19 = i85c279888c4e1613(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t20 = i5935b28153691759(l, lid0, live, t18, t12.as_ptr() as *const u8, 0u32, t19);
		let t21 = ia683930e0f316f52(l, lid0, live, t12.as_ptr() as *const u8, 0u32, t17.as_ptr() as *const u8, 0u32, x35, t20.as_ptr() as *const u8, 0u32);
		iaabee2a2a3ed90af(l, lid0, live, t21.as_ptr() as *const u8, 0u32, x35, x32);
	}
}

/// `wv_run_walk`.
pub(super) unsafe fn iaf752cd4d604e316(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: bool, x4: R<4>, x5: R<2>, mut x6: R<2>) -> R<2> {
	let mut x12: u32 = 0;
	let mut x15: u32 = 0;
	let [mut x7, mut x10, mut x11, mut x13, mut x14, mut x16, mut x17, mut x18, mut x19, mut x20] = [Z2; 10];
	let [mut x8, mut x9] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(208u64 as usize).wrapping_add(8u64 as usize) as *const u8, t1, 256);
	let t3 = t2 + splat64(360u64);
	x7 = lda_u32(t3, live);
	let t4 = Z2;
	let t5 = ceq_r(x7, t4);
	let t6 = live & t5;
	{
		res = bsl_r(t6, x6, res);
		live = live & !t6;
	}
	if any(&live) {
		let t7 = ix_on(live, t0);
		x8 = ld_u64(x0b.wrapping_add(208u64 as usize).wrapping_add(16u64 as usize) as *const u8, t7, 256);
		let t8 = addrs_w(x8, live);
		let t9: R<4>;
		let t10 = bits(&live);
		if t10.count_ones() <= 2 {
			let t11 = words2(x2);
			let mut t12 = [0u32; 16];
			let mut t13 = t10;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14: *const u8 = (x0b.wrapping_add(208u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256));
				let t15 = ice4b29b35e9a9851(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t14, t11[j]);
				let t16: u64 = t15 as usize as u64;
				t12[j] = t16 as u32;
				t12[8 + j] = (t16 >> 32) as u32;
			}
			t9 = regs4(t12);
		} else {
			t9 = i81cebc37b9e827ea(l, lid0, live, x0b, x0i, x0b.wrapping_add(208u64 as usize), x0i, x2);
		}
		x9 = t9;
		let t17 = addrs_w(x9, live);
		let t18 = ix_on(live, t0);
		let t19 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t18, 256);
		let t20: R<2>;
		let t21 = bits(&live);
		if t21.count_ones() <= 2 {
			let t22 = words4(t19);
			let t23 = words2(x1);
			let mut t24 = [0u32; 8];
			let mut t25 = t21;
			while t25 != 0 {
				let j = t25.trailing_zeros() as usize;
				t25 &= t25 - 1;
				let t26 = i5c98f649f3f9f57b(l, lid0, splat(u32::MAX), ((t22[8 + j] as u64) << 32 | t22[j] as u64) as usize as *const u8, t23[j]);
				t24[j] = vgetq_lane_u32::<0>(t26[0]);
			}
			t20 = regs2(t24);
		} else {
			t20 = ife986f66a3317ca9(l, lid0, live, t19, x1);
		}
		x10 = t20;
		let t27 = splat(4294967295u32);
		x11 = t27;
		x12 = 0u32;
		let t28: R<2>;
		let t29 = bits(&live);
		if t29.count_ones() <= 2 {
			let t30 = words2(x7);
			let mut t31 = [0u32; 8];
			let mut t32 = t29;
			while t32 != 0 {
				let j = t32.trailing_zeros() as usize;
				t32 &= t32 - 1;
				let t33 = ifecf60dd9925c101(l, lid0, splat(u32::MAX), t30[j]);
				t31[j] = t33;
			}
			t28 = regs2(t31);
		} else {
			t28 = i74cc5bcae0ac2465(l, lid0, live, x7);
		}
		let t34: R<2> = lo(t28);
		let t35 = x8 + cat_w(t34, Z2);
		x13 = lda_u32(t35, live);
		let mut t36 = live;
		loop {
			let t37 = splat(x12);
			let t38 = clt_r(t37, x13);
			let t39 = ceq_r(x11, t27);
			let t40 = t38 & t39;
			t36 = t36 & t40;
			if !any(&t36) { break; }
			let t41: R<2>;
			let t42 = bits(&t36);
			if t42.count_ones() <= 2 {
				let t43 = words4(x8);
				let t44 = words2(x7);
				let mut t45 = [0u32; 8];
				let mut t46 = t42;
				while t46 != 0 {
					let j = t46.trailing_zeros() as usize;
					t46 &= t46 - 1;
					let t47 = i69957f11a11cb526(l, lid0, splat(u32::MAX), ((t43[8 + j] as u64) << 32 | t43[j] as u64) as usize as *const u8, t44[j], x12, 0u32);
					t45[j] = t47;
				}
				t41 = regs2(t45);
			} else {
				let t48 = splat(x12);
				t41 = i67c4fd54a45ab1bb(l, lid0, t36, x8, x7, t48, 0u32);
			}
			let t49 = ceq_r(t41, x2);
			let t50 = t36 & t49;
			let mut t51: R<2> = t49;
			if any(&t50) {
				let t52: R<2>;
				let t53 = bits(&t50);
				if t53.count_ones() <= 2 {
					let t54 = words4(x8);
					let t55 = words2(x7);
					let mut t56 = [0u32; 8];
					let mut t57 = t53;
					while t57 != 0 {
						let j = t57.trailing_zeros() as usize;
						t57 &= t57 - 1;
						let t58 = i69957f11a11cb526(l, lid0, splat(u32::MAX), ((t54[8 + j] as u64) << 32 | t54[j] as u64) as usize as *const u8, t55[j], x12, 1u32);
						t56[j] = t58;
					}
					t52 = regs2(t56);
				} else {
					let t59 = splat(x12);
					t52 = i67c4fd54a45ab1bb(l, lid0, t50, x8, x7, t59, 1u32);
				}
				let t60 = ceq_r(t52, x10);
				t51 = bsl_r(t50, t60, t51);
			}
			let t61 = t36 & t51;
			{
				let t62 = splat(x12);
				x11 = bsl_r(t61, t62, x11);
			}
			let t63 = t36 & live;
			let t64 = x12;
			x12 = x12.wrapping_add(1u32);
		}
		let t65 = ceq_r(x11, t27);
		let t66 = live & t65;
		{
			res = bsl_r(t66, x6, res);
			live = live & !t66;
		}
		if any(&live) {
			let t67: R<2> = R(core::array::from_fn(|r| vshlq_u32(x10[r], vdupq_n_s32((8u32 & 31) as i32))));
			let t68 = x2 | t67;
			let t69 = splat(2654435769u32);
			x14 = t69 ^ t68;
			x15 = 0u32;
			let mut t70 = live;
			loop {
				let t71 = ix_on(t70, t0);
				let t72 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t71, 256);
				let t73: R<2>;
				let t74 = bits(&t70);
				if t74.count_ones() <= 2 {
					let t75 = words4(t72);
					let t76 = words2(x1);
					let mut t77 = [0u32; 8];
					let mut t78 = t74;
					while t78 != 0 {
						let j = t78.trailing_zeros() as usize;
						t78 &= t78 - 1;
						let t79 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), ((t75[8 + j] as u64) << 32 | t75[j] as u64) as usize as *const u8, t76[j]);
						t77[j] = t79;
					}
					t73 = regs2(t77);
				} else {
					t73 = icbe997ebadc373c4(l, lid0, t70, t72, x1);
				}
				let t80 = splat(x15);
				let t81 = clt_r(t80, t73);
				t70 = t70 & t81;
				if !any(&t70) { break; }
				let t82: R<2> = R(core::array::from_fn(|r| vshlq_u32(x10[r], vnegq_s32(vdupq_n_s32((x15 & 31) as i32)))));
				let t83 = splat(1u32);
				let t84 = t82 & t83;
				let t85 = cne_r(t84, t4);
				let t86 = t70 & t85;
				if any(&t86) {
					let t87: R<2>;
					let t88 = bits(&t86);
					if t88.count_ones() <= 2 {
						let t89 = words2(x1);
						let mut t90 = [0u32; 8];
						let mut t91 = t88;
						while t91 != 0 {
							let j = t91.trailing_zeros() as usize;
							t91 &= t91 - 1;
							let t92 = i810d499c41928af9(l, lid0, splat(u32::MAX), t89[j], x15);
							t90[j] = t92;
						}
						t87 = regs2(t90);
					} else {
						let t93 = splat(x15);
						t87 = ia1359a0fdae0f49b(l, lid0, t86, x1, t93);
					}
					let t94 = ie52f37ce569ac964(l, lid0, t86, x0b, x0i, t87);
					let t95: R<2>;
					let t96 = bits(&t86);
					if t96.count_ones() <= 2 {
						let t97 = words2(x14);
						let t98 = words4(t94);
						let mut t99 = [0u32; 8];
						let mut t100 = t96;
						while t100 != 0 {
							let j = t100.trailing_zeros() as usize;
							t100 &= t100 - 1;
							let t101 = if3e6ac3194b83575(l, lid0, splat(u32::MAX), t97[j], ((t98[8 + j] as u64) << 32 | t98[j] as u64) as i64);
							t99[j] = t101;
						}
						t95 = regs2(t99);
					} else {
						t95 = i025fb9e8d7c8f80d(l, lid0, t86, x14, t94);
					}
					x14 = bsl_r(t86, t95, x14);
				}
				let t102 = t70 & live;
				let t103 = x15;
				x15 = x15.wrapping_add(1u32);
			}
			let t104: R<2> = R(core::array::from_fn(|r| vshlq_u32(x14[r], vnegq_s32(vdupq_n_s32((15u32 & 31) as i32)))));
			x14 = x14 ^ t104;
			let t105: R<2>;
			let t106 = bits(&live);
			if t106.count_ones() <= 2 {
				let t107 = words4(x9);
				let mut t108 = [0u32; 8];
				let mut t109 = t106;
				while t109 != 0 {
					let j = t109.trailing_zeros() as usize;
					t109 &= t109 - 1;
					let t110 = i41f7a573c6422e95(l, lid0, splat(u32::MAX), ((t107[8 + j] as u64) << 32 | t107[j] as u64) as usize as *const u8);
					t108[j] = t110;
				}
				t105 = regs2(t108);
			} else {
				t105 = i61236e0dd72aa90f(l, lid0, live, x9);
			}
			let t111 = splat(1u32);
			x16 = t105 - t111;
			let t112: R<2>;
			let t113 = bits(&live);
			if t113.count_ones() <= 2 {
				let t114 = words4(x8);
				let t115 = words2(x7);
				let t116 = words2(x11);
				let mut t117 = [0u32; 8];
				let mut t118 = t113;
				while t118 != 0 {
					let j = t118.trailing_zeros() as usize;
					t118 &= t118 - 1;
					let t119 = i69957f11a11cb526(l, lid0, splat(u32::MAX), ((t114[8 + j] as u64) << 32 | t114[j] as u64) as usize as *const u8, t115[j], t116[j], 4u32);
					t117[j] = t119;
				}
				t112 = regs2(t117);
			} else {
				t112 = i67c4fd54a45ab1bb(l, lid0, live, x8, x7, x11, 4u32);
			}
			x17 = t112;
			let t120: R<2>;
			let t121 = bits(&live);
			if t121.count_ones() <= 2 {
				let t122 = words4(x8);
				let t123 = words2(x7);
				let t124 = words2(x11);
				let mut t125 = [0u32; 8];
				let mut t126 = t121;
				while t126 != 0 {
					let j = t126.trailing_zeros() as usize;
					t126 &= t126 - 1;
					let t127 = i69957f11a11cb526(l, lid0, splat(u32::MAX), ((t122[8 + j] as u64) << 32 | t122[j] as u64) as usize as *const u8, t123[j], t124[j], 3u32);
					t125[j] = t127;
				}
				t120 = regs2(t125);
			} else {
				t120 = i67c4fd54a45ab1bb(l, lid0, live, x8, x7, x11, 3u32);
			}
			let t128: R<2>;
			let t129 = bits(&live);
			if t129.count_ones() <= 2 {
				let t130 = words4(x8);
				let t131 = words2(x7);
				let t132 = words2(x11);
				let mut t133 = [0u32; 8];
				let mut t134 = t129;
				while t134 != 0 {
					let j = t134.trailing_zeros() as usize;
					t134 &= t134 - 1;
					let t135 = i69957f11a11cb526(l, lid0, splat(u32::MAX), ((t130[8 + j] as u64) << 32 | t130[j] as u64) as usize as *const u8, t131[j], t132[j], 2u32);
					t133[j] = t135;
				}
				t128 = regs2(t133);
			} else {
				t128 = i67c4fd54a45ab1bb(l, lid0, live, x8, x7, x11, 2u32);
			}
			let t136 = t128 - t111;
			let t137 = x14 & t136;
			let t138 = splat(4u32);
			let t139 = t138 * t137;
			x18 = t120 + t139;
			let t140: R<2> = lo(x18);
			let t141 = x8 + cat_w(t140, Z2);
			x19 = lda_u32(t141, live);
			let mut t142 = live;
			loop {
				let t143 = cne_r(x19, t4);
				t142 = t142 & t143;
				if !any(&t142) { break; }
				let mut t144 = Z2;
				x20 = x19 - t111;
				let t145: R<2>;
				let t146 = bits(&t142);
				if t146.count_ones() <= 2 {
					let t147 = words4(x9);
					let t148 = words2(x20);
					let mut t149 = [0u32; 8];
					let mut t150 = t146;
					while t150 != 0 {
						let j = t150.trailing_zeros() as usize;
						t150 &= t150 - 1;
						let t151 = i529b6981f76f2f69(l, lid0, splat(u32::MAX), ((t147[8 + j] as u64) << 32 | t147[j] as u64) as usize as *const u8, t148[j]);
						t149[j] = t151 as u32;
					}
					t145 = regs2(t149);
				} else {
					t145 = i3a9a1e2bf6fa96be(l, lid0, t142, x9, x20);
				}
				let t152 = splat(0i32 as u32);
				let t153: R<2> = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(t145[r]), vreinterpretq_s32_u32(t152[r]))));
				let t154 = t142 & t153;
				if any(&t154) {
					t144 = t144 | t154;
				}
				let t155: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t142[r], live[r]), t144[r])));
				if any(&t155) {
					let t156: R<2>;
					let t157 = bits(&t155);
					if t157.count_ones() <= 2 {
						let mut t158 = [0u32; 8];
						let mut t159 = t157;
						while t159 != 0 {
							let j = t159.trailing_zeros() as usize;
							t159 &= t159 - 1;
							let t160: *const u8 = (x0b.wrapping_add(208u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256));
							let t161 = i18605706a9b4bec2(l, lid0, splat(u32::MAX), t160);
							t158[j] = if t161 { u32::MAX } else { 0 };
						}
						t156 = regs2(t158);
					} else {
						t156 = i4cfbcaa922c48da8(l, lid0, t155, x0b.wrapping_add(208u64 as usize), x0i);
					}
					let t162 = t155 & t156;
					let mut t163: R<2> = t156;
					if any(&t162) {
						let t164: R<4>;
						let t165 = bits(&t162);
						if t165.count_ones() <= 2 {
							let t166 = words4(x9);
							let t167 = words2(x20);
							let t168 = words2(x16);
							let mut t169 = [0u32; 16];
							let mut t170 = t165;
							while t170 != 0 {
								let j = t170.trailing_zeros() as usize;
								t170 &= t170 - 1;
								let t171 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t166[8 + j] as u64) << 32 | t166[j] as u64) as usize as *const u8, t167[j], t168[j]);
								let t172: u64 = t171 as u64;
								t169[j] = t172 as u32;
								t169[8 + j] = (t172 >> 32) as u32;
							}
							t164 = regs4(t169);
						} else {
							t164 = i1c5ec8f209decd30(l, lid0, t162, x9, x20, x16);
						}
						let t173 = ix_on(t162, t0);
						let t174 = ld_u32(x0b.wrapping_add(208u64 as usize).wrapping_add(40u64 as usize) as *const u8, t173, 256);
						let t175: R<2> = lo(t174);
						let t176 = ge64s(t164, cat_w(t175, Z2));
						t163 = bsl_r(t162, t176, t163);
					}
					let t177 = t155 & t163;
					if any(&t177) {
						t144 = t144 | t177;
					}
					let t178: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t155[r], live[r]), t144[r])));
					if any(&t178) {
						let t179 = id4d5c15fffc92359(l, lid0, t178, x0b, x0i, x1, x9, x20);
						let t180 = !t179;
						let t181 = t178 & t180;
						if any(&t181) {
							t144 = t144 | t181;
						}
						let t182: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t178[r], live[r]), t144[r])));
						if any(&t182) {
							let t183 = splat(2147483648u32);
							let t184 = x20 | t183;
							let t185: R<2>;
							let t186 = bits(&t182);
							if t186.count_ones() <= 2 {
								let t187 = words2(x1);
								let t188 = words2(t184);
								let t189 = words4(x4);
								let t190 = words2(x5);
								let t191 = words2(x6);
								let mut t192 = [0u32; 8];
								let mut t193 = t186;
								while t193 != 0 {
									let j = t193.trailing_zeros() as usize;
									t193 &= t193 - 1;
									let t194 = i38699e63da90d485(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256)), t187[j], t188[j], 1i32, ((t189[8 + j] as u64) << 32 | t189[j] as u64) as usize as *const u8, t190[j], t191[j]);
									t192[j] = t194;
								}
								t185 = regs2(t192);
							} else {
								let t195 = splat(1i32 as u32);
								t185 = i245dd7727f7d567e(l, lid0, t182, x0b, x0i, x1, t184, t195, x4, x5, x6);
							}
							x6 = bsl_r(t182, t185, x6);
							if x3 {
								res = bsl_r(t182, x6, res);
								live = live & !t182;
							}
						}
					}
				}
				let t196 = t142 & live;
				if any(&t196) {
					let t197 = x19 - t111;
					let t198 = t138 * t197;
					let t199 = x17 + t198;
					let t200: R<2> = lo(t199);
					let t201 = x8 + cat_w(t200, Z2);
					let t202 = lda_u32(t201, t196);
					x19 = bsl_r(t196, t202, x19);
				}
				t142 = t142 & live;
			}
			if any(&live) {
				res = bsl_r(live, x6, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `clif_f17_end`.
pub(super) unsafe fn iaf9fc2a421d43610(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: R<4>, x3: R<2>) -> R<2> {
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = i1a0d0984e6c2c5b1(l, lid0, live, x0, &mut (*x1), x2, x3);
	let t0 = i2394f5a42475abc8(l, lid0, live, x0, &mut (*x1), x2, x3);
	let t1 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_max::<u32, _, _, _, 8>(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(t0)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(x4)))));
	let t2 = (92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize;
	res = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 8>(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(t1)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(*((*x1)[t2 / 8].as_mut_ptr().add((t2 % 8 / 4) * 2) as *mut R<2>))))));
	return res;
}

/// `clif_f16_slot`.
#[inline]
pub(super) unsafe fn iafa1a62fb97fe48c(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	res = i3f505f35f6f2e1c1(l, lid0, live, x0, x1, x2, 0u32, x3);
	return res;
}

/// `member_kills`.
pub(super) unsafe fn iafd0534e1f83b5a6(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<4>, x3: R<2>) -> R<2> {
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
		let t7 = i78d14f7cdcb26625(l, lid0, t5, x0b, x0i, x1b, x1i, x3);
		let t8 = splat(0i32 as u32);
		let t9: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(t7[r]), vreinterpretq_s32_u32(t8[r]))));
		let t10: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t9[r])));
		t4 = bsl_r(t5, t10, t4);
	}
	if any(&t6) {
		let t11 = i41f1cc4cc1655881(l, lid0, t6, x0b, x0i, x2, x3);
		let t12: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t11[r])));
		t4 = bsl_r(t6, t12, t4);
	}
	res = tst_r(t4, t4);
	return res;
}

/// `wv_level`.
pub(super) unsafe fn ib0749fa96de01af9(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3b: *const u8, x3i: u32, x4: *const u8, x5: u32) -> R<4> {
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
	let t10 = ie133f43d11991e23(l, lid0, live, x0, x1, x2, x4, t1, x3b, x3i);
	x9 = splat64(0i64 as u64);
	x10 = 0u32;
	let mut t11 = live;
	let mut t12 = Z2;
	loop {
		let t13 = splat(x10);
		let t14 = clt_r(t13, x7);
		t11 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t11[r], t12[r]), t14[r])));
		if !any(&t11) { break; }
		let mut t15 = Z2;
		let t16: R<2>;
		let t17 = bits(&t11);
		if t17.count_ones() <= 2 {
			let t18 = words2(x6);
			let mut t19 = [0u32; 8];
			let mut t20 = t17;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = ice037572c33bfb1c(l, lid0, splat(u32::MAX), x1, t18[j], x10);
				t19[j] = t21;
			}
			t16 = regs2(t19);
		} else {
			let t22 = splat64(x1 as usize as u64);
			let t23 = splat(x10);
			t16 = i5ad524bd31389b49(l, lid0, t11, t22, x6, t23);
		}
		x11 = t16;
		let t24: R<2>;
		let t25 = bits(&t11);
		if t25.count_ones() <= 2 {
			let t26 = words2(x11);
			let mut t27 = [0u32; 8];
			let mut t28 = t25;
			while t28 != 0 {
				let j = t28.trailing_zeros() as usize;
				t28 &= t28 - 1;
				let t29 = if0a5a4c89b79c623(l, lid0, splat(u32::MAX), x1, t26[j]);
				t27[j] = t29;
			}
			t24 = regs2(t27);
		} else {
			let t30 = splat64(x1 as usize as u64);
			t24 = i57573a10148c7564(l, lid0, t11, t30, x11);
		}
		let t31: R<2>;
		let t32 = bits(&t11);
		if t32.count_ones() <= 2 {
			let t33 = words2(t24);
			let mut t34 = [0u32; 8];
			let mut t35 = t32;
			while t35 != 0 {
				let j = t35.trailing_zeros() as usize;
				t35 &= t35 - 1;
				let t36 = i3abc32d4dd4c7f9e(l, lid0, splat(u32::MAX), t33[j]);
				t34[j] = if t36 { u32::MAX } else { 0 };
			}
			t31 = regs2(t34);
		} else {
			t31 = i9bf1d2051ef4eca5(l, lid0, t11, t24);
		}
		let t37 = t11 & t31;
		if any(&t37) {
			t12 = t12 | t37;
		}
		let t38: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t11[r], live[r]), t12[r]), t15[r])));
		if any(&t38) {
			let t39: R<2>;
			let t40 = bits(&t38);
			if t40.count_ones() <= 2 {
				let t41 = words2(x11);
				let mut t42 = [0u32; 8];
				let mut t43 = t40;
				while t43 != 0 {
					let j = t43.trailing_zeros() as usize;
					t43 &= t43 - 1;
					let t44 = ia8c1ceacce0f0c69(l, lid0, splat(u32::MAX), x1, t41[j]);
					t42[j] = t44;
				}
				t39 = regs2(t42);
			} else {
				let t45 = splat64(x1 as usize as u64);
				t39 = ic0feac778f5355a9(l, lid0, t38, t45, x11);
			}
			let t46 = splat(4294967295u32);
			let t47 = ceq_r(t39, t46);
			let t48 = t38 & !t47;
			let mut t49: R<2> = t47;
			if any(&t48) {
				let t50: R<2>;
				let t51 = bits(&t48);
				if t51.count_ones() <= 2 {
					let t52 = words2(x11);
					let mut t53 = [0u32; 8];
					let mut t54 = t51;
					while t54 != 0 {
						let j = t54.trailing_zeros() as usize;
						t54 &= t54 - 1;
						let t55 = ifb066e14d7cc12e7(l, lid0, splat(u32::MAX), x1, t52[j]);
						t53[j] = t55;
					}
					t50 = regs2(t53);
				} else {
					let t56 = splat64(x1 as usize as u64);
					t50 = i64766a7a4af7cd88(l, lid0, t48, t56, x11);
				}
				let t57 = splat(255u32);
				let t58 = cne_r(t50, t57);
				t49 = bsl_r(t48, t58, t49);
			}
			let t59 = t38 & !t49;
			let mut t60: R<2> = t49;
			if any(&t59) {
				let t61: R<2>;
				let t62 = bits(&t59);
				if t62.count_ones() <= 2 {
					let t63 = words2(x11);
					let mut t64 = [0u32; 8];
					let mut t65 = t62;
					while t65 != 0 {
						let j = t65.trailing_zeros() as usize;
						t65 &= t65 - 1;
						let t66 = if0a5a4c89b79c623(l, lid0, splat(u32::MAX), x1, t63[j]);
						t64[j] = t66;
					}
					t61 = regs2(t64);
				} else {
					let t67 = splat64(x1 as usize as u64);
					t61 = i57573a10148c7564(l, lid0, t59, t67, x11);
				}
				let t68 = splat(7u32);
				let t69 = ceq_r(t61, t68);
				t60 = bsl_r(t59, t69, t60);
			}
			let t70 = t38 & t60;
			if any(&t70) {
				t15 = t15 | t70;
			}
			let t71: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t38[r], live[r]), t12[r]), t15[r])));
			if any(&t71) {
				let t72: R<2>;
				let t73 = bits(&t71);
				if t73.count_ones() <= 2 {
					let t74 = words2(x11);
					let mut t75 = [0u32; 8];
					let mut t76 = t73;
					while t76 != 0 {
						let j = t76.trailing_zeros() as usize;
						t76 &= t76 - 1;
						let t77 = i363b06b5ed58c25c(l, lid0, splat(u32::MAX), x1, t74[j]);
						t75[j] = t77;
					}
					t72 = regs2(t75);
				} else {
					let t78 = splat64(x1 as usize as u64);
					t72 = id903ea0259d66032(l, lid0, t71, t78, x11);
				}
				let t79: R<2>;
				let t80 = bits(&t71);
				if t80.count_ones() <= 2 {
					let t81 = words2(t72);
					let mut t82 = [0u32; 8];
					let mut t83 = t80;
					while t83 != 0 {
						let j = t83.trailing_zeros() as usize;
						t83 &= t83 - 1;
						let t84 = i2b9699e1792e407b(l, lid0, splat(u32::MAX), x2, t81[j]);
						t82[j] = vgetq_lane_u32::<0>(t84[0]);
					}
					t79 = regs2(t82);
				} else {
					let t85 = splat64(x2 as usize as u64);
					t79 = i1a46d011370c78c3(l, lid0, t71, t85, t72);
				}
				x12 = t79;
				let t86 = ceq_r(x12, t46);
				let t87 = t71 & !t86;
				let mut t88: R<2> = t86;
				if any(&t87) {
					let t89: R<2>;
					let t90 = bits(&t87);
					if t90.count_ones() <= 2 {
						let t91 = words2(x12);
						let mut t92 = [0u32; 8];
						let mut t93 = t90;
						while t93 != 0 {
							let j = t93.trailing_zeros() as usize;
							t93 &= t93 - 1;
							let t94 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x2, t91[j], 4u32);
							t92[j] = t94;
						}
						t89 = regs2(t92);
					} else {
						let t95 = splat64(x2 as usize as u64);
						t89 = iac98e9ce7091c25a(l, lid0, t87, t95, x12, 4u32);
					}
					let t96 = ceq_r(t89, t46);
					t88 = bsl_r(t87, t96, t88);
				}
				let t97 = t71 & !t88;
				let mut t98: R<2> = t88;
				if any(&t97) {
					let t99: R<2>;
					let t100 = bits(&t97);
					if t100.count_ones() <= 2 {
						let t101 = words2(x12);
						let mut t102 = [0u32; 8];
						let mut t103 = t100;
						while t103 != 0 {
							let j = t103.trailing_zeros() as usize;
							t103 &= t103 - 1;
							let t104 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x2, t101[j], 4u32);
							t102[j] = t104;
						}
						t99 = regs2(t102);
					} else {
						let t105 = splat64(x2 as usize as u64);
						t99 = iac98e9ce7091c25a(l, lid0, t97, t105, x12, 4u32);
					}
					let t106: R<2>;
					let t107 = bits(&t97);
					if t107.count_ones() <= 2 {
						let t108 = words2(t99);
						let mut t109 = [0u32; 8];
						let mut t110 = t107;
						while t110 != 0 {
							let j = t110.trailing_zeros() as usize;
							t110 &= t110 - 1;
							let t111 = icc4d9245d95b658a(l, lid0, splat(u32::MAX), x2, t108[j]);
							t109[j] = if t111 { u32::MAX } else { 0 };
						}
						t106 = regs2(t109);
					} else {
						let t112 = splat64(x2 as usize as u64);
						t106 = i8012ae76150c141c(l, lid0, t97, t112, t99);
					}
					let t113 = !t106;
					t98 = bsl_r(t97, t113, t98);
				}
				let t114 = t71 & t98;
				if any(&t114) {
					t15 = t15 | t114;
				}
				let t115: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t71[r], live[r]), t12[r]), t15[r])));
				if any(&t115) {
					let t116: R<2>;
					let t117 = bits(&t115);
					if t117.count_ones() <= 2 {
						let t118 = words2(x11);
						let mut t119 = [0u32; 8];
						let mut t120 = t117;
						while t120 != 0 {
							let j = t120.trailing_zeros() as usize;
							t120 &= t120 - 1;
							let t121 = ia8c1ceacce0f0c69(l, lid0, splat(u32::MAX), x1, t118[j]);
							t119[j] = t121;
						}
						t116 = regs2(t119);
					} else {
						let t122 = splat64(x1 as usize as u64);
						t116 = ic0feac778f5355a9(l, lid0, t115, t122, x11);
					}
					let t123 = splat(4u32);
					let t124 = t123 + t116;
					let t125: R<2>;
					let t126 = bits(&t115);
					if t126.count_ones() <= 2 {
						let t127 = words2(t124);
						let mut t128 = [0u32; 8];
						let mut t129 = t126;
						while t129 != 0 {
							let j = t129.trailing_zeros() as usize;
							t129 &= t129 - 1;
							let t130 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x4, x5.wrapping_add(j as u32), t127[j]);
							t128[j] = t130;
						}
						t125 = regs2(t128);
					} else {
						let t131 = splat64(x4 as usize as u64);
						t125 = i3440cf059c1b5924(l, lid0, t115, t131, t1, t124);
					}
					let t132 = ix_on(t115, t125);
					x13 = ld_u32(x4 as *const u8, t132, 1);
					let t133: R<2>;
					let t134 = bits(&t115);
					if t134.count_ones() <= 2 {
						let t135 = words2(x11);
						let mut t136 = [0u32; 8];
						let mut t137 = t134;
						while t137 != 0 {
							let j = t137.trailing_zeros() as usize;
							t137 &= t137 - 1;
							let t138 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), x1, t135[j]);
							t136[j] = t138;
						}
						t133 = regs2(t136);
					} else {
						let t139 = splat64(x1 as usize as u64);
						t133 = i781c451ddbdf025e(l, lid0, t115, t139, x11);
					}
					let t140 = splat(2u32);
					let t141 = ceq_r(t133, t140);
					let mut t142 = Z2;
					let t143 = t115 & t141;
					let t144 = t115 & !t141;
					if any(&t143) {
						let t145: R<2>;
						let t146 = bits(&t143);
						if t146.count_ones() <= 2 {
							let t147 = words2(x12);
							let mut t148 = [0u32; 8];
							let mut t149 = t146;
							while t149 != 0 {
								let j = t149.trailing_zeros() as usize;
								t149 &= t149 - 1;
								let t150 = i7c39b2c8a27be3d3(l, lid0, splat(u32::MAX), x2, (x3b as *const u8).wrapping_add((x3i.wrapping_add(j as u32) as usize).wrapping_mul(48)), t147[j]);
								t148[j] = t150;
							}
							t145 = regs2(t148);
						} else {
							let t151 = splat64(x2 as usize as u64);
							t145 = i4166ddd8c50cf310(l, lid0, t143, t151, x3b, x3i, x12);
						}
						t142 = bsl_r(t143, t145, t142);
					}
					{
						t142 = bsl_r(t144, t46, t142);
					}
					x14 = t142;
					let t152 = ceq_r(x14, t46);
					let t153 = splat(2147483648u32);
					let t154 = x13 & t153;
					let t155 = cne_r(t154, t2);
					let t156 = t152 & t155;
					let t157 = t115 & t156;
					let mut t158: R<2> = t156;
					if any(&t157) {
						let t159: R<2>;
						let t160 = bits(&t157);
						if t160.count_ones() <= 2 {
							let t161 = words2(x12);
							let mut t162 = [0u32; 8];
							let mut t163 = t160;
							while t163 != 0 {
								let j = t163.trailing_zeros() as usize;
								t163 &= t163 - 1;
								let t164 = i2a5caffcd67de917(l, lid0, splat(u32::MAX), x2, (x3b as *const u8).wrapping_add((x3i.wrapping_add(j as u32) as usize).wrapping_mul(48)), t161[j]);
								t162[j] = t164;
							}
							t159 = regs2(t162);
						} else {
							let t165 = splat64(x2 as usize as u64);
							t159 = id0eede2566d32eb1(l, lid0, t157, t165, x3b, x3i, x12);
						}
						let t166 = cne_r(t159, t46);
						t158 = bsl_r(t157, t166, t158);
					}
					let t167 = t115 & t158;
					if any(&t167) {
						let t168: R<2>;
						let t169 = bits(&t167);
						if t169.count_ones() <= 2 {
							let t170 = words2(x12);
							let mut t171 = [0u32; 8];
							let mut t172 = t169;
							while t172 != 0 {
								let j = t172.trailing_zeros() as usize;
								t172 &= t172 - 1;
								let t173 = i2a5caffcd67de917(l, lid0, splat(u32::MAX), x2, (x3b as *const u8).wrapping_add((x3i.wrapping_add(j as u32) as usize).wrapping_mul(48)), t170[j]);
								t171[j] = t173;
							}
							t168 = regs2(t171);
						} else {
							let t174 = splat64(x2 as usize as u64);
							t168 = id0eede2566d32eb1(l, lid0, t167, t174, x3b, x3i, x12);
						}
						let t175: R<2>;
						let t176 = bits(&t167);
						if t176.count_ones() <= 2 {
							let t177 = words2(x12);
							let mut t178 = [0u32; 8];
							let mut t179 = t176;
							while t179 != 0 {
								let j = t179.trailing_zeros() as usize;
								t179 &= t179 - 1;
								let t180 = i2a5caffcd67de917(l, lid0, splat(u32::MAX), x2, (x3b as *const u8).wrapping_add((x3i.wrapping_add(j as u32) as usize).wrapping_mul(48)), t177[j]);
								t178[j] = t180;
							}
							t175 = regs2(t178);
						} else {
							let t181 = splat64(x2 as usize as u64);
							t175 = id0eede2566d32eb1(l, lid0, t167, t181, x3b, x3i, x12);
						}
						let t182: R<4>;
						let t183 = bits(&t167);
						if t183.count_ones() <= 2 {
							let t184 = words2(t175);
							let mut t185 = [0u32; 16];
							let mut t186 = t183;
							while t186 != 0 {
								let j = t186.trailing_zeros() as usize;
								t186 &= t186 - 1;
								let t187 = ice4b29b35e9a9851(l, lid0, splat(u32::MAX), x0, (x3b as *const u8).wrapping_add((x3i.wrapping_add(j as u32) as usize).wrapping_mul(48)), t184[j]);
								let t188: u64 = t187 as usize as u64;
								t185[j] = t188 as u32;
								t185[8 + j] = (t188 >> 32) as u32;
							}
							t182 = regs4(t185);
						} else {
							t182 = icfdf4b806d0f7943(l, lid0, t167, x0, x3b, x3i, t175);
						}
						let t189: R<2>;
						let t190 = bits(&t167);
						if t190.count_ones() <= 2 {
							let t191 = words4(t182);
							let mut t192 = [0u32; 8];
							let mut t193 = t190;
							while t193 != 0 {
								let j = t193.trailing_zeros() as usize;
								t193 &= t193 - 1;
								let t194 = i41f7a573c6422e95(l, lid0, splat(u32::MAX), ((t191[8 + j] as u64) << 32 | t191[j] as u64) as usize as *const u8);
								t192[j] = t194;
							}
							t189 = regs2(t192);
						} else {
							t189 = i61236e0dd72aa90f(l, lid0, t167, t182);
						}
						let t195 = splat(1u32);
						let t196 = t189 - t195;
						let t197: R<4>;
						let t198 = bits(&t167);
						if t198.count_ones() <= 2 {
							let t199 = words2(t168);
							let t200 = words2(x13);
							let t201 = words2(t196);
							let mut t202 = [0u32; 16];
							let mut t203 = t198;
							while t203 != 0 {
								let j = t203.trailing_zeros() as usize;
								t203 &= t203 - 1;
								let t204 = idf54c48554557a98(l, lid0, splat(u32::MAX), x0, (x3b as *const u8).wrapping_add((x3i.wrapping_add(j as u32) as usize).wrapping_mul(48)), t199[j], t200[j], t201[j]);
								let t205: u64 = t204 as u64;
								t202[j] = t205 as u32;
								t202[8 + j] = (t205 >> 32) as u32;
							}
							t197 = regs4(t202);
						} else {
							t197 = i5c9b55e5e9ffe603(l, lid0, t167, x0, x3b, x3i, t168, x13, t196);
						}
						x15 = bsl_w(t167, t197, x15);
					}
					let t206 = t115 & !t158;
					if any(&t206) {
						let t207 = cne_r(x14, t46);
						let t208 = t206 & t207;
						if any(&t208) {
							let t209: R<4>;
							let t210 = bits(&t208);
							if t210.count_ones() <= 2 {
								let t211 = words2(x14);
								let mut t212 = [0u32; 16];
								let mut t213 = t210;
								while t213 != 0 {
									let j = t213.trailing_zeros() as usize;
									t213 &= t213 - 1;
									let t214 = ice4b29b35e9a9851(l, lid0, splat(u32::MAX), x0, (x3b as *const u8).wrapping_add((x3i.wrapping_add(j as u32) as usize).wrapping_mul(48)), t211[j]);
									let t215: u64 = t214 as usize as u64;
									t212[j] = t215 as u32;
									t212[8 + j] = (t215 >> 32) as u32;
								}
								t209 = regs4(t212);
							} else {
								t209 = icfdf4b806d0f7943(l, lid0, t208, x0, x3b, x3i, x14);
							}
							x16 = t209;
							let t216 = addrs_w(x16, t208);
							let t217: R<2>;
							let t218 = bits(&t208);
							if t218.count_ones() <= 2 {
								let t219 = words4(x16);
								let mut t220 = [0u32; 8];
								let mut t221 = t218;
								while t221 != 0 {
									let j = t221.trailing_zeros() as usize;
									t221 &= t221 - 1;
									let t222 = i41f7a573c6422e95(l, lid0, splat(u32::MAX), ((t219[8 + j] as u64) << 32 | t219[j] as u64) as usize as *const u8);
									t220[j] = t222;
								}
								t217 = regs2(t220);
							} else {
								t217 = i61236e0dd72aa90f(l, lid0, t208, x16);
							}
							let t223 = splat(1u32);
							let t224 = t217 - t223;
							let t225: R<4>;
							let t226 = bits(&t208);
							if t226.count_ones() <= 2 {
								let t227 = words4(x16);
								let t228 = words2(x13);
								let t229 = words2(t224);
								let mut t230 = [0u32; 16];
								let mut t231 = t226;
								while t231 != 0 {
									let j = t231.trailing_zeros() as usize;
									t231 &= t231 - 1;
									let t232 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t227[8 + j] as u64) << 32 | t227[j] as u64) as usize as *const u8, t228[j], t229[j]);
									let t233: u64 = t232 as u64;
									t230[j] = t233 as u32;
									t230[8 + j] = (t233 >> 32) as u32;
								}
								t225 = regs4(t230);
							} else {
								t225 = i1c5ec8f209decd30(l, lid0, t208, x16, x13, t224);
							}
							x15 = bsl_w(t208, t225, x15);
						}
						let t234 = t206 & !t207;
						if any(&t234) {
							let t235: R<2>;
							let t236 = bits(&t234);
							if t236.count_ones() <= 2 {
								let t237 = words2(x11);
								let mut t238 = [0u32; 8];
								let mut t239 = t236;
								while t239 != 0 {
									let j = t239.trailing_zeros() as usize;
									t239 &= t239 - 1;
									let t240 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), x1, t237[j]);
									t238[j] = t240;
								}
								t235 = regs2(t238);
							} else {
								let t241 = splat64(x1 as usize as u64);
								t235 = i781c451ddbdf025e(l, lid0, t234, t241, x11);
							}
							let t242: R<2>;
							let t243 = bits(&t234);
							if t243.count_ones() <= 2 {
								let mut t244 = [0u32; 8];
								let mut t245 = t243;
								while t245 != 0 {
									let j = t245.trailing_zeros() as usize;
									t245 &= t245 - 1;
									let t246 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x4, x5.wrapping_add(j as u32), 2u32);
									t244[j] = t246;
								}
								t242 = regs2(t244);
							} else {
								let t247 = splat64(x4 as usize as u64);
								t242 = i3440cf059c1b5924(l, lid0, t234, t247, t1, t140);
							}
							let t248 = ix_on(t234, t242);
							let t249 = ld_u32(x4 as *const u8, t248, 1);
							let t250: R<2>;
							let t251 = bits(&t234);
							if t251.count_ones() <= 2 {
								let t252 = words2(x12);
								let t253 = words2(t235);
								let t254 = words2(t249);
								let mut t255 = [0u32; 8];
								let mut t256 = t251;
								while t256 != 0 {
									let j = t256.trailing_zeros() as usize;
									t256 &= t256 - 1;
									let t257: *const u8 = ((t10.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(256));
									let t258 = i683b2cbf1e3ae082(l, lid0, splat(u32::MAX), t257, t252[j], t253[j], t254[j] as i32);
									t255[j] = t258;
								}
								t250 = regs2(t255);
							} else {
								t250 = i60fd7db60c238969(l, lid0, t234, t10.as_ptr() as *const u8, 0u32, x12, t235, t249);
							}
							let t259: R<2>;
							let t260 = bits(&t234);
							if t260.count_ones() <= 2 {
								let t261 = words2(x12);
								let mut t262 = [0u32; 8];
								let mut t263 = t260;
								while t263 != 0 {
									let j = t263.trailing_zeros() as usize;
									t263 &= t263 - 1;
									let t264 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x2, t261[j], 1u32);
									t262[j] = t264;
								}
								t259 = regs2(t262);
							} else {
								let t265 = splat64(x2 as usize as u64);
								t259 = iac98e9ce7091c25a(l, lid0, t234, t265, x12, 1u32);
							}
							let t266 = splat(1u32);
							let t267 = t259 - t266;
							let t268 = i2b13f9cbe198b186(l, lid0, t234, x0, t250, x13, t267);
							x15 = bsl_w(t234, t268, x15);
						}
					}
					let t269 = lt64s(x9, x15);
					let t270 = t115 & t269;
					{
						x9 = bsl_w(t270, x15, x9);
					}
				}
			}
		}
		let t271: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t11[r], live[r]), t12[r])));
		let t272 = x10;
		x10 = x10.wrapping_add(1u32);
	}
	res = x9 + splat64(1i64 as u64);
	return res;
}

/// `sk_cell`.
pub(super) unsafe fn ib0878767ac240d2f(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(32u32);
	let t1 = x0 * t0;
	let t2 = clt_r(x1, t0);
	let mut t3 = Z2;
	let t4 = live & t2;
	let t5 = live & !t2;
	{
		t3 = bsl_r(t4, x1, t3);
	}
	{
		t3 = bsl_r(t5, t0, t3);
	}
	let t6 = t1 + t3;
	let t7 = splat(1u32);
	res = t6 - t7;
	return res;
}

/// `fr_len`.
#[inline]
pub(super) unsafe fn ib088d4c63183690b(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(320usize) as *const u32).read_unaligned();
	return res;
}

/// `wv_xvalue`.
pub(super) unsafe fn ib0a7c669a3951f8c(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> R<4> {
    let a0: *const u8 = (x0.wrapping_add(176usize) as *const *const u8).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(192usize) as *const *const u8).read_unaligned();
    let a2: u32 = (x0.wrapping_add(200usize) as *const u32).read_unaligned();
    let a3: *const u8 = (x0.wrapping_add(184usize) as *const *const u8).read_unaligned();
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10] = [Z2; 9];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat(255u32);
	x2 = x1 & t0;
	let t1: R<2> = R(core::array::from_fn(|r| vshlq_u32(x1[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
	x3 = t1 & t0;
	let t2 = i42df9b8a8d868343(l, lid0, live, a1, a2, 0u32);
	let t3 = splat64(a0 as usize as u64);
	let t4 = splat((a1.wrapping_add((t2 as u64) as usize) as *const u32).read_unaligned());
	x4 = ieaf6e97408467cb1(l, lid0, live, t3, t4, x2);
	let t5 = id903ea0259d66032(l, lid0, live, t3, x4);
	let t6 = splat64(a3 as usize as u64);
	x5 = i1a46d011370c78c3(l, lid0, live, t6, t5);
	let t7 = i781c451ddbdf025e(l, lid0, live, t3, x4);
	let t8 = splat(2u32);
	let t9 = ceq_r(t7, t8);
	let mut t10 = Z2;
	let t11 = live & t9;
	let t12 = live & !t9;
	if any(&t11) {
		let t13: R<2>;
		let t14 = bits(&t11);
		if t14.count_ones() <= 2 {
			let t15 = words2(x5);
			let mut t16 = [0u32; 8];
			let mut t17 = t14;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = i7c39b2c8a27be3d3(l, lid0, splat(u32::MAX), a3, x0.wrapping_add(208usize), t15[j]);
				t16[j] = t18;
			}
			t13 = regs2(t16);
		} else {
			t13 = i733c711fdad5643c(l, lid0, t11, t6, x0.wrapping_add(208usize), x5);
		}
		t10 = bsl_r(t11, t13, t10);
	}
	{
		let t19 = splat(4294967295u32);
		t10 = bsl_r(t12, t19, t10);
	}
	x6 = t10;
	let t20 = splat(4294967295u32);
	let t21 = cne_r(x6, t20);
	let t22 = live & t21;
	if any(&t22) {
		let t23: R<4>;
		let t24 = bits(&t22);
		if t24.count_ones() <= 2 {
			let t25 = words2(x6);
			let mut t26 = [0u32; 16];
			let mut t27 = t24;
			while t27 != 0 {
				let j = t27.trailing_zeros() as usize;
				t27 &= t27 - 1;
				let t28 = ice4b29b35e9a9851(l, lid0, splat(u32::MAX), x0, x0.wrapping_add(208usize), t25[j]);
				let t29: u64 = t28 as usize as u64;
				t26[j] = t29 as u32;
				t26[8 + j] = (t29 >> 32) as u32;
			}
			t23 = regs4(t26);
		} else {
			t23 = i74c98d6871be6a1d(l, lid0, t22, x0, x0.wrapping_add(208usize), x6);
		}
		let t30 = splat(4u32);
		let t31 = t30 + x2;
		let t32: R<2>;
		let t33 = bits(&t22);
		if t33.count_ones() <= 2 {
			let t34 = words2(t31);
			let mut t35 = [0u32; 8];
			let mut t36 = t33;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				let t37 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), a1, a2, t34[j]);
				t35[j] = t37;
			}
			t32 = regs2(t35);
		} else {
			let t38 = splat64(a1 as usize as u64);
			let t39 = splat(a2);
			t32 = i3440cf059c1b5924(l, lid0, t22, t38, t39, t31);
		}
		let t40 = ix_on(t22, t32);
		let t41 = ld_u32(a1 as *const u8, t40, 1);
		let t42: R<4>;
		let t43 = bits(&t22);
		if t43.count_ones() <= 2 {
			let t44 = words4(t23);
			let t45 = words2(t41);
			let t46 = words2(x3);
			let mut t47 = [0u32; 16];
			let mut t48 = t43;
			while t48 != 0 {
				let j = t48.trailing_zeros() as usize;
				t48 &= t48 - 1;
				let t49 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t44[8 + j] as u64) << 32 | t44[j] as u64) as usize as *const u8, t45[j], t46[j]);
				let t50: u64 = t49 as u64;
				t47[j] = t50 as u32;
				t47[8 + j] = (t50 >> 32) as u32;
			}
			t42 = regs4(t47);
		} else {
			t42 = i1c5ec8f209decd30(l, lid0, t22, t23, t41, x3);
		}
		res = bsl_w(t22, t42, res);
		live = live & !t22;
	}
	if any(&live) {
		let t51: R<2>;
		let t52 = bits(&live);
		if t52.count_ones() <= 2 {
			let mut t53 = [0u32; 8];
			let mut t54 = t52;
			while t54 != 0 {
				let j = t54.trailing_zeros() as usize;
				t54 &= t54 - 1;
				let t55 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), a1, a2, 2u32);
				t53[j] = t55;
			}
			t51 = regs2(t53);
		} else {
			let t56 = i42df9b8a8d868343(l, lid0, live, a1, a2, 2u32);
			t51 = splat(t56);
		}
		let t57 = ix_on(live, t51);
		x7 = ld_u32(a1 as *const u8, t57, 1);
		let t58: R<2>;
		let t59 = bits(&live);
		if t59.count_ones() <= 2 {
			let t60 = words2(x4);
			let mut t61 = [0u32; 8];
			let mut t62 = t59;
			while t62 != 0 {
				let j = t62.trailing_zeros() as usize;
				t62 &= t62 - 1;
				let t63 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), a0, t60[j]);
				t61[j] = t63;
			}
			t58 = regs2(t61);
		} else {
			t58 = i781c451ddbdf025e(l, lid0, live, t3, x4);
		}
		let t64 = ceq_r(t58, t8);
		let t65 = live & t64;
		let mut t66: R<2> = t64;
		if any(&t65) {
			let t67: R<2>;
			let t68 = bits(&t65);
			if t68.count_ones() <= 2 {
				let t69 = words2(x4);
				let mut t70 = [0u32; 8];
				let mut t71 = t68;
				while t71 != 0 {
					let j = t71.trailing_zeros() as usize;
					t71 &= t71 - 1;
					let t72 = ia5d73a627542e81d(l, lid0, splat(u32::MAX), a0, t69[j]);
					t70[j] = if t72 { u32::MAX } else { 0 };
				}
				t67 = regs2(t70);
			} else {
				t67 = i263e13c2604cb973(l, lid0, t65, t3, x4);
			}
			t66 = bsl_r(t65, t67, t66);
		}
		let t73 = live & t66;
		{
			let t74: R<2> = R(core::array::from_fn(|r| vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x7[r])))));
			x7 = bsl_r(t73, t74, x7);
		}
		let t75 = splat(4u32);
		let t76 = t75 + x2;
		let t77: R<2>;
		let t78 = bits(&live);
		if t78.count_ones() <= 2 {
			let t79 = words2(t76);
			let mut t80 = [0u32; 8];
			let mut t81 = t78;
			while t81 != 0 {
				let j = t81.trailing_zeros() as usize;
				t81 &= t81 - 1;
				let t82 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), a1, a2, t79[j]);
				t80[j] = t82;
			}
			t77 = regs2(t80);
		} else {
			let t83 = splat64(a1 as usize as u64);
			let t84 = splat(a2);
			t77 = i3440cf059c1b5924(l, lid0, live, t83, t84, t76);
		}
		let t85 = ix_on(live, t77);
		x8 = ld_u32(a1 as *const u8, t85, 1);
		let t86: R<2>;
		let t87 = bits(&live);
		if t87.count_ones() <= 2 {
			let t88 = words2(x5);
			let mut t89 = [0u32; 8];
			let mut t90 = t87;
			while t90 != 0 {
				let j = t90.trailing_zeros() as usize;
				t90 &= t90 - 1;
				let t91 = i2a5caffcd67de917(l, lid0, splat(u32::MAX), a3, x0.wrapping_add(208usize), t88[j]);
				t89[j] = t91;
			}
			t86 = regs2(t89);
		} else {
			t86 = i032360d89eef3118(l, lid0, live, t6, x0.wrapping_add(208usize), x5);
		}
		x9 = t86;
		let t92 = splat(2147483648u32);
		let t93 = x8 & t92;
		let t94 = Z2;
		let t95 = cne_r(t93, t94);
		let t96 = cne_r(x9, t20);
		let t97 = t95 & t96;
		let t98 = live & t97;
		if any(&t98) {
			let t99: R<4>;
			let t100 = bits(&t98);
			if t100.count_ones() <= 2 {
				let t101 = words2(x9);
				let t102 = words2(x8);
				let t103 = words2(x3);
				let mut t104 = [0u32; 16];
				let mut t105 = t100;
				while t105 != 0 {
					let j = t105.trailing_zeros() as usize;
					t105 &= t105 - 1;
					let t106 = idf54c48554557a98(l, lid0, splat(u32::MAX), x0, x0.wrapping_add(208usize), t101[j], t102[j], t103[j]);
					let t107: u64 = t106 as u64;
					t104[j] = t107 as u32;
					t104[8 + j] = (t107 >> 32) as u32;
				}
				t99 = regs4(t104);
			} else {
				t99 = i190637ef3affed7b(l, lid0, t98, x0, x0.wrapping_add(208usize), x9, x8, x3);
			}
			res = bsl_w(t98, t99, res);
			live = live & !t98;
		}
		if any(&live) {
			let t108: R<2>;
			let t109 = bits(&live);
			if t109.count_ones() <= 2 {
				let t110 = words2(x4);
				let mut t111 = [0u32; 8];
				let mut t112 = t109;
				while t112 != 0 {
					let j = t112.trailing_zeros() as usize;
					t112 &= t112 - 1;
					let t113 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), a0, t110[j]);
					t111[j] = t113;
				}
				t108 = regs2(t111);
			} else {
				t108 = i781c451ddbdf025e(l, lid0, live, t3, x4);
			}
			let t114: R<2>;
			let t115 = bits(&live);
			if t115.count_ones() <= 2 {
				let t116 = words2(x5);
				let t117 = words2(t108);
				let t118 = words2(x7);
				let mut t119 = [0u32; 8];
				let mut t120 = t115;
				while t120 != 0 {
					let j = t120.trailing_zeros() as usize;
					t120 &= t120 - 1;
					let t121 = i683b2cbf1e3ae082(l, lid0, splat(u32::MAX), x0, t116[j], t117[j], t118[j] as i32);
					t119[j] = t121;
				}
				t114 = regs2(t119);
			} else {
				t114 = i536d19406ce61df1(l, lid0, live, x0, x5, t108, x7);
			}
			x10 = t114;
			let t122 = ib633f134541deefd(l, lid0, live, x0, t6, x5, x10, x8, x3);
			res = bsl_w(live, t122, res);
			live = live & !live;
		}
	}
	res
}

/// `clif_f16_end_stated`.
#[inline]
pub(super) unsafe fn ib0ea4bb283d6cc7e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<4>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = id9eb3594225b1eb4(l, lid0, live, x0, x1, x2, x3);
	let t1 = i66a6b6c7883679aa(l, lid0, live, x0, x1, x2, x3);
	res = t0 + t1;
	return res;
}

/// `wv_holds`.
pub(super) unsafe fn ib10b40f200bd6661(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: R<4>, x3: *const u8, x4: u32, x5: R<2>) -> R<2> {
	let mut x8 = Z2;
	let [mut x6, mut x7] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	let t0 = Z2;
	let t1 = ia1359a0fdae0f49b(l, lid0, live, x5, t0);
	let t2 = iota(x4);
	x6 = i0c496610dc9415f0(l, lid0, live, x0, x1, x2, x3, t2, t1);
	let t3 = splat(1u32);
	let t4 = ia1359a0fdae0f49b(l, lid0, live, x5, t3);
	x7 = i0c496610dc9415f0(l, lid0, live, x0, x1, x2, x3, t2, t4);
	let t5 = splat64(x0 as usize as u64);
	x8 = i64766a7a4af7cd88(l, lid0, live, t5, x5);
	let t6 = ceq_r(x8, t0);
	let t7 = live & t6;
	{
		let t8 = eq64(x6, x7);
		res = bsl_r(t7, t8, res);
		live = live & !t7;
	}
	if any(&live) {
		let t9 = ceq_r(x8, t3);
		let t10 = live & t9;
		{
			let t11 = ne64(x6, x7);
			res = bsl_r(t10, t11, res);
			live = live & !t10;
		}
		if any(&live) {
			let t12 = splat(2u32);
			let t13 = ceq_r(x8, t12);
			let t14 = live & t13;
			{
				let t15 = lt64s(x6, x7);
				res = bsl_r(t14, t15, res);
				live = live & !t14;
			}
			if any(&live) {
				let t16 = splat(3u32);
				let t17 = ceq_r(x8, t16);
				let t18 = live & t17;
				{
					let t19 = ge64s(x7, x6);
					res = bsl_r(t18, t19, res);
					live = live & !t18;
				}
				if any(&live) {
					let t20 = splat(4u32);
					let t21 = ceq_r(x8, t20);
					let t22 = live & t21;
					{
						let t23 = lt64s(x7, x6);
						res = bsl_r(t22, t23, res);
						live = live & !t22;
					}
					if any(&live) {
						let t24 = ge64s(x6, x7);
						res = bsl_r(live, t24, res);
						live = live & !live;
					}
				}
			}
		}
	}
	res
}

