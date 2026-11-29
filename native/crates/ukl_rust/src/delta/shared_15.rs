//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `text_utf8`.
#[inline(never)]
pub(super) unsafe fn if6f4339d55d3330b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat(128u32);
	let t1 = clt_r(x0, t0);
	let t2 = and_r(live, t1);
	if any(&t2) {
		sta_u32(x1, t2, x0);
		let t3 = splat(1u32);
		res = bsl_r(t2, t3, res);
		live = bic_r(live, t2);
	}
	if any(&live) {
		let t4 = splat(2048u32);
		let t5 = clt_r(x0, t4);
		let t6 = and_r(live, t5);
		if any(&t6) {
			let t7: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32(((6u32) & 31) as i32))));
			let t8 = splat(192u32);
			let t9 = orr_r(t8, t7);
			let t10 = splat(63u32);
			let t11 = and_r(x0, t10);
			let t12 = orr_r(t0, t11);
			let t13: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t12[r], vdupq_n_s32(((8u32) & 31) as i32)));
			let t14 = orr_r(t9, t13);
			sta_u32(x1, t6, t14);
			let t15 = splat(2u32);
			res = bsl_r(t6, t15, res);
			live = bic_r(live, t6);
		}
		if any(&live) {
			let t16 = splat(65536u32);
			let t17 = clt_r(x0, t16);
			let t18 = and_r(live, t17);
			if any(&t18) {
				let t19: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32(((12u32) & 31) as i32))));
				let t20 = splat(224u32);
				let t21 = orr_r(t20, t19);
				let t22: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32(((6u32) & 31) as i32))));
				let t23 = splat(63u32);
				let t24 = and_r(t22, t23);
				let t25 = orr_r(t0, t24);
				let t26: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t25[r], vdupq_n_s32(((8u32) & 31) as i32)));
				let t27 = orr_r(t21, t26);
				let t28 = and_r(x0, t23);
				let t29 = orr_r(t0, t28);
				let t30: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t29[r], vdupq_n_s32(((16u32) & 31) as i32)));
				let t31 = orr_r(t27, t30);
				sta_u32(x1, t18, t31);
				let t32 = splat(3u32);
				res = bsl_r(t18, t32, res);
				live = bic_r(live, t18);
			}
			if any(&live) {
				let t33: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32(((18u32) & 31) as i32))));
				let t34 = splat(240u32);
				let t35 = orr_r(t34, t33);
				let t36: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32(((12u32) & 31) as i32))));
				let t37 = splat(63u32);
				let t38 = and_r(t36, t37);
				let t39 = orr_r(t0, t38);
				let t40: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t39[r], vdupq_n_s32(((8u32) & 31) as i32)));
				let t41 = orr_r(t35, t40);
				let t42: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32(((6u32) & 31) as i32))));
				let t43 = and_r(t42, t37);
				let t44 = orr_r(t0, t43);
				let t45: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t44[r], vdupq_n_s32(((16u32) & 31) as i32)));
				let t46 = orr_r(t41, t45);
				let t47 = and_r(x0, t37);
				let t48 = orr_r(t0, t47);
				let t49: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t48[r], vdupq_n_s32(((24u32) & 31) as i32)));
				let t50 = orr_r(t46, t49);
				sta_u32(x1, live, t50);
				let t51 = splat(4u32);
				res = bsl_r(live, t51, res);
				live = bic_r(live, live);
			}
		}
	}
	res
}

/// `consolidate_place_inner`.
#[inline(never)]
pub(super) unsafe fn if7168641323d4d5f(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let t16 = ia2aa659e5846d98b(l, lid0, splat(u32::MAX), arg0, arg1, arg2, ((1i32) != 0));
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
	i84257535bf5bd9d4(l, lid0, (t16.as_ptr() as *const u8), 0u32, (t22.as_ptr() as *const u8), 0u32, x17, x13, x9, x10, arg8);
}

/// `blk`.
#[inline(always)]
pub(super) unsafe fn if7427150a26a82ee(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = i90e9652dd92ad881(l, lid0, live, x0, x1);
	let t1 = add64(t0, splat64(16u64));
	res = lda_u64(t1, live);
	return res;
}

/// `k0_doc`.
#[inline(never)]
pub(super) unsafe fn if776546995c2e081(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: [uint32x4_t; 16], x2: [uint32x4_t; 16], x3: [uint32x4_t; 8]) -> [[u8; 168]; 32] {
	let mut live = k;
	let mut res: [[u8; 168]; 32] = [[0u8; 168]; 32];
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = mul_r(t0, x3);
	let t2 = splat(1u32);
	let t3 = add_r(t1, t2);
	let t4 = mul_r(t0, t3);
	let t5 = splat(352u32);
	let t6 = add_r(t5, t4);
	let t7: [uint32x4_t; 8] = lo(t6);
	let t8 = add64(x1, cat_w(t7, [Z; 8]));
	let t9 = lda_u64(t8, live);
	let t10: [uint32x4_t; 8] = lo(t9);
	let t11 = splat64(((arg0) as usize as u64));
	let t12 = if7427150a26a82ee(l, lid0, live, t11, t10);
	let t13 = mul_r(t0, x3);
	let t14 = splat(4u32);
	let t15 = add_r(t13, t14);
	let t16 = mul_r(t0, t15);
	let t17 = add_r(t5, t16);
	let t18: [uint32x4_t; 8] = lo(t17);
	let t19 = add64(x1, cat_w(t18, [Z; 8]));
	let t20 = lda_u64(t19, live);
	let t21 = mul_r(t0, x3);
	let t22 = splat(2u32);
	let t23 = add_r(t21, t22);
	let t24 = mul_r(t0, t23);
	let t25 = add_r(t5, t24);
	let t26: [uint32x4_t; 8] = lo(t25);
	let t27 = add64(x1, cat_w(t26, [Z; 8]));
	let t28 = lda_u64(t27, live);
	let t29: [uint32x4_t; 8] = lo(t28);
	let t30 = splat64(((arg0) as usize as u64));
	let t31 = if7427150a26a82ee(l, lid0, live, t30, t29);
	let t32 = mul_r(t0, x3);
	let t33 = splat(6u32);
	let t34 = add_r(t32, t33);
	let t35 = mul_r(t0, t34);
	let t36 = add_r(t5, t35);
	let t37: [uint32x4_t; 8] = lo(t36);
	let t38 = add64(x1, cat_w(t37, [Z; 8]));
	let t39 = lda_u64(t38, live);
	let t40 = mul_r(t0, x3);
	let t41 = splat(3u32);
	let t42 = add_r(t40, t41);
	let t43 = mul_r(t0, t42);
	let t44 = add_r(t5, t43);
	let t45: [uint32x4_t; 8] = lo(t44);
	let t46 = add64(x1, cat_w(t45, [Z; 8]));
	let t47 = lda_u64(t46, live);
	let t48: [uint32x4_t; 8] = lo(t47);
	let t49 = splat64(((arg0) as usize as u64));
	let t50 = if7427150a26a82ee(l, lid0, live, t49, t48);
	let t51 = iefe777c103654daa(l, lid0, live, t12, t20, t31, t39, t50, x2);
	for j in 0..32 { { res[j] = (((t51.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(168)) as *const [u8; 168]).read_unaligned(); } }
	return res;
}

/// `layer_of`.
#[inline(never)]
pub(super) unsafe fn if8422deec4cd9356(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [[u8; 64]; 32] {
	let mut x3_52: u32 = 0;
	let [mut x3_32, mut x3_36, mut x3_40, mut x3_44, mut x3_48] = [[Z; 8]; 5];
	let [mut x2, mut x3_0, mut x3_8, mut x3_16, mut x3_24, mut x3_56] = [[Z; 16]; 6];
	let mut live = k;
	let mut res: [[u8; 64]; 32] = [[0u8; 64]; 32];
	if !any(&live) { return res; }
	x2 = i335cdf2d5e145d93(l, lid0, live, x0, x1);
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

/// `sk_rho`.
#[inline(never)]
pub(super) unsafe fn if87e9d37db1b46a0(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> u32 {
	let mut x2: u32 = 0;
	let mut x1 = [Z; 16];
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = shl64(x0, ((8u64) as u32));
	x1 = orr_r(t0, splat64(128u64));
	x2 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		let t1 = and_r(x1, splat64(9223372036854775808u64));
		let t2 = eq64(t1, splat64(0u64));
		let t3 = and_r(t2, live);
		if !(any(&t3)) { break; }
		x1 = shl64(x1, ((1u64) as u32));
		let t4 = x2;
		x2 = (x2).wrapping_add(1u32);
	}
	res = (x2).wrapping_add(1u32);
	return res;
}

/// `rr_field`.
#[inline(always)]
pub(super) unsafe fn if965f251d04f4e67(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = i4e95620788e18839(l, lid0, live, x0, x1);
	let t1 = splat(!(2147483648u32));
	let t2 = and_r(t0, t1);
	res = core::array::from_fn(|r| vshlq_u32(t2[r], vnegq_s32(vdupq_n_s32(((16u32) & 31) as i32))));
	return res;
}

/// `consolidate_open_inner`.
#[inline(never)]
pub(super) unsafe fn if9781f6e8dc67f0a(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let t16 = i6a028b45a56b99f1(l, lid0, splat(u32::MAX), arg0, arg1, arg2, ((1i32) != 0));
	let t17 = splat64(((arg0) as usize as u64));
	let t18 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t19 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t17, t18);
	let t20 = iota(0u32);
	let t21 = ld_u32(((t16.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t20, 40);
	let t22 = i07cae3d296f5f096(l, lid0, splat(u32::MAX), t19, t21);
	let t23 = splat64(((arg0) as usize as u64));
	let t24 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t23, t24);
	let t25 = addrs_w(x17, splat(u32::MAX));
	id6e395da864ccb39(l, lid0, (t22.as_ptr() as *const u8), 0u32, x9, x10, arg8);
	let t26 = iota(x9);
	let t27 = cne_r(t26, t0);
	let t28 = mvn_r(t27);
	let mut t29: [uint32x4_t; 8] = t27;
	if any(&t28) {
		let t30 = i1a6450ccb336631b(l, lid0, t28, (t22.as_ptr() as *const u8), 0u32);
		t29 = bsl_r(t28, t30, t29);
	}
	{
		live = bic_r(live, t29);
	}
	if any(&live) {
		let t31 = splat64(((arg0) as usize as u64));
		let t32 = splat((arg1.wrapping_add((3u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t33 = i335cdf2d5e145d93(l, lid0, live, t31, t32);
		let t34 = ix_on(live, t20);
		let t35 = ld_u32(((t16.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t34, 40);
		let t36 = ia870210322eed996(l, lid0, live, (t16.as_ptr() as *const u8), 0u32);
		let t37 = ix_on(live, t20);
		let t38 = ld_u32((t36.as_ptr() as *const u8) as *const u8, t37, 184);
		let t39 = i700a268a2eaa4296(l, lid0, live, (t22.as_ptr() as *const u8), 0u32);
		let t40 = mul_r(t38, t39);
		let t41 = i543239df0bdaf391(l, lid0, live, t33, t35, t40);
		icb113f1e5a3cbc44(l, lid0, live, (t16.as_ptr() as *const u8), 0u32, (t22.as_ptr() as *const u8), 0u32, x17, (t41.as_ptr() as *const u8), 0u32, 3u32, arg5);
		let t42 = i1cf5822ae9a62d6d(l, lid0, live, arg5);
		if !(t42) {
			let t43 = ieaf7b6b0948fa158(l, lid0, live, (t16.as_ptr() as *const u8), 0u32, x17);
			icab46e1ececd0ed9(l, lid0, live, x17, (t43.as_ptr() as *const u8), 0u32, arg5);
		}
	}
}

/// `semi_flipped`.
#[inline(never)]
pub(super) unsafe fn if9b7e25ca1a040eb(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: u32, x3: bool, x4: [uint32x4_t; 8], x5: &mut [uint32x4_t; 16]) -> [uint32x4_t; 8] {
    let a0: u32 = (x1.wrapping_add(4u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x1 as *const u32).read_unaligned();
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res = [Z; 8];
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
	let t2 = splat64(((arg0) as usize as u64));
	let t3 = splat(x6);
	let t4 = i17e22a8f5e1d9a31(l, lid0, live, t2, t3, x4);
	let t5 = mvn_r(t4);
	let t6 = bic_r(live, t5);
	let mut t7: [uint32x4_t; 8] = t5;
	if any(&t6) {
		let t8 = splat64(((arg0) as usize as u64));
		let t9 = splat(x7);
		let t10 = i17e22a8f5e1d9a31(l, lid0, t6, t8, t9, x4);
		t7 = bsl_r(t6, t10, t7);
	}
	let t11 = and_r(live, t7);
	{
		let t12 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(t11, t12, res);
		live = bic_r(live, t11);
	}
	if any(&live) {
		let t13 = splat64(((arg0) as usize as u64));
		let t14 = splat(x6);
		let t15 = splat(x2);
		let t16 = i85b6292dc5ead95c(l, lid0, live, t13, t14, x4, t15);
		(*(core::ptr::addr_of_mut!((*x5)) as *mut [[uint32x4_t; 16]; 1]))[0] = bsl_w(live, t16, (*(core::ptr::addr_of_mut!((*x5)) as *mut [[uint32x4_t; 16]; 1]))[0]);
		let t17 = ief1708ffdee1d93c(l, lid0, live, arg0, x7, x2, (*(core::ptr::addr_of_mut!((*x5)) as *mut [[uint32x4_t; 16]; 1]))[0]);
		let t18 = mvn_r(t17);
		let t19 = and_r(live, t18);
		let mut t20: [uint32x4_t; 8] = t18;
		if any(&t19) {
			let t21 = i83afc862278b377f(l, lid0, t19, arg0, x6, x2, (*(core::ptr::addr_of_mut!((*x5)) as *mut [[uint32x4_t; 16]; 1]))[0]);
			let t22 = ceq_r(t21, x4);
			t20 = bsl_r(t19, t22, t20);
		}
		res = bsl_r(live, t20, res);
		live = bic_r(live, live);
	}
	res
}

/// `clif_f16_columns`.
#[inline(always)]
pub(super) unsafe fn ifa2431210eae9843(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	res = i93ea146c657b2597(l, lid0, live, x0, x1, (20u32).wrapping_add((4u32).wrapping_mul(x2)));
	return res;
}

/// `docs_len`.
#[inline(always)]
pub(super) unsafe fn ifa3c062e7d5a68c9(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(328u64));
	let t1 = lda_u64(t0, live);
	res = lo(t1);
	return res;
}

/// `clif_f16_start_stated`.
#[inline(never)]
pub(super) unsafe fn ifa9be41c1587e377(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x3, mut x5, mut x6, mut x12] = [[Z; 8]; 4];
	let [mut x4, mut x7, mut x8, mut x9, mut x10, mut x11] = [[Z; 16]; 6];
	let mut live = k;
	let mut res = [Z; 8];
	x3 = core::array::from_fn(|r| vshlq_u32(x2[r], vnegq_s32(vdupq_n_s32(((3u32) & 31) as i32))));
	x4 = i4631c6e7df163db5(l, lid0, live, x0, x1, x3);
	let t0 = splat(8u32);
	x5 = mul_r(x3, t0);
	x6 = sub_r(x2, x5);
	let t1 = [Z; 8];
	let t2 = ceq_r(x6, t1);
	let t3 = and_r(live, t2);
	{
		let t4: [uint32x4_t; 8] = lo(x4);
		res = bsl_r(t3, t4, res);
		live = bic_r(live, t3);
	}
	if any(&live) {
		let t5 = i17bbadc2c6bf636e(l, lid0, live, x0, x1, 1u32);
		let t6 = splat(1u32);
		let t7 = ceq_r(t5, t6);
		let t8 = and_r(live, t7);
		if any(&t8) {
			let t9: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x5[r], vnegq_s32(vdupq_n_s32(((10u32) & 31) as i32))));
			let t10 = ifcd263dbd07d4c81(l, lid0, t8, x0, x1, 2u32, t9);
			let t11 = splat(1023u32);
			let t12 = and_r(x5, t11);
			x7 = i885df60e8180445f(l, lid0, t8, x0, x1, t10, t12, 8u32);
			let t13 = splat(7u32);
			let t14 = sub_r(t13, x6);
			let t15 = mul_r(t14, t0);
			let t16: [uint32x4_t; 8] = lo(t15);
			let t17 = shrv64(splat64(!(0u64)), t16);
			x8 = and_r(t17, splat64(!(255u64)));
			x7 = and_r(x7, x8);
			x9 = core::array::from_fn(|r| vmvnq_u32(x7[r]));
			let t18 = and_r(x9, splat64(9187201950435737471u64));
			let t19 = add64(t18, splat64(9187201950435737471u64));
			let t20 = orr_r(t19, x9);
			let t21 = mvn_r(t20);
			x10 = and_r(t21, splat64(9259542123273814144u64));
			let t22 = and_r(x10, x8);
			let t23 = eq64(t22, splat64(0u64));
			let t24 = and_r(t8, t23);
			if any(&t24) {
				let t25 = and_r(x7, splat64(71777214294589695u64));
				let t26 = shr64(x7, ((8u64) as u32));
				let t27 = and_r(t26, splat64(71777214294589695u64));
				let t28 = add64(t25, t27);
				x7 = bsl_w(t24, t28, x7);
				let t29 = and_r(x7, splat64(281470681808895u64));
				let t30 = shr64(x7, ((16u64) as u32));
				let t31 = and_r(t30, splat64(281470681808895u64));
				let t32 = add64(t29, t31);
				x7 = bsl_w(t24, t32, x7);
				let t33 = splat(4294967295u32);
				let t34 = and_r(lo(x7), t33);
				let t35 = shr64(x7, ((32u64) as u32));
				let t36 = add64(cat_w(t34, [Z; 8]), t35);
				x7 = bsl_w(t24, t36, x7);
				let t37 = add64(x4, x7);
				let t38: [uint32x4_t; 8] = lo(t37);
				res = bsl_r(t24, t38, res);
				live = bic_r(live, t24);
			}
		}
		if any(&live) {
			x11 = x4;
			x12 = add_r(x5, t6);
			let mut t39 = live;
			loop {
				// Lanes part: each its own rounds.
				let t40 = cle_r(x12, x2);
				t39 = and_r(t39, t40);
				if !(any(&t39)) { break; }
				let t41 = i1e66e9afe86b634c(l, lid0, t39, x0, x1, 1u32, x12);
				let t42 = add64(x11, t41);
				x11 = bsl_w(t39, t42, x11);
				let t43 = and_r(t39, live);
				let t44 = add_r(x12, t6);
				let t45 = x12;
				x12 = t44;
			}
			let t46: [uint32x4_t; 8] = lo(x11);
			res = bsl_r(live, t46, res);
			live = bic_r(live, live);
		}
	}
	res
}

/// `delta_sort_start`.
#[inline(never)]
pub(super) unsafe fn ifb4a740fdafe1cce(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) {
	let mut live = k;
	if !any(&live) { return; }
	let t0: [uint32x4_t; 8] = lo(x1);
	let t1 = add64(x0, cat_w(t0, [Z; 8]));
	let t2 = splat(64u32);
	sta_u32(t1, live, t2);
	let t3 = splat(4u32);
	let t4 = add_r(x1, t3);
	let t5: [uint32x4_t; 8] = lo(t4);
	let t6 = add64(x0, cat_w(t5, [Z; 8]));
	let t7 = [Z; 8];
	sta_u32(t6, live, t7);
}

/// `ukl_sg_sum_native`.
#[inline(always)]
pub(super) unsafe fn ifc735fa258c087d0(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8]) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = bits(&live);
	let t1 = words8(x0);
	let mut t2: u32 = 0;
	for j in 0..32 { if (t0 >> j) & 1 != 0 { let (r, x) = (t2, t1[j] as u32); t2 = r.wrapping_add(x); } }
	res = (t2 as u32);
	return res;
}

/// `clif_f16_column`.
#[inline(never)]
pub(super) unsafe fn ifcd263dbd07d4c81(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: u32, x3: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x4, mut x5] = [[Z; 8]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = i93ea146c657b2597(l, lid0, live, x0, x1, 40u32);
	let t1 = mul_r(x3, t0);
	let t2 = ifa2431210eae9843(l, lid0, live, x0, x1, 0u32);
	x4 = add_r(t1, t2);
	if ((x2) == (0u32)) {
		res = x4;
		return res;
	}
	let t3 = i93ea146c657b2597(l, lid0, live, x0, x1, 4u32);
	let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x3[r], vdupq_n_s32(((10u32) & 31) as i32)));
	let t5 = sub_r(t3, t4);
	let t6 = splat(1024u32);
	x5 = ic66877c3eb8a5d9c(l, lid0, live, t5, t6);
	let t7 = ifa2431210eae9843(l, lid0, live, x0, x1, x2);
	let t8 = mul_r(x5, t7);
	res = add_r(x4, t8);
	return res;
}

/// `clif_rel_get`.
#[inline(never)]
pub(super) unsafe fn ifd682258cbb65d04(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u64, x2: [uint32x4_t; 8], x3: [uint32x4_t; 8], x4: u64) -> [uint32x4_t; 16] {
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
	let t6 = and_r(live, t5);
	if any(&t6) {
		x16 = x5;
		let t7 = splat64(x16);
		x10 = bsl_w(t6, t7, x10);
		let mut t8 = t6;
		let mut t9 = [Z; 8];
		loop {
			// Lanes part: each its own rounds.
			let t10 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
			t8 = core::array::from_fn(|r| vandq_u32(vbicq_u32(t8[r], t9[r]), t10[r]));
			if !(any(&t8)) { break; }
			let mut t11 = [Z; 8];
			let t12 = add64(x10, splat64(8u64));
			let t13 = add64(x0, t12);
			x17 = lda_u32(t13, t8);
			let t14 = add64(x10, splat64(144u64));
			let t15 = add64(x0, t14);
			let t16 = lda_u64(t15, t8);
			x13 = bsl_w(t8, t16, x13);
			let t17 = clt_r(x6, x17);
			x18 = core::array::from_fn(|r| vshrq_n_u32::<31>(t17[r]));
			let t18 = ne64(x13, splat64(0u64));
			x19 = core::array::from_fn(|r| vshrq_n_u32::<31>(t18[r]));
			let t19 = and_r(x18, x19);
			x20 = core::array::from_fn(|r| vandq_u32(t19[r], vdupq_n_u32(255)));
			let t20 = cne_r(x20, t4);
			let t21 = and_r(t8, t20);
			if any(&t21) {
				let t22 = add64(x10, splat64(4u64));
				let t23 = add64(x0, t22);
				x21 = lda_u32(t23, t21);
				let t24 = splat(64u32);
				x22 = and_r(x21, t24);
				let t25 = cne_r(x22, t0);
				let mut t26 = [Z; 16];
				let t27 = and_r(t21, t25);
				let t28 = bic_r(t21, t25);
				{
					let t29 = splat64(x8);
					t26 = bsl_w(t27, t29, t26);
				}
				{
					t26 = bsl_w(t28, x10, t26);
				}
				x23 = t26;
				x24 = add64(x23, x13);
				let t30 = add64(x10, splat64(152u64));
				let t31 = add64(x0, t30);
				x25 = lda_u64(t31, t21);
				let t32 = add64(x10, splat64(160u64));
				let t33 = add64(x0, t32);
				x26 = lda_u32(t33, t21);
				let t34 = ne64(x25, splat64(0u64));
				x27 = core::array::from_fn(|r| vshrq_n_u32::<31>(t34[r]));
				let t35 = clt_r(x6, x26);
				x28 = core::array::from_fn(|r| vshrq_n_u32::<31>(t35[r]));
				let t36 = and_r(x27, x28);
				x29 = core::array::from_fn(|r| vandq_u32(t36[r], vdupq_n_u32(255)));
				x30 = add64(x10, x25);
				let t37 = cne_r(x29, t4);
				let mut t38 = [Z; 16];
				let t39 = and_r(t21, t37);
				let t40 = bic_r(t21, t37);
				{
					t38 = bsl_w(t39, x30, t38);
				}
				{
					t38 = bsl_w(t40, x24, t38);
				}
				x31 = t38;
				x32 = x31;
				x10 = bsl_w(t21, x32, x10);
				t11 = orr_r(t11, t21);
			}
			let t41 = bic_r(t8, t20);
			if any(&t41) {
				x33 = x10;
				x34 = x17;
				x11 = bsl_w(t41, x33, x11);
				x12 = bsl_r(t41, x34, x12);
				t9 = orr_r(t9, t41);
			}
		}
		x35 = sub_r(x6, x12);
		x36 = add64(x11, splat64(40u64));
		x37 = id981690da1e34cff(l, lid0, t6, x0, x36, x35, x7);
		x38 = x37;
		x9 = bsl_w(t6, x38, x9);
	}
	let t42 = bic_r(live, t5);
	if any(&t42) {
		let t43 = add64(x0, splat64((x5).wrapping_add(8u64)));
		x39 = lda_u32(t43, t42);
		x40 = sub_r(x6, x39);
		x41 = (x5).wrapping_add(40u64);
		let t44 = splat64(x41);
		x42 = id981690da1e34cff(l, lid0, t42, x0, t44, x40, x7);
		x43 = x42;
		x9 = bsl_w(t42, x43, x9);
	}
	res = x9;
	return res;
}

/// `state_get`.
#[inline(always)]
pub(super) unsafe fn ifdb1bc6e33d37b9e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = i5c6ebbf52ebf878a(l, lid0, live, x0, x1, x2);
	let t1 = i6521578ba54439a8(l, lid0, live, x0, t0);
	res = idb392bc0180d2df3(l, lid0, live, (t1.as_ptr() as *const u8), 0u32, x2, x3);
	return res;
}

/// `consolidate_ranks_inner`.
#[inline(never)]
pub(super) unsafe fn ifdc8c84fc2ebe6ce(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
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
		let t32 = ix_on(live, t14);
		let t33 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t32, 64);
		let t34 = add64(t33, splat64(20u64));
		let t35 = lda_u32(t34, live);
		let t36 = clt_r(x9, t35);
		let t37 = and_r(live, t36);
		if any(&t37) {
			i241f4af007e3967c(l, lid0, t37, (t10.as_ptr() as *const u8), 0u32, (t17.as_ptr() as *const u8), 0u32, (t31.as_ptr() as *const u8), 0u32, x12, x9);
		}
		let t38 = i8f5c2dc3a8947b95(l, lid0, live, (t17.as_ptr() as *const u8), 0u32);
		let t39 = clt_r(x9, t38);
		let t40 = and_r(live, t39);
		if any(&t40) {
			let t41 = ix_on(t40, t14);
			let t42 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t41, 64);
			let t43 = ix_on(t40, t14);
			let t44 = ld_u32(((t17.as_ptr() as *const u8)).wrapping_add((16u64) as usize) as *const u8, t43, 64);
			let t45 = ieea71350138890cb(l, lid0, t40, (t17.as_ptr() as *const u8), 0u32);
			let t46 = i8f5c2dc3a8947b95(l, lid0, t40, (t17.as_ptr() as *const u8), 0u32);
			let t47 = ic4bbcff312f5ae85(l, lid0, t40, (t45.as_ptr() as *const u8), 0u32, t46, x9);
			let t48 = splat(4u32);
			let t49 = mul_r(t48, t47);
			let t50 = add_r(t44, t49);
			let t51: [uint32x4_t; 8] = lo(t50);
			let t52 = add64(t42, cat_w(t51, [Z; 8]));
			sta_u32(t52, t40, x9);
		}
		let t53 = i59cad0beffe4ce0c(l, lid0, live, (t10.as_ptr() as *const u8), 0u32);
		let t54 = ix_on(live, t14);
		let t55 = ld_u32((t53.as_ptr() as *const u8) as *const u8, t54, 184);
		let t56 = i700a268a2eaa4296(l, lid0, live, (t17.as_ptr() as *const u8), 0u32);
		let t57 = mul_r(t55, t56);
		let t58 = clt_r(x9, t57);
		let t59 = and_r(live, t58);
		if any(&t59) {
			let t60 = ix_on(t59, t14);
			let t61 = ld_u64((t31.as_ptr() as *const u8) as *const u8, t60, 40);
			let t62 = ix_on(t59, t14);
			let t63 = ld_u32(((t31.as_ptr() as *const u8)).wrapping_add((24u64) as usize) as *const u8, t62, 40);
			let t64 = i1f937ad230ade49f(l, lid0, t59, (t10.as_ptr() as *const u8), 0u32, x12);
			let t65 = i0e149bdfb55197f2(l, lid0, t59, (t31.as_ptr() as *const u8), 0u32, (t64.as_ptr() as *const u8), 0u32);
			let t66 = i59cad0beffe4ce0c(l, lid0, t59, (t10.as_ptr() as *const u8), 0u32);
			let t67 = ix_on(t59, t14);
			let t68 = ld_u32((t66.as_ptr() as *const u8) as *const u8, t67, 184);
			let t69 = i700a268a2eaa4296(l, lid0, t59, (t17.as_ptr() as *const u8), 0u32);
			let t70 = mul_r(t68, t69);
			let t71 = i47f96667c9a515f7(l, lid0, t59, (t65.as_ptr() as *const u8), 0u32, t70, x9);
			let t72 = splat(4u32);
			let t73 = mul_r(t72, t71);
			let t74 = add_r(t63, t73);
			let t75: [uint32x4_t; 8] = lo(t74);
			let t76 = add64(t61, cat_w(t75, [Z; 8]));
			sta_u32(t76, t59, x9);
		}
	}
}

/// `k0_is_statement`.
#[inline(never)]
pub(super) unsafe fn ifdf6f5c18983262b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = [Z; 8];
	let t1 = cne_r(x1, t0);
	let t2 = and_r(live, t1);
	let mut t3: [uint32x4_t; 8] = t1;
	if any(&t2) {
		let t4 = add64(x0, splat64(8u64));
		let t5 = lda_u64(t4, t2);
		let t6 = add64(x0, splat64(32u64));
		let t7 = i75957736ece9f6bf(l, lid0, t2, t5, t6, x1);
		let t8 = ceq_r(t7, t0);
		t3 = bsl_r(t2, t8, t3);
	}
	let t9 = and_r(live, t3);
	let mut t10: [uint32x4_t; 8] = t3;
	if any(&t9) {
		let t11 = i49649507f09e4211(l, lid0, t9, x0, x1);
		t10 = bsl_r(t9, t11, t10);
	}
	res = t10;
	return res;
}

/// `k0_text`.
#[inline(always)]
pub(super) unsafe fn ifdf99fc770e05264(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = i8c32ce7d867d2f19(l, lid0, live, &mut (*x0), x1);
	res = cat_w(lo(t0), [Z; 8]);
	return res;
}

/// `atom_is`.
#[inline(never)]
pub(super) unsafe fn ife2980b2005b82f9(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16], x2b: *const u8, x2i: u32) -> [uint32x4_t; 8] {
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
	x6 = ld_u32((x2b).wrapping_add((8u64) as usize) as *const u8, t14, 56);
	let mut t15 = live;
	loop {
		// Lanes part: each its own rounds.
		let t16 = i03e3f4a7294fd5e6(l, lid0, t15, x2b, x2i, &mut x6, &mut x7);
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

/// `sk_end_few`.
#[inline(never)]
pub(super) unsafe fn ife30d074291cb953(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: u64) {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let [mut x4, mut x5, mut x6] = [[Z; 8]; 3];
	let mut x3 = [Z; 16];
	let mut live = k;
	if !any(&live) { return; }
	x3 = and_r(x1, splat64(((!((4096i64).wrapping_sub(1i64))) as u64)));
	let t0 = add64(x0, splat64(16u64));
	let t1 = lda_u64(t0, live);
	x4 = lo(t1);
	x5 = i7f54ce1435ba8d27(l, lid0, live, x1);
	x6 = i7f54ce1435ba8d27(l, lid0, live, x1);
	x7 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		let t2 = splat(x7);
		let t3 = clt_r(t2, x4);
		let t4 = and_r(t3, live);
		if !(any(&t4)) { break; }
		let t5 = add64(x0, splat64(1360u64));
		let t6 = add64(t5, splat64((((x7) as u64)).wrapping_mul(16u64)));
		let t7 = add64(t6, splat64((0u64).wrapping_mul(8u64)));
		let t8 = lda_u64(t7, live);
		let t9 = ge64s(t8, x3);
		let t10 = and_r(x5, t9);
		let t11 = add64(x0, splat64(1360u64));
		let t12 = add64(t11, splat64((((x7) as u64)).wrapping_mul(16u64)));
		let t13 = add64(t12, splat64((0u64).wrapping_mul(8u64)));
		let t14 = lda_u64(t13, live);
		let t15 = sub64(t14, x3);
		let t16 = lt64s(t15, splat64(((4096i64) as u64)));
		x5 = and_r(t10, t16);
		let t17 = and_r(live, x6);
		let mut t18: [uint32x4_t; 8] = x6;
		if any(&t17) {
			let t19 = add64(x0, splat64(1360u64));
			let t20 = add64(t19, splat64((((x7) as u64)).wrapping_mul(16u64)));
			let t21 = add64(t20, splat64((0u64).wrapping_mul(8u64)));
			let t22 = lda_u64(t21, t17);
			let t23 = i7f54ce1435ba8d27(l, lid0, t17, t22);
			t18 = bsl_r(t17, t23, t18);
		}
		x6 = t18;
		let t24 = x7;
		x7 = (x7).wrapping_add(1u32);
	}
	let t25 = and_r(x5, live);
	if any(&t25) {
		x8 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			if !(((x8) < (4096u32))) { break; }
			let t26 = add64(x0, splat64(2384u64));
			let t27 = add64(t26, splat64((((x8) as u64)).wrapping_mul(4u64)));
			let t28 = [Z; 8];
			sta_u32(t27, live, t28);
			let t29 = x8;
			x8 = (x8).wrapping_add(1u32);
		}
		let t30 = add64(x0, splat64(24u64));
		sta_u64(t30, live, x3);
		let t31 = add64(x0, splat64(32u64));
		let t32 = splat64(0u64);
		sta_u64(t31, live, t32);
		let t33 = add64(x0, splat64(40u64));
		sta_u64(t33, live, t32);
		x9 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			let t34 = splat(x9);
			let t35 = clt_r(t34, x4);
			let t36 = and_r(t35, live);
			if !(any(&t36)) { break; }
			let t37 = add64(x0, splat64(32u64));
			let t38 = lda_u64(t37, live);
			let t39 = add64(x0, splat64(1360u64));
			let t40 = add64(t39, splat64((((x9) as u64)).wrapping_mul(16u64)));
			let t41 = add64(t40, splat64((1u64).wrapping_mul(8u64)));
			let t42 = lda_u64(t41, live);
			let t43 = lt64s(splat64(((0i64) as u64)), t42);
			let mut t44 = [Z; 8];
			let t45 = and_r(live, t43);
			let t46 = bic_r(live, t43);
			{
				let t47 = splat(1u32);
				t44 = bsl_r(t45, t47, t44);
			}
			{
				let t48 = [Z; 8];
				t44 = bsl_r(t46, t48, t44);
			}
			let t49: [uint32x4_t; 8] = lo(t44);
			let t50 = add64(t38, cat_w(t49, [Z; 8]));
			sta_u64(t37, live, t50);
			let t51 = add64(x0, splat64(1360u64));
			let t52 = add64(t51, splat64((((x9) as u64)).wrapping_mul(16u64)));
			let t53 = add64(t52, splat64((1u64).wrapping_mul(8u64)));
			let t54 = lda_u64(t53, live);
			let t55: [uint32x4_t; 8] = lo(t54);
			let t56 = add64(x0, splat64(2384u64));
			let t57 = add64(x0, splat64(1360u64));
			let t58 = add64(t57, splat64((((x9) as u64)).wrapping_mul(16u64)));
			let t59 = add64(t58, splat64((0u64).wrapping_mul(8u64)));
			let t60 = lda_u64(t59, live);
			let t61 = sub64(t60, x3);
			let t62: [uint32x4_t; 8] = lo(t61);
			let t63: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t62[r]));
			let t64: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t62[r]));
			let t65 = cat_w(t63, t64);
			let t66 = add64(t56, t65);
			sta_u32(t66, live, t55);
			let t67 = add64(x0, splat64(40u64));
			let t68 = lda_u64(t67, live);
			let t69 = add64(x0, splat64(1360u64));
			let t70 = add64(t69, splat64((((x9) as u64)).wrapping_mul(16u64)));
			let t71 = add64(t70, splat64((1u64).wrapping_mul(8u64)));
			let t72 = lda_u64(t71, live);
			let t73 = add64(x0, splat64(1360u64));
			let t74 = add64(t73, splat64((((x9) as u64)).wrapping_mul(16u64)));
			let t75 = add64(t74, splat64((1u64).wrapping_mul(8u64)));
			let t76 = lda_u64(t75, live);
			let t77 = mul64(t72, t76);
			let t78 = add64(t68, t77);
			sta_u64(t67, live, t78);
			let t79 = x9;
			x9 = (x9).wrapping_add(1u32);
		}
		let t80 = i5f12cfc23a61b623(l, lid0, live, x0, x1, x2);
		let t81 = add64(x0, splat64(8u64));
		let t82 = splat64(1u64);
		sta_u64(t81, live, t82);
		let t83 = add64(x0, splat64(16u64));
		let t84 = splat64(18446744073709551615u64);
		sta_u64(t83, live, t84);
	} else {
		let t85 = and_r(x6, live);
		if any(&t85) {
			ibf92febd3aae6df2(l, lid0, live, x0);
			x10 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				let t86 = splat(x10);
				let t87 = clt_r(t86, x4);
				let t88 = and_r(t87, live);
				if !(any(&t88)) { break; }
				let t89 = add64(x0, splat64(1360u64));
				let t90 = add64(t89, splat64((((x10) as u64)).wrapping_mul(16u64)));
				let t91 = add64(t90, splat64((0u64).wrapping_mul(8u64)));
				let t92 = lda_u64(t91, live);
				let t93 = add64(x0, splat64(1360u64));
				let t94 = add64(t93, splat64((((x10) as u64)).wrapping_mul(16u64)));
				let t95 = add64(t94, splat64((1u64).wrapping_mul(8u64)));
				let t96 = lda_u64(t95, live);
				i7eaaba2fde60dbe7(l, lid0, live, x0, t92, t96);
				let t97 = x10;
				x10 = (x10).wrapping_add(1u32);
			}
			let t98 = ie0a46ac87e9a4b7b(l, lid0, live, x0, x1, x2);
		} else {
			i98021750544c2fd9(l, lid0, live, x0);
			x11 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				let t99 = splat(x11);
				let t100 = clt_r(t99, x4);
				let t101 = and_r(t100, live);
				if !(any(&t101)) { break; }
				let t102 = add64(x0, splat64(1360u64));
				let t103 = add64(t102, splat64((((x11) as u64)).wrapping_mul(16u64)));
				let t104 = add64(t103, splat64((0u64).wrapping_mul(8u64)));
				let t105 = lda_u64(t104, live);
				let t106 = add64(x0, splat64(1360u64));
				let t107 = add64(t106, splat64((((x11) as u64)).wrapping_mul(16u64)));
				let t108 = add64(t107, splat64((1u64).wrapping_mul(8u64)));
				let t109 = lda_u64(t108, live);
				i8c54232eb05d9dc9(l, lid0, live, x0, t105, t109);
				let t110 = x11;
				x11 = (x11).wrapping_add(1u32);
			}
			let t111 = splat64(x2);
			i8c54232eb05d9dc9(l, lid0, live, x0, x1, t111);
			iddb294e798da60a6(l, lid0, live, x0);
		}
	}
}

