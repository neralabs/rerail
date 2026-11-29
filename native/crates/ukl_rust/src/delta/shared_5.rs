//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `replace_rows_replace_inner`.
#[inline(never)]
pub(super) unsafe fn i5180a4130def6bec(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x16: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x15_0: u64 = 0;
	let mut x15_8: u32 = 0;
	let mut x15_12: u32 = 0;
	let [mut x11, mut x13, mut x19, mut x20, mut x23, mut x26, mut x27_0, mut x27_4] = [[Z; 8]; 8];
	let [mut x17, mut x18] = [[Z; 16]; 2];
	let mut live = splat(u32::MAX);
	let t0 = [Z; 8];
	x11 = t0;
	x12 = iee8b7f1c84c1c788(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = (arg1).wrapping_add((((((((x12).wrapping_mul(a0)) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg2 = (arg2).wrapping_add(((((((x12).wrapping_mul(a1)) as u64)) as u64 as usize as *const u8)) as usize);
	arg4 = (arg4).wrapping_add((((((((x12).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg5 = (arg5).wrapping_add((((((((x12).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	let t1 = splat(x8);
	x13 = sub_r(t1, x11);
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = and_r(live, t3);
		{
			let t5 = splat((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = bic_r(t4, t6);
			let mut t8: [uint32x4_t; 8] = t6;
			if any(&t7) {
				let t9 = i1cf5822ae9a62d6d(l, lid0, t7, arg5);
				let t10 = splat(if t9 { u32::MAX } else { 0 });
				t8 = bsl_r(t7, t10, t8);
			}
			let mut t11 = [Z; 8];
			let t12 = and_r(t4, t8);
			let t13 = bic_r(t4, t8);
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
			    (arg8.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t11)[j]);
			}
		}
	}
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	x14 = (((arg8.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	x15_0 = (arg2 as *const u64).read_unaligned();
	x15_8 = (arg2.wrapping_add(8) as *const u32).read_unaligned();
	x15_12 = (arg2.wrapping_add(12) as *const u32).read_unaligned();
	x16 = ((x15_0) as u32);
	let t16 = splat64(((arg0) as usize as u64));
	let t17 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = if7427150a26a82ee(l, lid0, splat(u32::MAX), t16, t17);
	let t18 = addrs_w(x17, splat(u32::MAX));
	let t19 = splat64(((arg0) as usize as u64));
	let t20 = splat((arg1.wrapping_add((2u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = if7427150a26a82ee(l, lid0, splat(u32::MAX), t19, t20);
	let t21 = addrs_w(x18, splat(u32::MAX));
	x19 = i2a3b7ca4d8c93477(l, lid0, splat(u32::MAX), x17);
	x20 = t0;
	x21 = x9;
	let mut t22 = live;
	loop {
		// Lanes part: each its own rounds.
		let t23 = iota(x21);
		let t24 = clt_r(t23, x19);
		t22 = and_r(t22, t24);
		if !(any(&t22)) { break; }
		let t25 = splat64(0u64);
		let t26 = ied954bd9782dead3(l, lid0, t22, arg0, x16, x17, t23, x15_8, x15_12, t25, t0);
		let t27 = add_r(x20, t26);
		x20 = bsl_r(t22, t27, x20);
		let t28 = and_r(t22, live);
		x21 = x21.wrapping_add(x10);
	}
	let t29 = i7f7a5196cb109211(l, lid0, splat(u32::MAX), x20, x9, x10, arg8);
	x20 = splat(t29);
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t30 = iota(x9);
		let t31 = ceq_r(t30, t0);
		let t32 = and_r(live, t31);
		{
			let t33 = i76a21a2a9df590a9(l, lid0, t32, x18, x20);
			let t34 = bits(&t32);
			if t34 != 0 {
			    let j = 31 - t34.leading_zeros() as usize;
			    (arg8_x7.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t33)[j]);
			}
		}
	}
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	x22 = (arg8_x7.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	x23 = t0;
	x24 = 0u32;
	let mut t35 = live;
	loop {
		// Lanes part: each its own rounds.
		let t36 = splat(x24);
		let t37 = clt_r(t36, x19);
		t35 = and_r(t35, t37);
		if !(any(&t35)) { break; }
		x25 = x9.wrapping_add(x24);
		let t38 = iota(x25);
		let t39 = clt_r(t38, x19);
		let mut t40 = [Z; 8];
		let t41 = and_r(t35, t39);
		let t42 = bic_r(t35, t39);
		if any(&t41) {
			let t43 = splat64(0u64);
			let t44 = ied954bd9782dead3(l, lid0, t41, arg0, x16, x17, t38, x15_8, x15_12, t43, t0);
			t40 = bsl_r(t41, t44, t40);
		}
		{
			t40 = bsl_r(t42, t0, t40);
		}
		x26 = t40;
		let t45 = i43b6a1ad53b56a4d(l, lid0, t35, x26, x9, x10, arg8);
		let t46 = iota(0u32);
		let t47 = ix_on(t35, t46);
		x27_0 = ld_u32((t45.as_ptr() as *const u8) as *const u8, t47, 8);
		let t48 = ix_on(t35, t46);
		x27_4 = ld_u32((t45.as_ptr() as *const u8).wrapping_add(4) as *const u8, t48, 8);
		let t49 = cne_r(x26, t0);
		let t50 = splat(if ((x22) != (4294967295u32)) { u32::MAX } else { 0 });
		let t51 = and_r(t49, t50);
		let t52 = and_r(t35, t51);
		if any(&t52) {
			let t53 = splat(x22);
			let t54 = add_r(t53, x23);
			let t55 = add_r(t54, x27_0);
			let t56 = i85caa079eeafb850(l, lid0, t52, arg0, x16, x17, t38, x15_8, x15_12, x18, t55);
		}
		x23 = add_r(x23, x27_4);
		let t57 = and_r(t35, live);
		x24 = (x24).wrapping_add(x10);
	}
}

/// `rel_put`.
#[inline(always)]
pub(super) unsafe fn i51ede3910fea50c2(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: u32, x4: [uint32x4_t; 16]) {
	let mut live = k;
	let t0 = splat(40u32);
	let t1 = add_r(x1, t0);
	let t2 = cat_w(lo(t1), [Z; 8]);
	let t3 = idef80ab0d7b55ffb(l, lid0, live, x0, t2, x2, x3, x4);
}

/// `chunks_hold`.
#[inline(never)]
pub(super) unsafe fn i530af99b2357cceb(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x2 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 16];
	x2 = core::array::from_fn(|r| vshlq_u32(x0[r], vdupq_n_s32(-2)));
	let t0: [uint32x4_t; 8] = lo(x2);
	let t1 = shlv64(splat64(1u64), t0);
	let t2 = sub64(t1, splat64(1u64));
	let t3: [uint32x4_t; 8] = lo(x1);
	let t4 = shlv64(t2, t3);
	let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(x0[r], vdupq_n_u32(3u32)));
	let t6 = ie60d4b65558cb02c(l, lid0, live, x0, x1);
	let t7: [uint32x4_t; 8] = lo(t5);
	let t8 = mul64(cat_w(t7, [Z; 8]), t6);
	res = add64(t4, t8);
	return res;
}

/// `consolidate_rowsout_inner`.
#[inline(never)]
pub(super) unsafe fn i531a27adb298cbeb(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x7, mut x9] = [[Z; 8]; 2];
	let mut x12 = [Z; 16];
	let mut live = splat(u32::MAX);
	x7 = [Z; 8];
	let t0 = (gid0 >> 5);
	x8 = iee8b7f1c84c1c788(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = (arg1).wrapping_add((((((((x8).wrapping_mul(a0)) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg2 = (arg2).wrapping_add(((((((x8).wrapping_mul(a1)) as u64)) as u64 as usize as *const u8)) as usize);
	arg4 = (arg4).wrapping_add((((((((x8).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg5 = (arg5).wrapping_add((((((((x8).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	let t1 = splat(32u32);
	let t2 = mul_r(x7, t1);
	let t3 = iota(gid0);
	x9 = sub_r(t3, t2);
	let t4 = splat((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = mvn_r(t5);
	let mut t7: [uint32x4_t; 8] = t5;
	if any(&t6) {
		let t8 = i1cf5822ae9a62d6d(l, lid0, t6, arg5);
		let t9 = splat(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = bic_r(live, t7);
	}
	if any(&live) {
		let t10 = ia2aa659e5846d98b(l, lid0, live, arg0, arg1, arg2, ((1i32) != 0));
		let t11 = splat64(((arg0) as usize as u64));
		let t12 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = if7427150a26a82ee(l, lid0, live, t11, t12);
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32(((t10.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t15, 40);
		let t17 = i07cae3d296f5f096(l, lid0, live, t13, t16);
		let t18 = splat64(((arg0) as usize as u64));
		let t19 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = if7427150a26a82ee(l, lid0, live, t18, t19);
		let t20 = addrs_w(x12, live);
		let t21 = splat64(((arg0) as usize as u64));
		let t22 = splat((arg1.wrapping_add((3u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t23 = if7427150a26a82ee(l, lid0, live, t21, t22);
		let t24 = ix_on(live, t14);
		let t25 = ld_u32(((t10.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t24, 40);
		let t26 = i59cad0beffe4ce0c(l, lid0, live, (t10.as_ptr() as *const u8), 0u32);
		let t27 = ix_on(live, t14);
		let t28 = ld_u32((t26.as_ptr() as *const u8) as *const u8, t27, 184);
		let t29 = i700a268a2eaa4296(l, lid0, live, (t17.as_ptr() as *const u8), 0u32);
		let t30 = mul_r(t28, t29);
		let t31 = i543239df0bdaf391(l, lid0, live, t23, t25, t30);
		let t32 = i8f5c2dc3a8947b95(l, lid0, live, (t17.as_ptr() as *const u8), 0u32);
		let t33 = clt_r(x9, t32);
		let t34 = and_r(live, t33);
		if any(&t34) {
			i571d2f52b5c0385d(l, lid0, t34, (t10.as_ptr() as *const u8), 0u32, (t17.as_ptr() as *const u8), 0u32, x9);
			if62a1c9e4de1f72d(l, lid0, t34, (t10.as_ptr() as *const u8), 0u32, (t17.as_ptr() as *const u8), 0u32, x9);
		}
		let t35 = i59cad0beffe4ce0c(l, lid0, live, (t10.as_ptr() as *const u8), 0u32);
		let t36 = ix_on(live, t14);
		let t37 = ld_u32((t35.as_ptr() as *const u8) as *const u8, t36, 184);
		let t38 = i700a268a2eaa4296(l, lid0, live, (t17.as_ptr() as *const u8), 0u32);
		let t39 = mul_r(t37, t38);
		let t40 = clt_r(x9, t39);
		let t41 = and_r(live, t40);
		if any(&t41) {
			let t42 = i1f937ad230ade49f(l, lid0, t41, (t10.as_ptr() as *const u8), 0u32, x12);
			i6e2e13906b1565ac(l, lid0, t41, x12, (t31.as_ptr() as *const u8), 0u32, (t42.as_ptr() as *const u8), 0u32, x9);
		}
	}
}

/// `src_written`.
#[inline(never)]
pub(super) unsafe fn i532572bbce96310f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [uint32x4_t; 8] {
	let mut x2: u32 = 0;
	let mut x1 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x1 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
	x2 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		let t0 = iota(x0i);
		let t1 = ix_on(live, t0);
		let t2 = ld_u64((x0b).wrapping_add((16u64) as usize) as *const u8, t1, 40);
		let t3 = add64(t2, splat64(24u64));
		let t4 = lda_u32(t3, live);
		let t5 = splat(x2);
		let t6 = clt_r(t5, t4);
		let t7 = and_r(t6, live);
		if !(any(&t7)) { break; }
		let t8 = and_r(live, x1);
		let mut t9: [uint32x4_t; 8] = x1;
		if any(&t8) {
			let t10 = ix_on(t8, t0);
			let t11 = ld_u64((x0b).wrapping_add((16u64) as usize) as *const u8, t10, 40);
			let t12 = i72c701777e822c4c(l, lid0, t8, t11, x2);
			let t13 = splat(8u32);
			let t14 = ceq_r(t12, t13);
			t9 = bsl_r(t8, t14, t9);
		}
		x1 = t9;
		let t15 = x2;
		x2 = (x2).wrapping_add(1u32);
	}
	let t16 = iota(x0i);
	let t17 = ix_on(live, t16);
	let t18 = ld_u64((x0b).wrapping_add((16u64) as usize) as *const u8, t17, 40);
	let t19 = add64(t18, splat64(12u64));
	let t20 = lda_u32(t19, live);
	let t21 = [Z; 8];
	let t22 = ceq_r(t20, t21);
	let t23 = and_r(x1, t22);
	let t24 = ix_on(live, t16);
	let t25 = ld_u64((x0b).wrapping_add((16u64) as usize) as *const u8, t24, 40);
	let t26 = add64(t25, splat64(8u64));
	let t27 = lda_u32(t26, live);
	let t28 = ceq_r(t27, t21);
	let t29 = and_r(t23, t28);
	let t30 = and_r(live, t29);
	let mut t31: [uint32x4_t; 8] = t29;
	if any(&t30) {
		let t32 = i9225d9aea2f3d601(l, lid0, t30, x0b, x0i);
		let t33 = splat(16u32);
		let t34 = cle_r(t32, t33);
		t31 = bsl_r(t30, t34, t31);
	}
	res = t31;
	return res;
}

/// `kill_place_pass`.
#[inline(never)]
pub(super) unsafe fn i5409ea1fad2bcd55(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16], x2: u32, x3: [uint32x4_t; 16], x4: [uint32x4_t; 8], x5: [uint32x4_t; 8], x6: [uint32x4_t; 8], x7: [uint32x4_t; 8]) {
	let [mut x8, mut x9] = [[Z; 8]; 2];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(x2);
	x8 = i2f55bcabb67d7702(l, lid0, live, x1, t0, x4, x5);
	let t1 = splat(x2);
	x9 = i7576c41317915b29(l, lid0, live, x1, t1, x4, x5);
	let t2 = splat(4u32);
	let t3 = mul_r(t2, x7);
	let t4 = add_r(x8, t3);
	let t5: [uint32x4_t; 8] = lo(t4);
	let t6 = add64(x3, cat_w(t5, [Z; 8]));
	let t7 = lda_u32(t6, live);
	let t8 = add64(x1, splat64(((x2) as u64)));
	let t9 = lda_u32(t8, live);
	let t10 = i489f17ca95a00782(l, lid0, live, x0b, x0i, x3, x8, x6, t9, x7);
	let t11 = mul_r(t2, t10);
	let t12 = add_r(x9, t11);
	let t13: [uint32x4_t; 8] = lo(t12);
	let t14 = add64(x3, cat_w(t13, [Z; 8]));
	sta_u32(t14, live, t7);
}

/// `sw_of`.
#[inline(never)]
pub(super) unsafe fn i543239df0bdaf391(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [[u8; 40]; 32] {
	let mut x3_36: u32 = 0;
	let [mut x4, mut x5, mut x3_8, mut x3_12, mut x3_16, mut x3_20, mut x3_24, mut x3_28, mut x3_32] = [[Z; 8]; 9];
	let mut x3_0 = [Z; 16];
	let mut live = k;
	let mut res: [[u8; 40]; 32] = [[0u8; 40]; 32];
	if !any(&live) { return res; }
	x3_0 = x0;
	let t0 = addrs_w(x3_0, live);
	let t1 = splat(320u32);
	let t2 = i496d2f7bebc13b53(l, lid0, live, t1);
	let t3 = splat(4194304u32);
	x4 = add_r(t2, t3);
	let t4 = splat(64u32);
	let t5 = add_r(x1, t4);
	let t6 = splat(1u32);
	let t7 = sub_r(t5, t6);
	x5 = core::array::from_fn(|r| vshlq_u32(t7[r], vdupq_n_s32(-6)));
	x3_8 = x4;
	let t8 = splat(8u32);
	let t9 = mul_r(t8, x1);
	let t10 = add_r(x4, t9);
	x4 = i496d2f7bebc13b53(l, lid0, live, t10);
	x3_12 = x4;
	let t11 = add_r(x5, t6);
	let t12 = mul_r(t8, t11);
	let t13 = add_r(x4, t12);
	x4 = i496d2f7bebc13b53(l, lid0, live, t13);
	x3_16 = x4;
	let t14 = i8ade7bc3d5575d9c(l, lid0, live, x1);
	let t15 = splat(16u32);
	let t16 = mul_r(t15, t14);
	let t17 = add_r(x4, t16);
	x4 = i496d2f7bebc13b53(l, lid0, live, t17);
	x3_20 = x4;
	let t18 = mul_r(t8, x2);
	let t19 = add_r(x4, t18);
	x4 = i496d2f7bebc13b53(l, lid0, live, t19);
	x3_24 = x4;
	let t20 = splat(4u32);
	let t21 = mul_r(t20, x2);
	let t22 = add_r(x4, t21);
	x4 = i496d2f7bebc13b53(l, lid0, live, t22);
	x3_28 = x4;
	let t23 = mul_r(t20, x2);
	let t24 = add_r(x4, t23);
	x4 = i496d2f7bebc13b53(l, lid0, live, t24);
	x3_32 = x4;
	let mut t25 = [[0u8; 40]; 32];
	let t26 = words16(x3_0);
	let t27 = words8(x3_8);
	let t28 = words8(x3_12);
	let t29 = words8(x3_16);
	let t30 = words8(x3_20);
	let t31 = words8(x3_24);
	let t32 = words8(x3_28);
	let t33 = words8(x3_32);
	for j in 0..32 { (t25[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned((((t26[32 + j] as u64) << 32 | t26[j] as u64) as usize as *const u8)); (t25[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t27[j]); (t25[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t28[j]); (t25[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t29[j]); (t25[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t30[j]); (t25[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t31[j]); (t25[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t32[j]); (t25[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t33[j]); (t25[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(x3_36); }
	for j in 0..32 { { res[j] = (((t25.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(40)) as *const [u8; 40]).read_unaligned(); } }
	return res;
}

/// `rr_first`.
#[inline(never)]
pub(super) unsafe fn i5475825ebef91c59(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(8u64));
	let t1 = lda_u64(t0, live);
	let t2 = add64(x0, splat64(32u64));
	res = i70cef796b79cf454(l, lid0, live, t1, t2, x1);
	return res;
}

/// `cand_id`.
#[inline(never)]
pub(super) unsafe fn i547a4a67a41f0f15(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1b: *const u8, x1i: u32, mut x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x3, mut x5, mut x6, mut x7, mut x4_40] = [[Z; 8]; 5];
	let mut x4_16 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8((x1b).wrapping_add((20u64) as usize) as *const u8, t1, 24);
	let t3 = tst_r(t2, t2);
	let t4 = and_r(t3, live);
	if any(&t4) {
		res = x2;
		return res;
	}
	let t5 = ix_on(live, t0);
	let t6 = ld_u32((x1b).wrapping_add((12u64) as usize) as *const u8, t5, 24);
	let t7 = ix_on(live, t0);
	let t8 = ld_u32((x1b).wrapping_add((8u64) as usize) as *const u8, t7, 24);
	let t9 = sub_r(t6, t8);
	let t10 = clt_r(x2, t9);
	let t11 = and_r(live, t10);
	if any(&t11) {
		let t12 = ix_on(t11, t0);
		let t13 = ld_u32((x1b).wrapping_add((8u64) as usize) as *const u8, t12, 24);
		let t14 = add_r(t13, x2);
		res = bsl_r(t11, t14, res);
		live = bic_r(live, t11);
	}
	if any(&live) {
		let t15 = ix_on(live, t0);
		let t16 = ld_u32((x1b).wrapping_add((12u64) as usize) as *const u8, t15, 24);
		let t17 = ix_on(live, t0);
		let t18 = ld_u32((x1b).wrapping_add((8u64) as usize) as *const u8, t17, 24);
		let t19 = sub_r(t16, t18);
		x2 = sub_r(x2, t19);
		let t20 = ix_on(live, t0);
		x3 = ld_u32((x1b).wrapping_add((4u64) as usize) as *const u8, t20, 24);
		let mut t21 = live;
		loop {
			// Lanes part: each its own rounds.
			let t22 = ix_on(t21, t0);
			let t23 = ld_u32(x1b as *const u8, t22, 24);
			let t24 = cne_r(x3, t23);
			let t25 = splat(4294967295u32);
			let t26 = cne_r(x3, t25);
			let t27 = and_r(t24, t26);
			t21 = and_r(t21, t27);
			if !(any(&t21)) { break; }
			let t28 = splat64(((arg0) as usize as u64));
			let t29 = if8422deec4cd9356(l, lid0, t21, t28, x3);
			let t30 = iota(0u32);
			let t31 = ix_on(t21, t30);
			x4_16 = ld_u64((t29.as_ptr() as *const u8).wrapping_add(16) as *const u8, t31, 64);
			let t32 = addrs_w(x4_16, t21);
			let t33 = ix_on(t21, t30);
			x4_40 = ld_u32((t29.as_ptr() as *const u8).wrapping_add(40) as *const u8, t33, 64);
			x5 = i37fe9192d745a96a(l, lid0, t21, x4_16);
			let t34 = ic9090804ad4f297b(l, lid0, t21, x4_16);
			x6 = sub_r(t34, x5);
			let t35 = clt_r(x2, x6);
			let t36 = and_r(t21, t35);
			if any(&t36) {
				let t37 = add_r(x5, x2);
				let t38 = splat(1u32);
				let t39 = i4eb437be4f5090a7(l, lid0, t36, x4_16, t37, t38);
				x7 = lo(t39);
				let t40 = ix_on(t36, t0);
				let t41 = ld_u32((x1b).wrapping_add((8u64) as usize) as *const u8, t40, 24);
				let t42 = clt_r(x7, t41);
				let mut t43 = [Z; 8];
				let t44 = and_r(t36, t42);
				let t45 = bic_r(t36, t42);
				{
					t43 = bsl_r(t44, x7, t43);
				}
				{
					t43 = bsl_r(t45, t25, t43);
				}
				res = bsl_r(t36, t43, res);
				live = bic_r(live, t36);
			}
			let t46 = and_r(t21, live);
			if any(&t46) {
				x2 = sub_r(x2, x6);
				x3 = x4_40;
			}
			let t47 = and_r(t21, live);
			t21 = and_r(t21, live);
		}
		if any(&live) {
			let t48 = splat(4294967295u32);
			res = bsl_r(live, t48, res);
			live = bic_r(live, live);
		}
	}
	res
}

/// `clif_f16_end`.
#[inline(never)]
pub(super) unsafe fn i54aefff6a36a50e7(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = ibe6b9862bcfdec7a(l, lid0, live, x0, x1, x2);
	let t0 = i515454e9892ac8e5(l, lid0, live, x0, x1, x2);
	let t1 = iea075fc73dd7856a(l, lid0, live, t0, x3);
	let t2 = add64(x1, splat64(((((92u32).checked_div(4u32).unwrap_or(0)) as u64)).wrapping_mul(4u64)));
	let t3 = lda_u32(t2, live);
	res = ic66877c3eb8a5d9c(l, lid0, live, t1, t3);
	return res;
}

/// `delta_touch`.
#[inline(always)]
pub(super) unsafe fn i54d201653c56da02(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u32) {
	let mut live = k;
	let t0 = ne64(x0, splat64(0u64));
	let t1 = and_r(live, t0);
	{
		let t2 = splat(x1);
		let t3 = i80271ceade114d9a(l, lid0, t1, x0, t2);
	}
}

/// `layer_get`.
#[inline(never)]
pub(super) unsafe fn i54e62b1a024ac89f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64((x0b).wrapping_add((56u64) as usize) as *const u8, t1, 64);
	if06e3cdc13152cc3(l, lid0, live, t2, 1u32);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b as *const u8, t3, 64);
	res = i4eb437be4f5090a7(l, lid0, live, t4, x1, x2);
	return res;
}

/// `clif_col_get`.
#[inline(never)]
pub(super) unsafe fn i54f647d33e7c55bc(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x27: u64 = 0;
	let mut x58: u32 = 0;
	let mut x59: u32 = 0;
	let [mut x5, mut x6, mut x12, mut x14, mut x18, mut x19, mut x20, mut x42, mut x45, mut x48, mut x49, mut x50, mut x52, mut x57, mut x60, mut x61, mut x62, mut x63, mut x64, mut x68, mut x69, mut x70, mut x71, mut x72, mut x73, mut x74, mut x75, mut x79] = [[Z; 8]; 28];
	let [mut x4, mut x7, mut x8, mut x9, mut x10, mut x11, mut x13, mut x15, mut x16, mut x17, mut x21, mut x22, mut x23, mut x24, mut x25, mut x26, mut x28, mut x29, mut x30, mut x31, mut x32, mut x33, mut x34, mut x35, mut x36, mut x37, mut x38, mut x39, mut x40, mut x41, mut x43, mut x44, mut x46, mut x47, mut x51, mut x53, mut x54, mut x55, mut x56, mut x65, mut x66, mut x67, mut x76, mut x77, mut x78, mut x80, mut x81, mut x82, mut x83, mut x84, mut x85, mut x86, mut x87, mut x88] = [[Z; 16]; 54];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = splat64(0u64);
	x4 = t0;
	let t1 = [Z; 8];
	x5 = t1;
	x6 = t1;
	x7 = t0;
	x8 = t0;
	x9 = t0;
	x10 = t0;
	x11 = t0;
	x12 = t1;
	x13 = t0;
	x14 = t1;
	x15 = t0;
	x16 = t0;
	x17 = t0;
	x18 = t1;
	x19 = t1;
	x20 = t1;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	x21 = cat_w(lo(x5), [Z; 8]);
	x22 = cat_w(lo(x6), [Z; 8]);
	let t2: [uint32x4_t; 8] = lo(x21);
	let t3 = splat(63u32);
	let t4 = and_r(t2, t3);
	let t5: [uint32x4_t; 8] = lo(t4);
	x23 = shrv64(x22, t5);
	x24 = add64(x23, splat64(1u64));
	let t6 = i9dbcb51de1196870(l, lid0, live, x24);
	x25 = cat_w(lo(t6), [Z; 8]);
	x26 = sub64(splat64(63u64), x25);
	x27 = 1u64;
	let t7: [uint32x4_t; 8] = lo(x26);
	let t8 = and_r(t7, t3);
	let t9: [uint32x4_t; 8] = lo(t8);
	x28 = shlv64(splat64(x27), t9);
	x29 = add64(x28, splat64(18446744073709551615u64));
	let t10: [uint32x4_t; 8] = lo(x21);
	let t11 = and_r(t10, t3);
	let t12: [uint32x4_t; 8] = lo(t11);
	x30 = shlv64(x29, t12);
	x31 = sub64(x22, x30);
	x32 = add64(x21, x26);
	x33 = add64(x32, splat64(18446744073709551614u64));
	let t13: [uint32x4_t; 8] = lo(x33);
	let t14 = and_r(t13, t3);
	let t15: [uint32x4_t; 8] = lo(t14);
	x34 = shrv64(x31, t15);
	x35 = shl64(x26, ((2u64) as u32));
	x36 = add64(x35, x34);
	let t16: [uint32x4_t; 8] = lo(x33);
	let t17 = and_r(t16, t3);
	let t18: [uint32x4_t; 8] = lo(t17);
	x37 = shlv64(splat64(x27), t18);
	x38 = add64(x37, splat64(18446744073709551615u64));
	x7 = and_r(x31, x38);
	x39 = shl64(x36, ((3u64) as u32));
	x40 = add64(x4, x39);
	let t19 = add64(x40, splat64(8u64));
	let t20 = add64(x0, t19);
	x8 = lda_u64(t20, live);
	let t21 = splat(1u32);
	let t22 = and_r(lo(x8), t21);
	x41 = cat_w(lo(t22), [Z; 8]);
	let t23 = ne64(x41, splat64(0u64));
	x42 = core::array::from_fn(|r| vshrq_n_u32::<31>(t23[r]));
	let t24 = splat(((0i32) as u32));
	let t25 = cne_r(x42, t24);
	let t26 = and_r(t25, live);
	if any(&t26) {
		x43 = and_r(x8, splat64(18446744073709551614u64));
		x44 = add64(x4, x43);
		x45 = lo(x7);
		x46 = ibb283a7d1b7c284f(l, lid0, live, x0, x44, x45);
		x47 = x46;
		x9 = x47;
	} else {
		let t27 = add64(x0, x4);
		x48 = lda_u32(t27, live);
		x10 = i8f7e2b042a67635c(l, lid0, live, x0, x4, x5, x6);
		let t28 = splat(4u32);
		let t29 = ceq_r(x48, t28);
		x49 = core::array::from_fn(|r| vshrq_n_u32::<31>(t29[r]));
		let t30 = cne_r(x49, t24);
		let t31 = and_r(t30, live);
		if any(&t31) {
			let t32 = add64(x0, x10);
			x12 = lda_u32(t32, live);
			x13 = cat_w(lo(x12), [Z; 8]);
			let t33 = add64(x4, splat64(4u64));
			let t34 = add64(x0, t33);
			x14 = lda_u32(t34, live);
			let t35 = ceq_r(x14, t1);
			x50 = core::array::from_fn(|r| vshrq_n_u32::<31>(t35[r]));
			let t36 = cne_r(x50, t24);
			let t37 = and_r(t36, live);
			if any(&t37) {
				x51 = x13;
				x15 = x51;
			} else {
				let t38 = splat(((18446744071562067968u64) as u32));
				let t39 = ceq_r(x14, t38);
				x52 = core::array::from_fn(|r| vshrq_n_u32::<31>(t39[r]));
				let t40 = cne_r(x52, t24);
				let t41 = and_r(t40, live);
				if any(&t41) {
					x53 = sx64(x12);
					x54 = x53;
					x16 = x54;
				} else {
					x55 = sx64(x14);
					x56 = shl64(x55, ((3u64) as u32));
					x17 = add64(x4, x56);
					let t42 = add64(x0, x17);
					x57 = lda_u32(t42, live);
					x58 = 0u32;
					x59 = x58;
					x60 = x57;
					x18 = splat(x59);
					x19 = x60;
					't43: loop {
						if !(((1i32) != 0)) { break; }
						't44: {
							let t45 = clt_r(x18, x19);
							x61 = core::array::from_fn(|r| vshrq_n_u32::<31>(t45[r]));
							let t46 = cne_r(x61, t24);
							let t47 = and_r(t46, live);
							if any(&t47) {
								x62 = sub_r(x19, x18);
								x63 = core::array::from_fn(|r| vshlq_u32(x62[r], vnegq_s32(vdupq_n_s32(((1u32) & 31) as i32))));
								x64 = add_r(x18, x63);
								x65 = cat_w(lo(x64), [Z; 8]);
								x66 = shl64(x65, ((3u64) as u32));
								x67 = add64(x17, x66);
								let t48 = add64(x67, splat64(8u64));
								let t49 = add64(x0, t48);
								x68 = lda_u32(t49, live);
								let t50 = cle_r(x68, x6);
								x69 = core::array::from_fn(|r| vshrq_n_u32::<31>(t50[r]));
								x70 = add_r(x64, t21);
								let t51 = cne_r(x69, t24);
								let mut t52 = [Z; 8];
								let t53 = and_r(live, t51);
								let t54 = bic_r(live, t51);
								{
									t52 = bsl_r(t53, x70, t52);
								}
								{
									t52 = bsl_r(t54, x18, t52);
								}
								x71 = t52;
								let t55 = cne_r(x69, t24);
								let mut t56 = [Z; 8];
								let t57 = and_r(live, t55);
								let t58 = bic_r(live, t55);
								{
									t56 = bsl_r(t57, x19, t56);
								}
								{
									t56 = bsl_r(t58, x64, t56);
								}
								x72 = t56;
								x73 = x71;
								x74 = x72;
								x18 = x73;
								x19 = x74;
								break 't44;
							} else {
								x75 = x18;
								x20 = x75;
								break 't43;
							}
						}
					}
					x76 = cat_w(lo(x20), [Z; 8]);
					x77 = shl64(x76, ((3u64) as u32));
					x78 = add64(x17, x77);
					let t59 = add64(x78, splat64(4u64));
					let t60 = add64(x0, t59);
					x79 = lda_u32(t60, live);
					x80 = cat_w(lo(x79), [Z; 8]);
					x81 = shl64(x80, ((32u64) as u32));
					x82 = orr_r(x81, x13);
					x83 = x82;
					x16 = x83;
				}
				x84 = x16;
				x15 = x84;
			}
			x85 = x15;
			x11 = x85;
		} else {
			let t61 = add64(x0, x10);
			x86 = lda_u64(t61, live);
			x87 = x86;
			x11 = x87;
		}
		x88 = x11;
		x9 = x88;
	}
	res = x9;
	return res;
}

/// `rel_create`.
#[inline(never)]
pub(super) unsafe fn i5697a6233616afa8(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], arg5: *const u8, x2: u32, x3b: *const u8, x3i: u32, x4: [uint32x4_t; 8], x5: [uint32x4_t; 8], x6: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x9: u32 = 0;
	let [mut x7, mut x8, mut x10] = [[Z; 8]; 3];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat(1u32);
	let t1 = add_r(x4, t0);
	let t2 = splat(776u32);
	let t3 = mul_r(t1, t2);
	let t4 = splat(256u32);
	x7 = add_r(t4, t3);
	let t5 = splat(64u32);
	x8 = i97468fdabc6304b3(l, lid0, live, arg5, x2, x7, t5);
	let t6 = splat(4294967295u32);
	let t7 = ceq_r(x8, t6);
	let t8 = and_r(live, t7);
	{
		res = bsl_r(t8, t6, res);
		live = bic_r(live, t8);
	}
	if any(&live) {
		x9 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			let t9 = splat(x9);
			let t10 = clt_r(t9, x7);
			let t11 = and_r(t10, live);
			if !(any(&t11)) { break; }
			let t12 = splat(x9);
			let t13 = add_r(x8, t12);
			let t14: [uint32x4_t; 8] = lo(t13);
			let t15 = add64(x0, cat_w(t14, [Z; 8]));
			let t16 = splat64(0u64);
			sta_u64(t15, live, t16);
			x9 = (x9).wrapping_add(8u32);
		}
		let t17 = [Z; 8];
		let t18 = add_r(x8, t17);
		let t19: [uint32x4_t; 8] = lo(t18);
		let t20 = add64(x0, cat_w(t19, [Z; 8]));
		sta_u32(t20, live, x4);
		let t21 = splat(208u32);
		let t22 = add_r(x8, t21);
		let t23: [uint32x4_t; 8] = lo(t22);
		let t24 = add64(x0, cat_w(t23, [Z; 8]));
		sta_u32(t24, live, t6);
		let t25 = ceq_r(x5, t6);
		let mut t26 = [Z; 8];
		let t27 = and_r(live, t25);
		let t28 = bic_r(live, t25);
		{
			t26 = bsl_r(t27, t17, t26);
		}
		{
			t26 = bsl_r(t28, x5, t26);
		}
		let t29: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t26[r], vdupq_n_u32(65535)));
		let t30: [uint32x4_t; 8] = lo(x8);
		let t31 = add64(x0, cat_w(t30, [Z; 8]));
		let t32 = add64(t31, splat64(16u64));
		sta_u16(t32, live, t29);
		let t33 = ceq_r(x5, t6);
		let mut t34 = [Z; 8];
		let t35 = and_r(live, t33);
		let t36 = bic_r(live, t33);
		{
			t34 = bsl_r(t35, t17, t34);
		}
		{
			t34 = bsl_r(t36, t0, t34);
		}
		let t37 = splat(32u32);
		let t38 = add_r(x8, t37);
		let t39: [uint32x4_t; 8] = lo(t38);
		let t40 = add64(x0, cat_w(t39, [Z; 8]));
		sta_u32(t40, live, t34);
		let t41 = splat(40u32);
		let t42 = add_r(x8, t41);
		let t43 = add_r(x8, t4);
		let t44 = i826d5347f511e7c5(l, lid0, live, x6);
		let t45 = iota(x3i);
		let t46: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t45[r], vdupq_n_u32(24)));
		let t47: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t45[r], vdupq_n_u32(24)));
		let t48 = cat_w(lo(t46), lo(t47));
		let t49 = add64(splat64(((x3b) as usize as u64)), t48);
		let t50 = cat_w(lo(t49), hi(t49));
		i9a96693cefb47d7c(l, lid0, live, x0, t42, t43, t50, x4, t44);
		x10 = t17;
		x10 = splat(4u32);
		let t51 = splat(72u32);
		let t52 = add_r(x8, t51);
		let t53 = add_r(x8, t4);
		let t54 = mul_r(x4, t2);
		let t55 = add_r(t53, t54);
		ie67d6ae9156e5323(l, lid0, live, x0, t52, t55, &mut x10, t0, 6u32);
		res = bsl_r(live, x8, res);
		live = bic_r(live, live);
	}
	res
}

/// `probe_open`.
#[inline(never)]
pub(super) unsafe fn i56e3238fecf6bda1(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) {
	let mut x2: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6] = [[Z; 8]; 4];
	let mut x7 = [Z; 16];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = addrs_w(x0, live);
	let t1 = ldj_u64(|j| (t0[j] as *const u8) as *const u8);
	let t2 = i6521578ba54439a8(l, lid0, live, t1, x1);
	let t3 = add64(x0, splat64(8u64));
	let t4: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((8u64) as u64 as usize));
	let t5 = words16(t3);
	let t6 = words8(live);
	for j in 0..32 { if t6[j] != 0 { core::ptr::copy(((t2.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(64)), (((t5[32 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8) as *mut u8, 64); } }
	let t7 = add64(x0, splat64(84u64));
	let t8: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((84u64) as u64 as usize));
	sta_u32(t7, live, x1);
	let t9 = iota(0u32);
	let t10 = ix_on(live, t9);
	let t11 = ld_u32(((t2.as_ptr() as *const u8)).wrapping_add((40u64) as usize) as *const u8, t10, 64);
	let t12 = add64(x0, splat64(88u64));
	let t13: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((88u64) as u64 as usize));
	sta_u32(t12, live, t11);
	let t14 = ix_on(live, t9);
	let t15 = ld_u32(((t2.as_ptr() as *const u8)).wrapping_add((32u64) as usize) as *const u8, t14, 64);
	let t16 = add64(x0, splat64(104u64));
	let t17: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((104u64) as u64 as usize));
	sta_u32(t16, live, t15);
	let t18 = ix_on(live, t9);
	let t19 = ld_u32(((t2.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t18, 64);
	let t20 = add64(x0, splat64(108u64));
	let t21: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((108u64) as u64 as usize));
	sta_u32(t20, live, t19);
	let t22 = add64(x0, splat64(96u64));
	let t23: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((96u64) as u64 as usize));
	let t24 = splat(2u32);
	sta_u32(t22, live, t24);
	let t25 = ix_on(live, t9);
	let t26 = ld_u32(((t2.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t25, 64);
	let t27 = ix_on(live, t9);
	let t28 = ld_u32(((t2.as_ptr() as *const u8)).wrapping_add((32u64) as usize) as *const u8, t27, 64);
	let t29 = ceq_r(t26, t28);
	let t30 = and_r(live, t29);
	{
		live = bic_r(live, t30);
	}
	if any(&live) {
		let t31 = ix_on(live, t9);
		let t32 = ld_u64(((t2.as_ptr() as *const u8)).wrapping_add((24u64) as usize) as *const u8, t31, 64);
		let t33 = add64(t32, splat64(0u64));
		let t34 = lda_u8(t33, live);
		let t35 = add64(x0, splat64(92u64));
		let t36: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((92u64) as u64 as usize));
		let t37 = ldj_u32(|j| (t36[j] as *const u8) as *const u8);
		let t38 = ceq_r(t34, t37);
		let t39 = and_r(live, t38);
		if any(&t39) {
			let t40 = ix_on(t39, t9);
			x3 = ld_u32(((t2.as_ptr() as *const u8)).wrapping_add((32u64) as usize) as *const u8, t40, 64);
			let t41 = ix_on(t39, t9);
			x4 = ld_u32(((t2.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t41, 64);
			let mut t42 = t39;
			loop {
				// Lanes part: each its own rounds.
				let t43 = clt_r(x3, x4);
				t42 = and_r(t42, t43);
				if !(any(&t42)) { break; }
				let t44 = add_r(x3, x4);
				x5 = core::array::from_fn(|r| vshlq_u32(t44[r], vdupq_n_s32(-1)));
				let t45 = add64(x0, splat64(92u64));
				let t46: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((92u64) as u64 as usize));
				let t47 = ldj_u32(|j| (t46[j] as *const u8) as *const u8);
				let t48 = i686f236bf213656d(l, lid0, t42, (t2.as_ptr() as *const u8), 0u32, x5, t47);
				let t49 = add64(x0, splat64(72u64));
				let t50: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((72u64) as u64 as usize));
				let t51 = ldj_u64(|j| (t50[j] as *const u8) as *const u8);
				let t52 = lt64s(t48, t51);
				let t53 = and_r(t42, t52);
				{
					let t54 = splat(1u32);
					let t55 = add_r(x5, t54);
					x3 = bsl_r(t53, t55, x3);
				}
				let t56 = bic_r(t42, t52);
				{
					x4 = bsl_r(t56, x5, x4);
				}
			}
			let t57 = add64(x0, splat64(96u64));
			let t58: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((96u64) as u64 as usize));
			let t59 = [Z; 8];
			sta_u32(t57, t39, t59);
			let t60 = add64(x0, splat64(104u64));
			let t61: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((104u64) as u64 as usize));
			sta_u32(t60, t39, x3);
			live = bic_r(live, t39);
		}
		if any(&live) {
			let t62 = add64(x0, splat64(92u64));
			let t63: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((92u64) as u64 as usize));
			let t64 = ldj_u32(|j| (t63[j] as *const u8) as *const u8);
			x6 = ib7bbebdcc82f8fe6(l, lid0, live, (t2.as_ptr() as *const u8), 0u32, t64);
			let t65 = splat(4294967295u32);
			let t66 = ceq_r(x6, t65);
			let t67 = and_r(live, t66);
			{
				live = bic_r(live, t67);
			}
			if any(&live) {
				let t68 = ix_on(live, t9);
				let t69 = ld_u64((t2.as_ptr() as *const u8) as *const u8, t68, 64);
				let t70 = ix_on(live, t9);
				let t71 = ld_u64((t2.as_ptr() as *const u8) as *const u8, t70, 64);
				let t72 = add64(x0, splat64(72u64));
				let t73: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((72u64) as u64 as usize));
				let t74 = ldj_u64(|j| (t73[j] as *const u8) as *const u8);
				let t75 = splat64(2611923443488327891u64);
				let t76 = i3a185f5d84a3618b(l, lid0, live, t71, 0u64, t75, t74);
				x7 = ic15f29c3462690ea(l, lid0, live, t69, 0u64, x6, t76);
				let t77 = add64(x0, splat64(96u64));
				let t78: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((96u64) as u64 as usize));
				let t79 = splat(1u32);
				sta_u32(t77, live, t79);
				let t80 = add64(x0, splat64(100u64));
				let t81: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((100u64) as u64 as usize));
				sta_u32(t80, live, x6);
				let t82 = shr64(x7, ((32u64) as u32));
				let t83: [uint32x4_t; 8] = lo(t82);
				let t84 = add64(x0, splat64(104u64));
				let t85: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((104u64) as u64 as usize));
				sta_u32(t84, live, t83);
				let t86 = add64(x0, splat64(104u64));
				let t87: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((104u64) as u64 as usize));
				let t88 = ldj_u32(|j| (t87[j] as *const u8) as *const u8);
				let t89: [uint32x4_t; 8] = lo(x7);
				let t90 = add_r(t88, t89);
				let t91 = add64(x0, splat64(108u64));
				let t92: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((108u64) as u64 as usize));
				sta_u32(t91, live, t90);
			}
		}
	}
}

/// `row_is`.
#[inline(never)]
pub(super) unsafe fn i56ebe500d6802650(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x4: u32 = 0;
	let mut x5 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	x4 = 0u32;
	x5 = i9225d9aea2f3d601(l, lid0, live, x0b, x0i);
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = splat(x4);
		let t2 = clt_r(t1, x5);
		t0 = and_r(t0, t2);
		if !(any(&t0)) { break; }
		let t3 = splat(x4);
		let t4 = i54e62b1a024ac89f(l, lid0, t0, x1b, x1i, x2, t3);
		let t5 = splat(x4);
		let t6 = ied49d28601f98cf4(l, lid0, t0, x0b, x0i, x3, t5);
		let t7 = ne64(t4, t6);
		let t8 = and_r(t0, t7);
		{
			let t9 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
			res = bsl_r(t8, t9, res);
			live = bic_r(live, t8);
		}
		let t10 = and_r(t0, live);
		let t11 = x4;
		x4 = (x4).wrapping_add(1u32);
		t0 = and_r(t0, live);
	}
	if any(&live) {
		let t12 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(live, t12, res);
		live = bic_r(live, live);
	}
	res
}

/// `parts_put`.
#[inline(always)]
pub(super) unsafe fn i570362f56da570fd(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 16]) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(8u32);
	let t1 = mul_r(t0, x1);
	let t2 = splat(336u32);
	let t3 = add_r(t2, t1);
	let t4: [uint32x4_t; 8] = lo(t3);
	let t5 = add64(x0, cat_w(t4, [Z; 8]));
	sta_u64(t5, live, x2);
}

/// `phase_kill`.
#[inline(never)]
pub(super) unsafe fn i571d2f52b5c0385d(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8]) {
	let [mut x3, mut x4, mut x5] = [[Z; 8]; 3];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 64);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32((x1b).wrapping_add((36u64) as usize) as *const u8, t3, 64);
	let t5 = splat(4u32);
	let t6 = mul_r(t5, x2);
	let t7 = add_r(t4, t6);
	let t8: [uint32x4_t; 8] = lo(t7);
	let t9 = add64(t2, cat_w(t8, [Z; 8]));
	x3 = lda_u32(t9, live);
	let t10 = iota(x0i);
	let t11 = ix_on(live, t10);
	let t12 = ld_u32((x0b).wrapping_add((32u64) as usize) as *const u8, t11, 40);
	x4 = ib4c95bf2723d1eaf(l, lid0, live, x0b, x0i, t12, x3);
	let t13 = ix_on(live, t0);
	let t14 = ld_u64(x1b as *const u8, t13, 64);
	let t15 = ix_on(live, t0);
	let t16 = ld_u32((x1b).wrapping_add((40u64) as usize) as *const u8, t15, 64);
	let t17 = mul_r(t5, x2);
	let t18 = add_r(t16, t17);
	let t19: [uint32x4_t; 8] = lo(t18);
	let t20 = add64(t14, cat_w(t19, [Z; 8]));
	let t21 = lda_u32(t20, live);
	let t22 = splat(1u32);
	x5 = cne_r(t21, t22);
	let t23 = splat(4294967295u32);
	let t24 = ceq_r(x4, t23);
	let t25 = and_r(x5, t24);
	let t26 = and_r(live, t25);
	if any(&t26) {
		i271033618fbe2cdf(l, lid0, t26, x1b, x1i, 2u32);
	}
	let t27 = mvn_r(x5);
	let t28 = cne_r(x4, t23);
	let t29 = and_r(t27, t28);
	let t30 = and_r(live, t29);
	if any(&t30) {
		i271033618fbe2cdf(l, lid0, t30, x1b, x1i, 3u32);
	}
	let mut t31 = [Z; 8];
	let t32 = and_r(live, x5);
	let t33 = bic_r(live, x5);
	{
		t31 = bsl_r(t32, x4, t31);
	}
	{
		t31 = bsl_r(t33, t23, t31);
	}
	let t34 = ix_on(live, t0);
	let t35 = ld_u64(x1b as *const u8, t34, 64);
	let t36 = ix_on(live, t0);
	let t37 = ld_u32((x1b).wrapping_add((44u64) as usize) as *const u8, t36, 64);
	let t38 = mul_r(t5, x2);
	let t39 = add_r(t37, t38);
	let t40: [uint32x4_t; 8] = lo(t39);
	let t41 = add64(t35, cat_w(t40, [Z; 8]));
	sta_u32(t41, live, t31);
}

/// `cache_find`.
#[inline(never)]
pub(super) unsafe fn i578a72d0272711d8(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let [mut x4, mut x5, mut x6, mut x7] = [[Z; 8]; 4];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x4 = i957dd3e86c77cd55(l, lid0, live, x0);
	let t0 = [Z; 8];
	let t1 = ceq_r(x4, t0);
	let t2 = and_r(live, t1);
	{
		let t3 = splat(4294967295u32);
		res = bsl_r(t2, t3, res);
		live = bic_r(live, t2);
	}
	if any(&live) {
		x5 = i8d3a53570ff4dfc9(l, lid0, live, x0);
		let t4 = i35994010f9e71581(l, lid0, live, x1, x2, x3);
		let t5 = splat(1u32);
		let t6 = sub_r(x4, t5);
		x6 = and_r(t4, t6);
		let mut t7 = live;
		loop {
			// Lanes part: each its own rounds.
			let t8 = splat(if true { u32::MAX } else { 0 });
			t7 = and_r(t7, t8);
			if !(any(&t7)) { break; }
			let t9 = splat(4u32);
			let t10 = mul_r(t9, x6);
			let t11 = add_r(x5, t10);
			let t12: [uint32x4_t; 8] = lo(t11);
			let t13 = add64(x0, cat_w(t12, [Z; 8]));
			x7 = lda_u32(t13, t7);
			let t14 = ceq_r(x7, t0);
			let t15 = and_r(t7, t14);
			{
				let t16 = splat(4294967295u32);
				res = bsl_r(t15, t16, res);
				live = bic_r(live, t15);
			}
			let t17 = and_r(t7, live);
			if any(&t17) {
				let t18 = i47985443d136476e(l, lid0, t17, x0, x7, x1, x2, x3);
				let t19 = and_r(t17, t18);
				{
					res = bsl_r(t19, x7, res);
					live = bic_r(live, t19);
				}
			}
			let t20 = and_r(t7, live);
			let t21 = add_r(x6, t5);
			let t22 = sub_r(x4, t5);
			x6 = and_r(t21, t22);
			t7 = and_r(t7, live);
		}
	}
	res
}

/// `consolidate_rowsout_items_inner`.
#[inline(never)]
pub(super) unsafe fn i5994a069c25d00ce(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t0 = iota(gid0);
		let t1 = [Z; 8];
		let t2 = cne_r(t0, t1);
		let t3 = and_r(live, t2);
		{
			live = bic_r(live, t3);
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t4: bool = (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
				if t4 {
					let t5 = i1cf5822ae9a62d6d(l, lid0, live, x9);
					t4 = !(t5);
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t11 = ie5bb49ca752ca7b8(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			ia8785de5dfb9ce94(l, lid0, live, arg5, x3);
		}
	}
}

/// `k0_pass_place_inner`.
#[inline(never)]
pub(super) unsafe fn i59985d414c4a86b5(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x10 = [[0u8; 200]; 32];
	let mut x18 = [[0u8; 136]; 32];
	let mut x8: u32 = 0;
	let mut x19: u32 = 0;
	let [mut x7, mut x9, mut x11, mut x12, mut x13, mut x17] = [[Z; 8]; 6];
	let [mut x14, mut x15, mut x16] = [[Z; 16]; 3];
	let mut live = splat(u32::MAX);
	let t0 = [Z; 8];
	x7 = t0;
	let t1 = (gid0 >> 5);
	x8 = iee8b7f1c84c1c788(l, lid0, arg5, x3, t1, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = (arg1).wrapping_add((((((((x8).wrapping_mul(a0)) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg2 = (arg2).wrapping_add(((((((x8).wrapping_mul(a1)) as u64)) as u64 as usize as *const u8)) as usize);
	arg4 = (arg4).wrapping_add((((((((x8).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg5 = (arg5).wrapping_add((((((((x8).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	let t2 = splat(32u32);
	let t3 = mul_r(x7, t2);
	let t4 = iota(gid0);
	x9 = sub_r(t4, t3);
	let t5 = splat((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t6 = cge_r(x9, t5);
	let t7 = mvn_r(t6);
	let mut t8: [uint32x4_t; 8] = t6;
	if any(&t7) {
		let t9 = i1cf5822ae9a62d6d(l, lid0, t7, arg5);
		let t10 = splat(if t9 { u32::MAX } else { 0 });
		t8 = bsl_r(t7, t10, t8);
	}
	{
		live = bic_r(live, t8);
	}
	if any(&live) {
		x12 = splat(4294967295u32);
		let t11 = (x10.as_mut_ptr() as *const u8);
		x13 = iaf03e1f6f270ce3f(l, lid0, live, arg0, arg1, arg2, x9, t11, 0u32, &mut x11);
		let t12 = splat64(((arg0) as usize as u64));
		let t13 = splat((arg1.wrapping_add((2u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x14 = if7427150a26a82ee(l, lid0, live, t12, t13);
		let t14 = addrs_w(x14, live);
		x15 = i8e0ded937e120bda(l, lid0, live, arg0, arg2);
		let t15 = addrs_w(x15, live);
		let t16 = splat64(((arg0) as usize as u64));
		let t17 = splat((arg1.wrapping_add((13u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x16 = if7427150a26a82ee(l, lid0, live, t16, t17);
		let t18 = addrs_w(x16, live);
		x17 = ifa3c062e7d5a68c9(l, lid0, live, x15);
		let t19 = words8(live);
		for j in 0..32 { if t19[j] != 0 { core::ptr::write_bytes(((x18.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(136)) as *mut u8, 0, 136); } }
		let t20 = words8(live);
		for j in 0..32 { if t20[j] != 0 { core::ptr::write_bytes(((x18.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(136)) as *mut u8, 0, 32); } }
		let t21 = iota(0u32);
		let t22 = words8(t21);
		stj_u32(live, t0, |j| ((x18.as_mut_ptr() as *const u8) as *mut u8).add(t22[j] as usize * 136));
		let t23 = words8(live);
		for j in 0..32 { if t23[j] != 0 { core::ptr::write_bytes(((x18.as_mut_ptr() as *const u8).wrapping_add(32) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(136)) as *mut u8, 0, 32); } }
		let t24 = words8(t21);
		stj_u32(live, t0, |j| ((x18.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t24[j] as usize * 136));
		let t25 = words8(live);
		for j in 0..32 { if t25[j] != 0 { core::ptr::write_bytes(((x18.as_mut_ptr() as *const u8).wrapping_add(64) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(136)) as *mut u8, 0, 64); } }
		let t26 = splat64(0u64);
		let t27 = words8(t21);
		stj_u64(live, t26, |j| ((x18.as_mut_ptr() as *const u8).wrapping_add(64) as *mut u8).add(t27[j] as usize * 136));
		let t28 = splat(if ((1i32) != 0) { 1 } else { 0 });
		let t29 = words8(t21);
		stj_u8(live, t28, |j| ((x18.as_mut_ptr() as *const u8).wrapping_add(128) as *mut u8).add(t29[j] as usize * 136));
		let t30 = splat((((((arg2.wrapping_add(8u64 as usize) as *const i64).read_unaligned()) as i32)) as u32));
		let t31 = words8(t21);
		stj_u32(live, t30, |j| ((x18.as_mut_ptr() as *const u8).wrapping_add(132) as *mut u8).add(t31[j] as usize * 136));
		x19 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			if !(((x19) < (8u32))) { break; }
			let t32 = i3ca098e3b64bf091(l, lid0, live, x17);
			let t33 = splat(8u32);
			let t34 = mul_r(t33, x9);
			let t35 = splat(x19);
			let t36 = add_r(t34, t35);
			let t37 = splat(4u32);
			let t38 = mul_r(t37, t36);
			let t39 = add_r(t32, t38);
			let t40: [uint32x4_t; 8] = lo(t39);
			let t41 = add64(x14, cat_w(t40, [Z; 8]));
			let t42 = lda_u32(t41, live);
			let t43 = words8(t21);
			stj_u32(live, t42, |j| ((((x18.as_mut_ptr() as *const u8)).wrapping_add((32u64) as usize)).wrapping_add(((((x19) as u64)).wrapping_mul(4u64)) as usize) as *mut u8).add(t43[j] as usize * 136));
			let t44: u32 = (arg1.wrapping_add(((((4u32).wrapping_add(x19)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
			let t45 = splat64(((arg0) as usize as u64));
			let t46 = splat(t44);
			let t47 = if7427150a26a82ee(l, lid0, live, t45, t46);
			let t48 = words8(t21);
			stj_u64(live, t47, |j| ((((x18.as_mut_ptr() as *const u8)).wrapping_add((64u64) as usize)).wrapping_add(((((x19) as u64)).wrapping_mul(8u64)) as usize) as *mut u8).add(t48[j] as usize * 136));
			let t49 = x19;
			x19 = (x19).wrapping_add(1u32);
		}
		let t50 = (x10.as_mut_ptr() as *const u8);
		let t51 = (x18.as_mut_ptr() as *const u8);
		let t52 = i7f23467379c44067(l, lid0, live, t50, 0u32, t51, 0u32, x13, &mut x12);
	}
}

/// `keys_of`.
#[inline(never)]
pub(super) unsafe fn i59cad0beffe4ce0c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [[u8; 184]; 32] {
	let mut x1 = [[0u8; 184]; 32];
	let mut x4: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let [mut x2, mut x3, mut x5, mut x6] = [[Z; 8]; 4];
	let mut live = k;
	let mut res: [[u8; 184]; 32] = [[0u8; 184]; 32];
	if !any(&live) { return res; }
	let t0 = [Z; 8];
	let t1 = iota(0u32);
	let t2 = words8(t1);
	stj_u32(live, t0, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 184));
	x2 = i9225d9aea2f3d601(l, lid0, live, x0b, x0i);
	x3 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
	x4 = 0u32;
	let mut t3 = live;
	loop {
		// Lanes part: each its own rounds.
		let t4 = iota(x0i);
		let t5 = ix_on(t3, t4);
		let t6 = ld_u64((x0b).wrapping_add((16u64) as usize) as *const u8, t5, 40);
		let t7 = add64(t6, splat64(24u64));
		let t8 = lda_u32(t7, t3);
		let t9 = splat(x4);
		let t10 = clt_r(t9, t8);
		t3 = and_r(t3, t10);
		if !(any(&t3)) { break; }
		let t11 = ix_on(t3, t4);
		let t12 = ld_u64((x0b).wrapping_add((16u64) as usize) as *const u8, t11, 40);
		let t13 = ix_on(t3, t1);
		let t14 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t13, 184);
		let t15: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184)));
		let t16: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184)));
		let t17 = cat_w(lo(t15), lo(t16));
		let t18 = add64(splat64(((((x1.as_mut_ptr() as *const u8)).wrapping_add((24u64) as usize)) as usize as u64)), t17);
		let t19 = cat_w(lo(t18), hi(t18));
		let t20: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<5>(t14[r]));
		let t21: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<27>(t14[r]));
		let t22 = cat_w(t20, t21);
		let t23 = add64(t19, t22);
		x5 = i63e3ce03507d6cb5(l, lid0, t3, t12, x4, t23);
		x6 = ceq_r(x5, x2);
		x7 = 0u32;
		let mut t24 = t3;
		loop {
			// Lanes part: each its own rounds.
			let t25 = splat(x7);
			let t26 = clt_r(t25, x5);
			let t27 = and_r(t26, x6);
			t24 = and_r(t24, t27);
			if !(any(&t24)) { break; }
			let t28 = ix_on(t24, t1);
			let t29 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t28, 184);
			let t30: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184)));
			let t31: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184)));
			let t32 = cat_w(lo(t30), lo(t31));
			let t33 = add64(splat64(((((x1.as_mut_ptr() as *const u8)).wrapping_add((24u64) as usize)) as usize as u64)), t32);
			let t34 = cat_w(lo(t33), hi(t33));
			let t35: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<5>(t29[r]));
			let t36: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<27>(t29[r]));
			let t37 = cat_w(t35, t36);
			let t38 = add64(t34, t37);
			let t39 = add64(t38, splat64((((x7) as u64)).wrapping_mul(4u64)));
			let t40 = lda_u32(t39, t24);
			let t41 = splat(x7);
			let t42 = ceq_r(t40, t41);
			x6 = bsl_r(t24, t42, x6);
			let t43 = and_r(t24, live);
			let t44 = x7;
			x7 = (x7).wrapping_add(1u32);
		}
		let t45 = orr_r(x3, x6);
		x3 = bsl_r(t3, t45, x3);
		let t46 = ix_on(t3, t1);
		let t47 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t46, 184);
		let t48 = t47;
		let t49 = splat(1u32);
		let t50 = add_r(t47, t49);
		let t51 = words8(t1);
		stj_u32(t3, t50, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t51[j] as usize * 184));
		let t52: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184)));
		let t53: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184)));
		let t54 = cat_w(lo(t52), lo(t53));
		let t55 = add64(splat64(((((x1.as_mut_ptr() as *const u8)).wrapping_add((4u64) as usize)) as usize as u64)), t54);
		let t56 = cat_w(lo(t55), hi(t55));
		let t57: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t48[r]));
		let t58: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t48[r]));
		let t59 = cat_w(t57, t58);
		let t60 = add64(t56, t59);
		sta_u32(t60, t3, x5);
		let t61 = and_r(t3, live);
		let t62 = x4;
		x4 = (x4).wrapping_add(1u32);
	}
	let t63 = splat(8u32);
	let t64 = cle_r(x2, t63);
	let t65 = mvn_r(x3);
	let t66 = and_r(t64, t65);
	let t67 = and_r(live, t66);
	if any(&t67) {
		x8 = 0u32;
		let mut t68 = t67;
		loop {
			// Lanes part: each its own rounds.
			let t69 = splat(x8);
			let t70 = clt_r(t69, x2);
			t68 = and_r(t68, t70);
			if !(any(&t68)) { break; }
			let t71 = ix_on(t68, t1);
			let t72 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t71, 184);
			let t73: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184)));
			let t74: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184)));
			let t75 = cat_w(lo(t73), lo(t74));
			let t76 = add64(splat64(((((x1.as_mut_ptr() as *const u8)).wrapping_add((24u64) as usize)) as usize as u64)), t75);
			let t77 = cat_w(lo(t76), hi(t76));
			let t78: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<5>(t72[r]));
			let t79: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<27>(t72[r]));
			let t80 = cat_w(t78, t79);
			let t81 = add64(t77, t80);
			let t82 = add64(t81, splat64((((x8) as u64)).wrapping_mul(4u64)));
			let t83 = splat(x8);
			sta_u32(t82, t68, t83);
			let t84 = and_r(t68, live);
			let t85 = x8;
			x8 = (x8).wrapping_add(1u32);
		}
		let t86 = ix_on(t67, t1);
		let t87 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t86, 184);
		let t88 = t87;
		let t89 = splat(1u32);
		let t90 = add_r(t87, t89);
		let t91 = words8(t1);
		stj_u32(t67, t90, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t91[j] as usize * 184));
		let t92: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184)));
		let t93: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184)));
		let t94 = cat_w(lo(t92), lo(t93));
		let t95 = add64(splat64(((((x1.as_mut_ptr() as *const u8)).wrapping_add((4u64) as usize)) as usize as u64)), t94);
		let t96 = cat_w(lo(t95), hi(t95));
		let t97: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t88[r]));
		let t98: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t88[r]));
		let t99 = cat_w(t97, t98);
		let t100 = add64(t96, t99);
		sta_u32(t100, t67, x2);
	}
	for j in 0..32 { { res[j] = (((x1.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(184)) as *const [u8; 184]).read_unaligned(); } }
	return res;
}

/// `state_end`.
#[inline(never)]
pub(super) unsafe fn i5a9509c751126ca6(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if ((x1) == (4294967295u32)) {
		t0 = 0u32;
	} else {
		let t1 = splat64(((arg0) as usize as u64));
		let t2 = splat(x1);
		let t3 = if8422deec4cd9356(l, lid0, live, t1, t2);
		let t4 = iota(0u32);
		let t5 = ix_on(live, t4);
		let t6 = ld_u32(((t3.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t5, 64);
		let t7 = (bits(&live).trailing_zeros() as usize).min(31);
		let t8 = words8(t6);
		t0 = { let j = t7; t8[j] };
	}
	res = t0;
	return res;
}

/// `k0_pass_place_items_inner`.
#[inline(never)]
pub(super) unsafe fn i5ad97bedee7d0420(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t0 = iota(gid0);
		let t1 = [Z; 8];
		let t2 = cne_r(t0, t1);
		let t3 = and_r(live, t2);
		{
			live = bic_r(live, t3);
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t4: bool = (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
				if t4 {
					let t5 = i1cf5822ae9a62d6d(l, lid0, live, x9);
					t4 = !(t5);
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t11 = ica029dab74691ef8(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			ia8785de5dfb9ce94(l, lid0, live, arg5, x3);
		}
	}
}

/// `layer_part`.
#[inline(never)]
pub(super) unsafe fn i5aff97561a4d5c72(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let [mut x2, mut x3, mut x4, mut x5] = [[Z; 8]; 4];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64((x0b).wrapping_add((8u64) as usize) as *const u8, t1, 4160);
	x2 = i37fe9192d745a96a(l, lid0, live, t2);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64((x0b).wrapping_add((8u64) as usize) as *const u8, t3, 4160);
	x3 = ic9090804ad4f297b(l, lid0, live, t4);
	x4 = x3;
	let mut t5 = live;
	loop {
		// Lanes part: each its own rounds.
		let t6 = clt_r(x2, x3);
		t5 = and_r(t5, t6);
		if !(any(&t5)) { break; }
		let t7 = add_r(x2, x3);
		x5 = core::array::from_fn(|r| vshlq_u32(t7[r], vdupq_n_s32(-1)));
		let t8 = ix_on(t5, t0);
		let t9 = ld_u64((x0b).wrapping_add((8u64) as usize) as *const u8, t8, 4160);
		let t10 = [Z; 8];
		let t11 = i4eb437be4f5090a7(l, lid0, t5, t9, x5, t10);
		let t12 = lt64s(t11, x1);
		let t13 = and_r(t5, t12);
		{
			let t14 = splat(1u32);
			let t15 = add_r(x5, t14);
			x2 = bsl_r(t13, t15, x2);
		}
		let t16 = bic_r(t5, t12);
		{
			x3 = bsl_r(t16, x5, x3);
		}
	}
	let t17 = clt_r(x2, x4);
	let t18 = and_r(live, t17);
	let mut t19: [uint32x4_t; 8] = t17;
	if any(&t18) {
		let t20 = ix_on(t18, t0);
		let t21 = ld_u64((x0b).wrapping_add((8u64) as usize) as *const u8, t20, 4160);
		let t22 = [Z; 8];
		let t23 = i4eb437be4f5090a7(l, lid0, t18, t21, x2, t22);
		let t24 = eq64(t23, x1);
		t19 = bsl_r(t18, t24, t19);
	}
	let mut t25 = [Z; 8];
	let t26 = and_r(live, t19);
	let t27 = bic_r(live, t19);
	{
		t25 = bsl_r(t26, x2, t25);
	}
	{
		let t28 = splat(4294967295u32);
		t25 = bsl_r(t27, t28, t25);
	}
	res = t25;
	return res;
}

/// `stats_of`.
#[inline(never)]
pub(super) unsafe fn i5b6da504ba9f24fe(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [[u8; 36]; 32] {
	let mut x2 = [[0u8; 36]; 32];
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: [[u8; 36]; 32] = [[0u8; 36]; 32];
	if !any(&live) { return res; }
	let t0 = i21aa605487e56a14(l, lid0, live, x0);
	let t1 = iota(0u32);
	let t2 = words8(t1);
	stj_u32(live, t0, |j| (((x2.as_mut_ptr() as *const u8)).wrapping_add(((0u64).wrapping_mul(4u64)) as usize) as *mut u8).add(t2[j] as usize * 36));
	let t3 = i336ea059f4954a88(l, lid0, live, x0);
	let t4 = words8(t1);
	stj_u32(live, t3, |j| (((x2.as_mut_ptr() as *const u8)).wrapping_add(((1u64).wrapping_mul(4u64)) as usize) as *mut u8).add(t4[j] as usize * 36));
	let t5 = id9cd7abb8bfde04c(l, lid0, live, x0);
	let t6 = words8(t1);
	stj_u32(live, t5, |j| (((x2.as_mut_ptr() as *const u8)).wrapping_add(((2u64).wrapping_mul(4u64)) as usize) as *mut u8).add(t6[j] as usize * 36));
	let t7 = words8(t1);
	stj_u32(live, x1, |j| ((((x2.as_mut_ptr() as *const u8)).wrapping_add((12u64) as usize)).wrapping_add(((0u64).wrapping_mul(4u64)) as usize) as *mut u8).add(t7[j] as usize * 36));
	let t8 = splat(6u32);
	let t9 = words8(t1);
	stj_u32(live, t8, |j| ((((x2.as_mut_ptr() as *const u8)).wrapping_add((12u64) as usize)).wrapping_add(((1u64).wrapping_mul(4u64)) as usize) as *mut u8).add(t9[j] as usize * 36));
	let t10 = splat(2u32);
	let t11 = words8(t1);
	stj_u32(live, t10, |j| ((((x2.as_mut_ptr() as *const u8)).wrapping_add((12u64) as usize)).wrapping_add(((2u64).wrapping_mul(4u64)) as usize) as *mut u8).add(t11[j] as usize * 36));
	x3 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x3) < (3u32))) { break; }
		let t12 = ix_on(live, t1);
		let t13 = ld_u32(((x2.as_mut_ptr() as *const u8)).wrapping_add(((((x3) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t12, 36);
		let t14 = iee18d63e4ba89977(l, lid0, live, x0, t13);
		let t15 = splat(1024u32);
		let t16 = add_r(t14, t15);
		let t17 = splat(1u32);
		let t18 = sub_r(t16, t17);
		let t19: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t18[r], vdupq_n_s32(-10)));
		let t20 = words8(t1);
		stj_u32(live, t19, |j| ((((x2.as_mut_ptr() as *const u8)).wrapping_add((24u64) as usize)).wrapping_add(((((x3) as u64)).wrapping_mul(4u64)) as usize) as *mut u8).add(t20[j] as usize * 36));
		let t21 = x3;
		x3 = (x3).wrapping_add(1u32);
	}
	for j in 0..32 { { res[j] = (((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(36)) as *const [u8; 36]).read_unaligned(); } }
	return res;
}

/// `cache_hash`.
#[inline(never)]
pub(super) unsafe fn i5bae7529bb81267d(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: [uint32x4_t; 8], x2: &mut [[uint32x4_t; 8]; 4]) -> [uint32x4_t; 8] {
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [[Z; 16]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = splat64(0u64);
	x4 = 0u32;
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = splat(x4);
		let t2 = clt_r(t1, x1);
		t0 = and_r(t0, t2);
		if !(any(&t0)) { break; }
		let t3 = ((((x4) as u64)).wrapping_mul(4u64)) as usize / 4;
		let t4: [uint32x4_t; 8] = lo((*x2)[t3]);
		let t5 = shl64(cat_w(t4, [Z; 8]), (((((16u32).wrapping_mul(x4)) as u64)) as u32));
		let t6 = orr_r(x3, t5);
		x3 = bsl_w(t0, t6, x3);
		let t7 = and_r(t0, live);
		let t8 = x4;
		x4 = (x4).wrapping_add(1u32);
	}
	let t9: [uint32x4_t; 8] = lo(x1);
	let t10 = shl64(cat_w(t9, [Z; 8]), ((40u64) as u32));
	let t11: [uint32x4_t; 8] = lo(x0);
	let t12 = eor_r(cat_w(t11, [Z; 8]), t10);
	x5 = mul64(t12, splat64(11400714819323198485u64));
	let t13 = mul64(x3, splat64(14029467366897019727u64));
	x5 = eor_r(x5, t13);
	let t14 = shr64(x5, ((29u64) as u32));
	x5 = eor_r(x5, t14);
	let t15 = shr64(x5, ((32u64) as u32));
	res = lo(t15);
	return res;
}

/// `rr_lang_names`.
#[inline(always)]
pub(super) unsafe fn i5c34085571e1f6ec(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(332u64));
	res = lda_u32(t0, live);
	return res;
}

/// `order_rank_inner`.
#[inline(never)]
pub(super) unsafe fn i5c413b7d09523386(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x7, mut x9] = [[Z; 8]; 2];
	let mut x11 = [Z; 16];
	let mut live = splat(u32::MAX);
	x7 = [Z; 8];
	let t0 = (gid0 >> 5);
	x8 = iee8b7f1c84c1c788(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = (arg1).wrapping_add((((((((x8).wrapping_mul(a0)) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg2 = (arg2).wrapping_add(((((((x8).wrapping_mul(a1)) as u64)) as u64 as usize as *const u8)) as usize);
	arg4 = (arg4).wrapping_add((((((((x8).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg5 = (arg5).wrapping_add((((((((x8).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	let t1 = splat(32u32);
	let t2 = mul_r(x7, t1);
	let t3 = iota(gid0);
	x9 = sub_r(t3, t2);
	let t4 = splat((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = mvn_r(t5);
	let mut t7: [uint32x4_t; 8] = t5;
	if any(&t6) {
		let t8 = i1cf5822ae9a62d6d(l, lid0, t6, arg5);
		let t9 = splat(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = bic_r(live, t7);
	}
	if any(&live) {
		let t10 = i17c8142644adf382(l, lid0, live, arg0, arg1, arg2);
		let t11 = splat64(((arg0) as usize as u64));
		let t12 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x11 = if7427150a26a82ee(l, lid0, live, t11, t12);
		let t13 = addrs_w(x11, live);
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32(((t10.as_ptr() as *const u8)).wrapping_add((32u64) as usize) as *const u8, t15, 128);
		let t17 = add_r(t16, x9);
		let t18 = i3473e545efdb0029(l, lid0, live, (t10.as_ptr() as *const u8), 0u32);
		let t19 = ix_on(live, t14);
		let t20 = ld_u32(((t10.as_ptr() as *const u8)).wrapping_add((92u64) as usize) as *const u8, t19, 128);
		let t21 = i9c4e2bcd31d228cc(l, lid0, live, (t10.as_ptr() as *const u8), 0u32, t20, x9);
		let t22 = splat(4u32);
		let t23 = mul_r(t22, t21);
		let t24 = add_r(t18, t23);
		let t25: [uint32x4_t; 8] = lo(t24);
		let t26 = add64(x11, cat_w(t25, [Z; 8]));
		sta_u32(t26, live, t17);
	}
}

/// `state_owner`.
#[inline(never)]
pub(super) unsafe fn i5c6ebbf52ebf878a(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x3, mut x4_32, mut x4_36, mut x4_40] = [[Z; 8]; 4];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = x1;
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x3, t1);
		t0 = and_r(t0, t2);
		if !(any(&t0)) { break; }
		let t3 = i6521578ba54439a8(l, lid0, t0, x0, x3);
		let t4 = iota(0u32);
		let t5 = ix_on(t0, t4);
		x4_32 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(32) as *const u8, t5, 64);
		let t6 = ix_on(t0, t4);
		x4_36 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(36) as *const u8, t6, 64);
		let t7 = ix_on(t0, t4);
		x4_40 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(40) as *const u8, t7, 64);
		let t8 = cge_r(x2, x4_32);
		let t9 = and_r(t0, t8);
		{
			let t10 = clt_r(x2, x4_36);
			let mut t11 = [Z; 8];
			let t12 = and_r(t9, t10);
			let t13 = bic_r(t9, t10);
			{
				t11 = bsl_r(t12, x3, t11);
			}
			{
				t11 = bsl_r(t13, t1, t11);
			}
			res = bsl_r(t9, t11, res);
			live = bic_r(live, t9);
		}
		let t14 = and_r(t0, live);
		if any(&t14) {
			x3 = x4_40;
		}
		let t15 = and_r(t0, live);
		t0 = and_r(t0, live);
	}
	if any(&live) {
		let t16 = splat(4294967295u32);
		res = bsl_r(live, t16, res);
		live = bic_r(live, live);
	}
	res
}

/// `k0_relation`.
#[inline(never)]
pub(super) unsafe fn i5c84745ac56dd044(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: &mut [uint32x4_t; 16], x3: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x4 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200)));
	let t2: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200)));
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = add64(splat64(((x0b) as usize as u64)), t3);
	let t5 = cat_w(lo(t4), hi(t4));
	x4 = i76c547392e2e63f0(l, lid0, live, t5, x1, 7u32);
	let t6 = splat(4294967295u32);
	let t7 = ceq_r(x4, t6);
	let t8 = and_r(live, t7);
	if any(&t8) {
		let mut t9 = t8;
		loop {
			(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t9, x1, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
			let t10 = splat(3u32);
			res = bsl_r(t9, t10, res);
			live = bic_r(live, t9);
			t9 = and_r(t9, live);
			if any(&t9) {
				let t11 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
				t9 = and_r(t9, t11);
			}
			if !(any(&t9)) { break; }
		}
	}
	if any(&live) {
		let t12 = i039c6aea1a4f3fb1(l, lid0, live, x0b, x0i, x4);
		(*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 16]; 1]))[0] = bsl_w(live, t12, (*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 16]; 1]))[0]);
		res = bsl_r(live, t6, res);
		live = bic_r(live, live);
	}
	res
}

/// `clif_f16_column`.
#[inline(never)]
pub(super) unsafe fn i5e6d587efb31dd87(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: u32, x3: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x4, mut x5] = [[Z; 8]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = i6c6c446851864115(l, lid0, live, x0, &mut (*x1), 40u32);
	let t1 = mul_r(x3, t0);
	let t2 = i1764ee3f651ceb98(l, lid0, live, x0, &mut (*x1), 0u32);
	x4 = add_r(t1, t2);
	if ((x2) == (0u32)) {
		res = x4;
		return res;
	}
	let t3 = i6c6c446851864115(l, lid0, live, x0, &mut (*x1), 4u32);
	let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x3[r], vdupq_n_s32(((10u32) & 31) as i32)));
	let t5 = sub_r(t3, t4);
	let t6 = splat(1024u32);
	x5 = ic66877c3eb8a5d9c(l, lid0, live, t5, t6);
	let t7 = i1764ee3f651ceb98(l, lid0, live, x0, &mut (*x1), x2);
	let t8 = mul_r(x5, t7);
	res = add_r(x4, t8);
	return res;
}

/// `sk_page_add`.
#[inline(never)]
pub(super) unsafe fn i5f12cfc23a61b623(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: u64) -> bool {
	let mut x3 = [Z; 8];
	let mut x4 = [Z; 16];
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x3 = iaaaebcf6db95ecd5(l, lid0, live, x0, x1);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x3, t0);
	let t2 = and_r(t1, live);
	if any(&t2) {
		res = ((0i32) != 0);
		return res;
	}
	let t3 = add64(x0, splat64(2384u64));
	let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x3[r]));
	let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x3[r]));
	let t6 = cat_w(t4, t5);
	let t7 = add64(t3, t6);
	let t8 = lda_u32(t7, live);
	x4 = cat_w(lo(t8), [Z; 8]);
	let t9 = eq64(x4, splat64(0u64));
	let t10 = and_r(t9, live);
	if any(&t10) {
		let t11 = add64(x0, splat64(32u64));
		let t12 = lda_u64(t11, live);
		let t13 = t12;
		let t14 = add64(t12, splat64(1u64));
		sta_u64(t11, live, t14);
	}
	let t15 = add64(x0, splat64(40u64));
	let t16 = lda_u64(t15, live);
	let t17 = mul64(splat64(2u64), x4);
	let t18 = mul64(t17, splat64(x2));
	let t19 = add64(t18, splat64((x2).wrapping_mul(x2)));
	let t20 = add64(t16, t19);
	sta_u64(t15, live, t20);
	let t21 = add64(x0, splat64(2384u64));
	let t22: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x3[r]));
	let t23: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x3[r]));
	let t24 = cat_w(t22, t23);
	let t25 = add64(t21, t24);
	let t26 = lda_u32(t25, live);
	let t27 = splat(((x2) as u32));
	let t28 = add_r(t26, t27);
	sta_u32(t25, live, t28);
	res = ((1i32) != 0);
	return res;
}

/// `clif_f16_first_child`.
#[inline(never)]
pub(super) unsafe fn i5f5e8a4df9b9638a(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = iec1effbfcc6bf521(l, lid0, live, x0, &mut (*x1), x2);
	let t1 = splat(1u32);
	let t2 = cgt_r(t0, t1);
	let mut t3 = [Z; 8];
	let t4 = and_r(live, t2);
	let t5 = bic_r(live, t2);
	{
		let t6 = add_r(x2, t1);
		t3 = bsl_r(t4, t6, t3);
	}
	{
		let t7 = splat(4294967295u32);
		t3 = bsl_r(t5, t7, t3);
	}
	res = t3;
	return res;
}

/// `ukl_tg_barrier`.
#[inline(always)]
pub(super) unsafe fn i5fd0095a33e0e8fd(l: &Launch, lid0: u32, k: [uint32x4_t; 8]) {
	let mut live = k;
	if !any(&live) { return; }
}

/// `clif_rel_get`.
#[inline(never)]
pub(super) unsafe fn i602db26529e8b038(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u64, x2: [uint32x4_t; 8], x3: [uint32x4_t; 8], x4: u64) -> [uint32x4_t; 16] {
	let mut x5: u64 = 0;
	let mut x8: u64 = 0;
	let mut x16: u64 = 0;
	let mut x41: u64 = 0;
	let [mut x6, mut x7, mut x12, mut x15, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x26, mut x27, mut x28, mut x29, mut x34, mut x35, mut x39, mut x40] = [[Z; 8]; 18];
	let [mut x9, mut x10, mut x11, mut x13, mut x14, mut x23, mut x24, mut x25, mut x30, mut x31, mut x32, mut x33, mut x36, mut x37, mut x38, mut x42, mut x43] = [[Z; 16]; 17];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	x5 = 0u64;
	let t0 = [Z; 8];
	x6 = t0;
	x7 = t0;
	x8 = 0u64;
	let t1 = splat64(0u64);
	x9 = t1;
	x10 = t1;
	x11 = t1;
	x12 = t0;
	x13 = t1;
	x5 = x1;
	x6 = x2;
	x7 = x3;
	x8 = x4;
	let t2 = add64(x0, splat64((x5).wrapping_add(144u64)));
	x14 = lda_u64(t2, live);
	let t3 = ne64(x14, splat64(0u64));
	x15 = core::array::from_fn(|r| vshrq_n_u32::<31>(t3[r]));
	let t4 = splat(((0i32) as u32));
	let t5 = cne_r(x15, t4);
	let t6 = and_r(t5, live);
	if any(&t6) {
		x16 = x5;
		x10 = splat64(x16);
		't7: loop {
			if !(((1i32) != 0)) { break; }
			't8: {
				let t9 = add64(x10, splat64(8u64));
				let t10 = add64(x0, t9);
				x17 = lda_u32(t10, live);
				let t11 = add64(x10, splat64(144u64));
				let t12 = add64(x0, t11);
				x13 = lda_u64(t12, live);
				let t13 = clt_r(x6, x17);
				x18 = core::array::from_fn(|r| vshrq_n_u32::<31>(t13[r]));
				let t14 = ne64(x13, splat64(0u64));
				x19 = core::array::from_fn(|r| vshrq_n_u32::<31>(t14[r]));
				let t15 = and_r(x18, x19);
				x20 = core::array::from_fn(|r| vandq_u32(t15[r], vdupq_n_u32(255)));
				let t16 = cne_r(x20, t4);
				let t17 = and_r(t16, live);
				if any(&t17) {
					let t18 = add64(x10, splat64(4u64));
					let t19 = add64(x0, t18);
					x21 = lda_u32(t19, live);
					let t20 = splat(64u32);
					x22 = and_r(x21, t20);
					let t21 = cne_r(x22, t0);
					let mut t22 = [Z; 16];
					let t23 = and_r(live, t21);
					let t24 = bic_r(live, t21);
					{
						let t25 = splat64(x8);
						t22 = bsl_w(t23, t25, t22);
					}
					{
						t22 = bsl_w(t24, x10, t22);
					}
					x23 = t22;
					x24 = add64(x23, x13);
					let t26 = add64(x10, splat64(152u64));
					let t27 = add64(x0, t26);
					x25 = lda_u64(t27, live);
					let t28 = add64(x10, splat64(160u64));
					let t29 = add64(x0, t28);
					x26 = lda_u32(t29, live);
					let t30 = ne64(x25, splat64(0u64));
					x27 = core::array::from_fn(|r| vshrq_n_u32::<31>(t30[r]));
					let t31 = clt_r(x6, x26);
					x28 = core::array::from_fn(|r| vshrq_n_u32::<31>(t31[r]));
					let t32 = and_r(x27, x28);
					x29 = core::array::from_fn(|r| vandq_u32(t32[r], vdupq_n_u32(255)));
					x30 = add64(x10, x25);
					let t33 = cne_r(x29, t4);
					let mut t34 = [Z; 16];
					let t35 = and_r(live, t33);
					let t36 = bic_r(live, t33);
					{
						t34 = bsl_w(t35, x30, t34);
					}
					{
						t34 = bsl_w(t36, x24, t34);
					}
					x31 = t34;
					x32 = x31;
					x10 = x32;
					break 't8;
				} else {
					x33 = x10;
					x34 = x17;
					x11 = x33;
					x12 = x34;
					break 't7;
				}
			}
		}
		x35 = sub_r(x6, x12);
		x36 = add64(x11, splat64(40u64));
		x37 = id3fea57fd1465787(l, lid0, live, x0, x36, x35, x7);
		x38 = x37;
		x9 = x38;
	} else {
		let t37 = add64(x0, splat64((x5).wrapping_add(8u64)));
		x39 = lda_u32(t37, live);
		x40 = sub_r(x6, x39);
		x41 = (x5).wrapping_add(40u64);
		let t38 = splat64(x41);
		x42 = id3fea57fd1465787(l, lid0, live, x0, t38, x40, x7);
		x43 = x42;
		x9 = x43;
	}
	res = x9;
	return res;
}

/// `rr_counted`.
#[inline(never)]
pub(super) unsafe fn i6089c86cbfa644a9(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = i4a2477cdc88417b6(l, lid0, live, &mut (*x0), x1);
	let t1 = mvn_r(t0);
	let t2 = and_r(live, t1);
	let mut t3: [uint32x4_t; 8] = t1;
	if any(&t2) {
		let t4 = i0517f1dee7f62eee(l, lid0, t2, &mut (*x0), x1);
		let t5 = splat(51u32);
		let t6 = clt_r(t4, t5);
		t3 = bsl_r(t2, t6, t3);
	}
	res = t3;
	return res;
}

/// `layer_get`.
#[inline(never)]
pub(super) unsafe fn i609caf6cff9e0261(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(56u64));
	let t1 = lda_u64(t0, live);
	i54d201653c56da02(l, lid0, live, t1, 1u32);
	let t2 = lda_u64(x0, live);
	res = i4eb437be4f5090a7(l, lid0, live, t2, x1, x2);
	return res;
}

/// `same_cols`.
#[inline(never)]
pub(super) unsafe fn i6136fd50f573e18e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: u32, x2: [uint32x4_t; 8], x3: [uint32x4_t; 16], x4: [uint32x4_t; 8], x5: u32) -> [uint32x4_t; 8] {
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res = [Z; 8];
	x6 = 0u32;
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = splat(if ((x6) < (x5)) { u32::MAX } else { 0 });
		t0 = and_r(t0, t1);
		if !(any(&t0)) { break; }
		let t2 = splat64(((arg0) as usize as u64));
		let t3 = splat(x1);
		let t4 = splat(x6);
		let t5 = i2baecd35aab42d39(l, lid0, t0, t2, t3, x2, t4);
		let t6 = splat(x6);
		let t7 = i660936b70cfa89db(l, lid0, t0, x3, x4, t6);
		let t8 = ne64(t5, t7);
		let t9 = and_r(t0, t8);
		{
			let t10 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
			res = bsl_r(t9, t10, res);
			live = bic_r(live, t9);
		}
		let t11 = and_r(t0, live);
		let t12 = x6;
		x6 = (x6).wrapping_add(1u32);
		t0 = and_r(t0, live);
	}
	if any(&live) {
		let t13 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(live, t13, res);
		live = bic_r(live, live);
	}
	res
}

/// `merge_place_inner`.
#[inline(never)]
pub(super) unsafe fn i621df93f4faa3af1(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let [mut x11, mut x13] = [[Z; 8]; 2];
	let mut x17 = [Z; 16];
	let mut live = splat(u32::MAX);
	let t0 = [Z; 8];
	x11 = t0;
	x12 = iee8b7f1c84c1c788(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = (arg1).wrapping_add((((((((x12).wrapping_mul(a0)) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg2 = (arg2).wrapping_add(((((((x12).wrapping_mul(a1)) as u64)) as u64 as usize as *const u8)) as usize);
	arg4 = (arg4).wrapping_add((((((((x12).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg5 = (arg5).wrapping_add((((((((x12).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	let t1 = splat(x8);
	x13 = sub_r(t1, x11);
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = and_r(live, t3);
		{
			let t5 = splat((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = bic_r(t4, t6);
			let mut t8: [uint32x4_t; 8] = t6;
			if any(&t7) {
				let t9 = i1cf5822ae9a62d6d(l, lid0, t7, arg5);
				let t10 = splat(if t9 { u32::MAX } else { 0 });
				t8 = bsl_r(t7, t10, t8);
			}
			let mut t11 = [Z; 8];
			let t12 = and_r(t4, t8);
			let t13 = bic_r(t4, t8);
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
			    (arg8.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t11)[j]);
			}
		}
	}
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	x14 = (((arg8.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t16 = ia2aa659e5846d98b(l, lid0, splat(u32::MAX), arg0, arg1, arg2, ((0i32) != 0));
	let t17 = splat64(((arg0) as usize as u64));
	let t18 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t19 = if7427150a26a82ee(l, lid0, splat(u32::MAX), t17, t18);
	let t20 = iota(0u32);
	let t21 = ld_u32(((t16.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t20, 40);
	let t22 = i07cae3d296f5f096(l, lid0, splat(u32::MAX), t19, t21);
	let t23 = splat64(((arg0) as usize as u64));
	let t24 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = if7427150a26a82ee(l, lid0, splat(u32::MAX), t23, t24);
	let t25 = addrs_w(x17, splat(u32::MAX));
	idcaacff1826c4ec5(l, lid0, (t16.as_ptr() as *const u8), 0u32, (t22.as_ptr() as *const u8), 0u32, x17, x13, x9, x10, arg8);
}

/// `consolidate_places_items_n`.
#[inline(never)]
pub(super) unsafe fn i634ca4ef0c061df7(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i6a028b45a56b99f1(l, lid0, live, arg0, x1, x2, ((1i32) != 0));
	let t1 = splat64(((arg0) as usize as u64));
	let t2 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i335cdf2d5e145d93(l, lid0, live, t1, t2);
	let t4 = iota(0u32);
	let t5 = ix_on(live, t4);
	let t6 = ld_u32(((t0.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t5, 40);
	let t7 = i07cae3d296f5f096(l, lid0, live, t3, t6);
	let t8 = splat64(((arg0) as usize as u64));
	let t9 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i335cdf2d5e145d93(l, lid0, live, t8, t9);
	let t10 = addrs_w(x8, live);
	let t11 = i1a6450ccb336631b(l, lid0, live, (t7.as_ptr() as *const u8), 0u32);
	let mut t12 = [Z; 8];
	let t13 = and_r(live, t11);
	let t14 = bic_r(live, t11);
	{
		let t15 = [Z; 8];
		t12 = bsl_r(t13, t15, t12);
	}
	if any(&t14) {
		let t16 = i8f5c2dc3a8947b95(l, lid0, t14, (t7.as_ptr() as *const u8), 0u32);
		let t17 = ia870210322eed996(l, lid0, t14, (t0.as_ptr() as *const u8), 0u32);
		let t18 = ix_on(t14, t4);
		let t19 = ld_u32((t17.as_ptr() as *const u8) as *const u8, t18, 184);
		let t20 = i700a268a2eaa4296(l, lid0, t14, (t7.as_ptr() as *const u8), 0u32);
		let t21 = mul_r(t19, t20);
		let t22 = i2c2ad28c3ac66fa3(l, lid0, t14, t16, t21);
		let t23 = ia870210322eed996(l, lid0, t14, (t0.as_ptr() as *const u8), 0u32);
		let t24 = ix_on(t14, t4);
		let t25 = ld_u32((t23.as_ptr() as *const u8) as *const u8, t24, 184);
		let t26 = ieaf7b6b0948fa158(l, lid0, t14, (t0.as_ptr() as *const u8), 0u32, x8);
		let t27 = ix_on(t14, t4);
		let t28 = ld_u32(((t26.as_ptr() as *const u8)).wrapping_add((196u64) as usize) as *const u8, t27, 200);
		let t29 = splat(1u32);
		let t30 = add_r(t28, t29);
		let t31 = mul_r(t25, t30);
		let t32: [uint32x4_t; 8];
		let t33 = bits(&t14);
		if t33.count_ones() <= 2 {
			let t34 = words8(t22);
			let t35 = words8(t31);
			let mut t36 = [0u32; 32];
			let mut t37 = t33;
			while t37 != 0 {
				let j = t37.trailing_zeros() as usize;
				t37 &= t37 - 1;
				let t38 = splat(t34[j]);
				let t39 = splat(t35[j]);
				let t40 = i2c2ad28c3ac66fa3(l, lid0, splat(u32::MAX), t38, t39);
				t36[j] = vgetq_lane_u32::<0>(t40[0]);
			}
			t32 = regs8(t36);
		} else {
			t32 = i2c2ad28c3ac66fa3(l, lid0, t14, t22, t31);
		}
		t12 = bsl_r(t14, t32, t12);
	}
	res = t12;
	return res;
}

/// `shape_ix_key`.
#[inline(never)]
pub(super) unsafe fn i63e3ce03507d6cb5(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u32, x2: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut x3: u32 = 0;
	let mut x5: u32 = 0;
	let mut x4 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = (64u32).wrapping_add((x1).wrapping_mul(16u32));
	let t0 = add64(x0, splat64((((x3).wrapping_add(4u32)) as u64)));
	x4 = lda_u32(t0, live);
	x5 = 0u32;
	let mut t1 = live;
	loop {
		// Lanes part: each its own rounds.
		let t2 = splat(x5);
		let t3 = clt_r(t2, x4);
		t1 = and_r(t1, t3);
		if !(any(&t1)) { break; }
		let t4 = add64(x0, splat64(((((x3).wrapping_add(8u32)).wrapping_add(x5)) as u64)));
		let t5 = lda_u8(t4, t1);
		let t6 = add64(x2, splat64((((x5) as u64)).wrapping_mul(4u64)));
		sta_u32(t6, t1, t5);
		let t7 = and_r(t1, live);
		let t8 = x5;
		x5 = (x5).wrapping_add(1u32);
	}
	res = x4;
	return res;
}

/// `phase_ranges`.
#[inline(never)]
pub(super) unsafe fn i64e426ca231596f2(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: [uint32x4_t; 8]) {
	let mut x9: u32 = 0;
	let [mut x4, mut x5, mut x6, mut x12] = [[Z; 8]; 4];
	let [mut x7, mut x8, mut x10, mut x11] = [[Z; 16]; 4];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = [Z; 8];
	x4 = t0;
	x5 = x3;
	x6 = t0;
	let mut t1 = live;
	loop {
		let t2 = bits(&t1);
		if t2.count_ones() <= 2 {
			let mut t3 = t2;
			while t3 != 0 {
				let j = t3.trailing_zeros() as usize;
				t3 &= t3 - 1;
				let t4 = words8(x4);
				let mut x4_j: u32 = t4[j];
				let t5 = words8(x5);
				let mut x5_j: u32 = t5[j];
				let t6 = words8(x6);
				let mut x6_j: u32 = t6[j];
				loop {
					if !(((x5_j) >= (((((((((x2b as *const u8).wrapping_add((((x2i).wrapping_add(j as u32)) as usize).wrapping_mul(36))) as usize as u64)) as u64)).wrapping_add(12u64)).wrapping_add((((x4_j) as u64)).wrapping_mul(4u64)) as *const u32).read_unaligned()))) { break; }
					x6_j = (x6_j).wrapping_add((((((((((x2b as *const u8).wrapping_add((((x2i).wrapping_add(j as u32)) as usize).wrapping_mul(36))) as usize as u64)) as u64)).wrapping_add(12u64)).wrapping_add((((x4_j) as u64)).wrapping_mul(4u64)) as *const u32).read_unaligned()).wrapping_mul(((((((((x2b as *const u8).wrapping_add((((x2i).wrapping_add(j as u32)) as usize).wrapping_mul(36))) as usize as u64)) as u64)).wrapping_add(24u64)).wrapping_add((((x4_j) as u64)).wrapping_mul(4u64)) as *const u32).read_unaligned()));
					x5_j = (x5_j).wrapping_sub(((((((((x2b as *const u8).wrapping_add((((x2i).wrapping_add(j as u32)) as usize).wrapping_mul(36))) as usize as u64)) as u64)).wrapping_add(12u64)).wrapping_add((((x4_j) as u64)).wrapping_mul(4u64)) as *const u32).read_unaligned());
					let t7 = x4_j;
					x4_j = (x4_j).wrapping_add(1u32);
				}
				let mut t8 = words8(x4);
				t8[j] = x4_j as u32;
				x4 = regs8(t8);
				let mut t9 = words8(x5);
				t9[j] = x5_j as u32;
				x5 = regs8(t9);
				let mut t10 = words8(x6);
				t10[j] = x6_j as u32;
				x6 = regs8(t10);
			}
			break;
		}
		// Lanes part: each its own rounds.
		let t11 = iota(x2i);
		let t12: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t11[r], vdupq_n_u32(36)));
		let t13: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t11[r], vdupq_n_u32(36)));
		let t14 = cat_w(lo(t12), lo(t13));
		let t15 = add64(splat64((((x2b).wrapping_add((12u64) as usize)) as usize as u64)), t14);
		let t16 = cat_w(lo(t15), hi(t15));
		let t17: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x4[r]));
		let t18: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x4[r]));
		let t19 = cat_w(t17, t18);
		let t20 = add64(t16, t19);
		let t21 = lda_u32(t20, t1);
		let t22 = cge_r(x5, t21);
		t1 = and_r(t1, t22);
		if !(any(&t1)) { break; }
		let t23: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t11[r], vdupq_n_u32(36)));
		let t24: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t11[r], vdupq_n_u32(36)));
		let t25 = cat_w(lo(t23), lo(t24));
		let t26 = add64(splat64((((x2b).wrapping_add((12u64) as usize)) as usize as u64)), t25);
		let t27 = cat_w(lo(t26), hi(t26));
		let t28: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x4[r]));
		let t29: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x4[r]));
		let t30 = cat_w(t28, t29);
		let t31 = add64(t27, t30);
		let t32 = lda_u32(t31, t1);
		let t33: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t11[r], vdupq_n_u32(36)));
		let t34: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t11[r], vdupq_n_u32(36)));
		let t35 = cat_w(lo(t33), lo(t34));
		let t36 = add64(splat64((((x2b).wrapping_add((24u64) as usize)) as usize as u64)), t35);
		let t37 = cat_w(lo(t36), hi(t36));
		let t38: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x4[r]));
		let t39: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x4[r]));
		let t40 = cat_w(t38, t39);
		let t41 = add64(t37, t40);
		let t42 = lda_u32(t41, t1);
		let t43 = mul_r(t32, t42);
		let t44 = add_r(x6, t43);
		x6 = bsl_r(t1, t44, x6);
		let t45: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t11[r], vdupq_n_u32(36)));
		let t46: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t11[r], vdupq_n_u32(36)));
		let t47 = cat_w(lo(t45), lo(t46));
		let t48 = add64(splat64((((x2b).wrapping_add((12u64) as usize)) as usize as u64)), t47);
		let t49 = cat_w(lo(t48), hi(t48));
		let t50: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x4[r]));
		let t51: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x4[r]));
		let t52 = cat_w(t50, t51);
		let t53 = add64(t49, t52);
		let t54 = lda_u32(t53, t1);
		let t55 = sub_r(x5, t54);
		x5 = bsl_r(t1, t55, x5);
		let t56 = x4;
		x4 = sub_r(x4, t1);
	}
	let t57 = iota(x2i);
	let t58: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t57[r], vdupq_n_u32(36)));
	let t59: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t57[r], vdupq_n_u32(36)));
	let t60 = cat_w(lo(t58), lo(t59));
	let t61 = add64(splat64((((x2b).wrapping_add((24u64) as usize)) as usize as u64)), t60);
	let t62 = cat_w(lo(t61), hi(t61));
	let t63: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x4[r]));
	let t64: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x4[r]));
	let t65 = cat_w(t63, t64);
	let t66 = add64(t62, t65);
	let t67 = lda_u32(t66, live);
	let t68 = mul_r(x5, t67);
	x6 = add_r(x6, t68);
	x7 = splat64(((9223372036854775807i64) as u64));
	x8 = splat64((((-9223372036854775807i64).wrapping_sub(1i64)) as u64));
	x9 = 0u32;
	let mut t69 = live;
	loop {
		let t70 = bits(&t69);
		if t70.count_ones() <= 2 {
			let mut t71 = t70;
			while t71 != 0 {
				let j = t71.trailing_zeros() as usize;
				t71 &= t71 - 1;
				let t72 = words8(x4);
				let mut x4_j: u32 = t72[j];
				let t73 = words8(x6);
				let mut x6_j: u32 = t73[j];
				let t74 = words16(x7);
				let mut x7_j: i64 = (((t74[32 + j] as u64) << 32 | t74[j] as u64) as i64);
				let t75 = words16(x8);
				let mut x8_j: i64 = (((t75[32 + j] as u64) << 32 | t75[j] as u64) as i64);
				let mut x9_j: u32 = x9;
				let t76 = words16(x10);
				let mut x10_j: i64 = (((t76[32 + j] as u64) << 32 | t76[j] as u64) as i64);
				let t77 = words16(x11);
				let mut x11_j: i64 = (((t77[32 + j] as u64) << 32 | t77[j] as u64) as i64);
				loop {
					if !(((x9_j) < (((((((((x2b as *const u8).wrapping_add((((x2i).wrapping_add(j as u32)) as usize).wrapping_mul(36))) as usize as u64)) as u64)).wrapping_add(24u64)).wrapping_add((((x4_j) as u64)).wrapping_mul(4u64)) as *const u32).read_unaligned()))) { break; }
					x10_j = (((((x1b as *const u8).wrapping_add((((x1i).wrapping_add(j as u32)) as usize).wrapping_mul(40))) as usize as u64) as *const *const u8).read_unaligned().wrapping_add(((((((((((x1b as *const u8).wrapping_add((((x1i).wrapping_add(j as u32)) as usize).wrapping_mul(40))) as usize as u64)) as u64)).wrapping_add(16u64) as *const u32).read_unaligned()).wrapping_add((16u32).wrapping_mul((x6_j).wrapping_add(x9_j)))) as u64) as usize) as *const i64).read_unaligned();
					x11_j = (((((x1b as *const u8).wrapping_add((((x1i).wrapping_add(j as u32)) as usize).wrapping_mul(40))) as usize as u64) as *const *const u8).read_unaligned().wrapping_add((((((((((((x1b as *const u8).wrapping_add((((x1i).wrapping_add(j as u32)) as usize).wrapping_mul(40))) as usize as u64)) as u64)).wrapping_add(16u64) as *const u32).read_unaligned()).wrapping_add((16u32).wrapping_mul((x6_j).wrapping_add(x9_j)))).wrapping_add(8u32)) as u64) as usize) as *const i64).read_unaligned();
					let t78: i64;
					if ((x10_j) < (x7_j)) {
						t78 = x10_j;
					} else {
						t78 = x7_j;
					}
					x7_j = t78;
					let t79: i64;
					if ((x11_j) > (x8_j)) {
						t79 = x11_j;
					} else {
						t79 = x8_j;
					}
					x8_j = t79;
					let t80 = x9_j;
					x9_j = (x9_j).wrapping_add(1u32);
				}
				let mut t81 = words16(x7);
				t81[j] = x7_j as u32;
				t81[32 + j] = (x7_j as u64 >> 32) as u32;
				x7 = regs16(t81);
				let mut t82 = words16(x8);
				t82[j] = x8_j as u32;
				t82[32 + j] = (x8_j as u64 >> 32) as u32;
				x8 = regs16(t82);
				let mut t83 = words16(x10);
				t83[j] = x10_j as u32;
				t83[32 + j] = (x10_j as u64 >> 32) as u32;
				x10 = regs16(t83);
				let mut t84 = words16(x11);
				t84[j] = x11_j as u32;
				t84[32 + j] = (x11_j as u64 >> 32) as u32;
				x11 = regs16(t84);
			}
			break;
		}
		// Lanes part: each its own rounds.
		let t85: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t57[r], vdupq_n_u32(36)));
		let t86: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t57[r], vdupq_n_u32(36)));
		let t87 = cat_w(lo(t85), lo(t86));
		let t88 = add64(splat64((((x2b).wrapping_add((24u64) as usize)) as usize as u64)), t87);
		let t89 = cat_w(lo(t88), hi(t88));
		let t90: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x4[r]));
		let t91: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x4[r]));
		let t92 = cat_w(t90, t91);
		let t93 = add64(t89, t92);
		let t94 = lda_u32(t93, t69);
		let t95 = splat(x9);
		let t96 = clt_r(t95, t94);
		t69 = and_r(t69, t96);
		if !(any(&t69)) { break; }
		let t97 = iota(x1i);
		let t98 = ix_on(t69, t97);
		let t99 = ld_u64(x1b as *const u8, t98, 40);
		let t100 = ix_on(t69, t97);
		let t101 = ld_u32((x1b).wrapping_add((16u64) as usize) as *const u8, t100, 40);
		let t102 = splat(x9);
		let t103 = add_r(x6, t102);
		let t104 = splat(16u32);
		let t105 = mul_r(t104, t103);
		let t106 = add_r(t101, t105);
		let t107: [uint32x4_t; 8] = lo(t106);
		let t108 = add64(t99, cat_w(t107, [Z; 8]));
		x10 = lda_u64(t108, t69);
		let t109 = ix_on(t69, t97);
		let t110 = ld_u64(x1b as *const u8, t109, 40);
		let t111 = ix_on(t69, t97);
		let t112 = ld_u32((x1b).wrapping_add((16u64) as usize) as *const u8, t111, 40);
		let t113 = splat(x9);
		let t114 = add_r(x6, t113);
		let t115 = mul_r(t104, t114);
		let t116 = add_r(t112, t115);
		let t117 = splat(8u32);
		let t118 = add_r(t116, t117);
		let t119: [uint32x4_t; 8] = lo(t118);
		let t120 = add64(t110, cat_w(t119, [Z; 8]));
		x11 = lda_u64(t120, t69);
		let t121 = lt64s(x10, x7);
		let mut t122 = [Z; 16];
		let t123 = and_r(t69, t121);
		let t124 = bic_r(t69, t121);
		{
			t122 = bsl_w(t123, x10, t122);
		}
		{
			t122 = bsl_w(t124, x7, t122);
		}
		x7 = bsl_w(t69, t122, x7);
		let t125 = lt64s(x8, x11);
		let mut t126 = [Z; 16];
		let t127 = and_r(t69, t125);
		let t128 = bic_r(t69, t125);
		{
			t126 = bsl_w(t127, x11, t126);
		}
		{
			t126 = bsl_w(t128, x8, t126);
		}
		x8 = bsl_w(t69, t126, x8);
		let t129 = and_r(t69, live);
		let t130 = x9;
		x9 = (x9).wrapping_add(1u32);
	}
	let t131: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t57[r], vdupq_n_u32(36)));
	let t132: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t57[r], vdupq_n_u32(36)));
	let t133 = cat_w(lo(t131), lo(t132));
	let t134 = add64(splat64(((x2b) as usize as u64)), t133);
	let t135 = cat_w(lo(t134), hi(t134));
	let t136: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x4[r]));
	let t137: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x4[r]));
	let t138 = cat_w(t136, t137);
	let t139 = add64(t135, t138);
	let t140 = lda_u32(t139, live);
	let t141 = splat(120u32);
	let t142 = add_r(t140, t141);
	x12 = i1983d2922802057f(l, lid0, live, x0, t142, 8u32);
	let t143 = splat(16u32);
	let t144 = mul_r(t143, x5);
	let t145 = add_r(x12, t144);
	let t146: [uint32x4_t; 8] = lo(t145);
	let t147 = add64(x0, cat_w(t146, [Z; 8]));
	sta_u64(t147, live, x7);
	let t148 = mul_r(t143, x5);
	let t149 = add_r(x12, t148);
	let t150 = splat(8u32);
	let t151 = add_r(t149, t150);
	let t152: [uint32x4_t; 8] = lo(t151);
	let t153 = add64(x0, cat_w(t152, [Z; 8]));
	sta_u64(t153, live, x8);
}

/// `layer_of`.
#[inline(never)]
pub(super) unsafe fn i6521578ba54439a8(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [[u8; 64]; 32] {
	let mut x3_52: u32 = 0;
	let [mut x3_32, mut x3_36, mut x3_40, mut x3_44, mut x3_48] = [[Z; 8]; 5];
	let [mut x2, mut x3_0, mut x3_8, mut x3_16, mut x3_24, mut x3_56] = [[Z; 16]; 6];
	let mut live = k;
	let mut res: [[u8; 64]; 32] = [[0u8; 64]; 32];
	if !any(&live) { return res; }
	x2 = if7427150a26a82ee(l, lid0, live, x0, x1);
	let t0 = addrs_w(x2, live);
	let t1 = add64(x2, splat64(336u64));
	let t2: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((336u64) as u64 as usize));
	let t3 = ldj_u64(|j| (t2[j] as *const u8) as *const u8);
	x3_0 = add64(x2, t3);
	let t4 = addrs_w(x3_0, live);
	let t5 = add64(x2, splat64(344u64));
	let t6: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((344u64) as u64 as usize));
	let t7 = ldj_u64(|j| (t6[j] as *const u8) as *const u8);
	x3_8 = add64(x2, t7);
	let t8 = addrs_w(x3_8, live);
	let t9 = add64(x2, splat64(352u64));
	let t10: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((352u64) as u64 as usize));
	let t11 = ldj_u64(|j| (t10[j] as *const u8) as *const u8);
	x3_16 = add64(x2, t11);
	let t12 = addrs_w(x3_16, live);
	x3_32 = i37fe9192d745a96a(l, lid0, live, x3_0);
	x3_36 = ic9090804ad4f297b(l, lid0, live, x3_0);
	let t13 = add64(x3_0, splat64(4u64));
	let t14: [usize; 32] = core::array::from_fn(|j| t4[j].wrapping_add((4u64) as u64 as usize));
	let t15 = ldj_u32(|j| (t14[j] as *const u8) as *const u8);
	let t16 = splat(64u32);
	let t17 = and_r(t15, t16);
	let t18 = [Z; 8];
	let t19 = cne_r(t17, t18);
	let mut t20 = [Z; 8];
	let t21 = and_r(live, t19);
	let t22 = bic_r(live, t19);
	{
		let t23 = add64(x3_0, splat64(208u64));
		let t24: [usize; 32] = core::array::from_fn(|j| t4[j].wrapping_add((208u64) as u64 as usize));
		let t25 = ldj_u32(|j| (t24[j] as *const u8) as *const u8);
		t20 = bsl_r(t21, t25, t20);
	}
	{
		let t26 = splat(4294967295u32);
		t20 = bsl_r(t22, t26, t20);
	}
	x3_40 = t20;
	let t27 = add64(x2, splat64(424u64));
	let t28: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((424u64) as u64 as usize));
	x3_44 = ldj_u32(|j| (t28[j] as *const u8) as *const u8);
	let t29 = add64(x2, splat64(428u64));
	let t30: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((428u64) as u64 as usize));
	x3_48 = ldj_u32(|j| (t30[j] as *const u8) as *const u8);
	let t31 = add64(x2, splat64(424u64));
	let t32: [usize; 32] = core::array::from_fn(|j| t0[j].wrapping_add((424u64) as u64 as usize));
	let t33 = add64(t31, splat64(48u64));
	let t34: [usize; 32] = core::array::from_fn(|j| t32[j].wrapping_add((48u64) as u64 as usize));
	x3_24 = t33;
	let t35 = addrs_w(x3_24, live);
	x3_56 = i8d90988cbf443f8a(l, lid0, live, x0);
	let t36 = addrs_w(x3_56, live);
	let mut t37 = [[0u8; 64]; 32];
	let t38 = words16(x3_0);
	let t39 = words16(x3_8);
	let t40 = words16(x3_16);
	let t41 = words16(x3_24);
	let t42 = words8(x3_32);
	let t43 = words8(x3_36);
	let t44 = words8(x3_40);
	let t45 = words8(x3_44);
	let t46 = words8(x3_48);
	let t47 = words16(x3_56);
	for j in 0..32 { (t37[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned((((t38[32 + j] as u64) << 32 | t38[j] as u64) as usize as *const u8)); (t37[j].as_mut_ptr().add(8) as *mut *const u8).write_unaligned((((t39[32 + j] as u64) << 32 | t39[j] as u64) as usize as *const u8)); (t37[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned((((t40[32 + j] as u64) << 32 | t40[j] as u64) as usize as *const u8)); (t37[j].as_mut_ptr().add(24) as *mut *const u8).write_unaligned((((t41[32 + j] as u64) << 32 | t41[j] as u64) as usize as *const u8)); (t37[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t42[j]); (t37[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t43[j]); (t37[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t44[j]); (t37[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t45[j]); (t37[j].as_mut_ptr().add(48) as *mut u32).write_unaligned(t46[j]); (t37[j].as_mut_ptr().add(52) as *mut u32).write_unaligned(x3_52); (t37[j].as_mut_ptr().add(56) as *mut *const u8).write_unaligned((((t47[32 + j] as u64) << 32 | t47[j] as u64) as usize as *const u8)); }
	for j in 0..32 { { res[j] = (((t37.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(64)) as *const [u8; 64]).read_unaligned(); } }
	return res;
}

/// `runs_get`.
#[inline(never)]
pub(super) unsafe fn i660936b70cfa89db(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x3 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = mul_r(t0, x2);
	let t2 = splat(472u32);
	let t3 = add_r(t2, t1);
	let t4: [uint32x4_t; 8] = lo(t3);
	let t5 = add64(x0, cat_w(t4, [Z; 8]));
	x3 = lda_u64(t5, live);
	let t6 = splat(376u32);
	let t7 = add_r(t6, x2);
	let t8: [uint32x4_t; 8] = lo(t7);
	let t9 = add64(x0, cat_w(t8, [Z; 8]));
	let t10 = lda_u8(t9, live);
	let t11 = [Z; 8];
	let t12 = cne_r(t10, t11);
	let mut t13 = [Z; 16];
	let t14 = and_r(live, t12);
	let t15 = bic_r(live, t12);
	{
		let t16 = mul_r(t0, x1);
		let t17: [uint32x4_t; 8] = lo(t16);
		let t18 = add64(x3, cat_w(t17, [Z; 8]));
		let t19 = add64(x0, t18);
		let t20 = lda_u64(t19, t14);
		t13 = bsl_w(t14, t20, t13);
	}
	{
		let t21 = splat(4u32);
		let t22 = mul_r(t21, x1);
		let t23: [uint32x4_t; 8] = lo(t22);
		let t24 = add64(x3, cat_w(t23, [Z; 8]));
		let t25 = add64(x0, t24);
		let t26 = lda_u32(t25, t15);
		let t27 = sx64(t26);
		t13 = bsl_w(t15, t27, t13);
	}
	res = t13;
	return res;
}

/// `layer_get`.
#[inline(never)]
pub(super) unsafe fn i66aee9adaf94770b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64((x0b).wrapping_add((56u64) as usize) as *const u8, t1, 64);
	i6ec9e45baf2c6f17(l, lid0, live, t2, 1u32);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b as *const u8, t3, 64);
	res = ieed4f1a1a8566915(l, lid0, live, t4, x1, x2);
	return res;
}

/// `phase_ixoffs`.
#[inline(never)]
pub(super) unsafe fn i66cdf4765abefeca(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: [uint32x4_t; 8], x4: [uint32x4_t; 8]) {
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11] = [[Z; 8]; 7];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32((x2b).wrapping_add((196u64) as usize) as *const u8, t1, 200);
	let t3 = splat(1u32);
	let t4 = add_r(t2, t3);
	let mut t5x = [0u32; 32];
	let mut t5y = [0u32; 32];
	for r in 0..8 { vst1q_u32(t5x.as_mut_ptr().add(4 * r), x4[r]); vst1q_u32(t5y.as_mut_ptr().add(4 * r), t4[r]); }
	for j in 0..32 { t5x[j] = (t5x[j] as u32).checked_div(t5y[j] as u32).unwrap_or(0) as u32; }
	x5 = [vld1q_u32(t5x.as_ptr().add(0)), vld1q_u32(t5x.as_ptr().add(4)), vld1q_u32(t5x.as_ptr().add(8)), vld1q_u32(t5x.as_ptr().add(12)), vld1q_u32(t5x.as_ptr().add(16)), vld1q_u32(t5x.as_ptr().add(20)), vld1q_u32(t5x.as_ptr().add(24)), vld1q_u32(t5x.as_ptr().add(28))];
	let t6 = ix_on(live, t0);
	let t7 = ld_u32((x2b).wrapping_add((196u64) as usize) as *const u8, t6, 200);
	let t8 = add_r(t7, t3);
	let mut t9x = [0u32; 32];
	let mut t9y = [0u32; 32];
	for r in 0..8 { vst1q_u32(t9x.as_mut_ptr().add(4 * r), x4[r]); vst1q_u32(t9y.as_mut_ptr().add(4 * r), t8[r]); }
	for j in 0..32 { t9x[j] = (t9x[j] as u32).checked_rem(t9y[j] as u32).unwrap_or(0) as u32; }
	x6 = [vld1q_u32(t9x.as_ptr().add(0)), vld1q_u32(t9x.as_ptr().add(4)), vld1q_u32(t9x.as_ptr().add(8)), vld1q_u32(t9x.as_ptr().add(12)), vld1q_u32(t9x.as_ptr().add(16)), vld1q_u32(t9x.as_ptr().add(20)), vld1q_u32(t9x.as_ptr().add(24)), vld1q_u32(t9x.as_ptr().add(28))];
	x7 = i722b67144445c4a8(l, lid0, live, x0, x2b, x2i, x5);
	let t10 = i2d7a9816beac3e5e(l, lid0, live, x0, x2b, x2i, x5);
	let t11 = and_r(live, t10);
	{
		live = bic_r(live, t11);
	}
	if any(&live) {
		x8 = [Z; 8];
		let t12 = ix_on(live, t0);
		x9 = ld_u32((x2b).wrapping_add((188u64) as usize) as *const u8, t12, 200);
		let mut t13 = live;
		loop {
			let t14 = bits(&t13);
			if t14.count_ones() <= 2 {
				let mut t15 = t14;
				while t15 != 0 {
					let j = t15.trailing_zeros() as usize;
					t15 &= t15 - 1;
					let t16 = words8(x3);
					let mut x3_j: u32 = t16[j];
					let t17 = words8(x5);
					let mut x5_j: u32 = t17[j];
					let t18 = words8(x6);
					let mut x6_j: u32 = t18[j];
					let t19 = words8(x8);
					let mut x8_j: u32 = t19[j];
					let t20 = words8(x9);
					let mut x9_j: u32 = t20[j];
					let t21 = words8(x10);
					let mut x10_j: u32 = t21[j];
					let t22 = words8(x11);
					let mut x11_j: u32 = t22[j];
					loop {
						if !(((x8_j) < (x9_j))) { break; }
						x10_j = ((x8_j).wrapping_add(x9_j)).checked_div(2u32).unwrap_or(0);
						x11_j = (((((x1b as *const u8).wrapping_add((((x1i).wrapping_add(j as u32)) as usize).wrapping_mul(40))) as usize as u64) as *const *const u8).read_unaligned().wrapping_add((((x3_j).wrapping_add((4u32).wrapping_mul(((x5_j).wrapping_mul((((((((x2b as *const u8).wrapping_add((((x2i).wrapping_add(j as u32)) as usize).wrapping_mul(200))) as usize as u64)) as u64)).wrapping_add(188u64) as *const u32).read_unaligned())).wrapping_add(x10_j)))) as u64) as usize) as *const u32).read_unaligned();
						if (((((((((((x1b as *const u8).wrapping_add((((x1i).wrapping_add(j as u32)) as usize).wrapping_mul(40))) as usize as u64) as *const *const u8).read_unaligned().wrapping_add(((((((((((x1b as *const u8).wrapping_add((((x1i).wrapping_add(j as u32)) as usize).wrapping_mul(40))) as usize as u64)) as u64)).wrapping_add(20u64) as *const u32).read_unaligned()).wrapping_add((8u32).wrapping_mul(x11_j))) as u64) as usize) as *const u64).read_unaligned()) as u32)) & (((((((((x2b as *const u8).wrapping_add((((x2i).wrapping_add(j as u32)) as usize).wrapping_mul(200))) as usize as u64)) as u64)).wrapping_add(196u64) as *const u32).read_unaligned()).wrapping_sub(1u32)))) < (x6_j)) {
							x8_j = (x10_j).wrapping_add(1u32);
						} else {
							x9_j = x10_j;
						}
					}
					let mut t23 = words8(x8);
					t23[j] = x8_j as u32;
					x8 = regs8(t23);
					let mut t24 = words8(x9);
					t24[j] = x9_j as u32;
					x9 = regs8(t24);
					let mut t25 = words8(x10);
					t25[j] = x10_j as u32;
					x10 = regs8(t25);
					let mut t26 = words8(x11);
					t26[j] = x11_j as u32;
					x11 = regs8(t26);
				}
				break;
			}
			// Lanes part: each its own rounds.
			let t27 = clt_r(x8, x9);
			t13 = and_r(t13, t27);
			if !(any(&t13)) { break; }
			let t28 = add_r(x8, x9);
			x10 = core::array::from_fn(|r| vshlq_u32(t28[r], vdupq_n_s32(-1)));
			let t29 = iota(x1i);
			let t30 = ix_on(t13, t29);
			let t31 = ld_u64(x1b as *const u8, t30, 40);
			let t32 = ix_on(t13, t0);
			let t33 = ld_u32((x2b).wrapping_add((188u64) as usize) as *const u8, t32, 200);
			let t34 = mul_r(x5, t33);
			let t35 = add_r(t34, x10);
			let t36 = splat(4u32);
			let t37 = mul_r(t36, t35);
			let t38 = add_r(x3, t37);
			let t39: [uint32x4_t; 8] = lo(t38);
			let t40 = add64(t31, cat_w(t39, [Z; 8]));
			x11 = lda_u32(t40, t13);
			let t41 = ix_on(t13, t29);
			let t42 = ld_u64(x1b as *const u8, t41, 40);
			let t43 = ix_on(t13, t29);
			let t44 = ld_u32((x1b).wrapping_add((20u64) as usize) as *const u8, t43, 40);
			let t45 = splat(8u32);
			let t46 = mul_r(t45, x11);
			let t47 = add_r(t44, t46);
			let t48: [uint32x4_t; 8] = lo(t47);
			let t49 = add64(t42, cat_w(t48, [Z; 8]));
			let t50 = lda_u64(t49, t13);
			let t51: [uint32x4_t; 8] = lo(t50);
			let t52 = ix_on(t13, t0);
			let t53 = ld_u32((x2b).wrapping_add((196u64) as usize) as *const u8, t52, 200);
			let t54 = sub_r(t53, t3);
			let t55 = and_r(t51, t54);
			let t56 = clt_r(t55, x6);
			let t57 = and_r(t13, t56);
			{
				let t58 = add_r(x10, t3);
				x8 = bsl_r(t57, t58, x8);
			}
			let t59 = bic_r(t13, t56);
			{
				x9 = bsl_r(t59, x10, x9);
			}
		}
		let t60 = splat(32u32);
		let t61 = add_r(x7, t60);
		let t62 = i1983d2922802057f(l, lid0, live, x0, t61, 4u32);
		let t63 = splat(4u32);
		let t64 = mul_r(t63, x6);
		let t65 = add_r(t62, t64);
		let t66: [uint32x4_t; 8] = lo(t65);
		let t67 = add64(x0, cat_w(t66, [Z; 8]));
		sta_u32(t67, live, x8);
	}
}

/// `consolidate_ranks_items_inner`.
#[inline(never)]
pub(super) unsafe fn i66fdcb72228a7b3f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t0 = iota(gid0);
		let t1 = [Z; 8];
		let t2 = cne_r(t0, t1);
		let t3 = and_r(live, t2);
		{
			live = bic_r(live, t3);
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t4: bool = (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
				if t4 {
					let t5 = i1cf5822ae9a62d6d(l, lid0, live, x9);
					t4 = !(t5);
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t11 = ida7d2b080f7e5a9f(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			ia8785de5dfb9ce94(l, lid0, live, arg5, x3);
		}
	}
}

