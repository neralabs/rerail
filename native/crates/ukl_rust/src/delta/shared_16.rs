//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `sk_label_add`.
#[inline(never)]
pub(super) unsafe fn ie0a46ac87e9a4b7b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: u64) -> bool {
	let mut x3 = [Z; 8];
	let mut x4 = [Z; 16];
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let t0 = i7f54ce1435ba8d27(l, lid0, live, x1);
	let t1 = mvn_r(t0);
	let t2 = and_r(t1, live);
	if any(&t2) {
		res = ((0i32) != 0);
		return res;
	}
	let t3 = add64(x0, splat64(56u64));
	let t4 = lda_u64(t3, live);
	let t5 = ge64(t4, splat64(1024u64));
	let t6 = and_r(live, t5);
	let mut t7: [uint32x4_t; 8] = t5;
	if any(&t6) {
		let t8 = add64(x0, splat64(18768u64));
		let t9 = i968bbc1ecc30423a(l, lid0, t6, x0, x1);
		let t10: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(t9[r]));
		let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(t9[r]));
		let t12 = cat_w(t10, t11);
		let t13 = add64(t8, t12);
		let t14 = add64(t13, splat64((0u64).wrapping_mul(8u64)));
		let t15 = lda_u64(t14, t6);
		let t16 = eq64(t15, splat64(((-1i64) as u64)));
		t7 = bsl_r(t6, t16, t7);
	}
	let t17 = and_r(t7, live);
	if any(&t17) {
		res = ((0i32) != 0);
		return res;
	}
	i9483e46a87f9a6ed(l, lid0, live, x0);
	x3 = i968bbc1ecc30423a(l, lid0, live, x0, x1);
	let t18 = add64(x0, splat64(18768u64));
	let t19: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r]));
	let t20: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r]));
	let t21 = cat_w(t19, t20);
	let t22 = add64(t18, t21);
	let t23 = add64(t22, splat64((0u64).wrapping_mul(8u64)));
	let t24 = lda_u64(t23, live);
	let t25 = eq64(t24, splat64(((-1i64) as u64)));
	let t26 = and_r(t25, live);
	if any(&t26) {
		let t27 = add64(x0, splat64(18768u64));
		let t28: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r]));
		let t29: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r]));
		let t30 = cat_w(t28, t29);
		let t31 = add64(t27, t30);
		let t32 = add64(t31, splat64((0u64).wrapping_mul(8u64)));
		sta_u64(t32, live, x1);
		let t33 = add64(x0, splat64(18768u64));
		let t34: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r]));
		let t35: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r]));
		let t36 = cat_w(t34, t35);
		let t37 = add64(t33, t36);
		let t38 = add64(t37, splat64((1u64).wrapping_mul(8u64)));
		let t39 = splat64(((0i64) as u64));
		sta_u64(t38, live, t39);
		let t40 = add64(x0, splat64(56u64));
		let t41 = lda_u64(t40, live);
		let t42 = t41;
		let t43 = add64(t41, splat64(1u64));
		sta_u64(t40, live, t43);
	} else {
		let t44 = add64(x0, splat64(18768u64));
		let t45: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r]));
		let t46: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r]));
		let t47 = cat_w(t45, t46);
		let t48 = add64(t44, t47);
		let t49 = add64(t48, splat64((1u64).wrapping_mul(8u64)));
		let t50 = lda_u64(t49, live);
		let t51 = eq64(t50, splat64(((0i64) as u64)));
		let t52 = and_r(t51, live);
		if any(&t52) {
			let t53 = add64(x0, splat64(72u64));
			let t54 = lda_u64(t53, live);
			let t55 = t54;
			let t56 = sub64(t54, splat64(1u64));
			sta_u64(t53, live, t56);
		}
	}
	let t57 = add64(x0, splat64(18768u64));
	let t58: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r]));
	let t59: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r]));
	let t60 = cat_w(t58, t59);
	let t61 = add64(t57, t60);
	let t62 = add64(t61, splat64((1u64).wrapping_mul(8u64)));
	x4 = lda_u64(t62, live);
	let t63 = add64(x0, splat64(64u64));
	let t64 = lda_u64(t63, live);
	let t65 = mul64(splat64(2u64), x4);
	let t66 = mul64(t65, splat64(x2));
	let t67 = add64(t66, splat64((x2).wrapping_mul(x2)));
	let t68 = add64(t64, t67);
	sta_u64(t63, live, t68);
	let t69 = add64(x0, splat64(18768u64));
	let t70: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(x3[r]));
	let t71: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(x3[r]));
	let t72 = cat_w(t70, t71);
	let t73 = add64(t69, t72);
	let t74 = add64(t73, splat64((1u64).wrapping_mul(8u64)));
	let t75 = lda_u64(t74, live);
	let t76 = add64(t75, splat64(((((x2) as i64)) as u64)));
	sta_u64(t74, live, t76);
	res = ((1i32) != 0);
	return res;
}

/// `clif_f16_start_stated`.
#[inline(never)]
pub(super) unsafe fn ie0b151389bea2a32(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x3, mut x5, mut x6, mut x12] = [[Z; 8]; 4];
	let [mut x4, mut x7, mut x8, mut x9, mut x10, mut x11] = [[Z; 16]; 6];
	let mut live = k;
	let mut res = [Z; 8];
	x3 = core::array::from_fn(|r| vshlq_u32(x2[r], vnegq_s32(vdupq_n_s32(((3u32) & 31) as i32))));
	x4 = ibd3532c6f30ee236(l, lid0, live, x0, &mut (*x1), x3);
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
		let t5 = i32125ed8fef2fe2f(l, lid0, live, x0, &mut (*x1), 1u32);
		let t6 = splat(1u32);
		let t7 = ceq_r(t5, t6);
		let t8 = and_r(live, t7);
		if any(&t8) {
			let t9: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x5[r], vnegq_s32(vdupq_n_s32(((10u32) & 31) as i32))));
			let t10 = i5e6d587efb31dd87(l, lid0, t8, x0, &mut (*x1), 2u32, t9);
			let t11 = splat(1023u32);
			let t12 = and_r(x5, t11);
			x7 = id8bec8fd8f07f0b1(l, lid0, t8, x0, &mut (*x1), t10, t12, 8u32);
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
				let t41 = i7333baa1428770ba(l, lid0, t39, x0, &mut (*x1), 1u32, x12);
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

/// `ukl_atomic_cas`.
#[inline(always)]
pub(super) unsafe fn ie0d74a39cec436d4(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = words16(x0);
	let t1 = words8(x1);
	let t2 = words8(x2);
	let mut t3 = [0u32; 32];
	let t4 = words8(live);
	for j in 0..32 { if t4[j] != 0 { t3[j] = AtomicU32::from_ptr(((((t0[32 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32)).compare_exchange((t1[j] as u32), (t2[j] as u32), Relaxed, Relaxed).unwrap_or_else(|x| x) as u32; } }
	return res;
}

/// `src_cmp`.
#[inline(never)]
pub(super) unsafe fn ie0e0b3fcceee0517(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3: u32 = 0;
	let [mut x4, mut x5] = [[Z; 8]; 2];
	let [mut x6, mut x7] = [[Z; 16]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = 0u32;
	x4 = i9225d9aea2f3d601(l, lid0, live, x0b, x0i);
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = splat(x3);
		let t2 = clt_r(t1, x4);
		t0 = and_r(t0, t2);
		if !(any(&t0)) { break; }
		let t3 = iota(x0i);
		let t4 = ix_on(t0, t3);
		let t5 = ld_u64((x0b).wrapping_add((16u64) as usize) as *const u8, t4, 40);
		let t6 = add64(t5, splat64((((48u32).wrapping_add(x3)) as u64)));
		x5 = lda_u8(t6, t0);
		x6 = i0d7e08ef7e60d8b1(l, lid0, t0, x0b, x0i, x1, x5);
		x7 = i0d7e08ef7e60d8b1(l, lid0, t0, x0b, x0i, x2, x5);
		let t7 = ne64(x6, x7);
		let t8 = and_r(t0, t7);
		{
			let t9 = lt64s(x6, x7);
			let mut t10 = [Z; 8];
			let t11 = and_r(t8, t9);
			let t12 = bic_r(t8, t9);
			{
				let t13 = splat(((-1i32) as u32));
				t10 = bsl_r(t11, t13, t10);
			}
			{
				let t14 = splat(((1i32) as u32));
				t10 = bsl_r(t12, t14, t10);
			}
			res = bsl_r(t8, t10, res);
			live = bic_r(live, t8);
		}
		let t15 = and_r(t0, live);
		let t16 = x3;
		x3 = (x3).wrapping_add(1u32);
		t0 = and_r(t0, live);
	}
	if any(&live) {
		let t17 = splat(((0i32) as u32));
		res = bsl_r(live, t17, res);
		live = bic_r(live, live);
	}
	res
}

/// `ukl_tg_exclusive_max`.
#[inline(never)]
pub(super) unsafe fn ie14f050720b71293(l: &Launch, lid0: u32, x0: [uint32x4_t; 8], x1: u32, x2: u32, arg8: *const u8) -> [[u8; 8]; 32] {
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15_4: u32 = 0;
	let [mut x4, mut x5, mut x7, mut x9, mut x10, mut x11, mut x15_0] = [[Z; 8]; 7];
	let mut live = splat(u32::MAX);
	let mut res: [[u8; 8]; 32] = [[0u8; 8]; 32];
	let t0 = iota(x1);
	x4 = core::array::from_fn(|r| vandq_u32(t0[r], vdupq_n_u32(31u32)));
	x5 = core::array::from_fn(|r| vshlq_u32(t0[r], vdupq_n_s32(-5)));
	x6 = (x2).checked_div(32u32).unwrap_or(0);
	x7 = x0;
	x8 = 1u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x8) < (32u32))) { break; }
		x9 = ie1c7fb03cd3b9ffd(l, lid0, splat(u32::MAX), x7, x8);
		let t1 = splat(x8);
		let t2 = cge_r(x4, t1);
		let t3 = cgt_r(x9, x7);
		let t4 = and_r(t2, t3);
		{
			x7 = bsl_r(t4, x9, x7);
		}
		x8 = (x8).wrapping_shl((1u32) as u32);
	}
	x10 = ie1c7fb03cd3b9ffd(l, lid0, splat(u32::MAX), x7, 1u32);
	let t5 = [Z; 8];
	let t6 = ceq_r(x4, t5);
	{
		x10 = bsl_r(t6, t5, x10);
	}
	let t7 = splat(31u32);
	let t8 = ceq_r(x4, t7);
	{
		let t9 = words8(x5);
		stj_u32(t8, x7, |j| (arg8 as *mut u32).add(t9[j] as usize) as *mut u8);
	}
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	x11 = t5;
	x12 = 0u32;
	x13 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x13) < (x6))) { break; }
		x14 = (arg8.wrapping_add((((x13) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		let t10 = splat(x13);
		let t11 = clt_r(t10, x5);
		let t12 = splat(x14);
		let t13 = cgt_r(t12, x11);
		let t14 = and_r(t11, t13);
		{
			let t15 = splat(x14);
			x11 = bsl_r(t14, t15, x11);
		}
		if ((x14) > (x12)) {
			x12 = x14;
		}
		let t16 = x13;
		x13 = (x13).wrapping_add(1u32);
	}
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	let t17 = cgt_r(x11, x10);
	let mut t18 = [Z; 8];
	let t19 = mvn_r(t17);
	{
		t18 = bsl_r(t17, x11, t18);
	}
	{
		t18 = bsl_r(t19, x10, t18);
	}
	x15_0 = t18;
	x15_4 = x12;
	let mut t20 = [[0u8; 8]; 32];
	let t21 = words8(x15_0);
	for j in 0..32 { (t20[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t21[j]); (t20[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(x15_4); }
	for j in 0..32 { { res[j] = (((t20.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
	return res;
}

/// `bi_kept`.
#[inline(never)]
pub(super) unsafe fn ie185faf56f24debc(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
    let a0: u32 = (x1 as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(4u64 as usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat64(((arg0) as usize as u64));
	let t1 = splat(a0);
	let t2 = iad0c74fbb21d76f3(l, lid0, live, t0, t1, x2);
	let t3 = and_r(live, t2);
	let mut t4: [uint32x4_t; 8] = t2;
	if any(&t3) {
		let t5 = splat64(((arg0) as usize as u64));
		let t6 = splat(a1);
		let t7 = iad0c74fbb21d76f3(l, lid0, t3, t5, t6, x2);
		t4 = bsl_r(t3, t7, t4);
	}
	res = t4;
	return res;
}

/// `order_rank_inner`.
#[inline(never)]
pub(super) unsafe fn ie19dbc964973caa6(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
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
	let [mut x7, mut x8, mut x9] = [[Z; 8]; 3];
	let mut x11 = [Z; 16];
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
			let t40 = i3d60db828b02a516(l, lid0, live, arg0, arg1_w, arg2_w);
			let t41 = add64(arg1_w, splat64((1u64).wrapping_mul(4u64)));
			let t42: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add(((1u64).wrapping_mul(4u64)) as u64 as usize));
			let t43 = ldj_u32(|j| (t42[j] as *const u8) as *const u8);
			let t44 = splat64(((arg0) as usize as u64));
			x11 = if7427150a26a82ee(l, lid0, live, t44, t43);
			let t45 = addrs_w(x11, live);
			let t46 = iota(0u32);
			let t47 = ix_on(live, t46);
			let t48 = ld_u32(((t40.as_ptr() as *const u8)).wrapping_add((32u64) as usize) as *const u8, t47, 128);
			let t49 = add_r(t48, x9);
			let t50 = i3473e545efdb0029(l, lid0, live, (t40.as_ptr() as *const u8), 0u32);
			let t51 = ix_on(live, t46);
			let t52 = ld_u32(((t40.as_ptr() as *const u8)).wrapping_add((92u64) as usize) as *const u8, t51, 128);
			let t53 = i3d7115bf45e6ef4f(l, lid0, live, (t40.as_ptr() as *const u8), 0u32, t52, x9);
			let t54 = splat(4u32);
			let t55 = mul_r(t54, t53);
			let t56 = add_r(t50, t55);
			let t57: [uint32x4_t; 8] = lo(t56);
			let t58 = add64(x11, cat_w(t57, [Z; 8]));
			sta_u32(t58, live, t49);
		}
	}
}

/// `ukl_sg_shuffle_up`.
#[inline(never)]
pub(super) unsafe fn ie1c7fb03cd3b9ffd(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: u32) -> [uint32x4_t; 8] {
	let mut x2 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = bits(&live);
	let t1 = words8(x0);
	let t2 = splat(x1);
	let t3 = words8(t2);
	let mut t4 = [0u32; 32];
	for j in 0..32 { let v: u32 = match (j as usize).checked_sub(t3[j] as usize) { Some(s) if (t0 >> s) & 1 != 0 => t1[s], Some(_) if !true => 0, _ => t1[j] }; t4[j] = v; }
	x2 = regs8(t4);
	let t5 = iota(lid0);
	let t6 = splat(x1);
	let t7 = cge_r(t5, t6);
	let mut t8 = [Z; 8];
	let t9 = and_r(live, t7);
	let t10 = bic_r(live, t7);
	{
		t8 = bsl_r(t9, x2, t8);
	}
	{
		t8 = bsl_r(t10, x0, t8);
	}
	res = t8;
	return res;
}

/// `phase_seal`.
#[inline(never)]
pub(super) unsafe fn ie2160b353a4017be(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 16], x3: [uint32x4_t; 16]) {
	let [mut x4, mut x5, mut x6] = [[Z; 8]; 3];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 64);
	let t3 = add64(t2, splat64(8u64));
	x4 = lda_u32(t3, live);
	let t4 = [Z; 8];
	x5 = t4;
	x6 = t4;
	let t5 = ceq_r(x4, t4);
	let t6 = and_r(live, t5);
	if any(&t6) {
		let t7 = i21aa605487e56a14(l, lid0, t6, x2);
		let t8 = iee18d63e4ba89977(l, lid0, t6, x2, t7);
		x5 = bsl_r(t6, t8, x5);
		let t9 = id9cd7abb8bfde04c(l, lid0, t6, x2);
		let t10 = iee18d63e4ba89977(l, lid0, t6, x2, t9);
		x6 = bsl_r(t6, t10, x6);
		let t11 = add64(x2, splat64(360u64));
		sta_u32(t11, t6, x5);
		let t12 = add64(x2, splat64(364u64));
		sta_u32(t12, t6, x6);
		let t13 = i336ea059f4954a88(l, lid0, t6, x2);
		let t14 = iee18d63e4ba89977(l, lid0, t6, x2, t13);
		let t15 = add64(x2, splat64(368u64));
		sta_u32(t15, t6, t14);
		let t16 = ix_on(t6, t0);
		let t17 = ld_u64(x1b as *const u8, t16, 64);
		let t18 = add64(t17, splat64(40u64));
		let t19 = lda_u64(t18, t6);
		let t20 = add64(x2, splat64(376u64));
		sta_u64(t20, t6, t19);
		let t21 = add64(x2, splat64(332u64));
		let t22 = splat(2u32);
		sta_u32(t21, t6, t22);
	}
	let t23 = eq64(x3, splat64(0u64));
	let t24 = and_r(live, t23);
	{
		live = bic_r(live, t24);
	}
	if any(&live) {
		let t25 = add64(x3, splat64(320u64));
		let t26 = splat64(48u64);
		sta_u64(t25, live, t26);
		let t27 = add64(x3, splat64(328u64));
		let t28 = cat_w(lo(x4), [Z; 8]);
		sta_u64(t27, live, t28);
		let t29 = i8f5c2dc3a8947b95(l, lid0, live, x1b, x1i);
		let t30 = add64(x3, splat64(336u64));
		let t31 = cat_w(lo(t29), [Z; 8]);
		sta_u64(t30, live, t31);
		let t32 = add64(x3, splat64(344u64));
		let t33 = cat_w(lo(x5), [Z; 8]);
		sta_u64(t32, live, t33);
		let t34 = add64(x3, splat64(352u64));
		let t35 = cat_w(lo(x6), [Z; 8]);
		sta_u64(t34, live, t35);
		let t36 = ceq_r(x4, t4);
		let mut t37 = [Z; 16];
		let t38 = and_r(live, t36);
		let t39 = bic_r(live, t36);
		if any(&t38) {
			let t40 = iota(x0i);
			let t41 = ix_on(t38, t40);
			let t42 = ld_u64(x0b as *const u8, t41, 40);
			let t43 = ix_on(t38, t40);
			let t44 = ld_u32((x0b).wrapping_add((32u64) as usize) as *const u8, t43, 40);
			let t45: [uint32x4_t; 8] = lo(x5);
			let t46: [uint32x4_t; 8] = lo(x6);
			let t47 = add64(cat_w(t45, [Z; 8]), cat_w(t46, [Z; 8]));
			let t48: [uint32x4_t; 16];
			let t49 = bits(&t38);
			if t49.count_ones() <= 2 {
				let t50 = words16(t42);
				let t51 = words8(t44);
				let t52 = words16(t47);
				let mut t53 = [0u32; 64];
				let mut t54 = t49;
				while t54 != 0 {
					let j = t54.trailing_zeros() as usize;
					t54 &= t54 - 1;
					let t55 = splat64((((((t50[32 + j] as u64) << 32 | t50[j] as u64) as usize as *const u8)) as usize as u64));
					let t56 = splat(t51[j]);
					let t57 = splat64(((t52[32 + j] as u64) << 32 | t52[j] as u64));
					let t58 = i219d514c88e18084(l, lid0, splat(u32::MAX), t55, t56, t57);
					t53[j] = vgetq_lane_u32::<0>(t58[0]);
					t53[32 + j] = vgetq_lane_u32::<0>(t58[8]);
				}
				t48 = regs16(t53);
			} else {
				t48 = i219d514c88e18084(l, lid0, t38, t42, t44, t47);
			}
			t37 = bsl_w(t38, t48, t37);
		}
		{
			let t59 = splat64(0u64);
			t37 = bsl_w(t39, t59, t37);
		}
		let t60 = add64(x3, splat64(360u64));
		sta_u64(t60, live, t37);
	}
}

/// `named_blocks_named_blocks_inner`.
#[inline(never)]
pub(super) unsafe fn ie2a8a335ed1e7016(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x24 = [[0u8; 12]; 32];
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x18: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x31: u32 = 0;
	let mut x15_0: u64 = 0;
	let mut x15_8: u32 = 0;
	let mut x15_12: u32 = 0;
	let mut x15_16: u32 = 0;
	let mut x15_20: u32 = 0;
	let mut x15_24: u32 = 0;
	let mut x15_28: u32 = 0;
	let mut x15_32: u32 = 0;
	let mut x15_36: u32 = 0;
	let [mut x11, mut x13, mut x19, mut x20, mut x25, mut x26, mut x27, mut x28, mut x32, mut x29_0, mut x30_0, mut x29_4, mut x30_4] = [[Z; 8]; 13];
	let [mut x16, mut x17] = [[Z; 16]; 2];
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
	x15_0 = (arg2 as *const u64).read_unaligned();
	x15_8 = (arg2.wrapping_add(8) as *const u32).read_unaligned();
	x15_12 = (arg2.wrapping_add(12) as *const u32).read_unaligned();
	x15_16 = (arg2.wrapping_add(16) as *const u32).read_unaligned();
	x15_20 = (arg2.wrapping_add(20) as *const u32).read_unaligned();
	x15_24 = (arg2.wrapping_add(24) as *const u32).read_unaligned();
	x15_28 = (arg2.wrapping_add(28) as *const u32).read_unaligned();
	x15_32 = (arg2.wrapping_add(32) as *const u32).read_unaligned();
	x15_36 = (arg2.wrapping_add(36) as *const u32).read_unaligned();
	let t27 = splat64(((arg0) as usize as u64));
	let t28 = splat((arg1.wrapping_add((2u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x16 = if7427150a26a82ee(l, lid0, splat(u32::MAX), t27, t28);
	let t29 = addrs_w(x16, splat(u32::MAX));
	let t30 = splat64(((arg0) as usize as u64));
	let t31 = splat((arg1.wrapping_add((3u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = if7427150a26a82ee(l, lid0, splat(u32::MAX), t30, t31);
	let t32 = addrs_w(x17, splat(u32::MAX));
	x18 = ((x15_0) as u32);
	x19 = t0;
	x20 = t0;
	x21 = 0u32;
	x22 = if4695f1dfdeae7e0(l, lid0, splat(u32::MAX), arg0, x18);
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x21) < (x22))) { break; }
		x23 = x9.wrapping_add(x21);
		for j in 0..32 { { core::ptr::write_bytes(((x24.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(12)) as *mut u8, 0, 12); } }
		let t33 = iota(0u32);
		let t34 = words8(t33);
		stjf_u32(t0, |j| ((x24.as_mut_ptr() as *const u8) as *mut u8).add(t34[j] as usize * 12));
		let t35 = words8(t33);
		stjf_u32(t0, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u8).add(t35[j] as usize * 12));
		let t36 = words8(t33);
		stjf_u32(t0, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t36[j] as usize * 12));
		x25 = t0;
		let t37 = iota(x23);
		let t38 = splat(x22);
		let t39 = clt_r(t37, t38);
		let mut t40: [uint32x4_t; 8] = t39;
		if any(&t39) {
			let t41 = splat64(((arg0) as usize as u64));
			let t42 = splat(x18);
			let t43 = icbc704b6673d45ff(l, lid0, t39, t41, t42, t37);
			t40 = bsl_r(t39, t43, t40);
		}
		x26 = t40;
		if any(&x26) {
			let mut t44 = [0u8; 40];
			(t44.as_mut_ptr().add(0) as *mut u64).write_unaligned(x15_0);
			(t44.as_mut_ptr().add(8) as *mut u32).write_unaligned(x15_8);
			(t44.as_mut_ptr().add(12) as *mut u32).write_unaligned(x15_12);
			(t44.as_mut_ptr().add(16) as *mut u32).write_unaligned(x15_16);
			(t44.as_mut_ptr().add(20) as *mut u32).write_unaligned(x15_20);
			(t44.as_mut_ptr().add(24) as *mut u32).write_unaligned(x15_24);
			(t44.as_mut_ptr().add(28) as *mut u32).write_unaligned(x15_28);
			(t44.as_mut_ptr().add(32) as *mut u32).write_unaligned(x15_32);
			(t44.as_mut_ptr().add(36) as *mut u32).write_unaligned(x15_36);
			let t45 = ia0c45fa526d2412c(l, lid0, x26, arg0, t44.as_ptr(), t37, (x24.as_mut_ptr() as *const u8), 0u32);
			x25 = bsl_r(x26, t45, x25);
		}
		let t46 = splat(1u32);
		let t47 = and_r(x25, t46);
		let t48: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x25[r], vnegq_s32(vdupq_n_s32(((1u32) & 31) as i32))));
		let t49 = and_r(t48, t46);
		let t50 = add_r(t47, t49);
		let t51: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x25[r], vnegq_s32(vdupq_n_s32(((2u32) & 31) as i32))));
		let t52 = and_r(t51, t46);
		x27 = add_r(t50, t52);
		let t53 = splat(3u32);
		let t54 = and_r(x25, t53);
		let t55 = cne_r(t54, t53);
		x28 = and_r(x26, t55);
		let t56 = i151243135d8fd7aa(l, lid0, splat(u32::MAX), x27, x9, x10, arg8);
		x29_0 = ld_u32((t56.as_ptr() as *const u8) as *const u8, t33, 8);
		x29_4 = ld_u32((t56.as_ptr() as *const u8).wrapping_add(4) as *const u8, t33, 8);
		let mut t57 = [Z; 8];
		let t58 = mvn_r(x28);
		{
			t57 = bsl_r(x28, t46, t57);
		}
		{
			t57 = bsl_r(t58, t0, t57);
		}
		let t59 = i151243135d8fd7aa(l, lid0, splat(u32::MAX), t57, x9, x10, arg8);
		x30_0 = ld_u32((t59.as_ptr() as *const u8) as *const u8, t33, 8);
		x30_4 = ld_u32((t59.as_ptr() as *const u8).wrapping_add(4) as *const u8, t33, 8);
		x31 = 0u32;
		x32 = t0;
		loop {
			// Rounds of one condition: every lane goes on.
			if !(((x31) < (3u32))) { break; }
			let t60: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x25[r], vnegq_s32(vdupq_n_s32(((x31) & 31) as i32))));
			let t61 = and_r(t60, t46);
			let t62 = cne_r(t61, t0);
			if any(&t62) {
				let t63 = add_r(x19, x29_0);
				let t64 = x32;
				x32 = sub_r(x32, t62);
				let t65 = add_r(t63, t64);
				let t66 = ix_on(t62, t33);
				let t67 = ld_u32(((x24.as_mut_ptr() as *const u8)).wrapping_add(((((x31) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t66, 12);
				let t68 = cat_w(lo(t67), [Z; 8]);
				i570362f56da570fd(l, lid0, t62, x16, t65, t68);
			}
			let t69 = x31;
			x31 = (x31).wrapping_add(1u32);
		}
		if any(&x28) {
			let t70 = add_r(x20, x30_0);
			let t71 = splat64(((arg0) as usize as u64));
			let t72 = splat(x18);
			let t73 = splat(x15_20);
			let t74 = i011cb8bff17e8537(l, lid0, x28, t71, t72, t37, t73);
			i570362f56da570fd(l, lid0, x28, x17, t70, t74);
		}
		x19 = add_r(x19, x29_4);
		x20 = add_r(x20, x30_4);
		x21 = (x21).wrapping_add(x10);
	}
	ib94e29d335e87dd6(l, lid0, splat(u32::MAX));
	if false {
		let t75 = i23aa696f2bdfa23e(l, lid0, splat(u32::MAX), x16, x19);
		let t76 = i23aa696f2bdfa23e(l, lid0, splat(u32::MAX), x17, x20);
	} else if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t77 = iota(x9);
		let t78 = cne_r(t77, t0);
		let t79 = and_r(live, t78);
		{
			live = bic_r(live, t79);
		}
		if any(&live) {
			let t80 = i23aa696f2bdfa23e(l, lid0, live, x16, x19);
			let t81 = i23aa696f2bdfa23e(l, lid0, live, x17, x20);
		}
	}
}

/// `own_hash`.
#[inline(never)]
pub(super) unsafe fn ie3c6c527a83e5b3c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 16], x4: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x6: u32 = 0;
	let mut x5 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	x5 = splat64(2611923443488327891u64);
	x6 = 0u32;
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = splat(x6);
		let t2 = clt_r(t1, x4);
		t0 = and_r(t0, t2);
		if !(any(&t0)) { break; }
		let t3 = add64(x3, splat64((((x6) as u64)).wrapping_mul(4u64)));
		let t4 = lda_u32(t3, t0);
		let t5 = iaf656a53d10daa89(l, lid0, t0, x0, x1, x2, t4);
		let t6 = i3a185f5d84a3618b(l, lid0, t0, x0, 0u64, x5, t5);
		x5 = bsl_w(t0, t6, x5);
		let t7 = and_r(t0, live);
		let t8 = x6;
		x6 = (x6).wrapping_add(1u32);
	}
	res = x5;
	return res;
}

/// `clif_rows_col`.
#[inline(never)]
pub(super) unsafe fn ie3ebcf7546d715cd(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let [mut x4, mut x5] = [[Z; 8]; 2];
	let [mut x3, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13] = [[Z; 16]; 9];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	x3 = splat64(0u64);
	x4 = [Z; 8];
	x3 = x1;
	x4 = x2;
	let t0 = add64(x3, splat64(24u64));
	let t1 = add64(x0, t0);
	x5 = lda_u32(t1, live);
	x6 = sx64(x5);
	x7 = add64(x3, splat64(24u64));
	x8 = and_r(x7, splat64(18446744073709551608u64));
	x9 = mul64(x6, splat64(8u64));
	x10 = add64(x8, x9);
	x11 = cat_w(lo(x4), [Z; 8]);
	x12 = mul64(x11, splat64(776u64));
	x13 = add64(x10, x12);
	res = x13;
	return res;
}

/// `phase_sketch`.
#[inline(never)]
pub(super) unsafe fn ie4df052e24c40353(l: &Launch, lid0: u32, x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16], x2: [uint32x4_t; 16], x3: [uint32x4_t; 8], x4: u32, x5: u32, arg8: *const u8, arg8_x7: *const u8, arg5: *const u8) {
	let mut x17: u32 = 0;
	let mut x19: u32 = 0;
	let mut x22: u32 = 0;
	let [mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x18, mut x20, mut x21] = [[Z; 8]; 9];
	let [mut x9, mut x10] = [[Z; 16]; 2];
	let mut live = splat(u32::MAX);
	let t0 = add64(x2, splat64(((((383u32) & (!(63u32)))) as u64)));
	let t1 = splat(84352u32);
	let t2 = mul_r(x3, t1);
	let t3: [uint32x4_t; 8] = lo(t2);
	x9 = add64(t0, cat_w(t3, [Z; 8]));
	let t4 = addrs_w(x9, splat(u32::MAX));
	let t5 = splat64(0u64);
	x10 = t5;
	let t6 = addrs_w(x10, splat(u32::MAX));
	let t7 = splat(4294967295u32);
	x11 = t7;
	let t8 = [Z; 8];
	x12 = t8;
	let t9 = iota(x0i);
	let t10 = ld_u32((x0b).wrapping_add((32u64) as usize) as *const u8, t9, 40);
	let t11 = cne_r(t10, t7);
	if any(&t11) {
		let t12 = ld_u64(x0b as *const u8, t9, 40);
		let t13 = ld_u32((x0b).wrapping_add((32u64) as usize) as *const u8, t9, 40);
		x10 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t12, t13);
		let t14 = addrs_w(x10, splat(u32::MAX));
		let t15 = add64(x10, splat64(336u64));
		let t16: [usize; 32] = core::array::from_fn(|j| t14[j].wrapping_add((336u64) as u64 as usize));
		let t17 = ldj_u64(|j| (t16[j] as *const u8) as *const u8);
		x13 = lo(t17);
		let t18 = splat(216u32);
		let t19 = add_r(x13, t18);
		x14 = i1983d2922802057f(l, lid0, splat(u32::MAX), x10, t19, 1u32);
		let t20 = add_r(x13, t18);
		let t21 = i0b4d1a0b8240c5f7(l, lid0, splat(u32::MAX), x10, t20);
		let t22 = splat(8u32);
		let t23 = mul_r(t22, x3);
		let t24 = cgt_r(t21, t23);
		let mut t25: [uint32x4_t; 8] = t24;
		if any(&t24) {
			let t26 = mul_r(t22, x3);
			let t27 = add_r(x14, t26);
			let t28 = i0b4d1a0b8240c5f7(l, lid0, t24, x10, t27);
			let t29 = cgt_r(t28, t8);
			t25 = bsl_r(t24, t29, t25);
		}
		if any(&t25) {
			let t30 = mul_r(t22, x3);
			let t31 = add_r(x14, t30);
			x11 = i1983d2922802057f(l, lid0, splat(u32::MAX), x10, t31, 1u32);
			let t32 = mul_r(t22, x3);
			let t33 = add_r(x14, t32);
			let t34 = i0b4d1a0b8240c5f7(l, lid0, splat(u32::MAX), x10, t33);
			x12 = add_r(x11, t34);
		}
	}
	let t35 = cne_r(x11, t7);
	if any(&t35) {
		ib0292892afb2e7a1(l, lid0, x9, x10, x11, x12, x4, x5);
	}
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	x15 = i21aa605487e56a14(l, lid0, splat(u32::MAX), x1);
	x16 = id9cd7abb8bfde04c(l, lid0, splat(u32::MAX), x1);
	if (((x4) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 31))) {
	} else if false {
		i0ae8706c63335b20(l, lid0, splat(u32::MAX), x9);
		let t36 = cne_r(x11, t7);
		let mut t37: [uint32x4_t; 8] = t36;
		if any(&t36) {
			let t38 = i29458a7eb7d2f591(l, lid0, t36, x9, x10, x11, x12);
			let t39 = mvn_r(t38);
			t37 = bsl_r(t36, t39, t37);
		}
		if any(&t37) {
			i0ae8706c63335b20(l, lid0, splat(u32::MAX), x9);
		}
		x17 = 0u32;
		x18 = iee18d63e4ba89977(l, lid0, splat(u32::MAX), x1, x15);
		loop {
			// Rounds of one condition: every lane goes on.
			let t40 = splat(x17);
			let t41 = clt_r(t40, x18);
			if !(any(&t41)) { break; }
			let t42 = splat(x17);
			let t43 = i6b54f6785999debc(l, lid0, splat(u32::MAX), x1, x15, t42, x3);
			i243947473c052255(l, lid0, splat(u32::MAX), x9, t43, 1u64);
			let t44 = x17;
			x17 = (x17).wrapping_add(1u32);
		}
		x19 = 0u32;
		x20 = iee18d63e4ba89977(l, lid0, splat(u32::MAX), x1, x16);
		loop {
			// Rounds of one condition: every lane goes on.
			let t45 = splat(x19);
			let t46 = clt_r(t45, x20);
			if !(any(&t46)) { break; }
			let t47 = ld_u64(x0b as *const u8, t9, 40);
			let t48 = ld_u32((x0b).wrapping_add((32u64) as usize) as *const u8, t9, 40);
			let t49 = splat(x19);
			let t50 = splat(1u32);
			let t51 = i6b54f6785999debc(l, lid0, splat(u32::MAX), x1, x16, t49, t50);
			let t52: [uint32x4_t; 8] = lo(t51);
			let t53 = i6bbbc0db070e134c(l, lid0, splat(u32::MAX), t47, t48, t52, x3);
			i7554c79c63aa5c56(l, lid0, splat(u32::MAX), x9, t53, 1u64);
			let t54 = x19;
			x19 = (x19).wrapping_add(1u32);
		}
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t55 = iota(x4);
		let t56 = ceq_r(t55, t8);
		let t57 = and_r(live, t56);
		if any(&t57) {
			i0ae8706c63335b20(l, lid0, t57, x9);
			let t58 = cne_r(x11, t7);
			let t59 = and_r(t57, t58);
			let mut t60: [uint32x4_t; 8] = t58;
			if any(&t59) {
				let t61 = i29458a7eb7d2f591(l, lid0, t59, x9, x10, x11, x12);
				let t62 = mvn_r(t61);
				t60 = bsl_r(t59, t62, t60);
			}
			let t63 = and_r(t60, t57);
			if any(&t63) {
				i0ae8706c63335b20(l, lid0, t57, x9);
			}
			x17 = 0u32;
			x18 = iee18d63e4ba89977(l, lid0, t57, x1, x15);
			loop {
				// Rounds of one condition: every lane goes on.
				let t64 = splat(x17);
				let t65 = clt_r(t64, x18);
				let t66 = and_r(t65, t57);
				if !(any(&t66)) { break; }
				let t67 = splat(x17);
				let t68 = i6b54f6785999debc(l, lid0, t57, x1, x15, t67, x3);
				i243947473c052255(l, lid0, t57, x9, t68, 1u64);
				let t69 = x17;
				x17 = (x17).wrapping_add(1u32);
			}
			x19 = 0u32;
			x20 = iee18d63e4ba89977(l, lid0, t57, x1, x16);
			loop {
				// Rounds of one condition: every lane goes on.
				let t70 = splat(x19);
				let t71 = clt_r(t70, x20);
				let t72 = and_r(t71, t57);
				if !(any(&t72)) { break; }
				let t73 = ix_on(t57, t9);
				let t74 = ld_u64(x0b as *const u8, t73, 40);
				let t75 = ix_on(t57, t9);
				let t76 = ld_u32((x0b).wrapping_add((32u64) as usize) as *const u8, t75, 40);
				let t77 = splat(x19);
				let t78 = splat(1u32);
				let t79 = i6b54f6785999debc(l, lid0, t57, x1, x16, t77, t78);
				let t80: [uint32x4_t; 8] = lo(t79);
				let t81 = i6bbbc0db070e134c(l, lid0, t57, t74, t76, t80, x3);
				i7554c79c63aa5c56(l, lid0, t57, x9, t81, 1u64);
				let t82 = x19;
				x19 = (x19).wrapping_add(1u32);
			}
		}
	}
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	x21 = ib1f71a583e358ad0(l, lid0, x9, t5, 0u32, x4, x5, arg8);
	if (((x4) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 31))) {
	} else if false {
		let t83 = splat(8u32);
		let t84 = i0c719edf2f668735(l, lid0, splat(u32::MAX), arg5, 1u32, x21, t83);
		(arg8_x7.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<3>(t84[7]));
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t85 = iota(x4);
		let t86 = ceq_r(t85, t8);
		let t87 = and_r(live, t86);
		{
			let t88 = splat(8u32);
			let t89 = i0c719edf2f668735(l, lid0, t87, arg5, 1u32, x21, t88);
			let t90 = bits(&t87);
			if t90 != 0 {
			    let j = 31 - t90.leading_zeros() as usize;
			    (arg8_x7.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t89)[j]);
			}
		}
	}
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	x22 = (arg8_x7.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	if ((x22) == (4294967295u32)) {
		return;
	}
	let t91 = ib1f71a583e358ad0(l, lid0, x9, x1, x22, x4, x5, arg8);
	if (((x4) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 31))) {
	} else if false {
		let t92 = splat(216u32);
		let t93 = add_r(x15, t92);
		let t94 = i1983d2922802057f(l, lid0, splat(u32::MAX), x1, t93, 1u32);
		let t95 = splat(8u32);
		let t96 = mul_r(t95, x3);
		let t97 = add_r(t94, t96);
		let t98 = splat(x22);
		i4dd4f7cf869276c5(l, lid0, splat(u32::MAX), x1, t97, t98, x21, 1u32);
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t99 = iota(x4);
		let t100 = ceq_r(t99, t8);
		let t101 = and_r(live, t100);
		{
			let t102 = splat(216u32);
			let t103 = add_r(x15, t102);
			let t104 = i1983d2922802057f(l, lid0, t101, x1, t103, 1u32);
			let t105 = splat(8u32);
			let t106 = mul_r(t105, x3);
			let t107 = add_r(t104, t106);
			let t108 = splat(x22);
			i4dd4f7cf869276c5(l, lid0, t101, x1, t107, t108, x21, 1u32);
		}
	}
}

/// `merge_ranks_items_n`.
#[inline(never)]
pub(super) unsafe fn ie51e5d2a246e75f2(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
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
		let t18 = ix_on(t16, t6);
		let t19 = ld_u64((t9.as_ptr() as *const u8) as *const u8, t18, 64);
		let t20 = add64(t19, splat64(20u64));
		let t21 = lda_u32(t20, t16);
		let t22 = i8f5c2dc3a8947b95(l, lid0, t16, (t9.as_ptr() as *const u8), 0u32);
		let t23 = i2c2ad28c3ac66fa3(l, lid0, t16, t21, t22);
		let t24 = ia870210322eed996(l, lid0, t16, (t2.as_ptr() as *const u8), 0u32);
		let t25 = ix_on(t16, t6);
		let t26 = ld_u32((t24.as_ptr() as *const u8) as *const u8, t25, 184);
		let t27 = i700a268a2eaa4296(l, lid0, t16, (t9.as_ptr() as *const u8), 0u32);
		let t28 = mul_r(t26, t27);
		let t29: [uint32x4_t; 8];
		let t30 = bits(&t16);
		if t30.count_ones() <= 2 {
			let t31 = words8(t23);
			let t32 = words8(t28);
			let mut t33 = [0u32; 32];
			let mut t34 = t30;
			while t34 != 0 {
				let j = t34.trailing_zeros() as usize;
				t34 &= t34 - 1;
				let t35 = splat(t31[j]);
				let t36 = splat(t32[j]);
				let t37 = i2c2ad28c3ac66fa3(l, lid0, splat(u32::MAX), t35, t36);
				t33[j] = vgetq_lane_u32::<0>(t37[0]);
			}
			t29 = regs8(t33);
		} else {
			t29 = i2c2ad28c3ac66fa3(l, lid0, t16, t23, t28);
		}
		t14 = bsl_r(t16, t29, t14);
	}
	res = t14;
	return res;
}

/// `merge_sketch_items_n`.
#[inline(never)]
pub(super) unsafe fn ie55fd5b52ca2c343(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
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
		let t18: [uint32x4_t; 8];
		let t19 = bits(&t16);
		if t19.count_ones() <= 2 {
			let mut t20 = [0u32; 32];
			let mut t21 = t19;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22: *const u8 = ((t2.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(40));
				let t23 = i1b542b302d69b857(l, lid0, splat(u32::MAX), t22);
				t20[j] = t23;
			}
			t18 = regs8(t20);
		} else {
			t18 = i9225d9aea2f3d601(l, lid0, t16, (t2.as_ptr() as *const u8), 0u32);
		}
		t14 = bsl_r(t16, t18, t14);
	}
	res = t14;
	return res;
}

/// `src_place`.
#[inline(never)]
pub(super) unsafe fn ie57feb7e2502b65e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8], x4: [uint32x4_t; 8], x5: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15] = [[Z; 8]; 10];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat(16u32);
	x6 = mul_r(x4, t0);
	let mut t1x = [0u32; 32];
	let mut t1y = [0u32; 32];
	for r in 0..8 { vst1q_u32(t1x.as_mut_ptr().add(4 * r), x5[r]); vst1q_u32(t1y.as_mut_ptr().add(4 * r), x6[r]); }
	for j in 0..32 { t1x[j] = (t1x[j] as u32).checked_div(t1y[j] as u32).unwrap_or(0) as u32; }
	let t2: [uint32x4_t; 8] = [vld1q_u32(t1x.as_ptr().add(0)), vld1q_u32(t1x.as_ptr().add(4)), vld1q_u32(t1x.as_ptr().add(8)), vld1q_u32(t1x.as_ptr().add(12)), vld1q_u32(t1x.as_ptr().add(16)), vld1q_u32(t1x.as_ptr().add(20)), vld1q_u32(t1x.as_ptr().add(24)), vld1q_u32(t1x.as_ptr().add(28))];
	x7 = mul_r(t2, x6);
	let mut t3x = [0u32; 32];
	let mut t3y = [0u32; 32];
	for r in 0..8 { vst1q_u32(t3x.as_mut_ptr().add(4 * r), x5[r]); vst1q_u32(t3y.as_mut_ptr().add(4 * r), x4[r]); }
	for j in 0..32 { t3x[j] = (t3x[j] as u32).checked_div(t3y[j] as u32).unwrap_or(0) as u32; }
	let t4: [uint32x4_t; 8] = [vld1q_u32(t3x.as_ptr().add(0)), vld1q_u32(t3x.as_ptr().add(4)), vld1q_u32(t3x.as_ptr().add(8)), vld1q_u32(t3x.as_ptr().add(12)), vld1q_u32(t3x.as_ptr().add(16)), vld1q_u32(t3x.as_ptr().add(20)), vld1q_u32(t3x.as_ptr().add(24)), vld1q_u32(t3x.as_ptr().add(28))];
	x8 = mul_r(t4, x4);
	let t5 = splat(4u32);
	let t6 = mul_r(t5, x5);
	let t7 = add_r(x2, t6);
	let t8: [uint32x4_t; 8] = lo(t7);
	let t9 = add64(x1, cat_w(t8, [Z; 8]));
	x9 = lda_u32(t9, live);
	let t10 = sub_r(x5, x8);
	x10 = add_r(x7, t10);
	let t11 = sub_r(x3, x7);
	let t12 = clt_r(t11, x6);
	let mut t13 = [Z; 8];
	let t14 = and_r(live, t12);
	let t15 = bic_r(live, t12);
	{
		t13 = bsl_r(t14, x3, t13);
	}
	{
		let t16 = add_r(x7, x6);
		t13 = bsl_r(t15, t16, t13);
	}
	x11 = t13;
	x12 = x7;
	let mut t17 = live;
	loop {
		// Lanes part: each its own rounds.
		let t18 = clt_r(x12, x11);
		t17 = and_r(t17, t18);
		if !(any(&t17)) { break; }
		let mut t19 = [Z; 8];
		let t20 = ceq_r(x12, x8);
		let t21 = and_r(t17, t20);
		if any(&t21) {
			t19 = orr_r(t19, t21);
		}
		let t22: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t17[r], live[r]), t19[r]));
		if any(&t22) {
			x13 = x12;
			let t23 = sub_r(x11, x12);
			let t24 = clt_r(t23, x4);
			let mut t25 = [Z; 8];
			let t26 = and_r(t22, t24);
			let t27 = bic_r(t22, t24);
			{
				t25 = bsl_r(t26, x11, t25);
			}
			{
				let t28 = add_r(x12, x4);
				t25 = bsl_r(t27, t28, t25);
			}
			x14 = t25;
			let mut t29 = t22;
			loop {
				// Lanes part: each its own rounds.
				let t30 = clt_r(x13, x14);
				t29 = and_r(t29, t30);
				if !(any(&t29)) { break; }
				let t31 = add_r(x13, x14);
				x15 = core::array::from_fn(|r| vshlq_u32(t31[r], vdupq_n_s32(-1)));
				let t32 = mul_r(t5, x15);
				let t33 = add_r(x2, t32);
				let t34: [uint32x4_t; 8] = lo(t33);
				let t35 = add64(x1, cat_w(t34, [Z; 8]));
				let t36 = lda_u32(t35, t29);
				let t37 = iff18169324cde1be(l, lid0, t29, x0b, x0i, t36, x9);
				let t38 = and_r(t29, t37);
				{
					let t39 = splat(1u32);
					let t40 = add_r(x15, t39);
					x13 = bsl_r(t38, t40, x13);
				}
				let t41 = bic_r(t29, t37);
				{
					x14 = bsl_r(t41, x15, x14);
				}
			}
			let t42 = sub_r(x13, x12);
			let t43 = add_r(x10, t42);
			x10 = bsl_r(t22, t43, x10);
		}
		let t44 = and_r(t17, live);
		let t45 = add_r(x12, x4);
		x12 = bsl_r(t44, t45, x12);
	}
	if any(&live) {
		res = bsl_r(live, x10, res);
		live = bic_r(live, live);
	}
	res
}

/// `docs_of_docs_of_items_inner`.
#[inline(never)]
pub(super) unsafe fn ie5f5376f6749334c(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
						let t13 = i2b9d5f1deefa73b9(l, lid0, splat(u32::MAX), arg0, t9, t10, x3, t11, t12);
						t7[j] = t13;
					}
					t5 = regs8(t7);
				} else {
					let t14: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t15: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t16: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t17: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t18 = i2b9d5f1deefa73b9(l, lid0, x10, arg0, t14, t15, x3, t16, t17);
					t5 = splat(t18);
				}
				t3 = bsl_r(x10, t5, t3);
			}
			{
				let t19 = [Z; 8];
				t3 = bsl_r(t4, t19, t3);
			}
			ib0c3144fc9ed2ef8(l, lid0, splat(u32::MAX), x8, x3, t3);
			let t20 = x7;
			x7 = (x7).wrapping_add(1u32);
		}
		icbae370a857e0639(l, lid0, splat(u32::MAX), arg5, x3);
	} else if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t21 = iota(gid0);
		let t22 = [Z; 8];
		let t23 = cne_r(t21, t22);
		let t24 = and_r(live, t23);
		{
			live = bic_r(live, t24);
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t25 = splat(if (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t26 = splat64(((x9) as usize as u64));
					let t27 = i1a84ecdfbff114bd(l, lid0, live, t26);
					t25 = mvn_r(t27);
				}
				x10 = t25;
				let t28 = and_r(x10, live);
				if any(&t28) {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let mut t29 = [Z; 8];
				let t30 = and_r(live, x10);
				let t31 = bic_r(live, x10);
				if any(&t30) {
					let t32: [uint32x4_t; 8];
					let t33 = bits(&t30);
					if t33.count_ones() <= 2 {
						let mut t34 = [0u32; 32];
						let mut t35 = t33;
						while t35 != 0 {
							let j = t35.trailing_zeros() as usize;
							t35 &= t35 - 1;
							let t36: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
							let t37: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
							let t38: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t39: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t40 = i2b9d5f1deefa73b9(l, lid0, splat(u32::MAX), arg0, t36, t37, x3, t38, t39);
							t34[j] = t40;
						}
						t32 = regs8(t34);
					} else {
						let t41: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
						let t42: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
						let t43: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t44: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t45 = i2b9d5f1deefa73b9(l, lid0, t30, arg0, t41, t42, x3, t43, t44);
						t32 = splat(t45);
					}
					t29 = bsl_r(t30, t32, t29);
				}
				{
					t29 = bsl_r(t31, t22, t29);
				}
				ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t29);
				let t46 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			icbae370a857e0639(l, lid0, live, arg5, x3);
		}
	}
}

/// `chunk_rows`.
#[inline(always)]
pub(super) unsafe fn ie60d4b65558cb02c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	let t0: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vdupq_n_s32(-2)));
	let t1 = add_r(x1, t0);
	let t2 = splat(2u32);
	let t3 = sub_r(t1, t2);
	let t4: [uint32x4_t; 8] = lo(t3);
	res = shlv64(splat64(1u64), t4);
	return res;
}

/// `rows_init`.
#[inline(never)]
pub(super) unsafe fn ie67d6ae9156e5323(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: &mut [uint32x4_t; 8], x4: [uint32x4_t; 8], x5: u32) {
	let mut x6: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x6 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		let t0 = splat(x6);
		let t1 = clt_r(t0, x4);
		let t2 = and_r(t1, live);
		if !(any(&t2)) { break; }
		let t3 = ((((x6) as u64)).wrapping_mul(4u64)) as usize / 4;
		let t4 = splat(255u32);
		let t5 = and_r((*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[t3], t4);
		let t6 = splat((x6).wrapping_mul(776u32));
		let t7 = add_r(x2, t6);
		let t8 = [Z; 8];
		let t9 = add_r(t7, t8);
		let t10: [uint32x4_t; 8] = lo(t9);
		let t11 = add64(x0, cat_w(t10, [Z; 8]));
		sta_u32(t11, live, t5);
		let t12 = ((((x6) as u64)).wrapping_mul(4u64)) as usize / 4;
		let t13 = splat(65540u32);
		let t14 = ceq_r((*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[t12], t13);
		let mut t15 = [Z; 8];
		let t16 = and_r(live, t14);
		let t17 = bic_r(live, t14);
		{
			let t18 = splat(((-2147483648i32) as u32));
			t15 = bsl_r(t16, t18, t15);
		}
		{
			let t19 = splat(((0i32) as u32));
			t15 = bsl_r(t17, t19, t15);
		}
		let t20 = splat((x6).wrapping_mul(776u32));
		let t21 = add_r(x2, t20);
		let t22 = splat(4u32);
		let t23 = add_r(t21, t22);
		let t24: [uint32x4_t; 8] = lo(t23);
		let t25 = add64(x0, cat_w(t24, [Z; 8]));
		sta_u32(t25, live, t15);
		let t26 = x6;
		x6 = (x6).wrapping_add(1u32);
	}
	let t27 = splat(8u32);
	let t28 = add_r(x1, t27);
	let t29: [uint32x4_t; 8] = lo(t28);
	let t30 = add64(x0, cat_w(t29, [Z; 8]));
	let t31 = splat(x5);
	sta_u32(t30, live, t31);
	let t32 = splat(20u32);
	let t33 = add_r(x1, t32);
	let t34: [uint32x4_t; 8] = lo(t33);
	let t35 = add64(x0, cat_w(t34, [Z; 8]));
	sta_u32(t35, live, x4);
	let t36 = splat(24u32);
	let t37 = add_r(x1, t36);
	i4dd4f7cf869276c5(l, lid0, live, x0, t37, x2, x4, 8u32);
}

/// `ukl_reduce64`.
#[inline(never)]
pub(super) unsafe fn ie71897ca453534d2(l: &Launch, lid0: u32, x0: u32, x1: [uint32x4_t; 16], x2: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	let mut x3 = [Z; 8];
	let mut live = splat(u32::MAX);
	let mut res = [Z; 16];
	if ((x0) == (0u32)) {
		res = add64(x1, x2);
		return res;
	}
	x3 = lt64s(x1, x2);
	let t0: [uint32x4_t; 16];
	if ((x0) == (1u32)) {
		let mut t1 = [Z; 16];
		let t2 = mvn_r(x3);
		{
			t1 = bsl_w(x3, x1, t1);
		}
		{
			t1 = bsl_w(t2, x2, t1);
		}
		t0 = t1;
	} else {
		let mut t3 = [Z; 16];
		let t4 = mvn_r(x3);
		{
			t3 = bsl_w(x3, x2, t3);
		}
		{
			t3 = bsl_w(t4, x1, t3);
		}
		t0 = t3;
	}
	res = t0;
	return res;
}

/// `ukl_sg_shuffle_xor`.
#[inline(always)]
pub(super) unsafe fn ie7650871d2ec2a10(l: &Launch, lid0: u32, x0: [uint32x4_t; 8], x1: u32) -> [uint32x4_t; 8] {
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
	let t0 = words8(x0);
	let t1 = splat(((x1) & (31u32)));
	let t2 = words8(t1);
	let mut t3 = [0u32; 32];
	for j in 0..32 { let v: u32 = match Some((j ^ t2[j] as usize) & 31) { Some(s) if (4294967295u32 >> s) & 1 != 0 => t0[s], Some(_) if !false => 0, _ => 0 }; t3[j] = v; }
	res = regs8(t3);
	return res;
}

/// `docs_module`.
#[inline(never)]
pub(super) unsafe fn ie796b11575408d11(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = mul_r(t0, x1);
	let t2 = [Z; 8];
	let t3 = add_r(t1, t2);
	let t4 = mul_r(t0, t3);
	let t5 = splat(352u32);
	let t6 = add_r(t5, t4);
	let t7: [uint32x4_t; 8] = lo(t6);
	let t8 = add64(x0, cat_w(t7, [Z; 8]));
	res = lda_u64(t8, live);
	return res;
}

/// `same_cols`.
#[inline(never)]
pub(super) unsafe fn ie7a815c3d5ba00b4(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: u32, x2: [uint32x4_t; 8], x3: [uint32x4_t; 16], x4: [uint32x4_t; 8], x5: u32) -> [uint32x4_t; 8] {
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
		let t5 = ib4f1bfca9c455cc6(l, lid0, t0, t2, t3, x2, t4);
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

/// `src_of`.
#[inline(never)]
pub(super) unsafe fn ie7cf7afd1c6d7b43(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: [uint32x4_t; 16], x2: [uint32x4_t; 16], x3: bool) -> [[u8; 40]; 32] {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x4_0: *const u8 = core::ptr::null();
	let [mut x6, mut x5_0, mut x5_4, mut x5_8, mut x4_24, mut x4_28, mut x4_32, mut x4_36] = [[Z; 8]; 8];
	let [mut x4_8, mut x4_16] = [[Z; 16]; 2];
	let mut live = k;
	let mut res: [[u8; 40]; 32] = [[0u8; 40]; 32];
	if !any(&live) { return res; }
	x4_0 = arg0;
	if x3 {
		let t0 = add64(x1, splat64((0u64).wrapping_mul(4u64)));
		let t1 = lda_u32(t0, live);
		let t2 = splat64(((arg0) as usize as u64));
		x4_8 = if7427150a26a82ee(l, lid0, live, t2, t1);
		let t3 = addrs_w(x4_8, live);
		let t4 = add64(x4_8, splat64(344u64));
		let t5: [usize; 32] = core::array::from_fn(|j| t3[j].wrapping_add((344u64) as u64 as usize));
		x4_16 = t4;
		let t6 = addrs_w(x4_16, live);
		x4_32 = lda_u32(x2, live);
		x4_36 = i2a3b7ca4d8c93477(l, lid0, live, x4_8);
		x4_24 = splat(4294967295u32);
		x4_28 = [Z; 8];
		let mut t7 = [[0u8; 40]; 32];
		let t8 = words16(x4_8);
		let t9 = words16(x4_16);
		let t10 = words8(x4_24);
		let t11 = words8(x4_28);
		let t12 = words8(x4_32);
		let t13 = words8(x4_36);
		for j in 0..32 { (t7[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x4_0); (t7[j].as_mut_ptr().add(8) as *mut *const u8).write_unaligned((((t8[32 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8)); (t7[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned((((t9[32 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8)); (t7[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t10[j]); (t7[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t11[j]); (t7[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t12[j]); (t7[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t13[j]); }
		for j in 0..32 { { res[j] = (((t7.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(40)) as *const [u8; 40]).read_unaligned(); } }
		return res;
	}
	x5_0 = lda_u32(x2, live);
	let t14 = add64(x2, splat64(4u64));
	x5_4 = lda_u32(t14, live);
	let t15 = add64(x2, splat64(8u64));
	x5_8 = lda_u32(t15, live);
	x4_8 = splat64(0u64);
	let t16 = addrs_w(x4_8, live);
	x4_24 = x5_0;
	x4_28 = x5_4;
	x4_32 = x5_8;
	let t17 = splat64(((arg0) as usize as u64));
	let t18 = if7427150a26a82ee(l, lid0, live, t17, x5_0);
	x4_16 = add64(t18, splat64(424u64));
	let t19 = addrs_w(x4_16, live);
	x4_36 = [Z; 8];
	x6 = x5_0;
	x7 = 0u32;
	let mut t20 = live;
	loop {
		// Lanes part: each its own rounds.
		let t21 = splat(x7);
		let t22 = clt_r(t21, x5_4);
		t20 = and_r(t20, t22);
		if !(any(&t20)) { break; }
		let t23 = splat64(((arg0) as usize as u64));
		let t24 = i6521578ba54439a8(l, lid0, t20, t23, x6);
		let t25 = iota(0u32);
		let t26 = ix_on(t20, t25);
		let t27 = ld_u32(((t24.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t26, 64);
		let t28 = ix_on(t20, t25);
		let t29 = ld_u32(((t24.as_ptr() as *const u8)).wrapping_add((32u64) as usize) as *const u8, t28, 64);
		let t30 = sub_r(t27, t29);
		let t31 = ieade5784f75a55bf(l, lid0, t20, (t24.as_ptr() as *const u8), 0u32);
		let t32 = add_r(t30, t31);
		let t33 = add_r(x4_36, t32);
		x4_36 = bsl_r(t20, t33, x4_36);
		let t34 = ix_on(t20, t25);
		x6 = ld_u32(((t24.as_ptr() as *const u8)).wrapping_add((40u64) as usize) as *const u8, t34, 64);
		let t35 = and_r(t20, live);
		let t36 = x7;
		x7 = (x7).wrapping_add(1u32);
	}
	let mut t37 = [[0u8; 40]; 32];
	let t38 = words16(x4_8);
	let t39 = words16(x4_16);
	let t40 = words8(x4_24);
	let t41 = words8(x4_28);
	let t42 = words8(x4_32);
	let t43 = words8(x4_36);
	for j in 0..32 { (t37[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x4_0); (t37[j].as_mut_ptr().add(8) as *mut *const u8).write_unaligned((((t38[32 + j] as u64) << 32 | t38[j] as u64) as usize as *const u8)); (t37[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned((((t39[32 + j] as u64) << 32 | t39[j] as u64) as usize as *const u8)); (t37[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t40[j]); (t37[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t41[j]); (t37[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t42[j]); (t37[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t43[j]); }
	for j in 0..32 { { res[j] = (((t37.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(40)) as *const [u8; 40]).read_unaligned(); } }
	return res;
}

/// `clif_f16_number`.
#[inline(never)]
pub(super) unsafe fn ie7d053419dd29c7e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x3, mut x4, mut x5] = [[Z; 8]; 3];
	let mut live = k;
	let mut res = [Z; 8];
	let t0: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x2[r], vnegq_s32(vdupq_n_s32(((10u32) & 31) as i32))));
	let t1 = ifcd263dbd07d4c81(l, lid0, live, x0, x1, 0u32, t0);
	let t2 = splat(1023u32);
	let t3 = and_r(x2, t2);
	let t4 = i885df60e8180445f(l, lid0, live, x0, x1, t1, t3, 1u32);
	x3 = lo(t4);
	x4 = i93ea146c657b2597(l, lid0, live, x0, x1, 76u32);
	let t5 = clt_r(x3, x4);
	let t6 = and_r(live, t5);
	{
		res = bsl_r(t6, x3, res);
		live = bic_r(live, t6);
	}
	if any(&live) {
		let t7 = i513f896305560747(l, lid0, live, x0, x1, 0u32, x2);
		x5 = lo(t7);
		let t8 = sub_r(x3, x4);
		let t9 = i93ea146c657b2597(l, lid0, live, x0, x1, 80u32);
		let t10 = mul_r(t8, t9);
		let t11 = add_r(x4, t10);
		let t12 = add_r(t11, x5);
		res = bsl_r(live, t12, res);
		live = bic_r(live, live);
	}
	res
}

/// `clif_f16_start_stated`.
#[inline(never)]
pub(super) unsafe fn ie7d4cedbfdaccd81(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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
		let t8 = and_r(t7, live);
		if any(&t8) {
			let t9: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x5[r], vnegq_s32(vdupq_n_s32(((10u32) & 31) as i32))));
			let t10 = ifcd263dbd07d4c81(l, lid0, live, x0, x1, 2u32, t9);
			let t11 = splat(1023u32);
			let t12 = and_r(x5, t11);
			x7 = i885df60e8180445f(l, lid0, live, x0, x1, t10, t12, 8u32);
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
			let t24 = and_r(live, t23);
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

/// `consolidate_rowsout_items_inner`.
#[inline(never)]
pub(super) unsafe fn ie817c6a41bf2c12e(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
						let t13 = i09a2fe77b7c05af4(l, lid0, splat(u32::MAX), arg0, t9, t10, x3, t11, t12);
						t7[j] = vgetq_lane_u32::<0>(t13[0]);
					}
					t5 = regs8(t7);
				} else {
					let t14: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t15: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t16: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t17: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					t5 = i09a2fe77b7c05af4(l, lid0, x10, arg0, t14, t15, x3, t16, t17);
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
							let t39 = i09a2fe77b7c05af4(l, lid0, splat(u32::MAX), arg0, t35, t36, x3, t37, t38);
							t33[j] = vgetq_lane_u32::<0>(t39[0]);
						}
						t31 = regs8(t33);
					} else {
						let t40: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
						let t41: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
						let t42: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t43: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						t31 = i09a2fe77b7c05af4(l, lid0, t29, arg0, t40, t41, x3, t42, t43);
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

/// `clif_f16_end`.
#[inline(never)]
pub(super) unsafe fn ie953d231643409a4(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = ieeaa495cb2751c60(l, lid0, live, x0, x1, x2);
	let t0 = i7e279af59b2055ab(l, lid0, live, x0, x1, x2);
	let t1 = iea075fc73dd7856a(l, lid0, live, t0, x3);
	let t2 = add64(x1, splat64(((((92u32).checked_div(4u32).unwrap_or(0)) as u64)).wrapping_mul(4u64)));
	let t3 = lda_u32(t2, live);
	res = ic66877c3eb8a5d9c(l, lid0, live, t1, t3);
	return res;
}

/// `src_item`.
#[inline(never)]
pub(super) unsafe fn ie9f323edd34dc90e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, mut x1: [uint32x4_t; 8], x2: &mut [uint32x4_t; 8], x3: &mut [uint32x4_t; 8]) -> [[u8; 64]; 32] {
	let mut x5: u32 = 0;
	let [mut x6, mut x7, mut x4_0, mut x4_4, mut x4_8, mut x4_12, mut x4_24, mut x4_28, mut x4_32, mut x4_36, mut x4_40, mut x4_44, mut x4_48, mut x4_52, mut x4_56, mut x4_60] = [[Z; 8]; 16];
	let mut x4_16 = [Z; 16];
	let mut live = k;
	let mut res: [[u8; 64]; 32] = [[0u8; 64]; 32];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 40);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32((x0b).wrapping_add((24u64) as usize) as *const u8, t3, 40);
	let t5 = i6521578ba54439a8(l, lid0, live, t2, t4);
	let t6 = iota(0u32);
	let t7 = ix_on(live, t6);
	x4_0 = ld_u32((t5.as_ptr() as *const u8) as *const u8, t7, 64);
	let t8 = ix_on(live, t6);
	x4_4 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(4) as *const u8, t8, 64);
	let t9 = ix_on(live, t6);
	x4_8 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(8) as *const u8, t9, 64);
	let t10 = ix_on(live, t6);
	x4_12 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(12) as *const u8, t10, 64);
	let t11 = ix_on(live, t6);
	x4_16 = ld_u64((t5.as_ptr() as *const u8).wrapping_add(16) as *const u8, t11, 64);
	let t12 = addrs_w(x4_16, live);
	let t13 = ix_on(live, t6);
	x4_24 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(24) as *const u8, t13, 64);
	let t14 = ix_on(live, t6);
	x4_28 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(28) as *const u8, t14, 64);
	let t15 = ix_on(live, t6);
	x4_32 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(32) as *const u8, t15, 64);
	let t16 = ix_on(live, t6);
	x4_36 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(36) as *const u8, t16, 64);
	let t17 = ix_on(live, t6);
	x4_40 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(40) as *const u8, t17, 64);
	let t18 = ix_on(live, t6);
	x4_44 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(44) as *const u8, t18, 64);
	let t19 = ix_on(live, t6);
	x4_48 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(48) as *const u8, t19, 64);
	let t20 = ix_on(live, t6);
	x4_52 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(52) as *const u8, t20, 64);
	let t21 = ix_on(live, t6);
	x4_56 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(56) as *const u8, t21, 64);
	let t22 = ix_on(live, t6);
	x4_60 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(60) as *const u8, t22, 64);
	x5 = 0u32;
	let mut t23 = live;
	loop {
		// Lanes part: each its own rounds.
		let t24 = splat(if true { u32::MAX } else { 0 });
		t23 = and_r(t23, t24);
		if !(any(&t23)) { break; }
		x6 = sub_r(x4_36, x4_32);
		let mut t25 = [[0u8; 64]; 32];
		let t26 = words8(x4_0);
		let t27 = words8(x4_4);
		let t28 = words8(x4_8);
		let t29 = words8(x4_12);
		let t30 = words16(x4_16);
		let t31 = words8(x4_24);
		let t32 = words8(x4_28);
		let t33 = words8(x4_32);
		let t34 = words8(x4_36);
		let t35 = words8(x4_40);
		let t36 = words8(x4_44);
		let t37 = words8(x4_48);
		let t38 = words8(x4_52);
		let t39 = words8(x4_56);
		let t40 = words8(x4_60);
		for j in 0..32 { (t25[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t26[j]); (t25[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t27[j]); (t25[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t28[j]); (t25[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t29[j]); (t25[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned((((t30[32 + j] as u64) << 32 | t30[j] as u64) as usize as *const u8)); (t25[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t31[j]); (t25[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t32[j]); (t25[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t33[j]); (t25[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t34[j]); (t25[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t35[j]); (t25[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t36[j]); (t25[j].as_mut_ptr().add(48) as *mut u32).write_unaligned(t37[j]); (t25[j].as_mut_ptr().add(52) as *mut u32).write_unaligned(t38[j]); (t25[j].as_mut_ptr().add(56) as *mut u32).write_unaligned(t39[j]); (t25[j].as_mut_ptr().add(60) as *mut u32).write_unaligned(t40[j]); }
		x7 = ieade5784f75a55bf(l, lid0, t23, (t25.as_ptr() as *const u8), 0u32);
		let t41 = add_r(x6, x7);
		let t42 = clt_r(x1, t41);
		let t43 = ix_on(t23, t0);
		let t44 = ld_u32((x0b).wrapping_add((28u64) as usize) as *const u8, t43, 40);
		let t45 = splat((x5).wrapping_add(1u32));
		let t46 = ceq_r(t45, t44);
		let t47 = orr_r(t42, t46);
		let t48 = and_r(t23, t47);
		if any(&t48) {
			let t49 = cge_r(x1, x6);
			(*x3) = bsl_r(t48, t49, (*x3));
			let mut t50 = [Z; 8];
			let t51 = and_r(t48, (*x3));
			let t52 = bic_r(t48, (*x3));
			if any(&t51) {
				let t53 = i37fe9192d745a96a(l, lid0, t51, x4_16);
				let t54 = add_r(t53, x1);
				let t55 = sub_r(t54, x6);
				let t56 = splat(1u32);
				let t57 = i541d022b206bafb5(l, lid0, t51, x4_16, t55, t56);
				let t58: [uint32x4_t; 8] = lo(t57);
				t50 = bsl_r(t51, t58, t50);
			}
			{
				let t59 = add_r(x4_32, x1);
				t50 = bsl_r(t52, t59, t50);
			}
			(*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t48, t50, (*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 8]; 1]))[0]);
			let mut t60 = [[0u8; 64]; 32];
			let t61 = words8(x4_0);
			let t62 = words8(x4_4);
			let t63 = words8(x4_8);
			let t64 = words8(x4_12);
			let t65 = words16(x4_16);
			let t66 = words8(x4_24);
			let t67 = words8(x4_28);
			let t68 = words8(x4_32);
			let t69 = words8(x4_36);
			let t70 = words8(x4_40);
			let t71 = words8(x4_44);
			let t72 = words8(x4_48);
			let t73 = words8(x4_52);
			let t74 = words8(x4_56);
			let t75 = words8(x4_60);
			for j in 0..32 { (t60[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t61[j]); (t60[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t62[j]); (t60[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t63[j]); (t60[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t64[j]); (t60[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned((((t65[32 + j] as u64) << 32 | t65[j] as u64) as usize as *const u8)); (t60[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t66[j]); (t60[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t67[j]); (t60[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t68[j]); (t60[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t69[j]); (t60[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t70[j]); (t60[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t71[j]); (t60[j].as_mut_ptr().add(48) as *mut u32).write_unaligned(t72[j]); (t60[j].as_mut_ptr().add(52) as *mut u32).write_unaligned(t73[j]); (t60[j].as_mut_ptr().add(56) as *mut u32).write_unaligned(t74[j]); (t60[j].as_mut_ptr().add(60) as *mut u32).write_unaligned(t75[j]); }
			let t76 = words8(t48);
			for j in 0..32 { if t76[j] != 0 { res[j] = (((t60.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(64)) as *const [u8; 64]).read_unaligned(); } }
			live = bic_r(live, t48);
		}
		let t77 = and_r(t23, live);
		if any(&t77) {
			let t78 = add_r(x6, x7);
			x1 = sub_r(x1, t78);
			let t79 = ix_on(t77, t0);
			let t80 = ld_u64(x0b as *const u8, t79, 40);
			let t81 = i6521578ba54439a8(l, lid0, t77, t80, x4_40);
			let t82 = ix_on(t77, t6);
			x4_0 = ld_u32((t81.as_ptr() as *const u8) as *const u8, t82, 64);
			let t83 = ix_on(t77, t6);
			x4_4 = ld_u32((t81.as_ptr() as *const u8).wrapping_add(4) as *const u8, t83, 64);
			let t84 = ix_on(t77, t6);
			x4_8 = ld_u32((t81.as_ptr() as *const u8).wrapping_add(8) as *const u8, t84, 64);
			let t85 = ix_on(t77, t6);
			x4_12 = ld_u32((t81.as_ptr() as *const u8).wrapping_add(12) as *const u8, t85, 64);
			let t86 = ix_on(t77, t6);
			x4_16 = ld_u64((t81.as_ptr() as *const u8).wrapping_add(16) as *const u8, t86, 64);
			let t87 = addrs_w(x4_16, t77);
			let t88 = ix_on(t77, t6);
			x4_24 = ld_u32((t81.as_ptr() as *const u8).wrapping_add(24) as *const u8, t88, 64);
			let t89 = ix_on(t77, t6);
			x4_28 = ld_u32((t81.as_ptr() as *const u8).wrapping_add(28) as *const u8, t89, 64);
			let t90 = ix_on(t77, t6);
			x4_32 = ld_u32((t81.as_ptr() as *const u8).wrapping_add(32) as *const u8, t90, 64);
			let t91 = ix_on(t77, t6);
			x4_36 = ld_u32((t81.as_ptr() as *const u8).wrapping_add(36) as *const u8, t91, 64);
			let t92 = ix_on(t77, t6);
			x4_40 = ld_u32((t81.as_ptr() as *const u8).wrapping_add(40) as *const u8, t92, 64);
			let t93 = ix_on(t77, t6);
			x4_44 = ld_u32((t81.as_ptr() as *const u8).wrapping_add(44) as *const u8, t93, 64);
			let t94 = ix_on(t77, t6);
			x4_48 = ld_u32((t81.as_ptr() as *const u8).wrapping_add(48) as *const u8, t94, 64);
			let t95 = ix_on(t77, t6);
			x4_52 = ld_u32((t81.as_ptr() as *const u8).wrapping_add(52) as *const u8, t95, 64);
			let t96 = ix_on(t77, t6);
			x4_56 = ld_u32((t81.as_ptr() as *const u8).wrapping_add(56) as *const u8, t96, 64);
			let t97 = ix_on(t77, t6);
			x4_60 = ld_u32((t81.as_ptr() as *const u8).wrapping_add(60) as *const u8, t97, 64);
		}
		let t98 = and_r(t23, live);
		let t99 = x5;
		x5 = (x5).wrapping_add(1u32);
		t23 = and_r(t23, live);
	}
	res
}

/// `ukl_max`.
#[inline(never)]
pub(super) unsafe fn iea075fc73dd7856a(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = clt_r(x0, x1);
	let mut t1 = [Z; 8];
	let t2 = and_r(live, t0);
	let t3 = bic_r(live, t0);
	{
		t1 = bsl_r(t2, x1, t1);
	}
	{
		t1 = bsl_r(t3, x0, t1);
	}
	res = t1;
	return res;
}

/// `k0_atom`.
#[inline(never)]
pub(super) unsafe fn iea4f9ea94bcd560a(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8], x3: [uint32x4_t; 16], x4: [uint32x4_t; 16], x5: [uint32x4_t; 8], x6: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x9 = [[0u8; 48]; 32];
	let [mut x8, mut x10] = [[Z; 8]; 2];
	let mut x7 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		x8 = i5c84745ac56dd044(l, lid0, t0, x0b, x0i, x5, &mut x7, &mut (*x6));
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x8, t1);
		let t3 = and_r(t0, t2);
		{
			res = bsl_r(t3, x8, res);
			live = bic_r(live, t3);
		}
		t0 = and_r(t0, live);
		if any(&t0) {
			let t4 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
			t0 = and_r(t0, t4);
		}
		if !(any(&t0)) { break; }
	}
	if any(&live) {
		loop {
			let t5 = words8(live);
			for j in 0..32 { if t5[j] != 0 { core::ptr::write_bytes(((x9.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(48)) as *mut u8, 0, 48); } }
			let t6 = iota(x0i);
			let t7 = ix_on(live, t6);
			let t8 = ld_u64((x0b).wrapping_add((168u64) as usize) as *const u8, t7, 200);
			let t9 = iota(0u32);
			let t10 = words8(t9);
			stj_u64(live, t8, |j| ((x9.as_mut_ptr() as *const u8) as *mut u8).add(t10[j] as usize * 48));
			let t11 = cat_w(lo(x2), [Z; 8]);
			let t12 = words8(t9);
			stj_u64(live, t11, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t12[j] as usize * 48));
			let t13 = words8(t9);
			stj_u64(live, x3, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t13[j] as usize * 48));
			let t14 = splat64(((((-1i32) as i64)) as u64));
			let t15 = words8(t9);
			stj_u64(live, t14, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t15[j] as usize * 48));
			let t16 = words8(t9);
			stj_u64(live, x4, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t16[j] as usize * 48));
			let t17 = words8(t9);
			stj_u64(live, x7, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t17[j] as usize * 48));
			let t18: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t9[r], vdupq_n_u32(48)));
			let t19: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t9[r], vdupq_n_u32(48)));
			let t20 = cat_w(lo(t18), lo(t19));
			let t21 = add64(splat64((((x9.as_mut_ptr() as *const u8)) as usize as u64)), t20);
			let t22 = cat_w(lo(t21), hi(t21));
			ib4accc27c4548351(l, lid0, live, x1b, x1i, 1u32, t22);
			if !(((0i32) != 0)) { break; }
		}
		let t23 = iota(x0i);
		let t24: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t23[r], vdupq_n_u32(200)));
		let t25: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t23[r], vdupq_n_u32(200)));
		let t26 = cat_w(lo(t24), lo(t25));
		let t27 = add64(splat64(((x0b) as usize as u64)), t26);
		let t28 = cat_w(lo(t27), hi(t27));
		x10 = i76c547392e2e63f0(l, lid0, live, t28, x5, 30u32);
		let t29 = splat(4294967295u32);
		let t30 = ceq_r(x10, t29);
		let mut t31 = [Z; 8];
		let t32 = and_r(live, t30);
		let t33 = bic_r(live, t30);
		{
			t31 = bsl_r(t32, t29, t31);
		}
		if any(&t33) {
			let t34 = ia723c6160b82215d(l, lid0, t33, x0b, x0i, x1b, x1i, x2, x3, x10, &mut (*x6));
			t31 = bsl_r(t33, t34, t31);
		}
		res = bsl_r(live, t31, res);
		live = bic_r(live, live);
	}
	res
}

/// `text_len`.
#[inline(never)]
pub(super) unsafe fn iea80ac9899539f25(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [uint32x4_t; 8] {
	let [mut x1, mut x2, mut x3, mut x4] = [[Z; 8]; 4];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x1 = ld_u32((x0b).wrapping_add((8u64) as usize) as *const u8, t1, 32);
	let t2 = [Z; 8];
	x4 = t2;
	let mut t3 = live;
	loop {
		// Lanes part: each its own rounds.
		let t4 = i2c1faffbd69db481(l, lid0, t3, x0b, x0i, &mut x1, &mut x2);
		x3 = t4;
		let t5 = cne_r(t4, t2);
		let t6 = splat(4294967295u32);
		let t7 = cne_r(x3, t6);
		let t8 = and_r(t5, t7);
		t3 = and_r(t3, t8);
		if !(any(&t3)) { break; }
		let t9 = add_r(x4, x3);
		x4 = bsl_r(t3, t9, x4);
	}
	res = x4;
	return res;
}

/// `layer_kills_n`.
#[inline(never)]
pub(super) unsafe fn ieade5784f75a55bf(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64((x0b).wrapping_add((16u64) as usize) as *const u8, t1, 64);
	let t3 = ic9090804ad4f297b(l, lid0, live, t2);
	let t4 = ix_on(live, t0);
	let t5 = ld_u64((x0b).wrapping_add((16u64) as usize) as *const u8, t4, 64);
	let t6 = i37fe9192d745a96a(l, lid0, live, t5);
	res = sub_r(t3, t6);
	return res;
}

/// `clif_rel_get`.
#[inline(never)]
pub(super) unsafe fn ieae10b6546b4f0a8(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u64, x2: [uint32x4_t; 8], x3: [uint32x4_t; 8], x4: u64) -> [uint32x4_t; 16] {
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
		let t42 = and_r(t6, live);
		if any(&t42) {
			x35 = sub_r(x6, x12);
			x36 = add64(x11, splat64(40u64));
			x37 = ibdbe93ac225ccfaf(l, lid0, t42, x0, x36, x35, x7);
			x38 = x37;
			x9 = bsl_w(t42, x38, x9);
		}
	}
	let t43 = bic_r(live, t5);
	if any(&t43) {
		let t44 = add64(x0, splat64((x5).wrapping_add(8u64)));
		x39 = lda_u32(t44, t43);
		x40 = sub_r(x6, x39);
		x41 = (x5).wrapping_add(40u64);
		let t45 = splat64(x41);
		x42 = ibdbe93ac225ccfaf(l, lid0, t43, x0, t45, x40, x7);
		x43 = x42;
		x9 = bsl_w(t43, x43, x9);
	}
	if any(&live) {
		res = bsl_w(live, x9, res);
		live = bic_r(live, live);
	}
	res
}

/// `ix_of`.
#[inline(never)]
pub(super) unsafe fn ieaf7b6b0948fa158(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16]) -> [[u8; 200]; 32] {
	let mut x2_196: u32 = 0;
	let [mut x2_0, mut x2_4, mut x2_8, mut x2_12, mut x2_16, mut x2_20, mut x2_24, mut x2_28, mut x2_32, mut x2_36, mut x2_40, mut x2_44, mut x2_48, mut x2_52, mut x2_56, mut x2_60, mut x2_64, mut x2_68, mut x2_72, mut x2_76, mut x2_80, mut x2_84, mut x2_88, mut x2_92, mut x2_96, mut x2_100, mut x2_104, mut x2_108, mut x2_112, mut x2_116, mut x2_120, mut x2_124, mut x2_128, mut x2_132, mut x2_136, mut x2_140, mut x2_144, mut x2_148, mut x2_152, mut x2_156, mut x2_160, mut x2_164, mut x2_168, mut x2_172, mut x2_176, mut x2_180, mut x2_184, mut x2_188, mut x2_192] = [[Z; 8]; 49];
	let mut live = k;
	let mut res: [[u8; 200]; 32] = [[0u8; 200]; 32];
	if !any(&live) { return res; }
	let t0 = ia870210322eed996(l, lid0, live, x0b, x0i);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x2_0 = ld_u32((t0.as_ptr() as *const u8) as *const u8, t2, 184);
	let t3 = ix_on(live, t1);
	x2_4 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(4) as *const u8, t3, 184);
	let t4 = ix_on(live, t1);
	x2_8 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(8) as *const u8, t4, 184);
	let t5 = ix_on(live, t1);
	x2_12 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(12) as *const u8, t5, 184);
	let t6 = ix_on(live, t1);
	x2_16 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(16) as *const u8, t6, 184);
	let t7 = ix_on(live, t1);
	x2_20 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(20) as *const u8, t7, 184);
	let t8 = ix_on(live, t1);
	x2_24 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(24) as *const u8, t8, 184);
	let t9 = ix_on(live, t1);
	x2_28 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(28) as *const u8, t9, 184);
	let t10 = ix_on(live, t1);
	x2_32 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(32) as *const u8, t10, 184);
	let t11 = ix_on(live, t1);
	x2_36 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36) as *const u8, t11, 184);
	let t12 = ix_on(live, t1);
	x2_40 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(40) as *const u8, t12, 184);
	let t13 = ix_on(live, t1);
	x2_44 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(44) as *const u8, t13, 184);
	let t14 = ix_on(live, t1);
	x2_48 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(48) as *const u8, t14, 184);
	let t15 = ix_on(live, t1);
	x2_52 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(52) as *const u8, t15, 184);
	let t16 = ix_on(live, t1);
	x2_56 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(56) as *const u8, t16, 184);
	let t17 = ix_on(live, t1);
	x2_60 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(60) as *const u8, t17, 184);
	let t18 = ix_on(live, t1);
	x2_64 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(64) as *const u8, t18, 184);
	let t19 = ix_on(live, t1);
	x2_68 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(68) as *const u8, t19, 184);
	let t20 = ix_on(live, t1);
	x2_72 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(72) as *const u8, t20, 184);
	let t21 = ix_on(live, t1);
	x2_76 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(76) as *const u8, t21, 184);
	let t22 = ix_on(live, t1);
	x2_80 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(80) as *const u8, t22, 184);
	let t23 = ix_on(live, t1);
	x2_84 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(84) as *const u8, t23, 184);
	let t24 = ix_on(live, t1);
	x2_88 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(88) as *const u8, t24, 184);
	let t25 = ix_on(live, t1);
	x2_92 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(92) as *const u8, t25, 184);
	let t26 = ix_on(live, t1);
	x2_96 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(96) as *const u8, t26, 184);
	let t27 = ix_on(live, t1);
	x2_100 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(100) as *const u8, t27, 184);
	let t28 = ix_on(live, t1);
	x2_104 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(104) as *const u8, t28, 184);
	let t29 = ix_on(live, t1);
	x2_108 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(108) as *const u8, t29, 184);
	let t30 = ix_on(live, t1);
	x2_112 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(112) as *const u8, t30, 184);
	let t31 = ix_on(live, t1);
	x2_116 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(116) as *const u8, t31, 184);
	let t32 = ix_on(live, t1);
	x2_120 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(120) as *const u8, t32, 184);
	let t33 = ix_on(live, t1);
	x2_124 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(124) as *const u8, t33, 184);
	let t34 = ix_on(live, t1);
	x2_128 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(128) as *const u8, t34, 184);
	let t35 = ix_on(live, t1);
	x2_132 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(132) as *const u8, t35, 184);
	let t36 = ix_on(live, t1);
	x2_136 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(136) as *const u8, t36, 184);
	let t37 = ix_on(live, t1);
	x2_140 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(140) as *const u8, t37, 184);
	let t38 = ix_on(live, t1);
	x2_144 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(144) as *const u8, t38, 184);
	let t39 = ix_on(live, t1);
	x2_148 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(148) as *const u8, t39, 184);
	let t40 = ix_on(live, t1);
	x2_152 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(152) as *const u8, t40, 184);
	let t41 = ix_on(live, t1);
	x2_156 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(156) as *const u8, t41, 184);
	let t42 = ix_on(live, t1);
	x2_160 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(160) as *const u8, t42, 184);
	let t43 = ix_on(live, t1);
	x2_164 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(164) as *const u8, t43, 184);
	let t44 = ix_on(live, t1);
	x2_168 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(168) as *const u8, t44, 184);
	let t45 = ix_on(live, t1);
	x2_172 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(172) as *const u8, t45, 184);
	let t46 = ix_on(live, t1);
	x2_176 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(176) as *const u8, t46, 184);
	let t47 = ix_on(live, t1);
	x2_180 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(180) as *const u8, t47, 184);
	x2_184 = i21aa605487e56a14(l, lid0, live, x1);
	x2_188 = iee18d63e4ba89977(l, lid0, live, x1, x2_184);
	let t48 = splat(8u32);
	let t49 = add_r(x2_184, t48);
	let t50: [uint32x4_t; 8] = lo(t49);
	let t51 = add64(x1, cat_w(t50, [Z; 8]));
	x2_192 = lda_u32(t51, live);
	x2_196 = 1u32;
	loop {
		// Rounds of one condition: every lane goes on.
		let t52 = splat(x2_196);
		let t53 = clt_r(t52, x2_188);
		let t54 = and_r(t53, live);
		if !(any(&t54)) { break; }
		x2_196 = (x2_196).wrapping_mul(2u32);
	}
	let mut t55 = [[0u8; 200]; 32];
	let t56 = words8(x2_0);
	let t57 = words8(x2_4);
	let t58 = words8(x2_8);
	let t59 = words8(x2_12);
	let t60 = words8(x2_16);
	let t61 = words8(x2_20);
	let t62 = words8(x2_24);
	let t63 = words8(x2_28);
	let t64 = words8(x2_32);
	let t65 = words8(x2_36);
	let t66 = words8(x2_40);
	let t67 = words8(x2_44);
	let t68 = words8(x2_48);
	let t69 = words8(x2_52);
	let t70 = words8(x2_56);
	let t71 = words8(x2_60);
	let t72 = words8(x2_64);
	let t73 = words8(x2_68);
	let t74 = words8(x2_72);
	let t75 = words8(x2_76);
	let t76 = words8(x2_80);
	let t77 = words8(x2_84);
	let t78 = words8(x2_88);
	let t79 = words8(x2_92);
	let t80 = words8(x2_96);
	let t81 = words8(x2_100);
	let t82 = words8(x2_104);
	let t83 = words8(x2_108);
	let t84 = words8(x2_112);
	let t85 = words8(x2_116);
	let t86 = words8(x2_120);
	let t87 = words8(x2_124);
	let t88 = words8(x2_128);
	let t89 = words8(x2_132);
	let t90 = words8(x2_136);
	let t91 = words8(x2_140);
	let t92 = words8(x2_144);
	let t93 = words8(x2_148);
	let t94 = words8(x2_152);
	let t95 = words8(x2_156);
	let t96 = words8(x2_160);
	let t97 = words8(x2_164);
	let t98 = words8(x2_168);
	let t99 = words8(x2_172);
	let t100 = words8(x2_176);
	let t101 = words8(x2_180);
	let t102 = words8(x2_184);
	let t103 = words8(x2_188);
	let t104 = words8(x2_192);
	for j in 0..32 { (t55[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t56[j]); (t55[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t57[j]); (t55[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t58[j]); (t55[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t59[j]); (t55[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t60[j]); (t55[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t61[j]); (t55[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t62[j]); (t55[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t63[j]); (t55[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t64[j]); (t55[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t65[j]); (t55[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t66[j]); (t55[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t67[j]); (t55[j].as_mut_ptr().add(48) as *mut u32).write_unaligned(t68[j]); (t55[j].as_mut_ptr().add(52) as *mut u32).write_unaligned(t69[j]); (t55[j].as_mut_ptr().add(56) as *mut u32).write_unaligned(t70[j]); (t55[j].as_mut_ptr().add(60) as *mut u32).write_unaligned(t71[j]); (t55[j].as_mut_ptr().add(64) as *mut u32).write_unaligned(t72[j]); (t55[j].as_mut_ptr().add(68) as *mut u32).write_unaligned(t73[j]); (t55[j].as_mut_ptr().add(72) as *mut u32).write_unaligned(t74[j]); (t55[j].as_mut_ptr().add(76) as *mut u32).write_unaligned(t75[j]); (t55[j].as_mut_ptr().add(80) as *mut u32).write_unaligned(t76[j]); (t55[j].as_mut_ptr().add(84) as *mut u32).write_unaligned(t77[j]); (t55[j].as_mut_ptr().add(88) as *mut u32).write_unaligned(t78[j]); (t55[j].as_mut_ptr().add(92) as *mut u32).write_unaligned(t79[j]); (t55[j].as_mut_ptr().add(96) as *mut u32).write_unaligned(t80[j]); (t55[j].as_mut_ptr().add(100) as *mut u32).write_unaligned(t81[j]); (t55[j].as_mut_ptr().add(104) as *mut u32).write_unaligned(t82[j]); (t55[j].as_mut_ptr().add(108) as *mut u32).write_unaligned(t83[j]); (t55[j].as_mut_ptr().add(112) as *mut u32).write_unaligned(t84[j]); (t55[j].as_mut_ptr().add(116) as *mut u32).write_unaligned(t85[j]); (t55[j].as_mut_ptr().add(120) as *mut u32).write_unaligned(t86[j]); (t55[j].as_mut_ptr().add(124) as *mut u32).write_unaligned(t87[j]); (t55[j].as_mut_ptr().add(128) as *mut u32).write_unaligned(t88[j]); (t55[j].as_mut_ptr().add(132) as *mut u32).write_unaligned(t89[j]); (t55[j].as_mut_ptr().add(136) as *mut u32).write_unaligned(t90[j]); (t55[j].as_mut_ptr().add(140) as *mut u32).write_unaligned(t91[j]); (t55[j].as_mut_ptr().add(144) as *mut u32).write_unaligned(t92[j]); (t55[j].as_mut_ptr().add(148) as *mut u32).write_unaligned(t93[j]); (t55[j].as_mut_ptr().add(152) as *mut u32).write_unaligned(t94[j]); (t55[j].as_mut_ptr().add(156) as *mut u32).write_unaligned(t95[j]); (t55[j].as_mut_ptr().add(160) as *mut u32).write_unaligned(t96[j]); (t55[j].as_mut_ptr().add(164) as *mut u32).write_unaligned(t97[j]); (t55[j].as_mut_ptr().add(168) as *mut u32).write_unaligned(t98[j]); (t55[j].as_mut_ptr().add(172) as *mut u32).write_unaligned(t99[j]); (t55[j].as_mut_ptr().add(176) as *mut u32).write_unaligned(t100[j]); (t55[j].as_mut_ptr().add(180) as *mut u32).write_unaligned(t101[j]); (t55[j].as_mut_ptr().add(184) as *mut u32).write_unaligned(t102[j]); (t55[j].as_mut_ptr().add(188) as *mut u32).write_unaligned(t103[j]); (t55[j].as_mut_ptr().add(192) as *mut u32).write_unaligned(t104[j]); (t55[j].as_mut_ptr().add(196) as *mut u32).write_unaligned(x2_196); }
	for j in 0..32 { { res[j] = (((t55.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(200)) as *const [u8; 200]).read_unaligned(); } }
	return res;
}

/// `replace_rows_replace_items_inner`.
#[inline(never)]
pub(super) unsafe fn ieb92eec6df42838a(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
						let t13 = i064c35ef319d2115(l, lid0, splat(u32::MAX), arg0, t9, t10, x3, t11, t12);
						t7[j] = t13;
					}
					t5 = regs8(t7);
				} else {
					let t14: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t15: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t16: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t17: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t18 = i064c35ef319d2115(l, lid0, x10, arg0, t14, t15, x3, t16, t17);
					t5 = splat(t18);
				}
				t3 = bsl_r(x10, t5, t3);
			}
			{
				let t19 = [Z; 8];
				t3 = bsl_r(t4, t19, t3);
			}
			ib0c3144fc9ed2ef8(l, lid0, splat(u32::MAX), x8, x3, t3);
			let t20 = x7;
			x7 = (x7).wrapping_add(1u32);
		}
		icbae370a857e0639(l, lid0, splat(u32::MAX), arg5, x3);
	} else if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t21 = iota(gid0);
		let t22 = [Z; 8];
		let t23 = cne_r(t21, t22);
		let t24 = and_r(live, t23);
		{
			live = bic_r(live, t24);
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t25 = splat(if (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t26 = splat64(((x9) as usize as u64));
					let t27 = i1a84ecdfbff114bd(l, lid0, live, t26);
					t25 = mvn_r(t27);
				}
				x10 = t25;
				let t28 = and_r(x10, live);
				if any(&t28) {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let mut t29 = [Z; 8];
				let t30 = and_r(live, x10);
				let t31 = bic_r(live, x10);
				if any(&t30) {
					let t32: [uint32x4_t; 8];
					let t33 = bits(&t30);
					if t33.count_ones() <= 2 {
						let mut t34 = [0u32; 32];
						let mut t35 = t33;
						while t35 != 0 {
							let j = t35.trailing_zeros() as usize;
							t35 &= t35 - 1;
							let t36: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
							let t37: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
							let t38: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t39: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t40 = i064c35ef319d2115(l, lid0, splat(u32::MAX), arg0, t36, t37, x3, t38, t39);
							t34[j] = t40;
						}
						t32 = regs8(t34);
					} else {
						let t41: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
						let t42: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
						let t43: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t44: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t45 = i064c35ef319d2115(l, lid0, t30, arg0, t41, t42, x3, t43, t44);
						t32 = splat(t45);
					}
					t29 = bsl_r(t30, t32, t29);
				}
				{
					t29 = bsl_r(t31, t22, t29);
				}
				ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t29);
				let t46 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			icbae370a857e0639(l, lid0, live, arg5, x3);
		}
	}
}

