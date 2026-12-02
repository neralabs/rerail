//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `text_hex`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i44b6451f94dd9343(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, mut x1: R<1>, x2: R<1>) -> R<1> {
	let [mut x4, mut x5] = [Z1; 2];
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0: R<1> = R([vcltq_u32(x1[0], x2[0])]);
	let t1: R<1> = R([x1[0]]);
	let t2 = x0 + cat_w(t1, Z1);
	let t3 = lda_u8(t2, live);
	let t4 = splat(43i32 as u32);
	let t5: R<1> = R([vceqq_u32(t3[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(t0[0], t5[0])]);
	let t7: R<1> = R([vandq_u32(live[0], t6[0])]);
	{
		let t8 = x1;
		x1 = R([vsubq_u32(x1[0], t7[0])]);
	}
	let t9: R<1> = R([vceqq_u32(x1[0], x2[0])]);
	let t10: R<1> = R([vandq_u32(live[0], t9[0])]);
	{
		let t11 = splat(4294967295u32);
		res = R([vbslq_u32(t10[0], t11[0], res[0])]);
		live = R([vbicq_u32(live[0], t10[0])]);
	}
	if any(&live) {
		x3 = splat64(0u64);
		let mut t12 = live;
		loop {
			let t13: R<1> = R([vcltq_u32(x1[0], x2[0])]);
			t12 = R([vandq_u32(t12[0], t13[0])]);
			if !any(&t12) { break; }
			let t14: R<1> = R([x1[0]]);
			let t15 = x0 + cat_w(t14, Z1);
			x4 = lda_u8(t15, t12);
			let t16 = splat(48u32);
			let t17: R<1> = R([vsubq_u32(x4[0], t16[0])]);
			let t18 = splat(10u32);
			let t19: R<1> = R([vcltq_u32(t17[0], t18[0])]);
			let mut t20 = Z1;
			let t21: R<1> = R([vandq_u32(t12[0], t19[0])]);
			let t22: R<1> = R([vbicq_u32(t12[0], t19[0])]);
			{
				let t23: R<1> = R([vsubq_u32(x4[0], t16[0])]);
				t20 = R([vbslq_u32(t21[0], t23[0], t20[0])]);
			}
			{
				let t24 = splat(32u32);
				let t25: R<1> = R([vorrq_u32(x4[0], t24[0])]);
				let t26 = splat(97u32);
				let t27: R<1> = R([vsubq_u32(t25[0], t26[0])]);
				let t28 = splat(6u32);
				let t29: R<1> = R([vcltq_u32(t27[0], t28[0])]);
				let mut t30 = Z1;
				let t31: R<1> = R([vandq_u32(t22[0], t29[0])]);
				let t32: R<1> = R([vbicq_u32(t22[0], t29[0])]);
				{
					let t33: R<1> = R([vorrq_u32(x4[0], t24[0])]);
					let t34: R<1> = R([vsubq_u32(t33[0], t26[0])]);
					let t35: R<1> = R([vaddq_u32(t34[0], t18[0])]);
					t30 = R([vbslq_u32(t31[0], t35[0], t30[0])]);
				}
				{
					let t36 = splat(16u32);
					t30 = R([vbslq_u32(t32[0], t36[0], t30[0])]);
				}
				t20 = R([vbslq_u32(t22[0], t30[0], t20[0])]);
			}
			x5 = t20;
			let t37 = splat(16u32);
			let t38: R<1> = R([vceqq_u32(x5[0], t37[0])]);
			let t39: R<1> = R([vandq_u32(t12[0], t38[0])]);
			{
				let t40 = splat(4294967295u32);
				res = R([vbslq_u32(t39[0], t40[0], res[0])]);
				live = R([vbicq_u32(live[0], t39[0])]);
			}
			let t41: R<1> = R([vandq_u32(t12[0], live[0])]);
			if any(&t41) {
				let t42 = x3 * splat64(16u64);
				let t43: R<1> = R([x5[0]]);
				let t44 = t42 + cat_w(t43, Z1);
				x3 = R(core::array::from_fn(|r| vbslq_u32(t41[0], t44[r], x3[r])));
				let t45 = lt64(splat64(4294967295u64), x3);
				let t46: R<1> = R([vandq_u32(t41[0], t45[0])]);
				{
					let t47 = splat(4294967295u32);
					res = R([vbslq_u32(t46[0], t47[0], res[0])]);
					live = R([vbicq_u32(live[0], t46[0])]);
				}
			}
			let t48: R<1> = R([vandq_u32(t12[0], live[0])]);
			let t49 = splat(1u32);
			let t50: R<1> = R([vaddq_u32(x1[0], t49[0])]);
			let t51 = x1;
			x1 = t50;
			t12 = R([vandq_u32(t12[0], live[0])]);
		}
		if any(&live) {
			let t52: R<1> = R([x3[0]]);
			res = R([vbslq_u32(live[0], t52[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `ukl_atomic_max`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i44b6f6fa60418a4c(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
	let t1 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
	let mut t2 = [0u32; 8];
	let t3 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t3[j] != 0 { t2[j] = AtomicU32::from_ptr((((t0[8 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32).fetch_max(t1[j] as u32, Relaxed) as u32; } }
	return res;
}

/// `work_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i44d0312f3f0ca9ca(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> [u8; 64] {
	let mut x3: u32 = 0;
	let mut x2_0: *const u8 = core::ptr::null();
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
	let mut x2_48: u32 = 0;
	let mut x2_52: u32 = 0;
	let mut x2_56: u32 = 0;
	let mut x2_60: u32 = 0;
	let mut live = k;
	let mut res: [u8; 64] = [0u8; 64];
	if !any(&live) { return res; }
	let t0 = i90a502af94061c4f(l, lid0, live, 560u32);
	x2_0 = x0.wrapping_add((t0 as u64) as usize);
	x2_8 = x1;
	x2_12 = x1.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
	x3 = 64u32;
	x2_16 = x3;
	x3 = i90a502af94061c4f(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1)));
	x2_20 = x3;
	x3 = i90a502af94061c4f(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1)));
	x2_24 = x3;
	x3 = i90a502af94061c4f(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1)));
	x2_28 = x3;
	x3 = i90a502af94061c4f(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x2_12.wrapping_add(1u32))));
	x2_32 = x3;
	x3 = i90a502af94061c4f(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x2_12.wrapping_add(1u32))));
	x2_36 = x3;
	x3 = i90a502af94061c4f(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1)));
	x2_40 = x3;
	x3 = i90a502af94061c4f(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1)));
	x2_44 = x3;
	x3 = i90a502af94061c4f(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1)));
	x2_48 = x3;
	x3 = i90a502af94061c4f(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1.wrapping_add(1u32))));
	x2_52 = x3;
	x3 = i90a502af94061c4f(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1)));
	x2_56 = x3;
	let mut t1 = [0u8; 64];
	(t1.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x2_0);
	(t1.as_mut_ptr().add(8) as *mut u32).write_unaligned(x2_8);
	(t1.as_mut_ptr().add(12) as *mut u32).write_unaligned(x2_12);
	(t1.as_mut_ptr().add(16) as *mut u32).write_unaligned(x2_16);
	(t1.as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20);
	(t1.as_mut_ptr().add(24) as *mut u32).write_unaligned(x2_24);
	(t1.as_mut_ptr().add(28) as *mut u32).write_unaligned(x2_28);
	(t1.as_mut_ptr().add(32) as *mut u32).write_unaligned(x2_32);
	(t1.as_mut_ptr().add(36) as *mut u32).write_unaligned(x2_36);
	(t1.as_mut_ptr().add(40) as *mut u32).write_unaligned(x2_40);
	(t1.as_mut_ptr().add(44) as *mut u32).write_unaligned(x2_44);
	(t1.as_mut_ptr().add(48) as *mut u32).write_unaligned(x2_48);
	(t1.as_mut_ptr().add(52) as *mut u32).write_unaligned(x2_52);
	(t1.as_mut_ptr().add(56) as *mut u32).write_unaligned(x2_56);
	(t1.as_mut_ptr().add(60) as *mut u32).write_unaligned(x2_60);
	res = (t1.as_ptr() as *const [u8; 64]).read_unaligned();
	return res;
}

/// `rr_sym_text`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i44f9aaa37e5201d4(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 25], x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i8fda428490c5036f(l, lid0, live, &mut (*x0), x1);
	let t1 = (*x0)[2] + t0;
	res = lda_u32(t1, live);
	return res;
}

/// `layer_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4563f7e343a9eed2(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: R<1>, x1: R<1>, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = ix_on(live, x0i);
	let t1 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t0, 80);
	if7e9bece56f26c96(l, lid0, live, t1, 1u32);
	let t2 = ix_on(live, x0i);
	let t3 = ld_u8(x0b.wrapping_add(64u64 as usize) as *const u8, t2, 80);
	let t4: R<1> = R([vtstq_u32(t3[0], t3[0])]);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	if any(&t5) {
		let t6 = ix_on(t5, x0i);
		let t7 = ld_u64(x0b as *const u8, t6, 80);
		let t8 = ix_on(t5, x0i);
		let t9 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t8, 80);
		let t10: R<1> = R([vsubq_u32(x1[0], t9[0])]);
		let t11: R<2>;
		let t12 = bits(&t5);
		if t12.count_ones() <= 2 {
			let t13 = core::mem::transmute::<R<2>, [u32; 16]>(t7);
			let t14 = core::mem::transmute::<R<1>, [u32; 8]>(t10);
			let t15 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t16 = [0u32; 16];
			let mut t17 = t12;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t13[8 + j] as u64) << 32 | t13[j] as u64) as usize as *const u8, t14[j], t15[j]);
				let t19: u64 = t18 as u64;
				t16[j] = t19 as u32;
				t16[8 + j] = (t19 >> 32) as u32;
			}
			t11 = core::mem::transmute::<[u32; 16], R<2>>(t16);
		} else {
			t11 = ida10d64194e4ab8c(l, lid0, t5, t7, t10, x2);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(t5[0], t11[r], res[r])));
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t20 = ix_on(live, x0i);
		let t21 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t20, 80);
		let t22 = eq64(t21, splat64(0u64));
		let t23: R<1> = R([vandq_u32(live[0], t22[0])]);
		if any(&t23) {
			let t24 = ix_on(t23, x0i);
			let t25 = ld_u64(x0b as *const u8, t24, 80);
			let t26: R<2>;
			let t27 = bits(&t23);
			if t27.count_ones() <= 2 {
				let t28 = core::mem::transmute::<R<2>, [u32; 16]>(t25);
				let t29 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let t30 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut t31 = [0u32; 16];
				let mut t32 = t27;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					let t33 = i3a417d984f1399d3(l, lid0, splat(u32::MAX), ((t28[8 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8, t29[j], t30[j]);
					t31[j] = vgetq_lane_u32::<0>(t33[0]);
					t31[8 + j] = vgetq_lane_u32::<0>(t33[1]);
				}
				t26 = core::mem::transmute::<[u32; 16], R<2>>(t31);
			} else {
				t26 = i8662c43f4e55a1aa(l, lid0, t23, t25, x1, x2);
			}
			res = R(core::array::from_fn(|r| vbslq_u32(t23[0], t26[r], res[r])));
			live = R([vbicq_u32(live[0], t23[0])]);
		}
		if any(&live) {
			let t34 = ix_on(live, x0i);
			let t35 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t34, 80);
			let t36 = splat(2u32);
			let t37: R<1> = R([vceqq_u32(t35[0], t36[0])]);
			let mut t38 = Z2;
			let t39: R<1> = R([vandq_u32(live[0], t37[0])]);
			let t40: R<1> = R([vbicq_u32(live[0], t37[0])]);
			if any(&t39) {
				let t41 = ix_on(t39, x0i);
				let t42 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t41, 80);
				let t43 = ix_on(t39, x0i);
				let t44 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t43, 80);
				let t45: R<1> = R([vsubq_u32(x1[0], t44[0])]);
				let t46: R<2>;
				let t47 = bits(&t39);
				if t47.count_ones() <= 2 {
					let t48 = core::mem::transmute::<R<2>, [u32; 16]>(t42);
					let t49 = core::mem::transmute::<R<1>, [u32; 8]>(t45);
					let t50 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
					let mut t51 = [0u32; 16];
					let mut t52 = t47;
					while t52 != 0 {
						let j = t52.trailing_zeros() as usize;
						t52 &= t52 - 1;
						let t53 = i24e2a540df547c1d(l, lid0, splat(u32::MAX), ((t48[8 + j] as u64) << 32 | t48[j] as u64) as usize as *const u8, t49[j], t50[j]);
						let t54: u64 = t53 as u64;
						t51[j] = t54 as u32;
						t51[8 + j] = (t54 >> 32) as u32;
					}
					t46 = core::mem::transmute::<[u32; 16], R<2>>(t51);
				} else {
					t46 = i8c716e62dc65c87f(l, lid0, t39, t42, t45, x2);
				}
				t38 = R(core::array::from_fn(|r| vbslq_u32(t39[0], t46[r], t38[r])));
			}
			if any(&t40) {
				let t55 = ix_on(t40, x0i);
				let t56 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t55, 80);
				let t57 = ix_on(t40, x0i);
				let t58 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t57, 80);
				let t59: R<1> = R([vsubq_u32(x1[0], t58[0])]);
				let t60: R<2>;
				let t61 = bits(&t40);
				if t61.count_ones() <= 2 {
					let t62 = core::mem::transmute::<R<2>, [u32; 16]>(t56);
					let t63 = core::mem::transmute::<R<1>, [u32; 8]>(t59);
					let t64 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
					let mut t65 = [0u32; 16];
					let mut t66 = t61;
					while t66 != 0 {
						let j = t66.trailing_zeros() as usize;
						t66 &= t66 - 1;
						let t67 = i9eed04bc3e56aedf(l, lid0, splat(u32::MAX), ((t62[8 + j] as u64) << 32 | t62[j] as u64) as usize as *const u8, t63[j], t64[j]);
						let t68: u64 = t67 as u64;
						t65[j] = t68 as u32;
						t65[8 + j] = (t68 >> 32) as u32;
					}
					t60 = core::mem::transmute::<[u32; 16], R<2>>(t65);
				} else {
					t60 = if16d5251cac7bee7(l, lid0, t40, t56, t59, x2);
				}
				t38 = R(core::array::from_fn(|r| vbslq_u32(t40[0], t60[r], t38[r])));
			}
			res = R(core::array::from_fn(|r| vbslq_u32(live[0], t38[r], res[r])));
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `rr_lang_names`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i45693f05a5128d5e(l: &Launch, lid0: u32, x0: *const u8) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	res = (x0.wrapping_add(332usize) as *const u32).read_unaligned();
	return res;
}

/// `shape_ix_col`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i45a7f71f59c91c44(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((64u32.wrapping_add(x1.wrapping_mul(16u32)).wrapping_add(8u32).wrapping_add(x2) as u64) as usize) as *const u8).read_unaligned() as u32;
	return res;
}

/// `delta_work_reset`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i45ec392597444c18(l: &Launch, lid0: u32, arg0: *const u8) {
	let mut x1: *const u8 = core::ptr::null();
	let mut live = splat(u32::MAX);
	x1 = i3190d2aeec91e013(l, lid0, splat(u32::MAX), arg0);
	if ((x1) != (((0u64) as u64 as usize as *const u8))) {
		(x1 as *mut u32).write_unaligned(0u32);
	}
}

/// `order_rank_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i462f6cfce40c783d(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: *const u8 = core::ptr::null();
	let mut x6_108: u32 = 0;
	let mut x6_136: bool = false;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = ic2162f4df4cdfd21(l, lid0, live, arg0, x1, x2);
	x6_108 = (t0.as_ptr().wrapping_add(108) as *const u32).read_unaligned();
	x6_136 = (t0.as_ptr().wrapping_add(136) as *const bool).read_unaligned();
	x7 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t1: u32;
	if x6_136 {
		t1 = 0u32;
	} else {
		t1 = x6_108;
	}
	res = t1;
	return res;
}

/// `ix_ordered`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i46309ce9bbe91818(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let t0 = i5636de7399881a06(l, lid0, live, x0, x1, x2);
	res = (x0.wrapping_add((t0.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() != 0u32;
	return res;
}

/// `delta_touch`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i468a533547b74c1d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) {
	let mut live = k;
	if ((x0) != (((0u64) as u64 as usize as *const u8))) {
		let t0 = ia580efaaa6ebae1e(l, lid0, live, x0, x1);
	}
}

/// `order_open_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i468c0b5d5328f12c(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: *const u8 = core::ptr::null();
	let mut x6_136: bool = false;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = ic2162f4df4cdfd21(l, lid0, live, arg0, x1, x2);
	x6_136 = (t0.as_ptr().wrapping_add(136) as *const bool).read_unaligned();
	x7 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t1: u32;
	if x6_136 {
		t1 = 0u32;
	} else {
		t1 = 1u32;
	}
	res = t1;
	return res;
}

/// `blk`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i46ba30499d95dd4a(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i651eefa97f099607(l, lid0, live, x0, x1);
	let t1 = t0 + splat64(16u64);
	res = lda_u64(t1, live);
	return res;
}

/// `layer_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i477b8805d7cb0884(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(72usize) as *const *const u8).read_unaligned();
    let a1: bool = (x0.wrapping_add(64usize) as *const bool).read_unaligned();
    let a2: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a3: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a4: *const u8 = (x0.wrapping_add(32usize) as *const *const u8).read_unaligned();
    let a5: u32 = (x0.wrapping_add(40usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	i468a533547b74c1d(l, lid0, live, a0, 1u32);
	if a1 {
		let t0 = splat(a3);
		let t1: R<1> = R([vsubq_u32(x1[0], t0[0])]);
		let t2 = splat64(a2 as usize as u64);
		res = ida10d64194e4ab8c(l, lid0, live, t2, t1, x2);
		return res;
	}
	if ((a4) == (((0u64) as u64 as usize as *const u8))) {
		let t3 = splat64(a2 as usize as u64);
		res = i8662c43f4e55a1aa(l, lid0, live, t3, x1, x2);
		return res;
	}
	let t4: R<2>;
	if ((a5) == (2u32)) {
		let t5 = splat(a3);
		let t6: R<1> = R([vsubq_u32(x1[0], t5[0])]);
		let t7 = splat64(a4 as usize as u64);
		t4 = i8c716e62dc65c87f(l, lid0, live, t7, t6, x2);
	} else {
		let t8 = splat(a3);
		let t9: R<1> = R([vsubq_u32(x1[0], t8[0])]);
		let t10 = splat64(a4 as usize as u64);
		t4 = if16d5251cac7bee7(l, lid0, live, t10, t9, x2);
	}
	res = t4;
	return res;
}

/// `probe_val`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i479000efa22ebcc5(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> i64 {
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	let t0: i64;
	if (((x0.wrapping_add(8usize) as *const *const u8).read_unaligned()) == (((0u64) as u64 as usize as *const u8))) {
		t0 = (x0.wrapping_add(96usize) as *const i64).read_unaligned();
	} else {
		let t1: u32 = ((x0.wrapping_add(112usize) as *const u64).read_unaligned().wrapping_shr((4u32.wrapping_mul(x1) as u64) as u32) as u32) & 15u32;
		t0 = i4f183bad7316eb74(l, lid0, live, (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), (x0.wrapping_add(120usize) as *const u32).read_unaligned(), t1);
	}
	res = t0;
	return res;
}

/// `member_kill`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i47a657d0f3ffed0f(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: R<1>) -> R<1> {
    let a0: bool = (x1.wrapping_add(64usize) as *const bool).read_unaligned();
    let a1: *const u8 = (x1.wrapping_add(16usize) as *const *const u8).read_unaligned();
    let a2: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a3: u32 = (x1.wrapping_add(52usize) as *const u32).read_unaligned();
    let a4: u32 = (x1.wrapping_add(56usize) as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let mut x6: u32 = 0;
	let [mut x4, mut x5] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	if !(a0) {
		let t0 = ie713fe6cb41d6eb5(l, lid0, live, a1);
		let t1 = splat(t0);
		let t2: R<1> = R([vaddq_u32(t1[0], x2[0])]);
		let t3 = splat64(a1 as usize as u64);
		let t4 = splat(1u32);
		let t5 = i8662c43f4e55a1aa(l, lid0, live, t3, t2, t4);
		res = R([t5[0]]);
		return res;
	}
	let t6 = splat64(a2 as usize as u64);
	let t7 = i2af5ae17bf97d19d(l, lid0, live, t6, x2);
	let t8: R<1> = R([vmvnq_u32(t7[0])]);
	let t9: R<1> = R([vbicq_u32(live[0], t8[0])]);
	let mut t10: R<1> = t8;
	if any(&t9) {
		let t11: R<1>;
		let t12 = bits(&t9);
		if t12.count_ones() <= 2 {
			let t13 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t14 = [0u32; 8];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = ia71573b6ad53452b(l, lid0, splat(u32::MAX), a2, t13[j]);
				t14[j] = t16 as u32;
			}
			t11 = core::mem::transmute::<[u32; 8], R<1>>(t14);
		} else {
			t11 = i04388703f7e34912(l, lid0, t9, t6, x2);
		}
		let t17 = splat(0i32 as u32);
		let t18: R<1> = R([vcgeq_s32(vreinterpretq_s32_u32(t11[0]), vreinterpretq_s32_u32(t17[0]))]);
		t10 = R([vbslq_u32(t9[0], t18[0], t10[0])]);
	}
	let t19: R<1> = R([vandq_u32(live[0], t10[0])]);
	{
		let t20 = splat(4294967295u32);
		res = R([vbslq_u32(t19[0], t20[0], res[0])]);
		live = R([vbicq_u32(live[0], t19[0])]);
	}
	if any(&live) {
		let t21 = i4e7669ff3b5a1cb7(l, lid0, live, arg0, a3, a2, x2, a4);
		x4 = i22b427194bd4a17d(l, lid0, live, t21.as_ptr() as *const u8, 0u32);
		let mut t22 = live;
		loop {
			let t23 = splat(4294967295u32);
			let t24: R<1> = R([vcneq_u32(x4[0], t23[0])]);
			t22 = R([vandq_u32(t22[0], t24[0])]);
			if !any(&t22) { break; }
			x5 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			x6 = 0u32;
			let mut t25 = t22;
			loop {
				let t26: R<1> = R([vandq_u32(vdupq_n_u32(if x6 < a4 { u32::MAX } else { 0 }), x5[0])]);
				t25 = R([vandq_u32(t25[0], t26[0])]);
				if !any(&t25) { break; }
				let t27 = splat(x6);
				let t28 = i6ffb2397df3ec9c0(l, lid0, t25, (t21.as_ptr() as *const u8).wrapping_add(16u64 as usize), 0u32, x4, t27);
				let t29: R<2>;
				let t30 = bits(&t25);
				if t30.count_ones() <= 2 {
					let t31 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
					let mut t32 = [0u32; 16];
					let mut t33 = t30;
					while t33 != 0 {
						let j = t33.trailing_zeros() as usize;
						t33 &= t33 - 1;
						let t34 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), a2, t31[j], x6);
						let t35: u64 = t34 as u64;
						t32[j] = t35 as u32;
						t32[8 + j] = (t35 >> 32) as u32;
					}
					t29 = core::mem::transmute::<[u32; 16], R<2>>(t32);
				} else {
					let t36 = splat(x6);
					t29 = ida10d64194e4ab8c(l, lid0, t25, t6, x2, t36);
				}
				let t37 = eq64(t28, t29);
				x5 = R([vbslq_u32(t25[0], t37[0], x5[0])]);
				let t38: R<1> = R([vandq_u32(t25[0], live[0])]);
				let t39 = x6;
				x6 = x6.wrapping_add(1u32);
			}
			let t40: R<1> = R([vandq_u32(t22[0], x5[0])]);
			{
				res = R([vbslq_u32(t40[0], x4[0], res[0])]);
				live = R([vbicq_u32(live[0], t40[0])]);
			}
			let t41: R<1> = R([vandq_u32(t22[0], live[0])]);
			x4 = i22b427194bd4a17d(l, lid0, t41, t21.as_ptr() as *const u8, 0u32);
			t22 = R([vandq_u32(t22[0], live[0])]);
		}
		if any(&live) {
			let t42 = splat(4294967295u32);
			res = R([vbslq_u32(live[0], t42[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `rel_own_len`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i47f4522cf494d385(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(40u32);
	let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
	let t2 = Z1;
	let t3: R<1> = R([vaddq_u32(t1[0], t2[0])]);
	let t4 = ix_on(live, t3);
	res = ld_u32(x0 as *const u8, t4, 1);
	return res;
}

/// `phase_segments`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i484714bf5e2bcf13(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: u32) {
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z1; 2];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 64);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t3, 64);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t5, 64);
	x3 = i869658fcd4733343(l, lid0, live, t2, 12u32, t4, t6);
	let t7 = iota(x2);
	let t8 = Z1;
	let t9: R<1> = R([vcgtq_u32(t7[0], t8[0])]);
	let t10: R<1> = R([vandq_u32(live[0], t9[0])]);
	let mut t11: R<1> = t9;
	if any(&t10) {
		let t12 = ix_on(t10, t0);
		let t13 = ld_u64(x1b as *const u8, t12, 64);
		let t14: R<1> = R([vmlaq_u32(vdupq_n_u32(x2.wrapping_sub(1u32).wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
		let t15: R<1> = R([vaddq_u32(x3[0], t14[0])]);
		let t16: R<1> = R([t15[0]]);
		let t17 = t13 + cat_w(t16, Z1);
		let t18 = lda_u32(t17, t10);
		let t19 = ix_on(t10, t0);
		let t20 = ld_u64(x1b as *const u8, t19, 64);
		let t21: R<1> = R([vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
		let t22: R<1> = R([vaddq_u32(x3[0], t21[0])]);
		let t23: R<1> = R([t22[0]]);
		let t24 = t20 + cat_w(t23, Z1);
		let t25 = lda_u32(t24, t10);
		let t26 = i7a985b9cc3ec3886(l, lid0, t10, x0b, x0i, t18, t25);
		let t27 = splat(0i32 as u32);
		let t28: R<1> = R([vceqq_u32(t26[0], t27[0])]);
		t11 = R([vbslq_u32(t10[0], t28[0], t11[0])]);
	}
	let t29: R<1> = R([vandq_u32(live[0], t11[0])]);
	if any(&t29) {
		let t30 = ix_on(t29, t0);
		let t31 = ld_u64(x1b as *const u8, t30, 64);
		let t32 = ix_on(t29, t0);
		let t33 = ld_u32(x1b.wrapping_add(24u64 as usize) as *const u8, t32, 64);
		let t34: R<1> = R([vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
		let t35: R<1> = R([vaddq_u32(t33[0], t34[0])]);
		let t36: R<1> = R([t35[0]]);
		let t37 = t31 + cat_w(t36, Z1);
		let t38 = splat(0i32 as u32);
		sta_u32(t37, t29, t38);
		live = R([vbicq_u32(live[0], t29[0])]);
	}
	if any(&live) {
		let t39 = splat(0i32 as u32);
		x4 = t39;
		x5 = x2;
		let mut t40 = live;
		loop {
			let t41 = iota(x0i);
			let t42 = ix_on(t40, t41);
			let t43 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t42, 40);
			let t44 = iota(x5);
			let t45: R<1> = R([vcltq_u32(t44[0], t43[0])]);
			let t46: R<1> = R([vandq_u32(t40[0], t45[0])]);
			let mut t47: R<1> = t45;
			if any(&t46) {
				let t48: R<1> = R([vceqq_u32(t44[0], t7[0])]);
				let t49: R<1> = R([vbicq_u32(t46[0], t48[0])]);
				let mut t50: R<1> = t48;
				if any(&t49) {
					let t51 = ix_on(t49, t0);
					let t52 = ld_u64(x1b as *const u8, t51, 64);
					let t53: R<1> = R([vmlaq_u32(vdupq_n_u32(x5.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
					let t54: R<1> = R([vaddq_u32(x3[0], t53[0])]);
					let t55: R<1> = R([t54[0]]);
					let t56 = t52 + cat_w(t55, Z1);
					let t57 = lda_u32(t56, t49);
					let t58 = ix_on(t49, t0);
					let t59 = ld_u64(x1b as *const u8, t58, 64);
					let t60: R<1> = R([vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
					let t61: R<1> = R([vaddq_u32(x3[0], t60[0])]);
					let t62: R<1> = R([t61[0]]);
					let t63 = t59 + cat_w(t62, Z1);
					let t64 = lda_u32(t63, t49);
					let t65 = i7a985b9cc3ec3886(l, lid0, t49, x0b, x0i, t57, t64);
					let t66: R<1> = R([vceqq_u32(t65[0], t39[0])]);
					t50 = R([vbslq_u32(t49[0], t66[0], t50[0])]);
				}
				t47 = R([vbslq_u32(t46[0], t50[0], t47[0])]);
			}
			t40 = R([vandq_u32(t40[0], t47[0])]);
			if !any(&t40) { break; }
			let t67 = ix_on(t40, t0);
			let t68 = ld_u64(x1b as *const u8, t67, 64);
			let t69: R<1> = R([vmlaq_u32(vdupq_n_u32(x5.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
			let t70: R<1> = R([vaddq_u32(x3[0], t69[0])]);
			let t71: R<1> = R([t70[0]]);
			let t72 = t68 + cat_w(t71, Z1);
			let t73 = lda_u32(t72, t40);
			let t74: R<1>;
			let t75 = bits(&t40);
			if t75.count_ones() <= 2 {
				let t76 = core::mem::transmute::<R<1>, [u32; 8]>(t73);
				let mut t77 = [0u32; 8];
				let mut t78 = t75;
				while t78 != 0 {
					let j = t78.trailing_zeros() as usize;
					t78 &= t78 - 1;
					let t79 = ic7957dd0db293cb5(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(40)), t76[j]);
					t77[j] = vgetq_lane_u32::<0>(t79[0]);
				}
				t74 = core::mem::transmute::<[u32; 8], R<1>>(t77);
			} else {
				t74 = i7d428888e7be5aa9(l, lid0, t40, x0b, x0i, t73);
			}
			let t80: R<1> = R([vaddq_u32(x4[0], t74[0])]);
			x4 = R([vbslq_u32(t40[0], t80[0], x4[0])]);
			let t81: R<1> = R([vandq_u32(t40[0], live[0])]);
			x5 = x5.wrapping_add(1u32);
		}
		let t82 = splat((-1i32) as u32);
		let t83: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(x4[0]), vreinterpretq_s32_u32(t82[0]))]);
		let t84 = splat(1i32 as u32);
		let t85: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(x4[0]), vreinterpretq_s32_u32(t84[0]))]);
		let t86: R<1> = R([vorrq_u32(t83[0], t85[0])]);
		let t87: R<1> = R([vandq_u32(live[0], t86[0])]);
		if any(&t87) {
			i6eb83b63942a8c28(l, lid0, t87, x1b, x1i, 1u32);
		}
		let t88 = splat((-1i32) as u32);
		let t89: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(x4[0]), vreinterpretq_s32_u32(t88[0]))]);
		let mut t90 = Z1;
		let t91: R<1> = R([vandq_u32(live[0], t89[0])]);
		let t92: R<1> = R([vbicq_u32(live[0], t89[0])]);
		{
			let t93 = splat((-1i32) as u32);
			t90 = R([vbslq_u32(t91[0], t93[0], t90[0])]);
		}
		{
			let t94: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(x4[0]), vreinterpretq_s32_u32(t84[0]))]);
			let mut t95 = Z1;
			let t96: R<1> = R([vandq_u32(t92[0], t94[0])]);
			let t97: R<1> = R([vbicq_u32(t92[0], t94[0])]);
			{
				t95 = R([vbslq_u32(t96[0], t84[0], t95[0])]);
			}
			{
				t95 = R([vbslq_u32(t97[0], x4[0], t95[0])]);
			}
			t90 = R([vbslq_u32(t92[0], t95[0], t90[0])]);
		}
		let t98 = ix_on(live, t0);
		let t99 = ld_u64(x1b as *const u8, t98, 64);
		let t100 = ix_on(live, t0);
		let t101 = ld_u32(x1b.wrapping_add(24u64 as usize) as *const u8, t100, 64);
		let t102: R<1> = R([vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
		let t103: R<1> = R([vaddq_u32(t101[0], t102[0])]);
		let t104: R<1> = R([t103[0]]);
		let t105 = t99 + cat_w(t104, Z1);
		sta_u32(t105, live, t90);
	}
}

/// `own_same`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i48ad4037f782d31f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: R<1>, x3: R<1>, x4b: *const u8, x4i: R<1>, x5: R<1>) -> R<1> {
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x6 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x6);
		let t2: R<1> = R([vcltq_u32(t1[0], x5[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3 = ix_on(t0, x4i);
		let t4 = ld_u32(x4b.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *const u8, t3, 32);
		let t5: R<2>;
		let t6 = bits(&t0);
		if t6.count_ones() <= 2 {
			let t7 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let t8 = core::mem::transmute::<R<1>, [u32; 8]>(t4);
			let mut t9 = [0u32; 16];
			let mut t10 = t6;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = i7a883994139c7412(l, lid0, splat(u32::MAX), x0, x1, t7[j], t8[j]);
				t9[j] = vgetq_lane_u32::<0>(t11[0]);
				t9[8 + j] = vgetq_lane_u32::<0>(t11[1]);
			}
			t5 = core::mem::transmute::<[u32; 16], R<2>>(t9);
		} else {
			let t12 = splat64(x0 as usize as u64);
			let t13 = splat(x1);
			t5 = i5d27fc58b0be2896(l, lid0, t0, t12, t13, x2, t4);
		}
		let t14 = ix_on(t0, x4i);
		let t15 = ld_u32(x4b.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *const u8, t14, 32);
		let t16: R<2>;
		let t17 = bits(&t0);
		if t17.count_ones() <= 2 {
			let t18 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let t19 = core::mem::transmute::<R<1>, [u32; 8]>(t15);
			let mut t20 = [0u32; 16];
			let mut t21 = t17;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = i7a883994139c7412(l, lid0, splat(u32::MAX), x0, x1, t18[j], t19[j]);
				t20[j] = vgetq_lane_u32::<0>(t22[0]);
				t20[8 + j] = vgetq_lane_u32::<0>(t22[1]);
			}
			t16 = core::mem::transmute::<[u32; 16], R<2>>(t20);
		} else {
			let t23 = splat64(x0 as usize as u64);
			let t24 = splat(x1);
			t16 = i5d27fc58b0be2896(l, lid0, t0, t23, t24, x3, t15);
		}
		let t25 = ne64(t5, t16);
		let t26: R<1> = R([vandq_u32(t0[0], t25[0])]);
		{
			let t27 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t26[0], t27[0], res[0])]);
			live = R([vbicq_u32(live[0], t26[0])]);
		}
		let t28: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t29 = x6;
		x6 = x6.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t30 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t30[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `ix_entry`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i48fb66cf124d0b2a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x1b.wrapping_add(208u64 as usize) as *const u8, t1, 224);
	let t3 = splat(112u32);
	let t4: R<1> = R([vaddq_u32(t2[0], t3[0])]);
	let t5 = splat64(x0 as usize as u64);
	let t6 = i9b1c3f4b861184ea(l, lid0, live, t5, t4, 8u32);
	let t7 = splat(120u32);
	let t8: R<1> = R([vmulq_u32(x2[0], t7[0])]);
	res = R([vaddq_u32(t6[0], t8[0])]);
	return res;
}

/// `atom_hash`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i491930a5d542dba6(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<2> {
	let mut x7: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6] = [Z1; 4];
	let [mut x1, mut x2] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x1 = splat64(2611923443488327891u64);
	let t0 = splat64(0u64);
	x2 = t0;
	let t1 = iota(x0i);
	let t2 = ix_on(live, t1);
	x3 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t2, 56);
	let t3 = Z1;
	x6 = t3;
	let mut t4 = live;
	loop {
		let t5 = i832571e07e236597(l, lid0, t4, x0b, x0i, &mut x3, &mut x4);
		x5 = t5;
		let t6: R<1> = R([vcneq_u32(t5[0], t3[0])]);
		let t7 = splat(4294967295u32);
		let t8: R<1> = R([vcneq_u32(x5[0], t7[0])]);
		let t9: R<1> = R([vandq_u32(t6[0], t8[0])]);
		t4 = R([vandq_u32(t4[0], t9[0])]);
		if !any(&t4) { break; }
		x7 = 0u32;
		let mut t10 = t4;
		loop {
			let t11 = splat(x7);
			let t12: R<1> = R([vcltq_u32(t11[0], x5[0])]);
			t10 = R([vandq_u32(t10[0], t12[0])]);
			if !any(&t10) { break; }
			let t13: R<1> = R([vshlq_u32(x4[0], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x7) & 31) as i32)))]);
			let t14 = splat(255u32);
			let t15: R<1> = R([vandq_u32(t13[0], t14[0])]);
			let t16: R<1> = R([vandq_u32(x6[0], vdupq_n_u32(7u32))]);
			let t17 = splat(8u32);
			let t18: R<1> = R([vmulq_u32(t17[0], t16[0])]);
			let t19: R<1> = R([t15[0]]);
			let t20: R<1> = R([t18[0]]);
			let t21 = shlv64(cat_w(t19, Z1), t20);
			let t22 = x2 | t21;
			x2 = R(core::array::from_fn(|r| vbslq_u32(t10[0], t22[r], x2[r])));
			let t23: R<1> = R([vandq_u32(x6[0], vdupq_n_u32(7u32))]);
			let t24 = splat(7u32);
			let t25: R<1> = R([vceqq_u32(t23[0], t24[0])]);
			let t26: R<1> = R([vandq_u32(t10[0], t25[0])]);
			{
				let t27: R<2>;
				let t28 = bits(&t26);
				if t28.count_ones() <= 2 {
					let t29 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
					let t30 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
					let mut t31 = [0u32; 16];
					let mut t32 = t28;
					while t32 != 0 {
						let j = t32.trailing_zeros() as usize;
						t32 &= t32 - 1;
						let t33 = ife2bf14dc6f25c97(l, lid0, splat(u32::MAX), (t29[8 + j] as u64) << 32 | t29[j] as u64, (t30[8 + j] as u64) << 32 | t30[j] as u64);
						let t34: u64 = t33;
						t31[j] = t34 as u32;
						t31[8 + j] = (t34 >> 32) as u32;
					}
					t27 = core::mem::transmute::<[u32; 16], R<2>>(t31);
				} else {
					t27 = i611fd4470fc4c518(l, lid0, t26, x1, x2);
				}
				x1 = R(core::array::from_fn(|r| vbslq_u32(t26[0], t27[r], x1[r])));
				x2 = R(core::array::from_fn(|r| vbslq_u32(t26[0], t0[r], x2[r])));
			}
			let t35: R<1> = R([vandq_u32(t10[0], live[0])]);
			let t36 = x7;
			x7 = x7.wrapping_add(1u32);
			let t37 = x6;
			x6 = R([vsubq_u32(x6[0], t35[0])]);
		}
	}
	let t38: R<1> = R([vandq_u32(x6[0], vdupq_n_u32(7u32))]);
	let t39: R<1> = R([vcneq_u32(t38[0], t3[0])]);
	let t40: R<1> = R([vandq_u32(live[0], t39[0])]);
	{
		let t41: R<2>;
		let t42 = bits(&t40);
		if t42.count_ones() <= 2 {
			let t43 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
			let t44 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
			let mut t45 = [0u32; 16];
			let mut t46 = t42;
			while t46 != 0 {
				let j = t46.trailing_zeros() as usize;
				t46 &= t46 - 1;
				let t47 = ife2bf14dc6f25c97(l, lid0, splat(u32::MAX), (t43[8 + j] as u64) << 32 | t43[j] as u64, (t44[8 + j] as u64) << 32 | t44[j] as u64);
				let t48: u64 = t47;
				t45[j] = t48 as u32;
				t45[8 + j] = (t48 >> 32) as u32;
			}
			t41 = core::mem::transmute::<[u32; 16], R<2>>(t45);
		} else {
			t41 = i611fd4470fc4c518(l, lid0, t40, x1, x2);
		}
		x1 = R(core::array::from_fn(|r| vbslq_u32(t40[0], t41[r], x1[r])));
	}
	let t49 = cat_w(lo(x6), Z1);
	res = i611fd4470fc4c518(l, lid0, live, x1, t49);
	return res;
}

/// `ukl_sg_min_native`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4932fbab06ffa229(l: &Launch, lid0: u32, k: R<1>, x0: R<1>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = bits(&live);
	let t1 = core::mem::transmute::<R<1>, [u32; 8]>(x0);
	let mut t2: u32 = u32::MAX;
	for j in 0..8 { if (t0 >> j) & 1 != 0 { let (r, x) = (t2, t1[j] as u32); t2 = r.min(x); } }
	res = t2 as u32;
	return res;
}

/// `state_get`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i494f77e0be79b5a1(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = iff259f092900a0ad(l, lid0, live, x0, x1, x2);
	let t1 = i8606449c724b172b(l, lid0, live, x0, t0);
	res = if34b04c308e6ac62(l, lid0, live, t1.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
}

/// `clif_bloom_mask`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4a2018214846db0e(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<2>) -> R<2> {
	let mut x5: u64 = 0;
	let mut x8: u64 = 0;
	let mut x13: u64 = 0;
	let mut x18: u64 = 0;
	let mut x23: u64 = 0;
	let mut x28: u64 = 0;
	let [mut x3, mut x6, mut x7, mut x11, mut x12, mut x16, mut x17, mut x21, mut x22, mut x26, mut x27] = [Z1; 11];
	let [mut x4, mut x9, mut x10, mut x14, mut x15, mut x19, mut x20, mut x24, mut x25, mut x29, mut x30] = [Z2; 11];
	let mut live = k;
	let mut res = Z2;
	x3 = Z1;
	x4 = splat64(0u64);
	x3 = x1;
	x4 = x2;
	x5 = 0u64;
	let t0 = shr64(x4, 0u64 as u32);
	x6 = R([t0[0]]);
	let t1 = splat(63u32);
	x7 = R([vandq_u32(x6[0], t1[0])]);
	x8 = 1u64;
	let t2: R<1> = R([vandq_u32(x7[0], t1[0])]);
	let t3: R<1> = R([t2[0]]);
	x9 = shlv64(splat64(x8), t3);
	x10 = splat64(x5) | x9;
	let t4 = shr64(x4, 6u64 as u32);
	x11 = R([t4[0]]);
	x12 = R([vandq_u32(x11[0], t1[0])]);
	x13 = 1u64;
	let t5: R<1> = R([vandq_u32(x12[0], t1[0])]);
	let t6: R<1> = R([t5[0]]);
	x14 = shlv64(splat64(x13), t6);
	x15 = x10 | x14;
	let t7 = shr64(x4, 12u64 as u32);
	x16 = R([t7[0]]);
	x17 = R([vandq_u32(x16[0], t1[0])]);
	x18 = 1u64;
	let t8: R<1> = R([vandq_u32(x17[0], t1[0])]);
	let t9: R<1> = R([t8[0]]);
	x19 = shlv64(splat64(x18), t9);
	x20 = x15 | x19;
	let t10 = shr64(x4, 18u64 as u32);
	x21 = R([t10[0]]);
	x22 = R([vandq_u32(x21[0], t1[0])]);
	x23 = 1u64;
	let t11: R<1> = R([vandq_u32(x22[0], t1[0])]);
	let t12: R<1> = R([t11[0]]);
	x24 = shlv64(splat64(x23), t12);
	x25 = x20 | x24;
	let t13 = shr64(x4, 24u64 as u32);
	x26 = R([t13[0]]);
	x27 = R([vandq_u32(x26[0], t1[0])]);
	x28 = 1u64;
	let t14: R<1> = R([vandq_u32(x27[0], t1[0])]);
	let t15: R<1> = R([t14[0]]);
	x29 = shlv64(splat64(x28), t15);
	x30 = x25 | x29;
	res = x30;
	return res;
}

/// `rr_text`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4a277d8b419d237e(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 25], x1: R<1>) -> [[u8; 24]; 8] {
	let mut x2_16: bool = false;
	let mut x2_17: u8 = 0;
	let mut x2_18: u16 = 0;
	let mut x2_20: u32 = 0;
	let [mut x2_8, mut x2_12] = [Z1; 2];
	let mut x2_0 = Z2;
	let mut live = k;
	let mut res: [[u8; 24]; 8] = [[0u8; 24]; 8];
	if !any(&live) { return res; }
	x2_0 = splat64((0usize as *const u8) as usize as u64);
	let t0 = addrs_w(x2_0, live);
	let t1 = Z1;
	x2_8 = t1;
	x2_12 = t1;
	x2_16 = false;
	x2_17 = 0u8;
	x2_18 = 0u16;
	x2_20 = 0u32;
	x2_0 = (*x0)[0];
	let t2 = addrs_w(x2_0, live);
	let t3 = (*x0)[1];
	x2_8 = i5718bfe1b5c8a0ec(l, lid0, live, t3, &mut (*((*x0)[4..].as_mut_ptr() as *mut [R<2>; 21])), x1);
	let t4 = (*x0)[1];
	x2_12 = if567056383183118(l, lid0, live, t4, &mut (*((*x0)[4..].as_mut_ptr() as *mut [R<2>; 21])), x1);
	x2_16 = 0i32 != 0;
	let mut t5 = [[0u8; 24]; 8];
	let t6 = core::mem::transmute::<R<2>, [u32; 16]>(x2_0);
	let t7 = core::mem::transmute::<R<1>, [u32; 8]>(x2_8);
	let t8 = core::mem::transmute::<R<1>, [u32; 8]>(x2_12);
	for j in 0..8 { (t5[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t6[8 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8); (t5[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t7[j]); (t5[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t8[j]); (t5[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x2_16); (t5[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x2_17); (t5[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x2_18); (t5[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); }
	for j in 0..8 { { res[j] = (((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `ukl_stc_u64`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4a6f4be587adc416(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u64, x2: u64) {
	let mut live = k;
	if !any(&live) { return; }
	let mut t0: bool = 1i32 != 0;
	if t0 {
		t0 = (((x0 as usize as u64).wrapping_add(x1) & 7u64) as u32) == 0u32;
	}
	if t0 {
		(x0.wrapping_add(x1 as usize) as *mut u64).write_unaligned(x2);
	} else {
		i61a0e71d612ff442(l, lid0, live, x0, x1, x2, 64u32);
	}
}

/// `rr_number`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4a8a63ae9c0f8dd9(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: &mut R<2>) -> R<1> {
	let [mut x4, mut x5, mut x8, mut x3_8, mut x3_12] = [Z1; 5];
	let [mut x6, mut x7, mut x3_0] = [Z2; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
	let t2: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = splat64(x0b as usize as u64) + t3;
	let t5 = cat_w(lo(t4), hi(t4));
	let t6 = i5d05aeab48c00782(l, lid0, live, t5, x1);
	let t7 = splat(44u32);
	let t8: R<1> = R([vcneq_u32(t6[0], t7[0])]);
	let t9: R<1> = R([vandq_u32(live[0], t8[0])]);
	{
		let t10 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t9[0], t10[0], res[0])]);
		live = R([vbicq_u32(live[0], t9[0])]);
	}
	if any(&live) {
		let t11: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
		let t12: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
		let t13 = cat_w(lo(t11), lo(t12));
		let t14 = splat64(x0b as usize as u64) + t13;
		let t15 = cat_w(lo(t14), hi(t14));
		let t16 = if4dfdfe503a36bd1(l, lid0, live, t15, x1);
		let t17 = iota(0u32);
		let t18 = ix_on(live, t17);
		x3_0 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t18, 24);
		let t19 = addrs_w(x3_0, live);
		let t20 = ix_on(live, t17);
		x3_8 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(8) as *const u8, t20, 24);
		let t21 = ix_on(live, t17);
		x3_12 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(12) as *const u8, t21, 24);
		x4 = x3_8;
		let t22: R<1> = R([vcltq_u32(x4[0], x3_12[0])]);
		let t23: R<1> = R([x4[0]]);
		let t24 = x3_0 + cat_w(t23, Z1);
		let t25 = lda_u8(t24, live);
		let t26 = splat(45i32 as u32);
		let t27: R<1> = R([vceqq_u32(t25[0], t26[0])]);
		x5 = R([vandq_u32(t22[0], t27[0])]);
		let t28: R<1> = R([vcltq_u32(x4[0], x3_12[0])]);
		let t29: R<1> = R([x4[0]]);
		let t30 = x3_0 + cat_w(t29, Z1);
		let t31 = lda_u8(t30, live);
		let t32: R<1> = R([vceqq_u32(t31[0], t26[0])]);
		let t33: R<1> = R([x4[0]]);
		let t34 = x3_0 + cat_w(t33, Z1);
		let t35 = lda_u8(t34, live);
		let t36 = splat(43i32 as u32);
		let t37: R<1> = R([vceqq_u32(t35[0], t36[0])]);
		let t38: R<1> = R([vorrq_u32(t32[0], t37[0])]);
		let t39: R<1> = R([vandq_u32(t28[0], t38[0])]);
		let t40: R<1> = R([vandq_u32(live[0], t39[0])]);
		{
			let t41 = x4;
			x4 = R([vsubq_u32(x4[0], t40[0])]);
		}
		let t42: R<1> = R([vceqq_u32(x4[0], x3_12[0])]);
		let t43: R<1> = R([vandq_u32(live[0], t42[0])]);
		{
			let t44 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t43[0], t44[0], res[0])]);
			live = R([vbicq_u32(live[0], t43[0])]);
		}
		if any(&live) {
			x6 = splat64(0u64);
			let mut t45 = Z2;
			let t46: R<1> = R([vandq_u32(live[0], x5[0])]);
			let t47: R<1> = R([vbicq_u32(live[0], x5[0])]);
			{
				let t48 = splat64(9223372036854775808u64);
				t45 = R(core::array::from_fn(|r| vbslq_u32(t46[0], t48[r], t45[r])));
			}
			{
				let t49 = splat64(9223372036854775807u64);
				t45 = R(core::array::from_fn(|r| vbslq_u32(t47[0], t49[r], t45[r])));
			}
			x7 = t45;
			let mut t50 = live;
			loop {
				let t51: R<1> = R([vcltq_u32(x4[0], x3_12[0])]);
				t50 = R([vandq_u32(t50[0], t51[0])]);
				if !any(&t50) { break; }
				let t52: R<1> = R([x4[0]]);
				let t53 = x3_0 + cat_w(t52, Z1);
				let t54 = lda_u8(t53, t50);
				let t55 = splat(48u32);
				x8 = R([vsubq_u32(t54[0], t55[0])]);
				let t56 = splat(9u32);
				let t57: R<1> = R([vcgtq_u32(x8[0], t56[0])]);
				let t58: R<1> = R([x8[0]]);
				let t59 = x7 - cat_w(t58, Z1);
				let t60 = splat(10u32);
				let (mut t61xl, mut t61xh, mut t61yl, mut t61yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
				vst1q_u32(t61xl.as_mut_ptr().add(0), t59[0]); vst1q_u32(t61xh.as_mut_ptr().add(0), t59[1]); vst1q_u32(t61yl.as_mut_ptr().add(0), t60[0]); vst1q_u32(t61yh.as_mut_ptr().add(0), Z);
				for j in 0..8 { let q = (((t61xh[j] as u64) << 32 | t61xl[j] as u64) as u64).checked_div(((t61yh[j] as u64) << 32 | t61yl[j] as u64) as u64).unwrap_or(0) as u64; t61xl[j] = q as u32; t61xh[j] = (q >> 32) as u32; }
				let t62: R<1> = R([vld1q_u32(t61xl.as_ptr().add(0))]);
				let t63: R<1> = R([vld1q_u32(t61xh.as_ptr().add(0))]);
				let t64 = cat_w(t62, t63);
				let t65 = lt64(t64, x6);
				let t66: R<1> = R([vorrq_u32(t57[0], t65[0])]);
				let t67: R<1> = R([vandq_u32(t50[0], t66[0])]);
				{
					let t68 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = R([vbslq_u32(t67[0], t68[0], res[0])]);
					live = R([vbicq_u32(live[0], t67[0])]);
				}
				let t69: R<1> = R([vandq_u32(t50[0], live[0])]);
				if any(&t69) {
					let t70 = x6 * splat64(10u64);
					let t71: R<1> = R([x8[0]]);
					let t72 = t70 + cat_w(t71, Z1);
					x6 = R(core::array::from_fn(|r| vbslq_u32(t69[0], t72[r], x6[r])));
				}
				let t73: R<1> = R([vandq_u32(t50[0], live[0])]);
				let t74 = splat(1u32);
				let t75: R<1> = R([vaddq_u32(x4[0], t74[0])]);
				let t76 = x4;
				x4 = t75;
				t50 = R([vandq_u32(t50[0], live[0])]);
			}
			if any(&live) {
				let mut t77 = Z2;
				let t78: R<1> = R([vandq_u32(live[0], x5[0])]);
				let t79: R<1> = R([vbicq_u32(live[0], x5[0])]);
				{
					let t80 = splat64(0u64) - x6;
					t77 = R(core::array::from_fn(|r| vbslq_u32(t78[0], t80[r], t77[r])));
				}
				{
					t77 = R(core::array::from_fn(|r| vbslq_u32(t79[0], x6[r], t77[r])));
				}
				(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = R(core::array::from_fn(|r| vbslq_u32(live[0], t77[r], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0].0[r])));
				let t81 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(live[0], t81[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `own_hash`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ae231ba20469b34(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32, x3: *const u8, x4: u32) -> R<2> {
	let mut x6: u32 = 0;
	let mut x5 = Z2;
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	x5 = splat64(2611923443488327891u64);
	x6 = 0u32;
	loop {
		if !(x6 < x4) { break; }
		let t0 = i7a883994139c7412(l, lid0, splat(u32::MAX), x0, x1, x2, (x3.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t1 = splat64(x0 as usize as u64);
		x5 = i9746db4fcee249a6(l, lid0, splat(u32::MAX), t1, 0u32, x5, t0);
		let t2 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = x5;
	return res;
}

/// `shape_ix_key`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b513513f7fb3c00(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32, x2: R<2>) -> R<1> {
	let mut x3: u32 = 0;
	let mut x5: u32 = 0;
	let mut x4 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = 64u32.wrapping_add(x1.wrapping_mul(16u32));
	let t0 = x0 + splat64(x3.wrapping_add(4u32) as u64);
	x4 = lda_u32(t0, live);
	x5 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = splat(x5);
		let t3: R<1> = R([vcltq_u32(t2[0], x4[0])]);
		t1 = R([vandq_u32(t1[0], t3[0])]);
		if !any(&t1) { break; }
		let t4 = x0 + splat64(x3.wrapping_add(8u32).wrapping_add(x5) as u64);
		let t5 = lda_u8(t4, t1);
		let t6 = x2 + splat64((x5 as u64).wrapping_mul(4u64));
		sta_u32(t6, t1, t5);
		let t7: R<1> = R([vandq_u32(t1[0], live[0])]);
		let t8 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res = x4;
	return res;
}

/// `is_delta`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b7806d9e7fd4f05(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(328u64);
	let t1 = lda_u32(t0, live);
	let t2 = splat(810440018u32);
	res = R([vceqq_u32(t1[0], t2[0])]);
	return res;
}

/// `consolidate_places_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4bb673f7aefd974b(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z1;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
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
					i45ec392597444c18(l, lid0, arg0);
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
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = core::mem::transmute::<[u32; 8], R<1>>(t9);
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
						let mut t18 = [0u32; 8];
						let mut t19 = t17;
						while t19 != 0 {
							let j = t19.trailing_zeros() as usize;
							t19 &= t19 - 1;
							let t20: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t22: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24 = i957b5e55d1b85641(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i957b5e55d1b85641(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = R([vbslq_u32(t14[0], t16[0], t13[0])]);
				}
				{
					t13 = R([vbslq_u32(t15[0], t1[0], t13[0])]);
				}
				let t30 = bits(&live);
				let t31 = core::mem::transmute::<R<1>, [u32; 8]>(t13);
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

/// `clif_rows_width`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4c0345905153113b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = 0u32;
	x4 = 0u32;
	x3 = x1;
	x4 = x2;
	x5 = icfa297f5b042d1cb(l, lid0, live, x0, x3, x4);
	x6 = (x0.wrapping_add((x5 as u64) as usize) as *const u32).read_unaligned();
	res = x6;
	return res;
}

/// `row_before`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4c8666eab6dd9946(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2b: *const u8, x2i: R<1>, x3: R<1>) -> R<1> {
    let a0: u32 = (x0.wrapping_add(56usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(24usize) as *const *const u8).read_unaligned();
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let [mut x6, mut x7] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if x4 < a0 { u32::MAX } else { 0 });
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		x5 = (a1.wrapping_add((x4 as u64) as usize) as *const u8).read_unaligned() as u32;
		let t2 = splat(x5);
		x6 = i477b8805d7cb0884(l, lid0, t0, x0, x1, t2);
		let t3 = splat(x5);
		x7 = i4563f7e343a9eed2(l, lid0, t0, x2b, x2i, x3, t3);
		let t4 = ne64(x6, x7);
		let t5: R<1> = R([vandq_u32(t0[0], t4[0])]);
		{
			let t6 = lt64s(x6, x7);
			res = R([vbslq_u32(t5[0], t6[0], res[0])]);
			live = R([vbicq_u32(live[0], t5[0])]);
		}
		let t7: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t8 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t9 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t9[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `clif_f16_end_of`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ce7fc3f2b7fd128(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = iff269e26c8f9e34e(l, lid0, live, x0, x1, x2);
	res = iee3a3e14b9716773(l, lid0, live, x0, x1, x2, t0);
	return res;
}

/// `change_rows_change_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ce8aae76d67fdb1(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `clif_f16_start`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ce8cec11fe88405(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i4f52d341ecedc41c(l, lid0, live, x0, x1, x2);
	let t1 = x1 + splat64((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t2 = lda_u32(t1, live);
	res = idac1e0f63776b4cc(l, lid0, live, t0, t2);
	return res;
}

/// `merge_passes_again_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4cea5e877ba26efb(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z1;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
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
			x7 = 0u32;
			't4: loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				't5: {
					x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() == 0u32 { u32::MAX } else { 0 });
					if !((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32))) {
						let t7: R<1>;
						let t8 = bits(&live);
						let mut t9 = [0u32; 8];
						let mut t10 = t8;
						while t10 != 0 {
							let j = t10.trailing_zeros() as usize;
							t10 &= t10 - 1;
							let t11 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
							t9[j] = if t11 { u32::MAX } else { 0 };
						}
						t7 = core::mem::transmute::<[u32; 8], R<1>>(t9);
						t6 = t7;
					}
					let t12: R<1> = R([vandq_u32(t6[0], live[0])]);
					if any(&t12) {
						let t13 = bits(&live);
						let mut t14 = t13;
						while t14 != 0 {
							let j = t14.trailing_zeros() as usize;
							t14 &= t14 - 1;
							if86a1b14a932516f(l, lid0, x8, x3, 0u32);
						}
						break 't5;
					}
					let t15: R<1>;
					let t16 = bits(&live);
					let mut t17 = [0u32; 8];
					let mut t18 = t16;
					while t18 != 0 {
						let j = t18.trailing_zeros() as usize;
						t18 &= t18 - 1;
						let t19: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t20: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t21: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t22: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t23 = if44ae4f772ec049b(l, lid0, arg0, t19, t20, x3, t21, t22);
						t17[j] = if t23 { u32::MAX } else { 0 };
					}
					t15 = core::mem::transmute::<[u32; 8], R<1>>(t17);
					x10 = t15;
					let mut t24 = Z1;
					let t25: R<1> = R([vandq_u32(live[0], x10[0])]);
					let t26: R<1> = R([vbicq_u32(live[0], x10[0])]);
					{
						let t27 = splat(1u32);
						t24 = R([vbslq_u32(t25[0], t27[0], t24[0])]);
					}
					{
						t24 = R([vbslq_u32(t26[0], t1[0], t24[0])]);
					}
					let t28 = bits(&live);
					if t28 != 0 {
					    let j = 31 - t28.leading_zeros() as usize;
					    (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t24)[j]);
					}
					let t29: R<1> = R([vandq_u32(x10[0], live[0])]);
					if any(&t29) {
						(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
					}
					let mut t30 = Z1;
					let t31: R<1> = R([vandq_u32(live[0], x10[0])]);
					let t32: R<1> = R([vbicq_u32(live[0], x10[0])]);
					if any(&t31) {
						let t33: R<1>;
						let t34 = bits(&t31);
						if t34.count_ones() <= 2 {
							let mut t35 = [0u32; 8];
							let mut t36 = t34;
							while t36 != 0 {
								let j = t36.trailing_zeros() as usize;
								t36 &= t36 - 1;
								let t37: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
								let t38: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
								let t39: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t40: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t41 = ic2d446e918d1c5f5(l, lid0, splat(u32::MAX), arg0, t37, t38, x3, t39, t40);
								t35[j] = t41;
							}
							t33 = core::mem::transmute::<[u32; 8], R<1>>(t35);
						} else {
							let t42: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t43: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t44: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t45: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t46 = ic2d446e918d1c5f5(l, lid0, t31, arg0, t42, t43, x3, t44, t45);
							t33 = splat(t46);
						}
						t30 = R([vbslq_u32(t31[0], t33[0], t30[0])]);
					}
					{
						t30 = R([vbslq_u32(t32[0], t1[0], t30[0])]);
					}
					let t47 = bits(&live);
					let t48 = core::mem::transmute::<R<1>, [u32; 8]>(t30);
					let mut t49 = t47;
					while t49 != 0 {
						let j = t49.trailing_zeros() as usize;
						t49 &= t49 - 1;
						if86a1b14a932516f(l, lid0, x8, x3, t48[j]);
					}
				}
				let t50 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			let t51 = bits(&live);
			let mut t52 = t51;
			while t52 != 0 {
				let j = t52.trailing_zeros() as usize;
				t52 &= t52 - 1;
				i8a5db54fa690bdfb(l, lid0, arg5, x3);
			}
		}
	}
}

/// `clif_rows_col`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d811ae6bb673851(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13] = [Z1; 11];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = Z1;
	x3 = t0;
	x4 = t0;
	x3 = x1;
	x4 = x2;
	let t1 = splat(24u32);
	let t2: R<1> = R([vaddq_u32(x3[0], t1[0])]);
	let t3: R<1> = R([t2[0]]);
	let t4 = x0 + cat_w(t3, Z1);
	x5 = lda_u32(t4, live);
	x6 = x5;
	x7 = R([vaddq_u32(x3[0], t1[0])]);
	let t5 = splat(18446744073709551608u64 as u32);
	x8 = R([vandq_u32(x7[0], t5[0])]);
	let t6 = splat(8u32);
	x9 = R([vmulq_u32(x6[0], t6[0])]);
	x10 = R([vaddq_u32(x8[0], x9[0])]);
	x11 = x4;
	let t7 = splat(776u32);
	x12 = R([vmulq_u32(x11[0], t7[0])]);
	x13 = R([vaddq_u32(x10[0], x12[0])]);
	res = x13;
	return res;
}

/// `intern_hash_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d85ff202d0f251f(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x16: *const u8 = core::ptr::null();
	let [mut x14, mut x15] = [Z1; 2];
	let mut x17 = Z2;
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
	let t2: R<1> = R([vcgeq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vmvnq_u32(t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5: R<1>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 8];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = core::mem::transmute::<[u32; 8], R<1>>(t7);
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
		let t11 = i3b2b80f21a5d3b8d(l, lid0, live, arg0, arg1, arg2);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = i2854445ffed4a333(l, lid0, live, t12);
		let t14 = i5b463133393fdc14(l, lid0, live, t11.as_ptr(), t0);
		let t15 = Z1;
		x14 = t15;
		x15 = t15;
		let t16 = iota(0u32);
		let t17 = ix_on(live, t16);
		let t18 = ld_u8((t14.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t17, 56);
		let t19: R<1> = R([vtstq_u32(t18[0], t18[0])]);
		let t20: R<1> = R([vandq_u32(live[0], t19[0])]);
		if any(&t20) {
			let t21: R<2>;
			let t22 = bits(&t20);
			if t22.count_ones() <= 2 {
				let mut t23 = [0u32; 16];
				let mut t24 = t22;
				while t24 != 0 {
					let j = t24.trailing_zeros() as usize;
					t24 &= t24 - 1;
					let t25: *const u8 = ((t14.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56));
					let t26 = ic3d8fb38c4db8bb7(l, lid0, splat(u32::MAX), t25);
					t23[j] = vgetq_lane_u32::<0>(t26[0]);
					t23[8 + j] = vgetq_lane_u32::<0>(t26[1]);
				}
				t21 = core::mem::transmute::<[u32; 16], R<2>>(t23);
			} else {
				t21 = i491930a5d542dba6(l, lid0, t20, t14.as_ptr() as *const u8, 0u32);
			}
			let t27: R<1>;
			let t28 = bits(&t20);
			if t28.count_ones() <= 2 {
				let t29 = core::mem::transmute::<R<2>, [u32; 16]>(t21);
				let mut t30 = [0u32; 8];
				let mut t31 = t28;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					let t32: *const u8 = ((t14.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56));
					let t33 = i6c876f4786e0a0f8(l, lid0, splat(u32::MAX), t13.as_ptr(), t32, (t29[8 + j] as u64) << 32 | t29[j] as u64);
					t30[j] = vgetq_lane_u32::<0>(t33[0]);
				}
				t27 = core::mem::transmute::<[u32; 8], R<1>>(t30);
			} else {
				t27 = i998d2a54bb932f7d(l, lid0, t20, t13.as_ptr(), t14.as_ptr() as *const u8, 0u32, t21);
			}
			x14 = R([vbslq_u32(t20[0], t27[0], x14[0])]);
			let t34 = splat(4294967295u32);
			let t35: R<1> = R([vceqq_u32(x14[0], t34[0])]);
			let t36: R<1> = R([vandq_u32(t20[0], t35[0])]);
			if any(&t36) {
				let t37 = ix_on(t36, t16);
				let t38 = ld_u8((t14.as_ptr() as *const u8).wrapping_add(49u64 as usize) as *const u8, t37, 56);
				let t39: R<1> = R([vtstq_u32(t38[0], t38[0])]);
				let mut t40 = Z1;
				let t41: R<1> = R([vandq_u32(t36[0], t39[0])]);
				let t42: R<1> = R([vbicq_u32(t36[0], t39[0])]);
				{
					t40 = R([vbslq_u32(t41[0], t34[0], t40[0])]);
				}
				{
					let t43 = splat(4294967294u32);
					t40 = R([vbslq_u32(t42[0], t43[0], t40[0])]);
				}
				x14 = R([vbslq_u32(t36[0], t40[0], x14[0])]);
			}
		}
		let t44 = ix_on(live, t16);
		let t45 = ld_u8((t14.as_ptr() as *const u8).wrapping_add(50u64 as usize) as *const u8, t44, 56);
		let t46: R<1> = R([vtstq_u32(t45[0], t45[0])]);
		let t47: R<1> = R([vandq_u32(live[0], t46[0])]);
		if any(&t47) {
			let t48: R<2>;
			let t49 = bits(&t47);
			if t49.count_ones() <= 2 {
				let mut t50 = [0u32; 16];
				let mut t51 = t49;
				while t51 != 0 {
					let j = t51.trailing_zeros() as usize;
					t51 &= t51 - 1;
					let t52: *const u8 = ((t14.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56));
					let t53 = ic3d8fb38c4db8bb7(l, lid0, splat(u32::MAX), t52);
					t50[j] = vgetq_lane_u32::<0>(t53[0]);
					t50[8 + j] = vgetq_lane_u32::<0>(t53[1]);
				}
				t48 = core::mem::transmute::<[u32; 16], R<2>>(t50);
			} else {
				t48 = i491930a5d542dba6(l, lid0, t47, (t14.as_ptr() as *const u8).wrapping_add(24u64 as usize), 0u32);
			}
			let t54: R<1>;
			let t55 = bits(&t47);
			if t55.count_ones() <= 2 {
				let t56 = core::mem::transmute::<R<2>, [u32; 16]>(t48);
				let mut t57 = [0u32; 8];
				let mut t58 = t55;
				while t58 != 0 {
					let j = t58.trailing_zeros() as usize;
					t58 &= t58 - 1;
					let t59: *const u8 = ((t14.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56));
					let t60 = i6c876f4786e0a0f8(l, lid0, splat(u32::MAX), t13.as_ptr(), t59, (t56[8 + j] as u64) << 32 | t56[j] as u64);
					t57[j] = vgetq_lane_u32::<0>(t60[0]);
				}
				t54 = core::mem::transmute::<[u32; 8], R<1>>(t57);
			} else {
				t54 = i998d2a54bb932f7d(l, lid0, t47, t13.as_ptr(), (t14.as_ptr() as *const u8).wrapping_add(24u64 as usize), 0u32, t48);
			}
			x15 = R([vbslq_u32(t47[0], t54[0], x15[0])]);
			let t61 = splat(4294967295u32);
			let t62: R<1> = R([vceqq_u32(x15[0], t61[0])]);
			let t63: R<1> = R([vandq_u32(t47[0], t62[0])]);
			{
				x15 = R([vbslq_u32(t63[0], t61[0], x15[0])]);
			}
		}
		x16 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t64 = splat64(t11.as_ptr() as usize as u64);
		x17 = ie94bf0d23aeb4259(l, lid0, live, t64, t0);
		let t65: R<2> = R([live[0], live[0]]);
		let t66 = x17 & t65;
		let t67 = splat64(x16 as usize as u64) + t66;
		sta_u32(t67, live, x14);
		let t68 = x17 + splat64(4u64);
		let t69: R<2> = R([live[0], live[0]]);
		let t70 = t68 & t69;
		let t71 = splat64(x16 as usize as u64) + t70;
		sta_u32(t71, live, x15);
	}
}

/// `k0_pass_scan_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4db5e78005996df0(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z1;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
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
					i45ec392597444c18(l, lid0, arg0);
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
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = core::mem::transmute::<[u32; 8], R<1>>(t9);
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
						let mut t18 = [0u32; 8];
						let mut t19 = t17;
						while t19 != 0 {
							let j = t19.trailing_zeros() as usize;
							t19 &= t19 - 1;
							let t20: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t22: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24 = i061bd83fd2f3be87(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i061bd83fd2f3be87(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = R([vbslq_u32(t14[0], t16[0], t13[0])]);
				}
				{
					t13 = R([vbslq_u32(t15[0], t1[0], t13[0])]);
				}
				let t30 = bits(&live);
				let t31 = core::mem::transmute::<R<1>, [u32; 8]>(t13);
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

/// `house_probe_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4e08250c9b31b211(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `text_len`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4e49c56be9947465(l: &Launch, lid0: u32, x0: *const u8) -> R<1> {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	let [mut x1, mut x2, mut x3, mut x4] = [Z1; 4];
	let mut live = splat(u32::MAX);
	let mut res = Z1;
	x1 = splat(a0);
	let t0 = Z1;
	x4 = t0;
	let mut t1 = live;
	loop {
		let t2 = i40fa696889852631(l, lid0, t1, x0, &mut x1, &mut x2);
		x3 = t2;
		let t3: R<1> = R([vcneq_u32(t2[0], t0[0])]);
		let t4 = splat(4294967295u32);
		let t5: R<1> = R([vcneq_u32(x3[0], t4[0])]);
		let t6: R<1> = R([vandq_u32(t3[0], t5[0])]);
		t1 = R([vandq_u32(t1[0], t6[0])]);
		if !any(&t1) { break; }
		let t7: R<1> = R([vaddq_u32(x4[0], x3[0])]);
		x4 = R([vbslq_u32(t1[0], t7[0], x4[0])]);
	}
	res = x4;
	return res;
}

/// `k0_pass_docs_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4e4e09772ec9ec45(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = i57debe07090db760(l, lid0, live, arg0, x2);
	res = iedeb8262966b3b5c(l, lid0, live, t0);
	return res;
}

/// `probe_of_key`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4e7669ff3b5a1cb7(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: u32, x2: *const u8, x3: R<1>, x4: u32) -> [[u8; 176]; 8] {
	let mut x5: u64 = 0;
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res: [[u8; 176]; 8] = [[0u8; 176]; 8];
	x5 = 0u64;
	x6 = 0u32;
	loop {
		if !(x6 < x4) { break; }
		x5 = x5 | (x6 as u64).wrapping_shl((4u32.wrapping_mul(x6) as u64) as u32);
		let t0 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t1 = splat64(arg0 as usize as u64);
	let t2 = splat(x1);
	let t3 = splat64(x2 as usize as u64);
	let t4 = splat64(x5);
	let t5 = splat(x4);
	let t6 = i20c86914213fb7f3(l, lid0, live, t1, t2, t3, x3, t4, t5);
	for j in 0..8 { { res[j] = (((t6.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176)) as *const [u8; 176]).read_unaligned(); } }
	return res;
}

/// `rel_end`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ea0ba58beddf592(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i802454d4e888592b(l, lid0, live, x0);
	let t1 = i4fc4a558b1a67e64(l, lid0, live, x0, 0u32);
	res = R([vaddq_u32(t0[0], t1[0])]);
	return res;
}

/// `side_b`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ecaf2ebb6448d25(l: &Launch, lid0: u32, k: R<1>, arg2: *const u8) -> [u8; 8] {
	let mut x1_0: u32 = 0;
	let mut x1_4: u32 = 0;
	let mut live = k;
	let mut res: [u8; 8] = [0u8; 8];
	if !any(&live) { return res; }
	x1_0 = 0u32;
	x1_4 = 0u32;
	x1_0 = (arg2.wrapping_add(16usize) as *const u64).read_unaligned() as u32;
	x1_4 = (arg2.wrapping_add(24usize) as *const u64).read_unaligned() as u32;
	let mut t0 = [0u8; 8];
	(t0.as_mut_ptr().add(0) as *mut u32).write_unaligned(x1_0);
	(t0.as_mut_ptr().add(4) as *mut u32).write_unaligned(x1_4);
	res = (t0.as_ptr() as *const [u8; 8]).read_unaligned();
	return res;
}

/// `runs_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4f183bad7316eb74(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> i64 {
	let mut x3: u64 = 0;
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	x3 = (x0.wrapping_add((472u32.wrapping_add(8u32.wrapping_mul(x2)) as u64) as usize) as *const u64).read_unaligned();
	let t0: i64;
	if (((((x0.wrapping_add((((376u32).wrapping_add(x2)) as u64) as usize) as *const u8).read_unaligned()) as u32)) != (0u32)) {
		t0 = (x0.wrapping_add(x3.wrapping_add(8u32.wrapping_mul(x1) as u64) as usize) as *const i64).read_unaligned();
	} else {
		t0 = (x0.wrapping_add(x3.wrapping_add(4u32.wrapping_mul(x1) as u64) as usize) as *const i32).read_unaligned() as i64;
	}
	res = t0;
	return res;
}

/// `clif_f16_start_stated`.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4f52d341ecedc41c(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>) -> R<1> {
	let [mut x3, mut x5, mut x6, mut x12] = [Z1; 4];
	let [mut x4, mut x7, mut x8, mut x9, mut x10, mut x11] = [Z2; 6];
	let mut live = k;
	let mut res = Z1;
	x3 = R([vshlq_u32(x2[0], vnegq_s32(vdupq_n_s32((3u32 & 31) as i32)))]);
	x4 = ide9609e8fea1c079(l, lid0, live, x0, x1, x3);
	let t0 = splat(8u32);
	x5 = R([vmulq_u32(x3[0], t0[0])]);
	x6 = R([vsubq_u32(x2[0], x5[0])]);
	let t1 = Z1;
	let t2: R<1> = R([vceqq_u32(x6[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		let t4: R<1> = R([x4[0]]);
		res = R([vbslq_u32(t3[0], t4[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t5: R<1>;
		let t6 = bits(&live);
		if t6.count_ones() <= 2 {
			let t7 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t8 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
			let mut t9 = [0u32; 8];
			let mut t10 = t6;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = i1949ce74b563d1ed(l, lid0, splat(u32::MAX), ((t7[8 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, ((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, 1u32);
				t9[j] = t11;
			}
			t5 = core::mem::transmute::<[u32; 8], R<1>>(t9);
		} else {
			t5 = ie7b0a19cc4546f6b(l, lid0, live, x0, x1, 1u32);
		}
		let t12 = splat(1u32);
		let t13: R<1> = R([vceqq_u32(t5[0], t12[0])]);
		let t14: R<1> = R([vandq_u32(live[0], t13[0])]);
		if any(&t14) {
			let t15: R<1> = R([vshlq_u32(x5[0], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))]);
			let t16: R<1>;
			let t17 = bits(&t14);
			if t17.count_ones() <= 2 {
				let t18 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
				let t19 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
				let t20 = core::mem::transmute::<R<1>, [u32; 8]>(t15);
				let mut t21 = [0u32; 8];
				let mut t22 = t17;
				while t22 != 0 {
					let j = t22.trailing_zeros() as usize;
					t22 &= t22 - 1;
					let t23 = i232915115eac4db6(l, lid0, splat(u32::MAX), ((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, ((t19[8 + j] as u64) << 32 | t19[j] as u64) as usize as *const u8, 2u32, t20[j]);
					t21[j] = t23;
				}
				t16 = core::mem::transmute::<[u32; 8], R<1>>(t21);
			} else {
				t16 = id5fca817e27ac488(l, lid0, t14, x0, x1, 2u32, t15);
			}
			let t24 = splat(1023u32);
			let t25: R<1> = R([vandq_u32(x5[0], t24[0])]);
			let t26: R<2>;
			let t27 = bits(&t14);
			if t27.count_ones() <= 2 {
				let t28 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
				let t29 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
				let t30 = core::mem::transmute::<R<1>, [u32; 8]>(t16);
				let t31 = core::mem::transmute::<R<1>, [u32; 8]>(t25);
				let mut t32 = [0u32; 16];
				let mut t33 = t27;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					let t34 = ifdf990ae77f4e02b(l, lid0, splat(u32::MAX), ((t28[8 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8, ((t29[8 + j] as u64) << 32 | t29[j] as u64) as usize as *const u8, t30[j], t31[j], 8u32);
					let t35: u64 = t34;
					t32[j] = t35 as u32;
					t32[8 + j] = (t35 >> 32) as u32;
				}
				t26 = core::mem::transmute::<[u32; 16], R<2>>(t32);
			} else {
				t26 = id54357cdfcf8d192(l, lid0, t14, x0, x1, t16, t25, 8u32);
			}
			x7 = t26;
			let t36 = splat(7u32);
			let t37: R<1> = R([vsubq_u32(t36[0], x6[0])]);
			let t38: R<1> = R([vmulq_u32(t37[0], t0[0])]);
			let t39: R<1> = R([t38[0]]);
			let t40 = shrv64(splat64(!0u64), t39);
			x8 = t40 & splat64(!255u64);
			x7 = x7 & x8;
			x9 = R(core::array::from_fn(|r| vmvnq_u32(x7[r])));
			let t41 = x9 & splat64(9187201950435737471u64);
			let t42 = t41 + splat64(9187201950435737471u64);
			let t43 = t42 | x9;
			let t44 = !t43;
			x10 = t44 & splat64(9259542123273814144u64);
			let t45 = x10 & x8;
			let t46 = eq64(t45, splat64(0u64));
			let t47: R<1> = R([vandq_u32(t14[0], t46[0])]);
			if any(&t47) {
				let t48 = x7 & splat64(71777214294589695u64);
				let t49 = shr64(x7, 8u64 as u32);
				let t50 = t49 & splat64(71777214294589695u64);
				let t51 = t48 + t50;
				x7 = R(core::array::from_fn(|r| vbslq_u32(t47[0], t51[r], x7[r])));
				let t52 = x7 & splat64(281470681808895u64);
				let t53 = shr64(x7, 16u64 as u32);
				let t54 = t53 & splat64(281470681808895u64);
				let t55 = t52 + t54;
				x7 = R(core::array::from_fn(|r| vbslq_u32(t47[0], t55[r], x7[r])));
				let t56 = splat(4294967295u32);
				let t57: R<1> = R([vandq_u32(x7[0], t56[0])]);
				let t58 = shr64(x7, 32u64 as u32);
				let t59 = cat_w(t57, Z1) + t58;
				x7 = R(core::array::from_fn(|r| vbslq_u32(t47[0], t59[r], x7[r])));
				let t60 = x4 + x7;
				let t61: R<1> = R([t60[0]]);
				res = R([vbslq_u32(t47[0], t61[0], res[0])]);
				live = R([vbicq_u32(live[0], t47[0])]);
			}
		}
		if any(&live) {
			x11 = x4;
			x12 = R([vaddq_u32(x5[0], t12[0])]);
			let mut t62 = live;
			loop {
				let t63: R<1> = R([vcleq_u32(x12[0], x2[0])]);
				t62 = R([vandq_u32(t62[0], t63[0])]);
				if !any(&t62) { break; }
				let t64: R<2>;
				let t65 = bits(&t62);
				if t65.count_ones() <= 2 {
					let t66 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
					let t67 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
					let t68 = core::mem::transmute::<R<1>, [u32; 8]>(x12);
					let mut t69 = [0u32; 16];
					let mut t70 = t65;
					while t70 != 0 {
						let j = t70.trailing_zeros() as usize;
						t70 &= t70 - 1;
						let t71 = ied1403fe4c287308(l, lid0, splat(u32::MAX), ((t66[8 + j] as u64) << 32 | t66[j] as u64) as usize as *const u8, ((t67[8 + j] as u64) << 32 | t67[j] as u64) as usize as *const u8, 1u32, t68[j]);
						t69[j] = vgetq_lane_u32::<0>(t71[0]);
						t69[8 + j] = vgetq_lane_u32::<0>(t71[1]);
					}
					t64 = core::mem::transmute::<[u32; 16], R<2>>(t69);
				} else {
					t64 = i190e9ae4ce8c7bf1(l, lid0, t62, x0, x1, 1u32, x12);
				}
				let t72 = x11 + t64;
				x11 = R(core::array::from_fn(|r| vbslq_u32(t62[0], t72[r], x11[r])));
				let t73: R<1> = R([vandq_u32(t62[0], live[0])]);
				let t74: R<1> = R([vaddq_u32(x12[0], t12[0])]);
				let t75 = x12;
				x12 = t74;
			}
			let t76: R<1> = R([x11[0]]);
			res = R([vbslq_u32(live[0], t76[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `clif_rel_len`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4fc4a558b1a67e64(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32) -> R<1> {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4 = Z1;
	let mut live = k;
	let mut res = Z1;
	x2 = 0u32;
	x2 = x1;
	x3 = x2.wrapping_add(40u32);
	x4 = ia453644f7f2680f4(l, lid0, live, x0, x3);
	res = x4;
	return res;
}

/// `sk_register`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4fcc8480e509d425(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<1> {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x2 = 32u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if x2 > 0u32 { u32::MAX } else { 0 });
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		let t2 = splat(32u32);
		let t3: R<1> = R([vmulq_u32(x1[0], t2[0])]);
		let t4 = splat(x2);
		let t5: R<1> = R([vaddq_u32(t3[0], t4[0])]);
		let t6 = splat(1u32);
		let t7: R<1> = R([vsubq_u32(t5[0], t6[0])]);
		let t8 = ix_on(t0, t7);
		let t9 = x0.wrapping_add(51536usize) as *const u32;
		let mut t10 = Z1;
		let t11 = words1(t8);
		t10 = ldj_u32(|j| t9.add(t11[j] as usize) as *const u8);
		let t12 = Z1;
		let t13: R<1> = R([vcgtq_u32(t10[0], t12[0])]);
		let t14: R<1> = R([vandq_u32(t0[0], t13[0])]);
		{
			let t15 = splat((x2 as u8) as u32);
			res = R([vbslq_u32(t14[0], t15[0], res[0])]);
			live = R([vbicq_u32(live[0], t14[0])]);
		}
		let t16: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t17 = x2;
		x2 = x2.wrapping_sub(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t18 = splat(0u8 as u32);
		res = R([vbslq_u32(live[0], t18[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `layer_kills_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i509417f24d424a76(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<1> {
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
	{
		let t7 = Z1;
		t4 = R([vbslq_u32(t5[0], t7[0], t4[0])]);
	}
	if any(&t6) {
		let t8 = ix_on(t6, t0);
		let t9 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t8, 80);
		let t10: R<1>;
		let t11 = bits(&t6);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<2>, [u32; 16]>(t9);
			let mut t13 = [0u32; 8];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i33913ec16f0e851f(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8);
				t13[j] = t15;
			}
			t10 = core::mem::transmute::<[u32; 8], R<1>>(t13);
		} else {
			t10 = i4ea0ba58beddf592(l, lid0, t6, t9);
		}
		let t16 = ix_on(t6, t0);
		let t17 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t16, 80);
		let t18: R<1>;
		let t19 = bits(&t6);
		if t19.count_ones() <= 2 {
			let t20 = core::mem::transmute::<R<2>, [u32; 16]>(t17);
			let mut t21 = [0u32; 8];
			let mut t22 = t19;
			while t22 != 0 {
				let j = t22.trailing_zeros() as usize;
				t22 &= t22 - 1;
				let t23 = ie713fe6cb41d6eb5(l, lid0, splat(u32::MAX), ((t20[8 + j] as u64) << 32 | t20[j] as u64) as usize as *const u8);
				t21[j] = t23;
			}
			t18 = core::mem::transmute::<[u32; 8], R<1>>(t21);
		} else {
			t18 = i802454d4e888592b(l, lid0, t6, t17);
		}
		let t24: R<1> = R([vsubq_u32(t10[0], t18[0])]);
		t4 = R([vbslq_u32(t6[0], t24[0], t4[0])]);
	}
	res = t4;
	return res;
}

/// `src_place_pass`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i50c427294ba9ef9c(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<2>, x2: u32, x3: R<2>, x4: R<1>, x5: R<1>, x6: R<1>, x7: u32) {
	let [mut x8, mut x9] = [Z1; 2];
	let mut live = k;
	if !any(&live) { return; }
	x8 = i869658fcd4733343(l, lid0, live, x1, x2, x4, x5);
	x9 = ib1f0ea6a60d20ef6(l, lid0, live, x1, x2, x4, x5);
	let t0: R<1> = R([vmlaq_u32(vdupq_n_u32(x7.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
	let t1: R<1> = R([vaddq_u32(x8[0], t0[0])]);
	let t2: R<1> = R([t1[0]]);
	let t3 = x3 + cat_w(t2, Z1);
	let t4 = lda_u32(t3, live);
	let t5 = x1 + splat64(x2 as u64);
	let t6 = lda_u32(t5, live);
	let t7 = i642f0db603b17387(l, lid0, live, x0b, x0i, x3, x8, x6, t6, x7);
	let t8 = splat(4u32);
	let t9: R<1> = R([vmulq_u32(t8[0], t7[0])]);
	let t10: R<1> = R([vaddq_u32(x9[0], t9[0])]);
	let t11: R<1> = R([t10[0]]);
	let t12 = x3 + cat_w(t11, Z1);
	sta_u32(t12, live, t4);
}

/// `unheld_one`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i50de5d0d7ee74eaa(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: u32, x2: u32, x3: *const u8, x4: u32, x5: u32, x6: *const u8, x7: R<1>) -> R<1> {
	let mut x13: u32 = 0;
	let [mut x9, mut x10, mut x11] = [Z1; 3];
	let [mut x8, mut x12] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat(x1);
	let t2 = iota(x2);
	let t3 = i8e85b4b14aea4d87(l, lid0, live, t0, t1, t2);
	let t4: R<1> = R([vmvnq_u32(t3[0])]);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	{
		let t6 = Z1;
		res = R([vbslq_u32(t5[0], t6[0], res[0])]);
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t7 = splat64(arg0 as usize as u64);
		let t8 = splat(x1);
		let t9 = splat(x5);
		x8 = i2b122b601e8332ed(l, lid0, live, t7, t8, t2, t9);
		let t10 = Z1;
		x9 = t10;
		let t11: R<1>;
		let t12 = bits(&live);
		if t12.count_ones() <= 2 {
			let mut t13 = [0u32; 8];
			let mut t14 = t12;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = idb16c44b2d552bb4(l, lid0, splat(u32::MAX), x3);
				t13[j] = t15;
			}
			t11 = core::mem::transmute::<[u32; 8], R<1>>(t13);
		} else {
			let t16 = idb16c44b2d552bb4(l, lid0, live, x3);
			t11 = splat(t16);
		}
		x10 = t11;
		let mut t17 = live;
		let mut t18 = Z1;
		loop {
			let t19: R<1> = R([vcltq_u32(x9[0], x10[0])]);
			t17 = R([vandq_u32(vbicq_u32(t17[0], t18[0]), t19[0])]);
			if !any(&t17) { break; }
			let t20: R<1> = R([vaddq_u32(x9[0], x10[0])]);
			x11 = R([vshlq_u32(t20[0], vdupq_n_s32(-1))]);
			let t21: R<2>;
			let t22 = bits(&t17);
			if t22.count_ones() <= 2 {
				let t23 = core::mem::transmute::<R<1>, [u32; 8]>(x11);
				let mut t24 = [0u32; 16];
				let mut t25 = t22;
				while t25 != 0 {
					let j = t25.trailing_zeros() as usize;
					t25 &= t25 - 1;
					let t26 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), x3, t23[j], 0u32);
					let t27: u64 = t26 as u64;
					t24[j] = t27 as u32;
					t24[8 + j] = (t27 >> 32) as u32;
				}
				t21 = core::mem::transmute::<[u32; 16], R<2>>(t24);
			} else {
				let t28 = splat64(x3 as usize as u64);
				t21 = ida10d64194e4ab8c(l, lid0, t17, t28, x11, t10);
			}
			x12 = t21;
			let t29 = eq64(x12, x8);
			let t30: R<1> = R([vandq_u32(t17[0], t29[0])]);
			if any(&t30) {
				let t31: R<1>;
				let t32 = bits(&t30);
				if t32.count_ones() <= 2 {
					let t33 = core::mem::transmute::<R<1>, [u32; 8]>(x11);
					let mut t34 = [0u32; 8];
					let mut t35 = t32;
					while t35 != 0 {
						let j = t35.trailing_zeros() as usize;
						t35 &= t35 - 1;
						let t36 = i831f1dd950df02ec(l, lid0, splat(u32::MAX), x3, t33[j]);
						t34[j] = t36 as u32;
					}
					t31 = core::mem::transmute::<[u32; 8], R<1>>(t34);
				} else {
					let t37 = splat64(x3 as usize as u64);
					t31 = i1c16358baa90b734(l, lid0, t30, t37, x11);
				}
				let t38 = splat(0i32 as u32);
				let t39: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(t31[0]), vreinterpretq_s32_u32(t38[0]))]);
				let t40: R<1> = R([vandq_u32(t30[0], t39[0])]);
				{
					res = R([vbslq_u32(t40[0], t10[0], res[0])]);
					live = R([vbicq_u32(live[0], t40[0])]);
				}
				let t41: R<1> = R([vbicq_u32(vandq_u32(t30[0], live[0]), t18[0])]);
				if any(&t41) {
					t18 = R([vorrq_u32(t18[0], t41[0])]);
				}
			}
			let t42: R<1> = R([vbicq_u32(vandq_u32(t17[0], live[0]), t18[0])]);
			if any(&t42) {
				let t43 = lt64s(x12, x8);
				let t44: R<1> = R([vandq_u32(t42[0], t43[0])]);
				{
					let t45 = splat(1u32);
					let t46: R<1> = R([vaddq_u32(x11[0], t45[0])]);
					x9 = R([vbslq_u32(t44[0], t46[0], x9[0])]);
				}
				let t47: R<1> = R([vbicq_u32(t42[0], t43[0])]);
				{
					x10 = R([vbslq_u32(t47[0], x11[0], x10[0])]);
				}
			}
			t17 = R([vandq_u32(t17[0], live[0])]);
		}
		if any(&live) {
			if ((x6) != (((0u64) as u64 as usize as *const u8))) {
				x13 = 0u32;
				loop {
					if !(x13 < x4) { break; }
					let t48 = splat64(arg0 as usize as u64);
					let t49 = splat(x1);
					let t50 = splat(x13);
					let t51 = i2b122b601e8332ed(l, lid0, live, t48, t49, t2, t50);
					let t52 = bits(&live);
					if t52.count_ones() <= 2 {
						let t53 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
						let t54 = core::mem::transmute::<R<2>, [u32; 16]>(t51);
						let mut t55 = t52;
						while t55 != 0 {
							let j = t55.trailing_zeros() as usize;
							t55 &= t55 - 1;
							ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x6, t53[j], x13, ((t54[8 + j] as u64) << 32 | t54[j] as u64) as i64);
						}
					} else {
						let t56 = splat64(x6 as usize as u64);
						iafb49baa218721ba(l, lid0, live, t56, x7, x13, t51);
					}
					let t57 = x13;
					x13 = x13.wrapping_add(1u32);
				}
				let t58 = splat64(x6 as usize as u64);
				let t59 = splat((-1i32) as u32);
				i1795bd3a2d78c4bf(l, lid0, live, t58, x7, t59);
			}
			let t60 = splat(1u32);
			res = R([vbslq_u32(live[0], t60[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `digest_before`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i50e0d49614263c19(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>) -> R<2> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = iafa774092d0910a3(l, lid0, live, x0b, x0i);
	let t0: R<1> = R([vceqq_u32(x2[0], x3[0])]);
	let t1: R<1> = R([vandq_u32(live[0], t0[0])]);
	if any(&t1) {
		let t2 = iota(x1i);
		let t3 = ix_on(t1, t2);
		let t4 = ld_u64(x1b as *const u8, t3, 40);
		let t5 = ix_on(t1, t2);
		let t6 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t5, 40);
		let t7 = splat(64u32);
		let t8: R<1> = R([vaddq_u32(x3[0], t7[0])]);
		let t9 = splat(1u32);
		let t10: R<1> = R([vsubq_u32(t8[0], t9[0])]);
		let t11: R<1> = R([vshlq_u32(t10[0], vdupq_n_s32(-6))]);
		let t12 = splat(8u32);
		let t13: R<1> = R([vmulq_u32(t12[0], t11[0])]);
		let t14: R<1> = R([vaddq_u32(t6[0], t13[0])]);
		let t15: R<1> = R([t14[0]]);
		let t16 = t4 + cat_w(t15, Z1);
		let t17 = lda_u64(t16, t1);
		res = R(core::array::from_fn(|r| vbslq_u32(t1[0], t17[r], res[r])));
		live = R([vbicq_u32(live[0], t1[0])]);
	}
	if any(&live) {
		let t18 = iota(x1i);
		let t19 = ix_on(live, t18);
		let t20 = ld_u64(x1b as *const u8, t19, 40);
		let t21 = ix_on(live, t18);
		let t22 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t21, 40);
		let t23: R<1> = R([vshlq_u32(x2[0], vdupq_n_s32(-6))]);
		let t24 = splat(8u32);
		let t25: R<1> = R([vmulq_u32(t24[0], t23[0])]);
		let t26: R<1> = R([vaddq_u32(t22[0], t25[0])]);
		let t27: R<1> = R([t26[0]]);
		let t28 = t20 + cat_w(t27, Z1);
		let t29 = lda_u64(t28, live);
		let t30 = ix_on(live, t18);
		let t31 = ld_u64(x1b as *const u8, t30, 40);
		let t32 = ix_on(live, t18);
		let t33 = ld_u32(x1b.wrapping_add(8u64 as usize) as *const u8, t32, 40);
		let t34: R<1> = R([vmulq_u32(t24[0], x2[0])]);
		let t35: R<1> = R([vaddq_u32(t33[0], t34[0])]);
		let t36: R<1> = R([t35[0]]);
		let t37 = t31 + cat_w(t36, Z1);
		let t38 = lda_u64(t37, live);
		let t39 = t29 + t38;
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t39[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `replace_rows_replace_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i51499d663f91626f(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `phase_freeze`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5166cead32f7f180(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8) {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut live = k;
	if !any(&live) { return; }
	let t0 = i5d1e6755a9f85b05(l, lid0, live, x1);
	let t1 = i261e1876d75e3f4c(l, lid0, live, x0);
	if34c62a603e7e2dc(l, lid0, live, x1, t0, (a0.wrapping_add(48usize) as *const u8).read_unaligned() as u32, (t1.as_ptr() as *const u32).read_unaligned());
	let t2 = ib8f6ffb1bfcd4b89(l, lid0, live, x1);
	if34c62a603e7e2dc(l, lid0, live, x1, t2, 0u32, 0u32);
	let t3 = i5f24ed675e925d7d(l, lid0, live, x1);
	if34c62a603e7e2dc(l, lid0, live, x1, t3, 0u32, 0u32);
}

/// `consolidate_xpasses_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i524d9c5442b18402(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
	let mut x15: u32 = 0;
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
	let t2: R<1> = R([vcgeq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vmvnq_u32(t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5: R<1>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 8];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = core::mem::transmute::<[u32; 8], R<1>>(t7);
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
		let t11 = if8f9aedd80c5c525(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = i44d0312f3f0ca9ca(l, lid0, live, t12, (t11.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t15 = i261e1876d75e3f4c(l, lid0, live, t11.as_ptr());
		let t16 = ibb398414e703c345(l, lid0, live, t13.as_ptr());
		let t17 = if0f919d1e21f7900(l, lid0, live, t14, (t11.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned(), (t15.as_ptr() as *const u32).read_unaligned().wrapping_mul(t16));
		let t18 = i31094903b6b44f74(l, lid0, live, t13.as_ptr());
		x15 = ia4a1ab86f8177c7b(l, lid0, live, (t13.as_ptr() as *const *const u8).read_unaligned(), 24u32, t18);
		let t19 = splat(x15);
		let t20: R<1> = R([vcltq_u32(t0[0], t19[0])]);
		let t21: R<1> = R([vandq_u32(live[0], t20[0])]);
		if any(&t21) {
			let t22 = i8193aa3baa35a18f(l, lid0, t21, t13.as_ptr());
			let t23: R<1>;
			let t24 = bits(&t21);
			if t24.count_ones() <= 2 {
				let mut t25 = [0u32; 8];
				let mut t26 = t24;
				while t26 != 0 {
					let j = t26.trailing_zeros() as usize;
					t26 &= t26 - 1;
					let t27 = i31094903b6b44f74(l, lid0, splat(u32::MAX), t13.as_ptr());
					t25[j] = t27;
				}
				t23 = core::mem::transmute::<[u32; 8], R<1>>(t25);
			} else {
				let t28 = i31094903b6b44f74(l, lid0, t21, t13.as_ptr());
				t23 = splat(t28);
			}
			let t29 = bits(&t21);
			if t29.count_ones() <= 2 {
				let t30 = core::mem::transmute::<R<1>, [u32; 8]>(t23);
				let mut t31 = t29;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					ic391731326a70e7b(l, lid0, t22.as_ptr(), (t13.as_ptr() as *const *const u8).read_unaligned(), 24u32, (t13.as_ptr() as *const *const u8).read_unaligned(), (t13.as_ptr().wrapping_add(16usize) as *const u32).read_unaligned(), (t13.as_ptr().wrapping_add(20usize) as *const u32).read_unaligned(), t30[j], x10.wrapping_add(j as u32));
				}
			} else {
				i3cf24734489fa67e(l, lid0, t21, t22.as_ptr(), (t13.as_ptr() as *const *const u8).read_unaligned(), 24u32, (t13.as_ptr() as *const *const u8).read_unaligned(), (t13.as_ptr().wrapping_add(16usize) as *const u32).read_unaligned(), (t13.as_ptr().wrapping_add(20usize) as *const u32).read_unaligned(), t23, x10);
			}
		}
		let t32: R<1> = R([vbicq_u32(live[0], t20[0])]);
		if any(&t32) {
			let t33 = i0c7f7446332c4747(l, lid0, t32, t11.as_ptr(), x13);
			let t34 = i1566f2b4cae441af(l, lid0, t32, t17.as_ptr(), t33.as_ptr(), x13);
			let t35 = i261e1876d75e3f4c(l, lid0, t32, t11.as_ptr());
			let t36: R<1>;
			let t37 = bits(&t32);
			if t37.count_ones() <= 2 {
				let mut t38 = [0u32; 8];
				let mut t39 = t37;
				while t39 != 0 {
					let j = t39.trailing_zeros() as usize;
					t39 &= t39 - 1;
					let t40 = ibb398414e703c345(l, lid0, splat(u32::MAX), t13.as_ptr());
					t38[j] = t40;
				}
				t36 = core::mem::transmute::<[u32; 8], R<1>>(t38);
			} else {
				let t41 = ibb398414e703c345(l, lid0, t32, t13.as_ptr());
				t36 = splat(t41);
			}
			let t42 = splat((t35.as_ptr() as *const u32).read_unaligned());
			let t43: R<1> = R([vmulq_u32(t42[0], t36[0])]);
			let t44 = bits(&t32);
			if t44.count_ones() <= 2 {
				let t45 = core::mem::transmute::<R<1>, [u32; 8]>(t43);
				let mut t46 = t44;
				while t46 != 0 {
					let j = t46.trailing_zeros() as usize;
					t46 &= t46 - 1;
					i9586d3351af8ee2d(l, lid0, t34.as_ptr(), (t13.as_ptr() as *const *const u8).read_unaligned(), 32u32, (t17.as_ptr() as *const *const u8).read_unaligned(), (t17.as_ptr().wrapping_add(24usize) as *const u32).read_unaligned(), (t17.as_ptr().wrapping_add(28usize) as *const u32).read_unaligned(), t45[j], x10.wrapping_sub(x15).wrapping_add(j as u32));
				}
			} else {
				ib1c739af55fe984e(l, lid0, t32, t34.as_ptr(), (t13.as_ptr() as *const *const u8).read_unaligned(), 32u32, (t17.as_ptr() as *const *const u8).read_unaligned(), (t17.as_ptr().wrapping_add(24usize) as *const u32).read_unaligned(), (t17.as_ptr().wrapping_add(28usize) as *const u32).read_unaligned(), t43, x10.wrapping_sub(x15));
			}
		}
	}
}

/// `clif_bloom_hash`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i524dbc1ccc23b93c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: R<2>) -> R<2> {
	let mut x3: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20] = [Z1; 16];
	let [mut x4, mut x21, mut x22, mut x23, mut x24] = [Z2; 5];
	let mut live = k;
	let mut res = Z2;
	x3 = 0u32;
	x4 = splat64(0u64);
	x3 = x1;
	x4 = x2;
	x5 = R([x4[0]]);
	let t0 = shr64(x4, 32u64 as u32);
	x6 = R([t0[0]]);
	x7 = x6;
	let t1 = splat(18446744072069020081u64 as u32);
	x8 = R([vmulq_u32(x7[0], t1[0])]);
	x9 = R([veorq_u32(x5[0], x8[0])]);
	x10 = R([vshlq_u32(x9[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
	x11 = R([veorq_u32(x9[0], x10[0])]);
	let t2 = splat(18446744071661406827u64 as u32);
	x12 = R([vmulq_u32(x11[0], t2[0])]);
	x13 = R([vshlq_u32(x12[0], vnegq_s32(vdupq_n_s32((13u32 & 31) as i32)))]);
	x14 = R([veorq_u32(x12[0], x13[0])]);
	let t3 = splat(18446744072681074229u64 as u32);
	x15 = R([vmulq_u32(x14[0], t3[0])]);
	x16 = R([vshlq_u32(x15[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
	x17 = R([veorq_u32(x15[0], x16[0])]);
	let t4 = splat(668265263u32);
	x18 = R([vmulq_u32(x17[0], t4[0])]);
	x19 = R([vshlq_u32(x18[0], vnegq_s32(vdupq_n_s32((15u32 & 31) as i32)))]);
	x20 = R([veorq_u32(x18[0], x19[0])]);
	x21 = cat_w(lo(x17), Z1);
	x22 = cat_w(lo(x20), Z1);
	x23 = shl64(x22, 32u64 as u32);
	x24 = x23 | x21;
	res = x24;
	return res;
}

/// `ord_a1`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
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

/// `part_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i52a73cb6ac625859(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>) -> R<2> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 40);
	let t3 = t2 + splat64(4u64);
	x3 = lda_u32(t3, live);
	let t4 = splat(4294967295u32);
	let t5: R<1> = R([vceqq_u32(x3[0], t4[0])]);
	let mut t6 = Z2;
	let t7: R<1> = R([vandq_u32(live[0], t5[0])]);
	let t8: R<1> = R([vbicq_u32(live[0], t5[0])]);
	{
		let t9 = splat64(0i64 as u64);
		t6 = R(core::array::from_fn(|r| vbslq_u32(t7[0], t9[r], t6[r])));
	}
	if any(&t8) {
		let t10 = iota(x1i);
		let t11 = ix_on(t8, t10);
		let t12 = ld_u64(x1b as *const u8, t11, 64);
		let t13 = ix_on(t8, t10);
		let t14 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t13, 64);
		let t15 = splat(4u32);
		let t16: R<1> = R([vmulq_u32(t15[0], x2[0])]);
		let t17: R<1> = R([vaddq_u32(t14[0], t16[0])]);
		let t18: R<1> = R([t17[0]]);
		let t19 = t12 + cat_w(t18, Z1);
		let t20 = lda_u32(t19, t8);
		let t21 = i019afd1e0e592dbf(l, lid0, t8, x0b, x0i, t20, x3);
		t6 = R(core::array::from_fn(|r| vbslq_u32(t8[0], t21[r], t6[r])));
	}
	res = t6;
	return res;
}

/// `merge_stats_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i52caa78bbfb37f73(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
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
				let mut t7 = [0u32; 8];
				let mut t8 = t6;
				while t8 != 0 {
					let j = t8.trailing_zeros() as usize;
					t8 &= t8 - 1;
					let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
					t7[j] = if t9 { u32::MAX } else { 0 };
				}
				t5 = core::mem::transmute::<[u32; 8], R<1>>(t7);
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
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t10)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t15 = if8f9aedd80c5c525(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 0i32 != 0);
	let t16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = i44d0312f3f0ca9ca(l, lid0, splat(u32::MAX), t16, (t15.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t18 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t19 = i261e1876d75e3f4c(l, lid0, splat(u32::MAX), t15.as_ptr());
	let t20 = ibb398414e703c345(l, lid0, splat(u32::MAX), t17.as_ptr());
	let t21 = if0f919d1e21f7900(l, lid0, splat(u32::MAX), t18, (t15.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned(), (t19.as_ptr() as *const u32).read_unaligned().wrapping_mul(t20));
	let t22 = icc6aaa53443cdadb(l, lid0, splat(u32::MAX), t15.as_ptr());
	let t23 = i3d894787257a3a37(l, lid0, splat(u32::MAX), x17, t22);
	i3c54a684984bfeba(l, lid0, x17, t21.as_ptr(), t23.as_ptr(), x13, x9, x10, arg8_x7);
}

/// `sk_atomic_add`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i53125de833df590d(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: R<1>, x1: R<1>) {
	let mut live = k;
	let t0: R<1> = R([vshlq_n_u32::<2>(x0i[0])]);
	let t1: R<1> = R([vshrq_n_u32::<30>(x0i[0])]);
	let t2 = cat_w(t0, t1);
	let t3 = splat64(x0b as usize as u64) + t2;
	let t4 = cat_w(lo(t3), hi(t3));
	let t5 = i6f740536c8e71488(l, lid0, live, t4, x1);
}

/// `clif_f16_parent`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i53f213b8af2a996f(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32) -> R<1> {
	let mut x3 = Z2;
	let mut live = splat(u32::MAX);
	let mut res = Z1;
	x3 = i2bd28cdfa0766460(l, lid0, splat(u32::MAX), x0, x1, x2);
	let mut t0 = live;
	loop {
		let t1 = x3 & splat64(1u64.wrapping_shl(32u64 as u32));
		let t2 = ne64(t1, splat64(0u64));
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3: R<1> = R([x3[0]]);
		let t4: R<2>;
		let t5 = bits(&t0);
		if t5.count_ones() <= 2 {
			let t6 = core::mem::transmute::<R<1>, [u32; 8]>(t3);
			let mut t7 = [0u32; 16];
			let mut t8 = t5;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i2bd28cdfa0766460(l, lid0, splat(u32::MAX), x0, x1, t6[j]);
				t7[j] = vgetq_lane_u32::<0>(t9[0]);
				t7[8 + j] = vgetq_lane_u32::<0>(t9[1]);
			}
			t4 = core::mem::transmute::<[u32; 16], R<2>>(t7);
		} else {
			t4 = i5df6f07e4eecc17e(l, lid0, t0, x0, x1, t3);
		}
		x3 = R(core::array::from_fn(|r| vbslq_u32(t0[0], t4[r], x3[r])));
	}
	res = R([x3[0]]);
	return res;
}

/// `state_has`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5477afb34179c988(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: u32, x2: u32, x3: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i9ef09982d861f83a(l, lid0, live, arg0, x1, x2, x3);
	let t1 = splat(4294967295u32);
	res = R([vcneq_u32(t0[0], t1[0])]);
	return res;
}

/// `claim`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i54fb8c1b97ac96db(l: &Launch, lid0: u32, k: R<1>, arg5: *const u8, x1: u32, x2: R<1>, x3: R<1>) -> R<1> {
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
		let t2: R<1> = R([vaddq_u32(x5[0], x3[0])]);
		let t3 = splat(1u32);
		let t4: R<1> = R([vsubq_u32(t2[0], t3[0])]);
		let t5: R<1> = R([vsubq_u32(x3[0], t3[0])]);
		let t6: R<1> = R([vmvnq_u32(t5[0])]);
		x6 = R([vandq_u32(t4[0], t6[0])]);
		let t7: R<1> = R([x6[0]]);
		let t8: R<1> = R([x2[0]]);
		let t9 = cat_w(t7, Z1) + cat_w(t8, Z1);
		let t10 = i33e515bd44c9eac0(l, lid0, t0, arg5, x1, t9);
		let t11: R<1> = R([vmvnq_u32(t10[0])]);
		let t12: R<1> = R([vandq_u32(t0[0], t11[0])]);
		{
			let t13 = splat(4294967295u32);
			res = R([vbslq_u32(t12[0], t13[0], res[0])]);
			live = R([vbicq_u32(live[0], t12[0])]);
		}
		let t14: R<1> = R([vandq_u32(t0[0], live[0])]);
		if any(&t14) {
			let t15: R<1> = R([vaddq_u32(x6[0], x2[0])]);
			let t16 = splat64(x4 as usize as u64);
			x7 = ifa235788f3a6c942(l, lid0, t14, t16, x5, t15);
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

