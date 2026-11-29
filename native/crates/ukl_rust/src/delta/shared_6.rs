//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `semi_row`.
#[inline(never)]
pub(super) unsafe fn i5cef216d0f942055(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, arg2: *const u8, x2: bool, x3: [uint32x4_t; 8], x4: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x7: bool = false;
	let mut x5_0: u32 = 0;
	let mut x6_0: u32 = 0;
	let mut x5_4: u32 = 0;
	let mut x6_4: u32 = 0;
	let [mut x8, mut x9, mut x11, mut x12] = [[Z; 8]; 4];
	let mut x10 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = ib9306cf2fa62a21e(l, lid0, live, arg2);
	x5_0 = (t0.as_ptr() as *const u32).read_unaligned();
	x5_4 = (t0.as_ptr().wrapping_add(4) as *const u32).read_unaligned();
	let t1 = i0572970afe3f5df6(l, lid0, live, arg2);
	x6_0 = (t1.as_ptr() as *const u32).read_unaligned();
	x6_4 = (t1.as_ptr().wrapping_add(4) as *const u32).read_unaligned();
	x7 = (((arg2.wrapping_add(48u64 as usize) as *const u32).read_unaligned()) != (0u32));
	let t2 = splat64(((arg0) as usize as u64));
	let t3 = splat(x5_0);
	x8 = i17e22a8f5e1d9a31(l, lid0, live, t2, t3, x3);
	let t4 = splat64(((arg0) as usize as u64));
	let t5 = splat(x5_4);
	x9 = i17e22a8f5e1d9a31(l, lid0, live, t4, t5, x3);
	let t6 = mvn_r(x9);
	let t7 = and_r(x8, t6);
	let t8 = and_r(live, t7);
	if any(&t8) {
		let t9 = splat(x5_0);
		(*(core::ptr::addr_of_mut!((*x4)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t8, t9, (*(core::ptr::addr_of_mut!((*x4)) as *mut [[uint32x4_t; 8]; 1]))[0]);
		let mut t10 = splat(if !(x2) { u32::MAX } else { 0 });
		if !(!(x2)) {
			let t11 = splat64(((arg0) as usize as u64));
			let t12 = splat(x5_0);
			let t13 = splat((arg2.wrapping_add(40u64 as usize) as *const u32).read_unaligned());
			let t14 = i85b6292dc5ead95c(l, lid0, t8, t11, t12, x3, t13);
			let t15 = ief1708ffdee1d93c(l, lid0, t8, arg0, x6_0, (arg2.wrapping_add(44u64 as usize) as *const u32).read_unaligned(), t14);
			let t16: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t15[r]));
			let t17 = splat(((((x7) as i32)) as u32));
			t10 = cne_r(t16, t17);
		}
		let mut t18 = [Z; 8];
		let t19 = and_r(t8, t10);
		let t20 = bic_r(t8, t10);
		{
			let t21 = splat(((-1i32) as u32));
			t18 = bsl_r(t19, t21, t18);
		}
		{
			let t22 = splat(((0i32) as u32));
			t18 = bsl_r(t20, t22, t18);
		}
		res = bsl_r(t8, t18, res);
		live = bic_r(live, t8);
	}
	if any(&live) {
		let t23 = mvn_r(x8);
		let t24 = and_r(x9, t23);
		let t25 = and_r(live, t24);
		if any(&t25) {
			let t26 = splat(x5_4);
			(*(core::ptr::addr_of_mut!((*x4)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t25, t26, (*(core::ptr::addr_of_mut!((*x4)) as *mut [[uint32x4_t; 8]; 1]))[0]);
			let mut t27 = splat(if !(x2) { u32::MAX } else { 0 });
			if !(!(x2)) {
				let t28 = splat64(((arg0) as usize as u64));
				let t29 = splat(x5_4);
				let t30 = splat((arg2.wrapping_add(40u64 as usize) as *const u32).read_unaligned());
				let t31 = i85b6292dc5ead95c(l, lid0, t25, t28, t29, x3, t30);
				let t32 = ief1708ffdee1d93c(l, lid0, t25, arg0, x6_4, (arg2.wrapping_add(44u64 as usize) as *const u32).read_unaligned(), t31);
				let t33: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t32[r]));
				let t34 = splat(((((x7) as i32)) as u32));
				t27 = cne_r(t33, t34);
			}
			let mut t35 = [Z; 8];
			let t36 = and_r(t25, t27);
			let t37 = bic_r(t25, t27);
			{
				let t38 = splat(((1i32) as u32));
				t35 = bsl_r(t36, t38, t35);
			}
			{
				let t39 = splat(((0i32) as u32));
				t35 = bsl_r(t37, t39, t35);
			}
			res = bsl_r(t25, t35, res);
			live = bic_r(live, t25);
		}
		if any(&live) {
			let t40 = mvn_r(x8);
			let t41 = splat(if !(x2) { u32::MAX } else { 0 });
			let t42 = orr_r(t40, t41);
			let t43 = and_r(live, t42);
			{
				let t44 = splat(((0i32) as u32));
				res = bsl_r(t43, t44, res);
				live = bic_r(live, t43);
			}
			if any(&live) {
				let t45 = splat(x5_4);
				(*(core::ptr::addr_of_mut!((*x4)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, t45, (*(core::ptr::addr_of_mut!((*x4)) as *mut [[uint32x4_t; 8]; 1]))[0]);
				let t46 = splat64(((arg0) as usize as u64));
				let t47 = splat(x5_4);
				let t48 = splat((arg2.wrapping_add(40u64 as usize) as *const u32).read_unaligned());
				x10 = i85b6292dc5ead95c(l, lid0, live, t46, t47, x3, t48);
				x11 = ief1708ffdee1d93c(l, lid0, live, arg0, x6_0, (arg2.wrapping_add(44u64 as usize) as *const u32).read_unaligned(), x10);
				x12 = ief1708ffdee1d93c(l, lid0, live, arg0, x6_4, (arg2.wrapping_add(44u64 as usize) as *const u32).read_unaligned(), x10);
				let t49: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(x12[r]));
				let t50: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(x11[r]));
				let t51 = ceq_r(t49, t50);
				let t52 = and_r(live, t51);
				{
					let t53 = splat(((0i32) as u32));
					res = bsl_r(t52, t53, res);
					live = bic_r(live, t52);
				}
				if any(&live) {
					let t54: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(x12[r]));
					let t55 = splat(((((x7) as i32)) as u32));
					let t56 = cne_r(t54, t55);
					let mut t57 = [Z; 8];
					let t58 = and_r(live, t56);
					let t59 = bic_r(live, t56);
					{
						let t60 = splat(((1i32) as u32));
						t57 = bsl_r(t58, t60, t57);
					}
					{
						let t61 = splat(((-1i32) as u32));
						t57 = bsl_r(t59, t61, t57);
					}
					res = bsl_r(live, t57, res);
					live = bic_r(live, live);
				}
			}
		}
	}
	res
}

/// `kept_of`.
#[inline(never)]
pub(super) unsafe fn i5e0c39c31cbe6b19(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: [uint32x4_t; 16], x5: [uint32x4_t; 8], x6: *const u8, x7: [uint32x4_t; 8], x8: [uint32x4_t; 16], x9: [uint32x4_t; 8], x10: u32) -> [uint32x4_t; 8] {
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
	x13 = ic44e0ed7c7fc9fb6(l, lid0, live, t6);
	let mut t7 = live;
	loop {
		// Lanes part: each its own rounds.
		let t8 = splat(4294967295u32);
		let t9 = cne_r(x13, t8);
		t7 = and_r(t7, t9);
		if !(any(&t7)) { break; }
		let mut t10 = [Z; 8];
		let t11 = i02e133f337202bc4(l, lid0, t7, arg0, x1, x13);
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
					let t19 = i85b6292dc5ead95c(l, lid0, t14, t16, t17, x13, t18);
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
			let t28 = and_r(t27, t14);
			if any(&t28) {
				let t29 = add_r(x9, x12);
				i570362f56da570fd(l, lid0, t14, x8, t29, x4);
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
		let t37 = ic44e0ed7c7fc9fb6(l, lid0, t31, t36);
		x13 = bsl_r(t31, t37, x13);
	}
	res = x12;
	return res;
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

/// `order_seal_items_n`.
#[inline(never)]
pub(super) unsafe fn i5ea1d323eb7e8a4c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x6_120 = [Z; 8];
	let mut x7 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i557b9e2ec4ebb98f(l, lid0, live, arg0, x1, x2);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	let t3 = ld_u8((t0.as_ptr() as *const u8).wrapping_add(120) as *const u8, t2, 128);
	x6_120 = tst_r(t3, t3);
	let t4 = splat64(((arg0) as usize as u64));
	let t5 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = i335cdf2d5e145d93(l, lid0, live, t4, t5);
	let t6 = addrs_w(x7, live);
	let mut t7 = [Z; 8];
	let t8 = and_r(live, x6_120);
	let t9 = bic_r(live, x6_120);
	{
		let t10 = [Z; 8];
		t7 = bsl_r(t8, t10, t7);
	}
	{
		let t11 = splat(1u32);
		t7 = bsl_r(t9, t11, t7);
	}
	res = t7;
	return res;
}

/// `blob_find`.
#[inline(never)]
pub(super) unsafe fn i5ec979d24812e037(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: u32, x2: &mut [[uint32x4_t; 16]; 4], x3b: *const u8, x3i: u32) -> [uint32x4_t; 8] {
	let mut x4: u32 = 0;
	let mut x7: u32 = 0;
	let [mut x5, mut x6] = [[Z; 8]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = ((0u64).wrapping_mul(8u64)) as usize / 8;
	let t1 = i934bee8f0ae348a1(l, lid0, live, arg0, x1, 0u32, (*x2)[t0]);
	let t2 = iota(0u32);
	let t3: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t2[r], vdupq_n_u32(112)));
	let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t2[r], vdupq_n_u32(112)));
	let t5 = cat_w(lo(t3), lo(t4));
	let t6 = add64(splat64((((t1.as_ptr() as *const u8)) as usize as u64)), t5);
	let t7 = cat_w(lo(t6), hi(t6));
	x5 = ic44e0ed7c7fc9fb6(l, lid0, live, t7);
	let mut t8 = live;
	loop {
		// Lanes part: each its own rounds.
		let t9 = splat(4294967295u32);
		let t10 = cne_r(x5, t9);
		t8 = and_r(t8, t10);
		if !(any(&t8)) { break; }
		let mut t11 = [Z; 8];
		x6 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
		x7 = 1u32;
		let mut t12 = t8;
		loop {
			// Lanes part: each its own rounds.
			let t13: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if ((x7) < (4u32)) { u32::MAX } else { 0 }), x6[r]));
			t12 = and_r(t12, t13);
			if !(any(&t12)) { break; }
			let t14 = splat64(((arg0) as usize as u64));
			let t15 = splat(x1);
			let t16 = splat(x7);
			let t17 = i85b6292dc5ead95c(l, lid0, t12, t14, t15, x5, t16);
			let t18 = ((((x7) as u64)).wrapping_mul(8u64)) as usize / 8;
			let t19 = eq64(t17, (*x2)[t18]);
			x6 = bsl_r(t12, t19, x6);
			let t20 = and_r(t12, live);
			let t21 = x7;
			x7 = (x7).wrapping_add(1u32);
		}
		let t22 = mvn_r(x6);
		let t23 = and_r(t8, t22);
		if any(&t23) {
			t11 = orr_r(t11, t23);
		}
		let t24: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t8[r], live[r]), t11[r]));
		if any(&t24) {
			let t25 = splat64(((arg0) as usize as u64));
			let t26 = splat(x1);
			let t27 = splat(4u32);
			let t28 = i85b6292dc5ead95c(l, lid0, t24, t25, t26, x5, t27);
			let t29: [uint32x4_t; 8] = lo(t28);
			let t30 = iota(x3i);
			let t31 = words8(t30);
			stj_u32(t24, t29, |j| (x3b as *mut u8).add(t31[j] as usize * 24));
			let t32 = splat64(((arg0) as usize as u64));
			let t33 = splat(x1);
			let t34 = splat(5u32);
			let t35 = i85b6292dc5ead95c(l, lid0, t24, t32, t33, x5, t34);
			let t36 = words8(t30);
			stj_u64(t24, t35, |j| ((x3b).wrapping_add((8u64) as usize) as *mut u8).add(t36[j] as usize * 24));
			let t37 = splat64(((arg0) as usize as u64));
			let t38 = splat(x1);
			let t39 = splat(6u32);
			let t40 = i85b6292dc5ead95c(l, lid0, t24, t37, t38, x5, t39);
			let t41 = words8(t30);
			stj_u64(t24, t40, |j| ((x3b).wrapping_add((16u64) as usize) as *mut u8).add(t41[j] as usize * 24));
			let t42 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
			res = bsl_r(t24, t42, res);
			live = bic_r(live, t24);
		}
		let t43 = and_r(t8, live);
		let t44: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t2[r], vdupq_n_u32(112)));
		let t45: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t2[r], vdupq_n_u32(112)));
		let t46 = cat_w(lo(t44), lo(t45));
		let t47 = add64(splat64((((t1.as_ptr() as *const u8)) as usize as u64)), t46);
		let t48 = cat_w(lo(t47), hi(t47));
		let t49 = ic44e0ed7c7fc9fb6(l, lid0, t43, t48);
		x5 = bsl_r(t43, t49, x5);
		t8 = and_r(t8, live);
	}
	if any(&live) {
		let t50 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(live, t50, res);
		live = bic_r(live, live);
	}
	res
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

/// `probe_open`.
#[inline(never)]
pub(super) unsafe fn i5f86e78053bcceea(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) {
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
				let t48 = idb392bc0180d2df3(l, lid0, t42, (t2.as_ptr() as *const u8), 0u32, x5, t47);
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

/// `ukl_tg_barrier`.
#[inline(always)]
pub(super) unsafe fn i5fd0095a33e0e8fd(l: &Launch, lid0: u32, k: [uint32x4_t; 8]) {
	let mut live = k;
	if !any(&live) { return; }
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

/// `sk_varint`.
#[inline(never)]
pub(super) unsafe fn i648db8eb62e8b880(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [uint32x4_t; 16] {
	let mut x2: u32 = 0;
	let mut x3 = [Z; 8];
	let mut x1 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = splat64(0u64);
	x1 = t0;
	x2 = 0u32;
	let mut t1 = live;
	loop {
		// Lanes part: each its own rounds.
		let t2 = splat(if ((x2) < (64u32)) { u32::MAX } else { 0 });
		t1 = and_r(t1, t2);
		if !(any(&t1)) { break; }
		x3 = iec0402a1514b7152(l, lid0, t1, x0b, x0i);
		let t3 = splat(127u32);
		let t4 = and_r(x3, t3);
		let t5: [uint32x4_t; 8] = lo(t4);
		let t6 = shl64(cat_w(t5, [Z; 8]), ((((x2) as u64)) as u32));
		x1 = orr_r(x1, t6);
		let t7 = splat(128u32);
		let t8 = and_r(x3, t7);
		let t9 = [Z; 8];
		let t10 = ceq_r(t8, t9);
		let t11 = and_r(t10, t1);
		if any(&t11) {
			res = bsl_w(t1, x1, res);
			live = bic_r(live, t1);
		}
		let t12 = and_r(t1, live);
		x2 = (x2).wrapping_add(7u32);
		t1 = and_r(t1, live);
	}
	if any(&live) {
		let t13 = splat(if ((0i32) != 0) { 1 } else { 0 });
		let t14 = iota(x0i);
		let t15 = words8(t14);
		stj_u8(live, t13, |j| ((x0b).wrapping_add((16u64) as usize) as *mut u8).add(t15[j] as usize * 24));
		res = bsl_w(live, t0, res);
		return res;
	}
	res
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

/// `layer_part_of`.
#[inline(never)]
pub(super) unsafe fn i66a69016fa22d1f9(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32((x0b).wrapping_add((48u64) as usize) as *const u8, t1, 64);
	let t3 = splat(4294967295u32);
	let t4 = ceq_r(t2, t3);
	let mut t5 = [Z; 16];
	let t6 = and_r(live, t4);
	let t7 = bic_r(live, t4);
	{
		let t8 = splat64(((0i64) as u64));
		t5 = bsl_w(t6, t8, t5);
	}
	if any(&t7) {
		let t9 = ix_on(t7, t0);
		let t10 = ld_u32((x0b).wrapping_add((48u64) as usize) as *const u8, t9, 64);
		let t11 = idb392bc0180d2df3(l, lid0, t7, x0b, x0i, x1, t10);
		t5 = bsl_w(t7, t11, t5);
	}
	res = t5;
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

/// `cache_reindex`.
#[inline(never)]
pub(super) unsafe fn i67b4a3493b17f59b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let [mut x1, mut x2, mut x5] = [[Z; 8]; 3];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = ic0f0cd35414bbaff(l, lid0, live, x0);
	let t1 = mvn_r(t0);
	let t2 = and_r(live, t1);
	{
		live = bic_r(live, t2);
	}
	if any(&live) {
		let t3 = i957dd3e86c77cd55(l, lid0, live, x0);
		let t4 = splat(2u32);
		x1 = mul_r(t4, t3);
		let t5 = add64(x0, splat64(352u64));
		let t6 = lda_u64(t5, live);
		let t7: [uint32x4_t; 8] = lo(t6);
		let t8 = splat(384u32);
		x2 = add_r(t8, t7);
		let t9 = splat(16u32);
		let t10 = cgt_r(x1, t9);
		let mut t11 = [Z; 8];
		let t12 = and_r(live, t10);
		let t13 = bic_r(live, t10);
		{
			t11 = bsl_r(t12, x1, t11);
		}
		{
			t11 = bsl_r(t13, t9, t11);
		}
		x1 = t11;
		let t14: [uint32x4_t; 8] = lo(x2);
		let t15 = add64(x0, cat_w(t14, [Z; 8]));
		let t16 = [Z; 8];
		sta_u32(t15, live, t16);
		let t17 = splat(4u32);
		let t18 = add_r(x2, t17);
		let t19: [uint32x4_t; 8] = lo(t18);
		let t20 = add64(x0, cat_w(t19, [Z; 8]));
		let t21 = splat(5u32);
		sta_u32(t20, live, t21);
		x3 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			if !(((x3) < (4u32))) { break; }
			let t22: [uint32x4_t; 8] = lo(x2);
			let t23 = add64(x0, cat_w(t22, [Z; 8]));
			let t24 = add64(t23, splat64(8u64));
			let t25 = add64(t24, splat64((((2u32).wrapping_mul(x3)) as u64)));
			let t26 = splat(((0u16) as u32));
			sta_u16(t25, live, t26);
			let t27 = x3;
			x3 = (x3).wrapping_add(1u32);
		}
		let t28 = splat(24u32);
		let t29 = add_r(x2, t28);
		let t30: [uint32x4_t; 8] = lo(t29);
		let t31 = add64(x0, cat_w(t30, [Z; 8]));
		sta_u32(t31, live, x1);
		let t32 = splat(28u32);
		let t33 = add_r(x2, t32);
		let t34: [uint32x4_t; 8] = lo(t33);
		let t35 = add64(x0, cat_w(t34, [Z; 8]));
		sta_u32(t35, live, t16);
		x4 = 0u32;
		let mut t36 = live;
		loop {
			// Lanes part: each its own rounds.
			let t37 = splat(x4);
			let t38 = clt_r(t37, x1);
			t36 = and_r(t36, t38);
			if !(any(&t36)) { break; }
			let t39 = splat(32u32);
			let t40 = add_r(x2, t39);
			let t41 = splat((4u32).wrapping_mul(x4));
			let t42 = add_r(t40, t41);
			let t43: [uint32x4_t; 8] = lo(t42);
			let t44 = add64(x0, cat_w(t43, [Z; 8]));
			sta_u32(t44, t36, t16);
			let t45 = and_r(t36, live);
			let t46 = x4;
			x4 = (x4).wrapping_add(1u32);
		}
		let t47 = splat(32u32);
		let t48 = add_r(x2, t47);
		let t49 = mul_r(t17, x1);
		let t50 = add_r(t48, t49);
		let t51 = sub_r(t50, t8);
		let t52 = add64(x0, splat64(352u64));
		let t53 = cat_w(lo(t51), [Z; 8]);
		sta_u64(t52, live, t53);
		let t54 = add64(x0, splat64(360u64));
		let t55 = cat_w(lo(x2), [Z; 8]);
		sta_u64(t54, live, t55);
		let t56 = add64(x0, splat64(368u64));
		let t57 = splat64(0u64);
		sta_u64(t56, live, t57);
		x5 = t8;
		let mut t58 = live;
		loop {
			// Lanes part: each its own rounds.
			let t59 = clt_r(x5, x2);
			t58 = and_r(t58, t59);
			if !(any(&t58)) { break; }
			let t60 = add_r(x5, t17);
			let t61: [uint32x4_t; 8] = lo(t60);
			let t62 = add64(x0, cat_w(t61, [Z; 8]));
			let t63 = lda_u32(t62, t58);
			let t64 = cle_r(t63, t17);
			let t65: [uint32x4_t; 8] = lo(x5);
			let t66 = add64(x0, cat_w(t65, [Z; 8]));
			let t67 = lda_u32(t66, t58);
			let t68 = splat(4294967295u32);
			let t69 = cne_r(t67, t68);
			let t70 = and_r(t64, t69);
			let t71 = and_r(t58, t70);
			{
				i3cdb25f3f3ce213e(l, lid0, t71, x0, x5);
			}
			let t72 = and_r(t58, live);
			x5 = ib3908c25c50cfd4b(l, lid0, t72, x0, x5);
		}
	}
}

/// `sk_group_steps`.
#[inline(never)]
pub(super) unsafe fn i680200230c354f2a(l: &Launch, lid0: u32, x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 16], x3: u32, mut x4: [uint32x4_t; 8], x5: u32, x6: u32, arg8: *const u8) -> [uint32x4_t; 8] {
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x8, mut x11, mut x13, mut x12_0, mut x14_0, mut x12_4, mut x14_4] = [[Z; 8]; 7];
	let mut live = splat(u32::MAX);
	let mut res = [Z; 8];
	let t0 = [Z; 8];
	x8 = t0;
	x9 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		let t1 = splat(x9);
		let t2 = clt_r(t1, x1);
		if !(any(&t2)) { break; }
		x10 = x5.wrapping_add(x9);
		let t3 = iota(x10);
		let t4 = clt_r(t3, x1);
		let mut t5 = [Z; 8];
		let t6 = mvn_r(t4);
		{
			let t7: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t3[r]));
			let t8: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t3[r]));
			let t9 = cat_w(t7, t8);
			let t10 = add64(x0, t9);
			let t11 = lda_u32(t10, t4);
			t5 = bsl_r(t4, t11, t5);
		}
		{
			t5 = bsl_r(t6, t0, t5);
		}
		x11 = t5;
		let t12 = cne_r(x11, t0);
		let mut t13 = [Z; 8];
		let t14 = mvn_r(t12);
		{
			let t15 = iota(x10.wrapping_add(1u32));
			t13 = bsl_r(t12, t15, t13);
		}
		{
			t13 = bsl_r(t14, t0, t13);
		}
		let t16 = i6d08b2eb681abbbb(l, lid0, t13, x5, x6, arg8);
		let t17 = iota(0u32);
		x12_0 = ld_u32((t16.as_ptr() as *const u8) as *const u8, t17, 8);
		x12_4 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(4) as *const u8, t17, 8);
		let t18 = cne_r(x12_0, t0);
		let mut t19 = [Z; 8];
		let t20 = mvn_r(t18);
		{
			let t21 = splat(1u32);
			let t22 = sub_r(x12_0, t21);
			t19 = bsl_r(t18, t22, t19);
		}
		{
			t19 = bsl_r(t20, x8, t19);
		}
		x13 = t19;
		let t23 = cne_r(x11, t0);
		let mut t24 = [Z; 8];
		let t25 = mvn_r(t23);
		if any(&t23) {
			let t26 = sub_r(t3, x13);
			let t27 = cat_w(lo(t26), [Z; 8]);
			let t28 = ief83681099059989(l, lid0, t23, t27);
			let t29 = cat_w(lo(x11), [Z; 8]);
			let t30 = ief83681099059989(l, lid0, t23, t29);
			let t31 = add_r(t28, t30);
			t24 = bsl_r(t23, t31, t24);
		}
		{
			t24 = bsl_r(t25, t0, t24);
		}
		let t32 = i43b6a1ad53b56a4d(l, lid0, splat(u32::MAX), t24, x5, x6, arg8);
		x14_0 = ld_u32((t32.as_ptr() as *const u8) as *const u8, t17, 8);
		x14_4 = ld_u32((t32.as_ptr() as *const u8).wrapping_add(4) as *const u8, t17, 8);
		let t33 = ne64(x2, splat64(0u64));
		let t34 = cne_r(x11, t0);
		let t35 = and_r(t33, t34);
		{
			let t36 = splat(x3);
			let t37 = add_r(t36, x4);
			let t38 = add_r(t37, x14_0);
			let t39 = sub_r(t3, x13);
			let t40 = cat_w(lo(t39), [Z; 8]);
			let t41 = i6db058e1c7ba1d1b(l, lid0, t35, x2, t38, t40);
			let t42 = cat_w(lo(x11), [Z; 8]);
			let t43 = i6db058e1c7ba1d1b(l, lid0, t35, x2, t41, t42);
		}
		x4 = add_r(x4, x14_4);
		let t44 = cne_r(x12_4, t0);
		if any(&t44) {
			let t45 = splat(1u32);
			x8 = sub_r(x12_4, t45);
		}
		x9 = (x9).wrapping_add(x6);
	}
	res = x4;
	return res;
}

/// `consolidate_segments_items_inner`.
#[inline(never)]
pub(super) unsafe fn i683d6412c783e6a8(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = i3ea8f8bd35ca686b(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `names_of`.
#[inline(never)]
pub(super) unsafe fn i68a2c71d2c5b3d90(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [[u8; 56]; 32] {
	let mut x3 = [[0u8; 56]; 32];
	let mut x2 = [Z; 8];
	let mut live = k;
	let mut res: [[u8; 56]; 32] = [[0u8; 56]; 32];
	if !any(&live) { return res; }
	x2 = i93348e91ec15e7a7(l, lid0, live, x0, x1);
	let t0 = i10aa12d03c3afb1b(l, lid0, live, x0, x1);
	let t1 = words8(live);
	for j in 0..32 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(24)), ((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(56)) as *mut u8, 24); } }
	let t2 = splat(41u32);
	let t3 = ceq_r(x2, t2);
	let t4 = splat(42u32);
	let t5 = ceq_r(x2, t4);
	let t6 = orr_r(t3, t5);
	let t7: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t6[r]));
	let t8 = iota(0u32);
	let t9 = words8(t8);
	stj_u8(live, t7, |j| (((x3.as_mut_ptr() as *const u8)).wrapping_add((49u64) as usize) as *mut u8).add(t9[j] as usize * 56));
	let t10 = ix_on(live, t8);
	let t11 = ld_u8(((x3.as_mut_ptr() as *const u8)).wrapping_add((49u64) as usize) as *const u8, t10, 56);
	let t12 = tst_r(t11, t11);
	let t13 = bic_r(live, t12);
	let mut t14: [uint32x4_t; 8] = t12;
	if any(&t13) {
		let t15 = splat(51u32);
		let t16 = cge_r(x2, t15);
		let t17 = and_r(t13, t16);
		let mut t18: [uint32x4_t; 8] = t16;
		if any(&t17) {
			let t19 = i06a04c27b6371172(l, lid0, t17, x0, x1);
			t18 = bsl_r(t17, t19, t18);
		}
		t14 = bsl_r(t13, t18, t14);
	}
	let t20: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t14[r]));
	let t21 = words8(t8);
	stj_u8(live, t20, |j| (((x3.as_mut_ptr() as *const u8)).wrapping_add((48u64) as usize) as *mut u8).add(t21[j] as usize * 56));
	let t22 = i9cf99b077f32a36c(l, lid0, live, x0, x1, ((x3.as_mut_ptr() as *const u8)).wrapping_add((24u64) as usize), 0u32);
	let t23: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t22[r]));
	let t24 = words8(t8);
	stj_u8(live, t23, |j| (((x3.as_mut_ptr() as *const u8)).wrapping_add((50u64) as usize) as *mut u8).add(t24[j] as usize * 56));
	for j in 0..32 { { res[j] = (((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(56)) as *const [u8; 56]).read_unaligned(); } }
	return res;
}

/// `rel_continue_far`.
#[inline(never)]
pub(super) unsafe fn i68d3929c0d4545d6(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8], x4: [uint32x4_t; 8]) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(8u32);
	let t1 = add_r(x1, t0);
	let t2: [uint32x4_t; 8] = lo(t1);
	let t3 = add64(x0, cat_w(t2, [Z; 8]));
	sta_u32(t3, live, x4);
	let t4 = splat(208u32);
	let t5 = add_r(x1, t4);
	let t6: [uint32x4_t; 8] = lo(t5);
	let t7 = add64(x0, cat_w(t6, [Z; 8]));
	sta_u32(t7, live, x2);
	let t8 = splat(144u32);
	let t9 = add_r(x1, t8);
	let t10: [uint32x4_t; 8] = lo(t9);
	let t11 = add64(x0, cat_w(t10, [Z; 8]));
	let t12 = cat_w(lo(x3), [Z; 8]);
	sta_u64(t11, live, t12);
	let t13 = splat(4u32);
	let t14 = add_r(x1, t13);
	let t15: [uint32x4_t; 8] = lo(t14);
	let t16 = add64(x0, cat_w(t15, [Z; 8]));
	let t17 = lda_u32(t16, live);
	let t18 = splat(82u32);
	let t19 = orr_r(t17, t18);
	sta_u32(t16, live, t19);
}

/// `atom_is`.
#[inline(never)]
pub(super) unsafe fn i68e4a083831a1a80(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16], x2b: *const u8, x2i: u32) -> [uint32x4_t; 8] {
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
	x6 = ld_u32((x2b).wrapping_add((8u64) as usize) as *const u8, t14, 32);
	let mut t15 = live;
	loop {
		// Lanes part: each its own rounds.
		let t16 = i2c1faffbd69db481(l, lid0, t15, x2b, x2i, &mut x6, &mut x7);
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

/// `state_layers`.
#[inline(never)]
pub(super) unsafe fn i69470ab68bd773ee(l: &Launch, lid0: u32, arg0: *const u8, x1: u32, x2b: *const u8, x2i: u32) -> u32 {
	let mut x3: u32 = 0;
	let mut x4 = [Z; 8];
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	x3 = 0u32;
	x4 = splat(x1);
	loop {
		// Rounds of one condition: every lane goes on.
		let t0 = splat(4294967295u32);
		let t1 = cne_r(x4, t0);
		let t2 = splat(if ((x3) < (65u32)) { u32::MAX } else { 0 });
		let t3 = and_r(t1, t2);
		if !(any(&t3)) { break; }
		let t4 = x3;
		x3 = (x3).wrapping_add(1u32);
		let t5 = splat64(((arg0) as usize as u64));
		let t6 = if8422deec4cd9356(l, lid0, splat(u32::MAX), t5, x4);
		for j in 0..32 { { core::ptr::copy(((t6.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(64)), ((x2b).wrapping_add(((((t4) as u64)).wrapping_mul(64u64)) as usize) as *const u8).wrapping_add((((x2i).wrapping_add(j as u32)) as usize).wrapping_mul(4160)) as *mut u8, 64); } }
		let t7 = iota(x2i);
		x4 = ld_u32(((x2b).wrapping_add((((((x3).wrapping_sub(1u32)) as u64)).wrapping_mul(64u64)) as usize)).wrapping_add((40u64) as usize) as *const u8, t7, 4160);
	}
	res = x3;
	return res;
}

/// `src_of`.
#[inline(never)]
pub(super) unsafe fn i6a028b45a56b99f1(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: bool) -> [[u8; 40]; 32] {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x4_0: *const u8 = core::ptr::null();
	let mut x5_0: u32 = 0;
	let mut x5_4: u32 = 0;
	let mut x5_8: u32 = 0;
	let mut x4_24: u32 = 0;
	let mut x4_28: u32 = 0;
	let mut x4_32: u32 = 0;
	let [mut x6, mut x4_36] = [[Z; 8]; 2];
	let [mut x4_8, mut x4_16] = [[Z; 16]; 2];
	let mut live = k;
	let mut res: [[u8; 40]; 32] = [[0u8; 40]; 32];
	if !any(&live) { return res; }
	x4_0 = arg0;
	if x3 {
		let t0 = splat64(((arg0) as usize as u64));
		let t1 = splat((x1.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x4_8 = i335cdf2d5e145d93(l, lid0, live, t0, t1);
		let t2 = addrs_w(x4_8, live);
		let t3 = add64(x4_8, splat64(344u64));
		let t4: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((344u64) as u64 as usize));
		x4_16 = t3;
		let t5 = addrs_w(x4_16, live);
		x4_32 = (x2 as *const u32).read_unaligned();
		x4_36 = i2a3b7ca4d8c93477(l, lid0, live, x4_8);
		x4_24 = 4294967295u32;
		x4_28 = 0u32;
		let mut t6 = [[0u8; 40]; 32];
		let t7 = words16(x4_8);
		let t8 = words16(x4_16);
		let t9 = words8(x4_36);
		for j in 0..32 { (t6[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x4_0); (t6[j].as_mut_ptr().add(8) as *mut *const u8).write_unaligned((((t7[32 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8)); (t6[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned((((t8[32 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8)); (t6[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(x4_24); (t6[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x4_28); (t6[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x4_32); (t6[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t9[j]); }
		for j in 0..32 { { res[j] = (((t6.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(40)) as *const [u8; 40]).read_unaligned(); } }
		return res;
	}
	x5_0 = (x2 as *const u32).read_unaligned();
	x5_4 = (x2.wrapping_add(4) as *const u32).read_unaligned();
	x5_8 = (x2.wrapping_add(8) as *const u32).read_unaligned();
	x4_8 = splat64(0u64);
	let t10 = addrs_w(x4_8, live);
	x4_24 = x5_0;
	x4_28 = x5_4;
	x4_32 = x5_8;
	let t11 = splat64(((arg0) as usize as u64));
	let t12 = splat(x5_0);
	let t13 = i335cdf2d5e145d93(l, lid0, live, t11, t12);
	x4_16 = add64(t13, splat64(424u64));
	let t14 = addrs_w(x4_16, live);
	x4_36 = [Z; 8];
	x6 = splat(x5_0);
	x7 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x7) < (x5_4))) { break; }
		let t15 = splat64(((arg0) as usize as u64));
		let t16 = if8422deec4cd9356(l, lid0, live, t15, x6);
		let t17 = iota(0u32);
		let t18 = ix_on(live, t17);
		let t19 = ld_u32(((t16.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t18, 64);
		let t20 = ix_on(live, t17);
		let t21 = ld_u32(((t16.as_ptr() as *const u8)).wrapping_add((32u64) as usize) as *const u8, t20, 64);
		let t22 = sub_r(t19, t21);
		let t23 = ieade5784f75a55bf(l, lid0, live, (t16.as_ptr() as *const u8), 0u32);
		let t24 = add_r(t22, t23);
		x4_36 = add_r(x4_36, t24);
		let t25 = ix_on(live, t17);
		x6 = ld_u32(((t16.as_ptr() as *const u8)).wrapping_add((40u64) as usize) as *const u8, t25, 64);
		let t26 = x7;
		x7 = (x7).wrapping_add(1u32);
	}
	let mut t27 = [[0u8; 40]; 32];
	let t28 = words16(x4_8);
	let t29 = words16(x4_16);
	let t30 = words8(x4_36);
	for j in 0..32 { (t27[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x4_0); (t27[j].as_mut_ptr().add(8) as *mut *const u8).write_unaligned((((t28[32 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8)); (t27[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned((((t29[32 + j] as u64) << 32 | t29[j] as u64) as usize as *const u8)); (t27[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(x4_24); (t27[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x4_28); (t27[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x4_32); (t27[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t30[j]); }
	for j in 0..32 { { res[j] = (((t27.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(40)) as *const [u8; 40]).read_unaligned(); } }
	return res;
}

/// `merge_ranks_items_inner`.
#[inline(never)]
pub(super) unsafe fn i6ab0e67db90b0172(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = i304b9f6f8ca5b381(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `rel_own`.
#[inline(always)]
pub(super) unsafe fn i6b54f6785999debc(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = splat(40u32);
	let t1 = add_r(x1, t0);
	let t2 = cat_w(lo(t1), [Z; 8]);
	res = idb9d60b620bcb90c(l, lid0, live, x0, t2, x2, x3);
	return res;
}

/// `square_map_inner`.
#[inline(never)]
pub(super) unsafe fn i6b968af1278d204b(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let [mut x7, mut x9] = [[Z; 8]; 2];
	let [mut x10, mut x11, mut x12, mut x13] = [[Z; 16]; 4];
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
		let t10 = splat64(((arg0) as usize as u64));
		let t11 = splat((arg1.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x10 = if7427150a26a82ee(l, lid0, live, t10, t11);
		let t12 = addrs_w(x10, live);
		let t13 = splat64(((arg0) as usize as u64));
		let t14 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x11 = if7427150a26a82ee(l, lid0, live, t13, t14);
		let t15 = addrs_w(x11, live);
		let t16 = add64(x10, splat64(328u64));
		let t17: [usize; 32] = core::array::from_fn(|j| t12[j].wrapping_add((328u64) as u64 as usize));
		x12 = ldj_u64(|j| (t17[j] as *const u8) as *const u8);
		let t18 = mul64(splat64(8u64), x12);
		let t19 = add64(splat64(16u64), t18);
		let t20 = add64(x11, splat64(320u64));
		let t21: [usize; 32] = core::array::from_fn(|j| t15[j].wrapping_add((320u64) as u64 as usize));
		sta_u64(t20, live, t19);
		let t22 = add64(x11, splat64(328u64));
		let t23: [usize; 32] = core::array::from_fn(|j| t15[j].wrapping_add((328u64) as u64 as usize));
		sta_u64(t22, live, x12);
		let t24 = add64(x10, splat64(336u64));
		let t25: [usize; 32] = core::array::from_fn(|j| t12[j].wrapping_add((336u64) as u64 as usize));
		let t26: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<3>(x9[r]));
		let t27: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<29>(x9[r]));
		let t28 = cat_w(t26, t27);
		let t29 = add64(t24, t28);
		x13 = lda_u64(t29, live);
		let t30 = mul64(x13, x13);
		let t31 = add64(x11, splat64(336u64));
		let t32: [usize; 32] = core::array::from_fn(|j| t15[j].wrapping_add((336u64) as u64 as usize));
		let t33: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<3>(x9[r]));
		let t34: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<29>(x9[r]));
		let t35 = cat_w(t33, t34);
		let t36 = add64(t31, t35);
		sta_u64(t36, live, t30);
	}
}

/// `state_get`.
#[inline(always)]
pub(super) unsafe fn i6bbbc0db070e134c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = i2f10dfb0c9cfc788(l, lid0, live, x0, x1, x2);
	let t1 = if8422deec4cd9356(l, lid0, live, x0, t0);
	res = i8472aaf2028e7d63(l, lid0, live, (t1.as_ptr() as *const u8), 0u32, x2, x3);
	return res;
}

/// `clif_f16_view`.
#[inline(always)]
pub(super) unsafe fn i6c6c446851864115(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = (((((x2).checked_div(4u32).unwrap_or(0)) as u64)).wrapping_mul(4u64)) as usize;
	res = (*((*x1)[t0 / 8].as_mut_ptr().add((t0 % 8 / 4) * 8) as *mut [uint32x4_t; 8]));
	return res;
}

/// `merge_xpasses_again_inner`.
#[inline(never)]
pub(super) unsafe fn i6c9e0da109ee5b7f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = [Z; 8];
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
			let mut t4 = live;
			loop {
				// Lanes part: each its own rounds.
				let t5 = splat(if ((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned())) { u32::MAX } else { 0 });
				t4 = and_r(t4, t5);
				if !(any(&t4)) { break; }
				let mut t6 = [Z; 8];
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t7: bool = (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32));
				if !t7 {
					t7 = i1cf5822ae9a62d6d(l, lid0, t4, x9);
				}
				if t7 {
					ib0c3144fc9ed2ef8(l, lid0, t4, x8, x3, t1);
					t6 = orr_r(t6, t4);
				}
				let t8: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t4[r], live[r]), t6[r]));
				if any(&t8) {
					let t9: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t11: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t12: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					x10 = icd1ad1738d40bd19(l, lid0, t4, arg0, t9, t10, x3, t11, t12);
					let mut t13 = [Z; 8];
					let t14 = and_r(t4, x10);
					let t15 = bic_r(t4, x10);
					{
						let t16 = splat(1u32);
						t13 = bsl_r(t14, t16, t13);
					}
					{
						t13 = bsl_r(t15, t1, t13);
					}
					let t17 = bits(&t4);
					if t17 != 0 {
					    let j = 31 - t17.leading_zeros() as usize;
					    (x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t13)[j]);
					}
					let t18 = and_r(x10, t4);
					if any(&t18) {
						if any(&t4) { (x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32)); }
					}
					let mut t19 = [Z; 8];
					let t20 = and_r(t4, x10);
					let t21 = bic_r(t4, x10);
					if any(&t20) {
						let t22: [uint32x4_t; 8];
						let t23 = bits(&t20);
						if t23.count_ones() <= 2 {
							let mut t24 = [0u32; 32];
							let mut t25 = t23;
							while t25 != 0 {
								let j = t25.trailing_zeros() as usize;
								t25 &= t25 - 1;
								let t26: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
								let t27: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
								let t28: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
								let t29: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
								let t30 = ide21871ddd86c050(l, lid0, splat(u32::MAX), arg0, t26, t27, x3, t28, t29);
								t24[j] = vgetq_lane_u32::<0>(t30[0]);
							}
							t22 = regs8(t24);
						} else {
							let t31: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
							let t32: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
							let t33: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t34: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							t22 = ide21871ddd86c050(l, lid0, t20, arg0, t31, t32, x3, t33, t34);
						}
						t19 = bsl_r(t20, t22, t19);
					}
					{
						t19 = bsl_r(t21, t1, t19);
					}
					ib0c3144fc9ed2ef8(l, lid0, t4, x8, x3, t19);
				}
				let t35 = and_r(t4, live);
				let t36 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			ia8785de5dfb9ce94(l, lid0, live, arg5, x3);
		}
	}
}

/// `ukl_tg_exclusive_max`.
#[inline(never)]
pub(super) unsafe fn i6d08b2eb681abbbb(l: &Launch, lid0: u32, x0: [uint32x4_t; 8], x1: u32, x2: u32, arg8: *const u8) -> [[u8; 8]; 32] {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15_4: u32 = 0;
	let [mut x7, mut x9, mut x10, mut x15_0] = [[Z; 8]; 4];
	let mut live = splat(u32::MAX);
	let mut res: [[u8; 8]; 32] = [[0u8; 8]; 32];
	x4 = (x1 & 31u32);
	x5 = (x1 >> 5);
	x6 = (x2).checked_div(32u32).unwrap_or(0);
	x7 = x0;
	x8 = 1u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x8) < (32u32))) { break; }
		x9 = ie1c7fb03cd3b9ffd(l, lid0, splat(u32::MAX), x7, x8);
		let t0 = cgt_r(x9, x7);
		let t1 = iota(x4);
		let t2 = splat(x8);
		let t3 = cge_r(t1, t2);
		let t4 = and_r(t3, t0);
		{
			x7 = bsl_r(t4, x9, x7);
		}
		x8 = (x8).wrapping_shl((1u32) as u32);
	}
	x10 = ie1c7fb03cd3b9ffd(l, lid0, splat(u32::MAX), x7, 1u32);
	if (((x4) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 31))) {
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t5 = iota(x4);
		let t6 = [Z; 8];
		let t7 = ceq_r(t5, t6);
		let t8 = and_r(live, t7);
		{
			x10 = bsl_r(t8, t6, x10);
		}
	}
	if (((x4) as u64 + 31) <= u32::MAX as u64 && (((31u32) as u64) < ((x4) as u64) || ((31u32) as u64) > ((x4) as u64 + 31))) {
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t9 = iota(x4);
		let t10 = splat(31u32);
		let t11 = ceq_r(t9, t10);
		let t12 = and_r(live, t11);
		{
			let t13 = bits(&t12);
			if t13 != 0 {
			    let j = 31 - t13.leading_zeros() as usize;
			    (arg8.wrapping_add((((x5) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(x7)[j]);
			}
		}
	}
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	x11 = 0u32;
	x12 = 0u32;
	x13 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x13) < (x6))) { break; }
		x14 = (arg8.wrapping_add((((x13) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		let mut t14: bool = ((x13) < (x5));
		if t14 {
			t14 = ((x14) > (x11));
		}
		if t14 {
			x11 = x14;
		}
		if ((x14) > (x12)) {
			x12 = x14;
		}
		let t15 = x13;
		x13 = (x13).wrapping_add(1u32);
	}
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	let t16 = splat(x11);
	let t17 = cgt_r(t16, x10);
	let mut t18 = [Z; 8];
	let t19 = mvn_r(t17);
	{
		let t20 = splat(x11);
		t18 = bsl_r(t17, t20, t18);
	}
	{
		t18 = bsl_r(t19, x10, t18);
	}
	x15_0 = t18;
	x15_4 = x12;
	let mut t21 = [[0u8; 8]; 32];
	let t22 = words8(x15_0);
	for j in 0..32 { (t21[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t22[j]); (t21[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(x15_4); }
	for j in 0..32 { { res[j] = (((t21.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
	return res;
}

/// `consolidate_place_items_inner`.
#[inline(never)]
pub(super) unsafe fn i6d142c06d7959de0(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = i8c4137f3739dcb67(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `rr_entry`.
#[inline(never)]
pub(super) unsafe fn i6d7e42dec22524fa(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = (*x0)[1];
	let t1 = iad81d0833781dc49(l, lid0, live, t0, &mut (*((*x0)[4..].as_mut_ptr() as *mut [[uint32x4_t; 16]; 21])), x1);
	let t2 = splat(4u32);
	let t3 = mul_r(t2, t1);
	let t4 = splat(336u32);
	let t5 = add_r(t4, t3);
	let t6: [uint32x4_t; 8] = lo(t5);
	let t7 = add64((*x0)[3], cat_w(t6, [Z; 8]));
	res = lda_u32(t7, live);
	return res;
}

/// `sk_vput`.
#[inline(never)]
pub(super) unsafe fn i6db058e1c7ba1d1b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], mut x1: [uint32x4_t; 8], mut x2: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = ge64(x2, splat64(128u64));
		t0 = and_r(t0, t1);
		if !(any(&t0)) { break; }
		let t2 = orr_r(x2, splat64(128u64));
		let t3: [uint32x4_t; 8] = lo(t2);
		let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t3[r], vdupq_n_u32(255)));
		let t5 = x1;
		x1 = sub_r(x1, t0);
		let t6: [uint32x4_t; 8] = lo(t5);
		let t7 = add64(x0, cat_w(t6, [Z; 8]));
		sta_u8(t7, t0, t4);
		let t8 = and_r(t0, live);
		let t9 = shr64(x2, ((7u64) as u32));
		x2 = bsl_w(t8, t9, x2);
	}
	let t10: [uint32x4_t; 8] = lo(x2);
	let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t10[r], vdupq_n_u32(255)));
	let t12 = splat(1u32);
	let t13 = add_r(x1, t12);
	let t14 = x1;
	x1 = t13;
	let t15: [uint32x4_t; 8] = lo(t14);
	let t16 = add64(x0, cat_w(t15, [Z; 8]));
	sta_u8(t16, live, t11);
	res = x1;
	return res;
}

/// `consolidate_places_inner`.
#[inline(never)]
pub(super) unsafe fn i6df330ec7bf3bce0(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x7, mut x9, mut x14] = [[Z; 8]; 3];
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
		let t34 = ix_on(live, t14);
		let t35 = ld_u32(((t31.as_ptr() as *const u8)).wrapping_add((24u64) as usize) as *const u8, t34, 40);
		let t36 = ix_on(live, t14);
		let t37 = ld_u32(((t31.as_ptr() as *const u8)).wrapping_add((28u64) as usize) as *const u8, t36, 40);
		x14 = i2f55bcabb67d7702(l, lid0, live, t33, t1, t35, t37);
		let t38 = i8f5c2dc3a8947b95(l, lid0, live, (t17.as_ptr() as *const u8), 0u32);
		let t39 = clt_r(x9, t38);
		let t40 = and_r(live, t39);
		if any(&t40) {
			i9f440fdd20eded32(l, lid0, t40, (t10.as_ptr() as *const u8), 0u32, (t17.as_ptr() as *const u8), 0u32, x12, x9);
		}
		let t41 = i59cad0beffe4ce0c(l, lid0, live, (t10.as_ptr() as *const u8), 0u32);
		let t42 = ix_on(live, t14);
		let t43 = ld_u32((t41.as_ptr() as *const u8) as *const u8, t42, 184);
		let t44 = i700a268a2eaa4296(l, lid0, live, (t17.as_ptr() as *const u8), 0u32);
		let t45 = mul_r(t43, t44);
		let t46 = clt_r(x9, t45);
		let t47 = and_r(live, t46);
		if any(&t47) {
			let t48 = i1f937ad230ade49f(l, lid0, t47, (t10.as_ptr() as *const u8), 0u32, x12);
			ibb8569faf2525908(l, lid0, t47, x12, (t31.as_ptr() as *const u8), 0u32, (t48.as_ptr() as *const u8), 0u32, x14, x9);
		}
		let t49 = i59cad0beffe4ce0c(l, lid0, live, (t10.as_ptr() as *const u8), 0u32);
		let t50 = ix_on(live, t14);
		let t51 = ld_u32((t49.as_ptr() as *const u8) as *const u8, t50, 184);
		let t52 = i1f937ad230ade49f(l, lid0, live, (t10.as_ptr() as *const u8), 0u32, x12);
		let t53 = ix_on(live, t14);
		let t54 = ld_u32(((t52.as_ptr() as *const u8)).wrapping_add((196u64) as usize) as *const u8, t53, 200);
		let t55 = splat(1u32);
		let t56 = add_r(t54, t55);
		let t57 = mul_r(t51, t56);
		let t58 = clt_r(x9, t57);
		let t59 = and_r(live, t58);
		if any(&t59) {
			let t60 = i1f937ad230ade49f(l, lid0, t59, (t10.as_ptr() as *const u8), 0u32, x12);
			i66cdf4765abefeca(l, lid0, t59, x12, (t31.as_ptr() as *const u8), 0u32, (t60.as_ptr() as *const u8), 0u32, x14, x9);
		}
	}
}

/// `merge_places_inner`.
#[inline(never)]
pub(super) unsafe fn i6df8a09bb3787cb9(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x7, mut x9, mut x14] = [[Z; 8]; 3];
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
		let t10 = ia2aa659e5846d98b(l, lid0, live, arg0, arg1, arg2, ((0i32) != 0));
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
		let t22 = splat((arg1.wrapping_add((2u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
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
		let t34 = ix_on(live, t14);
		let t35 = ld_u32(((t31.as_ptr() as *const u8)).wrapping_add((24u64) as usize) as *const u8, t34, 40);
		let t36 = ix_on(live, t14);
		let t37 = ld_u32(((t31.as_ptr() as *const u8)).wrapping_add((28u64) as usize) as *const u8, t36, 40);
		x14 = i2f55bcabb67d7702(l, lid0, live, t33, t1, t35, t37);
		let t38 = i8f5c2dc3a8947b95(l, lid0, live, (t17.as_ptr() as *const u8), 0u32);
		let t39 = clt_r(x9, t38);
		let t40 = and_r(live, t39);
		if any(&t40) {
			i9f440fdd20eded32(l, lid0, t40, (t10.as_ptr() as *const u8), 0u32, (t17.as_ptr() as *const u8), 0u32, x12, x9);
		}
		let t41 = i59cad0beffe4ce0c(l, lid0, live, (t10.as_ptr() as *const u8), 0u32);
		let t42 = ix_on(live, t14);
		let t43 = ld_u32((t41.as_ptr() as *const u8) as *const u8, t42, 184);
		let t44 = i700a268a2eaa4296(l, lid0, live, (t17.as_ptr() as *const u8), 0u32);
		let t45 = mul_r(t43, t44);
		let t46 = clt_r(x9, t45);
		let t47 = and_r(live, t46);
		if any(&t47) {
			let t48 = i1f937ad230ade49f(l, lid0, t47, (t10.as_ptr() as *const u8), 0u32, x12);
			ibb8569faf2525908(l, lid0, t47, x12, (t31.as_ptr() as *const u8), 0u32, (t48.as_ptr() as *const u8), 0u32, x14, x9);
		}
		let t49 = i59cad0beffe4ce0c(l, lid0, live, (t10.as_ptr() as *const u8), 0u32);
		let t50 = ix_on(live, t14);
		let t51 = ld_u32((t49.as_ptr() as *const u8) as *const u8, t50, 184);
		let t52 = i1f937ad230ade49f(l, lid0, live, (t10.as_ptr() as *const u8), 0u32, x12);
		let t53 = ix_on(live, t14);
		let t54 = ld_u32(((t52.as_ptr() as *const u8)).wrapping_add((196u64) as usize) as *const u8, t53, 200);
		let t55 = splat(1u32);
		let t56 = add_r(t54, t55);
		let t57 = mul_r(t51, t56);
		let t58 = clt_r(x9, t57);
		let t59 = and_r(live, t58);
		if any(&t59) {
			let t60 = i1f937ad230ade49f(l, lid0, t59, (t10.as_ptr() as *const u8), 0u32, x12);
			i66cdf4765abefeca(l, lid0, t59, x12, (t31.as_ptr() as *const u8), 0u32, (t60.as_ptr() as *const u8), 0u32, x14, x9);
		}
	}
}

/// `clif_f16_length`.
#[inline(always)]
pub(super) unsafe fn i6e3fb49af8f703a8(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = i7333baa1428770ba(l, lid0, live, x0, &mut (*x1), 2u32, x2);
	res = lo(t0);
	return res;
}

/// `layer_get`.
#[inline(never)]
pub(super) unsafe fn i6e62020662508cc3(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(56u64));
	let t1 = lda_u64(t0, live);
	if06e3cdc13152cc3(l, lid0, live, t1, 1u32);
	let t2 = lda_u64(x0, live);
	res = i29bf871469ed5a6c(l, lid0, live, t2, x1, x2);
	return res;
}

/// `stat_items`.
#[inline(never)]
pub(super) unsafe fn i6e6b453e20e54496(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(((x0b).wrapping_add((12u64) as usize)).wrapping_add(((0u64).wrapping_mul(4u64)) as usize) as *const u8, t1, 36);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(((x0b).wrapping_add((24u64) as usize)).wrapping_add(((0u64).wrapping_mul(4u64)) as usize) as *const u8, t3, 36);
	let t5 = mul_r(t2, t4);
	let t6 = ix_on(live, t0);
	let t7 = ld_u32(((x0b).wrapping_add((12u64) as usize)).wrapping_add(((1u64).wrapping_mul(4u64)) as usize) as *const u8, t6, 36);
	let t8 = ix_on(live, t0);
	let t9 = ld_u32(((x0b).wrapping_add((24u64) as usize)).wrapping_add(((1u64).wrapping_mul(4u64)) as usize) as *const u8, t8, 36);
	let t10 = mul_r(t7, t9);
	let t11 = add_r(t5, t10);
	let t12 = ix_on(live, t0);
	let t13 = ld_u32(((x0b).wrapping_add((12u64) as usize)).wrapping_add(((2u64).wrapping_mul(4u64)) as usize) as *const u8, t12, 36);
	let t14 = ix_on(live, t0);
	let t15 = ld_u32(((x0b).wrapping_add((24u64) as usize)).wrapping_add(((2u64).wrapping_mul(4u64)) as usize) as *const u8, t14, 36);
	let t16 = mul_r(t13, t15);
	res = add_r(t11, t16);
	return res;
}

/// `kill_less`.
#[inline(never)]
pub(super) unsafe fn i6ea70dedc8a0a76c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x3, mut x4, mut x5, mut x6] = [[Z; 8]; 4];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 16);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32((x0b).wrapping_add((8u64) as usize) as *const u8, t3, 16);
	let t5 = splat(4u32);
	let t6 = mul_r(t5, x1);
	let t7 = add_r(t4, t6);
	let t8: [uint32x4_t; 8] = lo(t7);
	let t9 = add64(t2, cat_w(t8, [Z; 8]));
	x3 = lda_u32(t9, live);
	let t10 = ix_on(live, t0);
	let t11 = ld_u64(x0b as *const u8, t10, 16);
	let t12 = ix_on(live, t0);
	let t13 = ld_u32((x0b).wrapping_add((8u64) as usize) as *const u8, t12, 16);
	let t14 = mul_r(t5, x2);
	let t15 = add_r(t13, t14);
	let t16: [uint32x4_t; 8] = lo(t15);
	let t17 = add64(t11, cat_w(t16, [Z; 8]));
	x4 = lda_u32(t17, live);
	let t18 = cne_r(x3, x4);
	let t19 = and_r(live, t18);
	{
		let t20 = clt_r(x3, x4);
		res = bsl_r(t19, t20, res);
		live = bic_r(live, t19);
	}
	if any(&live) {
		let t21 = ix_on(live, t0);
		let t22 = ld_u64(x0b as *const u8, t21, 16);
		let t23 = ix_on(live, t0);
		let t24 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t23, 16);
		let t25 = mul_r(t5, x1);
		let t26 = add_r(t24, t25);
		let t27: [uint32x4_t; 8] = lo(t26);
		let t28 = add64(t22, cat_w(t27, [Z; 8]));
		x5 = lda_u32(t28, live);
		let t29 = ix_on(live, t0);
		let t30 = ld_u64(x0b as *const u8, t29, 16);
		let t31 = ix_on(live, t0);
		let t32 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t31, 16);
		let t33 = mul_r(t5, x2);
		let t34 = add_r(t32, t33);
		let t35: [uint32x4_t; 8] = lo(t34);
		let t36 = add64(t30, cat_w(t35, [Z; 8]));
		x6 = lda_u32(t36, live);
		let t37 = cne_r(x5, x6);
		let t38 = and_r(live, t37);
		{
			let t39 = clt_r(x5, x6);
			res = bsl_r(t38, t39, res);
			live = bic_r(live, t38);
		}
		if any(&live) {
			let t40 = clt_r(x1, x2);
			res = bsl_r(live, t40, res);
			live = bic_r(live, live);
		}
	}
	res
}

/// `delta_touch`.
#[inline(always)]
pub(super) unsafe fn i6ec9e45baf2c6f17(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u32) {
	let mut live = k;
	let t0 = ne64(x0, splat64(0u64));
	let t1 = and_r(t0, live);
	if any(&t1) {
		let t2 = splat(x1);
		let t3 = i4495698c5e742f9c(l, lid0, live, x0, t2);
	}
}

/// `text_utf8`.
#[inline(never)]
pub(super) unsafe fn i6f2a6b6b49b16ad8(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat(128u32);
	let t1 = clt_r(x0, t0);
	let t2 = and_r(live, t1);
	if any(&t2) {
		(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t2, x0, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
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
			(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t6, t14, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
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
				(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t18, t31, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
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
				(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, t50, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
				let t51 = splat(4u32);
				res = bsl_r(live, t51, res);
				live = bic_r(live, live);
			}
		}
	}
	res
}

