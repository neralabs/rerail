//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `k0_pass_header_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie1f17b030242248f(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
	x10 = x7.wrapping_add(x6.wrapping_sub(x9).wrapping_mul(16u32));
	let t0 = iota(x10);
	let t1 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2: R<1> = R([vcgeq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vmvnq_u32(t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5: R<1>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 16];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = core::mem::transmute::<[u32; 16], R<1>>(t7);
		} else {
			let t10 = i43961c6d73e6846f(l, lid0, t3, arg5);
			t5 = splat(if t10 { u32::MAX } else { 0 });
		}
		t4 = R([vbslq_u32(t3[0], t5[0], t4[0])]);
	}
	{
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((0u32) as u32)) & (1u32))) != 0) {
			let t11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t11.wrapping_add(344usize) as *mut u32).write_unaligned(3u32);
			let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t12.wrapping_add(348usize) as *mut u32).write_unaligned(0u32);
			let t13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t13.wrapping_add(352usize) as *mut u32).write_unaligned(0u32);
			let t14 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t14.wrapping_add(356usize) as *mut u32).write_unaligned(0u32);
			let t15 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t15.wrapping_add(360usize) as *mut u32).write_unaligned(0u32);
			let t16 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t16.wrapping_add(364usize) as *mut u32).write_unaligned(0u32);
			let t17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t17.wrapping_add(368usize) as *mut u32).write_unaligned(0u32);
			let t18 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t18.wrapping_add(372usize) as *mut u32).write_unaligned(0u32);
			let t19 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t19.wrapping_add(376usize) as *mut u32).write_unaligned(0u32);
			let t20 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t20.wrapping_add(380usize) as *mut u32).write_unaligned(0u32);
			let t21 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t21.wrapping_add(384usize) as *mut u32).write_unaligned(0u32);
			let t22 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t22.wrapping_add(388usize) as *mut u32).write_unaligned(0u32);
			let t23 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t23.wrapping_add(392usize) as *mut u32).write_unaligned(131328u32);
			let t24 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t24.wrapping_add(396usize) as *mut u32).write_unaligned(0u32);
			let t25 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t25.wrapping_add(400usize) as *mut u32).write_unaligned(0u32);
			let t26 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t26.wrapping_add(404usize) as *mut u32).write_unaligned(0u32);
			let t27 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t27.wrapping_add(408usize) as *mut u32).write_unaligned(0u32);
			let t28 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t28.wrapping_add(412usize) as *mut u32).write_unaligned(0u32);
			let t29 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t29.wrapping_add(416usize) as *mut u32).write_unaligned(0u32);
			let t30 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t30.wrapping_add(420usize) as *mut u32).write_unaligned(0u32);
			let t31 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t31.wrapping_add(424usize) as *mut u32).write_unaligned(0u32);
			let t32 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t32.wrapping_add(428usize) as *mut u32).write_unaligned(0u32);
			let t33 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t33.wrapping_add(432usize) as *mut u32).write_unaligned(0u32);
			let t34 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t34.wrapping_add(436usize) as *mut u32).write_unaligned(0u32);
			let t35 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t35.wrapping_add(440usize) as *mut u32).write_unaligned(0u32);
			let t36 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t36.wrapping_add(444usize) as *mut u32).write_unaligned(0u32);
			let t37 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t37.wrapping_add(448usize) as *mut u32).write_unaligned(0u32);
			let t38 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t38.wrapping_add(452usize) as *mut u32).write_unaligned(0u32);
			let t39 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t39.wrapping_add(456usize) as *mut u32).write_unaligned(0u32);
			let t40 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t40.wrapping_add(460usize) as *mut u32).write_unaligned(0u32);
			let t41 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t41.wrapping_add(464usize) as *mut u32).write_unaligned(0u32);
			let t42 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t42.wrapping_add(468usize) as *mut u32).write_unaligned(0u32);
			let t43 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t44 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t43, (t44.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((1u32) as u32)) & (1u32))) != 0) {
			let t45 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t45.wrapping_add(344usize) as *mut u32).write_unaligned(6u32);
			let t46 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t46.wrapping_add(348usize) as *mut u32).write_unaligned(0u32);
			let t47 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t47.wrapping_add(352usize) as *mut u32).write_unaligned(0u32);
			let t48 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t48.wrapping_add(356usize) as *mut u32).write_unaligned(0u32);
			let t49 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t49.wrapping_add(360usize) as *mut u32).write_unaligned(0u32);
			let t50 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t50.wrapping_add(364usize) as *mut u32).write_unaligned(0u32);
			let t51 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t51.wrapping_add(368usize) as *mut u32).write_unaligned(0u32);
			let t52 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t52.wrapping_add(372usize) as *mut u32).write_unaligned(0u32);
			let t53 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t53.wrapping_add(376usize) as *mut u32).write_unaligned(0u32);
			let t54 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t54.wrapping_add(380usize) as *mut u32).write_unaligned(0u32);
			let t55 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t55.wrapping_add(384usize) as *mut u32).write_unaligned(0u32);
			let t56 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t56.wrapping_add(388usize) as *mut u32).write_unaligned(0u32);
			let t57 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t57.wrapping_add(392usize) as *mut u32).write_unaligned(50462976u32);
			let t58 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t58.wrapping_add(396usize) as *mut u32).write_unaligned(1284u32);
			let t59 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t59.wrapping_add(400usize) as *mut u32).write_unaligned(0u32);
			let t60 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t60.wrapping_add(404usize) as *mut u32).write_unaligned(0u32);
			let t61 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t61.wrapping_add(408usize) as *mut u32).write_unaligned(0u32);
			let t62 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t62.wrapping_add(412usize) as *mut u32).write_unaligned(0u32);
			let t63 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t63.wrapping_add(416usize) as *mut u32).write_unaligned(0u32);
			let t64 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t64.wrapping_add(420usize) as *mut u32).write_unaligned(0u32);
			let t65 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t65.wrapping_add(424usize) as *mut u32).write_unaligned(0u32);
			let t66 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t66.wrapping_add(428usize) as *mut u32).write_unaligned(0u32);
			let t67 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t67.wrapping_add(432usize) as *mut u32).write_unaligned(0u32);
			let t68 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t68.wrapping_add(436usize) as *mut u32).write_unaligned(0u32);
			let t69 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t69.wrapping_add(440usize) as *mut u32).write_unaligned(0u32);
			let t70 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t70.wrapping_add(444usize) as *mut u32).write_unaligned(0u32);
			let t71 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t71.wrapping_add(448usize) as *mut u32).write_unaligned(0u32);
			let t72 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t72.wrapping_add(452usize) as *mut u32).write_unaligned(0u32);
			let t73 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t73.wrapping_add(456usize) as *mut u32).write_unaligned(0u32);
			let t74 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t74.wrapping_add(460usize) as *mut u32).write_unaligned(0u32);
			let t75 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t75.wrapping_add(464usize) as *mut u32).write_unaligned(0u32);
			let t76 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t76.wrapping_add(468usize) as *mut u32).write_unaligned(0u32);
			let t77 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t78 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t77, (t78.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((2u32) as u32)) & (1u32))) != 0) {
			let t79 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t79.wrapping_add(344usize) as *mut u32).write_unaligned(6u32);
			let t80 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t80.wrapping_add(348usize) as *mut u32).write_unaligned(0u32);
			let t81 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t81.wrapping_add(352usize) as *mut u32).write_unaligned(0u32);
			let t82 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t82.wrapping_add(356usize) as *mut u32).write_unaligned(0u32);
			let t83 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t83.wrapping_add(360usize) as *mut u32).write_unaligned(0u32);
			let t84 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t84.wrapping_add(364usize) as *mut u32).write_unaligned(0u32);
			let t85 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t85.wrapping_add(368usize) as *mut u32).write_unaligned(0u32);
			let t86 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t86.wrapping_add(372usize) as *mut u32).write_unaligned(0u32);
			let t87 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t87.wrapping_add(376usize) as *mut u32).write_unaligned(0u32);
			let t88 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t88.wrapping_add(380usize) as *mut u32).write_unaligned(0u32);
			let t89 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t89.wrapping_add(384usize) as *mut u32).write_unaligned(0u32);
			let t90 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t90.wrapping_add(388usize) as *mut u32).write_unaligned(0u32);
			let t91 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t91.wrapping_add(392usize) as *mut u32).write_unaligned(50462976u32);
			let t92 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t92.wrapping_add(396usize) as *mut u32).write_unaligned(1284u32);
			let t93 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t93.wrapping_add(400usize) as *mut u32).write_unaligned(0u32);
			let t94 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t94.wrapping_add(404usize) as *mut u32).write_unaligned(0u32);
			let t95 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t95.wrapping_add(408usize) as *mut u32).write_unaligned(0u32);
			let t96 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t96.wrapping_add(412usize) as *mut u32).write_unaligned(0u32);
			let t97 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t97.wrapping_add(416usize) as *mut u32).write_unaligned(0u32);
			let t98 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t98.wrapping_add(420usize) as *mut u32).write_unaligned(0u32);
			let t99 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t99.wrapping_add(424usize) as *mut u32).write_unaligned(0u32);
			let t100 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t100.wrapping_add(428usize) as *mut u32).write_unaligned(0u32);
			let t101 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t101.wrapping_add(432usize) as *mut u32).write_unaligned(0u32);
			let t102 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t102.wrapping_add(436usize) as *mut u32).write_unaligned(0u32);
			let t103 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t103.wrapping_add(440usize) as *mut u32).write_unaligned(0u32);
			let t104 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t104.wrapping_add(444usize) as *mut u32).write_unaligned(0u32);
			let t105 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t105.wrapping_add(448usize) as *mut u32).write_unaligned(0u32);
			let t106 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t106.wrapping_add(452usize) as *mut u32).write_unaligned(0u32);
			let t107 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t107.wrapping_add(456usize) as *mut u32).write_unaligned(0u32);
			let t108 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t108.wrapping_add(460usize) as *mut u32).write_unaligned(0u32);
			let t109 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t109.wrapping_add(464usize) as *mut u32).write_unaligned(0u32);
			let t110 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t110.wrapping_add(468usize) as *mut u32).write_unaligned(0u32);
			let t111 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t112 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t111, (t112.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((3u32) as u32)) & (1u32))) != 0) {
			let t113 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t113.wrapping_add(344usize) as *mut u32).write_unaligned(3u32);
			let t114 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t114.wrapping_add(348usize) as *mut u32).write_unaligned(0u32);
			let t115 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t115.wrapping_add(352usize) as *mut u32).write_unaligned(0u32);
			let t116 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t116.wrapping_add(356usize) as *mut u32).write_unaligned(0u32);
			let t117 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t117.wrapping_add(360usize) as *mut u32).write_unaligned(0u32);
			let t118 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t118.wrapping_add(364usize) as *mut u32).write_unaligned(0u32);
			let t119 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t119.wrapping_add(368usize) as *mut u32).write_unaligned(0u32);
			let t120 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t120.wrapping_add(372usize) as *mut u32).write_unaligned(0u32);
			let t121 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t121.wrapping_add(376usize) as *mut u32).write_unaligned(0u32);
			let t122 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t122.wrapping_add(380usize) as *mut u32).write_unaligned(0u32);
			let t123 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t123.wrapping_add(384usize) as *mut u32).write_unaligned(0u32);
			let t124 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t124.wrapping_add(388usize) as *mut u32).write_unaligned(0u32);
			let t125 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t125.wrapping_add(392usize) as *mut u32).write_unaligned(131328u32);
			let t126 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t126.wrapping_add(396usize) as *mut u32).write_unaligned(0u32);
			let t127 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t127.wrapping_add(400usize) as *mut u32).write_unaligned(0u32);
			let t128 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t128.wrapping_add(404usize) as *mut u32).write_unaligned(0u32);
			let t129 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t129.wrapping_add(408usize) as *mut u32).write_unaligned(0u32);
			let t130 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t130.wrapping_add(412usize) as *mut u32).write_unaligned(0u32);
			let t131 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t131.wrapping_add(416usize) as *mut u32).write_unaligned(0u32);
			let t132 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t132.wrapping_add(420usize) as *mut u32).write_unaligned(0u32);
			let t133 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t133.wrapping_add(424usize) as *mut u32).write_unaligned(0u32);
			let t134 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t134.wrapping_add(428usize) as *mut u32).write_unaligned(0u32);
			let t135 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t135.wrapping_add(432usize) as *mut u32).write_unaligned(0u32);
			let t136 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t136.wrapping_add(436usize) as *mut u32).write_unaligned(0u32);
			let t137 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t137.wrapping_add(440usize) as *mut u32).write_unaligned(0u32);
			let t138 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t138.wrapping_add(444usize) as *mut u32).write_unaligned(0u32);
			let t139 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t139.wrapping_add(448usize) as *mut u32).write_unaligned(0u32);
			let t140 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t140.wrapping_add(452usize) as *mut u32).write_unaligned(0u32);
			let t141 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t141.wrapping_add(456usize) as *mut u32).write_unaligned(0u32);
			let t142 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t142.wrapping_add(460usize) as *mut u32).write_unaligned(0u32);
			let t143 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t143.wrapping_add(464usize) as *mut u32).write_unaligned(0u32);
			let t144 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t144.wrapping_add(468usize) as *mut u32).write_unaligned(0u32);
			let t145 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t146 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t145, (t146.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((4u32) as u32)) & (1u32))) != 0) {
			let t147 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t147.wrapping_add(344usize) as *mut u32).write_unaligned(3u32);
			let t148 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t148.wrapping_add(348usize) as *mut u32).write_unaligned(0u32);
			let t149 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t149.wrapping_add(352usize) as *mut u32).write_unaligned(0u32);
			let t150 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t150.wrapping_add(356usize) as *mut u32).write_unaligned(0u32);
			let t151 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t151.wrapping_add(360usize) as *mut u32).write_unaligned(0u32);
			let t152 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t152.wrapping_add(364usize) as *mut u32).write_unaligned(0u32);
			let t153 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t153.wrapping_add(368usize) as *mut u32).write_unaligned(0u32);
			let t154 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t154.wrapping_add(372usize) as *mut u32).write_unaligned(0u32);
			let t155 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t155.wrapping_add(376usize) as *mut u32).write_unaligned(0u32);
			let t156 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t156.wrapping_add(380usize) as *mut u32).write_unaligned(0u32);
			let t157 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t157.wrapping_add(384usize) as *mut u32).write_unaligned(0u32);
			let t158 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t158.wrapping_add(388usize) as *mut u32).write_unaligned(0u32);
			let t159 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t159.wrapping_add(392usize) as *mut u32).write_unaligned(131328u32);
			let t160 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t160.wrapping_add(396usize) as *mut u32).write_unaligned(0u32);
			let t161 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t161.wrapping_add(400usize) as *mut u32).write_unaligned(0u32);
			let t162 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t162.wrapping_add(404usize) as *mut u32).write_unaligned(0u32);
			let t163 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t163.wrapping_add(408usize) as *mut u32).write_unaligned(0u32);
			let t164 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t164.wrapping_add(412usize) as *mut u32).write_unaligned(0u32);
			let t165 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t165.wrapping_add(416usize) as *mut u32).write_unaligned(0u32);
			let t166 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t166.wrapping_add(420usize) as *mut u32).write_unaligned(0u32);
			let t167 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t167.wrapping_add(424usize) as *mut u32).write_unaligned(0u32);
			let t168 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t168.wrapping_add(428usize) as *mut u32).write_unaligned(0u32);
			let t169 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t169.wrapping_add(432usize) as *mut u32).write_unaligned(0u32);
			let t170 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t170.wrapping_add(436usize) as *mut u32).write_unaligned(0u32);
			let t171 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t171.wrapping_add(440usize) as *mut u32).write_unaligned(0u32);
			let t172 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t172.wrapping_add(444usize) as *mut u32).write_unaligned(0u32);
			let t173 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t173.wrapping_add(448usize) as *mut u32).write_unaligned(0u32);
			let t174 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t174.wrapping_add(452usize) as *mut u32).write_unaligned(0u32);
			let t175 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t175.wrapping_add(456usize) as *mut u32).write_unaligned(0u32);
			let t176 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t176.wrapping_add(460usize) as *mut u32).write_unaligned(0u32);
			let t177 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t177.wrapping_add(464usize) as *mut u32).write_unaligned(0u32);
			let t178 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t178.wrapping_add(468usize) as *mut u32).write_unaligned(0u32);
			let t179 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t180 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t179, (t180.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((5u32) as u32)) & (1u32))) != 0) {
			let t181 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t181.wrapping_add(344usize) as *mut u32).write_unaligned(3u32);
			let t182 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t182.wrapping_add(348usize) as *mut u32).write_unaligned(0u32);
			let t183 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t183.wrapping_add(352usize) as *mut u32).write_unaligned(0u32);
			let t184 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t184.wrapping_add(356usize) as *mut u32).write_unaligned(0u32);
			let t185 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t185.wrapping_add(360usize) as *mut u32).write_unaligned(0u32);
			let t186 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t186.wrapping_add(364usize) as *mut u32).write_unaligned(0u32);
			let t187 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t187.wrapping_add(368usize) as *mut u32).write_unaligned(0u32);
			let t188 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t188.wrapping_add(372usize) as *mut u32).write_unaligned(0u32);
			let t189 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t189.wrapping_add(376usize) as *mut u32).write_unaligned(65536u32);
			let t190 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t190.wrapping_add(380usize) as *mut u32).write_unaligned(0u32);
			let t191 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t191.wrapping_add(384usize) as *mut u32).write_unaligned(0u32);
			let t192 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t192.wrapping_add(388usize) as *mut u32).write_unaligned(0u32);
			let t193 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t193.wrapping_add(392usize) as *mut u32).write_unaligned(131328u32);
			let t194 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t194.wrapping_add(396usize) as *mut u32).write_unaligned(0u32);
			let t195 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t195.wrapping_add(400usize) as *mut u32).write_unaligned(0u32);
			let t196 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t196.wrapping_add(404usize) as *mut u32).write_unaligned(0u32);
			let t197 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t197.wrapping_add(408usize) as *mut u32).write_unaligned(0u32);
			let t198 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t198.wrapping_add(412usize) as *mut u32).write_unaligned(0u32);
			let t199 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t199.wrapping_add(416usize) as *mut u32).write_unaligned(0u32);
			let t200 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t200.wrapping_add(420usize) as *mut u32).write_unaligned(0u32);
			let t201 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t201.wrapping_add(424usize) as *mut u32).write_unaligned(0u32);
			let t202 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t202.wrapping_add(428usize) as *mut u32).write_unaligned(0u32);
			let t203 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t203.wrapping_add(432usize) as *mut u32).write_unaligned(0u32);
			let t204 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t204.wrapping_add(436usize) as *mut u32).write_unaligned(0u32);
			let t205 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t205.wrapping_add(440usize) as *mut u32).write_unaligned(0u32);
			let t206 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t206.wrapping_add(444usize) as *mut u32).write_unaligned(0u32);
			let t207 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t207.wrapping_add(448usize) as *mut u32).write_unaligned(0u32);
			let t208 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t208.wrapping_add(452usize) as *mut u32).write_unaligned(0u32);
			let t209 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t209.wrapping_add(456usize) as *mut u32).write_unaligned(0u32);
			let t210 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t210.wrapping_add(460usize) as *mut u32).write_unaligned(0u32);
			let t211 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t211.wrapping_add(464usize) as *mut u32).write_unaligned(0u32);
			let t212 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t212.wrapping_add(468usize) as *mut u32).write_unaligned(0u32);
			let t213 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t214 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t213, (t214.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((6u32) as u32)) & (1u32))) != 0) {
			let t215 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t215.wrapping_add(344usize) as *mut u32).write_unaligned(2u32);
			let t216 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t216.wrapping_add(348usize) as *mut u32).write_unaligned(0u32);
			let t217 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t217.wrapping_add(352usize) as *mut u32).write_unaligned(0u32);
			let t218 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t218.wrapping_add(356usize) as *mut u32).write_unaligned(0u32);
			let t219 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t219.wrapping_add(360usize) as *mut u32).write_unaligned(0u32);
			let t220 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t220.wrapping_add(364usize) as *mut u32).write_unaligned(0u32);
			let t221 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t221.wrapping_add(368usize) as *mut u32).write_unaligned(0u32);
			let t222 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t222.wrapping_add(372usize) as *mut u32).write_unaligned(0u32);
			let t223 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t223.wrapping_add(376usize) as *mut u32).write_unaligned(0u32);
			let t224 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t224.wrapping_add(380usize) as *mut u32).write_unaligned(0u32);
			let t225 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t225.wrapping_add(384usize) as *mut u32).write_unaligned(0u32);
			let t226 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t226.wrapping_add(388usize) as *mut u32).write_unaligned(0u32);
			let t227 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t227.wrapping_add(392usize) as *mut u32).write_unaligned(256u32);
			let t228 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t228.wrapping_add(396usize) as *mut u32).write_unaligned(0u32);
			let t229 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t229.wrapping_add(400usize) as *mut u32).write_unaligned(0u32);
			let t230 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t230.wrapping_add(404usize) as *mut u32).write_unaligned(0u32);
			let t231 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t231.wrapping_add(408usize) as *mut u32).write_unaligned(0u32);
			let t232 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t232.wrapping_add(412usize) as *mut u32).write_unaligned(0u32);
			let t233 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t233.wrapping_add(416usize) as *mut u32).write_unaligned(0u32);
			let t234 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t234.wrapping_add(420usize) as *mut u32).write_unaligned(0u32);
			let t235 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t235.wrapping_add(424usize) as *mut u32).write_unaligned(0u32);
			let t236 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t236.wrapping_add(428usize) as *mut u32).write_unaligned(0u32);
			let t237 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t237.wrapping_add(432usize) as *mut u32).write_unaligned(0u32);
			let t238 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t238.wrapping_add(436usize) as *mut u32).write_unaligned(0u32);
			let t239 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t239.wrapping_add(440usize) as *mut u32).write_unaligned(0u32);
			let t240 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t240.wrapping_add(444usize) as *mut u32).write_unaligned(0u32);
			let t241 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t241.wrapping_add(448usize) as *mut u32).write_unaligned(0u32);
			let t242 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t242.wrapping_add(452usize) as *mut u32).write_unaligned(0u32);
			let t243 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t243.wrapping_add(456usize) as *mut u32).write_unaligned(0u32);
			let t244 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t244.wrapping_add(460usize) as *mut u32).write_unaligned(0u32);
			let t245 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t245.wrapping_add(464usize) as *mut u32).write_unaligned(0u32);
			let t246 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t246.wrapping_add(468usize) as *mut u32).write_unaligned(0u32);
			let t247 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t248 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t247, (t248.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((7u32) as u32)) & (1u32))) != 0) {
			let t249 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t249.wrapping_add(344usize) as *mut u32).write_unaligned(2u32);
			let t250 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t250.wrapping_add(348usize) as *mut u32).write_unaligned(0u32);
			let t251 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t251.wrapping_add(352usize) as *mut u32).write_unaligned(0u32);
			let t252 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t252.wrapping_add(356usize) as *mut u32).write_unaligned(0u32);
			let t253 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t253.wrapping_add(360usize) as *mut u32).write_unaligned(0u32);
			let t254 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t254.wrapping_add(364usize) as *mut u32).write_unaligned(0u32);
			let t255 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t255.wrapping_add(368usize) as *mut u32).write_unaligned(0u32);
			let t256 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t256.wrapping_add(372usize) as *mut u32).write_unaligned(0u32);
			let t257 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t257.wrapping_add(376usize) as *mut u32).write_unaligned(0u32);
			let t258 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t258.wrapping_add(380usize) as *mut u32).write_unaligned(0u32);
			let t259 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t259.wrapping_add(384usize) as *mut u32).write_unaligned(0u32);
			let t260 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t260.wrapping_add(388usize) as *mut u32).write_unaligned(0u32);
			let t261 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t261.wrapping_add(392usize) as *mut u32).write_unaligned(256u32);
			let t262 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t262.wrapping_add(396usize) as *mut u32).write_unaligned(0u32);
			let t263 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t263.wrapping_add(400usize) as *mut u32).write_unaligned(0u32);
			let t264 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t264.wrapping_add(404usize) as *mut u32).write_unaligned(0u32);
			let t265 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t265.wrapping_add(408usize) as *mut u32).write_unaligned(0u32);
			let t266 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t266.wrapping_add(412usize) as *mut u32).write_unaligned(0u32);
			let t267 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t267.wrapping_add(416usize) as *mut u32).write_unaligned(0u32);
			let t268 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t268.wrapping_add(420usize) as *mut u32).write_unaligned(0u32);
			let t269 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t269.wrapping_add(424usize) as *mut u32).write_unaligned(0u32);
			let t270 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t270.wrapping_add(428usize) as *mut u32).write_unaligned(0u32);
			let t271 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t271.wrapping_add(432usize) as *mut u32).write_unaligned(0u32);
			let t272 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t272.wrapping_add(436usize) as *mut u32).write_unaligned(0u32);
			let t273 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t273.wrapping_add(440usize) as *mut u32).write_unaligned(0u32);
			let t274 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t274.wrapping_add(444usize) as *mut u32).write_unaligned(0u32);
			let t275 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t275.wrapping_add(448usize) as *mut u32).write_unaligned(0u32);
			let t276 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t276.wrapping_add(452usize) as *mut u32).write_unaligned(0u32);
			let t277 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t277.wrapping_add(456usize) as *mut u32).write_unaligned(0u32);
			let t278 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t278.wrapping_add(460usize) as *mut u32).write_unaligned(0u32);
			let t279 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t279.wrapping_add(464usize) as *mut u32).write_unaligned(0u32);
			let t280 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t280.wrapping_add(468usize) as *mut u32).write_unaligned(0u32);
			let t281 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t282 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t281, (t282.wrapping_add(24usize) as *const u64).read_unaligned());
		}
	}
}

/// `merge_sketch_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie1fe28ccdc993c57(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z1;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 15))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z1;
		let t2: R<1> = R([vcneq_u32(t0[0], t1[0])]);
		let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
		{
			live = R([vbicq_u32(live[0], t3[0])]);
		}
		if any(&live) {
			if (((x3 as *const u32).read_unaligned()) == (0u32)) {
				let t4 = bits(&live);
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					i07c9c1b771c1a842(l, lid0, arg0);
				}
			}
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t7: R<1>;
					let t8 = bits(&live);
					let mut t9 = [0u32; 16];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = core::mem::transmute::<[u32; 16], R<1>>(t9);
					t6 = R([vmvnq_u32(t7[0])]);
				}
				x10 = t6;
				let t12: R<1> = R([vandq_u32(x10[0], live[0])]);
				if any(&t12) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t13 = Z1;
				let t14: R<1> = R([vandq_u32(live[0], x10[0])]);
				let t15: R<1> = R([vbicq_u32(live[0], x10[0])]);
				if any(&t14) {
					let t16: R<1>;
					let t17 = bits(&t14);
					if t17.count_ones() <= 2 {
						let mut t18 = [0u32; 16];
						let mut t19 = t17;
						while t19 != 0 {
							let j = t19.trailing_zeros() as usize;
							t19 &= t19 - 1;
							let t20: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t22: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24 = ia07175662836e525(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ia07175662836e525(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = R([vbslq_u32(t14[0], t16[0], t13[0])]);
				}
				{
					t13 = R([vbslq_u32(t15[0], t1[0], t13[0])]);
				}
				let t30 = bits(&live);
				let t31 = core::mem::transmute::<R<1>, [u32; 16]>(t13);
				let mut t32 = t30;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					i64171258a33c2bed(l, lid0, x8, x3, t31[j]);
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

/// `consolidate_stats_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie266595fdf9cf644(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let mut x18: u32 = 0;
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
	if (((x9) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 15))) {
	} else {
		let t0 = iota(x9);
		let t1 = Z1;
		let t2: R<1> = R([vceqq_u32(t0[0], t1[0])]);
		let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
		{
			let mut t4 = splat(if x13 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x13) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t5: R<1>;
				let t6 = bits(&t3);
				let mut t7 = [0u32; 16];
				let mut t8 = t6;
				while t8 != 0 {
					let j = t8.trailing_zeros() as usize;
					t8 &= t8 - 1;
					let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
					t7[j] = if t9 { u32::MAX } else { 0 };
				}
				t5 = core::mem::transmute::<[u32; 16], R<1>>(t7);
				t4 = t5;
			}
			let mut t10 = Z1;
			let t11: R<1> = R([vandq_u32(t3[0], t4[0])]);
			let t12: R<1> = R([vbicq_u32(t3[0], t4[0])]);
			{
				let t13 = splat(1u32);
				t10 = R([vbslq_u32(t11[0], t13[0], t10[0])]);
			}
			{
				t10 = R([vbslq_u32(t12[0], t1[0], t10[0])]);
			}
			let t14 = bits(&t3);
			if t14 != 0 {
			    let j = 31 - t14.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t10)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t15 = i2c9bed2bcd406934(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 1i32 != 0);
	let t16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = iota(0u32);
	let t18 = ld_u32((t15.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t17, 40);
	let t19 = i9f1df5d194b99a0f(l, lid0, splat(u32::MAX), t16, t18);
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t20 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t21 = iea67eccbc5506dda(l, lid0, splat(u32::MAX), t19.as_ptr() as *const u8, 0u32);
	let t22 = ifaf1a6fbb6f826b8(l, lid0, splat(u32::MAX), t20, t15.as_ptr() as *const u8, 0u32, t21);
	let t23 = ida8f1d9d1900b599(l, lid0, splat(u32::MAX), t15.as_ptr() as *const u8, 0u32, x17);
	icd2038431d9b0895(l, lid0, x17, t22.as_ptr() as *const u8, 0u32, t23.as_ptr() as *const u8, 0u32, x13, x9, x10, arg8_x7);
}

/// `consolidate_encwords_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie282e824e28e612c(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
	x10 = x7.wrapping_add(x6.wrapping_sub(x9).wrapping_mul(16u32));
	let t0 = iota(x10);
	let t1 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2: R<1> = R([vcgeq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vmvnq_u32(t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5: R<1>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 16];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = core::mem::transmute::<[u32; 16], R<1>>(t7);
		} else {
			let t10 = i43961c6d73e6846f(l, lid0, t3, arg5);
			t5 = splat(if t10 { u32::MAX } else { 0 });
		}
		t4 = R([vbslq_u32(t3[0], t5[0], t4[0])]);
	}
	{
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t11 = i2c9bed2bcd406934(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t14, 40);
		let t16 = i9f1df5d194b99a0f(l, lid0, live, t12, t15);
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = ifaf1a6fbb6f826b8(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = i32aaf0d32a4883b4(l, lid0, live, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x13, t19.as_ptr() as *const u8, 0u32);
		idc4f45c5942709c8(l, lid0, live, t20.as_ptr() as *const u8, 0u32, x13, x10);
	}
}

/// `consolidate_enc_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie2921b30846f0ad6(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
	x10 = x7.wrapping_add(x6.wrapping_sub(x9).wrapping_mul(16u32));
	let t0 = iota(x10);
	let t1 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2: R<1> = R([vcgeq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vmvnq_u32(t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5: R<1>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 16];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = core::mem::transmute::<[u32; 16], R<1>>(t7);
		} else {
			let t10 = i43961c6d73e6846f(l, lid0, t3, arg5);
			t5 = splat(if t10 { u32::MAX } else { 0 });
		}
		t4 = R([vbslq_u32(t3[0], t5[0], t4[0])]);
	}
	{
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t11 = i2c9bed2bcd406934(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t14, 40);
		let t16 = i9f1df5d194b99a0f(l, lid0, live, t12, t15);
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = ifaf1a6fbb6f826b8(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = i32aaf0d32a4883b4(l, lid0, live, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x13, t19.as_ptr() as *const u8, 0u32);
		i3137efd699bc1b6d(l, lid0, live, t20.as_ptr() as *const u8, 0u32, x10);
	}
}

/// `sk_bucket`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie2ce9d5c0b08a4d6(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = shr64(x0, 8u64 as u32);
	let t1 = splat(255u32);
	res = R([vandq_u32(t0[0], t1[0])]);
	return res;
}

/// `fx_own`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie2eafda16d6e3230(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1b: *const u8, x1i: u32, x2: R<1>) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = i5fc9e3d704c246fd(l, lid0, live, x0, x2, 4u32);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vcneq_u32(x3[0], t0[0])]);
	let t2: R<1> = R([vshlq_u32(x3[0], vdupq_n_s32(-3))]);
	let t3 = iota(x1i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u32(x1b.wrapping_add(28u64 as usize) as *const u8, t4, 88);
	let t6: R<1> = R([vceqq_u32(t2[0], t5[0])]);
	let t7: R<1> = R([vandq_u32(t1[0], t6[0])]);
	let mut t8 = Z1;
	let t9: R<1> = R([vandq_u32(live[0], t7[0])]);
	let t10: R<1> = R([vbicq_u32(live[0], t7[0])]);
	{
		let t11: R<1> = R([vandq_u32(x3[0], vdupq_n_u32(7u32))]);
		t8 = R([vbslq_u32(t9[0], t11[0], t8[0])]);
	}
	{
		t8 = R([vbslq_u32(t10[0], t0[0], t8[0])]);
	}
	res = t8;
	return res;
}

/// `rr_child`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie31ab69257be1706(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	x3 = if9959241832f8d67(l, lid0, live, x0, x1);
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2: R<1> = R([vcneq_u32(x3[0], t1[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3: R<1>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let t5 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let mut t6 = [0u32; 16];
			let mut t7 = t4;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = i0b136280c447bdd3(l, lid0, splat(u32::MAX), x0, t5[j]);
				t6[j] = vgetq_lane_u32::<0>(t8[0]);
			}
			t3 = core::mem::transmute::<[u32; 16], R<1>>(t6);
		} else {
			let t9 = splat64(x0 as usize as u64);
			t3 = i2ff77367b1c1ed89(l, lid0, t0, t9, x3);
		}
		let t10 = splat(x2);
		let t11: R<1> = R([vceqq_u32(t3[0], t10[0])]);
		let t12: R<1> = R([vandq_u32(t0[0], t11[0])]);
		{
			res = R([vbslq_u32(t12[0], x3[0], res[0])]);
			live = R([vbicq_u32(live[0], t12[0])]);
		}
		let t13: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t14: R<1>;
		let t15 = bits(&t13);
		if t15.count_ones() <= 2 {
			let t16 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let mut t17 = [0u32; 16];
			let mut t18 = t15;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = if81dc6c6a4f55747(l, lid0, splat(u32::MAX), x0, x1, t16[j]);
				t17[j] = vgetq_lane_u32::<0>(t19[0]);
			}
			t14 = core::mem::transmute::<[u32; 16], R<1>>(t17);
		} else {
			let t20 = splat64(x0 as usize as u64);
			let t21 = splat(x1);
			t14 = i9aa1d53949db50ef(l, lid0, t13, t20, t21, x3);
		}
		x3 = t14;
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t22 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t22[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `wv_holds`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie3311545432d75b0(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: i64, x3: *const u8, x4: u32, x5: u32) -> R<1> {
	let mut x8: u32 = 0;
	let [mut x6, mut x7] = [Z2; 2];
	let mut live = splat(u32::MAX);
	let mut res = Z1;
	let t0 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), x5, 0u32);
	x6 = ie47cbbb2a3fe10e8(l, lid0, splat(u32::MAX), x0, x1, x2, x3, x4, t0);
	let t1 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), x5, 1u32);
	x7 = ie47cbbb2a3fe10e8(l, lid0, splat(u32::MAX), x0, x1, x2, x3, x4, t1);
	x8 = i2eefbc2c77567abc(l, lid0, splat(u32::MAX), x0, x5);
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

/// `member_kills`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie34710de0f76126b(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: *const u8, x2: R<2>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(64u64 as usize) as *const u8, t1, 80);
	let t3: R<1> = R([vtstq_u32(t2[0], t2[0])]);
	let mut t4 = Z1;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	if any(&t5) {
		let t7 = id11e8c81a2e6e6b9(l, lid0, t5, x0b, x0i, x1, x3);
		let t8 = splat(0i32 as u32);
		let t9: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t7[0]), vreinterpretq_s32_u32(t8[0]))]);
		let t10: R<1> = R([vshrq_n_u32::<31>(t9[0])]);
		t4 = R([vbslq_u32(t5[0], t10[0], t4[0])]);
	}
	if any(&t6) {
		let t11 = idbd867a245bca7d3(l, lid0, t6, x0b, x0i, x2, x3);
		let t12: R<1> = R([vshrq_n_u32::<31>(t11[0])]);
		t4 = R([vbslq_u32(t6[0], t12[0], t4[0])]);
	}
	res = R([vtstq_u32(t4[0], t4[0])]);
	return res;
}

/// `po_cost`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie35f1c841d0b9f65(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u64 {
    let a0: u64 = (x0 as *const u64).read_unaligned();
    let a1: u64 = (x0.wrapping_add(8usize) as *const u64).read_unaligned();
	let mut live = k;
	let mut res: u64 = 0;
	if !any(&live) { return res; }
	let t0 = i8ec19df3097561e0(l, lid0, live, a0, 65536u64);
	res = ic48619a771d6bc6f(l, lid0, live, t0, a1);
	return res;
}

/// `order_fences_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie36bf6286a20b857(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z1;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 15))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z1;
		let t2: R<1> = R([vcneq_u32(t0[0], t1[0])]);
		let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
		{
			live = R([vbicq_u32(live[0], t3[0])]);
		}
		if any(&live) {
			if (((x3 as *const u32).read_unaligned()) == (0u32)) {
				let t4 = bits(&live);
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					i07c9c1b771c1a842(l, lid0, arg0);
				}
			}
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t7: R<1>;
					let t8 = bits(&live);
					let mut t9 = [0u32; 16];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = core::mem::transmute::<[u32; 16], R<1>>(t9);
					t6 = R([vmvnq_u32(t7[0])]);
				}
				x10 = t6;
				let t12: R<1> = R([vandq_u32(x10[0], live[0])]);
				if any(&t12) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t13 = Z1;
				let t14: R<1> = R([vandq_u32(live[0], x10[0])]);
				let t15: R<1> = R([vbicq_u32(live[0], x10[0])]);
				if any(&t14) {
					let t16: R<1>;
					let t17 = bits(&t14);
					if t17.count_ones() <= 2 {
						let mut t18 = [0u32; 16];
						let mut t19 = t17;
						while t19 != 0 {
							let j = t19.trailing_zeros() as usize;
							t19 &= t19 - 1;
							let t20: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t22: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24 = i8d88ab761830e461(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i8d88ab761830e461(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = R([vbslq_u32(t14[0], t16[0], t13[0])]);
				}
				{
					t13 = R([vbslq_u32(t15[0], t1[0], t13[0])]);
				}
				let t30 = bits(&live);
				let t31 = core::mem::transmute::<R<1>, [u32; 16]>(t13);
				let mut t32 = t30;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					i64171258a33c2bed(l, lid0, x8, x3, t31[j]);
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

/// `sk_atomic_register`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie3d0a506c9f3ffaf(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>) {
	let [mut x4, mut x5, mut x6] = [Z1; 3];
	let mut x3 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(!3u32);
	let t1: R<1> = R([vandq_u32(x1[0], t0[0])]);
	let t2: R<1> = R([t1[0]]);
	let t3 = splat64(x0.wrapping_add(80usize) as usize as u64) + cat_w(t2, Z1);
	x3 = cat_w(lo(t3), hi(t3));
	let t4 = addrs_w(x3, live);
	let t5 = splat(3u32);
	let t6: R<1> = R([vandq_u32(x1[0], t5[0])]);
	let t7 = splat(8u32);
	x4 = R([vmulq_u32(t7[0], t6[0])]);
	x5 = ldj_u32(|j| (t4[j] as *const u8) as *const u8);
	let mut t8 = live;
	loop {
		let t9 = splat(if true { u32::MAX } else { 0 });
		t8 = R([vandq_u32(t8[0], t9[0])]);
		if !any(&t8) { break; }
		let t10: R<1> = R([vshlq_u32(x5[0], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(x4[0], vdupq_n_u32(31)))))]);
		let t11 = splat(255u32);
		let t12: R<1> = R([vandq_u32(t10[0], t11[0])]);
		let t13: R<1> = R([vcgeq_u32(t12[0], x2[0])]);
		let t14: R<1> = R([vandq_u32(t8[0], t13[0])]);
		{
			live = R([vbicq_u32(live[0], t14[0])]);
		}
		let t15: R<1> = R([vandq_u32(t8[0], live[0])]);
		if any(&t15) {
			let t16: R<1> = R([vshlq_u32(t11[0], vreinterpretq_s32_u32(vandq_u32(x4[0], vdupq_n_u32(31))))]);
			let t17: R<1> = R([vmvnq_u32(t16[0])]);
			let t18: R<1> = R([vandq_u32(x5[0], t17[0])]);
			let t19: R<1> = R([vshlq_u32(x2[0], vreinterpretq_s32_u32(vandq_u32(x4[0], vdupq_n_u32(31))))]);
			let t20: R<1> = R([vorrq_u32(t18[0], t19[0])]);
			x6 = i7de927e637aaac8c(l, lid0, t15, x3, x5, t20);
			let t21: R<1> = R([vceqq_u32(x6[0], x5[0])]);
			let t22: R<1> = R([vandq_u32(t15[0], t21[0])]);
			{
				live = R([vbicq_u32(live[0], t22[0])]);
			}
			let t23: R<1> = R([vandq_u32(t15[0], live[0])]);
			if any(&t23) {
				x5 = x6;
			}
		}
		let t24: R<1> = R([vandq_u32(t8[0], live[0])]);
		t8 = R([vandq_u32(t8[0], live[0])]);
	}
}

/// `st_op`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie3f59bb709e17b41(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0: R<1> = R([x1[0]]);
	let t1 = x0 + cat_w(t0, Z1);
	res = lda_u32(t1, live);
	return res;
}

/// `delta_r64`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie4051d8ded6a0e11(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = x0 + splat64(63u64);
	let t1 = splat(64u32);
	let (mut t2xl, mut t2xh, mut t2yl, mut t2yh) = ([0u32; 16], [0u32; 16], [0u32; 16], [0u32; 16]);
	vst1q_u32(t2xl.as_mut_ptr().add(0), t0[0]); vst1q_u32(t2xh.as_mut_ptr().add(0), t0[1]); vst1q_u32(t2yl.as_mut_ptr().add(0), t1[0]); vst1q_u32(t2yh.as_mut_ptr().add(0), Z);
	for j in 0..16 { let q = (((t2xh[j] as u64) << 32 | t2xl[j] as u64) as u64).checked_div(((t2yh[j] as u64) << 32 | t2yl[j] as u64) as u64).unwrap_or(0) as u64; t2xl[j] = q as u32; t2xh[j] = (q >> 32) as u32; }
	let t3: R<1> = R([vld1q_u32(t2xl.as_ptr().add(0))]);
	let t4: R<1> = R([vld1q_u32(t2xh.as_ptr().add(0))]);
	let t5 = cat_w(t3, t4);
	res = t5 * splat64(64u64);
	return res;
}

/// `ch_pattern_hash`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie46e91091797adb7(l: &Launch, lid0: u32, k: R<1>, x0: u32, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x2 = x0.wrapping_mul(2654435761u32) ^ x1.wrapping_mul(2246822519u32);
	res = x2 ^ x2.wrapping_shr(15u32 as u32);
	return res;
}

/// `rr_child`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie4743477d8f67540(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: u32) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	x3 = i01db6121af90ccc3(l, lid0, live, x0, x1);
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2: R<1> = R([vcneq_u32(x3[0], t1[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3: R<1>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let t5 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let t6 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let mut t7 = [0u32; 16];
			let mut t8 = t4;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i0b136280c447bdd3(l, lid0, splat(u32::MAX), ((t5[16 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, t6[j]);
				t7[j] = vgetq_lane_u32::<0>(t9[0]);
			}
			t3 = core::mem::transmute::<[u32; 16], R<1>>(t7);
		} else {
			t3 = i2ff77367b1c1ed89(l, lid0, t0, x0, x3);
		}
		let t10 = splat(x2);
		let t11: R<1> = R([vceqq_u32(t3[0], t10[0])]);
		let t12: R<1> = R([vandq_u32(t0[0], t11[0])]);
		{
			res = R([vbslq_u32(t12[0], x3[0], res[0])]);
			live = R([vbicq_u32(live[0], t12[0])]);
		}
		let t13: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t14: R<1>;
		let t15 = bits(&t13);
		if t15.count_ones() <= 2 {
			let t16 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let t17 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let t18 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let mut t19 = [0u32; 16];
			let mut t20 = t15;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = if81dc6c6a4f55747(l, lid0, splat(u32::MAX), ((t16[16 + j] as u64) << 32 | t16[j] as u64) as usize as *const u8, t17[j], t18[j]);
				t19[j] = vgetq_lane_u32::<0>(t21[0]);
			}
			t14 = core::mem::transmute::<[u32; 16], R<1>>(t19);
		} else {
			t14 = i9aa1d53949db50ef(l, lid0, t13, x0, x1, x3);
		}
		x3 = t14;
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t22 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t22[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `wv_val`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie47cbbb2a3fe10e8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: i64, x3: *const u8, x4: u32, x5: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0: R<2>;
	if (((x0.wrapping_add(((x5) as u64) as usize) as *const u32).read_unaligned()) == (2u32)) {
		t0 = iefa205f55347dfa4(l, lid0, live, x0, x1, x2, x3, x4, (x0.wrapping_add((x5.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned());
	} else {
		let t1 = idc02e0ed499a2234(l, lid0, live, x0, x5);
		t0 = splat64(t1 as u64);
	}
	res = t0;
	return res;
}

/// `ukl_sg_inclusive_sum_total`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie48d075a382fb305(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: R<1>, x2: &mut R<1>) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = icd8e507a95feb1e1(l, lid0, live, x0, x1);
	let t0 = splat(15u32);
	let t1 = i598495a9c52a294f(l, lid0, live, x3, t0);
	(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t1[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
	res = x3;
	return res;
}

/// `wv_claimant`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie49a428b69d49c0f(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: *const u8, x8: u32, x9: u32, x10: u32) -> R<1> {
	let [mut x11, mut x12] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ida1ddee9d697f8f3(l, lid0, live, x6, x8, 3u32);
	let mut t1 = splat(if (x6.wrapping_add((t0 as u64) as usize) as *const u32).read_unaligned().wrapping_shr(28u32 as u32) != 6u32 { u32::MAX } else { 0 });
	if !(((((x6.wrapping_add(((t0) as u64) as usize) as *const u32).read_unaligned()).wrapping_shr((28u32) as u32)) != (6u32))) {
		let t2 = i2112f24cf52d6109(l, lid0, live, x1, x4, x6, x8, x9);
		let t3 = splat(4294967295u32);
		t1 = R([vceqq_u32(t2[0], t3[0])]);
	}
	let t4: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t5 = splat(4294967295u32);
		res = R([vbslq_u32(t4[0], t5[0], res[0])]);
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t6: R<1>;
		let t7 = bits(&live);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 16];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x6, x8, 0u32);
				t8[j] = t10;
			}
			t6 = core::mem::transmute::<[u32; 16], R<1>>(t8);
		} else {
			let t11 = ida1ddee9d697f8f3(l, lid0, live, x6, x8, 0u32);
			t6 = splat(t11);
		}
		let t12 = ix_on(live, t6);
		let t13 = ld_u32(x6 as *const u8, t12, 1);
		let t14: R<1>;
		let t15 = bits(&live);
		if t15.count_ones() <= 2 {
			let t16 = core::mem::transmute::<R<1>, [u32; 16]>(t13);
			let mut t17 = [0u32; 16];
			let mut t18 = t15;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = iefafc038501827ae(l, lid0, splat(u32::MAX), x1, t16[j], x9);
				t17[j] = t19;
			}
			t14 = core::mem::transmute::<[u32; 16], R<1>>(t17);
		} else {
			let t20 = splat64(x1 as usize as u64);
			let t21 = splat(x9);
			t14 = iec8b658c75863f83(l, lid0, live, t20, t13, t21);
		}
		x11 = t14;
		let t22: R<1>;
		let t23 = bits(&live);
		if t23.count_ones() <= 2 {
			let mut t24 = [0u32; 16];
			let mut t25 = t23;
			while t25 != 0 {
				let j = t25.trailing_zeros() as usize;
				t25 &= t25 - 1;
				let t26 = i7448cbf4d2685ced(l, lid0, splat(u32::MAX), x1, x4, x6, x8, x9, x10);
				t24[j] = vgetq_lane_u32::<0>(t26[0]);
			}
			t22 = core::mem::transmute::<[u32; 16], R<1>>(t24);
		} else {
			t22 = i7448cbf4d2685ced(l, lid0, live, x1, x4, x6, x8, x9, x10);
		}
		let t27 = splat(x8);
		x12 = ia7cbdd84b8ec4867(l, lid0, live, arg0, x1, x2, x3, x4, x5, x6, x7, t27, x11, t22, x9, x10);
		let t28 = splat(4294967295u32);
		let t29: R<1> = R([vcneq_u32(x12[0], t28[0])]);
		let t30 = splat(4u32);
		let t31: R<1> = R([vmulq_u32(t30[0], x12[0])]);
		let t32 = Z1;
		let t33: R<1> = R([vaddq_u32(t31[0], t32[0])]);
		let t34: R<1> = R([vmulq_u32(t30[0], t33[0])]);
		let t35 = splat(384u32);
		let t36: R<1> = R([vaddq_u32(t35[0], t34[0])]);
		let t37 = ix_on(live, t36);
		let t38 = ld_u32(x7 as *const u8, t37, 1);
		let t39 = splat(x8.wrapping_add(1u32));
		let t40: R<1> = R([vceqq_u32(t38[0], t39[0])]);
		let t41: R<1> = R([vandq_u32(t29[0], t40[0])]);
		let mut t42 = Z1;
		let t43: R<1> = R([vandq_u32(live[0], t41[0])]);
		let t44: R<1> = R([vbicq_u32(live[0], t41[0])]);
		{
			t42 = R([vbslq_u32(t43[0], x12[0], t42[0])]);
		}
		{
			t42 = R([vbslq_u32(t44[0], t28[0], t42[0])]);
		}
		res = R([vbslq_u32(live[0], t42[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `sk_rho`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie4bbd2ef4cb219d2(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut x2 = Z1;
	let mut x1 = Z2;
	let mut live = k;
	let mut res = Z1;
	let t0 = shl64(x0, 8u64 as u32);
	x1 = t0 | splat64(128u64);
	x2 = Z1;
	let mut t1 = live;
	loop {
		let t2 = bits(&t1);
		if t2.count_ones() <= 2 {
			let mut t3 = t2;
			while t3 != 0 {
				let j = t3.trailing_zeros() as usize;
				t3 &= t3 - 1;
				let t4 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
				let mut x1_j: u64 = (t4[16 + j] as u64) << 32 | t4[j] as u64;
				let t5 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let mut x2_j: u32 = t5[j];
				loop {
					if !((x1_j & 9223372036854775808u64) == 0u64) { break; }
					x1_j = x1_j.wrapping_shl(1u64 as u32);
					let t6 = x2_j;
					x2_j = x2_j.wrapping_add(1u32);
				}
				let mut t7 = words2(x1);
				t7[j] = x1_j as u32;
				t7[16 + j] = (x1_j as u64 >> 32) as u32;
				x1 = regs2(t7);
				let mut t8 = words1(x2);
				t8[j] = x2_j as u32;
				x2 = regs1(t8);
			}
			break;
		}
		let t9 = x1 & splat64(9223372036854775808u64);
		let t10 = eq64(t9, splat64(0u64));
		t1 = R([vandq_u32(t1[0], t10[0])]);
		if !any(&t1) { break; }
		x1 = shl64(x1, 1u64 as u32);
		let t11 = x2;
		x2 = R([vsubq_u32(x2[0], t1[0])]);
	}
	let t12 = splat(1u32);
	res = R([vaddq_u32(x2[0], t12[0])]);
	return res;
}

/// `docs_of_docs_of_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie4dbce33877fc163(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x25: [R<1>; 3] = [Z1; 3];
	let mut x26: [R<1>; 3] = [Z1; 3];
	let mut x27: [R<1>; 3] = [Z1; 3];
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x31: u32 = 0;
	let mut x15_0: u64 = 0;
	let mut x15_8: u32 = 0;
	let mut x15_12: u32 = 0;
	let mut x15_16: u32 = 0;
	let mut x15_20: u32 = 0;
	let [mut x19, mut x28, mut x29, mut x32, mut x30_0, mut x30_4] = [Z1; 6];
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
	if (((x9) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 15))) {
	} else {
		let t0 = iota(x9);
		let t1 = Z1;
		let t2: R<1> = R([vceqq_u32(t0[0], t1[0])]);
		let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
		{
			let mut t4 = splat(if x13 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x13) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t5: R<1>;
				let t6 = bits(&t3);
				let mut t7 = [0u32; 16];
				let mut t8 = t6;
				while t8 != 0 {
					let j = t8.trailing_zeros() as usize;
					t8 &= t8 - 1;
					let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
					t7[j] = if t9 { u32::MAX } else { 0 };
				}
				t5 = core::mem::transmute::<[u32; 16], R<1>>(t7);
				t4 = t5;
			}
			let mut t10 = Z1;
			let t11: R<1> = R([vandq_u32(t3[0], t4[0])]);
			let t12: R<1> = R([vbicq_u32(t3[0], t4[0])]);
			{
				let t13 = splat(1u32);
				t10 = R([vbslq_u32(t11[0], t13[0], t10[0])]);
			}
			{
				t10 = R([vbslq_u32(t12[0], t1[0], t10[0])]);
			}
			let t14 = bits(&t3);
			if t14 != 0 {
			    let j = 31 - t14.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t10)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	x15_0 = (arg2 as *const u64).read_unaligned();
	x15_8 = (arg2.wrapping_add(8) as *const u32).read_unaligned();
	x15_12 = (arg2.wrapping_add(12) as *const u32).read_unaligned();
	x15_16 = (arg2.wrapping_add(16) as *const u32).read_unaligned();
	x15_20 = (arg2.wrapping_add(20) as *const u32).read_unaligned();
	x16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = x15_0 as u32;
	let t15 = Z1;
	x19 = t15;
	x20 = idb16c44b2d552bb4(l, lid0, splat(u32::MAX), x16);
	x21 = 4294967295u32;
	x22 = 0u32;
	x23 = 0u32;
	loop {
		if !(x23 < x20) { break; }
		x24 = x9.wrapping_add(x23);
		let t16 = iota(x24);
		let t17 = splat(x20);
		let t18: R<1> = R([vcltq_u32(t16[0], t17[0])]);
		let mut t19: R<1> = t18;
		if any(&t18) {
			let t20: R<1>;
			let t21 = bits(&t18);
			if t21.count_ones() <= 2 {
				let mut t22 = [0u32; 16];
				let mut t23 = t21;
				while t23 != 0 {
					let j = t23.trailing_zeros() as usize;
					t23 &= t23 - 1;
					let t24 = i831f1dd950df02ec(l, lid0, splat(u32::MAX), x16, x24.wrapping_add(j as u32));
					t22[j] = t24 as u32;
				}
				t20 = core::mem::transmute::<[u32; 16], R<1>>(t22);
			} else {
				let t25 = splat64(x16 as usize as u64);
				t20 = i1c16358baa90b734(l, lid0, t18, t25, t16);
			}
			let t26 = splat(0i32 as u32);
			let t27: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(t20[0]), vreinterpretq_s32_u32(t26[0]))]);
			t19 = R([vbslq_u32(t18[0], t27[0], t19[0])]);
		}
		x28 = t19;
		x29 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		if any(&x28) {
			let t28 = if1666d1214a624e3(l, lid0, x28, arg0, x18, x16, t16, x15_12, &mut x25);
			x29 = R([vbslq_u32(x28[0], t28[0], x29[0])]);
			let t29 = if1666d1214a624e3(l, lid0, x28, arg0, x18, x16, t16, x15_16, &mut x26);
			let t30: R<1> = R([vandq_u32(t29[0], x29[0])]);
			x29 = R([vbslq_u32(x28[0], t30[0], x29[0])]);
			let t31 = if1666d1214a624e3(l, lid0, x28, arg0, x18, x16, t16, x15_20, &mut x27);
			let t32: R<1> = R([vandq_u32(t31[0], x29[0])]);
			x29 = R([vbslq_u32(x28[0], t32[0], x29[0])]);
		}
		let mut t33 = Z1;
		let t34: R<1> = R([vmvnq_u32(x29[0])]);
		{
			let t35 = splat(1u32);
			t33 = R([vbslq_u32(x29[0], t35[0], t33[0])]);
		}
		{
			t33 = R([vbslq_u32(t34[0], t15[0], t33[0])]);
		}
		let t36 = ic28e8299ae6df8b2(l, lid0, splat(u32::MAX), t33, x9, x10, arg8);
		let t37 = iota(0u32);
		x30_0 = ld_u32((t36.as_ptr() as *const u8) as *const u8, t37, 8);
		x30_4 = ld_u32((t36.as_ptr() as *const u8).wrapping_add(4) as *const u8, t37, 8);
		let t38: R<1> = R([vmvnq_u32(x29[0])]);
		let t39: R<1> = R([vandq_u32(x28[0], t38[0])]);
		let mut t40 = Z1;
		let t41: R<1> = R([vmvnq_u32(t39[0])]);
		{
			t40 = R([vbslq_u32(t39[0], t16[0], t40[0])]);
		}
		{
			let t42 = splat(4294967295u32);
			t40 = R([vbslq_u32(t41[0], t42[0], t40[0])]);
		}
		x31 = i84c8f47fe652d41b(l, lid0, splat(u32::MAX), t40, x9, x10, arg8);
		let t43: u32;
		if ((x31) < (x21)) {
			t43 = x31;
		} else {
			t43 = x21;
		}
		x21 = t43;
		let mut t44 = Z1;
		let t45: R<1> = R([vmvnq_u32(x29[0])]);
		{
			let t46: R<1> = R([vshlq_u32(x27[2][0], vdupq_n_s32(-3))]);
			t44 = R([vbslq_u32(x29[0], t46[0], t44[0])]);
		}
		{
			t44 = R([vbslq_u32(t45[0], t15[0], t44[0])]);
		}
		let t47 = i1900aeba042390b3(l, lid0, splat(u32::MAX), t44, x9, x10, arg8);
		x22 = x22.wrapping_add(t47);
		{
			x32 = R([vaddq_u32(x19[0], x30_0[0])]);
			let t48: R<2>;
			let t49 = bits(&x29);
			if t49.count_ones() <= 2 {
				let mut t50 = [0u32; 32];
				let mut t51 = t49;
				while t51 != 0 {
					let j = t51.trailing_zeros() as usize;
					t51 &= t51 - 1;
					let t52 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), x16, x24.wrapping_add(j as u32), x15_8);
					let t53: u64 = t52 as u64;
					t50[j] = t53 as u32;
					t50[16 + j] = (t53 >> 32) as u32;
				}
				t48 = core::mem::transmute::<[u32; 32], R<2>>(t50);
			} else {
				let t54 = splat64(x16 as usize as u64);
				let t55 = splat(x15_8);
				t48 = ida10d64194e4ab8c(l, lid0, x29, t54, t16, t55);
			}
			let t56 = splat(8u32);
			let t57: R<1> = R([vmulq_u32(t56[0], x32[0])]);
			let t58: R<1> = R([vaddq_u32(t57[0], t15[0])]);
			let t59: R<1> = R([vmulq_u32(t56[0], t58[0])]);
			let t60 = splat(352u32);
			let t61: R<1> = R([vaddq_u32(t60[0], t59[0])]);
			let t62 = words1(t61);
			stj_u64(x29, t48, |j| (x17 as *mut u8).add(t62[j] as usize * 1));
			let t63: R<1> = R([vmulq_u32(t56[0], x32[0])]);
			let t64 = splat(1u32);
			let t65: R<1> = R([vaddq_u32(t63[0], t64[0])]);
			let t66: R<1> = R([vmulq_u32(t56[0], t65[0])]);
			let t67: R<1> = R([vaddq_u32(t60[0], t66[0])]);
			let t68: R<1> = R([x25[0][0]]);
			let t69 = cat_w(t68, Z1);
			let t70 = words1(t67);
			stj_u64(x29, t69, |j| (x17 as *mut u8).add(t70[j] as usize * 1));
			let t71: R<1> = R([vmulq_u32(t56[0], x32[0])]);
			let t72 = splat(2u32);
			let t73: R<1> = R([vaddq_u32(t71[0], t72[0])]);
			let t74: R<1> = R([vmulq_u32(t56[0], t73[0])]);
			let t75: R<1> = R([vaddq_u32(t60[0], t74[0])]);
			let t76: R<1> = R([x26[0][0]]);
			let t77 = cat_w(t76, Z1);
			let t78 = words1(t75);
			stj_u64(x29, t77, |j| (x17 as *mut u8).add(t78[j] as usize * 1));
			let t79: R<1> = R([vmulq_u32(t56[0], x32[0])]);
			let t80 = splat(3u32);
			let t81: R<1> = R([vaddq_u32(t79[0], t80[0])]);
			let t82: R<1> = R([vmulq_u32(t56[0], t81[0])]);
			let t83: R<1> = R([vaddq_u32(t60[0], t82[0])]);
			let t84: R<1> = R([x27[0][0]]);
			let t85 = cat_w(t84, Z1);
			let t86 = words1(t83);
			stj_u64(x29, t85, |j| (x17 as *mut u8).add(t86[j] as usize * 1));
			let t87: R<1> = R([vmulq_u32(t56[0], x32[0])]);
			let t88 = splat(4u32);
			let t89: R<1> = R([vaddq_u32(t87[0], t88[0])]);
			let t90: R<1> = R([vmulq_u32(t56[0], t89[0])]);
			let t91: R<1> = R([vaddq_u32(t60[0], t90[0])]);
			let t92: R<1> = R([x25[1][0]]);
			let t93 = cat_w(t92, Z1);
			let t94 = words1(t91);
			stj_u64(x29, t93, |j| (x17 as *mut u8).add(t94[j] as usize * 1));
			let t95: R<1> = R([vmulq_u32(t56[0], x32[0])]);
			let t96 = splat(5u32);
			let t97: R<1> = R([vaddq_u32(t95[0], t96[0])]);
			let t98: R<1> = R([vmulq_u32(t56[0], t97[0])]);
			let t99: R<1> = R([vaddq_u32(t60[0], t98[0])]);
			let t100: R<1> = R([x25[2][0]]);
			let t101 = cat_w(t100, Z1);
			let t102 = words1(t99);
			stj_u64(x29, t101, |j| (x17 as *mut u8).add(t102[j] as usize * 1));
			let t103: R<1> = R([vmulq_u32(t56[0], x32[0])]);
			let t104 = splat(6u32);
			let t105: R<1> = R([vaddq_u32(t103[0], t104[0])]);
			let t106: R<1> = R([vmulq_u32(t56[0], t105[0])]);
			let t107: R<1> = R([vaddq_u32(t60[0], t106[0])]);
			let t108: R<1> = R([x26[1][0]]);
			let t109 = cat_w(t108, Z1);
			let t110 = words1(t107);
			stj_u64(x29, t109, |j| (x17 as *mut u8).add(t110[j] as usize * 1));
			let t111: R<1> = R([vmulq_u32(t56[0], x32[0])]);
			let t112 = splat(7u32);
			let t113: R<1> = R([vaddq_u32(t111[0], t112[0])]);
			let t114: R<1> = R([vmulq_u32(t56[0], t113[0])]);
			let t115: R<1> = R([vaddq_u32(t60[0], t114[0])]);
			let t116: R<1> = R([x26[2][0]]);
			let t117 = cat_w(t116, Z1);
			let t118 = words1(t115);
			stj_u64(x29, t117, |j| (x17 as *mut u8).add(t118[j] as usize * 1));
		}
		x19 = R([vaddq_u32(x19[0], x30_4[0])]);
		x23 = x23.wrapping_add(x10);
	}
	i1524a186ede64168(l, lid0, splat(u32::MAX));
	if (((x9) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 15))) {
		return;
	} else {
		let t119 = iota(x9);
		let t120: R<1> = R([vcneq_u32(t119[0], t15[0])]);
		let t121: R<1> = R([vandq_u32(live[0], t120[0])]);
		{
			live = R([vbicq_u32(live[0], t121[0])]);
		}
		if any(&live) {
			let t122: R<2>;
			if ((x21) != (4294967295u32)) {
				let t123: R<2>;
				let t124 = bits(&live);
				let mut t125 = [0u32; 32];
				let mut t126 = t124;
				while t126 != 0 {
					let j = t126.trailing_zeros() as usize;
					t126 &= t126 - 1;
					let t127 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), x16, x21, x15_8);
					let t128: u64 = t127 as u64;
					t125[j] = t128 as u32;
					t125[16 + j] = (t128 >> 32) as u32;
				}
				t123 = core::mem::transmute::<[u32; 32], R<2>>(t125);
				t122 = t123;
			} else {
				t122 = splat64((9223372036854775808u64 as i64) as u64);
			}
			let t129 = core::mem::transmute::<R<2>, [u32; 32]>(t122);
			let t130 = bits(&live);
			if t130 != 0 { let j = 31 - t130.leading_zeros() as usize; (x17.wrapping_add(336usize) as *mut i64).write_unaligned(((t129[16 + j] as u64) << 32 | t129[j] as u64) as i64); }
			let t131 = bits(&live);
			let t132 = core::mem::transmute::<R<1>, [u32; 16]>(x19);
			let mut t133 = t131;
			while t133 != 0 {
				let j = t133.trailing_zeros() as usize;
				t133 &= t133 - 1;
				ie0bf86c1849e04e2(l, lid0, x17, t132[j]);
			}
			(x17.wrapping_add(344usize) as *mut u64).write_unaligned(x22 as u64);
			let t134 = splat(64u32);
			let t135: R<1> = R([vmulq_u32(t134[0], x19[0])]);
			let t136 = splat(32u32);
			let t137: R<1> = R([vaddq_u32(t136[0], t135[0])]);
			let t138 = bits(&live);
			if t138 != 0 {
			    let j = 31 - t138.leading_zeros() as usize;
			    (arg5.wrapping_add(94u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t137)[j]);
			}
		}
	}
}

/// `enc_run_start`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie541cb1a28bf6dd7(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>) -> R<1> {
	let [mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x11] = [Z1; 7];
	let [mut x3, mut x10, mut x12] = [Z2; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x3 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t1, 184);
	let t2 = addrs_w(x3, live);
	let t3 = Z1;
	x4 = t3;
	let t4 = iota(x1i);
	let t5 = ix_on(live, t4);
	let t6 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t5, 32);
	let t7 = splat(128u32);
	let t8: R<1> = R([vaddq_u32(t6[0], t7[0])]);
	let t9 = splat(1u32);
	let t10: R<1> = R([vsubq_u32(t8[0], t9[0])]);
	x5 = R([vshlq_u32(t10[0], vdupq_n_s32(-7))]);
	let mut t11 = live;
	loop {
		let t12 = bits(&t11);
		if t12.count_ones() <= 2 {
			let mut t13 = t12;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let mut x2_j: u32 = t14[j];
				let t15 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
				let mut x3_j: *const u8 = ((t15[16 + j] as u64) << 32 | t15[j] as u64) as usize as *const u8;
				let t16 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
				let mut x4_j: u32 = t16[j];
				let t17 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
				let mut x5_j: u32 = t17[j];
				let t18 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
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
				let mut t19 = words1(x4);
				t19[j] = x4_j as u32;
				x4 = regs1(t19);
				let mut t20 = words1(x5);
				t20[j] = x5_j as u32;
				x5 = regs1(t20);
				let mut t21 = words1(x6);
				t21[j] = x6_j as u32;
				x6 = regs1(t21);
			}
			break;
		}
		let t22: R<1> = R([vsubq_u32(x5[0], x4[0])]);
		let t23: R<1> = R([vcgtq_u32(t22[0], t9[0])]);
		t11 = R([vandq_u32(t11[0], t23[0])]);
		if !any(&t11) { break; }
		let t24: R<1> = R([vaddq_u32(x4[0], x5[0])]);
		x6 = R([vshlq_u32(t24[0], vdupq_n_s32(-1))]);
		let t25 = ix_on(t11, t4);
		let t26 = ld_u32(x1b.wrapping_add(24u64 as usize) as *const u8, t25, 32);
		let t27 = ix_on(t11, t4);
		let t28 = ld_u32(x1b.wrapping_add(28u64 as usize) as *const u8, t27, 32);
		let t29: R<1> = R([vmulq_u32(x6[0], t28[0])]);
		let t30: R<1> = R([vaddq_u32(t26[0], t29[0])]);
		let t31 = splat(60u32);
		let t32: R<1> = R([vaddq_u32(t30[0], t31[0])]);
		let t33: R<1> = R([t32[0]]);
		let t34 = x3 + cat_w(t33, Z1);
		let t35 = lda_u32(t34, t11);
		let t36: R<1> = R([vcleq_u32(t35[0], x2[0])]);
		let t37: R<1> = R([vandq_u32(t11[0], t36[0])]);
		{
			x4 = R([vbslq_u32(t37[0], x6[0], x4[0])]);
		}
		let t38: R<1> = R([vbicq_u32(t11[0], t36[0])]);
		{
			x5 = R([vbslq_u32(t38[0], x6[0], x5[0])]);
		}
	}
	x7 = R([vmulq_u32(x4[0], t7[0])]);
	let t39 = ix_on(live, t4);
	let t40 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t39, 32);
	let t41: R<1> = R([vaddq_u32(x7[0], t7[0])]);
	x8 = i64966da535ac2d9c(l, lid0, live, t40, t41);
	let t42 = ix_on(live, t4);
	let t43 = ld_u32(x1b.wrapping_add(24u64 as usize) as *const u8, t42, 32);
	let t44 = ix_on(live, t4);
	let t45 = ld_u32(x1b.wrapping_add(28u64 as usize) as *const u8, t44, 32);
	let t46: R<1> = R([vmulq_u32(x4[0], t45[0])]);
	let t47: R<1> = R([vaddq_u32(t43[0], t46[0])]);
	let t48 = splat(60u32);
	let t49: R<1> = R([vaddq_u32(t47[0], t48[0])]);
	let t50: R<1> = R([t49[0]]);
	let t51 = x3 + cat_w(t50, Z1);
	x9 = lda_u32(t51, live);
	let t52: R<1> = R([vcgtq_u32(x7[0], t3[0])]);
	let mut t53 = Z2;
	let t54: R<1> = R([vandq_u32(live[0], t52[0])]);
	let t55: R<1> = R([vbicq_u32(live[0], t52[0])]);
	if any(&t54) {
		let t56: R<1> = R([vsubq_u32(x7[0], t9[0])]);
		let t57 = if713f41a201846b2(l, lid0, t54, x0b, x0i, x1b, x1i, t56);
		t53 = R(core::array::from_fn(|r| vbslq_u32(t54[0], t57[r], t53[r])));
	}
	{
		let t58 = splat64(0i64 as u64);
		t53 = R(core::array::from_fn(|r| vbslq_u32(t55[0], t58[r], t53[r])));
	}
	x10 = t53;
	x11 = x7;
	let mut t59 = live;
	loop {
		let t60: R<1> = R([vcltq_u32(x11[0], x8[0])]);
		t59 = R([vandq_u32(t59[0], t60[0])]);
		if !any(&t59) { break; }
		x12 = if713f41a201846b2(l, lid0, t59, x0b, x0i, x1b, x1i, x11);
		let t61: R<1> = R([vceqq_u32(x11[0], t3[0])]);
		let t62 = ne64(x12, x10);
		let t63: R<1> = R([vorrq_u32(t61[0], t62[0])]);
		let t64: R<1> = R([vandq_u32(t59[0], t63[0])]);
		if any(&t64) {
			let t65: R<1> = R([vceqq_u32(x9[0], x2[0])]);
			let t66: R<1> = R([vandq_u32(t64[0], t65[0])]);
			{
				res = R([vbslq_u32(t66[0], x11[0], res[0])]);
				live = R([vbicq_u32(live[0], t66[0])]);
			}
			let t67: R<1> = R([vandq_u32(t64[0], live[0])]);
			if any(&t67) {
				let t68 = x9;
				x9 = R([vsubq_u32(x9[0], t67[0])]);
			}
		}
		let t69: R<1> = R([vandq_u32(t59[0], live[0])]);
		if any(&t69) {
			x10 = x12;
		}
		let t70: R<1> = R([vandq_u32(t59[0], live[0])]);
		let t71: R<1> = R([vaddq_u32(x11[0], t9[0])]);
		let t72 = x11;
		x11 = t71;
		t59 = R([vandq_u32(t59[0], live[0])]);
	}
	if any(&live) {
		res = R([vbslq_u32(live[0], x8[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `sk_log2_q30`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie602c99a527ef66b(l: &Launch, lid0: u32, k: R<1>, x0: u64) -> u64 {
	let mut x1: u64 = 0;
	let mut x2: u64 = 0;
	let mut x3: u64 = 0;
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	let t0 = i5923df5ac12442c6(l, lid0, live, x0);
	x1 = 63u64.wrapping_sub(t0 as u64);
	x2 = x0.wrapping_shl(30u64 as u32).wrapping_shr(x1 as u32);
	x3 = 0u64;
	x4 = 0u32;
	loop {
		if !(x4 < 30u32) { break; }
		x2 = x2.wrapping_mul(x2).wrapping_shr(30u64 as u32);
		x3 = x3.wrapping_shl(1u64 as u32);
		if ((x2) >= ((1u64).wrapping_shl((31u64) as u32))) {
			x2 = x2.wrapping_shr(1u64 as u32);
			x3 = x3 | 1u64;
		}
		let t1 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	res = x1.wrapping_shl(30u64 as u32) | x3;
	return res;
}

/// `rr_lang_name`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie607bbebe758a2a0(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> [[u8; 24]; 16] {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6_0: *const u8 = core::ptr::null();
	let mut x6_16: bool = false;
	let mut x6_17: u8 = 0;
	let mut x6_18: u16 = 0;
	let mut x6_20: u32 = 0;
	let [mut x6_8, mut x6_12] = [Z1; 2];
	let mut live = k;
	let mut res: [[u8; 24]; 16] = [[0u8; 24]; 16];
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add(328usize) as *const u32).read_unaligned();
	x3 = (x0.wrapping_add(332usize) as *const u32).read_unaligned();
	x4 = 336u32.wrapping_add(4u32.wrapping_mul(x2));
	x5 = x4.wrapping_add(4u32.wrapping_mul(x3));
	x6_0 = 0usize as *const u8;
	let t0 = Z1;
	x6_8 = t0;
	x6_12 = t0;
	x6_16 = false;
	x6_17 = 0u8;
	x6_18 = 0u16;
	x6_20 = 0u32;
	x6_0 = x0;
	let t1: R<1> = R([vcgtq_u32(x1[0], t0[0])]);
	let mut t2 = Z1;
	let t3: R<1> = R([vandq_u32(live[0], t1[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], t1[0])]);
	if any(&t3) {
		let t5 = splat(1u32);
		let t6: R<1> = R([vsubq_u32(x1[0], t5[0])]);
		let t7 = splat(4u32);
		let t8: R<1> = R([vmulq_u32(t7[0], t6[0])]);
		let t9 = splat(x4);
		let t10: R<1> = R([vaddq_u32(t9[0], t8[0])]);
		let t11 = ix_on(t3, t10);
		let t12 = ld_u32(x0 as *const u8, t11, 1);
		t2 = R([vbslq_u32(t3[0], t12[0], t2[0])]);
	}
	{
		t2 = R([vbslq_u32(t4[0], t0[0], t2[0])]);
	}
	let t13 = splat(x5);
	x6_8 = R([vaddq_u32(t13[0], t2[0])]);
	let t14 = splat(4u32);
	let t15: R<1> = R([vmulq_u32(t14[0], x1[0])]);
	let t16 = splat(x4);
	let t17: R<1> = R([vaddq_u32(t16[0], t15[0])]);
	let t18 = ix_on(live, t17);
	let t19 = ld_u32(x0 as *const u8, t18, 1);
	let t20 = splat(x5);
	x6_12 = R([vaddq_u32(t20[0], t19[0])]);
	x6_16 = 0i32 != 0;
	let mut t21 = [[0u8; 24]; 16];
	let t22 = core::mem::transmute::<R<1>, [u32; 16]>(x6_8);
	let t23 = core::mem::transmute::<R<1>, [u32; 16]>(x6_12);
	for j in 0..16 { (t21[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x6_0); (t21[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t22[j]); (t21[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t23[j]); (t21[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x6_16); (t21[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x6_17); (t21[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x6_18); (t21[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x6_20); }
	for j in 0..16 { { res[j] = (((t21.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

