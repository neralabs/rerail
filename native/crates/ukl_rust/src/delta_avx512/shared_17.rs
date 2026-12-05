//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `k0_pass_header_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5152c994e1728707(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut live = splat(u32::MAX);
	let t0 = i8ed26b9395511df8(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	x30 = i1cd563c92c82b2cd(l, lid0, arg5, ph, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i4c2ae06c35142095(l, lid0, arg5, ph, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x32 = x28.wrapping_add(x27.wrapping_sub(x31).wrapping_mul(16u32));
	let t1 = iota(x32);
	let t2 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3: R<1> = R([vcgeq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vmvnq_u32(t3[0])]);
	let mut t5: R<1> = t3;
	if any(&t4) {
		let t6: R<1>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 16];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t8[j] = if t10 { u32::MAX } else { 0 };
			}
			t6 = core::mem::transmute::<[u32; 16], R<1>>(t8);
		} else {
			let t11 = i43961c6d73e6846f(l, lid0, t4, arg5);
			t6 = splat(if t11 { u32::MAX } else { 0 });
		}
		t5 = R([vbslq_u32(t4[0], t6[0], t5[0])]);
	}
	{
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((0u32) as u32)) & (1u32))) != 0) {
			let t12 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t12.wrapping_add(344usize) as *mut u32).write_unaligned(3u32);
			let t13 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t13.wrapping_add(348usize) as *mut u32).write_unaligned(0u32);
			let t14 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t14.wrapping_add(352usize) as *mut u32).write_unaligned(0u32);
			let t15 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t15.wrapping_add(356usize) as *mut u32).write_unaligned(0u32);
			let t16 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t16.wrapping_add(360usize) as *mut u32).write_unaligned(0u32);
			let t17 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t17.wrapping_add(364usize) as *mut u32).write_unaligned(0u32);
			let t18 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t18.wrapping_add(368usize) as *mut u32).write_unaligned(0u32);
			let t19 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t19.wrapping_add(372usize) as *mut u32).write_unaligned(0u32);
			let t20 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t20.wrapping_add(376usize) as *mut u32).write_unaligned(0u32);
			let t21 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t21.wrapping_add(380usize) as *mut u32).write_unaligned(0u32);
			let t22 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t22.wrapping_add(384usize) as *mut u32).write_unaligned(0u32);
			let t23 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t23.wrapping_add(388usize) as *mut u32).write_unaligned(0u32);
			let t24 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t24.wrapping_add(392usize) as *mut u32).write_unaligned(131328u32);
			let t25 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t25.wrapping_add(396usize) as *mut u32).write_unaligned(0u32);
			let t26 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t26.wrapping_add(400usize) as *mut u32).write_unaligned(0u32);
			let t27 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t27.wrapping_add(404usize) as *mut u32).write_unaligned(0u32);
			let t28 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t28.wrapping_add(408usize) as *mut u32).write_unaligned(0u32);
			let t29 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t29.wrapping_add(412usize) as *mut u32).write_unaligned(0u32);
			let t30 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t30.wrapping_add(416usize) as *mut u32).write_unaligned(0u32);
			let t31 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t31.wrapping_add(420usize) as *mut u32).write_unaligned(0u32);
			let t32 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t32.wrapping_add(424usize) as *mut u32).write_unaligned(0u32);
			let t33 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t33.wrapping_add(428usize) as *mut u32).write_unaligned(0u32);
			let t34 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t34.wrapping_add(432usize) as *mut u32).write_unaligned(0u32);
			let t35 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t35.wrapping_add(436usize) as *mut u32).write_unaligned(0u32);
			let t36 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t36.wrapping_add(440usize) as *mut u32).write_unaligned(0u32);
			let t37 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t37.wrapping_add(444usize) as *mut u32).write_unaligned(0u32);
			let t38 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t38.wrapping_add(448usize) as *mut u32).write_unaligned(0u32);
			let t39 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t39.wrapping_add(452usize) as *mut u32).write_unaligned(0u32);
			let t40 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t40.wrapping_add(456usize) as *mut u32).write_unaligned(0u32);
			let t41 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t41.wrapping_add(460usize) as *mut u32).write_unaligned(0u32);
			let t42 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t42.wrapping_add(464usize) as *mut u32).write_unaligned(0u32);
			let t43 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t43.wrapping_add(468usize) as *mut u32).write_unaligned(0u32);
			let t44 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t45 = i063dfadfd87d1465(l, lid0, live, (t0.as_ptr() as *const *const u8).read_unaligned(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t44, (t45.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((1u32) as u32)) & (1u32))) != 0) {
			let t46 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t46.wrapping_add(344usize) as *mut u32).write_unaligned(6u32);
			let t47 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t47.wrapping_add(348usize) as *mut u32).write_unaligned(0u32);
			let t48 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t48.wrapping_add(352usize) as *mut u32).write_unaligned(0u32);
			let t49 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t49.wrapping_add(356usize) as *mut u32).write_unaligned(0u32);
			let t50 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t50.wrapping_add(360usize) as *mut u32).write_unaligned(0u32);
			let t51 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t51.wrapping_add(364usize) as *mut u32).write_unaligned(0u32);
			let t52 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t52.wrapping_add(368usize) as *mut u32).write_unaligned(0u32);
			let t53 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t53.wrapping_add(372usize) as *mut u32).write_unaligned(0u32);
			let t54 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t54.wrapping_add(376usize) as *mut u32).write_unaligned(0u32);
			let t55 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t55.wrapping_add(380usize) as *mut u32).write_unaligned(0u32);
			let t56 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t56.wrapping_add(384usize) as *mut u32).write_unaligned(0u32);
			let t57 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t57.wrapping_add(388usize) as *mut u32).write_unaligned(0u32);
			let t58 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t58.wrapping_add(392usize) as *mut u32).write_unaligned(50462976u32);
			let t59 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t59.wrapping_add(396usize) as *mut u32).write_unaligned(1284u32);
			let t60 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t60.wrapping_add(400usize) as *mut u32).write_unaligned(0u32);
			let t61 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t61.wrapping_add(404usize) as *mut u32).write_unaligned(0u32);
			let t62 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t62.wrapping_add(408usize) as *mut u32).write_unaligned(0u32);
			let t63 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t63.wrapping_add(412usize) as *mut u32).write_unaligned(0u32);
			let t64 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t64.wrapping_add(416usize) as *mut u32).write_unaligned(0u32);
			let t65 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t65.wrapping_add(420usize) as *mut u32).write_unaligned(0u32);
			let t66 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t66.wrapping_add(424usize) as *mut u32).write_unaligned(0u32);
			let t67 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t67.wrapping_add(428usize) as *mut u32).write_unaligned(0u32);
			let t68 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t68.wrapping_add(432usize) as *mut u32).write_unaligned(0u32);
			let t69 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t69.wrapping_add(436usize) as *mut u32).write_unaligned(0u32);
			let t70 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t70.wrapping_add(440usize) as *mut u32).write_unaligned(0u32);
			let t71 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t71.wrapping_add(444usize) as *mut u32).write_unaligned(0u32);
			let t72 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t72.wrapping_add(448usize) as *mut u32).write_unaligned(0u32);
			let t73 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t73.wrapping_add(452usize) as *mut u32).write_unaligned(0u32);
			let t74 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t74.wrapping_add(456usize) as *mut u32).write_unaligned(0u32);
			let t75 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t75.wrapping_add(460usize) as *mut u32).write_unaligned(0u32);
			let t76 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t76.wrapping_add(464usize) as *mut u32).write_unaligned(0u32);
			let t77 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t77.wrapping_add(468usize) as *mut u32).write_unaligned(0u32);
			let t78 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t79 = i063dfadfd87d1465(l, lid0, live, (t0.as_ptr() as *const *const u8).read_unaligned(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t78, (t79.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((2u32) as u32)) & (1u32))) != 0) {
			let t80 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t80.wrapping_add(344usize) as *mut u32).write_unaligned(6u32);
			let t81 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t81.wrapping_add(348usize) as *mut u32).write_unaligned(0u32);
			let t82 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t82.wrapping_add(352usize) as *mut u32).write_unaligned(0u32);
			let t83 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t83.wrapping_add(356usize) as *mut u32).write_unaligned(0u32);
			let t84 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t84.wrapping_add(360usize) as *mut u32).write_unaligned(0u32);
			let t85 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t85.wrapping_add(364usize) as *mut u32).write_unaligned(0u32);
			let t86 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t86.wrapping_add(368usize) as *mut u32).write_unaligned(0u32);
			let t87 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t87.wrapping_add(372usize) as *mut u32).write_unaligned(0u32);
			let t88 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t88.wrapping_add(376usize) as *mut u32).write_unaligned(0u32);
			let t89 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t89.wrapping_add(380usize) as *mut u32).write_unaligned(0u32);
			let t90 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t90.wrapping_add(384usize) as *mut u32).write_unaligned(0u32);
			let t91 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t91.wrapping_add(388usize) as *mut u32).write_unaligned(0u32);
			let t92 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t92.wrapping_add(392usize) as *mut u32).write_unaligned(50462976u32);
			let t93 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t93.wrapping_add(396usize) as *mut u32).write_unaligned(1284u32);
			let t94 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t94.wrapping_add(400usize) as *mut u32).write_unaligned(0u32);
			let t95 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t95.wrapping_add(404usize) as *mut u32).write_unaligned(0u32);
			let t96 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t96.wrapping_add(408usize) as *mut u32).write_unaligned(0u32);
			let t97 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t97.wrapping_add(412usize) as *mut u32).write_unaligned(0u32);
			let t98 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t98.wrapping_add(416usize) as *mut u32).write_unaligned(0u32);
			let t99 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t99.wrapping_add(420usize) as *mut u32).write_unaligned(0u32);
			let t100 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t100.wrapping_add(424usize) as *mut u32).write_unaligned(0u32);
			let t101 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t101.wrapping_add(428usize) as *mut u32).write_unaligned(0u32);
			let t102 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t102.wrapping_add(432usize) as *mut u32).write_unaligned(0u32);
			let t103 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t103.wrapping_add(436usize) as *mut u32).write_unaligned(0u32);
			let t104 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t104.wrapping_add(440usize) as *mut u32).write_unaligned(0u32);
			let t105 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t105.wrapping_add(444usize) as *mut u32).write_unaligned(0u32);
			let t106 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t106.wrapping_add(448usize) as *mut u32).write_unaligned(0u32);
			let t107 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t107.wrapping_add(452usize) as *mut u32).write_unaligned(0u32);
			let t108 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t108.wrapping_add(456usize) as *mut u32).write_unaligned(0u32);
			let t109 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t109.wrapping_add(460usize) as *mut u32).write_unaligned(0u32);
			let t110 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t110.wrapping_add(464usize) as *mut u32).write_unaligned(0u32);
			let t111 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t111.wrapping_add(468usize) as *mut u32).write_unaligned(0u32);
			let t112 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t113 = i063dfadfd87d1465(l, lid0, live, (t0.as_ptr() as *const *const u8).read_unaligned(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t112, (t113.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((3u32) as u32)) & (1u32))) != 0) {
			let t114 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t114.wrapping_add(344usize) as *mut u32).write_unaligned(3u32);
			let t115 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t115.wrapping_add(348usize) as *mut u32).write_unaligned(0u32);
			let t116 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t116.wrapping_add(352usize) as *mut u32).write_unaligned(0u32);
			let t117 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t117.wrapping_add(356usize) as *mut u32).write_unaligned(0u32);
			let t118 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t118.wrapping_add(360usize) as *mut u32).write_unaligned(0u32);
			let t119 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t119.wrapping_add(364usize) as *mut u32).write_unaligned(0u32);
			let t120 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t120.wrapping_add(368usize) as *mut u32).write_unaligned(0u32);
			let t121 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t121.wrapping_add(372usize) as *mut u32).write_unaligned(0u32);
			let t122 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t122.wrapping_add(376usize) as *mut u32).write_unaligned(0u32);
			let t123 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t123.wrapping_add(380usize) as *mut u32).write_unaligned(0u32);
			let t124 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t124.wrapping_add(384usize) as *mut u32).write_unaligned(0u32);
			let t125 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t125.wrapping_add(388usize) as *mut u32).write_unaligned(0u32);
			let t126 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t126.wrapping_add(392usize) as *mut u32).write_unaligned(131328u32);
			let t127 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t127.wrapping_add(396usize) as *mut u32).write_unaligned(0u32);
			let t128 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t128.wrapping_add(400usize) as *mut u32).write_unaligned(0u32);
			let t129 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t129.wrapping_add(404usize) as *mut u32).write_unaligned(0u32);
			let t130 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t130.wrapping_add(408usize) as *mut u32).write_unaligned(0u32);
			let t131 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t131.wrapping_add(412usize) as *mut u32).write_unaligned(0u32);
			let t132 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t132.wrapping_add(416usize) as *mut u32).write_unaligned(0u32);
			let t133 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t133.wrapping_add(420usize) as *mut u32).write_unaligned(0u32);
			let t134 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t134.wrapping_add(424usize) as *mut u32).write_unaligned(0u32);
			let t135 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t135.wrapping_add(428usize) as *mut u32).write_unaligned(0u32);
			let t136 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t136.wrapping_add(432usize) as *mut u32).write_unaligned(0u32);
			let t137 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t137.wrapping_add(436usize) as *mut u32).write_unaligned(0u32);
			let t138 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t138.wrapping_add(440usize) as *mut u32).write_unaligned(0u32);
			let t139 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t139.wrapping_add(444usize) as *mut u32).write_unaligned(0u32);
			let t140 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t140.wrapping_add(448usize) as *mut u32).write_unaligned(0u32);
			let t141 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t141.wrapping_add(452usize) as *mut u32).write_unaligned(0u32);
			let t142 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t142.wrapping_add(456usize) as *mut u32).write_unaligned(0u32);
			let t143 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t143.wrapping_add(460usize) as *mut u32).write_unaligned(0u32);
			let t144 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t144.wrapping_add(464usize) as *mut u32).write_unaligned(0u32);
			let t145 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t145.wrapping_add(468usize) as *mut u32).write_unaligned(0u32);
			let t146 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t147 = i063dfadfd87d1465(l, lid0, live, (t0.as_ptr() as *const *const u8).read_unaligned(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t146, (t147.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((4u32) as u32)) & (1u32))) != 0) {
			let t148 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t148.wrapping_add(344usize) as *mut u32).write_unaligned(3u32);
			let t149 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t149.wrapping_add(348usize) as *mut u32).write_unaligned(0u32);
			let t150 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t150.wrapping_add(352usize) as *mut u32).write_unaligned(0u32);
			let t151 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t151.wrapping_add(356usize) as *mut u32).write_unaligned(0u32);
			let t152 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t152.wrapping_add(360usize) as *mut u32).write_unaligned(0u32);
			let t153 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t153.wrapping_add(364usize) as *mut u32).write_unaligned(0u32);
			let t154 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t154.wrapping_add(368usize) as *mut u32).write_unaligned(0u32);
			let t155 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t155.wrapping_add(372usize) as *mut u32).write_unaligned(0u32);
			let t156 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t156.wrapping_add(376usize) as *mut u32).write_unaligned(0u32);
			let t157 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t157.wrapping_add(380usize) as *mut u32).write_unaligned(0u32);
			let t158 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t158.wrapping_add(384usize) as *mut u32).write_unaligned(0u32);
			let t159 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t159.wrapping_add(388usize) as *mut u32).write_unaligned(0u32);
			let t160 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t160.wrapping_add(392usize) as *mut u32).write_unaligned(131328u32);
			let t161 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t161.wrapping_add(396usize) as *mut u32).write_unaligned(0u32);
			let t162 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t162.wrapping_add(400usize) as *mut u32).write_unaligned(0u32);
			let t163 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t163.wrapping_add(404usize) as *mut u32).write_unaligned(0u32);
			let t164 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t164.wrapping_add(408usize) as *mut u32).write_unaligned(0u32);
			let t165 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t165.wrapping_add(412usize) as *mut u32).write_unaligned(0u32);
			let t166 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t166.wrapping_add(416usize) as *mut u32).write_unaligned(0u32);
			let t167 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t167.wrapping_add(420usize) as *mut u32).write_unaligned(0u32);
			let t168 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t168.wrapping_add(424usize) as *mut u32).write_unaligned(0u32);
			let t169 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t169.wrapping_add(428usize) as *mut u32).write_unaligned(0u32);
			let t170 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t170.wrapping_add(432usize) as *mut u32).write_unaligned(0u32);
			let t171 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t171.wrapping_add(436usize) as *mut u32).write_unaligned(0u32);
			let t172 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t172.wrapping_add(440usize) as *mut u32).write_unaligned(0u32);
			let t173 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t173.wrapping_add(444usize) as *mut u32).write_unaligned(0u32);
			let t174 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t174.wrapping_add(448usize) as *mut u32).write_unaligned(0u32);
			let t175 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t175.wrapping_add(452usize) as *mut u32).write_unaligned(0u32);
			let t176 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t176.wrapping_add(456usize) as *mut u32).write_unaligned(0u32);
			let t177 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t177.wrapping_add(460usize) as *mut u32).write_unaligned(0u32);
			let t178 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t178.wrapping_add(464usize) as *mut u32).write_unaligned(0u32);
			let t179 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t179.wrapping_add(468usize) as *mut u32).write_unaligned(0u32);
			let t180 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t181 = i063dfadfd87d1465(l, lid0, live, (t0.as_ptr() as *const *const u8).read_unaligned(), (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t180, (t181.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((5u32) as u32)) & (1u32))) != 0) {
			let t182 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t182.wrapping_add(344usize) as *mut u32).write_unaligned(3u32);
			let t183 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t183.wrapping_add(348usize) as *mut u32).write_unaligned(0u32);
			let t184 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t184.wrapping_add(352usize) as *mut u32).write_unaligned(0u32);
			let t185 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t185.wrapping_add(356usize) as *mut u32).write_unaligned(0u32);
			let t186 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t186.wrapping_add(360usize) as *mut u32).write_unaligned(0u32);
			let t187 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t187.wrapping_add(364usize) as *mut u32).write_unaligned(0u32);
			let t188 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t188.wrapping_add(368usize) as *mut u32).write_unaligned(0u32);
			let t189 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t189.wrapping_add(372usize) as *mut u32).write_unaligned(0u32);
			let t190 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t190.wrapping_add(376usize) as *mut u32).write_unaligned(65536u32);
			let t191 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t191.wrapping_add(380usize) as *mut u32).write_unaligned(0u32);
			let t192 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t192.wrapping_add(384usize) as *mut u32).write_unaligned(0u32);
			let t193 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t193.wrapping_add(388usize) as *mut u32).write_unaligned(0u32);
			let t194 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t194.wrapping_add(392usize) as *mut u32).write_unaligned(131328u32);
			let t195 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t195.wrapping_add(396usize) as *mut u32).write_unaligned(0u32);
			let t196 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t196.wrapping_add(400usize) as *mut u32).write_unaligned(0u32);
			let t197 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t197.wrapping_add(404usize) as *mut u32).write_unaligned(0u32);
			let t198 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t198.wrapping_add(408usize) as *mut u32).write_unaligned(0u32);
			let t199 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t199.wrapping_add(412usize) as *mut u32).write_unaligned(0u32);
			let t200 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t200.wrapping_add(416usize) as *mut u32).write_unaligned(0u32);
			let t201 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t201.wrapping_add(420usize) as *mut u32).write_unaligned(0u32);
			let t202 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t202.wrapping_add(424usize) as *mut u32).write_unaligned(0u32);
			let t203 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t203.wrapping_add(428usize) as *mut u32).write_unaligned(0u32);
			let t204 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t204.wrapping_add(432usize) as *mut u32).write_unaligned(0u32);
			let t205 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t205.wrapping_add(436usize) as *mut u32).write_unaligned(0u32);
			let t206 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t206.wrapping_add(440usize) as *mut u32).write_unaligned(0u32);
			let t207 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t207.wrapping_add(444usize) as *mut u32).write_unaligned(0u32);
			let t208 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t208.wrapping_add(448usize) as *mut u32).write_unaligned(0u32);
			let t209 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t209.wrapping_add(452usize) as *mut u32).write_unaligned(0u32);
			let t210 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t210.wrapping_add(456usize) as *mut u32).write_unaligned(0u32);
			let t211 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t211.wrapping_add(460usize) as *mut u32).write_unaligned(0u32);
			let t212 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t212.wrapping_add(464usize) as *mut u32).write_unaligned(0u32);
			let t213 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t213.wrapping_add(468usize) as *mut u32).write_unaligned(0u32);
			let t214 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t215 = i063dfadfd87d1465(l, lid0, live, (t0.as_ptr() as *const *const u8).read_unaligned(), (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t214, (t215.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((6u32) as u32)) & (1u32))) != 0) {
			let t216 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t216.wrapping_add(344usize) as *mut u32).write_unaligned(2u32);
			let t217 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t217.wrapping_add(348usize) as *mut u32).write_unaligned(0u32);
			let t218 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t218.wrapping_add(352usize) as *mut u32).write_unaligned(0u32);
			let t219 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t219.wrapping_add(356usize) as *mut u32).write_unaligned(0u32);
			let t220 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t220.wrapping_add(360usize) as *mut u32).write_unaligned(0u32);
			let t221 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t221.wrapping_add(364usize) as *mut u32).write_unaligned(0u32);
			let t222 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t222.wrapping_add(368usize) as *mut u32).write_unaligned(0u32);
			let t223 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t223.wrapping_add(372usize) as *mut u32).write_unaligned(0u32);
			let t224 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t224.wrapping_add(376usize) as *mut u32).write_unaligned(0u32);
			let t225 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t225.wrapping_add(380usize) as *mut u32).write_unaligned(0u32);
			let t226 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t226.wrapping_add(384usize) as *mut u32).write_unaligned(0u32);
			let t227 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t227.wrapping_add(388usize) as *mut u32).write_unaligned(0u32);
			let t228 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t228.wrapping_add(392usize) as *mut u32).write_unaligned(256u32);
			let t229 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t229.wrapping_add(396usize) as *mut u32).write_unaligned(0u32);
			let t230 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t230.wrapping_add(400usize) as *mut u32).write_unaligned(0u32);
			let t231 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t231.wrapping_add(404usize) as *mut u32).write_unaligned(0u32);
			let t232 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t232.wrapping_add(408usize) as *mut u32).write_unaligned(0u32);
			let t233 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t233.wrapping_add(412usize) as *mut u32).write_unaligned(0u32);
			let t234 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t234.wrapping_add(416usize) as *mut u32).write_unaligned(0u32);
			let t235 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t235.wrapping_add(420usize) as *mut u32).write_unaligned(0u32);
			let t236 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t236.wrapping_add(424usize) as *mut u32).write_unaligned(0u32);
			let t237 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t237.wrapping_add(428usize) as *mut u32).write_unaligned(0u32);
			let t238 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t238.wrapping_add(432usize) as *mut u32).write_unaligned(0u32);
			let t239 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t239.wrapping_add(436usize) as *mut u32).write_unaligned(0u32);
			let t240 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t240.wrapping_add(440usize) as *mut u32).write_unaligned(0u32);
			let t241 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t241.wrapping_add(444usize) as *mut u32).write_unaligned(0u32);
			let t242 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t242.wrapping_add(448usize) as *mut u32).write_unaligned(0u32);
			let t243 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t243.wrapping_add(452usize) as *mut u32).write_unaligned(0u32);
			let t244 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t244.wrapping_add(456usize) as *mut u32).write_unaligned(0u32);
			let t245 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t245.wrapping_add(460usize) as *mut u32).write_unaligned(0u32);
			let t246 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t246.wrapping_add(464usize) as *mut u32).write_unaligned(0u32);
			let t247 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t247.wrapping_add(468usize) as *mut u32).write_unaligned(0u32);
			let t248 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t249 = i063dfadfd87d1465(l, lid0, live, (t0.as_ptr() as *const *const u8).read_unaligned(), (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t248, (t249.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((7u32) as u32)) & (1u32))) != 0) {
			let t250 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t250.wrapping_add(344usize) as *mut u32).write_unaligned(2u32);
			let t251 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t251.wrapping_add(348usize) as *mut u32).write_unaligned(0u32);
			let t252 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t252.wrapping_add(352usize) as *mut u32).write_unaligned(0u32);
			let t253 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t253.wrapping_add(356usize) as *mut u32).write_unaligned(0u32);
			let t254 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t254.wrapping_add(360usize) as *mut u32).write_unaligned(0u32);
			let t255 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t255.wrapping_add(364usize) as *mut u32).write_unaligned(0u32);
			let t256 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t256.wrapping_add(368usize) as *mut u32).write_unaligned(0u32);
			let t257 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t257.wrapping_add(372usize) as *mut u32).write_unaligned(0u32);
			let t258 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t258.wrapping_add(376usize) as *mut u32).write_unaligned(0u32);
			let t259 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t259.wrapping_add(380usize) as *mut u32).write_unaligned(0u32);
			let t260 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t260.wrapping_add(384usize) as *mut u32).write_unaligned(0u32);
			let t261 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t261.wrapping_add(388usize) as *mut u32).write_unaligned(0u32);
			let t262 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t262.wrapping_add(392usize) as *mut u32).write_unaligned(256u32);
			let t263 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t263.wrapping_add(396usize) as *mut u32).write_unaligned(0u32);
			let t264 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t264.wrapping_add(400usize) as *mut u32).write_unaligned(0u32);
			let t265 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t265.wrapping_add(404usize) as *mut u32).write_unaligned(0u32);
			let t266 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t266.wrapping_add(408usize) as *mut u32).write_unaligned(0u32);
			let t267 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t267.wrapping_add(412usize) as *mut u32).write_unaligned(0u32);
			let t268 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t268.wrapping_add(416usize) as *mut u32).write_unaligned(0u32);
			let t269 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t269.wrapping_add(420usize) as *mut u32).write_unaligned(0u32);
			let t270 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t270.wrapping_add(424usize) as *mut u32).write_unaligned(0u32);
			let t271 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t271.wrapping_add(428usize) as *mut u32).write_unaligned(0u32);
			let t272 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t272.wrapping_add(432usize) as *mut u32).write_unaligned(0u32);
			let t273 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t273.wrapping_add(436usize) as *mut u32).write_unaligned(0u32);
			let t274 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t274.wrapping_add(440usize) as *mut u32).write_unaligned(0u32);
			let t275 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t275.wrapping_add(444usize) as *mut u32).write_unaligned(0u32);
			let t276 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t276.wrapping_add(448usize) as *mut u32).write_unaligned(0u32);
			let t277 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t277.wrapping_add(452usize) as *mut u32).write_unaligned(0u32);
			let t278 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t278.wrapping_add(456usize) as *mut u32).write_unaligned(0u32);
			let t279 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t279.wrapping_add(460usize) as *mut u32).write_unaligned(0u32);
			let t280 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t280.wrapping_add(464usize) as *mut u32).write_unaligned(0u32);
			let t281 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t281.wrapping_add(468usize) as *mut u32).write_unaligned(0u32);
			let t282 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t283 = i063dfadfd87d1465(l, lid0, live, (t0.as_ptr() as *const *const u8).read_unaligned(), (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t282, (t283.wrapping_add(24usize) as *const u64).read_unaligned());
		}
	}
}

/// `merge_enc_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i515b20eaed319a87(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = i8ed26b9395511df8(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	if (((gid0) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 15))) {
		return;
	} else {
		let t1 = iota(gid0);
		let t2 = Z1;
		let t3: R<1> = R([vcneq_u32(t1[0], t2[0])]);
		let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
		{
			live = R([vbicq_u32(live[0], t4[0])]);
		}
		if any(&live) {
			if ((ph.k) == (0u32)) {
				let t5 = bits(&live);
				let mut t6 = t5;
				while t6 != 0 {
					let j = t6.trailing_zeros() as usize;
					t6 &= t6 - 1;
					i4b0f5b149704c945(l, lid0, t0.as_ptr());
				}
			}
			x29 = 0u32;
			loop {
				if !(x29 < ph.w) { break; }
				x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t8: R<1>;
					let t9 = bits(&live);
					let mut t10 = [0u32; 16];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x31);
						t10[j] = if t12 { u32::MAX } else { 0 };
					}
					t8 = core::mem::transmute::<[u32; 16], R<1>>(t10);
					t7 = R([vmvnq_u32(t8[0])]);
				}
				x32 = t7;
				let t13: R<1> = R([vandq_u32(x32[0], live[0])]);
				if any(&t13) {
					(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t14 = Z1;
				let t15: R<1> = R([vandq_u32(live[0], x32[0])]);
				let t16: R<1> = R([vbicq_u32(live[0], x32[0])]);
				if any(&t15) {
					let t17: R<1>;
					let t18 = bits(&t15);
					if t18.count_ones() <= 2 {
						let mut t19 = [0u32; 16];
						let mut t20 = t18;
						while t20 != 0 {
							let j = t20.trailing_zeros() as usize;
							t20 &= t20 - 1;
							let t21: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t23: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t25 = i0e36ee69ed2777f9(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = core::mem::transmute::<[u32; 16], R<1>>(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = i0e36ee69ed2777f9(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
						t17 = splat(t30);
					}
					t14 = R([vbslq_u32(t15[0], t17[0], t14[0])]);
				}
				{
					t14 = R([vbslq_u32(t16[0], t2[0], t14[0])]);
				}
				let t31 = bits(&live);
				let t32 = core::mem::transmute::<R<1>, [u32; 16]>(t14);
				let mut t33 = t31;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					idc2664276807d1d5(l, lid0, x30, ph, t32[j]);
				}
				let t34 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t35 = bits(&live);
			let mut t36 = t35;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				ifa39a623ee81741a(l, lid0, meter, ph);
			}
		}
	}
}

/// `clif_f17_end_stated`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i51d4c08491f2c0c7(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i678735e06c98d110(l, lid0, live, x0, x1, x2, x3);
	let t1 = i288646d9ce0e4ff8(l, lid0, live, x0, x1, x2, x3);
	res = R([vaddq_u32(t0[0], t1[0])]);
	return res;
}

/// `uglycl_gate_run_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i51ed6a06f600de7c(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = i8ed26b9395511df8(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	if (((gid0) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 15))) {
		return;
	} else {
		let t1 = iota(gid0);
		let t2 = Z1;
		let t3: R<1> = R([vcneq_u32(t1[0], t2[0])]);
		let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
		{
			live = R([vbicq_u32(live[0], t4[0])]);
		}
		if any(&live) {
			if ((ph.k) == (0u32)) {
				let t5 = bits(&live);
				let mut t6 = t5;
				while t6 != 0 {
					let j = t6.trailing_zeros() as usize;
					t6 &= t6 - 1;
					i4b0f5b149704c945(l, lid0, t0.as_ptr());
				}
			}
			x29 = 0u32;
			loop {
				if !(x29 < ph.w) { break; }
				x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t8: R<1>;
					let t9 = bits(&live);
					let mut t10 = [0u32; 16];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x31);
						t10[j] = if t12 { u32::MAX } else { 0 };
					}
					t8 = core::mem::transmute::<[u32; 16], R<1>>(t10);
					t7 = R([vmvnq_u32(t8[0])]);
				}
				x32 = t7;
				let t13: R<1> = R([vandq_u32(x32[0], live[0])]);
				if any(&t13) {
					(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t14 = Z1;
				let t15: R<1> = R([vandq_u32(live[0], x32[0])]);
				let t16: R<1> = R([vbicq_u32(live[0], x32[0])]);
				if any(&t15) {
					let t17: R<1>;
					let t18 = bits(&t15);
					if t18.count_ones() <= 2 {
						let mut t19 = [0u32; 16];
						let mut t20 = t18;
						while t20 != 0 {
							let j = t20.trailing_zeros() as usize;
							t20 &= t20 - 1;
							let t21: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t23: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t25 = i42130e894f645f08(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = core::mem::transmute::<[u32; 16], R<1>>(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = i42130e894f645f08(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
						t17 = splat(t30);
					}
					t14 = R([vbslq_u32(t15[0], t17[0], t14[0])]);
				}
				{
					t14 = R([vbslq_u32(t16[0], t2[0], t14[0])]);
				}
				let t31 = bits(&live);
				let t32 = core::mem::transmute::<R<1>, [u32; 16]>(t14);
				let mut t33 = t31;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					idc2664276807d1d5(l, lid0, x30, ph, t32[j]);
				}
				let t34 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t35 = bits(&live);
			let mut t36 = t35;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				ifa39a623ee81741a(l, lid0, meter, ph);
			}
		}
	}
}

/// `i128_lt`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i51f172e069326144(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8) -> bool {
    let a0: i64 = (x0.wrapping_add(8usize) as *const i64).read_unaligned();
    let a1: i64 = (x1.wrapping_add(8usize) as *const i64).read_unaligned();
    let a2: u64 = (x0 as *const u64).read_unaligned();
    let a3: u64 = (x1 as *const u64).read_unaligned();
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let mut t0: bool = a0 < a1;
	if !t0 {
		let mut t1: bool = a0 == a1;
		if t1 {
			t1 = a2 < a3;
		}
		t0 = t1;
	}
	res = t0;
	return res;
}

/// `ord_a1`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5251d5b53e91f8ab(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
    let a0: u32 = (x0.wrapping_add(108usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(132usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(120usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = iedb8ce0982f937db(l, lid0, live, a0);
	let t1: u32;
	if (((t0).checked_rem(2u32).unwrap_or(0)) == (0u32)) {
		t1 = a1;
	} else {
		t1 = a2;
	}
	res = t1;
	return res;
}

/// `state_first`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i52629d8554c0e30b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: R<2>) -> R<1> {
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(x1);
	let t1 = i98612c1abeff0a00(l, lid0, live, x0, t0, x2, x3);
	res = ic4212d2e419de5ad(l, lid0, live, t1.as_ptr() as *const u8, 0u32);
	return res;
}

/// `seq_val`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i529e51ebadac0260(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i6a3153307fbdb636(l, lid0, live, x0b, x0i, x1b, x1i, x2);
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x1b as *const u8, t1, 32);
	let t3 = Z1;
	let t4: R<1> = R([vceqq_u32(t2[0], t3[0])]);
	let mut t5 = Z2;
	let t6: R<1> = R([vandq_u32(live[0], t4[0])]);
	let t7: R<1> = R([vbicq_u32(live[0], t4[0])]);
	if any(&t6) {
		let t8 = ix_on(t6, t0);
		let t9 = ld_u32(x1b.wrapping_add(8u64 as usize) as *const u8, t8, 32);
		let t10 = ix_on(t6, t0);
		let t11 = ld_u32(x1b.wrapping_add(8u64 as usize) as *const u8, t10, 32);
		let t12 = splat(3u32);
		let t13: R<1> = R([vcgeq_u32(t11[0], t12[0])]);
		let t14 = iff38a2b3372a4841(l, lid0, t6, x0b, x0i, x1b, x1i, x2, t13);
		let t15: R<2>;
		let t16 = bits(&t6);
		if t16.count_ones() <= 2 {
			let t17 = core::mem::transmute::<R<1>, [u32; 16]>(t9);
			let t18 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
			let t19 = core::mem::transmute::<R<2>, [u32; 32]>(t14);
			let mut t20 = [0u32; 32];
			let mut t21 = t16;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = iefb0112ff9c6b25b(l, lid0, splat(u32::MAX), t17[j], ((t18[16 + j] as u64) << 32 | t18[j] as u64) as i64, ((t19[16 + j] as u64) << 32 | t19[j] as u64) as i64);
				let t23: u64 = t22 as u64;
				t20[j] = t23 as u32;
				t20[16 + j] = (t23 >> 32) as u32;
			}
			t15 = core::mem::transmute::<[u32; 32], R<2>>(t20);
		} else {
			t15 = ie95de5869cc4d87b(l, lid0, t6, t9, x3, t14);
		}
		t5 = R(core::array::from_fn(|r| vbslq_u32(t6[0], t15[r], t5[r])));
	}
	{
		t5 = R(core::array::from_fn(|r| vbslq_u32(t7[0], x3[r], t5[r])));
	}
	res = t5;
	return res;
}

/// `src_cmp`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i52c3f2e5ab9b8835(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<1> {
	let mut x3: u32 = 0;
	let [mut x4, mut x5] = [Z1; 2];
	let [mut x6, mut x7] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = 0u32;
	x4 = ieca28be3e006d6f7(l, lid0, live, x0b, x0i);
	let mut t0 = live;
	loop {
		let t1 = splat(x3);
		let t2: R<1> = R([vcltq_u32(t1[0], x4[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3 = iota(x0i);
		let t4 = ix_on(t0, t3);
		let t5 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t4, 208);
		let t6 = t5 + splat64(48u32.wrapping_add(x3) as u64);
		x5 = lda_u8(t6, t0);
		x6 = ibecfb676ea99930c(l, lid0, t0, x0b, x0i, x1, x5);
		x7 = ibecfb676ea99930c(l, lid0, t0, x0b, x0i, x2, x5);
		let t7 = ne64(x6, x7);
		let t8: R<1> = R([vandq_u32(t0[0], t7[0])]);
		{
			let t9 = lt64s(x6, x7);
			let mut t10 = Z1;
			let t11: R<1> = R([vandq_u32(t8[0], t9[0])]);
			let t12: R<1> = R([vbicq_u32(t8[0], t9[0])]);
			{
				let t13 = splat((-1i32) as u32);
				t10 = R([vbslq_u32(t11[0], t13[0], t10[0])]);
			}
			{
				let t14 = splat(1i32 as u32);
				t10 = R([vbslq_u32(t12[0], t14[0], t10[0])]);
			}
			res = R([vbslq_u32(t8[0], t10[0], res[0])]);
			live = R([vbicq_u32(live[0], t8[0])]);
		}
		let t15: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t16 = x3;
		x3 = x3.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t17 = splat(0i32 as u32);
		res = R([vbslq_u32(live[0], t17[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `wv_end`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i52fcb1c89286f0bd(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32, x5: u32) -> R<1> {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let [mut x8, mut x9, mut x10, mut x11] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ida1ddee9d697f8f3(l, lid0, live, x2, x3, 0u32);
	x6 = (x2.wrapping_add((t0 as u64) as usize) as *const u32).read_unaligned();
	x7 = iefafc038501827ae(l, lid0, live, x0, x6, x4);
	let t1 = ic848a1b9e59e9e96(l, lid0, live, x0, x7);
	let t2 = i094ffa6fb960e195(l, lid0, live, t1);
	if !(t2) {
		res = splat(4294967295u32);
		return res;
	}
	let t3 = ic848a1b9e59e9e96(l, lid0, live, x0, x7);
	if ((t3) == (8u32)) {
		res = splat(4294967294u32);
		return res;
	}
	let t4 = splat(4294967295u32);
	x9 = t4;
	let t5 = i40d7fc972253f69e(l, lid0, live, x0, x6);
	if ((t5) == (0u32)) {
		let t6 = ib46858e26e0899ab(l, lid0, live, x0, x6);
		x8 = splat((x0.wrapping_add((t6.wrapping_add(44u32) as u64) as usize) as *const u32).read_unaligned());
	} else {
		let t7 = i45f0b33370fd0a0b(l, lid0, live, x0, x7);
		x9 = ia84cdeba6a5c086c(l, lid0, live, x1, t7);
		let t8: R<1> = R([vceqq_u32(x9[0], t4[0])]);
		let t9: R<1> = R([vbicq_u32(live[0], t8[0])]);
		let mut t10: R<1> = t8;
		if any(&t9) {
			let t11: R<1>;
			let t12 = bits(&t9);
			if t12.count_ones() <= 2 {
				let t13 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
				let mut t14 = [0u32; 16];
				let mut t15 = t12;
				while t15 != 0 {
					let j = t15.trailing_zeros() as usize;
					t15 &= t15 - 1;
					let t16 = i096e30986a79374c(l, lid0, splat(u32::MAX), x1, t13[j], 4u32);
					t14[j] = t16;
				}
				t11 = core::mem::transmute::<[u32; 16], R<1>>(t14);
			} else {
				let t17 = splat64(x1 as usize as u64);
				t11 = i5fc9e3d704c246fd(l, lid0, t9, t17, x9, 4u32);
			}
			let t18: R<1> = R([vceqq_u32(t11[0], t4[0])]);
			t10 = R([vbslq_u32(t9[0], t18[0], t10[0])]);
		}
		let t19: R<1> = R([vandq_u32(live[0], t10[0])]);
		{
			let t20 = splat(4294967293u32);
			res = R([vbslq_u32(t19[0], t20[0], res[0])]);
			live = R([vbicq_u32(live[0], t19[0])]);
		}
		if any(&live) {
			let t21: R<1>;
			let t22 = bits(&live);
			if t22.count_ones() <= 2 {
				let t23 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
				let mut t24 = [0u32; 16];
				let mut t25 = t22;
				while t25 != 0 {
					let j = t25.trailing_zeros() as usize;
					t25 &= t25 - 1;
					let t26 = i096e30986a79374c(l, lid0, splat(u32::MAX), x1, t23[j], 4u32);
					t24[j] = t26;
				}
				t21 = core::mem::transmute::<[u32; 16], R<1>>(t24);
			} else {
				let t27 = splat64(x1 as usize as u64);
				t21 = i5fc9e3d704c246fd(l, lid0, live, t27, x9, 4u32);
			}
			x8 = t21;
		}
	}
	if any(&live) {
		let t28: R<1> = R([vceqq_u32(x8[0], t4[0])]);
		let t29: R<1> = R([vshlq_u32(x8[0], vdupq_n_s32(-3))]);
		let t30 = splat(x5);
		let t31: R<1> = R([vcneq_u32(t29[0], t30[0])]);
		let t32: R<1> = R([vorrq_u32(t28[0], t31[0])]);
		let t33: R<1> = R([vandq_u32(live[0], t32[0])]);
		{
			res = R([vbslq_u32(t33[0], t4[0], res[0])]);
			live = R([vbicq_u32(live[0], t33[0])]);
		}
		if any(&live) {
			let t34: R<1> = R([vcneq_u32(x9[0], t4[0])]);
			let t35: R<1> = R([vandq_u32(live[0], t34[0])]);
			let mut t36: R<1> = t34;
			if any(&t35) {
				let t37: R<1>;
				let t38 = bits(&t35);
				if t38.count_ones() <= 2 {
					let mut t39 = [0u32; 16];
					let mut t40 = t38;
					while t40 != 0 {
						let j = t40.trailing_zeros() as usize;
						t40 &= t40 - 1;
						let t41 = if0ed75b927b07bcc(l, lid0, splat(u32::MAX), x0, x7);
						t39[j] = if t41 { u32::MAX } else { 0 };
					}
					t37 = core::mem::transmute::<[u32; 16], R<1>>(t39);
				} else {
					let t42 = if0ed75b927b07bcc(l, lid0, t35, x0, x7);
					t37 = splat(if t42 { u32::MAX } else { 0 });
				}
				t36 = R([vbslq_u32(t35[0], t37[0], t36[0])]);
			}
			let t43: R<1> = R([vandq_u32(live[0], t36[0])]);
			if any(&t43) {
				let t44: R<1>;
				let t45 = bits(&t43);
				if t45.count_ones() <= 2 {
					let t46 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
					let mut t47 = [0u32; 16];
					let mut t48 = t45;
					while t48 != 0 {
						let j = t48.trailing_zeros() as usize;
						t48 &= t48 - 1;
						let t49 = i096e30986a79374c(l, lid0, splat(u32::MAX), x1, t46[j], 7u32);
						t47[j] = t49;
					}
					t44 = core::mem::transmute::<[u32; 16], R<1>>(t47);
				} else {
					let t50 = splat64(x1 as usize as u64);
					t44 = i5fc9e3d704c246fd(l, lid0, t43, t50, x9, 7u32);
				}
				x10 = t44;
				let t51: R<1> = R([vceqq_u32(x10[0], t4[0])]);
				let mut t52 = Z1;
				let t53: R<1> = R([vandq_u32(t43[0], t51[0])]);
				let t54: R<1> = R([vbicq_u32(t43[0], t51[0])]);
				{
					t52 = R([vbslq_u32(t53[0], t4[0], t52[0])]);
				}
				if any(&t54) {
					let t55: R<1>;
					let t56 = bits(&t54);
					if t56.count_ones() <= 2 {
						let t57 = core::mem::transmute::<R<1>, [u32; 16]>(x10);
						let mut t58 = [0u32; 16];
						let mut t59 = t56;
						while t59 != 0 {
							let j = t59.trailing_zeros() as usize;
							t59 &= t59 - 1;
							let t60 = i096e30986a79374c(l, lid0, splat(u32::MAX), x1, t57[j], 4u32);
							t58[j] = t60;
						}
						t55 = core::mem::transmute::<[u32; 16], R<1>>(t58);
					} else {
						let t61 = splat64(x1 as usize as u64);
						t55 = i5fc9e3d704c246fd(l, lid0, t54, t61, x10, 4u32);
					}
					t52 = R([vbslq_u32(t54[0], t55[0], t52[0])]);
				}
				x11 = t52;
				let t62: R<1> = R([vceqq_u32(x11[0], t4[0])]);
				let t63: R<1> = R([vshlq_u32(x11[0], vdupq_n_s32(-3))]);
				let t64 = splat(x5);
				let t65: R<1> = R([vcneq_u32(t63[0], t64[0])]);
				let t66: R<1> = R([vorrq_u32(t62[0], t65[0])]);
				let t67: R<1> = R([vandq_u32(t43[0], t66[0])]);
				{
					let t68 = splat(4294967292u32);
					res = R([vbslq_u32(t67[0], t68[0], res[0])]);
					live = R([vbicq_u32(live[0], t67[0])]);
				}
			}
			if any(&live) {
				let t69: R<1> = R([vandq_u32(x8[0], vdupq_n_u32(7u32))]);
				res = R([vbslq_u32(live[0], t69[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `wv_put`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i530c0a62a65041a1(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<2>, x3: R<1>, x4: R<1>, x5: R<1>, x6: R<1>) {
	let mut x9: u32 = 0;
	let [mut x7, mut x8] = [Z1; 2];
	let mut live = k;
	if !any(&live) { return; }
	x7 = if5adf496533b22be(l, lid0, live, x0);
	let t0 = Z1;
	x8 = i5eb6b67aede8ef98(l, lid0, live, x2, x3, t0);
	x9 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = splat(x9);
		let t3: R<1> = R([vcltq_u32(t2[0], x7[0])]);
		t1 = R([vandq_u32(t1[0], t3[0])]);
		if !any(&t1) { break; }
		let t4: R<1>;
		if ((x9) == (3u32)) {
			t4 = t0;
		} else {
			let t5: R<1>;
			let t6 = bits(&t1);
			if t6.count_ones() <= 2 {
				let t7 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
				let t8 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
				let mut t9 = [0u32; 16];
				let mut t10 = t6;
				while t10 != 0 {
					let j = t10.trailing_zeros() as usize;
					t10 &= t10 - 1;
					let t11 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t7[16 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, t8[j], x9);
					t9[j] = t11;
				}
				t5 = core::mem::transmute::<[u32; 16], R<1>>(t9);
			} else {
				let t12 = splat(x9);
				t5 = i5eb6b67aede8ef98(l, lid0, t1, x0, x1, t12);
			}
			let t13: R<1> = R([t5[0]]);
			let t14 = x0 + cat_w(t13, Z1);
			t4 = lda_u32(t14, t1);
		}
		let t15 = splat(4u32.wrapping_mul(x9));
		let t16: R<1> = R([vaddq_u32(x8[0], t15[0])]);
		let t17: R<1> = R([t16[0]]);
		let t18 = x2 + cat_w(t17, Z1);
		sta_u32(t18, t1, t4);
		let t19: R<1> = R([vandq_u32(t1[0], live[0])]);
		let t20 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	let t21 = splat(2u32);
	let t22 = i5eb6b67aede8ef98(l, lid0, live, x0, x1, t21);
	let t23: R<1> = R([t22[0]]);
	let t24 = x0 + cat_w(t23, Z1);
	let t25 = lda_u32(t24, live);
	let t26: R<1> = R([vmulq_u32(t25[0], x4[0])]);
	let t27 = splat(8u32);
	let t28: R<1> = R([vaddq_u32(x8[0], t27[0])]);
	let t29: R<1> = R([t28[0]]);
	let t30 = x2 + cat_w(t29, Z1);
	sta_u32(t30, live, t26);
	let t31 = splat(4294967295u32);
	let t32: R<1> = R([vcneq_u32(x5[0], t31[0])]);
	let t33: R<1> = R([vandq_u32(live[0], t32[0])]);
	{
		let t34 = splat(4u32);
		let t35: R<1> = R([vaddq_u32(t34[0], x5[0])]);
		let t36: R<1> = R([vmulq_u32(t34[0], t35[0])]);
		let t37: R<1> = R([vaddq_u32(x8[0], t36[0])]);
		let t38: R<1> = R([t37[0]]);
		let t39 = x2 + cat_w(t38, Z1);
		sta_u32(t39, t33, x6);
	}
}

/// `atoms_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i53284a6378676c6b(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> [[u8; 16]; 16] {
	let mut x1_12: u32 = 0;
	let mut x1_8 = Z1;
	let mut x1_0 = Z2;
	let mut live = k;
	let mut res: [[u8; 16]; 16] = [[0u8; 16]; 16];
	if !any(&live) { return res; }
	x1_0 = splat64((0usize as *const u8) as usize as u64);
	let t0 = addrs_w(x1_0, live);
	x1_8 = Z1;
	x1_12 = 0u32;
	x1_0 = x0;
	let t1 = addrs_w(x1_0, live);
	let t2 = x0 + splat64(40u64);
	x1_8 = lda_u32(t2, live);
	let mut t3 = [[0u8; 16]; 16];
	let t4 = core::mem::transmute::<R<2>, [u32; 32]>(x1_0);
	let t5 = core::mem::transmute::<R<1>, [u32; 16]>(x1_8);
	for j in 0..16 { (t3[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t4[16 + j] as u64) << 32 | t4[j] as u64) as usize as *const u8); (t3[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t5[j]); (t3[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(x1_12); }
	for j in 0..16 { { res[j] = (((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `enc_dict`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i53977aa993d17edb(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> [u8; 64] {
    let a0: u32 = (x0.wrapping_add(84usize) as *const u32).read_unaligned();
    let a1: i64 = (x0 as *const i64).read_unaligned();
    let a2: bool = (x0.wrapping_add(88usize) as *const bool).read_unaligned();
    let a3: u32 = (x0.wrapping_add(160usize) as *const u32).read_unaligned();
    let a4: u64 = (x0.wrapping_add(240usize) as *const u64).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u64 = 0;
	let mut x5: u64 = 0;
	let mut x2_0: u32 = 0;
	let mut x2_4: u32 = 0;
	let mut x2_8: u32 = 0;
	let mut x2_12: u32 = 0;
	let mut x2_16: u32 = 0;
	let mut x2_20: u32 = 0;
	let mut x2_24: u32 = 0;
	let mut x2_28: u32 = 0;
	let mut x2_32: u32 = 0;
	let mut x2_36: u32 = 0;
	let mut x2_40: u32 = 0;
	let mut x2_44: u32 = 0;
	let mut x2_48: u64 = 0;
	let mut x2_56: u64 = 0;
	let mut live = k;
	let mut res: [u8; 64] = [0u8; 64];
	if !any(&live) { return res; }
	let t0 = id5b56aa1e377c4f9(l, lid0, live, a0, a1);
	x2_0 = (t0.as_ptr() as *const u32).read_unaligned();
	x2_4 = (t0.as_ptr().wrapping_add(4) as *const u32).read_unaligned();
	x2_8 = (t0.as_ptr().wrapping_add(8) as *const u32).read_unaligned();
	x2_12 = (t0.as_ptr().wrapping_add(12) as *const u32).read_unaligned();
	x2_16 = (t0.as_ptr().wrapping_add(16) as *const u32).read_unaligned();
	x2_20 = (t0.as_ptr().wrapping_add(20) as *const u32).read_unaligned();
	x2_24 = (t0.as_ptr().wrapping_add(24) as *const u32).read_unaligned();
	x2_28 = (t0.as_ptr().wrapping_add(28) as *const u32).read_unaligned();
	x2_32 = (t0.as_ptr().wrapping_add(32) as *const u32).read_unaligned();
	x2_36 = (t0.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
	x2_40 = (t0.as_ptr().wrapping_add(40) as *const u32).read_unaligned();
	x2_44 = (t0.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
	x2_48 = (t0.as_ptr().wrapping_add(48) as *const u64).read_unaligned();
	x2_56 = (t0.as_ptr().wrapping_add(56) as *const u64).read_unaligned();
	let mut t1: bool = a2;
	if !t1 {
		t1 = x1 < 2u32;
	}
	if t1 {
		let mut t2 = [0u8; 64];
		(t2.as_mut_ptr().add(0) as *mut u32).write_unaligned(x2_0);
		(t2.as_mut_ptr().add(4) as *mut u32).write_unaligned(x2_4);
		(t2.as_mut_ptr().add(8) as *mut u32).write_unaligned(x2_8);
		(t2.as_mut_ptr().add(12) as *mut u32).write_unaligned(x2_12);
		(t2.as_mut_ptr().add(16) as *mut u32).write_unaligned(x2_16);
		(t2.as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20);
		(t2.as_mut_ptr().add(24) as *mut u32).write_unaligned(x2_24);
		(t2.as_mut_ptr().add(28) as *mut u32).write_unaligned(x2_28);
		(t2.as_mut_ptr().add(32) as *mut u32).write_unaligned(x2_32);
		(t2.as_mut_ptr().add(36) as *mut u32).write_unaligned(x2_36);
		(t2.as_mut_ptr().add(40) as *mut u32).write_unaligned(x2_40);
		(t2.as_mut_ptr().add(44) as *mut u32).write_unaligned(x2_44);
		(t2.as_mut_ptr().add(48) as *mut u64).write_unaligned(x2_48);
		(t2.as_mut_ptr().add(56) as *mut u64).write_unaligned(x2_56);
		res = (t2.as_ptr() as *const [u8; 64]).read_unaligned();
		return res;
	}
	x3 = ib888c62cc25f3a1c(l, lid0, live, x1.wrapping_sub(1u32) as u64);
	x4 = i0923fb02808295b1(l, lid0, live, a0 as u64, x3);
	x5 = i0923fb02808295b1(l, lid0, live, x1 as u64, a3);
	if (((x4).wrapping_add(x5)) >= (a4)) {
		let mut t3 = [0u8; 64];
		(t3.as_mut_ptr().add(0) as *mut u32).write_unaligned(x2_0);
		(t3.as_mut_ptr().add(4) as *mut u32).write_unaligned(x2_4);
		(t3.as_mut_ptr().add(8) as *mut u32).write_unaligned(x2_8);
		(t3.as_mut_ptr().add(12) as *mut u32).write_unaligned(x2_12);
		(t3.as_mut_ptr().add(16) as *mut u32).write_unaligned(x2_16);
		(t3.as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20);
		(t3.as_mut_ptr().add(24) as *mut u32).write_unaligned(x2_24);
		(t3.as_mut_ptr().add(28) as *mut u32).write_unaligned(x2_28);
		(t3.as_mut_ptr().add(32) as *mut u32).write_unaligned(x2_32);
		(t3.as_mut_ptr().add(36) as *mut u32).write_unaligned(x2_36);
		(t3.as_mut_ptr().add(40) as *mut u32).write_unaligned(x2_40);
		(t3.as_mut_ptr().add(44) as *mut u32).write_unaligned(x2_44);
		(t3.as_mut_ptr().add(48) as *mut u64).write_unaligned(x2_48);
		(t3.as_mut_ptr().add(56) as *mut u64).write_unaligned(x2_56);
		res = (t3.as_ptr() as *const [u8; 64]).read_unaligned();
		return res;
	}
	x2_0 = 5u32;
	x2_4 = a3;
	x2_8 = x3;
	x2_12 = x1;
	x2_48 = x4;
	x2_56 = x5;
	let mut t4 = [0u8; 64];
	(t4.as_mut_ptr().add(0) as *mut u32).write_unaligned(x2_0);
	(t4.as_mut_ptr().add(4) as *mut u32).write_unaligned(x2_4);
	(t4.as_mut_ptr().add(8) as *mut u32).write_unaligned(x2_8);
	(t4.as_mut_ptr().add(12) as *mut u32).write_unaligned(x2_12);
	(t4.as_mut_ptr().add(16) as *mut u32).write_unaligned(x2_16);
	(t4.as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20);
	(t4.as_mut_ptr().add(24) as *mut u32).write_unaligned(x2_24);
	(t4.as_mut_ptr().add(28) as *mut u32).write_unaligned(x2_28);
	(t4.as_mut_ptr().add(32) as *mut u32).write_unaligned(x2_32);
	(t4.as_mut_ptr().add(36) as *mut u32).write_unaligned(x2_36);
	(t4.as_mut_ptr().add(40) as *mut u32).write_unaligned(x2_40);
	(t4.as_mut_ptr().add(44) as *mut u32).write_unaligned(x2_44);
	(t4.as_mut_ptr().add(48) as *mut u64).write_unaligned(x2_48);
	(t4.as_mut_ptr().add(56) as *mut u64).write_unaligned(x2_56);
	res = (t4.as_ptr() as *const [u8; 64]).read_unaligned();
	return res;
}

/// `ukl_tg_min`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i546f9f6ad91caeb2(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: u32, x2: u32, shared: *const u8) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x8 = Z1;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = x1 & 15u32;
	x5 = x1 >> 4;
	x6 = x2.checked_div(16u32).unwrap_or(0);
	if ((x6) <= (1u32)) {
		res = ::rerail_ukl_lanes::lib_ukl::ukl_sg_min(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(live)), ::rerail_ukl_lanes::of32::<u32, 16>(core::mem::transmute::<R<1>, [u32; 16]>(x0))).0;
		return res;
	}
	x7 = ::rerail_ukl_lanes::lib_ukl::ukl_sg_min(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(live)), ::rerail_ukl_lanes::of32::<u32, 16>(core::mem::transmute::<R<1>, [u32; 16]>(x0))).0;
	let t0 = iota(x4);
	let t1 = Z1;
	let t2: R<1> = R([vceqq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		if any(&t3) { (shared.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x7); }
	}
	i20df2760bcb5ce2d(l, lid0, live);
	x8 = splat(4294967295u32);
	x9 = x4;
	let mut t4 = live;
	loop {
		let t5 = iota(x9);
		let t6 = splat(x6);
		let t7: R<1> = R([vcltq_u32(t5[0], t6[0])]);
		t4 = R([vandq_u32(t4[0], t7[0])]);
		if !any(&t4) { break; }
		let t8 = bits(&t4);
		if t8.count_ones() <= 2 {
			let mut t9 = t8;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
				let mut x8_j: u32 = t10[j];
				let mut x9_j: u32 = x9.wrapping_add(j as u32);
				loop {
					if !(x9_j < x6) { break; }
					let t11: u32;
					if (((shared.wrapping_add((((x9_j) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) < (x8_j)) {
						t11 = (shared.wrapping_add((x9_j as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
					} else {
						t11 = x8_j;
					}
					x8_j = t11;
					x9_j = x9_j.wrapping_add(16u32);
				}
				let mut t12 = words1(x8);
				t12[j] = x8_j as u32;
				x8 = regs1(t12);
			}
			break;
		}
		let mut t13: R<1>;
		if all(&t4) {
			let t14 = (shared as *const u32).add(x9 as usize);
			t13 = R([vld1q_u32(t14.add(0))]);
		} else {
			let t15 = ix_on(t4, t5);
			let t16 = shared as *const u32;
			let mut t17 = Z1;
			let t18 = words1(t15);
			t17 = ldj_u32(|j| t16.add(t18[j] as usize) as *const u8);
			t13 = t17;
		}
		let t19: R<1> = R([vcltq_u32(t13[0], x8[0])]);
		let mut t20 = Z1;
		let t21: R<1> = R([vandq_u32(t4[0], t19[0])]);
		let t22: R<1> = R([vbicq_u32(t4[0], t19[0])]);
		if any(&t21) {
			let mut t23: R<1>;
			if all(&t21) {
				let t24 = (shared as *const u32).add(x9 as usize);
				t23 = R([vld1q_u32(t24.add(0))]);
			} else {
				let t25 = ix_on(t21, t5);
				let t26 = shared as *const u32;
				let mut t27 = Z1;
				let t28 = words1(t25);
				t27 = ldj_u32(|j| t26.add(t28[j] as usize) as *const u8);
				t23 = t27;
			}
			t20 = R([vbslq_u32(t21[0], t23[0], t20[0])]);
		}
		{
			t20 = R([vbslq_u32(t22[0], x8[0], t20[0])]);
		}
		x8 = R([vbslq_u32(t4[0], t20[0], x8[0])]);
		let t29: R<1> = R([vandq_u32(t4[0], live[0])]);
		x9 = x9.wrapping_add(16u32);
	}
	x10 = ::rerail_ukl_lanes::lib_ukl::ukl_sg_min(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(live)), ::rerail_ukl_lanes::of32::<u32, 16>(core::mem::transmute::<R<1>, [u32; 16]>(x8))).0;
	i20df2760bcb5ce2d(l, lid0, live);
	res = x10;
	return res;
}

/// `gone_one`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5475c192bd879d1c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: *const u8, x4: u32, x5: u32, x6: *const u8, x7: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0: R<1>;
	if ((x5) != (0u32)) {
		t0 = i178615b6858e8c2e(l, lid0, live, x0, x1, x2, x3, x4, x5.wrapping_sub(1u32), x6, x7);
	} else {
		t0 = i5f561e30a71766d5(l, lid0, live, x0, x1, x2, x3, x4, x6, x7);
	}
	res = t0;
	return res;
}

/// `claim`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i54a9183b7f36eda7(l: &Launch, lid0: u32, k: R<1>, arg5: *const u8, x1: u32, x2: u32, x3: u32) -> R<1> {
	let mut x4: *const u8 = core::ptr::null();
	let [mut x5, mut x6, mut x7] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x4 = arg5.wrapping_add((60u32.wrapping_add(x1) as u64).wrapping_mul(4u64) as usize);
	x5 = splat((x4 as *const u32).read_unaligned());
	let mut t0 = live;
	loop {
		let t1 = splat(if true { u32::MAX } else { 0 });
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		let t2 = splat(x3);
		let t3: R<1> = R([vaddq_u32(x5[0], t2[0])]);
		let t4 = splat(1u32);
		let t5: R<1> = R([vsubq_u32(t3[0], t4[0])]);
		let t6 = splat(!x3.wrapping_sub(1u32));
		x6 = R([vandq_u32(t5[0], t6[0])]);
		let t7: R<1> = R([x6[0]]);
		let t8 = splat64(((x2 as u64) as usize as *const u8) as usize as u64) + cat_w(t7, Z1);
		let t9 = cat_w(lo(t8), hi(t8));
		let t10 = ia3080672d13df3c3(l, lid0, t0, arg5, x1, t9);
		let t11: R<1> = R([vmvnq_u32(t10[0])]);
		let t12: R<1> = R([vandq_u32(t0[0], t11[0])]);
		{
			let t13 = splat(4294967295u32);
			res = R([vbslq_u32(t12[0], t13[0], res[0])]);
			live = R([vbicq_u32(live[0], t12[0])]);
		}
		let t14: R<1> = R([vandq_u32(t0[0], live[0])]);
		if any(&t14) {
			let t15 = splat(x2);
			let t16: R<1> = R([vaddq_u32(x6[0], t15[0])]);
			x7 = core::mem::transmute::<[u32; 16], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_cas(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(t14)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 16>(x4 as usize), ::rerail_ukl_lanes::of32::<u32, 16>(core::mem::transmute::<R<1>, [u32; 16]>(x5)), ::rerail_ukl_lanes::of32::<u32, 16>(core::mem::transmute::<R<1>, [u32; 16]>(t16)))));
			let t17: R<1> = R([vceqq_u32(x7[0], x5[0])]);
			let t18: R<1> = R([vandq_u32(t14[0], t17[0])]);
			{
				res = R([vbslq_u32(t18[0], x6[0], res[0])]);
				live = R([vbicq_u32(live[0], t18[0])]);
			}
			let t19: R<1> = R([vandq_u32(t14[0], live[0])]);
			if any(&t19) {
				x5 = x7;
			}
		}
		let t20: R<1> = R([vandq_u32(t0[0], live[0])]);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	res
}

/// `clif_tape_end_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i54b378792b6314fd(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 21], x2: R<2>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = (12u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize;
	let t1 = splat(17u32);
	let t2: R<1> = R([vceqq_u32((*((*x1)[t0 / 8].as_mut_ptr().add((t0 % 8 / 4) * 1) as *mut R<1>)).0[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	if any(&t3) {
		let t4 = i918d9aa03d341b39(l, lid0, t3, x0, &mut (*x1), x2, x3);
		res = R([vbslq_u32(t3[0], t4[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t5 = i74495e5dab9b6037(l, lid0, live, x0, &mut (*x1), x2, x3);
		res = R([vbslq_u32(live[0], t5[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `wv_port`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i555a9be04285c0b4(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32, x5: u32) -> R<1> {
	let [mut x6, mut x7] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x6 = i52fcb1c89286f0bd(l, lid0, live, x0, x1, x2, x3, x4, x5);
	let t0 = ida1ddee9d697f8f3(l, lid0, live, x2, x3, 2u32);
	let mut t1 = splat(if ((x2.wrapping_add((t0 as u64) as usize) as *const u32).read_unaligned() as i32) < 0i32 { u32::MAX } else { 0 });
	if ((((((x2.wrapping_add(((t0) as u64) as usize) as *const u32).read_unaligned()) as i32)) < (0i32))) {
		let t2 = id333a434b2aa0040(l, lid0, live, x0, x1, x2, x3, x4);
		let t3 = splat(4294967295u32);
		t1 = R([vceqq_u32(t2[0], t3[0])]);
	}
	x7 = t1;
	let mut t4 = Z1;
	let t5: R<1> = R([vandq_u32(live[0], x7[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], x7[0])]);
	{
		let t7 = splat(2147483648u32);
		t4 = R([vbslq_u32(t5[0], t7[0], t4[0])]);
	}
	{
		let t8 = Z1;
		t4 = R([vbslq_u32(t6[0], t8[0], t4[0])]);
	}
	res = R([vorrq_u32(x6[0], t4[0])]);
	return res;
}

/// `fx_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i556270d6317fc0ac(l: &Launch, lid0: u32, k: R<1>, arg1: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32, x5: u32) -> [u8; 48] {
	let mut x6_0: *const u8 = core::ptr::null();
	let mut x6_8: *const u8 = core::ptr::null();
	let mut x6_16: *const u8 = core::ptr::null();
	let mut x6_24: u32 = 0;
	let mut x6_28: u32 = 0;
	let mut x6_32: u32 = 0;
	let mut x6_36: u32 = 0;
	let mut x6_40: u32 = 0;
	let mut x6_44: u32 = 0;
	let mut live = k;
	let mut res: [u8; 48] = [0u8; 48];
	if !any(&live) { return res; }
	x6_0 = arg1;
	x6_8 = x1;
	x6_16 = x2;
	x6_24 = x3;
	x6_28 = x4;
	x6_32 = (x1.wrapping_add(352usize) as *const u32).read_unaligned();
	x6_36 = (x1.wrapping_add(364usize) as *const u32).read_unaligned();
	x6_40 = (x1.wrapping_add(368usize) as *const u32).read_unaligned();
	x6_44 = x5;
	let mut t0 = [0u8; 48];
	(t0.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x6_0);
	(t0.as_mut_ptr().add(8) as *mut *const u8).write_unaligned(x6_8);
	(t0.as_mut_ptr().add(16) as *mut *const u8).write_unaligned(x6_16);
	(t0.as_mut_ptr().add(24) as *mut u32).write_unaligned(x6_24);
	(t0.as_mut_ptr().add(28) as *mut u32).write_unaligned(x6_28);
	(t0.as_mut_ptr().add(32) as *mut u32).write_unaligned(x6_32);
	(t0.as_mut_ptr().add(36) as *mut u32).write_unaligned(x6_36);
	(t0.as_mut_ptr().add(40) as *mut u32).write_unaligned(x6_40);
	(t0.as_mut_ptr().add(44) as *mut u32).write_unaligned(x6_44);
	res = (t0.as_ptr() as *const [u8; 48]).read_unaligned();
	return res;
}

/// `sk_few_add`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i55bbb84fbe7600ac(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: i64) -> R<1> {
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if (x3 as u64) < (x0.wrapping_add(16usize) as *const u64).read_unaligned() { u32::MAX } else { 0 });
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		let t2 = eq64(splat64((x0.wrapping_add(1360usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64), x1);
		let t3: R<1> = R([vandq_u32(t0[0], t2[0])]);
		if any(&t3) {
			if any(&t3) { (x0.wrapping_add(1360usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned((x0.wrapping_add(1360usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned().wrapping_add(x2)); }
			let t4 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t3[0], t4[0], res[0])]);
			live = R([vbicq_u32(live[0], t3[0])]);
		}
		let t5: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t6 = x3;
		x3 = x3.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		if (((x0.wrapping_add(16usize) as *const u64).read_unaligned()) == (64u64)) {
			let t7 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t7[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
		if any(&live) {
			let t8 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
			let t9 = bits(&live);
			if t9 != 0 { let j = 31 - t9.leading_zeros() as usize; (x0.wrapping_add(1360usize).wrapping_add((x0.wrapping_add(16usize) as *const u64).read_unaligned().wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(((t8[16 + j] as u64) << 32 | t8[j] as u64) as i64); }
			if any(&live) { (x0.wrapping_add(1360usize).wrapping_add((x0.wrapping_add(16usize) as *const u64).read_unaligned().wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(x2); }
			let t10 = (x0.wrapping_add(16usize) as *const u64).read_unaligned();
			if any(&live) { (x0.wrapping_add(16usize) as *mut u64).write_unaligned((x0.wrapping_add(16usize) as *const u64).read_unaligned().wrapping_add(1u64)); }
			let t11 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t11[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `sk_bucket`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i55fab4fe745dd830(l: &Launch, lid0: u32, k: R<1>, x0: u64) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = (x0.wrapping_shr(8u64 as u32) & 255u64) as u32;
	return res;
}

/// `cache_find`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5616f881f1d09f69(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: *const u8) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = icdebbcf750390b4c(l, lid0, live, x0);
	if ((x4) == (0u32)) {
		res = 4294967295u32;
		return res;
	}
	x5 = i6a300a9cb5326aca(l, lid0, live, x0);
	let t0 = if6c95a7c3fe7bfbf(l, lid0, live, x1, x2, x3);
	x6 = t0 & x4.wrapping_sub(1u32);
	't1: loop {
		if !true { break; }
		x7 = (x0.wrapping_add((x5.wrapping_add(4u32.wrapping_mul(x6)) as u64) as usize) as *const u32).read_unaligned();
		if ((x7) == (0u32)) {
			res = 4294967295u32;
			return res;
		}
		let t2 = i811c2976aac694ba(l, lid0, live, x0, x7, x1, x2, x3);
		if t2 {
			res = x7;
			return res;
		}
		x6 = x6.wrapping_add(1u32) & x4.wrapping_sub(1u32);
	}
	res
}

/// `layer_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5628124bc389049b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> [[u8; 80]; 16] {
	let mut x3 = [[0u8; 80]; 16];
	let mut x2: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: [[u8; 80]; 16] = [[0u8; 80]; 16];
	if !any(&live) { return res; }
	x2 = i3263a9b19f7c8ac8(l, lid0, live, x0, x1);
	let t0 = i9b06c6fc5c7d5fe9(l, lid0, live, x0);
	let t1 = splat64(t0 as usize as u64);
	let t2 = iota(0u32);
	let t3 = words1(t2);
	stj_u64(live, t1, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize) as *mut u8).add(t3[j] as usize * 80));
	let t4 = i9d717b69ec7f538a(l, lid0, live, x2);
	if t4 {
		let t5 = splat(if 1i32 != 0 { 1 } else { 0 });
		let t6 = words1(t2);
		stj_u8(live, t5, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(64u64 as usize) as *mut u8).add(t6[j] as usize * 80));
		let t7 = splat64(x2 as usize as u64);
		let t8 = words1(t2);
		stj_u64(live, t7, |j| ((x3.as_mut_ptr() as *const u8) as *mut u8).add(t8[j] as usize * 80));
		let t9 = splat64(x2 as usize as u64);
		let t10 = words1(t2);
		stj_u64(live, t9, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t10[j] as usize * 80));
		let t11 = splat64(x2 as usize as u64);
		let t12 = words1(t2);
		stj_u64(live, t11, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t12[j] as usize * 80));
		let t13 = i62d8bbccd25488cd(l, lid0, live, x2);
		let t14 = splat(t13);
		let t15 = words1(t2);
		stj_u32(live, t14, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *mut u8).add(t15[j] as usize * 80));
		let t16 = ix_on(live, t2);
		let t17 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t16, 80);
		let t18 = ibce44b22d2faa0a5(l, lid0, live, x0, t17);
		let t19 = words1(t2);
		stj_u32(live, t18, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *mut u8).add(t19[j] as usize * 80));
		let t20 = ix_on(live, t2);
		let t21 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t20, 80);
		let t22 = idb16c44b2d552bb4(l, lid0, live, x2);
		let t23 = splat(t22);
		let t24: R<1> = R([vaddq_u32(t21[0], t23[0])]);
		let t25 = words1(t2);
		stj_u32(live, t24, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *mut u8).add(t25[j] as usize * 80));
		let t26 = splat((x2.wrapping_add(344usize) as *const u32).read_unaligned());
		let t27 = words1(t2);
		stj_u32(live, t26, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as *mut u8).add(t27[j] as usize * 80));
		let t28 = splat((x2.wrapping_add(348usize) as *const u32).read_unaligned());
		let t29 = words1(t2);
		stj_u32(live, t28, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(60u64 as usize) as *mut u8).add(t29[j] as usize * 80));
		let t30 = splat64(x2.wrapping_add(344usize).wrapping_add(48usize) as usize as u64);
		let t31 = words1(t2);
		stj_u64(live, t30, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t31[j] as usize * 80));
		let t32 = splat64(0u64);
		let t33 = words1(t2);
		stj_u64(live, t32, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t33[j] as usize * 80));
		let t34 = Z1;
		let t35 = words1(t2);
		stj_u32(live, t34, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t35[j] as usize * 80));
		for j in 0..16 { { res[j] = (((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
		return res;
	}
	let t36 = splat(if 0i32 != 0 { 1 } else { 0 });
	let t37 = words1(t2);
	stj_u8(live, t36, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(64u64 as usize) as *mut u8).add(t37[j] as usize * 80));
	let t38 = splat64(x2.wrapping_add((x2.wrapping_add(336usize) as *const u64).read_unaligned() as usize) as usize as u64);
	let t39 = words1(t2);
	stj_u64(live, t38, |j| ((x3.as_mut_ptr() as *const u8) as *mut u8).add(t39[j] as usize * 80));
	let t40 = splat64(x2.wrapping_add((x2.wrapping_add(344usize) as *const u64).read_unaligned() as usize) as usize as u64);
	let t41 = words1(t2);
	stj_u64(live, t40, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t41[j] as usize * 80));
	let t42 = splat64(x2.wrapping_add((x2.wrapping_add(352usize) as *const u64).read_unaligned() as usize) as usize as u64);
	let t43 = words1(t2);
	stj_u64(live, t42, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t43[j] as usize * 80));
	let t44 = ix_on(live, t2);
	let t45 = ld_u64((x3.as_mut_ptr() as *const u8) as *const u8, t44, 80);
	let t46 = i802454d4e888592b(l, lid0, live, t45);
	let t47 = words1(t2);
	stj_u32(live, t46, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *mut u8).add(t47[j] as usize * 80));
	let t48 = splat((x2.wrapping_add(444usize) as *const u32).read_unaligned());
	let t49 = words1(t2);
	stj_u32(live, t48, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t49[j] as usize * 80));
	let t50 = ix_on(live, t2);
	let t51 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t50, 80);
	let t52 = Z1;
	let t53: R<1> = R([vcneq_u32(t51[0], t52[0])]);
	let t54 = splat(if (x2.wrapping_add(392usize) as *const u64).read_unaligned() != 0u64 { u32::MAX } else { 0 });
	let t55: R<1> = R([vandq_u32(t53[0], t54[0])]);
	let mut t56 = Z2;
	let t57: R<1> = R([vandq_u32(live[0], t55[0])]);
	let t58: R<1> = R([vbicq_u32(live[0], t55[0])]);
	{
		let t59 = splat64(x2.wrapping_add((x2.wrapping_add(392usize) as *const u64).read_unaligned() as usize) as usize as u64);
		t56 = R(core::array::from_fn(|r| vbslq_u32(t57[0], t59[r], t56[r])));
	}
	{
		let t60 = splat64(0u64);
		t56 = R(core::array::from_fn(|r| vbslq_u32(t58[0], t60[r], t56[r])));
	}
	let t61 = words1(t2);
	stj_u64(live, t56, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t61[j] as usize * 80));
	let t62 = i5d1a84841b8001f0(l, lid0, live, x2);
	let t63 = splat(t62);
	let t64 = words1(t2);
	stj_u32(live, t63, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *mut u8).add(t64[j] as usize * 80));
	let t65 = ix_on(live, t2);
	let t66 = ld_u64((x3.as_mut_ptr() as *const u8) as *const u8, t65, 80);
	let t67 = t66 + splat64(4u64);
	let t68 = lda_u32(t67, live);
	let t69 = splat(64u32);
	let t70: R<1> = R([vandq_u32(t68[0], t69[0])]);
	let t71: R<1> = R([vcneq_u32(t70[0], t52[0])]);
	let mut t72 = Z1;
	let t73: R<1> = R([vandq_u32(live[0], t71[0])]);
	let t74: R<1> = R([vbicq_u32(live[0], t71[0])]);
	if any(&t73) {
		let t75 = ix_on(t73, t2);
		let t76 = ld_u64((x3.as_mut_ptr() as *const u8) as *const u8, t75, 80);
		let t77 = t76 + splat64(208u64);
		let t78 = lda_u32(t77, t73);
		t72 = R([vbslq_u32(t73[0], t78[0], t72[0])]);
	}
	{
		let t79 = splat(4294967295u32);
		t72 = R([vbslq_u32(t74[0], t79[0], t72[0])]);
	}
	let t80 = words1(t2);
	stj_u32(live, t72, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *mut u8).add(t80[j] as usize * 80));
	let t81 = splat((x2.wrapping_add(432usize) as *const u32).read_unaligned());
	let t82 = words1(t2);
	stj_u32(live, t81, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as *mut u8).add(t82[j] as usize * 80));
	let t83 = splat((x2.wrapping_add(436usize) as *const u32).read_unaligned());
	let t84 = words1(t2);
	stj_u32(live, t83, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(60u64 as usize) as *mut u8).add(t84[j] as usize * 80));
	let t85 = splat64(x2.wrapping_add(432usize).wrapping_add(48usize) as usize as u64);
	let t86 = words1(t2);
	stj_u64(live, t85, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t86[j] as usize * 80));
	for j in 0..16 { { res[j] = (((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
	return res;
}

/// `tot_a`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i563180420563f295(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t1, 352);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(96u64 as usize) as *const u8, t3, 352);
	let t5: R<1> = R([vmulq_u32(x1[0], t4[0])]);
	let t6: R<1> = R([vaddq_u32(t5[0], x2[0])]);
	let t7 = splat(6u32);
	let t8: R<1> = R([vmulq_u32(t6[0], t7[0])]);
	let t9: R<1> = R([vaddq_u32(t8[0], x3[0])]);
	let t10 = splat(128u32);
	let t11: R<1> = R([vmulq_u32(t9[0], t10[0])]);
	res = R([vaddq_u32(t2[0], t11[0])]);
	return res;
}

/// `clif_f16_checkpoint`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i563346415aad46c3(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> u64 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	x4 = ic98fe408eba121a3(l, lid0, live, x0, x1, x2, 3u32);
	x5 = ia70517574e3027a4(l, lid0, live, x0, x1, x2, 4u32, x3.wrapping_shr(7u32 as u32));
	let t0 = ::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 16>(x0 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 16>(x1 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 16>(x2 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 16>(x5), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 16>((x3 & 1024u32.checked_div(8u32).unwrap_or(0).wrapping_sub(1u32)).wrapping_mul(x4)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 16>(8u32)).0;
	let t1 = ::rerail_reads::lanes::clif_t_mask(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(live)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 16>(x4)).0;
	res = t0 & t1;
	return res;
}

/// `wv_compare`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i567d57b89b0971a2(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: R<2>, x2: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = Z1;
	let t1: R<1> = R([vceqq_u32(x0[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = eq64(x1, x2);
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t4 = splat(1u32);
		let t5: R<1> = R([vceqq_u32(x0[0], t4[0])]);
		let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
		{
			let t7 = ne64(x1, x2);
			res = R([vbslq_u32(t6[0], t7[0], res[0])]);
			live = R([vbicq_u32(live[0], t6[0])]);
		}
		if any(&live) {
			let t8 = splat(2u32);
			let t9: R<1> = R([vceqq_u32(x0[0], t8[0])]);
			let t10: R<1> = R([vandq_u32(live[0], t9[0])]);
			{
				let t11 = lt64s(x1, x2);
				res = R([vbslq_u32(t10[0], t11[0], res[0])]);
				live = R([vbicq_u32(live[0], t10[0])]);
			}
			if any(&live) {
				let t12 = splat(3u32);
				let t13: R<1> = R([vceqq_u32(x0[0], t12[0])]);
				let t14: R<1> = R([vandq_u32(live[0], t13[0])]);
				{
					let t15 = ge64s(x2, x1);
					res = R([vbslq_u32(t14[0], t15[0], res[0])]);
					live = R([vbicq_u32(live[0], t14[0])]);
				}
				if any(&live) {
					let t16 = splat(4u32);
					let t17: R<1> = R([vceqq_u32(x0[0], t16[0])]);
					let t18: R<1> = R([vandq_u32(live[0], t17[0])]);
					{
						let t19 = lt64s(x2, x1);
						res = R([vbslq_u32(t18[0], t19[0], res[0])]);
						live = R([vbicq_u32(live[0], t18[0])]);
					}
					if any(&live) {
						let t20 = ge64s(x1, x2);
						res = R([vbslq_u32(live[0], t20[0], res[0])]);
						live = R([vbicq_u32(live[0], live[0])]);
					}
				}
			}
		}
	}
	res
}

