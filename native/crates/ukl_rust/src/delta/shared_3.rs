//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `consolidate_seal_inner`.
pub(super) unsafe fn i285ae57f975c10d4(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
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
		let t10 = iedefa7f9f3d1457f(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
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
		let t21 = ie237a1a96c1a4737(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t22 = !t21;
		let t23 = live & t22;
		if any(&t23) {
			i000aafac2e7ac601(l, lid0, t23, t10.as_ptr() as *const u8, 0u32, x12);
		}
		let t24 = splat64(arg0 as usize as u64);
		let t25 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t26 = ia3e80698c8502d14(l, lid0, live, t24, t25);
		i057a99dfddc655c8(l, lid0, live, t10.as_ptr() as *const u8, 0u32, t17.as_ptr() as *const u8, 0u32, x12, t26);
	}
}

/// `rel_create`.
pub(super) unsafe fn i28a0845dfc625b50(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, arg5: *const u8, x2: u32, x3b: *const u8, x3i: u32, x4: R<2>, x5: R<2>, x6: R<2>) -> R<2> {
	let mut x9: u32 = 0;
	let [mut x7, mut x8, mut x10] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(1u32);
	let t1 = x4 + t0;
	let t2 = splat(776u32);
	let t3 = t1 * t2;
	let t4 = splat(256u32);
	x7 = t4 + t3;
	let t5 = splat(64u32);
	x8 = i9768c76b245be2e4(l, lid0, live, arg5, x2, x7, t5);
	let t6 = splat(4294967295u32);
	let t7 = ceq_r(x8, t6);
	let t8 = live & t7;
	{
		res = bsl_r(t8, t6, res);
		live = live & !t8;
	}
	if any(&live) {
		x9 = 0u32;
		loop {
			let t9 = splat(x9);
			let t10 = clt_r(t9, x7);
			let t11 = t10 & live;
			if !any(&t11) { break; }
			let t12 = splat(x9);
			let t13 = x8 + t12;
			let t14: R<2> = lo(t13);
			let t15 = x0 + cat_w(t14, Z2);
			let t16 = splat64(0u64);
			sta_u64(t15, live, t16);
			x9 = x9.wrapping_add(8u32);
		}
		let t17 = Z2;
		let t18 = x8 + t17;
		let t19: R<2> = lo(t18);
		let t20 = x0 + cat_w(t19, Z2);
		sta_u32(t20, live, x4);
		let t21 = splat(208u32);
		let t22 = x8 + t21;
		let t23: R<2> = lo(t22);
		let t24 = x0 + cat_w(t23, Z2);
		sta_u32(t24, live, t6);
		let t25 = ceq_r(x5, t6);
		let mut t26 = Z2;
		let t27 = live & t25;
		let t28 = live & !t25;
		{
			t26 = bsl_r(t27, t17, t26);
		}
		{
			t26 = bsl_r(t28, x5, t26);
		}
		let t29: R<2> = R(core::array::from_fn(|r| vandq_u32(t26[r], vdupq_n_u32(65535))));
		let t30: R<2> = lo(x8);
		let t31 = x0 + cat_w(t30, Z2);
		let t32 = t31 + splat64(16u64);
		sta_u16(t32, live, t29);
		let t33 = ceq_r(x5, t6);
		let mut t34 = Z2;
		let t35 = live & t33;
		let t36 = live & !t33;
		{
			t34 = bsl_r(t35, t17, t34);
		}
		{
			t34 = bsl_r(t36, t0, t34);
		}
		let t37 = splat(32u32);
		let t38 = x8 + t37;
		let t39: R<2> = lo(t38);
		let t40 = x0 + cat_w(t39, Z2);
		sta_u32(t40, live, t34);
		let t41 = splat(40u32);
		let t42 = x8 + t41;
		let t43 = x8 + t4;
		let t44 = i66a0ee5af13893a2(l, lid0, live, x6);
		let t45 = iota(x3i);
		let t46: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<3>(t45[r])));
		let t47: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<29>(t45[r])));
		let t48 = cat_w(t46, t47);
		let t49 = splat64(x3b as usize as u64) + t48;
		let t50 = cat_w(lo(t49), hi(t49));
		ica2fa6d4920ed212(l, lid0, live, x0, t42, t43, t50, x4, t44);
		x10 = t17;
		x10 = splat(4u32);
		let t51 = splat(72u32);
		let t52 = x8 + t51;
		let t53 = x8 + t4;
		let t54 = x4 * t2;
		let t55 = t53 + t54;
		i17dea64837486ef8(l, lid0, live, x0, t52, t55, &mut x10, t0, 6u32);
		res = bsl_r(live, x8, res);
		live = live & !live;
	}
	res
}

/// `probe_of`.
pub(super) unsafe fn i29449ef87ecca910(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: u32, x2: u32, x3: R<4>) -> [[u8; 112]; 8] {
	let mut x4 = [[0u8; 112]; 8];
	let mut live = k;
	let mut res: [[u8; 112]; 8] = [[0u8; 112]; 8];
	if !any(&live) { return res; }
	let t0 = splat64(arg0 as usize as u64);
	let t1 = iota(0u32);
	let t2 = words2(t1);
	stj_u64(live, t0, |j| ((x4.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 112));
	let t3 = splat(x1);
	let t4 = words2(t1);
	stj_u32(live, t3, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(80u64 as usize) as *mut u8).add(t4[j] as usize * 112));
	let t5 = splat(4294967295u32);
	let t6 = words2(t1);
	stj_u32(live, t5, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(84u64 as usize) as *mut u8).add(t6[j] as usize * 112));
	let t7 = splat(x1);
	let t8 = words2(t1);
	stj_u32(live, t7, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(88u64 as usize) as *mut u8).add(t8[j] as usize * 112));
	let t9 = splat(x2);
	let t10 = words2(t1);
	stj_u32(live, t9, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(92u64 as usize) as *mut u8).add(t10[j] as usize * 112));
	let t11 = words2(t1);
	stj_u64(live, x3, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize) as *mut u8).add(t11[j] as usize * 112));
	let t12 = splat(2u32);
	let t13 = words2(t1);
	stj_u32(live, t12, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *mut u8).add(t13[j] as usize * 112));
	let t14 = words2(t1);
	stj_u32(live, t5, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(100u64 as usize) as *mut u8).add(t14[j] as usize * 112));
	let t15 = Z2;
	let t16 = words2(t1);
	stj_u32(live, t15, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(104u64 as usize) as *mut u8).add(t16[j] as usize * 112));
	let t17 = words2(t1);
	stj_u32(live, t15, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(108u64 as usize) as *mut u8).add(t17[j] as usize * 112));
	for j in 0..8 { { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(112)) as *const [u8; 112]).read_unaligned(); } }
	return res;
}

/// `cache_open_open_inner`.
pub(super) unsafe fn i299748990919face(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x11: u64 = 0;
	let [mut x7, mut x9, mut x12] = [Z2; 3];
	let mut x10 = Z4;
	let mut live = splat(u32::MAX);
	let t0 = Z2;
	x7 = t0;
	let t1 = gid0 >> 3;
	x8 = i7b4ee6ed0a185912(l, lid0, arg5, x3, t1, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t2 = splat(8u32);
	let t3 = x7 * t2;
	let t4 = iota(gid0);
	x9 = t4 - t3;
	let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t6 = cge_r(x9, t5);
	let t7 = !t6;
	let mut t8: R<2> = t6;
	if any(&t7) {
		let t9 = ia64281cdbdba3f28(l, lid0, t7, arg5);
		let t10 = splat(if t9 { u32::MAX } else { 0 });
		t8 = bsl_r(t7, t10, t8);
	}
	{
		live = live & !t8;
	}
	if any(&live) {
		let t11 = splat64(arg0 as usize as u64);
		let t12 = splat((arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x10 = ia3e80698c8502d14(l, lid0, live, t11, t12);
		let t13 = addrs_w(x10, live);
		x11 = (arg2 as *const u64).read_unaligned();
		let t14 = x10 + splat64(336u64);
		let t15: [usize; 8] = core::array::from_fn(|j| t13[j].wrapping_add(336u64 as u64 as usize));
		let t16 = ldj_u64(|j| (t15[j] as *const u8) as *const u8);
		let t17 = eq64(t16, splat64(0u64));
		let t18 = x10 + splat64(328u64);
		let t19: [usize; 8] = core::array::from_fn(|j| t13[j].wrapping_add(328u64 as u64 as usize));
		let t20 = ldj_u64(|j| (t19[j] as *const u8) as *const u8);
		let t21 = eq64(t20, splat64(x11));
		x12 = t17 & t21;
		let t22 = x10 + splat64(320u64);
		let t23: [usize; 8] = core::array::from_fn(|j| t13[j].wrapping_add(320u64 as u64 as usize));
		let t24 = splat64(64u64);
		sta_u64(t22, live, t24);
		let mut t25 = Z2;
		let t26 = live & x12;
		let t27 = live & !x12;
		{
			let t28 = splat(1u32);
			t25 = bsl_r(t26, t28, t25);
		}
		{
			t25 = bsl_r(t27, t0, t25);
		}
		let t29 = x10 + splat64(344u64);
		let t30: [usize; 8] = core::array::from_fn(|j| t13[j].wrapping_add(344u64 as u64 as usize));
		let t31 = cat_w(lo(t25), Z2);
		sta_u64(t29, live, t31);
		let t32 = !x12;
		let t33 = live & t32;
		{
			let t34 = x10 + splat64(352u64);
			let t35: [usize; 8] = core::array::from_fn(|j| t13[j].wrapping_add(352u64 as u64 as usize));
			let t36 = splat64(0u64);
			sta_u64(t34, t33, t36);
			let t37 = x10 + splat64(360u64);
			let t38: [usize; 8] = core::array::from_fn(|j| t13[j].wrapping_add(360u64 as u64 as usize));
			sta_u64(t37, t33, t36);
			let t39 = x10 + splat64(368u64);
			let t40: [usize; 8] = core::array::from_fn(|j| t13[j].wrapping_add(368u64 as u64 as usize));
			sta_u64(t39, t33, t36);
			let t41 = x10 + splat64(376u64);
			let t42: [usize; 8] = core::array::from_fn(|j| t13[j].wrapping_add(376u64 as u64 as usize));
			sta_u64(t41, t33, t36);
			let t43 = x10 + splat64(328u64);
			let t44: [usize; 8] = core::array::from_fn(|j| t13[j].wrapping_add(328u64 as u64 as usize));
			sta_u64(t43, t33, t36);
		}
		let t45 = x10 + splat64(336u64);
		let t46: [usize; 8] = core::array::from_fn(|j| t13[j].wrapping_add(336u64 as u64 as usize));
		let t47 = splat64(1u64);
		sta_u64(t45, live, t47);
	}
}

/// `src_place_pass`.
pub(super) unsafe fn i2a2463f8f4e7a661(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2: u32, x3: R<4>, x4: R<2>, x5: R<2>, x6: R<2>, x7: R<2>) {
	let [mut x8, mut x9] = [Z2; 2];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(x2);
	x8 = i7b686d80dd133358(l, lid0, live, x1, t0, x4, x5);
	let t1 = splat(x2);
	x9 = i7da03fe01ac64df7(l, lid0, live, x1, t1, x4, x5);
	let t2 = splat(4u32);
	let t3 = t2 * x7;
	let t4 = x8 + t3;
	let t5: R<2> = lo(t4);
	let t6 = x3 + cat_w(t5, Z2);
	let t7 = lda_u32(t6, live);
	let t8 = x1 + splat64(x2 as u64);
	let t9 = lda_u32(t8, live);
	let t10 = i95238f9a8196c56e(l, lid0, live, x0b, x0i, x3, x8, x6, t9, x7);
	let t11 = t2 * t10;
	let t12 = x9 + t11;
	let t13: R<2> = lo(t12);
	let t14 = x3 + cat_w(t13, Z2);
	sta_u32(t14, live, t7);
}

/// `row_is`.
pub(super) unsafe fn i2a2a89aeba44e73b(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z2;
	x4 = 0u32;
	x5 = i44320737b8ba6a8a(l, lid0, live, x0b, x0i);
	let mut t0 = live;
	loop {
		let t1 = splat(x4);
		let t2 = clt_r(t1, x5);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = splat(x4);
		let t4 = id9d844eb7b4a947c(l, lid0, t0, x1b, x1i, x2, t3);
		let t5 = splat(x4);
		let t6 = i3d1ce76389f87e89(l, lid0, t0, x0b, x0i, x3, t5);
		let t7 = ne64(t4, t6);
		let t8 = t0 & t7;
		{
			let t9 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t8, t9, res);
			live = live & !t8;
		}
		let t10 = t0 & live;
		let t11 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t12 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t12, res);
		live = live & !live;
	}
	res
}

/// `consolidate_place_inner`.
pub(super) unsafe fn i2adfdbec9d9cf0a7(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	i5d388c988147fff3(l, lid0, t16.as_ptr() as *const u8, 0u32, t22.as_ptr() as *const u8, 0u32, x17, x13, x9, x10, arg8);
}

/// `merge_passes_more`.
pub(super) unsafe fn i2ca0e1315c88f938(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<2> {
	let mut x6_36 = Z2;
	let [mut x8, mut x7_0] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i8054ef426f3d5374(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x6_36 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36) as *const u8, t2, 40);
	let t3 = splat64(arg0 as usize as u64);
	let t4 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = i85bc70d2d1fc67db(l, lid0, live, t3, t4);
	let t6 = ie013b1464237841f(l, lid0, live, t5, x6_36);
	let t7 = ix_on(live, t1);
	x7_0 = ld_u64((t6.as_ptr() as *const u8) as *const u8, t7, 64);
	let t8 = addrs_w(x7_0, live);
	let t9 = splat64(arg0 as usize as u64);
	let t10 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i85bc70d2d1fc67db(l, lid0, live, t9, t10);
	let t11 = addrs_w(x8, live);
	let t12 = splat(12u32);
	res = iec7ee5e1367fbc14(l, lid0, live, x7_0, t12, x6_36);
	return res;
}

/// `sk_group_emit`.
pub(super) unsafe fn i2cd6d7d2bcb18f95(l: &Launch, lid0: u32, x0: R<4>, x1: R<4>, x2: u32, x3: u32, x4: u32, arg8: *const u8) -> R<2> {
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x17: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x29: u32 = 0;
	let [mut x6, mut x7, mut x13, mut x16, mut x18, mut x19, mut x23, mut x25, mut x27, mut x28, mut x30, mut x12_0, mut x24_0, mut x12_4, mut x24_4] = [Z2; 15];
	let [mut x11, mut x26] = [Z4; 2];
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	let t0 = x0 + splat64(8u64);
	let t1 = lda_u64(t0, splat(u32::MAX));
	x6 = lo(t1);
	let t2 = addrs_w(x0, splat(u32::MAX));
	let t3 = ldj_u64(|j| (t2[j] as *const u8) as *const u8);
	let t4 = i005315b70f6ef787(l, lid0, splat(u32::MAX), t3);
	x7 = splat(2u32.wrapping_add(t4));
	let t5 = ne64(x1, splat64(0u64));
	let t6 = iota(x3);
	let t7 = Z2;
	let t8 = ceq_r(t6, t7);
	let t9 = t5 & t8;
	{
		let t10 = x1 + splat64(x2 as u64);
		let t11 = splat(1u8 as u32);
		sta_u8(t10, t9, t11);
		let t12: R<2> = R(core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(255))));
		let t13 = x1 + splat64(x2.wrapping_add(1u32) as u64);
		sta_u8(t13, t9, t12);
		let t14 = ldj_u64(|j| (t2[j] as *const u8) as *const u8);
		let t15 = splat(x2.wrapping_add(2u32));
		let t16 = ib916d68bcc2c1c3e(l, lid0, t9, x1, t15, t14);
	}
	let t17 = ne64(x1, splat64(0u64));
	if any(&t17) {
		x8 = x3;
		loop {
			let t18 = iota(x8);
			let t19 = splat(256u32);
			let t20 = clt_r(t18, t19);
			if !all(&t20) { break; }
			let t21 = x0 + splat64(80u64);
			let t22: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(80u64 as u64 as usize));
			let t23: R<2> = lo(t18);
			let t24 = t21 + cat_w(t23, Z2);
			let t25 = lda_u8(t24, splat(u32::MAX));
			let t26 = splat(x2);
			let t27 = t26 + x7;
			let t28 = t27 + t18;
			let t29: R<2> = lo(t28);
			let t30 = x1 + cat_w(t29, Z2);
			staf_u8(t30, t25);
			x8 = x8.wrapping_add(x4);
		}
		let mut t31 = live;
		loop {
			let t32 = iota(x8);
			let t33 = splat(256u32);
			let t34 = clt_r(t32, t33);
			t31 = t31 & t34;
			if !any(&t31) { break; }
			let t35 = x0 + splat64(80u64);
			let t36: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(80u64 as u64 as usize));
			let t37: R<2> = lo(t32);
			let t38 = t35 + cat_w(t37, Z2);
			let t39 = lda_u8(t38, t31);
			let t40 = splat(x2);
			let t41 = t40 + x7;
			let t42 = t41 + t32;
			let t43: R<2> = lo(t42);
			let t44 = x1 + cat_w(t43, Z2);
			sta_u8(t44, t31, t39);
			let t45 = t31 & live;
			x8 = x8.wrapping_add(x4);
		}
	}
	let t46 = splat(256u32);
	x7 = x7 + t46;
	x9 = 0u32;
	loop {
		if !(x9 < 256u32) { break; }
		x10 = x3.wrapping_add(x9);
		let t47 = iota(x10);
		let t48 = clt_r(t47, t46);
		let mut t49 = Z4;
		let t50 = !t48;
		if any(&t48) {
			let t51 = x0 + splat64(336u64);
			let t52: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(336u64 as u64 as usize));
			let t53: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t47[r])));
			let t54: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t47[r])));
			let t55 = cat_w(t53, t54);
			let t56 = t51 + t55;
			let t57 = lda_u32(t56, t48);
			let t58 = sx64(t57);
			let t59: R<4>;
			let t60 = bits(&t48);
			if t60.count_ones() <= 2 {
				let t61 = words4(t58);
				let mut t62 = [0u32; 16];
				let mut t63 = t60;
				while t63 != 0 {
					let j = t63.trailing_zeros() as usize;
					t63 &= t63 - 1;
					let t64 = splat64((((t61[8 + j] as u64) << 32 | t61[j] as u64) as i64) as u64);
					let t65 = i26baeda43a1752b9(l, lid0, splat(u32::MAX), t64);
					t62[j] = vgetq_lane_u32::<0>(t65[0]);
					t62[8 + j] = vgetq_lane_u32::<0>(t65[2]);
				}
				t59 = regs4(t62);
			} else {
				t59 = i26baeda43a1752b9(l, lid0, t48, t58);
			}
			t49 = bsl_w(t48, t59, t49);
		}
		{
			let t66 = splat64(0u64);
			t49 = bsl_w(t50, t66, t49);
		}
		x11 = t49;
		let t67 = clt_r(t47, t46);
		let mut t68 = Z2;
		let t69 = !t67;
		if any(&t67) {
			let t70: R<2>;
			let t71 = bits(&t67);
			if t71.count_ones() <= 2 {
				let t72 = words4(x11);
				let mut t73 = [0u32; 8];
				let mut t74 = t71;
				while t74 != 0 {
					let j = t74.trailing_zeros() as usize;
					t74 &= t74 - 1;
					let t75 = splat64((t72[8 + j] as u64) << 32 | t72[j] as u64);
					let t76 = iccde66a80b979156(l, lid0, splat(u32::MAX), t75);
					t73[j] = vgetq_lane_u32::<0>(t76[0]);
				}
				t70 = regs2(t73);
			} else {
				t70 = iccde66a80b979156(l, lid0, t67, x11);
			}
			t68 = bsl_r(t67, t70, t68);
		}
		{
			t68 = bsl_r(t69, t7, t68);
		}
		let t77 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), t68, x3, x4, arg8);
		let t78 = iota(0u32);
		x12_0 = ld_u32((t77.as_ptr() as *const u8) as *const u8, t78, 8);
		x12_4 = ld_u32((t77.as_ptr() as *const u8).wrapping_add(4) as *const u8, t78, 8);
		let t79 = ne64(x1, splat64(0u64));
		let t80 = clt_r(t47, t46);
		let t81 = t79 & t80;
		{
			let t82 = splat(x2);
			let t83 = t82 + x7;
			let t84 = t83 + x12_0;
			let t85 = icfbf8716a3017b01(l, lid0, t81, x1, t84, x11);
		}
		x7 = x7 + x12_4;
		x9 = x9.wrapping_add(x4);
	}
	let t86 = ceq_r(x6, t7);
	if any(&t86) {
		let t87 = x0 + splat64(16u64);
		let t88: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(16u64 as u64 as usize));
		let t89 = ldj_u64(|j| (t88[j] as *const u8) as *const u8);
		x13 = lo(t89);
		let t90 = cat_w(lo(x13), Z2);
		x14 = i005315b70f6ef787(l, lid0, splat(u32::MAX), t90);
		x15 = 0u32;
		loop {
			let t91 = splat(x15);
			let t92 = clt_r(t91, x13);
			if !any(&t92) { break; }
			let t93 = x0 + splat64(1360u64);
			let t94: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(1360u64 as u64 as usize));
			let t95 = t93 + splat64((x15 as u64).wrapping_mul(16u64));
			let t96: [usize; 8] = core::array::from_fn(|j| t94[j].wrapping_add((x15 as u64).wrapping_mul(16u64) as u64 as usize));
			let t97 = t95 + splat64(0u64.wrapping_mul(8u64));
			let t98: [usize; 8] = core::array::from_fn(|j| t96[j].wrapping_add(0u64.wrapping_mul(8u64) as u64 as usize));
			let t99 = ldj_u64(|j| (t98[j] as *const u8) as *const u8);
			let t100 = i26baeda43a1752b9(l, lid0, splat(u32::MAX), t99);
			let t101 = i005315b70f6ef787(l, lid0, splat(u32::MAX), t100);
			let t102 = x0 + splat64(1360u64);
			let t103: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(1360u64 as u64 as usize));
			let t104 = t102 + splat64((x15 as u64).wrapping_mul(16u64));
			let t105: [usize; 8] = core::array::from_fn(|j| t103[j].wrapping_add((x15 as u64).wrapping_mul(16u64) as u64 as usize));
			let t106 = t104 + splat64(1u64.wrapping_mul(8u64));
			let t107: [usize; 8] = core::array::from_fn(|j| t105[j].wrapping_add(1u64.wrapping_mul(8u64) as u64 as usize));
			let t108 = ldj_u64(|j| (t107[j] as *const u8) as *const u8);
			let t109 = i005315b70f6ef787(l, lid0, splat(u32::MAX), t108);
			x14 = x14.wrapping_add(t101.wrapping_add(t109));
			let t110 = x15;
			x15 = x15.wrapping_add(1u32);
		}
		let t111 = ne64(x1, splat64(0u64));
		let t112 = ceq_r(t6, t7);
		let t113 = t111 & t112;
		{
			let t114 = splat(x2);
			let t115 = t114 + x7;
			let t116 = cat_w(lo(x13), Z2);
			x16 = ib916d68bcc2c1c3e(l, lid0, t113, x1, t115, t116);
			x17 = 0u32;
			loop {
				let t117 = splat(x17);
				let t118 = clt_r(t117, x13);
				let t119 = t118 & t113;
				if !any(&t119) { break; }
				let t120 = x0 + splat64(1360u64);
				let t121: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(1360u64 as u64 as usize));
				let t122 = t120 + splat64((x17 as u64).wrapping_mul(16u64));
				let t123: [usize; 8] = core::array::from_fn(|j| t121[j].wrapping_add((x17 as u64).wrapping_mul(16u64) as u64 as usize));
				let t124 = t122 + splat64(0u64.wrapping_mul(8u64));
				let t125: [usize; 8] = core::array::from_fn(|j| t123[j].wrapping_add(0u64.wrapping_mul(8u64) as u64 as usize));
				let t126 = ldj_u64(|j| (t125[j] as *const u8) as *const u8);
				let t127 = i26baeda43a1752b9(l, lid0, t113, t126);
				let t128 = ib916d68bcc2c1c3e(l, lid0, t113, x1, x16, t127);
				let t129 = x0 + splat64(1360u64);
				let t130: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(1360u64 as u64 as usize));
				let t131 = t129 + splat64((x17 as u64).wrapping_mul(16u64));
				let t132: [usize; 8] = core::array::from_fn(|j| t130[j].wrapping_add((x17 as u64).wrapping_mul(16u64) as u64 as usize));
				let t133 = t131 + splat64(1u64.wrapping_mul(8u64));
				let t134: [usize; 8] = core::array::from_fn(|j| t132[j].wrapping_add(1u64.wrapping_mul(8u64) as u64 as usize));
				let t135 = ldj_u64(|j| (t134[j] as *const u8) as *const u8);
				x16 = ib916d68bcc2c1c3e(l, lid0, t113, x1, t128, t135);
				let t136 = x17;
				x17 = x17.wrapping_add(1u32);
			}
		}
		let t137 = splat(x14);
		res = x7 + t137;
		return res;
	}
	let t138 = splat(2u32);
	let t139 = ceq_r(x6, t138);
	if any(&t139) {
		let t140 = x0 + splat64(48u64);
		let t141: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(48u64 as u64 as usize));
		let t142 = ldj_u64(|j| (t141[j] as *const u8) as *const u8);
		x18 = lo(t142);
		x19 = t7;
		x20 = x3;
		let mut t143 = live;
		loop {
			let t144 = bits(&t143);
			if t144.count_ones() <= 2 {
				let mut t145 = t144;
				while t145 != 0 {
					let j = t145.trailing_zeros() as usize;
					t145 &= t145 - 1;
					let t146 = words4(x0);
					let mut x0_j: *const u8 = ((t146[8 + j] as u64) << 32 | t146[j] as u64) as usize as *const u8;
					let t147 = words2(x18);
					let mut x18_j: u32 = t147[j];
					let t148 = words2(x19);
					let mut x19_j: u32 = t148[j];
					let mut x20_j: u32 = x20.wrapping_add(j as u32);
					loop {
						if !(x20_j < x18_j) { break; }
						let mut t149: bool = (x0_j.wrapping_add(18768usize).wrapping_add((x20_j as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() != (-1i64);
						if t149 {
							t149 = (x0_j.wrapping_add(18768usize).wrapping_add((x20_j as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() > 0i64;
						}
						let t150: u32;
						if t149 {
							t150 = 1u32;
						} else {
							t150 = 0u32;
						}
						x19_j = x19_j.wrapping_add(t150);
						x20_j = x20_j.wrapping_add(x4);
					}
					let mut t151 = words2(x19);
					t151[j] = x19_j as u32;
					x19 = regs2(t151);
				}
				break;
			}
			let t152 = iota(x20);
			let t153 = clt_r(t152, x18);
			t143 = t143 & t153;
			if !any(&t143) { break; }
			let t154 = x0 + splat64(18768u64);
			let t155: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(18768u64 as u64 as usize));
			let t156: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(t152[r])));
			let t157: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(t152[r])));
			let t158 = cat_w(t156, t157);
			let t159 = t154 + t158;
			let t160 = t159 + splat64(0u64.wrapping_mul(8u64));
			let t161 = lda_u64(t160, t143);
			let t162 = ne64(t161, splat64((-1i64) as u64));
			let t163 = x0 + splat64(18768u64);
			let t164: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(18768u64 as u64 as usize));
			let t165: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(t152[r])));
			let t166: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(t152[r])));
			let t167 = cat_w(t165, t166);
			let t168 = t163 + t167;
			let t169 = t168 + splat64(1u64.wrapping_mul(8u64));
			let t170 = lda_u64(t169, t143);
			let t171 = lt64s(splat64(0i64 as u64), t170);
			let t172 = t162 & t171;
			let mut t173 = Z2;
			let t174 = t143 & t172;
			let t175 = t143 & !t172;
			{
				let t176 = splat(1u32);
				t173 = bsl_r(t174, t176, t173);
			}
			{
				t173 = bsl_r(t175, t7, t173);
			}
			let t177 = x19 + t173;
			x19 = bsl_r(t143, t177, x19);
			let t178 = t143 & live;
			x20 = x20.wrapping_add(x4);
		}
		let t179 = i095ce40603a4dd25(l, lid0, splat(u32::MAX), x19, x3, x4, arg8);
		x19 = splat(t179);
		let t180 = ne64(x1, splat64(0u64));
		let t181 = ceq_r(t6, t7);
		let t182 = t180 & t181;
		{
			let t183 = splat(x2);
			let t184 = t183 + x7;
			let t185 = cat_w(lo(x19), Z2);
			let t186 = icfbf8716a3017b01(l, lid0, t182, x1, t184, t185);
		}
		let t187 = cat_w(lo(x19), Z2);
		let t188 = iccde66a80b979156(l, lid0, splat(u32::MAX), t187);
		x7 = x7 + t188;
		x21 = 0u32;
		loop {
			let t189 = splat(x21);
			let t190 = clt_r(t189, x18);
			if !any(&t190) { break; }
			x22 = x3.wrapping_add(x21);
			let t191 = iota(x22);
			let t192 = clt_r(t191, x18);
			let t193 = x0 + splat64(18768u64);
			let t194: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(18768u64 as u64 as usize));
			let t195: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(t191[r])));
			let t196: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(t191[r])));
			let t197 = cat_w(t195, t196);
			let t198 = t193 + t197;
			let t199 = t198 + splat64(0u64.wrapping_mul(8u64));
			let t200 = lda_u64(t199, splat(u32::MAX));
			let t201 = ne64(t200, splat64((-1i64) as u64));
			let t202 = t192 & t201;
			let t203 = x0 + splat64(18768u64);
			let t204: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(18768u64 as u64 as usize));
			let t205: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(t191[r])));
			let t206: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(t191[r])));
			let t207 = cat_w(t205, t206);
			let t208 = t203 + t207;
			let t209 = t208 + splat64(1u64.wrapping_mul(8u64));
			let t210 = lda_u64(t209, splat(u32::MAX));
			let t211 = lt64s(splat64(0i64 as u64), t210);
			x23 = t202 & t211;
			let mut t212 = Z2;
			let t213 = !x23;
			if any(&x23) {
				let t214 = x0 + splat64(18768u64);
				let t215: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(18768u64 as u64 as usize));
				let t216: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(t191[r])));
				let t217: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(t191[r])));
				let t218 = cat_w(t216, t217);
				let t219 = t214 + t218;
				let t220 = t219 + splat64(0u64.wrapping_mul(8u64));
				let t221 = lda_u64(t220, x23);
				let t222 = iccde66a80b979156(l, lid0, x23, t221);
				let t223 = x0 + splat64(18768u64);
				let t224: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(18768u64 as u64 as usize));
				let t225: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(t191[r])));
				let t226: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(t191[r])));
				let t227 = cat_w(t225, t226);
				let t228 = t223 + t227;
				let t229 = t228 + splat64(1u64.wrapping_mul(8u64));
				let t230 = lda_u64(t229, x23);
				let t231 = iccde66a80b979156(l, lid0, x23, t230);
				let t232 = t222 + t231;
				t212 = bsl_r(x23, t232, t212);
			}
			{
				t212 = bsl_r(t213, t7, t212);
			}
			let t233 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), t212, x3, x4, arg8);
			let t234 = iota(0u32);
			x24_0 = ld_u32((t233.as_ptr() as *const u8) as *const u8, t234, 8);
			x24_4 = ld_u32((t233.as_ptr() as *const u8).wrapping_add(4) as *const u8, t234, 8);
			let t235 = ne64(x1, splat64(0u64));
			let t236 = t235 & x23;
			{
				let t237 = splat(x2);
				let t238 = t237 + x7;
				let t239 = t238 + x24_0;
				let t240 = x0 + splat64(18768u64);
				let t241: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(18768u64 as u64 as usize));
				let t242: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(t191[r])));
				let t243: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(t191[r])));
				let t244 = cat_w(t242, t243);
				let t245 = t240 + t244;
				let t246 = t245 + splat64(0u64.wrapping_mul(8u64));
				let t247 = lda_u64(t246, t236);
				let t248 = icfbf8716a3017b01(l, lid0, t236, x1, t239, t247);
				let t249 = x0 + splat64(18768u64);
				let t250: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(18768u64 as u64 as usize));
				let t251: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(t191[r])));
				let t252: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(t191[r])));
				let t253 = cat_w(t251, t252);
				let t254 = t249 + t253;
				let t255 = t254 + splat64(1u64.wrapping_mul(8u64));
				let t256 = lda_u64(t255, t236);
				let t257 = icfbf8716a3017b01(l, lid0, t236, x1, t248, t256);
			}
			x7 = x7 + x24_4;
			x21 = x21.wrapping_add(x4);
		}
		res = x7;
		return res;
	}
	let t258 = splat(1u32);
	x25 = ceq_r(x6, t258);
	let mut t259 = Z4;
	let t260 = !x25;
	{
		let t261 = x0 + splat64(2384u64);
		let t262: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(2384u64 as u64 as usize));
		t259 = bsl_w(x25, t261, t259);
	}
	{
		let t263 = x0 + splat64(51536u64);
		let t264: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(51536u64 as u64 as usize));
		t259 = bsl_w(t260, t263, t259);
	}
	x26 = t259;
	let t265 = addrs_w(x26, splat(u32::MAX));
	let mut t266 = Z2;
	let t267 = !x25;
	{
		let t268 = splat(4096u32);
		t266 = bsl_r(x25, t268, t266);
	}
	{
		let t269 = splat(8192u32);
		t266 = bsl_r(t267, t269, t266);
	}
	x27 = t266;
	x28 = t7;
	x29 = x3;
	let mut t270 = live;
	loop {
		let t271 = bits(&t270);
		if t271.count_ones() <= 2 {
			let mut t272 = t271;
			while t272 != 0 {
				let j = t272.trailing_zeros() as usize;
				t272 &= t272 - 1;
				let t273 = words4(x26);
				let mut x26_j: *const u8 = ((t273[8 + j] as u64) << 32 | t273[j] as u64) as usize as *const u8;
				let t274 = words2(x27);
				let mut x27_j: u32 = t274[j];
				let t275 = words2(x28);
				let mut x28_j: u32 = t275[j];
				let mut x29_j: u32 = x29.wrapping_add(j as u32);
				loop {
					if !(x29_j < x27_j) { break; }
					let t276: u32;
					if (((x26_j.wrapping_add((((x29_j) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) {
						t276 = 1u32;
					} else {
						t276 = 0u32;
					}
					x28_j = x28_j.wrapping_add(t276);
					x29_j = x29_j.wrapping_add(x4);
				}
				let mut t277 = words2(x28);
				t277[j] = x28_j as u32;
				x28 = regs2(t277);
			}
			break;
		}
		let t278 = iota(x29);
		let t279 = clt_r(t278, x27);
		t270 = t270 & t279;
		if !any(&t270) { break; }
		let t280: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t278[r])));
		let t281: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t278[r])));
		let t282 = cat_w(t280, t281);
		let t283 = x26 + t282;
		let t284 = lda_u32(t283, t270);
		let t285 = cne_r(t284, t7);
		let mut t286 = Z2;
		let t287 = t270 & t285;
		let t288 = t270 & !t285;
		{
			t286 = bsl_r(t287, t258, t286);
		}
		{
			t286 = bsl_r(t288, t7, t286);
		}
		let t289 = x28 + t286;
		x28 = bsl_r(t270, t289, x28);
		let t290 = t270 & live;
		x29 = x29.wrapping_add(x4);
	}
	let t291 = i095ce40603a4dd25(l, lid0, splat(u32::MAX), x28, x3, x4, arg8);
	x28 = splat(t291);
	let t292 = ne64(x1, splat64(0u64));
	let t293 = ceq_r(t6, t7);
	let t294 = t292 & t293;
	{
		let t295 = splat(x2);
		let t296 = t295 + x7;
		let t297 = cat_w(lo(x28), Z2);
		x30 = icfbf8716a3017b01(l, lid0, t294, x1, t296, t297);
		let t298 = x25 & t294;
		if any(&t298) {
			let t299 = x0 + splat64(24u64);
			let t300: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(24u64 as u64 as usize));
			let t301 = ldj_u64(|j| (t300[j] as *const u8) as *const u8);
			let t302 = i26baeda43a1752b9(l, lid0, t294, t301);
			let t303 = ib916d68bcc2c1c3e(l, lid0, t294, x1, x30, t302);
		}
	}
	let t304 = cat_w(lo(x28), Z2);
	let t305 = iccde66a80b979156(l, lid0, splat(u32::MAX), t304);
	let mut t306 = Z2;
	let t307 = !x25;
	if any(&x25) {
		let t308 = x0 + splat64(24u64);
		let t309: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(24u64 as u64 as usize));
		let t310 = ldj_u64(|j| (t309[j] as *const u8) as *const u8);
		let t311 = i26baeda43a1752b9(l, lid0, x25, t310);
		let t312: R<2>;
		let t313 = bits(&x25);
		if t313.count_ones() <= 2 {
			let t314 = words4(t311);
			let mut t315 = [0u32; 8];
			let mut t316 = t313;
			while t316 != 0 {
				let j = t316.trailing_zeros() as usize;
				t316 &= t316 - 1;
				let t317 = splat64((t314[8 + j] as u64) << 32 | t314[j] as u64);
				let t318 = i005315b70f6ef787(l, lid0, splat(u32::MAX), t317);
				t315[j] = t318;
			}
			t312 = regs2(t315);
		} else {
			let t319 = i005315b70f6ef787(l, lid0, x25, t311);
			t312 = splat(t319);
		}
		t306 = bsl_r(x25, t312, t306);
	}
	{
		t306 = bsl_r(t307, t7, t306);
	}
	let t320 = t305 + t306;
	x7 = x7 + t320;
	res = ib6b8fd2be85f6190(l, lid0, x26, x27, x1, x2, x7, x3, x4, arg8);
	return res;
}

/// `consolidate_ranges_items_n`.
pub(super) unsafe fn i2d2d154be851b2e7(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<2> {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i8054ef426f3d5374(l, lid0, live, arg0, x1, x2, 1i32 != 0);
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
		let t17 = splat(8u32);
		let t18 = t16 + t17;
		let t19 = i57cae44a7d4446b8(l, lid0, t14, t0.as_ptr() as *const u8, 0u32);
		let t20 = ix_on(t14, t4);
		let t21 = ld_u32((t19.as_ptr() as *const u8) as *const u8, t20, 184);
		let t22 = i85c279888c4e1613(l, lid0, t14, t7.as_ptr() as *const u8, 0u32);
		let t23 = t21 * t22;
		let t24: R<2>;
		let t25 = bits(&t14);
		if t25.count_ones() <= 2 {
			let t26 = words2(t18);
			let t27 = words2(t23);
			let mut t28 = [0u32; 8];
			let mut t29 = t25;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = splat(t26[j]);
				let t31 = splat(t27[j]);
				let t32 = i82ac3939e193989a(l, lid0, splat(u32::MAX), t30, t31);
				t28[j] = vgetq_lane_u32::<0>(t32[0]);
			}
			t24 = regs2(t28);
		} else {
			t24 = i82ac3939e193989a(l, lid0, t14, t18, t23);
		}
		t12 = bsl_r(t14, t24, t12);
	}
	res = t12;
	return res;
}

/// `consolidate_pscan_items_n`.
pub(super) unsafe fn i2df4afed10f533e9(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<2> {
	let mut x7: u32 = 0;
	let mut x6_36 = Z2;
	let mut x8 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i8054ef426f3d5374(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x6_36 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36) as *const u8, t2, 40);
	let t3 = splat64(arg0 as usize as u64);
	let t4 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = i85bc70d2d1fc67db(l, lid0, live, t3, t4);
	let t6 = ie013b1464237841f(l, lid0, live, t5, x6_36);
	let t7 = splat64(arg0 as usize as u64);
	let t8 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i85bc70d2d1fc67db(l, lid0, live, t7, t8);
	let t9 = addrs_w(x8, live);
	let t10 = ie237a1a96c1a4737(l, lid0, live, t6.as_ptr() as *const u8, 0u32);
	let mut t11 = Z2;
	let t12 = live & t10;
	let t13 = live & !t10;
	{
		let t14 = Z2;
		t11 = bsl_r(t12, t14, t11);
	}
	{
		let t15 = splat(1u32);
		t11 = bsl_r(t13, t15, t11);
	}
	res = t11;
	return res;
}

/// `killed_above`.
pub(super) unsafe fn i2e0709598e984e50(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<4>, x3: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x4);
		let t2 = clt_r(t1, x1);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = i0779306d93dc6b0e(l, lid0, t0, x0b.wrapping_add((x4 as u64).wrapping_mul(64u64) as usize), x0i, x2, x3);
		let t4 = t0 & t3;
		{
			let t5 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t4, t5, res);
			live = live & !t4;
		}
		let t6 = t0 & live;
		let t7 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t8 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t8, res);
		live = live & !live;
	}
	res
}

/// `delta_work`.
pub(super) unsafe fn i2f5f39f1efc582e8(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<4> {
	let [mut x1, mut x2] = [Z4; 2];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = addrs_w(x0, live);
	x1 = ldj_u64(|j| (t0[j] as *const u8) as *const u8);
	let t1 = x0 + splat64(8u64);
	let t2: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(8u64 as u64 as usize));
	let t3 = x1 - splat64(1u64);
	let t4 = t3 * splat64(32u64);
	x2 = t1 + t4;
	let t5 = addrs_w(x2, live);
	let t6 = ne64(x1, splat64(0u64));
	let t7 = ldj_u32(|j| (t5[j] as *const u8) as *const u8);
	let t8 = splat(4294967295u32);
	let t9 = ceq_r(t7, t8);
	let t10 = t6 & t9;
	let mut t11 = Z4;
	let t12 = live & t10;
	let t13 = live & !t10;
	{
		let t14 = x2 + splat64(16u64);
		let t15: [usize; 8] = core::array::from_fn(|j| t5[j].wrapping_add(16u64 as u64 as usize));
		let t16 = ldj_u64(|j| (t15[j] as *const u8) as *const u8);
		let t17 = t16 + splat64(320u64);
		t11 = bsl_w(t12, t17, t11);
	}
	{
		let t18 = splat64(0u64);
		t11 = bsl_w(t13, t18, t11);
	}
	res = t11;
	return res;
}

/// `phase_pstarts`.
pub(super) unsafe fn i312b641da760580a(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = Z2;
	let t1 = ceq_r(x2, t0);
	let t2 = live & !t1;
	let mut t3: R<2> = t1;
	if any(&t2) {
		let t4 = ifd04a1058f1d8cea(l, lid0, t2, x0b, x0i, x1b, x1i, x2);
		let t5 = splat(1u32);
		let t6 = x2 - t5;
		let t7 = ifd04a1058f1d8cea(l, lid0, t2, x0b, x0i, x1b, x1i, t6);
		let t8 = ne64(t4, t7);
		t3 = bsl_r(t2, t8, t3);
	}
	let mut t9 = Z2;
	let t10 = live & t3;
	let t11 = live & !t3;
	{
		let t12 = splat(1u32);
		t9 = bsl_r(t10, t12, t9);
	}
	{
		t9 = bsl_r(t11, t0, t9);
	}
	let t13 = iota(x1i);
	let t14 = ix_on(live, t13);
	let t15 = ld_u64(x1b as *const u8, t14, 64);
	let t16 = ix_on(live, t13);
	let t17 = ld_u32(x1b.wrapping_add(52u64 as usize) as *const u8, t16, 64);
	let t18 = splat(4u32);
	let t19 = t18 * x2;
	let t20 = t17 + t19;
	let t21: R<2> = lo(t20);
	let t22 = t15 + cat_w(t21, Z2);
	sta_u32(t22, live, t9);
}

/// `sk_clear_form`.
pub(super) unsafe fn i31aa27c69e576bf8(l: &Launch, lid0: u32, x0: R<4>, x1: R<4>, x2: R<2>, x3: R<2>, x4: u32, x5: u32) {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x6 = Z2;
	let mut live = splat(u32::MAX);
	let t0 = x3 - x2;
	let t1 = splat(2u32);
	let t2 = cge_r(t0, t1);
	let mut t3 = Z2;
	let t4 = !t2;
	{
		let t5 = splat(1u32);
		let t6 = x2 + t5;
		let t7: R<2> = lo(t6);
		let t8 = x1 + cat_w(t7, Z2);
		let t9 = lda_u8(t8, t2);
		t3 = bsl_r(t2, t9, t3);
	}
	{
		let t10 = splat(4294967295u32);
		t3 = bsl_r(t4, t10, t3);
	}
	x6 = t3;
	let t11 = splat(1u32);
	let t12 = ceq_r(x6, t11);
	if any(&t12) {
		x7 = x4;
		loop {
			let t13 = iota(x7);
			let t14 = splat(4096u32);
			let t15 = clt_r(t13, t14);
			if !all(&t15) { break; }
			let t16 = x0 + splat64(2384u64);
			let t17: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t13[r])));
			let t18: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t13[r])));
			let t19 = cat_w(t17, t18);
			let t20 = t16 + t19;
			let t21 = Z2;
			staf_u32(t20, t21);
			x7 = x7.wrapping_add(x5);
		}
		let mut t22 = live;
		loop {
			let t23 = iota(x7);
			let t24 = splat(4096u32);
			let t25 = clt_r(t23, t24);
			t22 = t22 & t25;
			if !any(&t22) { break; }
			let t26 = x0 + splat64(2384u64);
			let t27: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t23[r])));
			let t28: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t23[r])));
			let t29 = cat_w(t27, t28);
			let t30 = t26 + t29;
			let t31 = Z2;
			sta_u32(t30, t22, t31);
			let t32 = t22 & live;
			x7 = x7.wrapping_add(x5);
		}
	}
	let t33 = splat(3u32);
	let t34 = ceq_r(x6, t33);
	if any(&t34) {
		x8 = x4;
		loop {
			let t35 = iota(x8);
			let t36 = splat(8192u32);
			let t37 = clt_r(t35, t36);
			if !all(&t37) { break; }
			let t38 = x0 + splat64(51536u64);
			let t39: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t35[r])));
			let t40: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t35[r])));
			let t41 = cat_w(t39, t40);
			let t42 = t38 + t41;
			let t43 = Z2;
			staf_u32(t42, t43);
			x8 = x8.wrapping_add(x5);
		}
		let mut t44 = live;
		loop {
			let t45 = iota(x8);
			let t46 = splat(8192u32);
			let t47 = clt_r(t45, t46);
			t44 = t44 & t47;
			if !any(&t44) { break; }
			let t48 = x0 + splat64(51536u64);
			let t49: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t45[r])));
			let t50: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t45[r])));
			let t51 = cat_w(t49, t50);
			let t52 = t48 + t51;
			let t53 = Z2;
			sta_u32(t52, t44, t53);
			let t54 = t44 & live;
			x8 = x8.wrapping_add(x5);
		}
	}
}

/// `desc_row`.
pub(super) unsafe fn i31b4fd6c92cb5acf(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
	let [mut x2, mut x3, mut x4, mut x5, mut x6] = [Z4; 5];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = addrs_w(x0, live);
	x2 = ldj_u64(|j| (t0[j] as *const u8) as *const u8);
	let t1 = x0 + splat64(8u64);
	let t2: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(8u64 as u64 as usize));
	x3 = t1;
	let t3 = addrs_w(x3, live);
	let t4 = splat64(0u64);
	x4 = t4;
	x5 = x2;
	let mut t5 = live;
	loop {
		let t6 = bits(&t5);
		if t6.count_ones() <= 2 {
			let mut t7 = t6;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = words2(x1);
				let mut x1_j: u32 = t8[j];
				let t9 = words4(x3);
				let mut x3_j: *const u8 = ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8;
				let t10 = words4(x4);
				let mut x4_j: u64 = (t10[8 + j] as u64) << 32 | t10[j] as u64;
				let t11 = words4(x5);
				let mut x5_j: u64 = (t11[8 + j] as u64) << 32 | t11[j] as u64;
				let t12 = words4(x6);
				let mut x6_j: u64 = (t12[8 + j] as u64) << 32 | t12[j] as u64;
				loop {
					if !(x4_j < x5_j) { break; }
					x6_j = x4_j.wrapping_add(x5_j).checked_div(2u64).unwrap_or(0);
					if (((x3_j.wrapping_add((x6_j).wrapping_mul(32u64) as usize) as *const u32).read_unaligned()) < (x1_j)) {
						x4_j = x6_j.wrapping_add(1u64);
					} else {
						x5_j = x6_j;
					}
				}
				let mut t13 = words4(x4);
				t13[j] = x4_j as u32;
				t13[8 + j] = (x4_j as u64 >> 32) as u32;
				x4 = regs4(t13);
				let mut t14 = words4(x5);
				t14[j] = x5_j as u32;
				t14[8 + j] = (x5_j as u64 >> 32) as u32;
				x5 = regs4(t14);
				let mut t15 = words4(x6);
				t15[j] = x6_j as u32;
				t15[8 + j] = (x6_j as u64 >> 32) as u32;
				x6 = regs4(t15);
			}
			break;
		}
		let t16 = lt64(x4, x5);
		t5 = t5 & t16;
		if !any(&t5) { break; }
		let t17 = x4 + x5;
		let t18 = splat(2u32);
		let (mut t19xl, mut t19xh, mut t19yl, mut t19yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
		vst1q_u32(t19xl.as_mut_ptr().add(0), t17[0]); vst1q_u32(t19xh.as_mut_ptr().add(0), t17[2]); vst1q_u32(t19yl.as_mut_ptr().add(0), t18[0]); vst1q_u32(t19yh.as_mut_ptr().add(0), Z);
		vst1q_u32(t19xl.as_mut_ptr().add(4), t17[1]); vst1q_u32(t19xh.as_mut_ptr().add(4), t17[3]); vst1q_u32(t19yl.as_mut_ptr().add(4), t18[1]); vst1q_u32(t19yh.as_mut_ptr().add(4), Z);
		for j in 0..8 { let q = (((t19xh[j] as u64) << 32 | t19xl[j] as u64) as u64).checked_div(((t19yh[j] as u64) << 32 | t19yl[j] as u64) as u64).unwrap_or(0) as u64; t19xl[j] = q as u32; t19xh[j] = (q >> 32) as u32; }
		let t20: R<2> = R([vld1q_u32(t19xl.as_ptr().add(0)), vld1q_u32(t19xl.as_ptr().add(4))]);
		let t21: R<2> = R([vld1q_u32(t19xh.as_ptr().add(0)), vld1q_u32(t19xh.as_ptr().add(4))]);
		x6 = cat_w(t20, t21);
		let t22 = x6 * splat64(32u64);
		let t23 = x3 + t22;
		let t24 = lda_u32(t23, t5);
		let t25 = clt_r(t24, x1);
		let t26 = t5 & t25;
		{
			let t27 = x6 + splat64(1u64);
			x4 = bsl_w(t26, t27, x4);
		}
		let t28 = t5 & !t25;
		{
			x5 = bsl_w(t28, x6, x5);
		}
	}
	let t29 = lt64(x4, x2);
	let t30 = x4 * splat64(32u64);
	let t31 = x3 + t30;
	let t32 = lda_u32(t31, live);
	let t33 = ceq_r(t32, x1);
	let t34 = t29 & t33;
	let mut t35 = Z4;
	let t36 = live & t34;
	let t37 = live & !t34;
	{
		let t38 = x4 * splat64(32u64);
		let t39 = x3 + t38;
		t35 = bsl_w(t36, t39, t35);
	}
	{
		t35 = bsl_w(t37, t4, t35);
	}
	res = t35;
	return res;
}

/// `room_add`.
pub(super) unsafe fn i31c64a59fa431ff6(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: &mut [R<4>; 8]) {
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [Z2; 2];
	let mut live = k;
	if !any(&live) { return; }
	x3 = i55896eff62852ab4(l, lid0, live, x0, x1);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x3, t0);
	let t2 = live & t1;
	{
		live = live & !t2;
	}
	if any(&live) {
		x4 = 0u32;
		let t3 = splat(24u32);
		let t4 = x3 + t3;
		let t5: R<2> = lo(t4);
		let t6 = x0 + cat_w(t5, Z2);
		x5 = lda_u32(t6, live);
		let mut t7 = live;
		loop {
			let t8 = splat(x4);
			let t9 = clt_r(t8, x5);
			let t10 = splat(if x4 < 8u32 { u32::MAX } else { 0 });
			let t11 = t9 & t10;
			t7 = t7 & t11;
			if !any(&t7) { break; }
			let t12 = (x4 as u64).wrapping_mul(8u64) as usize / 8;
			let t13 = splat(32u32);
			let t14 = x3 + t13;
			let t15 = splat(4u32.wrapping_mul(x4));
			let t16 = t14 + t15;
			let t17: R<2> = lo(t16);
			let t18 = x0 + cat_w(t17, Z2);
			let t19 = lda_u32(t18, t7);
			let t20: R<2> = lo(t19);
			let t21 = (*x2)[t12] + cat_w(t20, Z2);
			(*x2)[t12] = bsl_w(t7, t21, (*x2)[t12]);
			let t22 = t7 & live;
			let t23 = x4;
			x4 = x4.wrapping_add(1u32);
		}
	}
}

/// `ord_place`.
pub(super) unsafe fn i3236801e44d2128e(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2: R<2>, x3: R<2>, x4: R<2>, x5: R<2>) -> R<2> {
	let [mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15] = [Z2; 10];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(16u32);
	x6 = x4 * t0;
	let mut t1x = [0u32; 8];
	let mut t1y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t1x.as_mut_ptr().add(4 * r), x5[r]); vst1q_u32(t1y.as_mut_ptr().add(4 * r), x6[r]); }
	for j in 0..8 { t1x[j] = (t1x[j] as u32).checked_div(t1y[j] as u32).unwrap_or(0) as u32; }
	let t2: R<2> = R([vld1q_u32(t1x.as_ptr().add(0)), vld1q_u32(t1x.as_ptr().add(4))]);
	x7 = t2 * x6;
	let mut t3x = [0u32; 8];
	let mut t3y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t3x.as_mut_ptr().add(4 * r), x5[r]); vst1q_u32(t3y.as_mut_ptr().add(4 * r), x4[r]); }
	for j in 0..8 { t3x[j] = (t3x[j] as u32).checked_div(t3y[j] as u32).unwrap_or(0) as u32; }
	let t4: R<2> = R([vld1q_u32(t3x.as_ptr().add(0)), vld1q_u32(t3x.as_ptr().add(4))]);
	x8 = t4 * x4;
	let t5 = splat(4u32);
	let t6 = t5 * x5;
	let t7 = x2 + t6;
	let t8: R<2> = lo(t7);
	let t9 = x1 + cat_w(t8, Z2);
	x9 = lda_u32(t9, live);
	let t10 = x5 - x8;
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
				let t32 = t5 * x15;
				let t33 = x2 + t32;
				let t34: R<2> = lo(t33);
				let t35 = x1 + cat_w(t34, Z2);
				let t36 = lda_u32(t35, t29);
				let t37 = i92e280b6b16b5ea6(l, lid0, t29, x0b, x0i, t36, x9);
				let t38 = t29 & t37;
				{
					let t39 = splat(1u32);
					let t40 = x15 + t39;
					x13 = bsl_r(t38, t40, x13);
				}
				let t41 = t29 & !t37;
				{
					x14 = bsl_r(t41, x15, x14);
				}
			}
			let t42 = x13 - x12;
			let t43 = x10 + t42;
			x10 = bsl_r(t22, t43, x10);
		}
		let t44 = t17 & live;
		let t45 = x12 + x4;
		x12 = bsl_r(t44, t45, x12);
	}
	res = x10;
	return res;
}

/// `own_live`.
pub(super) unsafe fn i328410b84a940a3b(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<4>, x4: R<2>) -> R<2> {
	let mut x7: u32 = 0;
	let mut x6 = Z2;
	let mut x5 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x5 = i5975a9053e513e35(l, lid0, live, x3, x4);
	x6 = x1;
	let mut t0 = live;
	loop {
		let t1 = cne_r(x6, x2);
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let t2 = i4f33b62979af996e(l, lid0, t0, x0, x6);
		let t3 = i3368c4cdef4b3e4f(l, lid0, t0, t2.as_ptr() as *const u8, 0u32, x5, x4);
		let t4 = t0 & t3;
		{
			let t5 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t4, t5, res);
			live = live & !t4;
		}
		let t6 = t0 & live;
		if any(&t6) {
			let t7 = iota(0u32);
			let t8 = ix_on(t6, t7);
			x6 = ld_u32((t2.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t8, 64);
		}
		let t9 = t0 & live;
		t0 = t0 & live;
	}
	if any(&live) {
		let t10 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t10, res);
		live = live & !live;
	}
	res
}

/// `layer_kills`.
pub(super) unsafe fn i3368c4cdef4b3e4f(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2: R<2>) -> R<2> {
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z2; 6];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i89904d1d2b8365c3(l, lid0, live, x0b, x0i, x1);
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
		let t6 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t5, 64);
		let t7 = ied1a1717c6a5b3c8(l, lid0, live, t6);
		let t8 = ix_on(live, t4);
		let t9 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t8, 64);
		let t10 = splat(5u32);
		let t11 = i10bbd5460fca6469(l, lid0, live, t9, x3, t10);
		let t12: R<2> = lo(t11);
		x4 = t7 + t12;
		let t13 = ix_on(live, t4);
		let t14 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t13, 64);
		let t15 = splat(3u32);
		let t16 = i10bbd5460fca6469(l, lid0, live, t14, x3, t15);
		x5 = lo(t16);
		x6 = x4;
		x7 = x4 + x5;
		let mut t17 = live;
		loop {
			let t18 = clt_r(x6, x7);
			t17 = t17 & t18;
			if !any(&t17) { break; }
			let t19 = x6 + x7;
			x8 = R(core::array::from_fn(|r| vshlq_u32(t19[r], vdupq_n_s32(-1))));
			let t20 = ix_on(t17, t4);
			let t21 = ld_u64(x0b.wrapping_add(56u64 as usize) as *const u8, t20, 64);
			i44c231b308580042(l, lid0, t17, t21, 1u32);
			let t22 = ix_on(t17, t4);
			let t23 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t22, 64);
			let t24 = splat(1u32);
			let t25 = i10bbd5460fca6469(l, lid0, t17, t23, x8, t24);
			let t26: R<2> = lo(t25);
			let t27 = clt_r(t26, x2);
			let t28 = t17 & t27;
			{
				let t29 = x8 + t24;
				x6 = bsl_r(t28, t29, x6);
			}
			let t30 = t17 & !t27;
			{
				x7 = bsl_r(t30, x8, x7);
			}
		}
		let t31 = x4 + x5;
		let t32 = clt_r(x6, t31);
		let t33 = live & t32;
		let mut t34: R<2> = t32;
		if any(&t33) {
			let t35 = ix_on(t33, t4);
			let t36 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t35, 64);
			let t37 = splat(1u32);
			let t38 = i10bbd5460fca6469(l, lid0, t33, t36, x6, t37);
			let t39: R<2> = lo(t38);
			let t40 = ceq_r(t39, x2);
			t34 = bsl_r(t33, t40, t34);
		}
		res = bsl_r(live, t34, res);
		live = live & !live;
	}
	res
}

/// `ukl_tg_barrier_device`.
#[inline]
pub(super) unsafe fn i33c4e8cd5e2c45f5(l: &Launch, lid0: u32, k: R<2>) {
	let mut live = k;
	if !any(&live) { return; }
}

/// `bi_kept`.
pub(super) unsafe fn i33c94cd02b6a4acc(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: R<2>) -> R<2> {
    let a0: u32 = (x1 as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat(a0);
	let t2 = i52a5823dee90f578(l, lid0, live, t0, t1, x2);
	let t3 = live & t2;
	let mut t4: R<2> = t2;
	if any(&t3) {
		let t5 = splat64(arg0 as usize as u64);
		let t6 = splat(a1);
		let t7 = i52a5823dee90f578(l, lid0, t3, t5, t6, x2);
		t4 = bsl_r(t3, t7, t4);
	}
	res = t4;
	return res;
}

/// `ix_rank`.
pub(super) unsafe fn i33dfc7045590d841(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<2> {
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
			let t13 = i3d1ca75bca57540d(l, lid0, t11, x0b, x0i, x6, x2);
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

/// `ukl_atomic_add_at`.
#[inline]
pub(super) unsafe fn i340994e394c209c9(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i810dc434f69899c9(l, lid0, live, x0, x1);
	let t1 = splat(x2);
	res = i1e5b5188ef48fa5e(l, lid0, live, t0, t1);
	return res;
}

/// `ukl_mask64`.
#[inline]
pub(super) unsafe fn i344bf3fe82f86c8c(l: &Launch, lid0: u32, k: R<2>, x0: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	let t0: u64;
	if ((x0) >= (64u32)) {
		t0 = !0u64;
	} else {
		t0 = 1u64.wrapping_shl((x0 as u64) as u32).wrapping_sub(1u64);
	}
	res = t0;
	return res;
}

/// `clif_f16_width`.
#[inline]
pub(super) unsafe fn i34c2528f203ceb3f(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = ifae9b95e5cbf8944(l, lid0, live, x0, &mut (*x1), 16u32);
	let t1: R<2> = R(core::array::from_fn(|r| vshlq_u32(t0[r], vnegq_s32(vdupq_n_s32((4u32.wrapping_mul(x2) & 31) as i32)))));
	let t2 = splat(15u32);
	res = t1 & t2;
	return res;
}

/// `docs_seal`.
pub(super) unsafe fn i3500d2cc56df605c(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(64u32);
	let t1 = t0 * x1;
	let t2 = splat(32u32);
	let t3 = t2 + t1;
	let t4 = x0 + splat64(320u64);
	let t5 = cat_w(lo(t3), Z2);
	sta_u64(t4, live, t5);
	let t6 = x0 + splat64(328u64);
	let t7 = cat_w(lo(x1), Z2);
	sta_u64(t6, live, t7);
}

/// `room_of_room_of_inner`.
pub(super) unsafe fn i350fa5400817ea38(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x19: [R<4>; 8] = [Z4; 8];
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x21: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let [mut x11, mut x13, mut x22, mut x23] = [Z2; 4];
	let [mut x15, mut x16, mut x17, mut x18, mut x20, mut x27] = [Z4; 6];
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
	let t17 = splat((arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x15 = ia3e80698c8502d14(l, lid0, splat(u32::MAX), t16, t17);
	let t18 = addrs_w(x15, splat(u32::MAX));
	let t19 = splat64(arg0 as usize as u64);
	let t20 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x16 = ia3e80698c8502d14(l, lid0, splat(u32::MAX), t19, t20);
	let t21 = addrs_w(x16, splat(u32::MAX));
	let t22 = splat64(arg0 as usize as u64);
	let t23 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = ia3e80698c8502d14(l, lid0, splat(u32::MAX), t22, t23);
	let t24 = addrs_w(x17, splat(u32::MAX));
	let t25 = splat64(arg0 as usize as u64);
	let t26 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = ia3e80698c8502d14(l, lid0, splat(u32::MAX), t25, t26);
	let t27 = addrs_w(x18, splat(u32::MAX));
	let t28 = splat64(0u64);
	x20 = t28;
	x21 = 0u32;
	loop {
		if !(x21 < 8u32) { break; }
		let t29 = (x21 as u64).wrapping_mul(8u64) as usize / 8;
		x19[t29] = t28;
		let t30 = x21;
		x21 = x21.wrapping_add(1u32);
	}
	x22 = i38bc0e7bb907f6f2(l, lid0, splat(u32::MAX), x16);
	x23 = i42e747b7a081e899(l, lid0, splat(u32::MAX), x17);
	x24 = x9;
	let mut t31 = live;
	loop {
		let t32 = iota(x24);
		let t33 = clt_r(t32, x22);
		t31 = t31 & t33;
		if !any(&t31) { break; }
		let t34 = i5746d1522e15dae0(l, lid0, t31, x16, t32);
		let t35: R<2> = lo(t34);
		i31c64a59fa431ff6(l, lid0, t31, x15, t35, &mut x19);
		let t36 = t31 & live;
		x24 = x24.wrapping_add(x10);
	}
	x25 = x9;
	let mut t37 = live;
	loop {
		let t38 = iota(x25);
		let t39 = clt_r(t38, x23);
		t37 = t37 & t39;
		if !any(&t37) { break; }
		let t40 = i9523f051a5e320bb(l, lid0, t37, arg0, x17, t38);
		let t41: R<2> = lo(t40);
		let t42 = x20 + cat_w(t41, Z2);
		x20 = bsl_w(t37, t42, x20);
		let t43 = t37 & live;
		x25 = x25.wrapping_add(x10);
	}
	x20 = i0dea0a9cf780e39b(l, lid0, 0u32, x20, x9, x10, arg8);
	x26 = 0u32;
	loop {
		if !(x26 < 8u32) { break; }
		let t44 = (x26 as u64).wrapping_mul(8u64) as usize / 8;
		x27 = i0dea0a9cf780e39b(l, lid0, 0u32, x19[t44], x9, x10, arg8);
		if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
		} else {
			let t45 = iota(x9);
			let t46 = ceq_r(t45, t0);
			let t47 = live & t46;
			{
				let t48 = x27 + x20;
				let t49 = x18 + splat64(320u32.wrapping_add(8u32.wrapping_mul(x26)) as u64);
				let t50: [usize; 8] = core::array::from_fn(|j| t27[j].wrapping_add((320u32.wrapping_add(8u32.wrapping_mul(x26)) as u64) as u64 as usize));
				sta_u64(t49, t47, t48);
			}
		}
		let t51 = x26;
		x26 = x26.wrapping_add(1u32);
	}
}

/// `rr_sym_at`.
pub(super) unsafe fn i353a211a8494d5a8(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(16u64);
	let t1 = lda_u64(t0, live);
	let t2 = t1 + splat64(344u64);
	let t3 = lda_u32(t2, live);
	let t4 = x0 + splat64(16u64);
	let t5 = lda_u64(t4, live);
	let t6 = t5 + splat64(348u64);
	let t7 = lda_u32(t6, live);
	let t8 = t3 + t7;
	let t9 = splat(7u32);
	let t10 = t8 + t9;
	let t11 = splat(!7u32);
	let t12 = t10 & t11;
	let t13 = splat(488u32);
	let t14 = t13 + t12;
	let t15 = splat(8u32);
	let t16 = t15 * x1;
	let t17 = t14 + t16;
	res = cat_w(lo(t17), Z2);
	return res;
}

/// `kept_of`.
pub(super) unsafe fn i35400744137682c7(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: R<4>, x5: R<2>, x6: *const u8, x7: R<2>, x8: R<4>, x9: R<2>, x10: u32) -> R<2> {
    let a0: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x14: u32 = 0;
	let [mut x12, mut x13] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i29449ef87ecca910(l, lid0, live, arg0, a0, x2, x4);
	x12 = Z2;
	let t1 = iota(0u32);
	let t2: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(112))));
	let t3: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(112))));
	let t4 = cat_w(lo(t2), lo(t3));
	let t5 = splat64((t0.as_ptr() as *const u8) as usize as u64) + t4;
	let t6 = cat_w(lo(t5), hi(t5));
	x13 = i0e83d87207e7c1ea(l, lid0, live, t6);
	let mut t7 = live;
	loop {
		let t8 = splat(4294967295u32);
		let t9 = cne_r(x13, t8);
		t7 = t7 & t9;
		if !any(&t7) { break; }
		let mut t10 = Z2;
		let t11 = i33c94cd02b6a4acc(l, lid0, t7, arg0, x1, x13);
		let t12 = !t11;
		let t13 = t7 & t12;
		if any(&t13) {
			t10 = t10 | t13;
		}
		let t14: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t7[r], live[r]), t10[r])));
		if any(&t14) {
			if ((x6) != (((0u64) as u64 as usize as *const u8))) {
				x14 = 0u32;
				loop {
					if !(x14 < x3) { break; }
					let t15 = x7 + x12;
					let t16 = splat64(arg0 as usize as u64);
					let t17 = splat(a0);
					let t18 = splat(x14);
					let t19 = i0c5bef5d659de285(l, lid0, t14, t16, t17, x13, t18);
					let t20 = splat64(x6 as usize as u64);
					i38db9bbbc7b2a317(l, lid0, t14, t20, t15, x14, t19);
					let t21 = x14;
					x14 = x14.wrapping_add(1u32);
				}
				let t22 = x7 + x12;
				let t23 = splat64(x6 as usize as u64);
				ieb155301f9059575(l, lid0, t14, t23, t22, x5);
			}
			let t24 = ne64(x8, splat64(0u64));
			let t25 = splat(x10);
			let t26 = ceq_r(x5, t25);
			let t27 = t24 & t26;
			let t28 = t27 & t14;
			if any(&t28) {
				let t29 = x9 + x12;
				i616b75bd3178b45a(l, lid0, t14, x8, t29, x4);
			}
			let t30 = x12;
			x12 = x12 - t14;
		}
		let t31 = t7 & live;
		let t32: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(112))));
		let t33: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(112))));
		let t34 = cat_w(lo(t32), lo(t33));
		let t35 = splat64((t0.as_ptr() as *const u8) as usize as u64) + t34;
		let t36 = cat_w(lo(t35), hi(t35));
		let t37 = i0e83d87207e7c1ea(l, lid0, t31, t36);
		x13 = bsl_r(t31, t37, x13);
	}
	res = x12;
	return res;
}

/// `ix_ordered`.
pub(super) unsafe fn i3693d2357ac36d4b(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1b: *const u8, x1i: u32, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i6055575a4875edd9(l, lid0, live, x0, x1b, x1i, x2);
	let t1 = splat(4u32);
	let t2 = t0 + t1;
	let t3: R<2> = lo(t2);
	let t4 = x0 + cat_w(t3, Z2);
	let t5 = lda_u32(t4, live);
	let t6 = Z2;
	res = cne_r(t5, t6);
	return res;
}

/// `cache_open_open_items_n`.
#[inline]
pub(super) unsafe fn i36c058eb18e83913(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `cache_hash`.
pub(super) unsafe fn i37a6938286dd50dd(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<2>, x2: R<4>) -> R<2> {
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = splat64(0u64);
	x4 = 0u32;
	loop {
		let t0 = splat(x4);
		let t1 = clt_r(t0, x1);
		let t2 = t1 & live;
		if !any(&t2) { break; }
		let t3 = x2 + splat64((x4 as u64).wrapping_mul(4u64));
		let t4 = lda_u32(t3, live);
		let t5: R<2> = lo(t4);
		let t6 = shl64(cat_w(t5, Z2), (16u32.wrapping_mul(x4) as u64) as u32);
		x3 = x3 | t6;
		let t7 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t8: R<2> = lo(x1);
	let t9 = shl64(cat_w(t8, Z2), 40u64 as u32);
	let t10: R<2> = lo(x0);
	let t11 = cat_w(t10, Z2) ^ t9;
	x5 = t11 * splat64(11400714819323198485u64);
	let t12 = x3 * splat64(14029467366897019727u64);
	x5 = x5 ^ t12;
	let t13 = shr64(x5, 29u64 as u32);
	x5 = x5 ^ t13;
	let t14 = shr64(x5, 32u64 as u32);
	res = lo(t14);
	return res;
}

/// `clif_rel_group`.
pub(super) unsafe fn i37c083f6b0f441a1(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u64, x2: R<2>, x3: R<4>) -> R<4> {
	let mut x4: u64 = 0;
	let mut x11: u64 = 0;
	let mut x12: u64 = 0;
	let mut x20: u64 = 0;
	let mut x21: u64 = 0;
	let [mut x5, mut x9, mut x17, mut x19, mut x24, mut x32, mut x33, mut x34] = [Z2; 8];
	let [mut x6, mut x7, mut x8, mut x10, mut x13, mut x14, mut x15, mut x16, mut x18, mut x22, mut x23, mut x25, mut x26, mut x27, mut x28, mut x29, mut x30, mut x31, mut x35, mut x36, mut x37, mut x38, mut x39] = [Z4; 23];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x4 = 0u64;
	x5 = Z2;
	let t0 = splat64(0u64);
	x6 = t0;
	x7 = t0;
	x8 = t0;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	let t1 = x0 + splat64(x4.wrapping_add(112u64));
	x9 = lda_u32(t1, live);
	x10 = sx64(x9);
	x11 = x4.wrapping_add(112u64);
	x12 = x11 & 18446744073709551608u64;
	x13 = x10 * splat64(8u64);
	x14 = splat64(x12) + x13;
	x15 = cat_w(lo(x5), Z2);
	x16 = x15 * splat64(120u64);
	x7 = x14 + x16;
	let t2 = x7 + splat64(36u64);
	let t3 = x0 + t2;
	x17 = lda_u32(t3, live);
	x18 = cat_w(lo(x17), Z2);
	let t4 = eq64(x18, splat64(0u64));
	x19 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t4[r])));
	let t5 = splat(0i32 as u32);
	let t6 = cne_r(x19, t5);
	let t7 = live & t6;
	{
		x20 = 0u64;
		x21 = x20;
		let t8 = splat64(x21);
		x8 = bsl_w(t7, t8, x8);
	}
	let t9 = live & !t6;
	{
		let t10 = x7 + splat64(24u64);
		let t11 = x0 + t10;
		x22 = lda_u64(t11, t9);
		x23 = x6 & x22;
		let t12 = x7 + splat64(32u64);
		let t13 = x0 + t12;
		x24 = lda_u32(t13, t9);
		x25 = sx64(x24);
		x26 = x7 + splat64(32u64);
		x27 = x26 & splat64(18446744073709551612u64);
		x28 = x25 * splat64(4u64);
		x29 = x27 + x28;
		x30 = shl64(x23, 2u64 as u32);
		x31 = x29 + x30;
		let t14 = x0 + x31;
		x32 = lda_u32(t14, t9);
		let t15 = x31 + splat64(4u64);
		let t16 = x0 + t15;
		x33 = lda_u32(t16, t9);
		x34 = x33 - x32;
		x35 = cat_w(lo(x32), Z2);
		x36 = shl64(x35, 32u64 as u32);
		x37 = cat_w(lo(x34), Z2);
		x38 = x36 | x37;
		x39 = x38;
		x8 = bsl_w(t9, x39, x8);
	}
	res = x8;
	return res;
}

/// `layer_kills`.
pub(super) unsafe fn i37dea12652217340(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2: R<2>) -> R<2> {
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z2; 6];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i89904d1d2b8365c3(l, lid0, live, x0b, x0i, x1);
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
		let t6 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t5, 64);
		let t7 = ied1a1717c6a5b3c8(l, lid0, live, t6);
		let t8 = ix_on(live, t4);
		let t9 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t8, 64);
		let t10 = splat(5u32);
		let t11 = i10bbd5460fca6469(l, lid0, live, t9, x3, t10);
		let t12: R<2> = lo(t11);
		x4 = t7 + t12;
		let t13 = ix_on(live, t4);
		let t14 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t13, 64);
		let t15 = splat(3u32);
		let t16 = i10bbd5460fca6469(l, lid0, live, t14, x3, t15);
		x5 = lo(t16);
		x6 = x4;
		x7 = x4 + x5;
		let mut t17 = live;
		loop {
			let t18 = clt_r(x6, x7);
			t17 = t17 & t18;
			if !any(&t17) { break; }
			let t19 = x6 + x7;
			x8 = R(core::array::from_fn(|r| vshlq_u32(t19[r], vdupq_n_s32(-1))));
			let t20 = ix_on(t17, t4);
			let t21 = ld_u64(x0b.wrapping_add(56u64 as usize) as *const u8, t20, 64);
			ieed7a9f8320a919b(l, lid0, t17, t21, 1u32);
			let t22 = ix_on(t17, t4);
			let t23 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t22, 64);
			let t24 = splat(1u32);
			let t25 = i10bbd5460fca6469(l, lid0, t17, t23, x8, t24);
			let t26: R<2> = lo(t25);
			let t27 = clt_r(t26, x2);
			let t28 = t17 & t27;
			{
				let t29 = x8 + t24;
				x6 = bsl_r(t28, t29, x6);
			}
			let t30 = t17 & !t27;
			{
				x7 = bsl_r(t30, x8, x7);
			}
		}
		let t31 = x4 + x5;
		let t32 = clt_r(x6, t31);
		let t33 = live & t32;
		let mut t34: R<2> = t32;
		if any(&t33) {
			let t35 = ix_on(t33, t4);
			let t36 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t35, 64);
			let t37 = splat(1u32);
			let t38 = i10bbd5460fca6469(l, lid0, t33, t36, x6, t37);
			let t39: R<2> = lo(t38);
			let t40 = ceq_r(t39, x2);
			t34 = bsl_r(t33, t40, t34);
		}
		res = bsl_r(live, t34, res);
		live = live & !live;
	}
	res
}

/// `k0_put`.
pub(super) unsafe fn i3838b31b60c40d3d(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: u32, x2: R<4>) {
	let mut x3: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(128u64 as usize) as *const u8, t1, 136);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t3, 136);
	let t5 = splat(4294967295u32);
	let t6 = cne_r(t4, t5);
	let t7 = tst_r(t2, t2);
	let t8 = t7 & t6;
	let t9 = live & t8;
	if any(&t9) {
		x3 = 0u32;
		let mut t10 = t9;
		loop {
			let t11 = i0688f9e0db7e786f(l, lid0, t10, x1);
			let t12 = splat(x3);
			let t13 = clt_r(t12, t11);
			t10 = t10 & t13;
			if !any(&t10) { break; }
			let t14 = ix_on(t10, t0);
			let t15 = ld_u64(x0b.wrapping_add(64u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t14, 136);
			let t16 = ix_on(t10, t0);
			let t17 = ld_u32(x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t16, 136);
			let t18 = x2 + splat64((x3 as u64).wrapping_mul(8u64));
			let t19 = lda_u64(t18, t10);
			iedffcc8985d70d1a(l, lid0, t10, t15, t17, x3, t19);
			let t20 = t10 & live;
			let t21 = x3;
			x3 = x3.wrapping_add(1u32);
		}
		let t22 = ix_on(t9, t0);
		let t23 = ld_u64(x0b.wrapping_add(64u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t22, 136);
		let t24 = ix_on(t9, t0);
		let t25 = ld_u32(x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t24, 136);
		let t26 = ix_on(t9, t0);
		let t27 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t26, 136);
		ieb155301f9059575(l, lid0, t9, t23, t25, t27);
		let t28 = ix_on(t9, t0);
		let t29 = ld_u32(x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t28, 136);
		let t30 = t29;
		let t31 = splat(1u32);
		let t32 = t29 + t31;
		let t33 = words2(t0);
		stj_u32(t9, t32, |j| (x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t33[j] as usize * 136));
	}
	let t34 = ix_on(live, t0);
	let t35 = ld_u32(x0b.wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t34, 136);
	let t36 = t35;
	let t37 = splat(1u32);
	let t38 = t35 + t37;
	let t39 = words2(t0);
	stj_u32(live, t38, |j| (x0b.wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t39[j] as usize * 136));
}

/// `room_of_room_of_items_inner`.
pub(super) unsafe fn i3876a2a8443a7e6a(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					t6 = i6043c0ce46caf38a(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `parts_len`.
#[inline]
pub(super) unsafe fn i38bc0e7bb907f6f2(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(328u64);
	let t1 = lda_u64(t0, live);
	res = lo(t1);
	return res;
}

/// `runs_set`.
pub(super) unsafe fn i38db9bbbc7b2a317(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: u32, x3: R<4>) {
	let mut x4 = Z4;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = x0 + splat64(472u32.wrapping_add(8u32.wrapping_mul(x2)) as u64);
	x4 = lda_u64(t0, live);
	let t1 = x0 + splat64(376u32.wrapping_add(x2) as u64);
	let t2 = lda_u8(t1, live);
	let t3 = Z2;
	let t4 = cne_r(t2, t3);
	let t5 = t4 & live;
	if any(&t5) {
		let t6 = splat(8u32);
		let t7 = t6 * x1;
		let t8: R<2> = lo(t7);
		let t9 = x4 + cat_w(t8, Z2);
		let t10 = x0 + t9;
		sta_u64(t10, live, x3);
	} else {
		let t11: R<2> = lo(x3);
		let t12 = splat(4u32);
		let t13 = t12 * x1;
		let t14: R<2> = lo(t13);
		let t15 = x4 + cat_w(t14, Z2);
		let t16 = x0 + t15;
		sta_u32(t16, live, t11);
	}
}

/// `ukl_ld_window`.
pub(super) unsafe fn i392b7a25dfa273b1(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: u32) -> R<4> {
	let mut x4 = Z2;
	let [mut x3, mut x5] = [Z4; 2];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	if ((x2) == (8u32)) {
		let t0 = x0 + x1;
		res = lda_u64(t0, live);
		return res;
	}
	if ((x2) == (4u32)) {
		let t1 = x0 + x1;
		let t2 = lda_u32(t1, live);
		res = cat_w(lo(t2), Z2);
		return res;
	}
	if ((x2) == (2u32)) {
		let t3 = x0 + x1;
		let t4 = lda_u16(t3, live);
		res = cat_w(lo(t4), Z2);
		return res;
	}
	if ((x2) == (1u32)) {
		let t5 = x0 + x1;
		let t6 = lda_u8(t5, live);
		res = cat_w(lo(t6), Z2);
		return res;
	}
	let t7 = x0 + x1;
	let t8 = x0 + x1;
	let t9 = splat(7u32);
	let t10 = lo(t8) & t9;
	let t11: R<2> = lo(t10);
	x3 = t7 - cat_w(t11, Z2);
	let t12 = addrs_w(x3, live);
	let t13 = x0 + x1;
	let t14 = lo(t13) & t9;
	let t15 = splat(8u32);
	x4 = t14 * t15;
	let t16 = ldj_u64(|j| (t12[j] as *const u8) as *const u8);
	let t17: R<2> = lo(x4);
	x5 = shrv64(t16, t17);
	let t18 = Z2;
	let t19 = cne_r(x4, t18);
	let t20 = splat(x2.wrapping_mul(8u32));
	let t21 = x4 + t20;
	let t22 = splat(64u32);
	let t23 = cgt_r(t21, t22);
	let t24 = t19 & t23;
	let mut t25 = Z4;
	let t26 = live & t24;
	let t27 = live & !t24;
	{
		let t28 = x3 + splat64(1u64.wrapping_mul(8u64));
		let t29: [usize; 8] = core::array::from_fn(|j| t12[j].wrapping_add(1u64.wrapping_mul(8u64) as u64 as usize));
		let t30 = ldj_u64(|j| (t29[j] as *const u8) as *const u8);
		let t31 = t22 - x4;
		let t32: R<2> = lo(t31);
		let t33 = shlv64(t30, t32);
		let t34 = x5 | t33;
		t25 = bsl_w(t26, t34, t25);
	}
	{
		t25 = bsl_w(t27, x5, t25);
	}
	res = t25;
	return res;
}

/// `order_rank_items_inner`.
pub(super) unsafe fn i3976c8fb592d5ffa(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = i3b6885ea764759c2(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(7);
					let t13 = words2(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i6f5cf80dd2ffc61f(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i39f04e20a4b5c70e(l, lid0, live, arg5, x3);
		}
	}
}

/// `stat_items`.
pub(super) unsafe fn i3985493897ff55d0(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
    let a0: u32 = (x0.wrapping_add(12usize).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(24usize).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(12usize).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
    let a3: u32 = (x0.wrapping_add(24usize).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
    let a4: u32 = (x0.wrapping_add(12usize).wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
    let a5: u32 = (x0.wrapping_add(24usize).wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = a0.wrapping_mul(a1).wrapping_add(a2.wrapping_mul(a3)).wrapping_add(a4.wrapping_mul(a5));
	return res;
}

/// `ukl_stc_window`.
pub(super) unsafe fn i39c58cca52da2930(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, mut x2: R<4>, x3: u32) {
	let mut x6: u64 = 0;
	let [mut x5, mut x7] = [Z2; 2];
	let mut x4 = Z4;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = x0 + x1;
	let t1 = x0 + x1;
	let t2 = splat(7u32);
	let t3 = lo(t1) & t2;
	let t4: R<2> = lo(t3);
	x4 = t0 - cat_w(t4, Z2);
	let t5 = addrs_w(x4, live);
	let t6 = x0 + x1;
	let t7 = lo(t6) & t2;
	let t8 = splat(8u32);
	x5 = t7 * t8;
	x6 = i344bf3fe82f86c8c(l, lid0, live, x3);
	x2 = x2 & splat64(x6);
	let t9 = ldj_u64(|j| (t5[j] as *const u8) as *const u8);
	let t10: R<2> = lo(x5);
	let t11 = shlv64(splat64(x6), t10);
	let t12 = !t11;
	let t13 = t9 & t12;
	let t14: R<2> = lo(x5);
	let t15 = shlv64(x2, t14);
	let t16 = t13 | t15;
	sta_u64(x4, live, t16);
	let t17 = Z2;
	let t18 = cne_r(x5, t17);
	let t19 = splat(x3);
	let t20 = x5 + t19;
	let t21 = splat(64u32);
	let t22 = cgt_r(t20, t21);
	let t23 = t18 & t22;
	let t24 = live & t23;
	{
		x7 = t21 - x5;
		let t25 = x4 + splat64(1u64.wrapping_mul(8u64));
		let t26: [usize; 8] = core::array::from_fn(|j| t5[j].wrapping_add(1u64.wrapping_mul(8u64) as u64 as usize));
		let t27 = ldj_u64(|j| (t26[j] as *const u8) as *const u8);
		let t28: R<2> = lo(x7);
		let t29 = shrv64(splat64(x6), t28);
		let t30 = !t29;
		let t31 = t27 & t30;
		let t32: R<2> = lo(x7);
		let t33 = shrv64(x2, t32);
		let t34 = t31 | t33;
		let t35 = x4 + splat64(1u64.wrapping_mul(8u64));
		let t36: [usize; 8] = core::array::from_fn(|j| t5[j].wrapping_add(1u64.wrapping_mul(8u64) as u64 as usize));
		sta_u64(t35, t24, t34);
	}
}

/// `text_char`.
pub(super) unsafe fn i39de85c81bc55f60(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(55296u32);
	let t1 = clt_r(x0, t0);
	let t2 = splat(57344u32);
	let t3 = cge_r(x0, t2);
	let t4 = splat(1114111u32);
	let t5 = cle_r(x0, t4);
	let t6 = t3 & t5;
	res = t1 | t6;
	return res;
}

/// `delta_wide_grid`.
pub(super) unsafe fn i39f04e20a4b5c70e(l: &Launch, lid0: u32, k: R<2>, arg5: *const u8, x1: *const u8) {
	let mut x2: *const u8 = core::ptr::null();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x2 = ibf161c3f2e7476e8(l, lid0, live, arg5, x1);
	x3 = 0u32;
	x4 = 0u32;
	loop {
		if !(x4 < (x1.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
		(x2.wrapping_add((3u32.wrapping_add(x4) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x3);
		x3 = x3.wrapping_add((arg5.wrapping_add((x4.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)).wrapping_add(107u32 & (!15u32)).wrapping_add(64u32).wrapping_add(3u32.wrapping_mul((x1 as *const u32).read_unaligned())) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t0 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	(x2.wrapping_add((3u32.wrapping_add((x1.wrapping_add(8usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x3);
	(x2.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x3);
	(x2.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
	(x2.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
}

/// `runs_sign`.
pub(super) unsafe fn i3a9a1e2bf6fa96be(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(600u64);
	let t1 = lda_u64(t0, live);
	let t2 = splat(4u32);
	let t3 = t2 * x1;
	let t4: R<2> = lo(t3);
	let t5 = t1 + cat_w(t4, Z2);
	let t6 = x0 + t5;
	res = lda_u32(t6, live);
	return res;
}

/// `k0_pass_keep_items_n`.
#[inline]
pub(super) unsafe fn i3acc2bfc51a32756(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `merge_xpasses_again_inner`.
pub(super) unsafe fn i3b549e14f120d0bf(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					x10 = i3d9d672e933e7d64(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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
								let t28 = i1e28bb40dcc6fd02(l, lid0, splat(u32::MAX), arg0, t24, t25, x3, t26, t27);
								t22[j] = vgetq_lane_u32::<0>(t28[0]);
							}
							t20 = regs2(t22);
						} else {
							let t29: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t30: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t31: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t32: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							t20 = i1e28bb40dcc6fd02(l, lid0, t18, arg0, t29, t30, x3, t31, t32);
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

/// `order_rank_items_n`.
pub(super) unsafe fn i3b6885ea764759c2(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<2> {
	let [mut x6_92, mut x6_120] = [Z2; 2];
	let mut x7 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i0ae43ebfef2b5ed9(l, lid0, live, arg0, x1, x2);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x6_92 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(92) as *const u8, t2, 128);
	let t3 = ix_on(live, t1);
	let t4 = ld_u8((t0.as_ptr() as *const u8).wrapping_add(120) as *const u8, t3, 128);
	x6_120 = tst_r(t4, t4);
	let t5 = splat64(arg0 as usize as u64);
	let t6 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = i85bc70d2d1fc67db(l, lid0, live, t5, t6);
	let t7 = addrs_w(x7, live);
	let mut t8 = Z2;
	let t9 = live & x6_120;
	let t10 = live & !x6_120;
	{
		let t11 = Z2;
		t8 = bsl_r(t9, t11, t8);
	}
	{
		t8 = bsl_r(t10, x6_92, t8);
	}
	res = t8;
	return res;
}

/// `change_rows_change_items_n`.
#[inline]
pub(super) unsafe fn i3beb80533c0f0d14(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `rr_kind`.
#[inline]
pub(super) unsafe fn i3cf1675c2f2643a6(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i77bc69b4eb9a8c28(l, lid0, live, x0, x1);
	let t1 = splat(65535u32);
	res = t0 & t1;
	return res;
}

/// `ix_less`.
pub(super) unsafe fn i3d1ca75bca57540d(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<2> {
	let [mut x3, mut x4, mut x5, mut x6] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 24);
	let mut t3x = [0u32; 8];
	let mut t3y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t3x.as_mut_ptr().add(4 * r), x1[r]); vst1q_u32(t3y.as_mut_ptr().add(4 * r), t2[r]); }
	for j in 0..8 { t3x[j] = (t3x[j] as u32).checked_div(t3y[j] as u32).unwrap_or(0) as u32; }
	x3 = R([vld1q_u32(t3x.as_ptr().add(0)), vld1q_u32(t3x.as_ptr().add(4))]);
	let t4 = ix_on(live, t0);
	let t5 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t4, 24);
	let mut t6x = [0u32; 8];
	let mut t6y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t6x.as_mut_ptr().add(4 * r), x2[r]); vst1q_u32(t6y.as_mut_ptr().add(4 * r), t5[r]); }
	for j in 0..8 { t6x[j] = (t6x[j] as u32).checked_div(t6y[j] as u32).unwrap_or(0) as u32; }
	x4 = R([vld1q_u32(t6x.as_ptr().add(0)), vld1q_u32(t6x.as_ptr().add(4))]);
	let t7 = cne_r(x3, x4);
	let t8 = live & t7;
	{
		let t9 = clt_r(x3, x4);
		res = bsl_r(t8, t9, res);
		live = live & !t8;
	}
	if any(&live) {
		let t10 = ix_on(live, t0);
		let t11 = ld_u64(x0b as *const u8, t10, 24);
		let t12 = ix_on(live, t0);
		let t13 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t12, 24);
		let t14 = splat(8u32);
		let t15 = t14 * x1;
		let t16 = t13 + t15;
		let t17: R<2> = lo(t16);
		let t18 = t11 + cat_w(t17, Z2);
		let t19 = lda_u64(t18, live);
		let t20: R<2> = lo(t19);
		let t21 = ix_on(live, t0);
		let t22 = ld_u32(x0b.wrapping_add(16u64 as usize) as *const u8, t21, 24);
		x5 = t20 & t22;
		let t23 = ix_on(live, t0);
		let t24 = ld_u64(x0b as *const u8, t23, 24);
		let t25 = ix_on(live, t0);
		let t26 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t25, 24);
		let t27 = t14 * x2;
		let t28 = t26 + t27;
		let t29: R<2> = lo(t28);
		let t30 = t24 + cat_w(t29, Z2);
		let t31 = lda_u64(t30, live);
		let t32: R<2> = lo(t31);
		let t33 = ix_on(live, t0);
		let t34 = ld_u32(x0b.wrapping_add(16u64 as usize) as *const u8, t33, 24);
		x6 = t32 & t34;
		let t35 = cne_r(x5, x6);
		let t36 = live & t35;
		{
			let t37 = clt_r(x5, x6);
			res = bsl_r(t36, t37, res);
			live = live & !t36;
		}
		if any(&live) {
			let t38 = clt_r(x1, x2);
			res = bsl_r(live, t38, res);
			live = live & !live;
		}
	}
	res
}

/// `src_get`.
pub(super) unsafe fn i3d1ce76389f87e89(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<4> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z2; 2];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 40);
	let t3 = ne64(t2, splat64(0u64));
	let t4 = live & t3;
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t5, 40);
		let t7 = i1c5ec8f209decd30(l, lid0, t4, t6, x1, x2);
		res = bsl_w(t4, t7, res);
		live = live & !t4;
	}
	if any(&live) {
		let t8 = i7a3a43562ca1a88c(l, lid0, live, x0b, x0i, x1, &mut x3, &mut x4);
		let mut t9 = Z4;
		let t10 = live & x4;
		let t11 = live & !x4;
		if any(&t10) {
			let t12 = ix_on(t10, t0);
			let t13 = ld_u64(x0b as *const u8, t12, 40);
			let t14 = ix_on(t10, t0);
			let t15 = ld_u32(x0b.wrapping_add(24u64 as usize) as *const u8, t14, 40);
			let t16 = i0d04cc5cf512392b(l, lid0, t10, t13, t15, x3, x2);
			t9 = bsl_w(t10, t16, t9);
		}
		if any(&t11) {
			let t17 = id9d844eb7b4a947c(l, lid0, t11, t8.as_ptr() as *const u8, 0u32, x3, x2);
			t9 = bsl_w(t11, t17, t9);
		}
		res = bsl_w(live, t9, res);
		live = live & !live;
	}
	res
}

/// `rr_sym_at`.
pub(super) unsafe fn i3d1da6b21d3d2044(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 25], x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = (*x0)[2] + splat64(344u64);
	let t1 = lda_u32(t0, live);
	let t2 = (*x0)[2] + splat64(348u64);
	let t3 = lda_u32(t2, live);
	let t4 = t1 + t3;
	let t5 = splat(7u32);
	let t6 = t4 + t5;
	let t7 = splat(!7u32);
	let t8 = t6 & t7;
	let t9 = splat(488u32);
	let t10 = t9 + t8;
	let t11 = splat(8u32);
	let t12 = t11 * x1;
	let t13 = t10 + t12;
	res = cat_w(lo(t13), Z2);
	return res;
}

/// `by_pos`.
pub(super) unsafe fn i3d58adeeb7b4f218(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t1, 128);
	let t3 = t2 + x1;
	let t4 = ix_on(live, t0);
	let t5 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t4, 128);
	let t6 = t5 + x2;
	res = i92e280b6b16b5ea6(l, lid0, live, x0b, x0i, t3, t6);
	return res;
}

/// `merge_xpasses_more`.
pub(super) unsafe fn i3d9d672e933e7d64(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<2> {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let [mut x9, mut x10] = [Z2; 2];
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
	let t12 = t11 & live;
	if any(&t12) {
		res = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	let t13 = ix_on(live, t4);
	let t14 = ld_u64((t7.as_ptr() as *const u8) as *const u8, t13, 64);
	let t15 = i64061235876550ca(l, lid0, live, t7.as_ptr() as *const u8, 0u32);
	let t16 = splat(24u32);
	x9 = iec7ee5e1367fbc14(l, lid0, live, t14, t16, t15);
	let t17 = ix_on(live, t4);
	let t18 = ld_u64((t7.as_ptr() as *const u8) as *const u8, t17, 64);
	let t19 = i57cae44a7d4446b8(l, lid0, live, t0.as_ptr() as *const u8, 0u32);
	let t20 = ix_on(live, t4);
	let t21 = ld_u32((t19.as_ptr() as *const u8) as *const u8, t20, 184);
	let t22 = i85c279888c4e1613(l, lid0, live, t7.as_ptr() as *const u8, 0u32);
	let t23 = t21 * t22;
	let t24 = splat(32u32);
	x10 = iec7ee5e1367fbc14(l, lid0, live, t18, t24, t23);
	res = x9 | x10;
	return res;
}

/// `clif_f16_parent_step`.
pub(super) unsafe fn i3dac1e2607d806a3(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<4> {
	let [mut x3, mut x5, mut x6] = [Z2; 3];
	let mut x4 = Z4;
	let mut live = k;
	let mut res = Z4;
	let t0 = Z2;
	let t1 = ceq_r(x2, t0);
	let t2 = live & t1;
	{
		let t3 = splat64(4294967295u64);
		res = bsl_w(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4 = splat(1u32);
		x3 = x2 - t4;
		x4 = i271331aeda7ab320(l, lid0, live, x0, x1, x3);
		let t5 = lo(x4) & t4;
		let t6 = eq64(cat_w(t5, Z2), splat64(0u64));
		let t7 = live & t6;
		{
			let t8 = cat_w(lo(x3), Z2);
			res = bsl_w(t7, t8, res);
			live = live & !t7;
		}
		if any(&live) {
			let t9 = shr64(x4, 2u64 as u32);
			x5 = lo(t9);
			let t10 = x5 - t4;
			let t11 = cge_r(t10, x2);
			let t12 = live & t11;
			{
				let t13 = splat64(4294967295u64);
				res = bsl_w(t12, t13, res);
				live = live & !t12;
			}
			if any(&live) {
				x6 = x2 - x5;
				let t14 = splat(2u32);
				let t15 = lo(x4) & t14;
				let t16 = ne64(cat_w(t15, Z2), splat64(0u64));
				let t17 = live & t16;
				{
					let t18 = cat_w(lo(x6), Z2);
					res = bsl_w(t17, t18, res);
					live = live & !t17;
				}
				if any(&live) {
					let t19 = ceq_r(x6, t0);
					let t20 = live & t19;
					{
						let t21 = splat64(4294967295u64);
						res = bsl_w(t20, t21, res);
						live = live & !t20;
					}
					if any(&live) {
						let t22: u64 = 1u64.wrapping_shl(32u64 as u32);
						let t23 = splat(t22 as u32);
						let t24 = splat((t22 >> 32) as u32);
						let t25 = t23 | x6;
						let t26 = cat_w(t25, lo(t24));
						res = bsl_w(live, t26, res);
						live = live & !live;
					}
				}
			}
		}
	}
	res
}

/// `consolidate_ranks_items_inner`.
pub(super) unsafe fn i3dbf780990f00a1e(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = i7913f93f13af5285(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(7);
					let t13 = words2(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i6f5cf80dd2ffc61f(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i39f04e20a4b5c70e(l, lid0, live, arg5, x3);
		}
	}
}

/// `text_hex`.
pub(super) unsafe fn i3e28a35b8784092f(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, mut x1: R<2>, x2: R<2>) -> R<2> {
	let [mut x4, mut x5] = [Z2; 2];
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = clt_r(x1, x2);
	let t1: R<2> = lo(x1);
	let t2 = x0 + cat_w(t1, Z2);
	let t3 = lda_u8(t2, live);
	let t4 = splat(43i32 as u32);
	let t5 = ceq_r(t3, t4);
	let t6 = t0 & t5;
	let t7 = live & t6;
	{
		let t8 = x1;
		x1 = x1 - t7;
	}
	let t9 = ceq_r(x1, x2);
	let t10 = live & t9;
	{
		let t11 = splat(4294967295u32);
		res = bsl_r(t10, t11, res);
		live = live & !t10;
	}
	if any(&live) {
		x3 = splat64(0u64);
		let mut t12 = live;
		loop {
			let t13 = clt_r(x1, x2);
			t12 = t12 & t13;
			if !any(&t12) { break; }
			let t14: R<2> = lo(x1);
			let t15 = x0 + cat_w(t14, Z2);
			x4 = lda_u8(t15, t12);
			let t16 = splat(48u32);
			let t17 = x4 - t16;
			let t18 = splat(10u32);
			let t19 = clt_r(t17, t18);
			let mut t20 = Z2;
			let t21 = t12 & t19;
			let t22 = t12 & !t19;
			{
				let t23 = x4 - t16;
				t20 = bsl_r(t21, t23, t20);
			}
			{
				let t24 = splat(32u32);
				let t25 = x4 | t24;
				let t26 = splat(97u32);
				let t27 = t25 - t26;
				let t28 = splat(6u32);
				let t29 = clt_r(t27, t28);
				let mut t30 = Z2;
				let t31 = t22 & t29;
				let t32 = t22 & !t29;
				{
					let t33 = x4 | t24;
					let t34 = t33 - t26;
					let t35 = t34 + t18;
					t30 = bsl_r(t31, t35, t30);
				}
				{
					let t36 = splat(16u32);
					t30 = bsl_r(t32, t36, t30);
				}
				t20 = bsl_r(t22, t30, t20);
			}
			x5 = t20;
			let t37 = splat(16u32);
			let t38 = ceq_r(x5, t37);
			let t39 = t12 & t38;
			{
				let t40 = splat(4294967295u32);
				res = bsl_r(t39, t40, res);
				live = live & !t39;
			}
			let t41 = t12 & live;
			if any(&t41) {
				let t42 = x3 * splat64(16u64);
				let t43: R<2> = lo(x5);
				let t44 = t42 + cat_w(t43, Z2);
				x3 = bsl_w(t41, t44, x3);
				let t45 = lt64(splat64(4294967295u64), x3);
				let t46 = t41 & t45;
				{
					let t47 = splat(4294967295u32);
					res = bsl_r(t46, t47, res);
					live = live & !t46;
				}
			}
			let t48 = t12 & live;
			let t49 = splat(1u32);
			let t50 = x1 + t49;
			let t51 = x1;
			x1 = t50;
			t12 = t12 & live;
		}
		if any(&live) {
			let t52: R<2> = lo(x3);
			res = bsl_r(live, t52, res);
			live = live & !live;
		}
	}
	res
}

/// `phase_kill`.
pub(super) unsafe fn i3e40bf3158f0d977(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>) {
	let [mut x3, mut x4, mut x5] = [Z2; 3];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 64);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t3, 64);
	let t5 = splat(4u32);
	let t6 = t5 * x2;
	let t7 = t4 + t6;
	let t8: R<2> = lo(t7);
	let t9 = t2 + cat_w(t8, Z2);
	x3 = lda_u32(t9, live);
	let t10 = iota(x0i);
	let t11 = ix_on(live, t10);
	let t12 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t11, 40);
	x4 = i75772f826b314fe1(l, lid0, live, x0b, x0i, t12, x3);
	let t13 = ix_on(live, t0);
	let t14 = ld_u64(x1b as *const u8, t13, 64);
	let t15 = ix_on(live, t0);
	let t16 = ld_u32(x1b.wrapping_add(40u64 as usize) as *const u8, t15, 64);
	let t17 = t5 * x2;
	let t18 = t16 + t17;
	let t19: R<2> = lo(t18);
	let t20 = t14 + cat_w(t19, Z2);
	let t21 = lda_u32(t20, live);
	let t22 = splat(1u32);
	x5 = cne_r(t21, t22);
	let t23 = splat(4294967295u32);
	let t24 = ceq_r(x4, t23);
	let t25 = x5 & t24;
	let t26 = live & t25;
	if any(&t26) {
		i146bee5e3689b34e(l, lid0, t26, x1b, x1i, 2u32);
	}
	let t27 = !x5;
	let t28 = cne_r(x4, t23);
	let t29 = t27 & t28;
	let t30 = live & t29;
	if any(&t30) {
		i146bee5e3689b34e(l, lid0, t30, x1b, x1i, 3u32);
	}
	let mut t31 = Z2;
	let t32 = live & x5;
	let t33 = live & !x5;
	{
		t31 = bsl_r(t32, x4, t31);
	}
	{
		t31 = bsl_r(t33, t23, t31);
	}
	let t34 = ix_on(live, t0);
	let t35 = ld_u64(x1b as *const u8, t34, 64);
	let t36 = ix_on(live, t0);
	let t37 = ld_u32(x1b.wrapping_add(44u64 as usize) as *const u8, t36, 64);
	let t38 = t5 * x2;
	let t39 = t37 + t38;
	let t40: R<2> = lo(t39);
	let t41 = t35 + cat_w(t40, Z2);
	sta_u32(t41, live, t31);
}

/// `sk_byte`.
pub(super) unsafe fn i3e4ad8d6b67ffdc0(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 24);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t3, 24);
	let t5 = cge_r(t2, t4);
	let t6 = t5 & live;
	if any(&t6) {
		let t7 = splat(if 0i32 != 0 { 1 } else { 0 });
		let t8 = words2(t0);
		stj_u8(live, t7, |j| (x0b.wrapping_add(16u64 as usize) as *mut u8).add(t8[j] as usize * 24));
		res = splat(0u8 as u32);
		return res;
	}
	let t9 = ix_on(live, t0);
	let t10 = ld_u64(x0b as *const u8, t9, 24);
	let t11 = ix_on(live, t0);
	let t12 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t11, 24);
	let t13 = t12;
	let t14 = splat(1u32);
	let t15 = t12 + t14;
	let t16 = words2(t0);
	stj_u32(live, t15, |j| (x0b.wrapping_add(8u64 as usize) as *mut u8).add(t16[j] as usize * 24));
	let t17: R<2> = lo(t13);
	let t18 = t10 + cat_w(t17, Z2);
	res = lda_u8(t18, live);
	return res;
}

/// `merge_xpasses_items_inner`.
pub(super) unsafe fn i3e50808254e596b6(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = i1e28bb40dcc6fd02(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(7);
					let t13 = words2(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i6f5cf80dd2ffc61f(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i39f04e20a4b5c70e(l, lid0, live, arg5, x3);
		}
	}
}

