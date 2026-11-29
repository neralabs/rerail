//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `reach`.
#[inline(never)]
pub(super) unsafe fn i00c949f16db3b92a(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u32, x2: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64((((x1) as u64)).wrapping_mul(4u64)));
	let t1 = lda_u32(t0, live);
	let t2: [uint32x4_t; 8] = lo(t1);
	let t3 = ge64(cat_w(t2, [Z; 8]), x2);
	let t4 = and_r(live, t3);
	{
		let t5 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(t4, t5, res);
		live = bic_r(live, t4);
	}
	if any(&live) {
		let t6 = add64(x0, splat64(((((30u32).wrapping_add(x1)) as u64)).wrapping_mul(4u64)));
		let t7 = lt64(splat64(4294967295u64), x2);
		let mut t8 = [Z; 8];
		let t9 = and_r(live, t7);
		let t10 = bic_r(live, t7);
		{
			let t11 = splat(4294967295u32);
			t8 = bsl_r(t9, t11, t8);
		}
		{
			let t12: [uint32x4_t; 8] = lo(x2);
			t8 = bsl_r(t10, t12, t8);
		}
		let t13 = i6c8027679f02557e(l, lid0, live, t6, t8);
		let t14 = add64(x0, splat64((91u64).wrapping_mul(4u64)));
		let t15 = splat(1u32);
		sta_u32(t14, live, t15);
		let t16 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(live, t16, res);
		live = bic_r(live, live);
	}
	res
}

/// `state_get`.
#[inline(always)]
pub(super) unsafe fn i011cb8bff17e8537(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = i5c6ebbf52ebf878a(l, lid0, live, x0, x1, x2);
	let t1 = i6521578ba54439a8(l, lid0, live, x0, t0);
	res = ifd15e5b3859e8699(l, lid0, live, (t1.as_ptr() as *const u8), 0u32, x2, x3);
	return res;
}

/// `rr_sym_at`.
#[inline(never)]
pub(super) unsafe fn i02002c7a33a06b8c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = add64((*x0)[2], splat64(344u64));
	let t1 = lda_u32(t0, live);
	let t2 = add64((*x0)[2], splat64(348u64));
	let t3 = lda_u32(t2, live);
	let t4 = add_r(t1, t3);
	let t5 = splat(7u32);
	let t6 = add_r(t4, t5);
	let t7 = splat(!(7u32));
	let t8 = and_r(t6, t7);
	let t9 = splat(488u32);
	let t10 = add_r(t9, t8);
	let t11 = splat(8u32);
	let t12 = mul_r(t11, x1);
	let t13 = add_r(t10, t12);
	res = cat_w(lo(t13), [Z; 8]);
	return res;
}

/// `consolidate_digests_inner`.
#[inline(never)]
pub(super) unsafe fn i0259ac0042af6e80(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x18: u32 = 0;
	let [mut x11, mut x13] = [[Z; 8]; 2];
	let mut x17 = [Z; 16];
	let mut live = splat(u32::MAX);
	let t0 = [Z; 8];
	x11 = t0;
	let t1 = splat64(((arg5) as usize as u64));
	let t2 = splat(x8);
	x12 = icf065a5c001492ad(l, lid0, t1, x3, t2, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = (arg1).wrapping_add((((((((x12).wrapping_mul(a0)) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg2 = (arg2).wrapping_add(((((((x12).wrapping_mul(a1)) as u64)) as u64 as usize as *const u8)) as usize);
	arg4 = (arg4).wrapping_add((((((((x12).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg5 = (arg5).wrapping_add((((((((x12).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	let t3 = splat(x8);
	x13 = sub_r(t3, x11);
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else if false {
		let t4 = splat((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t5 = cge_r(x13, t4);
		let t6 = mvn_r(t5);
		let mut t7: [uint32x4_t; 8] = t5;
		if any(&t6) {
			let t8 = splat64(((arg5) as usize as u64));
			let t9 = i1a84ecdfbff114bd(l, lid0, t6, t8);
			t7 = bsl_r(t6, t9, t7);
		}
		let mut t10 = [Z; 8];
		let t11 = mvn_r(t7);
		{
			let t12 = splat(1u32);
			t10 = bsl_r(t7, t12, t10);
		}
		{
			t10 = bsl_r(t11, t0, t10);
		}
		(arg8.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<3>(t10[7]));
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t13 = iota(x9);
		let t14 = ceq_r(t13, t0);
		let t15 = and_r(live, t14);
		{
			let t16 = splat((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t17 = cge_r(x13, t16);
			let t18 = bic_r(t15, t17);
			let mut t19: [uint32x4_t; 8] = t17;
			if any(&t18) {
				let t20 = splat64(((arg5) as usize as u64));
				let t21 = i1a84ecdfbff114bd(l, lid0, t18, t20);
				t19 = bsl_r(t18, t21, t19);
			}
			let mut t22 = [Z; 8];
			let t23 = and_r(t15, t19);
			let t24 = bic_r(t15, t19);
			{
				let t25 = splat(1u32);
				t22 = bsl_r(t23, t25, t22);
			}
			{
				t22 = bsl_r(t24, t0, t22);
			}
			let t26 = bits(&t15);
			if t26 != 0 {
			    let j = 31 - t26.leading_zeros() as usize;
			    (arg8.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t22)[j]);
			}
		}
	}
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	x14 = (((arg8.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t27 = splat64(((arg1) as usize as u64));
	let t28 = splat64(((arg2) as usize as u64));
	let t29 = ib41b5a78b74d4aef(l, lid0, splat(u32::MAX), arg0, t27, t28, ((1i32) != 0));
	let t30 = splat64(((arg0) as usize as u64));
	let t31 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t32 = if7427150a26a82ee(l, lid0, splat(u32::MAX), t30, t31);
	let t33 = iota(0u32);
	let t34 = ld_u32(((t29.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t33, 40);
	let t35 = i07cae3d296f5f096(l, lid0, splat(u32::MAX), t32, t34);
	let t36 = splat64(((arg0) as usize as u64));
	let t37 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = if7427150a26a82ee(l, lid0, splat(u32::MAX), t36, t37);
	let t38 = addrs_w(x17, splat(u32::MAX));
	let t39 = splat64(((arg0) as usize as u64));
	let t40 = splat((arg1.wrapping_add((3u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t41 = if7427150a26a82ee(l, lid0, splat(u32::MAX), t39, t40);
	let t42 = ld_u32(((t29.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t33, 40);
	let t43 = i59cad0beffe4ce0c(l, lid0, splat(u32::MAX), (t29.as_ptr() as *const u8), 0u32);
	let t44 = ld_u32((t43.as_ptr() as *const u8) as *const u8, t33, 184);
	let t45 = i700a268a2eaa4296(l, lid0, splat(u32::MAX), (t35.as_ptr() as *const u8), 0u32);
	let t46 = mul_r(t44, t45);
	let t47 = i543239df0bdaf391(l, lid0, splat(u32::MAX), t41, t42, t46);
	i0448f7efe28a1d08(l, lid0, (t29.as_ptr() as *const u8), 0u32, (t35.as_ptr() as *const u8), 0u32, (t47.as_ptr() as *const u8), 0u32, x13, x9, x10, arg8_x7);
}

/// `order_rank_items_n`.
#[inline(never)]
pub(super) unsafe fn i0264c8c01363146b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let [mut x6_92, mut x6_120] = [[Z; 8]; 2];
	let mut x7 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat64(((x1) as usize as u64));
	let t1 = splat64(((x2) as usize as u64));
	let t2 = ica7389230d298e3d(l, lid0, live, arg0, t0, t1);
	let t3 = iota(0u32);
	let t4 = ix_on(live, t3);
	x6_92 = ld_u32((t2.as_ptr() as *const u8).wrapping_add(92) as *const u8, t4, 128);
	let t5 = ix_on(live, t3);
	let t6 = ld_u8((t2.as_ptr() as *const u8).wrapping_add(120) as *const u8, t5, 128);
	x6_120 = tst_r(t6, t6);
	let t7 = splat64(((arg0) as usize as u64));
	let t8 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = i335cdf2d5e145d93(l, lid0, live, t7, t8);
	let t9 = addrs_w(x7, live);
	let mut t10 = [Z; 8];
	let t11 = and_r(live, x6_120);
	let t12 = bic_r(live, x6_120);
	{
		let t13 = [Z; 8];
		t10 = bsl_r(t11, t13, t10);
	}
	{
		t10 = bsl_r(t12, x6_92, t10);
	}
	res = t10;
	return res;
}

/// `phase_kill`.
#[inline(never)]
pub(super) unsafe fn i02aaa506e32ac5fe(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8]) {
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
	x4 = i2980b51c9be9fa72(l, lid0, live, x0b, x0i, t12, x3);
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

/// `k0_text`.
#[inline(always)]
pub(super) unsafe fn i039c6aea1a4f3fb1(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = i052f74b3d7a04755(l, lid0, live, x0b, x0i, x1);
	res = cat_w(lo(t0), [Z; 8]);
	return res;
}

/// `clif_col_get`.
#[inline(never)]
pub(super) unsafe fn i03a2abab0c3742d7(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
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
	let t26 = and_r(live, t25);
	if any(&t26) {
		x43 = and_r(x8, splat64(18446744073709551614u64));
		x44 = add64(x4, x43);
		x45 = lo(x7);
		x46 = if895a9bd842349f9(l, lid0, t26, x0, x44, x45);
		x47 = x46;
		x9 = bsl_w(t26, x47, x9);
	}
	let t27 = bic_r(live, t25);
	if any(&t27) {
		let t28 = add64(x0, x4);
		x48 = lda_u32(t28, t27);
		let t29 = i8f7e2b042a67635c(l, lid0, t27, x0, x4, x5, x6);
		x10 = bsl_w(t27, t29, x10);
		let t30 = splat(4u32);
		let t31 = ceq_r(x48, t30);
		x49 = core::array::from_fn(|r| vshrq_n_u32::<31>(t31[r]));
		let t32 = cne_r(x49, t24);
		let t33 = and_r(t32, t27);
		if any(&t33) {
			let t34 = add64(x0, x10);
			let t35 = lda_u32(t34, t27);
			x12 = bsl_r(t27, t35, x12);
			let t36 = cat_w(lo(x12), [Z; 8]);
			x13 = bsl_w(t27, t36, x13);
			let t37 = add64(x4, splat64(4u64));
			let t38 = add64(x0, t37);
			let t39 = lda_u32(t38, t27);
			x14 = bsl_r(t27, t39, x14);
			let t40 = ceq_r(x14, t1);
			let t41: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t40[r]));
			x50 = bsl_r(t27, t41, x50);
			let t42 = cne_r(x50, t24);
			let t43 = and_r(t42, t27);
			if any(&t43) {
				x51 = bsl_w(t27, x13, x51);
				x15 = bsl_w(t27, x51, x15);
			} else {
				let t44 = splat(((18446744071562067968u64) as u32));
				let t45 = ceq_r(x14, t44);
				let t46: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t45[r]));
				x52 = bsl_r(t27, t46, x52);
				let t47 = cne_r(x52, t24);
				let t48 = and_r(t47, t27);
				if any(&t48) {
					let t49 = sx64(x12);
					x53 = bsl_w(t27, t49, x53);
					x54 = bsl_w(t27, x53, x54);
					x16 = bsl_w(t27, x54, x16);
				} else {
					let t50 = sx64(x14);
					x55 = bsl_w(t27, t50, x55);
					let t51 = shl64(x55, ((3u64) as u32));
					x56 = bsl_w(t27, t51, x56);
					let t52 = add64(x4, x56);
					x17 = bsl_w(t27, t52, x17);
					let t53 = add64(x0, x17);
					let t54 = lda_u32(t53, t27);
					x57 = bsl_r(t27, t54, x57);
					x58 = 0u32;
					x59 = x58;
					x60 = bsl_r(t27, x57, x60);
					let t55 = splat(x59);
					x18 = bsl_r(t27, t55, x18);
					x19 = bsl_r(t27, x60, x19);
					let mut t56 = t27;
					let mut t57 = [Z; 8];
					loop {
						// Lanes part: each its own rounds.
						let t58 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
						t56 = core::array::from_fn(|r| vandq_u32(vbicq_u32(t56[r], t57[r]), t58[r]));
						if !(any(&t56)) { break; }
						let mut t59 = [Z; 8];
						let t60 = clt_r(x18, x19);
						x61 = core::array::from_fn(|r| vshrq_n_u32::<31>(t60[r]));
						let t61 = cne_r(x61, t24);
						let t62 = and_r(t56, t61);
						if any(&t62) {
							x62 = sub_r(x19, x18);
							x63 = core::array::from_fn(|r| vshlq_u32(x62[r], vnegq_s32(vdupq_n_s32(((1u32) & 31) as i32))));
							x64 = add_r(x18, x63);
							x65 = cat_w(lo(x64), [Z; 8]);
							x66 = shl64(x65, ((3u64) as u32));
							x67 = add64(x17, x66);
							let t63 = add64(x67, splat64(8u64));
							let t64 = add64(x0, t63);
							x68 = lda_u32(t64, t62);
							let t65 = cle_r(x68, x6);
							x69 = core::array::from_fn(|r| vshrq_n_u32::<31>(t65[r]));
							x70 = add_r(x64, t21);
							let t66 = cne_r(x69, t24);
							let mut t67 = [Z; 8];
							let t68 = and_r(t62, t66);
							let t69 = bic_r(t62, t66);
							{
								t67 = bsl_r(t68, x70, t67);
							}
							{
								t67 = bsl_r(t69, x18, t67);
							}
							x71 = t67;
							let t70 = cne_r(x69, t24);
							let mut t71 = [Z; 8];
							let t72 = and_r(t62, t70);
							let t73 = bic_r(t62, t70);
							{
								t71 = bsl_r(t72, x19, t71);
							}
							{
								t71 = bsl_r(t73, x64, t71);
							}
							x72 = t71;
							x73 = x71;
							x74 = x72;
							x18 = bsl_r(t62, x73, x18);
							x19 = bsl_r(t62, x74, x19);
							t59 = orr_r(t59, t62);
						}
						let t74 = bic_r(t56, t61);
						if any(&t74) {
							x75 = x18;
							x20 = bsl_r(t74, x75, x20);
							t57 = orr_r(t57, t74);
						}
					}
					let t75 = and_r(t27, live);
					if any(&t75) {
						let t76 = cat_w(lo(x20), [Z; 8]);
						x76 = bsl_w(t75, t76, x76);
						let t77 = shl64(x76, ((3u64) as u32));
						x77 = bsl_w(t75, t77, x77);
						let t78 = add64(x17, x77);
						x78 = bsl_w(t75, t78, x78);
						let t79 = add64(x78, splat64(4u64));
						let t80 = add64(x0, t79);
						let t81 = lda_u32(t80, t75);
						x79 = bsl_r(t75, t81, x79);
						let t82 = cat_w(lo(x79), [Z; 8]);
						x80 = bsl_w(t75, t82, x80);
						let t83 = shl64(x80, ((32u64) as u32));
						x81 = bsl_w(t75, t83, x81);
						let t84 = orr_r(x81, x13);
						x82 = bsl_w(t75, t84, x82);
						x83 = bsl_w(t75, x82, x83);
						x16 = bsl_w(t75, x83, x16);
					}
				}
				let t85 = and_r(t27, live);
				if any(&t85) {
					x84 = bsl_w(t85, x16, x84);
					x15 = bsl_w(t85, x84, x15);
				}
			}
			let t86 = and_r(t27, live);
			if any(&t86) {
				x85 = bsl_w(t86, x15, x85);
				x11 = bsl_w(t86, x85, x11);
			}
		} else {
			let t87 = add64(x0, x10);
			let t88 = lda_u64(t87, t27);
			x86 = bsl_w(t27, t88, x86);
			x87 = bsl_w(t27, x86, x87);
			x11 = bsl_w(t27, x87, x11);
		}
		let t89 = and_r(t27, live);
		if any(&t89) {
			x88 = x11;
			x9 = bsl_w(t89, x88, x9);
		}
	}
	if any(&live) {
		res = bsl_w(live, x9, res);
		live = bic_r(live, live);
	}
	res
}

/// `text_next`.
#[inline(never)]
pub(super) unsafe fn i03e3f4a7294fd5e6(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: &mut [uint32x4_t; 8], x2: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [[Z; 8]; 4];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t1, 56);
	let t3 = cge_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t2);
	let t4 = and_r(live, t3);
	{
		let t5 = [Z; 8];
		res = bsl_r(t4, t5, res);
		live = bic_r(live, t4);
	}
	if any(&live) {
		let t6 = ix_on(live, t0);
		let t7 = ld_u64(x0b as *const u8, t6, 56);
		let t8 = (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0];
		let t9 = splat(1u32);
		let t10 = add_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t9);
		(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, t10, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
		let t11: [uint32x4_t; 8] = lo(t8);
		let t12 = add64(t7, cat_w(t11, [Z; 8]));
		x3 = lda_u8(t12, live);
		let t13 = ix_on(live, t0);
		let t14 = ld_u8((x0b).wrapping_add((16u64) as usize) as *const u8, t13, 56);
		let t15: [uint32x4_t; 8] = core::array::from_fn(|r| vceqzq_u32(t14[r]));
		let t16 = splat(92u32);
		let t17 = cne_r(x3, t16);
		let t18 = orr_r(t15, t17);
		let t19 = and_r(live, t18);
		if any(&t19) {
			let t20 = splat(128u32);
			let t21 = clt_r(x3, t20);
			let mut t22 = [Z; 8];
			let t23 = and_r(t19, t21);
			let t24 = bic_r(t19, t21);
			{
				t22 = bsl_r(t23, t9, t22);
			}
			{
				let t25 = splat(224u32);
				let t26 = clt_r(x3, t25);
				let mut t27 = [Z; 8];
				let t28 = and_r(t24, t26);
				let t29 = bic_r(t24, t26);
				{
					let t30 = splat(2u32);
					t27 = bsl_r(t28, t30, t27);
				}
				{
					let t31 = splat(240u32);
					let t32 = clt_r(x3, t31);
					let mut t33 = [Z; 8];
					let t34 = and_r(t29, t32);
					let t35 = bic_r(t29, t32);
					{
						let t36 = splat(3u32);
						t33 = bsl_r(t34, t36, t33);
					}
					{
						let t37 = splat(4u32);
						t33 = bsl_r(t35, t37, t33);
					}
					t27 = bsl_r(t29, t33, t27);
				}
				t22 = bsl_r(t24, t27, t22);
			}
			x4 = t22;
			(*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t19, x3, (*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 8]; 1]))[0]);
			x5 = 1u32;
			let mut t38 = t19;
			loop {
				// Lanes part: each its own rounds.
				let t39 = splat(x5);
				let t40 = clt_r(t39, x4);
				let t41 = ix_on(t38, t0);
				let t42 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t41, 56);
				let t43 = clt_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t42);
				let t44 = and_r(t40, t43);
				t38 = and_r(t38, t44);
				if !(any(&t38)) { break; }
				let t45 = ix_on(t38, t0);
				let t46 = ld_u64(x0b as *const u8, t45, 56);
				let t47 = (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0];
				let t48 = add_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t9);
				(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t38, t48, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
				let t49: [uint32x4_t; 8] = lo(t47);
				let t50 = add64(t46, cat_w(t49, [Z; 8]));
				let t51 = lda_u8(t50, t38);
				let t52: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t51[r], vdupq_n_s32((((8u32).wrapping_mul(x5)) & 31) as i32)));
				let t53 = orr_r((*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 8]; 1]))[0], t52);
				(*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t38, t53, (*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 8]; 1]))[0]);
				let t54 = and_r(t38, live);
				let t55 = x5;
				x5 = (x5).wrapping_add(1u32);
			}
			res = bsl_r(t19, x4, res);
			live = bic_r(live, t19);
		}
		if any(&live) {
			let t56 = ix_on(live, t0);
			let t57 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t56, 56);
			let t58 = cge_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t57);
			let t59 = and_r(live, t58);
			if any(&t59) {
				let t60 = i6f2a6b6b49b16ad8(l, lid0, t59, t16, &mut (*x2));
				res = bsl_r(t59, t60, res);
				live = bic_r(live, t59);
			}
			if any(&live) {
				let t61 = ix_on(live, t0);
				let t62 = ld_u64(x0b as *const u8, t61, 56);
				let t63 = (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0];
				let t64 = add_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t9);
				(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, t64, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
				let t65: [uint32x4_t; 8] = lo(t63);
				let t66 = add64(t62, cat_w(t65, [Z; 8]));
				x6 = lda_u8(t66, live);
				let t67 = [vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6)];
				let t68: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(117u32)), vdupq_n_u32(5), t67[r]));
				let t69: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(114u32)), vdupq_n_u32(4), t68[r]));
				let t70: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(116u32)), vdupq_n_u32(3), t69[r]));
				let t71: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(110u32)), vdupq_n_u32(2), t70[r]));
				let t72: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(92u32)), vdupq_n_u32(1), t71[r]));
				let t73: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(34u32)), Z, t72[r]));
				let t74 = t73;
				't75: {
					let t76: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], Z)));
					if any(&t76) {
						let t77 = splat(34u32);
						let t78 = i6f2a6b6b49b16ad8(l, lid0, t76, t77, &mut (*x2));
						res = bsl_r(t76, t78, res);
						live = bic_r(live, t76);
					}
					let t79: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(1))));
					if any(&t79) {
						let t80 = i6f2a6b6b49b16ad8(l, lid0, t79, t16, &mut (*x2));
						res = bsl_r(t79, t80, res);
						live = bic_r(live, t79);
					}
					let t81: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(2))));
					if any(&t81) {
						let t82 = splat(10u32);
						let t83 = i6f2a6b6b49b16ad8(l, lid0, t81, t82, &mut (*x2));
						res = bsl_r(t81, t83, res);
						live = bic_r(live, t81);
					}
					let t84: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(3))));
					if any(&t84) {
						let t85 = splat(9u32);
						let t86 = i6f2a6b6b49b16ad8(l, lid0, t84, t85, &mut (*x2));
						res = bsl_r(t84, t86, res);
						live = bic_r(live, t84);
					}
					let t87: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(4))));
					if any(&t87) {
						let t88 = splat(13u32);
						let t89 = i6f2a6b6b49b16ad8(l, lid0, t87, t88, &mut (*x2));
						res = bsl_r(t87, t89, res);
						live = bic_r(live, t87);
					}
					let t90: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(5))));
					if any(&t90) {
						let t91 = ia5233aac5df961ab(l, lid0, t90, x0b, x0i, &mut (*x1));
						x7 = bsl_r(t90, t91, x7);
						let t92 = splat(4294967295u32);
						let t93 = ceq_r(x7, t92);
						let mut t94 = [Z; 8];
						let t95 = and_r(t90, t93);
						let t96 = bic_r(t90, t93);
						{
							t94 = bsl_r(t95, t92, t94);
						}
						if any(&t96) {
							let t97 = i6f2a6b6b49b16ad8(l, lid0, t96, x7, &mut (*x2));
							t94 = bsl_r(t96, t97, t94);
						}
						res = bsl_r(t90, t94, res);
						live = bic_r(live, t90);
					}
					let t98: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(6))));
					if any(&t98) {
						let t99 = (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0];
						let t100 = sub_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t9);
						(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t98, t100, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
						let t101 = i6f2a6b6b49b16ad8(l, lid0, t98, t16, &mut (*x2));
						res = bsl_r(t98, t101, res);
						live = bic_r(live, t98);
					}
				}
			}
		}
	}
	res
}

/// `consolidate_xpasses_inner`.
#[inline(never)]
pub(super) unsafe fn i043cb0b9afdbb360(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let t0 = splat64(((arg1) as usize as u64));
	let mut arg1_w: [uint32x4_t; 16] = t0;
	let t1 = splat64(((arg2) as usize as u64));
	let mut arg2_w: [uint32x4_t; 16] = t1;
	let t2 = splat64(((arg4) as usize as u64));
	let mut arg4_w: [uint32x4_t; 16] = t2;
	let t3 = splat64(((arg5) as usize as u64));
	let mut arg5_w: [uint32x4_t; 16] = t3;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x7, mut x8, mut x9, mut x14] = [[Z; 8]; 4];
	let mut x12 = [Z; 16];
	let mut live = splat(u32::MAX);
	x7 = [Z; 8];
	let t4 = iota(gid0);
	let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t4[r], vdupq_n_s32(-5)));
	x8 = ib21ad43f25f07742(l, lid0, arg5_w, x3, t5, &mut x7);
	let t6 = splat(4294967295u32);
	let t7 = ceq_r(x8, t6);
	{
		live = bic_r(live, t7);
	}
	if any(&live) {
		let t8 = splat(a0);
		let t9 = mul_r(x8, t8);
		let t10: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t9[r]));
		let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t9[r]));
		let t12 = cat_w(t10, t11);
		arg1_w = add64(arg1_w, t12);
		let t13 = addrs_w(arg1_w, live);
		let t14 = splat(a1);
		let t15 = mul_r(x8, t14);
		let t16: [uint32x4_t; 8] = lo(t15);
		arg2_w = add64(arg2_w, cat_w(t16, [Z; 8]));
		let t17 = addrs_w(arg2_w, live);
		let t18 = splat((((107u32) & (!(15u32)))).wrapping_add(192u32));
		let t19 = mul_r(x8, t18);
		let t20: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t19[r]));
		let t21: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t19[r]));
		let t22 = cat_w(t20, t21);
		arg4_w = add64(arg4_w, t22);
		let t23 = addrs_w(arg4_w, live);
		let t24 = splat((((107u32) & (!(15u32)))).wrapping_add(192u32));
		let t25 = mul_r(x8, t24);
		let t26: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t25[r]));
		let t27: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t25[r]));
		let t28 = cat_w(t26, t27);
		arg5_w = add64(arg5_w, t28);
		let t29 = addrs_w(arg5_w, live);
		let t30 = splat(32u32);
		let t31 = mul_r(x7, t30);
		x9 = sub_r(t4, t31);
		let t32 = add64(arg4_w, splat64(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64)));
		let t33: [usize; 32] = core::array::from_fn(|j| t23[j].wrapping_add((((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64)) as u64 as usize));
		let t34 = ldj_u32(|j| (t33[j] as *const u8) as *const u8);
		let t35 = cge_r(x9, t34);
		let t36 = bic_r(live, t35);
		let mut t37: [uint32x4_t; 8] = t35;
		if any(&t36) {
			let t38 = i1a84ecdfbff114bd(l, lid0, t36, arg5_w);
			t37 = bsl_r(t36, t38, t37);
		}
		let t39 = and_r(live, t37);
		{
			live = bic_r(live, t39);
		}
		if any(&live) {
			let t40 = ie7cf7afd1c6d7b43(l, lid0, live, arg0, arg1_w, arg2_w, ((1i32) != 0));
			let t41 = add64(arg1_w, splat64((1u64).wrapping_mul(4u64)));
			let t42: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add(((1u64).wrapping_mul(4u64)) as u64 as usize));
			let t43 = ldj_u32(|j| (t42[j] as *const u8) as *const u8);
			let t44 = splat64(((arg0) as usize as u64));
			let t45 = if7427150a26a82ee(l, lid0, live, t44, t43);
			let t46 = iota(0u32);
			let t47 = ix_on(live, t46);
			let t48 = ld_u32(((t40.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t47, 40);
			let t49 = i07cae3d296f5f096(l, lid0, live, t45, t48);
			let t50 = add64(arg1_w, splat64((1u64).wrapping_mul(4u64)));
			let t51: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add(((1u64).wrapping_mul(4u64)) as u64 as usize));
			let t52 = ldj_u32(|j| (t51[j] as *const u8) as *const u8);
			let t53 = splat64(((arg0) as usize as u64));
			x12 = if7427150a26a82ee(l, lid0, live, t53, t52);
			let t54 = addrs_w(x12, live);
			let t55 = add64(arg1_w, splat64((3u64).wrapping_mul(4u64)));
			let t56: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add(((3u64).wrapping_mul(4u64)) as u64 as usize));
			let t57 = ldj_u32(|j| (t56[j] as *const u8) as *const u8);
			let t58 = splat64(((arg0) as usize as u64));
			let t59 = if7427150a26a82ee(l, lid0, live, t58, t57);
			let t60 = ix_on(live, t46);
			let t61 = ld_u32(((t40.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t60, 40);
			let t62 = i59cad0beffe4ce0c(l, lid0, live, (t40.as_ptr() as *const u8), 0u32);
			let t63 = ix_on(live, t46);
			let t64 = ld_u32((t62.as_ptr() as *const u8) as *const u8, t63, 184);
			let t65 = i700a268a2eaa4296(l, lid0, live, (t49.as_ptr() as *const u8), 0u32);
			let t66 = mul_r(t64, t65);
			let t67 = i543239df0bdaf391(l, lid0, live, t59, t61, t66);
			let t68 = ix_on(live, t46);
			let t69 = ld_u64((t49.as_ptr() as *const u8) as *const u8, t68, 64);
			let t70 = i8f5c2dc3a8947b95(l, lid0, live, (t49.as_ptr() as *const u8), 0u32);
			let t71 = splat(24u32);
			x14 = ief2a7f47b6ddd250(l, lid0, live, t69, t71, t70);
			let t72 = clt_r(x9, x14);
			let t73 = and_r(live, t72);
			if any(&t73) {
				let t74 = ieea71350138890cb(l, lid0, t73, (t49.as_ptr() as *const u8), 0u32);
				let t75 = ix_on(t73, t46);
				let t76 = ld_u64((t49.as_ptr() as *const u8) as *const u8, t75, 64);
				let t77 = ix_on(t73, t46);
				let t78 = ld_u64((t49.as_ptr() as *const u8) as *const u8, t77, 64);
				let t79 = ix_on(t73, t46);
				let t80 = ld_u32(((t49.as_ptr() as *const u8)).wrapping_add((16u64) as usize) as *const u8, t79, 64);
				let t81 = ix_on(t73, t46);
				let t82 = ld_u32(((t49.as_ptr() as *const u8)).wrapping_add((20u64) as usize) as *const u8, t81, 64);
				let t83 = i8f5c2dc3a8947b95(l, lid0, t73, (t49.as_ptr() as *const u8), 0u32);
				i89000fd6eb4fcef9(l, lid0, t73, (t74.as_ptr() as *const u8), 0u32, t76, 24u32, t78, t80, t82, t83, x9);
			}
			let t84 = bic_r(live, t72);
			if any(&t84) {
				let t85 = i1f937ad230ade49f(l, lid0, t84, (t40.as_ptr() as *const u8), 0u32, x12);
				let t86 = i0e149bdfb55197f2(l, lid0, t84, (t67.as_ptr() as *const u8), 0u32, (t85.as_ptr() as *const u8), 0u32);
				let t87 = ix_on(t84, t46);
				let t88 = ld_u64((t49.as_ptr() as *const u8) as *const u8, t87, 64);
				let t89 = ix_on(t84, t46);
				let t90 = ld_u64((t67.as_ptr() as *const u8) as *const u8, t89, 40);
				let t91 = ix_on(t84, t46);
				let t92 = ld_u32(((t67.as_ptr() as *const u8)).wrapping_add((24u64) as usize) as *const u8, t91, 40);
				let t93 = ix_on(t84, t46);
				let t94 = ld_u32(((t67.as_ptr() as *const u8)).wrapping_add((28u64) as usize) as *const u8, t93, 40);
				let t95 = i59cad0beffe4ce0c(l, lid0, t84, (t40.as_ptr() as *const u8), 0u32);
				let t96 = ix_on(t84, t46);
				let t97 = ld_u32((t95.as_ptr() as *const u8) as *const u8, t96, 184);
				let t98 = i700a268a2eaa4296(l, lid0, t84, (t49.as_ptr() as *const u8), 0u32);
				let t99 = mul_r(t97, t98);
				let t100 = sub_r(x9, x14);
				i2860ca4a605641d4(l, lid0, t84, (t86.as_ptr() as *const u8), 0u32, t88, 32u32, t90, t92, t94, t99, t100);
			}
		}
	}
}

/// `phase_digests`.
#[inline(never)]
pub(super) unsafe fn i0448f7efe28a1d08(l: &Launch, lid0: u32, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: [uint32x4_t; 8], x4: u32, x5: u32, arg8_x6: *const u8) {
	let mut x9: u32 = 0;
	let [mut x7, mut x10, mut x11] = [[Z; 8]; 3];
	let [mut x8, mut x12, mut x13_0, mut x13_8] = [[Z; 16]; 4];
	let mut live = splat(u32::MAX);
	x7 = i8f5c2dc3a8947b95(l, lid0, splat(u32::MAX), x1b, x1i);
	let t0 = splat64(0u64);
	x8 = t0;
	x9 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x9) < (64u32))) { break; }
		let t1 = splat(64u32);
		let t2 = mul_r(x3, t1);
		let t3 = splat(x9);
		let t4 = add_r(t2, t3);
		let t5 = iota(x4);
		x10 = add_r(t4, t5);
		let t6 = clt_r(x10, x7);
		let t7 = iota(x4.wrapping_add(x9));
		let t8 = clt_r(t7, t1);
		x11 = and_r(t8, t6);
		x12 = t0;
		if any(&x11) {
			let t9 = iota(x1i);
			let t10 = ix_on(x11, t9);
			let t11 = ld_u64(x1b as *const u8, t10, 64);
			let t12 = ix_on(x11, t9);
			let t13 = ld_u32((x1b).wrapping_add((36u64) as usize) as *const u8, t12, 64);
			let t14 = splat(4u32);
			let t15 = mul_r(t14, x10);
			let t16 = add_r(t13, t15);
			let t17: [uint32x4_t; 8] = lo(t16);
			let t18 = add64(t11, cat_w(t17, [Z; 8]));
			let t19 = lda_u32(t18, x11);
			let t20 = i8b09904e6595bcaa(l, lid0, x11, x0b, x0i, t19);
			x12 = bsl_w(x11, t20, x12);
			let t21 = ix_on(x11, t9);
			let t22 = ld_u64(x1b as *const u8, t21, 64);
			let t23 = ix_on(x11, t9);
			let t24 = ld_u32((x1b).wrapping_add((40u64) as usize) as *const u8, t23, 64);
			let t25 = mul_r(t14, x10);
			let t26 = add_r(t24, t25);
			let t27: [uint32x4_t; 8] = lo(t26);
			let t28 = add64(t22, cat_w(t27, [Z; 8]));
			let t29 = lda_u32(t28, x11);
			let t30 = splat(1u32);
			let t31 = ceq_r(t29, t30);
			let mut t32 = [Z; 16];
			let t33 = and_r(x11, t31);
			let t34 = bic_r(x11, t31);
			{
				t32 = bsl_w(t33, x12, t32);
			}
			{
				let t35 = sub64(splat64(0u64), x12);
				t32 = bsl_w(t34, t35, t32);
			}
			x12 = bsl_w(x11, t32, x12);
		}
		let t36 = i9fb54c49e63e76b8(l, lid0, x12, x4, x5, arg8_x6);
		let t37 = iota(0u32);
		x13_0 = ld_u64((t36.as_ptr() as *const u8) as *const u8, t37, 16);
		x13_8 = ld_u64((t36.as_ptr() as *const u8).wrapping_add(8) as *const u8, t37, 16);
		if any(&x11) {
			let t38 = add64(x8, x13_0);
			let t39 = iota(x2i);
			let t40 = ix_on(x11, t39);
			let t41 = ld_u64(x2b as *const u8, t40, 40);
			let t42 = ix_on(x11, t39);
			let t43 = ld_u32((x2b).wrapping_add((8u64) as usize) as *const u8, t42, 40);
			let t44 = splat(8u32);
			let t45 = mul_r(t44, x10);
			let t46 = add_r(t43, t45);
			let t47: [uint32x4_t; 8] = lo(t46);
			let t48 = add64(t41, cat_w(t47, [Z; 8]));
			sta_u64(t48, x11, t38);
		}
		x8 = add64(x8, x13_8);
		x9 = (x9).wrapping_add(x5);
	}
	if (((x4) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 31))) {
	} else if false {
		let t49 = iota(x2i);
		let t50 = ld_u64(x2b as *const u8, t49, 40);
		let t51 = ld_u32((x2b).wrapping_add((12u64) as usize) as *const u8, t49, 40);
		let t52 = splat(8u32);
		let t53 = mul_r(t52, x3);
		let t54 = add_r(t51, t53);
		let t55: [uint32x4_t; 8] = lo(t54);
		let t56 = add64(t50, cat_w(t55, [Z; 8]));
		staf_u64(t56, x8);
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t57 = iota(x4);
		let t58 = [Z; 8];
		let t59 = ceq_r(t57, t58);
		let t60 = and_r(live, t59);
		if any(&t60) {
			let t61 = iota(x2i);
			let t62 = ix_on(t60, t61);
			let t63 = ld_u64(x2b as *const u8, t62, 40);
			let t64 = ix_on(t60, t61);
			let t65 = ld_u32((x2b).wrapping_add((12u64) as usize) as *const u8, t64, 40);
			let t66 = splat(8u32);
			let t67 = mul_r(t66, x3);
			let t68 = add_r(t65, t67);
			let t69: [uint32x4_t; 8] = lo(t68);
			let t70 = add64(t63, cat_w(t69, [Z; 8]));
			sta_u64(t70, t60, x8);
		}
	}
}

/// `atoms_word`.
#[inline(never)]
pub(super) unsafe fn i044d2751e96232d5(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: u32) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 16);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64((x0b).wrapping_add((8u64) as usize) as *const u8, t3, 16);
	let t5 = add64(t4, splat64(((x1) as u64)));
	let t6 = add64(t2, t5);
	res = lda_u64(t6, live);
	return res;
}

/// `intern_hash_items_n`.
#[inline(always)]
pub(super) unsafe fn i04a633ee02081c79(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat64(((arg0) as usize as u64));
	let t1 = splat((x1.wrapping_add((3u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i335cdf2d5e145d93(l, lid0, live, t0, t1);
	res = ic4ba0ba44d1f314f(l, lid0, live, t2);
	return res;
}

/// `cache_find`.
#[inline(never)]
pub(super) unsafe fn i04d8728aa9d62f35(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let [mut x4, mut x5, mut x6, mut x7] = [[Z; 8]; 4];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x4 = i957dd3e86c77cd55(l, lid0, live, x0);
	let t0 = [Z; 8];
	let t1 = ceq_r(x4, t0);
	let t2 = and_r(t1, live);
	if any(&t2) {
		res = splat(4294967295u32);
		return res;
	}
	x5 = i8d3a53570ff4dfc9(l, lid0, live, x0);
	let t3 = i35994010f9e71581(l, lid0, live, x1, x2, x3);
	let t4 = splat(1u32);
	let t5 = sub_r(x4, t4);
	x6 = and_r(t3, t5);
	let mut t6 = live;
	loop {
		// Lanes part: each its own rounds.
		let t7 = splat(if true { u32::MAX } else { 0 });
		t6 = and_r(t6, t7);
		if !(any(&t6)) { break; }
		let t8 = splat(4u32);
		let t9 = mul_r(t8, x6);
		let t10 = add_r(x5, t9);
		let t11: [uint32x4_t; 8] = lo(t10);
		let t12 = add64(x0, cat_w(t11, [Z; 8]));
		x7 = lda_u32(t12, t6);
		let t13 = ceq_r(x7, t0);
		let t14 = and_r(t13, t6);
		if any(&t14) {
			let t15 = splat(4294967295u32);
			res = bsl_r(t6, t15, res);
			live = bic_r(live, t6);
		}
		let t16 = and_r(t6, live);
		if any(&t16) {
			let t17 = ibcffac509b54cdae(l, lid0, t6, x0, x7, x1, x2, x3);
			let t18 = and_r(t17, t6);
			if any(&t18) {
				res = bsl_r(t6, x7, res);
				live = bic_r(live, t6);
			}
		}
		let t19 = and_r(t6, live);
		let t20 = add_r(x6, t4);
		let t21 = sub_r(x4, t4);
		x6 = and_r(t20, t21);
		t6 = and_r(t6, live);
	}
	res
}

/// `room_of_room_of_inner`.
#[inline(never)]
pub(super) unsafe fn i04f0685e950b9f00(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x19: [[uint32x4_t; 16]; 8] = [[Z; 16]; 8];
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x21: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let [mut x11, mut x13, mut x22, mut x23] = [[Z; 8]; 4];
	let [mut x15, mut x16, mut x17, mut x18, mut x20, mut x27] = [[Z; 16]; 6];
	let mut live = splat(u32::MAX);
	let t0 = [Z; 8];
	x11 = t0;
	let t1 = splat64(((arg5) as usize as u64));
	let t2 = splat(x8);
	x12 = icf065a5c001492ad(l, lid0, t1, x3, t2, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = (arg1).wrapping_add((((((((x12).wrapping_mul(a0)) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg2 = (arg2).wrapping_add(((((((x12).wrapping_mul(a1)) as u64)) as u64 as usize as *const u8)) as usize);
	arg4 = (arg4).wrapping_add((((((((x12).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg5 = (arg5).wrapping_add((((((((x12).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	let t3 = splat(x8);
	x13 = sub_r(t3, x11);
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else if false {
		let t4 = splat((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t5 = cge_r(x13, t4);
		let t6 = mvn_r(t5);
		let mut t7: [uint32x4_t; 8] = t5;
		if any(&t6) {
			let t8 = splat64(((arg5) as usize as u64));
			let t9 = i1a84ecdfbff114bd(l, lid0, t6, t8);
			t7 = bsl_r(t6, t9, t7);
		}
		let mut t10 = [Z; 8];
		let t11 = mvn_r(t7);
		{
			let t12 = splat(1u32);
			t10 = bsl_r(t7, t12, t10);
		}
		{
			t10 = bsl_r(t11, t0, t10);
		}
		(arg8.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<3>(t10[7]));
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t13 = iota(x9);
		let t14 = ceq_r(t13, t0);
		let t15 = and_r(live, t14);
		{
			let t16 = splat((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t17 = cge_r(x13, t16);
			let t18 = bic_r(t15, t17);
			let mut t19: [uint32x4_t; 8] = t17;
			if any(&t18) {
				let t20 = splat64(((arg5) as usize as u64));
				let t21 = i1a84ecdfbff114bd(l, lid0, t18, t20);
				t19 = bsl_r(t18, t21, t19);
			}
			let mut t22 = [Z; 8];
			let t23 = and_r(t15, t19);
			let t24 = bic_r(t15, t19);
			{
				let t25 = splat(1u32);
				t22 = bsl_r(t23, t25, t22);
			}
			{
				t22 = bsl_r(t24, t0, t22);
			}
			let t26 = bits(&t15);
			if t26 != 0 {
			    let j = 31 - t26.leading_zeros() as usize;
			    (arg8.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t22)[j]);
			}
		}
	}
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	x14 = (((arg8.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t27 = splat64(((arg0) as usize as u64));
	let t28 = splat((arg1.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x15 = if7427150a26a82ee(l, lid0, splat(u32::MAX), t27, t28);
	let t29 = addrs_w(x15, splat(u32::MAX));
	let t30 = splat64(((arg0) as usize as u64));
	let t31 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x16 = if7427150a26a82ee(l, lid0, splat(u32::MAX), t30, t31);
	let t32 = addrs_w(x16, splat(u32::MAX));
	let t33 = splat64(((arg0) as usize as u64));
	let t34 = splat((arg1.wrapping_add((2u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = if7427150a26a82ee(l, lid0, splat(u32::MAX), t33, t34);
	let t35 = addrs_w(x17, splat(u32::MAX));
	let t36 = splat64(((arg0) as usize as u64));
	let t37 = splat((arg1.wrapping_add((3u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = if7427150a26a82ee(l, lid0, splat(u32::MAX), t36, t37);
	let t38 = addrs_w(x18, splat(u32::MAX));
	let t39 = splat64(0u64);
	x20 = t39;
	x21 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x21) < (8u32))) { break; }
		let t40 = ((((x21) as u64)).wrapping_mul(8u64)) as usize / 8;
		x19[t40] = t39;
		let t41 = x21;
		x21 = (x21).wrapping_add(1u32);
	}
	x22 = i3c6dc8bcdedbe1e6(l, lid0, splat(u32::MAX), x16);
	x23 = ifa3c062e7d5a68c9(l, lid0, splat(u32::MAX), x17);
	x24 = x9;
	let mut t42 = live;
	loop {
		// Lanes part: each its own rounds.
		let t43 = iota(x24);
		let t44 = clt_r(t43, x22);
		t42 = and_r(t42, t44);
		if !(any(&t42)) { break; }
		let t45 = if618bfd2adfeebd2(l, lid0, t42, x16, t43);
		let t46: [uint32x4_t; 8] = lo(t45);
		ic4802c20716ddabc(l, lid0, t42, x15, t46, &mut x19);
		let t47 = and_r(t42, live);
		x24 = x24.wrapping_add(x10);
	}
	x25 = x9;
	let mut t48 = live;
	loop {
		// Lanes part: each its own rounds.
		let t49 = iota(x25);
		let t50 = clt_r(t49, x23);
		t48 = and_r(t48, t50);
		if !(any(&t48)) { break; }
		let t51 = iacf08d2b2463a6c2(l, lid0, t48, arg0, x17, t49);
		let t52: [uint32x4_t; 8] = lo(t51);
		let t53 = add64(x20, cat_w(t52, [Z; 8]));
		x20 = bsl_w(t48, t53, x20);
		let t54 = and_r(t48, live);
		x25 = x25.wrapping_add(x10);
	}
	x20 = i22254226292b0afd(l, lid0, 0u32, x20, x9, x10, arg8);
	x26 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x26) < (8u32))) { break; }
		let t55 = ((((x26) as u64)).wrapping_mul(8u64)) as usize / 8;
		x27 = i22254226292b0afd(l, lid0, 0u32, x19[t55], x9, x10, arg8);
		if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
		} else if false {
			let t56 = add64(x27, x20);
			let t57 = add64(x18, splat64((((320u32).wrapping_add((8u32).wrapping_mul(x26))) as u64)));
			let t58: [usize; 32] = core::array::from_fn(|j| t38[j].wrapping_add(((((320u32).wrapping_add((8u32).wrapping_mul(x26))) as u64)) as u64 as usize));
			staf_u64(t57, t56);
		} else {
			// Lanes part: the chunk's lanes on both sides of the bound.
			let t59 = iota(x9);
			let t60 = ceq_r(t59, t0);
			let t61 = and_r(live, t60);
			{
				let t62 = add64(x27, x20);
				let t63 = add64(x18, splat64((((320u32).wrapping_add((8u32).wrapping_mul(x26))) as u64)));
				let t64: [usize; 32] = core::array::from_fn(|j| t38[j].wrapping_add(((((320u32).wrapping_add((8u32).wrapping_mul(x26))) as u64)) as u64 as usize));
				sta_u64(t63, t61, t62);
			}
		}
		let t65 = x26;
		x26 = (x26).wrapping_add(1u32);
	}
}

/// `consolidate_digests_items_inner`.
#[inline(never)]
pub(super) unsafe fn i050b5cc878b177a0(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = [Z; 8];
	let mut live = splat(u32::MAX);
	if false {
		x7 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
			x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
			x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
			let mut t0 = splat(if (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) { u32::MAX } else { 0 });
			if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
				let t1 = splat64(((x9) as usize as u64));
				let t2 = i1a84ecdfbff114bd(l, lid0, splat(u32::MAX), t1);
				t0 = mvn_r(t2);
			}
			x10 = t0;
			if any(&x10) {
				(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
			}
			let mut t3 = [Z; 8];
			let t4 = mvn_r(x10);
			if any(&x10) {
				let t5: [uint32x4_t; 8];
				let t6 = bits(&x10);
				if t6.count_ones() <= 2 {
					let mut t7 = [0u32; 32];
					let mut t8 = t6;
					while t8 != 0 {
						let j = t8.trailing_zeros() as usize;
						t8 &= t8 - 1;
						let t9: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
						let t10: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
						let t11: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t12: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t13 = ia91f89d7c3e906c5(l, lid0, splat(u32::MAX), arg0, t9, t10, x3, t11, t12);
						t7[j] = vgetq_lane_u32::<0>(t13[0]);
					}
					t5 = regs8(t7);
				} else {
					let t14: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t15: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t16: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t17: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					t5 = ia91f89d7c3e906c5(l, lid0, x10, arg0, t14, t15, x3, t16, t17);
				}
				t3 = bsl_r(x10, t5, t3);
			}
			{
				let t18 = [Z; 8];
				t3 = bsl_r(t4, t18, t3);
			}
			ib0c3144fc9ed2ef8(l, lid0, splat(u32::MAX), x8, x3, t3);
			let t19 = x7;
			x7 = (x7).wrapping_add(1u32);
		}
		icbae370a857e0639(l, lid0, splat(u32::MAX), arg5, x3);
	} else if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t20 = iota(gid0);
		let t21 = [Z; 8];
		let t22 = cne_r(t20, t21);
		let t23 = and_r(live, t22);
		{
			live = bic_r(live, t23);
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t24 = splat(if (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t25 = splat64(((x9) as usize as u64));
					let t26 = i1a84ecdfbff114bd(l, lid0, live, t25);
					t24 = mvn_r(t26);
				}
				x10 = t24;
				let t27 = and_r(x10, live);
				if any(&t27) {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let mut t28 = [Z; 8];
				let t29 = and_r(live, x10);
				let t30 = bic_r(live, x10);
				if any(&t29) {
					let t31: [uint32x4_t; 8];
					let t32 = bits(&t29);
					if t32.count_ones() <= 2 {
						let mut t33 = [0u32; 32];
						let mut t34 = t32;
						while t34 != 0 {
							let j = t34.trailing_zeros() as usize;
							t34 &= t34 - 1;
							let t35: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
							let t36: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
							let t37: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t38: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t39 = ia91f89d7c3e906c5(l, lid0, splat(u32::MAX), arg0, t35, t36, x3, t37, t38);
							t33[j] = vgetq_lane_u32::<0>(t39[0]);
						}
						t31 = regs8(t33);
					} else {
						let t40: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
						let t41: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
						let t42: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t43: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						t31 = ia91f89d7c3e906c5(l, lid0, t29, arg0, t40, t41, x3, t42, t43);
					}
					t28 = bsl_r(t29, t31, t28);
				}
				{
					t28 = bsl_r(t30, t21, t28);
				}
				ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t28);
				let t44 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			icbae370a857e0639(l, lid0, live, arg5, x3);
		}
	}
}

/// `rr_kind`.
#[inline(always)]
pub(super) unsafe fn i0517f1dee7f62eee(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = i6d7e42dec22524fa(l, lid0, live, &mut (*x0), x1);
	let t1 = splat(65535u32);
	res = and_r(t0, t1);
	return res;
}

/// `rr_sym_text`.
#[inline(never)]
pub(super) unsafe fn i052f74b3d7a04755(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64((x0b).wrapping_add((16u64) as usize) as *const u8, t1, 200);
	let t3: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200)));
	let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200)));
	let t5 = cat_w(lo(t3), lo(t4));
	let t6 = add64(splat64(((x0b) as usize as u64)), t5);
	let t7 = cat_w(lo(t6), hi(t6));
	let t8 = ibf22aa903e7bac76(l, lid0, live, t7, x1);
	let t9 = add64(t2, t8);
	res = lda_u32(t9, live);
	return res;
}

/// `side_b`.
#[inline(never)]
pub(super) unsafe fn i0572970afe3f5df6(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg2: *const u8) -> [u8; 8] {
	let mut x1_0: u32 = 0;
	let mut x1_4: u32 = 0;
	let mut live = k;
	let mut res: [u8; 8] = [0u8; 8];
	if !any(&live) { return res; }
	x1_0 = 0u32;
	x1_4 = 0u32;
	x1_0 = (((arg2.wrapping_add(16u64 as usize) as *const u64).read_unaligned()) as u32);
	x1_4 = (((arg2.wrapping_add(24u64 as usize) as *const u64).read_unaligned()) as u32);
	let mut t0 = [0u8; 8];
	(t0.as_mut_ptr().add(0) as *mut u32).write_unaligned(x1_0);
	(t0.as_mut_ptr().add(4) as *mut u32).write_unaligned(x1_4);
	res = (t0.as_ptr() as *const [u8; 8]).read_unaligned();
	return res;
}

/// `probe_next`.
#[inline(never)]
pub(super) unsafe fn i05924abd50d6772b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut x1 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = splat(if true { u32::MAX } else { 0 });
		t0 = and_r(t0, t1);
		if !(any(&t0)) { break; }
		let mut t2 = [Z; 8];
		let mut t3 = t0;
		loop {
			// Lanes part: each its own rounds.
			let t4 = add64(x0, splat64(104u64));
			let t5 = lda_u32(t4, t3);
			let t6 = add64(x0, splat64(108u64));
			let t7 = lda_u32(t6, t3);
			let t8 = clt_r(t5, t7);
			t3 = and_r(t3, t8);
			if !(any(&t3)) { break; }
			let mut t9 = [Z; 8];
			let t10 = add64(x0, splat64(96u64));
			let t11 = lda_u32(t10, t3);
			let t12 = splat(1u32);
			let t13 = ceq_r(t11, t12);
			let mut t14 = [Z; 8];
			let t15 = and_r(t3, t13);
			let t16 = bic_r(t3, t13);
			if any(&t15) {
				let t17 = add64(x0, splat64(8u64));
				let t18 = lda_u64(t17, t15);
				let t19 = add64(x0, splat64(100u64));
				let t20 = lda_u32(t19, t15);
				let t21 = add64(x0, splat64(104u64));
				let t22 = lda_u32(t21, t15);
				let t23: [uint32x4_t; 8];
				let t24 = bits(&t15);
				if t24.count_ones() <= 2 {
					let t25 = words16(t18);
					let t26 = words8(t20);
					let t27 = words8(t22);
					let mut t28 = [0u32; 32];
					let mut t29 = t24;
					while t29 != 0 {
						let j = t29.trailing_zeros() as usize;
						t29 &= t29 - 1;
						let t30 = splat64((((((t25[32 + j] as u64) << 32 | t25[j] as u64) as usize as *const u8)) as usize as u64));
						let t31 = splat(t26[j]);
						let t32 = splat(t27[j]);
						let t33 = ide8276048e29f591(l, lid0, splat(u32::MAX), t30, 0u64, t31, t32);
						t28[j] = vgetq_lane_u32::<0>(t33[0]);
					}
					t23 = regs8(t28);
				} else {
					t23 = ide8276048e29f591(l, lid0, t15, t18, 0u64, t20, t22);
				}
				t14 = bsl_r(t15, t23, t14);
			}
			{
				let t34 = add64(x0, splat64(104u64));
				let t35 = lda_u32(t34, t16);
				t14 = bsl_r(t16, t35, t14);
			}
			x1 = t14;
			let t36 = add64(x0, splat64(104u64));
			let t37 = lda_u32(t36, t3);
			let t38 = t37;
			let t39 = add_r(t37, t12);
			sta_u32(t36, t3, t39);
			let t40 = add64(x0, splat64(8u64));
			let t41 = add64(t40, splat64(32u64));
			let t42 = lda_u32(t41, t3);
			let t43 = clt_r(x1, t42);
			let t44 = add64(x0, splat64(8u64));
			let t45 = add64(t44, splat64(36u64));
			let t46 = lda_u32(t45, t3);
			let t47 = cge_r(x1, t46);
			let t48 = orr_r(t43, t47);
			let t49 = and_r(t3, t48);
			if any(&t49) {
				t9 = orr_r(t9, t49);
			}
			let t50: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t3[r], live[r]), t9[r]));
			if any(&t50) {
				let t51 = add64(x0, splat64(8u64));
				let t52 = add64(x0, splat64(92u64));
				let t53 = lda_u32(t52, t50);
				let t54 = i0dcb86beb88d3dd7(l, lid0, t50, t51, x1, t53);
				let t55 = add64(x0, splat64(72u64));
				let t56 = lda_u64(t55, t50);
				let t57 = ne64(t54, t56);
				let t58 = and_r(t50, t57);
				if any(&t58) {
					let t59 = add64(x0, splat64(96u64));
					let t60 = lda_u32(t59, t58);
					let t61 = [Z; 8];
					let t62 = ceq_r(t60, t61);
					let t63 = and_r(t58, t62);
					{
						let t64 = add64(x0, splat64(108u64));
						let t65 = lda_u32(t64, t63);
						let t66 = add64(x0, splat64(104u64));
						sta_u32(t66, t63, t65);
					}
					t9 = orr_r(t9, t58);
				}
				let t67: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t50[r], live[r]), t9[r]));
				if any(&t67) {
					let t68 = addrs_w(x0, t67);
					let t69 = ldj_u64(|j| (t68[j] as *const u8) as *const u8);
					let t70 = add64(x0, splat64(80u64));
					let t71: [usize; 32] = core::array::from_fn(|j| t68[j].wrapping_add((80u64) as u64 as usize));
					let t72 = ldj_u32(|j| (t71[j] as *const u8) as *const u8);
					let t73 = add64(x0, splat64(84u64));
					let t74: [usize; 32] = core::array::from_fn(|j| t68[j].wrapping_add((84u64) as u64 as usize));
					let t75 = ldj_u32(|j| (t74[j] as *const u8) as *const u8);
					let t76 = add64(x0, splat64(8u64));
					let t77: [usize; 32] = core::array::from_fn(|j| t68[j].wrapping_add((8u64) as u64 as usize));
					let t78 = i9f3906586a6ce524(l, lid0, t67, t69, t72, t75, t76, x1);
					let t79 = and_r(t67, t78);
					{
						res = bsl_r(t79, x1, res);
						live = bic_r(live, t79);
					}
				}
			}
			t3 = and_r(t3, live);
		}
		let t80: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t2[r]));
		if any(&t80) {
			let t81 = add64(x0, splat64(88u64));
			let t82 = lda_u32(t81, t80);
			let t83 = splat(4294967295u32);
			let t84 = ceq_r(t82, t83);
			let t85 = and_r(t80, t84);
			{
				res = bsl_r(t85, t83, res);
				live = bic_r(live, t85);
			}
			let t86: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t80[r], live[r]), t2[r]));
			if any(&t86) {
				let t87 = add64(x0, splat64(88u64));
				let t88 = lda_u32(t87, t86);
				i2a45affb7661fc52(l, lid0, t86, x0, t88);
			}
		}
		let t89 = and_r(t0, live);
		t0 = and_r(t0, live);
	}
	res
}

/// `clif_rows_get`.
#[inline(never)]
pub(super) unsafe fn i05b6578c7714c27f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let [mut x5, mut x6, mut x7] = [[Z; 8]; 3];
	let [mut x4, mut x8, mut x9] = [[Z; 16]; 3];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	x4 = splat64(0u64);
	let t0 = [Z; 8];
	x5 = t0;
	x6 = t0;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	let t1 = add64(x4, splat64(8u64));
	let t2 = add64(x0, t1);
	x7 = lda_u32(t2, live);
	x8 = ie3ebcf7546d715cd(l, lid0, live, x0, x4, x6);
	x9 = i03a2abab0c3742d7(l, lid0, live, x0, x8, x7, x5);
	res = x9;
	return res;
}

/// `merge_places_items_n`.
#[inline(never)]
pub(super) unsafe fn i06110d6fbd8a0ee7(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat64(((x1) as usize as u64));
	let t1 = splat64(((x2) as usize as u64));
	let t2 = ib8fc55fb9ed5af71(l, lid0, live, arg0, t0, t1, ((0i32) != 0));
	let t3 = splat64(((arg0) as usize as u64));
	let t4 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = i335cdf2d5e145d93(l, lid0, live, t3, t4);
	let t6 = iota(0u32);
	let t7 = ix_on(live, t6);
	let t8 = ld_u32(((t2.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t7, 40);
	let t9 = i07cae3d296f5f096(l, lid0, live, t5, t8);
	let t10 = splat64(((arg0) as usize as u64));
	let t11 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i335cdf2d5e145d93(l, lid0, live, t10, t11);
	let t12 = addrs_w(x8, live);
	let t13 = i1a6450ccb336631b(l, lid0, live, (t9.as_ptr() as *const u8), 0u32);
	let mut t14 = [Z; 8];
	let t15 = and_r(live, t13);
	let t16 = bic_r(live, t13);
	{
		let t17 = [Z; 8];
		t14 = bsl_r(t15, t17, t14);
	}
	if any(&t16) {
		let t18 = i8f5c2dc3a8947b95(l, lid0, t16, (t9.as_ptr() as *const u8), 0u32);
		let t19 = ia870210322eed996(l, lid0, t16, (t2.as_ptr() as *const u8), 0u32);
		let t20 = ix_on(t16, t6);
		let t21 = ld_u32((t19.as_ptr() as *const u8) as *const u8, t20, 184);
		let t22 = i700a268a2eaa4296(l, lid0, t16, (t9.as_ptr() as *const u8), 0u32);
		let t23 = mul_r(t21, t22);
		let t24 = i2c2ad28c3ac66fa3(l, lid0, t16, t18, t23);
		let t25 = ia870210322eed996(l, lid0, t16, (t2.as_ptr() as *const u8), 0u32);
		let t26 = ix_on(t16, t6);
		let t27 = ld_u32((t25.as_ptr() as *const u8) as *const u8, t26, 184);
		let t28 = ieaf7b6b0948fa158(l, lid0, t16, (t2.as_ptr() as *const u8), 0u32, x8);
		let t29 = ix_on(t16, t6);
		let t30 = ld_u32(((t28.as_ptr() as *const u8)).wrapping_add((196u64) as usize) as *const u8, t29, 200);
		let t31 = splat(1u32);
		let t32 = add_r(t30, t31);
		let t33 = mul_r(t27, t32);
		let t34: [uint32x4_t; 8];
		let t35 = bits(&t16);
		if t35.count_ones() <= 2 {
			let t36 = words8(t24);
			let t37 = words8(t33);
			let mut t38 = [0u32; 32];
			let mut t39 = t35;
			while t39 != 0 {
				let j = t39.trailing_zeros() as usize;
				t39 &= t39 - 1;
				let t40 = splat(t36[j]);
				let t41 = splat(t37[j]);
				let t42 = i2c2ad28c3ac66fa3(l, lid0, splat(u32::MAX), t40, t41);
				t38[j] = vgetq_lane_u32::<0>(t42[0]);
			}
			t34 = regs8(t38);
		} else {
			t34 = i2c2ad28c3ac66fa3(l, lid0, t16, t24, t33);
		}
		t14 = bsl_r(t16, t34, t14);
	}
	res = t14;
	return res;
}

/// `text_same`.
#[inline(never)]
pub(super) unsafe fn i0648f85f2d14b33b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> [uint32x4_t; 8] {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let [mut x4, mut x5] = [[Z; 8]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = ib53200c6c133f469(l, lid0, live, x0b, x0i);
	let t1 = ib53200c6c133f469(l, lid0, live, x1b, x1i);
	let mut t2 = live;
	loop {
		// Lanes part: each its own rounds.
		let t3 = splat(if true { u32::MAX } else { 0 });
		t2 = and_r(t2, t3);
		if !(any(&t2)) { break; }
		let t4 = iota(0u32);
		let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t4[r], vdupq_n_u32(40)));
		let t6: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t4[r], vdupq_n_u32(40)));
		let t7 = cat_w(lo(t5), lo(t6));
		let t8 = add64(splat64((((t0.as_ptr() as *const u8)) as usize as u64)), t7);
		let t9 = cat_w(lo(t8), hi(t8));
		x4 = ide5ef9266187a733(l, lid0, t2, t9);
		let t10: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t4[r], vdupq_n_u32(40)));
		let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t4[r], vdupq_n_u32(40)));
		let t12 = cat_w(lo(t10), lo(t11));
		let t13 = add64(splat64((((t1.as_ptr() as *const u8)) as usize as u64)), t12);
		let t14 = cat_w(lo(t13), hi(t13));
		x5 = ide5ef9266187a733(l, lid0, t2, t14);
		let t15 = cne_r(x4, x5);
		let t16 = and_r(t2, t15);
		{
			let t17 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
			res = bsl_r(t16, t17, res);
			live = bic_r(live, t16);
		}
		let t18 = and_r(t2, live);
		if any(&t18) {
			let t19 = splat(((0i32) as u32));
			let t20: [uint32x4_t; 8] = core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(x4[r]), vreinterpretq_s32_u32(t19[r])));
			let t21 = and_r(t18, t20);
			{
				let t22 = splat(((-1i32) as u32));
				let t23 = ceq_r(x4, t22);
				res = bsl_r(t21, t23, res);
				live = bic_r(live, t21);
			}
		}
		let t24 = and_r(t2, live);
		t2 = and_r(t2, live);
	}
	res
}

/// `replace_rows_replace_items_n`.
#[inline(always)]
pub(super) unsafe fn i064c35ef319d2115(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `kept_of`.
#[inline(never)]
pub(super) unsafe fn i06763ff1aa8f8033(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: [uint32x4_t; 16], x5: [uint32x4_t; 8], x6: *const u8, x7: [uint32x4_t; 8], x8: [uint32x4_t; 16], x9: [uint32x4_t; 8], x10: u32) -> [uint32x4_t; 8] {
    let a0: u32 = (x1.wrapping_add(4u64 as usize) as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x14: u32 = 0;
	let [mut x12, mut x13] = [[Z; 8]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i934bee8f0ae348a1(l, lid0, live, arg0, a0, x2, x4);
	x12 = [Z; 8];
	let t1 = iota(0u32);
	let t2: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(112)));
	let t3: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(112)));
	let t4 = cat_w(lo(t2), lo(t3));
	let t5 = add64(splat64((((t0.as_ptr() as *const u8)) as usize as u64)), t4);
	let t6 = cat_w(lo(t5), hi(t5));
	x13 = i92188b4c0cf2cf9b(l, lid0, live, t6);
	let mut t7 = live;
	loop {
		// Lanes part: each its own rounds.
		let t8 = splat(4294967295u32);
		let t9 = cne_r(x13, t8);
		t7 = and_r(t7, t9);
		if !(any(&t7)) { break; }
		let mut t10 = [Z; 8];
		let t11 = ie185faf56f24debc(l, lid0, t7, arg0, x1, x13);
		let t12 = mvn_r(t11);
		let t13 = and_r(t7, t12);
		if any(&t13) {
			t10 = orr_r(t10, t13);
		}
		let t14: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t7[r], live[r]), t10[r]));
		if any(&t14) {
			if ((x6) != (((0u64) as u64 as usize as *const u8))) {
				x14 = 0u32;
				loop {
					// Rounds of one condition: every lane goes on.
					if !(((x14) < (x3))) { break; }
					let t15 = add_r(x7, x12);
					let t16 = splat64(((arg0) as usize as u64));
					let t17 = splat(a0);
					let t18 = splat(x14);
					let t19 = i196bcfb8995b5b01(l, lid0, t14, t16, t17, x13, t18);
					let t20 = splat64(((x6) as usize as u64));
					i7849c5cca2f2af3c(l, lid0, t14, t20, t15, x14, t19);
					let t21 = x14;
					x14 = (x14).wrapping_add(1u32);
				}
				let t22 = add_r(x7, x12);
				let t23 = splat64(((x6) as usize as u64));
				i8354c0011105e940(l, lid0, t14, t23, t22, x5);
			}
			let t24 = ne64(x8, splat64(0u64));
			let t25 = splat(x10);
			let t26 = ceq_r(x5, t25);
			let t27 = and_r(t24, t26);
			let t28 = and_r(t14, t27);
			{
				let t29 = add_r(x9, x12);
				i570362f56da570fd(l, lid0, t28, x8, t29, x4);
			}
			let t30 = x12;
			x12 = sub_r(x12, t14);
		}
		let t31 = and_r(t7, live);
		let t32: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(112)));
		let t33: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(112)));
		let t34 = cat_w(lo(t32), lo(t33));
		let t35 = add64(splat64((((t0.as_ptr() as *const u8)) as usize as u64)), t34);
		let t36 = cat_w(lo(t35), hi(t35));
		let t37 = i92188b4c0cf2cf9b(l, lid0, t31, t36);
		x13 = bsl_r(t31, t37, x13);
	}
	if any(&live) {
		res = bsl_r(live, x12, res);
		live = bic_r(live, live);
	}
	res
}

/// `rel_own`.
#[inline(always)]
pub(super) unsafe fn i069f9b512b1f611d(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = splat(40u32);
	let t1 = add_r(x1, t0);
	let t2 = cat_w(lo(t1), [Z; 8]);
	res = i05b6578c7714c27f(l, lid0, live, x0, t2, x2, x3);
	return res;
}

/// `rr_leaf`.
#[inline(never)]
pub(super) unsafe fn i06a04c27b6371172(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i2fbcb23ccdec153b(l, lid0, live, x0, x1);
	let t1 = mvn_r(t0);
	let t2 = and_r(live, t1);
	let mut t3: [uint32x4_t; 8] = t1;
	if any(&t2) {
		let t4 = add64(x0, splat64(8u64));
		let t5 = lda_u64(t4, t2);
		let t6 = add64(x0, splat64(32u64));
		let t7 = i70cef796b79cf454(l, lid0, t2, t5, t6, x1);
		let t8 = splat(4294967295u32);
		let t9 = ceq_r(t7, t8);
		t3 = bsl_r(t2, t9, t3);
	}
	res = t3;
	return res;
}

/// `k0_start`.
#[inline(never)]
pub(super) unsafe fn i06a91349470a5fc5(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8], x4: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = ceq_r(x3, x2);
	let mut t1 = [Z; 8];
	let t2 = and_r(live, t0);
	let t3 = bic_r(live, t0);
	{
		let t4 = add64(x0, splat64((((352u32).wrapping_add((4u32).wrapping_mul(x4))) as u64)));
		let t5 = lda_u32(t4, t2);
		t1 = bsl_r(t2, t5, t1);
	}
	if any(&t3) {
		let t6 = i3ca098e3b64bf091(l, lid0, t3, x1);
		let t7 = splat(8u32);
		let t8 = mul_r(t7, x3);
		let t9 = splat(x4);
		let t10 = add_r(t8, t9);
		let t11 = splat(4u32);
		let t12 = mul_r(t11, t10);
		let t13 = add_r(t6, t12);
		let t14: [uint32x4_t; 8] = lo(t13);
		let t15 = add64(x0, cat_w(t14, [Z; 8]));
		let t16 = lda_u32(t15, t3);
		t1 = bsl_r(t3, t16, t1);
	}
	res = t1;
	return res;
}

/// `merge_places_items_inner`.
#[inline(never)]
pub(super) unsafe fn i06a9e2ddf7023ff2(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = [Z; 8];
	let mut live = splat(u32::MAX);
	if false {
		x7 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
			x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
			x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
			let mut t0 = splat(if (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) { u32::MAX } else { 0 });
			if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
				let t1 = splat64(((x9) as usize as u64));
				let t2 = i1a84ecdfbff114bd(l, lid0, splat(u32::MAX), t1);
				t0 = mvn_r(t2);
			}
			x10 = t0;
			if any(&x10) {
				(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
			}
			let mut t3 = [Z; 8];
			let t4 = mvn_r(x10);
			if any(&x10) {
				let t5: [uint32x4_t; 8];
				let t6 = bits(&x10);
				if t6.count_ones() <= 2 {
					let mut t7 = [0u32; 32];
					let mut t8 = t6;
					while t8 != 0 {
						let j = t8.trailing_zeros() as usize;
						t8 &= t8 - 1;
						let t9: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
						let t10: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
						let t11: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t12: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t13 = i06110d6fbd8a0ee7(l, lid0, splat(u32::MAX), arg0, t9, t10, x3, t11, t12);
						t7[j] = vgetq_lane_u32::<0>(t13[0]);
					}
					t5 = regs8(t7);
				} else {
					let t14: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t15: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t16: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t17: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					t5 = i06110d6fbd8a0ee7(l, lid0, x10, arg0, t14, t15, x3, t16, t17);
				}
				t3 = bsl_r(x10, t5, t3);
			}
			{
				let t18 = [Z; 8];
				t3 = bsl_r(t4, t18, t3);
			}
			ib0c3144fc9ed2ef8(l, lid0, splat(u32::MAX), x8, x3, t3);
			let t19 = x7;
			x7 = (x7).wrapping_add(1u32);
		}
		icbae370a857e0639(l, lid0, splat(u32::MAX), arg5, x3);
	} else if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t20 = iota(gid0);
		let t21 = [Z; 8];
		let t22 = cne_r(t20, t21);
		let t23 = and_r(live, t22);
		{
			live = bic_r(live, t23);
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t24 = splat(if (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t25 = splat64(((x9) as usize as u64));
					let t26 = i1a84ecdfbff114bd(l, lid0, live, t25);
					t24 = mvn_r(t26);
				}
				x10 = t24;
				let t27 = and_r(x10, live);
				if any(&t27) {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let mut t28 = [Z; 8];
				let t29 = and_r(live, x10);
				let t30 = bic_r(live, x10);
				if any(&t29) {
					let t31: [uint32x4_t; 8];
					let t32 = bits(&t29);
					if t32.count_ones() <= 2 {
						let mut t33 = [0u32; 32];
						let mut t34 = t32;
						while t34 != 0 {
							let j = t34.trailing_zeros() as usize;
							t34 &= t34 - 1;
							let t35: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
							let t36: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
							let t37: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t38: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t39 = i06110d6fbd8a0ee7(l, lid0, splat(u32::MAX), arg0, t35, t36, x3, t37, t38);
							t33[j] = vgetq_lane_u32::<0>(t39[0]);
						}
						t31 = regs8(t33);
					} else {
						let t40: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
						let t41: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
						let t42: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t43: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						t31 = i06110d6fbd8a0ee7(l, lid0, t29, arg0, t40, t41, x3, t42, t43);
					}
					t28 = bsl_r(t29, t31, t28);
				}
				{
					t28 = bsl_r(t30, t21, t28);
				}
				ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t28);
				let t44 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			icbae370a857e0639(l, lid0, live, arg5, x3);
		}
	}
}

/// `consolidate_seal_inner`.
#[inline(never)]
pub(super) unsafe fn i07510be734efed77(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let t0 = splat64(((arg1) as usize as u64));
	let mut arg1_w: [uint32x4_t; 16] = t0;
	let t1 = splat64(((arg2) as usize as u64));
	let mut arg2_w: [uint32x4_t; 16] = t1;
	let t2 = splat64(((arg4) as usize as u64));
	let mut arg4_w: [uint32x4_t; 16] = t2;
	let t3 = splat64(((arg5) as usize as u64));
	let mut arg5_w: [uint32x4_t; 16] = t3;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let [mut x7, mut x8, mut x9] = [[Z; 8]; 3];
	let mut x12 = [Z; 16];
	let mut live = splat(u32::MAX);
	x7 = [Z; 8];
	let t4 = iota(gid0);
	let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t4[r], vdupq_n_s32(-5)));
	x8 = ib21ad43f25f07742(l, lid0, arg5_w, x3, t5, &mut x7);
	let t6 = splat(4294967295u32);
	let t7 = ceq_r(x8, t6);
	{
		live = bic_r(live, t7);
	}
	if any(&live) {
		let t8 = splat(a0);
		let t9 = mul_r(x8, t8);
		let t10: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t9[r]));
		let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t9[r]));
		let t12 = cat_w(t10, t11);
		arg1_w = add64(arg1_w, t12);
		let t13 = addrs_w(arg1_w, live);
		let t14 = splat(a1);
		let t15 = mul_r(x8, t14);
		let t16: [uint32x4_t; 8] = lo(t15);
		arg2_w = add64(arg2_w, cat_w(t16, [Z; 8]));
		let t17 = addrs_w(arg2_w, live);
		let t18 = splat((((107u32) & (!(15u32)))).wrapping_add(192u32));
		let t19 = mul_r(x8, t18);
		let t20: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t19[r]));
		let t21: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t19[r]));
		let t22 = cat_w(t20, t21);
		arg4_w = add64(arg4_w, t22);
		let t23 = addrs_w(arg4_w, live);
		let t24 = splat((((107u32) & (!(15u32)))).wrapping_add(192u32));
		let t25 = mul_r(x8, t24);
		let t26: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t25[r]));
		let t27: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t25[r]));
		let t28 = cat_w(t26, t27);
		arg5_w = add64(arg5_w, t28);
		let t29 = addrs_w(arg5_w, live);
		let t30 = splat(32u32);
		let t31 = mul_r(x7, t30);
		x9 = sub_r(t4, t31);
		let t32 = add64(arg4_w, splat64(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64)));
		let t33: [usize; 32] = core::array::from_fn(|j| t23[j].wrapping_add((((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64)) as u64 as usize));
		let t34 = ldj_u32(|j| (t33[j] as *const u8) as *const u8);
		let t35 = cge_r(x9, t34);
		let t36 = bic_r(live, t35);
		let mut t37: [uint32x4_t; 8] = t35;
		if any(&t36) {
			let t38 = i1a84ecdfbff114bd(l, lid0, t36, arg5_w);
			t37 = bsl_r(t36, t38, t37);
		}
		let t39 = and_r(live, t37);
		{
			live = bic_r(live, t39);
		}
		if any(&live) {
			let t40 = ie7cf7afd1c6d7b43(l, lid0, live, arg0, arg1_w, arg2_w, ((1i32) != 0));
			let t41 = add64(arg1_w, splat64((1u64).wrapping_mul(4u64)));
			let t42: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add(((1u64).wrapping_mul(4u64)) as u64 as usize));
			let t43 = ldj_u32(|j| (t42[j] as *const u8) as *const u8);
			let t44 = splat64(((arg0) as usize as u64));
			let t45 = if7427150a26a82ee(l, lid0, live, t44, t43);
			let t46 = iota(0u32);
			let t47 = ix_on(live, t46);
			let t48 = ld_u32(((t40.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t47, 40);
			let t49 = i07cae3d296f5f096(l, lid0, live, t45, t48);
			let t50 = add64(arg1_w, splat64((1u64).wrapping_mul(4u64)));
			let t51: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add(((1u64).wrapping_mul(4u64)) as u64 as usize));
			let t52 = ldj_u32(|j| (t51[j] as *const u8) as *const u8);
			let t53 = splat64(((arg0) as usize as u64));
			x12 = if7427150a26a82ee(l, lid0, live, t53, t52);
			let t54 = addrs_w(x12, live);
			let t55 = i1a6450ccb336631b(l, lid0, live, (t49.as_ptr() as *const u8), 0u32);
			let t56 = mvn_r(t55);
			let t57 = and_r(live, t56);
			if any(&t57) {
				i4b28e1ec67e4c135(l, lid0, t57, (t40.as_ptr() as *const u8), 0u32, x12);
			}
			let t58 = add64(arg1_w, splat64((2u64).wrapping_mul(4u64)));
			let t59: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add(((2u64).wrapping_mul(4u64)) as u64 as usize));
			let t60 = ldj_u32(|j| (t59[j] as *const u8) as *const u8);
			let t61 = splat64(((arg0) as usize as u64));
			let t62 = if7427150a26a82ee(l, lid0, live, t61, t60);
			ie2160b353a4017be(l, lid0, live, (t40.as_ptr() as *const u8), 0u32, (t49.as_ptr() as *const u8), 0u32, x12, t62);
		}
	}
}

/// `work_of`.
#[inline(never)]
pub(super) unsafe fn i07cae3d296f5f096(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [[u8; 64]; 32] {
	let mut x2_60: u32 = 0;
	let [mut x3, mut x2_8, mut x2_12, mut x2_16, mut x2_20, mut x2_24, mut x2_28, mut x2_32, mut x2_36, mut x2_40, mut x2_44, mut x2_48, mut x2_52, mut x2_56] = [[Z; 8]; 14];
	let mut x2_0 = [Z; 16];
	let mut live = k;
	let mut res: [[u8; 64]; 32] = [[0u8; 64]; 32];
	if !any(&live) { return res; }
	let t0 = splat(552u32);
	let t1 = i496d2f7bebc13b53(l, lid0, live, t0);
	let t2: [uint32x4_t; 8] = lo(t1);
	x2_0 = add64(x0, cat_w(t2, [Z; 8]));
	let t3 = addrs_w(x2_0, live);
	x2_8 = x1;
	let t4 = splat(64u32);
	let t5 = add_r(x1, t4);
	let t6 = splat(1u32);
	let t7 = sub_r(t5, t6);
	x2_12 = core::array::from_fn(|r| vshlq_u32(t7[r], vdupq_n_s32(-6)));
	x3 = t4;
	x2_16 = x3;
	let t8 = splat(4u32);
	let t9 = mul_r(t8, x1);
	let t10 = add_r(x3, t9);
	x3 = i496d2f7bebc13b53(l, lid0, live, t10);
	x2_20 = x3;
	let t11 = mul_r(t8, x1);
	let t12 = add_r(x3, t11);
	x3 = i496d2f7bebc13b53(l, lid0, live, t12);
	x2_24 = x3;
	let t13 = mul_r(t8, x1);
	let t14 = add_r(x3, t13);
	x3 = i496d2f7bebc13b53(l, lid0, live, t14);
	x2_28 = x3;
	let t15 = add_r(x2_12, t6);
	let t16 = mul_r(t8, t15);
	let t17 = add_r(x3, t16);
	x3 = i496d2f7bebc13b53(l, lid0, live, t17);
	x2_32 = x3;
	let t18 = add_r(x2_12, t6);
	let t19 = mul_r(t8, t18);
	let t20 = add_r(x3, t19);
	x3 = i496d2f7bebc13b53(l, lid0, live, t20);
	x2_36 = x3;
	let t21 = mul_r(t8, x1);
	let t22 = add_r(x3, t21);
	x3 = i496d2f7bebc13b53(l, lid0, live, t22);
	x2_40 = x3;
	let t23 = mul_r(t8, x1);
	let t24 = add_r(x3, t23);
	x3 = i496d2f7bebc13b53(l, lid0, live, t24);
	x2_44 = x3;
	let t25 = mul_r(t8, x1);
	let t26 = add_r(x3, t25);
	x3 = i496d2f7bebc13b53(l, lid0, live, t26);
	x2_48 = x3;
	let t27 = add_r(x1, t6);
	let t28 = mul_r(t8, t27);
	let t29 = add_r(x3, t28);
	x3 = i496d2f7bebc13b53(l, lid0, live, t29);
	x2_52 = x3;
	let t30 = mul_r(t8, x1);
	let t31 = add_r(x3, t30);
	x3 = i496d2f7bebc13b53(l, lid0, live, t31);
	x2_56 = x3;
	let mut t32 = [[0u8; 64]; 32];
	let t33 = words16(x2_0);
	let t34 = words8(x2_8);
	let t35 = words8(x2_12);
	let t36 = words8(x2_16);
	let t37 = words8(x2_20);
	let t38 = words8(x2_24);
	let t39 = words8(x2_28);
	let t40 = words8(x2_32);
	let t41 = words8(x2_36);
	let t42 = words8(x2_40);
	let t43 = words8(x2_44);
	let t44 = words8(x2_48);
	let t45 = words8(x2_52);
	let t46 = words8(x2_56);
	for j in 0..32 { (t32[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned((((t33[32 + j] as u64) << 32 | t33[j] as u64) as usize as *const u8)); (t32[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t34[j]); (t32[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t35[j]); (t32[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t36[j]); (t32[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t37[j]); (t32[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t38[j]); (t32[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t39[j]); (t32[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t40[j]); (t32[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t41[j]); (t32[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t42[j]); (t32[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t43[j]); (t32[j].as_mut_ptr().add(48) as *mut u32).write_unaligned(t44[j]); (t32[j].as_mut_ptr().add(52) as *mut u32).write_unaligned(t45[j]); (t32[j].as_mut_ptr().add(56) as *mut u32).write_unaligned(t46[j]); (t32[j].as_mut_ptr().add(60) as *mut u32).write_unaligned(x2_60); }
	for j in 0..32 { { res[j] = (((t32.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(64)) as *const [u8; 64]).read_unaligned(); } }
	return res;
}

/// `cache_order`.
#[inline(never)]
pub(super) unsafe fn i07d524679f94694a(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2b: *const u8, x2i: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32((x2b).wrapping_add((80u64) as usize) as *const u8, t1, 128);
	let t3: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<7>(t0[r]));
	let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<25>(t0[r]));
	let t5 = cat_w(t3, t4);
	let t6 = add64(splat64((((x2b).wrapping_add((64u64) as usize)) as usize as u64)), t5);
	let t7 = cat_w(lo(t6), hi(t6));
	res = i3e558069f4f5f7f3(l, lid0, live, x0, x1, t2, t7);
	return res;
}

/// `cache_commit_commit_items_n`.
#[inline(always)]
pub(super) unsafe fn i08c36dd80146bed0(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `cache_sizes`.
#[inline(never)]
pub(super) unsafe fn i09729d12633900ed(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x2 = [[0u8; 16]; 32];
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = words8(live);
	for j in 0..32 { if t0[j] != 0 { core::ptr::write_bytes(((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(16)) as *mut u8, 0, 16); } }
	let t1 = [Z; 8];
	let t2 = iota(0u32);
	let t3 = words8(t2);
	stj_u32(live, t1, |j| ((x2.as_mut_ptr() as *const u8) as *mut u8).add(t3[j] as usize * 16));
	let t4 = words8(t2);
	stj_u32(live, t1, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u8).add(t4[j] as usize * 16));
	let t5 = words8(t2);
	stj_u32(live, t1, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t5[j] as usize * 16));
	let t6 = words8(t2);
	stj_u32(live, t1, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u8).add(t6[j] as usize * 16));
	let t7: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(t2[r]));
	let t8: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(t2[r]));
	let t9 = cat_w(t7, t8);
	let t10 = add64(splat64((((x2.as_mut_ptr() as *const u8)) as usize as u64)), t9);
	let t11 = cat_w(lo(t10), hi(t10));
	res = i578a72d0272711d8(l, lid0, live, x0, x1, t1, t11);
	return res;
}

/// `consolidate_rowsout_items_n`.
#[inline(never)]
pub(super) unsafe fn i09a2fe77b7c05af4(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat64(((x1) as usize as u64));
	let t1 = splat64(((x2) as usize as u64));
	let t2 = ib8fc55fb9ed5af71(l, lid0, live, arg0, t0, t1, ((1i32) != 0));
	let t3 = splat64(((arg0) as usize as u64));
	let t4 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = i335cdf2d5e145d93(l, lid0, live, t3, t4);
	let t6 = iota(0u32);
	let t7 = ix_on(live, t6);
	let t8 = ld_u32(((t2.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t7, 40);
	let t9 = i07cae3d296f5f096(l, lid0, live, t5, t8);
	let t10 = splat64(((arg0) as usize as u64));
	let t11 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i335cdf2d5e145d93(l, lid0, live, t10, t11);
	let t12 = addrs_w(x8, live);
	let t13 = i1a6450ccb336631b(l, lid0, live, (t9.as_ptr() as *const u8), 0u32);
	let mut t14 = [Z; 8];
	let t15 = and_r(live, t13);
	let t16 = bic_r(live, t13);
	{
		let t17 = [Z; 8];
		t14 = bsl_r(t15, t17, t14);
	}
	if any(&t16) {
		let t18 = i8f5c2dc3a8947b95(l, lid0, t16, (t9.as_ptr() as *const u8), 0u32);
		let t19 = ia870210322eed996(l, lid0, t16, (t2.as_ptr() as *const u8), 0u32);
		let t20 = ix_on(t16, t6);
		let t21 = ld_u32((t19.as_ptr() as *const u8) as *const u8, t20, 184);
		let t22 = i700a268a2eaa4296(l, lid0, t16, (t9.as_ptr() as *const u8), 0u32);
		let t23 = mul_r(t21, t22);
		let t24: [uint32x4_t; 8];
		let t25 = bits(&t16);
		if t25.count_ones() <= 2 {
			let t26 = words8(t18);
			let t27 = words8(t23);
			let mut t28 = [0u32; 32];
			let mut t29 = t25;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = splat(t26[j]);
				let t31 = splat(t27[j]);
				let t32 = i2c2ad28c3ac66fa3(l, lid0, splat(u32::MAX), t30, t31);
				t28[j] = vgetq_lane_u32::<0>(t32[0]);
			}
			t24 = regs8(t28);
		} else {
			t24 = i2c2ad28c3ac66fa3(l, lid0, t16, t18, t23);
		}
		t14 = bsl_r(t16, t24, t14);
	}
	res = t14;
	return res;
}

/// `consolidate_places_items_n`.
#[inline(never)]
pub(super) unsafe fn i0a02519b95ac6f83(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat64(((x1) as usize as u64));
	let t1 = splat64(((x2) as usize as u64));
	let t2 = ib8fc55fb9ed5af71(l, lid0, live, arg0, t0, t1, ((1i32) != 0));
	let t3 = splat64(((arg0) as usize as u64));
	let t4 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = i335cdf2d5e145d93(l, lid0, live, t3, t4);
	let t6 = iota(0u32);
	let t7 = ix_on(live, t6);
	let t8 = ld_u32(((t2.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t7, 40);
	let t9 = i07cae3d296f5f096(l, lid0, live, t5, t8);
	let t10 = splat64(((arg0) as usize as u64));
	let t11 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i335cdf2d5e145d93(l, lid0, live, t10, t11);
	let t12 = addrs_w(x8, live);
	let t13 = i1a6450ccb336631b(l, lid0, live, (t9.as_ptr() as *const u8), 0u32);
	let mut t14 = [Z; 8];
	let t15 = and_r(live, t13);
	let t16 = bic_r(live, t13);
	{
		let t17 = [Z; 8];
		t14 = bsl_r(t15, t17, t14);
	}
	if any(&t16) {
		let t18 = i8f5c2dc3a8947b95(l, lid0, t16, (t9.as_ptr() as *const u8), 0u32);
		let t19 = ia870210322eed996(l, lid0, t16, (t2.as_ptr() as *const u8), 0u32);
		let t20 = ix_on(t16, t6);
		let t21 = ld_u32((t19.as_ptr() as *const u8) as *const u8, t20, 184);
		let t22 = i700a268a2eaa4296(l, lid0, t16, (t9.as_ptr() as *const u8), 0u32);
		let t23 = mul_r(t21, t22);
		let t24 = i2c2ad28c3ac66fa3(l, lid0, t16, t18, t23);
		let t25 = ia870210322eed996(l, lid0, t16, (t2.as_ptr() as *const u8), 0u32);
		let t26 = ix_on(t16, t6);
		let t27 = ld_u32((t25.as_ptr() as *const u8) as *const u8, t26, 184);
		let t28 = ieaf7b6b0948fa158(l, lid0, t16, (t2.as_ptr() as *const u8), 0u32, x8);
		let t29 = ix_on(t16, t6);
		let t30 = ld_u32(((t28.as_ptr() as *const u8)).wrapping_add((196u64) as usize) as *const u8, t29, 200);
		let t31 = splat(1u32);
		let t32 = add_r(t30, t31);
		let t33 = mul_r(t27, t32);
		let t34: [uint32x4_t; 8];
		let t35 = bits(&t16);
		if t35.count_ones() <= 2 {
			let t36 = words8(t24);
			let t37 = words8(t33);
			let mut t38 = [0u32; 32];
			let mut t39 = t35;
			while t39 != 0 {
				let j = t39.trailing_zeros() as usize;
				t39 &= t39 - 1;
				let t40 = splat(t36[j]);
				let t41 = splat(t37[j]);
				let t42 = i2c2ad28c3ac66fa3(l, lid0, splat(u32::MAX), t40, t41);
				t38[j] = vgetq_lane_u32::<0>(t42[0]);
			}
			t34 = regs8(t38);
		} else {
			t34 = i2c2ad28c3ac66fa3(l, lid0, t16, t24, t33);
		}
		t14 = bsl_r(t16, t34, t14);
	}
	res = t14;
	return res;
}

/// `merge_count_items_inner`.
#[inline(never)]
pub(super) unsafe fn i0a429b53663f434b(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = [Z; 8];
	let mut live = splat(u32::MAX);
	if false {
		x7 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
			x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
			x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
			let mut t0 = splat(if (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) { u32::MAX } else { 0 });
			if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
				let t1 = splat64(((x9) as usize as u64));
				let t2 = i1a84ecdfbff114bd(l, lid0, splat(u32::MAX), t1);
				t0 = mvn_r(t2);
			}
			x10 = t0;
			if any(&x10) {
				(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
			}
			let mut t3 = [Z; 8];
			let t4 = mvn_r(x10);
			if any(&x10) {
				let t5: [uint32x4_t; 8];
				let t6 = bits(&x10);
				if t6.count_ones() <= 2 {
					let mut t7 = [0u32; 32];
					let mut t8 = t6;
					while t8 != 0 {
						let j = t8.trailing_zeros() as usize;
						t8 &= t8 - 1;
						let t9: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
						let t10: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
						let t11: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t12: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t13 = i66999b9e38899462(l, lid0, splat(u32::MAX), arg0, t9, t10, x3, t11, t12);
						t7[j] = vgetq_lane_u32::<0>(t13[0]);
					}
					t5 = regs8(t7);
				} else {
					let t14: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t15: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t16: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t17: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					t5 = i66999b9e38899462(l, lid0, x10, arg0, t14, t15, x3, t16, t17);
				}
				t3 = bsl_r(x10, t5, t3);
			}
			{
				let t18 = [Z; 8];
				t3 = bsl_r(t4, t18, t3);
			}
			ib0c3144fc9ed2ef8(l, lid0, splat(u32::MAX), x8, x3, t3);
			let t19 = x7;
			x7 = (x7).wrapping_add(1u32);
		}
		icbae370a857e0639(l, lid0, splat(u32::MAX), arg5, x3);
	} else if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t20 = iota(gid0);
		let t21 = [Z; 8];
		let t22 = cne_r(t20, t21);
		let t23 = and_r(live, t22);
		{
			live = bic_r(live, t23);
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t24 = splat(if (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t25 = splat64(((x9) as usize as u64));
					let t26 = i1a84ecdfbff114bd(l, lid0, live, t25);
					t24 = mvn_r(t26);
				}
				x10 = t24;
				let t27 = and_r(x10, live);
				if any(&t27) {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let mut t28 = [Z; 8];
				let t29 = and_r(live, x10);
				let t30 = bic_r(live, x10);
				if any(&t29) {
					let t31: [uint32x4_t; 8];
					let t32 = bits(&t29);
					if t32.count_ones() <= 2 {
						let mut t33 = [0u32; 32];
						let mut t34 = t32;
						while t34 != 0 {
							let j = t34.trailing_zeros() as usize;
							t34 &= t34 - 1;
							let t35: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
							let t36: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
							let t37: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t38: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t39 = i66999b9e38899462(l, lid0, splat(u32::MAX), arg0, t35, t36, x3, t37, t38);
							t33[j] = vgetq_lane_u32::<0>(t39[0]);
						}
						t31 = regs8(t33);
					} else {
						let t40: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
						let t41: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
						let t42: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t43: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						t31 = i66999b9e38899462(l, lid0, t29, arg0, t40, t41, x3, t42, t43);
					}
					t28 = bsl_r(t29, t31, t28);
				}
				{
					t28 = bsl_r(t30, t21, t28);
				}
				ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t28);
				let t44 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			icbae370a857e0639(l, lid0, live, arg5, x3);
		}
	}
}

/// `atom_is`.
#[inline(never)]
pub(super) unsafe fn i0a9f6ba1479cd19e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16], x2b: *const u8, x2i: u32) -> [uint32x4_t; 8] {
	let mut x9: u32 = 0;
	let [mut x6, mut x7, mut x8] = [[Z; 8]; 3];
	let [mut x3, mut x4, mut x5] = [[Z; 16]; 3];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = i259c5b2d5cdd4e9a(l, lid0, live, x0b, x0i, 88u32, 1u32);
	let t0 = eq64(x1, splat64(0u64));
	let mut t1 = [Z; 16];
	let t2 = and_r(live, t0);
	let t3 = bic_r(live, t0);
	{
		let t4 = splat64(0u64);
		t1 = bsl_w(t2, t4, t1);
	}
	if any(&t3) {
		let t5 = sub64(x1, splat64(1u64));
		let t6: [uint32x4_t; 16];
		let t7 = bits(&t3);
		if t7.count_ones() <= 2 {
			let t8 = words16(t5);
			let mut t9 = [0u32; 64];
			let mut t10 = t7;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = splat64(((t8[32 + j] as u64) << 32 | t8[j] as u64));
				let t12 = i20bffeb4f84fc5fd(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((((x0i).wrapping_add(j as u32)) as usize).wrapping_mul(16)), t11);
				t9[j] = vgetq_lane_u32::<0>(t12[0]);
				t9[32 + j] = vgetq_lane_u32::<0>(t12[8]);
			}
			t6 = regs16(t9);
		} else {
			t6 = i8d115fcb7cad6494(l, lid0, t3, x0b, x0i, t5);
		}
		t1 = bsl_w(t3, t6, t1);
	}
	x4 = t1;
	x5 = i8d115fcb7cad6494(l, lid0, live, x0b, x0i, x1);
	let t13 = iota(x2i);
	let t14 = ix_on(live, t13);
	x6 = ld_u32((x2b).wrapping_add((8u64) as usize) as *const u8, t14, 24);
	let mut t15 = live;
	loop {
		// Lanes part: each its own rounds.
		let t16 = idda34571213891e4(l, lid0, t15, x2b, x2i, &mut x6, &mut x7);
		x8 = bsl_r(t15, t16, x8);
		let t17 = [Z; 8];
		let t18 = cne_r(t16, t17);
		let t19 = splat(4294967295u32);
		let t20 = cne_r(x8, t19);
		let t21 = and_r(t18, t20);
		t15 = and_r(t15, t21);
		if !(any(&t15)) { break; }
		x9 = 0u32;
		let mut t22 = t15;
		loop {
			// Lanes part: each its own rounds.
			let t23 = splat(x9);
			let t24 = clt_r(t23, x8);
			t22 = and_r(t22, t24);
			if !(any(&t22)) { break; }
			let t25 = ge64(x4, x5);
			let t26 = iota(x0i);
			let t27 = ix_on(t22, t26);
			let t28 = ld_u64(x0b as *const u8, t27, 16);
			let t29 = add64(x3, x4);
			let t30 = add64(t28, t29);
			let t31 = lda_u8(t30, t22);
			let t32: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x7[r], vnegq_s32(vdupq_n_s32((((8u32).wrapping_mul(x9)) & 31) as i32))));
			let t33 = splat(255u32);
			let t34 = and_r(t32, t33);
			let t35 = cne_r(t31, t34);
			let t36 = orr_r(t25, t35);
			let t37 = and_r(t22, t36);
			{
				let t38 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
				res = bsl_r(t37, t38, res);
				live = bic_r(live, t37);
			}
			let t39 = and_r(t22, live);
			let t40 = x9;
			x9 = (x9).wrapping_add(1u32);
			let t41 = add64(x4, splat64(1u64));
			let t42 = x4;
			x4 = bsl_w(t39, t41, x4);
			t22 = and_r(t22, live);
		}
		t15 = and_r(t15, live);
	}
	if any(&live) {
		let t43 = [Z; 8];
		let t44 = ceq_r(x8, t43);
		let t45 = eq64(x4, x5);
		let t46 = and_r(t44, t45);
		res = bsl_r(live, t46, res);
		live = bic_r(live, live);
	}
	res
}

/// `merge_sketch_items_inner`.
#[inline(never)]
pub(super) unsafe fn i0ab49e7c7f42ae6a(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = [Z; 8];
	let mut live = splat(u32::MAX);
	if false {
		x7 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
			x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
			x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
			let mut t0 = splat(if (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) { u32::MAX } else { 0 });
			if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
				let t1 = splat64(((x9) as usize as u64));
				let t2 = i1a84ecdfbff114bd(l, lid0, splat(u32::MAX), t1);
				t0 = mvn_r(t2);
			}
			x10 = t0;
			if any(&x10) {
				(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
			}
			let mut t3 = [Z; 8];
			let t4 = mvn_r(x10);
			if any(&x10) {
				let t5: [uint32x4_t; 8];
				let t6 = bits(&x10);
				if t6.count_ones() <= 2 {
					let mut t7 = [0u32; 32];
					let mut t8 = t6;
					while t8 != 0 {
						let j = t8.trailing_zeros() as usize;
						t8 &= t8 - 1;
						let t9: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
						let t10: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
						let t11: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t12: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t13 = ie55fd5b52ca2c343(l, lid0, splat(u32::MAX), arg0, t9, t10, x3, t11, t12);
						t7[j] = vgetq_lane_u32::<0>(t13[0]);
					}
					t5 = regs8(t7);
				} else {
					let t14: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t15: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t16: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t17: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					t5 = ie55fd5b52ca2c343(l, lid0, x10, arg0, t14, t15, x3, t16, t17);
				}
				t3 = bsl_r(x10, t5, t3);
			}
			{
				let t18 = [Z; 8];
				t3 = bsl_r(t4, t18, t3);
			}
			ib0c3144fc9ed2ef8(l, lid0, splat(u32::MAX), x8, x3, t3);
			let t19 = x7;
			x7 = (x7).wrapping_add(1u32);
		}
		icbae370a857e0639(l, lid0, splat(u32::MAX), arg5, x3);
	} else if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t20 = iota(gid0);
		let t21 = [Z; 8];
		let t22 = cne_r(t20, t21);
		let t23 = and_r(live, t22);
		{
			live = bic_r(live, t23);
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t24 = splat(if (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t25 = splat64(((x9) as usize as u64));
					let t26 = i1a84ecdfbff114bd(l, lid0, live, t25);
					t24 = mvn_r(t26);
				}
				x10 = t24;
				let t27 = and_r(x10, live);
				if any(&t27) {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let mut t28 = [Z; 8];
				let t29 = and_r(live, x10);
				let t30 = bic_r(live, x10);
				if any(&t29) {
					let t31: [uint32x4_t; 8];
					let t32 = bits(&t29);
					if t32.count_ones() <= 2 {
						let mut t33 = [0u32; 32];
						let mut t34 = t32;
						while t34 != 0 {
							let j = t34.trailing_zeros() as usize;
							t34 &= t34 - 1;
							let t35: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
							let t36: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
							let t37: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t38: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t39 = ie55fd5b52ca2c343(l, lid0, splat(u32::MAX), arg0, t35, t36, x3, t37, t38);
							t33[j] = vgetq_lane_u32::<0>(t39[0]);
						}
						t31 = regs8(t33);
					} else {
						let t40: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
						let t41: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
						let t42: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t43: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						t31 = ie55fd5b52ca2c343(l, lid0, t29, arg0, t40, t41, x3, t42, t43);
					}
					t28 = bsl_r(t29, t31, t28);
				}
				{
					t28 = bsl_r(t30, t21, t28);
				}
				ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t28);
				let t44 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			icbae370a857e0639(l, lid0, live, arg5, x3);
		}
	}
}

